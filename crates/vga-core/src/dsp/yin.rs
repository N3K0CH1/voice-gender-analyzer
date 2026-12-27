//! YIN pitch tracker, shared adaptive voicing gate, and octave-glitch despiker.

use realfft::num_complex::Complex;

use super::denoise::{cached_real_fft_plans, frame_diff_ratio_f64};
use super::math::{clamp_f64, percentile_sorted, sort_f64_asc};
use super::{VGA_GATE_NOISY, VGA_GATE_QUIET};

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

    // FFT-accelerated YIN cross-correlation (cached 512/1024-pt real FFT plans):
    // d[tau] = E_0 + E_tau - 2 * r[tau], reducing O(w_len * tau_max) -> O(N log N) per frame
    // while keeping exact scalar fallback for extreme amplitudes (> 1e100) or non-standard windows.
    let seg_len = w_len + tau_max;
    let use_fft_plan = tau_max >= 32 && seg_len <= 1024;
    let fft_n = if seg_len <= 512 { 512 } else { 1024 };
    let fft_bins = fft_n / 2 + 1;
    let inv_fft_n = 1.0 / (fft_n as f64);
    let fft_plans = if use_fft_plan {
        Some(cached_real_fft_plans(fft_n))
    } else {
        None
    };
    let mut fft_a = if use_fft_plan { vec![0.0f64; fft_n] } else { Vec::new() };
    let mut fft_b = if use_fft_plan { vec![0.0f64; fft_n] } else { Vec::new() };
    let mut spec_a = if use_fft_plan {
        vec![Complex::new(0.0f64, 0.0f64); fft_bins]
    } else {
        Vec::new()
    };
    let mut spec_b = if use_fft_plan {
        vec![Complex::new(0.0f64, 0.0f64); fft_bins]
    } else {
        Vec::new()
    };
    let mut corr_out = if use_fft_plan { vec![0.0f64; fft_n] } else { Vec::new() };
    let mut r2c_scratch = fft_plans.map(|(r2c, _)| r2c.make_scratch_vec()).unwrap_or_default();
    let mut c2r_scratch = fft_plans.map(|(_, c2r)| c2r.make_scratch_vec()).unwrap_or_default();
    let mut sq_pref = if use_fft_plan { vec![0.0f64; seg_len + 1] } else { Vec::new() };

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

        let seg = &x[start..start + seg_len];
        let mut max_abs = 0.0f64;
        let mut seg_sum = 0.0f64;
        let mut has_non_finite = false;
        for &v in seg {
            if !v.is_finite() {
                has_non_finite = true;
                break;
            }
            seg_sum += v;
            let av = v.abs();
            if av > max_abs {
                max_abs = av;
            }
        }
        if !rms.is_finite() || rms < 0.004 || has_non_finite {
            out_f0[f] = -1.0;
            out_ap[f] = 1.0;
            out_hnr[f] = -10.0;
            continue;
        }

        let seg_mean = seg_sum / (seg_len as f64);
        d[0] = 0.0;
        let mut overflowed = false;
        if let Some((r2c, c2r)) = fft_plans.filter(|_| max_abs <= 1e100) {
            sq_pref[0] = 0.0;
            for (i, &v) in seg.iter().enumerate() {
                let zm = v - seg_mean;
                sq_pref[i + 1] = sq_pref[i] + zm * zm;
                if i < w_len {
                    fft_a[i] = zm;
                }
                fft_b[i] = zm;
            }
            if !sq_pref[seg_len].is_finite()
                || sq_pref[seg_len] <= 1e-24 * max_abs * max_abs
            {
                out_f0[f] = -1.0;
                out_ap[f] = 1.0;
                out_hnr[f] = -10.0;
                continue;
            }
            fft_a[w_len..].fill(0.0);
            fft_b[seg_len..].fill(0.0);

            if r2c.process_with_scratch(&mut fft_a, &mut spec_a, &mut r2c_scratch).is_ok()
                && r2c.process_with_scratch(&mut fft_b, &mut spec_b, &mut r2c_scratch).is_ok()
            {
                for k in 0..fft_bins {
                    let a = spec_a[k];
                    let b = spec_b[k];
                    // conj(A[k]) * B[k] -> inverse FFT at tau yields N * sum_{m=0..w_len} a[m] * b[m + tau]
                    spec_a[k] = Complex::new(a.re * b.re + a.im * b.im, a.re * b.im - a.im * b.re);
                }
                // Enforce purely real DC and Nyquist bins required by realfft's ComplexToReal
                spec_a[0].im = 0.0;
                spec_a[fft_bins - 1].im = 0.0;
                if c2r.process_with_scratch(&mut spec_a, &mut corr_out, &mut c2r_scratch).is_ok() {
                    let e0 = sq_pref[w_len];
                    for tau in 1..=tau_max {
                        let e_tau = sq_pref[tau + w_len] - sq_pref[tau];
                        let r_tau = corr_out[tau] * inv_fft_n;
                        let e_sum = e0 + e_tau;
                        let val = e_sum - 2.0 * r_tau;
                        if !val.is_finite() {
                            overflowed = true;
                            break;
                        }
                        d[tau] = if val <= 1e-12 * e_sum { 0.0 } else { val };
                    }
                } else {
                    overflowed = true;
                }
            } else {
                overflowed = true;
            }
        } else {
            let base = &x[start..start + w_len];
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

        let sub15_max_tau = ((sr as usize) * 75) / 16_000;
        let t15 = (tau_e * 3).div_ceil(2);
        if tau_e > 0 && tau_e < sub15_max_tau && t15 + 2 <= tau_max && cmndf[tau_e] > 0.04 {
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
            let s2 = if frac_t > 0.0 && j2 + 1 < n_samples {
                x[j2] * (1.0 - frac_t) + x[j2 + 1] * frac_t
            } else {
                x[j2]
            };
            m1 += x[start + j];
            m2 += s2;
        }
        m1 /= w_len as f64;
        m2 /= w_len as f64;

        let mut e0 = 0.0f64;
        let mut et = 0.0f64;
        let mut cross = 0.0f64;
        for j in 0..w_len {
            let j2 = start + j + i_tau;
            let s2 = if frac_t > 0.0 && j2 + 1 < n_samples {
                x[j2] * (1.0 - frac_t) + x[j2 + 1] * frac_t
            } else {
                x[j2]
            };
            let v1 = x[start + j] - m1;
            let v2 = s2 - m2;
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


/// Parameters controlling the adaptive voicing & island gate (shared across offline, live, and voiced-counter).
pub(crate) struct VoicingGateParams {
    pub min_uv_samples: usize,
    pub ap_max: f64,
    pub bridge_dropouts: bool,
    pub min_island_len: usize,
}

pub(crate) struct VoicingGateResult {
    pub is_voiced: Vec<bool>,
    pub p95_rms: f64,
    pub p90_rms: f64,
    pub p10_rms: f64,
}

/// Shared adaptive noise floor, energy/aperiodicity/HNR/diff-ratio voicing gate,
/// optional 1-2 frame dropout bridging, and short-island rejection.
pub(crate) fn compute_adaptive_voicing_gate(
    x: &[f64],
    yin: &YinOutput,
    hop: usize,
    win: usize,
    noise_gate_mult: f64,
    params: VoicingGateParams,
) -> VoicingGateResult {
    let nf = yin.f0.len();
    let mut rs = yin.rms.clone();
    sort_f64_asc(&mut rs);
    let p95_rms = percentile_sorted(&rs, 0.95);
    let p90_rms = percentile_sorted(&rs, 0.90);
    let p10_rms = percentile_sorted(&rs, 0.10);
    let mut noise_rms = p10_rms;

    let mut uv: Vec<f64> = Vec::with_capacity(nf);
    for i in 0..nf {
        if yin.ap[i] >= 0.25 || yin.hnr[i] < 4.0 || yin.f0[i] <= 0.0 {
            uv.push(yin.rms[i]);
        }
    }
    let n_uv = uv.len();
    if n_uv >= params.min_uv_samples {
        sort_f64_asc(&mut uv);
        let p20_uv = percentile_sorted(&uv, 0.20);
        if p20_uv > noise_rms {
            noise_rms = p20_uv;
        }
    }
    let max_noise_cap = if n_uv > ((0.80 * (nf as f64)) as usize) {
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

    let mut is_voiced = vec![false; nf];
    for i in 0..nf {
        if yin.rms[i] >= energy_thresh
            && yin.zcr[i] < 0.35
            && yin.ap[i] < params.ap_max
            && yin.hnr[i] >= 2.0
            && yin.f0[i] > 65.0
        {
            if yin.f0[i] < 140.0
                && i * hop + win <= x.len()
                && frame_diff_ratio_f64(x, i * hop, win) < 0.060
            {
                continue;
            }
            is_voiced[i] = true;
        }
    }

    if params.bridge_dropouts {
        for i in 1..nf.saturating_sub(1) {
            if is_voiced[i] {
                continue;
            }
            let right_v = is_voiced[i + 1] || (i + 2 < nf && is_voiced[i + 2]);
            if is_voiced[i - 1]
                && right_v
                && yin.rms[i] >= 0.65 * energy_thresh
                && yin.zcr[i] < 0.40
                && yin.ap[i] < 0.28
                && yin.hnr[i] >= 0.5
                && yin.f0[i] > 65.0
            {
                if yin.f0[i] < 140.0
                    && i * hop + win <= x.len()
                    && frame_diff_ratio_f64(x, i * hop, win) < 0.060
                {
                    continue;
                }
                is_voiced[i] = true;
            }
        }
    }

    if params.min_island_len >= 2 && nf >= 3 {
        let mut i = 0usize;
        while i < nf {
            if !is_voiced[i] {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < nf && is_voiced[j] {
                j += 1;
            }
            if j - i < params.min_island_len {
                for slot in &mut is_voiced[i..j] {
                    *slot = false;
                }
            }
            i = j;
        }
    }

    VoicingGateResult {
        is_voiced,
        p95_rms,
        p90_rms,
        p10_rms,
    }
}

/// Single-frame octave glitch despiker shared across offline and live pitch tracks.
/// Returns the number of frames corrected.
pub(crate) fn despike_single_frame_octaves(
    f0: &mut [f64],
    is_voiced: &[bool],
    max_f0: f64,
) -> usize {
    let nf = f0.len();
    let mut fixes = 0usize;
    for i in 1..nf.saturating_sub(1) {
        if !is_voiced[i - 1] || !is_voiced[i] || !is_voiced[i + 1] {
            continue;
        }
        let fl = f0[i - 1];
        let fc = f0[i];
        let fr = f0[i + 1];
        if fl <= 65.0 || fc <= 65.0 || fr <= 65.0 {
            continue;
        }
        if (12.0 * (fl / fr).log2()).abs() <= 2.5 {
            let rref = (fl * fr).sqrt();
            let rat = fc / rref;
            if (1.88..=2.12).contains(&rat) && fc * 0.5 >= 65.0 {
                f0[i] = fc * 0.5;
                fixes += 1;
            } else if (0.47..=0.53).contains(&rat) && fc * 2.0 <= max_f0 {
                f0[i] = fc * 2.0;
                fixes += 1;
            }
        }
    }
    fixes
}
