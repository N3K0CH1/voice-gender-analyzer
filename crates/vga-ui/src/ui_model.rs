//! Unified Slint UI model builders parameterized by `UiPlatformProfile::{Desktop, Android}`.
//! Single source of truth for localized `UiStrings`, pillar cards (with radial gauge alignment),
//! coaching cards, KPI medallions (with explainer tooltips), Voice Journey Observatory stars & takes,
//! Live Pillar Satellite Legend pills, `Ctrl+K` Command Palette items, Details tables & GPU images.

use std::rc::Rc;

use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};
use vga_app::session::{
    compact_filename, format_details_metric_rows, format_details_quality_rows,
    format_details_segments, snap_zero, TakeRing,
};
use vga_charts::{effective_profile_mode, RenderedImage};
use vga_core::{
    build_coaching, build_pillar_text, desk_str, ext_str, get_passage_title, hz_to_note, lang_idx,
    ui_str, LiveSnapshot, VgaResult, DS_ACTIVE_DRILL, DS_BOOST_OFF, DS_BOOST_ON, DS_CANCEL,
    DS_CLICK_TIMELINE_HINT, DS_GOAL_SHORT, DS_LANG_TITLE, DS_ONB_FEMALE, DS_ONB_FEMALE_DESC,
    DS_ONB_MALE, DS_ONB_MALE_DESC, DS_ONB_NB, DS_ONB_NB_DESC, DS_ONB_SUB, DS_ONB_TITLE,
    DS_PAUSE_BTN, DS_PLAY_BTN, DS_RESET_DEF, DS_SAVE, DS_SET_IDENTITY, DS_TAKES_TITLE,
    DS_TRUST_FORMATS, DS_TRUST_OFFLINE, DS_TRUST_PILLARS, U_ANALYZING, U_APP_TITLE, U_AUTHOR_BADGE,
    U_AX_PITCH, U_AX_SIB, U_AX_SOFT, U_AX_VOWEL, U_AX_VTL, U_BACK, U_CHOOSE_FILE, U_CLOSE, U_COACH_CALLOUT, U_COACH_DESC,
    U_COACH_TITLE, U_COL_F0, U_COL_FMT, U_COL_HNR, U_COL_LOCF, U_COL_WIN, U_COPIED, U_COPY_REPORT,
    U_DET_NOSEG, U_DET_SEC1, U_DET_SEC2, U_DET_SEC3, U_DRILL_LBL, U_EXPL_BEG, U_EXPL_COMB,
    U_EXPL_EXP, U_EXPORT_BTN, U_EXP_AUDIO_S, U_EXP_AUDIO_T, U_EXP_IMG_S, U_EXP_IMG_T, U_EXP_JSON_S,
    U_EXP_JSON_T, U_EXP_TXT_S, U_EXP_TXT_T, U_FEMALE_LIKELIHOOD, U_FEMALE_W, U_G1_S, U_G1_T,
    U_G2_S, U_G2_T, U_G3_S, U_G3_T, U_GATE_0, U_GATE_1, U_GATE_2, U_GAUGE_L, U_GAUGE_M, U_GAUGE_R,
    U_HELP_ABOUT, U_HELP_APP_K, U_HELP_AUTH_K, U_HELP_ENG_K, U_HELP_ENG_V, U_HELP_GUIDE,
    U_HELP_TITLE, U_HELP_VER_K, U_HIDE_TIPS, U_HINT_SHORTCUTS, U_ID_F, U_ID_M, U_ID_NB, U_LEANS_F,
    U_LEANS_M, U_LIVE_RECORD, U_LIVE_TITLE, U_LOCKED_MSG, U_MALE_LIKELIHOOD, U_MALE_W, U_MANUAL,
    U_MEASURED, U_NA, U_NEUTRAL_OV, U_NEUTRAL_W, U_NOT_MEASURED, U_OBS_TITLE, U_OPEN_AUDIO,
    U_PRACTICE_LIVE, U_PRIO_HIGH, U_PRIO_MED, U_PRIO_STR, U_PROMPT_MODE, U_RECORD_LIVE, U_REFR_BTN,
    U_RPT_DATE, U_SET_AUTO, U_SET_BOOST, U_SET_EXPL, U_SET_GATE, U_SET_GATE_SUB,
    U_SET_GRP1, U_SET_GRP2, U_SET_GRP3, U_SET_LANG, U_SET_MIC, U_SET_OUT, U_SET_REFR,
    U_SET_SCALE, U_SET_THEME, U_SET_TITLE, U_START_REC, U_STOP_REEVAL, U_SUMMARY_TITLE,
    U_TAB_COACHING, U_TAB_DETAILS, U_TAB_FORMANTS, U_TAB_OVERVIEW, U_TAB_PITCH, U_TYP_RANGE,
    U_WEIGHT, U_WELCOME_DESC, VGA_APP_VERSION, VGA_LANG_NAMES, VGA_NUM_LANGS, X_AND_FORMATS_PILL,
    X_AND_GUIDE_STEP1_SUB, X_AND_METRIC_INTONATION, X_AND_METRIC_JITTER_FRY, X_AND_METRIC_SPAN,
    X_AND_MIC_MODE_FILTER, X_AND_MIC_MODE_HINT_FILTER, X_AND_MIC_MODE_HINT_RAW, X_AND_MIC_MODE_RAW,
    X_AND_SHARE, X_AND_TAP_SEGMENT_HINT, X_AND_WELCOME_DESC, X_BREAKTHROUGH, X_CLIP_ALERT,
    X_CMD_PLACEHOLDER, X_CMD_TITLE, X_COLLAPSE_HERO, X_FOCUS_BADGE, X_FOCUS_EXIT, X_FOCUS_OPEN,
    X_FOCUS_RETURN, X_FOCUS_TITLE, X_INSPECTOR_CONTROLS, X_INSPECTOR_OPEN, X_INSPECTOR_PIPELINE,
    X_INSPECTOR_PULL, X_INSPECTOR_SET_BASE, X_INSPECTOR_TITLE, X_JOURNEY_BEST_ALIGN,
    X_JOURNEY_EMPTY, X_JOURNEY_HIDE_SKY, X_JOURNEY_SHOW_SKY, X_JOURNEY_STEADIEST,
    X_JOURNEY_SUBTITLE, X_JOURNEY_TAKES_COUNT, X_OFFLINE_SHIELD, X_PRACTICE_FOCUS,
    X_SET_ATMOSPHERE, X_SET_ATMOSPHERE_DESC, X_SET_ATMO_AURORA, X_SET_ATMO_MINT, X_SET_ATMO_MONO,
    X_SET_ATMO_PRISM, X_SET_ATMO_VELVET, X_SET_DENSITY, X_SET_DENSITY_COMFORT,
    X_SET_DENSITY_COMPACT, X_SET_GLOW, X_SET_GLOW_NONE, X_SET_GLOW_SUBTLE, X_SET_GLOW_ULTRA,
    X_SET_GLOW_VIVID, X_SET_HIGH_CONTRAST, X_SET_HIGH_CONTRAST_DESC, X_SET_LIVE_PREVIEW,
    X_STREAK_IN_GOAL, X_TAB_JOURNEY, X_THEME_OBSIDIAN, X_THEME_PORCELAIN,
};
use vga_icon::render_studio_icon_rgba;

use crate::motion::{
    is_female_pct_in_goal, semantic_acoustic_rgb, CoreSatellite, ObservatoryStar,
};
use crate::{
    CoachCardItem, CommandItem, JourneyTakeItem, KpiItem, LangItem, MetricRow, PillarItem,
    PromptItem, SatellitePill, SegmentRow, TakeItem, UiStrings,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiPlatformProfile {
    Desktop,
    Android,
}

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

pub fn build_ui_strings(lang: &str, profile: UiPlatformProfile) -> UiStrings {
    let li = lang_idx(lang);
    let u = |k: usize| SharedString::from(ui_str(li, k));
    let d = |k: usize| SharedString::from(desk_str(li, k));
    let x = |k: usize| SharedString::from(ext_str(li, k));
    let is_android = profile == UiPlatformProfile::Android;
    UiStrings {
        app_title: u(U_APP_TITLE),
        open_audio: u(U_OPEN_AUDIO),
        live_record: u(U_LIVE_RECORD),
        tab_overview: u(U_TAB_OVERVIEW),
        tab_coaching: u(U_TAB_COACHING),
        tab_pitch: u(U_TAB_PITCH),
        tab_formants: u(U_TAB_FORMANTS),
        tab_details: u(U_TAB_DETAILS),
        tab_journey: x(X_TAB_JOURNEY),
        export_btn: u(U_EXPORT_BTN),
        welcome_desc: if is_android { x(X_AND_WELCOME_DESC) } else { u(U_WELCOME_DESC) },
        choose_file: u(U_CHOOSE_FILE),
        record_live: u(U_RECORD_LIVE),
        analyzing: u(U_ANALYZING),
        trust_offline: d(DS_TRUST_OFFLINE),
        trust_formats: if is_android { x(X_AND_FORMATS_PILL) } else { d(DS_TRUST_FORMATS) },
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
        boost_on: d(DS_BOOST_ON),
        boost_off: d(DS_BOOST_OFF),
        summary_title: u(U_SUMMARY_TITLE),
        expl_beg: u(U_EXPL_BEG),
        expl_comb: u(U_EXPL_COMB),
        expl_exp: u(U_EXPL_EXP),
        coach_callout: u(U_COACH_CALLOUT),
        obs_title: u(U_OBS_TITLE),
        coach_title: u(U_COACH_TITLE),
        coach_desc: u(U_COACH_DESC),
        id_f: u(U_ID_F),
        id_m: u(U_ID_M),
        id_nb: u(U_ID_NB),
        hide_tips: u(U_HIDE_TIPS),
        locked_msg: u(U_LOCKED_MSG),
        drill_lbl: u(U_DRILL_LBL),
        practice_live: u(U_PRACTICE_LIVE),
        practice_focus: x(X_PRACTICE_FOCUS),
        copy_report: u(U_COPY_REPORT),
        copied: u(U_COPIED),
        det_sec1: u(U_DET_SEC1),
        det_sec2: u(U_DET_SEC2),
        det_sec3: u(U_DET_SEC3),
        det_noseg: u(U_DET_NOSEG),
        col_win: u(U_COL_WIN),
        col_f0: u(U_COL_F0),
        col_rms: SharedString::from("RMS"),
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
        mic_mode_filter: x(X_AND_MIC_MODE_FILTER),
        mic_mode_raw: x(X_AND_MIC_MODE_RAW),
        mic_mode_hint_filter: x(X_AND_MIC_MODE_HINT_FILTER),
        mic_mode_hint_raw: x(X_AND_MIC_MODE_HINT_RAW),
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
        g1_s: if is_android { x(X_AND_GUIDE_STEP1_SUB) } else { u(U_G1_S) },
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
        save_lbl: d(DS_SAVE),
        share_lbl: x(X_AND_SHARE),
        lang_title: d(DS_LANG_TITLE),
        takes_title: d(DS_TAKES_TITLE),
        version_str: SharedString::from(VGA_APP_VERSION),
        click_timeline_hint: if is_android {
            x(X_AND_TAP_SEGMENT_HINT)
        } else {
            d(DS_CLICK_TIMELINE_HINT)
        },
        // Vocal Core v3 localized strings (all 16 languages)
        focus_title: x(X_FOCUS_TITLE),
        focus_badge: x(X_FOCUS_BADGE),
        focus_exit: x(X_FOCUS_EXIT),
        focus_return: x(X_FOCUS_RETURN),
        focus_open: x(X_FOCUS_OPEN),
        theme_obsidian: x(X_THEME_OBSIDIAN),
        theme_porcelain: x(X_THEME_PORCELAIN),
        set_atmosphere: x(X_SET_ATMOSPHERE),
        set_atmosphere_desc: x(X_SET_ATMOSPHERE_DESC),
        atmo_prism: x(X_SET_ATMO_PRISM),
        atmo_aurora: x(X_SET_ATMO_AURORA),
        atmo_velvet: x(X_SET_ATMO_VELVET),
        atmo_mint: x(X_SET_ATMO_MINT),
        atmo_mono: x(X_SET_ATMO_MONO),
        set_high_contrast: x(X_SET_HIGH_CONTRAST),
        set_high_contrast_desc: x(X_SET_HIGH_CONTRAST_DESC),
        set_glow: x(X_SET_GLOW),
        glow_none: x(X_SET_GLOW_NONE),
        glow_subtle: x(X_SET_GLOW_SUBTLE),
        glow_vivid: x(X_SET_GLOW_VIVID),
        glow_ultra: x(X_SET_GLOW_ULTRA),
        set_density: x(X_SET_DENSITY),
        density_comfort: x(X_SET_DENSITY_COMFORT),
        density_compact: x(X_SET_DENSITY_COMPACT),
        set_live_preview: x(X_SET_LIVE_PREVIEW),
        inspector_title: x(X_INSPECTOR_TITLE),
        inspector_pull: x(X_INSPECTOR_PULL),
        inspector_pipeline: x(X_INSPECTOR_PIPELINE),
        inspector_controls: x(X_INSPECTOR_CONTROLS),
        inspector_set_base: x(X_INSPECTOR_SET_BASE),
        inspector_open: x(X_INSPECTOR_OPEN),
        cmd_placeholder: x(X_CMD_PLACEHOLDER),
        cmd_title: x(X_CMD_TITLE),
        journey_subtitle: x(X_JOURNEY_SUBTITLE),
        journey_hide_sky: x(X_JOURNEY_HIDE_SKY),
        journey_show_sky: x(X_JOURNEY_SHOW_SKY),
        journey_best_align: x(X_JOURNEY_BEST_ALIGN),
        journey_steadiest: x(X_JOURNEY_STEADIEST),
        journey_takes_count: x(X_JOURNEY_TAKES_COUNT),
        journey_empty: x(X_JOURNEY_EMPTY),
        streak_in_goal: x(X_STREAK_IN_GOAL),
        breakthrough_lbl: x(X_BREAKTHROUGH),
        clip_alert: x(X_CLIP_ALERT),
        offline_shield: x(X_OFFLINE_SHIELD),
        collapse_hero: x(X_COLLAPSE_HERO),
    }
}

pub fn build_lang_model(lang: &str) -> ModelRc<LangItem> {
    let cur = lang_idx(lang);
    let items: Vec<LangItem> = (0..VGA_NUM_LANGS)
        .map(|i| LangItem {
            index: i as i32,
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

pub fn build_takes_model(take_ring: &TakeRing, identity: &str) -> ModelRc<TakeItem> {
    let goal_m = identity == "male";
    let goal_nb = identity == "nonbinary";
    let items: Vec<TakeItem> = take_ring
        .takes
        .iter()
        .enumerate()
        .map(|(i, tk)| {
            let tr = &tk.res;
            let vtl_s = if tr.vtl_cm > 0.0 {
                format!(" · VTL {:.1} cm", tr.vtl_cm)
            } else {
                String::new()
            };
            let dlt_s = if i > 0 {
                let pr = &take_ring.takes[i - 1].res;
                if goal_nb {
                    format!("  (Δ {:+.1}% F)", snap_zero(tr.female_pct - pr.female_pct, 0.05))
                } else if goal_m {
                    format!("  (Δ {:+.1}%)", snap_zero(tr.male_pct - pr.male_pct, 0.05))
                } else {
                    format!("  (Δ {:+.1}%)", snap_zero(tr.female_pct - pr.female_pct, 0.05))
                }
            } else {
                String::new()
            };
            let sub = if goal_nb {
                format!("{:.1}% F · F0 {:.0} Hz{vtl_s}{dlt_s}", tr.female_pct, tr.f0_median)
            } else {
                format!(
                    "{:.1}% {} · F0 {:.0} Hz{vtl_s}{dlt_s}",
                    if goal_m { tr.male_pct } else { tr.female_pct },
                    if goal_m { "M" } else { "F" },
                    tr.f0_median
                )
            };
            TakeItem {
                index: i as i32,
                num_label: SharedString::from(format!("#{}", i + 1)),
                filename: SharedString::from(compact_filename(&tr.filename, 36)),
                subtitle: SharedString::from(sub),
                selected: Some(i) == take_ring.current,
            }
        })
        .collect();
    ModelRc::new(VecModel::from(items))
}

/// Canonical A/B baseline take index shared across Verdict deltas and Voice Journey rows.
/// Never resolves to the currently active take itself.
pub fn effective_baseline_idx(take_ring: &TakeRing, baseline_idx: Option<usize>) -> Option<usize> {
    let n = take_ring.takes.len();
    let cur = take_ring.current?;
    baseline_idx
        .filter(|&bi| bi < n && bi != cur)
        .or_else(|| if n >= 2 && cur > 0 { Some(cur - 1) } else { None })
}

/// Builds the **Voice Journey (`✦`)** synced take list, Observatory Stars, and 3 Trophy readouts!
pub fn build_journey_models(
    take_ring: &TakeRing,
    identity: &str,
    baseline_idx: Option<usize>,
    hovered_idx: Option<usize>,
    dark: bool,
) -> (
    ModelRc<JourneyTakeItem>,
    Vec<ObservatoryStar>,
    String,
    String,
    String,
) {
    let goal_mode = match identity {
        "female" => 1,
        "male" => 2,
        "nonbinary" => 3,
        _ => 0,
    };
    let n = take_ring.takes.len();
    let eff_base = effective_baseline_idx(take_ring, baseline_idx);
    let mut rows = Vec::with_capacity(n);
    let mut stars = Vec::with_capacity(n);
    let mut best_goal_score = -1.0f64;
    let mut best_goal_str = "--".to_string();
    let mut best_sd_st = f64::INFINITY;
    let mut best_sd_str = "--".to_string();

    for (i, tk) in take_ring.takes.iter().enumerate() {
        let tr = &tk.res;
        let in_goal = is_female_pct_in_goal(tr.female_pct as f32, goal_mode);
        let v_kind = if tr.female_pct >= 60.0 {
            1
        } else if tr.male_pct >= 60.0 {
            2
        } else {
            3
        };
        let is_active = Some(i) == take_ring.current;
        let is_baseline = eff_base == Some(i);
        let is_pinned_baseline = baseline_idx == Some(i) && !is_active;

        let score = match goal_mode {
            1 => tr.female_pct,
            2 => tr.male_pct,
            3 => (100.0 - (tr.female_pct - 50.0).abs() * 2.0).max(0.0),
            _ => tr.female_pct.max(tr.male_pct),
        };
        if score > best_goal_score {
            best_goal_score = score;
            best_goal_str = match goal_mode {
                1 => format!("{:.1}% F", tr.female_pct),
                2 => format!("{:.1}% M", tr.male_pct),
                3 => format!("{:.1}% Bal", score),
                _ if tr.male_pct > tr.female_pct => format!("{:.1}% M", tr.male_pct),
                _ => format!("{:.1}% F", tr.female_pct),
            };
        }
        if tr.f0_std_st > 0.0 && tr.f0_std_st < best_sd_st {
            best_sd_st = tr.f0_std_st;
            best_sd_str = format!("±{:.2} st", tr.f0_std_st);
        }

        let pct_label = match goal_mode {
            2 => format!("{:.1}% M", tr.male_pct),
            _ => format!("{:.1}% F", tr.female_pct),
        };
        let vtl_label = if tr.vtl_cm > 0.0 {
            format!("VTL {:.1} cm", tr.vtl_cm)
        } else {
            "VTL --".to_string()
        };

        rows.push(JourneyTakeItem {
            index: i as i32,
            num_label: SharedString::from(format!("#{}", i + 1)),
            filename: SharedString::from(compact_filename(&tr.filename, 34)),
            date_label: SharedString::from(if tk.analysis_date.is_empty() {
                "Session"
            } else {
                tk.analysis_date.as_str()
            }),
            f0_label: SharedString::from(format!(
                "{:.0} Hz ({})",
                tr.f0_median,
                hz_to_note(tr.f0_median)
            )),
            vtl_label: SharedString::from(vtl_label),
            pct_label: SharedString::from(pct_label),
            verdict_kind: v_kind,
            in_goal,
            is_active,
            is_baseline,
            is_pinned_baseline,
        });

        let x = if n <= 1 {
            0.50
        } else {
            0.12 + (i as f32 / (n - 1) as f32) * 0.76
        };
        let f0_norm = ((tr.f0_median as f32 - 80.0) / 220.0).clamp(0.0, 1.0);
        let y = 0.84 - f0_norm * 0.68; // High pitch near top of sky, low pitch near horizon
        let size = ((tr.voiced_duration_s as f32 / 8.0).clamp(0.0, 1.0) * 0.65 + 0.35).clamp(0.35, 1.0);
        stars.push(ObservatoryStar {
            index: i,
            x,
            y,
            size,
            rgb: semantic_acoustic_rgb(tr.female_pct as f32, dark),
            in_goal,
            is_active,
            is_baseline,
            hovered: hovered_idx == Some(i),
        });
    }

    (
        ModelRc::new(VecModel::from(rows)),
        stars,
        best_goal_str,
        best_sd_str,
        format!("{n} / 5"),
    )
}

/// Builds the 5 orbiting `CoreSatellite` specs AND matching Focus Mode `SatellitePill` legend pills!
pub fn build_satellite_pills(
    res: Option<&VgaResult>,
    live_snap: &LiveSnapshot,
    live_active: bool,
    lang: &str,
    hovered_pillar: Option<usize>,
    dark: bool,
) -> (ModelRc<SatellitePill>, Vec<CoreSatellite>) {
    let li = lang_idx(lang);
    const WEIGHTS: [f32; 5] = [0.38, 0.24, 0.14, 0.12, 0.12];
    const SHAPES: [&str; 5] = ["●", "◆", "▲", "■", "✚"];
    let labels = [
        ui_str(li, U_AX_PITCH),
        ui_str(li, U_AX_VTL),
        ui_str(li, U_AX_VOWEL),
        ui_str(li, U_AX_SOFT),
        ui_str(li, U_AX_SIB),
    ];

    let mut pills = Vec::with_capacity(5);
    let mut sats = Vec::with_capacity(5);

    for i in 0..5 {
        let (has_prob, fp, val_str) = if live_active && live_snap.voiced_count > 0 {
            let f_est = live_snap.overall_female_pct as f32;
            let v = match i {
                0 => {
                    let f0 = if live_snap.cur_f0 > 0.0 {
                        live_snap.cur_f0
                    } else {
                        live_snap.f0_median
                    };
                    if f0 > 0.0 {
                        format!("{f0:.0} Hz")
                    } else {
                        "--".to_string()
                    }
                }
                1 => {
                    if live_snap.vtl_cm > 0.0 {
                        format!("{:.1} cm", live_snap.vtl_cm)
                    } else {
                        "--".to_string()
                    }
                }
                _ => format!("{f_est:.0}%"),
            };
            (true, f_est, v)
        } else if let Some(r) = res {
            let has = r.scores.has_prob[i];
            let fp_val = (r.scores.probs[i] * 100.0).clamp(0.0, 100.0) as f32;
            let v = match i {
                0 => format!("{:.0} Hz", r.f0_median),
                1 => {
                    if r.vtl_cm > 0.0 {
                        format!("{:.1} cm", r.vtl_cm)
                    } else {
                        "--".to_string()
                    }
                }
                2 => {
                    if r.f1_open_median > 0.0 && r.f2_p75 > 0.0 {
                        format!("{:.0}/{:.0}", r.f1_open_median, r.f2_p75)
                    } else {
                        "--".to_string()
                    }
                }
                3 => {
                    if r.has_h1_h2 {
                        format!("{:+.1} dB", r.h1_h2_median_db)
                    } else {
                        "--".to_string()
                    }
                }
                _ => {
                    if r.sibilant_cog_hz > 0.0 {
                        format!("{:.1} kHz", r.sibilant_cog_hz / 1000.0)
                    } else {
                        "--".to_string()
                    }
                }
            };
            (has, fp_val, v)
        } else {
            (false, 50.0, "--".to_string())
        };

        let acc_kind = if !has_prob {
            0
        } else if fp >= 62.0 {
            1
        } else if fp <= 38.0 {
            2
        } else {
            3
        };
        pills.push(SatellitePill {
            index: i as i32,
            shape: SharedString::from(SHAPES[i]),
            label: SharedString::from(labels[i]),
            value: SharedString::from(val_str),
            accent_kind: acc_kind,
        });
        sats.push(CoreSatellite {
            index: i,
            rgb: semantic_acoustic_rgb(fp, dark),
            weight: WEIGHTS[i],
            alignment: fp / 100.0,
            measured: has_prob,
            highlighted: hovered_pillar == Some(i),
            phase_offset: (i as f32) * 0.42,
        });
    }

    (ModelRc::new(VecModel::from(pills)), sats)
}

/// Builds fuzzy-filtered `Ctrl+K` Command Palette items across actions, views, themes & atmospheres!
pub fn build_command_items(
    query: &str,
    lang: &str,
    has_result: bool,
    dark: bool,
    inspector_open: bool,
    can_toggle_result_chrome: bool,
    busy_or_capturing: bool,
) -> ModelRc<CommandItem> {
    let li = lang_idx(lang);
    let u = |k: usize| ui_str(li, k);
    let x = |k: usize| ext_str(li, k);

    let mut all = vec![
        ("open", u(U_OPEN_AUDIO), "WAV, FLAC, MP3, M4A, OGG", "Ctrl+O", "open"),
        ("live", u(U_LIVE_RECORD), u(U_LIVE_TITLE), "L", "mic"),
        ("focus", x(X_FOCUS_TITLE), x(X_FOCUS_OPEN), "F", "focus"),
        (
            "theme",
            if dark { x(X_THEME_PORCELAIN) } else { x(X_THEME_OBSIDIAN) },
            u(U_SET_THEME),
            "",
            if dark { "sun" } else { "moon" },
        ),
        ("settings", u(U_SET_TITLE), x(X_SET_ATMOSPHERE), "Ctrl+,", "gear"),
        ("help", u(U_HELP_TITLE), u(U_HELP_GUIDE), "F1", "help"),
        ("atmo:prism", x(X_SET_ATMO_PRISM), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:aurora", x(X_SET_ATMO_AURORA), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:velvet", x(X_SET_ATMO_VELVET), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:mint", x(X_SET_ATMO_MINT), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:mono", x(X_SET_ATMO_MONO), x(X_SET_ATMOSPHERE), "", "journey"),
        ("hc", x(X_SET_HIGH_CONTRAST), x(X_SET_HIGH_CONTRAST_DESC), "", "shield"),
        ("goal:cycle", desk_str(li, DS_GOAL_SHORT), u(U_COACH_TITLE), "", "cycle"),
    ];

    if has_result {
        let mut res_cmds = vec![
            ("tab:0", u(U_TAB_OVERVIEW), u(U_SUMMARY_TITLE), "1", "overview"),
            ("tab:1", u(U_TAB_COACHING), u(U_COACH_TITLE), "2", "coaching"),
            ("tab:2", u(U_TAB_PITCH), "F0 Timeline & Histogram", "3", "pitch"),
            ("tab:3", u(U_TAB_FORMANTS), "F1–F4 Vowel Space & VTL", "4", "resonance"),
            ("tab:4", u(U_TAB_DETAILS), u(U_DET_SEC3), "5", "details"),
            ("tab:5", x(X_TAB_JOURNEY), x(X_JOURNEY_SUBTITLE), "6", "journey"),
        ];
        if can_toggle_result_chrome {
            res_cmds.push((
                "inspector",
                x(X_INSPECTOR_OPEN),
                if inspector_open { "Hide Inspector" } else { x(X_INSPECTOR_TITLE) },
                "I",
                "inspector",
            ));
            res_cmds.push(("hero", x(X_COLLAPSE_HERO), "Vocal Core Horizon", "H", "collapse"));
        }
        if !busy_or_capturing {
            res_cmds.push(("export:png", u(U_EXP_IMG_T), u(U_EXP_IMG_S), "", "export"));
        }
        res_cmds.push(("copy", u(U_COPY_REPORT), u(U_EXP_TXT_T), "Ctrl+C", "details"));
        all.splice(3..3, res_cmds);
    }

    let q = query.trim().to_lowercase();
    let items: Vec<CommandItem> = all
        .into_iter()
        .filter(|(_, lbl, sub, sc, _)| {
            q.is_empty()
                || lbl.to_lowercase().contains(&q)
                || sub.to_lowercase().contains(&q)
                || sc.to_lowercase().contains(&q)
        })
        .map(|(id, lbl, sub, sc, ico)| CommandItem {
            id: SharedString::from(id),
            label: SharedString::from(lbl),
            subtitle: SharedString::from(sub),
            shortcut: SharedString::from(sc),
            icon_kind: SharedString::from(ico),
        })
        .collect();
    ModelRc::new(VecModel::from(items))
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
            let wt_frac = if has_p {
                (res.scores.norm_weights[i] / weights_total) as f32
            } else {
                0.0
            };
            let wt_pct = (wt_frac * 100.0).round() as i32;

            let (pct_label, pct_val, accent_kind) = if !has_p {
                (ui_str(li, U_NA).to_string(), 0.0f32, 0)
            } else if prof == 1 {
                let mp = 100.0 - fp;
                (
                    format!("{:.1}% {}", mp, ui_str(li, U_MALE_W)),
                    (mp / 100.0) as f32,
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
                (
                    format!("{:.1}% {}", nb, ui_str(li, U_NEUTRAL_W)),
                    (nb / 100.0) as f32,
                    3,
                )
            } else {
                (
                    format!("{:.1}% {}", fp, ui_str(li, U_FEMALE_W)),
                    (fp / 100.0) as f32,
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
                pct_label: SharedString::from(pct_label),
                pct_value: pct_val.clamp(0.0, 1.0),
                weight_frac: wt_frac,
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
            tooltip: SharedString::from("Median vocal fold vibration rate (F0). Typical norms: 165–255 Hz F, 85–155 Hz M."),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_INTONATION)),
            value: SharedString::from(format!("±{:.1} Hz ({:.2} st)", res.f0_std_hz, res.f0_std_st)),
            tooltip: SharedString::from("Pitch expressiveness measured in Hertz and musical semitones (SD)."),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_SPAN)),
            value: SharedString::from(format!("{:.0}–{:.0} Hz", res.f0_p10, res.f0_p90)),
            tooltip: SharedString::from("Core speaking pitch span from 10th to 90th percentile (ignores outliers)."),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_JITTER_FRY)),
            value: SharedString::from(format!("{:.2}% / {:.1}%", res.jitter_local_pct, res.vocal_fry_pct)),
            tooltip: SharedString::from("Cycle-to-cycle pitch micro-variation (Jitter) and low-register creak (Vocal Fry)."),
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
            tooltip: SharedString::from("Estimated acoustic Vocal Tract Length from formant spacing. Shorter VTL sounds brighter."),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from("ΔF (F1–F4)"),
            value: SharedString::from(f_hz(res.delta_f_hz)),
            tooltip: SharedString::from("Average spacing between vocal tract resonant peaks F1 through F4."),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from("F1 / F2 P75"),
            value: SharedString::from(format!("{} / {}", f_hz(res.f1_open_median), f_hz(res.f2_p75))),
            tooltip: SharedString::from("Primary open-vowel mouth & tongue resonance peaks (F1 height, F2 forwardness)."),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(format!("{} / /s/", ui_str(li, U_AX_SOFT))),
            value: SharedString::from(format!("{h12_s} / {}", f_hz(res.sibilant_cog_hz))),
            tooltip: SharedString::from("Vocal fold softness (H1–H2 spectral tilt) and high-frequency /s/ centroid."),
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
    highlight_active: bool,
) -> (ModelRc<MetricRow>, ModelRc<MetricRow>, Rc<VecModel<SegmentRow>>) {
    let q_rows: Vec<MetricRow> = format_details_quality_rows(res, lang, proc_ms)
        .into_iter()
        .map(|r| MetricRow {
            key: SharedString::from(r.key),
            val: SharedString::from(r.val),
            accent_kind: r.accent_kind,
        })
        .collect();

    let m_rows: Vec<MetricRow> = format_details_metric_rows(res, lang)
        .into_iter()
        .map(|r| MetricRow {
            key: SharedString::from(r.key),
            val: SharedString::from(r.val),
            accent_kind: r.accent_kind,
        })
        .collect();

    let segs: Vec<SegmentRow> = format_details_segments(res, lang, play_pos_s, highlight_active)
        .into_iter()
        .map(|sg| SegmentRow {
            index: sg.index,
            time_label: SharedString::from(sg.time_label),
            f0_label: SharedString::from(sg.f0_label),
            rms_label: SharedString::from(sg.rms_label),
            hnr_label: SharedString::from(sg.hnr_label),
            res_label: SharedString::from(sg.res_label),
            pct_label: SharedString::from(sg.pct_label),
            verdict_kind: sg.verdict_kind,
            active: sg.active,
        })
        .collect();

    (
        ModelRc::new(VecModel::from(q_rows)),
        ModelRc::new(VecModel::from(m_rows)),
        Rc::new(VecModel::from(segs)),
    )
}
