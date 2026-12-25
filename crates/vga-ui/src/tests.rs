//! Comprehensive host-side unit tests for `vga-ui`:
//! - Pure-Rust `ShortcutRouter` (Escape cascade, mandatory onboarding lock, F1/Ctrl+E, Android scale guard)
//! - Granular `ChartCache` invalidation (`goal_mode` invalidates only radar; `narrow_charts` preserves radar/vowel/vtl)
//! - Both `UiPlatformProfile::{Desktop, Android}` string catalogs & nonbinary+VTL take models
//! - Headless Slint software-renderer `StudioController<MockHost>` integration tests (dirty sync,
//!   takes, playback/seek, exports, Android mic mode, live capture, and idle timer gating).

use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, PhysicalSize, Rgb8Pixel};
use vga_app::prefs::AppPrefs;
use vga_app::session::{SessionTake, TakeRing};
use vga_app::LIVE_SR;
use vga_core::{analyze_audio, prepare_audio_from_pcm, VgaResult};

use crate::chart_cache::{ChartCache, CommonChartKey};
use crate::controller::{bind_ui_callbacks, is_supported_native_header, StudioController};
use crate::host::{ExportKind, HostEvent, MockHost, PlatformHost};
use crate::shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
use crate::ui_model::{build_takes_model, build_ui_strings, UiPlatformProfile};
use crate::{AppActions, AppWindow, LayoutState, ModalState, PrefsState, ResultState};

#[test]
fn test_native_fd_magic_header_probe() {
    // Accepted native formats (WAV, RF64, FLAC, Ogg/Vorbis, Ogg/FLAC, ID3v2, raw MP3)
    assert!(is_supported_native_header(b"RIFF\x24\x00\x00\x00WAVEfmt "));
    assert!(is_supported_native_header(b"RF64\xff\xff\xff\xffWAVEds64"));
    assert!(is_supported_native_header(b"fLaC\x00\x00\x00\x22"));

    // Valid Ogg page-0 BOS headers: Vorbis (\x01vorbis) and Ogg-FLAC (\x7fFLAC) accepted; Opus rejected
    let make_ogg_bos = |payload: &[u8]| -> Vec<u8> {
        let mut v = vec![0u8; 27];
        v[0..4].copy_from_slice(b"OggS");
        v[4] = 0; // version
        v[5] = 0x02; // BOS
        v[26] = 1; // 1 segment
        v.push(payload.len() as u8);
        v.extend_from_slice(payload);
        v
    };
    assert!(is_supported_native_header(&make_ogg_bos(b"\x01vorbis\x00\x00\x00\x00")));
    assert!(is_supported_native_header(&make_ogg_bos(b"\x7fFLAC\x01\x00\x00\x00")));
    assert!(!is_supported_native_header(&make_ogg_bos(b"OpusHead\x01\x01\x38\x01")));
    assert!(!is_supported_native_header(b"OggS\x00\x02\x00\x00")); // truncated Ogg header -> fallback

    assert!(is_supported_native_header(b"ID3\x03\x00\x00\x00\x00\x01\x00"));
    assert!(is_supported_native_header(&[0xFF, 0xFB, 0x90, 0x00, 0x00]));

    // Rejected unsupported containers (must trigger fast MediaCodec fallback without 128 MB slurp)
    assert!(!is_supported_native_header(b"\x00\x00\x00\x18ftypM4A \x00\x00\x00\x00"));
    // Even if an MP4 header happens to contain raw MP3-like sync bytes later in the 64-byte probe!
    let mut mp4_with_sync = b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00".to_vec();
    mp4_with_sync.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
    assert!(!is_supported_native_header(&mp4_with_sync));
    assert!(!is_supported_native_header(&[0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42]));
    assert!(!is_supported_native_header(b"FORM\x00\x00\x01\x00AIFFCOMM"));
    assert!(!is_supported_native_header(b"RIFF\x24\x00\x00\x00AVI LIST"));
    assert!(!is_supported_native_header(&[0xFF, 0xF1, 0x50, 0x80, 0x02, 0x1F, 0xFC])); // ADTS AAC
    assert!(!is_supported_native_header(b"#!AMR\n\x00\x00"));
    assert!(!is_supported_native_header(b""));
}

fn sample_result(f0_base: f64, name: &str) -> Arc<VgaResult> {
    let sr = 44100u32;
    let dur = 2.0;
    let n = (sr as f64 * dur) as usize;
    let mut pcm = vec![0.0f32; n];
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        let f0 = f0_base + 10.0 * (2.0 * PI * 0.7 * t).sin();
        *s = (0.30 * (2.0 * PI * f0 * t).sin()
            + 0.15 * (2.0 * PI * 2.0 * f0 * t).sin()
            + 0.08 * (2.0 * PI * 3.0 * f0 * t).sin()) as f32;
    }
    let ad = prepare_audio_from_pcm(&pcm, sr, 1, sr * 16, dur, "wav", "pcm_s16le").unwrap();
    Arc::new(analyze_audio(&ad, name, name, 1.0).unwrap())
}

#[test]
fn test_shortcut_router_full_matrix() {
    // 1. Analyzing blocks everything
    let analyzing = ShortcutContext {
        is_analyzing: true,
        show_help: true,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&analyzing, "escape", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&analyzing, "f1", false), ShortcutAction::None);

    // 2. Mandatory onboarding blocks non-escape shortcuts and cannot be Esc-closed
    let mandatory_onb = ShortcutContext {
        show_onboarding: true,
        identity_confirmed: false,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&mandatory_onb, "escape", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&mandatory_onb, "f1", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&mandatory_onb, "o", true), ShortcutAction::None);

    // 3. Confirmed onboarding closes on Escape; nested lang popover closes first
    let mut onb_lang = ShortcutContext {
        show_onboarding: true,
        show_onboarding_lang_menu: true,
        identity_confirmed: true,
        ..Default::default()
    };
    assert_eq!(
        route_shortcut(&onb_lang, "escape", false),
        ShortcutAction::CloseOnboardingLangMenu
    );
    onb_lang.show_onboarding_lang_menu = false;
    assert_eq!(
        route_shortcut(&onb_lang, "escape", false),
        ShortcutAction::CloseOnboarding
    );

    // 4. F1 toggles Help even with Settings open; Ctrl+E toggles Export
    let settings = ShortcutContext {
        show_settings: true,
        can_export: true,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&settings, "f1", false), ShortcutAction::ToggleHelp);
    assert_eq!(route_shortcut(&settings, "e", true), ShortcutAction::None);

    let mut res_ctx = ShortcutContext {
        mode: 1,
        has_result: true,
        can_export: true,
        has_desktop_hw: true,
        identity_confirmed: true,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&res_ctx, "e", true), ShortcutAction::ToggleExportMenu);
    assert_eq!(route_shortcut(&res_ctx, "space", false), ShortcutAction::PlayToggle);
    assert_eq!(route_shortcut(&res_ctx, "right", false), ShortcutAction::SeekRelative(2.0));
    assert_eq!(route_shortcut(&res_ctx, "left", true), ShortcutAction::SeekRelative(-5.0));
    assert_eq!(route_shortcut(&res_ctx, "[", false), ShortcutAction::PrevTake);
    assert_eq!(route_shortcut(&res_ctx, "]", false), ShortcutAction::NextTake);
    assert_eq!(route_shortcut(&res_ctx, "3", false), ShortcutAction::SelectTab(2));
    assert_eq!(route_shortcut(&res_ctx, "+", true), ShortcutAction::StepScale(1));
    assert_eq!(route_shortcut(&res_ctx, "0", true), ShortcutAction::StepScale(0));

    // 5. Android hardware keyboard gets playback/tab/nav shortcuts, but NOT desktop scale shortcuts
    res_ctx.has_desktop_hw = false;
    assert_eq!(route_shortcut(&res_ctx, "+", true), ShortcutAction::None);
    assert_eq!(route_shortcut(&res_ctx, "space", false), ShortcutAction::PlayToggle);
    assert_eq!(route_shortcut(&res_ctx, "2", false), ShortcutAction::SelectTab(1));
}

#[test]
fn test_granular_chart_cache_invalidation() {
    let res = sample_result(212.0, "cache_test.wav");
    let mut cache = ChartCache::default();
    let k1 = CommonChartKey {
        res_gen: 1,
        dark: true,
        li: 0,
        scale_bits: 100,
    };

    // Populate all 6 charts -> 6 builds
    let _ = cache.scrubber(k1, false, &res, 1.0, 2.0);
    let _ = cache.radar(k1, 1, &res, "female", "en", 1.0);
    let _ = cache.timeline(k1, false, &res, "en", 1.0, 2.0);
    let _ = cache.hist(k1, false, &res, "en", 1.0);
    let _ = cache.vowel(k1, &res, "en", 1.0);
    let _ = cache.vtl(k1, &res, "en", 1.0);
    assert_eq!(cache.builds_count, 6);

    // Changing goal_mode (1 -> 2) MUST rebuild ONLY radar (not the other 5 charts!)
    let _ = cache.scrubber(k1, false, &res, 1.0, 2.0);
    let _ = cache.radar(k1, 2, &res, "male", "en", 1.0);
    let _ = cache.timeline(k1, false, &res, "en", 1.0, 2.0);
    let _ = cache.hist(k1, false, &res, "en", 1.0);
    let _ = cache.vowel(k1, &res, "en", 1.0);
    let _ = cache.vtl(k1, &res, "en", 1.0);
    assert_eq!(cache.builds_count, 7);

    // Toggling narrow_charts (false -> true) MUST rebuild ONLY scrubber, timeline, hist (3 builds),
    // preserving radar, vowel, and vtl!
    let _ = cache.scrubber(k1, true, &res, 1.0, 2.0);
    let _ = cache.radar(k1, 2, &res, "male", "en", 1.0);
    let _ = cache.timeline(k1, true, &res, "en", 1.0, 2.0);
    let _ = cache.hist(k1, true, &res, "en", 1.0);
    let _ = cache.vowel(k1, &res, "en", 1.0);
    let _ = cache.vtl(k1, &res, "en", 1.0);
    assert_eq!(cache.builds_count, 10);
}

#[test]
fn test_ui_model_profiles_and_nonbinary_vtl_takes() {
    let desk_s = build_ui_strings("en", UiPlatformProfile::Desktop);
    let and_s = build_ui_strings("en", UiPlatformProfile::Android);
    assert_ne!(desk_s.welcome_desc, and_s.welcome_desc);
    assert_ne!(desk_s.click_timeline_hint, and_s.click_timeline_hint);
    assert!(!and_s.mic_mode_filter.is_empty());
    assert!(!and_s.mic_mode_raw.is_empty());
    assert!(!and_s.mic_mode_hint_filter.is_empty());
    assert!(!and_s.mic_mode_hint_raw.is_empty());

    let mut ring = TakeRing::default();
    let r1 = sample_result(195.0, "take1.wav");
    let r2 = sample_result(215.0, "take2.wav");
    for r in [r1, r2] {
        ring.push_take(SessionTake {
            res: r,
            proc_ms: 12.0,
            analysis_date: "2026-12-25 00:00:00".into(),
            analysis_stamp: "20261225_000000".into(),
            cached_audio: None,
            pcm_raw: None,
            pcm_boost: None,
            sr: LIVE_SR,
        });
    }
    let nb_takes = build_takes_model(&ring, "nonbinary");
    assert_eq!(nb_takes.row_count(), 2);
    let row1 = nb_takes.row_data(1).unwrap();
    assert!(row1.selected);
    assert!(
        row1.subtitle.contains("% F") && row1.subtitle.contains("Δ "),
        "Expected nonbinary take subtitle with % F and delta, got: {}",
        row1.subtitle
    );
}

/// Ensures Slint's global software platform is installed at most once per test binary process.
fn init_test_platform() -> Rc<MinimalSoftwareWindow> {
    struct TestPlatform(Rc<MinimalSoftwareWindow>);
    impl Platform for TestPlatform {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    // MinimalSoftwareWindow is !Send, so use a thread_local + OnceLock guard on the single UI thread
    static INSTALLED: OnceLock<()> = OnceLock::new();
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    if INSTALLED.set(()).is_ok() {
        let _ = slint::platform::set_platform(Box::new(TestPlatform(win.clone())));
    }
    win
}

#[test]
fn test_studio_controller_end_to_end_with_mock_host_and_software_render() {
    let win = init_test_platform();
    win.set_size(PhysicalSize::new(1220, 880));
    let ui = AppWindow::new().expect("AppWindow::new failed");

    let host = MockHost::new(UiPlatformProfile::Desktop);
    let prefs = AppPrefs {
        identity: "female".into(),
        identity_confirmed: true,
        expl: "combined".into(),
        ..AppPrefs::default()
    };
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // Initial sync populated strings exactly once
    assert_eq!(ctrl.borrow().strings_sync_count, 1);

    // Toggling Auto-Boost MUST NOT rebuild 150 i18n strings!
    ui.global::<AppActions>().invoke_toggle_boost();
    assert_eq!(ctrl.borrow().strings_sync_count, 1);
    assert!(!ui.global::<PrefsState>().get_auto_boost());

    // Switching language to Japanese rebuilds strings once more
    ui.global::<AppActions>().invoke_set_lang(9); // "ja"
    assert_eq!(ctrl.borrow().strings_sync_count, 2);
    assert_eq!(ui.global::<crate::I18n>().get_lang_code_upper(), "JA");
    ui.global::<AppActions>().invoke_set_lang(0); // back to "en"

    // Inject two takes & verify result state + idle timer gating + exports
    let r1 = sample_result(195.0, "take1.wav");
    let r2 = sample_result(215.0, "take2.wav");
    {
        let mut c = ctrl.borrow_mut();
        for r in [r1, Arc::clone(&r2)] {
            c.take_ring.push_take(SessionTake {
                res: r,
                proc_ms: 11.5,
                analysis_date: "2026-12-25 03:00:00".into(),
                analysis_stamp: "20261225_030000".into(),
                cached_audio: None,
                pcm_raw: Some(Arc::new(vec![1200i16; 44100])),
                pcm_boost: Some(Arc::new(vec![4800i16; 44100])),
                sr: LIVE_SR,
            });
        }
        c.set_result_arc(r2);
        c.pcm_raw = Some(Arc::new(vec![1200i16; 44100]));
        c.pcm_boost = Some(Arc::new(vec![4800i16; 44100]));
        c.mode = 1;
        c.active_tab = 0;
        c.anim_result_t = 1.0;
        c.toast_until = None;
        c.sync_all_to_ui(&ui);
    }

    // Idle on static Result tab -> 20ms timer not needed!
    assert!(!ctrl.borrow().needs_20ms_timer(&ui));
    assert!(ui.global::<ResultState>().get_show_takes_strip());

    // Viewport resize across narrow threshold MUST wake needs_20ms_timer even while idle!
    win.set_size(PhysicalSize::new(500, 844));
    assert!(ctrl.borrow().needs_20ms_timer(&ui));
    ctrl.borrow_mut().tick_20ms(&ui);
    assert!(!ctrl.borrow().needs_20ms_timer(&ui));
    win.set_size(PhysicalSize::new(1220, 880));
    ctrl.borrow_mut().tick_20ms(&ui);
    assert!(!ctrl.borrow().needs_20ms_timer(&ui));

    // Start playback -> 20ms timer IS needed; stop -> back to idle
    ui.global::<AppActions>().invoke_play_toggle();
    assert!(ctrl.borrow().is_playing_effective());
    assert!(ctrl.borrow().needs_20ms_timer(&ui));
    ui.global::<AppActions>().invoke_play_toggle();
    assert!(!ctrl.borrow().is_playing_effective());

    // Exports dispatch cleanly through PlatformHost
    ui.global::<AppActions>().invoke_export_wav();
    ui.global::<AppActions>().invoke_export_png();
    ui.global::<AppActions>().invoke_export_md();
    ui.global::<AppActions>().invoke_export_json();
    {
        let c = ctrl.borrow();
        assert_eq!(c.host.exports.len(), 4);
        assert_eq!(c.host.exports[0].kind, ExportKind::Wav);
        assert_eq!(c.host.exports[1].kind, ExportKind::Png);
        assert_eq!(c.host.exports[2].kind, ExportKind::Markdown);
        assert_eq!(c.host.exports[3].kind, ExportKind::Json);
    }

    // Onboarding goal pick emits confirmation toast (fixes Android drift bug #4)
    ui.global::<ModalState>().set_show_onboarding(true);
    ui.global::<AppActions>().invoke_pick_onboarding("nonbinary".into());
    assert!(!ui.global::<ModalState>().get_show_onboarding());
    assert!(!ui.get_toast_msg().is_empty());

    // HostEvent::BackPressed dismisses toast first
    ctrl.borrow_mut().host.queued_events.push(HostEvent::BackPressed);
    ctrl.borrow_mut().tick_20ms(&ui);
    assert!(ui.get_toast_msg().is_empty());

    // Software render check: renders non-blank desktop & mobile frames with zero panic
    slint::platform::update_timers_and_animations();
    let mut fb = vec![Rgb8Pixel::new(0, 0, 0); 1220 * 880];
    win.draw_if_needed(|r| {
        r.render(&mut fb, 1220);
    });
    assert!(fb.iter().filter(|p| p.r > 20 || p.g > 20 || p.b > 20).count() > 10_000);

    // Switch to Android narrow viewport (390x844) & verify LayoutState.narrow-charts updates cleanly
    ui.global::<LayoutState>().set_is_android(true);
    ui.global::<LayoutState>().set_has_desktop_hw(false);
    win.set_size(PhysicalSize::new(390, 844));
    ctrl.borrow_mut().sync_all_to_ui(&ui);
    assert!(ui.global::<LayoutState>().get_narrow_charts());
    assert!(ui.global::<LayoutState>().get_mobile_layout());
    ui.global::<AppActions>().invoke_set_android_mic_mode(1);
    assert_eq!(ctrl.borrow().prefs.android_mic_mode, 1);
    assert_eq!(ui.global::<PrefsState>().get_android_mic_mode(), 1);

    // Live <1024 sample guard in tick_100ms + short-recording export re-enable
    ui.global::<AppActions>().invoke_start_live();
    assert!(ctrl.borrow().is_capturing_effective());
    ctrl.borrow().host.capture_shared().push_block(&[0.1f32; 512], LIVE_SR);
    ctrl.borrow_mut().tick_100ms(&ui);
    assert!(
        ctrl.borrow().live_hist.is_empty(),
        "tick_100ms must skip evaluation when < 1024 samples are buffered"
    );
    ctrl.borrow().host.capture_shared().push_block(&[0.1f32; 1024], LIVE_SR);
    ctrl.borrow_mut().tick_100ms(&ui);
    assert_eq!(ctrl.borrow().live_hist.len(), 1);
    ui.global::<AppActions>().invoke_stop_live();
    assert!(!ctrl.borrow().is_capturing_effective());
    assert!(
        ui.global::<ResultState>().get_can_export(),
        "short live recording must re-sync PREFS so Export re-enables"
    );
    // Return to result view before testing Android URI/FD pipeline
    ui.global::<AppActions>().invoke_cancel_live();
    assert_eq!(ctrl.borrow().mode, 1);

    // Android P0/P1 two-phase URI pipeline:
    // StartUriLoad -> BackPressed ignored while analyzing -> AnalyzeNativeFd (MP4 header -> MediaCodec fallback)
    // -> short PCM clears analyzing -> valid PCM succeeds -> valid WAV OwnedFd succeeds
    let wait_worker = |ctrl: &Rc<RefCell<StudioController<MockHost>>>, ui: &AppWindow| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while ctrl.borrow().worker_rx.is_some() && std::time::Instant::now() < deadline {
            ctrl.borrow_mut().poll_worker(ui);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(ctrl.borrow().worker_rx.is_none(), "worker timed out");
    };

    {
        let mut c = ctrl.borrow_mut();
        c.host
            .queued_events
            .push(HostEvent::StartUriLoad("content://test/voice.m4a".into()));
        c.host.queued_events.push(HostEvent::BackPressed);
        c.tick_20ms(&ui);
        assert!(c.analyzing);
        assert_eq!(c.pending_uri.as_deref(), Some("content://test/voice.m4a"));
        assert_eq!(c.host.uri_load_requests, vec!["content://test/voice.m4a"]);
        assert_eq!(
            c.host.unhandled_backs, 0,
            "BackPressed during analysis must not exit/background the app"
        );
    }

    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::io::OwnedFd;

        // 1. MP4 header FD -> rejected in 64-byte probe -> triggers MediaCodec fallback without deadlock
        let mp4_path = std::env::temp_dir().join(format!("vga_ui_test_mp4_{}.m4a", std::process::id()));
        {
            let mut f = std::fs::File::create(&mp4_path).unwrap();
            f.write_all(b"\x00\x00\x00\x18ftypM4A \x00\x00\x00\x00isomM4A ").unwrap();
        }
        let mp4_fd: OwnedFd = std::fs::File::open(&mp4_path).unwrap().into();
        let _ = std::fs::remove_file(&mp4_path);
        ctrl.borrow_mut().host.queued_events.push(HostEvent::AnalyzeNativeFd {
            filename: "voice.m4a".into(),
            uri: "content://test/voice.m4a".into(),
            fd: mp4_fd,
            offset: 0,
            length: u64::MAX,
        });
        ctrl.borrow_mut().tick_20ms(&ui);
        wait_worker(&ctrl, &ui);
        {
            let c = ctrl.borrow();
            assert_eq!(c.host.mediacodec_requests, vec!["content://test/voice.m4a"]);
            assert!(c.analyzing, "spinner must remain active while MediaCodec decodes");
        }

        // 2. Short MediaCodec PCM (< 1024) must clear analyzing cleanly (no stuck spinner!)
        ctrl.borrow_mut().host.queued_events.push(HostEvent::AnalyzeDecodedPcm {
            filename: "voice.m4a".into(),
            pcm: vec![0.0; 128],
            sr: LIVE_SR,
            ch: 1,
            bit_rate: 128_000,
            total_dur_s: 0.01,
            fmt_name: "m4a".into(),
            codec_name: "aac".into(),
        });
        ctrl.borrow_mut().tick_20ms(&ui);
        assert!(!ctrl.borrow().analyzing);
        assert!(ctrl.borrow().pending_uri.is_none());

        // 3. Valid WAV via StartUriLoad -> AnalyzeNativeFd completes end-to-end
        let n = (LIVE_SR as f64 * 1.5) as usize;
        let pcm16: Vec<i16> = (0..n)
            .map(|i| {
                let t = i as f64 / LIVE_SR as f64;
                let s = 0.30 * (2.0 * PI * 210.0 * t).sin() + 0.14 * (2.0 * PI * 420.0 * t).sin();
                (s * 32767.0) as i16
            })
            .collect();
        let wav_bytes = vga_core::encode_wav_pcm16_mem(&pcm16, LIVE_SR).unwrap();
        let wav_len = wav_bytes.len() as u64;
        let wav_path = std::env::temp_dir().join(format!("vga_ui_test_wav_{}.wav", std::process::id()));
        std::fs::write(&wav_path, &wav_bytes).unwrap();
        let wav_fd: OwnedFd = std::fs::File::open(&wav_path).unwrap().into();
        let _ = std::fs::remove_file(&wav_path);

        ctrl.borrow_mut()
            .host
            .queued_events
            .push(HostEvent::StartUriLoad("content://test/good.wav".into()));
        ctrl.borrow_mut().tick_20ms(&ui);
        assert!(ctrl.borrow().analyzing);

        ctrl.borrow_mut().host.queued_events.push(HostEvent::AnalyzeNativeFd {
            filename: "good.wav".into(),
            uri: "content://test/good.wav".into(),
            fd: wav_fd,
            offset: 0,
            length: wav_len,
        });
        ctrl.borrow_mut().tick_20ms(&ui);
        wait_worker(&ctrl, &ui);
        {
            let c = ctrl.borrow();
            assert!(!c.analyzing);
            assert!(c.pending_uri.is_none());
            assert_eq!(c.cached_name, "good.wav");
            assert_eq!(c.result.as_ref().unwrap().filename, "good.wav");
        }
    }
}
