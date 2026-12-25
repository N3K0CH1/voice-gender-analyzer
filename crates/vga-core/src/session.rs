//! Shared portable session helpers: playable PCM16 raw/boost pair & rollover-safe time formatting.

use crate::conditioning::AudioData;
use crate::dsp::clamp_f64;

pub const VGA_MAX_SESSION_TAKES: usize = 5;

/// Generates undo-gain raw PCM16 + peak-normalized (0.90, max +20 dB) boosted PCM16 buffers (44.1 kHz).
pub fn build_playable_pcm16_pair(audio: &AudioData, max_sec: u32) -> Option<(Vec<i16>, Vec<i16>)> {
    if audio.x44.is_empty() {
        return None;
    }
    let mut n = audio.x44.len();
    if max_sec > 0 {
        let lim = 44100usize.saturating_mul(max_sec as usize);
        if n > lim {
            n = lim;
        }
    }
    if n == 0 {
        return None;
    }

    let mut undo_scale = 10.0f64.powf(-audio.gain_applied_db / 20.0);
    if !undo_scale.is_finite() || undo_scale <= 0.0 {
        undo_scale = 1.0;
    }
    if undo_scale > 100.0 {
        undo_scale = 100.0;
    }

    let mut peak = 0.001f64;
    for &s in &audio.x44[..n] {
        let av = s.abs();
        if av.is_finite() && av > peak {
            peak = av;
        }
    }
    let boost_gain = (0.90 / peak).min(10.0);

    let mut raw = Vec::with_capacity(n);
    let mut bst = Vec::with_capacity(n);
    for &x in &audio.x44[..n] {
        let s = if x.is_finite() { x } else { 0.0 };
        let vr = clamp_f64(s * undo_scale, -1.0, 1.0);
        let vb = clamp_f64(s * boost_gain, -1.0, 1.0);
        raw.push((vr * 32767.0) as i16);
        bst.push((vb * 32767.0) as i16);
    }
    Some((raw, bst))
}

/// Rollover-safe & locale-independent time formatting (e.g. 59.96s -> "1:00.0", never "0:60.0").
pub fn fmt_mm_ss_tenths(mut sec: f64) -> String {
    if !sec.is_finite() || sec < 0.0 {
        sec = 0.0;
    }
    if sec > 359999.9 {
        sec = 359999.9;
    }
    let tenths = ((sec * 10.0 + 0.5) as i64).max(0);
    let mins = tenths / 600;
    let rem = tenths % 600;
    format!("{}:{:02}.{}", mins, rem / 10, rem % 10)
}

/// Zero-padded minutes variant (e.g. 59.96s -> "01:00.0").
pub fn fmt_mm2_ss_tenths(mut sec: f64) -> String {
    if !sec.is_finite() || sec < 0.0 {
        sec = 0.0;
    }
    if sec > 359999.9 {
        sec = 359999.9;
    }
    let tenths = ((sec * 10.0 + 0.5) as i64).max(0);
    let mins = tenths / 600;
    let rem = tenths % 600;
    format!("{:02}:{:02}.{}", mins, rem / 10, rem % 10)
}
