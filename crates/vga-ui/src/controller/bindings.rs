//! Re-entrancy-safe (`try_borrow_mut`) Slint callback wiring for `AppWindow` and `AppActions`.

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, SharedString};
use vga_core::clamp_f64;

use super::{DirtyFlags, StudioController};
use crate::chart_cache::{hist_dims, scrubber_dims, timeline_dims, RADAR_DIMS, VOWEL_DIMS, VTL_DIMS};
use crate::host::{ExportKind, PlatformHost};
use crate::{AppActions, AppWindow};

pub fn bind_ui_callbacks<H: PlatformHost + 'static>(
    ui: &AppWindow,
    ctrl: Rc<RefCell<StudioController<H>>>,
) {
    crate::icons::init_icons(ui);
    crate::theme_sync::sync_resolved_theme(ui);
    let actions = ui.global::<AppActions>();

    macro_rules! wire0 {
        ($method:ident, |$c:ident, $u:ident| $body:block) => {{
            let c_rc = Rc::clone(&ctrl);
            let u_w = ui.as_weak();
            actions.$method(move || {
                let Some($u) = u_w.upgrade() else { return };
                if let Ok(mut $c) = c_rc.try_borrow_mut() {
                    $body
                }
            });
        }};
    }

    macro_rules! wire1 {
        ($method:ident, |$c:ident, $u:ident, $a:ident| $body:block) => {{
            let c_rc = Rc::clone(&ctrl);
            let u_w = ui.as_weak();
            actions.$method(move |$a| {
                let Some($u) = u_w.upgrade() else { return };
                if let Ok(mut $c) = c_rc.try_borrow_mut() {
                    $body
                }
            });
        }};
    }

    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        ui.on_wake_worker(move || {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.drain_host_events(&u);
                c.poll_worker(&u);
                c.poll_export_worker(&u);
                c.poll_live_dsp_worker(&u);
            }
        });
    }

    wire0!(on_open_audio, |c, u| { c.request_open_audio(&u); });
    wire0!(on_go_live, |c, u| { c.enter_live_mode(&u); });
    wire1!(on_select_tab, |c, u, t| { c.select_tab(t, &u); });
    wire0!(on_open_settings_view, |c, u| { c.open_settings_view(&u); });
    wire1!(on_set_theme, |c, u, dark| { c.set_theme(dark, &u); });
    wire1!(on_set_accent_variant, |c, u, v| { c.set_accent_variant(v.as_str(), &u); });
    wire1!(on_set_high_contrast, |c, u, hc| { c.set_high_contrast(hc, &u); });
    wire1!(on_set_glow_intensity, |c, u, g| { c.set_glow_intensity(g.as_str(), &u); });
    wire1!(on_set_compact_density, |c, u, cd| { c.set_compact_density(cd, &u); });
    wire0!(on_toggle_compact_hero, |c, u| { c.toggle_compact_hero(&u); });
    wire0!(on_toggle_inspector, |c, u| { c.toggle_inspector(&u); });
    wire0!(on_toggle_focus_mode, |c, u| { c.toggle_focus_mode(&u); });
    wire0!(on_open_cmd_palette, |c, u| { c.open_cmd_palette(&u); });
    wire1!(on_cmd_query_changed, |c, u, q| { c.update_cmd_query(q.as_str(), &u); });
    wire1!(on_run_command, |c, u, id| { c.run_command(id.as_str(), &u); });

    wire1!(on_set_lang, |c, u, idx| {
        if idx < 0 {
            return;
        }
        c.set_language(idx as usize, &u);
    });
    wire1!(on_set_expl, |c, u, mode| { c.set_expl(mode.as_str(), &u); });
    wire1!(on_set_scale, |c, u, sc| { c.set_scale(sc, &u); });
    wire1!(on_set_identity, |c, u, id| { c.set_identity(id.as_str(), false, &u); });
    wire0!(on_cycle_goal, |c, u| { c.cycle_voice_goal(&u); });
    wire1!(on_pick_onboarding, |c, u, id| { c.set_identity(id.as_str(), true, &u); });

    wire0!(on_mic_prev, |c, u| {
        let n = c.host.devices().input_names.len().max(1);
        c.mic_dev_idx = (c.mic_dev_idx + n - 1) % n;
        c.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        c.sync_to_ui(&u);
    });
    wire0!(on_mic_next, |c, u| {
        let n = c.host.devices().input_names.len().max(1);
        c.mic_dev_idx = (c.mic_dev_idx + 1) % n;
        c.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        c.sync_to_ui(&u);
    });
    wire0!(on_out_prev, |c, u| {
        let n = c.host.devices().output_names.len().max(1);
        c.out_dev_idx = (c.out_dev_idx + n - 1) % n;
        c.dirty.insert(DirtyFlags::PREFS);
        c.sync_to_ui(&u);
    });
    wire0!(on_out_next, |c, u| {
        let n = c.host.devices().output_names.len().max(1);
        c.out_dev_idx = (c.out_dev_idx + 1) % n;
        c.dirty.insert(DirtyFlags::PREFS);
        c.sync_to_ui(&u);
    });
    wire1!(on_set_android_mic_mode, |c, u, m| { c.set_android_mic_mode(m, &u); });
    wire0!(on_toggle_boost, |c, u| { c.toggle_boost(&u); });
    wire0!(on_refresh_devices, |c, u| {
        c.refresh_devices();
        c.dirty.insert(DirtyFlags::LIVE);
        c.sync_to_ui(&u);
    });
    wire1!(on_set_autostop, |c, u, sec| {
        if !matches!(sec, 0 | 10 | 15 | 30 | 60) {
            return;
        }
        let c = &mut *c;
        c.prefs.auto_stop_s = sec;
        c.host.save_prefs(&c.prefs);
        c.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        c.sync_to_ui(&u);
    });
    wire1!(on_set_gate, |c, u, g| { c.set_gate(g, &u); });
    wire0!(on_reset_defaults, |c, u| { c.reset_defaults(&u); });

    wire0!(on_play_toggle, |c, u| { c.toggle_playback(&u); });
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_seek_transport(move |u_pos, is_drag| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                let (sw, _) = scrubber_dims(c.is_narrow_charts(&u));
                let bar_frac = ((u_pos * sw as f32 - 6.0) / (sw as f32 - 12.0).max(1.0)) as f64;
                let tot = c.total_dur_s();
                c.seek_to_sec(clamp_f64(bar_frac, 0.0, 1.0) * tot, is_drag, &u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_scrubber_hover(move |u_pos, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                let (sw, _) = scrubber_dims(c.is_narrow_charts(&u));
                c.hover.scrubber_x = if inside && (0.0..=1.0).contains(&u_pos) {
                    Some(u_pos * sw as f32)
                } else {
                    None
                };
                c.render_scrubber_to_ui(&u);
            }
        });
    }

    wire0!(on_prev_take, |c, u| {
        if let Some(cur) = c.take_ring.current {
            if cur > 0 {
                c.select_take(cur - 1, &u);
            }
        }
    });
    wire0!(on_next_take, |c, u| {
        if let Some(cur) = c.take_ring.current {
            if cur + 1 < c.take_ring.len() {
                c.select_take(cur + 1, &u);
            }
        }
    });
    wire1!(on_select_take, |c, u, i| {
        if i < 0 {
            return;
        }
        c.select_take(i as usize, &u);
    });
    wire1!(on_select_baseline_take, |c, u, i| {
        if i < 0 {
            return;
        }
        c.set_baseline_take(i as usize, &u);
    });
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_journey_hover_take(move |i, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                if i >= 0 {
                    c.set_journey_hover_owned(i as usize, inside, &u);
                } else if !inside {
                    c.set_journey_hover(None, &u);
                }
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_journey_sky_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.journey_sky_hover(nx, ny, inside, &u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_journey_sky_click(move |nx, ny| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.journey_sky_click(nx, ny, &u);
            }
        });
    }
    wire0!(on_toggle_journey_sky, |c, u| { c.toggle_journey_sky(&u); });

    wire0!(on_export_wav, |c, u| { c.export(ExportKind::Wav, &u); });
    wire0!(on_export_png, |c, u| { c.export(ExportKind::Png, &u); });
    wire0!(on_export_md, |c, u| { c.export(ExportKind::Markdown, &u); });
    wire0!(on_export_json, |c, u| { c.export(ExportKind::Json, &u); });
    wire0!(on_copy_report, |c, u| { c.copy_report_to_clipboard(&u); });

    wire1!(on_practice_drill, |c, u, idx| {
        if idx < 0 {
            return;
        }
        c.start_drill_practice(idx as usize, false, &u);
    });
    wire1!(on_practice_drill_focus, |c, u, idx| {
        if idx < 0 {
            return;
        }
        c.start_drill_practice(idx as usize, true, &u);
    });
    wire0!(on_dismiss_drill, |c, u| {
        c.active_drill = None;
        c.dirty.insert(DirtyFlags::PREFS);
        c.sync_to_ui(&u);
    });
    wire1!(on_select_prompt, |c, u, idx| {
        if idx < 0 {
            return;
        }
        let c = &mut *c;
        c.prefs.prompt_idx = (idx as usize).min(3);
        c.host.save_prefs(&c.prefs);
        c.dirty.insert(DirtyFlags::PREFS);
        c.sync_to_ui(&u);
    });

    wire0!(on_start_live, |c, u| { c.start_live_recording(&u); });
    wire0!(on_stop_live, |c, u| { c.spawn_analyze_live(&u); });
    wire0!(on_cancel_live, |c, u| { c.cancel_or_leave_live(&u); });
    wire0!(on_dismiss_toast, |c, u| {
        c.toast_msg.clear();
        c.toast_until = None;
        u.set_toast_msg(SharedString::default());
    });

    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_pillar_hover(move |idx, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                if idx >= 0 {
                    c.set_pillar_hover_owned(idx as usize, inside, &u);
                } else if !inside {
                    c.set_pillar_hover(None, &u);
                }
            }
        });
    }

    // Interactive chart hover & click callbacks
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_radar_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.hover.radar = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * RADAR_DIMS.0 as f32, ny * RADAR_DIMS.1 as f32))
                } else {
                    None
                };
                c.render_radar_to_ui(&u);
                c.motion.wake();
                c.sync_motion_inputs(&u);
                c.render_kinetic_canvases_to_ui(&u, false);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_radar_click(move |nx, ny| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.hover.radar = Some((nx * RADAR_DIMS.0 as f32, ny * RADAR_DIMS.1 as f32));
                c.render_radar_to_ui(&u);
                if let Some(axis) = c.hover.radar_axis {
                    let target_tab = match axis {
                        0 => 2,
                        1 | 2 => 3,
                        _ => 4,
                    };
                    c.select_tab(target_tab, &u);
                } else {
                    c.hover.radar = None;
                    c.render_radar_to_ui(&u);
                }
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_timeline_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                let (tw, th) = timeline_dims(c.is_narrow_charts(&u));
                if inside && nx >= 0.0 && ny >= 0.0 {
                    c.hover.timeline = Some((nx * tw as f32, ny * th as f32));
                } else {
                    c.hover.timeline = None;
                    if nx < 0.0 && ny < 0.0 {
                        c.hover.timeline_scrubbing = false;
                    }
                }
                c.render_pitch_timeline_to_ui(&u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_timeline_seek(move |nx, ny, is_drag| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.ensure_timeline_ready(&u);
                let (tw, th) = timeline_dims(c.is_narrow_charts(&u));
                let px = nx * tw as f32;
                let py = ny * th as f32;
                let px0 = c.hover.timeline_plot_x;
                let pw = c.hover.timeline_plot_w.max(1.0);
                let in_plot = px >= px0 - 6.0
                    && px <= px0 + pw + 6.0
                    && (24.0..=(th as f32 - 22.0)).contains(&py);
                if is_drag {
                    if !c.hover.timeline_scrubbing {
                        if !in_plot {
                            return;
                        }
                        c.hover.timeline_scrubbing = true;
                    }
                } else {
                    let was = c.hover.timeline_scrubbing;
                    c.hover.timeline_scrubbing = false;
                    if !was && !in_plot {
                        return;
                    }
                }
                let u_frac = ((px - px0) / pw).clamp(0.0, 1.0) as f64;
                let tmax = c.hover.timeline_tmax.max(0.1);
                c.hover.timeline = Some((px, py));
                c.seek_to_sec(u_frac * tmax, is_drag, &u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_hist_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                let (hw, hh) = hist_dims(c.is_narrow_charts(&u));
                c.hover.hist = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * hw as f32, ny * hh as f32))
                } else {
                    None
                };
                c.render_pitch_hist_to_ui(&u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_vowel_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.hover.vowel = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * VOWEL_DIMS.0 as f32, ny * VOWEL_DIMS.1 as f32))
                } else {
                    None
                };
                c.render_vowel_to_ui(&u);
            }
        });
    }
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_vtl_hover(move |nx, ny, inside| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.hover.vtl = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * VTL_DIMS.0 as f32, ny * VTL_DIMS.1 as f32))
                } else {
                    None
                };
                c.render_vtl_to_ui(&u);
            }
        });
    }
    wire1!(on_seek_segment, |c, u, idx| {
        if idx < 0 {
            return;
        }
        let ts = c
            .result
            .as_ref()
            .and_then(|r| r.segments.get(idx as usize))
            .map(|sg| sg.t_start);
        if let Some(t) = ts {
            c.seek_to_sec(t, false, &u);
        }
    });
    {
        let c_rc = Rc::clone(&ctrl);
        let u_w = ui.as_weak();
        actions.on_key_shortcut(move |key, ctrl_mod| {
            let Some(u) = u_w.upgrade() else { return };
            if let Ok(mut c) = c_rc.try_borrow_mut() {
                c.handle_key_shortcut(key.as_str(), ctrl_mod, &u);
            }
        });
    }
}
