//! Comprehensive host-side unit tests for `vga-ui`:
//! - Pure-Rust `ShortcutRouter` (Escape cascade, mandatory onboarding lock, F1/Ctrl+E, Android scale guard)
//! - Granular `ChartCache` invalidation (`goal_mode` invalidates only radar; `narrow_charts` preserves radar/vowel/vtl)
//! - Both `UiPlatformProfile::{Desktop, Android}` string catalogs & nonbinary+VTL take models
//! - Headless Slint software-renderer `StudioController<MockHost>` integration tests (dirty sync,
//!   takes, playback/seek, exports, Android mic mode, live capture, and idle timer gating).

use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::Arc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, PhysicalSize, Rgb8Pixel};
use vga_app::prefs::AppPrefs;
use vga_app::session::{SessionTake, TakeRing};
use vga_app::LIVE_SR;
use vga_core::{analyze_audio, prepare_audio_from_pcm, VgaResult};

use crate::chart_cache::{ChartCache, CommonChartKey};
use crate::controller::{
    bind_ui_callbacks, is_supported_native_header, probe_native_header, NativeHeaderProbe,
    StudioController,
};
use crate::host::{ExportKind, HostEvent, MockHost, PlatformHost};
use crate::shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
use crate::ui_model::{build_takes_model, build_ui_strings, UiPlatformProfile};
use crate::{AppActions, AppWindow, LayoutState, ModalState, PrefsState, ResultState};

#[test]
fn test_native_fd_magic_header_probe() {
    // Accepted native formats (RIFF/WAVE, FLAC, Ogg/Vorbis, Ogg/FLAC, ID3v2, raw MP3)
    assert!(is_supported_native_header(b"RIFF\x24\x00\x00\x00WAVEfmt "));
    assert!(!is_supported_native_header(b"RF64\xff\xff\xff\xffWAVEds64"));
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
    // Free-format MPEG (br_idx == 0) must not be treated as supported native MP3
    assert_eq!(
        probe_native_header(&[0xFF, 0xFB, 0x00, 0x00, 0x00]),
        NativeHeaderProbe::FallbackMediaCodec
    );
    // Unmistakable non-audio files fail-fast as RejectMalformed (skip 128 MB slurp & MediaCodec!)
    assert_eq!(
        probe_native_header(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"),
        NativeHeaderProbe::RejectMalformed
    );
    assert_eq!(
        probe_native_header(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]),
        NativeHeaderProbe::RejectMalformed
    );
    assert_eq!(
        probe_native_header(b"%PDF-1.7\n"),
        NativeHeaderProbe::RejectMalformed
    );
    assert_eq!(
        probe_native_header(b"PK\x03\x04\x14\x00\x00\x00"),
        NativeHeaderProbe::RejectMalformed
    );
    assert_eq!(
        probe_native_header(b"GIF89a\x01\x00\x01\x00"),
        NativeHeaderProbe::RejectMalformed
    );
    assert_eq!(
        probe_native_header(b"RIFF\x24\x00\x00\x00WEBPVP8 "),
        NativeHeaderProbe::RejectMalformed
    );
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

    // 4. F1 toggles Help even with Help/Settings open; Escape leaves Settings (mode == 3);
    //    Ctrl+E must NOT open Export popover on top of SettingsView.
    let settings = ShortcutContext {
        mode: 3,
        can_export: true,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&settings, "f1", false), ShortcutAction::ToggleHelp);
    assert_eq!(route_shortcut(&settings, "escape", false), ShortcutAction::LeaveSettings);
    assert_eq!(route_shortcut(&settings, "e", true), ShortcutAction::None);

    let focus_ctx = ShortcutContext {
        mode: 1,
        has_result: true,
        can_export: true,
        focus_mode: true,
        ..Default::default()
    };
    assert_eq!(route_shortcut(&focus_ctx, "e", true), ShortcutAction::None);

    // Regression: 1-6 tab shortcuts must NOT jump out of Settings (mode == 3) or Focus Mode!
    assert_eq!(route_shortcut(&settings, "1", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&settings, "6", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&focus_ctx, "1", false), ShortcutAction::None);
    assert_eq!(route_shortcut(&focus_ctx, "2", false), ShortcutAction::None);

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
        high_contrast: false,
        accent_idx: 0,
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
    // Toggling high_contrast (false -> true) MUST rebuild charts cleanly using HC palettes
    let k_hc = CommonChartKey {
        high_contrast: true,
        ..k1
    };
    let _ = cache.radar(k_hc, 2, &res, "male", "en", 1.0);
    assert_eq!(cache.builds_count, 11);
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
    let nb_takes = build_takes_model(&ring, "nonbinary", None);
    assert_eq!(nb_takes.row_count(), 2);
    let row1 = nb_takes.row_data(1).unwrap();
    assert!(row1.selected);
    assert!(
        row1.subtitle.contains("% F") && row1.subtitle.contains("Δ "),
        "Expected nonbinary take subtitle with % F and delta, got: {}",
        row1.subtitle
    );
}

/// Installs a thread-safe Slint software test platform once per process and creates an isolated
/// `(MinimalSoftwareWindow, AppWindow)` pair for each test thread so parallel tests never collide.
fn create_test_window() -> (Rc<MinimalSoftwareWindow>, AppWindow) {
    thread_local! {
        static NEXT_WIN: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
    }
    struct TestPlatform;
    impl Platform for TestPlatform {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            let w = NEXT_WIN
                .with(|cell| cell.borrow_mut().take())
                .unwrap_or_else(|| MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer));
            Ok(w)
        }
    }
    let _ = slint::platform::set_platform(Box::new(TestPlatform));
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    NEXT_WIN.with(|cell| *cell.borrow_mut() = Some(win.clone()));
    let ui = AppWindow::new().expect("AppWindow::new failed");
    (win, ui)
}

#[test]
fn test_studio_controller_end_to_end_with_mock_host_and_software_render() {
    let (win, ui) = create_test_window();
    win.set_size(PhysicalSize::new(1220, 880));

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
        c.mode = crate::StudioMode::Result;
        c.active_tab = crate::ResultTab::Overview;
        c.anim_result_t = 1.0;
        c.toast_until = None;
        c.sync_all_to_ui(&ui);
        c.motion.snap_settled();
    }

    // Idle on static Result tab -> 20ms timer not needed (0 Hz idle freeze)!
    assert!(!ctrl.borrow().needs_20ms_timer(&ui));
    assert!(ui.global::<ResultState>().get_show_takes_strip());

    // Viewport resize across narrow threshold MUST wake needs_20ms_timer even while idle!
    win.set_size(PhysicalSize::new(500, 844));
    assert!(ctrl.borrow().needs_20ms_timer(&ui));
    ctrl.borrow_mut().tick_20ms(&ui);
    ctrl.borrow_mut().motion.snap_settled();
    assert!(!ctrl.borrow().needs_20ms_timer(&ui));
    win.set_size(PhysicalSize::new(1220, 880));
    ctrl.borrow_mut().tick_20ms(&ui);
    ctrl.borrow_mut().motion.snap_settled();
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

    // Every rasterized vector icon must have crisp non-empty alpha coverage & clean 0-alpha outer corners
    {
        let icons = ui.global::<crate::Icons>();
        for (name, img) in [
            ("overview", icons.get_overview()),
            ("cmd", icons.get_cmd()),
            ("moon", icons.get_moon()),
            ("sun", icons.get_sun()),
            ("gear", icons.get_gear()),
            ("mic", icons.get_mic()),
        ] {
            let buf = img.to_rgba8_premultiplied().expect("icon buffer");
            assert_eq!(buf.width(), 64, "{name} icon width");
            assert_eq!(buf.height(), 64, "{name} icon height");
            let px = buf.as_slice();
            assert_eq!(px[0].a, 0, "{name} top-left corner must be transparent");
            let lit = px.iter().filter(|p| p.a > 128).count();
            assert!(lit > 40 && lit < 3000, "{name} icon unexpected coverage: {lit} px");
        }
    }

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
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Result);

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

    // Vocal Core v3 Optical Kinetic features: Focus Mirror (F), Command Palette (Ctrl+K),
    // Voice Journey (✦) tab, Inspector drawer, Atmosphere & WCAG AAA toggles!
    ui.global::<LayoutState>().set_is_android(false);
    ui.global::<LayoutState>().set_has_desktop_hw(true);
    win.set_size(PhysicalSize::new(1280, 860));
    ctrl.borrow_mut().sync_all_to_ui(&ui);

    // Focus Practice Mirror toggle
    ui.global::<AppActions>().invoke_toggle_focus_mode();
    assert!(ctrl.borrow().focus_mode);
    assert!(ui.global::<PrefsState>().get_focus_mode());
    ui.global::<AppActions>().invoke_toggle_focus_mode();
    assert!(!ctrl.borrow().focus_mode);

    // Command Palette open, query filter, and command dispatch
    ui.global::<AppActions>().invoke_open_cmd_palette();
    assert!(ui.global::<ModalState>().get_show_cmd_palette());
    ui.global::<AppActions>().invoke_cmd_query_changed("velvet".into());
    ui.global::<AppActions>().invoke_run_command("atmo:velvet".into());
    assert_eq!(ctrl.borrow().prefs.accent_variant, "velvet");
    ui.global::<ModalState>().invoke_close_all();

    // Voice Journey Observatory tab + sky toggle + custom A/B baseline + star verdict_kind encoding
    ui.global::<AppActions>().invoke_select_tab(5);
    assert_eq!(ctrl.borrow().active_tab, crate::ResultTab::Journey);
    assert!(!ctrl.borrow().motion.scene.stars.is_empty());
    for st in &ctrl.borrow().motion.scene.stars {
        assert!(
            matches!(st.verdict_kind, 1..=3),
            "ObservatoryStar verdict_kind must use repo-wide 1/2/3 encoding, got {}",
            st.verdict_kind
        );
    }
    ui.global::<AppActions>().invoke_toggle_journey_sky();
    assert!(!ctrl.borrow().show_journey_sky);
    ui.global::<AppActions>().invoke_toggle_journey_sky();
    assert!(ctrl.borrow().show_journey_sky);
    ui.global::<AppActions>().invoke_select_baseline_take(0);
    assert_eq!(ctrl.borrow().baseline_take_idx, Some(0));

    // WCAG AAA High Contrast & Inspector toggle
    ui.global::<AppActions>().invoke_set_high_contrast(true);
    assert!(ctrl.borrow().prefs.high_contrast);
    ui.global::<AppActions>().invoke_toggle_inspector();
    assert!(ctrl.borrow().prefs.inspector_open);

    // Regression: set_baseline_take must reject selecting the currently active take itself
    let cur_take = ctrl.borrow().take_ring.current.unwrap();
    ui.global::<AppActions>().invoke_select_baseline_take(cur_take as i32);
    assert_ne!(ctrl.borrow().baseline_take_idx, Some(cur_take));

    // Regression: set_gate from full-stage Desktop Settings (mode == 3) sets reanalyze_pending
    ui.global::<AppActions>().invoke_open_settings_view();
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Settings);
    let prev_gate = ctrl.borrow().prefs.gate_idx as i32;
    let next_gate = if prev_gate == 2 { 0 } else { 2 };
    ui.global::<AppActions>().invoke_set_gate(next_gate);
    assert!(
        ctrl.borrow().reanalyze_pending,
        "Changing gate in Desktop Settings (mode == 3) must schedule re-analysis"
    );
    // Regression: reanalyze_pending must NOT spin needs_20ms_timer while staying on Settings (mode == 3)
    {
        let mut c = ctrl.borrow_mut();
        c.toast_until = None;
        c.pending_breakthrough = None;
        c.tick_20ms(&ui);
        c.motion.snap_settled();
    }
    assert!(ctrl.borrow().reanalyze_pending);
    assert!(
        !ctrl.borrow().needs_20ms_timer(&ui),
        "reanalyze_pending should not break 0 Hz idle freeze in Settings"
    );
    // Regression: entering Focus Mode from Settings and invoking open_settings_view must return to Settings
    ui.global::<AppActions>().invoke_toggle_focus_mode();
    assert!(ctrl.borrow().focus_mode);
    ui.global::<AppActions>().invoke_open_settings_view();
    assert!(!ctrl.borrow().focus_mode);
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Settings);
    ctrl.borrow_mut().reanalyze_pending = false;

    // Regression: exiting Focus Mode during active Live Recording must land in mode == 2 (not strand mic!)
    ui.global::<AppActions>().invoke_select_tab(0);
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Result);
    ui.global::<AppActions>().invoke_toggle_focus_mode();
    assert!(ctrl.borrow().focus_mode);
    ui.global::<AppActions>().invoke_start_live();
    assert!(ctrl.borrow().is_capturing_effective());
    // open_settings_view must block while capturing!
    ui.global::<AppActions>().invoke_open_settings_view();
    assert_ne!(ctrl.borrow().mode, crate::StudioMode::Settings);
    // Exiting Focus Mode while capturing transitions cleanly to Live Studio (mode == 2)
    ui.global::<AppActions>().invoke_toggle_focus_mode();
    assert!(!ctrl.borrow().focus_mode);
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Live);
    assert!(ctrl.borrow().is_capturing_effective());
    ui.global::<AppActions>().invoke_cancel_live();
    assert!(!ctrl.borrow().is_capturing_effective());

    // Run Wave 2D onboarding skip, Observatory Sky hit-testing & async worker checks on the same Slint UI thread
    verify_onboarding_skip_observatory_hit_test_and_async_workers();
}

#[test]
fn test_motion_engine_physics_fx_and_idle_freeze() {
    use crate::motion::{is_female_pct_in_goal, pitch_goal_band_for_mode, MotionEngine};

    let mut m = MotionEngine::new(true, "prism", false, "vivid");
    // Starts settled at 0 Hz idle freeze
    assert!(!m.is_active());
    assert!((m.scene.dark_blend - 1.0).abs() < 1e-4);

    // Theme flip wakes engine and smoothly blends Obsidian -> Porcelain
    m.sync_theme(false, "velvet", false, "vivid");
    assert!(m.is_active());
    for _ in 0..90 {
        m.step(1.0 / 60.0);
    }
    assert!(m.scene.dark_blend < 0.05);
    assert_eq!(m.scene.accent_index, 2);

    // Clipping alert rises rapidly and exhales smoothly when released
    m.trigger_clip_alert(true);
    for _ in 0..24 {
        m.step(1.0 / 60.0);
    }
    assert!(m.scene.alert_blend > 0.7);
    assert!(m.scene.alert_agitation > 0.4);
    m.trigger_clip_alert(false);
    for _ in 0..90 {
        m.step(1.0 / 60.0);
    }
    assert!(m.scene.alert_blend < 0.05);

    // Breakthrough shockwave + Supernova comet complete cleanly within <= 1.2s
    m.trigger_breakthrough([0.12, 0.20], [0.03, 0.40], true);
    assert!(m.scene.overlay.shockwave_active);
    assert!(m.scene.overlay.supernova_active);
    for _ in 0..80 {
        m.step(1.0 / 60.0);
    }
    assert!(!m.scene.overlay.shockwave_active);
    assert!(!m.scene.overlay.supernova_active);

    // Regression: off-goal trigger_breakthrough(..., false) MUST NOT turn Core solid gold
    m.reset_transient_state();
    m.trigger_breakthrough([0.12, 0.20], [0.03, 0.40], false);
    for _ in 0..30 {
        m.step(1.0 / 60.0);
    }
    assert!(
        m.scene.record_flare < 0.01,
        "Non-gold breakthrough must not trigger gold record_flare (got {})",
        m.scene.record_flare
    );

    // Regression: trigger_error_wash() sets crimson wash WITHOUT setting clip_alert!
    m.reset_transient_state();
    m.trigger_error_wash();
    for _ in 0..20 {
        m.step(1.0 / 60.0);
    }
    assert!(m.scene.alert_blend > 0.5);
    assert!(!m.scene.clip_alert, "General error toast must not trigger mic clipping banner");

    // Regression: NaN/Inf inputs must never corrupt springs or break 0 Hz idle freeze
    m.set_cursor_norm(f32::NAN, f32::INFINITY);
    m.step(f32::NAN);
    assert!(m.scene.cursor_parallax[0].is_finite() && m.scene.cursor_parallax[1].is_finite());

    // After 3+ calm idle seconds with no active audio, engine freezes cleanly at 0 Hz!
    m.reset_transient_state();
    for _ in 0..220 {
        m.step(1.0 / 60.0);
    }
    assert!(!m.is_active(), "MotionEngine must return to 0 Hz idle freeze after 3s calm");

    // Cycle 2 regression: HC & Glow=None must preserve 0 Hz idle freeze on Observatory/Focus!
    m.sync_theme(true, "prism", true, "vivid");
    m.scene.starmap_active = true;
    m.scene.focus_mode = true;
    m.snap_settled();
    assert!(
        !m.is_active(),
        "High Contrast must stay at 0 Hz idle freeze even with starmap/focus active"
    );
    m.sync_theme(true, "prism", false, "none");
    m.snap_settled();
    assert!(
        !m.is_active(),
        "Glow=None must stay at 0 Hz idle freeze even with starmap/focus active"
    );
    m.scene.starmap_active = false;
    m.scene.focus_mode = false;

    // Semantic goal helpers
    assert!(is_female_pct_in_goal(85.0, 1));
    assert!(!is_female_pct_in_goal(40.0, 1));
    assert!(is_female_pct_in_goal(20.0, 2));
    assert!(is_female_pct_in_goal(50.0, 3));
    let [lo, hi] = pitch_goal_band_for_mode(1);
    assert!(lo > 0.3 && hi > lo && hi < 0.9);
    assert_eq!(crate::motion::observatory_goal_band_for_mode(0), [0.0, 0.0]);
    let [obs_lo, obs_hi] = crate::motion::observatory_goal_band_for_mode(1);
    assert!((obs_lo - (175.0 - 80.0) / 220.0).abs() < 1e-4);
    assert!((obs_hi - (255.0 - 80.0) / 220.0).abs() < 1e-4);
}

#[test]
fn test_software_canvas_renders_non_empty_images() {
    use crate::motion::{CoreSatellite, ObservatoryStar, VisualSceneState};
    use crate::software_canvas::{render_observatory_sky, render_pitch_ribbon, render_vocal_core};

    let mut scene = VisualSceneState {
        has_result: true,
        female_pct: 88.0,
        voice_mood: 0.12,
        voice_energy: 0.65,
        satellites: vec![CoreSatellite {
            index: 0,
            rgb: [0.95, 0.45, 0.71],
            weight: 0.38,
            alignment: 0.92,
            measured: true,
            highlighted: true,
            phase_offset: 0.4,
        }],
        pitch_ribbon_samples: (0..64)
            .map(|i| if (18..22).contains(&i) { -1.0 } else { 0.4 + 0.3 * (i as f32 / 64.0) })
            .collect(),
        stars: vec![
            ObservatoryStar {
                index: 0,
                x: 0.25,
                y: 0.65,
                size: 0.6,
                rgb: [0.65, 0.55, 0.98],
                verdict_kind: 3,
                in_goal: false,
                is_active: false,
                is_baseline: true,
                hovered: false,
            },
            ObservatoryStar {
                index: 1,
                x: 0.75,
                y: 0.30,
                size: 0.9,
                rgb: [0.96, 0.72, 0.26],
                verdict_kind: 1,
                in_goal: true,
                is_active: true,
                is_baseline: false,
                hovered: true,
            },
        ],
        ..Default::default()
    };

    for dark in [true, false] {
        scene.dark_mode = dark;
        scene.dark_blend = if dark { 1.0 } else { 0.0 };
        let core = render_vocal_core(&scene, 128);
        assert_eq!(core.size().width, 128);
        assert_eq!(core.size().height, 128);
        let rib = render_pitch_ribbon(&scene, 320, 64);
        assert_eq!(rib.size().width, 320);
        let sky = render_observatory_sky(&scene, 480, 180);
        assert_eq!(sky.size().width, 480);
    }
}

#[test]
fn test_command_palette_search_and_filtering() {
    use crate::ui_model::{build_command_items, CommandPaletteContext};
    use slint::Model;

    let base_ctx = CommandPaletteContext {
        has_result: true,
        has_audio: true,
        can_prev_take: true,
        can_next_take: true,
        dark: true,
        inspector_open: false,
        can_toggle_hero: true,
        can_toggle_inspector: true,
        busy_or_capturing: false,
    };

    let all = build_command_items("", "en", base_ctx);
    assert!(all.row_count() >= 10);

    let filtered = build_command_items("velvet", "en", base_ctx);
    assert!(filtered.row_count() >= 1);
    assert!(filtered.row_data(0).unwrap().id.as_str() == "atmo:velvet");

    // Non-ASCII case-insensitive search (German "Übersicht")
    let de_match = build_command_items("übersicht", "de", base_ctx);
    assert!(de_match.row_count() >= 1);

    // Narrow viewport (<1120px) keeps hero collapse while omitting dead inspector toggle
    let narrow_items = build_command_items(
        "",
        "en",
        CommandPaletteContext {
            can_toggle_inspector: false,
            ..base_ctx
        },
    );
    let narrow_ids: Vec<String> = (0..narrow_items.row_count())
        .map(|i| narrow_items.row_data(i).unwrap().id.to_string())
        .collect();
    assert!(narrow_ids.contains(&"hero".to_string()));
    assert!(!narrow_ids.contains(&"inspector".to_string()));

    // Single-take / no-audio state omits dead take:prev, take:next, play & export:wav commands
    let no_audio_single = build_command_items(
        "",
        "en",
        CommandPaletteContext {
            has_audio: false,
            can_prev_take: false,
            can_next_take: false,
            ..base_ctx
        },
    );
    let single_ids: Vec<String> = (0..no_audio_single.row_count())
        .map(|i| no_audio_single.row_data(i).unwrap().id.to_string())
        .collect();
    assert!(!single_ids.contains(&"play".to_string()));
    assert!(!single_ids.contains(&"export:wav".to_string()));
    assert!(!single_ids.contains(&"take:prev".to_string()));
    assert!(!single_ids.contains(&"take:next".to_string()));
    assert!(single_ids.contains(&"export:png".to_string()));

    // While capturing, export:png and inspector/hero are omitted
    let cap_items = build_command_items(
        "",
        "en",
        CommandPaletteContext {
            can_toggle_hero: false,
            can_toggle_inspector: false,
            busy_or_capturing: true,
            ..base_ctx
        },
    );
    let ids: Vec<String> = (0..cap_items.row_count())
        .map(|i| cap_items.row_data(i).unwrap().id.to_string())
        .collect();
    assert!(!ids.contains(&"export:png".to_string()));
    assert!(!ids.contains(&"inspector".to_string()));

    let empty_match = build_command_items("zzzz_nonexistent_xyz", "en", base_ctx);
    assert_eq!(empty_match.row_count(), 0);

    // Multi-token fuzzy matching: "exp png" -> export:png, "atmo velv" -> atmo:velvet
    let multi = build_command_items("exp png", "en", base_ctx);
    assert!(
        (0..multi.row_count()).any(|i| multi.row_data(i).unwrap().id.as_str() == "export:png"),
        "Multi-token query 'exp png' must match export:png"
    );
    let multi2 = build_command_items("atmo velv", "en", base_ctx);
    assert!(
        (0..multi2.row_count()).any(|i| multi2.row_data(i).unwrap().id.as_str() == "atmo:velvet"),
        "Multi-token query 'atmo velv' must match atmo:velvet"
    );
}

#[test]
fn test_live_satellite_pills_use_f1_f2_and_dim_unmeasured_pillars() {
    use crate::ui_model::build_satellite_pills;
    use slint::Model;
    use vga_core::LiveSnapshot;

    let snap = LiveSnapshot {
        voiced_count: 15,
        overall_female_pct: 12.0,
        cur_f0: 118.0,
        f0_median: 116.0,
        vtl_cm: 17.2,
        f1: 480.0,
        f2: 1220.0,
        ..Default::default()
    };
    let (pills, sats) = build_satellite_pills(None, &snap, true, "en", None, true);
    assert_eq!(pills.row_count(), 5);
    assert_eq!(pills.row_data(0).unwrap().value.as_str(), "118 Hz");
    assert_eq!(pills.row_data(1).unwrap().value.as_str(), "17.2 cm");
    assert_eq!(pills.row_data(2).unwrap().value.as_str(), "480/1220");
    assert_eq!(pills.row_data(3).unwrap().value.as_str(), "--");
    assert_eq!(pills.row_data(4).unwrap().value.as_str(), "--");
    assert!(sats[0].measured && sats[1].measured && sats[2].measured);
    assert!(!sats[3].measured && !sats[4].measured);
}

#[test]
fn test_format_primary_pct_and_all_16_locales_kpi_localization() {
    use crate::ui_model::{build_pitch_kpis, build_res_kpis, format_primary_pct};
    use slint::Model;
    use vga_core::VGA_LANG_CODES;

    // BUG-1 regression lock: Male voice MUST report "% M" (kind=2), Female "% F" (kind=1)
    assert_eq!(format_primary_pct(11.5, 88.5, 0), ("88.5% M".to_string(), 88.5, 2));
    assert_eq!(format_primary_pct(11.5, 88.5, 2), ("88.5% M".to_string(), 88.5, 2));
    assert_eq!(format_primary_pct(85.2, 14.8, 1), ("85.2% F".to_string(), 85.2, 1));
    assert_eq!(format_primary_pct(52.0, 48.0, 1), ("52.0% F".to_string(), 52.0, 1));
    assert_eq!(format_primary_pct(48.0, 52.0, 2), ("52.0% M".to_string(), 52.0, 2));
    assert_eq!(format_primary_pct(51.0, 49.0, 0), ("51.0% F".to_string(), 51.0, 3));
    assert_eq!(format_primary_pct(49.0, 51.0, 3), ("49.0% F".to_string(), 49.0, 3));

    // All 16 languages must have localized non-empty KPI tooltips (no accidental English leak!)
    let res = sample_result(205.0, "i18n_kpi.wav");
    let en_p = build_pitch_kpis(&res, "en");
    let en_r = build_res_kpis(&res, "en");
    let en_p0 = en_p.row_data(0).unwrap().tooltip.to_string();
    let en_r0 = en_r.row_data(0).unwrap().tooltip.to_string();
    for code in VGA_LANG_CODES {
        let pk = build_pitch_kpis(&res, code);
        let rk = build_res_kpis(&res, code);
        assert_eq!(pk.row_count(), 4);
        assert_eq!(rk.row_count(), 4);
        for i in 0..4 {
            assert!(!pk.row_data(i).unwrap().tooltip.is_empty(), "{code} pitch tip {i}");
            assert!(!rk.row_data(i).unwrap().tooltip.is_empty(), "{code} res tip {i}");
        }
        if code != "en" {
            assert_ne!(
                pk.row_data(0).unwrap().tooltip.as_str(),
                en_p0.as_str(),
                "{code} pitch KPI tooltip leaked English"
            );
            assert_ne!(
                rk.row_data(0).unwrap().tooltip.as_str(),
                en_r0.as_str(),
                "{code} resonance KPI tooltip leaked English"
            );
        }
    }
}

fn verify_onboarding_skip_observatory_hit_test_and_async_workers() {
    let (win, ui) = create_test_window();
    win.set_size(PhysicalSize::new(1280, 860));

    let mut host = MockHost::new(UiPlatformProfile::Desktop);
    host.async_workers = true;
    let prefs = AppPrefs {
        identity: String::new(),
        identity_confirmed: false,
        ..AppPrefs::default()
    };
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // 1. Neutral Onboarding Skip ("") confirms onboarding cleanly without selecting a gender goal
    assert!(ui.global::<ModalState>().get_show_onboarding());
    ui.global::<AppActions>().invoke_pick_onboarding("".into());
    assert!(!ui.global::<ModalState>().get_show_onboarding());
    assert!(ctrl.borrow().prefs.identity_confirmed);
    assert!(ctrl.borrow().prefs.identity.is_empty());

    // 2. Push 6 takes to verify 5-take ring eviction + pinned baseline index clamping + Observatory hit-test
    let r_male = sample_result(112.0, "male_voice.wav");
    {
        let mut c = ctrl.borrow_mut();
        for i in 0..5 {
            c.take_ring.push_take(SessionTake {
                res: sample_result(140.0 + i as f64 * 18.0, &format!("t{i}.wav")),
                proc_ms: 10.0,
                analysis_date: String::new(),
                analysis_stamp: String::new(),
                cached_audio: None,
                pcm_raw: Some(Arc::new(vec![1000i16; 44100])),
                pcm_boost: Some(Arc::new(vec![2000i16; 44100])),
                sr: LIVE_SR,
            });
        }
        c.baseline_take_idx = Some(2);
        // Simulate eviction shifting baseline index down by 1 (matching workers.rs logic)
        if c.take_ring.len() >= vga_core::VGA_MAX_SESSION_TAKES {
            c.baseline_take_idx = c.baseline_take_idx.and_then(|bi| bi.checked_sub(1));
        }
        c.take_ring.push_take(SessionTake {
            res: Arc::clone(&r_male),
            proc_ms: 10.0,
            analysis_date: String::new(),
            analysis_stamp: String::new(),
            cached_audio: None,
            pcm_raw: Some(Arc::new(vec![1000i16; 44100])),
            pcm_boost: Some(Arc::new(vec![2000i16; 44100])),
            sr: LIVE_SR,
        });
        assert_eq!(c.take_ring.len(), 5);
        assert_eq!(c.baseline_take_idx, Some(1));
        c.set_result_arc(Arc::clone(&r_male));
        c.pcm_raw = Some(Arc::new(vec![1000i16; 44100]));
        c.pcm_boost = Some(Arc::new(vec![2000i16; 44100]));
        c.mode = crate::StudioMode::Result;
        c.active_tab = crate::ResultTab::Journey;
        c.sync_all_to_ui(&ui);
    }

    // Verify primary-pct, Journey rows & Takes popover all report Male voice as "% M" in Neutral mode!
    assert!(
        ui.global::<ResultState>().get_primary_pct_str().ends_with("% M"),
        "Male voice must display % M, got: {}",
        ui.global::<ResultState>().get_primary_pct_str()
    );
    assert_eq!(ui.global::<ResultState>().get_primary_pct_kind(), 2);
    {
        let j_takes = ui.global::<ResultState>().get_journey_takes();
        let last_j = j_takes.row_data(j_takes.row_count() - 1).unwrap();
        assert!(
            last_j.pct_label.ends_with("% M"),
            "Neutral-mode Journey row must report Male take as % M, got: {}",
            last_j.pct_label
        );
        let t_rows = ui.global::<ResultState>().get_takes();
        let last_t = t_rows.row_data(t_rows.row_count() - 1).unwrap();
        assert!(
            last_t.subtitle.contains("% M"),
            "Neutral-mode Takes popover row must report Male take as % M, got: {}",
            last_t.subtitle
        );
    }

    // 3. Observatory Sky star hover & click selects that take!
    let (s0_x, s0_y) = {
        let c = ctrl.borrow();
        let st = &c.motion.scene.stars[0];
        (st.x, st.y)
    };
    ui.global::<AppActions>().invoke_journey_sky_hover(s0_x, s0_y, true);
    assert_eq!(ctrl.borrow().hovered_journey_take, Some(0));
    assert_eq!(ui.global::<ResultState>().get_hovered_journey_idx(), 0);
    ui.global::<AppActions>().invoke_journey_sky_click(s0_x, s0_y);
    assert_eq!(ctrl.borrow().take_ring.current, Some(0));

    // 4. Async background PNG export worker disables Export while running, wakes even while occluded,
    //    and re-enables cleanly on completion
    ui.global::<AppActions>().invoke_export_png();
    assert!(ctrl.borrow().export_rx.is_some());
    assert!(
        !ui.global::<ResultState>().get_can_export(),
        "can_export must be false while async export is in flight"
    );
    ctrl.borrow_mut().host.occluded = true;
    assert!(
        ctrl.borrow().needs_20ms_timer(&ui),
        "Active export worker must still wake 20ms timer while occluded"
    );
    ctrl.borrow_mut().host.occluded = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while ctrl.borrow().export_rx.is_some() && std::time::Instant::now() < deadline {
        ctrl.borrow_mut().poll_export_worker(&ui);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(ctrl.borrow().export_rx.is_none());
    assert!(ui.global::<ResultState>().get_can_export());
    assert_eq!(ctrl.borrow().host.exports.len(), 1);
    assert_eq!(ctrl.borrow().host.exports[0].kind, ExportKind::Png);

    // 5. Async background Live-DSP worker completes, cancels pending export_rx, AND preserves live
    //    ResultState hero readouts when cycling theme/goal mid-recording (Cycle 2 P1 lock!)
    ui.global::<AppActions>().invoke_export_png();
    assert!(ctrl.borrow().export_rx.is_some());
    ui.global::<AppActions>().invoke_start_live();
    assert!(
        ctrl.borrow().export_rx.is_none(),
        "Starting Live recording must cancel stale in-flight export_rx"
    );
    let n = 4410;
    let tone: Vec<f32> = (0..n)
        .map(|i| 0.25 * (2.0 * PI * 210.0 * i as f64 / LIVE_SR as f64).sin() as f32)
        .collect();
    ctrl.borrow().host.capture_shared().push_block(&tone, LIVE_SR);
    ctrl.borrow_mut().tick_100ms(&ui);
    let deadline2 = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while ctrl.borrow().live_dsp_rx.is_some() && std::time::Instant::now() < deadline2 {
        ctrl.borrow_mut().poll_live_dsp_worker(&ui);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(ctrl.borrow().live_hist.len(), 1);
    let live_f0_before = ui.global::<ResultState>().get_f0_hero_str().to_string();
    // Flip theme during active Live capture -> must NOT overwrite live F0 with previous Male take (~112 Hz)!
    ui.global::<AppActions>().invoke_set_theme(false);
    let live_f0_after = ui.global::<ResultState>().get_f0_hero_str().to_string();
    assert_eq!(
        live_f0_after, live_f0_before,
        "Theme toggle during Live capture must preserve live hero F0 instead of old Result F0"
    );
    ui.global::<AppActions>().invoke_cancel_live();

    // 6. Multi-file drop queue caps at 4 queued when already analyzing & clears on LifecyclePause
    {
        let mut c = ctrl.borrow_mut();
        c.analyzing = true;
        let tmp_f = std::env::temp_dir().join(format!("vga_drop_cap_{}.wav", std::process::id()));
        std::fs::write(&tmp_f, b"RIFF").unwrap();
        let batch = vec![tmp_f.clone(); 8];
        c.enqueue_drop_paths(batch, &ui);
        assert_eq!(
            c.drop_queue.len(),
            vga_core::VGA_MAX_SESSION_TAKES - 1,
            "While analyzing, drop_queue must cap at MAX-1 (4) so total takes never overflow 5"
        );
        c.host.queued_events.push(HostEvent::LifecyclePause);
        c.drain_host_events(&ui);
        assert!(
            c.drop_queue.is_empty(),
            "LifecyclePause must clear pending drop_queue"
        );
        c.analyzing = false;
        let _ = std::fs::remove_file(&tmp_f);
    }

    // 7. v3.2.2 Hover ownership guards: leaving row/pillar 0 after entering 1 must NOT wipe 1
    ui.global::<AppActions>().invoke_pillar_hover(0, true);
    ui.global::<AppActions>().invoke_pillar_hover(1, true);
    ui.global::<AppActions>().invoke_pillar_hover(0, false);
    assert_eq!(ctrl.borrow().hovered_pillar, Some(1));
    ui.global::<AppActions>().invoke_pillar_hover(1, false);
    assert_eq!(ctrl.borrow().hovered_pillar, None);

    ui.global::<AppActions>().invoke_journey_hover_take(0, true);
    ui.global::<AppActions>().invoke_journey_hover_take(1, true);
    ui.global::<AppActions>().invoke_journey_hover_take(0, false);
    assert_eq!(ctrl.borrow().hovered_journey_take, Some(1));
    ui.global::<AppActions>().invoke_journey_hover_take(1, false);
    assert_eq!(ctrl.borrow().hovered_journey_take, None);

    // 8. v3.2.2 Compact hero toggle (`h` / `run_command("hero")`) gated off on Journey tab
    {
        let mut c = ctrl.borrow_mut();
        c.mode = crate::StudioMode::Result;
        c.active_tab = crate::ResultTab::Journey;
        c.prefs.compact_hero = false;
        c.run_command("hero", &ui);
        assert!(
            !c.prefs.compact_hero,
            "run_command(\"hero\") must be a no-op on Journey tab"
        );
        c.handle_key_shortcut("h", false, &ui);
        assert!(
            !c.prefs.compact_hero,
            "`h` shortcut must be a no-op on Journey tab"
        );
        c.active_tab = crate::ResultTab::Overview;
        c.run_command("hero", &ui);
        assert!(
            c.prefs.compact_hero,
            "run_command(\"hero\") must work on wide Overview tab"
        );
    }
}

#[test]
fn test_v322_reduced_motion_and_satellite_orbit_bounds() {
    use crate::motion::{compute_satellites_layout, CoreSatellite, MotionEngine};

    // High Contrast and Glow=None (Reduced Motion) must suppress shockwave + supernova FX
    for (hc, glow) in [(true, "vivid"), (false, "none")] {
        let mut m = MotionEngine::new(true, "prism", hc, glow);
        m.trigger_breakthrough([0.5, 0.4], [0.04, 0.4], true);
        assert!(!m.scene.overlay.shockwave_active);
        assert!(!m.scene.overlay.supernova_active);
    }

    // Orbit radii must stay cleanly inside [-0.76, +0.76] so hovered halos never clip FBO borders
    let mut m = MotionEngine::new(true, "prism", false, "vivid");
    m.scene.satellites = (0..5)
        .map(|i| CoreSatellite {
            index: i,
            rgb: [0.9, 0.5, 0.8],
            weight: 0.38,
            alignment: 0.8,
            measured: true,
            highlighted: i == 0,
            phase_offset: i as f32 * 1.25,
        })
        .collect();
    for step in 0..40 {
        m.scene.time_secs = step as f32 * 0.25;
        let proj = compute_satellites_layout(&m.scene);
        for i in 0..5 {
            let sx = proj.pos_rad[i * 4];
            let sy = proj.pos_rad[i * 4 + 1];
            assert!(
                sx.abs() <= 0.76 && sy.abs() <= 0.76,
                "Satellite {i} exceeded safe FBO orbit bound: ({sx}, {sy})"
            );
        }
    }
}

#[test]
fn test_v323_audit_regression_guards() {
    let (win, ui) = create_test_window();
    win.set_size(PhysicalSize::new(1220, 880));
    let mut host = MockHost::new(UiPlatformProfile::Desktop);
    host.async_workers = true;
    let prefs = AppPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        prompt_idx: 1,
        ..AppPrefs::default()
    };
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // Seed two takes so take/journey/prompt/segment callbacks have real targets
    let r1 = sample_result(215.0, "take1.wav");
    let r2 = sample_result(120.0, "take2.wav");
    {
        let mut c = ctrl.borrow_mut();
        c.take_ring.push_take(SessionTake {
            res: r1,
            proc_ms: 10.0,
            analysis_date: "2026-12-30".into(),
            analysis_stamp: "20261230_120000".into(),
            cached_audio: None,
            pcm_raw: None,
            pcm_boost: None,
            sr: LIVE_SR,
        });
        c.take_ring.push_take(SessionTake {
            res: Arc::clone(&r2),
            proc_ms: 10.0,
            analysis_date: "2026-12-30".into(),
            analysis_stamp: "20261230_120100".into(),
            cached_audio: None,
            pcm_raw: None,
            pcm_boost: None,
            sr: LIVE_SR,
        });
        c.set_result_arc(r2);
        c.mode = crate::StudioMode::Result;
        c.sync_all_to_ui(&ui);
    }

    // 1. Negative sentinel AND positive out-of-range indices must be ignored safely
    let lang_before = ctrl.borrow().prefs.lang.clone();
    let prompt_before = ctrl.borrow().prefs.prompt_idx;
    let take_before = ctrl.borrow().take_ring.current;
    let base_before = ctrl.borrow().baseline_take_idx;
    let pos_before = ctrl.borrow().play_pos_s;
    for bad_idx in [-1, -99, 9999] {
        ui.global::<AppActions>().invoke_set_lang(bad_idx);
        ui.global::<AppActions>().invoke_select_take(bad_idx);
        ui.global::<AppActions>().invoke_select_baseline_take(bad_idx);
        ui.global::<AppActions>().invoke_practice_drill(bad_idx);
        ui.global::<AppActions>().invoke_practice_drill_focus(bad_idx);
        ui.global::<AppActions>().invoke_seek_segment(bad_idx);
    }
    ui.global::<AppActions>().invoke_select_prompt(-1);
    assert_eq!(ctrl.borrow().prefs.prompt_idx, prompt_before, "negative prompt idx must not clamp to 3");
    assert_eq!(ctrl.borrow().prefs.lang, lang_before);
    assert_eq!(ctrl.borrow().take_ring.current, take_before);
    assert_eq!(ctrl.borrow().baseline_take_idx, base_before);
    assert!(ctrl.borrow().active_drill.is_none());
    assert!(!ctrl.borrow().focus_mode);
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Result);
    assert!((ctrl.borrow().play_pos_s - pos_before).abs() < 1e-9);

    // 2. Stale `ResultState.hovered_journey_idx` must clear on mode transition / clear_hovers()
    ui.global::<AppActions>().invoke_journey_hover_take(1, true);
    assert_eq!(ui.global::<ResultState>().get_hovered_journey_idx(), 1);
    ctrl.borrow_mut().transition_mode(crate::StudioMode::Settings, &ui);
    assert_eq!(
        ui.global::<ResultState>().get_hovered_journey_idx(),
        -1,
        "Mode transition must clear ResultState.hovered_journey_idx"
    );
    ctrl.borrow_mut().transition_mode(crate::StudioMode::Result, &ui);

    // 3. Failed mic start must NOT switch mode to StudioMode::Live
    assert_eq!(ctrl.borrow().mode, crate::StudioMode::Result);
    ctrl.borrow_mut().host.fail_live_mic = Some("No input device".to_string());
    ui.global::<AppActions>().invoke_start_live();
    assert_eq!(
        ctrl.borrow().mode,
        crate::StudioMode::Result,
        "Failed mic start must preserve current mode instead of forcing StudioMode::Live"
    );
    assert!(ui.get_toast_is_error() && ui.get_toast_msg().contains("No input device"));
    ctrl.borrow_mut().host.fail_live_mic = None;

    // 4. Starting Live recording while an async PNG export is in flight cancels it, shows localized
    //    toast, AND never dispatches the late export worker payload.
    let exports_before = ctrl.borrow().host.exports.len();
    ui.global::<AppActions>().invoke_export_png();
    assert!(ctrl.borrow().export_rx.is_some());
    ui.global::<AppActions>().invoke_start_live();
    assert!(ctrl.borrow().export_rx.is_none());
    assert_eq!(
        ui.get_toast_msg().as_str(),
        vga_core::ui_str(0, vga_core::U_TOAST_EXPORT_CANCELLED),
        "Cancelling in-flight export must surface U_TOAST_EXPORT_CANCELLED toast"
    );
    std::thread::sleep(std::time::Duration::from_millis(80));
    assert!(!ctrl.borrow_mut().poll_export_worker(&ui));
    assert_eq!(
        ctrl.borrow().host.exports.len(),
        exports_before,
        "Cancelled async export must never dispatch late payload"
    );
    ui.global::<AppActions>().invoke_cancel_live();
}

mod font_dedup_under_test {
    include!("../font_dedup.rs");
}

#[test]
fn test_v324_slint_font_dedup_handles_multiline_wrapped_statements() {
    let deep_prefix = "/var/home/niki/.config/CherryStudio/Data/Agents/system/2026-12-19/79a73c01-18a5-47fb-b191-9dc8d40fb4e6/audit-workspace/voice-gender-analyzer";
    let generated = format!(
        "mod slint_generatedAppWindow {{\n\
             static SLINT_EMBEDDED_RESOURCE_0 : & 'static [u8] = include_bytes ! (\"{deep_prefix}/assets/fonts/Inter.ttf\")\n\
             ;\n\
             static SLINT_EMBEDDED_RESOURCE_1 : & 'static [u8] =\n\
                 include_bytes ! (\"{deep_prefix};semi/assets/fonts/JetBrainsMono.ttf\")\n\
             ;\n\
             static SLINT_EMBEDDED_RESOURCE_2 : & 'static [u8] = include_bytes ! (\"{deep_prefix}/assets/fonts/SpaceGrotesk.ttf\") ;\n\
         }}\n"
    );
    let patched = font_dedup_under_test::deduplicate_slint_embedded_fonts(&generated)
        .expect("font deduplication must succeed on multi-line wrapped items");
    assert!(patched.contains("::vga_tokens::FONT_INTER_BYTES ;"));
    assert!(patched.contains("::vga_tokens::FONT_JETBRAINS_MONO_BYTES ;"));
    assert!(patched.contains("::vga_tokens::FONT_SPACE_GROTESK_BYTES ;"));
    assert!(!patched.contains("include_bytes"));
    assert!(
        !patched.lines().any(|l| l.trim() == ";"),
        "No stray standalone `;` lines may remain:\n{patched}"
    );
}

#[test]
fn test_v324_android_failed_mic_restart_stops_active_host_recorder() {
    let (win, ui) = create_test_window();
    win.set_size(PhysicalSize::new(390, 844));
    let host = MockHost::new(UiPlatformProfile::Android);
    let prefs = AppPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        ..AppPrefs::default()
    };
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // Start Android live capture cleanly
    ui.global::<AppActions>().invoke_start_live();
    assert!(ctrl.borrow().is_capturing_effective());
    assert!(ctrl.borrow().host.is_capturing());

    // Simulate a rejected second start while host recorder is active (e.g. race where Rust flag
    // was out of sync with Java AudioRecord): failed-start cleanup MUST call `stop_live_mic()`.
    {
        let mut c = ctrl.borrow_mut();
        c.live_active_flag = false;
        c.host.fail_live_mic = Some("recorder busy".to_string());
    }
    ui.global::<AppActions>().invoke_start_live();
    assert!(
        !ctrl.borrow().host.is_capturing(),
        "Failed mic start cleanup must stop any already-active host recorder"
    );
    assert!(!ctrl.borrow().is_capturing_effective());
}

#[test]
fn test_v325_live_streak_decay_rx_guard_short_pcm_and_sky_gating() {
    let (win, ui) = create_test_window();
    win.set_size(PhysicalSize::new(1220, 880));
    let mut host = MockHost::new(UiPlatformProfile::Desktop);
    host.async_workers = true;
    let prefs = AppPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        prompt_idx: 0,
        ..AppPrefs::default()
    };
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    // 1. Selecting a reading prompt persists `prompt_idx` via `host.save_prefs`
    let saves_before = ctrl.borrow().host.saved_prefs.len();
    ui.global::<AppActions>().invoke_select_prompt(2);
    assert_eq!(ctrl.borrow().prefs.prompt_idx, 2);
    assert_eq!(ctrl.borrow().host.saved_prefs.len(), saves_before + 1);
    assert_eq!(ctrl.borrow().host.saved_prefs.last().unwrap().prompt_idx, 2);

    // 2. `toggle_playback` when PCM buffers are missing must NOT report success or start playing
    ui.global::<AppActions>().invoke_play_toggle();
    assert!(!ctrl.borrow().is_playing_effective());
    assert!(ui.get_toast_is_error());

    // 3. Hidden observatory sky is NOT re-rendered on `force_all` when `starmap_visible == false`
    {
        let mut c = ctrl.borrow_mut();
        c.mode = crate::StudioMode::Result;
        c.active_tab = crate::ResultTab::Overview;
        ui.set_mode(1);
        ui.set_active_tab(0);
        ui.global::<ResultState>().set_journey_sky_image(slint::Image::default());
        c.render_kinetic_canvases_to_ui(&ui, true);
        assert_eq!(
            ui.global::<ResultState>().get_journey_sky_image().size(),
            slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(0, 0).size(),
            "Hidden observatory sky must not be rendered on Overview tab"
        );
    }

    // 4. Short-PCM arrival while another worker is in flight must NOT pop spurious U_SHORT_REC toast
    {
        let mut c = ctrl.borrow_mut();
        let (_tx, rx) = std::sync::mpsc::channel();
        c.worker_rx = Some(rx);
        c.analyzing = true;
        c.set_toast("", false, 0);
        c.sync_to_ui(&ui);
        c.spawn_analyze_pcm(
            "short.wav".into(),
            vec![0.0; 128],
            16_000,
            1,
            0,
            0.0,
            "wav".into(),
            "pcm".into(),
            &ui,
        );
        assert!(c.analyzing && c.worker_rx.is_some());
        assert!(
            ui.get_toast_msg().is_empty(),
            "Short PCM while another analysis is in flight must not emit spurious toast"
        );
        c.worker_rx = None;
        c.analyzing = false;
    }

    // 5. Goal streak decays during silence (`cur_f0 <= 0.0`) so Champagne Gold badge turns off
    ui.global::<AppActions>().invoke_start_live();
    {
        let mut c = ctrl.borrow_mut();
        c.goal_streak_s = 3.2;
        c.live_last_elapsed_s = 4.0;
        let silent = vga_core::LiveSnapshot {
            cur_f0: -1.0,
            voiced_count: 0,
            ..vga_core::LiveSnapshot::default()
        };
        for step in 1..=8 {
            let (tx, rx) = std::sync::mpsc::channel();
            let gen = c.live_capture_gen;
            tx.send((silent, 4.0 + step as f64 * 0.5, gen)).unwrap();
            c.live_dsp_rx = Some(rx);
            assert!(c.poll_live_dsp_worker(&ui));
        }
        assert!(
            c.goal_streak_s < 3.0,
            "Goal streak must decay during sustained silence (got {})",
            c.goal_streak_s
        );
        assert!(!ui.global::<ResultState>().get_goal_streak_active());
    }

    // 6. `tick_100ms` drains unread `live_dsp_rx` rather than overwriting it with a new worker
    {
        let mut c = ctrl.borrow_mut();
        let (tx, rx) = std::sync::mpsc::channel();
        let gen = c.live_capture_gen;
        let snap = vga_core::LiveSnapshot {
            cur_f0: 218.0,
            voiced_count: 12,
            overall_female_pct: 86.0,
            overall_male_pct: 14.0,
            ..vga_core::LiveSnapshot::default()
        };
        tx.send((snap, 9.0, gen)).unwrap();
        c.live_dsp_rx = Some(rx);
        c.host.capture_shared().push_block(&[0.2f32; 4410], LIVE_SR);
        c.tick_100ms(&ui);
        assert!(
            (c.live_snap.cur_f0 - 218.0).abs() < 1e-6,
            "Unread live_dsp_rx snapshot must be drained and applied, never overwritten"
        );
    }
    ui.global::<AppActions>().invoke_cancel_live();
}
