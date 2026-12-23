//! Multi-format audio decoding (WAV + Symphonia MP3/FLAC/OGG/AAC/M4A/ALAC/AIFF),
//! Blackman-sinc LUT resampler, 70 Hz Butterworth HPF, silence/hum guard, and P99.5 soft-limiter.

use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::io::Cursor;

use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::checksum::Crc32;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphError;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::{MediaSourceStream, Monitor};
use symphonia::default::formats::{
    AdtsReader, AiffReader, FlacReader, IsoMp4Reader, MkvReader, MpaReader, OggReader,
};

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

/// Blackman-windowed sinc anti-aliased resampler using precomputed 2048-subdivision LUT.
pub fn resample_sinc_f64(in_f64: &[f64], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_impl(Some(in_f64), None, sr_in, sr_out)
}

/// Blackman-windowed sinc resampler from f32 input to f64 output.
pub fn resample_sinc_f32(in_f32: &[f32], sr_in: u32, sr_out: u32) -> Option<Vec<f64>> {
    resample_sinc_impl(None, Some(in_f32), sr_in, sr_out)
}

fn resample_sinc_impl(
    in_f64: Option<&[f64]>,
    in_f32: Option<&[f32]>,
    sr_in: u32,
    sr_out: u32,
) -> Option<Vec<f64>> {
    let n_in = in_f64.map(|s| s.len()).or_else(|| in_f32.map(|s| s.len()))?;
    if n_in == 0 || n_in > 40_000_000 || sr_in == 0 || sr_out == 0 {
        return None;
    }
    if sr_in == sr_out {
        let mut out = Vec::with_capacity(n_in);
        if let Some(s) = in_f64 {
            for &v in s {
                out.push(if v.is_finite() && v.abs() >= 1e-30 { v } else { 0.0 });
            }
        } else if let Some(s) = in_f32 {
            for &vf in s {
                let v = vf as f64;
                out.push(if v.is_finite() && v.abs() >= 1e-30 { v } else { 0.0 });
            }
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
        if let Some(s) = in_f64 {
            for (j, &sv) in s.iter().enumerate().take(j_end + 1).skip(j_start) {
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
        } else if let Some(s) = in_f32 {
            for (j, &sv) in s.iter().enumerate().take(j_end + 1).skip(j_start) {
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
                acc += (sv as f64) * w;
                wsum += w;
            }
        }
        let fb_idx = c_idx.min(n_in - 1);
        let fb = match (in_f64, in_f32) {
            (Some(s), _) => s[fb_idx],
            (None, Some(s)) => s[fb_idx] as f64,
            _ => 0.0,
        };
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
    Mp4,
    Ogg,
    Mkv,
    Aiff,
    Mpa,
    Adts,
}

/// Pre-validate, classify, and sanitize untrusted container headers at offset 0 before instantiating
/// the exact Symphonia 0.5.5 `FormatReader` directly (bypassing Symphonia's 1 MiB `Probe` scanner
/// and `Id3v2Reader` completely).
fn sanitize_for_symphonia(raw: &[u8]) -> Option<(Vec<u8>, usize, SymphContainer)> {
    // 1. Strip all valid leading ID3v2 tags unconditionally; reject truncated/malformed ID3 headers
    let id3_skip = skip_id3v2_all(raw);
    let slice = &raw[id3_skip..];
    if slice.len() < 16 {
        return None;
    }
    if slice.starts_with(b"ID3") {
        // Malformed or oversized ID3v2 header that skip_id3v2_all refused to advance past
        return None;
    }
    // Reject RIFF/WAVE here (already handled by our dedicated WAV decoder)
    if slice.starts_with(b"RIFF") {
        return None;
    }

    // 2. FLAC (`fLaC`): require StreamInfo + is_last within 256 blocks, rewrite VorbisComment(4)/Picture(6) -> Padding(1)
    if slice.starts_with(b"fLaC") {
        let mut out = slice.to_vec();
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

    // 3. MP4 / M4A (`ftyp`): deep box-tree, sample-size, esds, hdlr, meta/ilst, trun, mdhd, v0/v1/v2 AudioSampleEntry & ALAC validation
    if slice.len() >= 12 && &slice[4..8] == b"ftyp" {
        let mut budget = 16_384usize;
        if !validate_mp4_boxes(slice, 0, slice.len(), 0, Mp4Parent::Root, &mut budget) {
            return None;
        }
        return Some((slice.to_vec(), id3_skip, SymphContainer::Mp4));
    }

    // 4. MKV / WebM EBML (`\x1A\x45\xDF\xA3`): iterative structure, TimestampScale, lacing & CodecPrivate validation
    if slice.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        if !validate_ebml_stream(slice) {
            return None;
        }
        return Some((slice.to_vec(), id3_skip, SymphContainer::Mkv));
    }

    // 5. OGG (`OggS`): per-serial-number BOS/Vorbis/FLAC header & codebook validation (never inspects Vorbis audio packets)
    if slice.starts_with(b"OggS") {
        if !validate_ogg_stream(slice) {
            return None;
        }
        return Some((slice.to_vec(), id3_skip, SymphContainer::Ogg));
    }

    // 6. AIFF / AIFC (`FORM....AIFF` / `FORM....AIFC`): chunk length bounds check
    if slice.len() >= 12
        && &slice[0..4] == b"FORM"
        && (&slice[8..12] == b"AIFF" || &slice[8..12] == b"AIFC")
    {
        if !validate_aiff_chunks(slice) {
            return None;
        }
        return Some((slice.to_vec(), id3_skip, SymphContainer::Aiff));
    }

    // 7. Raw MPEG Audio (MP3/MP2/MP1) or raw ADTS AAC: find frame sync within first 4096 bytes
    //    and slice directly at the sync point (never allowing Symphonia Probe to scan into embedded containers).
    let scan_lim = slice.len().saturating_sub(4).min(4096);
    for off in 0..=scan_lim {
        let b0 = slice[off];
        let b1 = slice[off + 1];
        if b0 == 0xFF && (b1 & 0xE0) == 0xE0 {
            // Check exact ADTS sync matching Symphonia adts.rs:68 (0xFFF1 only) so AdtsReader syncs at offset 0
            if b1 == 0xF1 && off + 7 <= slice.len() {
                let sr_idx = (slice[off + 2] >> 2) & 0x0F;
                let num_aac_frames = slice[off + 6] & 0x03;
                let frame_len = (((slice[off + 3] & 0x03) as usize) << 11)
                    | ((slice[off + 4] as usize) << 3)
                    | (((slice[off + 5] & 0xE0) as usize) >> 5);
                if sr_idx < 13 && num_aac_frames == 0 && frame_len >= 7 && off + frame_len <= slice.len() {
                    return Some((slice[off..].to_vec(), id3_skip + off, SymphContainer::Adts));
                }
            }
            // Check MPEG Audio sync: version != 01, layer != 00, bitrate_idx != 0xF, sr_idx != 3
            let ver = (b1 >> 3) & 0x03;
            let layer = (b1 >> 1) & 0x03;
            let b2 = slice[off + 2];
            let br_idx = (b2 >> 4) & 0x0F;
            let sr_idx = (b2 >> 2) & 0x03;
            if ver != 1 && layer != 0 && br_idx != 0x0F && sr_idx != 3 {
                return Some((slice[off..].to_vec(), id3_skip + off, SymphContainer::Mpa));
            }
        }
    }

    None
}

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

fn validate_aiff_chunks(buf: &[u8]) -> bool {
    if buf.len() < 12 {
        return false;
    }
    let is_aifc = &buf[8..12] == b"AIFC";
    let form_sz = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
    if form_sz < 4 {
        return false;
    }
    let end = (8usize.saturating_add(form_sz)).min(buf.len());
    let mut pos = 12usize;
    let mut saw_comm = false;
    let mut chunks = 0usize;
    while pos + 8 <= end {
        chunks += 1;
        if chunks > 2048 {
            return false;
        }
        let cid = &buf[pos..pos + 4];
        let csz = u32::from_be_bytes([buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]]) as usize;
        pos += 8;
        if csz > end.saturating_sub(pos) {
            return false;
        }
        if cid == b"COMM" {
            if csz < 18 {
                return false;
            }
            let ch = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
            if ch == 0 || ch > 32 {
                return false;
            }
            if decode_ieee80_be_sr(&buf[pos + 8..pos + 18]).is_none() {
                return false;
            }
            if is_aifc && (csz < 23 || buf[pos + 22] == 255) {
                return false;
            }
            saw_comm = true;
        }
        pos += csz;
        if (csz & 1) != 0 && pos < end {
            pos += 1;
        }
    }
    saw_comm
}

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

#[cfg(test)]
pub(crate) fn test_validate_mp4_boxes(buf: &[u8]) -> bool {
    let mut budget = 65_536usize;
    validate_mp4_boxes(buf, 0, buf.len(), 0, Mp4Parent::Root, &mut budget)
}

#[cfg(test)]
pub(crate) fn test_validate_ebml_stream(buf: &[u8]) -> bool {
    validate_ebml_stream(buf)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mp4Parent {
    Root,
    Moov,
    Udta,
    Stsd,
    Other,
}

fn validate_mp4_boxes(
    buf: &[u8],
    start: usize,
    end: usize,
    depth: usize,
    parent: Mp4Parent,
    budget: &mut usize,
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
    // Reject 1..=7 trailing bytes inside container boxes (Symphonia AtomIterator overreads sibling atoms)
    pos == end
}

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
        // Vorbis I Spec §4.2.2 & Symphonia mkv/demuxer.rs:106: ident header must be EXACTLY 30 bytes
        // so extra trailing bytes in pkt0 cannot smuggle an unvalidated setup packet into VorbisDecoder::try_new
        if pkt0.len() != 30 || !pkt0.starts_with(b"\x01vorbis") {
            return false;
        }
        if !validate_vorbis_comment_packet(pkt1) || !validate_vorbis_setup_packet(pkt2) {
            return false;
        }
    }
    true
}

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
        while stack.len() > 1 && pos >= stack.last().unwrap().0 {
            let (_, closed_eid) = stack.pop().unwrap();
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
        let cur_end = stack.last().unwrap().0;
        let parent_eid = stack.last().unwrap().1;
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

fn validate_vorbis_setup_packet(pkt: &[u8]) -> bool {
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
        // Cap per-codebook & cumulative allocation to prevent Symphonia codebook.rs OOM amplification
        total_entries = total_entries.saturating_add(entries as u64);
        if entries > 65_536
            || total_entries > 131_072
            || (entries as u64).saturating_mul(dims as u64) > 262_144
        {
            return false;
        }
        let Some(ordered) = br.read_bits(1) else {
            return false;
        };
        if ordered == 0 {
            let Some(sparse) = br.read_bits(1) else {
                return false;
            };
            if sparse != 0 {
                for _ in 0..entries {
                    let Some(used) = br.read_bits(1) else {
                        return false;
                    };
                    if used != 0 && !br.skip_bits(5) {
                        return false;
                    }
                }
            } else if !br.skip_bits((entries as u64) * 5) {
                return false;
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
                cur_entry = cur_entry.saturating_add(num);
                if cur_entry > entries {
                    return false;
                }
                cur_len += 1;
            }
        }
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
                for _ in 0..=nb_m1 {
                    let Some(bk) = br.read_bits(8) else {
                        return false;
                    };
                    if bk >= cb_count {
                        return false;
                    }
                }
            }
            1 => {
                let Some(parts) = br.read_bits(5) else {
                    return false;
                };
                let parts = parts as usize;
                let mut part_cls = [0u8; 32];
                let mut cls_dims = [0u8; 16];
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
                            if mb >= cb_count {
                                return false;
                            }
                        }
                        let n_sub = 1usize << sub_bits;
                        for _ in 0..n_sub {
                            let Some(sb) = br.read_bits(8) else {
                                return false;
                            };
                            if sb > 0 && (sb - 1) >= cb_count {
                                return false;
                            }
                        }
                    }
                }
                if !br.skip_bits(2) {
                    return false;
                }
                let Some(rangebits) = br.read_bits(4) else {
                    return false;
                };
                let mut x_len = 2usize;
                for &c_idx in part_cls.iter().take(parts) {
                    let d = cls_dims[c_idx as usize] as usize;
                    x_len += d;
                    if x_len > 65 || !br.skip_bits((d as u64) * (rangebits as u64)) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
    }

    // Residues (types 0..=2): verify residue_classbook < cb_count and dims > 0 (guards residue.rs:230,267)
    let Some(res_cnt_m1) = br.read_bits(6) else {
        return false;
    };
    for _ in 0..=res_cnt_m1 {
        let Some(rt) = br.read_bits(16) else {
            return false;
        };
        if rt > 2 {
            return false;
        }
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
        if classbook >= cb_count || cb_dims[classbook as usize] == 0 {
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
                    if bk == 0 || bk >= cb_count {
                        return false;
                    }
                }
            }
        }
    }

    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OggStreamKind {
    Vorbis { stage: u8 }, // 1=expect comment, 2=expect setup, 3=audio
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

fn validate_ogg_stream(buf: &[u8]) -> bool {
    let mut pos = 0usize;
    let mut streams: HashMap<u32, OggStreamState> = HashMap::new();
    let mut pages = 0usize;
    let mut any_valid_audio_hdr = false;

    while pos < buf.len() {
        if pos + 27 > buf.len() || &buf[pos..pos + 4] != b"OggS" {
            // Reject trailing corruption/smuggled OggS resync pages
            return false;
        }
        pages += 1;
        if pages > 200_000 {
            return false;
        }
        let version = buf[pos + 4];
        let hdr_type = buf[pos + 5];
        if version != 0 || (hdr_type & 0xF8) != 0 {
            return false;
        }
        let is_cont = (hdr_type & 0x01) != 0;
        let is_bos = (hdr_type & 0x02) != 0;
        let serial = u32::from_le_bytes([buf[pos + 14], buf[pos + 15], buf[pos + 16], buf[pos + 17]]);
        let seq = u32::from_le_bytes([buf[pos + 18], buf[pos + 19], buf[pos + 20], buf[pos + 21]]);
        let n_seg = buf[pos + 26] as usize;
        let seg_tbl_end = pos + 27 + n_seg;
        if seg_tbl_end > buf.len() {
            return false;
        }
        let body_len: usize = buf[pos + 27..seg_tbl_end].iter().map(|&b| b as usize).sum();
        let page_end = seg_tbl_end + body_len;
        if page_end > buf.len() {
            return false;
        }
        if !verify_ogg_page_crc(&buf[pos..page_end]) {
            return false;
        }

        if is_bos {
            // BOS page must not be a continuation, and must hold exactly one complete identification packet
            if is_cont || n_seg == 0 {
                return false;
            }
            let segs = &buf[pos + 27..seg_tbl_end];
            if segs[..n_seg - 1].iter().any(|&s| s != 255) || segs[n_seg - 1] == 255 {
                return false;
            }
            if let Some(prev) = streams.get(&serial) {
                if matches!(
                    prev.kind,
                    OggStreamKind::Vorbis { stage: 1 | 2 } | OggStreamKind::Flac { expect_hdrs: true }
                ) {
                    return false;
                }
            }
            if !streams.contains_key(&serial) && streams.len() >= 16 {
                return false;
            }
            let bos_pkt = &buf[seg_tbl_end..page_end];
            let kind = if bos_pkt.starts_with(b"\x01vorbis") {
                if bos_pkt.len() < 30 {
                    return false;
                }
                OggStreamKind::Vorbis { stage: 1 }
            } else if bos_pkt.starts_with(b"\x7FFLAC") {
                if bos_pkt.len() < 51 || &bos_pkt[9..13] != b"fLaC" {
                    return false;
                }
                let b0 = bos_pkt[13];
                let b0_len = ((bos_pkt[14] as usize) << 16)
                    | ((bos_pkt[15] as usize) << 8)
                    | (bos_pkt[16] as usize);
                if (b0 & 0x7F) != 0 || b0_len != 34 {
                    return false;
                }
                let is_last = (b0 & 0x80) != 0;
                if is_last {
                    any_valid_audio_hdr = true;
                }
                OggStreamKind::Flac { expect_hdrs: !is_last }
            } else if bos_pkt.starts_with(b"OpusHead") {
                // Symphonia OggReader unconditionally parses OpusTags via read_comment_no_framing even without Opus decoder
                OggStreamKind::Opus { expect_tags: true }
            } else {
                OggStreamKind::Other
            };
            // Leave prev_seq = None on BOS to match Symphonia LogicalStream::prev_page_info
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

        if let Some(st) = streams.get_mut(&serial) {
            // Reject duplicate page sequence numbers (Symphonia does not reset part_buf when seq == prev_seq!)
            if st.prev_seq.is_some_and(|p| seq == p) {
                return false;
            }
            // Mirror Symphonia LogicalStream::read_page exact sequence/continuation reset condition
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

                // Fast-path skip post-header audio packets without allocating, while still inspecting
                // any post-header metadata/setup packets that Symphonia's mappers still parse!
                if st.pkt.is_empty() && !st.skip_audio_pkt && !seg.is_empty() {
                    let first = seg[0];
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 3 } if (first & 1) == 0 => {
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
                    }
                    continue;
                }

                if st.pkt.len() + l > 512 * 1024 {
                    return false;
                }
                st.pkt.extend_from_slice(seg);

                if sl < 255 {
                    match st.kind {
                        OggStreamKind::Vorbis { stage: 1 } => {
                            if !validate_vorbis_comment_packet(&st.pkt) {
                                return false;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 2 };
                        }
                        OggStreamKind::Vorbis { stage: 2 } => {
                            if !validate_vorbis_setup_packet(&st.pkt) {
                                return false;
                            }
                            st.kind = OggStreamKind::Vorbis { stage: 3 };
                            any_valid_audio_hdr = true;
                        }
                        OggStreamKind::Vorbis { stage: 3 } => {
                            // Post-header odd-type Vorbis packet: validate Comment/Setup if present
                            if st.pkt.starts_with(b"\x03vorbis") && !validate_vorbis_comment_packet(&st.pkt) {
                                return false;
                            }
                            if st.pkt.starts_with(b"\x05vorbis") && !validate_vorbis_setup_packet(&st.pkt) {
                                return false;
                            }
                        }
                        OggStreamKind::Flac { expect_hdrs } => {
                            if st.pkt.len() < 4 {
                                return false;
                            }
                            let is_last = (st.pkt[0] & 0x80) != 0;
                            let btype = st.pkt[0] & 0x7F;
                            let blen = ((st.pkt[1] as usize) << 16)
                                | ((st.pkt[2] as usize) << 8)
                                | (st.pkt[3] as usize);
                            if blen > st.pkt.len() - 4 {
                                return false;
                            }
                            let body = &st.pkt[4..4 + blen];
                            if btype == 4 && !validate_vorbis_comment_body(body) {
                                return false;
                            }
                            if btype == 6 && !validate_flac_picture_body(body) {
                                return false;
                            }
                            if expect_hdrs && is_last {
                                st.kind = OggStreamKind::Flac { expect_hdrs: false };
                                any_valid_audio_hdr = true;
                            }
                        }
                        OggStreamKind::Opus { expect_tags: true } => {
                            if st.pkt.starts_with(b"OpusTags") {
                                if !validate_vorbis_comment_body(&st.pkt[8..]) {
                                    return false;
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

    // Reject streams with incomplete/hanging headers
    for st in streams.values() {
        if matches!(
            st.kind,
            OggStreamKind::Vorbis { stage: 1 | 2 } | OggStreamKind::Flac { expect_hdrs: true }
        ) {
            return false;
        }
    }
    any_valid_audio_hdr
}

fn try_decode_symphonia(buf: &[u8], filename: &str) -> Option<DecodedMono> {
    if buf.len() < 16 {
        return None;
    }
    let (sanitized, id3_skip, container) = sanitize_for_symphonia(buf)?;

    // Defense-in-depth: guard against any internal `.unwrap()` panic in Symphonia 0.5.5 demuxers/codecs
    let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mss = MediaSourceStream::new(Box::new(Cursor::new(sanitized)), Default::default());
        let fmt_opts = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };

        let mut format: Box<dyn FormatReader> = match container {
            SymphContainer::Flac => Box::new(FlacReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Mp4 => Box::new(IsoMp4Reader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Ogg => Box::new(OggReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Mkv => Box::new(MkvReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Aiff => Box::new(AiffReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Mpa => Box::new(MpaReader::try_new(mss, &fmt_opts).ok()?),
            SymphContainer::Adts => Box::new(AdtsReader::try_new(mss, &fmt_opts).ok()?),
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
                // Defense-in-depth against unbounded PcmDecoder / AudioBuffer::new allocations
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
            append_downmixed_mono(&decoded, frames_left, &mut mono);
            if mono.len() >= max_frames {
                break;
            }
        }

        let is_mp3_ext = eq_nocase_ext(filename, "mp3");
        let has_known_magic = !matches!(container, SymphContainer::Mpa | SymphContainer::Adts);
        if mono.is_empty() || (!is_mp3_ext && id3_skip == 0 && !has_known_magic && packets_ok < 2) {
            return None;
        }

        let decoded_dur = (mono.len() as f64) / (actual_sr as f64);
        let total_dur = if total_frames_meta > 0 {
            let meta_dur = if let Some(tb) = time_base {
                if tb.denom > 0 && tb.numer > 0 {
                    (total_frames_meta as f64) * (tb.numer as f64) / (tb.denom as f64)
                } else {
                    0.0
                }
            } else {
                (total_frames_meta as f64) / (actual_sr as f64)
            };
            if meta_dur.is_finite() && meta_dur > 0.0 {
                meta_dur.max(decoded_dur)
            } else {
                decoded_dur
            }
        } else {
            decoded_dur
        };
        let bitrate = if total_dur > 0.1 {
            (((buf.len() as f64) * 8.0 / total_dur).min(2e9)) as u32
        } else {
            0
        };

        let payload_slice = buf.get(id3_skip..).unwrap_or(buf);
        let (format_name, codec_name) =
            classify_format_codec(payload_slice, filename, container, track_codec);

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
    buf: &[u8],
    filename: &str,
    container: SymphContainer,
    codec: symphonia::core::codecs::CodecType,
) -> (&'static str, &'static str) {
    use symphonia::core::codecs::*;
    let fmt = match container {
        SymphContainer::Flac => "flac",
        SymphContainer::Ogg => "ogg",
        SymphContainer::Mp4 => "m4a",
        SymphContainer::Aiff => "aiff",
        SymphContainer::Mkv => "mkv",
        SymphContainer::Adts => "aac",
        SymphContainer::Mpa => {
            if eq_nocase_ext(filename, "aac") {
                "aac"
            } else if buf.starts_with(b"fLaC") {
                "flac"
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
) -> Result<AudioData, String> {
    let already_dn = codec_name == "pcm_live_dn";
    let eff_codec = if already_dn { "pcm_s16" } else { codec_name };
    if mono.is_empty() || !(4000..=384_000).contains(&orig_sr) {
        return Err("Audio decode failed or unsupported sample rate.".to_string());
    }

    let max_n = (VGA_MAX_ANALYSIS_SECONDS * (orig_sr as f64)) as usize;
    let use_n = mono.len().min(max_n);
    let analyzed_dur = (use_n as f64) / (orig_sr as f64);
    if analyzed_dur < 0.25 {
        return Err("Recording is too short (< 0.25s). Please speak for at least 1–2 seconds.".to_string());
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
        return Err("Audio signal is silent or too quiet (< -66 dBFS). Check microphone level.".to_string());
    }

    let mut x44 = resample_sinc_f32(&clean_mono, orig_sr, 44100)
        .ok_or_else(|| "Out of memory during audio resampling.".to_string())?;
    let (mut x16, mut x12, mut x10) = if orig_sr > 48_000 {
        let a = resample_sinc_f64(&x44, 44100, 16000);
        let b = resample_sinc_f64(&x44, 44100, 12000);
        let c = resample_sinc_f64(&x44, 44100, 10000);
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => return Err("Out of memory during audio resampling.".to_string()),
        }
    } else {
        let a = resample_sinc_f32(&clean_mono, orig_sr, 16000);
        let b = resample_sinc_f32(&clean_mono, orig_sr, 12000);
        let c = resample_sinc_f32(&clean_mono, orig_sr, 10000);
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => (a, b, c),
            _ => return Err("Out of memory during audio resampling.".to_string()),
        }
    };

    if x16.len() < 4000 {
        return Err("Audio clip is too short for vocal analysis.".to_string());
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

/// Decode an encoded audio file from memory (WAV, FLAC, OGG, MP3, M4A/AAC, ALAC, AIFF, MKV)
/// and prepare normalized multi-rate buffers ready for `analyze_audio`.
pub fn decode_memory_file(buf: &[u8], filename: &str) -> Result<AudioData, String> {
    if buf.is_empty() {
        return Err("Empty audio file.".to_string());
    }
    if let Some((mono, sr, ch, br, tot_dur, codec)) = try_decode_wav(buf) {
        return prepare_audio_from_pcm(&mono, sr, ch, br, tot_dur, "wav", &codec);
    }
    if let Some(dec) = try_decode_symphonia(buf, filename) {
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
    Err("Unsupported audio format (use WAV, MP3, FLAC, OGG, M4A/AAC, or AIFF).".to_string())
}
