//! Multi-format audio decoding (pure-Rust WAV + hardened Symphonia MP3/FLAC/OGG/AAC/M4A/ALAC/AIFF/MKV).

mod sanitize;
mod symphonia;
mod wav;

use std::borrow::Cow;

use crate::conditioning::{prepare_audio_from_pcm, AudioData};
use crate::error::VgaError;

pub use crate::conditioning::{
    butterworth_hp70_f32, butterworth_hp70_f64, prepare_audio_from_pcm_with_options,
    resample_sinc_f32, resample_sinc_f64, soft_limit_095, ConditionOptions,
    VGA_MAX_ANALYSIS_SECONDS,
};
pub use wav::try_decode_wav;

#[cfg(test)]
pub(crate) use sanitize::{sanitize_for_symphonia, SanitizeDecision, SymphContainer};
#[cfg(all(test, feature = "full-codecs"))]
pub(crate) use sanitize::{test_validate_ebml_stream, test_validate_mp4_boxes};

#[derive(Debug)]
pub(crate) struct DecodedMono {
    pub(crate) mono: Vec<f32>,
    pub(crate) sr: u32,
    pub(crate) ch: u32,
    pub(crate) bitrate: u32,
    pub(crate) total_dur: f64,
    pub(crate) format_name: String,
    pub(crate) codec: String,
}

/// Detects polarity-inverted stereo pairs (`R ≈ -L`) where naive `(L + R) * 0.5` cancels speech.
#[inline]
pub(crate) fn is_polarity_inverted_stereo(
    sum_l2: f64,
    sum_r2: f64,
    sum_lr: f64,
    sum_sum2: f64,
) -> bool {
    let max_e = sum_l2.max(sum_r2);
    max_e > 1e-6 && sum_sum2 < 0.04 * max_e && sum_lr < -0.70 * (sum_l2 * sum_r2).sqrt()
}

/// Decode an encoded audio file from a borrowed byte slice (WAV, FLAC, OGG, MP3, M4A/AAC, ALAC, AIFF, MKV)
/// and prepare normalized multi-rate buffers ready for `analyze_audio`.
pub fn decode_memory_file(buf: &[u8], filename: &str) -> Result<AudioData, VgaError> {
    if buf.is_empty() {
        return Err(VgaError::EmptyInput);
    }
    if let Some((mono, sr, ch, br, tot_dur, codec)) = try_decode_wav(buf) {
        return prepare_audio_from_pcm(&mono, sr, ch, br, tot_dur, "wav", &codec);
    }
    if let Some(dec) = symphonia::try_decode_symphonia(Cow::Borrowed(buf), filename)? {
        return prepare_audio_from_pcm(
            &dec.mono,
            dec.sr,
            dec.ch,
            dec.bitrate,
            dec.total_dur,
            &dec.format_name,
            &dec.codec,
        );
    }
    Err(VgaError::UnsupportedFormat)
}

/// Zero-copy owned-buffer variant of `decode_memory_file` that reuses the caller's `Vec<u8>`
/// directly inside Symphonia's `Cursor` without duplicating multi-megabyte input buffers.
pub fn decode_owned_bytes(buf: Vec<u8>, filename: &str) -> Result<AudioData, VgaError> {
    if buf.is_empty() {
        return Err(VgaError::EmptyInput);
    }
    if let Some((mono, sr, ch, br, tot_dur, codec)) = try_decode_wav(&buf) {
        return prepare_audio_from_pcm(&mono, sr, ch, br, tot_dur, "wav", &codec);
    }
    if let Some(dec) = symphonia::try_decode_symphonia(Cow::Owned(buf), filename)? {
        return prepare_audio_from_pcm(
            &dec.mono,
            dec.sr,
            dec.ch,
            dec.bitrate,
            dec.total_dur,
            &dec.format_name,
            &dec.codec,
        );
    }
    Err(VgaError::UnsupportedFormat)
}
