//! Exact 5-pillar psychoacoustic DSP engine (YIN+CMNDF pitch, dual-rate autocorr LPC + Durand-Kerner
//! formants/VTL, Iseli-Shue-Alwan H1*-H2* glottal softness, Welch 2-means /s/ CoG, STFT Wiener
//! denoiser, Ashman's D bimodality, live streaming evaluation & incremental voiced counter).

use std::borrow::Cow;
use std::cmp::Ordering;
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use crate::decoders::{
    butterworth_hp70_f64, resample_sinc_f32, soft_limit_095, AudioData,
};
use crate::error::VgaError;

pub const VGA_PITCH_BAND_MALE_LO: f64 = 85.0;
pub const VGA_PITCH_BAND_MALE_HI: f64 = 150.0;
pub const VGA_PITCH_BAND_NEUTRAL_LO: f64 = 150.0;
pub const VGA_PITCH_BAND_NEUTRAL_HI: f64 = 175.0;
pub const VGA_PITCH_BAND_FEMALE_LO: f64 = 175.0;
pub const VGA_PITCH_BAND_FEMALE_HI: f64 = 260.0;

pub const VGA_LIVE_TARGET_FEMALE_LO: f64 = 175.0;
pub const VGA_LIVE_TARGET_FEMALE_HI: f64 = 255.0;
pub const VGA_LIVE_TARGET_MALE_LO: f64 = 85.0;
pub const VGA_LIVE_TARGET_MALE_HI: f64 = 145.0;
pub const VGA_LIVE_TARGET_NB_LO: f64 = 145.0;
pub const VGA_LIVE_TARGET_NB_HI: f64 = 180.0;

pub const VGA_GATE_QUIET: f64 = 0.70;
pub const VGA_GATE_NORMAL: f64 = 1.00;
pub const VGA_GATE_NOISY: f64 = 1.45;

#[derive(Clone, Copy, Debug)]
struct Cplx {
    re: f64,
    im: f64,
}

impl Cplx {
    #[inline]
    fn sub(self, b: Self) -> Self {
        Self {
            re: self.re - b.re,
            im: self.im - b.im,
        }
    }
    #[inline]
    fn mul(self, b: Self) -> Self {
        Self {
            re: self.re * b.re - self.im * b.im,
            im: self.re * b.im + self.im * b.re,
        }
    }
    #[inline]
    fn div(self, b: Self) -> Self {
        let den = (b.re * b.re + b.im * b.im).max(1e-24);
        Self {
            re: (self.re * b.re + self.im * b.im) / den,
            im: (self.im * b.re - self.re * b.im) / den,
        }
    }
    #[inline]
    fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}

#[inline]
pub fn clamp_f64(v: f64, lo: f64, hi: f64) -> f64 {
    if !v.is_finite() {
        return 0.5 * (lo + hi);
    }
    v.clamp(lo, hi)
}

#[inline]
pub fn sigmoid(z: f64) -> f64 {
    let zc = clamp_f64(z, -20.0, 20.0);
    1.0 / (1.0 + (-zc).exp())
}

#[inline]
fn cmp_f64_asc(a: &f64, b: &f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(b),
    }
}

fn sort_f64_asc(s: &mut [f64]) {
    s.sort_by(cmp_f64_asc);
}

pub fn percentile_sorted(s: &[f64], q: f64) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let idx = clamp_f64(q, 0.0, 1.0) * ((s.len() - 1) as f64);
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        return s[lo];
    }
    let frac = idx - (lo as f64);
    s[lo] * (1.0 - frac) + s[hi] * frac
}

/// O(N) in-place median via `select_nth_unstable_by` (zero heap allocation).
pub fn median_in_place(vals: &mut [f64]) -> f64 {
    let n = vals.len();
    if n == 0 {
        return 0.0;
    }
    let mid = n / 2;
    let (_, &mut hi, _) = vals.select_nth_unstable_by(mid, cmp_f64_asc);
    if (n & 1) == 1 {
        hi
    } else {
        let lo = vals[..mid]
            .iter()
            .copied()
            .max_by(cmp_f64_asc)
            .unwrap_or(hi);
        0.5 * (lo + hi)
    }
}

pub fn median_copy(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut tmp = vals.to_vec();
    median_in_place(&mut tmp)
}

#[derive(Clone, Debug)]
pub struct CalibratedScores {
    pub female_pct: f64,
    pub male_pct: f64,
    pub verdict_code: &'static str,
    pub conf_code: &'static str,
    pub has_prob: [bool; 5],
    pub probs: [f64; 5],
    pub norm_weights: [f64; 5],
}

impl Default for CalibratedScores {
    fn default() -> Self {
        Self {
            female_pct: 50.0,
            male_pct: 50.0,
            verdict_code: "v_ambiguous",
            conf_code: "c_low",
            has_prob: [false; 5],
            probs: [0.5; 5],
            norm_weights: [1.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TimelineSeg {
    pub t_start: f64,
    pub t_end: f64,
    pub rms: f64,
    pub f0_median: f64,
    pub hnr_median: f64,
    pub f1: f64,
    pub f2: f64,
    pub f3: f64,
    pub f4: f64,
    pub local_female_pct: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PitchPt {
    pub t: f64,
    pub f0: f64,
    pub rms: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct VowelPt {
    pub f1: f64,
    pub f2: f64,
}

#[derive(Clone, Debug)]
pub struct VgaResult {
    pub filename: String,
    pub filepath: String,
    pub format_name: String,
    pub codec: String,
    pub total_duration_s: f64,
    pub analyzed_duration_s: f64,
    pub orig_sr: u32,
    pub orig_ch: u32,
    pub bit_rate: u32,
    pub orig_peak_dbfs: f64,
    pub orig_rms_dbfs: f64,
    pub clipped_pct: f64,
    pub snr_db: f64,
    pub effective_bandwidth_hz: i32,
    pub gain_applied_db: f64,
    pub noise_reduced: bool,

    pub scores: CalibratedScores,
    pub female_pct: f64,
    pub male_pct: f64,
    pub voiced_frames_total: usize,
    pub modal_voiced_frames: usize,
    pub clean_vowel_frames: usize,
    pub voiced_duration_s: f64,
    pub vocal_fry_pct: f64,
    pub octave_corrections_count: usize,

    pub has_bimodal: bool,
    pub bimodal_d: f64,
    pub bimodal_pct1: f64,
    pub bimodal_hz1: f64,
    pub bimodal_pct2: f64,
    pub bimodal_hz2: f64,

    pub f0_median: f64,
    pub f0_mean: f64,
    pub f0_std_hz: f64,
    pub f0_std_st: f64,
    pub f0_p10: f64,
    pub f0_p25: f64,
    pub f0_p75: f64,
    pub f0_p90: f64,
    pub f0_min: f64,
    pub f0_max: f64,
    pub jitter_local_pct: f64,
    pub shimmer_local_pct: f64,

    pub f1_median: f64,
    pub f2_median: f64,
    pub f3_median: f64,
    pub f4_median: f64,
    pub delta_f_hz: f64,
    pub vtl_cm: f64,
    pub f1_open_median: f64,
    pub f2_front_median: f64,
    pub f2_p75: f64,

    pub has_h1_h2: bool,
    pub has_h1_a3: bool,
    pub h1_h2_median_db: f64,
    pub h1_h2_mean_db: f64,
    pub h1_a3_median_db: f64,
    pub hnr_median_db: f64,

    pub sibilant_frames: usize,
    pub sibilant_cog_hz: f64,
    pub sibilant_peak_hz: f64,

    pub segments: Vec<TimelineSeg>,
    pub pitch_curve: Vec<PitchPt>,
    pub modal_f0_values: Vec<f64>,
    pub vowel_points: Vec<VowelPt>,
}

impl Default for VgaResult {
    fn default() -> Self {
        Self {
            filename: String::new(),
            filepath: String::new(),
            format_name: String::new(),
            codec: String::new(),
            total_duration_s: 0.0,
            analyzed_duration_s: 0.0,
            orig_sr: 0,
            orig_ch: 0,
            bit_rate: 0,
            orig_peak_dbfs: 0.0,
            orig_rms_dbfs: 0.0,
            clipped_pct: 0.0,
            snr_db: 0.0,
            effective_bandwidth_hz: 0,
            gain_applied_db: 0.0,
            noise_reduced: false,
            scores: CalibratedScores::default(),
            female_pct: 50.0,
            male_pct: 50.0,
            voiced_frames_total: 0,
            modal_voiced_frames: 0,
            clean_vowel_frames: 0,
            voiced_duration_s: 0.0,
            vocal_fry_pct: 0.0,
            octave_corrections_count: 0,
            has_bimodal: false,
            bimodal_d: 0.0,
            bimodal_pct1: 0.0,
            bimodal_hz1: 0.0,
            bimodal_pct2: 0.0,
            bimodal_hz2: 0.0,
            f0_median: 0.0,
            f0_mean: 0.0,
            f0_std_hz: 0.0,
            f0_std_st: 0.0,
            f0_p10: 0.0,
            f0_p25: 0.0,
            f0_p75: 0.0,
            f0_p90: 0.0,
            f0_min: 0.0,
            f0_max: 0.0,
            jitter_local_pct: 0.0,
            shimmer_local_pct: 0.0,
            f1_median: -1.0,
            f2_median: -1.0,
            f3_median: -1.0,
            f4_median: -1.0,
            delta_f_hz: -1.0,
            vtl_cm: -1.0,
            f1_open_median: -1.0,
            f2_front_median: -1.0,
            f2_p75: -1.0,
            has_h1_h2: false,
            has_h1_a3: false,
            h1_h2_median_db: 0.0,
            h1_h2_mean_db: 0.0,
            h1_a3_median_db: 0.0,
            hnr_median_db: -99.0,
            sibilant_frames: 0,
            sibilant_cog_hz: -1.0,
            sibilant_peak_hz: -1.0,
            segments: Vec::new(),
            pitch_curve: Vec::new(),
            modal_f0_values: Vec::new(),
            vowel_points: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LiveSnapshot {
    pub elapsed_s: f64,
    pub voiced_s: f64,
    pub level_rms: f64,
    pub cur_f0: f64,
    pub f0_median: f64,
    pub f1: f64,
    pub f2: f64,
    pub f3: f64,
    pub vtl_cm: f64,
    pub cur_female_pct: f64,
    pub overall_female_pct: f64,
    pub overall_male_pct: f64,
    pub voiced_count: usize,
}

impl Default for LiveSnapshot {
    fn default() -> Self {
        Self {
            elapsed_s: 0.0,
            voiced_s: 0.0,
            level_rms: 0.0,
            cur_f0: -1.0,
            f0_median: -1.0,
            f1: -1.0,
            f2: -1.0,
            f3: -1.0,
            vtl_cm: -1.0,
            cur_female_pct: -1.0,
            overall_female_pct: 50.0,
            overall_male_pct: 50.0,
            voiced_count: 0,
        }
    }
}

pub struct YinOutput {
    pub f0: Vec<f64>,
    pub ap: Vec<f64>,
    pub hnr: Vec<f64>,
    pub rms: Vec<f64>,
    pub zcr: Vec<f64>,
}

/// YIN + CMNDF pitch tracker with rising-shoulder guard, F3/F4 valley floor guard,
/// 1.5x/2.0x subharmonic guards, parabolic refinement, and Pearson HNR.
pub fn yin_pitch_track(
    x: &[f64],
    sr: u32,
    hop: usize,
    w_len: usize,
    tau_min: usize,
    tau_max: usize,
    n_frames: usize,
) -> YinOutput {
    let mut out_f0 = vec![-1.0f64; n_frames];
    let mut out_ap = vec![1.0f64; n_frames];
    let mut out_hnr = vec![-10.0f64; n_frames];
    let mut out_rms = vec![0.0f64; n_frames];
    let mut out_zcr = vec![0.0f64; n_frames];
    let n_samples = x.len();
    if n_frames == 0
        || sr == 0
        || tau_max == 0
        || w_len == 0
        || tau_min == 0
        || tau_min > tau_max
        || w_len.checked_add(tau_max).is_none_or(|need| need >= n_samples)
    {
        return YinOutput {
            f0: out_f0,
            ap: out_ap,
            hnr: out_hnr,
            rms: out_rms,
            zcr: out_zcr,
        };
    }

    let mut d = vec![0.0f64; tau_max + 1];
    let mut cmndf = vec![1.0f64; tau_max + 1];

    for f in 0..n_frames {
        let valid_end = f
            .checked_mul(hop)
            .and_then(|st| st.checked_add(w_len).and_then(|e| e.checked_add(tau_max)))
            .is_some_and(|end| end < n_samples);
        if !valid_end {
            out_f0[f] = -1.0;
            out_ap[f] = 1.0;
            out_hnr[f] = 0.0;
            out_rms[f] = 0.0;
            out_zcr[f] = 0.0;
            continue;
        }
        let start = f * hop;
        let mut sum_sq = 0.0f64;
        let mut zc = 0usize;
        for j in 0..w_len {
            let v = x[start + j];
            sum_sq += v * v;
            if j > 0 && ((v >= 0.0) != (x[start + j - 1] >= 0.0)) {
                zc += 1;
            }
        }
        let rms = (sum_sq / (w_len as f64)).sqrt();
        let zcr = (zc as f64) / (w_len as f64);
        out_rms[f] = if rms.is_finite() { rms } else { 0.0 };
        out_zcr[f] = zcr;

        if !rms.is_finite()
            || rms < 0.004
            || x[start..start + w_len + tau_max].iter().any(|v| !v.is_finite())
        {
            out_f0[f] = -1.0;
            out_ap[f] = 1.0;
            out_hnr[f] = -10.0;
            continue;
        }

        d[0] = 0.0;
        let base = &x[start..start + w_len];
        let mut overflowed = false;
        for tau in 1..=tau_max {
            let lagged = &x[start + tau..start + tau + w_len];
            let mut s = 0.0f64;
            for j in 0..w_len {
                let diff = base[j] - lagged[j];
                s += diff * diff;
            }
            if !s.is_finite() {
                overflowed = true;
                break;
            }
            d[tau] = s;
        }
        if overflowed {
            out_f0[f] = -1.0;
            out_ap[f] = 1.0;
            out_hnr[f] = -10.0;
            continue;
        }

        cmndf[0] = 1.0;
        let mut rsum = 0.0f64;
        for tau in 1..=tau_max {
            rsum += d[tau];
            if !rsum.is_finite() {
                overflowed = true;
                break;
            }
            cmndf[tau] = if rsum > 1e-18 {
                let c = d[tau] * (tau as f64) / rsum;
                if c.is_finite() { c } else { 1.0 }
            } else {
                1.0
            };
        }
        if overflowed {
            out_f0[f] = -1.0;
            out_ap[f] = 1.0;
            out_hnr[f] = -10.0;
            continue;
        }

        let mut tau_est: Option<usize> = None;
        let mut tau = tau_min;
        while tau <= tau_max {
            if cmndf[tau] < 0.15 {
                if tau >= 1
                    && cmndf[tau] > cmndf[tau - 1]
                    && (tau == tau_max || cmndf[tau] <= cmndf[tau + 1])
                {
                    tau += 1;
                    continue;
                }
                while tau < tau_max && cmndf[tau + 1] < cmndf[tau] {
                    tau += 1;
                }
                let valley_lim = (tau + (tau / 5) + 3).min(tau_max);
                for k in (tau + 1)..=valley_lim {
                    if cmndf[k] < cmndf[tau] {
                        tau = k;
                    }
                }
                while tau < tau_max && cmndf[tau + 1] < cmndf[tau] {
                    tau += 1;
                }
                tau_est = Some(tau);
                break;
            }
            tau += 1;
        }

        let mut tau_e = match tau_est {
            Some(t) => t,
            None => {
                let mut best_tau = tau_min;
                for t in (tau_min + 1)..=tau_max {
                    if cmndf[t] < cmndf[best_tau] {
                        best_tau = t;
                    }
                }
                if cmndf[best_tau] < 0.25 {
                    best_tau
                } else {
                    out_f0[f] = -1.0;
                    out_ap[f] = cmndf[best_tau];
                    out_hnr[f] = -10.0;
                    continue;
                }
            }
        };

        let t15 = (tau_e * 3).div_ceil(2);
        if tau_e > 0 && tau_e < 75 && t15 + 2 <= tau_max && cmndf[tau_e] > 0.04 {
            let mut best15 = t15;
            for k in t15.saturating_sub(2)..=(t15 + 2) {
                if k >= tau_min && k <= tau_max && cmndf[k] < cmndf[best15] {
                    best15 = k;
                }
            }
            if cmndf[best15] < 0.04 && cmndf[best15] < 0.40 * cmndf[tau_e] {
                while best15 < tau_max && cmndf[best15 + 1] < cmndf[best15] {
                    best15 += 1;
                }
                tau_e = best15;
            }
        }

        let t20 = tau_e * 2;
        if tau_e > 0 && t20 + 2 <= tau_max && cmndf[tau_e] > 0.10 {
            let mut best20 = t20;
            for k in t20.saturating_sub(2)..=(t20 + 2) {
                if k >= tau_min && k <= tau_max && cmndf[k] < cmndf[best20] {
                    best20 = k;
                }
            }
            if cmndf[best20] < 0.045 && cmndf[best20] < 0.35 * cmndf[tau_e] {
                while best20 < tau_max && cmndf[best20 + 1] < cmndf[best20] {
                    best20 += 1;
                }
                tau_e = best20;
            }
        }

        let ap = cmndf[tau_e];
        let mut tau_refined = tau_e as f64;
        if tau_e >= 1 && tau_e < tau_max {
            let y0 = cmndf[tau_e - 1];
            let y1 = cmndf[tau_e];
            let y2 = cmndf[tau_e + 1];
            let curv = y0 + y2 - 2.0 * y1;
            if curv > 1e-12 {
                let delta = (y0 - y2) / (2.0 * curv);
                if delta.abs() < 1.0 {
                    tau_refined += delta;
                }
            }
        }

        let i_tau = tau_refined.floor() as usize;
        let frac_t = tau_refined - (i_tau as f64);
        let mut m1 = 0.0f64;
        let mut m2 = 0.0f64;
        for j in 0..w_len {
            let j2 = start + j + i_tau;
            let j2n = if j2 + 1 < n_samples { j2 + 1 } else { j2 };
            m1 += x[start + j];
            m2 += x[j2] * (1.0 - frac_t) + x[j2n] * frac_t;
        }
        m1 /= w_len as f64;
        m2 /= w_len as f64;

        let mut e0 = 0.0f64;
        let mut et = 0.0f64;
        let mut cross = 0.0f64;
        for j in 0..w_len {
            let j2 = start + j + i_tau;
            let j2n = if j2 + 1 < n_samples { j2 + 1 } else { j2 };
            let v1 = x[start + j] - m1;
            let v2 = (x[j2] * (1.0 - frac_t) + x[j2n] * frac_t) - m2;
            e0 += v1 * v1;
            et += v2 * v2;
            cross += v1 * v2;
        }
        let denom_r = (e0 * et).sqrt();
        let r_val = if denom_r > 1e-12 { cross / denom_r } else { 0.0 };
        let hnr = if r_val >= 0.9999 {
            40.0
        } else if r_val > 0.0909 {
            10.0 * (r_val / (1.0 - r_val)).log10()
        } else {
            -10.0
        };

        out_f0[f] = (sr as f64) / tau_refined;
        out_ap[f] = ap;
        out_hnr[f] = hnr;
    }

    YinOutput {
        f0: out_f0,
        ap: out_ap,
        hnr: out_hnr,
        rms: out_rms,
        zcr: out_zcr,
    }
}

#[inline]
fn goertzel_power_prewin(seg_w: &[f64], sr: u32, freq: f64) -> f64 {
    if freq <= 20.0 || freq >= 0.49 * (sr as f64) {
        return 0.0;
    }
    let omega = 2.0 * PI * freq / (sr as f64);
    let two_cos = 2.0 * omega.cos();
    let mut s1 = 0.0f64;
    let mut s2 = 0.0f64;
    for &sample in seg_w {
        let s0 = sample + two_cos * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let p = s1 * s1 + s2 * s2 - two_cos * s1 * s2;
    if p > 0.0 && p.is_finite() {
        p
    } else {
        0.0
    }
}

fn local_harmonic_peak_prewin(seg_w: &[f64], inv_half_wsum: f64, sr: u32, f_center: f64) -> f64 {
    let mut best_p = 0.0f64;
    for k in -4..=4 {
        let p = goertzel_power_prewin(seg_w, sr, f_center + (k as f64) * 2.5);
        if p > best_p {
            best_p = p;
        }
    }
    if best_p > 0.0 {
        best_p.sqrt() * inv_half_wsum
    } else {
        0.0
    }
}

#[allow(clippy::too_many_arguments)]
fn dft_harmonics_batch(
    x: &[f64],
    sr: u32,
    frame_starts: &[usize],
    f0s: &[f64],
    win_len: usize,
    f3_hints: Option<&[f64]>,
    mut out_h05: Option<&mut [f64]>,
    mut out_h1: Option<&mut [f64]>,
    mut out_h2: Option<&mut [f64]>,
    mut out_a3: Option<&mut [f64]>,
) {
    let n_frames = frame_starts.len();
    if n_frames == 0 || win_len < 2 {
        return;
    }
    let mut hann = vec![0.0f64; win_len];
    let mut seg_w = vec![0.0f64; win_len];
    let mut w_sum = 0.0f64;
    for (n, h) in hann.iter_mut().enumerate() {
        let v = 0.5 * (1.0 - (2.0 * PI * (n as f64) / ((win_len - 1) as f64)).cos());
        *h = v;
        w_sum += v;
    }
    let inv_half_wsum = if w_sum > 1e-12 { 1.0 / (w_sum * 0.5) } else { 0.0 };

    for i in 0..n_frames {
        let s = frame_starts[i];
        let f0 = f0s[i];
        if s + win_len > x.len() || f0 <= 30.0 || inv_half_wsum <= 0.0 {
            if let Some(ref mut a) = out_h05 {
                a[i] = 0.0;
            }
            if let Some(ref mut a) = out_h1 {
                a[i] = 0.0;
            }
            if let Some(ref mut a) = out_h2 {
                a[i] = 0.0;
            }
            if let Some(ref mut a) = out_a3 {
                a[i] = 0.0;
            }
            continue;
        }
        let seg = &x[s..s + win_len];
        for n in 0..win_len {
            seg_w[n] = seg[n] * hann[n];
        }
        if let Some(ref mut a) = out_h05 {
            a[i] = local_harmonic_peak_prewin(&seg_w, inv_half_wsum, sr, 0.5 * f0);
        }
        if let Some(ref mut a) = out_h1 {
            a[i] = local_harmonic_peak_prewin(&seg_w, inv_half_wsum, sr, f0);
        }
        if let Some(ref mut a) = out_h2 {
            a[i] = local_harmonic_peak_prewin(&seg_w, inv_half_wsum, sr, 2.0 * f0);
        }
        if let Some(ref mut a) = out_a3 {
            let mut f3_c = f3_hints.map(|h| h[i]).unwrap_or(2750.0);
            if !(1800.0..=3600.0).contains(&f3_c) {
                f3_c = 2750.0;
            }
            let mut best_a3_p = 0.0f64;
            let nyq_lim = 0.49 * (sr as f64);
            let mut f = f3_c - 240.0;
            while f <= f3_c + 240.0 + 1e-6 {
                if f > 0.0 && f < nyq_lim {
                    let p = goertzel_power_prewin(&seg_w, sr, f);
                    if p > best_a3_p {
                        best_a3_p = p;
                    }
                }
                f += 30.0;
            }
            a[i] = if best_a3_p > 0.0 {
                best_a3_p.sqrt() * inv_half_wsum
            } else {
                0.0
            };
        }
    }
}

fn lpc_autocorr_batch(
    x: &[f64],
    frame_starts: &[usize],
    win_len: usize,
    order: usize,
    preemph: f64,
) -> (Vec<f64>, Vec<bool>) {
    let n_frames = frame_starts.len();
    let stride = order + 1;
    let mut out_coeffs = vec![0.0f64; n_frames * stride];
    let mut out_valid = vec![false; n_frames];
    if n_frames == 0 || win_len < 2 || order == 0 {
        return (out_coeffs, out_valid);
    }

    let mut hann = vec![0.0f64; win_len];
    for (n, h) in hann.iter_mut().enumerate() {
        *h = 0.5 * (1.0 - (2.0 * PI * (n as f64) / ((win_len - 1) as f64)).cos());
    }
    let mut seg = vec![0.0f64; win_len];
    let mut r = vec![0.0f64; order + 1];
    let mut a = vec![0.0f64; order + 1];
    let mut new_a = vec![0.0f64; order + 1];

    for f in 0..n_frames {
        let s = frame_starts[f];
        if s + win_len + 1 >= x.len() {
            continue;
        }
        for n in 0..win_len {
            seg[n] = (x[s + n + 1] - preemph * x[s + n]) * hann[n];
        }
        for lag in 0..=order {
            let mut acc = 0.0f64;
            for n in 0..(win_len - lag) {
                acc += seg[n] * seg[n + lag];
            }
            r[lag] = acc;
        }
        let mut e = r[0];
        if e <= 1e-15 {
            continue;
        }
        a[0] = 1.0;
        for item in a.iter_mut().skip(1) {
            *item = 0.0;
        }
        let mut ok = true;
        for i in 1..=order {
            let mut acc = r[i];
            for j in 1..i {
                acc += a[j] * r[i - j];
            }
            let k = -acc / e;
            if k.abs() >= 0.999_999 || !k.is_finite() {
                ok = false;
                break;
            }
            new_a[0] = 1.0;
            for j in 1..i {
                new_a[j] = a[j] + k * a[i - j];
            }
            new_a[i] = k;
            a[..=i].copy_from_slice(&new_a[..=i]);
            e *= 1.0 - k * k;
            if e <= 1e-15 {
                ok = false;
                break;
            }
        }
        if ok {
            out_valid[f] = true;
            out_coeffs[f * stride..(f + 1) * stride].copy_from_slice(&a);
        }
    }

    (out_coeffs, out_valid)
}

fn spectrum_band_powers_prewin(
    x: &[f64],
    sr: u32,
    start: usize,
    hann: &[f64],
    seg_w: &mut [f64],
    freqs: &[f64],
    out: &mut [f64],
) {
    let win_len = hann.len();
    if start + win_len > x.len() || win_len < 2 || seg_w.len() < win_len {
        out.fill(0.0);
        return;
    }
    for n in 0..win_len {
        seg_w[n] = x[start + n] * hann[n];
    }
    let sw = &seg_w[..win_len];
    for (i, &freq) in freqs.iter().enumerate() {
        out[i] = goertzel_power_prewin(sw, sr, freq);
    }
}

fn extract_pole_formants(coeffs: &[f64], order: usize, sr: u32, max_freq: f64) -> ([f64; 16], usize) {
    let mut poles = [0.0f64; 16];
    if order == 0 || order > 16 || coeffs.len() <= order {
        return (poles, 0);
    }
    let mut roots = [Cplx { re: 0.0, im: 0.0 }; 16];
    for (k, r) in roots.iter_mut().enumerate().take(order) {
        let ang = 2.0 * PI * ((k as f64) + 0.17) / (order as f64);
        *r = Cplx {
            re: 0.75 * ang.cos(),
            im: 0.75 * ang.sin(),
        };
    }

    for _ in 0..75 {
        let mut max_step = 0.0f64;
        for i in 0..order {
            let ri = roots[i];
            let mut val = Cplx { re: coeffs[0], im: 0.0 };
            for &c in &coeffs[1..=order] {
                val = val.mul(ri);
                val.re += c;
            }
            let mut prod = Cplx { re: 1.0, im: 0.0 };
            for (j, &rj) in roots.iter().enumerate().take(order) {
                if i != j {
                    let mut diff = ri.sub(rj);
                    if diff.abs() < 1e-12 {
                        diff = Cplx { re: 1e-12, im: 0.0 };
                    }
                    prod = prod.mul(diff);
                }
            }
            let step = val.div(prod);
            let nr = ri.sub(step);
            if !nr.re.is_finite() || !nr.im.is_finite() {
                roots[i] = ri;
                continue;
            }
            roots[i] = nr;
            let sm = step.abs();
            if sm > max_step {
                max_step = sm;
            }
        }
        if max_step < 1e-9 {
            break;
        }
    }

    let mut n_poles = 0usize;
    for &z in roots.iter().take(order) {
        if z.im > 1e-6 {
            let mag = z.abs();
            if mag > 0.0 && mag < 1.0 {
                let freq = z.im.atan2(z.re) * (sr as f64) / (2.0 * PI);
                let bw = -((sr as f64) / PI) * mag.ln();
                if freq > 180.0 && freq < max_freq && bw < 600.0 && n_poles < 16 {
                    poles[n_poles] = freq;
                    n_poles += 1;
                }
            }
        }
    }
    sort_f64_asc(&mut poles[..n_poles]);
    (poles, n_poles)
}

fn lpc_inv_gain_sq(coeffs: &[f64], order: usize, sr: u32, freq: f64) -> f64 {
    if order == 0 || sr == 0 || coeffs.len() <= order {
        return 1.0;
    }
    let w = 2.0 * PI * freq / (sr as f64);
    let mut re = coeffs[0];
    let mut im = 0.0f64;
    for (k, &ck) in coeffs.iter().enumerate().take(order + 1).skip(1) {
        let ang = w * (k as f64);
        re += ck * ang.cos();
        im -= ck * ang.sin();
    }
    let d = re * re + im * im;
    if d > 1e-18 && d.is_finite() {
        d
    } else {
        1e-18
    }
}

#[allow(clippy::too_many_arguments)]
fn assign_band_formants_ex(
    c_ref: Option<&[f64]>,
    order_ref: usize,
    sr_ref: u32,
    p10: &[f64],
    p12: &[f64],
    f0_hint: f64,
) -> (f64, f64, f64, f64) {
    let poles = if p10.len() >= 3 { p10 } else { p12 };
    let np = poles.len();
    let has_cref = c_ref.is_some() && order_ref > 0 && sr_ref > 0 && (p10.len() >= 3 || sr_ref >= 14000);
    let mut f1 = -1.0f64;
    let mut f2 = -1.0f64;
    let mut f3 = -1.0f64;
    let mut f4 = -1.0f64;

    let mut f1_lo = 220.0f64;
    if f0_hint > 0.0 && 0.90 * f0_hint > f1_lo {
        f1_lo = (0.90 * f0_hint).min(340.0);
    }

    let mut start_idx = 0usize;
    if np >= 3
        && f0_hint >= 160.0
        && poles[0] <= 1.33 * f0_hint
        && poles[0] <= 375.0
        && (420.0..=1080.0).contains(&poles[1])
    {
        let has_mid_f2 = poles[2] > poles[1] + 200.0 && (1050.0..=2580.0).contains(&poles[2]);
        let mut strong_open_f1 = false;
        if !has_mid_f2 && has_cref && poles[1] >= 560.0 && poles[2] >= 2200.0 {
            if let Some(cr) = c_ref {
                let d0 = lpc_inv_gain_sq(cr, order_ref, sr_ref, poles[0]);
                let d1 = lpc_inv_gain_sq(cr, order_ref, sr_ref, poles[1]);
                if (d0 / d1) >= 0.35 {
                    strong_open_f1 = true;
                }
            }
        }
        if has_mid_f2 || strong_open_f1 {
            start_idx = 1;
        }
    }

    if start_idx == 0
        && np >= 4
        && f0_hint >= 220.0
        && poles[0] <= 1.75 * f0_hint
        && poles[0] < 500.0
        && (620.0..=1080.0).contains(&poles[1])
        && poles[2] > poles[1] + 220.0
        && (1150.0..=2650.0).contains(&poles[2])
        && poles[3] > poles[2] + 220.0
        && (2500.0..=3680.0).contains(&poles[3])
    {
        start_idx = 1;
    }

    if np > start_idx {
        let mut f1_idx: Option<usize> = None;
        for (i, &p) in poles.iter().enumerate().skip(start_idx) {
            if p >= f1_lo && p <= 1100.0 {
                f1 = p;
                f1_idx = Some(i);
                break;
            }
        }

        let mut f2_start = f1_idx.map(|i| i + 1).unwrap_or(start_idx);
        let has_f2_f3_above = if let Some(i1) = f1_idx {
            i1 + 3 < np
                && (1350.0..=2650.0).contains(&poles[i1 + 2])
                && poles[i1 + 3] > poles[i1 + 2] + 220.0
                && (2500.0..=3680.0).contains(&poles[i1 + 3])
        } else {
            false
        };

        if let Some(i1) = f1_idx {
            if f0_hint >= 220.0
                && i1 + 2 < np
                && ((f1 - 2.0 * f0_hint).abs() <= 0.18 * f0_hint
                    || (has_f2_f3_above && f1 >= 1.55 * f0_hint && f1 <= 2.35 * f0_hint))
                && (620.0..=1020.0).contains(&poles[i1 + 1])
                && (poles[i1 + 1] - f1) <= 1.25 * f0_hint
                && (1200.0..=2650.0).contains(&poles[i1 + 2])
            {
                let (w_a, w_b) = if let (true, Some(cr)) = (has_cref, c_ref) {
                    (
                        1.0 / lpc_inv_gain_sq(cr, order_ref, sr_ref, f1).sqrt(),
                        1.0 / lpc_inv_gain_sq(cr, order_ref, sr_ref, poles[i1 + 1]).sqrt(),
                    )
                } else {
                    (1.0, 1.0)
                };
                f1 = (w_a * f1 + w_b * poles[i1 + 1]) / (w_a + w_b);
                f2_start = i1 + 2;
            } else if f1 > 0.0 && f0_hint >= 215.0 && f1 < 1.12 * f0_hint && f1 < 320.0 {
                let floor_close = 0.5 * f1 + 0.5 * (1.28 * f0_hint).min(335.0);
                if floor_close > f1 {
                    f1 = floor_close;
                }
            }
        }

        let f1b = if f1 > 0.0 { f1 } else { 0.0 };
        for &p in poles.iter().skip(f2_start) {
            if p > f1b + 150.0 && (700.0..=3100.0).contains(&p) {
                f2 = p;
                break;
            }
        }
        let f2b = if f2 > 0.0 {
            f2
        } else if f1 > 0.0 {
            f1
        } else {
            0.0
        };
        for &p in poles.iter().skip(f2_start) {
            if p > f2b + 200.0 && (1900.0..=3650.0).contains(&p) {
                f3 = p;
                break;
            }
        }
        let f3b = if f3 > 0.0 {
            f3
        } else if f2 > 0.0 {
            f2
        } else {
            0.0
        };
        for &p in poles.iter().skip(f2_start) {
            if p > f3b + 250.0 && (3150.0..=4750.0).contains(&p) {
                f4 = p;
                break;
            }
        }
    }

    if !p12.is_empty() {
        let f4_floor = (if f3 > 0.0 {
            f3
        } else if f2 > 0.0 {
            f2
        } else {
            2900.0
        } + 250.0)
            .max(3150.0);
        let mut first_hi = -1.0f64;
        let mut nearest = -1.0f64;
        let mut best_dist = 1e9f64;
        for &p in p12 {
            if p >= f4_floor && p <= 4750.0 {
                if first_hi < 0.0 {
                    first_hi = p;
                }
                if f4 > 0.0 {
                    let d = (p - f4).abs();
                    if d < best_dist {
                        best_dist = d;
                        nearest = p;
                    }
                }
            }
        }
        if f4 < 0.0 && first_hi > 0.0 {
            f4 = first_hi;
        } else if f4 > 3650.0 && nearest > 0.0 && best_dist < 420.0 && nearest > f4 {
            f4 = nearest;
        }
    }

    (f1, f2, f3, f4)
}

fn h1_h2_formant_corr_db(f0: f64, f1: f64, f2: f64) -> f64 {
    if f0 <= 50.0 || f1 <= 150.0 {
        return 0.0;
    }
    let mut corr = 0.0f64;
    let forms = [f1, f2];
    let bws = [
        80.0 + 0.05 * f1,
        90.0 + 0.06 * (if f2 > 0.0 { f2 } else { 1500.0 }),
    ];
    let nf = if f2 > f1 + 150.0 { 2 } else { 1 };
    for i in 0..nf {
        let fi = forms[i];
        let bi = bws[i];
        let num_base = fi * fi + 0.25 * bi * bi;
        let num = num_base * num_base;
        let d1_base = fi * fi - f0 * f0;
        let d1 = d1_base * d1_base + f0 * f0 * bi * bi;
        let f2h = 2.0 * f0;
        let d2_base = fi * fi - f2h * f2h;
        let d2 = d2_base * d2_base + f2h * f2h * bi * bi;
        if d1 > 1e-12 && d2 > 1e-12 {
            let l1 = 10.0 * (num / d1).log10();
            let l2 = 10.0 * (num / d2).log10();
            corr += l1 - l2;
        }
    }
    clamp_f64(corr, -10.0, 13.0)
}

fn upper_quartile_f1(f1_sorted: &[f64]) -> f64 {
    let n = f1_sorted.len();
    if n == 0 {
        return -1.0;
    }
    if n < 4 {
        return percentile_sorted(f1_sorted, 0.78);
    }
    let i0 = (0.75 * ((n - 1) as f64)).floor() as usize;
    let mut i1 = if n >= 20 {
        (0.97 * ((n - 1) as f64)).floor() as usize
    } else {
        n - 1
    };
    if i1 < i0 {
        i1 = i0;
    }
    let mut sum = 0.0f64;
    let mut cnt = 0usize;
    for &v in &f1_sorted[i0..=i1] {
        sum += v;
        cnt += 1;
    }
    if cnt > 0 {
        sum / (cnt as f64)
    } else {
        f1_sorted[i0]
    }
}

pub fn estimate_bandwidth(x44: Option<&[f64]>, x16: &[f64], orig_sr: u32) -> i32 {
    let (use_44, sig) = match x44 {
        Some(s) if s.len() > 1764 => (true, s),
        _ => (false, x16),
    };
    let n_sig = sig.len();
    let sr_sig = if use_44 { 44100.0 } else { 16000.0 };
    let win_s = if use_44 { 1764usize } else { 640usize };
    let hop = win_s / 2;

    if n_sig <= win_s {
        return ((orig_sr / 2) as i32).min(20000);
    }

    struct Cand {
        rms: f64,
        t: f64,
        zcr: f64,
    }
    let mut cands = Vec::with_capacity((n_sig - win_s) / hop + 1);
    let mut s = 0usize;
    while s < n_sig - win_s {
        let mut ss = 0.0f64;
        let mut zc = 0usize;
        for j in 0..win_s {
            let v = sig[s + j];
            ss += v * v;
            if j > 0 && ((v >= 0.0) != (sig[s + j - 1] >= 0.0)) {
                zc += 1;
            }
        }
        let rms = (ss / (win_s as f64)).sqrt();
        let zcr = (zc as f64) / (win_s as f64);
        if rms > 0.002 {
            cands.push(Cand {
                rms,
                zcr,
                t: (s as f64) / sr_sig,
            });
        }
        s += hop;
    }

    let mut chosen_t: Vec<f64> = Vec::with_capacity(12);
    for _ in 0..6 {
        let mut best_i: Option<usize> = None;
        for (i, c) in cands.iter().enumerate() {
            if c.rms <= 0.025 {
                continue;
            }
            if chosen_t.iter().any(|&ct| (c.t - ct).abs() < 0.22) {
                continue;
            }
            if best_i.is_none_or(|bi| c.rms > cands[bi].rms) {
                best_i = Some(i);
            }
        }
        if let Some(bi) = best_i {
            chosen_t.push(cands[bi].t);
        } else {
            break;
        }
    }

    for _ in 0..6 {
        if chosen_t.len() >= 12 {
            break;
        }
        let mut best_i: Option<usize> = None;
        for (i, c) in cands.iter().enumerate() {
            if c.zcr <= 0.14 || c.rms <= 0.003 {
                continue;
            }
            if chosen_t.iter().any(|&ct| (c.t - ct).abs() < 0.08) {
                continue;
            }
            if best_i.is_none_or(|bi| c.zcr * c.rms > cands[bi].zcr * cands[bi].rms) {
                best_i = Some(i);
            }
        }
        if let Some(bi) = best_i {
            chosen_t.push(cands[bi].t);
        } else {
            break;
        }
    }

    let mut quiet_t: Vec<f64> = Vec::with_capacity(4);
    let max_cand_rms = cands.iter().map(|c| c.rms).fold(0.0f64, f64::max);
    for _ in 0..4 {
        let mut best_q: Option<usize> = None;
        for (i, c) in cands.iter().enumerate() {
            if c.zcr > 0.22 {
                continue;
            }
            if c.rms > 0.016 && c.rms > 0.20 * max_cand_rms {
                continue;
            }
            if quiet_t.iter().any(|&qt| (c.t - qt).abs() < 0.15) {
                continue;
            }
            if best_q.is_none_or(|bq| c.rms < cands[bq].rms) {
                best_q = Some(i);
            }
        }
        if let Some(bq) = best_q {
            quiet_t.push(cands[bq].t);
        } else {
            break;
        }
    }

    if chosen_t.is_empty() {
        return ((orig_sr / 2) as i32).min(20000);
    }

    let win44 = (0.035 * 44100.0) as usize; // 1543
    let Some(x44_s) = x44.filter(|s| s.len() >= win44) else {
        return ((orig_sr / 2) as i32).min(8000);
    };

    let mut freqs = [0.0f64; 40];
    for (i, f) in freqs.iter_mut().enumerate() {
        *f = 500.0 * ((i + 1) as f64);
    }
    let mut hann44 = vec![0.0f64; win44];
    for (n, h) in hann44.iter_mut().enumerate() {
        *h = 0.5 * (1.0 - (2.0 * PI * (n as f64) / ((win44 - 1) as f64)).cos());
    }
    let mut seg_w = vec![0.0f64; win44];
    let mut band_max = [0.0f64; 40];
    let mut noise_floor = [0.0f64; 40];
    let mut pw = [0.0f64; 40];

    for &ct in &chosen_t {
        let s44 = (ct * 44100.0) as usize;
        if s44 + win44 <= x44_s.len() {
            spectrum_band_powers_prewin(x44_s, 44100, s44, &hann44, &mut seg_w, &freqs, &mut pw);
            for i in 0..40 {
                if pw[i] > band_max[i] {
                    band_max[i] = pw[i];
                }
            }
        }
    }
    let mut has_quiet_spec = false;
    for &qt in &quiet_t {
        let s44 = (qt * 44100.0) as usize;
        if s44 + win44 <= x44_s.len() {
            spectrum_band_powers_prewin(x44_s, 44100, s44, &hann44, &mut seg_w, &freqs, &mut pw);
            has_quiet_spec = true;
            for i in 0..40 {
                if pw[i] > noise_floor[i] {
                    noise_floor[i] = pw[i];
                }
            }
        }
    }

    let mx = band_max.iter().copied().fold(1e-18f64, f64::max);
    let peak_db = 10.0 * mx.log10();
    let mut band_ok = [false; 40];
    for i in 0..40 {
        let db = 10.0 * band_max[i].max(1e-18).log10();
        band_ok[i] = mx > 1e-18
            && band_max[i] > 1e-18
            && db >= peak_db - 50.0
            && (!has_quiet_spec || band_max[i] > noise_floor[i] * 4.0);
    }

    let mut eff_f = 3000i32;
    for i in 0..40 {
        if !band_ok[i] {
            continue;
        }
        if freqs[i] <= 6000.0 {
            eff_f = freqs[i] as i32;
        } else {
            let nbr = (i > 0 && band_ok[i - 1]) as i32
                + (band_ok[i] as i32)
                + (i + 1 < 40 && band_ok[i + 1]) as i32;
            if nbr >= 2 {
                eff_f = freqs[i] as i32;
            }
        }
    }
    if eff_f < 3400 {
        eff_f = 3400;
    }
    let nyq = (orig_sr / 2) as i32;
    eff_f.min(nyq)
}

#[allow(clippy::too_many_arguments)]
pub fn compute_calibrated_scores(
    voiced_count: usize,
    modal_count: usize,
    clean_count: usize,
    snr_db: f64,
    eff_bw_hz: i32,
    clipped_pct: f64,
    f0_med: f64,
    f0_p10: f64,
    f3_med: f64,
    f4_med: f64,
    vtl_med: f64,
    f1_open_med: f64,
    f2_p75: f64,
    has_h1_h2: bool,
    h1_h2_med: f64,
    sib_count: usize,
    sib_cog_med: f64,
) -> CalibratedScores {
    let snr_factor = clamp_f64((snr_db - 4.0) / 14.0, 0.45, 1.0);
    let sample_factor = clamp_f64((modal_count as f64) / 40.0, 0.45, 1.0);

    // Pillar 0: Pitch F0
    let s_f0 = 12.0 * (f0_med.max(40.0) / 160.0).log2();
    let s_p10 = 12.0 * (f0_p10.max(40.0) / 140.0).log2();
    let z_f0 = clamp_f64(0.78 * (s_f0 / 1.45) + 0.22 * (s_p10 / 1.60), -5.0, 5.0);
    let p_f0 = sigmoid(z_f0);
    let w1 = 0.38 * (0.7 + 0.3 * sample_factor);

    // Pillar 1: Vocal Tract (F3, F4, VTL)
    let mut vt_w_sum = 0.0f64;
    let mut vt_wz_sum = 0.0f64;
    if f3_med > 0.0 {
        vt_w_sum += 0.35;
        vt_wz_sum += 0.35 * ((f3_med - 2685.0) / 140.0);
    }
    if f4_med > 0.0 && eff_bw_hz >= 5000 {
        vt_w_sum += 0.35;
        vt_wz_sum += 0.35 * ((f4_med - 3750.0) / 190.0);
    }
    if vtl_med > 0.0 && eff_bw_hz >= 3600 {
        let w_vtl = if eff_bw_hz >= 5000 { 0.30 } else { 0.20 };
        vt_w_sum += w_vtl;
        vt_wz_sum += w_vtl * ((15.95 - vtl_med) / 0.85);
    }
    let (z_vt, p_vt, w2, has_vt) = if vt_w_sum > 0.0 && clean_count >= 5 {
        let z = clamp_f64(vt_wz_sum / vt_w_sum, -4.0, 4.0);
        let bw_vt = if eff_bw_hz >= 5000 { 1.0 } else { 0.55 };
        let w = 0.24 * clamp_f64((clean_count as f64) / 25.0, 0.4, 1.0) * bw_vt * snr_factor;
        (z, sigmoid(z), w, true)
    } else {
        (0.0, 0.5, 0.0, false)
    };

    // Pillar 2: Vowel Space (F1_open, F2_p75)
    let mut vw_w_sum = 0.0f64;
    let mut vw_wz_sum = 0.0f64;
    if f1_open_med > 0.0 {
        vw_w_sum += 0.60;
        vw_wz_sum += 0.60 * ((f1_open_med - 650.0) / 65.0);
    }
    if f2_p75 > 0.0 {
        vw_w_sum += 0.40;
        vw_wz_sum += 0.40 * ((f2_p75 - 1620.0) / 150.0);
    }
    let (z_vw, p_vw, w3, has_vw) = if vw_w_sum > 0.0 && clean_count >= 5 {
        let z = clamp_f64(vw_wz_sum / vw_w_sum, -3.5, 3.5);
        let w = 0.14 * clamp_f64((clean_count as f64) / 25.0, 0.4, 1.0) * snr_factor;
        (z, sigmoid(z), w, true)
    } else {
        (0.0, 0.5, 0.0, false)
    };

    // Pillar 3: Glottal H1*-H2*
    let (z_gl, p_gl, w4, has_gl) = if has_h1_h2 && clean_count >= 5 && eff_bw_hz >= 3400 {
        let z = clamp_f64((h1_h2_med - 3.2) / 2.8, -3.0, 3.0);
        let clip_pen = if clipped_pct > 0.5 { 0.5 } else { 1.0 };
        let bw_gl = if eff_bw_hz >= 4500 { 1.0 } else { 0.75 };
        let w = 0.12
            * clamp_f64((clean_count as f64) / 25.0, 0.4, 1.0)
            * bw_gl
            * snr_factor
            * clip_pen;
        (z, sigmoid(z), w, true)
    } else {
        (0.0, 0.5, 0.0, false)
    };

    // Pillar 4: Sibilant CoG
    let (z_sb, p_sb, w5, has_sb) = if eff_bw_hz >= 9200 && sib_cog_med > 0.0 && sib_count >= 2 {
        let z = clamp_f64((sib_cog_med - 6500.0) / 650.0, -3.0, 3.0);
        let w = 0.12 * clamp_f64((sib_count as f64) / 6.0, 0.35, 1.0) * snr_factor;
        (z, sigmoid(z), w, true)
    } else {
        (0.0, 0.5, 0.0, false)
    };

    let rw = [w1, w2, w3, w4, w5];
    let zs = [z_f0, z_vt, z_vw, z_gl, z_sb];
    let probs = [p_f0, p_vt, p_vw, p_gl, p_sb];
    let has_prob = [true, has_vt, has_vw, has_gl, has_sb];

    let wt: f64 = rw.iter().sum();
    let mut norm_weights = [0.0f64; 5];
    for i in 0..5 {
        norm_weights[i] = if wt > 0.0 {
            rw[i] / wt
        } else if i == 0 {
            1.0
        } else {
            0.0
        };
    }

    let mut p_lin = 0.0f64;
    let mut z_comb = 0.0f64;
    for i in 0..5 {
        if has_prob[i] {
            p_lin += norm_weights[i] * probs[i];
            z_comb += norm_weights[i] * zs[i];
        }
    }
    let p_final = clamp_f64(0.25 * p_lin + 0.75 * sigmoid(z_comb), 0.01, 0.99);
    let female_pct = (p_final * 1000.0).round() / 10.0;
    let male_pct = ((100.0 - female_pct) * 10.0).round() / 10.0;

    let verdict_code = if female_pct >= 75.0 {
        "v_likely_f"
    } else if female_pct <= 25.0 {
        "v_likely_m"
    } else if female_pct >= 60.0 {
        "v_leaning_f"
    } else if female_pct <= 40.0 {
        "v_leaning_m"
    } else {
        "v_ambiguous"
    };

    let margin = (female_pct - 50.0).abs();
    let conf_code = if margin >= 35.0
        && voiced_count >= 120
        && snr_db >= 10.0
        && (has_vt || has_vw)
        && clipped_pct < 2.0
        && (!has_vt || (p_f0 - p_vt).abs() < 0.50)
    {
        "c_high"
    } else if margin >= 18.0 && voiced_count >= 50 && snr_db >= 6.0 && clipped_pct < 8.0 {
        "c_mod"
    } else {
        "c_low"
    };

    CalibratedScores {
        female_pct,
        male_pct,
        verdict_code,
        conf_code,
        has_prob,
        probs,
        norm_weights,
    }
}

fn frame_diff_ratio_f64(x: &[f64], start: usize, win_len: usize) -> f64 {
    if win_len < 4 || start + win_len > x.len() {
        return 1.0;
    }
    let mut s_sq = 0.0f64;
    let mut d_sq = 0.0f64;
    for j in 0..win_len {
        let v = x[start + j];
        s_sq += v * v;
        if j > 0 {
            let dv = v - x[start + j - 1];
            d_sq += dv * dv;
        }
    }
    if s_sq <= 1e-18 {
        0.0
    } else {
        (d_sq / s_sq).sqrt()
    }
}

type RealFftPair = (Arc<dyn RealToComplex<f64>>, Arc<dyn ComplexToReal<f64>>);

fn cached_real_fft_plans(nfft: usize) -> &'static RealFftPair {
    static PLANS_512: OnceLock<RealFftPair> = OnceLock::new();
    static PLANS_1024: OnceLock<RealFftPair> = OnceLock::new();
    let cell = if nfft > 512 { &PLANS_1024 } else { &PLANS_512 };
    let target = if nfft > 512 { 1024 } else { 512 };
    cell.get_or_init(|| {
        let mut planner = RealFftPlanner::<f64>::new();
        (
            planner.plan_fft_forward(target),
            planner.plan_fft_inverse(target),
        )
    })
}

/// Fast read-only pre-check determining whether `spectral_denoise_f64` would engage on `buf`.
/// Allows `analyze_audio` to borrow clean audio via `Cow::Borrowed` with zero cloning!
fn should_spectral_denoise_f64(buf: &[f64], sr: u32) -> bool {
    let n = buf.len();
    let nfft: usize = if sr > 24000 { 1024 } else { 512 };
    let hop = nfft / 4;
    if n < nfft + hop || sr < 2000 {
        return false;
    }
    let step_f = ((sr / 50) as usize).max(64);
    let nf_rms = n / step_f;
    if nf_rms < 10 {
        return false;
    }
    let mut frm_rms = Vec::with_capacity(nf_rms);
    for f in 0..nf_rms {
        let off = f * step_f;
        let mut ss = 0.0f64;
        for &v in &buf[off..off + step_f] {
            let fv = if v.is_finite() { v } else { 0.0 };
            ss += fv * fv;
        }
        let r = (ss / (step_f as f64)).sqrt();
        frm_rms.push(if r.is_finite() { r } else { 0.0 });
    }
    sort_f64_asc(&mut frm_rms);
    let p03 = percentile_sorted(&frm_rms, 0.03);
    let p08 = percentile_sorted(&frm_rms, 0.08);
    let p90 = percentile_sorted(&frm_rms, 0.90);

    if !p90.is_finite() || p90 < 1e-6 {
        return false;
    }
    let snr_est = 20.0 * (p90.max(1e-7) / p08.max(1e-7)).log10();
    let snr_p03 = 20.0 * (p90.max(1e-7) / p03.max(1e-7)).log10();
    !(p03 < 1.5e-4 || (p90 / p08.max(1e-7)) < 1.45 || snr_est >= 27.0 || snr_p03 >= 26.5)
}

/// Conservative STFT Wiener spectral denoiser; bypasses clean or continuous speech.
pub fn spectral_denoise_f64(buf: &mut [f64], sr: u32) -> bool {
    for s in buf.iter_mut() {
        if !s.is_finite() {
            *s = 0.0;
        }
    }
    if !should_spectral_denoise_f64(buf, sr) {
        return false;
    }
    let n = buf.len();
    let nfft: usize = if sr > 24000 { 1024 } else { 512 };
    let hop = nfft / 4;
    let nbins = nfft / 2 + 1;
    let n_stft = (n - nfft) / hop + 1;
    if n_stft < 8 {
        return false;
    }

    let mut win = vec![0.0f64; nfft];
    for (i, w) in win.iter_mut().enumerate() {
        let h = 0.5 * (1.0 - (2.0 * PI * (i as f64) / (nfft as f64)).cos());
        *w = h.max(0.0).sqrt();
    }

    let mut frm_e = vec![0.0f64; n_stft];
    for (t, slot) in frm_e.iter_mut().enumerate() {
        let off = t * hop;
        let mut e = 0.0f64;
        for j in 0..nfft {
            let v = buf[off + j] * win[j];
            e += v * v;
        }
        *slot = e;
    }
    let mut frm_e_sort = frm_e.clone();
    sort_f64_asc(&mut frm_e_sort);
    let mut p10_idx = (0.10 * ((n_stft - 1) as f64)) as usize;
    if p10_idx < 2 && n_stft >= 3 {
        p10_idx = 2;
    }
    let eth_noise = frm_e_sort[p10_idx];

    let (r2c, c2r) = cached_real_fft_plans(nfft);
    let mut time_in = vec![0.0f64; nfft];
    let mut time_out = vec![0.0f64; nfft];
    let mut spec = vec![Complex::new(0.0f64, 0.0f64); nbins];
    let mut r2c_scratch = r2c.make_scratch_vec();
    let mut c2r_scratch = c2r.make_scratch_vec();

    let mut noise_p = vec![0.0f64; nbins];
    let mut noise_cnt = 0usize;
    for (t, &fe) in frm_e.iter().enumerate() {
        if !fe.is_finite() || fe > eth_noise {
            continue;
        }
        let off = t * hop;
        for j in 0..nfft {
            time_in[j] = buf[off + j] * win[j];
        }
        let _ = r2c.process_with_scratch(&mut time_in, &mut spec, &mut r2c_scratch);
        for k in 0..nbins {
            noise_p[k] += spec[k].re * spec[k].re + spec[k].im * spec[k].im;
        }
        noise_cnt += 1;
    }
    if noise_cnt == 0 {
        return false;
    }

    let inv_nc = 1.15 / (noise_cnt as f64);
    let mut prev_clean_p = vec![0.0f64; nbins];
    for k in 0..nbins {
        noise_p[k] = (noise_p[k] * inv_nc).max(1e-18);
        prev_clean_p[k] = noise_p[k] * 0.5;
    }

    let mut gain = vec![0.0f64; nbins];
    let mut gain_sm = vec![0.0f64; nbins];
    let mut out_acc = vec![0.0f64; n];
    let mut w_sum = vec![0.0f64; n];
    let inv_nfft = 1.0 / (nfft as f64);

    const ALPHA_DD: f64 = 0.90;
    const G_MIN: f64 = 0.25;
    for t in 0..n_stft {
        let off = t * hop;
        for j in 0..nfft {
            time_in[j] = buf[off + j] * win[j];
        }
        let _ = r2c.process_with_scratch(&mut time_in, &mut spec, &mut r2c_scratch);
        for k in 0..nbins {
            let p_obs = spec[k].re * spec[k].re + spec[k].im * spec[k].im;
            let np = noise_p[k];
            let g = if p_obs.is_finite() && np.is_finite() && np > 0.0 {
                let gamma = p_obs / np;
                let xi_inst = (gamma - 1.0).max(0.0);
                let xi = ALPHA_DD * (prev_clean_p[k] / np) + (1.0 - ALPHA_DD) * xi_inst;
                if xi.is_finite() {
                    clamp_f64(xi / (1.0 + xi), G_MIN, 1.0)
                } else {
                    1.0
                }
            } else {
                G_MIN
            };
            gain[k] = g;
            let next_clean = g * g * p_obs;
            prev_clean_p[k] = if next_clean.is_finite() {
                next_clean
            } else {
                noise_p[k]
            };
        }
        gain_sm[0] = 0.8 * gain[0] + 0.2 * gain[1];
        for k in 1..(nbins - 1) {
            gain_sm[k] = 0.2 * gain[k - 1] + 0.6 * gain[k] + 0.2 * gain[k + 1];
        }
        gain_sm[nbins - 1] = 0.2 * gain[nbins - 2] + 0.8 * gain[nbins - 1];

        spec[0] = Complex::new(spec[0].re * gain_sm[0], 0.0);
        for k in 1..(nbins - 1) {
            spec[k].re *= gain_sm[k];
            spec[k].im *= gain_sm[k];
        }
        spec[nbins - 1] = Complex::new(spec[nbins - 1].re * gain_sm[nbins - 1], 0.0);
        let _ = c2r.process_with_scratch(&mut spec, &mut time_out, &mut c2r_scratch);

        for j in 0..nfft {
            out_acc[off + j] += (time_out[j] * inv_nfft) * win[j];
            w_sum[off + j] += win[j] * win[j];
        }
    }

    for i in 0..n {
        if w_sum[i] > 1e-12 {
            let v = out_acc[i] / w_sum[i];
            if v.is_finite() {
                buf[i] = v;
            }
        }
    }
    true
}

/// Optional live-recording denoiser (DC remove + 70 Hz HPF + conservative STFT Wiener).
pub fn denoise_live_pcm_f32(pcm: &mut [f32], sr: u32) -> bool {
    if pcm.len() < 2048 || sr < 8000 {
        return false;
    }
    let mut d: Vec<f64> = pcm
        .iter()
        .map(|&v| if v.is_finite() { v as f64 } else { 0.0 })
        .collect();
    let mean = d.iter().sum::<f64>() / (d.len() as f64);
    for v in &mut d {
        *v -= mean;
    }
    butterworth_hp70_f64(&mut d, sr);
    let applied = spectral_denoise_f64(&mut d, sr);
    if applied {
        for (dst, &v) in pcm.iter_mut().zip(d.iter()) {
            *dst = clamp_f64(v, -1.0, 1.0) as f32;
        }
    }
    applied
}

/// Complete 5-pillar offline voice gender & acoustic analysis pipeline.
pub fn analyze_audio(
    a: &AudioData,
    filename: &str,
    filepath: &str,
    noise_gate_mult: f64,
) -> Result<VgaResult, VgaError> {
    if a.x44.is_empty() || a.x16.len() < 600 || a.x12.is_empty() || a.x10.is_empty() {
        return Err(VgaError::AnalysisFailed("Invalid or empty audio buffers."));
    }

    let mut out = VgaResult {
        filename: if filename.is_empty() {
            "audio".to_string()
        } else {
            filename.to_string()
        },
        filepath: if filepath.is_empty() {
            "audio".to_string()
        } else {
            filepath.to_string()
        },
        format_name: a.format_name.clone(),
        codec: a.codec.clone(),
        total_duration_s: a.total_duration_s,
        analyzed_duration_s: a.analyzed_duration_s,
        orig_sr: a.orig_sr,
        orig_ch: a.orig_ch,
        bit_rate: a.bit_rate,
        orig_peak_dbfs: a.orig_peak_dbfs,
        orig_rms_dbfs: a.orig_rms_dbfs,
        clipped_pct: a.clipped_pct,
        snr_db: a.snr_db,
        gain_applied_db: a.gain_applied_db,
        noise_reduced: a.pre_denoised,
        effective_bandwidth_hz: estimate_bandwidth(Some(&a.x44), &a.x16, a.orig_sr),
        ..VgaResult::default()
    };

    let sr16 = 16000u32;
    let hop16 = 160usize;
    let w16 = 320usize;
    let tau_min = 36usize;
    let tau_max = 260usize;
    if a.x16.len() <= w16 + tau_max {
        return Err(VgaError::AnalysisFailed("Audio too short for frame analysis."));
    }
    let n_frames = (a.x16.len() - w16 - tau_max) / hop16;
    if n_frames == 0 {
        return Err(VgaError::AnalysisFailed("Audio too short for frame analysis."));
    }

    let (x16_w, x12_w, x10_w) =
        if !a.pre_denoised && should_spectral_denoise_f64(&a.x16, 16000) {
            let mut b16 = a.x16.clone();
            if spectral_denoise_f64(&mut b16, 16000) {
                let mut b12 = a.x12.clone();
                let mut b10 = a.x10.clone();
                spectral_denoise_f64(&mut b12, 12000);
                spectral_denoise_f64(&mut b10, 10000);
                out.noise_reduced = true;
                (Cow::Owned(b16), Cow::Owned(b12), Cow::Owned(b10))
            } else {
                (Cow::Borrowed(a.x16.as_slice()), Cow::Borrowed(a.x12.as_slice()), Cow::Borrowed(a.x10.as_slice()))
            }
        } else {
            (Cow::Borrowed(a.x16.as_slice()), Cow::Borrowed(a.x12.as_slice()), Cow::Borrowed(a.x10.as_slice()))
        };

    let yin = yin_pitch_track(&x16_w, sr16, hop16, w16, tau_min, tau_max, n_frames);
    let f0_raw = yin.f0;
    let ap_raw = yin.ap;
    let hnr_raw = yin.hnr;
    let rms_raw = yin.rms;
    let zcr_raw = yin.zcr;
    let mut f0_corr = f0_raw.clone();

    // Adaptive noise floor & energy gate
    let mut r_sort = rms_raw.clone();
    sort_f64_asc(&mut r_sort);
    let p95_rms = percentile_sorted(&r_sort, 0.95);
    let p10_rms = percentile_sorted(&r_sort, 0.10);
    let mut noise_rms = p10_rms;
    let mut uv_rms: Vec<f64> = Vec::with_capacity(n_frames);
    for i in 0..n_frames {
        if ap_raw[i] >= 0.25 || hnr_raw[i] < 4.0 || f0_raw[i] <= 0.0 {
            uv_rms.push(rms_raw[i]);
        }
    }
    let n_uv = uv_rms.len();
    if n_uv >= 8 {
        sort_f64_asc(&mut uv_rms);
        let p20_uv = percentile_sorted(&uv_rms, 0.20);
        if p20_uv > noise_rms {
            noise_rms = p20_uv;
        }
    }
    let max_noise_cap = if n_uv > ((0.80 * (n_frames as f64)) as usize) {
        0.65 * p95_rms
    } else {
        0.18 * p95_rms
    };
    if noise_rms > max_noise_cap {
        noise_rms = max_noise_cap;
    }

    let ng_mult = clamp_f64(noise_gate_mult, VGA_GATE_QUIET, VGA_GATE_NOISY);
    let ng_clip = ng_mult.min(1.3);
    let energy_thresh = (0.015 * ng_mult)
        .max(0.08 * p95_rms * ng_clip)
        .max(1.85 * noise_rms * ng_mult);

    let mut is_voiced = vec![false; n_frames];
    for i in 0..n_frames {
        if rms_raw[i] >= energy_thresh
            && zcr_raw[i] < 0.35
            && ap_raw[i] < 0.20
            && hnr_raw[i] >= 2.0
            && f0_raw[i] > 65.0
        {
            if f0_raw[i] < 140.0
                && i * hop16 + w16 <= x16_w.len()
                && frame_diff_ratio_f64(&x16_w, i * hop16, w16) < 0.060
            {
                continue;
            }
            is_voiced[i] = true;
        }
    }

    // Bridge 1-2 frame dropouts surrounded by valid speech
    for i in 1..n_frames.saturating_sub(1) {
        if is_voiced[i] {
            continue;
        }
        let right_v = is_voiced[i + 1] || (i + 2 < n_frames && is_voiced[i + 2]);
        if is_voiced[i - 1]
            && right_v
            && rms_raw[i] >= 0.65 * energy_thresh
            && zcr_raw[i] < 0.40
            && ap_raw[i] < 0.28
            && hnr_raw[i] >= 0.5
            && f0_raw[i] > 65.0
        {
            if f0_raw[i] < 140.0
                && i * hop16 + w16 <= x16_w.len()
                && frame_diff_ratio_f64(&x16_w, i * hop16, w16) < 0.060
            {
                continue;
            }
            is_voiced[i] = true;
        }
    }

    // Reject <30ms islands
    let mut i = 0usize;
    while i < n_frames {
        if !is_voiced[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n_frames && is_voiced[j] {
            j += 1;
        }
        if j - i < 3 {
            for slot in &mut is_voiced[i..j] {
                *slot = false;
            }
        }
        i = j;
    }

    let voiced_idx: Vec<usize> = (0..n_frames).filter(|&k| is_voiced[k]).collect();
    let n_voiced = voiced_idx.len();
    if n_voiced < 5 {
        return Err(VgaError::InsufficientVoicedSpeech {
            voiced_frames: n_voiced,
        });
    }

    // Subharmonic & Octave-Doubling Guard
    let mut v_idx40 = Vec::with_capacity(n_voiced);
    let mut v_starts = Vec::with_capacity(n_voiced);
    let mut v_f0s = Vec::with_capacity(n_voiced);
    for &idx in &voiced_idx {
        if idx * hop16 + 640 <= x16_w.len() {
            v_idx40.push(idx);
            v_starts.push(idx * hop16);
            v_f0s.push(f0_corr[idx]);
        }
    }
    let n_v40 = v_idx40.len();
    let mut h05 = vec![0.0f64; n_v40];
    let mut h1 = vec![0.0f64; n_v40];
    let mut h2 = vec![0.0f64; n_v40];
    dft_harmonics_batch(
        &x16_w,
        sr16,
        &v_starts,
        &v_f0s,
        640,
        None,
        Some(&mut h05),
        Some(&mut h1),
        Some(&mut h2),
        None,
    );

    let mut octave_fixes = 0usize;
    let mut hann640_cache: Option<(Vec<f64>, Vec<f64>, f64)> = None;
    for k in 0..n_v40 {
        let idx = v_idx40[k];
        if h1[k] > 1e-9 && f0_corr[idx] > 156.0 && (h05[k] / h1[k]) > 0.45 {
            let (hann, seg_w, inv_hw) = hann640_cache.get_or_insert_with(|| {
                let mut h = vec![0.0f64; 640];
                let mut ws = 0.0f64;
                for (n, val) in h.iter_mut().enumerate() {
                    let v = 0.5 * (1.0 - (2.0 * PI * (n as f64) / 639.0).cos());
                    *val = v;
                    ws += v;
                }
                let inv = if ws > 1e-12 { 1.0 / (ws * 0.5) } else { 0.0 };
                (h, vec![0.0f64; 640], inv)
            });
            if *inv_hw > 0.0 && v_starts[k] + 640 <= x16_w.len() {
                let seg = &x16_w[v_starts[k]..v_starts[k] + 640];
                for n in 0..640 {
                    seg_w[n] = seg[n] * hann[n];
                }
                let h15 = local_harmonic_peak_prewin(seg_w, *inv_hw, sr16, 1.5 * f0_corr[idx]);
                if (h15 / h1[k]) > 0.25 {
                    f0_corr[idx] *= 0.5;
                    octave_fixes += 1;
                }
            }
        }
    }

    // Single-frame octave glitch despiker
    for i in 1..n_frames.saturating_sub(1) {
        if !is_voiced[i - 1] || !is_voiced[i] || !is_voiced[i + 1] {
            continue;
        }
        let fl = f0_corr[i - 1];
        let fc = f0_corr[i];
        let fr = f0_corr[i + 1];
        if fl <= 65.0 || fc <= 65.0 || fr <= 65.0 {
            continue;
        }
        if (12.0 * (fl / fr).log2()).abs() <= 2.5 {
            let rref = (fl * fr).sqrt();
            let rat = fc / rref;
            if (1.88..=2.12).contains(&rat) && fc * 0.5 >= 65.0 {
                f0_corr[i] = fc * 0.5;
                octave_fixes += 1;
            } else if (0.47..=0.53).contains(&rat) && fc * 2.0 <= 440.0 {
                f0_corr[i] = fc * 2.0;
                octave_fixes += 1;
            }
        }
    }

    if octave_fixes > 0 {
        for k in 0..n_v40 {
            v_f0s[k] = f0_corr[v_idx40[k]];
        }
        dft_harmonics_batch(
            &x16_w,
            sr16,
            &v_starts,
            &v_f0s,
            640,
            None,
            None,
            Some(&mut h1),
            Some(&mut h2),
            None,
        );
    }

    // Vocal Fry Separation
    let tmp_v: Vec<f64> = voiced_idx.iter().map(|&idx| f0_corr[idx]).collect();
    let prelim_med = median_copy(&tmp_v);

    let mut is_modal = vec![false; n_frames];
    for &idx in &voiced_idx {
        is_modal[idx] = true;
    }

    let mut k = 0usize;
    while k < n_voiced {
        let idx = voiced_idx[k];
        let f0 = f0_corr[idx];
        let ap = ap_raw[idx];
        let st_below = 12.0 * (prelim_med.max(1e-6) / f0.max(1e-6)).log2();
        if f0 < 90.0 && (st_below > 6.5 || (f0 < 78.0 && ap > 0.12)) {
            is_modal[idx] = false;
            k += 1;
        } else if prelim_med >= 155.0 && f0 < 138.0 && st_below > 7.5 {
            let mut j = k;
            let mut ap_sum = 0.0f64;
            let mut hnr_sum = 0.0f64;
            let mut rms_sum = 0.0f64;
            while j < n_voiced {
                let jdx = voiced_idx[j];
                if j > k && jdx - voiced_idx[j - 1] > 3 {
                    break;
                }
                let jf0 = f0_corr[jdx];
                let jst = 12.0 * (prelim_med / jf0.max(1e-6)).log2();
                if !(jf0 < 138.0 && jst > 7.5) {
                    break;
                }
                ap_sum += ap_raw[jdx];
                hnr_sum += hnr_raw[jdx];
                rms_sum += rms_raw[jdx];
                j += 1;
            }
            let run_len = j - k;
            let mean_ap = ap_sum / (run_len as f64);
            let mean_hnr = hnr_sum / (run_len as f64);
            let mean_rms = rms_sum / (run_len as f64);
            let sustained_clean_chest =
                run_len > 24 && mean_ap < 0.080 && mean_hnr >= 10.5 && mean_rms >= 0.32 * p95_rms;
            if !sustained_clean_chest {
                for &m_idx in &voiced_idx[k..j] {
                    is_modal[m_idx] = false;
                }
            }
            k = j;
        } else {
            k += 1;
        }
    }

    // 2-pass phrase-tail glissando absorption
    for _ in 0..2 {
        for k in 0..n_voiced {
            let idx = voiced_idx[k];
            if !is_modal[idx] {
                continue;
            }
            let adj_fry = (k > 0 && !is_modal[voiced_idx[k - 1]] && (idx - voiced_idx[k - 1]) <= 3)
                || (k + 1 < n_voiced
                    && !is_modal[voiced_idx[k + 1]]
                    && (voiced_idx[k + 1] - idx) <= 3);
            if adj_fry {
                let f0 = f0_corr[idx];
                let st_below = 12.0 * (prelim_med.max(1e-6) / f0.max(1e-6)).log2();
                if st_below > 5.0
                    && (rms_raw[idx] < 0.32 * p95_rms || ap_raw[idx] > 0.095 || hnr_raw[idx] < 9.0)
                {
                    is_modal[idx] = false;
                }
            }
        }
    }

    let mut modal_idx: Vec<usize> = Vec::with_capacity(n_voiced);
    let mut n_fry = 0usize;
    for &idx in &voiced_idx {
        if is_modal[idx] {
            modal_idx.push(idx);
        } else {
            n_fry += 1;
        }
    }
    let mut vocal_fry_pct = 100.0 * (n_fry as f64) / (n_voiced as f64);
    let min_modal = ((0.25 * (n_voiced as f64)) as usize).max(5);
    if modal_idx.len() < min_modal {
        modal_idx.clear();
        let mut n_deep_fry = 0usize;
        for &idx in &voiced_idx {
            modal_idx.push(idx);
            is_modal[idx] = true;
            let f0 = f0_corr[idx];
            let st_below = 12.0 * (prelim_med.max(1e-6) / f0.max(1e-6)).log2();
            if st_below > 7.0 {
                n_deep_fry += 1;
            }
        }
        vocal_fry_pct = 100.0 * (n_deep_fry as f64) / (n_voiced as f64);
    }

    let n_modal = modal_idx.len();
    let mut modal_f0s: Vec<f64> = modal_idx.iter().map(|&idx| f0_corr[idx]).collect();
    sort_f64_asc(&mut modal_f0s);

    let f0_med = if (n_modal & 1) == 1 {
        modal_f0s[n_modal / 2]
    } else {
        0.5 * (modal_f0s[n_modal / 2 - 1] + modal_f0s[n_modal / 2])
    };
    let f0_mean = modal_f0s.iter().sum::<f64>() / (n_modal as f64);
    let mut var_hz = 0.0f64;
    let mut sum_st = 0.0f64;
    for &f in &modal_f0s {
        let d = f - f0_mean;
        var_hz += d * d;
        sum_st += 12.0 * (f / f0_med).log2();
    }
    let mean_st = sum_st / (n_modal as f64);
    let mut var_st = 0.0f64;
    for &f in &modal_f0s {
        let d = 12.0 * (f / f0_med).log2() - mean_st;
        var_st += d * d;
    }
    let f0_std_hz = if n_modal > 1 {
        (var_hz / (n_modal as f64)).sqrt()
    } else {
        0.0
    };
    let f0_std_st = if n_modal > 1 {
        (var_st / (n_modal as f64)).sqrt()
    } else {
        0.0
    };

    let f0_p10_raw = percentile_sorted(&modal_f0s, 0.10);
    out.f0_median = (f0_med * 10.0).round() / 10.0;
    out.f0_mean = (f0_mean * 10.0).round() / 10.0;
    out.f0_std_hz = (f0_std_hz * 10.0).round() / 10.0;
    out.f0_std_st = (f0_std_st * 100.0).round() / 100.0;
    out.f0_p10 = (f0_p10_raw * 10.0).round() / 10.0;
    out.f0_p25 = (percentile_sorted(&modal_f0s, 0.25) * 10.0).round() / 10.0;
    out.f0_p75 = (percentile_sorted(&modal_f0s, 0.75) * 10.0).round() / 10.0;
    out.f0_p90 = (percentile_sorted(&modal_f0s, 0.90) * 10.0).round() / 10.0;
    out.f0_min = (modal_f0s[0] * 10.0).round() / 10.0;
    out.f0_max = (modal_f0s[n_modal - 1] * 10.0).round() / 10.0;
    out.voiced_frames_total = n_voiced;
    out.modal_voiced_frames = n_modal;
    out.voiced_duration_s = ((n_voiced as f64) * 0.010 * 100.0).round() / 100.0;
    out.vocal_fry_pct = (vocal_fry_pct * 10.0).round() / 10.0;
    out.octave_corrections_count = octave_fixes;

    // Jitter & Shimmer
    let mut j_sum = 0.0f64;
    let mut s_sum = 0.0f64;
    let mut js_cnt = 0usize;
    for &idx in &modal_idx {
        if idx + 1 < n_frames && is_modal[idx + 1] && ap_raw[idx] < 0.08 && ap_raw[idx + 1] < 0.08 {
            let ta = 1.0 / f0_corr[idx];
            let tb = 1.0 / f0_corr[idx + 1];
            j_sum += (tb - ta).abs() / ((ta + tb) * 0.5);
            let ra = rms_raw[idx];
            let rb = rms_raw[idx + 1];
            s_sum += (rb - ra).abs() / ((ra + rb) * 0.5);
            js_cnt += 1;
        }
    }
    out.jitter_local_pct = if js_cnt > 0 {
        ((100.0 * j_sum / (js_cnt as f64)) * 100.0).round() / 100.0
    } else {
        0.0
    };
    out.shimmer_local_pct = if js_cnt > 0 {
        ((100.0 * s_sum / (js_cnt as f64)) * 100.0).round() / 100.0
    } else {
        0.0
    };

    // Ashman's D Bimodality via 1D 2-component EM GMM
    if n_modal >= 30 {
        let st: Vec<f64> = modal_f0s.iter().map(|&f| 12.0 * (f / 100.0).log2()).collect();
        let mut mu1 = percentile_sorted(&st, 0.25);
        let mut mu2 = percentile_sorted(&st, 0.75);
        if mu2 - mu1 < 1.0 {
            mu1 -= 0.5;
            mu2 += 0.5;
        }
        let base_v = f0_std_st * f0_std_st;
        let mut v1 = (base_v * 0.25).max(0.8);
        let mut v2 = v1;
        let mut pi1 = 0.5f64;
        for _ in 0..20 {
            let mut n1 = 0.0f64;
            let mut n2 = 0.0f64;
            let mut s1 = 0.0f64;
            let mut s2 = 0.0f64;
            let mut q1 = 0.0f64;
            let mut q2 = 0.0f64;
            let lv1 = v1.ln();
            let lv2 = v2.ln();
            let lp1 = pi1.ln();
            let lp2 = (1.0 - pi1).ln();
            for &x_i in &st {
                let d1 = x_i - mu1;
                let d2 = x_i - mu2;
                let lw1 = lp1 - 0.5 * (lv1 + (d1 * d1) / v1);
                let lw2 = lp2 - 0.5 * (lv2 + (d2 * d2) / v2);
                let g2 = 1.0 / (1.0 + clamp_f64(lw1 - lw2, -40.0, 40.0).exp());
                let g1 = 1.0 - g2;
                n1 += g1;
                n2 += g2;
                s1 += g1 * x_i;
                s2 += g2 * x_i;
            }
            if n1 < 1.0 || n2 < 1.0 {
                break;
            }
            let nm1 = s1 / n1;
            let nm2 = s2 / n2;
            for &x_i in &st {
                let d1 = x_i - mu1;
                let d2 = x_i - mu2;
                let lw1 = lp1 - 0.5 * (lv1 + (d1 * d1) / v1);
                let lw2 = lp2 - 0.5 * (lv2 + (d2 * d2) / v2);
                let g2 = 1.0 / (1.0 + clamp_f64(lw1 - lw2, -40.0, 40.0).exp());
                let g1 = 1.0 - g2;
                let e1 = x_i - nm1;
                let e2 = x_i - nm2;
                q1 += g1 * e1 * e1;
                q2 += g2 * e2 * e2;
            }
            mu1 = nm1;
            mu2 = nm2;
            v1 = clamp_f64(q1 / n1, 0.30, 100.0);
            v2 = clamp_f64(q2 / n2, 0.30, 100.0);
            pi1 = clamp_f64(n1 / (n_modal as f64), 0.05, 0.95);
        }
        if mu1 > mu2 {
            std::mem::swap(&mut mu1, &mut mu2);
            std::mem::swap(&mut v1, &mut v2);
            pi1 = 1.0 - pi1;
        }
        let sep = mu2 - mu1;
        let min_pi = pi1.min(1.0 - pi1);
        let d_val = 2.0f64.sqrt() * sep / (v1 + v2).sqrt();
        if sep > 5.0 && min_pi >= 0.18 && d_val > 2.2 {
            let p1 = (100.0 * pi1).round();
            out.has_bimodal = true;
            out.bimodal_d = (d_val * 100.0).round() / 100.0;
            out.bimodal_pct1 = p1;
            out.bimodal_hz1 = (100.0 * 2.0f64.powf(mu1 / 12.0)).round();
            out.bimodal_pct2 = (100.0 - p1).round();
            out.bimodal_hz2 = (100.0 * 2.0f64.powf(mu2 / 12.0)).round();
        }
    }

    out.modal_f0_values = modal_f0s;

    // Clean Vowel Selection & Dual-Rate LPC Formants
    let mut clean_pos: Vec<usize> = Vec::with_capacity(n_v40);
    for (k, &idx) in v_idx40.iter().enumerate() {
        if is_modal[idx] && ap_raw[idx] < 0.08 && hnr_raw[idx] > 10.0 && rms_raw[idx] > 0.18 * p95_rms
        {
            clean_pos.push(k);
        }
    }
    if clean_pos.len() < 12 {
        clean_pos.clear();
        for (k, &idx) in v_idx40.iter().enumerate() {
            if is_modal[idx]
                && ap_raw[idx] < 0.14
                && hnr_raw[idx] > 6.0
                && rms_raw[idx] > 0.12 * p95_rms
            {
                clean_pos.push(k);
            }
        }
    }
    let n_clean = clean_pos.len();
    out.clean_vowel_frames = n_clean;

    let mut ff_f1 = vec![-1.0f64; n_frames];
    let mut ff_f2 = vec![-1.0f64; n_frames];
    let mut ff_f3 = vec![-1.0f64; n_frames];
    let mut ff_f4 = vec![-1.0f64; n_frames];

    let mut f1_v: Vec<f64> = Vec::new();
    let mut f2_v: Vec<f64> = Vec::new();
    let mut f3_v: Vec<f64> = Vec::new();
    let mut f4_v: Vec<f64> = Vec::new();
    let mut vtl_v: Vec<f64> = Vec::new();
    let mut df_v: Vec<f64> = Vec::new();

    if n_clean > 0 {
        let s10: Vec<usize> = clean_pos.iter().map(|&cp| v_idx40[cp] * 100).collect();
        let s12: Vec<usize> = clean_pos.iter().map(|&cp| v_idx40[cp] * 120).collect();
        let (c10, v10) = lpc_autocorr_batch(&x10_w, &s10, 250, 12, 0.97);
        let (c12, v12) = lpc_autocorr_batch(&x12_w, &s12, 300, 14, 0.97);

        let nyq_cap = 0.94 * 0.5 * (if a.orig_sr > 0 { a.orig_sr } else { 16000 } as f64);
        let max_p10 = nyq_cap.min(4650.0);
        let max_p12 = nyq_cap.min(4950.0);

        out.vowel_points.reserve(n_clean);
        for (p, &cp) in clean_pos.iter().enumerate() {
            let fidx = v_idx40[cp];
            let (p10_arr, p10_n) = if v10[p] {
                extract_pole_formants(&c10[p * 13..(p + 1) * 13], 12, 10000, max_p10)
            } else {
                ([0.0; 16], 0)
            };
            let (p12_arr, p12_n) = if v12[p] {
                extract_pole_formants(&c12[p * 15..(p + 1) * 15], 14, 12000, max_p12)
            } else {
                ([0.0; 16], 0)
            };
            let cref = if v10[p] {
                Some(&c10[p * 13..(p + 1) * 13])
            } else {
                None
            };
            let (f1, f2, f3, f4) = assign_band_formants_ex(
                cref,
                12,
                10000,
                &p10_arr[..p10_n],
                &p12_arr[..p12_n],
                f0_corr[fidx],
            );
            ff_f1[fidx] = f1;
            ff_f2[fidx] = f2;
            ff_f3[fidx] = f3;
            ff_f4[fidx] = if out.effective_bandwidth_hz >= 5000 { f4 } else { -1.0 };

            if f1 > 0.0 && f2 > 0.0 {
                f1_v.push(f1);
                f2_v.push(f2);
                out.vowel_points.push(VowelPt {
                    f1: (f1 * 10.0).round() / 10.0,
                    f2: (f2 * 10.0).round() / 10.0,
                });
            }
            if f3 > 0.0 {
                f3_v.push(f3);
            }
            if out.effective_bandwidth_hz >= 5000 && f4 > 0.0 {
                f4_v.push(f4);
                if f1 > 0.0 && f2 > 0.0 && f3 > 0.0 && f1 < f2 && f2 < f3 && f3 < f4 {
                    let df = (0.5 * f1 + 1.5 * f2 + 2.5 * f3 + 3.5 * f4) / 21.0;
                    let vtl = 35000.0 / (2.0 * df);
                    if (11.5..=21.0).contains(&vtl) {
                        df_v.push(df);
                        vtl_v.push(vtl);
                    }
                }
            }
        }
    }

    let f3_med_raw = if !f3_v.is_empty() { median_in_place(&mut f3_v) } else { -1.0 };
    let f4_med_raw = if out.effective_bandwidth_hz >= 5000 && !f4_v.is_empty() {
        median_in_place(&mut f4_v)
    } else {
        -1.0
    };
    let mut df_med_raw = if out.effective_bandwidth_hz >= 5000 && !vtl_v.is_empty() {
        median_in_place(&mut df_v)
    } else {
        -1.0
    };
    let mut vtl_med_raw = if out.effective_bandwidth_hz >= 5000 && !vtl_v.is_empty() {
        median_in_place(&mut vtl_v)
    } else {
        -1.0
    };
    if !f1_v.is_empty() {
        out.f1_median = (median_in_place(&mut f1_v) * 10.0).round() / 10.0;
        out.f2_median = (median_in_place(&mut f2_v) * 10.0).round() / 10.0;
    }
    if f3_med_raw > 0.0 {
        out.f3_median = (f3_med_raw * 10.0).round() / 10.0;
    }
    if f4_med_raw > 0.0 {
        out.f4_median = (f4_med_raw * 10.0).round() / 10.0;
    }
    if vtl_med_raw <= 0.0
        && out.effective_bandwidth_hz >= 3600
        && out.f1_median > 0.0
        && out.f2_median > 0.0
        && f3_med_raw > 0.0
        && out.f1_median < out.f2_median
        && out.f2_median < f3_med_raw
    {
        let df3 = (0.5 * out.f1_median + 1.5 * out.f2_median + 2.5 * f3_med_raw) / 8.75;
        let vtl3 = 35000.0 / (2.0 * df3);
        if (11.5..=21.0).contains(&vtl3) {
            df_med_raw = df3;
            vtl_med_raw = vtl3;
        }
    }
    if vtl_med_raw > 0.0 {
        out.delta_f_hz = (df_med_raw * 10.0).round() / 10.0;
        out.vtl_cm = (vtl_med_raw * 100.0).round() / 100.0;
    }

    let mut f1_open_raw = -1.0f64;
    let mut f2_p75_raw = -1.0f64;
    if !f1_v.is_empty() {
        let front_f2: Vec<f64> = f2_v.iter().copied().filter(|&v| v > 1550.0).collect();
        let mut f1_sorted = f1_v.clone();
        let mut f2_sorted = f2_v.clone();
        sort_f64_asc(&mut f1_sorted);
        sort_f64_asc(&mut f2_sorted);
        f1_open_raw = upper_quartile_f1(&f1_sorted);
        let f2_front_raw = if front_f2.len() >= 3 {
            median_copy(&front_f2)
        } else {
            -1.0
        };
        f2_p75_raw = percentile_sorted(&f2_sorted, 0.75);
        out.f1_open_median = (f1_open_raw * 10.0).round() / 10.0;
        if f2_front_raw > 0.0 {
            out.f2_front_median = (f2_front_raw * 10.0).round() / 10.0;
        }
        out.f2_p75 = (f2_p75_raw * 10.0).round() / 10.0;
    }

    // Glottal Source H1*-H2* & F3-Targeted H1-A3
    let mut h1h2_med_raw = 0.0f64;
    if n_clean > 0 {
        let mut cl_st = Vec::with_capacity(n_clean);
        let mut cl_f0 = Vec::with_capacity(n_clean);
        let mut cl_f3 = Vec::with_capacity(n_clean);
        for &cp in &clean_pos {
            let fidx = v_idx40[cp];
            cl_st.push(v_starts[cp]);
            cl_f0.push(f0_corr[fidx]);
            let f3h = if ff_f3[fidx] > 0.0 {
                ff_f3[fidx]
            } else if f3_med_raw > 0.0 {
                f3_med_raw
            } else {
                2750.0
            };
            cl_f3.push(f3h);
        }
        let mut ca3 = vec![0.0f64; n_clean];
        dft_harmonics_batch(
            &x16_w,
            sr16,
            &cl_st,
            &cl_f0,
            640,
            Some(&cl_f3),
            None,
            None,
            None,
            Some(&mut ca3),
        );
        let mut h1h2 = Vec::with_capacity(n_clean);
        let mut h1a3 = Vec::with_capacity(n_clean);
        let mut h12_sum = 0.0f64;
        for (p, &cp) in clean_pos.iter().enumerate() {
            let fidx = v_idx40[cp];
            if h1[cp] > 1e-9 && h2[cp] > 1e-9 {
                let mut d = 20.0 * (h1[cp] / h2[cp]).log10();
                let f1_fr = if ff_f1[fidx] > 0.0 { ff_f1[fidx] } else { out.f1_median };
                let f2_fr = if ff_f2[fidx] > 0.0 { ff_f2[fidx] } else { out.f2_median };
                d -= h1_h2_formant_corr_db(cl_f0[p], f1_fr, f2_fr);
                h1h2.push(d);
                h12_sum += d;
            }
            if a.orig_sr >= 6500 && h1[cp] > 1e-9 && ca3[p] > 1e-9 {
                h1a3.push(20.0 * (h1[cp] / ca3[p]).log10());
            }
        }
        if !h1h2.is_empty() {
            h1h2_med_raw = median_in_place(&mut h1h2);
            out.has_h1_h2 = true;
            out.h1_h2_median_db = (h1h2_med_raw * 100.0).round() / 100.0;
            out.h1_h2_mean_db = ((h12_sum / (h1h2.len() as f64)) * 100.0).round() / 100.0;
        }
        if !h1a3.is_empty() {
            out.has_h1_a3 = true;
            out.h1_a3_median_db = (median_in_place(&mut h1a3) * 100.0).round() / 100.0;
        }
    }

    let mut hnr_modal: Vec<f64> = modal_idx.iter().map(|&idx| hnr_raw[idx]).collect();
    if !hnr_modal.is_empty() {
        out.hnr_median_db = (median_in_place(&mut hnr_modal) * 10.0).round() / 10.0;
    }

    // Sibilants: Welch 2x512-sample Hann FFT on 44.1 kHz x44 + adaptive 2-means /s/ vs /sh/
    let mut sib_cog_raw = -1.0f64;
    if out.effective_bandwidth_hz >= 9200 && a.orig_sr >= 22050 && a.x44.len() >= 2048 {
        const NFFT_S: usize = 512;
        const SPAN44: usize = 768;
        const DF_S: f64 = 44100.0 / 512.0;
        let f_top = (out.effective_bandwidth_hz as f64).clamp(9200.0, 14000.0);

        let mut hann512 = [0.0f64; NFFT_S];
        for (j, h) in hann512.iter_mut().enumerate() {
            *h = 0.5 * (1.0 - (2.0 * PI * (j as f64) / ((NFFT_S - 1) as f64)).cos());
        }
        let (r2c512, _) = cached_real_fft_plans(NFFT_S);
        let mut time512 = [0.0f64; NFFT_S];
        let mut spec512 = [Complex::new(0.0f64, 0.0f64); 257];
        let mut scratch512 = r2c512.make_scratch_vec();
        let mut pw257 = [0.0f64; 257];

        let mut near_speech = vec![false; n_frames];
        let mut last_v: isize = -999_999;
        for (idx, flag) in near_speech.iter_mut().enumerate() {
            if is_voiced[idx] {
                last_v = idx as isize;
            }
            if (idx as isize) - last_v <= 55 {
                *flag = true;
            }
        }
        last_v = 999_999;
        for idx in (0..n_frames).rev() {
            if is_voiced[idx] {
                last_v = idx as isize;
            }
            if last_v - (idx as isize) <= 55 {
                near_speech[idx] = true;
            }
        }

        // Background HF noise floor (P20)
        let mut bg_hf_samples = Vec::with_capacity(120);
        let mut bg_rms_samples = Vec::with_capacity(120);
        let stride_bg = if n_frames > 120 { (n_frames / 100).max(1) } else { 1 };
        let mut idx = 0usize;
        while idx < n_frames && bg_hf_samples.len() < 120 {
            let center44 = (((idx as f64) * 0.010 + 0.010) * 44100.0) as usize;
            let s44 = center44.saturating_sub(SPAN44 / 2);
            if s44 + SPAN44 <= a.x44.len() {
                let mut ss44 = 0.0f64;
                for &v in &a.x44[s44..s44 + SPAN44] {
                    ss44 += v * v;
                }
                bg_rms_samples.push((ss44 / (SPAN44 as f64)).sqrt());
                pw257.fill(0.0);
                for w in 0..2 {
                    let off = s44 + w * 256;
                    for j in 0..NFFT_S {
                        time512[j] = a.x44[off + j] * hann512[j];
                    }
                    let _ = r2c512.process_with_scratch(&mut time512, &mut spec512, &mut scratch512);
                    for k in 0..=256 {
                        pw257[k] += 0.5 * (spec512[k].re * spec512[k].re + spec512[k].im * spec512[k].im);
                    }
                }
                let mut best_win24 = 0.0f64;
                let mut k0 = 50usize;
                while k0 <= 256 {
                    if (k0 as f64) * DF_S > f_top - 1500.0 {
                        break;
                    }
                    let mut wsum = 0.0f64;
                    let mut wcnt = 0usize;
                    for (k, &pk) in pw257.iter().enumerate().take((k0 + 24).min(257)).skip(k0) {
                        if (k as f64) * DF_S > f_top {
                            break;
                        }
                        wsum += pk;
                        wcnt += 1;
                    }
                    if wcnt >= 12 {
                        let m = wsum / (wcnt as f64);
                        if m > best_win24 {
                            best_win24 = m;
                        }
                    }
                    k0 += 6;
                }
                bg_hf_samples.push(best_win24);
            }
            idx += stride_bg;
        }

        let (bg_sib_mean, bg_rms44) = if bg_hf_samples.len() >= 5 {
            sort_f64_asc(&mut bg_hf_samples);
            sort_f64_asc(&mut bg_rms_samples);
            (
                percentile_sorted(&bg_hf_samples, 0.20),
                percentile_sorted(&bg_rms_samples, 0.15),
            )
        } else {
            (0.0, 0.0)
        };

        let gate_sc = clamp_f64(noise_gate_mult, VGA_GATE_QUIET, VGA_GATE_NOISY);
        let rms44_gate = (0.0032 * gate_sc).max(1.55 * bg_rms44 * gate_sc);
        let hf_bg_gate = (1.5e-7f64).max(6.0 * bg_sib_mean * gate_sc);

        let mut sib_flag = vec![false; n_frames];
        let mut cand_c = vec![0.0f64; n_frames];
        let mut cand_p = vec![0.0f64; n_frames];

        for idx in 0..n_frames {
            if !near_speech[idx] {
                continue;
            }
            let center44 = (((idx as f64) * 0.010 + 0.010) * 44100.0) as usize;
            let s44 = center44.saturating_sub(SPAN44 / 2);
            if s44 + SPAN44 > a.x44.len() {
                continue;
            }
            let mut ss44 = 0.0f64;
            let mut pk44 = 0.0f64;
            for &v in &a.x44[s44..s44 + SPAN44] {
                let av = v.abs();
                ss44 += v * v;
                if av > pk44 {
                    pk44 = av;
                }
            }
            let rms44 = (ss44 / (SPAN44 as f64)).sqrt();
            if rms44 < rms44_gate {
                continue;
            }
            let crest = pk44 / rms44.max(1e-12);
            if crest > 5.6 {
                continue;
            }

            pw257.fill(0.0);
            for w in 0..2 {
                let off = s44 + w * 256;
                for j in 0..NFFT_S {
                    time512[j] = a.x44[off + j] * hann512[j];
                }
                let _ = r2c512.process_with_scratch(&mut time512, &mut spec512, &mut scratch512);
                for k in 0..=256 {
                    pw257[k] += 0.5 * (spec512[k].re * spec512[k].re + spec512[k].im * spec512[k].im);
                }
            }

            let mut e_lf = 0.0f64;
            let mut e_sh = 0.0f64;
            let mut e_hi = 0.0f64;
            let mut e_tot = 0.0f64;
            let mut cog_num = 0.0f64;
            let mut cog_den = 0.0f64;
            let mut n_lf = 0usize;
            let mut n_sh = 0usize;
            let mut n_sib_bins = 0usize;
            let mut best_ps = -1.0f64;
            let mut peak_hz = 0.0f64;

            for k in 1..=256 {
                let fk = (k as f64) * DF_S;
                if fk > f_top {
                    break;
                }
                let pk = pw257[k];
                if (300.0..2500.0).contains(&fk) {
                    e_lf += pk;
                    n_lf += 1;
                }
                if (2500.0..4200.0).contains(&fk) {
                    e_sh += pk;
                    n_sh += 1;
                }
                if fk >= 4300.0 {
                    n_sib_bins += 1;
                }
                if fk >= 1500.0 {
                    e_tot += pk;
                }
                if fk >= 3500.0 {
                    e_hi += pk;
                }
                if fk >= 2500.0 {
                    cog_num += fk * pk;
                    cog_den += pk;
                }
                if fk >= 2800.0 {
                    let p_sm = if k > 1 && k < 256 {
                        0.25 * pw257[k - 1] + 0.50 * pk + 0.25 * pw257[k + 1]
                    } else {
                        pk
                    };
                    if p_sm > best_ps {
                        best_ps = p_sm;
                        peak_hz = fk;
                    }
                }
            }
            if n_sib_bins == 0 || cog_den <= 1e-18 || e_tot <= 1e-18 {
                continue;
            }
            let mut best_sib24 = 0.0f64;
            let mut k0 = 50usize;
            while k0 <= 256 {
                if (k0 as f64) * DF_S > f_top - 1500.0 {
                    break;
                }
                let mut wsum = 0.0f64;
                let mut wcnt = 0usize;
                for (k, &pk) in pw257.iter().enumerate().take((k0 + 24).min(257)).skip(k0) {
                    if (k as f64) * DF_S > f_top {
                        break;
                    }
                    wsum += pk;
                    wcnt += 1;
                }
                if wcnt >= 12 {
                    let m = wsum / (wcnt as f64);
                    if m > best_sib24 {
                        best_sib24 = m;
                    }
                }
                k0 += 6;
            }
            let mean_lf = if n_lf > 0 { e_lf / (n_lf as f64) } else { 0.0 };
            let mean_sh = if n_sh > 0 { e_sh / (n_sh as f64) } else { 0.0 };
            let hi_ratio = e_hi / e_tot;

            if best_sib24 < hf_bg_gate {
                continue;
            }
            if peak_hz < 4200.0 || best_sib24 < 1.10 * mean_sh {
                continue;
            }
            let pass_unvoiced = !is_voiced[idx] && hi_ratio >= 0.56 && best_sib24 >= 1.80 * mean_lf;
            let pass_coartic = peak_hz >= 4700.0
                && hi_ratio >= 0.60
                && best_sib24 >= 0.45 * mean_lf
                && best_sib24 >= 2.0 * hf_bg_gate;
            if pass_unvoiced || pass_coartic {
                sib_flag[idx] = true;
                cand_c[idx] = cog_num / cog_den;
                cand_p[idx] = peak_hz;
            }
        }

        let mut sib_c: Vec<f64> = Vec::new();
        let mut sib_p: Vec<f64> = Vec::new();
        let mut i = 0usize;
        while i < n_frames {
            if !sib_flag[i] {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < n_frames && sib_flag[j] {
                j += 1;
            }
            if j - i >= 2 {
                let mut ks = i;
                let mut ke = j;
                if j - i >= 5 {
                    if cand_c[ks] + 700.0 < cand_c[ks + 1] {
                        ks += 1;
                    }
                    if ke - ks >= 4 && cand_c[ke - 1] + 700.0 < cand_c[ke - 2] {
                        ke -= 1;
                    }
                }
                for k in ks..ke {
                    sib_c.push(cand_c[k]);
                    sib_p.push(cand_p[k]);
                }
            }
            i = j;
        }

        // Adaptive 1D 2-means /s/ vs /sh/ separation
        if sib_c.len() >= 6 {
            let mut cs = sib_c.clone();
            sort_f64_asc(&mut cs);
            let mut mu_lo = percentile_sorted(&cs, 0.25);
            let p85_idx = (0.85 * ((cs.len() - 1) as f64)) as usize;
            let hi_idx = p85_idx.min(cs.len().saturating_sub(4));
            let mut mu_hi = cs[hi_idx];
            if mu_hi - mu_lo >= 900.0 {
                let mut n_lo = 0usize;
                let mut n_hi = 0usize;
                for _ in 0..12 {
                    let split = 0.5 * (mu_lo + mu_hi);
                    let mut slo = 0.0f64;
                    let mut shi = 0.0f64;
                    n_lo = 0;
                    n_hi = 0;
                    for &c in &sib_c {
                        if c < split {
                            slo += c;
                            n_lo += 1;
                        } else {
                            shi += c;
                            n_hi += 1;
                        }
                    }
                    if n_lo == 0 || n_hi == 0 {
                        break;
                    }
                    mu_lo = slo / (n_lo as f64);
                    mu_hi = shi / (n_hi as f64);
                }
                if n_lo >= 2
                    && n_hi >= 4
                    && n_hi * 7 >= sib_c.len()
                    && mu_lo < 6400.0
                    && (mu_hi - mu_lo) >= 1050.0
                {
                    let cut = 0.5 * (mu_lo + mu_hi);
                    let mut new_c = Vec::with_capacity(sib_c.len());
                    let mut new_p = Vec::with_capacity(sib_p.len());
                    for (&c, &p) in sib_c.iter().zip(sib_p.iter()) {
                        if c >= cut {
                            new_c.push(c);
                            new_p.push(p);
                        }
                    }
                    sib_c = new_c;
                    sib_p = new_p;
                }
            }
        }

        out.sibilant_frames = sib_c.len();
        if sib_c.len() >= 2 {
            sib_cog_raw = median_copy(&sib_c);
            let sib_peak_raw = median_copy(&sib_p);
            out.sibilant_cog_hz = sib_cog_raw.round();
            out.sibilant_peak_hz = sib_peak_raw.round();
        }
    }

    // Final Calibrated 5-Pillar Scores
    out.scores = compute_calibrated_scores(
        n_voiced,
        n_modal,
        n_clean,
        out.snr_db,
        out.effective_bandwidth_hz,
        out.clipped_pct,
        f0_med,
        f0_p10_raw,
        f3_med_raw,
        f4_med_raw,
        vtl_med_raw,
        f1_open_raw,
        f2_p75_raw,
        out.has_h1_h2,
        h1h2_med_raw,
        out.sibilant_frames,
        sib_cog_raw,
    );
    out.female_pct = out.scores.female_pct;
    out.male_pct = out.scores.male_pct;

    // Pitch curve
    out.pitch_curve.reserve(n_frames);
    for i in 0..n_frames {
        out.pitch_curve.push(PitchPt {
            t: ((i as f64) * 0.010 * 1000.0).round() / 1000.0,
            f0: if is_voiced[i] {
                (f0_corr[i] * 100.0).round() / 100.0
            } else {
                -1.0
            },
            rms: (rms_raw[i] * 10000.0).round() / 10000.0,
        });
    }

    // 0.5s Timeline Segments
    let bin_len = 50usize;
    let n_seg = n_frames.div_ceil(bin_len);
    out.segments.reserve(n_seg);
    let mut s_f0 = Vec::with_capacity(bin_len);
    let mut s_hnr = Vec::with_capacity(bin_len);
    let mut s_f1 = Vec::with_capacity(bin_len);
    let mut s_f2 = Vec::with_capacity(bin_len);
    let mut s_f3 = Vec::with_capacity(bin_len);
    let mut s_f4 = Vec::with_capacity(bin_len);
    for b in 0..n_seg {
        let s = b * bin_len;
        let e = (s + bin_len).min(n_frames);
        s_f0.clear();
        s_hnr.clear();
        s_f1.clear();
        s_f2.clear();
        s_f3.clear();
        s_f4.clear();
        for i in s..e {
            if is_voiced[i] {
                if is_modal[i] {
                    s_f0.push(f0_corr[i]);
                }
                s_hnr.push(hnr_raw[i]);
            }
            if ff_f1[i] > 0.0 {
                s_f1.push(ff_f1[i]);
            }
            if ff_f2[i] > 0.0 {
                s_f2.push(ff_f2[i]);
            }
            if ff_f3[i] > 0.0 {
                s_f3.push(ff_f3[i]);
            }
            if ff_f4[i] > 0.0 {
                s_f4.push(ff_f4[i]);
            }
        }
        let seg_f0 = if !s_f0.is_empty() {
            (median_copy(&s_f0) * 10.0).round() / 10.0
        } else {
            -1.0
        };
        let seg_hnr = if !s_hnr.is_empty() {
            (median_copy(&s_hnr) * 10.0).round() / 10.0
        } else {
            -99.0
        };
        let seg_f1 = if !s_f1.is_empty() { median_copy(&s_f1).round() } else { -1.0 };
        let seg_f2 = if !s_f2.is_empty() { median_copy(&s_f2).round() } else { -1.0 };
        let seg_f3 = if !s_f3.is_empty() { median_copy(&s_f3).round() } else { -1.0 };
        let seg_f4 = if !s_f4.is_empty() { median_copy(&s_f4).round() } else { -1.0 };
        let local_female_pct = if seg_f0 > 0.0 {
            let mut z = clamp_f64(12.0 * (seg_f0 / 160.0).log2() / 1.5, -4.5, 4.5);
            if seg_f3 > 0.0 {
                z = 0.72 * z + 0.28 * clamp_f64((seg_f3 - 2685.0) / 150.0, -3.0, 3.0);
            }
            (sigmoid(z) * 1000.0).round() / 10.0
        } else {
            -1.0
        };
        out.segments.push(TimelineSeg {
            t_start: ((s as f64) * 0.010 * 100.0).round() / 100.0,
            t_end: ((e as f64) * 0.010 * 100.0).round() / 100.0,
            rms: (median_copy(&rms_raw[s..e]) * 10000.0).round() / 10000.0,
            f0_median: seg_f0,
            hnr_median: seg_hnr,
            f1: seg_f1,
            f2: seg_f2,
            f3: seg_f3,
            f4: seg_f4,
            local_female_pct,
        });
    }

    Ok(out)
}

/// Fast real-time rolling evaluation for Live Microphone Mode.
pub fn eval_live_buffer(pcm: &[f32], sr_in: u32, noise_gate_mult: f64) -> LiveSnapshot {
    let mut out = LiveSnapshot::default();
    let sr = if sr_in == 0 {
        44100
    } else {
        sr_in.clamp(4000, 384_000)
    };
    let min_req = (sr / 40) as usize;
    let total_samples = pcm.len();
    if total_samples < min_req {
        return out;
    }
    out.elapsed_s = (total_samples as f64) / (sr as f64);

    // Latest 40 ms DC-removed level RMS at native rate
    let lvl_n = ((sr / 25) as usize).min(total_samples);
    let lvl_slice = &pcm[total_samples - lvl_n..];
    let lmean = lvl_slice
        .iter()
        .map(|&v| if v.is_finite() { v as f64 } else { 0.0 })
        .sum::<f64>()
        / (lvl_n as f64);
    let ss_lvl = lvl_slice
        .iter()
        .map(|&v| {
            let x = (if v.is_finite() { v as f64 } else { 0.0 }) - lmean;
            x * x
        })
        .sum::<f64>();
    out.level_rms = (ss_lvl / (lvl_n as f64)).sqrt();

    // Trailing up to 10s window, downsampled to 16 kHz
    let max_tail = (sr as usize) * 10;
    let tail_n = total_samples.min(max_tail);
    let tail = &pcm[total_samples - tail_n..];
    let est_win_n = if sr == 16000 {
        tail_n
    } else {
        ((tail_n as f64) * 16000.0 / (sr as f64)) as usize
    };
    if est_win_n < 1024 {
        return out;
    }

    let tail_mean = tail
        .iter()
        .map(|&v| if v.is_finite() { v as f64 } else { 0.0 })
        .sum::<f64>()
        / (tail_n as f64);
    let tail_f32: Vec<f32> = tail
        .iter()
        .map(|&v| {
            if v.is_finite() {
                ((v as f64) - tail_mean) as f32
            } else {
                0.0
            }
        })
        .collect();

    let Some(mut x) = resample_sinc_f32(&tail_f32, sr, 16000) else {
        return out;
    };
    if x.len() < 1024 {
        return out;
    }
    let win_n = x.len();
    butterworth_hp70_f64(&mut x, 16000);

    let max_abs = x.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    if max_abs < 0.0025 {
        return out;
    }

    // Impulse-resilient P99.5 normalization
    let mut lhist = [0usize; 256];
    let inv_m = 255.0 / max_abs;
    for &v in &x {
        let b = ((v.abs() * inv_m) as isize).clamp(0, 255) as usize;
        lhist[b] += 1;
    }
    let tgt_c = (0.995 * (win_n as f64)) as usize;
    let mut cum = 0usize;
    let mut pbin = 255usize;
    for (b, &cnt) in lhist.iter().enumerate() {
        cum += cnt;
        if cum >= tgt_c {
            pbin = b;
            break;
        }
    }
    let p995 = max_abs * (((pbin + 1) as f64) / 256.0);
    let mut norm_ref = p995.max(0.30 * max_abs);
    if norm_ref < 1e-9 {
        norm_ref = max_abs;
    }
    let sc = (0.85 / norm_ref).min(25.0);
    for v in &mut x {
        *v = soft_limit_095(*v * sc);
    }

    let hop = 320usize;
    let w = 320usize;
    let tau_min = 36usize;
    let tau_max = 260usize;
    if win_n <= w + tau_max {
        return out;
    }
    let nf = (win_n - w - tau_max) / hop;
    if nf == 0 {
        return out;
    }

    let yin = yin_pitch_track(&x, 16000, hop, w, tau_min, tau_max, nf);
    let mut f0 = yin.f0;
    let ap = yin.ap;
    let hnr = yin.hnr;
    let rms = yin.rms;
    let zcr = yin.zcr;

    let mut rs = rms.clone();
    sort_f64_asc(&mut rs);
    let p90 = percentile_sorted(&rs, 0.90);
    let p10 = percentile_sorted(&rs, 0.10);
    let live_p95 = percentile_sorted(&rs, 0.95);
    let mut live_noise_rms = p10;
    let live_snr = if p90 > 1e-6 && p10 > 1e-6 {
        clamp_f64(20.0 * (p90 / p10).log10(), 6.0, 35.0)
    } else {
        18.0
    };
    let mut uv: Vec<f64> = Vec::with_capacity(nf);
    for i in 0..nf {
        if ap[i] >= 0.25 || hnr[i] < 4.0 || f0[i] <= 0.0 {
            uv.push(rms[i]);
        }
    }
    let n_uv = uv.len();
    if n_uv >= 5 {
        sort_f64_asc(&mut uv);
        let p20_uv = percentile_sorted(&uv, 0.20);
        if p20_uv > live_noise_rms {
            live_noise_rms = p20_uv;
        }
    }
    let max_noise_cap = if n_uv > ((0.80 * (nf as f64)) as usize) {
        0.65 * live_p95
    } else {
        0.18 * live_p95
    };
    if live_noise_rms > max_noise_cap {
        live_noise_rms = max_noise_cap;
    }

    let ng_mult = clamp_f64(noise_gate_mult, VGA_GATE_QUIET, VGA_GATE_NOISY);
    let ng_clip = ng_mult.min(1.3);
    let eth = (0.015 * ng_mult)
        .max(0.08 * live_p95 * ng_clip)
        .max(1.85 * live_noise_rms * ng_mult);

    let mut lv_flag = vec![false; nf];
    for i in 0..nf {
        if rms[i] >= eth && zcr[i] < 0.35 && ap[i] < 0.18 && hnr[i] >= 2.0 && f0[i] > 65.0 {
            if f0[i] < 140.0 && i * hop + w <= win_n && frame_diff_ratio_f64(&x, i * hop, w) < 0.060
            {
                continue;
            }
            lv_flag[i] = true;
        }
    }
    if nf >= 3 {
        for i in 0..nf {
            if !lv_flag[i] {
                continue;
            }
            let left_on = i > 0 && lv_flag[i - 1];
            let right_on = i + 1 < nf && lv_flag[i + 1];
            if !left_on && !right_on {
                lv_flag[i] = false;
            }
        }
    }

    let mut vf0: Vec<f64> = Vec::new();
    let mut vidx: Vec<usize> = Vec::new();
    for i in 0..nf {
        if lv_flag[i] {
            vf0.push(f0[i]);
            vidx.push(i);
        }
    }
    let nv = vf0.len();
    out.voiced_count = nv;
    let voiced_frac = (nv as f64) / (nf as f64);
    out.voiced_s = if total_samples > max_tail {
        out.elapsed_s * voiced_frac
    } else {
        (nv as f64) * 0.020
    };
    if nv == 0 {
        return out;
    }

    // Harmonic octave-doubling guard & despiker
    if win_n >= 640 {
        let mut hann_lv = [0.0f64; 640];
        let mut seg_w = [0.0f64; 640];
        let mut w_sum = 0.0f64;
        for (n, h) in hann_lv.iter_mut().enumerate() {
            let v = 0.5 * (1.0 - (2.0 * PI * (n as f64) / 639.0).cos());
            *h = v;
            w_sum += v;
        }
        let inv_hw = if w_sum > 1e-12 { 1.0 / (w_sum * 0.5) } else { 0.0 };
        if inv_hw > 0.0 {
            for k in 0..nv {
                if vf0[k] <= 156.0 {
                    continue;
                }
                let s = (vidx[k] * hop).min(win_n - 640);
                for n in 0..640 {
                    seg_w[n] = x[s + n] * hann_lv[n];
                }
                let vh1 = local_harmonic_peak_prewin(&seg_w, inv_hw, 16000, vf0[k]);
                if vh1 > 1e-9 {
                    let vh05 = local_harmonic_peak_prewin(&seg_w, inv_hw, 16000, 0.5 * vf0[k]);
                    if (vh05 / vh1) > 0.45 {
                        let vh15 = local_harmonic_peak_prewin(&seg_w, inv_hw, 16000, 1.5 * vf0[k]);
                        if (vh15 / vh1) > 0.25 {
                            vf0[k] *= 0.5;
                            f0[vidx[k]] = vf0[k];
                        }
                    }
                }
            }
        }
    }

    for k in 1..nv.saturating_sub(1) {
        if vidx[k] != vidx[k - 1] + 1 || vidx[k + 1] != vidx[k] + 1 {
            continue;
        }
        let fl = vf0[k - 1];
        let fc = vf0[k];
        let fr = vf0[k + 1];
        if fl <= 65.0 || fc <= 65.0 || fr <= 65.0 {
            continue;
        }
        if (12.0 * (fl / fr).log2()).abs() <= 2.5 {
            let rref = (fl * fr).sqrt();
            let rat = fc / rref;
            if (1.88..=2.12).contains(&rat) && fc * 0.5 >= 65.0 {
                vf0[k] = fc * 0.5;
                f0[vidx[k]] = vf0[k];
            } else if (0.47..=0.53).contains(&rat) && fc * 2.0 <= 440.0 {
                vf0[k] = fc * 2.0;
                f0[vidx[k]] = vf0[k];
            }
        }
    }

    let mut raw_cur_f0 = -1.0f64;
    let lo_i = nf.saturating_sub(6);
    for i in (lo_i..nf).rev() {
        if lv_flag[i] {
            raw_cur_f0 = f0[i];
            break;
        }
    }

    let mut cand_s = Vec::new();
    let mut cand_f0 = Vec::new();
    for &i in &vidx {
        if ap[i] < 0.10 && hnr[i] > 7.0 {
            let s = i * hop;
            if s + 640 <= win_n {
                cand_f0.push(f0[i]);
                cand_s.push(s);
            }
        }
    }

    let mut clean_s = Vec::with_capacity(32);
    let mut clean_f0s = Vec::with_capacity(32);
    if cand_s.len() <= 32 {
        clean_s.extend_from_slice(&cand_s);
        clean_f0s.extend_from_slice(&cand_f0);
    } else {
        for m in 0..32 {
            let idx = (m * (cand_s.len() - 1)) / 31;
            clean_s.push(cand_s[idx]);
            clean_f0s.push(cand_f0[idx]);
        }
    }
    let n_cl = clean_s.len();
    let pre_med = median_copy(&vf0);

    let mut f1a = Vec::with_capacity(32);
    let mut f2a = Vec::with_capacity(32);
    let mut f3a = Vec::with_capacity(32);
    let mut f4a = Vec::with_capacity(32);
    let mut vtla = Vec::with_capacity(32);
    let mut has_hh = false;
    let mut hh_med = 0.0f64;

    if n_cl > 0 {
        let mut h1 = vec![0.0f64; n_cl];
        let mut h2 = vec![0.0f64; n_cl];
        dft_harmonics_batch(
            &x,
            16000,
            &clean_s,
            &clean_f0s,
            640,
            None,
            None,
            Some(&mut h1),
            Some(&mut h2),
            None,
        );
        let lpc_ord = if sr < 12000 {
            12
        } else if pre_med >= 215.0 {
            14
        } else {
            16
        };
        let lpc_stride = lpc_ord + 1;
        let max_pole = (0.94 * 0.5 * (sr as f64)).min(4700.0);
        let (coeffs, val) = lpc_autocorr_batch(&x, &clean_s, 400, lpc_ord, 0.97);
        let mut p_f1 = vec![-1.0f64; n_cl];
        let mut p_f2 = vec![-1.0f64; n_cl];
        for p in 0..n_cl {
            if !val[p] {
                continue;
            }
            let c_slice = &coeffs[p * lpc_stride..(p + 1) * lpc_stride];
            let (poles_arr, poles_n) = extract_pole_formants(c_slice, lpc_ord, 16000, max_pole);
            let poles = &poles_arr[..poles_n];
            let (fa, fb, fc, fd) =
                assign_band_formants_ex(Some(c_slice), lpc_ord, 16000, poles, poles, clean_f0s[p]);
            p_f1[p] = fa;
            p_f2[p] = fb;
            if fa > 0.0 {
                f1a.push(fa);
            }
            if fb > 0.0 {
                f2a.push(fb);
            }
            if fc > 0.0 {
                f3a.push(fc);
            }
            if fd > 0.0 && sr >= 10000 {
                f4a.push(fd);
            }
            if fa > 0.0 && fb > 0.0 && fc > 0.0 && fd > 0.0 && sr >= 10000 && fa < fb && fb < fc && fc < fd {
                let df = (0.5 * fa + 1.5 * fb + 2.5 * fc + 3.5 * fd) / 21.0;
                let vtl = 35000.0 / (2.0 * df);
                if (11.5..=21.0).contains(&vtl) {
                    vtla.push(vtl);
                }
            }
        }
        let mut hhd = Vec::with_capacity(n_cl);
        for p in 0..n_cl {
            if h1[p] > 1e-9 && h2[p] > 1e-9 {
                let mut d = 20.0 * (h1[p] / h2[p]).log10();
                d -= h1_h2_formant_corr_db(clean_f0s[p], p_f1[p], p_f2[p]);
                hhd.push(d);
            }
        }
        if !hhd.is_empty() {
            has_hh = true;
            hh_med = median_copy(&hhd);
        }
    }

    if raw_cur_f0 > 0.0 {
        out.cur_f0 = (raw_cur_f0 * 10.0).round() / 10.0;
    }

    let mut modal_live: Vec<f64> = Vec::with_capacity(nv);
    for k in 0..nv {
        let idx = vidx[k];
        let st_b = 12.0 * (pre_med.max(1e-6) / vf0[k].max(1e-6)).log2();
        let is_fry_lv = (vf0[k] < 90.0 && (st_b > 6.5 || (vf0[k] < 78.0 && ap[idx] > 0.12)))
            || (pre_med >= 155.0
                && vf0[k] < 138.0
                && st_b > 7.5
                && (ap[idx] > 0.085 || hnr[idx] < 10.0 || rms[idx] < 0.32 * live_p95));
        if !is_fry_lv {
            modal_live.push(vf0[k]);
        }
    }
    if modal_live.len() < 4 {
        modal_live.clear();
        modal_live.extend_from_slice(&vf0);
    }
    sort_f64_asc(&mut modal_live);
    let nm_live = modal_live.len();
    let f0_med = if (nm_live & 1) == 1 {
        modal_live[nm_live / 2]
    } else {
        0.5 * (modal_live[nm_live / 2 - 1] + modal_live[nm_live / 2])
    };
    let f0_p10 = percentile_sorted(&modal_live, 0.10);
    out.f0_median = (f0_med * 10.0).round() / 10.0;

    let f3m = if !f3a.is_empty() { median_copy(&f3a) } else { -1.0 };
    let f4m = if !f4a.is_empty() { median_copy(&f4a) } else { -1.0 };
    let f1m = if !f1a.is_empty() { median_copy(&f1a) } else { -1.0 };
    let f2m = if !f2a.is_empty() { median_copy(&f2a) } else { -1.0 };
    let vtlm = if !vtla.is_empty() { median_copy(&vtla) } else { -1.0 };
    if !f1a.is_empty() {
        out.f1 = f1m.round();
    }
    if !f2a.is_empty() {
        out.f2 = f2m.round();
    }
    if f3m > 0.0 {
        out.f3 = f3m.round();
    }
    if vtlm > 0.0 {
        out.vtl_cm = (vtlm * 100.0).round() / 100.0;
    } else if f1m > 0.0 && f2m > 0.0 && f3m > 0.0 && f1m < f2m && f2m < f3m {
        let df = (0.5 * f1m + 1.5 * f2m + 2.5 * f3m) / 8.75;
        let vtl = 35000.0 / (2.0 * df);
        if (11.5..=21.0).contains(&vtl) {
            out.vtl_cm = (vtl * 100.0).round() / 100.0;
        }
    } else if f3m > 0.0 {
        let vtl = 35000.0 / (2.0 * (f3m / 2.5));
        if (11.5..=21.0).contains(&vtl) {
            out.vtl_cm = (vtl * 100.0).round() / 100.0;
        }
    }

    let f1_open_live = if !f1a.is_empty() {
        sort_f64_asc(&mut f1a);
        upper_quartile_f1(&f1a)
    } else {
        -1.0
    };
    let f2_p75_live = if !f2a.is_empty() {
        sort_f64_asc(&mut f2a);
        percentile_sorted(&f2a, 0.75)
    } else {
        -1.0
    };

    let f0_inst = if out.cur_f0 > 0.0 { out.cur_f0 } else { f0_med };
    let mut z_inst = clamp_f64(12.0 * (f0_inst / 160.0).log2() / 1.5, -4.5, 4.5);
    if f3m > 0.0 {
        z_inst = 0.72 * z_inst + 0.28 * clamp_f64((f3m - 2685.0) / 150.0, -3.0, 3.0);
    }
    out.cur_female_pct = if out.cur_f0 > 0.0 {
        (sigmoid(z_inst) * 1000.0).round() / 10.0
    } else {
        -1.0
    };

    let eff_live_bw: i32 = if sr >= 16000 { 8000 } else { (sr / 2) as i32 };
    let sc_all = compute_calibrated_scores(
        nv * 2,
        nm_live * 2,
        n_cl,
        live_snr,
        eff_live_bw,
        0.0,
        f0_med,
        f0_p10,
        f3m,
        if eff_live_bw >= 5000 { f4m } else { -1.0 },
        if out.vtl_cm > 0.0 { out.vtl_cm } else { -1.0 },
        f1_open_live,
        f2_p75_live,
        has_hh,
        hh_med,
        0,
        -1.0,
    );
    out.overall_female_pct = sc_all.female_pct;
    out.overall_male_pct = sc_all.male_pct;
    out
}

/// Incremental live voiced-duration counter on int16 PCM slices.
pub fn count_voiced_sec_i16(raw_pcm: &[i16], sr: u32, ref_peak: f64, noise_gate_mult: f64) -> f64 {
    if raw_pcm.is_empty() || !(4000..=384_000).contains(&sr) {
        return 0.0;
    }
    let n = raw_pcm.len();
    let mean = raw_pcm.iter().map(|&v| (v as f64) / 32768.0).sum::<f64>() / (n as f64);
    let ref_pk = if ref_peak.is_finite() && ref_peak > 1e-6 {
        ref_peak
    } else {
        0.0
    };
    let mut max_abs = ref_pk.max(1e-6);
    let mut flt = Vec::with_capacity(n);
    for &s in raw_pcm {
        let v = (s as f64) / 32768.0 - mean;
        let av = v.abs();
        if av > max_abs {
            max_abs = av;
        }
        flt.push(v as f32);
    }
    if max_abs < 0.0025 {
        return 0.0;
    }

    let Some(mut x) = resample_sinc_f32(&flt, sr, 16000) else {
        return 0.0;
    };
    let win_n = x.len();
    if win_n < 581 {
        return 0.0;
    }
    butterworth_hp70_f64(&mut x, 16000);
    let filt_max = x.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
    if (filt_max < 0.0025 && ref_pk < 0.0025) || filt_max < 1e-9 {
        return 0.0;
    }

    let mut vhist = [0usize; 256];
    let inv_m = 255.0 / filt_max;
    for &v in &x {
        let b = ((v.abs() * inv_m) as isize).clamp(0, 255) as usize;
        vhist[b] += 1;
    }
    let tgt_c = (0.995 * (win_n as f64)) as usize;
    let mut cum = 0usize;
    let mut pbin = 255usize;
    for (b, &cnt) in vhist.iter().enumerate() {
        cum += cnt;
        if cum >= tgt_c {
            pbin = b;
            break;
        }
    }
    let p995 = filt_max * (((pbin + 1) as f64) / 256.0);
    let mut norm_ref = p995.max(0.30 * filt_max);
    if ref_pk > 0.0 && norm_ref < 0.35 * ref_pk {
        norm_ref = 0.35 * ref_pk;
    }
    if norm_ref < 0.0025 {
        return 0.0;
    }
    let sc = (0.85 / norm_ref).min(25.0);
    for v in &mut x {
        *v = soft_limit_095(*v * sc);
    }

    let hop = 320usize;
    let w = 320usize;
    let tau_min = 36usize;
    let tau_max = 260usize;
    if win_n <= w + tau_max {
        return 0.0;
    }
    let nf = (win_n - w - tau_max) / hop;
    if nf == 0 {
        return 0.0;
    }

    let yin = yin_pitch_track(&x, 16000, hop, w, tau_min, tau_max, nf);
    let mut rs = yin.rms.clone();
    sort_f64_asc(&mut rs);
    let live_p95 = percentile_sorted(&rs, 0.95);
    let mut noise_rms = percentile_sorted(&rs, 0.10);
    let mut uv: Vec<f64> = Vec::with_capacity(nf);
    for i in 0..nf {
        if yin.ap[i] >= 0.25 || yin.hnr[i] < 4.0 || yin.f0[i] <= 0.0 {
            uv.push(yin.rms[i]);
        }
    }
    let n_uv = uv.len();
    if n_uv >= 5 {
        sort_f64_asc(&mut uv);
        let p20_uv = percentile_sorted(&uv, 0.20);
        if p20_uv > noise_rms {
            noise_rms = p20_uv;
        }
    }
    let max_noise_cap = if n_uv > ((0.80 * (nf as f64)) as usize) {
        0.65 * live_p95
    } else {
        0.18 * live_p95
    };
    if noise_rms > max_noise_cap {
        noise_rms = max_noise_cap;
    }

    let gm = clamp_f64(
        if noise_gate_mult > 0.1 { noise_gate_mult } else { 1.0 },
        VGA_GATE_QUIET,
        VGA_GATE_NOISY,
    );
    let ng_clip = gm.min(1.3);
    let eth = (0.015 * gm)
        .max(0.08 * live_p95 * ng_clip)
        .max(1.85 * noise_rms * gm);

    let mut lv_flag = vec![false; nf];
    for i in 0..nf {
        if yin.rms[i] >= eth
            && yin.zcr[i] < 0.35
            && yin.ap[i] < 0.18
            && yin.hnr[i] >= 2.0
            && yin.f0[i] > 65.0
        {
            if yin.f0[i] < 140.0
                && i * hop + w <= win_n
                && frame_diff_ratio_f64(&x, i * hop, w) < 0.060
            {
                continue;
            }
            lv_flag[i] = true;
        }
    }
    if nf >= 3 {
        for i in 0..nf {
            if !lv_flag[i] {
                continue;
            }
            let left_on = i > 0 && lv_flag[i - 1];
            let right_on = i + 1 < nf && lv_flag[i + 1];
            if !left_on && !right_on {
                lv_flag[i] = false;
            }
        }
    }
    let nv = lv_flag.iter().filter(|&&f| f).count();
    (nv as f64) * 0.020
}
