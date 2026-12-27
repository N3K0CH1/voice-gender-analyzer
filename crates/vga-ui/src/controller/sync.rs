//! Granular `DirtyFlags`-driven Slint UI property synchronization (Vocal Core v3).

use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, SharedString};
use vga_app::session::{
    build_observations, build_quality_warning, compact_filename, compute_take_deltas,
};
use vga_charts::render_welcome_wave_scaled;
use vga_core::{
    build_beginner_summary, desk_str, fmt_c_template, get_passage_body, get_passage_title,
    hz_to_note, lang_idx, tr_conf, tr_verdict, ui_str, FmtArg, DS_GOAL_LBL, DS_ONB_FEMALE,
    DS_ONB_MALE, DS_ONB_NB, DS_TAKE_CHIP_FMT, U_GOAL_F, U_GOAL_M, U_GOAL_NB, U_LIVE_RECORD,
    U_OPEN_COACHING, U_SYS_DEF, U_VOICED_WORD, VGA_LANG_CODES, VGA_LANG_NAMES,
};

use super::{DirtyFlags, ResultTab, StudioController, StudioMode};
use crate::chart_cache::WELCOME_DIMS;
use crate::host::PlatformHost;
use crate::ui_model::{
    build_coaching_model, build_details_models, build_journey_models, build_lang_model,
    build_pillars_model, build_pitch_kpis, build_prompt_model, build_res_kpis, build_takes_model,
    build_ui_strings, effective_baseline_idx, format_primary_pct, rendered_to_slint_image,
};
use crate::{AppWindow, I18n, LayoutState, PrefsState, ResultState, Theme};

fn platform_audio_backend_label(has_desktop_hw: bool) -> &'static str {
    if !has_desktop_hw {
        return "AudioRecord";
    }
    #[cfg(target_os = "windows")]
    {
        "WASAPI"
    }
    #[cfg(target_os = "macos")]
    {
        "CoreAudio"
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        static LINUX_BACKEND: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
        LINUX_BACKEND.get_or_init(|| {
            let pw_runtime = std::env::var_os("PIPEWIRE_RUNTIME_DIR")
                .is_some_and(|v| !v.is_empty());
            let xdg = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty());
            let xdg_pw = xdg
                .as_ref()
                .map(|d| std::path::PathBuf::from(d).join("pipewire-0").exists())
                .unwrap_or(false);
            if pw_runtime || xdg_pw {
                return "PipeWire";
            }
            let has_pulse_env = std::env::var_os("PULSE_SERVER")
                .is_some_and(|v| !v.is_empty());
            let has_pulse_sock = xdg
                .as_ref()
                .map(|d| std::path::PathBuf::from(d).join("pulse").join("native").exists())
                .unwrap_or(false);
            if has_pulse_env || has_pulse_sock {
                "PulseAudio"
            } else {
                "ALSA"
            }
        })
    }
}

impl<H: PlatformHost> StudioController<H> {
    pub fn sync_all_to_ui(&mut self, ui: &AppWindow) {
        self.dirty = DirtyFlags::ALL;
        self.sync_to_ui(ui);
    }

    pub fn sync_to_ui(&mut self, ui: &AppWindow) {
        self.sync_viewport_to_slint(ui);
        let flags = self.dirty;
        if flags.is_empty() {
            return;
        }
        self.dirty.clear();
        let li = lang_idx(&self.prefs.lang);

        if flags.contains(DirtyFlags::STRINGS) {
            let i18n = ui.global::<I18n>();
            i18n.set_s(build_ui_strings(&self.prefs.lang, self.host.profile()));
            i18n.set_lang_code_upper(SharedString::from(VGA_LANG_CODES[li].to_ascii_uppercase()));
            i18n.set_current_lang_name(SharedString::from(VGA_LANG_NAMES[li]));
            i18n.set_langs(build_lang_model(&self.prefs.lang));
            self.strings_sync_count += 1;
        }

        if flags.contains(DirtyFlags::PREFS) {
            let theme = ui.global::<Theme>();
            theme.set_dark(self.prefs.dark);
            theme.set_scale(if self.host.has_desktop_hw() {
                self.prefs.ui_scale_pct as f32 / 100.0
            } else {
                1.0
            });
            theme.set_accent_variant(SharedString::from(self.prefs.accent_variant.as_str()));
            theme.set_high_contrast(self.prefs.high_contrast);
            theme.set_glow_intensity(SharedString::from(self.prefs.glow_intensity.as_str()));
            theme.set_compact_density(self.prefs.compact_density);
            crate::theme_sync::sync_resolved_theme(ui);

            ui.set_mode(self.mode.as_i32());
            ui.set_active_tab(self.active_tab.as_i32());
            ui.set_has_result(self.result.is_some());
            ui.set_is_analyzing(self.analyzing);
            ui.set_live_active(self.is_capturing_effective());

            let layout = ui.global::<LayoutState>();
            layout.set_mode(self.mode.as_i32());
            layout.set_active_tab(self.active_tab.as_i32());
            layout.set_has_result(self.result.is_some());
            layout.set_inspector_open(self.prefs.inspector_open);

            let prefs_g = ui.global::<PrefsState>();
            prefs_g.set_expl_mode(SharedString::from(self.prefs.expl.as_str()));
            prefs_g.set_scale_pct(self.prefs.ui_scale_pct);
            prefs_g.set_identity(SharedString::from(self.prefs.identity.as_str()));
            prefs_g.set_identity_confirmed(self.prefs.identity_confirmed);
            prefs_g.set_goal_mode(self.goal_mode_code());
            prefs_g.set_auto_boost(self.prefs.auto_boost);
            prefs_g.set_auto_stop_s(self.prefs.auto_stop_s);
            prefs_g.set_gate_idx(self.prefs.gate_idx as i32);
            prefs_g.set_android_mic_mode(self.prefs.android_mic_mode as i32);
            prefs_g.set_accent_variant(SharedString::from(self.prefs.accent_variant.as_str()));
            prefs_g.set_high_contrast(self.prefs.high_contrast);
            prefs_g.set_glow_intensity(SharedString::from(self.prefs.glow_intensity.as_str()));
            prefs_g.set_compact_density(self.prefs.compact_density);
            prefs_g.set_compact_hero(self.prefs.compact_hero);
            prefs_g.set_inspector_open(self.prefs.inspector_open);
            prefs_g.set_focus_mode(self.focus_mode);
            prefs_g.set_show_journey_sky(self.show_journey_sky);
            prefs_g.set_audio_backend_label(SharedString::from(platform_audio_backend_label(
                self.host.has_desktop_hw(),
            )));

            let devs = self.host.devices();
            let mic_name = devs
                .input_names
                .get(self.mic_dev_idx)
                .map(|s| s.as_str())
                .unwrap_or_else(|| ui_str(li, U_SYS_DEF));
            let out_name = devs
                .output_names
                .get(self.out_dev_idx)
                .map(|s| s.as_str())
                .unwrap_or_else(|| ui_str(li, U_SYS_DEF));
            prefs_g.set_mic_device_name(SharedString::from(mic_name));
            prefs_g.set_out_device_name(SharedString::from(out_name));

            let goal_pill = match self.prefs.identity.as_str() {
                "female" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
                "male" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
                "nonbinary" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
                _ => String::new(),
            };
            prefs_g.set_goal_pill_text(SharedString::from(goal_pill));

            // Export capability flags
            let live_has = self.host.capture_shared().len() >= 4410;
            let live_exp = (self.mode == StudioMode::Live && live_has)
                || (self.pcm_raw.is_none() && live_has);
            let can_aud = self.pcm_raw.is_some() || live_has;
            let can_rep = self.result.is_some() && !live_exp;
            let export_ready =
                !self.analyzing && !self.is_capturing_effective() && self.export_rx.is_none();
            let res_g = ui.global::<ResultState>();
            res_g.set_can_export(export_ready && (can_aud || can_rep));
            res_g.set_can_export_audio(export_ready && can_aud);
            res_g.set_can_export_report(export_ready && can_rep);
            let clip_lbl = if live_exp {
                ui_str(li, U_LIVE_RECORD).to_string()
            } else if let Some(ref res) = self.result {
                res.filename.clone()
            } else {
                ui_str(li, U_LIVE_RECORD).to_string()
            };
            res_g.set_export_clip_name(SharedString::from(clip_lbl));

            // Prompt & Active Drill
            ui.set_prompt_title(SharedString::from(get_passage_title(
                &self.prefs.lang,
                self.prefs.prompt_idx,
            )));
            ui.set_prompt_body(SharedString::from(get_passage_body(
                &self.prefs.lang,
                self.prefs.prompt_idx,
            )));
            res_g.set_prompts(build_prompt_model(&self.prefs.lang, self.prefs.prompt_idx));
            if let Some(ref d) = self.active_drill {
                ui.set_has_active_drill(true);
                ui.set_drill_title(SharedString::from(d.exercise_title.as_str()));
                ui.set_drill_target(SharedString::from(d.current_vs_target.as_str()));
                ui.set_drill_body(SharedString::from(d.exercise_steps.as_str()));
            } else {
                ui.set_has_active_drill(false);
            }
        }

        if flags.contains(DirtyFlags::TOAST) {
            ui.set_toast_msg(SharedString::from(self.toast_msg.as_str()));
            ui.set_toast_is_error(self.toast_is_err);
        }

        if self.mode == StudioMode::Welcome && flags.contains(DirtyFlags::CHARTS) {
            let scale = self.chart_scale(ui);
            let atmo = self.studio_atmosphere();
            let wave = vga_charts::palette::with_atmosphere(atmo, || {
                vga_charts::palette::with_high_contrast(self.prefs.high_contrast, || {
                    render_welcome_wave_scaled(
                        WELCOME_DIMS.0,
                        WELCOME_DIMS.1,
                        scale,
                        self.prefs.dark,
                        self.anim_phase,
                    )
                })
            });
            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
        }

        if !self.is_capturing_effective() {
            let res_g = ui.global::<ResultState>();
            res_g.set_clip_alert_active(false);
            res_g.set_goal_streak_active(false);
            res_g.set_goal_streak_badge(SharedString::default());
            if self.result.is_none() {
                res_g.set_primary_pct_str(SharedString::from("--"));
                res_g.set_primary_pct_val(50.0);
                res_g.set_primary_pct_kind(3);
                res_g.set_verdict_kind(3);
                res_g.set_f0_hero_str(SharedString::from("--"));
                res_g.set_vtl_hero_str(SharedString::from("--"));
                res_g.set_note_hero_str(SharedString::default());
                res_g.set_snr_hero_str(SharedString::from("--"));
            }
        }

        if let Some(res) = self.result.clone() {
            if flags.contains(DirtyFlags::RESULT_MODELS) {
                let res_g = ui.global::<ResultState>();
                res_g.set_female_pct_str(SharedString::from(format!("{:.1}%", res.female_pct)));
                res_g.set_male_pct_str(SharedString::from(format!("{:.1}%", res.male_pct)));
                res_g.set_female_pct_val(res.female_pct as f32);
                let (prim_str, prim_val, prim_kind) =
                    format_primary_pct(res.female_pct, res.male_pct, self.goal_mode_code());
                res_g.set_primary_pct_str(SharedString::from(prim_str));
                res_g.set_primary_pct_val(prim_val);
                res_g.set_primary_pct_kind(prim_kind);
                res_g.set_verdict_text(SharedString::from(tr_verdict(
                    res.scores.verdict_code,
                    &self.prefs.lang,
                )));
                res_g.set_verdict_kind(if res.female_pct >= 60.0 {
                    1
                } else if res.male_pct >= 60.0 {
                    2
                } else {
                    3
                });
                res_g.set_conf_text(SharedString::from(tr_conf(
                    res.scores.conf_code,
                    &self.prefs.lang,
                )));

                let note = hz_to_note(res.f0_median);
                let vtl_part = if res.vtl_cm > 0.0 {
                    format!(" · VTL {:.1} cm", res.vtl_cm)
                } else {
                    String::new()
                };
                res_g.set_clip_filename(SharedString::from(compact_filename(&res.filename, 28)));
                res_g.set_f0_hero_str(SharedString::from(format!("{:.0} Hz", res.f0_median)));
                res_g.set_note_hero_str(SharedString::from(note.as_str()));
                res_g.set_vtl_hero_str(SharedString::from(if res.vtl_cm > 0.0 {
                    format!("{:.1} cm", res.vtl_cm)
                } else {
                    "--".to_string()
                }));
                res_g.set_snr_hero_str(SharedString::from(format!("{:.0} dB", res.snr_db)));
                res_g.set_meta_subtitle(SharedString::from(format!(
                    "{} · F0 {:.0} Hz ({note}){vtl_part} · {} {:.1}s · SNR {:.0} dB",
                    compact_filename(&res.filename, 32),
                    res.f0_median,
                    ui_str(li, U_VOICED_WORD),
                    res.voiced_duration_s,
                    res.snr_db
                )));

                let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
                let target_pos = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                res_g.set_needle_pos((0.5 + (target_pos - 0.5) * ease) as f32);
                res_g.set_pillar_anim_t(ease as f32);
                res_g.set_has_audio(self.pcm_raw.is_some());
                res_g.set_breakthrough_active(self.breakthrough_active);

                // Multi-take biofeedback strip & popover model (supports custom Journey A/B baseline!)
                let n_takes = self.take_ring.len();
                let cur_i = self.take_ring.current.unwrap_or(0);
                res_g.set_show_takes_strip(n_takes >= 2);
                res_g.set_takes_count(n_takes as i32);
                res_g.set_can_prev_take(n_takes >= 2 && cur_i > 0);
                res_g.set_can_next_take(n_takes >= 2 && cur_i + 1 < n_takes);
                res_g.set_take_chip_label(SharedString::from(fmt_c_template(
                    desk_str(li, DS_TAKE_CHIP_FMT),
                    &[
                        FmtArg::Int((cur_i + 1) as i64),
                        FmtArg::Int(n_takes as i64),
                    ],
                )));

                let base_i = effective_baseline_idx(&self.take_ring, self.baseline_take_idx);
                let prev_res = base_i.and_then(|bi| self.take_ring.get(bi)).map(|t| t.res.as_ref());
                let deltas = compute_take_deltas(
                    &res,
                    prev_res,
                    base_i.map(|bi| bi + 1).unwrap_or(cur_i),
                    &self.prefs.identity,
                    &self.prefs.lang,
                );
                res_g.set_show_ghost(deltas.show_ghost);
                res_g.set_ghost_pos(deltas.ghost_pos);
                res_g.set_vs_take_label(SharedString::from(deltas.vs_label));
                res_g.set_delta_pct_label(SharedString::from(deltas.delta_pct_label));
                res_g.set_delta_pct_kind(deltas.delta_pct_kind);
                res_g.set_delta_f0_label(SharedString::from(deltas.delta_f0_label));
                res_g.set_delta_f0_kind(deltas.delta_f0_kind);
                res_g.set_delta_vtl_label(SharedString::from(deltas.delta_vtl_label));
                res_g.set_delta_vtl_kind(deltas.delta_vtl_kind);
                res_g.set_takes(build_takes_model(
                    &self.take_ring,
                    &self.prefs.identity,
                    self.baseline_take_idx,
                ));

                // Voice Journey Observatory models & trophy cards
                let (j_rows, j_stars, best_align, steadiest, cnt_str) = build_journey_models(
                    &self.take_ring,
                    &self.prefs.identity,
                    &self.prefs.lang,
                    self.baseline_take_idx,
                    self.hovered_journey_take,
                    self.prefs.dark,
                );
                self.motion.scene.stars = j_stars;
                res_g.set_hovered_journey_idx(
                    self.hovered_journey_take.map(|i| i as i32).unwrap_or(-1),
                );
                res_g.set_journey_takes(j_rows);
                res_g.set_journey_best_align(SharedString::from(best_align));
                res_g.set_journey_steadiest(SharedString::from(steadiest));
                res_g.set_journey_count_str(SharedString::from(cnt_str));

                // Overview data
                ui.set_quality_warning(SharedString::from(build_quality_warning(
                    &res,
                    &self.prefs.lang,
                )));
                ui.set_summary_text(SharedString::from(build_beginner_summary(
                    &res,
                    &self.prefs.lang,
                )));
                let base_cta = ui_str(li, U_OPEN_COACHING).trim_end_matches(['→', ' ']);
                let cta_suffix = match self.prefs.identity.as_str() {
                    "female" => format!(" ({})", desk_str(li, DS_ONB_FEMALE)),
                    "male" => format!(" ({})", desk_str(li, DS_ONB_MALE)),
                    "nonbinary" => format!(" ({})", desk_str(li, DS_ONB_NB)),
                    _ => String::new(),
                };
                ui.set_coaching_cta_label(SharedString::from(format!("{base_cta}{cta_suffix} →")));
                ui.set_pillars(build_pillars_model(
                    &res,
                    &self.prefs.lang,
                    &self.prefs.expl,
                    &self.prefs.identity,
                ));
                ui.set_observations_text(SharedString::from(build_observations(
                    &res,
                    &self.prefs.lang,
                )));

                // Coaching data
                let goal_h = match self.prefs.identity.as_str() {
                    "female" => ui_str(li, U_GOAL_F),
                    "male" => ui_str(li, U_GOAL_M),
                    "nonbinary" => ui_str(li, U_GOAL_NB),
                    _ => "",
                };
                ui.set_goal_heading(SharedString::from(goal_h));
                let (raw_c, model_c) =
                    build_coaching_model(&res, &self.prefs.identity, &self.prefs.lang);
                self.coach_items = raw_c;
                ui.set_coach_items(model_c);

                // Pitch & Resonance KPIs
                ui.set_pitch_kpis(build_pitch_kpis(&res, &self.prefs.lang));
                ui.set_res_kpis(build_res_kpis(&res, &self.prefs.lang));

                // Details data
                ui.set_analyzed_date(SharedString::from(if self.analysis_date.is_empty() {
                    "--"
                } else {
                    self.analysis_date.as_str()
                }));
                let highlight_active = self.is_playing_effective() || self.play_pos_s > 0.001;
                let (qr, mr, seg_vm) = build_details_models(
                    &res,
                    &self.prefs.lang,
                    self.proc_ms,
                    self.play_pos_s,
                    highlight_active,
                );
                self.last_active_seg = if highlight_active {
                    res.segments
                        .iter()
                        .position(|sg| self.play_pos_s >= sg.t_start && self.play_pos_s < sg.t_end)
                } else {
                    None
                };
                self.segment_model = Some(Rc::clone(&seg_vm));
                ui.set_quality_rows(qr);
                ui.set_metric_rows(mr);
                ui.set_segments(ModelRc::from(seg_vm));

                // Extract pitch contour into Focus Mode Pitch Ribbon when not live
                if !self.is_capturing_effective() {
                    let mut samples = Vec::with_capacity(96);
                    if !res.pitch_curve.is_empty() {
                        let len = res.pitch_curve.len();
                        for i in 0..96 {
                            let idx = (i * len) / 96;
                            let f0 = res.pitch_curve[idx].f0 as f32;
                            if f0 > 55.0 {
                                samples.push(((f0 - 70.0) / 250.0).clamp(0.02, 0.98));
                            } else {
                                samples.push(-1.0);
                            }
                        }
                    }
                    self.motion.scene.pitch_ribbon_samples = samples;
                }
            }

            if flags.contains(DirtyFlags::CHARTS) {
                let timeline_sync =
                    if self.mode == StudioMode::Result && self.active_tab == ResultTab::Pitch {
                        None
                    } else {
                        Some(true)
                    };
                self.sync_playback_visuals_inner(ui, timeline_sync);
                if self.mode == StudioMode::Result {
                    match self.active_tab {
                        ResultTab::Overview => self.render_radar_to_ui(ui),
                        ResultTab::Pitch => {
                            self.render_pitch_timeline_to_ui(ui);
                            self.render_pitch_hist_to_ui(ui);
                        }
                        ResultTab::Resonance => {
                            self.render_vowel_to_ui(ui);
                            self.render_vtl_to_ui(ui);
                        }
                        _ => {}
                    }
                }
            }
        }

        // Keep Live Studio & Focus Mirror hero readouts authoritative when active capture
        // is running alongside a previous Result (e.g. toggling theme/goal/lang mid-recording).
        if (self.mode == StudioMode::Live || self.focus_mode) && flags.contains(DirtyFlags::LIVE) {
            self.sync_live_views(ui);
        }

        // Always keep Living Vocal Core, Mini-Core, Pitch Ribbon & Observatory fresh on state sync
        if flags.contains(DirtyFlags::PREFS)
            || flags.contains(DirtyFlags::RESULT_MODELS)
            || flags.contains(DirtyFlags::CHARTS)
            || flags.contains(DirtyFlags::LIVE)
        {
            self.sync_motion_inputs(ui);
            self.render_kinetic_canvases_to_ui(ui, true);
        }
    }
}
