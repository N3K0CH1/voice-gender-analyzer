//! Voice Gender & Acoustic Analyzer v2.0.0 — Rust + Slint Desktop Studio
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod audio;
mod cli;
mod platform;
mod state;
mod ui_model;

use std::cell::RefCell;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};
use vga_charts::{
    render_live_charts, render_pitch_histogram, render_pitch_timeline, render_radar,
    render_report_card_png, render_studio_icon_rgba, render_vowel_space, render_vtl_ladder,
    render_waveform_scrubber, render_welcome_wave, LiveHistoryPoint,
};
use vga_core::{
    analyze_audio, clamp_f64, encode_png_rgba_mem, prepare_audio_from_pcm, LiveSnapshot,
    VGA_APP_VERSION, VGA_LANG_CODES,
};

use crate::cli::{parse_cli_args, print_cli_usage, run_cli_mode, CliArgs};
use crate::platform::{load_prefs, save_prefs};
use crate::state::DesktopState;
use crate::ui_model::studio_icon_image;

slint::include_modules!();

#[cfg(target_os = "windows")]
fn attach_parent_console_if_needed(args: &[String]) {
    if args.len() > 1 {
        #[link(name = "kernel32")]
        extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        unsafe {
            let _ = AttachConsole(u32::MAX); // ATTACH_PARENT_PROCESS = -1
        }
    }
}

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
        Ok(r) => r,
        Err(e) => {
            eprintln!("Self-test analysis failed: {e}");
            return 1;
        }
    };
    if res.female_pct < 55.0 {
        eprintln!("Self-test unexpected score: {:.1}%", res.female_pct);
        return 1;
    }

    // 2. Render every chart + studio icon + dark & light 1400x1540 PNG report cards
    let icon = render_studio_icon_rgba(256);
    let wave = render_welcome_wave(680, 150, true, 1.2);
    let scrub = render_waveform_scrubber(&res, 640, 34, true, 1.1, dur, None);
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

    // 3. Optionally dump PNG verification frames (including full Slint software-rendered GUI!)
    if let Some(ref dump_dir) = args.dump_dir {
        let dir = Path::new(dump_dir);
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("Failed to create dump dir {}: {e}", dir.display());
            return 1;
        }
        let _ = std::fs::write(dir.join("report_card_dark.png"), &report_dark);
        let _ = std::fs::write(dir.join("report_card_light.png"), &report_light);
        if let Some(p) = encode_png_rgba_mem(&icon, 256, 256) {
            let _ = std::fs::write(dir.join("studio_icon_256.png"), p);
        }
        let unpremul_save = |name: &str, rgba: &[u8], w: u32, h: u32| {
            let mut straight = vec![0u8; rgba.len()];
            for (dst, src) in straight
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(rgba.as_chunks::<4>().0.iter())
            {
                let a = src[3];
                if a == 255 {
                    dst.copy_from_slice(src);
                } else if a > 0 {
                    let af = 255.0 / a as f32;
                    dst[0] = (src[0] as f32 * af).min(255.0) as u8;
                    dst[1] = (src[1] as f32 * af).min(255.0) as u8;
                    dst[2] = (src[2] as f32 * af).min(255.0) as u8;
                    dst[3] = a;
                }
            }
            if let Some(p) = encode_png_rgba_mem(&straight, w, h) {
                let _ = std::fs::write(dir.join(name), p);
            }
        };
        unpremul_save("chart_welcome.png", &wave.rgba, wave.width, wave.height);
        unpremul_save("chart_scrubber.png", &scrub.rgba, scrub.width, scrub.height);
        unpremul_save("chart_radar.png", &radar.rgba, radar.width, radar.height);
        unpremul_save("chart_pitch_timeline.png", &pt.rgba, pt.width, pt.height);
        unpremul_save("chart_pitch_hist.png", &ph.rgba, ph.width, ph.height);
        unpremul_save("chart_vowel_space.png", &vw.rgba, vw.width, vw.height);
        unpremul_save("chart_vtl_ladder.png", &vtl.rgba, vtl.width, vtl.height);
        unpremul_save("chart_live_monitor.png", &live.rgba, live.width, live.height);
    }

    // 4. Headless Slint software-renderer verification (proves Slint layout & UI tree render cleanly without X11/Wayland!)
    let sw_ok = verify_slint_software_render(&res, args.dump_dir.as_deref());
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

fn verify_slint_software_render(res: &vga_core::VgaResult, dump_dir: Option<&str>) -> bool {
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

    let sw_win = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    let _ = slint::platform::set_platform(Box::new(HeadlessPlatform {
        window: sw_win.clone(),
    }));
    let Ok(ui) = AppWindow::new() else {
        return false;
    };
    sw_win.set_size(PhysicalSize::new(1220, 880));

    let mut prefs = platform::DesktopPrefs {
        identity: "female".to_string(),
        identity_confirmed: true,
        expl: "combined".to_string(),
        ..platform::DesktopPrefs::default()
    };
    let mut st = DesktopState::new_headless(prefs.clone());
    st.result = Some(res.clone());
    st.proc_ms = 18.4;
    st.analysis_date = "2026-12-23 14:00:00".to_string();
    st.mode = 1;
    st.active_tab = 0;
    ui.set_app_icon(studio_icon_image(64));

    let mut frame_buf = vec![Rgb8Pixel::new(0, 0, 0); 1220 * 880];
    let mut render_and_maybe_save = |st: &mut DesktopState, name: Option<&str>| -> bool {
        st.sync_to_ui(&ui);
        slint::platform::update_timers_and_animations();
        sw_win.draw_if_needed(|renderer| {
            renderer.render(&mut frame_buf, 1220);
        });
        let non_black = frame_buf
            .iter()
            .filter(|p| p.r > 20 || p.g > 20 || p.b > 20)
            .count();
        if non_black < 10_000 {
            return false;
        }
        if let (Some(dir), Some(fname)) = (dump_dir, name) {
            let mut rgb = Vec::with_capacity(1220 * 880 * 3);
            for p in &frame_buf {
                rgb.push(p.r);
                rgb.push(p.g);
                rgb.push(p.b);
            }
            if let Some(png) = vga_core::encode_png_rgb_mem(&rgb, 1220, 880) {
                let _ = std::fs::write(Path::new(dir).join(fname), png);
            }
        }
        true
    };

    // Capture Dark Overview, Light Overview, Coaching, Pitch, Resonance, Details, Live Studio, Settings, Help
    if !render_and_maybe_save(&mut st, Some("gui_overview_dark.png")) {
        return false;
    }
    st.active_tab = 1;
    if !render_and_maybe_save(&mut st, Some("gui_coaching_dark.png")) {
        return false;
    }
    st.active_tab = 2;
    if !render_and_maybe_save(&mut st, Some("gui_pitch_dark.png")) {
        return false;
    }
    st.active_tab = 3;
    if !render_and_maybe_save(&mut st, Some("gui_resonance_dark.png")) {
        return false;
    }
    st.active_tab = 4;
    if !render_and_maybe_save(&mut st, Some("gui_details_dark.png")) {
        return false;
    }
    st.mode = 2;
    if !render_and_maybe_save(&mut st, Some("gui_live_dark.png")) {
        return false;
    }
    st.mode = 0;
    if !render_and_maybe_save(&mut st, Some("gui_welcome_dark.png")) {
        return false;
    }
    // Light theme Overview
    prefs.dark = false;
    st.prefs.dark = false;
    st.mode = 1;
    st.active_tab = 0;
    if !render_and_maybe_save(&mut st, Some("gui_overview_light.png")) {
        return false;
    }
    // Settings & Help modals
    st.prefs.dark = true;
    ui.set_show_settings(true);
    if !render_and_maybe_save(&mut st, Some("gui_settings_dark.png")) {
        return false;
    }
    ui.set_show_settings(false);
    ui.set_show_help(true);
    if !render_and_maybe_save(&mut st, Some("gui_help_dark.png")) {
        return false;
    }
    ui.set_show_help(false);

    // Compact viewport + 150% UI scale verification (exercises 2nd-row HeaderBar tabs & compact cards)
    sw_win.set_size(PhysicalSize::new(900, 700));
    st.prefs.ui_scale_pct = 150;
    st.mode = 1;
    st.active_tab = 0;
    st.sync_to_ui(&ui);
    slint::platform::update_timers_and_animations();
    let mut compact_buf = vec![Rgb8Pixel::new(0, 0, 0); 900 * 700];
    sw_win.draw_if_needed(|renderer| {
        renderer.render(&mut compact_buf, 900);
    });
    let compact_non_black = compact_buf
        .iter()
        .filter(|p| p.r > 20 || p.g > 20 || p.b > 20)
        .count();
    if compact_non_black < 10_000 {
        return false;
    }
    if let Some(dir) = dump_dir {
        let mut rgb = Vec::with_capacity(900 * 700 * 3);
        for p in &compact_buf {
            rgb.push(p.r);
            rgb.push(p.g);
            rgb.push(p.b);
        }
        if let Some(png) = vga_core::encode_png_rgb_mem(&rgb, 900, 700) {
            let _ = std::fs::write(Path::new(dir).join("gui_overview_compact.png"), png);
        }
    }
    true
}

fn step_scale(cur: i32, dir: i32) -> i32 {
    const PRESETS: [i32; 5] = [100, 115, 125, 150, 175];
    if dir == 0 {
        return 100;
    }
    let idx = PRESETS.iter().position(|&p| p == cur).unwrap_or(0) as i32;
    let next = (idx + dir).clamp(0, (PRESETS.len() - 1) as i32) as usize;
    PRESETS[next]
}

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();

    #[cfg(target_os = "windows")]
    attach_parent_console_if_needed(&raw_args);

    let cli_args = match parse_cli_args(&raw_args) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(1);
        }
    };

    if cli_args.show_version {
        println!(
            "Voice Gender & Acoustic Analyzer {VGA_APP_VERSION} (Author: N3K0CH1, Rust + Slint)\n\
Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0"
        );
        return;
    }
    if cli_args.show_help {
        print_cli_usage(raw_args.first().map(|s| s.as_str()).unwrap_or("VoiceGenderAnalyzer"));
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
    if cli_args.prefer_wl {
        use slint::winit_030::{
            winit::{event_loop::EventLoop, platform::wayland::EventLoopBuilderExtWayland},
            SlintEvent,
        };
        let mut elb = EventLoop::<SlintEvent>::with_user_event();
        elb.with_wayland();
        if let Err(e) = slint::BackendSelector::new()
            .backend_name("winit".into())
            .with_winit_event_loop_builder(elb)
            .select()
        {
            eprintln!("Warning: could not force Wayland backend ({e}); using default display backend.");
        }
    }

    let ui = match AppWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Failed to initialize native GUI window: {e}");
            std::process::exit(1);
        }
    };
    ui.set_app_icon(studio_icon_image(64));

    let state = Rc::new(RefCell::new(DesktopState::new(prefs)));
    {
        let mut st = state.borrow_mut();
        st.sync_to_ui(&ui);
        if !st.prefs.identity_confirmed {
            ui.set_show_onboarding(true);
        }
    }

    // Native drag-and-drop audio/media files onto the window (Linux X11/Wayland, Windows, macOS)
    {
        use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.window().on_winit_window_event(move |_win, event| {
            if let WindowEvent::DroppedFile(path) = event {
                if let Some(ui) = ui_weak.upgrade() {
                    if ui.get_is_analyzing()
                        || (ui.get_show_onboarding() && !ui.get_identity_confirmed())
                    {
                        return EventResult::PreventDefault;
                    }
                    let mut st = st_rc.borrow_mut();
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
                return EventResult::PreventDefault;
            }
            EventResult::Propagate
        });
    }

    // Open audio file passed directly on command line
    if let Some(ref path_str) = cli_args.input_path {
        let mut st = state.borrow_mut();
        st.spawn_analyze_file(PathBuf::from(path_str), &ui);
    }

    // Wire all UI Callbacks
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_open_audio(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let title = ui.get_s().open_audio.to_string();
            if let Some(path) = platform::open_audio_file_dialog(&title) {
                st_rc.borrow_mut().spawn_analyze_file(path, &ui);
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
            if st.mode == 2 {
                if st.audio.is_capturing() {
                    st.audio.stop_capture();
                }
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
            st.refresh_devices();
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
            st.prefs.ui_scale_pct = cli::normalize_scale_pct(sc);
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
            let gi = (g as usize).min(2);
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
            st_rc.borrow_mut().reset_defaults(&ui);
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
        ui.on_on_prev_take(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let mut st = st_rc.borrow_mut();
            if let Some(cur) = st.cur_take {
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
            if let Some(cur) = st.cur_take {
                if cur + 1 < st.takes.len() {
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
            let pending = st_rc.borrow_mut().prepare_export_wav(&ui);
            if let Some(exp) = pending {
                if let Some(path) = platform::save_file_dialog(
                    &exp.title,
                    &exp.default_name,
                    exp.filter_name,
                    exp.ext,
                ) {
                    st_rc.borrow_mut().finish_export_write(&path, exp, &ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_png(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let pending = st_rc.borrow_mut().prepare_export_png(&ui);
            if let Some(exp) = pending {
                if let Some(path) = platform::save_file_dialog(
                    &exp.title,
                    &exp.default_name,
                    exp.filter_name,
                    exp.ext,
                ) {
                    st_rc.borrow_mut().finish_export_write(&path, exp, &ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_md(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let pending = st_rc.borrow().prepare_export_report(false);
            if let Some(exp) = pending {
                if let Some(path) = platform::save_file_dialog(
                    &exp.title,
                    &exp.default_name,
                    exp.filter_name,
                    exp.ext,
                ) {
                    st_rc.borrow_mut().finish_export_write(&path, exp, &ui);
                }
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        ui.on_on_export_json(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let pending = st_rc.borrow().prepare_export_report(true);
            if let Some(exp) = pending {
                if let Some(path) = platform::save_file_dialog(
                    &exp.title,
                    &exp.default_name,
                    exp.filter_name,
                    exp.ext,
                ) {
                    st_rc.borrow_mut().finish_export_write(&path, exp, &ui);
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

    // Interactive Chart Hover & Click Callbacks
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
                    0 => 2,      // Pitch -> Pitch & Trend
                    1 | 2 => 3,  // VTL / Vowels -> Resonance
                    _ => 4,      // Softness / Sibilants -> Details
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
            if inside && nx >= 0.0 && ny >= 0.0 {
                st.hover.timeline = Some((nx * 1140.0, ny * 340.0));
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
            let px = nx * 1140.0;
            let py = ny * 340.0;
            let px0 = st.hover.timeline_plot_x;
            let pw = st.hover.timeline_plot_w.max(1.0);
            let in_plot = px >= px0 - 6.0 && px <= px0 + pw + 6.0 && (28.0..=316.0).contains(&py);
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
            st.hover.hist = if inside && nx >= 0.0 && ny >= 0.0 {
                Some((nx * 1140.0, ny * 290.0))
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

    // Global Keyboard Shortcuts (1:1 v1.5.4 Parity)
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
                    "r" | "l" => ui.invoke_on_go_live(),
                    "e" => {
                        if ui.get_can_export() {
                            ui.set_show_export_menu(!ui.get_show_export_menu());
                        }
                    }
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

            if k == "f1" || k == "?" {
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

    // 20ms Animation, Playhead, Toast, Meter & Worker Poll Timer
    let timer_20 = Timer::default();
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
            if let Some(ui) = ui_weak.upgrade() {
                st_rc.borrow_mut().tick_20ms(&ui);
            }
        });
    }

    // 100ms Live Microphone Evaluation & Auto-Stop Timer
    let timer_100 = Timer::default();
    {
        let st_rc = Rc::clone(&state);
        let ui_weak = ui.as_weak();
        timer_100.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            if let Some(ui) = ui_weak.upgrade() {
                st_rc.borrow_mut().tick_100ms(&ui);
            }
        });
    }

    let _ = ui.run();
}
