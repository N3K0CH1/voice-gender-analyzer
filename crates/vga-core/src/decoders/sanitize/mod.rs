//! Untrusted container pre-validation and Symphonia 0.5.5 OOM/panic/smuggling defenses.

#[cfg(feature = "full-codecs")]
mod mkv;
#[cfg(feature = "full-codecs")]
mod mp4;
mod ogg_vorbis;
mod riff_aiff;

use std::borrow::Cow;

#[cfg(feature = "full-codecs")]
use mkv::validate_ebml_stream;
#[cfg(feature = "full-codecs")]
use mp4::{validate_mp4_boxes_ex, Mp4Limits, Mp4Parent};
use ogg_vorbis::{validate_ogg_stream, OggStreamCheck};
#[cfg(feature = "full-codecs")]
use riff_aiff::validate_aiff_chunks;
use riff_aiff::{validate_adpcm_wav, AdpcmWavCheck};

#[cfg(all(test, feature = "full-codecs"))]
pub(crate) use mkv::test_validate_ebml_stream;
#[cfg(all(test, feature = "full-codecs"))]
pub(crate) use mp4::test_validate_mp4_boxes;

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
pub(crate) enum SymphContainer {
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

#[derive(Debug)]
pub(crate) enum SanitizeDecision {
    Accepted(Vec<u8>, usize, SymphContainer),
    /// Legitimate container/codec outside the compiled pure-Rust decoder set (safe to hand off to
    /// offline FFmpeg or Android MediaCodec).
    Unsupported,
    /// Recognized container or non-audio payload that failed structural/security validation
    /// (must NEVER be handed off to external decoders).
    Malformed,
}

/// Pre-validate, classify, and sanitize untrusted container headers at offset 0 before instantiating
/// the exact Symphonia 0.5.5 `FormatReader` directly (bypassing Symphonia's 1 MiB `Probe` scanner
/// and `Id3v2Reader` completely). Reuses owned `Vec<u8>` in place whenever possible (zero extra copy!).
pub(crate) fn sanitize_for_symphonia(raw: Cow<'_, [u8]>) -> SanitizeDecision {
    let id3_skip = skip_id3v2_all(&raw);
    let slice_len = raw.len().saturating_sub(id3_skip);
    if slice_len < 16 {
        return SanitizeDecision::Unsupported;
    }
    if raw[id3_skip..].starts_with(b"ID3") {
        // Leftover ID3 header after skipping up to 8 valid tags means corrupt/oversized ID3v2 header.
        return SanitizeDecision::Malformed;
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
        let is_wave = slice_len >= 12 && &raw[id3_skip + 8..id3_skip + 12] == b"WAVE";
        if !is_wave {
            // Non-WAVE RIFF (e.g. AVI): safe to fall back to external decoders
            return SanitizeDecision::Unsupported;
        }
        if id3_skip != 0 {
            return SanitizeDecision::Malformed;
        }
        return match validate_adpcm_wav(&raw) {
            #[cfg(feature = "full-codecs")]
            AdpcmWavCheck::Valid(valid_end) => SanitizeDecision::Accepted(
                take_subslice(raw, 0, valid_end),
                0,
                SymphContainer::WavAdpcm,
            ),
            #[cfg(not(feature = "full-codecs"))]
            AdpcmWavCheck::Valid(_) => SanitizeDecision::Unsupported,
            AdpcmWavCheck::UnsupportedCodec => SanitizeDecision::Unsupported,
            AdpcmWavCheck::Malformed => SanitizeDecision::Malformed,
        };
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
                return SanitizeDecision::Malformed;
            }
            if blocks == 0 {
                if btype != 0 || blen != 34 {
                    return SanitizeDecision::Malformed;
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
            return SanitizeDecision::Malformed;
        }
        return SanitizeDecision::Accepted(out, id3_skip, SymphContainer::Flac);
    }

    // 3. MP4 / M4A (`ftyp`): deep box-tree validation (allows 1..=7 trailing zero-padding bytes at root only).
    // Always consume known MP4 signatures even when `full-codecs` is disabled so embedded MP3 tracks
    // cannot smuggle into raw MPEG sync scanning instead of triggering platform fallback.
    if slice_len >= 12 && &raw[id3_skip + 4..id3_skip + 8] == b"ftyp" {
        #[cfg(feature = "full-codecs")]
        {
            let mut limits = Mp4Limits::new(16_384);
            let mut valid_end = slice_len;
            if validate_mp4_boxes_ex(
                &raw[id3_skip..],
                0,
                slice_len,
                0,
                Mp4Parent::Root,
                &mut limits,
                Some(&mut valid_end),
            ) {
                return SanitizeDecision::Accepted(
                    take_subslice(raw, id3_skip, id3_skip + valid_end),
                    id3_skip,
                    SymphContainer::Mp4,
                );
            }
            return SanitizeDecision::Malformed;
        }
        #[cfg(not(feature = "full-codecs"))]
        return SanitizeDecision::Unsupported;
    }

    // 4. MKV / WebM EBML (`\x1A\x45\xDF\xA3`): iterative structure, TimestampScale, lacing & CodecPrivate validation
    if raw[id3_skip..].starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        #[cfg(feature = "full-codecs")]
        {
            if validate_ebml_stream(&raw[id3_skip..]) {
                let end = raw.len();
                return SanitizeDecision::Accepted(
                    take_subslice(raw, id3_skip, end),
                    id3_skip,
                    SymphContainer::Mkv,
                );
            }
            return SanitizeDecision::Malformed;
        }
        #[cfg(not(feature = "full-codecs"))]
        return SanitizeDecision::Unsupported;
    }

    // 5. OGG (`OggS`): per-serial-number BOS/Vorbis/FLAC header & codebook validation; safely strips benign trailing padding/ID3v1
    if raw[id3_skip..].starts_with(b"OggS") {
        return match validate_ogg_stream(&raw[id3_skip..]) {
            OggStreamCheck::Valid(valid_end) => SanitizeDecision::Accepted(
                take_subslice(raw, id3_skip, id3_skip + valid_end),
                id3_skip,
                SymphContainer::Ogg,
            ),
            OggStreamCheck::UnsupportedCodec => SanitizeDecision::Unsupported,
            OggStreamCheck::Malformed => SanitizeDecision::Malformed,
        };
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
                return SanitizeDecision::Accepted(
                    take_subslice(raw, id3_skip, id3_skip + valid_end),
                    id3_skip,
                    SymphContainer::Aiff,
                );
            }
            return SanitizeDecision::Malformed;
        }
        #[cfg(not(feature = "full-codecs"))]
        return SanitizeDecision::Unsupported;
    }

    // 6b. Explicitly handle known non-MPEG audio containers (allow external decoder fallback)
    //     vs non-audio file formats (hard-reject without spawning external decoders).
    let slice = &raw[id3_skip..];
    if slice.starts_with(b"RF64")
        || slice.starts_with(b"caff")
        || slice.starts_with(b"#!AMR")
        || slice.starts_with(&[0x72, 0x69, 0x66, 0x66, 0x2E, 0x91, 0xCF, 0x11]) // Sony Wave64 GUID
        || slice.starts_with(&[0x30, 0x26, 0xB2, 0x75, 0x8E, 0x66, 0xCF, 0x11]) // ASF/WMA GUID
        || (slice.len() >= 8
            && matches!(
                &slice[4..8],
                b"moov" | b"mdat" | b"wide" | b"free" | b"skip"
            ))
    {
        return SanitizeDecision::Unsupported;
    }
    if slice.starts_with(b"\x89PNG\r\n\x1a\n")
        || slice.starts_with(&[0xFF, 0xD8, 0xFF]) // JPEG
        || slice.starts_with(b"%PDF-")
        || slice.starts_with(b"PK\x03\x04")
        || slice.starts_with(b"GIF8")
    {
        return SanitizeDecision::Malformed;
    }

    // 7. Raw MPEG Audio (MP3/MP2/MP1) or raw ADTS AAC: find frame sync within first 4096 bytes
    //    and require a consecutive valid frame header at the exact computed MPEG frame stride
    //    (never allowing incidental 3-byte sync matches or container smuggling into MpaReader).
    let scan_lim = slice.len().saturating_sub(4).min(4096);
    for off in 0..=scan_lim {
        let b0 = slice[off];
        let b1 = slice[off + 1];
        if b0 == 0xFF && (b1 & 0xE0) == 0xE0 {
            // ADTS sync (`layer == 0`, i.e. `(b1 & 0xF6) == 0xF0`): never let unsupported ADTS
            // fall through to MPEG sync scanning inside AAC payloads. At `off > 0`, require a
            // consecutive valid ADTS sync (or exact EOF) so incidental bytes before a mid-frame
            // MP3 sync do not prematurely abort MPEG scanning.
            if (b1 & 0xF6) == 0xF0 && off + 7 <= slice.len() {
                let sr_idx = (slice[off + 2] >> 2) & 0x0F;
                let num_aac_frames = slice[off + 6] & 0x03;
                let frame_len = (((slice[off + 3] & 0x03) as usize) << 11)
                    | ((slice[off + 4] as usize) << 3)
                    | (((slice[off + 5] & 0xE0) as usize) >> 5);
                if sr_idx < 13 && frame_len >= 7 && off + frame_len <= slice.len() {
                    let next = off + frame_len;
                    let adts_confirmed = off == 0
                        || next == slice.len()
                        || (next + 2 <= slice.len()
                            && slice[next] == 0xFF
                            && (slice[next + 1] & 0xF6) == (b1 & 0xF6));
                    if adts_confirmed {
                        #[cfg(feature = "full-codecs")]
                        if b1 == 0xF1 && num_aac_frames == 0 {
                            let end = raw.len();
                            return SanitizeDecision::Accepted(
                                take_subslice(raw, id3_skip + off, end),
                                id3_skip + off,
                                SymphContainer::Adts,
                            );
                        }
                        let _ = num_aac_frames;
                        return SanitizeDecision::Unsupported;
                    }
                } else if off == 0 {
                    return SanitizeDecision::Malformed;
                }
            }
            // Check MPEG Audio sync + verify consecutive frame header at exact frame stride
            if let Some(frame_len) = mpeg_audio_frame_len(&slice[off..]) {
                let next = off + frame_len;
                let has_valid_follow = if next + 4 <= slice.len() {
                    let nb0 = slice[next];
                    let nb1 = slice[next + 1];
                    let nb2 = slice[next + 2];
                    nb0 == 0xFF
                        && (nb1 & 0xFE) == (b1 & 0xFE) // same sync, MPEG version, and layer
                        && ((nb2 >> 4) & 0x0F) != 0x0F
                        && ((nb2 >> 2) & 0x03) != 3
                } else {
                    next == slice.len()
                        || (next + 128 == slice.len() && &slice[next..next + 3] == b"TAG")
                };
                if has_valid_follow {
                    let end = raw.len();
                    return SanitizeDecision::Accepted(
                        take_subslice(raw, id3_skip + off, end),
                        id3_skip + off,
                        SymphContainer::Mpa,
                    );
                }
            }
        }
    }

    SanitizeDecision::Unsupported
}

/// Compute ISO 11172-3 / 13818-3 / MPEG-2.5 audio frame byte length from a 4-byte header,
/// returning `None` for invalid headers or free-format (`bitrate_idx == 0`) frames.
fn mpeg_audio_frame_len(hdr: &[u8]) -> Option<usize> {
    if hdr.len() < 4 || hdr[0] != 0xFF || (hdr[1] & 0xE0) != 0xE0 {
        return None;
    }
    let ver = (hdr[1] >> 3) & 0x03;
    let layer = (hdr[1] >> 1) & 0x03;
    let br_idx = ((hdr[2] >> 4) & 0x0F) as usize;
    let sr_idx = ((hdr[2] >> 2) & 0x03) as usize;
    let pad = ((hdr[2] >> 1) & 0x01) as usize;
    if ver == 1 || layer == 0 || br_idx == 0 || br_idx == 0x0F || sr_idx == 3 {
        return None;
    }
    let sr: usize = match ver {
        3 => [44_100, 48_000, 32_000][sr_idx],
        2 => [22_050, 24_000, 16_000][sr_idx],
        0 => [11_025, 12_000, 8_000][sr_idx],
        _ => return None,
    };
    let kbps: usize = match (ver == 3, layer) {
        (true, 3) => [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448][br_idx],
        (true, 2) => [0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384][br_idx],
        (true, 1) => [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320][br_idx],
        (false, 3) => [0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256][br_idx],
        (false, 1 | 2) => [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160][br_idx],
        _ => return None,
    };
    let br = kbps * 1000;
    let flen = match (ver == 3, layer) {
        (_, 3) => ((12 * br) / sr + pad) * 4,
        (true, 1 | 2) | (false, 2) => (144 * br) / sr + pad,
        (false, 1) => (72 * br) / sr + pad,
        _ => return None,
    };
    if flen >= 4 { Some(flen) } else { None }
}
