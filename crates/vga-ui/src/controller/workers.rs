//! Background DSP analysis workers (file path, raw bytes, detached Unix FD, decoded PCM,
//! live recording, and lossless gate re-analysis) plus worker completion polling.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::Instant;

use slint::ComponentHandle;
use vga_app::prefs::capture_local_datetime;
use vga_app::session::{can_reanalyze_with_gate, SessionTake};
use vga_app::LIVE_SR;
#[cfg(unix)]
use vga_core::X_AND_UNREADABLE_URI_ERROR;
use vga_core::{
    analyze_audio, build_playable_pcm16_pair, decode_owned_bytes, denoise_live_pcm_f32, ext_str,
    lang_idx, prepare_audio_from_pcm_with_options, ui_str, AudioData, ConditionOptions,
    U_SHORT_REC, U_TOAST_EXPORT_CANCELLED, U_TOAST_REANALYZING, X_WORKER_CRASH_ERR,
};

use super::{DirtyFlags, StudioController, StudioMode};
use crate::host::{AnalysisOk, AnalysisOutcome, PlatformHost};
use crate::{AppWindow, ModalState};

/// 3-way outcome of the 64-byte magic probe for Android's detached-FD fast path:
/// - `Supported`: natively decoded by `vga-core` (RIFF/WAVE, FLAC, Ogg/Vorbis, Ogg/FLAC, ID3v2, raw MP3)
/// - `FallbackMediaCodec`: unsupported audio/video container (MP4/M4A, MKV/WebM, RF64, AIFF, Opus, ADTS, AMR, etc.)
/// - `RejectMalformed`: unmistakable non-audio file (PNG, JPEG, PDF, ZIP, GIF, WebP) — fail-fast without 128 MB slurp or MediaCodec!
#[cfg(any(unix, test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeHeaderProbe {
    Supported,
    FallbackMediaCodec,
    RejectMalformed,
}

#[cfg(any(unix, test))]
pub(crate) fn probe_native_header(hdr: &[u8]) -> NativeHeaderProbe {
    if hdr.len() < 4 {
        return NativeHeaderProbe::FallbackMediaCodec;
    }
    // Fail-fast on unmistakable non-audio files (images, documents, archives) before scanning for MPEG sync
    if hdr.starts_with(b"\x89PNG\r\n\x1a\n")
        || hdr.starts_with(&[0xFF, 0xD8, 0xFF])
        || hdr.starts_with(b"%PDF-")
        || hdr.starts_with(b"PK\x03\x04")
        || hdr.starts_with(b"PK\x05\x06")
        || hdr.starts_with(b"GIF87a")
        || hdr.starts_with(b"GIF89a")
        || (hdr.len() >= 12 && &hdr[0..4] == b"RIFF" && &hdr[8..12] == b"WEBP")
    {
        return NativeHeaderProbe::RejectMalformed;
    }
    // Standard RIFF/WAVE (`RIFF....WAVE`); RF64 falls through to Android MediaCodec
    if hdr.len() >= 12 && &hdr[0..4] == b"RIFF" && &hdr[8..12] == b"WAVE" {
        return NativeHeaderProbe::Supported;
    }
    // FLAC (`fLaC`)
    if hdr.starts_with(b"fLaC") {
        return NativeHeaderProbe::Supported;
    }
    // OGG (`OggS`): accept only Vorbis or OGG-FLAC BOS headers so Android Ogg/Opus voice notes
    // fast-fallback to MediaCodec in 64 bytes instead of slurping up to 128 MB into RAM.
    if hdr.starts_with(b"OggS") && hdr.len() >= 33 {
        let nseg = hdr[26] as usize;
        let pay_off = 27usize.saturating_add(nseg);
        if let Some(pay) = hdr.get(pay_off..) {
            if pay.starts_with(b"\x01vorbis") || pay.starts_with(b"\x7fFLAC") {
                return NativeHeaderProbe::Supported;
            }
        }
        return NativeHeaderProbe::FallbackMediaCodec;
    }
    // ID3v2-tagged stream (MP3/FLAC with valid syncsafe tag size)
    if hdr.len() >= 10
        && &hdr[0..3] == b"ID3"
        && (hdr[6] & 0x80) == 0
        && (hdr[7] & 0x80) == 0
        && (hdr[8] & 0x80) == 0
        && (hdr[9] & 0x80) == 0
    {
        return NativeHeaderProbe::Supported;
    }
    // Explicitly route known unsupported audio/video containers to MediaCodec BEFORE scanning for
    // raw MPEG sync so embedded bytes inside MP4/MKV/AIFF/ADTS headers never trigger a 128 MB slurp.
    if (hdr.len() >= 12 && &hdr[4..8] == b"ftyp")
        || hdr.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
        || (hdr.len() >= 12
            && &hdr[0..4] == b"FORM"
            && (&hdr[8..12] == b"AIFF" || &hdr[8..12] == b"AIFC"))
        || hdr.starts_with(b"RIFF")
        || hdr.starts_with(b"RF64")
        || hdr.starts_with(b"#!AMR")
        || hdr.starts_with(b"caff")
    {
        return NativeHeaderProbe::FallbackMediaCodec;
    }
    // Raw MPEG Audio frame sync (MP3/MP2/MP1) within the probed header; reject ADTS (`layer == 0`)
    // and free-format (`br_idx == 0`) or invalid (`br_idx == 0x0F`, `sr_idx == 3`) headers.
    for w in hdr.windows(3) {
        let (b0, b1, b2) = (w[0], w[1], w[2]);
        if b0 == 0xFF && (b1 & 0xE0) == 0xE0 {
            if (b1 & 0xF6) == 0xF0 {
                return NativeHeaderProbe::FallbackMediaCodec; // ADTS AAC sync
            }
            let ver = (b1 >> 3) & 0x03;
            let layer = (b1 >> 1) & 0x03;
            let br_idx = (b2 >> 4) & 0x0F;
            let sr_idx = (b2 >> 2) & 0x03;
            if ver != 1 && layer != 0 && br_idx != 0 && br_idx != 0x0F && sr_idx != 3 {
                return NativeHeaderProbe::Supported;
            }
        }
    }
    NativeHeaderProbe::FallbackMediaCodec
}

#[cfg(test)]
pub(crate) fn is_supported_native_header(hdr: &[u8]) -> bool {
    probe_native_header(hdr) == NativeHeaderProbe::Supported
}

impl<H: PlatformHost> StudioController<H> {
    /// Transitions controller state into an active background analysis.
    ///
    /// `allow_pending_uri` is `true` for Android's two-phase URI pipeline (`StartUriLoad` sets
    /// `analyzing = true` + `pending_uri = Some(uri)` while Java opens the FD or decodes via
    /// `MediaCodec`, then hands off to `spawn_analyze_fd`/`spawn_analyze_bytes`/`spawn_analyze_pcm`).
    pub(super) fn prepare_for_new_analysis(
        &mut self,
        ui: &AppWindow,
        allow_pending_uri: bool,
    ) -> bool {
        if self.worker_rx.is_some() {
            return false;
        }
        if self.analyzing && !(allow_pending_uri && self.pending_uri.is_some()) {
            return false;
        }
        self.reanalyze_pending = false;
        if self.export_rx.take().is_some() {
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_TOAST_EXPORT_CANCELLED), false, 3000);
            self.dirty.insert(DirtyFlags::PREFS);
        }
        self.stop_playback_now();
        if self.is_capturing_effective() {
            self.host.stop_live_mic();
            self.clear_live_capture_state();
        }
        ui.set_live_active(false);
        self.analyzing = true;
        ui.set_is_analyzing(true);
        true
    }

    fn finish_worker_result(
        audio: AudioData,
        filename: String,
        filepath: String,
        gate: f64,
        pre_denoised: bool,
        t0: Instant,
    ) -> AnalysisOutcome {
        match analyze_audio(&audio, &filename, &filepath, gate) {
            Err(e) => AnalysisOutcome::Err(e.to_string()),
            Ok(mut res) => {
                if pre_denoised || audio.pre_denoised {
                    res.noise_reduced = true;
                }
                let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                    Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                    _ => (None, None),
                };
                let (date_str, stamp_str) = capture_local_datetime();
                AnalysisOutcome::Ok(Box::new(AnalysisOk {
                    res: Arc::new(res),
                    audio: Some(audio),
                    pcm_raw,
                    pcm_boost,
                    proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    date_str,
                    stamp_str,
                    is_reanalysis: false,
                    cached_name: filename,
                    cached_path: filepath,
                }))
            }
        }
    }

    pub fn spawn_analyze_file(&mut self, path: PathBuf, ui: &AppWindow) {
        if !self.prepare_for_new_analysis(ui, false) {
            return;
        }
        let gate = self.prefs.gate_multiplier();
        let decoder = self.host.make_path_decoder();
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let outcome = match decoder(&path) {
                Err(e) => AnalysisOutcome::Err(e),
                Ok(audio) => {
                    let fname = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("audio")
                        .to_string();
                    let fpath = path.to_string_lossy().into_owned();
                    Self::finish_worker_result(audio, fname, fpath, gate, false, t0)
                }
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    pub fn spawn_analyze_bytes(
        &mut self,
        filename: String,
        uri_str: String,
        bytes: Vec<u8>,
        ui: &AppWindow,
    ) {
        if !self.prepare_for_new_analysis(ui, true) {
            return;
        }
        let gate = self.prefs.gate_multiplier();
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let outcome = match decode_owned_bytes(bytes, &filename) {
                Err(e) if e.is_unsupported_container() && !uri_str.is_empty() => {
                    AnalysisOutcome::FallbackMediaCodec(uri_str)
                }
                Err(e) => AnalysisOutcome::Err(e.to_string()),
                Ok(audio) => {
                    Self::finish_worker_result(audio, filename.clone(), filename, gate, false, t0)
                }
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    /// Reads an RAII-owned Android `AssetFileDescriptor` (`OwnedFd`) + offset/length directly into
    /// Rust (zero `unsafe`, zero FD leaks, 64-byte magic probe before full read) and falls back to
    /// Java `MediaCodec` for unsupported containers or files >128 MB.
    #[cfg(unix)]
    pub fn spawn_analyze_fd(
        &mut self,
        filename: String,
        uri_str: String,
        fd: std::os::unix::io::OwnedFd,
        offset: u64,
        length: u64,
        ui: &AppWindow,
    ) {
        use std::io::{Read, Seek, SeekFrom};

        if !self.prepare_for_new_analysis(ui, true) {
            // `fd` drops cleanly here via RAII OwnedFd, closing the descriptor automatically.
            return;
        }
        let li = lang_idx(&self.prefs.lang);
        let err_unreadable = ext_str(li, X_AND_UNREADABLE_URI_ERROR).to_string();
        let gate = self.prefs.gate_multiplier();
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            const MAX_INMEM_BYTES: u64 = 128 * 1024 * 1024;
            let t0 = Instant::now();
            let mut file = std::fs::File::from(fd);

            let outcome = if length == 0 {
                AnalysisOutcome::Err(err_unreadable)
            } else if (offset > 0 && file.seek(SeekFrom::Start(offset)).is_err())
                || (length > MAX_INMEM_BYTES && length != u64::MAX)
            {
                if !uri_str.is_empty() {
                    AnalysisOutcome::FallbackMediaCodec(uri_str)
                } else {
                    AnalysisOutcome::Err(err_unreadable)
                }
            } else {
                let cap_limit = if length != u64::MAX && length <= MAX_INMEM_BYTES {
                    length
                } else {
                    MAX_INMEM_BYTES + 1
                };
                // Probe up to 64 header bytes before allocating/slurping up to 128 MB
                let probe_want = (cap_limit as usize).min(64);
                let mut hdr = [0u8; 64];
                let mut hdr_len = 0usize;
                let mut probe_err = false;
                while hdr_len < probe_want {
                    match file.read(&mut hdr[hdr_len..probe_want]) {
                        Ok(0) => break,
                        Ok(n) => hdr_len += n,
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => {
                            probe_err = true;
                            break;
                        }
                    }
                }
                let probe = probe_native_header(&hdr[..hdr_len]);
                if probe_err || hdr_len == 0 || probe == NativeHeaderProbe::RejectMalformed {
                    drop(file);
                    AnalysisOutcome::Err(err_unreadable)
                } else if !uri_str.is_empty() && probe == NativeHeaderProbe::FallbackMediaCodec {
                    drop(file);
                    AnalysisOutcome::FallbackMediaCodec(uri_str)
                } else {
                    let rem_limit = cap_limit.saturating_sub(hdr_len as u64);
                    let init_cap = if length == u64::MAX {
                        64 * 1024
                    } else {
                        (cap_limit as usize).min(16 * 1024 * 1024)
                    };
                    let mut bytes = Vec::with_capacity(init_cap.max(hdr_len));
                    bytes.extend_from_slice(&hdr[..hdr_len]);
                    match file.take(rem_limit).read_to_end(&mut bytes) {
                        Err(_) => AnalysisOutcome::Err(err_unreadable),
                        Ok(_) if (bytes.len() as u64) > MAX_INMEM_BYTES => {
                            if !uri_str.is_empty() {
                                AnalysisOutcome::FallbackMediaCodec(uri_str)
                            } else {
                                AnalysisOutcome::Err(err_unreadable)
                            }
                        }
                        Ok(_) => match decode_owned_bytes(bytes, &filename) {
                            Err(e) if e.is_unsupported_container() && !uri_str.is_empty() => {
                                AnalysisOutcome::FallbackMediaCodec(uri_str)
                            }
                            Err(e) => AnalysisOutcome::Err(e.to_string()),
                            Ok(audio) => Self::finish_worker_result(
                                audio,
                                filename.clone(),
                                filename,
                                gate,
                                false,
                                t0,
                            ),
                        },
                    }
                }
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_analyze_pcm(
        &mut self,
        filename: String,
        pcm: Vec<f32>,
        sr: u32,
        ch: u32,
        bit_rate: u32,
        total_dur_s: f64,
        fmt_name: String,
        codec_name: String,
        ui: &AppWindow,
    ) {
        // Respect single-flight guard before short-PCM handling so stale/concurrent events
        // never pop spurious toasts while another analysis worker is in flight.
        if self.worker_rx.is_some() || (self.analyzing && self.pending_uri.is_none()) {
            return;
        }
        if pcm.len() < 1024 || sr == 0 {
            self.analyzing = false;
            self.pending_uri = None;
            ui.set_is_analyzing(false);
            self.dirty.insert(DirtyFlags::PREFS);
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_SHORT_REC), true, 4000);
            self.sync_to_ui(ui);
            return;
        }
        if !self.prepare_for_new_analysis(ui, true) {
            return;
        }
        let gate = self.prefs.gate_multiplier();
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let dur = if total_dur_s > 0.0 {
                total_dur_s
            } else {
                pcm.len() as f64 / sr.max(1) as f64
            };
            let outcome = match prepare_audio_from_pcm_with_options(
                &pcm,
                sr,
                ch,
                bit_rate,
                dur,
                &fmt_name,
                &codec_name,
                ConditionOptions::default(),
            ) {
                Err(e) => AnalysisOutcome::Err(e.to_string()),
                Ok(audio) => {
                    Self::finish_worker_result(audio, filename.clone(), filename, gate, false, t0)
                }
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    pub fn spawn_analyze_live(&mut self, ui: &AppWindow) {
        if self.analyzing || self.worker_rx.is_some() {
            return;
        }
        self.reanalyze_pending = false;
        let os_denoised = self.live_os_denoised;
        self.host.stop_live_mic();
        let cap = self.host.capture_shared();
        cap.active.store(false, Ordering::Release);
        self.live_active_flag = false;
        ui.set_live_active(false);
        let mut pcm = cap.clone_all_pcm();
        let li = lang_idx(&self.prefs.lang);
        if pcm.len() < 11025 {
            self.clear_live_capture_state();
            self.set_toast(ui_str(li, U_SHORT_REC), true, 4000);
            self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
            if self.result.is_some() {
                self.dirty.insert(DirtyFlags::RESULT_MODELS);
            }
            self.sync_to_ui(ui);
            return;
        }

        self.analyzing = true;
        ui.set_is_analyzing(true);
        let gate = self.prefs.gate_multiplier();
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            // OS-denoised Android mic retains the 70 Hz Butterworth HPF (`skip_hpf: false`) while
            // skipping duplicate Rust spectral denoising; Rust-denoised PCM already ran the HPF.
            let (live_dn, cond_opts) = if os_denoised {
                (true, ConditionOptions::os_denoised())
            } else if denoise_live_pcm_f32(&mut pcm, LIVE_SR) {
                (true, ConditionOptions::rust_denoised())
            } else {
                (false, ConditionOptions::default())
            };
            let dur_s = pcm.len() as f64 / LIVE_SR as f64;
            let outcome = match prepare_audio_from_pcm_with_options(
                &pcm,
                LIVE_SR,
                1,
                LIVE_SR * 16,
                dur_s,
                "wav",
                "pcm_s16le",
                cond_opts,
            ) {
                Err(e) => AnalysisOutcome::Err(e.to_string()),
                Ok(audio) => {
                    let (_, stamp_str) = capture_local_datetime();
                    let fname = format!("live_recording_{stamp_str}.wav");
                    Self::finish_worker_result(audio, fname.clone(), fname, gate, live_dn, t0)
                }
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    pub fn spawn_reanalyze_with_gate(&mut self, ui: &AppWindow) {
        if self.analyzing || self.worker_rx.is_some() || self.is_capturing_effective() {
            self.reanalyze_pending = true;
            return;
        }
        if !can_reanalyze_with_gate(
            self.cached_audio.as_deref(),
            self.cached_from_take_pcm,
            self.pcm_raw.as_deref().map(|v| v.as_slice()),
        ) {
            return;
        }

        self.stop_playback_now();
        let prev_dn = self.result.as_ref().map(|r| r.noise_reduced).unwrap_or(false);
        let cached_name = self.cached_name.clone();
        let cached_path = self.cached_path.clone();
        let gate = self.prefs.gate_multiplier();
        let source_audio = if !self.cached_from_take_pcm {
            self.cached_audio.clone()
        } else {
            None
        };
        let fallback_pcm = if source_audio.is_none() {
            self.pcm_raw.clone()
        } else {
            None
        };
        let sr = self.pcm_sr;

        let li = lang_idx(&self.prefs.lang);
        self.set_toast(ui_str(li, U_TOAST_REANALYZING), false, 2000);
        self.analyzing = true;
        ui.set_is_analyzing(true);
        let ui_weak = ui.as_weak();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let prepared: Result<Arc<AudioData>, String> = if let Some(a) = source_audio {
                Ok(a)
            } else if let Some(raw) = fallback_pcm {
                let f32s: Vec<f32> = raw.iter().map(|&s| s as f32 / 32768.0).collect();
                let dur_s = f32s.len() as f64 / sr.max(1) as f64;
                let opts = if prev_dn {
                    ConditionOptions::rust_denoised()
                } else {
                    ConditionOptions::default()
                };
                prepare_audio_from_pcm_with_options(
                    &f32s, sr, 1, sr * 16, dur_s, "wav", "pcm_s16le", opts,
                )
                .map(Arc::new)
                .map_err(String::from)
            } else {
                Err("No cached audio available.".to_string())
            };

            let outcome = match prepared {
                Err(e) => AnalysisOutcome::Err(e),
                Ok(audio) => match analyze_audio(&audio, &cached_name, &cached_path, gate) {
                    Err(e) => AnalysisOutcome::Err(e.to_string()),
                    Ok(mut res) => {
                        if prev_dn || audio.pre_denoised {
                            res.noise_reduced = true;
                        }
                        let (date_str, stamp_str) = capture_local_datetime();
                        AnalysisOutcome::Ok(Box::new(AnalysisOk {
                            res: Arc::new(res),
                            audio: None,
                            pcm_raw: None,
                            pcm_boost: None,
                            proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                            date_str,
                            stamp_str,
                            is_reanalysis: true,
                            cached_name,
                            cached_path,
                        }))
                    }
                },
            };
            let _ = tx.send(outcome);
            let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
        });
    }

    pub fn poll_worker(&mut self, ui: &AppWindow) -> bool {
        let Some(ref rx) = self.worker_rx else {
            return false;
        };
        let outcome = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.worker_rx = None;
                self.analyzing = false;
                self.pending_uri = None;
                self.drop_queue.clear();
                self.clear_live_capture_state();
                ui.set_is_analyzing(false);
                let li = lang_idx(&self.prefs.lang);
                self.set_toast(ext_str(li, X_WORKER_CRASH_ERR), true, 5000);
                self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                if self.result.is_some() {
                    self.dirty.insert(DirtyFlags::RESULT_MODELS);
                }
                self.sync_to_ui(ui);
                return true;
            }
        };
        self.worker_rx = None;

        match outcome {
            AnalysisOutcome::FallbackMediaCodec(uri) => {
                // Keep analyzing spinner up while Android MediaCodec decodes the URI
                self.pending_uri = Some(uri.clone());
                self.host.request_mediacodec_fallback(&uri);
                return true;
            }
            AnalysisOutcome::Ok(ok_box) => {
                self.analyzing = false;
                ui.set_is_analyzing(false);
                self.pending_uri = None;
                let AnalysisOk {
                    res,
                    audio,
                    pcm_raw,
                    pcm_boost,
                    proc_ms,
                    date_str,
                    stamp_str,
                    is_reanalysis,
                    cached_name,
                    cached_path,
                } = *ok_box;
                if !is_reanalysis {
                    self.pcm_raw = pcm_raw;
                    self.pcm_boost = pcm_boost;
                    self.pcm_sr = LIVE_SR;
                    self.play_pos_s = 0.0;
                    self.cached_audio = audio.map(Arc::new);
                    self.cached_from_take_pcm = false;
                    self.cached_name = cached_name;
                    self.cached_path = cached_path;
                    self.active_drill = None;
                    self.analysis_date = date_str;
                    self.analysis_stamp = stamp_str;
                    self.clear_live_capture_state();
                    self.host.on_new_result_audio(
                        self.pcm_raw.as_deref().map(|v| v.as_slice()),
                        self.pcm_boost.as_deref().map(|v| v.as_slice()),
                        self.pcm_sr,
                        self.prefs.auto_boost,
                    );
                } else if self.analysis_date.is_empty() {
                    self.analysis_date = date_str;
                    self.analysis_stamp = stamp_str;
                }
                self.proc_ms = proc_ms;
                self.set_result_arc(Arc::clone(&res));

                if is_reanalysis {
                    self.refresh_active_drill();
                    if self.breakthrough_active
                        && !crate::motion::is_female_pct_in_goal(
                            res.female_pct as f32,
                            self.goal_mode_code(),
                        )
                    {
                        self.breakthrough_active = false;
                    }
                    self.take_ring.update_current_result(res, proc_ms);
                } else {
                    let prev_take_pct = self
                        .take_ring
                        .takes
                        .last()
                        .map(|t| t.res.female_pct as f32);
                    let new_pct = res.female_pct as f32;
                    let goal_mode = self.goal_mode_code();
                    let in_goal = crate::motion::is_female_pct_in_goal(new_pct, goal_mode);
                    let improved = match (goal_mode, prev_take_pct) {
                        (1, Some(p)) => new_pct > p + 2.0,
                        (2, Some(p)) => new_pct < p - 2.0,
                        (3, Some(p)) => (new_pct - 50.0).abs() + 2.0 < (p - 50.0).abs(),
                        _ => false,
                    };
                    let is_breakthrough = in_goal && (improved || self.take_ring.is_empty());
                    self.breakthrough_active = is_breakthrough;

                    if self.take_ring.len() >= vga_core::VGA_MAX_SESSION_TAKES {
                        self.baseline_take_idx =
                            self.baseline_take_idx.and_then(|bi| bi.checked_sub(1));
                    }
                    self.take_ring.push_take(SessionTake {
                        res,
                        proc_ms,
                        analysis_date: self.analysis_date.clone(),
                        analysis_stamp: self.analysis_stamp.clone(),
                        cached_audio: self.cached_audio.clone(),
                        pcm_raw: self.pcm_raw.clone(),
                        pcm_boost: self.pcm_boost.clone(),
                        sr: self.pcm_sr,
                    });

                    // Defer breakthrough shockwave + Supernova Comet by 1 layout tick so `orb_center`
                    // settles onto the Result view's Vocal Core before firing (skipped under Reduced Motion)!
                    let reduced_motion =
                        self.prefs.high_contrast || self.prefs.glow_intensity == "none";
                    if !reduced_motion && (is_breakthrough || self.take_ring.len() >= 2) {
                        self.pending_breakthrough = Some(is_breakthrough);
                        self.motion.wake();
                    }
                }

                self.clear_hovers();
                if !is_reanalysis {
                    if self.focus_mode {
                        self.focus_mode = false;
                        self.motion.set_focus_mode(false);
                    }
                    self.mode = StudioMode::Result;
                    ui.invoke_scroll_content_top();
                }
                let reduced_motion =
                    self.prefs.high_contrast || self.prefs.glow_intensity == "none";
                self.anim_result_t = if is_reanalysis || reduced_motion { 1.0 } else { 0.0 };
                ui.global::<ModalState>().invoke_close_popovers();
                self.dirty.insert(
                    DirtyFlags::PREFS
                        .union(DirtyFlags::RESULT_MODELS)
                        .union(DirtyFlags::CHARTS),
                );
            }
            AnalysisOutcome::Err(e) => {
                self.analyzing = false;
                ui.set_is_analyzing(false);
                self.pending_uri = None;
                self.clear_live_capture_state();
                self.set_toast(e, true, 5000);
                self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                if self.result.is_some() {
                    self.dirty.insert(DirtyFlags::RESULT_MODELS);
                }
            }
        }
        self.sync_to_ui(ui);
        // Drain multi-file drag-and-drop queue seamlessly to populate Voice Journey takes
        if !self.analyzing
            && self.worker_rx.is_none()
            && !self.is_capturing_effective()
            && !self.drop_queue.is_empty()
        {
            if let Some(next_path) = self.drop_queue.pop_front() {
                self.spawn_analyze_file(next_path, ui);
            }
        }
        true
    }
}
