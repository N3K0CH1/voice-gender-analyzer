//! Real-time rolling live microphone evaluation and voiced-duration counter.

use std::f64::consts::PI;

use crate::conditioning::{butterworth_hp70_f64, p995_norm_ref, resample_sinc_f32, soft_limit_095};
use super::formants::{
    assign_band_formants_ex, dft_harmonics_batch, extract_pole_formants, h1_h2_formant_corr_db,
    local_harmonic_peak_prewin, lpc_autocorr_batch, upper_quartile_f1,
};
use super::math::{
    clamp_f64, estimate_vtl_3f, estimate_vtl_4f, local_female_pct_from_f0_f3, median_copy,
    percentile_sorted, sort_f64_asc,
};
use super::scoring::compute_calibrated_scores;
use super::types::LiveSnapshot;
use super::yin::{
    compute_adaptive_voicing_gate, despike_single_frame_octaves, yin_pitch_track,
    VoicingGateParams,
};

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

    // Impulse-resilient P99.5 normalization (shared helper)
    let mut norm_ref = p995_norm_ref(&x, max_abs);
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
    let gate = compute_adaptive_voicing_gate(
        &x,
        &yin,
        hop,
        w,
        noise_gate_mult,
        VoicingGateParams {
            min_uv_samples: 5,
            ap_max: 0.18,
            bridge_dropouts: false,
            min_island_len: 2,
        },
    );
    let lv_flag = gate.is_voiced;
    let live_p95 = gate.p95_rms;
    let live_snr = if gate.p90_rms > 1e-6 && gate.p10_rms > 1e-6 {
        clamp_f64(20.0 * (gate.p90_rms / gate.p10_rms).log10(), 6.0, 35.0)
    } else {
        18.0
    };
    let mut f0 = yin.f0;
    let ap = yin.ap;
    let hnr = yin.hnr;
    let rms = yin.rms;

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

    let _ = despike_single_frame_octaves(&mut f0, &lv_flag, 440.0);
    for (k, &idx) in vidx.iter().enumerate() {
        vf0[k] = f0[idx];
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
            if sr >= 10000 {
                if let Some((_, vtl)) = estimate_vtl_4f(fa, fb, fc, fd) {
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
    } else if let Some((_, vtl)) = estimate_vtl_3f(f1m, f2m, f3m) {
        out.vtl_cm = (vtl * 100.0).round() / 100.0;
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

    out.cur_female_pct = if out.cur_f0 > 0.0 {
        local_female_pct_from_f0_f3(out.cur_f0, f3m)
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

    let mut norm_ref = p995_norm_ref(&x, filt_max);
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
    let gm = if noise_gate_mult > 0.1 { noise_gate_mult } else { 1.0 };
    let lv_flag = compute_adaptive_voicing_gate(
        &x,
        &yin,
        hop,
        w,
        gm,
        VoicingGateParams {
            min_uv_samples: 5,
            ap_max: 0.18,
            bridge_dropouts: false,
            min_island_len: 2,
        },
    )
    .is_voiced;
    let nv = lv_flag.iter().filter(|&&f| f).count();
    (nv as f64) * 0.020
}
