//! Pure-Rust 5-pillar psychoacoustic DSP engine (YIN, Goertzel, Burg LPC, spectral denoise, calibrated scoring).

mod denoise;
pub(crate) mod formants;
mod live;
mod math;
mod offline;
mod scoring;
pub(crate) mod types;
pub(crate) mod yin;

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

pub use denoise::{denoise_live_pcm_f32, spectral_denoise_f64};
pub use formants::estimate_bandwidth;
pub use live::{count_voiced_sec_i16, eval_live_buffer};
pub use math::{clamp_f64, median_copy, median_in_place, percentile_sorted, sigmoid};
pub use offline::analyze_audio;
pub use scoring::compute_calibrated_scores;
pub use types::{
    CalibratedScores, Confidence, LiveSnapshot, PitchPt, TimelineSeg, Verdict, VgaResult,
    VgaSummary, VowelPt,
};
pub use yin::{yin_pitch_track, YinOutput};
