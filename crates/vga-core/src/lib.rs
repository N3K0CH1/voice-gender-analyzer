#![forbid(unsafe_code)]
//! Voice Gender & Acoustic Analyzer — Unified Rust Core (`vga-core`)
//! Copyright (C) 2026 N3K0CH1 — Licensed under GNU GPL-3.0 (+ Section 7(b)/(c) attribution notice).

pub mod coaching;
pub mod conditioning;
pub mod decoders;
pub mod dsp;
pub mod error;
pub mod export;
pub mod i18n;
mod i18n_data;
pub mod session;

#[cfg(test)]
mod tests;

pub use coaching::{
    build_beginner_summary, build_coaching, build_coaching_typed, build_diagnostics,
    build_observations, build_pillar_text, build_warnings, format_json, format_markdown_dated,
    format_markdown_ex, hz_to_note, sanitize_md_inline, CoachItem, PillarText,
};
pub use conditioning::{
    butterworth_hp70_f32, butterworth_hp70_f64, prepare_audio_from_pcm,
    prepare_audio_from_pcm_with_options, resample_sinc_f32, resample_sinc_f64, soft_limit_095,
    AudioData, ConditionOptions, VGA_MAX_ANALYSIS_SECONDS,
};
pub use decoders::{decode_memory_file, decode_owned_bytes, try_decode_wav};
pub use dsp::{
    analyze_audio, clamp_f64, compute_calibrated_scores, count_voiced_sec_i16, denoise_live_pcm_f32,
    estimate_bandwidth, eval_live_buffer, median_copy, median_in_place, percentile_sorted, sigmoid,
    spectral_denoise_f64, yin_pitch_track, CalibratedScores, Confidence, LiveSnapshot, PitchPt,
    TimelineSeg, Verdict, VgaResult, VgaSummary, VowelPt, VGA_GATE_NOISY, VGA_GATE_NORMAL,
    VGA_GATE_QUIET, VGA_LIVE_TARGET_FEMALE_HI, VGA_LIVE_TARGET_FEMALE_LO, VGA_LIVE_TARGET_MALE_HI,
    VGA_LIVE_TARGET_MALE_LO, VGA_LIVE_TARGET_NB_HI, VGA_LIVE_TARGET_NB_LO,
    VGA_PITCH_BAND_FEMALE_HI, VGA_PITCH_BAND_FEMALE_LO, VGA_PITCH_BAND_MALE_HI,
    VGA_PITCH_BAND_MALE_LO, VGA_PITCH_BAND_NEUTRAL_HI, VGA_PITCH_BAND_NEUTRAL_LO,
};
pub use error::VgaError;
pub use export::encode_wav_pcm16_mem;
#[cfg(feature = "png-export")]
pub use export::{
    encode_png_opaque_rgba_mem, encode_png_premul_rgba_mem, encode_png_rgb_mem, encode_png_rgba_mem,
};
pub use i18n::*;
pub use session::{
    build_playable_pcm16_pair, fmt_mm2_ss_tenths, fmt_mm_ss_tenths, VGA_MAX_SESSION_TAKES,
};
