//! Defensive RIFF/ADPCM WAV and AIFF/AIFC container pre-validators for Symphonia 0.5.5.

use crate::decoders::wav::{rd_u16le, rd_u32le, KS_GUID_TAIL};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AdpcmWavCheck {
    Valid(usize),
    UnsupportedCodec,
    Malformed,
}

pub(super) fn validate_adpcm_wav(buf: &[u8]) -> AdpcmWavCheck {
    if buf.len() < 44 || &buf[0..4] != b"RIFF" || &buf[8..12] != b"WAVE" {
        return AdpcmWavCheck::Malformed;
    }
    let riff_len = rd_u32le(&buf[4..8]) as usize;
    let Some(end) = 8usize.checked_add(riff_len) else {
        return AdpcmWavCheck::Malformed;
    };
    if riff_len < 4 || end > buf.len() {
        return AdpcmWavCheck::Malformed;
    }
    let mut pos = 12usize;
    let mut saw_adpcm_fmt = false;
    let mut saw_other_fmt = false;
    let mut saw_data = false;
    let mut chunks = 0usize;
    while pos + 8 <= end {
        chunks += 1;
        if chunks > 256 {
            return AdpcmWavCheck::Malformed;
        }
        let cid = &buf[pos..pos + 4];
        let csz = rd_u32le(&buf[pos + 4..pos + 8]) as usize;
        pos += 8;
        if csz > end.saturating_sub(pos) {
            return AdpcmWavCheck::Malformed;
        }
        if cid == b"LIST" {
            // Validate RIFF LIST framing strictly (including ffmpeg's LIST/INFO/ISFT tags) while
            // blocking Symphonia 0.5.5 InfoChunk's unbounded `vec![0u8; len as usize]` OOM vector.
            // Reject odd-length LIST chunks because Symphonia's ChunksReader::finish() + outer
            // riff_chunks.next() double-pad odd LIST chunks and desync subsequent chunks.
            if (csz & 1) != 0 || !(4..=1024 * 1024).contains(&csz) {
                return AdpcmWavCheck::Malformed;
            }
            let list_end = pos + csz;
            let is_info = &buf[pos..pos + 4] == b"INFO";
            let mut lp = pos + 4;
            let mut sub_chunks = 0usize;
            let mut info_bytes = 0usize;
            while lp + 8 <= list_end {
                sub_chunks += 1;
                if sub_chunks > 64 {
                    return AdpcmWavCheck::Malformed;
                }
                let sub_len = rd_u32le(&buf[lp + 4..lp + 8]) as usize;
                lp += 8;
                if sub_len > list_end.saturating_sub(lp) {
                    return AdpcmWavCheck::Malformed;
                }
                if is_info {
                    if sub_len > 64 * 1024 {
                        return AdpcmWavCheck::Malformed;
                    }
                    info_bytes = info_bytes.saturating_add(sub_len);
                    if info_bytes > 256 * 1024 {
                        return AdpcmWavCheck::Malformed;
                    }
                }
                let sub_adv = sub_len.saturating_add(sub_len & 1);
                if sub_adv > list_end.saturating_sub(lp) {
                    return AdpcmWavCheck::Malformed;
                }
                lp += sub_adv;
            }
            // Require exact end-of-LIST alignment (no trailing partial header or stray pad byte)
            if lp != list_end {
                return AdpcmWavCheck::Malformed;
            }
        } else if cid == b"fmt " {
            if saw_adpcm_fmt || saw_other_fmt || csz < 16 {
                return AdpcmWavCheck::Malformed;
            }
            let fmt_tag = rd_u16le(&buf[pos..pos + 2]);
            if !matches!(fmt_tag, 0x0002 | 0x0011) {
                let ch = rd_u16le(&buf[pos + 2..pos + 4]);
                let sr = rd_u32le(&buf[pos + 4..pos + 8]);
                if fmt_tag == 0 || ch == 0 || ch > 32 || !(4000..=384_000).contains(&sr) {
                    return AdpcmWavCheck::Malformed;
                }
                // Standard PCM/Float/A-law/u-law tags are natively decoded by `try_decode_wav`;
                // if we reached here, the PCM/IEEE/G.711 header or payload was malformed!
                let is_native_tag = matches!(fmt_tag, 1 | 3 | 6 | 7)
                    || (fmt_tag == 0xFFFE
                        && csz >= 40
                        && buf[pos + 26..pos + 40] == KS_GUID_TAIL
                        && matches!(rd_u16le(&buf[pos + 24..pos + 26]), 1 | 3 | 6 | 7));
                if is_native_tag {
                    return AdpcmWavCheck::Malformed;
                }
                // Structurally valid non-PCM/non-ADPCM WAV codec (e.g. MP3/GSM/Opus-in-WAV)
                saw_other_fmt = true;
            } else {
                if csz < 20 {
                    return AdpcmWavCheck::Malformed;
                }
                let ch = rd_u16le(&buf[pos + 2..pos + 4]);
                let sr = rd_u32le(&buf[pos + 4..pos + 8]);
                let block_align = rd_u16le(&buf[pos + 12..pos + 14]);
                let bits = rd_u16le(&buf[pos + 14..pos + 16]);
                let extra_size = rd_u16le(&buf[pos + 16..pos + 18]) as usize;
                // Require exact fmt chunk size match so Symphonia ChunksReader cannot desync
                if 18usize.saturating_add(extra_size) != csz {
                    return AdpcmWavCheck::Malformed;
                }
                if ch == 0 || ch > 2 || !(4000..=384_000).contains(&sr) || bits != 4 {
                    return AdpcmWavCheck::Malformed;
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
                    return AdpcmWavCheck::Malformed;
                }
                saw_adpcm_fmt = true;
            }
        } else if cid == b"data" {
            // Symphonia WavReader::try_new stops scanning headers upon hitting `data`;
            // a `data` chunk preceding `fmt ` yields CODEC_TYPE_NULL and must be rejected as malformed.
            if !saw_adpcm_fmt && !saw_other_fmt {
                return AdpcmWavCheck::Malformed;
            }
            if csz > 0 {
                saw_data = true;
            }
        }
        let adv = csz.saturating_add(csz & 1);
        if adv > end.saturating_sub(pos) {
            break;
        }
        pos += adv;
    }
    if saw_adpcm_fmt && saw_data {
        AdpcmWavCheck::Valid(end)
    } else if saw_other_fmt && !saw_adpcm_fmt && saw_data {
        AdpcmWavCheck::UnsupportedCodec
    } else {
        AdpcmWavCheck::Malformed
    }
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
pub(super) fn validate_aiff_chunks(buf: &[u8]) -> Option<usize> {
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
    let mut saw_ssnd = false;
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
            if saw_comm {
                return None;
            }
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
        } else if cid == b"SSND" {
            // Symphonia AiffReader::try_new returns on SSND; reject SSND before COMM or truncated SSND
            if !saw_comm || csz < 8 {
                return None;
            }
            saw_ssnd = true;
        }
        pos += csz;
        if (csz & 1) != 0 && pos < end {
            pos += 1;
        }
    }
    if saw_comm && saw_ssnd {
        Some(end)
    } else {
        None
    }
}
