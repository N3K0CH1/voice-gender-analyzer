//! Headless GUI & chart self-test (`--self-test-gui [--dump-screenshots <dir>]`),
//! driving the shared `vga_ui::StudioController<MockHost>` through Slint's software renderer.

use std::f64::consts::PI;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel};
use vga_app::prefs::AppPrefs;
use vga_app::session::SessionTake;
use vga_app::LIVE_SR;
use vga_charts::{
    render_live_charts, render_pitch_histogram, render_pitch_timeline, render_radar,
    render_report_card_png, render_studio_icon_rgba, render_vowel_space, render_vtl_ladder,
    render_waveform_scrubber, render_welcome_wave, LiveHistoryPoint,
};
use vga_core::{
    analyze_audio, encode_png_premul_rgba_mem, encode_png_rgb_mem, encode_png_rgba_mem,
    prepare_audio_from_pcm, LiveSnapshot, VgaResult, VGA_APP_VERSION,
};
use vga_ui::{
    studio_icon_image, AppWindow, LayoutState, MockHost, ModalState, ResultTab, StudioController,
    StudioMode, UiPlatformProfile,
};

use crate::cli::CliArgs;

pub fn run_headless_self_test(args: &CliArgs) -> i32 {
    // 1. Synthesize clean female voice sample & verify core DSP pipeline
    let sr = 44100u32;
    let dur = 3.2;
    let n = (sr as f64 * dur) as usize;
    let mut pcm = vec![0.0f32; n];
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        let f0 = 212.0 + 14.0 * (2.0 * PI * 0.75 * t).sin();
        let env = 0.55 + 0.45 * (2.0 * PI * 1.4 * t).sin().abs();
        let v = env
            * (0.28 * (2.0 * PI * f0 * t).sin()
                + 0.16 * (2.0 * PI * 2.0 * f0 * t).sin()
                + 0.10 * (2.0 * PI * 3.0 * f0 * t).sin()
                + 0.06 * (2.0 * PI * 4.0 * f0 * t).sin());
        *s = v as f32;
    }
    let ad = match prepare_audio_from_pcm(&pcm, sr, 1, sr * 16, dur, "wav", "pcm_s16le") {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Self-test PCM prep failed: {e}");
            return 1;
        }
    };
    let res = match analyze_audio(&ad, "studio_sample.wav", "studio_sample.wav", 1.0) {
        Ok(r) => Arc::new(r),
        Err(e) => {
            eprintln!("Self-test analysis failed: {e}");
            return 1;
        }
    };
    if res.female_pct < 55.0 {
        eprintln!("Self-test unexpected score: {:.1}%", res.female_pct);
        return 1;
    }

    // Second slightly lower take to exercise multi-take delta strip & ghost marker
    let mut pcm2 = vec![0.0f32; n];
    for (i, s) in pcm2.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        let f0 = 196.0 + 10.0 * (2.0 * PI * 0.65 * t).sin();
        let env = 0.55 + 0.45 * (2.0 * PI * 1.2 * t).sin().abs();
        let v = env
            * (0.28 * (2.0 * PI * f0 * t).sin()
                + 0.16 * (2.0 * PI * 2.0 * f0 * t).sin()
                + 0.10 * (2.0 * PI * 3.0 * f0 * t).sin());
        *s = v as f32;
    }
    let ad2 = match prepare_audio_from_pcm(&pcm2, sr, 1, sr * 16, dur, "wav", "pcm_s16le") {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Self-test second PCM prep failed: {e}");
            return 1;
        }
    };
    let prev_res = match analyze_audio(&ad2, "take_01.wav", "take_01.wav", 1.0) {
        Ok(r) => Arc::new(r),
        Err(e) => {
            eprintln!("Self-test second analysis failed: {e}");
            return 1;
        }
    };

    // 2. Render every chart + glossy transparent icon + dark & light 1400x1540 PNG report cards
    let icon = render_studio_icon_rgba(256);
    if icon[3] != 0 || icon[(255 * 256 + 255) * 4 + 3] != 0 {
        eprintln!("Self-test failed: studio icon corners must be transparent RGBA");
        return 1;
    }
    let wave = render_welcome_wave(680, 150, true, 1.2);
    let scrub = render_waveform_scrubber(&res, 640, 34, true, 1.1, dur, Some(220.0));
    let (radar, _) = render_radar(&res, "female", "en", true, 340, 290, Some((170.0, 90.0)));
    let (pt, _, _, _) = render_pitch_timeline(&res, "en", true, 1140, 340, 1.1, dur, true, None);
    let ph = render_pitch_histogram(&res, "en", true, 1140, 290, None);
    let vw = render_vowel_space(&res, "en", true, 560, 420, None);
    let vtl = render_vtl_ladder(&res, "en", true, 560, 420, None);

    let snap = LiveSnapshot {
        elapsed_s: 4.6,
        voiced_s: 3.1,
        level_rms: 0.14,
        cur_f0: 214.0,
        f0_median: 210.0,
        vtl_cm: 15.1,
        cur_female_pct: 84.5,
        overall_female_pct: 85.2,
        overall_male_pct: 14.8,
        voiced_count: 85,
        ..LiveSnapshot::default()
    };
    let hist: Vec<LiveHistoryPoint> = (0..40)
        .map(|k| LiveHistoryPoint {
            t: k as f64 * 0.12,
            f0: 204.0 + 14.0 * (k as f64 * 0.2).sin(),
            rms: 0.12,
            f_pct: 83.0 + 3.0 * (k as f64 * 0.15).cos(),
            inst_pct: 81.0 + 5.0 * (k as f64 * 0.25).sin(),
        })
        .collect();
    let live = render_live_charts(&hist, &snap, "female", "en", true, 1140, 420);

    let Some(report_dark) =
        render_report_card_png(&res, "female", "en", "combined", "2026-12-23 14:00:00", true)
    else {
        eprintln!("Self-test failed: dark report card PNG encoding failed");
        return 1;
    };
    let Some(report_light) =
        render_report_card_png(&res, "female", "en", "combined", "2026-12-23 14:00:00", false)
    else {
        eprintln!("Self-test failed: light report card PNG encoding failed");
        return 1;
    };

    // 3. Optionally dump PNG verification frames in parallel
    if let Some(ref dump_dir) = args.dump_dir {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = Path::new(dump_dir);
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("Failed to create dump dir {}: {e}", dir.display());
            return 1;
        }
        let failed = AtomicBool::new(false);
        if let Err(e) = std::fs::write(dir.join("report_card_dark.png"), &report_dark) {
            eprintln!("Failed writing report_card_dark.png: {e}");
            failed.store(true, Ordering::Relaxed);
        }
        if let Err(e) = std::fs::write(dir.join("report_card_light.png"), &report_light) {
            eprintln!("Failed writing report_card_light.png: {e}");
            failed.store(true, Ordering::Relaxed);
        }
        match encode_png_rgba_mem(&icon, 256, 256) {
            Some(p) => {
                if let Err(e) = std::fs::write(dir.join("studio_icon_256.png"), p) {
                    eprintln!("Failed writing studio_icon_256.png: {e}");
                    failed.store(true, Ordering::Relaxed);
                }
            }
            None => {
                eprintln!("Failed encoding studio_icon_256.png");
                failed.store(true, Ordering::Relaxed);
            }
        }
        let charts_to_save: [(&str, &[u8], u32, u32); 8] = [
            ("chart_welcome.png", &wave.rgba, wave.width, wave.height),
            ("chart_scrubber.png", &scrub.rgba, scrub.width, scrub.height),
            ("chart_radar.png", &radar.rgba, radar.width, radar.height),
            ("chart_pitch_timeline.png", &pt.rgba, pt.width, pt.height),
            ("chart_pitch_hist.png", &ph.rgba, ph.width, ph.height),
            ("chart_vowel_space.png", &vw.rgba, vw.width, vw.height),
            ("chart_vtl_ladder.png", &vtl.rgba, vtl.width, vtl.height),
            ("chart_live_monitor.png", &live.rgba, live.width, live.height),
        ];
        std::thread::scope(|s| {
            let failed_ref = &failed;
            for (name, rgba, w, h) in charts_to_save {
                s.spawn(move || match encode_png_premul_rgba_mem(rgba, w, h) {
                    Some(p) => {
                        if let Err(e) = std::fs::write(dir.join(name), p) {
                            eprintln!("Failed writing {name}: {e}");
                            failed_ref.store(true, Ordering::Relaxed);
                        }
                    }
                    None => {
                        eprintln!("Failed encoding {name}");
                        failed_ref.store(true, Ordering::Relaxed);
                    }
                });
            }
        });
        if failed.load(Ordering::Relaxed) {
            return 1;
        }
    }

    // 4. Headless Slint software-renderer verification (Desktop + Compact + Mobile 390x844 + Multi-Script)
    if !verify_slint_software_render(&res, &prev_res, &snap, &hist, args.dump_dir.as_deref()) {
        eprintln!("Self-test failed: Slint software renderer verification failed");
        return 1;
    }

    println!(
        "GUI self-test PASSED ({VGA_APP_VERSION} Rust + Slint; F0={:.1}Hz, Female={:.1}%, DarkPNG={}B, LightPNG={}B)",
        res.f0_median,
        res.female_pct,
        report_dark.len(),
        report_light.len()
    );
    0
}

fn verify_slint_software_render(
    res: &Arc<VgaResult>,
    prev_res: &Arc<VgaResult>,
    snap: &LiveSnapshot,
    hist: &[LiveHistoryPoint],
    dump_dir: Option<&str>,
) -> bool {
    struct HeadlessPlatform {
        window: Rc<MinimalSoftwareWindow>,
    }
    impl Platform for HeadlessPlatform {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.window.clone())
        }
    }

    let sw_win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let _ = slint::platform::set_platform(Box::new(HeadlessPlatform {
        window: sw_win.clone(),
    }));
    let Ok(ui) = AppWindow::new() else {
        return false;
    };
    sw_win.set_size(PhysicalSize::new(1220, 880));

    let prefs = AppPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        expl: "combined".to_string(),
        ..AppPrefs::default()
    };
    let mut ctrl = StudioController::new(MockHost::new(UiPlatformProfile::Desktop), prefs);
    ctrl.init_ui(&ui);
    // Synthesize an earlier lower-pitch baseline take (#1 -> #2 -> #3) for Voice Journey Observatory
    let mut base_take = (**prev_res).clone();
    base_take.filename = "take_00_warmup.wav".to_string();
    base_take.summary.female_pct = 54.0;
    base_take.summary.male_pct = 46.0;
    base_take.summary.f0_median = 168.0;
    base_take.summary.vtl_cm = 16.4;
    ctrl.take_ring.push_take(SessionTake {
        res: Arc::new(base_take),
        proc_ms: 17.1,
        analysis_date: "2026-12-23 13:55:00".to_string(),
        analysis_stamp: "20261223_135500".to_string(),
        cached_audio: None,
        pcm_raw: None,
        pcm_boost: None,
        sr: LIVE_SR,
    });
    ctrl.take_ring.push_take(SessionTake {
        res: Arc::clone(prev_res),
        proc_ms: 16.2,
        analysis_date: "2026-12-23 13:58:00".to_string(),
        analysis_stamp: "20261223_135800".to_string(),
        cached_audio: None,
        pcm_raw: None,
        pcm_boost: None,
        sr: LIVE_SR,
    });
    ctrl.take_ring.push_take(SessionTake {
        res: Arc::clone(res),
        proc_ms: 14.8,
        analysis_date: "2026-12-23 14:00:00".to_string(),
        analysis_stamp: "20261223_140000".to_string(),
        cached_audio: None,
        pcm_raw: None,
        pcm_boost: None,
        sr: LIVE_SR,
    });
    ctrl.set_result_arc(Arc::clone(res));
    let synth_pcm = Arc::new(vec![1600i16; (LIVE_SR as f64 * 3.2) as usize]);
    ctrl.pcm_raw = Some(Arc::clone(&synth_pcm));
    ctrl.pcm_boost = Some(synth_pcm);
    ctrl.pcm_sr = LIVE_SR;
    ctrl.proc_ms = 14.8;
    ctrl.analysis_date = "2026-12-23 14:00:00".to_string();
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    ctrl.live_snap = *snap;
    ctrl.live_hist.extend(hist.iter().copied());
    ctrl.display_rms = 0.14;
    ctrl.display_peak = 0.42;
    ui.set_app_icon(studio_icon_image(64));

    let mut queued_dumps: Vec<(String, u32, u32, Vec<u8>)> = Vec::new();

    let mut render_frame = |ctrl: &mut StudioController<MockHost>,
                            w: u32,
                            h: u32,
                            name: Option<&str>|
     -> bool {
        sw_win.set_size(PhysicalSize::new(w, h));
        ctrl.sync_all_to_ui(&ui);
        slint::platform::update_timers_and_animations();
        let mut frame_buf = vec![Rgb8Pixel::new(0, 0, 0); (w as usize) * (h as usize)];
        let drew = sw_win.draw_if_needed(|renderer| {
            renderer.render(&mut frame_buf, w as usize);
        });
        if !drew {
            return false;
        }
        // Dark bg is ~#08090d (8, 9, 13); light bg is ~#f6f4ee / #ffffff.
        // Require genuine contrasting foreground ink AND expected light background in Light mode!
        if ctrl.prefs.dark {
            let non_bg = frame_buf
                .iter()
                .filter(|p| p.r > 28 || p.g > 28 || p.b > 32)
                .count();
            if non_bg < 10_000 {
                return false;
            }
        } else {
            let light_bg = frame_buf
                .iter()
                .filter(|p| p.r > 225 && p.g > 222 && p.b > 215)
                .count();
            let dark_ink = frame_buf
                .iter()
                .filter(|p| p.r < 190 || p.g < 190 || p.b < 195)
                .count();
            if light_bg < 20_000 || dark_ink < 5_000 {
                return false;
            }
        }
        if dump_dir.is_some() {
            if let Some(fname) = name {
                let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
                for p in &frame_buf {
                    rgb.push(p.r);
                    rgb.push(p.g);
                    rgb.push(p.b);
                }
                queued_dumps.push((fname.to_string(), w, h, rgb));
            }
        }
        true
    };

    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_dark.png")) {
        return false;
    }
    ctrl.prefs.inspector_open = true;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_inspector_dark.png")) {
        return false;
    }
    ctrl.prefs.inspector_open = false;

    ctrl.active_tab = ResultTab::Coaching;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_coaching_dark.png")) {
        return false;
    }
    ctrl.active_tab = ResultTab::Pitch;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_pitch_dark.png")) {
        return false;
    }
    ctrl.active_tab = ResultTab::Resonance;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_resonance_dark.png")) {
        return false;
    }
    ctrl.active_tab = ResultTab::Details;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_details_dark.png")) {
        return false;
    }
    ctrl.active_tab = ResultTab::Journey;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_journey_dark.png")) {
        return false;
    }
    ctrl.mode = StudioMode::Live;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_live_dark.png")) {
        return false;
    }
    ctrl.mode = StudioMode::Settings;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_settings_full_dark.png")) {
        return false;
    }
    ctrl.mode = StudioMode::Welcome;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_welcome_dark.png")) {
        return false;
    }

    // Focus Practice Mirror (Obsidian Dark & Porcelain Paperweight Light)
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    ctrl.focus_mode = true;
    ctrl.goal_streak_s = 3.6;
    ctrl.motion.set_focus_mode(true);
    ctrl.motion.scene.record_flare = 0.85;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_focus_dark.png")) {
        return false;
    }
    ctrl.prefs.dark = false;
    ctrl.motion.scene.record_flare = 0.0;
    ctrl.goal_streak_s = 0.0;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_focus_light.png")) {
        return false;
    }
    ctrl.focus_mode = false;
    ctrl.motion.set_focus_mode(false);

    // Porcelain Paper Light Overview
    ctrl.prefs.dark = false;
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_light.png")) {
        return false;
    }

    // Velvet Atmosphere + WCAG AAA High Contrast
    ctrl.prefs.dark = true;
    ctrl.prefs.accent_variant = "velvet".to_string();
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_velvet_dark.png")) {
        return false;
    }
    ctrl.prefs.accent_variant = "prism".to_string();
    ctrl.prefs.high_contrast = true;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_hc_dark.png")) {
        return false;
    }
    ctrl.prefs.dark = false;
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_overview_hc_light.png")) {
        return false;
    }
    ctrl.prefs.dark = true;
    ctrl.prefs.high_contrast = false;

    // Command Palette (Ctrl+K), Light SettingsView, Help, Onboarding
    ctrl.open_cmd_palette(&ui);
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_cmd_palette_dark.png")) {
        return false;
    }
    let modals = ui.global::<ModalState>();
    modals.set_show_cmd_palette(false);
    ctrl.prefs.dark = false;
    ctrl.open_settings_view(&ui);
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_settings_light.png")) {
        return false;
    }
    ctrl.open_settings_view(&ui);
    ctrl.prefs.dark = true;
    modals.set_show_help(true);
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_help_dark.png")) {
        return false;
    }
    modals.set_show_help(false);
    modals.set_show_onboarding(true);
    if !render_frame(&mut ctrl, 1280, 860, Some("gui_onboarding_dark.png")) {
        return false;
    }
    modals.set_show_onboarding(false);

    ctrl.prefs.ui_scale_pct = 150;
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    if !render_frame(&mut ctrl, 900, 700, Some("gui_overview_compact.png")) {
        return false;
    }
    ctrl.prefs.ui_scale_pct = 100;

    for code in ["de", "ja", "ru", "zh"] {
        ctrl.prefs.lang = code.to_string();
        if !render_frame(&mut ctrl, 1280, 860, None) {
            return false;
        }
    }
    ctrl.prefs.lang = "en".to_string();

    let layout = ui.global::<LayoutState>();
    ctrl.host.profile = UiPlatformProfile::Android;
    layout.set_is_android(true);
    layout.set_has_desktop_hw(false);
    layout.set_is_mobile(true);
    layout.set_safe_top(24.0);
    layout.set_safe_bottom(16.0);
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_overview_dark.png")) {
        return false;
    }
    if !render_frame(&mut ctrl, 360, 800, Some("gui_mobile_360_overview_dark.png")) {
        return false;
    }
    ctrl.active_tab = ResultTab::Pitch;
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_pitch_dark.png")) {
        return false;
    }
    ctrl.mode = StudioMode::Live;
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_live_dark.png")) {
        return false;
    }
    ctrl.focus_mode = true;
    ctrl.motion.set_focus_mode(true);
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_focus_dark.png")) {
        return false;
    }
    ctrl.focus_mode = false;
    ctrl.motion.set_focus_mode(false);
    ctrl.mode = StudioMode::Settings;
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_settings_dark.png")) {
        return false;
    }
    ctrl.mode = StudioMode::Result;
    ctrl.active_tab = ResultTab::Overview;
    ctrl.prefs.dark = false;
    if !render_frame(&mut ctrl, 390, 844, Some("gui_mobile_overview_light.png")) {
        return false;
    }
    ctrl.prefs.high_contrast = true;
    if !render_frame(&mut ctrl, 390, 844, None) {
        return false;
    }
    ctrl.prefs.high_contrast = false;
    ctrl.prefs.dark = true;
    ctrl.host.profile = UiPlatformProfile::Desktop;
    layout.set_is_android(false);
    layout.set_has_desktop_hw(true);
    layout.set_is_mobile(false);

    if let Some(dir_str) = dump_dir {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = Path::new(dir_str);
        let failed = AtomicBool::new(false);
        std::thread::scope(|s| {
            let failed_ref = &failed;
            for (fname, w, h, rgb) in &queued_dumps {
                s.spawn(move || match encode_png_rgb_mem(rgb, *w, *h) {
                    Some(png) => {
                        if let Err(e) = std::fs::write(dir.join(fname), png) {
                            eprintln!("Failed writing {fname}: {e}");
                            failed_ref.store(true, Ordering::Relaxed);
                        }
                    }
                    None => {
                        eprintln!("Failed encoding {fname}");
                        failed_ref.store(true, Ordering::Relaxed);
                    }
                });
            }
        });
        if failed.load(Ordering::Relaxed) {
            return false;
        }
    }
    true
}
