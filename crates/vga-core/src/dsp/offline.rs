//! Complete 5-pillar offline voice gender & acoustic analysis pipeline.

use std::borrow::Cow;
use std::f64::consts::PI;

use realfft::num_complex::Complex;

use crate::conditioning::AudioData;
use crate::error::VgaError;
use super::denoise::{
    cached_real_fft_plans, should_spectral_denoise_f64, spectral_denoise_f64,
    spectral_denoise_unchecked_f64,
};
use super::formants::{
    assign_band_formants_ex, dft_harmonics_batch, estimate_bandwidth, extract_pole_formants,
    h1_h2_formant_corr_db, local_harmonic_peak_prewin, lpc_autocorr_batch, upper_quartile_f1,
};
use super::math::{
    clamp_f64, estimate_vtl_3f, estimate_vtl_4f, local_female_pct_from_f0_f3, median_copy,
    median_in_place, percentile_sorted, sort_f64_asc,
};
use super::scoring::compute_calibrated_scores;
use super::types::{PitchPt, TimelineSeg, VgaResult, VgaSummary, VowelPt};
use super::yin::{
    compute_adaptive_voicing_gate, despike_single_frame_octaves, yin_pitch_track,
    VoicingGateParams,
};
use super::{VGA_GATE_NOISY, VGA_GATE_QUIET};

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
        summary: VgaSummary {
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
            ..VgaSummary::default()
        },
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
            if spectral_denoise_unchecked_f64(&mut b16, 16000) {
                let mut b12 = a.x12.clone();
                let mut b10 = a.x10.clone();
                std::thread::scope(|s| {
                    let b12_mut = &mut b12;
                    let b10_mut = &mut b10;
                    s.spawn(move || {
                        spectral_denoise_f64(b12_mut, 12000);
                    });
                    spectral_denoise_f64(b10_mut, 10000);
                });
                out.noise_reduced = true;
                (Cow::Owned(b16), Cow::Owned(b12), Cow::Owned(b10))
            } else {
                (Cow::Borrowed(a.x16.as_slice()), Cow::Borrowed(a.x12.as_slice()), Cow::Borrowed(a.x10.as_slice()))
            }
        } else {
            (Cow::Borrowed(a.x16.as_slice()), Cow::Borrowed(a.x12.as_slice()), Cow::Borrowed(a.x10.as_slice()))
        };

    let yin = yin_pitch_track(&x16_w, sr16, hop16, w16, tau_min, tau_max, n_frames);
    let gate = compute_adaptive_voicing_gate(
        &x16_w,
        &yin,
        hop16,
        w16,
        noise_gate_mult,
        VoicingGateParams {
            min_uv_samples: 8,
            ap_max: 0.20,
            bridge_dropouts: true,
            min_island_len: 3,
        },
    );
    let is_voiced = gate.is_voiced;
    let p95_rms = gate.p95_rms;
    let ap_raw = yin.ap;
    let hnr_raw = yin.hnr;
    let rms_raw = yin.rms;
    let mut f0_corr = yin.f0;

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

    // Single-frame octave glitch despiker (shared with live mode)
    octave_fixes += despike_single_frame_octaves(&mut f0_corr, &is_voiced, 440.0);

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

    let compute_sibilants = || -> (usize, f64, f64, f64) {
        let mut sib_cog_raw = -1.0f64;
        let mut sib_frames = 0usize;
        let mut sib_cog_hz = 0.0f64;
        let mut sib_peak_hz = 0.0f64;
        // Sibilant /s/-/sh/ energy intentionally reads un-denoised `a.x44` because STFT Wiener
        // denoising attenuates voiceless HF frication while `compute_sibilants` estimates its own
        // high-frequency background noise floor (`bg_hf_samples`).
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
            let mut last_v: Option<usize> = None;
            for (idx, flag) in near_speech.iter_mut().enumerate() {
                if is_voiced[idx] {
                    last_v = Some(idx);
                }
                if last_v.is_some_and(|lv| idx - lv <= 55) {
                    *flag = true;
                }
            }
            last_v = None;
            for idx in (0..n_frames).rev() {
                if is_voiced[idx] {
                    last_v = Some(idx);
                }
                if last_v.is_some_and(|lv| lv - idx <= 55) {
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

            sib_frames = sib_c.len();
            if sib_c.len() >= 2 {
                sib_cog_raw = median_copy(&sib_c);
                let sib_peak_raw = median_copy(&sib_p);
                sib_cog_hz = sib_cog_raw.round();
                sib_peak_hz = sib_peak_raw.round();
            }
        }
        (sib_frames, sib_cog_raw, sib_cog_hz, sib_peak_hz)
    };

    let mut ff_f1 = vec![-1.0f64; n_frames];
    let mut ff_f2 = vec![-1.0f64; n_frames];
    let mut ff_f3 = vec![-1.0f64; n_frames];
    let mut ff_f4 = vec![-1.0f64; n_frames];

    let mut f1_v: Vec<f64> = Vec::new();
    let mut f2_v: Vec<f64> = Vec::new();
    let mut f3_v: Vec<f64> = Vec::new();
    let mut f4_v: Vec<f64> = Vec::new();
    let mut df_v: Vec<f64> = Vec::new();

    let eff_bw = out.effective_bandwidth_hz;
    let ((sib_frames, sib_cog_raw, sib_cog_hz, sib_peak_hz), (c10, v10, c12, v12)) =
        std::thread::scope(|s| {
            let sib_handle = if n_frames >= 50 {
                Some(s.spawn(compute_sibilants))
            } else {
                None
            };
            let lpc_res = if n_clean > 0 {
                let s10: Vec<usize> = clean_pos.iter().map(|&cp| v_idx40[cp] * 100).collect();
                let s12: Vec<usize> = clean_pos.iter().map(|&cp| v_idx40[cp] * 120).collect();
                if n_clean >= 24 {
                    let x10_ref = x10_w.as_ref();
                    let h10 = s.spawn(move || lpc_autocorr_batch(x10_ref, &s10, 250, 12, 0.97));
                    let (c12, v12) = lpc_autocorr_batch(&x12_w, &s12, 300, 14, 0.97);
                    let (c10, v10) = h10.join().expect("lpc10 worker");
                    (c10, v10, c12, v12)
                } else {
                    let (c10, v10) = lpc_autocorr_batch(&x10_w, &s10, 250, 12, 0.97);
                    let (c12, v12) = lpc_autocorr_batch(&x12_w, &s12, 300, 14, 0.97);
                    (c10, v10, c12, v12)
                }
            } else {
                (Vec::new(), Vec::new(), Vec::new(), Vec::new())
            };
            let sib_res = match sib_handle {
                Some(h) => h.join().expect("sibilant worker"),
                None => compute_sibilants(),
            };
            (sib_res, lpc_res)
        });

    out.sibilant_frames = sib_frames;
    if sib_frames >= 2 {
        out.sibilant_cog_hz = sib_cog_hz;
        out.sibilant_peak_hz = sib_peak_hz;
    }

    if n_clean > 0 {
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
            ff_f4[fidx] = if eff_bw >= 5000 { f4 } else { -1.0 };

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
            if eff_bw >= 5000 && f4 > 0.0 {
                f4_v.push(f4);
                if let Some((df, _vtl)) = estimate_vtl_4f(f1, f2, f3, f4) {
                    df_v.push(df);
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
    let mut df_med_raw = if out.effective_bandwidth_hz >= 5000 && !df_v.is_empty() {
        median_in_place(&mut df_v)
    } else {
        -1.0
    };
    // Derive VTL directly from the median formant spacing ΔF so `vtl_cm == 17500 / delta_f_hz`
    // holds identically for both odd and even frame counts.
    let mut vtl_med_raw = if df_med_raw > 0.0 {
        35000.0 / (2.0 * df_med_raw)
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
    if vtl_med_raw <= 0.0 && out.effective_bandwidth_hz >= 3600 {
        if let Some((df3, vtl3)) = estimate_vtl_3f(out.f1_median, out.f2_median, f3_med_raw) {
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
        sort_f64_asc(&mut f1_v);
        sort_f64_asc(&mut f2_v);
        f1_open_raw = upper_quartile_f1(&f1_v);
        let f2_front_raw = if front_f2.len() >= 3 {
            median_copy(&front_f2)
        } else {
            -1.0
        };
        f2_p75_raw = percentile_sorted(&f2_v, 0.75);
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
        let local_female_pct = local_female_pct_from_f0_f3(seg_f0, seg_f3);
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

