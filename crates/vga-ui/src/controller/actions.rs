//! User preferences mutations, Vocal Core v3 Optical Glass actions, Command Palette,
//! exports, clipboard copy, navigation, keyboard shortcuts, and host event draining.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, SharedString};
use vga_app::prefs::{capture_local_datetime, normalize_scale_pct, step_scale};
use vga_app::session::{build_export_wav_bytes, cycle_goal};
use vga_charts::render_report_card_png;
use vga_core::{
    desk_str, fmt_c_template, format_json, format_markdown_ex, lang_idx, ui_str, FmtArg,
    DS_GOAL_TOAST_FMT, DS_MODE_TOAST, DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB, DS_RESET_TOAST,
    U_ANALYZING, U_COPIED, U_EXP_AUDIO_T, U_EXP_IMG_T, U_EXP_JSON_T, U_EXP_TXT_T, U_LISTENING,
    U_SYS_DEF, U_TOAST_EXPORT_CANCELLED, U_TOAST_NEED_AUDIO, U_TOAST_SAVED_AUD,
    U_TOAST_SAVED_IMG, U_TOAST_SAVED_JSON, U_TOAST_SAVED_TXT, U_TOAST_SAVE_ERR, VGA_LANG_CODES,
};

use super::{DirtyFlags, ResultTab, StudioController, StudioMode};
use crate::host::{ExportKind, ExportPayload, HostEvent, PlatformHost};
use crate::shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
use crate::ui_model::{build_command_items, CommandPaletteContext};
use crate::{AppWindow, I18n, LayoutState, ModalState, PrefsState, ResultState};

impl<H: PlatformHost> StudioController<H> {
    pub fn set_identity(&mut self, id: &str, close_onboarding: bool, ui: &AppWindow) {
        if !matches!(id, "" | "female" | "male" | "nonbinary") {
            return;
        }
        if self.prefs.identity != id {
            self.breakthrough_active = false;
            self.goal_streak_s = 0.0;
        }
        self.prefs.identity = id.to_string();
        if !id.is_empty() || close_onboarding {
            self.prefs.identity_confirmed = true;
        }
        self.refresh_active_drill();
        self.host.save_prefs(&self.prefs);
        if close_onboarding {
            ui.global::<ModalState>().set_show_onboarding(false);
        }
        self.notify_identity_changed(id);
        self.motion.wake();
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::RESULT_MODELS)
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn cycle_voice_goal(&mut self, ui: &AppWindow) {
        let next = cycle_goal(&self.prefs.identity);
        self.set_identity(next, false, ui);
    }

    pub fn set_language(&mut self, idx: usize, ui: &AppWindow) {
        if idx >= VGA_LANG_CODES.len() {
            return;
        }
        self.prefs.lang = VGA_LANG_CODES[idx].to_string();
        let li = lang_idx(&self.prefs.lang);
        self.host.relabel_sys_default(ui_str(li, U_SYS_DEF));
        self.refresh_active_drill();
        self.host.save_prefs(&self.prefs);
        self.dirty = DirtyFlags::ALL;
        self.sync_to_ui(ui);
    }

    pub fn set_theme(&mut self, dark: bool, ui: &AppWindow) {
        self.prefs.dark = dark;
        self.host.save_prefs(&self.prefs);
        self.host.on_theme_changed(ui, dark);
        self.motion.wake();
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::RESULT_MODELS)
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn set_accent_variant(&mut self, variant: &str, ui: &AppWindow) {
        if !matches!(variant, "prism" | "aurora" | "velvet" | "mint" | "mono") {
            return;
        }
        self.prefs.accent_variant = variant.to_string();
        self.host.save_prefs(&self.prefs);
        self.motion.wake();
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn set_high_contrast(&mut self, hc: bool, ui: &AppWindow) {
        self.prefs.high_contrast = hc;
        self.host.save_prefs(&self.prefs);
        self.motion.wake();
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn set_glow_intensity(&mut self, glow: &str, ui: &AppWindow) {
        if !matches!(glow, "none" | "subtle" | "vivid" | "ultra") {
            return;
        }
        self.prefs.glow_intensity = glow.to_string();
        self.host.save_prefs(&self.prefs);
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        self.sync_to_ui(ui);
    }

    pub fn set_compact_density(&mut self, compact: bool, ui: &AppWindow) {
        self.prefs.compact_density = compact;
        self.host.save_prefs(&self.prefs);
        self.dirty.insert(DirtyFlags::PREFS);
        self.sync_to_ui(ui);
    }

    pub fn toggle_compact_hero(&mut self, ui: &AppWindow) {
        self.prefs.compact_hero = !self.prefs.compact_hero;
        self.host.save_prefs(&self.prefs);
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS);
        self.sync_to_ui(ui);
    }

    pub fn toggle_inspector(&mut self, ui: &AppWindow) {
        self.prefs.inspector_open = !self.prefs.inspector_open;
        self.host.save_prefs(&self.prefs);
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        self.sync_to_ui(ui);
    }

    pub fn toggle_focus_mode(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        let entering = !self.focus_mode;
        self.clear_hovers();
        if entering {
            self.stop_playback_now();
            self.sync_playback_visuals(ui, true);
        } else if self.is_capturing_effective() {
            self.mode = StudioMode::Live;
            ui.invoke_scroll_content_top();
        } else if self.mode != StudioMode::Result {
            self.stop_playback_now();
            self.sync_playback_visuals(ui, true);
        }
        self.focus_mode = entering;
        self.motion.set_focus_mode(self.focus_mode);
        ui.global::<ModalState>().invoke_close_all();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        if !entering && !self.is_capturing_effective() && self.result.is_some() {
            self.dirty
                .insert(DirtyFlags::RESULT_MODELS.union(DirtyFlags::CHARTS));
        }
        self.sync_to_ui(ui);
    }

    pub fn open_settings_view(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        if self.is_capturing_effective() {
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_LISTENING), true, 2600);
            self.sync_to_ui(ui);
            return;
        }
        let target = if self.mode == StudioMode::Settings && !self.focus_mode {
            self.home_mode()
        } else {
            StudioMode::Settings
        };
        self.transition_mode(target, ui);
    }

    fn command_palette_ctx(&self, ui: &AppWindow) -> CommandPaletteContext {
        let layout = ui.global::<LayoutState>();
        let in_result = self.mode == StudioMode::Result && !self.focus_mode;
        let can_toggle_hero =
            in_result && self.active_tab != ResultTab::Journey && !layout.get_compact_layout();
        let can_toggle_inspector = in_result && layout.get_inner_width() >= 1120.0;
        let busy_or_capturing =
            self.analyzing || self.is_capturing_effective() || self.export_rx.is_some();
        let (can_prev_take, can_next_take) = match self.take_ring.current {
            Some(cur) if self.take_ring.len() >= 2 => (cur > 0, cur + 1 < self.take_ring.len()),
            _ => (false, false),
        };
        CommandPaletteContext {
            has_result: self.result.is_some(),
            has_audio: self.pcm_raw.is_some(),
            can_prev_take,
            can_next_take,
            dark: self.prefs.dark,
            inspector_open: self.prefs.inspector_open,
            can_toggle_hero,
            can_toggle_inspector,
            busy_or_capturing,
        }
    }

    pub fn open_cmd_palette(&mut self, ui: &AppWindow) {
        let modals = ui.global::<ModalState>();
        let next = !modals.get_show_cmd_palette();
        modals.invoke_close_all();
        if next {
            modals.set_cmd_query(SharedString::default());
            modals.set_cmd_selected_idx(0);
            let ctx = self.command_palette_ctx(ui);
            modals.set_cmd_items(build_command_items("", &self.prefs.lang, ctx));
            modals.set_show_cmd_palette(true);
        }
    }

    pub fn update_cmd_query(&mut self, query: &str, ui: &AppWindow) {
        let modals = ui.global::<ModalState>();
        modals.set_cmd_selected_idx(0);
        let ctx = self.command_palette_ctx(ui);
        modals.set_cmd_items(build_command_items(query, &self.prefs.lang, ctx));
    }

    pub fn run_command(&mut self, id: &str, ui: &AppWindow) {
        match id {
            "open" => self.request_open_audio(ui),
            "live" => self.enter_live_mode(ui),
            "focus" => self.toggle_focus_mode(ui),
            "theme" => self.set_theme(!self.prefs.dark, ui),
            "settings" => self.open_settings_view(ui),
            "help" => ui.global::<ModalState>().set_show_help(true),
            "hc" => self.set_high_contrast(!self.prefs.high_contrast, ui),
            "density" => self.set_compact_density(!self.prefs.compact_density, ui),
            "boost" => self.toggle_boost(ui),
            "expl:cycle" => {
                let next = match self.prefs.expl.as_str() {
                    "beginner" => "combined",
                    "combined" => "expert",
                    _ => "beginner",
                };
                self.set_expl(next, ui);
            }
            "goal:cycle" => self.cycle_voice_goal(ui),
            "play" if self.result.is_some() && self.pcm_raw.is_some() && !self.is_capturing_effective() => {
                if self.mode != StudioMode::Result {
                    self.transition_mode(StudioMode::Result, ui);
                }
                self.toggle_playback(ui);
            }
            "take:prev" if self.result.is_some() && !self.is_capturing_effective() => {
                if let Some(cur) = self.take_ring.current {
                    if cur > 0 {
                        if self.mode != StudioMode::Result {
                            self.transition_mode(StudioMode::Result, ui);
                        }
                        self.select_take(cur - 1, ui);
                    }
                }
            }
            "take:next" if self.result.is_some() && !self.is_capturing_effective() => {
                if let Some(cur) = self.take_ring.current {
                    if cur + 1 < self.take_ring.len() {
                        if self.mode != StudioMode::Result {
                            self.transition_mode(StudioMode::Result, ui);
                        }
                        self.select_take(cur + 1, ui);
                    }
                }
            }
            "inspector"
                if self.mode == StudioMode::Result
                    && !self.focus_mode
                    && self.result.is_some()
                    && ui.global::<LayoutState>().get_inner_width() >= 1120.0 =>
            {
                self.toggle_inspector(ui)
            }
            "hero"
                if self.mode == StudioMode::Result
                    && !self.focus_mode
                    && self.result.is_some()
                    && self.active_tab != ResultTab::Journey
                    && !ui.global::<LayoutState>().get_compact_layout() =>
            {
                self.toggle_compact_hero(ui)
            }
            "export:png" => self.export(ExportKind::Png, ui),
            "export:wav" => self.export(ExportKind::Wav, ui),
            "export:md" => self.export(ExportKind::Markdown, ui),
            "export:json" => self.export(ExportKind::Json, ui),
            "copy" => self.copy_report_to_clipboard(ui),
            "tab:0" => self.select_tab(0, ui),
            "tab:1" => self.select_tab(1, ui),
            "tab:2" => self.select_tab(2, ui),
            "tab:3" => self.select_tab(3, ui),
            "tab:4" => self.select_tab(4, ui),
            "tab:5" => self.select_tab(5, ui),
            _ if id.starts_with("atmo:") => {
                if let Some(v) = id.strip_prefix("atmo:") {
                    self.set_accent_variant(v, ui);
                }
            }
            _ => {}
        }
    }

    pub fn set_baseline_take(&mut self, idx: usize, ui: &AppWindow) {
        if idx < self.take_ring.len() && Some(idx) != self.take_ring.current {
            if self.baseline_take_idx == Some(idx) {
                self.baseline_take_idx = None;
            } else {
                self.baseline_take_idx = Some(idx);
            }
            self.dirty.insert(DirtyFlags::RESULT_MODELS);
            self.sync_to_ui(ui);
        }
    }

    pub fn set_journey_hover_owned(&mut self, idx: usize, inside: bool, ui: &AppWindow) {
        if inside {
            self.set_journey_hover(Some(idx), ui);
        } else if self.hovered_journey_take == Some(idx) {
            self.set_journey_hover(None, ui);
        }
    }

    pub fn set_journey_hover(&mut self, idx: Option<usize>, ui: &AppWindow) {
        if self.hovered_journey_take != idx {
            self.hovered_journey_take = idx;
            for st in &mut self.motion.scene.stars {
                st.hovered = idx == Some(st.index);
            }
            ui.global::<ResultState>()
                .set_hovered_journey_idx(idx.map(|i| i as i32).unwrap_or(-1));
            self.motion.wake();
            self.render_kinetic_canvases_to_ui(ui, false);
        }
    }

    /// Aspect-aware hit-test against Observatory Sky constellation stars (`nx, ny` in `0.0..=1.0`).
    pub fn journey_sky_hit_test(&self, nx: f32, ny: f32) -> Option<usize> {
        if !(0.0..=1.0).contains(&nx) || !(0.0..=1.0).contains(&ny) {
            return None;
        }
        let asp = self.motion.scene.starmap_aspect.clamp(1.0, 6.0);
        let mut best: Option<(usize, f32)> = None;
        for st in &self.motion.scene.stars {
            let dx = (nx - st.x) * asp;
            let dy = ny - st.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= 0.14 && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((st.index, d));
            }
        }
        best.map(|(idx, _)| idx)
    }

    pub fn journey_sky_hover(&mut self, nx: f32, ny: f32, inside: bool, ui: &AppWindow) {
        let hit = if inside {
            self.journey_sky_hit_test(nx, ny)
        } else {
            None
        };
        self.set_journey_hover(hit, ui);
    }

    pub fn journey_sky_click(&mut self, nx: f32, ny: f32, ui: &AppWindow) {
        if let Some(idx) = self.journey_sky_hit_test(nx, ny) {
            self.select_take(idx, ui);
        }
    }

    /// Enqueues 1..=5 dropped audio files; starts the first immediately if idle, and feeds
    /// subsequent takes automatically as each analysis finishes to populate the Voice Journey!
    pub fn enqueue_drop_paths(&mut self, paths: Vec<PathBuf>, ui: &AppWindow) {
        let max_queued = if self.analyzing {
            vga_core::VGA_MAX_SESSION_TAKES.saturating_sub(1)
        } else {
            vga_core::VGA_MAX_SESSION_TAKES
        };
        for p in paths {
            if self.drop_queue.len() >= max_queued {
                break;
            }
            if p.is_file() {
                self.drop_queue.push_back(p);
            }
        }
        if !self.analyzing && self.worker_rx.is_none() && !self.is_capturing_effective() {
            if let Some(next) = self.drop_queue.pop_front() {
                ui.global::<ModalState>().invoke_close_all();
                self.spawn_analyze_file(next, ui);
            }
        }
    }

    pub fn toggle_journey_sky(&mut self, ui: &AppWindow) {
        self.show_journey_sky = !self.show_journey_sky;
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        self.sync_to_ui(ui);
    }

    pub fn set_pillar_hover_owned(&mut self, idx: usize, inside: bool, ui: &AppWindow) {
        if inside {
            self.set_pillar_hover(Some(idx), ui);
        } else if self.hovered_pillar == Some(idx) {
            self.set_pillar_hover(None, ui);
        }
    }

    pub fn set_pillar_hover(&mut self, idx: Option<usize>, ui: &AppWindow) {
        if self.hovered_pillar != idx {
            self.hovered_pillar = idx;
            ui.global::<ResultState>()
                .set_hovered_pillar_idx(idx.map(|i| i as i32).unwrap_or(-1));
            self.motion.wake();
            self.sync_motion_inputs(ui);
            self.render_kinetic_canvases_to_ui(ui, false);
        }
    }

    pub fn start_drill_practice(&mut self, idx: usize, in_focus: bool, ui: &AppWindow) {
        if self.analyzing || self.is_capturing_effective() {
            return;
        }
        let Some(drill) = self.coach_items.get(idx).cloned() else {
            return;
        };
        self.stop_playback_now();
        self.clear_hovers();
        self.prefs.prompt_idx = drill.suggested_prompt_idx.clamp(0, 3) as usize;
        self.host.save_prefs(&self.prefs);
        self.active_drill = Some(drill);
        if in_focus {
            self.focus_mode = true;
            self.motion.set_focus_mode(true);
        }
        self.transition_mode(StudioMode::Live, ui);
    }

    pub fn set_expl(&mut self, mode: &str, ui: &AppWindow) {
        if !matches!(mode, "beginner" | "combined" | "expert") {
            return;
        }
        self.prefs.expl = mode.to_string();
        self.host.save_prefs(&self.prefs);
        self.notify_expl_changed();
        self.dirty
            .insert(DirtyFlags::PREFS.union(DirtyFlags::RESULT_MODELS));
        self.sync_to_ui(ui);
    }

    pub fn set_scale(&mut self, sc: i32, ui: &AppWindow) {
        if !self.host.has_desktop_hw() {
            return;
        }
        self.prefs.ui_scale_pct = normalize_scale_pct(sc);
        self.host.save_prefs(&self.prefs);
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        self.sync_to_ui(ui);
    }

    pub fn set_android_mic_mode(&mut self, mode: i32, ui: &AppWindow) {
        self.prefs.android_mic_mode = mode.clamp(0, 1) as u8;
        self.host.save_prefs(&self.prefs);
        self.dirty.insert(DirtyFlags::PREFS);
        self.sync_to_ui(ui);
    }

    pub fn toggle_boost(&mut self, ui: &AppWindow) {
        self.prefs.auto_boost = !self.prefs.auto_boost;
        self.host.set_boost_live(self.prefs.auto_boost);
        self.host.save_prefs(&self.prefs);
        self.dirty.insert(DirtyFlags::PREFS);
        self.sync_to_ui(ui);
    }

    pub fn set_gate(&mut self, g: i32, ui: &AppWindow) {
        let gi = g.clamp(0, 2) as usize;
        if self.prefs.gate_idx != gi {
            self.prefs.gate_idx = gi;
            self.host.save_prefs(&self.prefs);
            self.dirty.insert(DirtyFlags::PREFS);
            self.sync_to_ui(ui);
            if self.result.is_some() {
                if self.mode == StudioMode::Result {
                    self.spawn_reanalyze_with_gate(ui);
                } else {
                    self.reanalyze_pending = true;
                }
            }
        }
    }

    pub fn reset_defaults(&mut self, ui: &AppWindow) {
        let prev_gate = self.prefs.gate_idx;
        self.prefs = self.prefs.reset_defaults_preserving_lang_and_goal();
        self.mic_dev_idx = 0;
        self.out_dev_idx = 0;
        self.refresh_devices();
        self.refresh_active_drill();
        self.host.set_boost_live(self.prefs.auto_boost);
        self.host.save_prefs(&self.prefs);
        self.host.on_theme_changed(ui, self.prefs.dark);
        self.motion.wake();
        let li = lang_idx(&self.prefs.lang);
        self.set_toast(desk_str(li, DS_RESET_TOAST), false, 2600);
        if prev_gate != self.prefs.gate_idx && self.result.is_some() {
            if self.mode == StudioMode::Result {
                self.spawn_reanalyze_with_gate(ui);
            } else {
                self.reanalyze_pending = true;
            }
        }
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::RESULT_MODELS)
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn poll_export_worker(&mut self, ui: &AppWindow) -> bool {
        let Some(ref rx) = self.export_rx else {
            return false;
        };
        let done = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => Err(U_TOAST_SAVE_ERR),
        };
        self.export_rx = None;
        self.dirty.insert(DirtyFlags::PREFS);
        let li = lang_idx(&self.prefs.lang);
        if self.analyzing || self.is_capturing_effective() {
            self.set_toast(ui_str(li, U_TOAST_EXPORT_CANCELLED), false, 3000);
            self.sync_to_ui(ui);
            return true;
        }
        match done {
            Ok(payload) => {
                if let Some(res) = self.host.dispatch_export(payload) {
                    match res {
                        Ok(ok_key) => self.set_toast(ui_str(li, ok_key), false, 3200),
                        Err(err_key) => self.set_toast(ui_str(li, err_key), true, 4000),
                    }
                }
            }
            Err(err_key) => {
                self.set_toast(ui_str(li, err_key), true, 4000);
            }
        }
        self.sync_to_ui(ui);
        true
    }

    pub fn export(&mut self, kind: ExportKind, ui: &AppWindow) {
        if self.analyzing
            || self.export_rx.is_some()
            || self.is_capturing_effective()
            || self.host.has_active_dialog()
        {
            if self.is_capturing_effective() {
                let li = lang_idx(&self.prefs.lang);
                self.set_toast(ui_str(li, U_LISTENING), true, 2600);
                self.sync_to_ui(ui);
            } else if self.analyzing {
                let li = lang_idx(&self.prefs.lang);
                self.set_toast(ui_str(li, U_ANALYZING), false, 2200);
                self.sync_to_ui(ui);
            }
            return;
        }
        let li = lang_idx(&self.prefs.lang);
        let stamp = if self.analysis_stamp.is_empty() {
            capture_local_datetime().1
        } else {
            self.analysis_stamp.clone()
        };
        let share_mode = ui.global::<ModalState>().get_export_share_mode();
        let async_bg = self.host.async_background_workers();

        if async_bg && matches!(kind, ExportKind::Wav | ExportKind::Png) {
            let ui_weak = ui.as_weak();
            let (tx, rx) = mpsc::channel();
            match kind {
                ExportKind::Wav => {
                    let cap = self.host.capture_shared();
                    let prefer_live = self.mode == StudioMode::Live && cap.len() >= 4410;
                    let live_pcm = if prefer_live || self.pcm_raw.is_none() {
                        cap.clone_all_pcm()
                    } else {
                        Vec::new()
                    };
                    let pcm_raw = self.pcm_raw.clone();
                    let pcm_boost = self.pcm_boost.clone();
                    let pcm_sr = self.pcm_sr;
                    let auto_boost = self.prefs.auto_boost;
                    let title = ui_str(li, U_EXP_AUDIO_T).to_string();
                    let default_name = format!("voice_recording_{stamp}.wav");
                    self.export_rx = Some(rx);
                    self.dirty.insert(DirtyFlags::PREFS);
                    self.sync_to_ui(ui);
                    std::thread::spawn(move || {
                        let out = match build_export_wav_bytes(
                            prefer_live,
                            &live_pcm,
                            pcm_raw.as_deref().map(|v| v.as_slice()),
                            pcm_boost.as_deref().map(|v| v.as_slice()),
                            pcm_sr,
                            auto_boost,
                        ) {
                            Some(wav) => Ok(ExportPayload {
                                kind: ExportKind::Wav,
                                title,
                                default_name,
                                filter_name: "WAV Audio",
                                ext: "wav",
                                mime: "audio/wav",
                                bytes: wav,
                                ok_toast_key: U_TOAST_SAVED_AUD,
                                err_toast_key: U_TOAST_SAVE_ERR,
                                share_mode,
                            }),
                            None => Err(U_TOAST_NEED_AUDIO),
                        };
                        let _ = tx.send(out);
                        let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
                    });
                    return;
                }
                ExportKind::Png => {
                    let Some(res) = self.result.clone() else {
                        return;
                    };
                    let identity = self.prefs.identity.clone();
                    let lang = self.prefs.lang.clone();
                    let expl = self.prefs.expl.clone();
                    let date = self.analysis_date.clone();
                    let dark = self.prefs.dark;
                    let hc = self.prefs.high_contrast;
                    let atmo = self.studio_atmosphere();
                    let title = ui_str(li, U_EXP_IMG_T).to_string();
                    let default_name = format!("voice_report_{stamp}.png");
                    self.export_rx = Some(rx);
                    self.dirty.insert(DirtyFlags::PREFS);
                    self.sync_to_ui(ui);
                    std::thread::spawn(move || {
                        let out = match vga_charts::palette::with_atmosphere(atmo, || {
                            vga_charts::palette::with_high_contrast(hc, || {
                                render_report_card_png(&res, &identity, &lang, &expl, &date, dark)
                            })
                        }) {
                            Some(png) => Ok(ExportPayload {
                                kind: ExportKind::Png,
                                title,
                                default_name,
                                filter_name: "PNG Image",
                                ext: "png",
                                mime: "image/png",
                                bytes: png,
                                ok_toast_key: U_TOAST_SAVED_IMG,
                                err_toast_key: U_TOAST_SAVE_ERR,
                                share_mode,
                            }),
                            None => Err(U_TOAST_SAVE_ERR),
                        };
                        let _ = tx.send(out);
                        let _ = ui_weak.upgrade_in_event_loop(|ui| ui.invoke_wake_worker());
                    });
                    return;
                }
                _ => unreachable!(),
            }
        }

        let payload = match kind {
            ExportKind::Wav => {
                let cap = self.host.capture_shared();
                let prefer_live = self.mode == StudioMode::Live && cap.len() >= 4410;
                let live_pcm = if prefer_live || self.pcm_raw.is_none() {
                    cap.clone_all_pcm()
                } else {
                    Vec::new()
                };
                let Some(wav) = build_export_wav_bytes(
                    prefer_live,
                    &live_pcm,
                    self.pcm_raw.as_deref().map(|v| v.as_slice()),
                    self.pcm_boost.as_deref().map(|v| v.as_slice()),
                    self.pcm_sr,
                    self.prefs.auto_boost,
                ) else {
                    self.set_toast(ui_str(li, U_TOAST_NEED_AUDIO), true, 3500);
                    self.sync_to_ui(ui);
                    return;
                };
                ExportPayload {
                    kind,
                    title: ui_str(li, U_EXP_AUDIO_T).to_string(),
                    default_name: format!("voice_recording_{stamp}.wav"),
                    filter_name: "WAV Audio",
                    ext: "wav",
                    mime: "audio/wav",
                    bytes: wav,
                    ok_toast_key: U_TOAST_SAVED_AUD,
                    err_toast_key: U_TOAST_SAVE_ERR,
                    share_mode,
                }
            }
            ExportKind::Png => {
                let Some(ref res) = self.result else { return };
                let atmo = self.studio_atmosphere();
                let Some(png) = vga_charts::palette::with_atmosphere(atmo, || {
                    vga_charts::palette::with_high_contrast(self.prefs.high_contrast, || {
                        render_report_card_png(
                            res,
                            &self.prefs.identity,
                            &self.prefs.lang,
                            &self.prefs.expl,
                            &self.analysis_date,
                            self.prefs.dark,
                        )
                    })
                }) else {
                    self.set_toast(ui_str(li, U_TOAST_SAVE_ERR), true, 4000);
                    self.sync_to_ui(ui);
                    return;
                };
                ExportPayload {
                    kind,
                    title: ui_str(li, U_EXP_IMG_T).to_string(),
                    default_name: format!("voice_report_{stamp}.png"),
                    filter_name: "PNG Image",
                    ext: "png",
                    mime: "image/png",
                    bytes: png,
                    ok_toast_key: U_TOAST_SAVED_IMG,
                    err_toast_key: U_TOAST_SAVE_ERR,
                    share_mode,
                }
            }
            ExportKind::Markdown => {
                let Some(ref res) = self.result else { return };
                let md = format_markdown_ex(
                    res,
                    &self.prefs.lang,
                    &self.prefs.expl,
                    &self.prefs.identity,
                    self.proc_ms,
                    &self.analysis_date,
                );
                ExportPayload {
                    kind,
                    title: ui_str(li, U_EXP_TXT_T).to_string(),
                    default_name: format!("voice_report_{stamp}.md"),
                    filter_name: "Markdown Report",
                    ext: "md",
                    mime: "text/markdown",
                    bytes: md.into_bytes(),
                    ok_toast_key: U_TOAST_SAVED_TXT,
                    err_toast_key: U_TOAST_SAVE_ERR,
                    share_mode,
                }
            }
            ExportKind::Json => {
                let Some(ref res) = self.result else { return };
                let js = format_json(
                    res,
                    &self.prefs.lang,
                    &self.prefs.expl,
                    &self.prefs.identity,
                    self.proc_ms,
                    true,
                );
                ExportPayload {
                    kind,
                    title: ui_str(li, U_EXP_JSON_T).to_string(),
                    default_name: format!("voice_report_{stamp}.json"),
                    filter_name: "JSON Report",
                    ext: "json",
                    mime: "application/json",
                    bytes: js.into_bytes(),
                    ok_toast_key: U_TOAST_SAVED_JSON,
                    err_toast_key: U_TOAST_SAVE_ERR,
                    share_mode,
                }
            }
        };

        if let Some(res) = self.host.dispatch_export(payload) {
            match res {
                Ok(ok_key) => self.set_toast(ui_str(li, ok_key), false, 3200),
                Err(err_key) => self.set_toast(ui_str(li, err_key), true, 4000),
            }
            self.sync_to_ui(ui);
        }
    }

    pub fn copy_report_to_clipboard(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let md = format_markdown_ex(
            res,
            &self.prefs.lang,
            &self.prefs.expl,
            &self.prefs.identity,
            self.proc_ms,
            &self.analysis_date,
        );
        if self.host.copy_to_clipboard(&md) {
            self.copied_until = Some(Instant::now() + Duration::from_secs(2));
            ui.set_copied_flash(true);
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_COPIED), false, 2000);
            self.sync_to_ui(ui);
        }
    }

    pub fn handle_key_shortcut(&mut self, key: &str, ctrl: bool, ui: &AppWindow) -> bool {
        let modals = ui.global::<ModalState>();
        let prefs_g = ui.global::<PrefsState>();
        let res_g = ui.global::<ResultState>();
        let mut drop_dismissed = false;
        if key.eq_ignore_ascii_case("escape") && (ui.get_drop_hover() || self.motion.has_magnetic_drag()) {
            ui.set_drop_hover(false);
            modals.set_drop_filename(SharedString::default());
            self.motion.set_drop_hover(false);
            drop_dismissed = true;
        }
        let ctx = ShortcutContext {
            is_analyzing: ui.get_is_analyzing(),
            mode: self.mode.as_i32(),
            has_result: self.result.is_some(),
            live_active: self.is_capturing_effective(),
            can_export: res_g.get_can_export(),
            has_desktop_hw: self.host.has_desktop_hw(),
            identity_confirmed: prefs_g.get_identity_confirmed(),
            focus_mode: self.focus_mode,
            has_toast: !ui.get_toast_msg().is_empty(),
            show_onboarding: modals.get_show_onboarding(),
            show_onboarding_lang_menu: modals.get_show_onboarding_lang_menu(),
            show_help: modals.get_show_help(),
            show_cmd_palette: modals.get_show_cmd_palette(),
            show_export_menu: modals.get_show_export_menu(),
            show_lang_menu: modals.get_show_lang_menu(),
            show_takes_menu: modals.get_show_takes_menu(),
            show_prompt_menu: modals.get_show_prompt_menu(),
        };
        let action = route_shortcut(&ctx, key, ctrl);
        match action {
            ShortcutAction::None => return drop_dismissed,
            ShortcutAction::CloseCmdPalette => modals.set_show_cmd_palette(false),
            ShortcutAction::CloseOnboardingLangMenu => modals.set_show_onboarding_lang_menu(false),
            ShortcutAction::CloseOnboarding => modals.set_show_onboarding(false),
            ShortcutAction::CloseExportMenu => modals.set_show_export_menu(false),
            ShortcutAction::CloseLangMenu => modals.set_show_lang_menu(false),
            ShortcutAction::CloseTakesMenu => modals.set_show_takes_menu(false),
            ShortcutAction::ClosePromptMenu => modals.set_show_prompt_menu(false),
            ShortcutAction::CloseHelp => modals.set_show_help(false),
            ShortcutAction::ExitFocusMode => self.toggle_focus_mode(ui),
            ShortcutAction::DismissToast => {
                self.toast_msg.clear();
                self.toast_until = None;
                ui.set_toast_msg(SharedString::default());
            }
            ShortcutAction::CancelLive => self.cancel_or_leave_live(ui),
            ShortcutAction::LeaveSettings => {
                let target = self.home_mode();
                self.transition_mode(target, ui);
            }
            ShortcutAction::ToggleHelp => {
                let next = !modals.get_show_help();
                modals.invoke_close_all();
                modals.set_show_help(next);
            }
            ShortcutAction::ToggleExportMenu => {
                modals.invoke_close_popovers();
                modals.set_show_export_menu(true);
            }
            ShortcutAction::ToggleCmdPalette => self.open_cmd_palette(ui),
            ShortcutAction::ToggleFocusMode => self.toggle_focus_mode(ui),
            ShortcutAction::ToggleInspector => {
                if ui.global::<LayoutState>().get_inner_width() >= 1120.0 {
                    self.toggle_inspector(ui);
                }
            }
            ShortcutAction::ToggleCompactHero => {
                if self.active_tab != ResultTab::Journey
                    && !ui.global::<LayoutState>().get_compact_layout()
                {
                    self.toggle_compact_hero(ui);
                }
            }
            ShortcutAction::OpenSettings => self.open_settings_view(ui),
            ShortcutAction::OpenAudio => self.request_open_audio(ui),
            ShortcutAction::GoLive => self.enter_live_mode(ui),
            ShortcutAction::StartLive => self.start_live_recording(ui),
            ShortcutAction::StopLive => self.spawn_analyze_live(ui),
            ShortcutAction::CopyReport => self.copy_report_to_clipboard(ui),
            ShortcutAction::StepScale(dir) => {
                let next = step_scale(self.prefs.ui_scale_pct, dir);
                self.set_scale(next, ui);
            }
            ShortcutAction::PlayToggle => self.toggle_playback(ui),
            ShortcutAction::SeekRelative(d) => self.seek_relative_sec(d, ui),
            ShortcutAction::PrevTake => {
                if let Some(cur) = self.take_ring.current {
                    if cur > 0 {
                        self.select_take(cur - 1, ui);
                    }
                }
            }
            ShortcutAction::NextTake => {
                if let Some(cur) = self.take_ring.current {
                    if cur + 1 < self.take_ring.len() {
                        self.select_take(cur + 1, ui);
                    }
                }
            }
            ShortcutAction::SelectTab(t) => self.select_tab(t, ui),
            ShortcutAction::OpenHelp => modals.set_show_help(true),
        }
        true
    }

    pub fn request_open_audio(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        if self.is_capturing_effective() {
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_LISTENING), true, 2600);
            self.sync_to_ui(ui);
            return;
        }
        let title = ui.global::<I18n>().get_s().open_audio.to_string();
        self.host.open_audio_picker(title);
    }

    pub fn enter_live_mode(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        if self.focus_mode {
            self.focus_mode = false;
            self.motion.set_focus_mode(false);
        }
        self.transition_mode(StudioMode::Live, ui);
    }

    pub fn select_tab(&mut self, t: i32, ui: &AppWindow) {
        if self.result.is_none() || self.analyzing {
            return;
        }
        if self.is_capturing_effective() {
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(ui_str(li, U_LISTENING), true, 2600);
            self.sync_to_ui(ui);
            return;
        }
        if self.mode == StudioMode::Live {
            self.clear_live_capture_state();
            if self.result.is_some() {
                self.dirty.insert(DirtyFlags::RESULT_MODELS);
            }
        }
        if self.focus_mode {
            self.focus_mode = false;
            self.motion.set_focus_mode(false);
        }
        self.active_tab = ResultTab::from_i32(t.clamp(0, 5));
        self.transition_mode(StudioMode::Result, ui);
    }

    pub fn drain_host_events(&mut self, ui: &AppWindow) {
        let events = self.host.poll_host_events(ui);
        for ev in events {
            match ev {
                HostEvent::AnalyzeFilePath(path) => {
                    ui.global::<ModalState>().invoke_close_all();
                    self.spawn_analyze_file(path, ui);
                }
                HostEvent::AnalyzeRawBytes {
                    filename,
                    uri,
                    bytes,
                } => {
                    ui.global::<ModalState>().invoke_close_all();
                    self.spawn_analyze_bytes(filename, uri, bytes, ui);
                }
                #[cfg(unix)]
                HostEvent::AnalyzeNativeFd {
                    filename,
                    uri,
                    fd,
                    offset,
                    length,
                } => {
                    ui.global::<ModalState>().invoke_close_all();
                    self.spawn_analyze_fd(filename, uri, fd, offset, length, ui);
                }
                HostEvent::AnalyzeDecodedPcm {
                    filename,
                    pcm,
                    sr,
                    ch,
                    bit_rate,
                    total_dur_s,
                    fmt_name,
                    codec_name,
                } => {
                    ui.global::<ModalState>().invoke_close_all();
                    self.spawn_analyze_pcm(
                        filename,
                        pcm,
                        sr,
                        ch,
                        bit_rate,
                        total_dur_s,
                        fmt_name,
                        codec_name,
                        ui,
                    );
                }
                HostEvent::StartUriLoad(uri) => {
                    if !self.analyzing
                        && self.worker_rx.is_none()
                        && !self.is_capturing_effective()
                    {
                        ui.global::<ModalState>().invoke_close_all();
                        self.reanalyze_pending = false;
                        if self.export_rx.take().is_some() {
                            let li = lang_idx(&self.prefs.lang);
                            self.set_toast(ui_str(li, U_TOAST_EXPORT_CANCELLED), false, 3000);
                        }
                        self.stop_playback_now();
                        self.pending_uri = Some(uri.clone());
                        self.analyzing = true;
                        ui.set_is_analyzing(true);
                        self.host.request_uri_load(&uri);
                    }
                }
                HostEvent::LiveMicStarted { seq, os_denoised } => {
                    if seq == self.last_live_seq {
                        self.live_os_denoised = os_denoised;
                    }
                }
                HostEvent::LiveMicEnded { seq, error_msg } => {
                    if seq == self.last_live_seq {
                        self.clear_live_capture_state();
                        if let Some(msg) = error_msg {
                            if !msg.is_empty() {
                                self.set_toast(msg, true, 4000);
                            }
                        }
                        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                        if self.result.is_some() {
                            self.dirty.insert(DirtyFlags::RESULT_MODELS);
                        }
                        self.sync_to_ui(ui);
                    }
                }
                HostEvent::Toast {
                    msg,
                    is_error,
                    dur_ms,
                } => {
                    if is_error
                        && self.analyzing
                        && self.worker_rx.is_none()
                        && self.pending_uri.is_some()
                    {
                        self.analyzing = false;
                        self.pending_uri = None;
                        ui.set_is_analyzing(false);
                        self.dirty.insert(DirtyFlags::PREFS);
                    }
                    self.set_toast(msg, is_error, dur_ms);
                    self.sync_to_ui(ui);
                }
                HostEvent::LifecyclePause => {
                    self.drop_queue.clear();
                    if self.is_playing_flag || self.is_playing_effective() {
                        if let Some(p) = self.host.playback_pos_sec() {
                            if p.is_finite() && p >= 0.0 {
                                self.play_pos_s = p;
                            }
                        }
                        self.stop_playback_now();
                        self.sync_playback_visuals(ui, true);
                    }
                    if self.is_capturing_effective() {
                        self.host.stop_live_mic();
                        self.clear_live_capture_state();
                        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                        if self.result.is_some() {
                            self.dirty.insert(DirtyFlags::RESULT_MODELS);
                        }
                        self.sync_to_ui(ui);
                    }
                }
                HostEvent::BackPressed => {
                    if self.analyzing {
                        continue;
                    }
                    if !self.handle_key_shortcut("escape", false, ui) {
                        self.host.on_unhandled_back();
                    }
                }
            }
        }
    }

    pub fn notify_identity_changed(&mut self, id: &str) {
        let li = lang_idx(&self.prefs.lang);
        let lbl = match id {
            "female" => Some(desk_str(li, DS_ONB_FEMALE)),
            "male" => Some(desk_str(li, DS_ONB_MALE)),
            "nonbinary" => Some(desk_str(li, DS_ONB_NB)),
            _ => None,
        };
        if let Some(l) = lbl {
            self.set_toast(
                fmt_c_template(desk_str(li, DS_GOAL_TOAST_FMT), &[FmtArg::Str(l)]),
                false,
                2200,
            );
        }
    }

    pub fn notify_expl_changed(&mut self) {
        let li = lang_idx(&self.prefs.lang);
        let lbl = match self.prefs.expl.as_str() {
            "beginner" => ui_str(li, vga_core::U_EXPL_BEG),
            "expert" => ui_str(li, vga_core::U_EXPL_EXP),
            _ => ui_str(li, vga_core::U_EXPL_COMB),
        };
        self.set_toast(
            format!("{}: {lbl}", desk_str(li, DS_MODE_TOAST)),
            false,
            2200,
        );
    }
}
