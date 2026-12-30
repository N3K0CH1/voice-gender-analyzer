//! Goertzel harmonics, Burg/Levinson LPC formant tracking, H1-H2/A3 correction, and bandwidth estimation.

use std::f64::consts::PI;

use super::math::{clamp_f64, percentile_sorted, sort_f64_asc, Cplx};

#[inline]
pub(crate) fn goertzel_power_prewin(seg_w: &[f64], sr: u32, freq: f64) -> f64 {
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

pub(crate) fn local_harmonic_peak_prewin(seg_w: &[f64], inv_half_wsum: f64, sr: u32, f_center: f64) -> f64 {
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
pub(crate) fn dft_harmonics_batch(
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

pub(crate) fn lpc_autocorr_batch(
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
        if s.checked_add(win_len).is_none_or(|last| last >= x.len()) {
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

pub(crate) fn spectrum_band_powers_prewin(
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

pub(crate) fn extract_pole_formants(coeffs: &[f64], order: usize, sr: u32, max_freq: f64) -> ([f64; 16], usize) {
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

pub(crate) fn lpc_inv_gain_sq(coeffs: &[f64], order: usize, sr: u32, freq: f64) -> f64 {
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
pub(crate) fn assign_band_formants_ex(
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

pub(crate) fn h1_h2_formant_corr_db(f0: f64, f1: f64, f2: f64) -> f64 {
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

pub(crate) fn upper_quartile_f1(f1_sorted: &[f64]) -> f64 {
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

