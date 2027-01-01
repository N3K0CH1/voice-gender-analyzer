//! Voice Gender & Acoustic Analyzer — Thin Rust + Slint Android Studio Host (`libvga_native.so`)
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Runs the shared `vga-ui` Slint UI & `StudioController`, `vga-core` DSP, `vga-charts` HiDPI
//! Skia/Parley charts & 1400x1540 PNG Report Card renderer, and `vga-app` session/prefs logic
//! directly on Android via Skia OpenGL + `android-activity 0.6`.

pub mod bridge;

#[cfg(target_os = "android")]
mod android_app {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::time::Duration;

    use slint::android::android_activity::{MainEvent, PollEvent};
    use slint::android::AndroidApp;
    use slint::{ComponentHandle, Timer, TimerMode};
    use vga_app::prefs::AppPrefs;
    use vga_app::{AudioDeviceList, LiveCaptureShared};
    use vga_core::{
        ext_str, fmt_c_template, lang_idx, ui_str, FmtArg, U_NO_MIC, U_SYS_DEF, U_TOAST_SAVE_ERR,
        X_AND_ERR_DECODE_SHORT, X_AND_ERR_MIC_INIT, X_AND_ERR_MIC_READ_FMT, X_AND_ERR_MIC_START,
        X_AND_ERR_NO_PICKER, X_AND_ERR_PLAYBACK, X_AND_MISSING_URI_ERROR, X_AND_SHARE,
        X_AND_UNREADABLE_URI_ERROR,
    };
    use vga_ui::{
        bind_ui_callbacks, studio_icon_image, AppWindow, ExportPayload, HostEvent, PlatformHost,
        StudioController, UiPlatformProfile,
    };

    use crate::bridge::{
        clear_event_wakeup, clear_stale_events_preserving_exports, drain_events, has_pending_events,
        live_capture_shared, log_android, set_event_wakeup, AndroidEvent, AndroidJniBridge,
        LiveMicStart,
    };

    fn localize_audio_error(lang: &str, code: &str, detail: &str) -> String {
        let li = lang_idx(lang);
        match code {
            "perm" => ext_str(li, X_AND_UNREADABLE_URI_ERROR).to_string(),
            "missing" => ext_str(li, X_AND_MISSING_URI_ERROR).to_string(),
            "no_picker" => ext_str(li, X_AND_ERR_NO_PICKER).to_string(),
            "short" => ext_str(li, X_AND_ERR_DECODE_SHORT).to_string(),
            _ if !detail.is_empty() => detail.to_string(),
            _ => ext_str(li, X_AND_UNREADABLE_URI_ERROR).to_string(),
        }
    }

    fn localize_live_error(lang: &str, code: &str, err_num: i32, detail: &str) -> String {
        let li = lang_idx(lang);
        match code {
            "mic_init" => ext_str(li, X_AND_ERR_MIC_INIT).to_string(),
            "mic_start" => ext_str(li, X_AND_ERR_MIC_START).to_string(),
            "mic_read" => fmt_c_template(
                ext_str(li, X_AND_ERR_MIC_READ_FMT),
                &[FmtArg::Int(err_num as i64)],
            ),
            "mic_perm" => ui_str(li, U_NO_MIC).to_string(),
            _ if !detail.is_empty() => detail.to_string(),
            _ => ext_str(li, X_AND_ERR_MIC_START).to_string(),
        }
    }

    struct AndroidPlatformHost {
        jni: Arc<AndroidJniBridge>,
        devices: AudioDeviceList,
        lang_code: String,
        last_live_seq: u64,
        last_rejected_live_seq: u64,
        last_play_seq: u64,
        buffers_uploaded: bool,
        surface_visible: Rc<Cell<bool>>,
    }

    impl AndroidPlatformHost {
        fn new(jni: Arc<AndroidJniBridge>, lang: &str, surface_visible: Rc<Cell<bool>>) -> Self {
            let li = lang_idx(lang);
            Self {
                jni,
                devices: AudioDeviceList::default_only(ui_str(li, U_SYS_DEF)),
                lang_code: lang.to_string(),
                last_live_seq: 0,
                last_rejected_live_seq: 0,
                last_play_seq: 0,
                buffers_uploaded: false,
                surface_visible,
            }
        }
    }

    impl PlatformHost for AndroidPlatformHost {
        fn profile(&self) -> UiPlatformProfile {
            UiPlatformProfile::Android
        }

        fn save_prefs(&mut self, prefs: &AppPrefs) {
            self.lang_code = prefs.lang.clone();
            self.jni.save_prefs_ini(&prefs.serialize_ini());
        }

        fn on_theme_changed(&mut self, _ui: &AppWindow, dark: bool) {
            self.jni.set_system_bars_theme(dark);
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
            self.jni.open_audio_picker();
        }

        fn dispatch_export(&mut self, payload: ExportPayload) -> Option<Result<usize, usize>> {
            let li = lang_idx(&self.lang_code);
            let ok_msg = ui_str(li, payload.ok_toast_key);
            let err_msg = ui_str(li, payload.err_toast_key);
            let ok = if payload.share_mode {
                let share_title = ext_str(li, X_AND_SHARE);
                self.jni.share_export(
                    &payload.bytes,
                    &payload.default_name,
                    payload.mime,
                    share_title,
                    err_msg,
                )
            } else {
                self.jni.save_export(
                    &payload.bytes,
                    &payload.default_name,
                    payload.mime,
                    ok_msg,
                    err_msg,
                )
            };
            if ok {
                None
            } else {
                Some(Err(payload.err_toast_key))
            }
        }

        fn copy_to_clipboard(&mut self, text: &str) -> bool {
            self.jni.copy_to_clipboard(text)
        }

        fn capture_shared(&self) -> Arc<LiveCaptureShared> {
            live_capture_shared()
        }

        fn start_live_mic(
            &mut self,
            _device_id: Option<&str>,
            android_mic_mode: u8,
        ) -> Result<Option<u64>, String> {
            match self.jni.start_live_mic(android_mic_mode as i32) {
                LiveMicStart::Started(seq) => {
                    self.last_live_seq = seq;
                    self.last_rejected_live_seq = 0;
                    Ok(Some(seq))
                }
                // Java rejected cleanly (paused/finishing or already pushed `nativeOnLiveErrorCode`).
                // Record `seq` so `poll_host_events` surfaces the queued `LiveErrorCode` as a Toast!
                LiveMicStart::Rejected(seq) => {
                    self.last_rejected_live_seq = seq;
                    Err(String::new())
                }
                LiveMicStart::JniError => {
                    self.last_rejected_live_seq = 0;
                    Err(ext_str(lang_idx(&self.lang_code), X_AND_ERR_MIC_START).to_string())
                }
            }
        }

        fn stop_live_mic(&mut self) {
            self.jni.stop_live_mic();
        }

        fn is_capturing(&self) -> bool {
            self.jni.is_live_mic_active()
        }

        fn on_new_result_audio(
            &mut self,
            pcm_raw: Option<&[i16]>,
            pcm_boost: Option<&[i16]>,
            sr: u32,
            use_boost: bool,
        ) {
            if let (Some(raw), Some(boost)) = (pcm_raw, pcm_boost) {
                if !raw.is_empty() {
                    self.buffers_uploaded = self.jni.set_playback_buffers(raw, boost, sr, use_boost);
                    return;
                }
            }
            self.jni.clear_playback_buffers();
            self.buffers_uploaded = false;
        }

        fn start_playback(
            &mut self,
            _device_id: Option<&str>,
            pcm_raw: Arc<Vec<i16>>,
            pcm_boost: Arc<Vec<i16>>,
            sr: u32,
            start_sec: f64,
            use_boost: bool,
        ) -> Result<Option<u64>, String> {
            if !self.buffers_uploaded {
                self.buffers_uploaded = self
                    .jni
                    .set_playback_buffers(&pcm_raw, &pcm_boost, sr, use_boost);
            }
            if !self.buffers_uploaded {
                return Err(ext_str(lang_idx(&self.lang_code), X_AND_ERR_PLAYBACK).to_string());
            }
            match self.jni.start_playback_from(start_sec) {
                Some(seq) => {
                    self.last_play_seq = seq;
                    Ok(Some(seq))
                }
                None => Err(ext_str(lang_idx(&self.lang_code), X_AND_ERR_PLAYBACK).to_string()),
            }
        }

        fn stop_playback(&mut self) {
            self.jni.stop_playback();
        }

        fn set_boost_live(&mut self, use_boost: bool) {
            self.jni.set_playback_boost(use_boost);
        }

        fn seek_playback_sec(&mut self, sec: f64) -> bool {
            self.jni.seek_playback(sec)
        }

        fn is_playing(&self) -> bool {
            self.jni.is_playback_active()
        }

        fn playback_pos_sec(&self) -> Option<f64> {
            if self.jni.is_playback_active() {
                Some(self.jni.playback_pos_sec())
            } else {
                None
            }
        }

        fn request_mediacodec_fallback(&mut self, uri: &str) {
            if !self.jni.load_uri_async(uri, true) {
                crate::bridge::push_event(AndroidEvent::AudioErrorCode {
                    code: "io".to_string(),
                    detail: String::new(),
                });
            }
        }

        fn is_window_occluded(&self) -> bool {
            !self.surface_visible.get()
        }

        fn on_unhandled_back(&mut self) {
            self.jni.move_task_to_back();
        }

        fn request_uri_load(&mut self, uri: &str) {
            if !self.jni.load_uri_async(uri, false) {
                crate::bridge::push_event(AndroidEvent::AudioErrorCode {
                    code: "io".to_string(),
                    detail: String::new(),
                });
            }
        }

        fn poll_host_events(&mut self, _ui: &AppWindow) -> Vec<HostEvent> {
            let mut out = Vec::new();
            for ev in drain_events() {
                match ev {
                    AndroidEvent::UriSelected(uri) => out.push(HostEvent::StartUriLoad(uri)),
                    AndroidEvent::AudioFd {
                        filename,
                        uri_str,
                        fd,
                        offset,
                        length,
                    } => out.push(HostEvent::AnalyzeNativeFd {
                        filename,
                        uri: uri_str,
                        fd,
                        offset,
                        length,
                    }),
                    AndroidEvent::AudioBytes {
                        filename,
                        uri_str,
                        bytes,
                    } => out.push(HostEvent::AnalyzeRawBytes {
                        filename,
                        uri: uri_str,
                        bytes,
                    }),
                    AndroidEvent::AudioPcm {
                        filename,
                        pcm,
                        sr,
                        ch,
                        bit_rate,
                        total_dur_s,
                        fmt_name,
                        codec_name,
                        ..
                    } => out.push(HostEvent::AnalyzeDecodedPcm {
                        filename,
                        pcm,
                        sr,
                        ch,
                        bit_rate,
                        total_dur_s,
                        fmt_name,
                        codec_name,
                    }),
                    AndroidEvent::AudioErrorCode { code, detail } => out.push(HostEvent::Toast {
                        msg: localize_audio_error(&self.lang_code, &code, &detail),
                        is_error: true,
                        dur_ms: 4500,
                    }),
                    AndroidEvent::LiveStarted { seq, os_denoised } => {
                        out.push(HostEvent::LiveMicStarted { seq, os_denoised });
                    }
                    AndroidEvent::LiveErrorCode {
                        seq,
                        code,
                        err_num,
                        detail,
                    } => {
                        let msg = localize_live_error(&self.lang_code, &code, err_num, &detail);
                        if seq > 0 && seq == self.last_rejected_live_seq {
                            self.last_rejected_live_seq = 0;
                            out.push(HostEvent::Toast {
                                msg,
                                is_error: true,
                                dur_ms: 4500,
                            });
                        } else {
                            out.push(HostEvent::LiveMicEnded {
                                seq,
                                error_msg: Some(msg),
                            });
                        }
                    }
                    AndroidEvent::ExportResult { ok, msg } => {
                        let resolved = if !ok && msg.is_empty() {
                            ui_str(lang_idx(&self.lang_code), U_TOAST_SAVE_ERR).to_string()
                        } else {
                            msg
                        };
                        out.push(HostEvent::Toast {
                            msg: resolved,
                            is_error: !ok,
                            dur_ms: if ok { 3000 } else { 4000 },
                        });
                    }
                    AndroidEvent::LifecyclePause { play_seq, live_seq } => {
                        let stale_play = self.last_play_seq > 0 && play_seq < self.last_play_seq;
                        let stale_live = self.last_live_seq > 0 && live_seq < self.last_live_seq;
                        if !stale_play && !stale_live {
                            out.push(HostEvent::LifecyclePause);
                        }
                    }
                    AndroidEvent::BackPressed => out.push(HostEvent::BackPressed),
                }
            }
            out
        }
    }

    #[unsafe(no_mangle)]
    pub fn android_main(app: AndroidApp) {
        std::panic::set_hook(Box::new(|info| {
            log_android(6, &format!("panic: {info}"));
        }));

        let Some(jni) = AndroidJniBridge::new(&app).map(Arc::new) else {
            log_android(6, "android_main: failed to bind AndroidJniBridge");
            return;
        };

        // Preserve any ExportResult toast produced during Activity recreation, while clearing stale audio/URI events
        clear_stale_events_preserving_exports();
        let cap_init = live_capture_shared();
        cap_init.active.store(false, Ordering::Release);
        cap_init.reset();

        type VisibilityHook = Rc<RefCell<Option<Box<dyn Fn(bool)>>>>;
        let surface_visible = Rc::new(Cell::new(false));
        let app_resumed = Rc::new(Cell::new(true));
        let has_window = Rc::new(Cell::new(false));
        let lifecycle_hook: VisibilityHook = Rc::new(RefCell::new(None));
        {
            let resumed_c = Rc::clone(&app_resumed);
            let window_c = Rc::clone(&has_window);
            let vis_c = Rc::clone(&surface_visible);
            let hook_c = Rc::clone(&lifecycle_hook);
            if let Err(e) = slint::android::init_with_event_listener(app, move |ev| {
                let changed = match ev {
                    PollEvent::Main(MainEvent::Resume { .. }) => {
                        resumed_c.set(true);
                        true
                    }
                    PollEvent::Main(MainEvent::Pause | MainEvent::Stop) => {
                        resumed_c.set(false);
                        true
                    }
                    PollEvent::Main(MainEvent::InitWindow { .. }) => {
                        window_c.set(true);
                        true
                    }
                    PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                        window_c.set(false);
                        true
                    }
                    _ => false,
                };
                if changed {
                    let vis = resumed_c.get() && window_c.get();
                    vis_c.set(vis);
                    if let Ok(guard) = hook_c.try_borrow() {
                        if let Some(ref f) = *guard {
                            f(vis);
                        }
                    }
                }
            }) {
                log_android(6, &format!("slint::android::init_with_event_listener failed: {e}"));
                return;
            }
        }

        let ui = match AppWindow::new() {
            Ok(w) => w,
            Err(e) => {
                log_android(6, &format!("AppWindow::new failed: {e}"));
                return;
            }
        };
        ui.set_app_icon(studio_icon_image(96));

        let ini = jni.load_prefs_ini();
        let prefs = AppPrefs::parse_ini(&ini);
        surface_visible.set(app_resumed.get() && has_window.get());
        let host = AndroidPlatformHost::new(Arc::clone(&jni), &prefs.lang, Rc::clone(&surface_visible));
        let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));

        {
            let mut c = ctrl.borrow_mut();
            c.surface_visible = surface_visible.get();
            c.init_ui(&ui);
            let pending_uri = jni.take_pending_intent_uri();
            if !pending_uri.is_empty() {
                crate::bridge::push_event(AndroidEvent::UriSelected(pending_uri));
            }
        }
        bind_ui_callbacks(&ui, Rc::clone(&ctrl));
        let wakeup_token = {
            let wake_ui = ui.as_weak();
            set_event_wakeup(Box::new(move || {
                let _ = wake_ui.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
            }))
        };

        let timer_20 = Rc::new(Timer::default());
        {
            let c_rc = Rc::clone(&ctrl);
            let ui_weak = ui.as_weak();
            timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
                if let Some(ui) = ui_weak.upgrade() {
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        if has_pending_events() || c.needs_20ms_timer(&ui) {
                            c.tick_20ms(&ui);
                        }
                    }
                }
            });
        }

        let timer_100 = Rc::new(Timer::default());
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

        {
            let c_rc = Rc::clone(&ctrl);
            let ui_weak = ui.as_weak();
            let t20 = Rc::clone(&timer_20);
            let t100 = Rc::clone(&timer_100);
            *lifecycle_hook.borrow_mut() = Some(Box::new(move |vis: bool| {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.surface_visible = vis;
                    if let Some(ui) = ui_weak.upgrade() {
                        c.tick_20ms(&ui);
                    }
                }
                if vis {
                    if !t20.running() {
                        t20.restart();
                    }
                    if !t100.running() {
                        t100.restart();
                    }
                } else {
                    t20.stop();
                    t100.stop();
                }
            }));
        }

        if let Err(e) = ui.run() {
            log_android(6, &format!("AppWindow::run returned error: {e}"));
        }
        clear_event_wakeup(wakeup_token);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;
    use std::sync::Mutex;

    use crate::bridge::{
        clear_stale_events_preserving_exports, drain_events, live_capture_shared, push_event,
        AndroidEvent,
    };

    static QUEUE_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn test_android_event_queue_export_preservation_and_live_ring() {
        let _guard = QUEUE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = drain_events();
        push_event(AndroidEvent::UriSelected("content://media/audio/42".to_string()));
        push_event(AndroidEvent::ExportResult {
            ok: true,
            msg: "saved".to_string(),
        });
        push_event(AndroidEvent::LifecyclePause {
            play_seq: 1,
            live_seq: 1,
        });

        // Recreation clears stale URI/pause events while preserving ExportResult toast!
        clear_stale_events_preserving_exports();
        let evs = drain_events();
        assert_eq!(evs.len(), 1);
        assert!(matches!(evs[0], AndroidEvent::ExportResult { ok: true, .. }));

        let cap = live_capture_shared();
        cap.reset();
        cap.active.store(true, Ordering::SeqCst);
        cap.push_block(&[0.2f32; 512], 44100);
        assert_eq!(cap.len(), 512);
        cap.active.store(false, Ordering::SeqCst);
        cap.reset();
    }

    #[test]
    fn test_android_event_queue_strict_cap_64_and_export_priority() {
        let _guard = QUEUE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = drain_events();

        // 1. ExportResult at index 0 must NOT be evicted when non-export events exist
        push_event(AndroidEvent::ExportResult {
            ok: true,
            msg: "keep-me".to_string(),
        });
        for i in 0..64 {
            push_event(AndroidEvent::UriSelected(format!("content://item/{i}")));
        }
        let evs = drain_events();
        assert_eq!(evs.len(), 64, "Queue must stay strictly <= 64");
        assert!(
            evs.iter()
                .any(|e| matches!(e, AndroidEvent::ExportResult { ok: true, msg } if msg == "keep-me")),
            "ExportResult must survive overflow when non-export events can be evicted"
        );

        // 2. Evicting the sole AudioBytes event with a non-audio event must inject synthetic
        //    AudioErrorCode while STILL staying strictly <= 64 (never 65!)
        push_event(AndroidEvent::AudioBytes {
            filename: "a.wav".to_string(),
            uri_str: String::new(),
            bytes: vec![0u8; 4],
        });
        for i in 0..63 {
            push_event(AndroidEvent::ExportResult {
                ok: true,
                msg: format!("exp-{i}"),
            });
        }
        push_event(AndroidEvent::ExportResult {
            ok: true,
            msg: "exp-63".to_string(),
        });
        let evs2 = drain_events();
        assert_eq!(
            evs2.len(),
            64,
            "Injecting synthetic AudioErrorCode must NOT grow queue past 64"
        );
        assert!(
            evs2.iter()
                .any(|e| matches!(e, AndroidEvent::AudioErrorCode { code, .. } if code == "io")),
            "Evicting sole audio payload must enqueue synthetic AudioErrorCode"
        );
    }
}
