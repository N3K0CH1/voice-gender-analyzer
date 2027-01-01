//! Desktop `PlatformHost` implementation (`DesktopHost`) with async file dialogs,
//! CPAL audio engine, clipboard, preferences persistence, and Windows dark titlebar sync.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::{mpsc, Arc};

use slint::ComponentHandle;
use vga_app::audio_desktop::{enumerate_devices, AudioEngine};
use vga_app::media_decode::decode_path_with_fallback;
use vga_app::prefs::{save_prefs, AppPrefs};
use vga_app::{AudioDeviceList, AudioEngineBackend, LiveCaptureShared};
use vga_core::{ext_str, lang_idx, ui_str, U_SYS_DEF, X_NO_FILE_PICKER};
use vga_desktop::platform::{self, DialogOutcome};
use vga_ui::{
    AppWindow, ExportPayload, HostEvent, PathDecoderFn, PlatformHost, UiPlatformProfile,
};

/// RAII guard preventing stuck `dialog_spawning` flags across panic or early return.
struct DialogSpawnGuard(Rc<Cell<bool>>);
impl Drop for DialogSpawnGuard {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

pub struct DesktopHost {
    audio: AudioEngine,
    devices: AudioDeviceList,
    pub open_dialog_rx: Option<mpsc::Receiver<DialogOutcome>>,
    pub save_dialog_pending: Option<(mpsc::Receiver<DialogOutcome>, ExportPayload)>,
    pub dialog_spawning: Rc<Cell<bool>>,
    pub win_titlebar_synced: bool,
    dark_cached: bool,
    pub occluded: bool,
    lang_code: String,
    queued_events: Vec<HostEvent>,
}

impl DesktopHost {
    pub fn new(prefs: &AppPrefs, titlebar_synced: bool) -> Self {
        let li = lang_idx(&prefs.lang);
        let devices = enumerate_devices(ui_str(li, U_SYS_DEF));
        Self {
            audio: AudioEngine::new(),
            devices,
            open_dialog_rx: None,
            save_dialog_pending: None,
            dialog_spawning: Rc::new(Cell::new(false)),
            win_titlebar_synced: titlebar_synced,
            dark_cached: prefs.dark,
            occluded: false,
            lang_code: prefs.lang.clone(),
            queued_events: Vec::new(),
        }
    }

    pub fn has_active_dialog(&self) -> bool {
        self.dialog_spawning.get()
            || self.open_dialog_rx.is_some()
            || self.save_dialog_pending.is_some()
    }

    pub fn has_pending_dialog_rx(&self) -> bool {
        self.open_dialog_rx.is_some() || self.save_dialog_pending.is_some()
    }

    fn finish_export_write(&mut self, path: &Path, exp: ExportPayload, show_path: bool) {
        let li = lang_idx(&self.lang_code);
        let (msg, is_error, dur_ms) =
            match platform::write_export_file(path, &exp.bytes, show_path) {
                Ok(written_path) => {
                    let base = ui_str(li, exp.ok_toast_key);
                    let txt = if show_path {
                        format!("{base} ({})", written_path.display())
                    } else {
                        base.to_string()
                    };
                    (txt, false, if show_path { 4800 } else { 3200 })
                }
                Err(_) => (ui_str(li, exp.err_toast_key).to_string(), true, 4000),
            };
        self.queued_events.push(HostEvent::Toast {
            msg,
            is_error,
            dur_ms,
        });
    }
}

impl PlatformHost for DesktopHost {
    fn profile(&self) -> UiPlatformProfile {
        UiPlatformProfile::Desktop
    }

    fn save_prefs(&mut self, prefs: &AppPrefs) {
        self.lang_code = prefs.lang.clone();
        self.dark_cached = prefs.dark;
        save_prefs(prefs);
    }

    fn on_theme_changed(&mut self, ui: &AppWindow, dark: bool) {
        self.dark_cached = dark;
        self.win_titlebar_synced = platform::sync_windows_dark_titlebar(ui.window(), dark);
    }

    fn devices(&self) -> &AudioDeviceList {
        &self.devices
    }

    fn refresh_devices(&mut self, sys_default_label: &str) -> &AudioDeviceList {
        self.devices = enumerate_devices(sys_default_label);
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

    fn open_audio_picker(&mut self, title: String) {
        if self.has_active_dialog() {
            return;
        }
        self.dialog_spawning.set(true);
        let _guard = DialogSpawnGuard(Rc::clone(&self.dialog_spawning));
        self.open_dialog_rx = Some(platform::spawn_open_audio_dialog(title));
    }

    fn dispatch_export(&mut self, payload: ExportPayload) -> Option<Result<usize, usize>> {
        if self.has_active_dialog() {
            return Some(Err(payload.err_toast_key));
        }
        self.dialog_spawning.set(true);
        let _guard = DialogSpawnGuard(Rc::clone(&self.dialog_spawning));
        let rx = platform::spawn_save_file_dialog(
            payload.title.clone(),
            payload.default_name.clone(),
            payload.filter_name,
            payload.ext,
        );
        self.save_dialog_pending = Some((rx, payload));
        None
    }

    fn copy_to_clipboard(&mut self, text: &str) -> bool {
        platform::copy_to_clipboard(text)
    }

    fn capture_shared(&self) -> Arc<LiveCaptureShared> {
        self.audio.capture_shared()
    }

    fn start_live_mic(
        &mut self,
        device_id: Option<&str>,
        _android_mic_mode: u8,
    ) -> Result<Option<u64>, String> {
        self.audio.start_capture(device_id)?;
        Ok(None)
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
        Ok(None)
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

    fn make_path_decoder(&self) -> PathDecoderFn {
        Box::new(decode_path_with_fallback)
    }

    fn poll_host_events(&mut self, ui: &AppWindow) -> Vec<HostEvent> {
        if !self.win_titlebar_synced
            && platform::sync_windows_dark_titlebar(ui.window(), self.dark_cached)
        {
            self.win_titlebar_synced = true;
        }

        if let Some(ref rx) = self.open_dialog_rx {
            match rx.try_recv() {
                Ok(DialogOutcome::Picked(path)) => {
                    self.open_dialog_rx = None;
                    self.queued_events.push(HostEvent::AnalyzeFilePath(path));
                }
                Ok(DialogOutcome::Cancelled) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.open_dialog_rx = None;
                }
                Ok(DialogOutcome::Unavailable) => {
                    self.open_dialog_rx = None;
                    let li = lang_idx(&self.lang_code);
                    self.queued_events.push(HostEvent::Toast {
                        msg: ext_str(li, X_NO_FILE_PICKER).to_string(),
                        is_error: true,
                        dur_ms: 5000,
                    });
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        let save_ev = if let Some((ref rx, _)) = self.save_dialog_pending {
            match rx.try_recv() {
                Ok(outcome) => Some(Ok(outcome)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            }
        } else {
            None
        };
        if let Some(ev) = save_ev {
            if let Some((_, exp)) = self.save_dialog_pending.take() {
                match ev {
                    Ok(DialogOutcome::Picked(path)) => self.finish_export_write(&path, exp, false),
                    Ok(DialogOutcome::Unavailable) => {
                        let fallback = platform::fallback_save_path(&exp.default_name);
                        self.finish_export_write(&fallback, exp, true);
                    }
                    Ok(DialogOutcome::Cancelled) | Err(()) => {}
                }
            }
        }

        std::mem::take(&mut self.queued_events)
    }

    fn is_window_occluded(&self) -> bool {
        self.occluded
    }

    fn has_active_dialog(&self) -> bool {
        DesktopHost::has_active_dialog(self)
    }
}
