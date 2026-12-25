//! Sanitized Markdown voice analysis report serializer.

use crate::dsp::{VgaResult, VgaSummary};
use crate::i18n::*;
use super::report_text::build_pillar_text_inner;
use super::{build_coaching_inner, fin_round, fmt_signed_2, hz_to_note};

pub fn sanitize_md_inline(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for ch in src.chars() {
        match ch {
            '`' | '|' => out.push('_'),
            '\r' | '\n' | '\u{0085}' | '\u{2028}' | '\u{2029}' => out.push(' '),
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => {}
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

pub fn format_markdown_dated(
    r_in: &VgaResult,
    lang: &str,
    expl_mode: &str,
    proc_ms: f64,
    date_str: &str,
) -> String {
    let s = r_in.summary.scrubbed();
    format_markdown_dated_inner(&s, r_in, lang, expl_mode, proc_ms, date_str)
}

fn format_markdown_dated_inner(
    r: &VgaSummary,
    meta: &VgaResult,
    lang: &str,
    expl_mode: &str,
    proc_ms: f64,
    date_str: &str,
) -> String {
    let proc_ms = fin_round(proc_ms, 1).max(0.0);
    let li = lang_idx(lang);
    let na_s = ui_str(li, U_NA);
    let verdict = tr_verdict(r.scores.verdict_code, lang);
    let conf = tr_conf(r.scores.conf_code, lang);
    let f0_note = hz_to_note(r.f0_median);
    let safe_fn = sanitize_md_inline(&meta.filename);
    let safe_fmt = sanitize_md_inline(&meta.format_name);
    let safe_codec = sanitize_md_inline(&meta.codec);
    let safe_date = sanitize_md_inline(date_str);

    let mut sb = String::with_capacity(8192);
    sb.push_str(&format!(
        "# {} ({})\n**{}:** `{}`\n",
        ui_str(li, U_APP_TITLE),
        VGA_APP_VERSION,
        md_lbl(0, li),
        safe_fn
    ));
    if !safe_date.is_empty() {
        sb.push_str(&format!("**{}:** `{}`\n", ui_str(li, U_RPT_DATE), safe_date));
    }
    sb.push_str(&format!(
        "**{}:** **{}** ({})\n**{} / {}:** **{:.1}% {}** / **{:.1}% {}**\n\n",
        md_lbl(1, li),
        verdict,
        conf,
        ui_str(li, U_FEMALE_W),
        ui_str(li, U_MALE_W),
        r.female_pct,
        ui_str(li, U_FEMALE_W),
        r.male_pct,
        ui_str(li, U_MALE_W)
    ));
    sb.push_str(&format!(
        "## {}\n- **{}:** `{}` / `{}` ({} Hz, {} ch, {} kbps)\n- **{}:** {:.2}s ({:.2}s / {})\n- **BW / SNR:** ~{} Hz | {:.1} dB\n- **{}:** Native Compiled Rust (vga-core) ({:.1} ms)\n",
        ui_str(li, U_DET_SEC1),
        ui_str(li, U_INPUT_WORD),
        safe_fmt,
        safe_codec,
        r.orig_sr,
        r.orig_ch,
        r.bit_rate / 1000,
        ui_str(li, U_VOICED_WORD),
        r.total_duration_s,
        r.voiced_duration_s,
        r.voiced_frames_total,
        r.effective_bandwidth_hz,
        r.snr_db,
        md_lbl(4, li),
        proc_ms
    ));
    if r.noise_reduced {
        sb.push_str(&format!("- {}\n", diag_noise_reduced(li)));
    }
    sb.push('\n');
    sb.push_str(&format!(
        "## {}\n| {} | {} | {} | % {} | {} |\n| :--- | :--- | :---: | :---: | :--- |\n",
        ui_str(li, U_TAB_OVERVIEW),
        md_lbl(2, li),
        md_lbl(3, li),
        ui_str(li, U_WEIGHT),
        ui_str(li, U_FEMALE_W),
        ui_str(li, U_MEASURED)
    ));

    for i in 0..5 {
        let pt = build_pillar_text_inner(r, i, lang, expl_mode);
        let pct = if r.scores.has_prob[i] {
            format!("{:.1}%", fin_round(r.scores.probs[i].clamp(0.0, 1.0) * 100.0, 1))
        } else {
            na_s.to_string()
        };
        sb.push_str(&format!(
            "| {} | {} | {:.1}% | {} | {} — {} |\n",
            sanitize_md_inline(&pt.name),
            sanitize_md_inline(&pt.status),
            fin_round(r.scores.norm_weights[i].clamp(0.0, 1.0) * 100.0, 1),
            pct,
            sanitize_md_inline(&pt.measured_summary),
            sanitize_md_inline(&pt.interpretation)
        ));
    }

    let s_f1 = if r.f1_median > 0.0 { format!("{:.0} Hz", r.f1_median) } else { na_s.into() };
    let s_f2 = if r.f2_median > 0.0 { format!("{:.0} Hz", r.f2_median) } else { na_s.into() };
    let s_f3 = if r.f3_median > 0.0 { format!("{:.0} Hz", r.f3_median) } else { na_s.into() };
    let s_f4 = if r.f4_median > 0.0 { format!("{:.0} Hz", r.f4_median) } else { na_s.into() };
    let s_vtl = if r.vtl_cm > 0.0 { format!("{:.2} cm", r.vtl_cm) } else { na_s.into() };
    let s_hh = if r.has_h1_h2 { format!("{} dB", fmt_signed_2(r.h1_h2_median_db)) } else { na_s.into() };
    let s_hnr = if r.hnr_median_db > -90.0 { format!("{:.1} dB", r.hnr_median_db) } else { na_s.into() };
    let s_sib = if r.sibilant_cog_hz > 0.0 { format!("{:.0} Hz", r.sibilant_cog_hz) } else { na_s.into() };

    sb.push_str(&format!(
        "\n## {}\n- **{}:** {} {:.1} Hz ({}), Mean {:.1} Hz, SD {:.1} Hz ({:.2} st) | {:.1}-{:.1} Hz | Jitter {:.2}% | Shimmer {:.2}% | Vocal Fry {:.1}%\n",
        ui_str(li, U_DET_SEC2),
        ui_str(li, U_COL_F0),
        md_lbl(5, li),
        r.f0_median,
        f0_note,
        r.f0_mean,
        r.f0_std_hz,
        r.f0_std_st,
        r.f0_min,
        r.f0_max,
        r.jitter_local_pct,
        r.shimmer_local_pct,
        r.vocal_fry_pct
    ));
    sb.push_str(&format!(
        "- **{} ({}):** F1={}, F2={}, F3={}, F4={}, VTL={} | H1-H2={} | HNR={} | {}={}\n",
        ui_str(li, U_AX_VOWEL),
        r.clean_vowel_frames,
        s_f1,
        s_f2,
        s_f3,
        s_f4,
        s_vtl,
        s_hh,
        s_hnr,
        ui_str(li, U_AX_SIB),
        s_sib
    ));

    sb
}

pub fn format_markdown_ex(
    r_in: &VgaResult,
    lang: &str,
    expl_mode: &str,
    identity: &str,
    proc_ms: f64,
    date_str: &str,
) -> String {
    let r = r_in.summary.scrubbed();
    let mut sb = format_markdown_dated_inner(&r, r_in, lang, expl_mode, proc_ms, date_str);
    let li = lang_idx(lang);

    if !identity.is_empty() {
        let items = build_coaching_inner(&r, identity, lang, 6);
        if !items.is_empty() {
            let goal_hdr = match crate::i18n::CoachingGoal::from_str_lossy(identity) {
                crate::i18n::CoachingGoal::Female => ui_str(li, U_GOAL_F),
                crate::i18n::CoachingGoal::Male => ui_str(li, U_GOAL_M),
                _ => ui_str(li, U_GOAL_NB),
            };
            sb.push_str(&format!("\n## {} — {}\n", ui_str(li, U_TAB_COACHING), goal_hdr));
            for it in &items {
                let pl = match it.priority.as_str() {
                    "high" => ui_str(li, U_PRIO_HIGH),
                    "strength" => ui_str(li, U_PRIO_STR),
                    _ => ui_str(li, U_PRIO_MED),
                };
                sb.push_str(&format!("\n### [{}] {}\n", pl, sanitize_md_inline(&it.title)));
                if !it.current_vs_target.is_empty() {
                    sb.push_str(&format!("- {}\n", sanitize_md_inline(&it.current_vs_target)));
                }
                if !it.what_to_do.is_empty() {
                    sb.push_str(&format!("- {}\n", sanitize_md_inline(&it.what_to_do)));
                }
                if !it.exercise_steps.is_empty() {
                    sb.push_str(&format!(
                        "- **{}:** {}\n",
                        sanitize_md_inline(&it.exercise_title),
                        sanitize_md_inline(&it.exercise_steps)
                    ));
                }
            }
        }
    }
    sb.push_str(&format!("\n---\n*{}*\n", ui_str(li, U_RPT_FOOTER)));
    sb
}
