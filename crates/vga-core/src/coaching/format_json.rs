//! Zero-dependency locale-independent RFC 8259 JSON report serializer.

use crate::dsp::VgaResult;
use crate::i18n::*;
use super::report_text::{
    build_beginner_summary_inner, build_diagnostics_inner, build_pillar_text_inner,
    build_warnings_inner,
};
use super::{build_coaching_inner, fin_round, hz_to_note};

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn format_json(
    r_in: &VgaResult,
    lang: &str,
    expl_mode: &str,
    identity: &str,
    proc_ms: f64,
    include_arrays: bool,
) -> String {
    let r = &r_in.summary.scrubbed();
    let mut sb = String::with_capacity(16384);
    let li = lang_idx(lang);
    let verdict = tr_verdict(r.scores.verdict_code, lang);
    let conf = tr_conf(r.scores.conf_code, lang);
    let f0_note = hz_to_note(r.f0_median);

    sb.push_str("{\n  \"metadata\": {\n    \"filename\": ");
    push_json_str(&mut sb, &r_in.filename);
    sb.push_str(",\n    \"format_name\": ");
    push_json_str(&mut sb, &r_in.format_name);
    sb.push_str(",\n    \"codec\": ");
    push_json_str(&mut sb, &r_in.codec);
    sb.push_str(&format!(
        ",\n    \"total_duration_s\": {:.2},\n    \"analyzed_duration_s\": {:.2},\n    \"orig_sample_rate\": {},\n    \"orig_channels\": {},\n    \"bit_rate\": {},\n    \"orig_peak_dbfs\": {:.1},\n    \"orig_rms_dbfs\": {:.1},\n    \"clipped_pct\": {:.3},\n    \"snr_db\": {:.1},\n    \"effective_bandwidth_hz\": {},\n    \"gain_applied_db\": {:.1},\n    \"noise_reduced\": {}\n  }},\n",
        fin_round(r.total_duration_s, 2),
        fin_round(r.analyzed_duration_s, 2),
        r.orig_sr,
        r.orig_ch,
        r.bit_rate,
        fin_round(r.orig_peak_dbfs, 1),
        fin_round(r.orig_rms_dbfs, 1),
        fin_round(r.clipped_pct, 3),
        fin_round(r.snr_db, 1),
        r.effective_bandwidth_hz,
        fin_round(r.gain_applied_db, 1),
        if r.noise_reduced { "true" } else { "false" },
    ));

    sb.push_str("  \"verdict_code\": ");
    push_json_str(&mut sb, r.scores.verdict_code);
    sb.push_str(",\n  \"confidence_code\": ");
    push_json_str(&mut sb, r.scores.conf_code);
    sb.push_str(",\n  \"verdict\": ");
    push_json_str(&mut sb, verdict);
    sb.push_str(",\n  \"confidence_label\": ");
    push_json_str(&mut sb, conf);
    sb.push_str(&format!(
        ",\n  \"female_pct\": {:.1},\n  \"male_pct\": {:.1},\n  \"voiced_frames_total\": {},\n  \"modal_voiced_frames\": {},\n  \"clean_vowel_frames\": {},\n  \"voiced_duration_s\": {:.2},\n  \"vocal_fry_pct\": {:.1},\n  \"octave_corrections_count\": {},\n  \"f0_median\": {:.1},\n  \"f0_note\": \"{}\",\n  \"f0_mean\": {:.1},\n  \"f0_std_hz\": {:.1},\n  \"f0_std_st\": {:.2},\n  \"f0_p10\": {:.1},\n  \"f0_p25\": {:.1},\n  \"f0_p75\": {:.1},\n  \"f0_p90\": {:.1},\n  \"f0_min\": {:.1},\n  \"f0_max\": {:.1},\n  \"jitter_local_pct\": {:.2},\n  \"shimmer_local_pct\": {:.2},\n",
        fin_round(r.female_pct, 1),
        fin_round(r.male_pct, 1),
        r.voiced_frames_total,
        r.modal_voiced_frames,
        r.clean_vowel_frames,
        fin_round(r.voiced_duration_s, 2),
        fin_round(r.vocal_fry_pct, 1),
        r.octave_corrections_count,
        fin_round(r.f0_median, 1),
        f0_note,
        fin_round(r.f0_mean, 1),
        fin_round(r.f0_std_hz, 1),
        fin_round(r.f0_std_st, 2),
        fin_round(r.f0_p10, 1),
        fin_round(r.f0_p25, 1),
        fin_round(r.f0_p75, 1),
        fin_round(r.f0_p90, 1),
        fin_round(r.f0_min, 1),
        fin_round(r.f0_max, 1),
        fin_round(r.jitter_local_pct, 2),
        fin_round(r.shimmer_local_pct, 2),
    ));

    let opt_f = |sb: &mut String, key: &str, v: f64, prec: usize| {
        if v.is_finite() && v > 0.0 {
            let rv = fin_round(v, prec as u32);
            sb.push_str(&format!("  \"{key}\": {rv:.prec$},\n"));
        } else {
            sb.push_str(&format!("  \"{key}\": null,\n"));
        }
    };
    opt_f(&mut sb, "f1_median", r.f1_median, 1);
    opt_f(&mut sb, "f2_median", r.f2_median, 1);
    opt_f(&mut sb, "f3_median", r.f3_median, 1);
    opt_f(&mut sb, "f4_median", r.f4_median, 1);
    opt_f(&mut sb, "delta_f_hz", r.delta_f_hz, 1);
    opt_f(&mut sb, "vtl_cm", r.vtl_cm, 2);
    opt_f(&mut sb, "f1_open_median", r.f1_open_median, 1);
    opt_f(&mut sb, "f2_front_median", r.f2_front_median, 1);
    opt_f(&mut sb, "f2_p75", r.f2_p75, 1);

    if r.has_h1_h2 && r.h1_h2_median_db.is_finite() && r.h1_h2_mean_db.is_finite() {
        sb.push_str(&format!(
            "  \"h1_h2_median_db\": {:.2},\n  \"h1_h2_mean_db\": {:.2},\n",
            fin_round(r.h1_h2_median_db, 2),
            fin_round(r.h1_h2_mean_db, 2)
        ));
    } else {
        sb.push_str("  \"h1_h2_median_db\": null,\n  \"h1_h2_mean_db\": null,\n");
    }
    if r.has_h1_a3 && r.h1_a3_median_db.is_finite() {
        sb.push_str(&format!("  \"h1_a3_median_db\": {:.2},\n", fin_round(r.h1_a3_median_db, 2)));
    } else {
        sb.push_str("  \"h1_a3_median_db\": null,\n");
    }
    if r.hnr_median_db.is_finite() && r.hnr_median_db > -90.0 {
        sb.push_str(&format!("  \"hnr_median_db\": {:.1},\n", fin_round(r.hnr_median_db, 1)));
    } else {
        sb.push_str("  \"hnr_median_db\": null,\n");
    }
    sb.push_str(&format!("  \"sibilant_frames\": {},\n", r.sibilant_frames));
    if r.sibilant_cog_hz.is_finite() && r.sibilant_peak_hz.is_finite() && r.sibilant_cog_hz > 0.0 {
        sb.push_str(&format!(
            "  \"sibilant_cog_hz\": {:.0},\n  \"sibilant_peak_hz\": {:.0},\n",
            fin_round(r.sibilant_cog_hz, 0),
            fin_round(r.sibilant_peak_hz, 0)
        ));
    } else {
        sb.push_str("  \"sibilant_cog_hz\": null,\n  \"sibilant_peak_hz\": null,\n");
    }
    sb.push_str(&format!(
        "  \"processing_time_ms\": {:.1},\n  \"dsp_backend_mode\": \"Native Compiled Rust (vga-core)\",\n",
        fin_round(proc_ms, 1).max(0.0)
    ));

    let bsum = build_beginner_summary_inner(r, lang);
    sb.push_str("  \"beginner_summary\": ");
    push_json_str(&mut sb, &bsum);
    sb.push_str(",\n");

    const PIDS: [&str; 5] = ["pitch", "vtl", "vowel", "glottal", "sibilant"];
    sb.push_str("  \"pillars\": [\n");
    for (i, pid) in PIDS.iter().enumerate() {
        let pt = build_pillar_text_inner(r, i, lang, expl_mode);
        sb.push_str("    {\n      \"pillar_id\": ");
        push_json_str(&mut sb, pid);
        sb.push_str(",\n      \"name\": ");
        push_json_str(&mut sb, &pt.name);
        sb.push_str(",\n      \"short_name\": ");
        push_json_str(&mut sb, &pt.short_name);
        if r.scores.has_prob[i] && r.scores.probs[i].is_finite() {
            sb.push_str(&format!(
                ",\n      \"score_female_pct\": {:.1}",
                fin_round(r.scores.probs[i].clamp(0.0, 1.0) * 100.0, 1)
            ));
        } else {
            sb.push_str(",\n      \"score_female_pct\": null");
        }
        sb.push_str(&format!(
            ",\n      \"weight_pct\": {:.1}",
            fin_round(r.scores.norm_weights[i].clamp(0.0, 1.0) * 100.0, 1)
        ));
        sb.push_str(",\n      \"status\": ");
        push_json_str(&mut sb, &pt.status);
        sb.push_str(",\n      \"measured_summary\": ");
        push_json_str(&mut sb, &pt.measured_summary);
        sb.push_str(",\n      \"reference_norms\": ");
        push_json_str(&mut sb, &pt.reference_norms);
        sb.push_str(",\n      \"interpretation\": ");
        push_json_str(&mut sb, &pt.interpretation);
        sb.push_str(if i < 4 { "\n    },\n" } else { "\n    }\n" });
    }
    sb.push_str("  ],\n");

    let coach = build_coaching_inner(r, identity, lang, 8);
    sb.push_str("  \"coaching\": [\n");
    for (i, c) in coach.iter().enumerate() {
        sb.push_str("    {\"key\": ");
        push_json_str(&mut sb, &c.key);
        sb.push_str(", \"priority\": ");
        push_json_str(&mut sb, &c.priority);
        sb.push_str(", \"title\": ");
        push_json_str(&mut sb, &c.title);
        sb.push_str(", \"current_vs_target\": ");
        push_json_str(&mut sb, &c.current_vs_target);
        sb.push_str(", \"what_to_do\": ");
        push_json_str(&mut sb, &c.what_to_do);
        sb.push_str(", \"exercise_title\": ");
        push_json_str(&mut sb, &c.exercise_title);
        sb.push_str(", \"exercise_steps\": ");
        push_json_str(&mut sb, &c.exercise_steps);
        sb.push_str(&format!(
            ", \"suggested_prompt_idx\": {}}}{}\n",
            c.suggested_prompt_idx,
            if i + 1 < coach.len() { "," } else { "" }
        ));
    }
    sb.push_str("  ],\n");

    // Warnings (shared single-source rules)
    sb.push_str("  \"warnings\": [");
    for (i, msg) in build_warnings_inner(r, li).iter().enumerate() {
        if i > 0 {
            sb.push_str(", ");
        }
        push_json_str(&mut sb, msg);
    }
    sb.push_str("],\n");

    // Diagnostics (shared single-source rules)
    sb.push_str("  \"diagnostics\": [");
    for (i, msg) in build_diagnostics_inner(r, li).iter().enumerate() {
        if i > 0 {
            sb.push_str(", ");
        }
        push_json_str(&mut sb, msg);
    }
    sb.push_str("],\n");

    // Timeline segments
    sb.push_str("  \"timeline_segments\": [\n");
    for (i, s) in r_in.segments.iter().enumerate() {
        sb.push_str(&format!(
            "    {{\"t_start\": {:.2}, \"t_end\": {:.2}, \"rms\": {:.4}, ",
            fin_round(s.t_start, 2),
            fin_round(s.t_end, 2),
            fin_round(s.rms, 4)
        ));
        if s.f0_median.is_finite() && s.f0_median > 0.0 {
            sb.push_str(&format!("\"f0_median\": {:.1}, ", fin_round(s.f0_median, 1)));
        } else {
            sb.push_str("\"f0_median\": null, ");
        }
        if s.hnr_median.is_finite() && s.hnr_median > -90.0 {
            sb.push_str(&format!("\"hnr_median\": {:.1}, ", fin_round(s.hnr_median, 1)));
        } else {
            sb.push_str("\"hnr_median\": null, ");
        }
        for (k, v) in [("f1", s.f1), ("f2", s.f2), ("f3", s.f3), ("f4", s.f4)] {
            if v.is_finite() && v > 0.0 {
                sb.push_str(&format!("\"{k}\": {:.0}, ", fin_round(v, 0)));
            } else {
                sb.push_str(&format!("\"{k}\": null, "));
            }
        }
        let comma = if i + 1 < r_in.segments.len() { "," } else { "" };
        if s.local_female_pct.is_finite() && s.local_female_pct >= 0.0 {
            sb.push_str(&format!(
                "\"local_female_pct\": {:.1}}}{comma}\n",
                fin_round(s.local_female_pct, 1)
            ));
        } else {
            sb.push_str(&format!("\"local_female_pct\": null}}{comma}\n"));
        }
    }
    sb.push_str("  ]");

    if include_arrays {
        sb.push_str(",\n  \"pitch_curve\": [");
        let step = if r_in.pitch_curve.len() > 1200 {
            (r_in.pitch_curve.len() / 1200).max(1)
        } else {
            1
        };
        let mut first_p = true;
        let mut i = 0;
        while i < r_in.pitch_curve.len() {
            if !first_p {
                sb.push(',');
            }
            first_p = false;
            let pt = r_in.pitch_curve[i];
            if pt.f0.is_finite() && pt.f0 > 0.0 {
                sb.push_str(&format!(
                    "[{:.2}, {:.1}, {:.3}]",
                    fin_round(pt.t, 2),
                    fin_round(pt.f0, 1),
                    fin_round(pt.rms, 3)
                ));
            } else {
                sb.push_str(&format!(
                    "[{:.2}, null, {:.3}]",
                    fin_round(pt.t, 2),
                    fin_round(pt.rms, 3)
                ));
            }
            i += step;
        }
        sb.push_str("],\n  \"vowel_points\": [");
        let vstep = if r_in.vowel_points.len() > 400 {
            (r_in.vowel_points.len() / 400).max(1)
        } else {
            1
        };
        let mut first_vp = true;
        let mut i = 0;
        while i < r_in.vowel_points.len() {
            if !first_vp {
                sb.push(',');
            }
            first_vp = false;
            let vp = r_in.vowel_points[i];
            sb.push_str(&format!("[{:.0}, {:.0}]", fin_round(vp.f1, 0), fin_round(vp.f2, 0)));
            i += vstep;
        }
        sb.push_str("],\n  \"modal_f0_values\": [");
        let mstep = if r_in.modal_f0_values.len() > 600 {
            (r_in.modal_f0_values.len() / 600).max(1)
        } else {
            1
        };
        let mut first_m = true;
        let mut i = 0;
        while i < r_in.modal_f0_values.len() {
            if !first_m {
                sb.push(',');
            }
            first_m = false;
            sb.push_str(&format!("{:.1}", fin_round(r_in.modal_f0_values[i], 1)));
            i += mstep;
        }
        sb.push(']');
    }

    sb.push_str("\n}\n");
    sb
}
