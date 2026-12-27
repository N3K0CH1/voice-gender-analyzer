//! Pure-Rust RIFF/WAVE decoder (PCM 8/16/24/32, IEEE float 32/64, G.711 A-law/u-law, EXTENSIBLE).

use crate::conditioning::VGA_MAX_ANALYSIS_SECONDS;
use super::is_polarity_inverted_stereo;


#[inline]
pub(crate) fn rd_u16le(p: &[u8]) -> u16 {
    u16::from_le_bytes([p[0], p[1]])
}

#[inline]
pub(crate) fn rd_u32le(p: &[u8]) -> u32 {
    u32::from_le_bytes([p[0], p[1], p[2], p[3]])
}

#[inline]
pub(crate) fn rd_u64le(p: &[u8]) -> u64 {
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

    let decode_sample = |sp: &[u8]| -> f64 {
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
        v.clamp(-1.0, 1.0)
    };

    // Detect polarity-inverted stereo (R ≈ -L) over the first ~2 s of active signal (skipping
    // leading silence/room-tone) so mono downmixing preserves speech even after >= 2 s silent intros.
    let flip_right = if ch == 2 {
        let probe_lim = n_frames.min((sr as usize).saturating_mul(2));
        let (mut scanned, mut seen, mut sum_l2, mut sum_r2, mut sum_lr, mut sum_sum2) =
            (0usize, 0usize, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        'probe: for span in &data_spans {
            let span_frames = span.len() / frame_bytes;
            for sf in 0..span_frames {
                if seen >= probe_lim || scanned >= n_frames {
                    break 'probe;
                }
                scanned += 1;
                let fp = &span[sf * frame_bytes..sf * frame_bytes + frame_bytes];
                let l = decode_sample(&fp[0..bps]);
                let r = decode_sample(&fp[bps..2 * bps]);
                let e = l * l + r * r;
                if seen == 0 && e <= 1e-6 {
                    continue;
                }
                sum_l2 += l * l;
                sum_r2 += r * r;
                sum_lr += l * r;
                let s = l + r;
                sum_sum2 += s * s;
                seen += 1;
            }
        }
        is_polarity_inverted_stereo(sum_l2, sum_r2, sum_lr, sum_sum2)
    } else {
        false
    };

    let mut mono = Vec::with_capacity(n_frames);
    'outer: for span in &data_spans {
        let span_frames = span.len() / frame_bytes;
        for sf in 0..span_frames {
            if mono.len() >= n_frames {
                break 'outer;
            }
            let fp = &span[sf * frame_bytes..sf * frame_bytes + frame_bytes];
            if ch == 2 {
                let l = decode_sample(&fp[0..bps]);
                let r = decode_sample(&fp[bps..2 * bps]);
                let mixed = if flip_right { 0.5 * (l - r) } else { 0.5 * (l + r) };
                mono.push(mixed as f32);
            } else {
                let mut acc = 0.0f64;
                for c in 0..(ch as usize) {
                    acc += decode_sample(&fp[c * bps..c * bps + bps]);
                }
                mono.push((acc / (ch as f64)) as f32);
            }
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
