//! Direct Symphonia 0.5.5 FormatReader dispatch, catch_unwind guard, and mono downmixer.

use std::borrow::Cow;
use std::io::Cursor;

use symphonia::core::audio::{AudioBufferRef, Signal};
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphError;
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
#[cfg(feature = "full-codecs")]
use symphonia::default::formats::{AdtsReader, AiffReader, IsoMp4Reader, MkvReader, WavReader};
use symphonia::default::formats::{FlacReader, MpaReader, OggReader};

use crate::conditioning::VGA_MAX_ANALYSIS_SECONDS;
use crate::error::VgaError;
use super::sanitize::{sanitize_for_symphonia, SanitizeDecision, SymphContainer};
use super::{is_polarity_inverted_stereo, DecodedMono};

fn eq_nocase_ext(path: &str, ext: &str) -> bool {
    match path.rsplit('.').next() {
        Some(e) if path.contains('.') => e.eq_ignore_ascii_case(ext),
        _ => false,
    }
}

pub(crate) fn try_decode_symphonia(
    raw: Cow<'_, [u8]>,
    filename: &str,
) -> Result<Option<DecodedMono>, VgaError> {
    if raw.len() < 16 {
        return Ok(None);
    }
    let (sanitized, id3_skip, container) = match sanitize_for_symphonia(raw) {
        SanitizeDecision::Accepted(s, skip, c) => (s, skip, c),
        SanitizeDecision::Unsupported => return Ok(None),
        SanitizeDecision::Malformed => return Err(VgaError::MalformedContainer),
    };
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
        let mut stereo_probe = StereoDownmixProbe::default();
        let mut actual_ch: u32 = ch_hint;
        let mut actual_sr: u32 = sr;
        let mut packets_ok: usize = 0;
        let mut packets_seen: usize = 0;
        let mut skipped_packets: usize = 0;
        let mut decode_errors: usize = 0;
        let mut resets: usize = 0;
        let mut decoded_pkt_bytes: u64 = 0;
        const MAX_PACKETS: usize = 200_000;
        const MAX_SKIPPED_PACKETS: usize = 16_384;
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
                skipped_packets += 1;
                if skipped_packets >= MAX_SKIPPED_PACKETS {
                    break;
                }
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
                stereo_probe.reset(actual_ch, (actual_sr as usize).saturating_mul(2));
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
            append_downmixed_mono(&decoded, frames_left, &mut mono, &mut stereo_probe);
            if mono.len() >= max_frames {
                break;
            }
        }
        stereo_probe.finalize(&mut mono);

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

    // Distinguish panics (malformed crash payload — hard reject so native fallback decoders
    // never see it) from clean `Ok(None)` (legitimate unsupported codec like Opus-in-MKV).
    match decoded {
        Ok(maybe_dec) => Ok(maybe_dec),
        Err(_) => Err(VgaError::MalformedContainer),
    }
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

#[derive(Default)]
struct StereoDownmixProbe {
    active: bool,
    decided: bool,
    flip_right: bool,
    probe_limit: usize,
    sum_l2: f64,
    sum_r2: f64,
    sum_lr: f64,
    sum_sum2: f64,
    probe_started: bool,
    probe_start_idx: usize,
    diff_buf: Vec<f32>,
}

impl StereoDownmixProbe {
    fn reset(&mut self, ch: u32, probe_limit: usize) {
        self.active = ch == 2;
        self.decided = ch != 2;
        self.flip_right = false;
        self.probe_limit = probe_limit;
        self.sum_l2 = 0.0;
        self.sum_r2 = 0.0;
        self.sum_lr = 0.0;
        self.sum_sum2 = 0.0;
        self.probe_started = false;
        self.probe_start_idx = 0;
        self.diff_buf.clear();
        if self.active {
            self.diff_buf.reserve(probe_limit.min(96_000));
        }
    }

    fn maybe_decide(&mut self, mono: &mut [f32]) {
        if self.active && !self.decided && self.probe_started && self.diff_buf.len() >= self.probe_limit {
            self.finalize(mono);
        }
    }

    fn finalize(&mut self, mono: &mut [f32]) {
        if !self.active || self.decided {
            return;
        }
        self.decided = true;
        if self.probe_started
            && is_polarity_inverted_stereo(self.sum_l2, self.sum_r2, self.sum_lr, self.sum_sum2)
        {
            self.flip_right = true;
            let start = self.probe_start_idx.min(mono.len());
            let n = self.diff_buf.len().min(mono.len().saturating_sub(start));
            mono[start..start + n].copy_from_slice(&self.diff_buf[..n]);
        }
        self.diff_buf = Vec::new();
    }
}

fn append_downmixed_mono(
    buf: &AudioBufferRef<'_>,
    max_take: usize,
    out: &mut Vec<f32>,
    probe: &mut StereoDownmixProbe,
) {
    macro_rules! downmix {
        ($b:expr, $conv:expr) => {{
            let ch = $b.spec().channels.count();
            let frames = $b.frames().min(max_take);
            if ch == 2 {
                let c0 = $b.chan(0);
                let c1 = $b.chan(1);
                for f in 0..frames {
                    let s0: f64 = $conv(c0[f]);
                    let s1: f64 = $conv(c1[f]);
                    let l = if s0.is_finite() { s0.clamp(-1.0, 1.0) } else { 0.0 };
                    let r = if s1.is_finite() { s1.clamp(-1.0, 1.0) } else { 0.0 };
                    if !probe.decided {
                        if !probe.probe_started && (l * l + r * r) > 1e-6 {
                            probe.probe_started = true;
                            probe.probe_start_idx = out.len();
                        }
                        if probe.probe_started {
                            probe.sum_l2 += l * l;
                            probe.sum_r2 += r * r;
                            probe.sum_lr += l * r;
                            let s = l + r;
                            probe.sum_sum2 += s * s;
                            let mut d = 0.5 * (l - r);
                            if !d.is_finite() || d.abs() < 1e-30 {
                                d = 0.0;
                            }
                            probe.diff_buf.push(d.clamp(-1.0, 1.0) as f32);
                        }
                    }
                    let mut v = if probe.flip_right {
                        0.5 * (l - r)
                    } else {
                        0.5 * (l + r)
                    };
                    if !v.is_finite() || v.abs() < 1e-30 {
                        v = 0.0;
                    }
                    out.push(v.clamp(-1.0, 1.0) as f32);
                }
                probe.maybe_decide(out);
            } else {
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
