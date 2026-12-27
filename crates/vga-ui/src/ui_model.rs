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
    ui_str, LiveSnapshot, VgaResult, DS_GOAL_SHORT, DS_PLAY_BTN, DS_TAKES_TITLE, DS_TRUST_FORMATS,
    U_AX_PITCH, U_AX_SIB, U_AX_SOFT, U_AX_VOWEL, U_AX_VTL, U_CHART_PITCH_T, U_CHART_VOWEL,
    U_COACH_TITLE, U_COPY_REPORT,
    U_DET_SEC3, U_EXP_AUDIO_S, U_EXP_AUDIO_T, U_EXP_IMG_S, U_EXP_IMG_T, U_EXP_JSON_S, U_EXP_JSON_T,
    U_EXP_TXT_S, U_EXP_TXT_T, U_FEMALE_W, U_HELP_GUIDE, U_HELP_TITLE, U_LEANS_F, U_LEANS_M,
    U_LIVE_RECORD, U_LIVE_TITLE, U_MALE_W, U_MEASURED, U_NA, U_NEUTRAL_OV, U_NEUTRAL_W,
    U_NOT_MEASURED, U_OPEN_AUDIO, U_PRIO_HIGH, U_PRIO_MED, U_PRIO_STR, U_SET_BOOST, U_SET_EXPL,
    U_SET_THEME, U_SET_TITLE, U_SUMMARY_TITLE, U_TAB_COACHING, U_TAB_DETAILS, U_TAB_FORMANTS,
    U_TAB_OVERVIEW, U_TAB_PITCH, U_TYP_RANGE, U_WEIGHT, VGA_LANG_NAMES, VGA_NUM_LANGS,
    X_AND_METRIC_INTONATION, X_AND_METRIC_JITTER_FRY, X_AND_METRIC_SPAN, X_COLLAPSE_HERO,
    X_FOCUS_OPEN, X_FOCUS_TITLE, X_INSPECTOR_OPEN, X_INSPECTOR_TITLE, X_INSP_HIDE,
    X_JOURNEY_SUBTITLE, X_KPI_TIP_DF, X_KPI_TIP_F0, X_KPI_TIP_F1F2, X_KPI_TIP_INTO,
    X_KPI_TIP_JITTER, X_KPI_TIP_SOFT, X_KPI_TIP_SPAN, X_KPI_TIP_VTL, X_SESSION_LBL,
    X_SET_ATMOSPHERE, X_SET_ATMO_AURORA, X_SET_ATMO_MINT, X_SET_ATMO_MONO, X_SET_ATMO_PRISM,
    X_SET_ATMO_VELVET, X_SET_DENSITY, X_SET_HIGH_CONTRAST, X_SET_HIGH_CONTRAST_DESC, X_TAB_JOURNEY,
    X_TAKE_NEXT, X_TAKE_PREV, X_THEME_OBSIDIAN, X_THEME_PORCELAIN,
};
use vga_icon::render_studio_icon_rgba;

use crate::motion::{
    is_female_pct_in_goal, semantic_acoustic_rgb, CoreSatellite, ObservatoryStar,
};
pub use crate::ui_strings_gen::build_ui_strings;
use crate::{
    CoachCardItem, CommandItem, JourneyTakeItem, KpiItem, LangItem, MetricRow, PillarItem,
    PromptItem, SatellitePill, SegmentRow, TakeItem,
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

/// Canonical goal/dominant-aligned single likelihood readout shared across Verdict Card,
/// Inspector, Focus Mirror, and Collapsed Horizon so Male & Balanced voices never mislabel `% F`.
/// Returns `(formatted_label, percentage_value_0_100, semantic_kind)` where `kind`: `1=F, 2=M, 3=Balanced`.
pub fn format_primary_pct(female_pct: f64, male_pct: f64, goal_mode: i32) -> (String, f32, i32) {
    let f = female_pct.clamp(0.0, 100.0);
    let m = male_pct.clamp(0.0, 100.0);
    if m >= 60.0 || (goal_mode == 2 && m >= 50.0) {
        (format!("{m:.1}% M"), m as f32, 2)
    } else if f >= 60.0 || (goal_mode == 1 && f >= 50.0) {
        (format!("{f:.1}% F"), f as f32, 1)
    } else if goal_mode == 2 {
        (format!("{m:.1}% M"), m as f32, 3)
    } else {
        (format!("{f:.1}% F"), f as f32, 3)
    }
}

pub fn build_takes_model(
    take_ring: &TakeRing,
    identity: &str,
    baseline_idx: Option<usize>,
) -> ModelRc<TakeItem> {
    let goal_mode = match identity {
        "female" => 1,
        "male" => 2,
        "nonbinary" => 3,
        _ => 0,
    };
    let eff_base = effective_baseline_idx(take_ring, baseline_idx);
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
            let (pct_s, use_male_delta) = match goal_mode {
                1 => (format!("{:.1}% F", tr.female_pct), false),
                2 => (format!("{:.1}% M", tr.male_pct), true),
                3 => (format!("{:.1}% F", tr.female_pct), false),
                _ => {
                    let (lbl, _, kind) = format_primary_pct(tr.female_pct, tr.male_pct, 0);
                    (lbl, kind == 2)
                }
            };
            let dlt_s = if i > 0 {
                let pr = &take_ring.takes[i - 1].res;
                if use_male_delta && goal_mode == 2 {
                    format!("  (Δ {:+.1}% M)", snap_zero(tr.male_pct - pr.male_pct, 0.05))
                } else {
                    format!("  (Δ {:+.1}% F)", snap_zero(tr.female_pct - pr.female_pct, 0.05))
                }
            } else {
                String::new()
            };
            let sub = format!("{pct_s} · F0 {:.0} Hz{vtl_s}{dlt_s}", tr.f0_median);
            let selected = Some(i) == take_ring.current;
            TakeItem {
                index: i as i32,
                num_label: SharedString::from(format!("#{}", i + 1)),
                filename: SharedString::from(compact_filename(&tr.filename, 36)),
                subtitle: SharedString::from(sub),
                selected,
                is_baseline: eff_base == Some(i),
                is_pinned_baseline: baseline_idx == Some(i) && !selected,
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
    lang: &str,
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
    let li = lang_idx(lang);
    let session_lbl = ext_str(li, X_SESSION_LBL);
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
                3 => format!("{:.1}% {}", score, ui_str(li, U_NEUTRAL_W)),
                _ if tr.male_pct > tr.female_pct => format!("{:.1}% M", tr.male_pct),
                _ => format!("{:.1}% F", tr.female_pct),
            };
        }
        if tr.f0_std_st > 0.0 && tr.f0_std_st < best_sd_st {
            best_sd_st = tr.f0_std_st;
            best_sd_str = format!("±{:.2} st", tr.f0_std_st);
        }

        let pct_label = format_primary_pct(tr.female_pct, tr.male_pct, goal_mode).0;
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
                session_lbl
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
            verdict_kind: v_kind,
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
            match i {
                0 => {
                    let f0 = if live_snap.cur_f0 > 0.0 {
                        live_snap.cur_f0
                    } else {
                        live_snap.f0_median
                    };
                    if f0 > 0.0 {
                        (true, f_est, format!("{f0:.0} Hz"))
                    } else {
                        (false, 50.0, "--".to_string())
                    }
                }
                1 => {
                    if live_snap.vtl_cm > 0.0 {
                        (true, f_est, format!("{:.1} cm", live_snap.vtl_cm))
                    } else {
                        (false, 50.0, "--".to_string())
                    }
                }
                2 => {
                    if live_snap.f1 > 0.0 && live_snap.f2 > 0.0 {
                        (true, f_est, format!("{:.0}/{:.0}", live_snap.f1, live_snap.f2))
                    } else {
                        (false, 50.0, "--".to_string())
                    }
                }
                // Live capture does not estimate H1-H2 softness or /s/ sibilance; dim honestly.
                _ => (false, 50.0, "--".to_string()),
            }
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

/// Actionability context for `build_command_items` so the Command Palette only exposes
/// commands that are genuinely executable in the current studio state.
#[derive(Clone, Copy, Debug)]
pub struct CommandPaletteContext {
    pub has_result: bool,
    pub has_audio: bool,
    pub can_prev_take: bool,
    pub can_next_take: bool,
    pub dark: bool,
    pub inspector_open: bool,
    pub can_toggle_hero: bool,
    pub can_toggle_inspector: bool,
    pub busy_or_capturing: bool,
}

/// Builds multi-token fuzzy-filtered `Ctrl+K` Command Palette items across actions, views,
/// exports, themes, atmospheres & studio toggles!
pub fn build_command_items(
    query: &str,
    lang: &str,
    ctx: CommandPaletteContext,
) -> ModelRc<CommandItem> {
    let li = lang_idx(lang);
    let u = |k: usize| ui_str(li, k);
    let d = |k: usize| desk_str(li, k);
    let x = |k: usize| ext_str(li, k);

    let mut all = vec![
        ("open", u(U_OPEN_AUDIO), d(DS_TRUST_FORMATS), "Ctrl+O", "open"),
        ("live", u(U_LIVE_RECORD), u(U_LIVE_TITLE), "L", "mic"),
        ("focus", x(X_FOCUS_TITLE), x(X_FOCUS_OPEN), "F", "focus"),
        (
            "theme",
            if ctx.dark { x(X_THEME_PORCELAIN) } else { x(X_THEME_OBSIDIAN) },
            u(U_SET_THEME),
            "",
            if ctx.dark { "sun" } else { "moon" },
        ),
        ("settings", u(U_SET_TITLE), x(X_SET_ATMOSPHERE), "Ctrl+,", "gear"),
        ("help", u(U_HELP_TITLE), u(U_HELP_GUIDE), "F1", "help"),
        ("atmo:prism", x(X_SET_ATMO_PRISM), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:aurora", x(X_SET_ATMO_AURORA), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:velvet", x(X_SET_ATMO_VELVET), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:mint", x(X_SET_ATMO_MINT), x(X_SET_ATMOSPHERE), "", "journey"),
        ("atmo:mono", x(X_SET_ATMO_MONO), x(X_SET_ATMOSPHERE), "", "journey"),
        ("hc", x(X_SET_HIGH_CONTRAST), x(X_SET_HIGH_CONTRAST_DESC), "", "shield"),
        ("density", x(X_SET_DENSITY), u(U_SET_TITLE), "", "collapse"),
        ("boost", u(U_SET_BOOST), u(U_SET_TITLE), "", "sparkle"),
        ("expl:cycle", u(U_SET_EXPL), u(U_SUMMARY_TITLE), "", "book"),
        ("goal:cycle", d(DS_GOAL_SHORT), u(U_COACH_TITLE), "", "cycle"),
    ];

    if ctx.has_result {
        let mut res_cmds = vec![
            ("tab:0", u(U_TAB_OVERVIEW), u(U_SUMMARY_TITLE), "1", "overview"),
            ("tab:1", u(U_TAB_COACHING), u(U_COACH_TITLE), "2", "coaching"),
            ("tab:2", u(U_TAB_PITCH), u(U_CHART_PITCH_T), "3", "pitch"),
            ("tab:3", u(U_TAB_FORMANTS), u(U_CHART_VOWEL), "4", "resonance"),
            ("tab:4", u(U_TAB_DETAILS), u(U_DET_SEC3), "5", "details"),
            ("tab:5", x(X_TAB_JOURNEY), x(X_JOURNEY_SUBTITLE), "6", "journey"),
        ];
        if !ctx.busy_or_capturing {
            if ctx.has_audio {
                res_cmds.push(("play", d(DS_PLAY_BTN), u(U_TAB_OVERVIEW), "Space", "play"));
            }
            if ctx.can_prev_take {
                res_cmds.push(("take:prev", x(X_TAKE_PREV), d(DS_TAKES_TITLE), "[", "chevron-left"));
            }
            if ctx.can_next_take {
                res_cmds.push(("take:next", x(X_TAKE_NEXT), d(DS_TAKES_TITLE), "]", "chevron-right"));
            }
        }
        if ctx.can_toggle_inspector {
            res_cmds.push((
                "inspector",
                x(X_INSPECTOR_OPEN),
                if ctx.inspector_open { x(X_INSP_HIDE) } else { x(X_INSPECTOR_TITLE) },
                "I",
                "inspector",
            ));
        }
        if ctx.can_toggle_hero {
            res_cmds.push(("hero", x(X_COLLAPSE_HERO), u(U_TAB_OVERVIEW), "H", "collapse"));
        }
        if !ctx.busy_or_capturing {
            res_cmds.push(("export:png", u(U_EXP_IMG_T), u(U_EXP_IMG_S), "", "export"));
            if ctx.has_audio {
                res_cmds.push(("export:wav", u(U_EXP_AUDIO_T), u(U_EXP_AUDIO_S), "", "export"));
            }
            res_cmds.push(("export:md", u(U_EXP_TXT_T), u(U_EXP_TXT_S), "", "export"));
            res_cmds.push(("export:json", u(U_EXP_JSON_T), u(U_EXP_JSON_S), "", "export"));
        }
        res_cmds.push(("copy", u(U_COPY_REPORT), u(U_EXP_TXT_T), "Ctrl+C", "details"));
        all.splice(3..3, res_cmds);
    }

    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    let items: Vec<CommandItem> = all
        .into_iter()
        .filter(|(id, lbl, sub, sc, _)| {
            if tokens.is_empty() {
                return true;
            }
            let hay = format!(
                "{} {} {} {}",
                lbl.to_lowercase(),
                sub.to_lowercase(),
                sc.to_lowercase(),
                id.to_lowercase()
            );
            tokens.iter().all(|tok| hay.contains(tok.as_str()))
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
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_F0)),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_INTONATION)),
            value: SharedString::from(format!("±{:.1} Hz ({:.2} st)", res.f0_std_hz, res.f0_std_st)),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_INTO)),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_SPAN)),
            value: SharedString::from(format!("{:.0}–{:.0} Hz", res.f0_p10, res.f0_p90)),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_SPAN)),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(ext_str(li, X_AND_METRIC_JITTER_FRY)),
            value: SharedString::from(format!("{:.2}% / {:.1}%", res.jitter_local_pct, res.vocal_fry_pct)),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_JITTER)),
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
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_VTL)),
            accent_kind: 1,
        },
        KpiItem {
            label: SharedString::from("ΔF (F1–F4)"),
            value: SharedString::from(f_hz(res.delta_f_hz)),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_DF)),
            accent_kind: 3,
        },
        KpiItem {
            label: SharedString::from("F1 / F2 P75"),
            value: SharedString::from(format!("{} / {}", f_hz(res.f1_open_median), f_hz(res.f2_p75))),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_F1F2)),
            accent_kind: 2,
        },
        KpiItem {
            label: SharedString::from(format!("{} / /s/", ui_str(li, U_AX_SOFT))),
            value: SharedString::from(format!("{h12_s} / {}", f_hz(res.sibilant_cog_hz))),
            tooltip: SharedString::from(ext_str(li, X_KPI_TIP_SOFT)),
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
