//! Typed error enum for audio decoding, conditioning, and acoustic analysis.

use std::fmt;

/// Structured errors returned by `vga-core` decoding and DSP entry points.
#[derive(Clone, Debug, PartialEq)]
pub enum VgaError {
    /// Input byte slice was empty.
    EmptyInput,
    /// Container or codec is not supported by the compiled pure-Rust decoder set
    /// (callers may safely fall back to platform decoders such as Android MediaCodec or offline FFmpeg).
    UnsupportedFormat,
    /// Recognized audio container failed structural or security pre-validation
    /// (must not be forwarded to external decoders such as FFmpeg or Android MediaCodec).
    MalformedContainer,
    /// Decoded audio is invalid or uses an unsupported sample rate.
    UnsupportedSampleRate,
    /// Decoded audio is shorter than the minimum 0.25 s analysis window.
    TooShort { duration_s: f64 },
    /// Audio signal is silent or below the -66 dBFS noise floor threshold.
    SilentAudio,
    /// Audio resampling allocation failed or exceeded bounds.
    ResampleFailed,
    /// Invalid or insufficient voiced frames during acoustic DSP analysis.
    AnalysisFailed(&'static str),
    /// Insufficient voiced human speech detected in the clip.
    InsufficientVoicedSpeech { voiced_frames: usize },
}

impl VgaError {
    /// Returns `true` when the failure indicates an unrecognized/unsupported container or codec
    /// that an external/platform decoder (e.g. Android `MediaCodec` or offline `ffmpeg`) could try.
    #[inline]
    pub fn is_unsupported_container(&self) -> bool {
        matches!(self, Self::UnsupportedFormat)
    }
}

impl fmt::Display for VgaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str("Empty audio file."),
            Self::UnsupportedFormat => {
                f.write_str("Unsupported audio format (use WAV, MP3, FLAC, OGG, M4A/AAC, or AIFF).")
            }
            Self::MalformedContainer => {
                f.write_str("Malformed or corrupt audio container rejected by validator.")
            }
            Self::UnsupportedSampleRate => {
                f.write_str("Audio decode failed or unsupported sample rate.")
            }
            Self::TooShort { duration_s } => {
                let d = if duration_s.is_finite() && *duration_s >= 0.0 {
                    *duration_s
                } else {
                    0.0
                };
                write!(
                    f,
                    "Recording is too short ({d:.2}s < 0.25s). Please speak for at least 1–2 seconds."
                )
            }
            Self::SilentAudio => f.write_str(
                "Audio signal is silent or too quiet (< -66 dBFS). Check microphone level.",
            ),
            Self::ResampleFailed => f.write_str("Out of memory during audio resampling."),
            Self::AnalysisFailed(msg) => f.write_str(msg),
            Self::InsufficientVoicedSpeech { voiced_frames } => write!(
                f,
                "Insufficient voiced human speech detected (only {voiced_frames} voiced frames)."
            ),
        }
    }
}

impl std::error::Error for VgaError {}

impl From<VgaError> for String {
    fn from(e: VgaError) -> Self {
        e.to_string()
    }
}
