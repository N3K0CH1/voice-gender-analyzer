//! Signal conditioning primitives: 70 Hz Butterworth HPF, Blackman-sinc LUT resampler,
//! impulse-resilient P99.5 normalization, soft-limiting, and multi-rate `AudioData` preparation.

use std::f64::consts::PI;
use std::sync::{Arc, Mutex, OnceLock};

use crate::error::VgaError;

pub const VGA_MAX_ANALYSIS_SECONDS: f64 = 90.0;

#[derive(Clone, Debug, Default)]
pub struct AudioData {
    pub x44: Vec<f64>,
    pub x16: Vec<f64>,
    pub x12: Vec<f64>,
    pub x10: Vec<f64>,
    pub total_duration_s: f64,
    pub analyzed_duration_s: f64,
    pub orig_sr: u32,
    pub orig_ch: u32,
    pub bit_rate: u32,
    pub orig_peak_dbfs: f64,
    pub orig_rms_dbfs: f64,
    pub clipped_pct: f64,
    pub snr_db: f64,
    pub gain_applied_db: f64,
    pub pre_denoised: bool,
    pub format_name: String,
    pub codec: String,
}

/// Explicit conditioning options passed to `prepare_audio_from_pcm_with_options`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConditionOptions {
    /// Marks audio as already spectrally denoised upstream (propagated to `AudioData.pre_denoised`).
    pub pre_denoised: bool,
    /// Skip the 70 Hz Butterworth HPF (only true when Rust's `denoise_live_pcm_f32` already ran HPF;
    /// OS-denoised Android mic input keeps `skip_hpf: false` so sub-70 Hz hum/rumble is still filtered).
    pub skip_hpf: bool,
}

impl ConditionOptions {
    /// Audio already passed through Rust's `denoise_live_pcm_f32` (both HPF + spectral denoise done).
    pub const fn rust_denoised() -> Self {
        Self {
            pre_denoised: true,
            skip_hpf: true,
        }
    }

    /// Audio denoised by the OS (e.g. Android `NoiseSuppressor`): skip duplicate spectral denoise,
    /// but still run the 70 Hz Butterworth HPF.
    pub const fn os_denoised() -> Self {
        Self {
            pre_denoised: true,
            skip_hpf: false,
        }
    }
}

#[inline]
pub fn soft_limit_095(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    let av = v.abs();
    if av <= 0.95 {
        return v;
    }
    let z = (av - 0.95) / 0.05;
    let e = if z > 20.0 { 0.0 } else { (-2.0 * z).exp() };
    let lim = (0.95 + 0.05 * ((1.0 - e) / (1.0 + e))).min(1.0);
    if v < 0.0 { -lim } else { lim }
}

trait BiquadSample: Copy {
    const ZERO_FLOOR: f64;
    fn to_finite_f64(self) -> f64;
    fn from_finite_f64(v: f64) -> Self;
}

impl BiquadSample for f32 {
    const ZERO_FLOOR: f64 = 1e-20;
    #[inline]
    fn to_finite_f64(self) -> f64 {
        if self.is_finite() { self as f64 } else { 0.0 }
    }
    #[inline]
    fn from_finite_f64(v: f64) -> Self {
        if v.is_finite() && v.abs() >= Self::ZERO_FLOOR && (v as f32).is_finite() {
            v as f32
        } else {
            0.0
        }
    }
}

impl BiquadSample for f64 {
    const ZERO_FLOOR: f64 = 1e-30;
    #[inline]
    fn to_finite_f64(self) -> f64 {
        if self.is_finite() { self } else { 0.0 }
    }
    #[inline]
    fn from_finite_f64(v: f64) -> Self {
        if v.is_finite() && v.abs() >= Self::ZERO_FLOOR { v } else { 0.0 }
    }
}

fn butterworth_hp70_generic<T: BiquadSample>(buf: &mut [T], sr: u32) {
    if buf.is_empty() || sr <= 160 {
        return;
    }
    let w0 = (2.0 * PI * 70.0 / (sr as f64)).min(PI * 0.45);
    let c = w0.cos();
    let s = w0.sin();
    let alpha = s / (2.0 * 0.707_106_781_186_547_5);
    let a0 = 1.0 + alpha;
    let b0 = ((1.0 + c) * 0.5) / a0;
    let b1 = (-(1.0 + c)) / a0;
    let b2 = ((1.0 + c) * 0.5) / a0;
    let a1 = (-2.0 * c) / a0;
    let a2 = (1.0 - alpha) / a0;

    let x0 = buf[0].to_finite_f64();
    let mut z1 = -b0 * x0;
    let mut z2 = b2 * x0;
    for sample in buf.iter_mut() {
        let x = sample.to_finite_f64();
        let y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        if !z1.is_finite() || z1.abs() < 1e-30 {
            z1 = 0.0;
        }
        if !z2.is_finite() || z2.abs() < 1e-30 {
            z2 = 0.0;
        }
        *sample = T::from_finite_f64(y);
    }
}

/// 2nd-order 70 Hz Butterworth high-pass filter (Transposed Direct Form II, zero-DC init).
pub fn butterworth_hp70_f32(buf: &mut [f32], sr: u32) {
    butterworth_hp70_generic(buf, sr);
}

/// 2nd-order 70 Hz Butterworth high-pass filter on f64 buffer.
pub fn butterworth_hp70_f64(buf: &mut [f64], sr: u32) {
    butterworth_hp70_generic(buf, sr);
}

/// Impulse-resilient P99.5 amplitude reference computed via a 256-bin histogram on `samples`.
/// Floored at `0.30 * peak_ref` so sparse transients never over-amplify quiet speech.
pub(crate) fn p995_norm_ref(samples: &[f64], peak_ref: f64) -> f64 {
    if samples.is_empty() || !peak_ref.is_finite() || peak_ref <= 1e-12 {
        return peak_ref.max(0.0);
    }
    let mut hist = [0usize; 256];
    let inv_pk = 255.0 / peak_ref;
    for &v in samples {
        let b = ((v.abs() * inv_pk) as isize).clamp(0, 255) as usize;
        hist[b] += 1;
    }
    let target_cnt = ((0.995 * (samples.len() as f64)) as usize).max(1);
    let mut cum = 0usize;
    let mut p_bin = 255usize;
    for (b, &cnt) in hist.iter().enumerate() {
        cum += cnt;
        if cum >= target_cnt {
            p_bin = b;
            break;
        }
    }
    let p995_abs = peak_ref * (((p_bin + 1) as f64) / 256.0);
    p995_abs.max(0.30 * peak_ref)
}

trait SampleF64: Copy {
    fn to_f64(self) -> f64;
}
impl SampleF64 for f64 {
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}
impl SampleF64 for f32 {
    #[inline]
    fn to_f64(self) -> f64 {
        self as f64
    }
}

/// Blackman-windowed sinc anti-aliased resampler using precomputed 2048-subdivision LUT.
pub fn resample_sinc_f64(in_f64: &[f64], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_generic(in_f64, sr_in, sr_out)
}

/// Blackman-windowed sinc resampler from f32 input to f64 output.
pub fn resample_sinc_f32(in_f32: &[f32], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_generic(in_f32, sr_in, sr_out)
}

const SINC_N_SUB: usize = 2048;

fn cached_blackman_sinc_lut(half_taps: usize, cutoff: f64) -> Arc<Vec<f64>> {
    type CacheEntry = ((usize, u64), Arc<Vec<f64>>);
    static LUT_CACHE: OnceLock<Mutex<Vec<CacheEntry>>> = OnceLock::new();
    let key = (half_taps, cutoff.to_bits());
    let lock = LUT_CACHE.get_or_init(|| Mutex::new(Vec::with_capacity(12)));
    if let Ok(guard) = lock.lock() {
        if let Some((_, lut)) = guard.iter().find(|(k, _)| *k == key) {
            return Arc::clone(lut);
        }
    }

    let tbl_len = half_taps * SINC_N_SUB + 2;
    let mut ktbl = vec![0.0f64; tbl_len];
    let two_fc = 2.0 * cutoff;
    let inv_sub = 1.0 / (SINC_N_SUB as f64);
    let inv_two_ht = 1.0 / (2.0 * (half_taps as f64));

    for (k, slot) in ktbl.iter_mut().enumerate() {
        let d = (k as f64) * inv_sub;
        if d > (half_taps as f64) {
            *slot = 0.0;
            continue;
        }
        let sinc_v = if d < 1e-9 {
            two_fc
        } else {
            let x = PI * two_fc * d;
            two_fc * x.sin() / x
        };
        let u = 0.5 + d * inv_two_ht;
        let win = 0.42 - 0.5 * (2.0 * PI * u).cos() + 0.08 * (4.0 * PI * u).cos();
        *slot = sinc_v * win;
    }

    let arc = Arc::new(ktbl);
    if let Ok(mut guard) = lock.lock() {
        if let Some((_, existing)) = guard.iter().find(|(k, _)| *k == key) {
            return Arc::clone(existing);
        }
        if guard.len() >= 24 {
            guard.remove(0);
        }
        guard.push((key, Arc::clone(&arc)));
    }
    arc
}

fn resample_sinc_generic<T: SampleF64>(input: &[T], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    let n_in = input.len();
    if n_in == 0 || n_in > 40_000_000 || sr_in == 0 || sr_out == 0 {
        return None;
    }
    if sr_in == sr_out {
        let mut out = Vec::with_capacity(n_in);
        for &raw in input {
            let v = raw.to_f64();
            out.push(if v.is_finite() && v.abs() >= 1e-30 { v } else { 0.0 });
        }
        return Some(out);
    }

    let ratio = (sr_in as f64) / (sr_out as f64);
    let cutoff = if sr_out < sr_in {
        0.45 * (sr_out as f64) / (sr_in as f64)
    } else {
        0.475
    };
    let half_taps: usize = if sr_out < sr_in {
        ((8.0 / (2.0 * cutoff)).ceil() as usize).clamp(6, 256)
    } else {
        20
    };

    let n_out_f = ((n_in as f64) * (sr_out as f64) / (sr_in as f64) + 1e-9).floor();
    if !n_out_f.is_finite() || n_out_f < 1.0 || n_out_f > 40_000_000.0 {
        return None;
    }
    let n_out = n_out_f as usize;

    // Pre-check once whether any input sample is non-finite so the hot inner convolution loop
    // has zero per-tap `is_finite()` branches on clean signals.
    let has_non_finite = input.iter().any(|&x| !x.to_f64().is_finite());
    let ktbl = cached_blackman_sinc_lut(half_taps, cutoff);

    let sub_scale = SINC_N_SUB as f64;
    let max_k = half_taps * SINC_N_SUB;
    let mut out = Vec::with_capacity(n_out);

    for i in 0..n_out {
        let center = (i as f64) * ratio;
        let c_idx = center as usize;
        let j_start = (c_idx + 1).saturating_sub(half_taps);
        let j_end = (c_idx + half_taps).min(n_in - 1);

        let mut acc = 0.0f64;
        let mut wsum = 0.0f64;
        if has_non_finite {
            for (j, &raw) in input.iter().enumerate().take(j_end + 1).skip(j_start) {
                let ad = (center - (j as f64)).abs() * sub_scale;
                let ki = ad as usize;
                if ki >= max_k {
                    continue;
                }
                let frac = ad - (ki as f64);
                let w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                let sv = raw.to_f64();
                // Always accumulate kernel weight (treating non-finite samples as 0.0) so sidelobe
                // cancellation cannot collapse `wsum` near 0 and amplify `acc / wsum` into a spike.
                if sv.is_finite() {
                    acc += sv * w;
                }
                wsum += w;
            }
        } else {
            for (j, &raw) in input.iter().enumerate().take(j_end + 1).skip(j_start) {
                let ad = (center - (j as f64)).abs() * sub_scale;
                let ki = ad as usize;
                if ki >= max_k {
                    continue;
                }
                let frac = ad - (ki as f64);
                let w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                acc += raw.to_f64() * w;
                wsum += w;
            }
        }
        let fb = input[c_idx.min(n_in - 1)].to_f64();
        let val = if wsum > 1e-12 { acc / wsum } else { fb };
        out.push(if val.is_finite() && val.abs() >= 1e-30 {
            val
        } else {
            0.0
        });
    }
    Some(out)
}


/// Condition mono f32 PCM into multi-rate normalized `AudioData` (44.1 / 16 / 12 / 10 kHz)
/// with explicit `ConditionOptions`.
#[allow(clippy::too_many_arguments)]
pub fn prepare_audio_from_pcm_with_options(
    mono: &[f32],
    orig_sr: u32,
    orig_ch: u32,
    bit_rate: u32,
    total_dur: f64,
    fmt_name: &str,
    codec_name: &str,
    opts: ConditionOptions,
) -> Result<AudioData, VgaError> {
    let already_dn = opts.pre_denoised;
    let eff_codec = codec_name;
    if mono.is_empty() || !(4000..=384_000).contains(&orig_sr) {
        return Err(VgaError::UnsupportedSampleRate);
    }

    let max_n = (VGA_MAX_ANALYSIS_SECONDS * (orig_sr as f64)) as usize;
    let use_n = mono.len().min(max_n);
    let analyzed_dur = (use_n as f64) / (orig_sr as f64);
    if analyzed_dur < 0.25 {
        return Err(VgaError::TooShort {
            duration_s: analyzed_dur,
        });
    }

    let mut clean_mono = Vec::with_capacity(use_n);
    let mut clipped_cnt: usize = 0;
    let mut dc_sum = 0.0f64;
    let clip_thr = 32755.0f64 / 32768.0;
    for &raw in &mono[..use_n] {
        let v = if raw.is_finite() { raw as f64 } else { 0.0 };
        if v.abs() >= clip_thr {
            clipped_cnt += 1;
        }
        dc_sum += v;
        clean_mono.push(v as f32);
    }
    let dc_mean = dc_sum / (use_n as f64);

    let mut orig_max_abs = 0.0f64;
    let mut orig_sum_sq = 0.0f64;
    for s in clean_mono.iter_mut() {
        let v = ((*s as f64) - dc_mean).clamp(-1e12, 1e12);
        let av = v.abs();
        if av > orig_max_abs {
            orig_max_abs = av;
        }
        orig_sum_sq += v * v;
        *s = if v.is_finite() && (v as f32).is_finite() {
            v as f32
        } else {
            0.0
        };
    }

    if !opts.skip_hpf {
        butterworth_hp70_f32(&mut clean_mono, orig_sr);
    }

    let mut max_abs = 0.0f64;
    for &s in &clean_mono {
        let av = (s as f64).abs();
        if av.is_finite() && av > max_abs {
            max_abs = av;
        }
    }
    if max_abs < 0.0005 {
        return Err(VgaError::SilentAudio);
    }

    let use_parallel = clean_mono.len() >= 16_000;
    let (mut x44, mut x16, mut x12, mut x10) = if orig_sr > 48_000 {
        let x44 = resample_sinc_f32(&clean_mono, orig_sr, 44100).ok_or(VgaError::ResampleFailed)?;
        let (a, b, c) = if use_parallel {
            std::thread::scope(|s| {
                let x44_ref = x44.as_slice();
                let h16 = s.spawn(move || resample_sinc_f64(x44_ref, 44100, 16000));
                let h12 = s.spawn(move || resample_sinc_f64(x44_ref, 44100, 12000));
                let c = resample_sinc_f64(x44_ref, 44100, 10000);
                (
                    h16.join().ok().flatten(),
                    h12.join().ok().flatten(),
                    c,
                )
            })
        } else {
            (
                resample_sinc_f64(&x44, 44100, 16000),
                resample_sinc_f64(&x44, 44100, 12000),
                resample_sinc_f64(&x44, 44100, 10000),
            )
        };
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (x44, a, b, c),
            _ => return Err(VgaError::ResampleFailed),
        }
    } else if use_parallel {
        let (x44_o, a, b, c) = std::thread::scope(|s| {
            let src = clean_mono.as_slice();
            let h44 = s.spawn(move || resample_sinc_f32(src, orig_sr, 44100));
            let h16 = s.spawn(move || resample_sinc_f32(src, orig_sr, 16000));
            let h12 = s.spawn(move || resample_sinc_f32(src, orig_sr, 12000));
            let c = resample_sinc_f32(src, orig_sr, 10000);
            (
                h44.join().ok().flatten(),
                h16.join().ok().flatten(),
                h12.join().ok().flatten(),
                c,
            )
        });
        match (x44_o, a, b, c) {
            (Some(x44), Some(a), Some(b), Some(c)) => (x44, a, b, c),
            _ => return Err(VgaError::ResampleFailed),
        }
    } else {
        let x44 = resample_sinc_f32(&clean_mono, orig_sr, 44100).ok_or(VgaError::ResampleFailed)?;
        let a = resample_sinc_f32(&clean_mono, orig_sr, 16000);
        let b = resample_sinc_f32(&clean_mono, orig_sr, 12000);
        let c = resample_sinc_f32(&clean_mono, orig_sr, 10000);
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (x44, a, b, c),
            _ => return Err(VgaError::ResampleFailed),
        }
    };

    if x16.len() < 4000 {
        return Err(VgaError::TooShort {
            duration_s: (x16.len() as f64) / 16000.0,
        });
    }

    let orig_peak_dbfs = (20.0 * orig_max_abs.max(1e-9).log10() * 10.0).round() / 10.0;
    let orig_rms = (orig_sum_sq / (use_n as f64)).sqrt();
    let orig_rms_dbfs = (20.0 * orig_rms.max(1e-9).log10() * 10.0).round() / 10.0;
    let clipped_pct = ((100.0 * (clipped_cnt as f64) / (use_n as f64)) * 1000.0).round() / 1000.0;

    // SNR estimate on 20 ms non-overlapping frames of x16
    let step = 320usize;
    let n_frm = x16.len().saturating_sub(step) / step;
    let snr_db = if n_frm >= 10 {
        let mut frm = Vec::with_capacity(n_frm);
        for f in 0..n_frm {
            let st = f * step;
            let mut ss = 0.0f64;
            for &v in &x16[st..st + step] {
                ss += v * v;
            }
            frm.push((ss / (step as f64)).sqrt());
        }
        frm.sort_by(|a, b| a.total_cmp(b));
        let p90 = frm[(0.90 * ((n_frm - 1) as f64)) as usize].max(1e-6);
        let p05 = frm[(0.05 * ((n_frm - 1) as f64)) as usize].max(1e-6);
        ((20.0 * (p90 / p05).log10()).clamp(0.0, 60.0) * 10.0).round() / 10.0
    } else {
        20.0
    };

    // Impulse-resilient P99.5 normalization + soft limiter at 0.95
    let mut peak_scale_ref = max_abs;
    for &v in &x44 {
        let av = v.abs();
        if av.is_finite() && av > peak_scale_ref {
            peak_scale_ref = av;
        }
    }
    for &v in &x16 {
        let av = v.abs();
        if av.is_finite() && av > peak_scale_ref {
            peak_scale_ref = av;
        }
    }
    let norm_ref = p995_norm_ref(&x16, peak_scale_ref);
    let scale = (0.85 / norm_ref).min(50.0);
    let gain_applied_db = (20.0 * scale.log10() * 10.0).round() / 10.0;

    for v in x44.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x16.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x12.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x10.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }

    let tot_d = if total_dur > 0.0 && total_dur.is_finite() {
        total_dur.clamp(analyzed_dur, 86_400.0 * 365.0)
    } else {
        analyzed_dur
    };

    Ok(AudioData {
        x44,
        x16,
        x12,
        x10,
        total_duration_s: (tot_d * 100.0).round() / 100.0,
        analyzed_duration_s: (analyzed_dur * 100.0).round() / 100.0,
        orig_sr,
        orig_ch: orig_ch.max(1),
        bit_rate,
        orig_peak_dbfs,
        orig_rms_dbfs,
        clipped_pct,
        snr_db,
        gain_applied_db,
        pre_denoised: already_dn,
        format_name: if fmt_name.is_empty() {
            "audio".to_string()
        } else {
            fmt_name.to_string()
        },
        codec: if eff_codec.is_empty() {
            "pcm".to_string()
        } else {
            eff_codec.to_string()
        },
    })
}

/// Condition mono f32 PCM into multi-rate normalized `AudioData` (44.1 / 16 / 12 / 10 kHz).
#[allow(clippy::too_many_arguments)]
pub fn prepare_audio_from_pcm(
    mono: &[f32],
    orig_sr: u32,
    orig_ch: u32,
    bit_rate: u32,
    total_dur: f64,
    fmt_name: &str,
    codec_name: &str,
) -> Result<AudioData, VgaError> {
    prepare_audio_from_pcm_with_options(
        mono,
        orig_sr,
        orig_ch,
        bit_rate,
        total_dur,
        fmt_name,
        codec_name,
        ConditionOptions::default(),
    )
}
