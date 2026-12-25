//! User preferences mutations, exports, clipboard copy, navigation, keyboard shortcuts, and host event draining.

use std::time::{Duration, Instant};

use slint::{ComponentHandle, SharedString};
use vga_app::prefs::{capture_local_datetime, normalize_scale_pct, step_scale};
use vga_app::session::{build_export_wav_bytes, cycle_goal};
use vga_charts::render_report_card_png;
use vga_core::{
    desk_str, fmt_c_template, format_json, format_markdown_ex, lang_idx, ui_str, FmtArg,
    DS_GOAL_TOAST_FMT, DS_MODE_TOAST, DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB, DS_RESET_TOAST,
    U_EXP_AUDIO_T, U_EXP_IMG_T, U_EXP_JSON_T, U_EXP_TXT_T, U_LISTENING, U_SYS_DEF,
    U_TOAST_NEED_AUDIO, U_TOAST_SAVED_AUD, U_TOAST_SAVED_IMG, U_TOAST_SAVED_JSON,
    U_TOAST_SAVED_TXT, U_TOAST_SAVE_ERR, VGA_LANG_CODES,
};

use super::{DirtyFlags, StudioController};
use crate::host::{ExportKind, ExportPayload, HostEvent, PlatformHost};
use crate::shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
use crate::{AppWindow, I18n, ModalState, PrefsState, ResultState};

impl<H: PlatformHost> StudioController<H> {
    pub fn set_identity(&mut self, id: &str, close_onboarding: bool, ui: &AppWindow) {
        self.prefs.identity = id.to_string();
        if !id.is_empty() {
            self.prefs.identity_confirmed = true;
        }
        self.refresh_active_drill();
        self.host.save_prefs(&self.prefs);
        if close_onboarding {
            ui.global::<ModalState>().set_show_onboarding(false);
        }
        self.notify_identity_changed(id);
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
        self.dirty
            .insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS).union(DirtyFlags::LIVE));
        self.sync_to_ui(ui);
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
            if self.mode == 1 && self.result.is_some() {
                self.spawn_reanalyze_with_gate(ui);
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
        let li = lang_idx(&self.prefs.lang);
        self.set_toast(desk_str(li, DS_RESET_TOAST), false, 2600);
        if prev_gate != self.prefs.gate_idx && self.mode == 1 && self.result.is_some() {
            self.spawn_reanalyze_with_gate(ui);
        }
        self.dirty.insert(
            DirtyFlags::PREFS
                .union(DirtyFlags::RESULT_MODELS)
                .union(DirtyFlags::CHARTS)
                .union(DirtyFlags::LIVE),
        );
        self.sync_to_ui(ui);
    }

    pub fn export(&mut self, kind: ExportKind, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let stamp = if self.analysis_stamp.is_empty() {
            capture_local_datetime().1
        } else {
            self.analysis_stamp.clone()
        };
        let share_mode = ui.global::<ModalState>().get_export_share_mode();
        let payload = match kind {
            ExportKind::Wav => {
                let cap = self.host.capture_shared();
                let prefer_live = self.mode == 2 && cap.len() >= 4410;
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
                let Some(png) = render_report_card_png(
                    res,
                    &self.prefs.identity,
                    &self.prefs.lang,
                    &self.prefs.expl,
                    &self.analysis_date,
                    self.prefs.dark,
                ) else {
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
        }
    }

    pub fn handle_key_shortcut(&mut self, key: &str, ctrl: bool, ui: &AppWindow) -> bool {
        let modals = ui.global::<ModalState>();
        let prefs_g = ui.global::<PrefsState>();
        let res_g = ui.global::<ResultState>();
        let mut drop_dismissed = false;
        if key.eq_ignore_ascii_case("escape") && ui.get_drop_hover() {
            ui.set_drop_hover(false);
            drop_dismissed = true;
        }
        let ctx = ShortcutContext {
            is_analyzing: ui.get_is_analyzing(),
            mode: self.mode,
            has_result: self.result.is_some(),
            live_active: self.is_capturing_effective(),
            can_export: res_g.get_can_export(),
            has_desktop_hw: self.host.has_desktop_hw(),
            identity_confirmed: prefs_g.get_identity_confirmed(),
            has_toast: !ui.get_toast_msg().is_empty(),
            show_onboarding: modals.get_show_onboarding(),
            show_onboarding_lang_menu: modals.get_show_onboarding_lang_menu(),
            show_settings: modals.get_show_settings(),
            show_help: modals.get_show_help(),
            show_export_menu: modals.get_show_export_menu(),
            show_lang_menu: modals.get_show_lang_menu(),
            show_takes_menu: modals.get_show_takes_menu(),
            show_prompt_menu: modals.get_show_prompt_menu(),
        };
        let action = route_shortcut(&ctx, key, ctrl);
        match action {
            ShortcutAction::None => return drop_dismissed,
            ShortcutAction::CloseOnboardingLangMenu => modals.set_show_onboarding_lang_menu(false),
            ShortcutAction::CloseOnboarding => modals.set_show_onboarding(false),
            ShortcutAction::CloseExportMenu => modals.set_show_export_menu(false),
            ShortcutAction::CloseLangMenu => modals.set_show_lang_menu(false),
            ShortcutAction::CloseTakesMenu => modals.set_show_takes_menu(false),
            ShortcutAction::ClosePromptMenu => modals.set_show_prompt_menu(false),
            ShortcutAction::CloseSettings => modals.set_show_settings(false),
            ShortcutAction::CloseHelp => modals.set_show_help(false),
            ShortcutAction::DismissToast => {
                self.toast_msg.clear();
                self.toast_until = None;
                ui.set_toast_msg(SharedString::default());
            }
            ShortcutAction::CancelLive => self.cancel_or_leave_live(ui),
            ShortcutAction::ToggleHelp => {
                let next = !modals.get_show_help();
                modals.invoke_close_all();
                modals.set_show_help(next);
            }
            ShortcutAction::ToggleExportMenu => {
                modals.invoke_close_popovers();
                modals.set_show_export_menu(true);
            }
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
        self.stop_playback_now();
        self.clear_hovers();
        self.mode = 2;
        ui.invoke_scroll_content_top();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
        self.sync_to_ui(ui);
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
        if self.mode == 2 {
            self.clear_live_capture_state();
        }
        self.clear_hovers();
        self.mode = 1;
        self.active_tab = t.clamp(0, 4);
        ui.invoke_scroll_content_top();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        self.sync_to_ui(ui);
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
                        // File load / MediaCodec failed before DSP worker spawned
                        self.analyzing = false;
                        self.pending_uri = None;
                        ui.set_is_analyzing(false);
                    }
                    self.set_toast(msg, is_error, dur_ms);
                    self.sync_to_ui(ui);
                }
                HostEvent::LifecyclePause => {
                    if self.is_playing_effective() {
                        self.stop_playback_now();
                        self.sync_playback_visuals(ui, true);
                    }
                    if self.is_capturing_effective() {
                        self.host.stop_live_mic();
                        self.clear_live_capture_state();
                        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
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
