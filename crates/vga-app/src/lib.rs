//! Shared Slint-free application logic for Desktop (`vga-desktop`) and Android (`vga-android`):
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//! - Preferences & INI persistence (symlink/FIFO-safe, atomic writes, goal/language-preserving reset)
//! - Session 5-take ring, goal-colored biofeedback deltas, Details formatting, observations & quality warnings
//! - Wait-free SPSC `LiveCaptureShared`, block-level `PlaybackShared` CAS state machine, & `AudioEngineBackend`
//! - Desktop runtime-`dlopen` PulseAudio/PipeWire + ALSA fallback (Linux) and `cpal` (Windows/macOS)
//! - Offline bounded `ffmpeg` fallback (`media_decode`)

pub mod audio_core;
pub mod prefs;
pub mod session;

#[cfg(feature = "desktop")]
pub mod media_decode;

#[cfg(all(target_os = "linux", feature = "desktop-audio"))]
pub mod audio_linux;
#[cfg(all(target_os = "linux", feature = "desktop-audio"))]
pub use audio_linux as audio_desktop;

#[cfg(all(
    any(target_os = "windows", target_os = "macos"),
    feature = "desktop-audio"
))]
pub mod audio_cpal;
#[cfg(all(
    any(target_os = "windows", target_os = "macos"),
    feature = "desktop-audio"
))]
pub use audio_cpal as audio_desktop;

#[cfg(test)]
mod tests;

pub use audio_core::{
    AudioDeviceList, AudioEngineBackend, LiveCaptureShared, MockAudioEngine, PlaybackShared,
    LIVE_MAX_SAMPLES, LIVE_SR, PLAY_STATE_EOF, PLAY_STATE_PLAYING, PLAY_STATE_STOPPED,
};
#[cfg(feature = "desktop")]
pub use media_decode::{decode_path_with_fallback, decode_via_ffmpeg_fallback};
pub use prefs::{
    capture_local_datetime, normalize_scale_pct, step_scale, AppPrefs, DesktopPrefs,
};
#[cfg(feature = "desktop")]
pub use prefs::{load_prefs, load_prefs_from_path, save_prefs, save_prefs_to_path, settings_path};
pub use session::{
    build_export_wav_bytes, build_observations, build_quality_warning, can_reanalyze_with_gate,
    compact_filename, compute_take_deltas, cycle_goal, format_details_metric_rows,
    format_details_quality_rows, format_details_segments, snap_zero, FormattedMetricRow,
    FormattedSegment, SessionTake, TakeDeltaInfo, TakeRing,
};
