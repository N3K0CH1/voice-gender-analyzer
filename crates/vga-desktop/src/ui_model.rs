//! Conversions from `vga-core` & `vga-charts` into Slint UI structs, models, and GPU/SW images.

use std::rc::Rc;

use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};
use vga_charts::{effective_profile_mode, render_studio_icon_rgba, RenderedImage};
use vga_core::{
    build_coaching, build_pillar_text, desk_str, det_key_str, ext_str, fmt_c_template,
    get_passage_title, hz_to_note, lang_idx, ui_str, FmtArg, VgaResult,
    DS_ACTIVE_DRILL, DS_BOOST_OFF, DS_BOOST_ON, DS_CANCEL, DS_CLICK_TIMELINE_HINT,
    DS_ENG_NATIVE_FMT, DS_GOAL_LBL, DS_GOAL_SHORT, DS_LANG_TITLE, DS_NOISE_FILTER_ON,
    DS_OBS_DIVERGE_FMT, DS_OBS_OCTAVE_FMT, DS_ONB_FEMALE, DS_ONB_FEMALE_DESC, DS_ONB_MALE,
    DS_ONB_MALE_DESC, DS_ONB_NB, DS_ONB_NB_DESC, DS_ONB_SUB, DS_ONB_TITLE, DS_PAUSE_BTN,
    DS_PLAY_BTN, DS_RESET_DEF, DS_SET_IDENTITY, DS_TAKES_TITLE, DS_TRUST_FORMATS,
    DS_TRUST_OFFLINE, DS_TRUST_PILLARS, DS_WARN_BW, DS_WARN_CLIP, DS_WARN_SHORT, DS_WARN_SNR,
    U_ANALYZING, U_APP_TITLE, U_AUTHOR_BADGE, U_AX_PITCH, U_AX_SOFT, U_AX_VTL, U_BACK,
    U_CHOOSE_FILE, U_CLOSE, U_COACH_CALLOUT, U_COACH_DESC, U_COACH_TITLE, U_COL_F0, U_COL_FMT,
    U_COL_HNR, U_COL_LOCF, U_COL_WIN, U_COPIED, U_COPY_REPORT, U_DET_NOSEG, U_DET_SEC1,
    U_DET_SEC2, U_DET_SEC3, U_DRILL_LBL, U_EXPL_BEG, U_EXPL_COMB, U_EXPL_EXP, U_EXPORT_BTN,
    U_EXP_AUDIO_S, U_EXP_AUDIO_T, U_EXP_IMG_S, U_EXP_IMG_T, U_EXP_JSON_S, U_EXP_JSON_T,
    U_EXP_TXT_S, U_EXP_TXT_T, U_FEMALE_LIKELIHOOD, U_FEMALE_W, U_G1_S, U_G1_T, U_G2_S, U_G2_T,
    U_G3_S, U_G3_T, U_GATE_0, U_GATE_1, U_GATE_2, U_GAUGE_L, U_GAUGE_M, U_GAUGE_R, U_GOAL_F,
    U_GOAL_M, U_GOAL_NB, U_HELP_ABOUT, U_HELP_APP_K, U_HELP_AUTH_K, U_HELP_ENG_K, U_HELP_ENG_V,
    U_HELP_GUIDE, U_HELP_TITLE, U_HELP_VER_K, U_HIDE_TIPS, U_HINT_SHORTCUTS, U_ID_F, U_ID_M,
    U_ID_NB, U_LEANS_F, U_LEANS_M, U_LIVE_RECORD, U_LIVE_TITLE, U_LOCKED_MSG, U_MALE_LIKELIHOOD,
    U_MALE_W, U_MANUAL, U_MEASURED, U_NA, U_NEUTRAL_OV, U_NEUTRAL_W, U_NOT_MEASURED, U_OBS_CLEAN,
    U_OBS_TITLE, U_OPEN_AUDIO, U_OPEN_COACHING, U_PRACTICE_LIVE, U_PRIO_HIGH, U_PRIO_MED,
    U_PRIO_STR, U_PROMPT_MODE, U_RECORD_LIVE, U_REFR_BTN, U_RPT_DATE, U_SET_AUTO, U_SET_BOOST,
    U_SET_DARK, U_SET_EXPL, U_SET_GATE, U_SET_GATE_SUB, U_SET_GRP1, U_SET_GRP2, U_SET_GRP3,
    U_SET_LANG, U_SET_LIGHT, U_SET_MIC, U_SET_OUT, U_SET_REFR, U_SET_SCALE, U_SET_THEME,
    U_SET_TITLE, U_START_REC, U_STOP_REEVAL, U_SUMMARY_TITLE, U_TAB_COACHING, U_TAB_DETAILS,
    U_TAB_FORMANTS, U_TAB_OVERVIEW, U_TAB_PITCH, U_TYP_RANGE, U_WEIGHT, U_WELCOME_DESC,
    VGA_APP_VERSION, VGA_LANG_CODES, VGA_LANG_NAMES, VGA_NUM_LANGS, X_AND_METRIC_INTONATION,
    X_AND_METRIC_JITTER_FRY, X_AND_METRIC_SPAN,
};

use crate::{CoachCardItem, KpiItem, LangItem, MetricRow, PillarItem, PromptItem, SegmentRow, UiStrings};

pub fn rendered_to_slint_image(img: RenderedImage) -> Image {
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&img.rgba, img.width, img.height);
    Image::from_rgba8_premultiplied(buf)
}

pub fn studio_icon_image(size: u32) -> Image {
    let s = size.clamp(16, 1024);
    let rgba = render_studio_icon_rgba(s);
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, s, s);
    Image::from_rgba8(buf)
}

pub fn build_ui_strings(lang: &str) -> UiStrings {
    let li = lang_idx(lang);
    let u = |k: usize| SharedString::from(ui_str(li, k));
    let d = |k: usize| SharedString::from(desk_str(li, k));
    UiStrings {
        app_title: u(U_APP_TITLE),
        open_audio: u(U_OPEN_AUDIO),
        live_record: u(U_LIVE_RECORD),
        tab_overview: u(U_TAB_OVERVIEW),
        tab_coaching: u(U_TAB_COACHING),
        tab_pitch: u(U_TAB_PITCH),
        tab_formants: u(U_TAB_FORMANTS),
        tab_details: u(U_TAB_DETAILS),
        export_btn: u(U_EXPORT_BTN),
        welcome_desc: u(U_WELCOME_DESC),
        choose_file: u(U_CHOOSE_FILE),
        record_live: u(U_RECORD_LIVE),
        analyzing: u(U_ANALYZING),
        trust_offline: d(DS_TRUST_OFFLINE),
        trust_formats: d(DS_TRUST_FORMATS),
        trust_pillars: d(DS_TRUST_PILLARS),
        hint_shortcuts: u(U_HINT_SHORTCUTS),
        female_likelihood: u(U_FEMALE_LIKELIHOOD),
        male_likelihood: u(U_MALE_LIKELIHOOD),
        gauge_l: u(U_GAUGE_L),
        gauge_m: u(U_GAUGE_M),
        gauge_r: u(U_GAUGE_R),
        play_btn: d(DS_PLAY_BTN),
        pause_btn: d(DS_PAUSE_BTN),
        goal_short: d(DS_GOAL_SHORT),
        goal_lbl: d(DS_GOAL_LBL),
        boost_on: d(DS_BOOST_ON),
        boost_off: d(DS_BOOST_OFF),
        summary_title: u(U_SUMMARY_TITLE),
        expl_beg: u(U_EXPL_BEG),
        expl_comb: u(U_EXPL_COMB),
        expl_exp: u(U_EXPL_EXP),
        coach_callout: u(U_COACH_CALLOUT),
        open_coaching: u(U_OPEN_COACHING),
        obs_title: u(U_OBS_TITLE),
        coach_title: u(U_COACH_TITLE),
        coach_desc: u(U_COACH_DESC),
        id_f: u(U_ID_F),
        id_m: u(U_ID_M),
        id_nb: u(U_ID_NB),
        hide_tips: u(U_HIDE_TIPS),
        locked_msg: u(U_LOCKED_MSG),
        goal_f: u(U_GOAL_F),
        goal_m: u(U_GOAL_M),
        goal_nb: u(U_GOAL_NB),
        drill_lbl: u(U_DRILL_LBL),
        practice_live: u(U_PRACTICE_LIVE),
        copy_report: u(U_COPY_REPORT),
        copied: u(U_COPIED),
        det_sec1: u(U_DET_SEC1),
        det_sec2: u(U_DET_SEC2),
        det_sec3: u(U_DET_SEC3),
        det_noseg: u(U_DET_NOSEG),
        col_win: u(U_COL_WIN),
        col_f0: u(U_COL_F0),
        col_hnr: u(U_COL_HNR),
        col_fmt: u(U_COL_FMT),
        col_locf: u(U_COL_LOCF),
        rpt_date: u(U_RPT_DATE),
        live_title: u(U_LIVE_TITLE),
        prompt_mode: u(U_PROMPT_MODE),
        active_drill: d(DS_ACTIVE_DRILL),
        start_rec: u(U_START_REC),
        stop_reeval: u(U_STOP_REEVAL),
        back_btn: u(U_BACK),
        cancel_btn: d(DS_CANCEL),
        set_title: u(U_SET_TITLE),
        set_grp1: u(U_SET_GRP1),
        set_lang: u(U_SET_LANG),
        set_theme: u(U_SET_THEME),
        set_dark: u(U_SET_DARK),
        set_light: u(U_SET_LIGHT),
        set_expl: u(U_SET_EXPL),
        set_scale: u(U_SET_SCALE),
        set_identity: d(DS_SET_IDENTITY),
        set_grp2: u(U_SET_GRP2),
        set_mic: u(U_SET_MIC),
        set_out: u(U_SET_OUT),
        set_boost: u(U_SET_BOOST),
        set_refr: u(U_SET_REFR),
        refr_btn: u(U_REFR_BTN),
        set_grp3: u(U_SET_GRP3),
        set_auto: u(U_SET_AUTO),
        manual_lbl: u(U_MANUAL),
        set_gate: u(U_SET_GATE),
        set_gate_sub: u(U_SET_GATE_SUB),
        gate_0: u(U_GATE_0),
        gate_1: u(U_GATE_1),
        gate_2: u(U_GATE_2),
        reset_def: d(DS_RESET_DEF),
        help_title: u(U_HELP_TITLE),
        author_badge: u(U_AUTHOR_BADGE),
        help_about: u(U_HELP_ABOUT),
        help_app_k: u(U_HELP_APP_K),
        help_ver_k: u(U_HELP_VER_K),
        help_auth_k: u(U_HELP_AUTH_K),
        help_eng_k: u(U_HELP_ENG_K),
        help_eng_v: u(U_HELP_ENG_V),
        help_guide: u(U_HELP_GUIDE),
        g1_t: u(U_G1_T),
        g1_s: u(U_G1_S),
        g2_t: u(U_G2_T),
        g2_s: u(U_G2_S),
        g3_t: u(U_G3_T),
        g3_s: u(U_G3_S),
        close_lbl: u(U_CLOSE),
        onb_title: d(DS_ONB_TITLE),
        onb_sub: d(DS_ONB_SUB),
        onb_female: d(DS_ONB_FEMALE),
        onb_female_desc: d(DS_ONB_FEMALE_DESC),
        onb_male: d(DS_ONB_MALE),
        onb_male_desc: d(DS_ONB_MALE_DESC),
        onb_nb: d(DS_ONB_NB),
        onb_nb_desc: d(DS_ONB_NB_DESC),
        exp_audio_t: u(U_EXP_AUDIO_T),
        exp_audio_s: u(U_EXP_AUDIO_S),
        exp_img_t: u(U_EXP_IMG_T),
        exp_img_s: u(U_EXP_IMG_S),
        exp_txt_t: u(U_EXP_TXT_T),
        exp_txt_s: u(U_EXP_TXT_S),
        exp_json_t: u(U_EXP_JSON_T),
        exp_json_s: u(U_EXP_JSON_S),
        lang_title: d(DS_LANG_TITLE),
        takes_title: d(DS_TAKES_TITLE),
        version_str: SharedString::from(VGA_APP_VERSION),
        click_timeline_hint: d(DS_CLICK_TIMELINE_HINT),
    }
}

pub fn build_lang_model(lang: &str) -> ModelRc<LangItem> {
    let cur = lang_idx(lang);
    let items: Vec<LangItem> = (0..VGA_NUM_LANGS)
        .map(|i| LangItem {
            index: i as i32,
            code: SharedString::from(VGA_LANG_CODES[i]),
            name: SharedString::from(VGA_LANG_NAMES[i]),
            selected: i == cur,
        })
        .collect();
    ModelRc::new(VecModel::from(items))
}

pub fn build_prompt_model(lang: &str, selected_idx: usize) -> ModelRc<PromptItem> {
    let items: Vec<PromptItem> = (0..4)
        .map(|i| PromptItem {
            index: i as i32,
            title: SharedString::from(get_passage_title(lang, i)),
            selected: i == selected_idx,
        })
        .collect();
    ModelRc::new(VecModel::from(items))
}

pub fn compact_filename(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return name.to_string();
    }
    let keep = max_chars - 3;
    let head = keep * 2 / 3;
    let tail = keep - head;
    let prefix: String = chars[..head].iter().collect();
    let suffix: String = chars[chars.len() - tail..].iter().collect();
    format!("{prefix}...{suffix}")
}

pub fn build_quality_warning(res: &VgaResult, lang: &str) -> String {
    let li = lang_idx(lang);
    let mut parts = Vec::new();
    if res.clipped_pct > 1.0 {
        parts.push(format!(
            "{} ({:.1}%)",
            desk_str(li, DS_WARN_CLIP),
            res.clipped_pct
        ));
    }
    if res.snr_db < 12.0 {
        parts.push(format!(
            "{} (SNR {:.1} dB)",
            desk_str(li, DS_WARN_SNR),
            res.snr_db
        ));
    }
    if res.voiced_duration_s < 1.5 {
        parts.push(format!(
            "{} ({:.1}s)",
            desk_str(li, DS_WARN_SHORT),
            res.voiced_duration_s
        ));
    }
    if res.effective_bandwidth_hz > 0 && res.effective_bandwidth_hz < 5500 {
        parts.push(format!(
            "{} (~{} Hz)",
            desk_str(li, DS_WARN_BW),
            res.effective_bandwidth_hz
        ));
    }
    parts.join("  ·  ")
}

pub fn build_observations(res: &VgaResult, lang: &str) -> String {
    let li = lang_idx(lang);
    let mut lines = Vec::new();
    if res.scores.has_prob[0] && res.scores.has_prob[1] {
        let diff = (res.scores.probs[0] - res.scores.probs[1]).abs() * 100.0;
        if diff >= 25.0 {
            lines.push(fmt_c_template(
                desk_str(li, DS_OBS_DIVERGE_FMT),
                &[
                    FmtArg::Float(res.scores.probs[0] * 100.0),
                    FmtArg::Float(res.scores.probs[1] * 100.0),
                ],
            ));
        }
    }
    if res.octave_corrections_count >= 3 {
        lines.push(fmt_c_template(
            desk_str(li, DS_OBS_OCTAVE_FMT),
            &[FmtArg::Int(res.octave_corrections_count as i64)],
        ));
    }
    if res.noise_reduced {
        lines.push(format!("• {}", desk_str(li, DS_NOISE_FILTER_ON)));
    }
    if lines.is_empty() {
        ui_str(li, U_OBS_CLEAN).to_string()
    } else {
        lines.join("\n")
    }
}

pub fn build_pillars_model(
    res: &VgaResult,
    lang: &str,
    expl: &str,
    identity: &str,
) -> ModelRc<PillarItem> {
    let li = lang_idx(lang);
    let prof = effective_profile_mode(res, identity);
    let weights_total: f64 = res.scores.norm_weights.iter().sum::<f64>().max(1e-6);
    const TARGET_TABS: [i32; 5] = [2, 3, 3, 4, 4];

    let items: Vec<PillarItem> = (0..5)
        .map(|i| {
            let pt = build_pillar_text(res, i, lang, expl);
            let has_p = res.scores.has_prob[i];
            let fp = (res.scores.probs[i] * 100.0).clamp(0.0, 100.0);
            let wt_pct = if has_p {
                (res.scores.norm_weights[i] / weights_total * 100.0).round() as i32
            } else {
                0
            };

            let (pct_label, accent_kind) = if !has_p {
                (ui_str(li, U_NA).to_string(), 0)
            } else if prof == 1 {
                (
                    format!("{:.1}% {}", 100.0 - fp, ui_str(li, U_MALE_W)),
                    if fp <= 38.0 {
                        2
                    } else if fp >= 62.0 {
                        1
                    } else {
                        3
                    },
                )
            } else if prof == 2 {
                let nb = (100.0 - (fp - 50.0).abs() * 2.0).max(0.0);
                (format!("{:.1}% {}", nb, ui_str(li, U_NEUTRAL_W)), 3)
            } else {
                (
                    format!("{:.1}% {}", fp, ui_str(li, U_FEMALE_W)),
                    if fp >= 62.0 {
                        1
                    } else if fp <= 38.0 {
                        2
                    } else {
                        3
                    },
                )
            };

            let (status_text, status_kind) = if !has_p {
                (ui_str(li, U_NOT_MEASURED), 0)
            } else if fp >= 60.0 {
                (ui_str(li, U_LEANS_F), 1)
            } else if fp <= 40.0 {
                (ui_str(li, U_LEANS_M), 2)
            } else {
                (ui_str(li, U_NEUTRAL_OV), 3)
            };

            PillarItem {
                index: i as i32,
                title: SharedString::from(pt.name),
                short_name: SharedString::from(pt.short_name),
                pct_label: SharedString::from(pct_label),
                accent_kind,
                weight_label: SharedString::from(format!("{}: {}%", ui_str(li, U_WEIGHT), wt_pct)),
                has_prob: has_p,
                needle_pos: ((100.0 - fp) / 100.0).clamp(0.01, 0.99) as f32,
                status_text: SharedString::from(status_text),
                status_kind,
                measured: SharedString::from(format!("{}: {}", ui_str(li, U_MEASURED), pt.measured_summary)),
                interp: SharedString::from(pt.interpretation),
                norms: SharedString::from(format!("{}: {}", ui_str(li, U_TYP_RANGE), pt.reference_norms)),
                target_tab: TARGET_TABS[i],
            }
        })
        .collect();
    ModelRc::new(VecModel::from(items))
}

pub fn build_coaching_model(
    res: &VgaResult,
    identity: &str,
    lang: &str,
) -> (Vec<vga_core::CoachItem>, ModelRc<CoachCardItem>) {
    let li = lang_idx(lang);
    let raw = build_coaching(res, identity, lang, 6);
    let ui: Vec<CoachCardItem> = raw
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let (badge_text, badge_kind) = match c.priority.as_str() {
                "high" => (ui_str(li, U_PRIO_HIGH), 0),
                "medium" => (ui_str(li, U_PRIO_MED), 1),
                _ => (ui_str(li, U_PRIO_STR), 2),
            };
            let (cur_lbl, tgt_lbl) = if let Some((a, b)) = c.current_vs_target.split_once(" -> ") {
                (a.trim().to_string(), b.trim().to_string())
            } else if let Some((a, b)) = c.current_vs_target.split_once('→') {
                (a.trim().to_string(), b.trim().to_string())
            } else {
                (c.current_vs_target.clone(), String::new())
            };
            CoachCardItem {
                index: i as i32,
                badge_text: SharedString::from(badge_text),
                badge_kind,
                title: SharedString::from(c.title.as_str()),
                current_label: SharedString::from(cur_lbl),
                target_label: SharedString::from(tgt_lbl),
                advice: SharedString::from(c.what_to_do.as_str()),
                drill_title: SharedString::from(c.exercise_title.as_str()),
                drill_body: SharedString::from(c.exercise_steps.as_str()),
                prompt_idx: c.suggested_prompt_idx,
            }
        })
        .collect();
    (raw, ModelRc::new(VecModel::from(ui)))
}

pub fn build_pitch_kpis(res: &VgaResult, lang: &str) -> ModelRc<KpiItem> {
    let li = lang_idx(lang);
    let note = hz_to_note(res.f0_median);
    let items = vec![
        KpiItem {
            label: SharedString::from(ui_str(li, U_AX_PITCH)),
            value: SharedString::from(format!("{:.1} Hz ({note})", res.f0_median)),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_INTONATION)),
            value: SharedString::from(format!("±{:.1} Hz ({:.2} st)", res.f0_std_hz, res.f0_std_st)),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_SPAN)),
            value: SharedString::from(format!("{:.0}–{:.0} Hz", res.f0_p10, res.f0_p90)),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_JITTER_FRY)),
            value: SharedString::from(format!("{:.2}% / {:.1}%", res.jitter_local_pct, res.vocal_fry_pct)),
            accent_kind: 4,
        },
    ];
    ModelRc::new(VecModel::from(items))
}

pub fn build_res_kpis(res: &VgaResult, lang: &str) -> ModelRc<KpiItem> {
    let li = lang_idx(lang);
    let na = ui_str(li, U_NA);
    let f_hz = |v: f64| -> String {
        if v > 0.0 && v.is_finite() {
            format!("{v:.0} Hz")
        } else {
            na.to_string()
        }
    };
    let vtl_s = if res.vtl_cm > 0.0 {
        format!("{:.2} cm", res.vtl_cm)
    } else {
        na.to_string()
    };
    let h12_s = if res.has_h1_h2 {
        format!("{:+.1} dB", res.h1_h2_median_db)
    } else {
        na.to_string()
    };
    let items = vec![
        KpiItem {
            label: SharedString::from(ui_str(li, U_AX_VTL)),
            value: SharedString::from(vtl_s),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from("ΔF (F1–F4)"),
            value: SharedString::from(f_hz(res.delta_f_hz)),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from("F1 / F2 P75"),
            value: SharedString::from(format!("{} / {}", f_hz(res.f1_open_median), f_hz(res.f2_p75))),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(format!("{} / /s/", ui_str(li, U_AX_SOFT))),
            value: SharedString::from(format!("{h12_s} / {}", f_hz(res.sibilant_cog_hz))),
            accent_kind: 4,
        },
    ];
    ModelRc::new(VecModel::from(items))
}

pub fn build_details_models(
    res: &VgaResult,
    lang: &str,
    proc_ms: f64,
    play_pos_s: f64,
    is_playing: bool,
) -> (ModelRc<MetricRow>, ModelRc<MetricRow>, Rc<VecModel<SegmentRow>>) {
    let li = lang_idx(lang);
    let na = ui_str(li, U_NA);
    let f_hz = |v: f64| -> String {
        if v > 0.0 && v.is_finite() {
            format!("{v:.0} Hz")
        } else {
            na.to_string()
        }
    };

    let mut q_rows = vec![
        MetricRow {
            key: SharedString::from(det_key_str(li, 0)),
            val: SharedString::from(format!(
                "{} / {} · {} Hz",
                res.format_name, res.codec, res.orig_sr
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 1)),
            val: SharedString::from(format!(
                "{:.2}s ({} {:.2}s)",
                res.analyzed_duration_s,
                ui_str(li, vga_core::U_VOICED_WORD),
                res.voiced_duration_s
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 2)),
            val: SharedString::from(format!(
                "~{} Hz  |  SNR {:.1} dB",
                res.effective_bandwidth_hz, res.snr_db
            )),
            accent_kind: if res.snr_db < 12.0 { 2 } else { 0 },
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 3)),
            val: SharedString::from(format!(
                "Peak {:.1} / RMS {:.1} dBFS  |  Clipped {:.2}%",
                res.orig_peak_dbfs, res.orig_rms_dbfs, res.clipped_pct
            )),
            accent_kind: if res.clipped_pct > 1.0 { 2 } else { 0 },
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 4)),
            val: SharedString::from(fmt_c_template(
                desk_str(li, DS_ENG_NATIVE_FMT),
                &[FmtArg::Float(proc_ms)],
            )),
            accent_kind: 1,
        },
    ];
    if res.noise_reduced {
        q_rows.push(MetricRow {
            key: SharedString::from(desk_str(li, DS_NOISE_FILTER_ON)),
            val: SharedString::from(ui_str(li, vga_core::U_ACTIVE)),
            accent_kind: 1,
        });
    }

    let note = hz_to_note(res.f0_median);
    let h12_s = if res.has_h1_h2 {
        format!("{:+.2} dB", res.h1_h2_median_db)
    } else {
        na.to_string()
    };
    let hnr_s = if res.hnr_median_db > -90.0 {
        format!("{:.1} dB", res.hnr_median_db)
    } else {
        na.to_string()
    };
    let vtl_s = if res.vtl_cm > 0.0 {
        format!("{:.2} cm", res.vtl_cm)
    } else {
        na.to_string()
    };
    let m_rows = vec![
        MetricRow {
            key: SharedString::from(det_key_str(li, 5)),
            val: SharedString::from(format!(
                "{:.1} Hz ({note})  /  {:.1} Hz",
                res.f0_median, res.f0_mean
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 6)),
            val: SharedString::from(format!(
                "±{:.1} Hz  (±{:.2} st)",
                res.f0_std_hz, res.f0_std_st
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 7)),
            val: SharedString::from(format!(
                "{:.0} · {:.0}–{:.0} · {:.0} Hz",
                res.f0_min, res.f0_p10, res.f0_p90, res.f0_max
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 8)),
            val: SharedString::from(format!("{:.1}–{:.1} Hz", res.f0_p25, res.f0_p75)),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 9)),
            val: SharedString::from(format!(
                "{:.2}%  /  {:.2}%  /  {:.1}%",
                res.jitter_local_pct, res.shimmer_local_pct, res.vocal_fry_pct
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 10)),
            val: SharedString::from(format!(
                "{} / {} / {} / {} ({})",
                f_hz(res.f1_median),
                f_hz(res.f2_median),
                f_hz(res.f3_median),
                f_hz(res.f4_median),
                res.clean_vowel_frames
            )),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 11)),
            val: SharedString::from(format!(
                "{vtl_s}  |  ΔF {}  |  F1 {} / F2 {}",
                f_hz(res.delta_f_hz),
                f_hz(res.f1_open_median),
                f_hz(res.f2_p75)
            )),
            accent_kind: 1,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 12)),
            val: SharedString::from(format!("{h12_s}  /  {hnr_s}")),
            accent_kind: 0,
        },
        MetricRow {
            key: SharedString::from(det_key_str(li, 13)),
            val: SharedString::from(format!(
                "{}  /  {} ({})",
                f_hz(res.sibilant_cog_hz),
                f_hz(res.sibilant_peak_hz),
                res.sibilant_frames
            )),
            accent_kind: 0,
        },
    ];

    let segs: Vec<SegmentRow> = res
        .segments
        .iter()
        .enumerate()
        .map(|(i, sg)| {
            let active = is_playing && play_pos_s >= sg.t_start && play_pos_s < sg.t_end;
            let vk = if sg.local_female_pct >= 60.0 {
                1
            } else if sg.local_female_pct <= 40.0 {
                2
            } else {
                3
            };
            let res_s = if sg.f3 > 0.0 {
                format!("F3 {:.0} Hz", sg.f3)
            } else {
                na.to_string()
            };
            let hnr_s = if sg.hnr_median > -90.0 {
                format!("{:.1} dB", sg.hnr_median)
            } else {
                na.to_string()
            };
            SegmentRow {
                index: i as i32,
                t_start: sg.t_start as f32,
                time_label: SharedString::from(format!("{:.1}–{:.1}s", sg.t_start, sg.t_end)),
                f0_label: SharedString::from(format!("{:.0} Hz", sg.f0_median)),
                hnr_label: SharedString::from(hnr_s),
                res_label: SharedString::from(res_s),
                pct_label: SharedString::from(format!("{:.0}% F", sg.local_female_pct)),
                verdict_kind: vk,
                active,
            }
        })
        .collect();

    (
        ModelRc::new(VecModel::from(q_rows)),
        ModelRc::new(VecModel::from(m_rows)),
        Rc::new(VecModel::from(segs)),
    )
}
