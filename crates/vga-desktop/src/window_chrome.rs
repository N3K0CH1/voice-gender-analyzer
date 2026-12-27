//! Frameless Optical Glass desktop window controls, Linux display backend selection,
//! native winit drag-and-drop filename preview + multi-file take queueing, and occlusion gating.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, SharedString};
use vga_core::{ext_str, lang_idx, ui_str, U_LISTENING, X_AND_UNREADABLE_URI_ERROR};
use vga_ui::{
    AppActions, AppWindow, DirtyFlags, ModalState, PrefsState, StudioController, Theme,
    TooltipState,
};

use crate::host::DesktopHost;

#[cfg(target_os = "linux")]
pub fn select_linux_display_backend(cli_args: &vga_desktop::cli::CliArgs) {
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

/// Wires frameless titlebar drag/resize/min/max/close controls plus winit native events
/// (drag-and-drop filename preview, multi-file queue, cursor parallax, occlusion pause).
pub fn wire_desktop_window_chrome(ui: &AppWindow, ctrl: &Rc<RefCell<StudioController<DesktopHost>>>) {
    use slint::winit_030::{
        winit::{event::WindowEvent, window::ResizeDirection},
        EventResult, WinitWindowAccessor,
    };

    let last_cursor_px = Rc::new(Cell::new((0.0f64, 0.0f64)));
    let last_drag_down = Rc::new(Cell::new(None::<(Instant, (f64, f64))>));
    let last_dbl_max_at = Rc::new(Cell::new(None::<Instant>));

    let actions = ui.global::<AppActions>();
    {
        let uw = ui.as_weak();
        let cur_px = Rc::clone(&last_cursor_px);
        let drag_down = Rc::clone(&last_drag_down);
        let dbl_max = Rc::clone(&last_dbl_max_at);
        actions.on_start_window_drag(move || {
            if let Some(u) = uw.upgrade() {
                let now = Instant::now();
                let pos = cur_px.get();
                let max_dist = 8.0 * f64::from(u.window().scale_factor().max(1.0));
                let is_dbl = drag_down.get().is_some_and(|(prev, p0)| {
                    let dt_ok = now.duration_since(prev) <= Duration::from_millis(360);
                    let dx = pos.0 - p0.0;
                    let dy = pos.1 - p0.1;
                    dt_ok && (dx * dx + dy * dy).sqrt() <= max_dist
                });
                if is_dbl {
                    drag_down.set(None);
                    dbl_max.set(Some(now));
                    let next = !u.window().is_maximized();
                    u.window().set_maximized(next);
                    u.global::<Theme>().set_is_maximized(next);
                } else {
                    drag_down.set(Some((now, pos)));
                    let _ = u.window().with_winit_window(|ww| {
                        let _ = ww.drag_window();
                    });
                }
            }
        });
    }
    {
        let uw = ui.as_weak();
        actions.on_start_window_resize(move |edge| {
            let dir = match edge.as_str() {
                "n" => Some(ResizeDirection::North),
                "s" => Some(ResizeDirection::South),
                "e" => Some(ResizeDirection::East),
                "w" => Some(ResizeDirection::West),
                "nw" => Some(ResizeDirection::NorthWest),
                "ne" => Some(ResizeDirection::NorthEast),
                "sw" => Some(ResizeDirection::SouthWest),
                "se" => Some(ResizeDirection::SouthEast),
                _ => None,
            };
            if let (Some(u), Some(d)) = (uw.upgrade(), dir) {
                let _ = u.window().with_winit_window(|ww| {
                    let _ = ww.drag_resize_window(d);
                });
            }
        });
    }
    {
        let uw = ui.as_weak();
        actions.on_minimize_window(move || {
            if let Some(u) = uw.upgrade() {
                u.window().set_minimized(true);
            }
        });
    }
    {
        let uw = ui.as_weak();
        let dbl_max = Rc::clone(&last_dbl_max_at);
        actions.on_toggle_maximize(move || {
            if dbl_max
                .get()
                .is_some_and(|prev| prev.elapsed() <= Duration::from_millis(250))
            {
                dbl_max.set(None);
                return;
            }
            if let Some(u) = uw.upgrade() {
                let next = !u.window().is_maximized();
                u.window().set_maximized(next);
                u.global::<Theme>().set_is_maximized(next);
            }
        });
    }
    {
        let uw = ui.as_weak();
        actions.on_close_window(move || {
            if let Some(u) = uw.upgrade() {
                let _ = u.hide();
            }
        });
    }

    let c_rc = Rc::clone(ctrl);
    let ui_weak = ui.as_weak();
    let cur_px = Rc::clone(&last_cursor_px);
    let drag_down = Rc::clone(&last_drag_down);

    ui.window().on_winit_window_event(move |_win, event| match event {
        WindowEvent::Occluded(occl) => {
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.host.occluded = *occl;
            }
            EventResult::Propagate
        }
        WindowEvent::Moved(_) => {
            drag_down.set(None);
            EventResult::Propagate
        }
        WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
            drag_down.set(None);
            if let Some(ui) = ui_weak.upgrade() {
                ui.global::<Theme>()
                    .set_is_maximized(ui.window().is_maximized());
            }
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.dirty.insert(DirtyFlags::CHARTS);
                c.motion.wake();
            }
            EventResult::Propagate
        }
        WindowEvent::CursorMoved { position, .. } => {
            cur_px.set((position.x, position.y));
            if let Some(ui) = ui_weak.upgrade() {
                let sz = ui.window().size();
                if sz.width > 0 && sz.height > 0 {
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        c.motion.set_cursor_norm(
                            (position.x as f32 / sz.width as f32).clamp(0.0, 1.0),
                            (position.y as f32 / sz.height as f32).clamp(0.0, 1.0),
                        );
                    }
                }
            }
            EventResult::Propagate
        }
        WindowEvent::HoveredFile(path) => {
            if let Some(ui) = ui_weak.upgrade() {
                let blocked = c_rc
                    .try_borrow()
                    .map(|c| c.analyzing || c.is_capturing_effective() || c.host.has_active_dialog())
                    .unwrap_or(true);
                let modals = ui.global::<ModalState>();
                let prefs_g = ui.global::<PrefsState>();
                if !blocked
                    && !(modals.get_show_onboarding() && !prefs_g.get_identity_confirmed())
                {
                    let fname = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("");
                    modals.set_drop_filename(SharedString::from(fname));
                    ui.set_drop_hover(true);
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        c.motion.set_drop_hover(true);
                    }
                }
            }
            EventResult::PreventDefault
        }
        WindowEvent::HoveredFileCancelled => {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_drop_hover(false);
                ui.global::<ModalState>()
                    .set_drop_filename(SharedString::default());
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.motion.set_drop_hover(false);
                }
            }
            EventResult::PreventDefault
        }
        WindowEvent::Focused(focused) => {
            if let Some(ui) = ui_weak.upgrade() {
                if *focused {
                    ui.global::<Theme>()
                        .set_is_maximized(ui.window().is_maximized());
                } else {
                    drag_down.set(None);
                    ui.global::<TooltipState>().invoke_hide();
                    if ui.get_drop_hover() {
                        ui.set_drop_hover(false);
                        ui.global::<ModalState>()
                            .set_drop_filename(SharedString::default());
                    }
                    if let Ok(mut c) = c_rc.try_borrow_mut() {
                        if c.motion.has_magnetic_drag() {
                            c.motion.set_drop_hover(false);
                        }
                    }
                }
            }
            EventResult::Propagate
        }
        WindowEvent::MouseInput { .. } => {
            if let Some(ui) = ui_weak.upgrade() {
                if ui.get_drop_hover() {
                    ui.set_drop_hover(false);
                    ui.global::<ModalState>()
                        .set_drop_filename(SharedString::default());
                }
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    if c.motion.has_magnetic_drag() {
                        c.motion.set_drop_hover(false);
                    }
                }
            }
            EventResult::Propagate
        }
        WindowEvent::DroppedFile(path) => {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_drop_hover(false);
                let modals = ui.global::<ModalState>();
                modals.set_drop_filename(SharedString::default());
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    c.motion.set_drop_hover(false);
                }
                let prefs_g = ui.global::<PrefsState>();
                if modals.get_show_onboarding() && !prefs_g.get_identity_confirmed() {
                    return EventResult::PreventDefault;
                }
                if let Ok(mut c) = c_rc.try_borrow_mut() {
                    if c.host.has_active_dialog() {
                        return EventResult::PreventDefault;
                    }
                    if c.is_capturing_effective() {
                        let li = lang_idx(&c.prefs.lang);
                        c.set_toast(ui_str(li, U_LISTENING), true, 2600);
                        c.sync_to_ui(&ui);
                        return EventResult::PreventDefault;
                    }
                    if path.is_file() {
                        c.enqueue_drop_paths(vec![path.clone()], &ui);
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
