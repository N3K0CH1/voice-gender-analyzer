//! FFT-cached spectral noise reduction and hum/low-frequency frame difference ratio.

use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

use realfft::{num_complex::Complex, ComplexToReal, RealFftPlanner, RealToComplex};

use crate::conditioning::butterworth_hp70_f64;
use super::math::{clamp_f64, percentile_sorted, sort_f64_asc};

pub(crate) fn frame_diff_ratio_f64(x: &[f64], start: usize, win_len: usize) -> f64 {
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

pub(crate) fn cached_real_fft_plans(nfft: usize) -> &'static RealFftPair {
    debug_assert!(
        nfft == 512 || nfft == 1024,
        "cached_real_fft_plans only supports 512 or 1024, got {nfft}"
    );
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
pub(crate) fn should_spectral_denoise_f64(buf: &[f64], sr: u32) -> bool {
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
    spectral_denoise_unchecked_f64(buf, sr)
}

/// Runs STFT Wiener spectral denoising directly after the caller has already verified
/// `should_spectral_denoise_f64` (avoids duplicate RMS+sort pass on the 16 kHz primary track).
pub(crate) fn spectral_denoise_unchecked_f64(buf: &mut [f64], sr: u32) -> bool {
    for s in buf.iter_mut() {
        if !s.is_finite() {
            *s = 0.0;
        }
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

    let mut frame_offs: Vec<usize> = (0..n_stft).map(|t| t * hop).collect();
    if let Some(&last_off) = frame_offs.last() {
        let tail_off = n.saturating_sub(nfft);
        if last_off < tail_off {
            frame_offs.push(tail_off);
        }
    }

    const ALPHA_DD: f64 = 0.90;
    const G_MIN: f64 = 0.25;
    for off in frame_offs {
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
///
/// Transactional semantics: returns `true` only when STFT spectral denoising was applied and
/// written back into `pcm`. On `false` (clean or too-short recordings), `pcm` is intentionally
/// left untouched so callers (e.g. `ConditionOptions::default()`) apply DC removal + 70 Hz HPF
/// exactly once without double-filtering.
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
