//! Voice Gender & Acoustic Analyzer v2.1.0 — Rust + Slint Desktop Studio
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod platform;
mod state;
mod ui_model;

use std::cell::RefCell;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};
use vga_app::cli::{parse_cli_args, print_cli_usage, run_cli_mode, CliArgs};
use vga_app::prefs::{load_prefs, normalize_scale_pct, save_prefs, step_scale, DesktopPrefs};
use vga_app::session::SessionTake;
use vga_app::LIVE_SR;
use vga_charts::{
    render_live_charts, render_pitch_histogram, render_pitch_timeline, render_radar,
    render_report_card_png, render_studio_icon_rgba, render_vowel_space, render_vtl_ladder,
    render_waveform_scrubber, render_welcome_wave, LiveHistoryPoint,
};
use vga_core::{
    analyze_audio, clamp_f64, encode_png_premul_rgba_mem, encode_png_rgb_mem, encode_png_rgba_mem,
    lang_idx, prepare_audio_from_pcm, ui_str, LiveSnapshot, U_LISTENING, VGA_APP_VERSION,
    VGA_LANG_CODES,
};

use crate::state::DesktopState;
use crate::ui_model::studio_icon_image;

slint::include_modules!();

fn run_headless_self_test(args: &CliArgs) -> i32 {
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

    // Also synthesize a second slightly lower take to exercise multi-take delta strip & ghost marker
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
    let ad2 = prepare_audio_from_pcm(&pcm2, sr, 1, sr * 16, dur, "wav", "pcm_s16le").unwrap();
    let prev_res = Arc::new(analyze_audio(&ad2, "take_01.wav", "take_01.wav", 1.0).unwrap());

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
    let sw_ok = verify_slint_software_render(&res, &prev_res, &snap, &hist, args.dump_dir.as_deref());
    if !sw_ok {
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
    res: &Arc<vga_core::VgaResult>,
    prev_res: &Arc<vga_core::VgaResult>,
    snap: &LiveSnapshot,
    hist: &[LiveHistoryPoint],
    dump_dir: Option<&str>,
) -> bool {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Platform, WindowAdapter};
    use slint::{PhysicalSize, Rgb8Pixel};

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

    let prefs = DesktopPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        expl: "combined".to_string(),
        ..DesktopPrefs::default()
    };
    let mut st = DesktopState::new_headless(prefs);
    st.take_ring.push_take(SessionTake {
        res: Arc::clone(prev_res),
        proc_ms: 16.2,
        analysis_date: "2026-12-23 13:58:00".to_string(),
        analysis_stamp: "20261223_135800".to_string(),
        cached_audio: None,
        pcm_raw: None,
        pcm_boost: None,
        sr: LIVE_SR,
    });
    st.take_ring.push_take(SessionTake {
        res: Arc::clone(res),
        proc_ms: 14.8,
        analysis_date: "2026-12-23 14:00:00".to_string(),
        analysis_stamp: "20261223_140000".to_string(),
        cached_audio: None,
        pcm_raw: None,
        pcm_boost: None,
        sr: LIVE_SR,
    });
    st.set_result_arc(Arc::clone(res));
    st.proc_ms = 14.8;
    st.analysis_date = "2026-12-23 14:00:00".to_string();
    st.mode = 1;
    st.active_tab = 0;
    st.live_snap = *snap;
    st.live_hist.extend(hist.iter().copied());
    st.display_rms = 0.14;
    st.display_peak = 0.42;
    ui.set_app_icon(studio_icon_image(64));

    let mut queued_dumps: Vec<(String, u32, u32, Vec<u8>)> = Vec::new();

    let mut render_frame = |st: &mut DesktopState, w: u32, h: u32, name: Option<&str>| -> bool {
        sw_win.set_size(PhysicalSize::new(w, h));
        st.sync_to_ui(&ui);
        slint::platform::update_timers_and_animations();
        let mut frame_buf = vec![Rgb8Pixel::new(0, 0, 0); (w as usize) * (h as usize)];
        sw_win.draw_if_needed(|renderer| {
            renderer.render(&mut frame_buf, w as usize);
        });
        let non_black = frame_buf
            .iter()
            .filter(|p| p.r > 20 || p.g > 20 || p.b > 20)
            .count();
        if non_black < 10_000 {
            return false;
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

    // Desktop Dark Overview (with 2-take delta strip + pinned Verdict + Indigo palette + SVG icons)
    if !render_frame(&mut st, 1220, 880, Some("gui_overview_dark.png")) {
        return false;
    }
    st.active_tab = 1;
    if !render_frame(&mut st, 1220, 880, Some("gui_coaching_dark.png")) {
        return false;
    }
    st.active_tab = 2;
    if !render_frame(&mut st, 1220, 880, Some("gui_pitch_dark.png")) {
        return false;
    }
    st.active_tab = 3;
    if !render_frame(&mut st, 1220, 880, Some("gui_resonance_dark.png")) {
        return false;
    }
    st.active_tab = 4;
    if !render_frame(&mut st, 1220, 880, Some("gui_details_dark.png")) {
        return false;
    }
    st.mode = 2;
    if !render_frame(&mut st, 1220, 880, Some("gui_live_dark.png")) {
        return false;
    }
    st.mode = 0;
    if !render_frame(&mut st, 1220, 880, Some("gui_welcome_dark.png")) {
        return false;
    }
    // Light theme Overview
    st.prefs.dark = false;
    st.mode = 1;
    st.active_tab = 0;
    if !render_frame(&mut st, 1220, 880, Some("gui_overview_light.png")) {
        return false;
    }
    // Settings, Help & Onboarding modals
    st.prefs.dark = true;
    ui.set_show_settings(true);
    if !render_frame(&mut st, 1220, 880, Some("gui_settings_dark.png")) {
        return false;
    }
    ui.set_show_settings(false);
    ui.set_show_help(true);
    if !render_frame(&mut st, 1220, 880, Some("gui_help_dark.png")) {
        return false;
    }
    ui.set_show_help(false);
    ui.set_show_onboarding(true);
    if !render_frame(&mut st, 1220, 880, Some("gui_onboarding_dark.png")) {
        return false;
    }
    ui.set_show_onboarding(false);

    // Compact 900x700 @ 150% scale
    st.prefs.ui_scale_pct = 150;
    st.mode = 1;
    st.active_tab = 0;
    if !render_frame(&mut st, 900, 700, Some("gui_overview_compact.png")) {
        return false;
    }
    st.prefs.ui_scale_pct = 100;

    // Non-English scripts spot-check (de, ja, ru, zh)
    for code in ["de", "ja", "ru", "zh"] {
        st.prefs.lang = code.to_string();
        if !render_frame(&mut st, 1220, 880, None) {
            return false;
        }
    }
    st.prefs.lang = "en".to_string();

    // Mobile Android Portrait Layout (390x844 with bottom 5-tab bar)
    ui.set_is_mobile(true);
    ui.set_safe_top(24.0);
    ui.set_safe_bottom(16.0);
    st.mode = 1;
    st.active_tab = 0;
    if !render_frame(&mut st, 390, 844, Some("gui_mobile_overview_dark.png")) {
        return false;
    }
    st.active_tab = 2;
    if !render_frame(&mut st, 390, 844, Some("gui_mobile_pitch_dark.png")) {
        return false;
    }
    st.mode = 2;
    if !render_frame(&mut st, 390, 844, Some("gui_mobile_live_dark.png")) {
        return false;
    }
    ui.set_is_mobile(false);

    // Encode all queued screenshots in parallel across CPU cores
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

#[cfg(target_os = "linux")]
fn select_linux_display_backend(cli_args: &CliArgs) {
    use slint::winit_030::{
        winit::{
            event_loop::EventLoop,
            platform::{wayland::EventLoopBuilderExtWayland, x11::EventLoopBuilderExtX11},
        },
        SlintEvent,
    };

    let has_x11 = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty());
    let has_wl = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());

    // Prefer X11/XWayland by default when DISPLAY is available so Drag-and-Drop (DroppedFile/HoveredFile)
    // and GNOME clipboard work seamlessly; --wayland explicitly tries Wayland with clean X11 fallback!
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
        eprintln!("Warning: Wayland backend unavailable; falling back to default/X11 backend.");
    } else if cli_args.prefer_x11 || has_x11 {
        let mut elb = EventLoop::<SlintEvent>::with_user_event();
        elb.with_x11();
        let _ = slint::BackendSelector::new()
            .backend_name("winit".into())
            .with_winit_event_loop_builder(elb)
            .select();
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

    let state = Rc::new(RefCell::new(DesktopState::new(prefs)));
    {
        let mut st = state.borrow_mut();
        st.win_titlebar_synced = titlebar_synced;
        st.sync_to_ui(&ui);
        if !st.prefs.identity_confirmed {
            ui.set_show_onboarding(true);
        }
    }

    // Native Drag-and-Drop audio/media files with visual hover highlight overlay
    {
        use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.window().on_winit_window_event(move |_win, event| match event {
            WindowEvent::HoveredFile(_) => {
                if let Some(ui) = ui_weak.upgrade() {
                    let capturing = st_rc
                        .try_borrow()
                        .map(|st| st.audio.is_capturing())
                        .unwrap_or(false);
                    if !capturing
                        && !ui.get_is_analyzing()
                        && !(ui.get_show_onboarding() && !ui.get_identity_confirmed())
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
                    if ui.get_is_analyzing()
                        || (ui.get_show_onboarding() && !ui.get_identity_confirmed())
                    {
                        return EventResult::PreventDefault;
                    }
                    if let Ok(mut st) = st_rc.try_borrow_mut() {
                        if st.audio.is_capturing() {
                            let li = lang_idx(&st.prefs.lang);
                            st.set_toast(ui_str(li, U_LISTENING), true, 2600);
                            return EventResult::PreventDefault;
                        }
                        if !st.analyzing && path.is_file() {
                            ui.set_show_onboarding(false);
                            ui.set_show_onboarding_lang_menu(false);
                            ui.set_show_export_menu(false);
                            ui.set_show_lang_menu(false);
                            ui.set_show_takes_menu(false);
                            ui.set_show_prompt_menu(false);
                            ui.set_show_settings(false);
                            ui.set_show_help(false);
                            st.spawn_analyze_file(path.clone(), &ui);
                        }
                    }
                }
                EventResult::PreventDefault
            }
            _ => EventResult::Propagate,
        });
    }

    if let Some(ref path_str) = cli_args.input_path {
        let mut st = state.borrow_mut();
        st.spawn_analyze_file(PathBuf::from(path_str), &ui);
    }

    // Wire all UI Callbacks (dropping RefCell borrows around OS dialog calls for macOS re-entrancy safety)
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_open_audio(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let title = ui.get_s().open_audio.to_string();
            let allowed = {
                let Ok(mut st) = st_rc.try_borrow_mut() else { return };
                st.can_open_audio_dialog(&ui)
            };
            if allowed {
                let rx = platform::spawn_open_audio_dialog(title);
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.finish_spawn_open_dialog(rx);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_go_live(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            if st.analyzing {
                return;
            }
            st.audio.stop_playback();
            st.clear_hovers();
            st.mode = 2;
            ui.invoke_scroll_content_top();
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_select_tab(move |t| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            if st.result.is_none() || st.analyzing {
                return;
            }
            // Prevent data loss: block switching tabs while live microphone capture is active!
            if st.audio.is_capturing() {
                let li = lang_idx(&st.prefs.lang);
                st.set_toast(ui_str(li, U_LISTENING), true, 2600);
                return;
            }
            if st.mode == 2 {
                st.clear_live_capture_state();
            }
            st.clear_hovers();
            st.mode = 1;
            st.active_tab = t.clamp(0, 4);
            ui.invoke_scroll_content_top();
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_theme(move |dark| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.dark = dark;
            save_prefs(&st.prefs);
            st.win_titlebar_synced = platform::sync_windows_dark_titlebar(ui.window(), dark);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_lang(move |idx| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let i = idx as usize;
            if i >= VGA_LANG_CODES.len() {
                return;
            }
            let mut st = st_rc.borrow_mut();
            st.prefs.lang = VGA_LANG_CODES[i].to_string();
            // Zero-stall relabel of "System Default" (never re-probes audio hardware on language switch!)
            st.relabel_sys_default_device();
            st.refresh_active_drill();
            save_prefs(&st.prefs);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_expl(move |mode| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.expl = mode.to_string();
            save_prefs(&st.prefs);
            st.notify_expl_changed();
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_scale(move |sc| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.ui_scale_pct = normalize_scale_pct(sc);
            save_prefs(&st.prefs);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_identity(move |id| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let id_s = id.to_string();
            st.prefs.identity = id_s.clone();
            if !id_s.is_empty() {
                st.prefs.identity_confirmed = true;
            }
            st.refresh_active_drill();
            save_prefs(&st.prefs);
            st.notify_identity_changed(&id_s);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_cycle_goal(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().cycle_voice_goal(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_pick_onboarding(move |id| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let id_s = id.to_string();
            st.prefs.identity = id_s.clone();
            st.prefs.identity_confirmed = true;
            st.refresh_active_drill();
            save_prefs(&st.prefs);
            ui.set_show_onboarding(false);
            st.notify_identity_changed(&id_s);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_mic_prev(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let n = st.devices.input_names.len().max(1);
            st.mic_dev_idx = (st.mic_dev_idx + n - 1) % n;
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_mic_next(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let n = st.devices.input_names.len().max(1);
            st.mic_dev_idx = (st.mic_dev_idx + 1) % n;
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_out_prev(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let n = st.devices.output_names.len().max(1);
            st.out_dev_idx = (st.out_dev_idx + n - 1) % n;
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_out_next(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let n = st.devices.output_names.len().max(1);
            st.out_dev_idx = (st.out_dev_idx + 1) % n;
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_toggle_boost(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.auto_boost = !st.prefs.auto_boost;
            st.audio.set_boost_live(st.prefs.auto_boost);
            save_prefs(&st.prefs);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_refresh_devices(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.refresh_devices();
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_autostop(move |sec| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.auto_stop_s = sec;
            save_prefs(&st.prefs);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_set_gate(move |g| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let gi = g.clamp(0, 2) as usize;
            if st.prefs.gate_idx != gi {
                st.prefs.gate_idx = gi;
                save_prefs(&st.prefs);
                st.sync_to_ui(&ui);
                if st.mode == 1 && st.result.is_some() {
                    st.spawn_reanalyze_with_gate(&ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_reset_defaults(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.reset_defaults(&ui);
            let dark = st.prefs.dark;
            st.win_titlebar_synced = platform::sync_windows_dark_titlebar(ui.window(), dark);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_play_toggle(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().toggle_playback(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_seek_transport(move |u, is_drag| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let tot = st.total_dur_s();
            st.seek_to_sec(clamp_f64(u as f64, 0.0, 1.0) * tot, is_drag, &ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_scrubber_hover(move |u, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let (sw, _) = st.scrubber_logical_dims(&ui);
            st.hover.scrubber_x = if inside && (0.0..=1.0).contains(&u) {
                Some(u * sw as f32)
            } else {
                None
            };
            st.render_scrubber_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_prev_take(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            if let Some(cur) = st.take_ring.current {
                if cur > 0 {
                    st.select_take(cur - 1, &ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_next_take(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            if let Some(cur) = st.take_ring.current {
                if cur + 1 < st.take_ring.len() {
                    st.select_take(cur + 1, &ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_select_take(move |i| {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().select_take(i as usize, &ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_wav(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let exp_opt = {
                let Ok(mut st) = st_rc.try_borrow_mut() else { return };
                if !st.can_save_export_dialog() {
                    return;
                }
                let exp = st.prepare_export_wav(&ui);
                if exp.is_none() {
                    st.dialog_spawning = false;
                }
                exp
            };
            if let Some(exp) = exp_opt {
                let rx = platform::spawn_save_file_dialog(
                    exp.title.clone(),
                    exp.default_name.clone(),
                    exp.filter_name,
                    exp.ext,
                );
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.finish_spawn_save_dialog(rx, exp);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_png(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let exp_opt = {
                let Ok(mut st) = st_rc.try_borrow_mut() else { return };
                if !st.can_save_export_dialog() {
                    return;
                }
                let exp = st.prepare_export_png(&ui);
                if exp.is_none() {
                    st.dialog_spawning = false;
                }
                exp
            };
            if let Some(exp) = exp_opt {
                let rx = platform::spawn_save_file_dialog(
                    exp.title.clone(),
                    exp.default_name.clone(),
                    exp.filter_name,
                    exp.ext,
                );
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.finish_spawn_save_dialog(rx, exp);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_md(move || {
            let Some(_ui) = ui_weak.upgrade() else { return };
            let exp_opt = {
                let Ok(mut st) = st_rc.try_borrow_mut() else { return };
                if !st.can_save_export_dialog() {
                    return;
                }
                let exp = st.prepare_export_report(false);
                if exp.is_none() {
                    st.dialog_spawning = false;
                }
                exp
            };
            if let Some(exp) = exp_opt {
                let rx = platform::spawn_save_file_dialog(
                    exp.title.clone(),
                    exp.default_name.clone(),
                    exp.filter_name,
                    exp.ext,
                );
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.finish_spawn_save_dialog(rx, exp);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_json(move || {
            let Some(_ui) = ui_weak.upgrade() else { return };
            let exp_opt = {
                let Ok(mut st) = st_rc.try_borrow_mut() else { return };
                if !st.can_save_export_dialog() {
                    return;
                }
                let exp = st.prepare_export_report(true);
                if exp.is_none() {
                    st.dialog_spawning = false;
                }
                exp
            };
            if let Some(exp) = exp_opt {
                let rx = platform::spawn_save_file_dialog(
                    exp.title.clone(),
                    exp.default_name.clone(),
                    exp.filter_name,
                    exp.ext,
                );
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.finish_spawn_save_dialog(rx, exp);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_copy_report(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().copy_report_to_clipboard(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_practice_drill(move |idx| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.audio.stop_playback();
            if let Some(drill) = st.coach_items.get(idx as usize).cloned() {
                let pi = drill.suggested_prompt_idx.clamp(0, 3) as usize;
                st.prefs.prompt_idx = pi;
                st.active_drill = Some(drill);
            }
            st.mode = 2;
            ui.invoke_scroll_content_top();
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_dismiss_drill(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.active_drill = None;
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_select_prompt(move |idx| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.prefs.prompt_idx = (idx as usize).min(3);
            st.sync_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_start_live(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().start_live_recording(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_stop_live(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().spawn_analyze_live(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_cancel_live(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            st_rc.borrow_mut().cancel_or_leave_live(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_dismiss_toast(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.toast_msg.clear();
            st.toast_until = None;
            ui.set_toast_msg(slint::SharedString::default());
        });
    }

    // Interactive Chart Hover & Click Callbacks (fast overlay compositing!)
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_radar_hover(move |nx, ny, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.hover.radar = if inside && nx >= 0.0 && ny >= 0.0 {
                Some((nx * 340.0, ny * 290.0))
            } else {
                None
            };
            st.render_radar_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_radar_click(move |nx, ny| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.hover.radar = Some((nx * 340.0, ny * 290.0));
            st.render_radar_to_ui(&ui);
            if let Some(axis) = st.hover.radar_axis {
                let target_tab = match axis {
                    0 => 2,
                    1 | 2 => 3,
                    _ => 4,
                };
                st.clear_hovers();
                st.active_tab = target_tab;
                ui.invoke_scroll_content_top();
                st.sync_to_ui(&ui);
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_timeline_hover(move |nx, ny, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let (tw, th) = st.timeline_logical_dims(&ui);
            if inside && nx >= 0.0 && ny >= 0.0 {
                st.hover.timeline = Some((nx * tw as f32, ny * th as f32));
            } else {
                st.hover.timeline = None;
                if nx < 0.0 && ny < 0.0 {
                    st.hover.timeline_scrubbing = false;
                }
            }
            st.render_pitch_timeline_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_timeline_seek(move |nx, ny, is_drag| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.ensure_timeline_ready(&ui);
            let (tw, th) = st.timeline_logical_dims(&ui);
            let px = nx * tw as f32;
            let py = ny * th as f32;
            let px0 = st.hover.timeline_plot_x;
            let pw = st.hover.timeline_plot_w.max(1.0);
            let in_plot = px >= px0 - 6.0 && px <= px0 + pw + 6.0 && (24.0..=(th as f32 - 22.0)).contains(&py);
            if is_drag {
                if !st.hover.timeline_scrubbing {
                    if !in_plot {
                        return;
                    }
                    st.hover.timeline_scrubbing = true;
                }
            } else {
                let was_scrubbing = st.hover.timeline_scrubbing;
                st.hover.timeline_scrubbing = false;
                if !was_scrubbing && !in_plot {
                    return;
                }
            }
            let u = ((px - px0) / pw).clamp(0.0, 1.0) as f64;
            let tmax = st.hover.timeline_tmax.max(0.1);
            st.hover.timeline = Some((px, py));
            st.seek_to_sec(u * tmax, is_drag, &ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_hist_hover(move |nx, ny, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let (hw, hh) = st.hist_logical_dims(&ui);
            st.hover.hist = if inside && nx >= 0.0 && ny >= 0.0 {
                Some((nx * hw as f32, ny * hh as f32))
            } else {
                None
            };
            st.render_pitch_hist_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_vowel_hover(move |nx, ny, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.hover.vowel = if inside && nx >= 0.0 && ny >= 0.0 {
                Some((nx * 560.0, ny * 420.0))
            } else {
                None
            };
            st.render_vowel_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_vtl_hover(move |nx, ny, inside| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            st.hover.vtl = if inside && nx >= 0.0 && ny >= 0.0 {
                Some((nx * 560.0, ny * 420.0))
            } else {
                None
            };
            st.render_vtl_to_ui(&ui);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_seek_segment(move |idx| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            let t_start = st
                .result
                .as_ref()
                .and_then(|r| r.segments.get(idx as usize))
                .map(|sg| sg.t_start);
            if let Some(ts) = t_start {
                st.seek_to_sec(ts, false, &ui);
            }
        });
    }

    // Global Keyboard Shortcuts (All v1.5.4 + v2.1.0 fixes)
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_key_shortcut(move |key, ctrl| {
            let Some(ui) = ui_weak.upgrade() else { return };
            if ui.get_is_analyzing() {
                return;
            }
            let k = key.to_ascii_lowercase();

            if k == "escape" {
                if ui.get_drop_hover() {
                    ui.set_drop_hover(false);
                }
                if ui.get_show_onboarding_lang_menu() {
                    ui.set_show_onboarding_lang_menu(false);
                } else if ui.get_show_onboarding() {
                    if ui.get_identity_confirmed() {
                        ui.set_show_onboarding(false);
                    }
                } else if ui.get_show_export_menu() {
                    ui.set_show_export_menu(false);
                } else if ui.get_show_lang_menu() {
                    ui.set_show_lang_menu(false);
                } else if ui.get_show_takes_menu() {
                    ui.set_show_takes_menu(false);
                } else if ui.get_show_prompt_menu() {
                    ui.set_show_prompt_menu(false);
                } else if ui.get_show_settings() {
                    ui.set_show_settings(false);
                } else if ui.get_show_help() {
                    ui.set_show_help(false);
                } else if !ui.get_toast_msg().is_empty() {
                    ui.invoke_on_dismiss_toast();
                } else if ui.get_mode() == 2 {
                    ui.invoke_on_cancel_live();
                }
                return;
            }

            // Mandatory first-launch onboarding blocks other shortcuts
            if ui.get_show_onboarding() && !ui.get_identity_confirmed() {
                return;
            }

            // F1 always toggles Help modal (even if another modal/popover is open)
            if k == "f1" {
                let next = !ui.get_show_help();
                ui.set_show_settings(false);
                ui.set_show_onboarding(false);
                ui.set_show_onboarding_lang_menu(false);
                ui.set_show_export_menu(false);
                ui.set_show_lang_menu(false);
                ui.set_show_takes_menu(false);
                ui.set_show_prompt_menu(false);
                ui.set_show_help(next);
                return;
            }

            // Ctrl+E toggles Export popover even when Export popover is already open
            if ctrl && k == "e" {
                if ui.get_show_export_menu() {
                    ui.set_show_export_menu(false);
                } else if ui.get_can_export()
                    && !ui.get_show_settings()
                    && !ui.get_show_help()
                    && !ui.get_show_onboarding()
                {
                    ui.set_show_lang_menu(false);
                    ui.set_show_takes_menu(false);
                    ui.set_show_prompt_menu(false);
                    ui.set_show_export_menu(true);
                }
                return;
            }

            let modal_open = ui.get_show_onboarding()
                || ui.get_show_onboarding_lang_menu()
                || ui.get_show_settings()
                || ui.get_show_help()
                || ui.get_show_export_menu()
                || ui.get_show_lang_menu()
                || ui.get_show_takes_menu()
                || ui.get_show_prompt_menu();

            if modal_open {
                return;
            }

            if ctrl {
                match k.as_str() {
                    "o" => ui.invoke_on_open_audio(),
                    "r" => {
                        if ui.get_mode() == 2 {
                            if ui.get_live_active() {
                                ui.invoke_on_stop_live();
                            } else {
                                ui.invoke_on_start_live();
                            }
                        } else {
                            ui.invoke_on_go_live();
                        }
                    }
                    "l" => ui.invoke_on_go_live(),
                    "c" => {
                        if ui.get_has_result() {
                            ui.invoke_on_copy_report();
                        }
                    }
                    "+" | "=" => {
                        let next = step_scale(ui.get_scale_pct(), 1);
                        ui.invoke_on_set_scale(next);
                    }
                    "-" | "_" => {
                        let next = step_scale(ui.get_scale_pct(), -1);
                        ui.invoke_on_set_scale(next);
                    }
                    "0" => ui.invoke_on_set_scale(100),
                    "left" | "right" if ui.get_mode() == 1 => {
                        let mut st = st_rc.borrow_mut();
                        if st.pcm_raw.is_none() {
                            return;
                        }
                        let delta = if k == "right" { 5.0 } else { -5.0 };
                        let tgt = st.play_pos_s + delta;
                        if st.audio.is_playing() {
                            st.seek_to_sec(tgt, false, &ui);
                        } else {
                            let tot = st.total_dur_s();
                            st.play_pos_s = clamp_f64(tgt, 0.0, (tot - 0.02).max(0.0));
                            st.sync_playback_visuals(&ui, true);
                        }
                    }
                    _ => {}
                }
                return;
            }

            if k == "?" {
                ui.set_show_help(true);
                return;
            }
            match k.as_str() {
                "space" => {
                    if ui.get_mode() == 1 {
                        ui.invoke_on_play_toggle();
                    } else if ui.get_mode() == 2 {
                        if ui.get_live_active() {
                            ui.invoke_on_stop_live();
                        } else {
                            ui.invoke_on_start_live();
                        }
                    }
                }
                "left" | "right" => {
                    if ui.get_mode() == 1 {
                        let mut st = st_rc.borrow_mut();
                        if st.pcm_raw.is_none() {
                            return;
                        }
                        let delta = if k == "right" { 2.0 } else { -2.0 };
                        let tgt = st.play_pos_s + delta;
                        if st.audio.is_playing() {
                            st.seek_to_sec(tgt, false, &ui);
                        } else {
                            let tot = st.total_dur_s();
                            st.play_pos_s = clamp_f64(tgt, 0.0, (tot - 0.02).max(0.0));
                            st.sync_playback_visuals(&ui, true);
                        }
                    }
                }
                "[" if ui.get_mode() == 1 => ui.invoke_on_prev_take(),
                "]" if ui.get_mode() == 1 => ui.invoke_on_next_take(),
                "1" => ui.invoke_on_select_tab(0),
                "2" => ui.invoke_on_select_tab(1),
                "3" => ui.invoke_on_select_tab(2),
                "4" => ui.invoke_on_select_tab(3),
                "5" => ui.invoke_on_select_tab(4),
                _ => {}
            }
        });
    }

    let timer_20 = Timer::default();
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.tick_20ms(&ui);
                }
            }
        });
    }

    let timer_100 = Timer::default();
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        timer_100.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.tick_100ms(&ui);
                }
            }
        });
    }

    let _ = ui.run();
}
