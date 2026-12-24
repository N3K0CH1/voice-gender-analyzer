//! Shared Slint-free application logic for Desktop (`vga-desktop`) and Android (`vga-android`):
//! - Preferences & INI persistence (symlink/FIFO-safe, atomic writes, goal/language-preserving reset)
//! - Session 5-take ring, goal-colored biofeedback deltas, Details formatting, observations & quality warnings
//! - Lock-free `LiveCaptureShared` & `PlaybackShared` audio DSP ring / CAS state machine
//! - Desktop runtime-`dlopen` PulseAudio/PipeWire + ALSA fallback (Linux) and `cpal` (Windows/macOS)
//! - Desktop CLI parser, Markdown/JSON runner, and offline bounded `ffmpeg` fallback

pub mod audio_core;
pub mod prefs;
pub mod session;

#[cfg(feature = "desktop")]
pub mod cli;

#[cfg(all(target_os = "linux", feature = "desktop-audio"))]
pub mod audio_linux;
#[cfg(all(target_os = "linux", feature = "desktop-audio"))]
pub use audio_linux as audio_desktop;

#[cfg(all(not(target_os = "linux"), feature = "desktop-audio"))]
pub mod audio_cpal;
#[cfg(all(not(target_os = "linux"), feature = "desktop-audio"))]
pub use audio_cpal as audio_desktop;

#[cfg(test)]
mod tests;

pub use audio_core::{
    AudioDeviceList, LiveCaptureShared, PlaybackShared, LIVE_MAX_SAMPLES, LIVE_SR,
    PLAY_STATE_EOF, PLAY_STATE_PLAYING, PLAY_STATE_STOPPED,
};
pub use prefs::{
    capture_local_datetime, load_prefs, load_prefs_from_path, normalize_scale_pct, save_prefs,
    save_prefs_to_path, settings_path, step_scale, DesktopPrefs,
};
pub use session::{
    build_export_wav_bytes, build_observations, build_quality_warning, can_reanalyze_with_gate,
    compact_filename, compute_take_deltas, cycle_goal, format_details_metric_rows,
    format_details_quality_rows, format_details_segments, snap_zero, FormattedMetricRow,
    FormattedSegment, SessionTake, TakeDeltaInfo, TakeRing,
};
