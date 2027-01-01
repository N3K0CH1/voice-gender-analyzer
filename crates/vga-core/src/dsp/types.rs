//! Core acoustic result data structures, `Copy`-able `VgaSummary` with in-place scrubbing,
//! and typed `Verdict` / `Confidence` / `Option<f64>` accessors.

use std::ops::{Deref, DerefMut};

/// Typed voice-perception verdict derived from the 5-pillar calibrated score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    LikelyFemale,
    LeaningFemale,
    Ambiguous,
    LeaningMale,
    LikelyMale,
}

impl Verdict {
    #[inline]
    pub fn from_code(code: &str) -> Self {
        match code {
            "v_likely_f" => Self::LikelyFemale,
            "v_leaning_f" => Self::LeaningFemale,
            "v_likely_m" => Self::LikelyMale,
            "v_leaning_m" => Self::LeaningMale,
            _ => Self::Ambiguous,
        }
    }

    #[inline]
    pub fn code(self) -> &'static str {
        match self {
            Self::LikelyFemale => "v_likely_f",
            Self::LeaningFemale => "v_leaning_f",
            Self::Ambiguous => "v_ambiguous",
            Self::LeaningMale => "v_leaning_m",
            Self::LikelyMale => "v_likely_m",
        }
    }
}

/// Typed measurement confidence tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Confidence {
    High,
    Moderate,
    Low,
}

impl Confidence {
    #[inline]
    pub fn from_code(code: &str) -> Self {
        match code {
            "c_high" => Self::High,
            "c_mod" => Self::Moderate,
            _ => Self::Low,
        }
    }

    #[inline]
    pub fn code(self) -> &'static str {
        match self {
            Self::High => "c_high",
            Self::Moderate => "c_mod",
            Self::Low => "c_low",
        }
    }
}

#[derive(Clone, Copy, Debug)]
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

impl CalibratedScores {
    #[inline]
    pub fn verdict(&self) -> Verdict {
        Verdict::from_code(self.verdict_code)
    }

    #[inline]
    pub fn confidence(&self) -> Confidence {
        Confidence::from_code(self.conf_code)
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

/// Stack-resident `Copy` summary of all scalar acoustic measurements.
/// Accessible directly on `VgaResult` via `Deref<Target = VgaSummary>` and cheaply scrubbed
/// without cloning timeline/pitch/vowel vectors.
#[derive(Clone, Copy, Debug)]
pub struct VgaSummary {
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
}

impl Default for VgaSummary {
    fn default() -> Self {
        Self {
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
        }
    }
}

#[inline]
pub(crate) fn fin_zero(v: f64) -> f64 {
    if v.is_finite() {
        if v == 0.0 { 0.0 } else { v }
    } else {
        0.0
    }
}

#[inline]
pub(crate) fn fin_round(v: f64, decimals: u32) -> f64 {
    if !v.is_finite() || v.abs() > 1e12 {
        return 0.0;
    }
    let scale = 10f64.powi(decimals as i32);
    let scaled = v * scale;
    if !scaled.is_finite() {
        return 0.0;
    }
    let rounded = scaled.round() / scale;
    if !rounded.is_finite() || rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

impl VgaSummary {
    #[inline]
    pub fn verdict(&self) -> Verdict {
        self.scores.verdict()
    }

    #[inline]
    pub fn confidence(&self) -> Confidence {
        self.scores.confidence()
    }

    #[inline]
    pub fn f1_opt(&self) -> Option<f64> {
        (self.f1_median.is_finite() && self.f1_median > 0.0).then_some(self.f1_median)
    }

    #[inline]
    pub fn f2_opt(&self) -> Option<f64> {
        (self.f2_median.is_finite() && self.f2_median > 0.0).then_some(self.f2_median)
    }

    #[inline]
    pub fn f3_opt(&self) -> Option<f64> {
        (self.f3_median.is_finite() && self.f3_median > 0.0).then_some(self.f3_median)
    }

    #[inline]
    pub fn f4_opt(&self) -> Option<f64> {
        (self.f4_median.is_finite() && self.f4_median > 0.0).then_some(self.f4_median)
    }

    #[inline]
    pub fn vtl_opt(&self) -> Option<f64> {
        (self.vtl_cm.is_finite() && self.vtl_cm > 0.0).then_some(self.vtl_cm)
    }

    #[inline]
    pub fn f1_open_opt(&self) -> Option<f64> {
        (self.f1_open_median.is_finite() && self.f1_open_median > 0.0).then_some(self.f1_open_median)
    }

    #[inline]
    pub fn f2_p75_opt(&self) -> Option<f64> {
        (self.f2_p75.is_finite() && self.f2_p75 > 0.0).then_some(self.f2_p75)
    }

    #[inline]
    pub fn h1_h2_opt(&self) -> Option<f64> {
        (self.has_h1_h2 && self.h1_h2_median_db.is_finite()).then_some(self.h1_h2_median_db)
    }

    #[inline]
    pub fn h1_a3_opt(&self) -> Option<f64> {
        (self.has_h1_a3 && self.h1_a3_median_db.is_finite()).then_some(self.h1_a3_median_db)
    }

    #[inline]
    pub fn hnr_opt(&self) -> Option<f64> {
        (self.hnr_median_db.is_finite() && self.hnr_median_db > -90.0).then_some(self.hnr_median_db)
    }

    #[inline]
    pub fn sibilant_cog_opt(&self) -> Option<f64> {
        (self.sibilant_cog_hz.is_finite() && self.sibilant_cog_hz > 0.0)
            .then_some(self.sibilant_cog_hz)
    }

    /// Return a sanitized copy of all scalar metrics (no NaN, Inf, `-0.0`, or >1e12 overflow).
    pub fn scrubbed(&self) -> Self {
        let scrub_pos = |v: f64, dec: u32| -> f64 {
            if v.is_finite() && v > 0.0 && v <= 1e12 {
                fin_round(v, dec)
            } else {
                -1.0
            }
        };
        let (has_h1_h2, h1_h2_median_db, h1_h2_mean_db) = if !self.h1_h2_median_db.is_finite()
            || !self.h1_h2_mean_db.is_finite()
            || self.h1_h2_median_db.abs() > 1e12
            || self.h1_h2_mean_db.abs() > 1e12
        {
            (false, 0.0, 0.0)
        } else {
            (
                self.has_h1_h2,
                fin_round(self.h1_h2_median_db, 2),
                fin_round(self.h1_h2_mean_db, 2),
            )
        };
        let (has_h1_a3, h1_a3_median_db) =
            if !self.h1_a3_median_db.is_finite() || self.h1_a3_median_db.abs() > 1e12 {
                (false, 0.0)
            } else {
                (self.has_h1_a3, fin_round(self.h1_a3_median_db, 2))
            };
        let hnr_median_db = if !self.hnr_median_db.is_finite() || self.hnr_median_db.abs() > 1e12 {
            -100.0
        } else {
            fin_round(self.hnr_median_db, 1)
        };
        let (sibilant_cog_hz, sibilant_peak_hz) = if !self.sibilant_cog_hz.is_finite()
            || !self.sibilant_peak_hz.is_finite()
            || self.sibilant_cog_hz <= 0.0
            || self.sibilant_peak_hz <= 0.0
            || self.sibilant_cog_hz > 1e12
            || self.sibilant_peak_hz > 1e12
        {
            (-1.0, -1.0)
        } else {
            (
                fin_round(self.sibilant_cog_hz, 0),
                fin_round(self.sibilant_peak_hz, 0),
            )
        };
        let mut scores = self.scores;
        scores.female_pct = fin_round(scores.female_pct, 1).clamp(0.0, 100.0);
        scores.male_pct = fin_round(scores.male_pct, 1).clamp(0.0, 100.0);
        for i in 0..5 {
            if !scores.probs[i].is_finite() {
                scores.has_prob[i] = false;
                scores.probs[i] = 0.5;
            } else {
                scores.probs[i] = scores.probs[i].clamp(0.0, 1.0);
            }
            scores.norm_weights[i] = fin_zero(scores.norm_weights[i]).clamp(0.0, 1.0);
        }
        Self {
            total_duration_s: fin_round(self.total_duration_s, 2).max(0.0),
            analyzed_duration_s: fin_round(self.analyzed_duration_s, 2).max(0.0),
            orig_sr: self.orig_sr,
            orig_ch: self.orig_ch,
            bit_rate: self.bit_rate,
            orig_peak_dbfs: fin_round(self.orig_peak_dbfs, 1),
            orig_rms_dbfs: fin_round(self.orig_rms_dbfs, 1),
            clipped_pct: fin_round(self.clipped_pct, 3).max(0.0),
            snr_db: fin_round(self.snr_db, 1),
            effective_bandwidth_hz: self.effective_bandwidth_hz,
            gain_applied_db: fin_round(self.gain_applied_db, 1),
            noise_reduced: self.noise_reduced,
            scores,
            female_pct: fin_round(self.female_pct, 1).clamp(0.0, 100.0),
            male_pct: fin_round(self.male_pct, 1).clamp(0.0, 100.0),
            voiced_frames_total: self.voiced_frames_total,
            modal_voiced_frames: self.modal_voiced_frames,
            clean_vowel_frames: self.clean_vowel_frames,
            voiced_duration_s: fin_round(self.voiced_duration_s, 2).max(0.0),
            vocal_fry_pct: fin_round(self.vocal_fry_pct, 1).clamp(0.0, 100.0),
            octave_corrections_count: self.octave_corrections_count,
            has_bimodal: self.has_bimodal,
            bimodal_d: fin_round(self.bimodal_d, 2).max(0.0),
            bimodal_pct1: fin_round(self.bimodal_pct1, 0).clamp(0.0, 100.0),
            bimodal_hz1: fin_round(self.bimodal_hz1, 0).max(0.0),
            bimodal_pct2: fin_round(self.bimodal_pct2, 0).clamp(0.0, 100.0),
            bimodal_hz2: fin_round(self.bimodal_hz2, 0).max(0.0),
            f0_median: fin_round(self.f0_median, 1).max(0.0),
            f0_mean: fin_round(self.f0_mean, 1).max(0.0),
            f0_std_hz: fin_round(self.f0_std_hz, 1).max(0.0),
            f0_std_st: fin_round(self.f0_std_st, 2).max(0.0),
            f0_p10: fin_round(self.f0_p10, 1).max(0.0),
            f0_p25: fin_round(self.f0_p25, 1).max(0.0),
            f0_p75: fin_round(self.f0_p75, 1).max(0.0),
            f0_p90: fin_round(self.f0_p90, 1).max(0.0),
            f0_min: fin_round(self.f0_min, 1).max(0.0),
            f0_max: fin_round(self.f0_max, 1).max(0.0),
            jitter_local_pct: fin_round(self.jitter_local_pct, 2).max(0.0),
            shimmer_local_pct: fin_round(self.shimmer_local_pct, 2).max(0.0),
            f1_median: scrub_pos(self.f1_median, 1),
            f2_median: scrub_pos(self.f2_median, 1),
            f3_median: scrub_pos(self.f3_median, 1),
            f4_median: scrub_pos(self.f4_median, 1),
            delta_f_hz: scrub_pos(self.delta_f_hz, 1),
            vtl_cm: scrub_pos(self.vtl_cm, 2),
            f1_open_median: scrub_pos(self.f1_open_median, 1),
            f2_front_median: scrub_pos(self.f2_front_median, 1),
            f2_p75: scrub_pos(self.f2_p75, 1),
            has_h1_h2,
            has_h1_a3,
            h1_h2_median_db,
            h1_h2_mean_db,
            h1_a3_median_db,
            hnr_median_db,
            sibilant_frames: self.sibilant_frames,
            sibilant_cog_hz,
            sibilant_peak_hz,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct VgaResult {
    pub filename: String,
    pub filepath: String,
    pub format_name: String,
    pub codec: String,
    pub summary: VgaSummary,
    pub segments: Vec<TimelineSeg>,
    pub pitch_curve: Vec<PitchPt>,
    pub modal_f0_values: Vec<f64>,
    pub vowel_points: Vec<VowelPt>,
}

impl Deref for VgaResult {
    type Target = VgaSummary;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.summary
    }
}

impl DerefMut for VgaResult {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.summary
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
