//! Multi-format audio decoding (WAV + Symphonia MP3/FLAC/OGG/AAC/M4A/ALAC/AIFF),
//! Blackman-sinc LUT resampler, 70 Hz Butterworth HPF, silence/hum guard, and P99.5 soft-limiter.

use std::borrow::Cow;
use std::collections::HashMap;
#[cfg(feature = "full-codecs")]
use std::collections::HashSet;
use std::f64::consts::PI;
use std::io::Cursor;

use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::checksum::Crc32;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphError;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::{MediaSourceStream, Monitor};
#[cfg(feature = "full-codecs")]
use symphonia::default::formats::{AdtsReader, AiffReader, IsoMp4Reader, MkvReader, WavReader};
use symphonia::default::formats::{FlacReader, MpaReader, OggReader};

use crate::error::VgaError;

pub const VGA_MAX_ANALYSIS_SECONDS: f64 = 90.0;

#[derive(Clone, Debug, Default)]
pub struct AudioData {
    pub x44: Vec<f64>,
    pub x16: Vec<f64>,
    pub x12: Vec<f64>,
    pub x10: Vec<f64>,
    pub total_duration_s: f64,
    pub analyzed_duration_s: f64,
    pub orig_sr: u32,
    pub orig_ch: u32,
    pub bit_rate: u32,
    pub orig_peak_dbfs: f64,
    pub orig_rms_dbfs: f64,
    pub clipped_pct: f64,
    pub snr_db: f64,
    pub gain_applied_db: f64,
    pub pre_denoised: bool,
    pub format_name: String,
    pub codec: String,
}

#[derive(Debug)]
struct DecodedMono {
    mono: Vec<f32>,
    sr: u32,
    ch: u32,
    bitrate: u32,
    total_dur: f64,
    format_name: String,
    codec: String,
}

#[inline]
fn rd_u16le(p: &[u8]) -> u16 {
    u16::from_le_bytes([p[0], p[1]])
}

#[inline]
fn rd_u32le(p: &[u8]) -> u32 {
    u32::from_le_bytes([p[0], p[1], p[2], p[3]])
}

#[inline]
fn rd_u64le(p: &[u8]) -> u64 {
    u64::from_le_bytes([p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]])
}

#[inline]
fn rd_i24le(p: &[u8]) -> i32 {
    let mut u = (p[0] as u32) | ((p[1] as u32) << 8) | ((p[2] as u32) << 16);
    if (u & 0x0080_0000) != 0 {
        u |= 0xFF00_0000;
    }
    u as i32
}

fn eq_nocase_ext(path: &str, ext: &str) -> bool {
    match path.rsplit('.').next() {
        Some(e) if path.contains('.') => e.eq_ignore_ascii_case(ext),
        _ => false,
    }
}

fn decode_alaw_byte(mut a_val: u8) -> f64 {
    a_val ^= 0x55;
    let mut t = ((a_val & 0x0F) as i32) << 4;
    let seg = ((a_val & 0x70) >> 4) as i32;
    if seg == 0 {
        t += 8;
    } else if seg == 1 {
        t += 0x108;
    } else {
        t += 0x108;
        t <<= seg - 1;
    }
    let pcm = if (a_val & 0x80) != 0 { t } else { -t };
    (pcm as f64) / 32768.0
}

fn decode_ulaw_byte(mut u_val: u8) -> f64 {
    u_val = !u_val;
    let t = ((((u_val & 0x0F) as i32) << 3) + 0x84) << (((u_val & 0x70) >> 4) as i32);
    let pcm = if (u_val & 0x80) != 0 { 0x84 - t } else { t - 0x84 };
    (pcm as f64) / 32768.0
}

#[inline]
pub fn soft_limit_095(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    let av = v.abs();
    if av <= 0.95 {
        return v;
    }
    let z = (av - 0.95) / 0.05;
    let e = if z > 20.0 { 0.0 } else { (-2.0 * z).exp() };
    let lim = (0.95 + 0.05 * ((1.0 - e) / (1.0 + e))).min(1.0);
    if v < 0.0 {
        -lim
    } else {
        lim
    }
}

/// 2nd-order 70 Hz Butterworth high-pass filter (Transposed Direct Form II, zero-DC init).
pub fn butterworth_hp70_f32(buf: &mut [f32], sr: u32) {
    if buf.is_empty() || sr <= 160 {
        return;
    }
    let w0 = (2.0 * PI * 70.0 / (sr as f64)).min(PI * 0.45);
    let c = w0.cos();
    let s = w0.sin();
    let alpha = s / (2.0 * 0.707_106_781_186_547_5);
    let a0 = 1.0 + alpha;
    let b0 = ((1.0 + c) * 0.5) / a0;
    let b1 = (-(1.0 + c)) / a0;
    let b2 = ((1.0 + c) * 0.5) / a0;
    let a1 = (-2.0 * c) / a0;
    let a2 = (1.0 - alpha) / a0;

    let x0 = if buf[0].is_finite() { buf[0] as f64 } else { 0.0 };
    let mut z1 = -b0 * x0;
    let mut z2 = b2 * x0;
    for sample in buf.iter_mut() {
        let x = if sample.is_finite() { *sample as f64 } else { 0.0 };
        let y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        if !z1.is_finite() || z1.abs() < 1e-30 {
            z1 = 0.0;
        }
        if !z2.is_finite() || z2.abs() < 1e-30 {
            z2 = 0.0;
        }
        *sample = if y.is_finite() && y.abs() >= 1e-20 && (y as f32).is_finite() {
            y as f32
        } else {
            0.0
        };
    }
}

/// 2nd-order 70 Hz Butterworth high-pass filter on f64 buffer.
pub fn butterworth_hp70_f64(buf: &mut [f64], sr: u32) {
    if buf.is_empty() || sr <= 160 {
        return;
    }
    let w0 = (2.0 * PI * 70.0 / (sr as f64)).min(PI * 0.45);
    let c = w0.cos();
    let s = w0.sin();
    let alpha = s / (2.0 * 0.707_106_781_186_547_5);
    let a0 = 1.0 + alpha;
    let b0 = ((1.0 + c) * 0.5) / a0;
    let b1 = (-(1.0 + c)) / a0;
    let b2 = ((1.0 + c) * 0.5) / a0;
    let a1 = (-2.0 * c) / a0;
    let a2 = (1.0 - alpha) / a0;

    let x0 = if buf[0].is_finite() { buf[0] } else { 0.0 };
    let mut z1 = -b0 * x0;
    let mut z2 = b2 * x0;
    for sample in buf.iter_mut() {
        let x = if sample.is_finite() { *sample } else { 0.0 };
        let y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        if !z1.is_finite() || z1.abs() < 1e-30 {
            z1 = 0.0;
        }
        if !z2.is_finite() || z2.abs() < 1e-30 {
            z2 = 0.0;
        }
        *sample = if y.is_finite() && y.abs() >= 1e-30 {
            y
        } else {
            0.0
        };
    }
}

trait SampleF64: Copy {
    fn to_f64(self) -> f64;
}
impl SampleF64 for f64 {
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
}
impl SampleF64 for f32 {
    #[inline]
    fn to_f64(self) -> f64 {
        self as f64
    }
}

/// Blackman-windowed sinc anti-aliased resampler using precomputed 2048-subdivision LUT.
pub fn resample_sinc_f64(in_f64: &[f64], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_generic(in_f64, sr_in, sr_out)
}

/// Blackman-windowed sinc resampler from f32 input to f64 output.
pub fn resample_sinc_f32(in_f32: &[f32], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_generic(in_f32, sr_in, sr_out)
}

fn resample_sinc_generic<T: SampleF64>(input: &[T], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    let n_in = input.len();
    if n_in == 0 || n_in > 40_000_000 || sr_in == 0 || sr_out == 0 {
        return None;
    }
    if sr_in == sr_out {
        let mut out = Vec::with_capacity(n_in);
        for &raw in input {
            let v = raw.to_f64();
            out.push(if v.is_finite() && v.abs() >= 1e-30 { v } else { 0.0 });
        }
        return Some(out);
    }

    let ratio = (sr_in as f64) / (sr_out as f64);
    let cutoff = if sr_out < sr_in {
        0.45 * (sr_out as f64) / (sr_in as f64)
    } else {
        0.475
    };
    let half_taps: usize = if sr_out < sr_in {
        ((8.0 / (2.0 * cutoff)).ceil() as usize).clamp(6, 256)
    } else {
        20
    };

    let n_out_f = ((n_in as f64) * (sr_out as f64) / (sr_in as f64) + 1e-9).floor();
    if !n_out_f.is_finite() || n_out_f < 1.0 || n_out_f > 40_000_000.0 {
        return None;
    }
    let n_out = n_out_f as usize;

    // Pre-check once whether any input sample is non-finite so the hot inner convolution loop
    // has zero per-tap `is_finite()` branches on clean signals.
    let has_non_finite = input.iter().any(|&x| !x.to_f64().is_finite());

    const N_SUB: usize = 2048;
    let tbl_len = half_taps * N_SUB + 2;
    let mut ktbl = vec![0.0f64; tbl_len];
    let two_fc = 2.0 * cutoff;
    let inv_sub = 1.0 / (N_SUB as f64);
    let inv_two_ht = 1.0 / (2.0 * (half_taps as f64));

    for (k, slot) in ktbl.iter_mut().enumerate() {
        let d = (k as f64) * inv_sub;
        if d > (half_taps as f64) {
            *slot = 0.0;
            continue;
        }
        let sinc_v = if d < 1e-9 {
            two_fc
        } else {
            let x = PI * two_fc * d;
            two_fc * x.sin() / x
        };
        let u = 0.5 + d * inv_two_ht;
        let win = 0.42 - 0.5 * (2.0 * PI * u).cos() + 0.08 * (4.0 * PI * u).cos();
        *slot = sinc_v * win;
    }

    let sub_scale = N_SUB as f64;
    let max_k = half_taps * N_SUB;
    let mut out = Vec::with_capacity(n_out);

    for i in 0..n_out {
        let center = (i as f64) * ratio;
        let c_idx = center as usize;
        let j_start = (c_idx + 1).saturating_sub(half_taps);
        let j_end = (c_idx + half_taps).min(n_in - 1);

        let mut acc = 0.0f64;
        let mut wsum = 0.0f64;
        if has_non_finite {
            for (j, &raw) in input.iter().enumerate().take(j_end + 1).skip(j_start) {
                let sv = raw.to_f64();
                if !sv.is_finite() {
                    continue;
                }
                let ad = (center - (j as f64)).abs() * sub_scale;
                let ki = ad as usize;
                if ki >= max_k {
                    continue;
                }
                let frac = ad - (ki as f64);
                let w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                acc += sv * w;
                wsum += w;
            }
        } else {
            for (j, &raw) in input.iter().enumerate().take(j_end + 1).skip(j_start) {
                let ad = (center - (j as f64)).abs() * sub_scale;
                let ki = ad as usize;
                if ki >= max_k {
                    continue;
                }
                let frac = ad - (ki as f64);
                let w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                acc += raw.to_f64() * w;
                wsum += w;
            }
        }
        let fb = input[c_idx.min(n_in - 1)].to_f64();
        let val = if wsum > 1e-12 { acc / wsum } else { fb };
        out.push(if val.is_finite() && val.abs() >= 1e-30 {
            val
        } else {
            0.0
        });
    }
    Some(out)
}

/// Exact RIFF/WAVE decoder supporting PCM 8/16/24/32, IEEE float 32/64, G.711 A-law/u-law,
/// strict WAVE_FORMAT_EXTENSIBLE KSDATAFORMAT_SUBTYPE validation, and up to 32 `data` chunks.
pub fn try_decode_wav(buf: &[u8]) -> Option<(Vec<f32>, u32, u32, u32, f64, String)> {
    let len = buf.len();
    if len < 44 || &buf[0..4] != b"RIFF" || &buf[8..12] != b"WAVE" {
        return None;
    }

    let mut found_fmt = false;
    let mut audio_fmt: u16 = 0;
    let mut ch: u16 = 0;
    let mut bits: u16 = 0;
    let mut block_align: u16 = 0;
    let mut sr: u32 = 0;
    let mut byte_rate: u32 = 0;
    let mut data_spans: Vec<&[u8]> = Vec::new();

    let mut pos: usize = 12;
    while pos + 8 <= len {
        let ch_hdr = &buf[pos..pos + 4];
        let ch_sz = rd_u32le(&buf[pos + 4..pos + 8]);
        pos += 8;
        if pos > len {
            break;
        }
        let avail = (len - pos).min(ch_sz as usize);
        if ch_hdr == b"fmt " && avail >= 16 {
            let fp = &buf[pos..pos + avail];
            audio_fmt = rd_u16le(&fp[0..2]);
            ch = rd_u16le(&fp[2..4]);
            sr = rd_u32le(&fp[4..8]);
            byte_rate = rd_u32le(&fp[8..12]);
            block_align = rd_u16le(&fp[12..14]);
            bits = rd_u16le(&fp[14..16]);
            if audio_fmt == 0xFFFE {
                const KS_GUID_TAIL: [u8; 14] = [
                    0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B,
                    0x71,
                ];
                if avail >= 40 && fp[26..40] == KS_GUID_TAIL {
                    audio_fmt = rd_u16le(&fp[24..26]);
                }
            }
            found_fmt = true;
        } else if ch_hdr == b"data" && avail > 0 && data_spans.len() < 32 {
            data_spans.push(&buf[pos..pos + avail]);
        }
        let rem = len - pos;
        if (ch_sz as u64) >= (rem as u64) {
            break;
        }
        let adv = (ch_sz as usize) + ((ch_sz & 1) as usize);
        if adv > rem {
            break;
        }
        pos += adv;
    }

    let fmt_ok = matches!(audio_fmt, 1 | 3 | 6 | 7);
    if !found_fmt
        || data_spans.is_empty()
        || ch == 0
        || ch > 32
        || !(4000..=384_000).contains(&sr)
        || !fmt_ok
        || !bits.is_multiple_of(8)
    {
        return None;
    }

    let bps = (bits / 8) as usize;
    match audio_fmt {
        1 => {
            if !matches!(bps, 1..=4) {
                return None;
            }
        }
        3 => {
            if !matches!(bps, 4 | 8) {
                return None;
            }
        }
        _ => {
            if bps != 1 {
                return None;
            }
        }
    }

    let min_frame_bytes = (ch as usize) * bps;
    let frame_bytes = (block_align as usize).max(min_frame_bytes);
    if frame_bytes == 0 {
        return None;
    }

    let mut total_frames: usize = 0;
    for sp in &data_spans {
        total_frames = total_frames.saturating_add(sp.len() / frame_bytes);
    }
    let total_dur = (total_frames as f64) / (sr as f64);
    let max_frames = (VGA_MAX_ANALYSIS_SECONDS * (sr as f64)) as usize;
    let n_frames = total_frames.min(max_frames);
    if n_frames == 0 {
        return None;
    }

    let mut mono = Vec::with_capacity(n_frames);
    'outer: for span in &data_spans {
        let span_frames = span.len() / frame_bytes;
        for sf in 0..span_frames {
            if mono.len() >= n_frames {
                break 'outer;
            }
            let fp = &span[sf * frame_bytes..sf * frame_bytes + frame_bytes];
            let mut acc = 0.0f64;
            for c in 0..(ch as usize) {
                let sp = &fp[c * bps..c * bps + bps];
                let mut v = match audio_fmt {
                    1 => match bps {
                        1 => ((sp[0] as f64) - 128.0) / 128.0,
                        2 => (rd_u16le(sp) as i16 as f64) / 32768.0,
                        3 => (rd_i24le(sp) as f64) / 8_388_608.0,
                        4 => (rd_u32le(sp) as i32 as f64) / 2_147_483_648.0,
                        _ => 0.0,
                    },
                    3 => match bps {
                        4 => f32::from_bits(rd_u32le(sp)) as f64,
                        8 => f64::from_bits(rd_u64le(sp)),
                        _ => 0.0,
                    },
                    6 => decode_alaw_byte(sp[0]),
                    7 => decode_ulaw_byte(sp[0]),
                    _ => 0.0,
                };
                if !v.is_finite() || v.abs() < 1e-30 {
                    v = 0.0;
                }
                v = v.clamp(-1.0, 1.0);
                acc += v;
            }
            mono.push((acc / (ch as f64)) as f32);
        }
    }

    let br64 = if byte_rate > 0 {
        (byte_rate as u64).saturating_mul(8)
    } else {
        (sr as u64)
            .saturating_mul(ch as u64)
            .saturating_mul(bits as u64)
    };
    let bitrate = br64.min(2_000_000_000) as u32;
    let codec = match audio_fmt {
        6 => "pcm_alaw".to_string(),
        7 => "pcm_mulaw".to_string(),
        3 => format!("pcm_f_{bits}"),
        _ => format!("pcm_s_{bits}"),
    };
    Some((mono, sr, ch as u32, bitrate, total_dur, codec))
}

fn skip_id3v2_all(buf: &[u8]) -> usize {
    let mut off = 0usize;
    let len = buf.len();
    for _ in 0..8 {
        if off + 10 > len {
            break;
        }
        let b = &buf[off..];
        if &b[0..3] == b"ID3"
            && (b[6] & 0x80) == 0
            && (b[7] & 0x80) == 0
            && (b[8] & 0x80) == 0
            && (b[9] & 0x80) == 0
        {
            let mut sz = (((b[6] & 0x7F) as usize) << 21)
                | (((b[7] & 0x7F) as usize) << 14)
                | (((b[8] & 0x7F) as usize) << 7)
                | ((b[9] & 0x7F) as usize);
            sz += 10;
            if (b[5] & 0x10) != 0 {
                sz += 10;
            }
            if sz == 0 || sz >= len - off {
                break;
            }
            off += sz;
        } else {
            break;
        }
    }
    off
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SymphContainer {
    Flac,
    #[cfg(feature = "full-codecs")]
    Mp4,
    Ogg,
    #[cfg(feature = "full-codecs")]
    Mkv,
    #[cfg(feature = "full-codecs")]
    Aiff,
    Mpa,
    #[cfg(feature = "full-codecs")]
    Adts,
    #[cfg(feature = "full-codecs")]
    WavAdpcm,
}

#[cfg(feature = "full-codecs")]
fn validate_adpcm_wav(buf: &[u8]) -> Option<usize> {
    if buf.len() < 44 || &buf[0..4] != b"RIFF" || &buf[8..12] != b"WAVE" {
        return None;
    }
    let riff_len = rd_u32le(&buf[4..8]) as usize;
    let end = 8usize.checked_add(riff_len)?;
    if riff_len < 4 || end > buf.len() {
        return None;
    }
    let mut pos = 12usize;
    let mut saw_adpcm_fmt = false;
    let mut saw_data = false;
    let mut chunks = 0usize;
    while pos + 8 <= end {
        chunks += 1;
        if chunks > 256 {
            return None;
        }
        let cid = &buf[pos..pos + 4];
        let csz = rd_u32le(&buf[pos + 4..pos + 8]) as usize;
        pos += 8;
        if csz > end.saturating_sub(pos) {
            return None;
        }
        if cid == b"LIST" {
            // Validate RIFF LIST framing strictly (including ffmpeg's LIST/INFO/ISFT tags) while
            // blocking Symphonia 0.5.5 InfoChunk's unbounded `vec![0u8; len as usize]` OOM vector.
            if !(4..=1024 * 1024).contains(&csz) {
                return None;
            }
            let list_end = pos + csz;
            let is_info = &buf[pos..pos + 4] == b"INFO";
            let mut lp = pos + 4;
            let mut sub_chunks = 0usize;
            let mut info_bytes = 0usize;
            while lp + 8 <= list_end {
                sub_chunks += 1;
                if sub_chunks > 64 {
                    return None;
                }
                let sub_len = rd_u32le(&buf[lp + 4..lp + 8]) as usize;
                lp += 8;
                if sub_len > list_end.saturating_sub(lp) {
                    return None;
                }
                if is_info {
                    if sub_len > 64 * 1024 {
                        return None;
                    }
                    info_bytes = info_bytes.saturating_add(sub_len);
                    if info_bytes > 256 * 1024 {
                        return None;
                    }
                }
                let sub_adv = sub_len.saturating_add(sub_len & 1);
                if sub_adv > list_end.saturating_sub(lp) {
                    lp = list_end;
                    break;
                }
                lp += sub_adv;
            }
            // Reject truncated trailing subchunk header inside LIST
            if list_end.saturating_sub(lp) > 1 {
                return None;
            }
        } else if cid == b"fmt " {
            if csz < 20 {
                return None;
            }
            let fmt_tag = rd_u16le(&buf[pos..pos + 2]);
            let ch = rd_u16le(&buf[pos + 2..pos + 4]);
            let sr = rd_u32le(&buf[pos + 4..pos + 8]);
            let block_align = rd_u16le(&buf[pos + 12..pos + 14]);
            let bits = rd_u16le(&buf[pos + 14..pos + 16]);
            let extra_size = rd_u16le(&buf[pos + 16..pos + 18]) as usize;
            // Require exact fmt chunk size match so Symphonia ChunksReader cannot desync
            if 18usize.saturating_add(extra_size) != csz {
                return None;
            }
            if ch == 0 || ch > 2 || !(4000..=384_000).contains(&sr) || bits != 4 {
                return None;
            }
            let valid_adpcm = match fmt_tag {
                0x0011 => {
                    extra_size == 2
                        && block_align >= 4 * ch
                        && block_align <= 8191 + 4 * ch
                        && (ch == 1 || (block_align - 8).is_multiple_of(8))
                }
                0x0002 => {
                    extra_size >= 32
                        && block_align >= 7 * ch
                        && block_align <= 8191 + 7 * ch
                }
                _ => false,
            };
            if !valid_adpcm {
                return None;
            }
            saw_adpcm_fmt = true;
        } else if cid == b"data" && csz > 0 {
            saw_data = true;
        }
        let adv = csz.saturating_add(csz & 1);
        if adv > end.saturating_sub(pos) {
            break;
        }
        pos += adv;
    }
    if saw_adpcm_fmt && saw_data {
        Some(end)
    } else {
        None
    }
}

/// Pre-validate, classify, and sanitize untrusted container headers at offset 0 before instantiating
/// the exact Symphonia 0.5.5 `FormatReader` directly (bypassing Symphonia's 1 MiB `Probe` scanner
/// and `Id3v2Reader` completely). Reuses owned `Vec<u8>` in place whenever possible (zero extra copy!).
fn sanitize_for_symphonia(raw: Cow<'_, [u8]>) -> Option<(Vec<u8>, usize, SymphContainer)> {
    let id3_skip = skip_id3v2_all(&raw);
    let slice_len = raw.len().saturating_sub(id3_skip);
    if slice_len < 16 {
        return None;
    }
    if raw[id3_skip..].starts_with(b"ID3") {
        return None;
    }

    let take_subslice = |raw: Cow<'_, [u8]>, start: usize, end: usize| -> Vec<u8> {
        match raw {
            Cow::Owned(mut v) if start == 0 => {
                v.truncate(end);
                v
            }
            Cow::Owned(v) => v[start..end].to_vec(),
            Cow::Borrowed(s) => s[start..end].to_vec(),
        }
    };

    // 1b. ADPCM RIFF/WAVE (`0x0002` MS ADPCM / `0x0011` IMA ADPCM) routed safely to WavReader
    if raw[id3_skip..].starts_with(b"RIFF") {
        #[cfg(feature = "full-codecs")]
        {
            if id3_skip == 0 {
                if let Some(valid_end) = validate_adpcm_wav(&raw) {
                    return Some((take_subslice(raw, 0, valid_end), 0, SymphContainer::WavAdpcm));
                }
            }
        }
        return None;
    }

    // 2. FLAC (`fLaC`): require StreamInfo + is_last within 256 blocks, rewrite VorbisComment(4)/Picture(6) -> Padding(1)
    if raw[id3_skip..].starts_with(b"fLaC") {
        let end = raw.len();
        let mut out = take_subslice(raw, id3_skip, end);
        let mut pos = 4usize;
        let mut blocks = 0usize;
        let mut saw_streaminfo = false;
        let mut saw_last = false;
        while pos + 4 <= out.len() && blocks < 256 {
            let hdr = out[pos];
            let is_last = (hdr & 0x80) != 0;
            let btype = hdr & 0x7F;
            let blen = ((out[pos + 1] as usize) << 16)
                | ((out[pos + 2] as usize) << 8)
                | (out[pos + 3] as usize);
            pos += 4;
            if blen > out.len().saturating_sub(pos) {
                return None;
            }
            if blocks == 0 {
                if btype != 0 || blen != 34 {
                    return None;
                }
                saw_streaminfo = true;
            }
            if btype == 4 || btype == 6 {
                out[pos - 4] = (hdr & 0x80) | 1; // Rewrite to Padding block
            }
            pos += blen;
            blocks += 1;
            if is_last {
                saw_last = true;
                break;
            }
        }
        if !saw_streaminfo || !saw_last {
            return None;
        }
        return Some((out, id3_skip, SymphContainer::Flac));
    }

    // 3. MP4 / M4A (`ftyp`): deep box-tree validation (allows 1..=7 trailing zero-padding bytes at root only).
    // Always consume known MP4 signatures even when `full-codecs` is disabled so embedded MP3 tracks
    // cannot smuggle into raw MPEG sync scanning instead of triggering platform fallback.
    if slice_len >= 12 && &raw[id3_skip + 4..id3_skip + 8] == b"ftyp" {
        #[cfg(feature = "full-codecs")]
        {
            let mut budget = 16_384usize;
            let mut valid_end = slice_len;
            if validate_mp4_boxes_ex(
                &raw[id3_skip..],
                0,
                slice_len,
                0,
                Mp4Parent::Root,
                &mut budget,
                Some(&mut valid_end),
            ) {
                return Some((
                    take_subslice(raw, id3_skip, id3_skip + valid_end),
                    id3_skip,
                    SymphContainer::Mp4,
                ));
            }
        }
        return None;
    }

    // 4. MKV / WebM EBML (`\x1A\x45\xDF\xA3`): iterative structure, TimestampScale, lacing & CodecPrivate validation
    if raw[id3_skip..].starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        #[cfg(feature = "full-codecs")]
        {
            if validate_ebml_stream(&raw[id3_skip..]) {
                let end = raw.len();
                return Some((take_subslice(raw, id3_skip, end), id3_skip, SymphContainer::Mkv));
            }
        }
        return None;
    }

    // 5. OGG (`OggS`): per-serial-number BOS/Vorbis/FLAC header & codebook validation; safely strips benign trailing padding/ID3v1
    if raw[id3_skip..].starts_with(b"OggS") {
        let valid_end = validate_ogg_stream(&raw[id3_skip..])?;
        return Some((
            take_subslice(raw, id3_skip, id3_skip + valid_end),
            id3_skip,
            SymphContainer::Ogg,
        ));
    }

    // 6. AIFF / AIFC (`FORM....AIFF` / `FORM....AIFC`): chunk length bounds check
    if slice_len >= 12
        && &raw[id3_skip..id3_skip + 4] == b"FORM"
        && (&raw[id3_skip + 8..id3_skip + 12] == b"AIFF"
            || &raw[id3_skip + 8..id3_skip + 12] == b"AIFC")
    {
        #[cfg(feature = "full-codecs")]
        {
            if let Some(valid_end) = validate_aiff_chunks(&raw[id3_skip..]) {
                return Some((
                    take_subslice(raw, id3_skip, id3_skip + valid_end),
                    id3_skip,
                    SymphContainer::Aiff,
                ));
            }
        }
        return None;
    }

    // 7. Raw MPEG Audio (MP3/MP2/MP1) or raw ADTS AAC: find frame sync within first 4096 bytes
    //    and slice directly at the sync point (never allowing Symphonia Probe to scan into embedded containers).
    let slice = &raw[id3_skip..];
    let scan_lim = slice.len().saturating_sub(4).min(4096);
    for off in 0..=scan_lim {
        let b0 = slice[off];
        let b1 = slice[off + 1];
        if b0 == 0xFF && (b1 & 0xE0) == 0xE0 {
            // ADTS sync (`layer == 0`, i.e. `(b1 & 0xF6) == 0xF0`): never let unsupported ADTS
            // fall through to MPEG sync scanning inside AAC payloads.
            if (b1 & 0xF6) == 0xF0 && off + 7 <= slice.len() {
                let sr_idx = (slice[off + 2] >> 2) & 0x0F;
                let num_aac_frames = slice[off + 6] & 0x03;
                let frame_len = (((slice[off + 3] & 0x03) as usize) << 11)
                    | ((slice[off + 4] as usize) << 3)
                    | (((slice[off + 5] & 0xE0) as usize) >> 5);
                if sr_idx < 13 && frame_len >= 7 && off + frame_len <= slice.len() {
                    #[cfg(feature = "full-codecs")]
                    if b1 == 0xF1 && num_aac_frames == 0 {
                        let end = raw.len();
                        return Some((
                            take_subslice(raw, id3_skip + off, end),
                            id3_skip + off,
                            SymphContainer::Adts,
                        ));
                    }
                    let _ = num_aac_frames;
                    return None;
                }
            }
            // Check MPEG Audio sync: version != 01, layer != 00, bitrate_idx != 0xF, sr_idx != 3
            let ver = (b1 >> 3) & 0x03;
            let layer = (b1 >> 1) & 0x03;
            let b2 = slice[off + 2];
            let br_idx = (b2 >> 4) & 0x0F;
            let sr_idx = (b2 >> 2) & 0x03;
            if ver != 1 && layer != 0 && br_idx != 0x0F && sr_idx != 3 {
                let end = raw.len();
                return Some((
                    take_subslice(raw, id3_skip + off, end),
                    id3_skip + off,
                    SymphContainer::Mpa,
                ));
            }
        }
    }

    None
}

#[cfg(feature = "full-codecs")]
fn decode_ieee80_be_sr(b: &[u8]) -> Option<u32> {
    if b.len() < 10 {
        return None;
    }
    let exp_raw = u16::from_be_bytes([b[0], b[1]]);
    if (exp_raw & 0x8000) != 0 {
        return None; // negative
    }
    let exp = exp_raw & 0x7FFF;
    if !(0x3FFF..=0x4012).contains(&exp) {
        return None; // < 1 Hz or > 1 MHz / NaN / Inf
    }
    let mant = u64::from_be_bytes([b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9]]);
    if mant == 0 {
        return None;
    }
    let shift = 63i32 - ((exp as i32) - 0x3FFF);
    let sr = if shift >= 0 {
        mant >> (shift as u32)
    } else {
        return None;
    };
    if (4000..=384_000).contains(&sr) {
        Some(sr as u32)
    } else {
        None
    }
}

#[cfg(feature = "full-codecs")]
fn validate_aiff_chunks(buf: &[u8]) -> Option<usize> {
    if buf.len() < 12 {
        return None;
    }
    let is_aifc = &buf[8..12] == b"AIFC";
    let form_sz = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
    let end = 8usize.checked_add(form_sz)?;
    if form_sz < 4 || end > buf.len() {
        return None;
    }
    let mut pos = 12usize;
    let mut saw_comm = false;
    let mut chunks = 0usize;
    while pos + 8 <= end {
        chunks += 1;
        if chunks > 2048 {
            return None;
        }
        let cid = &buf[pos..pos + 4];
        let csz = u32::from_be_bytes([buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]]) as usize;
        pos += 8;
        if csz > end.saturating_sub(pos) {
            return None;
        }
        if cid == b"COMM" {
            if is_aifc {
                if csz < 23 {
                    return None;
                }
                let sl = buf[pos + 22] as usize;
                // Symphonia parse_aifc always reads 23 + sl + ((sl + 1) & 1) bytes without seeking
                if sl >= 255 || csz != 23 + sl + ((sl + 1) & 1) {
                    return None;
                }
            } else if csz != 18 {
                // Symphonia parse_aiff always reads exactly 18 bytes without seeking
                return None;
            }
            let ch = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
            if ch == 0 || ch > 32 {
                return None;
            }
            decode_ieee80_be_sr(&buf[pos + 8..pos + 18])?;
            saw_comm = true;
        } else if cid == b"SSND" && csz < 8 {
            return None;
        }
        pos += csz;
        if (csz & 1) != 0 && pos < end {
            pos += 1;
        }
    }
    if saw_comm {
        Some(end)
    } else {
        None
    }
}

#[cfg(feature = "full-codecs")]
fn read_mp4_descr_len(buf: &[u8], pos: &mut usize, end: usize) -> Option<usize> {
    let mut len = 0usize;
    for _ in 0..4 {
        if *pos >= end {
            return None;
        }
        let b = buf[*pos];
        *pos += 1;
        len = (len << 7) | ((b & 0x7F) as usize);
        if (b & 0x80) == 0 {
            return Some(len);
        }
    }
    Some(len)
}

#[cfg(feature = "full-codecs")]
fn validate_mp4_esds(buf: &[u8], start: usize, end: usize) -> bool {
    if end.saturating_sub(start) < 4 {
        return false;
    }
    let mut pos = start + 4; // skip fullbox version/flags
    let mut saw_es = false;
    while pos + 2 <= end {
        let tag = buf[pos];
        pos += 1;
        let Some(dlen) = read_mp4_descr_len(buf, &mut pos, end) else {
            return false;
        };
        if dlen > end.saturating_sub(pos) {
            return false;
        }
        let dend = pos + dlen;
        if tag == 0x03 {
            // ES_DescrTag: 2-byte ES_ID + 1-byte flags (min 3 bytes)
            if dlen < 3 {
                return false;
            }
            let mut ep = pos + 2;
            let flags = buf[ep];
            ep += 1;
            if (flags & 0x80) != 0 {
                if ep + 2 > dend {
                    return false;
                }
                ep += 2;
            }
            if (flags & 0x40) != 0 {
                if ep >= dend {
                    return false;
                }
                let ulen = buf[ep] as usize;
                ep += 1;
                if ulen > dend.saturating_sub(ep) {
                    return false;
                }
                ep += ulen;
            }
            if (flags & 0x20) != 0 {
                if ep + 2 > dend {
                    return false;
                }
                ep += 2;
            }
            // Symphonia atoms/esds.rs:146 creates ScopedStream(len - 3) without subtracting optional
            // depends_on/url/ocr fields, so if any flag in 0xE0 is set, reject trailing bytes past dend.
            if (flags & 0xE0) != 0 && dend != end {
                return false;
            }
            let mut saw_dec_cfg = false;
            while ep + 2 <= dend {
                let sub_tag = buf[ep];
                ep += 1;
                let Some(slen) = read_mp4_descr_len(buf, &mut ep, dend) else {
                    return false;
                };
                if slen > dend.saturating_sub(ep) {
                    return false;
                }
                let send = ep + slen;
                if sub_tag == 0x04 {
                    // DecoderConfigDescriptor: 13-byte fixed header + optional DecSpecificInfo(0x05)
                    if slen < 13 {
                        return false;
                    }
                    saw_dec_cfg = true;
                    let mut dp = ep + 13;
                    while dp + 2 <= send {
                        let dtag = buf[dp];
                        dp += 1;
                        let Some(ds_len) = read_mp4_descr_len(buf, &mut dp, send) else {
                            return false;
                        };
                        if ds_len > send.saturating_sub(dp) || (dtag == 0x05 && ds_len > 65536) {
                            return false;
                        }
                        dp += ds_len;
                    }
                } else if sub_tag == 0x06 {
                    // Symphonia esds.rs:344 SLDescriptor::read ignores _len and always consumes 1 byte (0x02)
                    if slen != 1 || buf[ep] != 0x02 {
                        return false;
                    }
                }
                ep = send;
            }
            if !saw_dec_cfg {
                return false;
            }
            saw_es = true;
        }
        pos = dend;
    }
    saw_es
}

#[cfg(all(test, feature = "full-codecs"))]
pub(crate) fn test_validate_mp4_boxes(buf: &[u8]) -> bool {
    let mut budget = 65_536usize;
    let mut valid_end = buf.len();
    validate_mp4_boxes_ex(
        buf,
        0,
        buf.len(),
        0,
        Mp4Parent::Root,
        &mut budget,
        Some(&mut valid_end),
    )
}

#[cfg(all(test, feature = "full-codecs"))]
pub(crate) fn test_validate_ebml_stream(buf: &[u8]) -> bool {
    validate_ebml_stream(buf)
}

#[cfg(feature = "full-codecs")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mp4Parent {
    Root,
    Moov,
    Udta,
    Stsd,
    Other,
}

#[cfg(feature = "full-codecs")]
fn validate_mp4_boxes(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    parent: Mp4Parent,
    budget: &mut usize,
) -> bool {
    validate_mp4_boxes_ex(buf, start, end, depth, parent, budget, None)
}

#[cfg(feature = "full-codecs")]
fn validate_mp4_boxes_ex(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    parent: Mp4Parent,
    budget: &mut usize,
    out_root_end: Option<&mut usize>,
) -> bool {
    if depth > 14 {
        return false;
    }
    let max_pkt = buf.len().min(16 * 1024 * 1024) as u32;
    let mut pos = start;
    while pos + 8 <= end {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let sz32 = u32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]) as u64;
        let btype = &buf[pos + 4..pos + 8];
        let (hdr_len, box_size) = if sz32 == 1 {
            if pos + 16 > end {
                return false;
            }
            let sz64 = u64::from_be_bytes([
                buf[pos + 8],
                buf[pos + 9],
                buf[pos + 10],
                buf[pos + 11],
                buf[pos + 12],
                buf[pos + 13],
                buf[pos + 14],
                buf[pos + 15],
            ]);
            (16usize, sz64)
        } else if sz32 == 0 {
            // Per ISO 14496-12 §4.2 & Symphonia atoms/mod.rs:318 (data_len = 0 -> u64 underflow on nested atoms):
            // only allow size==0 at top level for trailing data/padding atoms.
            if depth != 0 || !matches!(btype, b"mdat" | b"free" | b"skip") {
                return false;
            }
            (8usize, (end - pos) as u64)
        } else {
            (8usize, sz32)
        };
        if box_size < hdr_len as u64 || box_size > (end - pos) as u64 {
            return false;
        }
        let payload_start = pos + hdr_len;
        let box_end = pos + box_size as usize;
        let rem = box_end - payload_start;

        if parent == Mp4Parent::Stsd {
            // AudioSampleEntry inside `stsd`: version at +8..+10 determines header size (v0=28, v1=44, v2=64)
            if matches!(
                btype,
                b"mp4a"
                    | b"alac"
                    | b"lpcm"
                    | b"sowt"
                    | b"twos"
                    | b"fl32"
                    | b"fl64"
                    | b"in24"
                    | b"in32"
                    | b"raw "
                    | b"ulaw"
                    | b"alaw"
                    | b".mp3"
                    | b"fLaC"
                    | b"Opus"
                    | b"ac-3"
                    | b"ec-3"
                    | b"wave"
            ) {
                if rem < 28 {
                    return false;
                }
                let ver = u16::from_be_bytes([buf[payload_start + 8], buf[payload_start + 9]]);
                // Symphonia stsd.rs:199 hits unreachable!() for lpcm with version != 2
                if btype == b"lpcm" && ver != 2 {
                    return false;
                }
                let entry_hdr = match ver {
                    0 => 28usize,
                    1 => 44usize,
                    2 => 64usize,
                    _ => return false,
                };
                if rem < entry_hdr {
                    return false;
                }
                if ver == 2 {
                    // Symphonia stsd.rs:316-415 v2 AudioSampleEntry layout:
                    // +32..+40 sample_rate (f64), +40..+44 num_channels (u32), +60..+64 lpcm_frames_per_packet (u32)
                    let num_ch = u32::from_be_bytes([
                        buf[payload_start + 40],
                        buf[payload_start + 41],
                        buf[payload_start + 42],
                        buf[payload_start + 43],
                    ]);
                    let fpp = u32::from_be_bytes([
                        buf[payload_start + 60],
                        buf[payload_start + 61],
                        buf[payload_start + 62],
                        buf[payload_start + 63],
                    ]);
                    if fpp > 1_048_576
                        || (fpp as u64).saturating_mul((num_ch.max(1)) as u64) > 4_194_304
                    {
                        return false;
                    }
                }
                if rem > entry_hdr
                    && !validate_mp4_boxes(
                        buf,
                        payload_start + entry_hdr,
                        box_end,
                        depth + 1,
                        Mp4Parent::Other,
                        budget,
                    )
                {
                    return false;
                }
            }
            pos = box_end;
            continue;
        }

        match btype {
            b"moov" => {
                if !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Moov, budget) {
                    return false;
                }
            }
            b"mvex" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"edts"
            | b"moof" | b"traf" | b"sinf" | b"schi" | b"wave" => {
                if !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Other, budget) {
                    return false;
                }
            }
            b"udta" => {
                // Symphonia only parses moov->udta (TrakAtom ignores trak->udta, which may hold non-FullBox QuickTime meta)
                if parent == Mp4Parent::Moov
                    && !validate_mp4_boxes(buf, payload_start, box_end, depth + 1, Mp4Parent::Udta, budget)
                {
                    return false;
                }
            }
            b"meta" => {
                // Symphonia only parses `meta` at Root or directly inside `udta` (as an ISO FullBox);
                // Apple QuickTime / iOS Voice Memos `moov->meta` is non-FullBox and ignored by Symphonia.
                if matches!(parent, Mp4Parent::Root | Mp4Parent::Udta) {
                    if rem < 4 {
                        return false;
                    }
                    if !validate_mp4_boxes(buf, payload_start + 4, box_end, depth + 1, Mp4Parent::Other, budget) {
                        return false;
                    }
                }
            }
            b"ilst" => {
                // `ilst` contains item boxes, each containing `data` / `mean` / `name` atoms
                let mut ip = payload_start;
                while ip + 8 <= box_end {
                    if *budget == 0 {
                        return false;
                    }
                    *budget -= 1;
                    let isz = u32::from_be_bytes([buf[ip], buf[ip + 1], buf[ip + 2], buf[ip + 3]]) as usize;
                    if isz < 8 || isz > box_end - ip {
                        return false;
                    }
                    if !validate_mp4_boxes(buf, ip + 8, ip + isz, depth + 1, Mp4Parent::Other, budget) {
                        return false;
                    }
                    ip += isz;
                }
                if ip != box_end {
                    return false;
                }
            }
            b"data" => {
                if rem < 8 {
                    return false;
                }
            }
            b"mean" | b"name" => {
                if rem < 4 {
                    return false;
                }
            }
            b"hdlr" => {
                if rem < 24 {
                    return false;
                }
            }
            b"mdhd" => {
                // Prevent Symphonia TimeBase::new(1, 0) panic when timescale == 0
                if rem < 1 {
                    return false;
                }
                let ver = buf[payload_start];
                let ts = if ver == 0 {
                    if rem < 24 {
                        return false;
                    }
                    u32::from_be_bytes([
                        buf[payload_start + 12],
                        buf[payload_start + 13],
                        buf[payload_start + 14],
                        buf[payload_start + 15],
                    ])
                } else if ver == 1 {
                    if rem < 36 {
                        return false;
                    }
                    u32::from_be_bytes([
                        buf[payload_start + 20],
                        buf[payload_start + 21],
                        buf[payload_start + 22],
                        buf[payload_start + 23],
                    ])
                } else {
                    return false;
                };
                if ts == 0 {
                    return false;
                }
            }
            b"esds" => {
                if !validate_mp4_esds(buf, payload_start, box_end) {
                    return false;
                }
            }
            b"alac" => {
                // Child ALAC magic cookie box: 4-byte fullbox + 24-byte ALACSpecificConfig (rem == 28 or 52)
                if rem != 28 && rem != 52 {
                    return false;
                }
                let flen = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                if flen == 0 || flen > 65536 {
                    return false;
                }
            }
            b"stsd" => {
                // Symphonia StsdAtom::read does not scope to stsd's length and immediately reads n_entries >= 1;
                // require at least one 8-byte sample entry child inside stsd so it cannot overread into stbl siblings.
                if rem < 16 {
                    return false;
                }
                let count = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                if count == 0 || count > 64 {
                    return false;
                }
                if !validate_mp4_boxes(buf, payload_start + 8, box_end, depth + 1, Mp4Parent::Stsd, budget) {
                    return false;
                }
            }
            b"stsz" => {
                if rem < 12 {
                    return false;
                }
                let sample_size = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]);
                let sample_count = u32::from_be_bytes([
                    buf[payload_start + 8],
                    buf[payload_start + 9],
                    buf[payload_start + 10],
                    buf[payload_start + 11],
                ]) as u64;
                if sample_size == 0 {
                    if sample_count.saturating_mul(4) > (rem - 12) as u64 {
                        return false;
                    }
                    let mut p = payload_start + 12;
                    for _ in 0..sample_count {
                        let ssz = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                        if ssz > max_pkt {
                            return false;
                        }
                        p += 4;
                    }
                } else if sample_size > max_pkt {
                    return false;
                }
            }
            b"tfhd" => {
                if rem < 8 {
                    return false;
                }
                let flags = ((buf[payload_start + 1] as u32) << 16)
                    | ((buf[payload_start + 2] as u32) << 8)
                    | (buf[payload_start + 3] as u32);
                let mut off = payload_start + 8;
                if (flags & 0x000001) != 0 {
                    off += 8;
                }
                if (flags & 0x000002) != 0 {
                    off += 4;
                }
                if (flags & 0x000008) != 0 {
                    off += 4;
                }
                if (flags & 0x000010) != 0 {
                    if off + 4 > box_end {
                        return false;
                    }
                    let dsz = u32::from_be_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
                    if dsz > max_pkt {
                        return false;
                    }
                }
            }
            b"trex" => {
                if rem < 24 {
                    return false;
                }
                let dsz = u32::from_be_bytes([
                    buf[payload_start + 16],
                    buf[payload_start + 17],
                    buf[payload_start + 18],
                    buf[payload_start + 19],
                ]);
                if dsz > max_pkt {
                    return false;
                }
            }
            b"trun" => {
                if rem < 8 {
                    return false;
                }
                let flags = ((buf[payload_start + 1] as u32) << 16)
                    | ((buf[payload_start + 2] as u32) << 8)
                    | (buf[payload_start + 3] as u32);
                let sample_count = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if sample_count > 1_000_000 {
                    return false;
                }
                let mut off = payload_start + 8;
                if (flags & 0x000001) != 0 {
                    off += 4;
                }
                let fsf_off = off;
                let has_fsf = (flags & 0x000004) != 0;
                if has_fsf {
                    off += 4;
                }
                if off > box_end {
                    return false;
                }
                let has_dur = (flags & 0x000100) != 0;
                let has_sz = (flags & 0x000200) != 0;
                let has_fl = (flags & 0x000400) != 0;
                let has_cto = (flags & 0x000800) != 0;
                // Guard against Symphonia trun.rs:55-114 OOB indexing into empty sample_duration/sample_size
                if has_fsf && sample_count > 0 {
                    let fsf = u32::from_be_bytes([
                        buf[fsf_off],
                        buf[fsf_off + 1],
                        buf[fsf_off + 2],
                        buf[fsf_off + 3],
                    ]);
                    if (!has_dur && (fsf & 0x000004) != 0) || (!has_sz && (fsf & 0x000200) != 0) {
                        return false;
                    }
                }
                let stride = (has_dur as u64 + has_sz as u64 + has_fl as u64 + has_cto as u64) * 4;
                if sample_count.saturating_mul(stride) > (box_end - off) as u64 {
                    return false;
                }
                if has_sz {
                    let sz_off = if has_dur { 4 } else { 0 };
                    let mut p = off;
                    for _ in 0..sample_count {
                        let ssz = u32::from_be_bytes([
                            buf[p + sz_off],
                            buf[p + sz_off + 1],
                            buf[p + sz_off + 2],
                            buf[p + sz_off + 3],
                        ]);
                        if ssz > max_pkt {
                            return false;
                        }
                        p += stride as usize;
                    }
                }
            }
            b"stco" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(4) > (rem - 8) as u64 {
                    return false;
                }
            }
            b"co64" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(8) > (rem - 8) as u64 {
                    return false;
                }
            }
            b"stsc" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(12) > (rem - 8) as u64 {
                    return false;
                }
                // Guard against Symphonia stsc.rs:75 `first_chunk - 1` underflow
                let mut p = payload_start + 8;
                for _ in 0..cnt {
                    let first_chunk = u32::from_be_bytes([buf[p], buf[p + 1], buf[p + 2], buf[p + 3]]);
                    if first_chunk == 0 {
                        return false;
                    }
                    p += 12;
                }
            }
            b"stts" => {
                if rem < 8 {
                    return false;
                }
                let cnt = u32::from_be_bytes([
                    buf[payload_start + 4],
                    buf[payload_start + 5],
                    buf[payload_start + 6],
                    buf[payload_start + 7],
                ]) as u64;
                if cnt.saturating_mul(8) > (rem - 8) as u64 {
                    return false;
                }
            }
            _ => {}
        }
        pos = box_end;
    }
    // Reject 1..=7 trailing bytes inside nested container boxes (Symphonia AtomIterator overreads sibling atoms);
    // at root (depth == 0), safely allow 1..=7 trailing zero-padding bytes and report the truncated end offset.
    if pos == end
        || (depth == 0 && end.saturating_sub(pos) <= 7 && buf[pos..end].iter().all(|&b| b == 0))
    {
        if let Some(ore) = out_root_end {
            *ore = pos;
        }
        true
    } else {
        false
    }
}

#[cfg(feature = "full-codecs")]
fn read_ebml_vint(buf: &[u8], pos: usize, is_id: bool) -> Option<(u64, usize, usize, bool)> {
    let first = *buf.get(pos)?;
    if first == 0 {
        return None;
    }
    let width = first.leading_zeros() as usize + 1;
    let max_w = if is_id { 4 } else { 8 };
    if width > max_w || pos + width > buf.len() {
        return None;
    }
    let mut val = if is_id {
        first as u64
    } else {
        (first & 0xFFu8.checked_shr(width as u32).unwrap_or(0)) as u64
    };
    for i in 1..width {
        val = (val << 8) | (buf[pos + i] as u64);
    }
    // Match Symphonia ebml.rs:58 — only 1-byte 0xFF is treated as unknown size
    let unknown = !is_id && width == 1 && first == 0xFF;
    Some((val, pos + width, width, unknown))
}

#[cfg(feature = "full-codecs")]
fn validate_mkv_block_lacing(block: &[u8]) -> bool {
    let Some((_, p1, _, _)) = read_ebml_vint(block, 0, false) else {
        return false;
    };
    if p1 + 3 > block.len() {
        return false;
    }
    let flags = block[p1 + 2];
    let lacing = (flags >> 1) & 0x03;
    let mut p = p1 + 3;
    match lacing {
        0 => true,
        1 => {
            // Xiph lacing
            if p >= block.len() {
                return false;
            }
            let n_stored = block[p] as usize;
            p += 1;
            let mut sum = 0u64;
            for _ in 0..n_stored {
                let mut fsz = 0u64;
                loop {
                    if p >= block.len() {
                        return false;
                    }
                    let b = block[p] as u64;
                    p += 1;
                    fsz = fsz.saturating_add(b);
                    if b < 255 {
                        break;
                    }
                    if fsz > block.len() as u64 {
                        return false;
                    }
                }
                sum = sum.saturating_add(fsz);
                if sum > (block.len() - p) as u64 {
                    return false;
                }
            }
            true
        }
        2 => {
            // Fixed-size lacing
            if p >= block.len() {
                return false;
            }
            let frames = (block[p] as usize) + 1;
            p += 1;
            let rem = block.len() - p;
            rem.is_multiple_of(frames)
        }
        3 => {
            // EBML lacing (signed VINT deltas; prevent negative wraparound to huge u64)
            if p >= block.len() {
                return false;
            }
            let n_stored = block[p] as usize;
            p += 1;
            let mut sum = 0u64;
            let mut last_sz: Option<i64> = None;
            for _ in 0..n_stored {
                let Some((raw_v, np, width, unknown)) = read_ebml_vint(block, p, false) else {
                    return false;
                };
                // Symphonia ebml.rs:78 returns u64::MAX for 0xFF in both unsigned & signed VINTs -> 16 EB OOM
                if unknown {
                    return false;
                }
                p = np;
                let sz = if let Some(prev) = last_sz {
                    let half = (1i64 << (width * 7 - 1)) - 1;
                    let delta = (raw_v as i64).checked_sub(half);
                    let Some(d) = delta else {
                        return false;
                    };
                    let Some(next) = prev.checked_add(d) else {
                        return false;
                    };
                    if next < 0 {
                        return false;
                    }
                    next
                } else {
                    if raw_v > i64::MAX as u64 {
                        return false;
                    }
                    raw_v as i64
                };
                last_sz = Some(sz);
                sum = sum.saturating_add(sz as u64);
                if sum > (block.len() - p) as u64 {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

#[cfg(feature = "full-codecs")]
fn validate_mkv_track_codec_private(codec_id: &[u8], priv_data: &[u8]) -> bool {
    // Symphonia ebml.rs:491 truncates Type::String at the first NUL byte
    let codec_id = codec_id.split(|&b| b == 0).next().unwrap_or(codec_id);
    if codec_id == b"A_FLAC" {
        // Must start with `fLaC` and FIRST block MUST be StreamInfo (type 0, len 34)
        // to prevent Symphonia's mkv/demuxer.rs:127 infinite loop on non-StreamInfo first block!
        if priv_data.len() < 42 || &priv_data[0..4] != b"fLaC" {
            return false;
        }
        let b0_type = priv_data[4] & 0x7F;
        let b0_len = ((priv_data[5] as usize) << 16)
            | ((priv_data[6] as usize) << 8)
            | (priv_data[7] as usize);
        if b0_type != 0 || b0_len != 34 {
            return false;
        }
        return true;
    }
    if codec_id == b"A_VORBIS" {
        // Xiph-laced 3 Vorbis headers: [2, xiph(l0), xiph(l1), pkt0, pkt1, pkt2]
        if priv_data.len() < 16 || priv_data.len() > 512 * 1024 || priv_data[0] != 2 {
            return false;
        }
        let mut p = 1usize;
        let mut lens = [0usize; 2];
        for slot in &mut lens {
            let mut acc = 0usize;
            loop {
                if p >= priv_data.len() {
                    return false;
                }
                let b = priv_data[p] as usize;
                p += 1;
                acc = acc.saturating_add(b);
                if b < 255 {
                    break;
                }
                if acc > priv_data.len() {
                    return false;
                }
            }
            *slot = acc;
        }
        if lens[0].saturating_add(lens[1]) > priv_data.len().saturating_sub(p) {
            return false;
        }
        let pkt0 = &priv_data[p..p + lens[0]];
        let pkt1 = &priv_data[p + lens[0]..p + lens[0] + lens[1]];
        let pkt2 = &priv_data[p + lens[0] + lens[1]..];
        let Some((v_ch, v_bs0, v_bs1)) = parse_vorbis_ident_info(pkt0) else {
            return false;
        };
        if !validate_vorbis_comment_packet(pkt1)
            || !validate_vorbis_setup_packet(pkt2, v_ch, v_bs0, v_bs1)
        {
            return false;
        }
    }
    true
}

#[cfg(feature = "full-codecs")]
fn validate_ebml_stream(buf: &[u8]) -> bool {
    let mut stack: Vec<(usize, u64)> = vec![(buf.len(), 0)];
    let mut pos = 0usize;
    let mut elems = 0usize;
    const MAX_ELEMS: usize = 65_536;

    // Active TrackEntry state (reject nested 0xAE)
    let mut in_track = false;
    let mut track_codec_id: Option<&[u8]> = None;
    let mut track_codec_priv: Option<&[u8]> = None;

    // SeekHead verification: every SeekHead target (Tracks/Info/Tags/Cues) must point to an exact validated Segment child
    let mut segment_data_start: Option<usize> = None;
    let mut seg_children: HashSet<(usize, u64)> = HashSet::new();
    let mut in_seek = false;
    let mut seek_id: Option<u64> = None;
    let mut seek_pos: Option<u64> = None;
    let mut seek_targets: Vec<(u64, u64)> = Vec::new();

    while pos < buf.len() {
        while stack.len() > 1 {
            let Some(&(top_end, _)) = stack.last() else {
                return false;
            };
            if pos < top_end {
                break;
            }
            let Some((_, closed_eid)) = stack.pop() else {
                return false;
            };
            if closed_eid == 0xAE && in_track {
                if let (Some(cid), Some(cp)) = (track_codec_id, track_codec_priv) {
                    if !validate_mkv_track_codec_private(cid, cp) {
                        return false;
                    }
                }
                in_track = false;
                track_codec_id = None;
                track_codec_priv = None;
            } else if closed_eid == 0x4DBB && in_seek {
                if let (Some(sid), Some(spos)) = (seek_id, seek_pos) {
                    if seek_targets.len() >= 128 {
                        return false;
                    }
                    seek_targets.push((sid, spos));
                }
                in_seek = false;
                seek_id = None;
                seek_pos = None;
            }
        }
        let Some(&(cur_end, parent_eid)) = stack.last() else {
            return false;
        };
        if pos >= cur_end {
            break;
        }

        elems += 1;
        if elems > MAX_ELEMS {
            return false;
        }
        let elem_pos = pos;
        let Some((eid, p1, _, _)) = read_ebml_vint(buf, pos, true) else {
            return false;
        };
        let Some((dlen, p2, _, unknown)) = read_ebml_vint(buf, p1, false) else {
            return false;
        };
        // Reject element headers crossing past enclosing master container boundary (prevents cur_end - p2 underflow)
        if p2 > cur_end {
            return false;
        }

        if parent_eid == 0x18538067 {
            seg_children.insert((elem_pos, eid));
        }

        if unknown {
            // Unknown-size Segment only at top level (once), unknown-size Cluster only inside Segment
            if eid == 0x18538067 {
                if parent_eid != 0 || segment_data_start.is_some() || stack.len() >= 16 {
                    return false;
                }
                segment_data_start = Some(p2);
                stack.push((cur_end, eid));
                pos = p2;
                continue;
            } else if eid == 0x1F43B675 {
                if parent_eid != 0x18538067 {
                    return false;
                }
                // Sibling unknown-size Cluster: stay at current Segment depth
                pos = p2;
                continue;
            } else {
                return false;
            }
        }

        if dlen > cur_end.saturating_sub(p2) as u64 {
            return false;
        }
        let child_end = p2 + dlen as usize;

        // Master container elements
        if matches!(
            eid,
            0x1A45DFA3
                | 0x18538067
                | 0x114D9B74
                | 0x4DBB
                | 0x1549A966
                | 0x1654AE6B
                | 0xAE
                | 0xE1
                | 0x1F43B675
                | 0xA0
                | 0x1C53BB6B
                | 0xBB
                | 0xB7
                | 0x1254C367
                | 0x7373
                | 0x67C8
        ) {
            // Symphonia ebml.rs:143 confuses dlen==0 with unknown size -> assert_eq! panic
            if dlen == 0 {
                return false;
            }
            if stack.len() >= 16 {
                return false;
            }
            if eid == 0x18538067 {
                if parent_eid != 0 || segment_data_start.is_some() {
                    return false;
                }
                segment_data_start = Some(p2);
            }
            if eid == 0xAE {
                if in_track {
                    return false; // Reject nested TrackEntry clobbering outer track validation
                }
                in_track = true;
                track_codec_id = None;
                track_codec_priv = None;
            } else if eid == 0x4DBB {
                if in_seek {
                    return false;
                }
                in_seek = true;
                seek_id = None;
                seek_pos = None;
            }
            stack.push((child_end, eid));
            pos = p2;
            continue;
        }

        // Leaf element semantic checks
        match eid {
            0x2AD7B1 => {
                // TimestampScale: must be 1..=u32::MAX (prevents div-by-zero & u32::try_from.unwrap() panic)
                if dlen == 0 || dlen > 8 {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                if v == 0 || v > u32::MAX as u64 {
                    return false;
                }
            }
            0x53AB if parent_eid == 0x4DBB => {
                if dlen == 0 || dlen > 4 || seek_id.is_some() {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                seek_id = Some(v);
            }
            0x53AC if parent_eid == 0x4DBB => {
                // RFC 8794 / Symphonia ebml.rs:456: 0-byte EBML unsigned int decodes to 0
                if dlen > 8 || seek_pos.is_some() {
                    return false;
                }
                let mut v = 0u64;
                for &b in &buf[p2..child_end] {
                    v = (v << 8) | (b as u64);
                }
                seek_pos = Some(v);
            }
            0x86 if parent_eid == 0xAE => {
                if track_codec_id.is_some() {
                    return false;
                }
                track_codec_id = Some(&buf[p2..child_end]);
            }
            0x63A2 if parent_eid == 0xAE => {
                if track_codec_priv.is_some() {
                    return false;
                }
                track_codec_priv = Some(&buf[p2..child_end]);
            }
            0xA3 | 0xA1 => {
                // SimpleBlock / Block lacing validation
                if !validate_mkv_block_lacing(&buf[p2..child_end]) {
                    return false;
                }
            }
            _ => {}
        }

        pos = child_end;
    }

    // Flush any TrackEntry / Seek ending exactly at EOF
    if in_track {
        if let (Some(cid), Some(cp)) = (track_codec_id, track_codec_priv) {
            if !validate_mkv_track_codec_private(cid, cp) {
                return false;
            }
        }
    }
    if in_seek {
        if let (Some(sid), Some(spos)) = (seek_id, seek_pos) {
            if seek_targets.len() >= 128 {
                return false;
            }
            seek_targets.push((sid, spos));
        }
    }

    // Verify all SeekHead targets parsed by Symphonia demuxer.rs:337-406 point to unique validated Segment children
    if let Some(seg_start) = segment_data_start {
        let mut seen_seek_targets: HashSet<(u64, u64)> = HashSet::new();
        for (sid, spos) in seek_targets {
            if matches!(sid, 0x1654AE6B | 0x1549A966 | 0x1254C367 | 0x1C53BB6B) {
                if !seen_seek_targets.insert((sid, spos)) {
                    return false;
                }
                let Ok(off) = usize::try_from(spos) else {
                    return false;
                };
                let Some(abs_pos) = seg_start.checked_add(off) else {
                    return false;
                };
                if !seg_children.contains(&(abs_pos, sid)) {
                    return false;
                }
            }
        }
    }
    true
}

fn decode_base64_bounded(src: &[u8], max_out: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((src.len() * 3 / 4).min(max_out));
    let mut acc = 0u32;
    let mut bits = 0u32;
    for &b in src {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if out.len() >= max_out {
                return None;
            }
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

fn validate_flac_picture_body(body: &[u8]) -> bool {
    let mut p = 0usize;
    // picture_type (4) + mime_len (4)
    if body.len() < 8 {
        return false;
    }
    p += 4;
    let mime_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if mime_len > body.len().saturating_sub(p) {
        return false;
    }
    p += mime_len;
    if p + 4 > body.len() {
        return false;
    }
    let desc_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if desc_len > body.len().saturating_sub(p) {
        return false;
    }
    p += desc_len;
    // width(4) + height(4) + depth(4) + colors(4) + data_len(4) = 20 bytes
    if p + 20 > body.len() {
        return false;
    }
    p += 16;
    let data_len = u32::from_be_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    data_len <= body.len().saturating_sub(p)
}

fn validate_vorbis_comment_body(body: &[u8]) -> bool {
    let mut p = 0usize;
    if body.len() < 8 {
        return false;
    }
    let vlen = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if vlen > body.len().saturating_sub(p) {
        return false;
    }
    p += vlen;
    if p + 4 > body.len() {
        return false;
    }
    let n_c = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
    p += 4;
    if n_c > 4096 {
        return false;
    }
    for _ in 0..n_c {
        if p + 4 > body.len() {
            return false;
        }
        let clen = u32::from_le_bytes([body[p], body[p + 1], body[p + 2], body[p + 3]]) as usize;
        p += 4;
        if clen > body.len().saturating_sub(p) {
            return false;
        }
        let comment = &body[p..p + clen];
        // Match Symphonia vorbis.rs:146 Unicode case-folding (blocks U+212A Kelvin sign bypass)
        let tag = String::from_utf8_lossy(comment);
        if let Some((key, val)) = tag.split_once('=') {
            if key.to_lowercase() == "metadata_block_picture" {
                let Some(pic_bytes) = decode_base64_bounded(val.as_bytes(), 512 * 1024) else {
                    return false;
                };
                if !validate_flac_picture_body(&pic_bytes) {
                    return false;
                }
            }
        }
        p += clen;
    }
    true
}

fn validate_vorbis_comment_packet(pkt: &[u8]) -> bool {
    if pkt.len() < 15 || &pkt[0..7] != b"\x03vorbis" {
        return false;
    }
    validate_vorbis_comment_body(&pkt[7..])
}

struct LsbBitReader<'a> {
    buf: &'a [u8],
    bit_pos: usize,
}

impl<'a> LsbBitReader<'a> {
    fn new(buf: &'a [u8], byte_offset: usize) -> Self {
        Self {
            buf,
            bit_pos: byte_offset * 8,
        }
    }
    fn bits_left(&self) -> usize {
        (self.buf.len() * 8).saturating_sub(self.bit_pos)
    }
    fn read_bits(&mut self, n: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        if n > 32 || (n as usize) > self.bits_left() {
            return None;
        }
        let mut val = 0u32;
        for i in 0..n {
            let bp = self.bit_pos + (i as usize);
            let bit = ((self.buf[bp >> 3] >> (bp & 7)) & 1) as u32;
            val |= bit << i;
        }
        self.bit_pos += n as usize;
        Some(val)
    }
    fn skip_bits(&mut self, n: u64) -> bool {
        if n > self.bits_left() as u64 {
            return false;
        }
        self.bit_pos += n as usize;
        true
    }
}

fn vorbis_ilog(v: u32) -> u32 {
    if v == 0 {
        0
    } else {
        32 - v.leading_zeros()
    }
}

/// Validate the 30-byte Vorbis identification header (Vorbis I §4.2.2) and return
/// `(channels, blocksize_0_exp, blocksize_1_exp)`.
fn parse_vorbis_ident_info(pkt: &[u8]) -> Option<(u8, u8, u8)> {
    if pkt.len() != 30 || !pkt.starts_with(b"\x01vorbis") {
        return None;
    }
    if rd_u32le(&pkt[7..11]) != 0 {
        return None;
    }
    let ch = pkt[11];
    let sr = rd_u32le(&pkt[12..16]);
    let bs0 = pkt[28] & 0x0F;
    let bs1 = (pkt[28] >> 4) & 0x0F;
    if ch == 0 || ch > 32 || sr == 0 || bs0 < 6 || bs0 > bs1 || bs1 > 13 || pkt[29] != 1 {
        return None;
    }
    Some((ch, bs0, bs1))
}

fn validate_vorbis_setup_packet(pkt: &[u8], n_ch: u8, bs0_exp: u8, bs1_exp: u8) -> bool {
    if pkt.len() < 10 || &pkt[0..7] != b"\x05vorbis" {
        return false;
    }
    let mut br = LsbBitReader::new(pkt, 7);
    let Some(cb_count_m1) = br.read_bits(8) else {
        return false;
    };
    let cb_count = cb_count_m1 + 1;
    if cb_count > 128 {
        return false;
    }
    let mut cb_dims = Vec::with_capacity(cb_count as usize);
    let mut cb_entries = Vec::with_capacity(cb_count as usize);
    let mut cb_used = Vec::with_capacity(cb_count as usize);
    let mut total_entries = 0u64;
    let mut total_vq_elems = 0u64;
    for _ in 0..cb_count {
        let Some(sync) = br.read_bits(24) else {
            return false;
        };
        if sync != 0x564342 {
            return false;
        }
        let Some(dims) = br.read_bits(16) else {
            return false;
        };
        let Some(entries) = br.read_bits(24) else {
            return false;
        };
        let dims = dims as u16;
        cb_dims.push(dims);
        cb_entries.push(entries);
        // Reject entries == 0 (empty Codebook.table panics in BitReaderRtl::read_codebook) and cap
        // per-codebook & cumulative allocations to prevent Symphonia codebook.rs OOM amplification.
        total_entries = total_entries.saturating_add(entries as u64);
        if entries == 0
            || entries > 65_536
            || total_entries > 131_072
            || (entries as u64).saturating_mul(dims as u64) > 262_144
        {
            return false;
        }
        let Some(ordered) = br.read_bits(1) else {
            return false;
        };
        // Track Kraft sum to reject overspecified Huffman trees (guards synthesize_codewords
        // next_codeword[0 - 1] underflow/OOB panic when len == 32 on a saturated tree).
        let mut kraft: u64 = 0;
        let mut used_entries: u32 = 0;
        if ordered == 0 {
            let Some(sparse) = br.read_bits(1) else {
                return false;
            };
            if sparse != 0 {
                for _ in 0..entries {
                    let Some(used) = br.read_bits(1) else {
                        return false;
                    };
                    if used != 0 {
                        let Some(len_m1) = br.read_bits(5) else {
                            return false;
                        };
                        let len = len_m1 + 1;
                        used_entries = used_entries.saturating_add(1);
                        kraft = kraft.saturating_add(1u64 << (32 - len));
                        if kraft > (1u64 << 32) {
                            return false;
                        }
                    }
                }
            } else {
                for _ in 0..entries {
                    let Some(len_m1) = br.read_bits(5) else {
                        return false;
                    };
                    let len = len_m1 + 1;
                    used_entries = used_entries.saturating_add(1);
                    kraft = kraft.saturating_add(1u64 << (32 - len));
                    if kraft > (1u64 << 32) {
                        return false;
                    }
                }
            }
        } else {
            let Some(cur_len_m1) = br.read_bits(5) else {
                return false;
            };
            let mut cur_len = cur_len_m1 + 1;
            let mut cur_entry = 0u32;
            let mut guard = 0u32;
            while cur_entry < entries {
                guard += 1;
                if guard > 64 {
                    return false;
                }
                let nb = vorbis_ilog(entries - cur_entry);
                let Some(num) = br.read_bits(nb) else {
                    return false;
                };
                if (num > 0 && cur_len > 32) || cur_len > 33 {
                    return false;
                }
                if num > 0 {
                    used_entries = used_entries.saturating_add(num);
                    kraft = kraft.saturating_add((num as u64).saturating_mul(1u64 << (32 - cur_len)));
                    if kraft > (1u64 << 32) {
                        return false;
                    }
                }
                cur_entry = cur_entry.saturating_add(num);
                if cur_entry > entries {
                    return false;
                }
                cur_len += 1;
            }
        }
        cb_used.push(used_entries);
        let Some(lookup_type) = br.read_bits(4) else {
            return false;
        };
        match lookup_type {
            0 => {}
            1 | 2 => {
                total_vq_elems =
                    total_vq_elems.saturating_add((entries as u64).saturating_mul(dims as u64));
                if total_vq_elems > 524_288 {
                    return false;
                }
                if !br.skip_bits(64) {
                    return false;
                }
                let Some(vb_m1) = br.read_bits(4) else {
                    return false;
                };
                let val_bits = (vb_m1 + 1) as u64;
                if !br.skip_bits(1) {
                    return false;
                }
                let lv = if lookup_type == 1 {
                    if dims == 0 {
                        return false;
                    }
                    // Validate Symphonia codebook.rs:43-46 exact f32 powf & checked u32::pow assertions
                    let sv = (entries as f32).powf(1.0f32 / f32::from(dims)).floor() as u32;
                    let ok_lo = sv.checked_pow(u32::from(dims)).is_some_and(|p| p <= entries);
                    let ok_hi = sv
                        .checked_add(1)
                        .and_then(|v| v.checked_pow(u32::from(dims)))
                        .is_some_and(|p| p > entries);
                    if !ok_lo || !ok_hi {
                        return false;
                    }
                    sv as u64
                } else {
                    // Symphonia codebook.rs:97 panics on chunks_exact_mut(0) when dims == 0
                    if dims == 0 {
                        return false;
                    }
                    (entries as u64).saturating_mul(dims as u64)
                };
                if lv > 262_144 || !br.skip_bits(lv.saturating_mul(val_bits)) {
                    return false;
                }
            }
            _ => return false,
        }
    }

    // Time-domain transforms (placeholders: count + 1, each 16 bits == 0)
    let Some(tdt_m1) = br.read_bits(6) else {
        return false;
    };
    for _ in 0..=tdt_m1 {
        if br.read_bits(16) != Some(0) {
            return false;
        }
    }

    // Floors (types 0 and 1)
    let Some(floor_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut floor_max_x: Vec<Option<u32>> = Vec::with_capacity((floor_cnt_m1 + 1) as usize);
    for _ in 0..=floor_cnt_m1 {
        let Some(ft) = br.read_bits(16) else {
            return false;
        };
        match ft {
            0 => {
                // order(8) + rate(16) + bark_map_size(16) + amp_bits(6) + amp_off(8) = 54 bits
                if !br.skip_bits(54) {
                    return false;
                }
                let Some(nb_m1) = br.read_bits(4) else {
                    return false;
                };
                // Symphonia floor0 reads ilog(floor0_number_of_books) bits and indexes [u8; 16] without bounds check;
                // nb_m1 == 15 -> floor0_number_of_books == 16 -> ilog(16) == 5 bits (0..=31) -> OOB panic.
                if nb_m1 >= 15 {
                    return false;
                }
                for _ in 0..=nb_m1 {
                    let Some(bk) = br.read_bits(8) else {
                        return false;
                    };
                    if bk >= cb_count || cb_used[bk as usize] == 0 {
                        return false;
                    }
                }
                floor_max_x.push(None);
            }
            1 => {
                let Some(parts) = br.read_bits(5) else {
                    return false;
                };
                let parts = parts as usize;
                let mut part_cls = [0u8; 32];
                let mut cls_dims = [0u8; 16];
                let mut sub_books: Vec<usize> = Vec::new();
                if parts > 0 {
                    let mut max_cls = 0u8;
                    for slot in part_cls.iter_mut().take(parts) {
                        let Some(c) = br.read_bits(4) else {
                            return false;
                        };
                        *slot = c as u8;
                        max_cls = max_cls.max(*slot);
                    }
                    let num_cls = (max_cls as usize) + 1;
                    for cd in cls_dims.iter_mut().take(num_cls) {
                        let Some(dm1) = br.read_bits(3) else {
                            return false;
                        };
                        let Some(sub_bits) = br.read_bits(2) else {
                            return false;
                        };
                        *cd = (dm1 + 1) as u8;
                        if sub_bits != 0 {
                            let Some(mb) = br.read_bits(8) else {
                                return false;
                            };
                            if mb >= cb_count || cb_used[mb as usize] == 0 {
                                return false;
                            }
                        }
                        let n_sub = 1usize << sub_bits;
                        for _ in 0..n_sub {
                            let Some(sb) = br.read_bits(8) else {
                                return false;
                            };
                            if sb > 0 {
                                let sb_idx = (sb - 1) as usize;
                                if sb_idx >= cb_count as usize || cb_used[sb_idx] == 0 {
                                    return false;
                                }
                                sub_books.push(sb_idx);
                            }
                        }
                    }
                }
                let Some(mult_m1) = br.read_bits(2) else {
                    return false;
                };
                // Symphonia floor.rs:647 reads 7-bit floor_y (0..=127) without checking < 86 for mult==3
                // (mult_m1==2), indexing FLOOR1_INVERSE_DB_TABLE[y] out of bounds; also enforce
                // subclass codebook entry counts <= range so synthesis_step1 stays within [0, 255].
                if mult_m1 == 2 {
                    return false;
                }
                let range: u32 = [256, 128, 86, 64][mult_m1 as usize];
                if sub_books.iter().any(|&sb_idx| cb_entries[sb_idx] > range) {
                    return false;
                }
                let Some(rangebits) = br.read_bits(4) else {
                    return false;
                };
                // Reject duplicate or zero Floor1 x-list entries (Vorbis I §7.2.2) so Symphonia's
                // render_line() cannot divide by zero when x == 0 repeats the implicit x_list[0] = 0.
                let mut x_vals = [0u32; 65];
                x_vals[0] = 0;
                x_vals[1] = 1u32 << rangebits;
                let mut x_len = 2usize;
                for &c_idx in part_cls.iter().take(parts) {
                    let d = cls_dims[c_idx as usize] as usize;
                    if x_len + d > 65 {
                        return false;
                    }
                    for _ in 0..d {
                        let Some(xv) = br.read_bits(rangebits) else {
                            return false;
                        };
                        if xv == 0 || x_vals[..x_len].contains(&xv) {
                            return false;
                        }
                        x_vals[x_len] = xv;
                        x_len += 1;
                    }
                }
                let max_x = x_vals[2..x_len].iter().copied().max().unwrap_or(0);
                floor_max_x.push(Some(max_x));
            }
            _ => return false,
        }
    }

    // Residues (types 0..=2): verify classbook & VQ books are non-empty and dims > 0
    let Some(res_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut res_types: Vec<u16> = Vec::with_capacity((res_cnt_m1 + 1) as usize);
    for _ in 0..=res_cnt_m1 {
        let Some(rt) = br.read_bits(16) else {
            return false;
        };
        if rt > 2 {
            return false;
        }
        res_types.push(rt as u16);
        let Some(r_begin) = br.read_bits(24) else {
            return false;
        };
        let Some(r_end) = br.read_bits(24) else {
            return false;
        };
        if r_end < r_begin {
            return false;
        }
        if !br.skip_bits(24) {
            return false;
        }
        let Some(cls_m1) = br.read_bits(6) else {
            return false;
        };
        let Some(classbook) = br.read_bits(8) else {
            return false;
        };
        if classbook >= cb_count
            || cb_dims[classbook as usize] == 0
            || cb_used[classbook as usize] == 0
        {
            return false;
        }
        let n_cls = (cls_m1 + 1) as usize;
        let mut used_masks = Vec::with_capacity(n_cls);
        for _ in 0..n_cls {
            let Some(lo) = br.read_bits(3) else {
                return false;
            };
            let Some(has_hi) = br.read_bits(1) else {
                return false;
            };
            let hi = if has_hi != 0 {
                let Some(h) = br.read_bits(5) else {
                    return false;
                };
                h
            } else {
                0
            };
            used_masks.push((hi << 3) | lo);
        }
        for mask in used_masks {
            for bit in 0..8 {
                if (mask & (1 << bit)) != 0 {
                    let Some(bk) = br.read_bits(8) else {
                        return false;
                    };
                    if bk == 0
                        || bk >= cb_count
                        || cb_dims[bk as usize] == 0
                        || cb_used[bk as usize] == 0
                    {
                        return false;
                    }
                }
            }
        }
    }

    // Mappings (Vorbis I §4.2.4, type 0): guard Symphonia residue.rs:155 deinterleave_2 bug
    // (Type-2 residue on exactly 2 channels with ch0 > 0 panics OOB or silently corrupts ch3)
    let Some(map_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    let mut map_floors: Vec<Vec<usize>> = Vec::with_capacity((map_cnt_m1 + 1) as usize);
    for _ in 0..=map_cnt_m1 {
        let Some(mt) = br.read_bits(16) else {
            return false;
        };
        if mt != 0 {
            return false;
        }
        let Some(has_submaps) = br.read_bits(1) else {
            return false;
        };
        let submaps = if has_submaps != 0 {
            let Some(sm_m1) = br.read_bits(4) else {
                return false;
            };
            (sm_m1 + 1) as usize
        } else {
            1
        };
        let Some(has_polar) = br.read_bits(1) else {
            return false;
        };
        if has_polar != 0 {
            let Some(cs_m1) = br.read_bits(8) else {
                return false;
            };
            let ch_bits = vorbis_ilog(u32::from(n_ch).saturating_sub(1));
            for _ in 0..=cs_m1 {
                let Some(mag) = br.read_bits(ch_bits) else {
                    return false;
                };
                let Some(ang) = br.read_bits(ch_bits) else {
                    return false;
                };
                if mag == ang || mag >= u32::from(n_ch) || ang >= u32::from(n_ch) {
                    return false;
                }
            }
        }
        if br.read_bits(2) != Some(0) {
            return false;
        }
        let mut mux = vec![0usize; n_ch as usize];
        if submaps > 1 {
            for m in &mut mux {
                let Some(s) = br.read_bits(4) else {
                    return false;
                };
                if (s as usize) >= submaps {
                    return false;
                }
                *m = s as usize;
            }
        }
        let mut sub_floors = Vec::with_capacity(submaps);
        let mut sub_res = Vec::with_capacity(submaps);
        for _ in 0..submaps {
            if br.read_bits(8).is_none() {
                return false;
            }
            let Some(fl) = br.read_bits(8) else {
                return false;
            };
            let Some(rs) = br.read_bits(8) else {
                return false;
            };
            if (fl as usize) >= floor_max_x.len() || (rs as usize) >= res_types.len() {
                return false;
            }
            sub_floors.push(fl as usize);
            sub_res.push(rs as usize);
        }
        for (s_idx, &r_idx) in sub_res.iter().enumerate() {
            if res_types[r_idx] == 2 {
                let mut ch_cnt = 0usize;
                let mut first_ch = 0usize;
                for (ch_i, &ms) in mux.iter().enumerate() {
                    if ms == s_idx {
                        if ch_cnt == 0 {
                            first_ch = ch_i;
                        }
                        ch_cnt += 1;
                    }
                }
                if ch_cnt == 2 && first_ch > 0 {
                    return false;
                }
            }
        }
        map_floors.push(sub_floors);
    }

    // Modes (Vorbis I §4.2.4): enforce Floor1 x_vals < block half-size n (guards floor.rs:795,802)
    let Some(mode_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    for _ in 0..=mode_cnt_m1 {
        let Some(block_flag) = br.read_bits(1) else {
            return false;
        };
        let Some(win_type) = br.read_bits(16) else {
            return false;
        };
        let Some(xform_type) = br.read_bits(16) else {
            return false;
        };
        let Some(mapping) = br.read_bits(8) else {
            return false;
        };
        let mapping = mapping as usize;
        if win_type != 0 || xform_type != 0 || mapping >= map_floors.len() {
            return false;
        }
        let bs_exp = if block_flag != 0 { bs1_exp } else { bs0_exp };
        let n_half = 1u32 << (bs_exp - 1);
        for &fl in &map_floors[mapping] {
            if let Some(max_x) = floor_max_x[fl] {
                if max_x >= n_half {
                    return false;
                }
            }
        }
    }
    br.read_bits(1) == Some(1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OggStreamKind {
    Vorbis { stage: u8, n_ch: u8, bs0_exp: u8, bs1_exp: u8 }, // 1=expect comment, 2=expect setup, 3=audio
    Flac { expect_hdrs: bool },
    Opus { expect_tags: bool },
    Other,
}

struct OggStreamState {
    kind: OggStreamKind,
    pkt: Vec<u8>,
    prev_seq: Option<u32>,
    skip_audio_pkt: bool,
}

fn verify_ogg_page_crc(page: &[u8]) -> bool {
    if page.len() < 27 {
        return false;
    }
    let expected = u32::from_le_bytes([page[22], page[23], page[24], page[25]]);
    let mut crc = Crc32::new(0);
    crc.process_buf_bytes(&page[0..22]);
    crc.process_buf_bytes(&[0u8; 4]);
    crc.process_buf_bytes(&page[26..]);
    crc.crc() == expected
}

fn validate_ogg_stream(buf: &[u8]) -> Option<usize> {
    let mut pos = 0usize;
    let mut streams: HashMap<u32, OggStreamState> = HashMap::new();
    let mut pages = 0usize;
    let mut any_valid_audio_hdr = false;
    let mut in_bos_group = true;
    let mut saw_audio_in_chain = false;

    while pos < buf.len() {
        if pos + 27 > buf.len() || &buf[pos..pos + 4] != b"OggS" {
            // Allow benign small trailer (e.g. ID3v1 128B tag or zero padding) ONLY after a complete valid stream
            // and ONLY when no smuggled `OggS` sync pattern appears in the trailer; caller truncates to `pos`.
            let rem = &buf[pos..];
            if any_valid_audio_hdr && rem.len() <= 4096 && !rem.windows(4).any(|w| w == b"OggS") {
                break;
            }
            return None;
        }
        pages += 1;
        if pages > 200_000 {
            return None;
        }
        let version = buf[pos + 4];
        let hdr_type = buf[pos + 5];
        if version != 0 || (hdr_type & 0xF8) != 0 {
            return None;
        }
        let is_cont = (hdr_type & 0x01) != 0;
        let is_bos = (hdr_type & 0x02) != 0;
        let serial = u32::from_le_bytes([buf[pos + 14], buf[pos + 15], buf[pos + 16], buf[pos + 17]]);
        let seq = u32::from_le_bytes([buf[pos + 18], buf[pos + 19], buf[pos + 20], buf[pos + 21]]);
        let n_seg = buf[pos + 26] as usize;
        let seg_tbl_end = pos + 27 + n_seg;
        if seg_tbl_end > buf.len() {
            return None;
        }
        let body_len: usize = buf[pos + 27..seg_tbl_end].iter().map(|&b| b as usize).sum();
        let page_end = seg_tbl_end + body_len;
        if page_end > buf.len() {
            return None;
        }
        if !verify_ogg_page_crc(&buf[pos..page_end]) {
            return None;
        }

        if is_bos {
            if is_cont || n_seg == 0 {
                return None;
            }
            let segs = &buf[pos + 27..seg_tbl_end];
            if segs[..n_seg - 1].iter().any(|&s| s != 255) || segs[n_seg - 1] == 255 {
                return None;
            }
            // Mirror OggReader::start_new_physical_stream: a new BOS page after a non-BOS page
            // is ONLY legal as a new chained physical stream AFTER at least one audio packet has
            // completed in the current chain; mid-Loop-2 is_bos smuggling would bypass validation.
            if !in_bos_group {
                if !saw_audio_in_chain {
                    return None;
                }
                if streams.values().any(|prev| {
                    matches!(
                        prev.kind,
                        OggStreamKind::Vorbis { stage: 1 | 2, .. }
                            | OggStreamKind::Flac { expect_hdrs: true }
                            | OggStreamKind::Opus { expect_tags: true }
                    )
                }) {
                    return None;
                }
                streams.clear();
                in_bos_group = true;
                saw_audio_in_chain = false;
            }
            if streams.contains_key(&serial) || streams.len() >= 16 {
                return None;
            }
            let bos_pkt = &buf[seg_tbl_end..page_end];
            let kind = if bos_pkt.starts_with(b"\x01vorbis") {
                let (n_ch, bs0_exp, bs1_exp) = parse_vorbis_ident_info(bos_pkt)?;
                OggStreamKind::Vorbis {
                    stage: 1,
                    n_ch,
                    bs0_exp,
                    bs1_exp,
                }
            } else if bos_pkt.starts_with(b"\x7FFLAC") {
                // Match Symphonia mappings/flac.rs: exact 51-byte BOS header, major version 1, `fLaC`
                if bos_pkt.len() != 51 || bos_pkt[5] != 1 || &bos_pkt[9..13] != b"fLaC" {
                    return None;
                }
                let b0 = bos_pkt[13];
                let b0_len = ((bos_pkt[14] as usize) << 16)
                    | ((bos_pkt[15] as usize) << 8)
                    | (bos_pkt[16] as usize);
                if (b0 & 0x7F) != 0 || b0_len != 34 {
                    return None;
                }
                let is_last = (b0 & 0x80) != 0;
                if is_last {
                    any_valid_audio_hdr = true;
                }
                OggStreamKind::Flac { expect_hdrs: !is_last }
            } else if bos_pkt.starts_with(b"OpusHead")
                && bos_pkt.len() >= 19
                && bos_pkt[8] <= 0x0F
                && bos_pkt[9] > 0
                && ((bos_pkt[18] == 0 && bos_pkt[9] <= 2) || (bos_pkt[18] == 1 && bos_pkt[9] <= 8))
            {
                OggStreamKind::Opus { expect_tags: true }
            } else {
                OggStreamKind::Other
            };
            streams.insert(
                serial,
                OggStreamState {
                    kind,
                    pkt: Vec::new(),
                    prev_seq: None,
                    skip_audio_pkt: false,
                },
            );
            pos = page_end;
            continue;
        }

        in_bos_group = false;

        if let Some(st) = streams.get_mut(&serial) {
            if st.prev_seq.is_some_and(|p| seq == p) {
                return None;
            }
            let seq_gap = st.prev_seq.is_some_and(|p| seq < p || seq - p > 1);
            if seq_gap || (!is_cont && (!st.pkt.is_empty() || st.skip_audio_pkt)) {
                st.pkt.clear();
                st.skip_audio_pkt = false;
            }
            st.prev_seq = Some(seq);

            let mut drop_orphan_cont = is_cont && st.pkt.is_empty() && !st.skip_audio_pkt;
            let mut cursor = seg_tbl_end;

            for &sl in &buf[pos + 27..seg_tbl_end] {
                let l = sl as usize;
                let seg = &buf[cursor..cursor + l];
                cursor += l;

                if drop_orphan_cont {
                    if sl < 255 {
                        drop_orphan_cont = false;
                    }
                    continue;
                }

                if st.pkt.is_empty() && !st.skip_audio_pkt && !seg.is_empty() {
                    let first = seg[0];
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 3, .. } if (first & 1) == 0 => {
                            st.skip_audio_pkt = true;
                        }
                        OggStreamKind::Flac { expect_hdrs: false } if first == 0xFF => {
                            st.skip_audio_pkt = true;
                        }
                        OggStreamKind::Opus { expect_tags: false } | OggStreamKind::Other => {
                            st.skip_audio_pkt = true;
                        }
                        _ => {}
                    }
                }

                if st.skip_audio_pkt {
                    if sl < 255 {
                        st.skip_audio_pkt = false;
                        if !matches!(st.kind, OggStreamKind::Other) {
                            saw_audio_in_chain = true;
                        }
                    }
                    continue;
                }

                if st.pkt.len() + l > 512 * 1024 {
                    return None;
                }
                st.pkt.extend_from_slice(seg);

                if sl < 255 {
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 1, n_ch, bs0_exp, bs1_exp } => {
                            if !validate_vorbis_comment_packet(&st.pkt) {
                                return None;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 2, n_ch, bs0_exp, bs1_exp };
                        }
                        OggStreamKind::Vorbis { stage: 2, n_ch, bs0_exp, bs1_exp } => {
                            if !validate_vorbis_setup_packet(&st.pkt, n_ch, bs0_exp, bs1_exp) {
                                return None;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 3, n_ch, bs0_exp, bs1_exp };
                            any_valid_audio_hdr = true;
                        }
                        OggStreamKind::Vorbis { stage: 3, .. } => {
                            // Vorbis I §4.2 forbids header packets after the setup header; rejecting
                            // repeated \x05vorbis / \x03vorbis packets closes an O(N^2) CPU DoS in
                            // Symphonia's VorbisMapper::map_packet extra_data reallocation loop.
                            if !st.pkt.is_empty() {
                                return None;
                            }
                        }
                        OggStreamKind::Flac { expect_hdrs: true } => {
                            if st.pkt.len() < 4 {
                                return None;
                            }
                            let is_last = (st.pkt[0] & 0x80) != 0;
                            let btype = st.pkt[0] & 0x7F;
                            if btype == 127 {
                                return None;
                            }
                            let blen = ((st.pkt[1] as usize) << 16)
                                | ((st.pkt[2] as usize) << 8)
                                | (st.pkt[3] as usize);
                            if blen > st.pkt.len() - 4 {
                                return None;
                            }
                            let body = &st.pkt[4..4 + blen];
                            if btype == 4 && !validate_vorbis_comment_body(body) {
                                return None;
                            }
                            if btype == 6 && !validate_flac_picture_body(body) {
                                return None;
                            }
                            if is_last {
                                st.kind = OggStreamKind::Flac { expect_hdrs: false };
                                any_valid_audio_hdr = true;
                            }
                        }
                        OggStreamKind::Flac { expect_hdrs: false } => {
                            // Reject post-is_last non-audio metadata packets (unbounded MetadataRevision push)
                            if !st.pkt.is_empty() {
                                return None;
                            }
                        }
                        OggStreamKind::Opus { expect_tags: true } => {
                            if st.pkt.starts_with(b"OpusTags") {
                                if !validate_vorbis_comment_body(&st.pkt[8..]) {
                                    return None;
                                }
                                st.kind = OggStreamKind::Opus { expect_tags: false };
                            }
                        }
                        OggStreamKind::Other
                        | OggStreamKind::Vorbis { .. }
                        | OggStreamKind::Opus { expect_tags: false } => {}
                    }
                    st.pkt.clear();
                }
            }
        }

        pos = page_end;
    }

    for st in streams.values() {
        if matches!(
            st.kind,
            OggStreamKind::Vorbis { stage: 1 | 2, .. } | OggStreamKind::Flac { expect_hdrs: true }
        ) {
            return None;
        }
    }
    if any_valid_audio_hdr {
        Some(pos)
    } else {
        None
    }
}

fn try_decode_symphonia(raw: Cow<'_, [u8]>, filename: &str) -> Option<DecodedMono> {
    if raw.len() < 16 {
        return None;
    }
    let (sanitized, id3_skip, container) = sanitize_for_symphonia(raw)?;
    let sanitized_len = sanitized.len();
    // Account for optional trailing 128-byte ID3v1 tag in raw MPEG streams when estimating payload size
    let payload_bytes = if container == SymphContainer::Mpa
        && sanitized_len > 128
        && &sanitized[sanitized_len - 128..sanitized_len - 125] == b"TAG"
    {
        sanitized_len - 128
    } else {
        sanitized_len
    };
    let filename_owned = filename.to_string();

    // Defense-in-depth: guard against any internal `.unwrap()` panic in Symphonia 0.5.5 demuxers/codecs
    let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mss = MediaSourceStream::new(Box::new(Cursor::new(sanitized)), Default::default());
        let fmt_opts = FormatOptions {
            // Disable gapless for MPA to avoid Symphonia 0.5.5 u64 underflow on Xing/LAME headers
            // where num_frames * frame_dur < delay + padding (panics in debug, wraps to u64::MAX in release).
            enable_gapless: container != SymphContainer::Mpa,
            ..Default::default()
        };

        let mut format: Box<dyn FormatReader> = match container {
            SymphContainer::Flac => Box::new(FlacReader::try_new(mss, &fmt_opts).ok()?),
            #[cfg(feature = "full-codecs")]
            SymphContainer::Mp4 => Box::new(IsoMp4Reader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Ogg => Box::new(OggReader::try_new(mss, &fmt_opts).ok()?),
            #[cfg(feature = "full-codecs")]
            SymphContainer::Mkv => Box::new(MkvReader::try_new(mss, &fmt_opts).ok()?),
            #[cfg(feature = "full-codecs")]
            SymphContainer::Aiff => Box::new(AiffReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Mpa => Box::new(MpaReader::try_new(mss, &fmt_opts).ok()?),
            #[cfg(feature = "full-codecs")]
            SymphContainer::Adts => Box::new(AdtsReader::try_new(mss, &fmt_opts).ok()?),
            #[cfg(feature = "full-codecs")]
            SymphContainer::WavAdpcm => Box::new(WavReader::try_new(mss, &fmt_opts).ok()?),
        };

        let select_track = |tracks: &[symphonia::core::formats::Track]| {
            for t in tracks {
                if t.codec_params.codec == CODEC_TYPE_NULL {
                    continue;
                }
                let Some(sr) = t.codec_params.sample_rate else {
                    continue;
                };
                if !(4000..=384_000).contains(&sr) {
                    continue;
                }
                let ch_hint = t.codec_params.channels.map(|c| c.count()).unwrap_or(1);
                if ch_hint == 0 || ch_hint > 32 {
                    continue;
                }
                if t.codec_params.max_frames_per_packet.is_some_and(|m| {
                    m > 1_048_576 || m.saturating_mul(ch_hint as u64) > 4_194_304
                }) {
                    continue;
                }
                if let Ok(dec) = symphonia::default::get_codecs()
                    .make(&t.codec_params, &DecoderOptions::default())
                {
                    return Some((
                        t.id,
                        t.codec_params.codec,
                        sr,
                        ch_hint as u32,
                        t.codec_params.n_frames.unwrap_or(0),
                        t.codec_params.time_base,
                        dec,
                    ));
                }
            }
            None
        };

        let (
            mut track_id,
            mut track_codec,
            sr,
            ch_hint,
            mut total_frames_meta,
            mut time_base,
            mut decoder,
        ) = select_track(format.tracks())?;

        let mut max_frames = (VGA_MAX_ANALYSIS_SECONDS * (sr as f64)) as usize;
        let init_cap = total_frames_meta
            .min(max_frames as u64)
            .clamp(4096, 65536) as usize;
        let mut mono: Vec<f32> = Vec::with_capacity(init_cap);
        let mut actual_ch: u32 = ch_hint;
        let mut actual_sr: u32 = sr;
        let mut packets_ok: usize = 0;
        let mut packets_seen: usize = 0;
        let mut decode_errors: usize = 0;
        let mut resets: usize = 0;
        let mut decoded_pkt_bytes: u64 = 0;
        const MAX_PACKETS: usize = 200_000;
        const MAX_DECODE_ERRORS: usize = 1024;
        const MAX_RESETS: usize = 1;

        loop {
            if packets_seen >= MAX_PACKETS {
                break;
            }
            packets_seen += 1;

            let packet = match format.next_packet() {
                Ok(p) => p,
                Err(SymphError::IoError(_)) => break,
                Err(SymphError::ResetRequired) => {
                    if packets_ok > 0 || resets >= MAX_RESETS {
                        break;
                    }
                    resets += 1;
                    if let Some((nid, ncodec, nsr, nch, nframes, ntb, ndec)) =
                        select_track(format.tracks())
                    {
                        track_id = nid;
                        track_codec = ncodec;
                        actual_sr = nsr;
                        actual_ch = nch;
                        max_frames = (VGA_MAX_ANALYSIS_SECONDS * (nsr as f64)) as usize;
                        total_frames_meta = nframes;
                        time_base = ntb;
                        decoder = ndec;
                    } else {
                        break;
                    }
                    continue;
                }
                Err(_) => break,
            };
            if packet.track_id() != track_id {
                continue;
            }
            let pkt_len = packet.buf().len() as u64;
            let decoded = match decoder.decode(&packet) {
                Ok(d) => d,
                Err(SymphError::DecodeError(_)) => {
                    decode_errors += 1;
                    if decode_errors >= MAX_DECODE_ERRORS {
                        break;
                    }
                    continue;
                }
                Err(_) => break,
            };
            let spec = *decoded.spec();
            if spec.rate < 4000 || spec.rate > 384_000 {
                continue;
            }
            let n_ch = spec.channels.count();
            if n_ch == 0 || n_ch > 32 {
                continue;
            }
            if packets_ok == 0 {
                actual_sr = spec.rate;
                actual_ch = n_ch as u32;
                max_frames = (VGA_MAX_ANALYSIS_SECONDS * (actual_sr as f64)) as usize;
            } else if spec.rate != actual_sr || n_ch != actual_ch as usize {
                continue;
            }
            packets_ok += 1;

            let frames_left = max_frames.saturating_sub(mono.len());
            if frames_left == 0 {
                break;
            }
            let pkt_frames = decoded.frames();
            let take = pkt_frames.min(frames_left);
            if pkt_frames > 0 {
                decoded_pkt_bytes = decoded_pkt_bytes
                    .saturating_add((pkt_len.saturating_mul(take as u64)) / (pkt_frames as u64));
            }
            append_downmixed_mono(&decoded, frames_left, &mut mono);
            if mono.len() >= max_frames {
                break;
            }
        }

        let is_mp3_ext = eq_nocase_ext(&filename_owned, "mp3");
        let is_raw_frame_stream = {
            #[cfg(feature = "full-codecs")]
            {
                matches!(container, SymphContainer::Mpa | SymphContainer::Adts)
            }
            #[cfg(not(feature = "full-codecs"))]
            {
                matches!(container, SymphContainer::Mpa)
            }
        };
        let has_known_magic = !is_raw_frame_stream;
        if mono.is_empty() || (!is_mp3_ext && id3_skip == 0 && !has_known_magic && packets_ok < 2) {
            return None;
        }

        let decoded_dur = (mono.len() as f64) / (actual_sr as f64);
        let meta_dur = if total_frames_meta > 0 {
            let d = if let Some(tb) = time_base {
                if tb.denom > 0 && tb.numer > 0 {
                    (total_frames_meta as f64) * (tb.numer as f64) / (tb.denom as f64)
                } else {
                    0.0
                }
            } else {
                (total_frames_meta as f64) / (actual_sr as f64)
            };
            if d.is_finite() && d > 0.0 && d <= 86_400.0 * 365.0 { d } else { 0.0 }
        } else {
            0.0
        };

        // Fix >90s headerless MP3/ADTS duration & bitrate estimation using decoded packet byte rate
        // and stripped payload size (excluding ID3v2 cover-art and ID3v1 trailer).
        let (total_dur, bitrate) = if meta_dur > 0.0 {
            let td = meta_dur.max(decoded_dur);
            let br = if td > 0.1 {
                (((payload_bytes as f64) * 8.0 / td).min(2e9)) as u32
            } else {
                0
            };
            (td, br)
        } else if mono.len() >= max_frames && decoded_pkt_bytes > 0 && decoded_dur > 0.1 {
            let avg_bps = (decoded_pkt_bytes as f64) * 8.0 / decoded_dur;
            let est_dur = if avg_bps > 1000.0 {
                ((payload_bytes as f64) * 8.0 / avg_bps).max(decoded_dur)
            } else {
                decoded_dur
            };
            (est_dur, avg_bps.min(2e9) as u32)
        } else {
            let br = if decoded_dur > 0.1 {
                (((payload_bytes as f64) * 8.0 / decoded_dur).min(2e9)) as u32
            } else {
                0
            };
            (decoded_dur, br)
        };

        let (format_name, codec_name) =
            classify_format_codec(&filename_owned, container, track_codec);

        Some(DecodedMono {
            mono,
            sr: actual_sr,
            ch: actual_ch,
            bitrate,
            total_dur,
            format_name: format_name.to_string(),
            codec: codec_name.to_string(),
        })
    }));

    decoded.ok().flatten()
}

fn classify_format_codec(
    filename: &str,
    container: SymphContainer,
    codec: symphonia::core::codecs::CodecType,
) -> (&'static str, &'static str) {
    use symphonia::core::codecs::*;
    let fmt = match container {
        SymphContainer::Flac => "flac",
        SymphContainer::Ogg => "ogg",
        #[cfg(feature = "full-codecs")]
        SymphContainer::Mp4 => "m4a",
        #[cfg(feature = "full-codecs")]
        SymphContainer::Aiff => "aiff",
        #[cfg(feature = "full-codecs")]
        SymphContainer::Mkv => "mkv",
        #[cfg(feature = "full-codecs")]
        SymphContainer::Adts => "aac",
        #[cfg(feature = "full-codecs")]
        SymphContainer::WavAdpcm => "wav",
        SymphContainer::Mpa => {
            if eq_nocase_ext(filename, "aac") {
                "aac"
            } else {
                "mp3"
            }
        }
    };
    let cod = match codec {
        CODEC_TYPE_MP3 | CODEC_TYPE_MP2 | CODEC_TYPE_MP1 => "mp3",
        CODEC_TYPE_FLAC => "flac",
        CODEC_TYPE_VORBIS => "vorbis",
        CODEC_TYPE_AAC => "aac",
        CODEC_TYPE_ALAC => "alac",
        CODEC_TYPE_ADPCM_MS | CODEC_TYPE_ADPCM_IMA_WAV | CODEC_TYPE_ADPCM_G722
        | CODEC_TYPE_ADPCM_G726 | CODEC_TYPE_ADPCM_G726LE | CODEC_TYPE_ADPCM_IMA_QT => "adpcm",
        CODEC_TYPE_PCM_S32LE
        | CODEC_TYPE_PCM_S32LE_PLANAR
        | CODEC_TYPE_PCM_S32BE
        | CODEC_TYPE_PCM_S32BE_PLANAR
        | CODEC_TYPE_PCM_S24LE
        | CODEC_TYPE_PCM_S24LE_PLANAR
        | CODEC_TYPE_PCM_S24BE
        | CODEC_TYPE_PCM_S24BE_PLANAR
        | CODEC_TYPE_PCM_S16LE
        | CODEC_TYPE_PCM_S16LE_PLANAR
        | CODEC_TYPE_PCM_S16BE
        | CODEC_TYPE_PCM_S16BE_PLANAR
        | CODEC_TYPE_PCM_S8
        | CODEC_TYPE_PCM_S8_PLANAR
        | CODEC_TYPE_PCM_U32LE
        | CODEC_TYPE_PCM_U32LE_PLANAR
        | CODEC_TYPE_PCM_U32BE
        | CODEC_TYPE_PCM_U32BE_PLANAR
        | CODEC_TYPE_PCM_U24LE
        | CODEC_TYPE_PCM_U24LE_PLANAR
        | CODEC_TYPE_PCM_U24BE
        | CODEC_TYPE_PCM_U24BE_PLANAR
        | CODEC_TYPE_PCM_U16LE
        | CODEC_TYPE_PCM_U16LE_PLANAR
        | CODEC_TYPE_PCM_U16BE
        | CODEC_TYPE_PCM_U16BE_PLANAR
        | CODEC_TYPE_PCM_U8
        | CODEC_TYPE_PCM_U8_PLANAR
        | CODEC_TYPE_PCM_F32LE
        | CODEC_TYPE_PCM_F32LE_PLANAR
        | CODEC_TYPE_PCM_F32BE
        | CODEC_TYPE_PCM_F32BE_PLANAR
        | CODEC_TYPE_PCM_F64LE
        | CODEC_TYPE_PCM_F64LE_PLANAR
        | CODEC_TYPE_PCM_F64BE
        | CODEC_TYPE_PCM_F64BE_PLANAR
        | CODEC_TYPE_PCM_ALAW
        | CODEC_TYPE_PCM_MULAW => "pcm",
        _ => fmt,
    };
    (fmt, cod)
}

fn append_downmixed_mono(buf: &AudioBufferRef<'_>, max_take: usize, out: &mut Vec<f32>) {
    macro_rules! downmix {
        ($b:expr, $conv:expr) => {{
            let ch = $b.spec().channels.count();
            let frames = $b.frames().min(max_take);
            let inv_ch = 1.0f64 / (ch as f64);
            for f in 0..frames {
                let mut acc = 0.0f64;
                for c in 0..ch {
                    let s: f64 = $conv($b.chan(c)[f]);
                    if s.is_finite() {
                        acc += s;
                    }
                }
                let mut v = acc * inv_ch;
                if !v.is_finite() || v.abs() < 1e-30 {
                    v = 0.0;
                }
                out.push(v.clamp(-1.0, 1.0) as f32);
            }
        }};
    }
    match buf {
        AudioBufferRef::F32(b) => downmix!(b, |x: f32| x as f64),
        AudioBufferRef::F64(b) => downmix!(b, |x: f64| x),
        AudioBufferRef::S32(b) => downmix!(b, |x: i32| (x as f64) / 2_147_483_648.0),
        AudioBufferRef::S24(b) => downmix!(b, |x: symphonia::core::sample::i24| (x.inner() as f64) / 8_388_608.0),
        AudioBufferRef::S16(b) => downmix!(b, |x: i16| (x as f64) / 32768.0),
        AudioBufferRef::S8(b) => downmix!(b, |x: i8| (x as f64) / 128.0),
        AudioBufferRef::U32(b) => downmix!(b, |x: u32| ((x as f64) - 2_147_483_648.0) / 2_147_483_648.0),
        AudioBufferRef::U24(b) => downmix!(b, |x: symphonia::core::sample::u24| ((x.inner() as f64) - 8_388_608.0) / 8_388_608.0),
        AudioBufferRef::U16(b) => downmix!(b, |x: u16| ((x as f64) - 32768.0) / 32768.0),
        AudioBufferRef::U8(b) => downmix!(b, |x: u8| ((x as f64) - 128.0) / 128.0),
    }
}

/// Condition mono f32 PCM into multi-rate normalized `AudioData` (44.1 / 16 / 12 / 10 kHz).
#[allow(clippy::too_many_arguments)]
pub fn prepare_audio_from_pcm(
    mono: &[f32],
    orig_sr: u32,
    orig_ch: u32,
    bit_rate: u32,
    total_dur: f64,
    fmt_name: &str,
    codec_name: &str,
) -> Result<AudioData, VgaError> {
    let already_dn = codec_name == "pcm_live_dn";
    let eff_codec = if already_dn { "pcm_s16" } else { codec_name };
    if mono.is_empty() || !(4000..=384_000).contains(&orig_sr) {
        return Err(VgaError::UnsupportedSampleRate);
    }

    let max_n = (VGA_MAX_ANALYSIS_SECONDS * (orig_sr as f64)) as usize;
    let use_n = mono.len().min(max_n);
    let analyzed_dur = (use_n as f64) / (orig_sr as f64);
    if analyzed_dur < 0.25 {
        return Err(VgaError::TooShort {
            duration_s: analyzed_dur,
        });
    }

    let mut clean_mono = Vec::with_capacity(use_n);
    let mut clipped_cnt: usize = 0;
    let mut dc_sum = 0.0f64;
    let clip_thr = 32755.0f64 / 32768.0;
    for &raw in &mono[..use_n] {
        let v = if raw.is_finite() { raw as f64 } else { 0.0 };
        if v.abs() >= clip_thr {
            clipped_cnt += 1;
        }
        dc_sum += v;
        clean_mono.push(v as f32);
    }
    let dc_mean = dc_sum / (use_n as f64);

    let mut orig_max_abs = 0.0f64;
    let mut orig_sum_sq = 0.0f64;
    for s in clean_mono.iter_mut() {
        let v = ((*s as f64) - dc_mean).clamp(-1e12, 1e12);
        let av = v.abs();
        if av > orig_max_abs {
            orig_max_abs = av;
        }
        orig_sum_sq += v * v;
        *s = if v.is_finite() && (v as f32).is_finite() {
            v as f32
        } else {
            0.0
        };
    }

    if !already_dn {
        butterworth_hp70_f32(&mut clean_mono, orig_sr);
    }

    let mut max_abs = 0.0f64;
    for &s in &clean_mono {
        let av = (s as f64).abs();
        if av.is_finite() && av > max_abs {
            max_abs = av;
        }
    }
    if max_abs < 0.0005 {
        return Err(VgaError::SilentAudio);
    }

    let mut x44 = resample_sinc_f32(&clean_mono, orig_sr, 44100).ok_or(VgaError::ResampleFailed)?;
    let (mut x16, mut x12, mut x10) = if orig_sr > 48_000 {
        let a = resample_sinc_f64(&x44, 44100, 16000);
        let b = resample_sinc_f64(&x44, 44100, 12000);
        let c = resample_sinc_f64(&x44, 44100, 10000);
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => return Err(VgaError::ResampleFailed),
        }
    } else {
        let a = resample_sinc_f32(&clean_mono, orig_sr, 16000);
        let b = resample_sinc_f32(&clean_mono, orig_sr, 12000);
        let c = resample_sinc_f32(&clean_mono, orig_sr, 10000);
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => return Err(VgaError::ResampleFailed),
        }
    };

    if x16.len() < 4000 {
        return Err(VgaError::TooShort {
            duration_s: (x16.len() as f64) / 16000.0,
        });
    }

    let orig_peak_dbfs = (20.0 * orig_max_abs.max(1e-9).log10() * 10.0).round() / 10.0;
    let orig_rms = (orig_sum_sq / (use_n as f64)).sqrt();
    let orig_rms_dbfs = (20.0 * orig_rms.max(1e-9).log10() * 10.0).round() / 10.0;
    let clipped_pct = ((100.0 * (clipped_cnt as f64) / (use_n as f64)) * 1000.0).round() / 1000.0;

    // SNR estimate on 20 ms non-overlapping frames of x16
    let step = 320usize;
    let n_frm = x16.len().saturating_sub(step) / step;
    let snr_db = if n_frm >= 10 {
        let mut frm = Vec::with_capacity(n_frm);
        for f in 0..n_frm {
            let st = f * step;
            let mut ss = 0.0f64;
            for &v in &x16[st..st + step] {
                ss += v * v;
            }
            frm.push((ss / (step as f64)).sqrt());
        }
        frm.sort_by(|a, b| a.total_cmp(b));
        let p90 = frm[(0.90 * ((n_frm - 1) as f64)) as usize].max(1e-6);
        let p05 = frm[(0.05 * ((n_frm - 1) as f64)) as usize].max(1e-6);
        ((20.0 * (p90 / p05).log10()).clamp(0.0, 60.0) * 10.0).round() / 10.0
    } else {
        20.0
    };

    // Impulse-resilient P99.5 normalization + soft limiter at 0.95
    let mut peak_scale_ref = max_abs;
    for &v in &x44 {
        let av = v.abs();
        if av.is_finite() && av > peak_scale_ref {
            peak_scale_ref = av;
        }
    }
    for &v in &x16 {
        let av = v.abs();
        if av.is_finite() && av > peak_scale_ref {
            peak_scale_ref = av;
        }
    }
    let mut hist = [0usize; 256];
    let inv_pk = if peak_scale_ref > 1e-12 {
        255.0 / peak_scale_ref
    } else {
        0.0
    };
    for &v in &x16 {
        let b = ((v.abs() * inv_pk) as isize).clamp(0, 255) as usize;
        hist[b] += 1;
    }
    let target_cnt = (0.995 * (x16.len() as f64)) as usize;
    let mut cum = 0usize;
    let mut p_bin = 255usize;
    for (b, &cnt) in hist.iter().enumerate() {
        cum += cnt;
        if cum >= target_cnt {
            p_bin = b;
            break;
        }
    }
    let p995_abs = peak_scale_ref * (((p_bin + 1) as f64) / 256.0);
    let norm_ref = p995_abs.max(0.30 * peak_scale_ref);
    let scale = (0.85 / norm_ref).min(50.0);
    let gain_applied_db = (20.0 * scale.log10() * 10.0).round() / 10.0;

    for v in x44.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x16.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x12.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }
    for v in x10.iter_mut() {
        *v = soft_limit_095(*v * scale);
    }

    let tot_d = if total_dur > 0.0 && total_dur.is_finite() {
        total_dur.clamp(analyzed_dur, 86_400.0 * 365.0)
    } else {
        analyzed_dur
    };

    Ok(AudioData {
        x44,
        x16,
        x12,
        x10,
        total_duration_s: (tot_d * 100.0).round() / 100.0,
        analyzed_duration_s: (analyzed_dur * 100.0).round() / 100.0,
        orig_sr,
        orig_ch: orig_ch.max(1),
        bit_rate,
        orig_peak_dbfs,
        orig_rms_dbfs,
        clipped_pct,
        snr_db,
        gain_applied_db,
        pre_denoised: already_dn,
        format_name: if fmt_name.is_empty() {
            "audio".to_string()
        } else {
            fmt_name.to_string()
        },
        codec: if eff_codec.is_empty() {
            "pcm".to_string()
        } else {
            eff_codec.to_string()
        },
    })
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
    if let Some(dec) = try_decode_symphonia(Cow::Borrowed(buf), filename) {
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
    if let Some(dec) = try_decode_symphonia(Cow::Owned(buf), filename) {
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
