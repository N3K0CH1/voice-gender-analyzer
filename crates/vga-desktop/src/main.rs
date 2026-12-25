//! Voice Gender & Acoustic Analyzer — Thin Rust + Slint Desktop Studio Host
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};
use vga_app::audio_desktop::{enumerate_devices, AudioEngine};
use vga_app::media_decode::decode_path_with_fallback;
use vga_app::prefs::{load_prefs, save_prefs, AppPrefs};
use vga_app::{AudioDeviceList, AudioEngineBackend, LiveCaptureShared};
use vga_core::{
    ext_str, lang_idx, ui_str, U_LISTENING, U_SYS_DEF, VGA_APP_VERSION, X_AND_UNREADABLE_URI_ERROR,
};
use vga_desktop::cli::{parse_cli_args, print_cli_usage, run_cli_mode};
use vga_desktop::platform::{self, DialogOutcome};
use vga_desktop::self_test::run_headless_self_test;
use vga_ui::{
    bind_ui_callbacks, studio_icon_image, AppWindow, DirtyFlags, ExportPayload, HostEvent,
    ModalState, PathDecoderFn, PlatformHost, PrefsState, StudioController, UiPlatformProfile,
};

/// RAII guard preventing stuck `dialog_spawning` flags across panic or early return.
struct DialogSpawnGuard(Rc<Cell<bool>>);
impl Drop for DialogSpawnGuard {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

struct DesktopHost {
    audio: AudioEngine,
    devices: AudioDeviceList,
    open_dialog_rx: Option<mpsc::Receiver<DialogOutcome>>,
    save_dialog_pending: Option<(mpsc::Receiver<DialogOutcome>, ExportPayload)>,
    dialog_spawning: Rc<Cell<bool>>,
    win_titlebar_synced: bool,
    dark_cached: bool,
    occluded: bool,
    lang_code: String,
    queued_events: Vec<HostEvent>,
}

impl DesktopHost {
    fn new(prefs: &AppPrefs, titlebar_synced: bool) -> Self {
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

    fn finish_export_write(&mut self, path: &std::path::Path, exp: ExportPayload, show_path: bool) {
        let li = lang_idx(&self.lang_code);
        let (msg, is_error, dur_ms) = if std::fs::write(path, &exp.bytes).is_ok() {
            let base = ui_str(li, exp.ok_toast_key);
            let txt = if show_path {
                format!("{base} ({})", path.display())
            } else {
                base.to_string()
            };
            (txt, false, if show_path { 4800 } else { 3200 })
        } else {
            (ui_str(li, exp.err_toast_key).to_string(), true, 4000)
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
        if self.dialog_spawning.get()
            || self.open_dialog_rx.is_some()
            || self.save_dialog_pending.is_some()
        {
            return;
        }
        self.dialog_spawning.set(true);
        let _guard = DialogSpawnGuard(Rc::clone(&self.dialog_spawning));
        self.open_dialog_rx = Some(platform::spawn_open_audio_dialog(title));
    }

    fn dispatch_export(&mut self, payload: ExportPayload) -> Option<Result<usize, usize>> {
        if self.dialog_spawning.get()
            || self.open_dialog_rx.is_some()
            || self.save_dialog_pending.is_some()
        {
            return None;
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
                    self.queued_events.push(HostEvent::Toast {
                        msg: "No system file picker (zenity/kdialog) found — drag & drop an audio file onto the window.".to_string(),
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
}

#[cfg(target_os = "linux")]
fn select_linux_display_backend(cli_args: &vga_desktop::cli::CliArgs) {
    use slint::winit_030::{
        winit::{
            event_loop::EventLoop,
            platform::{wayland::EventLoopBuilderExtWayland, x11::EventLoopBuilderExtX11},
        },
        SlintEvent,
    };

    let has_x11 = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty());
    let has_wl = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());

    if cli_args.prefer_wl {
        if has_wl {
            let mut elb = EventLoop::<SlintEvent>::with_user_event();
            elb.with_wayland();
            if slint::BackendSelector::new()
                .backend_name("winit".into())
                .with_winit_event_loop_builder(elb)
                .select()
                .is_ok()
            {
                return;
            }
        }
        eprintln!("Warning: Wayland backend unavailable; falling back to X11/default backend.");
        if has_x11 {
            let mut elb = EventLoop::<SlintEvent>::with_user_event();
            elb.with_x11();
            let _ = slint::BackendSelector::new()
                .backend_name("winit".into())
                .with_winit_event_loop_builder(elb)
                .select();
        }
    } else if cli_args.prefer_x11 || has_x11 {
        let mut elb = EventLoop::<SlintEvent>::with_user_event();
        elb.with_x11();
        if let Err(e) = slint::BackendSelector::new()
            .backend_name("winit".into())
            .with_winit_event_loop_builder(elb)
            .select()
        {
            if cli_args.prefer_x11 {
                eprintln!(
                    "Warning: X11 backend unavailable ({e}); falling back to default backend."
                );
            }
        }
    }
}

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();

    let cli_args = match parse_cli_args(&raw_args) {
        Ok(a) => a,
        Err(msg) => {
            #[cfg(target_os = "windows")]
            platform::attach_parent_console();
            eprintln!("{msg}");
            std::process::exit(1);
        }
    };

    #[cfg(target_os = "windows")]
    if cli_args.cli_mode
        || cli_args.json_mode
        || cli_args.show_help
        || cli_args.show_version
        || cli_args.self_test
    {
        platform::attach_parent_console();
    }

    if cli_args.show_version {
        println!(
            "Voice Gender & Acoustic Analyzer {VGA_APP_VERSION} (Author: N3K0CH1, Rust + Slint)\n\
Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0"
        );
        return;
    }
    if cli_args.show_help {
        print_cli_usage(
            raw_args
                .first()
                .map(|s| s.as_str())
                .unwrap_or("VoiceGenderAnalyzer"),
        );
        return;
    }

    let mut prefs = load_prefs();
    if let Some(ref l) = cli_args.lang {
        prefs.lang = l.clone();
    }
    if let Some(ref e) = cli_args.expl {
        prefs.expl = e.clone();
    }
    if let Some(sc) = cli_args.scale_pct {
        prefs.ui_scale_pct = sc;
    }
    if let Some(ref id) = cli_args.identity {
        prefs.identity = id.clone();
        prefs.identity_confirmed = true;
    }
    if let Some(gi) = cli_args.gate_idx {
        prefs.gate_idx = gi;
    }

    if cli_args.cli_mode || cli_args.json_mode {
        std::process::exit(run_cli_mode(&cli_args, &prefs));
    }
    if cli_args.self_test {
        std::process::exit(run_headless_self_test(&cli_args));
    }

    #[cfg(target_os = "linux")]
    select_linux_display_backend(&cli_args);

    let ui = match AppWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Failed to initialize native GUI window: {e}");
            std::process::exit(1);
        }
    };
    ui.set_app_icon(studio_icon_image(64));
    let titlebar_synced = platform::sync_windows_dark_titlebar(ui.window(), prefs.dark);

    let host = DesktopHost::new(&prefs, titlebar_synced);
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // Native Drag-and-Drop & Window Occlusion Handling (pauses idle rendering when minimized/covered)
    {
        use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
        let c_rc = Rc::clone(&ctrl);
        let ui_weak = ui.as_weak();
        ui.window().on_winit_window_event(move |_win, event| match event {
            WindowEvent::Occluded(occl) => {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.host.occluded = *occl;
                }
                EventResult::Propagate
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.dirty.insert(DirtyFlags::CHARTS);
                }
                EventResult::Propagate
            }
            WindowEvent::HoveredFile(_) => {
                if let Some(ui) = ui_weak.upgrade() {
                    let capturing = c_rc
                        .try_borrow()
                        .map(|c| c.is_capturing_effective())
                        .unwrap_or(false);
                    let modals = ui.global::<ModalState>();
                    let prefs_g = ui.global::<PrefsState>();
                    if !capturing
                        && !ui.get_is_analyzing()
                        && !(modals.get_show_onboarding() && !prefs_g.get_identity_confirmed())
                    {
                        ui.set_drop_hover(true);
                    }
                }
                EventResult::PreventDefault
            }
            WindowEvent::HoveredFileCancelled => {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_drop_hover(false);
                }
                EventResult::PreventDefault
            }
            WindowEvent::Focused(false) | WindowEvent::MouseInput { .. } => {
                if let Some(ui) = ui_weak.upgrade() {
                    if ui.get_drop_hover() {
                        ui.set_drop_hover(false);
                    }
                }
                EventResult::Propagate
            }
            WindowEvent::DroppedFile(path) => {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_drop_hover(false);
                    let modals = ui.global::<ModalState>();
                    let prefs_g = ui.global::<PrefsState>();
                    if ui.get_is_analyzing()
                        || (modals.get_show_onboarding() && !prefs_g.get_identity_confirmed())
                    {
                        return EventResult::PreventDefault;
                    }
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        let dialog_active = c.host.dialog_spawning.get()
                            || c.host.open_dialog_rx.is_some()
                            || c.host.save_dialog_pending.is_some();
                        if dialog_active || c.analyzing {
                            return EventResult::PreventDefault;
                        }
                        if c.is_capturing_effective() {
                            let li = lang_idx(&c.prefs.lang);
                            c.set_toast(ui_str(li, U_LISTENING), true, 2600);
                            c.sync_to_ui(&ui);
                            return EventResult::PreventDefault;
                        }
                        if path.is_file() {
                            modals.invoke_close_all();
                            c.spawn_analyze_file(path.clone(), &ui);
                        } else {
                            let li = lang_idx(&c.prefs.lang);
                            c.set_toast(ext_str(li, X_AND_UNREADABLE_URI_ERROR), true, 3600);
                            c.sync_to_ui(&ui);
                        }
                    }
                }
                EventResult::PreventDefault
            }
            _ => EventResult::Propagate,
        });
    }

    if let Some(ref path_str) = cli_args.input_path {
        ctrl.borrow_mut()
            .spawn_analyze_file(PathBuf::from(path_str), &ui);
    }

    let timer_20 = Timer::default();
    {
        let c_rc = Rc::clone(&ctrl);
        let ui_weak = ui.as_weak();
        timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    let has_dialog =
                        c.host.open_dialog_rx.is_some() || c.host.save_dialog_pending.is_some();
                    if has_dialog || c.needs_20ms_timer(&ui) || !c.host.win_titlebar_synced {
                        c.tick_20ms(&ui);
                    }
                }
            }
        });
    }

    let timer_100 = Timer::default();
    {
        let c_rc = Rc::clone(&ctrl);
        let ui_weak = ui.as_weak();
        timer_100.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.tick_100ms(&ui);
                }
            }
        });
    }

    let _ = ui.run();
}
