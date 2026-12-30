//! Platform Host abstraction (`PlatformHost`) + deterministic `MockHost` for headless testing.
//! Isolates OS/platform specifics (file dialogs, audio backend, clipboard, prefs I/O, JNI, DWM)
//! so `StudioController<H>` owns 100% of shared Desktop & Android state, chart caching, and workflows.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use vga_app::audio_core::{AudioDeviceList, AudioEngineBackend, LiveCaptureShared, MockAudioEngine};
use vga_app::prefs::AppPrefs;
use vga_core::{decode_owned_bytes, AudioData, VgaResult};

use crate::ui_model::UiPlatformProfile;
use crate::AppWindow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Wav,
    Png,
    Markdown,
    Json,
}

#[derive(Clone, Debug)]
pub struct ExportPayload {
    pub kind: ExportKind,
    pub title: String,
    pub default_name: String,
    pub filter_name: &'static str,
    pub ext: &'static str,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub ok_toast_key: usize,
    pub err_toast_key: usize,
    pub share_mode: bool,
}

pub struct AnalysisOk {
    pub res: Arc<VgaResult>,
    pub audio: Option<AudioData>,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub proc_ms: f64,
    pub date_str: String,
    pub stamp_str: String,
    pub is_reanalysis: bool,
    pub cached_name: String,
    pub cached_path: String,
}

pub enum AnalysisOutcome {
    Ok(Box<AnalysisOk>),
    FallbackMediaCodec(String),
    Err(String),
}

/// Asynchronous platform events drained by `StudioController::tick_20ms`.
pub enum HostEvent {
    AnalyzeFilePath(PathBuf),
    AnalyzeRawBytes {
        filename: String,
        uri: String,
        bytes: Vec<u8>,
    },
    #[cfg(unix)]
    AnalyzeNativeFd {
        filename: String,
        uri: String,
        fd: std::os::unix::io::OwnedFd,
        offset: u64,
        length: u64,
    },
    AnalyzeDecodedPcm {
        filename: String,
        pcm: Vec<f32>,
        sr: u32,
        ch: u32,
        bit_rate: u32,
        total_dur_s: f64,
        fmt_name: String,
        codec_name: String,
    },
    StartUriLoad(String),
    LiveMicStarted {
        seq: u64,
        os_denoised: bool,
    },
    LiveMicEnded {
        seq: u64,
        error_msg: Option<String>,
    },
    Toast {
        msg: String,
        is_error: bool,
        dur_ms: u64,
    },
    LifecyclePause,
    BackPressed,
}

/// Type alias for a `Send` audio file decoder closure executed on a background worker thread.
pub type PathDecoderFn = Box<dyn FnOnce(&Path) -> Result<AudioData, String> + Send>;

/// Platform integration contract implemented by `DesktopHost`, `AndroidHost`, and `MockHost`.
pub trait PlatformHost {
    fn profile(&self) -> UiPlatformProfile;
    fn has_desktop_hw(&self) -> bool {
        self.profile() == UiPlatformProfile::Desktop
    }
    fn default_chart_scale(&self) -> f32 {
        match self.profile() {
            UiPlatformProfile::Desktop => 1.0,
            UiPlatformProfile::Android => 2.0,
        }
    }

    fn save_prefs(&mut self, prefs: &AppPrefs);
    fn on_theme_changed(&mut self, _ui: &AppWindow, _dark: bool) {}

    fn devices(&self) -> &AudioDeviceList;
    fn refresh_devices(&mut self, sys_default_label: &str) -> &AudioDeviceList;
    fn relabel_sys_default(&mut self, sys_default_label: &str);

    fn open_audio_picker(&mut self, title: String);
    /// Dispatches an export (either async dialog/SAF returning `None` and later emitting
    /// `HostEvent::Toast`, or synchronous returning `Some(Ok(toast_key))` / `Some(Err(toast_key))`).
    fn dispatch_export(&mut self, payload: ExportPayload) -> Option<Result<usize, usize>>;
    fn copy_to_clipboard(&mut self, text: &str) -> bool;

    fn capture_shared(&self) -> Arc<LiveCaptureShared>;
    fn start_live_mic(
        &mut self,
        device_id: Option<&str>,
        android_mic_mode: u8,
    ) -> Result<Option<u64>, String>;
    fn stop_live_mic(&mut self);
    fn is_capturing(&self) -> bool;

    #[allow(clippy::too_many_arguments)]
    fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<Option<u64>, String>;
    fn stop_playback(&mut self);
    fn set_boost_live(&mut self, use_boost: bool);
    fn seek_playback_sec(&mut self, sec: f64) -> bool;
    fn is_playing(&self) -> bool;
    fn playback_pos_sec(&self) -> Option<f64>;

    /// Optional hook allowing Android to cache `(pcmRaw, pcmBoost)` in Java `AudioPlayer` ONCE
    /// per loaded result instead of marshalling 8 MB across JNI on every play/boost toggle.
    fn on_new_result_audio(
        &mut self,
        _pcm_raw: Option<&[i16]>,
        _pcm_boost: Option<&[i16]>,
        _sr: u32,
        _use_boost: bool,
    ) {
    }

    fn request_mediacodec_fallback(&mut self, _uri: &str) {}
    fn request_uri_load(&mut self, _uri: &str) {}

    /// Decode a local filesystem path into `AudioData` on a background worker thread.
    /// Returns a `Send + 'static` closure so the host itself doesn't need to be `Send`.
    fn make_path_decoder(&self) -> PathDecoderFn {
        Box::new(|path: &Path| {
            let bytes = std::fs::read(path)
                .map_err(|_| format!("Could not read file: {}", path.display()))?;
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("audio");
            decode_owned_bytes(bytes, fname).map_err(|e| e.to_string())
        })
    }

    fn poll_host_events(&mut self, _ui: &AppWindow) -> Vec<HostEvent> {
        Vec::new()
    }

    fn is_window_occluded(&self) -> bool {
        false
    }

    fn has_active_dialog(&self) -> bool {
        false
    }

    /// Invoked when the OS back button/gesture was not consumed by closing a modal or live view.
    fn on_unhandled_back(&mut self) {}

    /// Whether heavy exports (PNG/WAV) and Live 100ms DSP run on background threads.
    /// Production hosts (`DesktopHost`, `AndroidPlatformHost`) keep `true` for 60fps smoothness;
    /// deterministic unit tests can toggle `MockHost::async_workers`.
    fn async_background_workers(&self) -> bool {
        true
    }
}

/// Deterministic in-memory `PlatformHost` for unit tests and headless software self-tests.
pub struct MockHost {
    pub profile: UiPlatformProfile,
    pub devices: AudioDeviceList,
    pub audio: MockAudioEngine,
    pub saved_prefs: Vec<AppPrefs>,
    pub exports: Vec<ExportPayload>,
    pub copied_text: Option<String>,
    pub picker_opens: usize,
    pub queued_events: Vec<HostEvent>,
    pub mediacodec_requests: Vec<String>,
    pub uri_load_requests: Vec<String>,
    pub occluded: bool,
    pub active_dialog: bool,
    pub fail_exports: bool,
    pub fail_live_mic: Option<String>,
    pub unhandled_backs: usize,
    pub async_workers: bool,
}

impl MockHost {
    pub fn new(profile: UiPlatformProfile) -> Self {
        Self {
            profile,
            devices: AudioDeviceList::default_only("System Default"),
            audio: MockAudioEngine::new(),
            saved_prefs: Vec::new(),
            exports: Vec::new(),
            copied_text: None,
            picker_opens: 0,
            queued_events: Vec::new(),
            mediacodec_requests: Vec::new(),
            uri_load_requests: Vec::new(),
            occluded: false,
            active_dialog: false,
            fail_exports: false,
            fail_live_mic: None,
            unhandled_backs: 0,
            async_workers: false,
        }
    }
}

impl PlatformHost for MockHost {
    fn profile(&self) -> UiPlatformProfile {
        self.profile
    }

    fn save_prefs(&mut self, prefs: &AppPrefs) {
        self.saved_prefs.push(prefs.clone());
    }

    fn devices(&self) -> &AudioDeviceList {
        &self.devices
    }

    fn refresh_devices(&mut self, sys_default_label: &str) -> &AudioDeviceList {
        self.relabel_sys_default(sys_default_label);
        &self.devices
    }

    fn relabel_sys_default(&mut self, sys_default_label: &str) {
        if let Some(first) = self.devices.input_names.first_mut() {
            *first = sys_default_label.to_string();
        }
        if let Some(first) = self.devices.output_names.first_mut() {
            *first = sys_default_label.to_string();
        }
    }

    fn open_audio_picker(&mut self, _title: String) {
        self.picker_opens += 1;
    }

    fn dispatch_export(&mut self, payload: ExportPayload) -> Option<Result<usize, usize>> {
        let ok_key = payload.ok_toast_key;
        let err_key = payload.err_toast_key;
        self.exports.push(payload);
        if self.fail_exports {
            Some(Err(err_key))
        } else {
            Some(Ok(ok_key))
        }
    }

    fn copy_to_clipboard(&mut self, text: &str) -> bool {
        self.copied_text = Some(text.to_string());
        true
    }

    fn capture_shared(&self) -> Arc<LiveCaptureShared> {
        self.audio.capture_shared()
    }

    fn start_live_mic(
        &mut self,
        device_id: Option<&str>,
        _android_mic_mode: u8,
    ) -> Result<Option<u64>, String> {
        if let Some(ref err) = self.fail_live_mic {
            return Err(err.clone());
        }
        self.audio.start_capture(device_id)?;
        Ok(Some(self.audio.capture_starts as u64))
    }

    fn stop_live_mic(&mut self) {
        self.audio.stop_capture();
    }

    fn is_capturing(&self) -> bool {
        self.audio.is_capturing()
    }

    fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<Option<u64>, String> {
        self.audio
            .start_playback(device_id, pcm_raw, pcm_boost, sr, start_sec, use_boost)?;
        Ok(Some(self.audio.playback_starts as u64))
    }

    fn stop_playback(&mut self) {
        self.audio.stop_playback();
    }

    fn set_boost_live(&mut self, use_boost: bool) {
        self.audio.set_boost_live(use_boost);
    }

    fn seek_playback_sec(&mut self, sec: f64) -> bool {
        self.audio.seek_playback_sec(sec)
    }

    fn is_playing(&self) -> bool {
        self.audio.is_playing()
    }

    fn playback_pos_sec(&self) -> Option<f64> {
        self.audio.playback_pos_sec()
    }

    fn request_mediacodec_fallback(&mut self, uri: &str) {
        self.mediacodec_requests.push(uri.to_string());
    }

    fn request_uri_load(&mut self, uri: &str) {
        self.uri_load_requests.push(uri.to_string());
    }

    fn poll_host_events(&mut self, _ui: &AppWindow) -> Vec<HostEvent> {
        std::mem::take(&mut self.queued_events)
    }

    fn is_window_occluded(&self) -> bool {
        self.occluded
    }

    fn has_active_dialog(&self) -> bool {
        self.active_dialog
    }

    fn on_unhandled_back(&mut self) {
        self.unhandled_backs += 1;
    }

    fn async_background_workers(&self) -> bool {
        self.async_workers
    }
}
