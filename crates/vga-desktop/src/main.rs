//! Voice Gender & Acoustic Analyzer — Thin Rust + Slint Desktop Studio Entry Point
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod gpu_bridge;
mod host;
mod window_chrome;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};
use vga_app::prefs::load_prefs;
use vga_core::VGA_APP_VERSION;
use vga_desktop::cli::{parse_cli_args, print_cli_usage, run_cli_mode};
use vga_desktop::platform;
use vga_desktop::self_test::run_headless_self_test;
use vga_ui::{bind_ui_callbacks, studio_icon_image, AppWindow, LayoutState, StudioController};

use crate::gpu_bridge::GpuBridge;
use crate::host::DesktopHost;
use crate::window_chrome::wire_desktop_window_chrome;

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
        || cli_args.show_license
        || cli_args.self_test
    {
        platform::attach_parent_console();
    }

    if cli_args.show_version {
        use std::io::Write;
        let _ = std::io::stdout().write_all(
            format!(
                "Voice Gender & Acoustic Analyzer {VGA_APP_VERSION} (Author: N3K0CH1, Rust + Slint)\n\
Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0\n"
            )
            .as_bytes(),
        );
        return;
    }
    if cli_args.show_license {
        use std::io::Write;
        let _ = std::io::stdout().write_all(
            format!(
                "Voice Gender & Acoustic Analyzer {VGA_APP_VERSION}\n\
Copyright (C) 2026 N3K0CH1\n\
License: GNU General Public License v3.0 (GPL-3.0) with Section 7(b)/(c) Attribution Notice\n\
See LICENSE and NOTICE for complete license and third-party dependency terms.\n\n\
{}\n",
                vga_tokens::FONT_OFL_NOTICES
            )
            .as_bytes(),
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
    window_chrome::select_linux_display_backend(&cli_args);

    let ui = match AppWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Failed to initialize native GUI window: {e}");
            std::process::exit(1);
        }
    };
    ui.set_app_icon(studio_icon_image(128));
    ui.global::<LayoutState>()
        .set_use_native_frame(cli_args.native_frame);
    let titlebar_synced = platform::sync_windows_dark_titlebar(ui.window(), prefs.dark);

    let host = DesktopHost::new(&prefs, titlebar_synced);
    let ctrl = Rc::new(RefCell::new(StudioController::new(host, prefs)));
    ctrl.borrow_mut().init_ui(&ui);
    bind_ui_callbacks(&ui, Rc::clone(&ctrl));

    let gpu_bridge = GpuBridge::attach(&ui, &ctrl);
    wire_desktop_window_chrome(&ui, &ctrl);

    if let Some(ref path_str) = cli_args.input_path {
        ctrl.borrow_mut()
            .spawn_analyze_file(PathBuf::from(path_str), &ui);
    }

    let timer_20 = Timer::default();
    {
        let c_rc = Rc::clone(&ctrl);
        let ui_weak = ui.as_weak();
        let gpu = gpu_bridge.clone();
        timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    if c.host.has_pending_dialog_rx()
                        || c.needs_20ms_timer(&ui)
                        || !c.host.win_titlebar_synced
                        || gpu.needs_bind(&c)
                    {
                        c.tick_20ms(&ui);
                        let rebound = gpu.sync(&ui, &mut c);
                        if c.gpu_managed_canvases
                            && !c.host.occluded
                            && (c.motion.is_active() || rebound)
                        {
                            ui.window().request_redraw();
                        }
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
