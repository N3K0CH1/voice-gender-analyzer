//! Calibrated 5-pillar psychoacoustic gender perception scoring engine.

use super::math::{clamp_f64, sigmoid};
use super::types::CalibratedScores;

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
    let f0_m = if f0_med.is_finite() { f0_med.max(40.0) } else { 160.0 };
    let f0_10 = if f0_p10.is_finite() { f0_p10.max(40.0) } else { 140.0 };
    let s_f0 = 12.0 * (f0_m / 160.0).log2();
    let s_p10 = 12.0 * (f0_10 / 140.0).log2();
    let z_f0 = clamp_f64(0.78 * (s_f0 / 1.45) + 0.22 * (s_p10 / 1.60), -5.0, 5.0);
    let p_f0 = sigmoid(z_f0);
    let w1 = 0.38 * (0.7 + 0.3 * sample_factor);

    // Pillar 1: Vocal Tract (F3, F4, VTL)
    let mut vt_w_sum = 0.0f64;
    let mut vt_wz_sum = 0.0f64;
    if f3_med.is_finite() && f3_med > 0.0 {
        vt_w_sum += 0.35;
        vt_wz_sum += 0.35 * ((f3_med - 2685.0) / 140.0);
    }
    if f4_med.is_finite() && f4_med > 0.0 && eff_bw_hz >= 5000 {
        vt_w_sum += 0.35;
        vt_wz_sum += 0.35 * ((f4_med - 3750.0) / 190.0);
    }
    if vtl_med.is_finite() && vtl_med > 0.0 && eff_bw_hz >= 3600 {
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
    if f1_open_med.is_finite() && f1_open_med > 0.0 {
        vw_w_sum += 0.60;
        vw_wz_sum += 0.60 * ((f1_open_med - 650.0) / 65.0);
    }
    if f2_p75.is_finite() && f2_p75 > 0.0 {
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
    let (z_gl, p_gl, w4, has_gl) =
        if has_h1_h2 && h1_h2_med.is_finite() && clean_count >= 5 && eff_bw_hz >= 3400 {
            let z = clamp_f64((h1_h2_med - 3.2) / 2.8, -3.0, 3.0);
            let clip_pen = if clipped_pct.is_finite() && clipped_pct > 0.5 {
                0.5
            } else {
                1.0
            };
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
    let (z_sb, p_sb, w5, has_sb) =
        if eff_bw_hz >= 9200 && sib_cog_med.is_finite() && sib_cog_med > 0.0 && sib_count >= 2 {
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

    let snr_ok = snr_db.is_finite();
    let clip_ok = clipped_pct.is_finite();
    let margin = (female_pct - 50.0).abs();
    let conf_code = if margin >= 35.0
        && voiced_count >= 120
        && snr_ok
        && snr_db >= 10.0
        && (has_vt || has_vw)
        && clip_ok
        && clipped_pct < 2.0
        && (!has_vt || (p_f0 - p_vt).abs() < 0.50)
    {
        "c_high"
    } else if margin >= 18.0
        && voiced_count >= 50
        && snr_ok
        && snr_db >= 6.0
        && clip_ok
        && clipped_pct < 8.0
    {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_finite_inputs_do_not_corrupt_calibrated_scores() {
        let s = compute_calibrated_scores(
            200,
            180,
            160,
            f64::INFINITY,
            11_000,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NAN,
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            true,
            f64::INFINITY,
            25,
            f64::INFINITY,
        );
        assert!(s.female_pct.is_finite());
        assert!(s.male_pct.is_finite());
        // Pillar 0 (F0) always has a fallback probability (0.50 when non-finite), while pillars 1..=4 reject non-finite inputs.
        assert!(s.has_prob[0]);
        assert_eq!(&s.has_prob[1..], &[false, false, false, false]);
        assert_eq!(s.conf_code, "c_low");
        assert!((s.female_pct - 50.0).abs() < 1e-6);
    }

    #[test]
    fn non_finite_snr_or_clip_downgrades_confidence_to_low() {
        let s = compute_calibrated_scores(
            240,
            220,
            200,
            f64::NAN,
            11_000,
            f64::INFINITY,
            220.0,
            195.0,
            2900.0,
            4050.0,
            13.6,
            850.0,
            2250.0,
            true,
            6.0,
            20,
            7200.0,
        );
        assert!(s.female_pct.is_finite());
        assert!(s.female_pct > 75.0);
        assert_eq!(s.conf_code, "c_low");
    }
}
