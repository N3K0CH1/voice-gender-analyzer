//! Privacy-gated 16-language personalized voice coaching, pillar/summary builders,
//! shared warnings/diagnostics, and locale-independent RFC 8259 JSON & Markdown formatters.

mod format_json;
mod format_md;
mod report_text;

use crate::dsp::{VgaResult, VgaSummary};
use crate::i18n::*;

pub use format_json::format_json;
pub use format_md::{format_markdown_dated, format_markdown_ex, sanitize_md_inline};
pub use report_text::{
    build_beginner_summary, build_diagnostics, build_observations, build_pillar_text,
    build_warnings, PillarText,
};

#[derive(Clone, Debug, Default)]
pub struct CoachItem {
    pub key: String,
    pub priority: String, // "high" | "medium" | "strength"
    pub title: String,
    pub current_vs_target: String,
    pub what_to_do: String,
    pub exercise_title: String,
    pub exercise_steps: String,
    pub suggested_prompt_idx: i32,
}

pub fn hz_to_note(hz: f64) -> String {
    if !hz.is_finite() || hz <= 16.0 || hz > 25000.0 {
        return "--".to_string();
    }
    const NOTES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let midi_f = 69.0 + 12.0 * (hz / 440.0).log2();
    let midi = midi_f.round() as i32;
    let note_idx = midi.rem_euclid(12) as usize;
    let octave = midi.div_euclid(12) - 1;
    format!("{}{}", NOTES[note_idx], octave)
}

pub(crate) use crate::dsp::types::{fin_round, fin_zero as fin};

pub(crate) fn fmt_signed_1(v: f64) -> String {
    let x = fin_round(v, 1);
    let s = format!("{x:+.1}");
    if s == "-0.0" { "+0.0".to_string() } else { s }
}

pub(crate) fn fmt_signed_2(v: f64) -> String {
    let x = fin_round(v, 2);
    let s = format!("{x:+.2}");
    if s == "-0.00" { "+0.00".to_string() } else { s }
}

/// Strictly identity-gated personalized coaching generator.
/// Returns an empty Vec unless `identity` is `"female"`, `"male"`, or `"nonbinary"`.
pub fn build_coaching(r_in: &VgaResult, identity: &str, lang: &str, max_items: usize) -> Vec<CoachItem> {
    if max_items == 0 {
        return Vec::new();
    }
    let s = r_in.summary.scrubbed();
    build_coaching_inner(&s, identity, lang, max_items)
}

fn make_coach_item(
    key: &'static str,
    priority: &'static str,
    advice: CoachAdvice,
    li: usize,
    current_vs_target: String,
    suggested_prompt_idx: i32,
) -> CoachItem {
    let (title, what_to_do, exercise_title, exercise_steps) = coach_advice_texts(advice, li);
    CoachItem {
        key: key.into(),
        priority: priority.into(),
        title: title.into(),
        current_vs_target,
        what_to_do: what_to_do.into(),
        exercise_title: exercise_title.into(),
        exercise_steps: exercise_steps.into(),
        suggested_prompt_idx,
    }
}

pub(crate) fn build_coaching_inner(
    r: &VgaSummary,
    identity: &str,
    lang: &str,
    max_items: usize,
) -> Vec<CoachItem> {
    if max_items == 0 {
        return Vec::new();
    }
    let goal = CoachingGoal::from_str_lossy(identity);
    if !goal.is_active() {
        return Vec::new();
    }

    let li = lang_idx(lang);
    let de = li == 1;
    let intl = li >= 2;
    let f0_note = hz_to_note(r.f0_median);
    let p10_note = hz_to_note(r.f0_p10);
    let cvtl = if r.vtl_cm > 0.0 {
        format!("{:.2} cm", r.vtl_cm)
    } else {
        "--".into()
    };
    let cf3 = if r.f3_median > 0.0 {
        format!("{:.0} Hz", r.f3_median)
    } else {
        "--".into()
    };
    let cf1 = if r.f1_open_median > 0.0 {
        format!("{:.0} Hz", r.f1_open_median)
    } else {
        "--".into()
    };
    let cf2 = if r.f2_p75 > 0.0 {
        format!("{:.0} Hz", r.f2_p75)
    } else {
        "--".into()
    };
    let chh = if r.has_h1_h2 {
        format!("{} dB", fmt_signed_1(r.h1_h2_median_db))
    } else {
        "--".into()
    };

    let fmt_vowel_strength = || {
        if intl {
            format!("F1 {cf1} · F2-P75 {cf2}")
        } else if de {
            format!("F1-Offen: {cf1}, F2-P75: {cf2}")
        } else {
            format!("Open F1: {cf1}, F2-P75: {cf2}")
        }
    };

    let mut raw: Vec<CoachItem> = Vec::with_capacity(6);

    match goal {
        CoachingGoal::Female => {
            // 1. Pitch
            if r.f0_median < 175.0 {
                let prio = if r.f0_median < 165.0 { "high" } else { "medium" };
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  185–230 Hz (≥165 Hz)", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel: 185-230 Hz (F#3-A#3), Tiefpunkt >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target: 185-230 Hz (F#3-A#3), Floor >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                };
                raw.push(make_coach_item("pitch", prio, CoachAdvice::FemalePitchLow, li, cvt, 2));
            } else if r.f0_p10 < 152.0
                && !(r.f0_median >= 182.0 && r.f0_p25 >= 172.0 && r.vocal_fry_pct > 5.0 && r.f0_p10 >= 140.0)
            {
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  P10 ≥ 165 Hz (E3)", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Mittel {:.0} Hz ({f0_note}) · Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel P10 >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Median {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target Floor >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                };
                raw.push(make_coach_item("pitch", "medium", CoachAdvice::FemalePitchFloorOnly, li, cvt, 2));
            } else if r.f0_median > 280.0 {
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  185–235 Hz", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel: 185-235 Hz (F#3-A#3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target: 185-235 Hz (F#3-A#3)", r.f0_median, r.f0_p10)
                };
                raw.push(make_coach_item("pitch", "medium", CoachAdvice::FemalePitchHigh, li, cvt, 2));
            } else {
                let cvt = format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10);
                raw.push(make_coach_item("pitch", "strength", CoachAdvice::FemalePitchStrength, li, cvt, 1));
            }

            // 2. Resonance VTL / F3
            if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
                let vtl_adj = if r.effective_bandwidth_hz >= 5000 && r.vtl_cm > 0.0 {
                    r.scores.probs[1] < 0.65
                } else {
                    r.f3_median > 0.0 && r.f3_median < 2760.0
                };
                if vtl_adj {
                    let prio = if r.scores.probs[1] < 0.35
                        || r.vtl_cm > 16.2
                        || (r.f3_median > 0.0 && r.f3_median < 2660.0)
                    {
                        "high"
                    } else {
                        "medium"
                    };
                    let cvt = if intl {
                        format!("VTL {cvtl} · F3 {cf3}  →  14.3–15.2 cm · ≥2850 Hz")
                    } else if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 14.3-15.2 cm, F3 >= 2850 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 14.3-15.2 cm, F3 >= 2850 Hz")
                    };
                    raw.push(make_coach_item("vtl", prio, CoachAdvice::FemaleVtlLow, li, cvt, 3));
                } else {
                    raw.push(make_coach_item("vtl", "strength", CoachAdvice::FemaleVtlStrength, li, format!("VTL: {cvtl}, F3: {cf3}"), 1));
                }
            }

            // 3. Vowels F1 / F2
            if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
                if r.scores.probs[2] < 0.60 {
                    let cvt = if intl {
                        format!("F1 {cf1} · F2 {cf2}  →  F1 ≥660 · F2 ≥1760 Hz")
                    } else if de {
                        format!("Aktuell: F1-Offen {cf1}, F2-P75 {cf2}  ->  Ziel: F1 >= 660 Hz, F2 >= 1760 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: F1 >= 660 Hz, F2 >= 1760 Hz")
                    };
                    raw.push(make_coach_item("vowel", "medium", CoachAdvice::FemaleVowelLow, li, cvt, 3));
                } else {
                    raw.push(make_coach_item("vowel", "strength", CoachAdvice::FemaleVowelStrength, li, fmt_vowel_strength(), 2));
                }
            }

            // 4. Glottal H1-H2 & Vocal Fry
            if r.scores.has_prob[3] || r.vocal_fry_pct > 5.0 {
                let heavy_closure = r.scores.has_prob[3] && r.h1_h2_median_db < 3.0;
                let high_fry = r.vocal_fry_pct > 5.0;
                if high_fry && !heavy_closure {
                    let cvt = if intl {
                        if r.scores.has_prob[3] {
                            format!("Fry {:.1}% (H1–H2 {chh})  →  Fry <3%", r.vocal_fry_pct)
                        } else {
                            format!("Fry {:.1}%  →  Fry <3%", r.vocal_fry_pct)
                        }
                    } else if r.scores.has_prob[3] {
                        if de {
                            format!("Aktuell: Vocal Fry {:.1}% (H1-H2 {chh})  ->  Ziel: Fry < 3%", r.vocal_fry_pct)
                        } else {
                            format!("Current: Vocal Fry {:.1}% (H1-H2 {chh})  ->  Target: Fry < 3%", r.vocal_fry_pct)
                        }
                    } else if de {
                        format!("Aktuell: Vocal Fry {:.1}%  ->  Ziel: Fry < 3%", r.vocal_fry_pct)
                    } else {
                        format!("Current: Vocal Fry {:.1}%  ->  Target: Fry < 3%", r.vocal_fry_pct)
                    };
                    raw.push(make_coach_item("glottal", "medium", CoachAdvice::FemaleGlottalFryOnly, li, cvt, 2));
                } else if heavy_closure || high_fry {
                    let cvt = if intl {
                        if !r.has_h1_h2 {
                            format!("Fry {:.1}%  →  Fry <3%", r.vocal_fry_pct)
                        } else {
                            format!("H1–H2 {chh} · Fry {:.1}%  →  +3 .. +7 dB · Fry <3%", r.vocal_fry_pct)
                        }
                    } else if de {
                        format!("Aktuell: H1-H2 {chh}, Vocal Fry {:.1}%  ->  Ziel: H1-H2 +3 bis +7 dB, Fry < 3%", r.vocal_fry_pct)
                    } else {
                        format!("Current: H1-H2 {chh}, Vocal Fry {:.1}%  ->  Target: H1-H2 +3 to +7 dB, Fry < 3%", r.vocal_fry_pct)
                    };
                    raw.push(make_coach_item("glottal", "medium", CoachAdvice::FemaleGlottalHeavy, li, cvt, 2));
                } else {
                    raw.push(make_coach_item("glottal", "strength", CoachAdvice::FemaleGlottalStrength, li, format!("H1-H2: {chh}, Vocal Fry: {:.1}%", r.vocal_fry_pct), 1));
                }
            }

            // 5. Sibilants
            if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
                if r.sibilant_cog_hz < 7000.0 {
                    let cvt = if intl {
                        format!("/s/ {:.0} Hz  →  7,200–8,400 Hz", r.sibilant_cog_hz)
                    } else if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 7.200-8.400 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 7,200-8,400 Hz", r.sibilant_cog_hz)
                    };
                    raw.push(make_coach_item("sibilant", "medium", CoachAdvice::FemaleSibilantLow, li, cvt, 3));
                } else {
                    raw.push(make_coach_item("sibilant", "strength", CoachAdvice::FemaleSibilantStrength, li, format!("CoG: {:.0} Hz", r.sibilant_cog_hz), 3));
                }
            }

            // 6. Prosody
            if r.f0_std_st < 1.65 {
                let cvt = if intl {
                    format!("±{:.1} st  →  ±2.2–3.8 st", r.f0_std_st)
                } else if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-2.2-3.8 Halbtöne Melodiespanne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-2.2-3.8 semitones melodic span", r.f0_std_st)
                };
                raw.push(make_coach_item("prosody", "medium", CoachAdvice::FemaleProsodyFlat, li, cvt, 2));
            }
        }
        CoachingGoal::Male => {
            // 1. Pitch
            if r.f0_median > 142.0 {
                let prio = if r.f0_median > 165.0 { "high" } else { "medium" };
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  100–132 Hz (90–115 Hz)", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Aktuell: {:.0} Hz ({f0_note})  ->  Ziel: 100-132 Hz (G2-C3), Tiefpunkt 90-115 Hz", r.f0_median)
                } else {
                    format!("Current: {:.0} Hz ({f0_note})  ->  Target: 100-132 Hz (G2-C3), Floor 90-115 Hz", r.f0_median)
                };
                raw.push(make_coach_item("pitch", prio, CoachAdvice::MalePitchHigh, li, cvt, 2));
            } else {
                let cvt = format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10);
                raw.push(make_coach_item("pitch", "strength", CoachAdvice::MalePitchStrength, li, cvt, 1));
            }

            // 2. Resonance VTL
            if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
                if r.scores.probs[1] > 0.35 {
                    let prio = if r.scores.probs[1] > 0.65
                        || (r.vtl_cm > 0.0 && r.vtl_cm < 15.5)
                        || r.f3_median > 2780.0
                    {
                        "high"
                    } else {
                        "medium"
                    };
                    let cvt = if intl {
                        format!("VTL {cvtl} · F3 {cf3}  →  16.8–17.8 cm · ≤2550 Hz")
                    } else if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 16.8-17.8 cm, F3 <= 2550 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 16.8-17.8 cm, F3 <= 2550 Hz")
                    };
                    raw.push(make_coach_item("vtl", prio, CoachAdvice::MaleVtlHigh, li, cvt, 1));
                } else {
                    raw.push(make_coach_item("vtl", "strength", CoachAdvice::MaleVtlStrength, li, format!("VTL: {cvtl}, F3: {cf3}"), 1));
                }
            }

            // 3. Vowels
            if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
                if r.scores.probs[2] > 0.40 {
                    let cvt = if intl {
                        format!("F1 {cf1} · F2 {cf2}  →  F1 ≤630 · F2 ≤1580 Hz")
                    } else if de {
                        format!("Aktuell: F1-Offen {cf1}, F2-P75 {cf2}  ->  Ziel: F1 <= 630 Hz, F2 <= 1580 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: F1 <= 630 Hz, F2 <= 1580 Hz")
                    };
                    raw.push(make_coach_item("vowel", "medium", CoachAdvice::MaleVowelHigh, li, cvt, 2));
                } else {
                    raw.push(make_coach_item("vowel", "strength", CoachAdvice::MaleVowelStrength, li, fmt_vowel_strength(), 2));
                }
            }

            // 4. Glottal Closure (align with Female/Nonbinary: still report heavy fry when H1-H2 is unavailable)
            if r.scores.has_prob[3] || r.vocal_fry_pct > 18.0 {
                if r.scores.has_prob[3] && r.h1_h2_median_db > 3.0 {
                    let prio = if r.h1_h2_median_db > 5.5 { "high" } else { "medium" };
                    let cvt = if intl {
                        format!("H1–H2 {chh}  →  -1.5 .. +2.5 dB")
                    } else if de {
                        format!("Aktuell: H1-H2 {} dB  ->  Ziel: -1.5 bis +2.5 dB", fmt_signed_1(r.h1_h2_median_db))
                    } else {
                        format!("Current: H1-H2 {} dB  ->  Target: -1.5 to +2.5 dB", fmt_signed_1(r.h1_h2_median_db))
                    };
                    raw.push(make_coach_item("glottal", prio, CoachAdvice::MaleGlottalAiry, li, cvt, 1));
                } else if r.vocal_fry_pct > 18.0 {
                    let cvt = if r.scores.has_prob[3] {
                        if intl {
                            format!("Fry {:.1}% (H1–H2 {chh})  →  Fry <12%", r.vocal_fry_pct)
                        } else if de {
                            format!("Aktuell: Vocal Fry {:.1}% (H1-H2 {} dB)  ->  Ziel: Fry < 12%", r.vocal_fry_pct, fmt_signed_1(r.h1_h2_median_db))
                        } else {
                            format!("Current: Vocal Fry {:.1}% (H1-H2 {} dB)  ->  Target: Fry < 12%", r.vocal_fry_pct, fmt_signed_1(r.h1_h2_median_db))
                        }
                    } else if intl {
                        format!("Fry {:.1}%  →  Fry <12%", r.vocal_fry_pct)
                    } else if de {
                        format!("Aktuell: Vocal Fry {:.1}%  ->  Ziel: Fry < 12%", r.vocal_fry_pct)
                    } else {
                        format!("Current: Vocal Fry {:.1}%  ->  Target: Fry < 12%", r.vocal_fry_pct)
                    };
                    raw.push(make_coach_item("glottal", "medium", CoachAdvice::MaleGlottalFryOnly, li, cvt, 1));
                } else if r.scores.has_prob[3] {
                    raw.push(make_coach_item("glottal", "strength", CoachAdvice::MaleGlottalStrength, li, format!("H1-H2: {} dB", fmt_signed_1(r.h1_h2_median_db)), 1));
                }
            }

            // 5. Sibilants
            if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
                if r.sibilant_cog_hz > 6400.0 {
                    let cvt = if intl {
                        format!("/s/ {:.0} Hz  →  5,000–6,200 Hz", r.sibilant_cog_hz)
                    } else if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 5.000-6.200 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 5,000-6,200 Hz", r.sibilant_cog_hz)
                    };
                    raw.push(make_coach_item("sibilant", "medium", CoachAdvice::MaleSibilantHigh, li, cvt, 3));
                } else {
                    raw.push(make_coach_item("sibilant", "strength", CoachAdvice::MaleSibilantStrength, li, format!("CoG: {:.0} Hz", r.sibilant_cog_hz), 3));
                }
            }

            // 6. Prosody
            if r.f0_std_st > 3.2 {
                let cvt = if intl {
                    format!("±{:.1} st  →  ±1.3–2.5 st", r.f0_std_st)
                } else if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-1.3-2.5 Halbtöne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-1.3-2.5 semitones", r.f0_std_st)
                };
                raw.push(make_coach_item("prosody", "medium", CoachAdvice::MaleProsodyWide, li, cvt, 1));
            }
        }
        CoachingGoal::Nonbinary => {
            // 1. Pitch
            if r.f0_median < 145.0 {
                let prio = if r.f0_median < 130.0 { "high" } else { "medium" };
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  145–175 Hz", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Ziel: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Target: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                };
                raw.push(make_coach_item("pitch", prio, CoachAdvice::NbPitchLow, li, cvt, 2));
            } else if r.f0_median > 175.0 {
                let prio = if r.f0_median > 205.0 { "high" } else { "medium" };
                let cvt = if intl {
                    format!("{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  145–175 Hz", r.f0_median, r.f0_p10)
                } else if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Ziel: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Target: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                };
                raw.push(make_coach_item("pitch", prio, CoachAdvice::NbPitchHigh, li, cvt, 2));
            } else {
                let cvt = format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10);
                raw.push(make_coach_item("pitch", "strength", CoachAdvice::NbPitchStrength, li, cvt, 1));
            }

            // 2. Resonance VTL
            if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
                let fmt_vtl_nb = || {
                    if intl {
                        format!("VTL {cvtl} · F3 {cf3}  →  15.3–16.3 cm · 2600–2780 Hz")
                    } else if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    }
                };
                if r.scores.probs[1] < 0.38 {
                    let prio = if r.scores.probs[1] < 0.22 || r.vtl_cm > 17.0 { "high" } else { "medium" };
                    raw.push(make_coach_item("vtl", prio, CoachAdvice::NbVtlLow, li, fmt_vtl_nb(), 3));
                } else if r.scores.probs[1] > 0.62 {
                    raw.push(make_coach_item("vtl", "medium", CoachAdvice::NbVtlHigh, li, fmt_vtl_nb(), 1));
                } else {
                    raw.push(make_coach_item("vtl", "strength", CoachAdvice::NbVtlStrength, li, format!("VTL: {cvtl}, F3: {cf3}"), 1));
                }
            }

            // 3. Vowel Balance
            if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
                if r.scores.probs[2] < 0.38 || r.scores.probs[2] > 0.62 {
                    let advice = if r.scores.probs[2] < 0.38 {
                        CoachAdvice::NbVowelDark
                    } else {
                        CoachAdvice::NbVowelBright
                    };
                    let cvt = if intl {
                        format!("F1 {cf1} · F2 {cf2}  →  F1 620–680 · F2 1550–1700 Hz")
                    } else if de {
                        format!("Aktuell: F1 {cf1}, F2-P75 {cf2}  ->  Ziel: F1 620-680 Hz, F2-P75 1550-1700 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: Open F1 620-680 Hz, F2 P75 1550-1700 Hz")
                    };
                    raw.push(make_coach_item("vowel", "medium", advice, li, cvt, 2));
                } else {
                    raw.push(make_coach_item("vowel", "strength", CoachAdvice::NbVowelStrength, li, fmt_vowel_strength(), 2));
                }
            }

            // 4. Glottal Closure
            if r.scores.has_prob[3] || r.vocal_fry_pct > 5.0 {
                let too_airy = r.scores.has_prob[3]
                    && r.h1_h2_median_db > 6.0
                    && (r.hnr_median_db <= -90.0 || r.hnr_median_db < 20.0);
                let too_heavy = r.scores.has_prob[3] && r.h1_h2_median_db < 1.0;
                let high_fry = r.vocal_fry_pct > 5.0;
                if too_airy || too_heavy || high_fry {
                    let advice = if too_airy && !high_fry {
                        CoachAdvice::NbGlottalAiry
                    } else if too_airy && high_fry {
                        CoachAdvice::NbGlottalAiryAndFry
                    } else {
                        CoachAdvice::NbGlottalHeavyOrFry
                    };
                    let cvt = if !r.scores.has_prob[3] {
                        if intl {
                            format!("Fry {:.1}%  →  Fry <4%", r.vocal_fry_pct)
                        } else if de {
                            format!("Aktuell: Fry {:.1}%  ->  Ziel: Fry < 4%", r.vocal_fry_pct)
                        } else {
                            format!("Current: Fry {:.1}%  ->  Target: Fry < 4%", r.vocal_fry_pct)
                        }
                    } else if intl {
                        format!(
                            "H1–H2 {chh} · Fry {:.1}%  →  +1.5 .. +4.5 dB · Fry <4%",
                            r.vocal_fry_pct
                        )
                    } else if de {
                        format!("Aktuell: H1-H2 {chh}, Fry {:.1}%  ->  Ziel: H1-H2 +1.5 bis +4.5 dB, Fry < 4%", r.vocal_fry_pct)
                    } else {
                        format!("Current: H1-H2 {chh}, Fry {:.1}%  ->  Target: H1-H2 +1.5 to +4.5 dB, Fry < 4%", r.vocal_fry_pct)
                    };
                    raw.push(make_coach_item("glottal", "medium", advice, li, cvt, 2));
                } else {
                    raw.push(make_coach_item("glottal", "strength", CoachAdvice::NbGlottalStrength, li, format!("H1-H2: {chh}, Vocal Fry: {:.1}%", r.vocal_fry_pct), 1));
                }
            }

            // 5. Sibilants
            if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
                if r.sibilant_cog_hz < 5800.0 || r.sibilant_cog_hz > 7400.0 {
                    let advice = if r.sibilant_cog_hz < 5800.0 {
                        CoachAdvice::NbSibilantLow
                    } else {
                        CoachAdvice::NbSibilantHigh
                    };
                    let cvt = if intl {
                        format!("/s/ {:.0} Hz  →  6,000–7,100 Hz", r.sibilant_cog_hz)
                    } else if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 6.000-7.100 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 6,000-7,100 Hz", r.sibilant_cog_hz)
                    };
                    raw.push(make_coach_item("sibilant", "medium", advice, li, cvt, 3));
                } else {
                    raw.push(make_coach_item("sibilant", "strength", CoachAdvice::NbSibilantStrength, li, format!("CoG: {:.0} Hz", r.sibilant_cog_hz), 3));
                }
            }

            // 6. Prosody
            if r.f0_std_st < 1.4 || r.f0_std_st > 3.2 {
                let advice = if r.f0_std_st < 1.4 {
                    CoachAdvice::NbProsodyFlat
                } else {
                    CoachAdvice::NbProsodyWide
                };
                let cvt = if intl {
                    format!("±{:.1} st  →  ±1.8–2.8 st", r.f0_std_st)
                } else if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-1.8-2.8 Halbtöne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-1.8-2.8 semitones", r.f0_std_st)
                };
                raw.push(make_coach_item("prosody", "medium", advice, li, cvt, 1));
            }
        }
        CoachingGoal::None => return Vec::new(),
    }

    // Stable sort: high -> medium -> strength
    let mut out = Vec::with_capacity(raw.len().min(max_items));
    for rk in ["high", "medium", "strength"] {
        for item in &raw {
            if item.priority == rk && out.len() < max_items {
                out.push(item.clone());
            }
        }
    }
    out
}

/// Typed-enum convenience wrapper over `build_coaching`.
pub fn build_coaching_typed(r_in: &VgaResult, goal: CoachingGoal, lang: Lang, max_items: usize) -> Vec<CoachItem> {
    build_coaching(r_in, goal.as_str(), lang.code(), max_items)
}
