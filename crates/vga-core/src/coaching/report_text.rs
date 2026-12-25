//! Pillar explanations, beginner summary, and unified warning/diagnostic builders.

use crate::dsp::{VgaResult, VgaSummary};
use crate::i18n::*;
use super::{fin, fin_round, fmt_signed_1, fmt_signed_2};

#[derive(Clone, Debug, Default)]
pub struct PillarText {
    pub name: String,
    pub short_name: String,
    pub status: String,
    pub measured_summary: String,
    pub reference_norms: String,
    pub interpretation: String,
}

pub fn build_pillar_text(r_in: &VgaResult, idx: usize, lang: &str, expl_mode: &str) -> PillarText {
    if idx >= 5 {
        return PillarText::default();
    }
    let s = r_in.summary.scrubbed();
    build_pillar_text_inner(&s, idx, lang, expl_mode)
}

pub(crate) fn build_pillar_text_inner(
    r: &VgaSummary,
    idx: usize,
    lang: &str,
    expl_mode: &str,
) -> PillarText {
    if idx >= 5 {
        return PillarText::default();
    }
    let li = lang_idx(lang);
    let beg = expl_mode == "beginner";
    let exp_only = expl_mode == "expert";
    let p = r.scores.probs[idx];
    let has = r.scores.has_prob[idx];
    let bi = if !has {
        4
    } else if p >= 0.62 {
        1
    } else if p <= 0.38 {
        3
    } else {
        2
    };
    let na_s = ui_str(li, U_NA);

    let name = pillar_name(idx, li).to_string();
    let short_name = ui_str(li, U_AX_PITCH + idx).to_string();
    let reference_norms = pillar_norms(idx, li).to_string();

    let (status, measured_summary) = match idx {
        0 => {
            let st = ui_str(li, U_ACTIVE).to_string();
            let meas = if beg {
                fmt_c_template(
                    meas_fmt_pitch_beg(li),
                    &[FmtArg::Float(r.f0_median), FmtArg::Float(r.f0_p10), FmtArg::Float(r.f0_p90)],
                )
            } else {
                format!(
                    "{} {:.1} Hz (P10-P90: {:.0}-{:.0} Hz, sigma={:.1} st)",
                    md_lbl(5, li),
                    fin(r.f0_median),
                    fin(r.f0_p10),
                    fin(r.f0_p90),
                    fin(r.f0_std_st)
                )
            };
            (st, meas)
        }
        1 => {
            let st = if has {
                if r.effective_bandwidth_hz >= 5000 {
                    ui_str(li, U_ACTIVE)
                } else {
                    ui_str(li, U_LIMITED)
                }
            } else {
                na_s
            }
            .to_string();
            let cf3 = if r.f3_median.is_finite() && r.f3_median > 0.0 { format!("{:.0} Hz", fin_round(r.f3_median, 0)) } else { na_s.into() };
            let cf4 = if r.f4_median.is_finite() && r.f4_median > 0.0 { format!("{:.0} Hz", fin_round(r.f4_median, 0)) } else { na_s.into() };
            let cvtl = if r.vtl_cm.is_finite() && r.vtl_cm > 0.0 { format!("{:.2} cm", fin_round(r.vtl_cm, 2)) } else { na_s.into() };
            let meas = if !has {
                pillar_msg(1, 4, li).to_string()
            } else if beg {
                if r.vtl_cm.is_finite() && r.vtl_cm > 0.0 {
                    format!("VTL: {cvtl}")
                } else {
                    format!("F3: {cf3}")
                }
            } else {
                format!("F3={cf3}, F4={cf4}, VTL={cvtl}")
            };
            (st, meas)
        }
        2 => {
            let st = if has { ui_str(li, U_ACTIVE) } else { na_s }.to_string();
            let cf1 = if r.f1_open_median.is_finite() && r.f1_open_median > 0.0 { format!("{:.0}", fin_round(r.f1_open_median, 0)) } else { "--".into() };
            let cf2 = if r.f2_p75.is_finite() && r.f2_p75 > 0.0 { format!("{:.0}", fin_round(r.f2_p75, 0)) } else { "--".into() };
            let meas = if !has {
                pillar_msg(2, 4, li).to_string()
            } else {
                format!("F1={cf1} Hz, F2 (P75)={cf2} Hz")
            };
            (st, meas)
        }
        3 => {
            let st = if has { ui_str(li, U_ACTIVE) } else { na_s }.to_string();
            let chnr = if r.hnr_median_db.is_finite() && r.hnr_median_db > -90.0 {
                format!("{:.1} dB", fin_round(r.hnr_median_db, 1))
            } else {
                na_s.into()
            };
            let meas = if has {
                format!("H1-H2={} dB (HNR={chnr})", fmt_signed_2(r.h1_h2_median_db))
            } else {
                format!("HNR={chnr} ({na_s})")
            };
            (st, meas)
        }
        _ => {
            let st = if has { ui_str(li, U_ACTIVE) } else { na_s }.to_string();
            let meas = if has {
                format!(
                    "CoG={:.0} Hz (Peak {:.0} Hz) [{}]",
                    fin(r.sibilant_cog_hz),
                    fin(r.sibilant_peak_hz),
                    r.sibilant_frames
                )
            } else if r.effective_bandwidth_hz < 9200 {
                format!("BW {} Hz (<9.2 kHz)", r.effective_bandwidth_hz)
            } else {
                format!("{} ({})", ui_str(li, U_NOT_MEASURED), r.sibilant_frames)
            };
            (st, meas)
        }
    };

    let expl = pillar_msg(idx, 0, li);
    let interp = if idx == 4 && !has && r.effective_bandwidth_hz < 9200 {
        pillar_sib_low_bw(li)
    } else {
        pillar_msg(idx, bi, li)
    };
    let interpretation = if exp_only {
        interp.to_string()
    } else {
        format!("{expl} {interp}")
    };

    PillarText {
        name,
        short_name,
        status,
        measured_summary,
        reference_norms,
        interpretation,
    }
}

fn strip_end_punct(src: &str) -> String {
    let mut s = src.trim_end_matches('.').to_string();
    if s.ends_with('。') || s.ends_with('．') {
        s.pop();
    }
    s
}

pub fn build_beginner_summary(r_in: &VgaResult, lang: &str) -> String {
    let s = r_in.summary.scrubbed();
    build_beginner_summary_inner(&s, lang)
}

pub(crate) fn build_beginner_summary_inner(r: &VgaSummary, lang: &str) -> String {
    let li = lang_idx(lang);
    let verdict = tr_verdict(r.scores.verdict_code, lang);
    let conf = tr_conf(r.scores.conf_code, lang);
    let p0 = r.scores.probs[0];
    let p_band_raw = if p0 >= 0.62 {
        pillar_msg(0, 1, li)
    } else if p0 <= 0.38 {
        pillar_msg(0, 3, li)
    } else {
        pillar_msg(0, 2, li)
    };
    let p_band = strip_end_punct(p_band_raw);

    let mut out = fmt_c_template(
        sum_line1(li),
        &[
            FmtArg::Float(fin(r.female_pct)),
            FmtArg::Float(fin(r.male_pct)),
            FmtArg::Str(verdict),
            FmtArg::Str(conf),
        ],
    );
    out.push_str(&fmt_c_template(
        sum_pitch_fmt(li),
        &[FmtArg::Float(fin(r.f0_median)), FmtArg::Str(&p_band)],
    ));

    if r.scores.has_prob[1] && r.vtl_cm.is_finite() && r.vtl_cm > 0.0 {
        let p1 = r.scores.probs[1];
        let v_band_raw = if p1 >= 0.62 {
            pillar_msg(1, 1, li)
        } else if p1 <= 0.38 {
            pillar_msg(1, 3, li)
        } else {
            pillar_msg(1, 2, li)
        };
        let v_band = strip_end_punct(v_band_raw);
        out.push_str(&fmt_c_template(
            sum_vtl_fmt(li),
            &[FmtArg::Float(fin(r.vtl_cm)), FmtArg::Str(&v_band)],
        ));
    }

    let mut extra = String::new();
    if r.has_h1_h2 {
        extra.push_str(&format!(
            "{} ({} dB)",
            ui_str(li, U_AX_SOFT),
            fmt_signed_1(r.h1_h2_median_db)
        ));
    }
    if r.sibilant_cog_hz.is_finite() && r.sibilant_cog_hz > 0.0 {
        if !extra.is_empty() {
            extra.push_str(join_and(li));
        }
        extra.push_str(&format!(
            "{} {:.0} Hz",
            ui_str(li, U_AX_SIB),
            fin(r.sibilant_cog_hz)
        ));
    }
    if !extra.is_empty() {
        out.push_str(sum_clues_pfx(li));
        out.push_str(&extra);
        out.push_str(if li == 9 || li == 10 { "。" } else { "." });
    }
    out
}

/// Localized technical warnings for clipping, low SNR, and bimodal pitch distributions.
pub fn build_warnings(r_in: &VgaResult, lang: &str) -> Vec<String> {
    let s = r_in.summary.scrubbed();
    build_warnings_inner(&s, lang_idx(lang))
}

pub(crate) fn build_warnings_inner(r: &VgaSummary, li: usize) -> Vec<String> {
    let mut out = Vec::new();
    if r.clipped_pct > 0.5 {
        out.push(warn_str(0, li).to_string());
    }
    if r.snr_db < 10.0 {
        out.push(warn_str(1, li).to_string());
    }
    if r.has_bimodal {
        out.push(fmt_c_template(
            warn_str(2, li),
            &[
                FmtArg::Float(fin(r.bimodal_d)),
                FmtArg::Float(fin(r.bimodal_pct1)),
                FmtArg::Float(fin(r.bimodal_hz1)),
                FmtArg::Float(fin(r.bimodal_pct2)),
                FmtArg::Float(fin(r.bimodal_hz2)),
            ],
        ));
    }
    out
}

/// Localized acoustic diagnostic notes (pitch/resonance divergence, alignment, octave fixes, denoise).
pub fn build_diagnostics(r_in: &VgaResult, lang: &str) -> Vec<String> {
    let s = r_in.summary.scrubbed();
    build_diagnostics_inner(&s, lang_idx(lang))
}

pub(crate) fn build_diagnostics_inner(r: &VgaSummary, li: usize) -> Vec<String> {
    let mut out = Vec::new();
    if r.scores.has_prob[1] && (r.scores.probs[0] - r.scores.probs[1]).abs() >= 0.45 {
        out.push(fmt_c_template(
            diag_str(0, li),
            &[
                FmtArg::Float(fin(r.scores.probs[0] * 100.0)),
                FmtArg::Float(fin(r.scores.probs[1] * 100.0)),
            ],
        ));
    } else if r.scores.has_prob[1]
        && r.scores.probs[0] >= 0.85
        && (0.42..=0.65).contains(&r.scores.probs[1])
    {
        let has_soft = r.scores.has_prob[3] && r.scores.probs[3] >= 0.60;
        let has_sib = r.scores.has_prob[4] && r.scores.probs[4] >= 0.60;
        let d_slot = if has_soft && has_sib {
            1
        } else if has_soft {
            2
        } else if has_sib {
            3
        } else {
            4
        };
        out.push(diag_str(d_slot, li).to_string());
    } else if r.scores.has_prob[1] && r.scores.probs[0] >= 0.75 && r.scores.probs[1] >= 0.75 {
        let has_soft = r.scores.has_prob[3] && r.scores.probs[3] >= 0.60;
        out.push(diag_str(if has_soft { 5 } else { 6 }, li).to_string());
    } else if r.scores.has_prob[1] && r.scores.probs[0] <= 0.25 && r.scores.probs[1] <= 0.25 {
        let has_soft = r.scores.has_prob[3] && r.scores.probs[3] <= 0.40;
        out.push(
            if has_soft {
                diag_str(7, li)
            } else {
                diag_male_basic(li)
            }
            .to_string(),
        );
    }
    if r.octave_corrections_count > 0 {
        out.push(fmt_c_template(
            diag_str(8, li),
            &[FmtArg::Int(r.octave_corrections_count as i64)],
        ));
    }
    if r.noise_reduced {
        out.push(diag_noise_reduced(li).to_string());
    }
    out
}

/// Combined localized warnings + diagnostics (single source of truth shared by UI & reports).
pub fn build_observations(r_in: &VgaResult, lang: &str) -> Vec<String> {
    let s = r_in.summary.scrubbed();
    let li = lang_idx(lang);
    let mut out = build_warnings_inner(&s, li);
    out.extend(build_diagnostics_inner(&s, li));
    out
}
