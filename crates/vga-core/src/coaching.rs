//! Privacy-gated 16-language personalized voice coaching, pillar text builders,
//! beginner summary builder, and locale-independent RFC 8259 JSON & sanitized Markdown formatters.

use crate::dsp::{CalibratedScores, VgaResult};
use crate::i18n::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum NbGlottalDir {
    None,
    TooAiry,
    AiryAndFry,
    HeavyOrFry,
}

/// Zero-allocation stack-resident copy of scrubbed scalar fields from `VgaResult`
/// (eliminates 8x deep `Vec`/`String` clones per JSON/Markdown export).
struct ScrubbedScalars {
    total_duration_s: f64,
    analyzed_duration_s: f64,
    orig_sr: u32,
    orig_ch: u32,
    bit_rate: u32,
    orig_peak_dbfs: f64,
    orig_rms_dbfs: f64,
    clipped_pct: f64,
    snr_db: f64,
    effective_bandwidth_hz: i32,
    gain_applied_db: f64,
    noise_reduced: bool,
    scores: CalibratedScores,
    female_pct: f64,
    male_pct: f64,
    voiced_frames_total: usize,
    modal_voiced_frames: usize,
    clean_vowel_frames: usize,
    voiced_duration_s: f64,
    vocal_fry_pct: f64,
    octave_corrections_count: usize,
    has_bimodal: bool,
    bimodal_d: f64,
    bimodal_pct1: f64,
    bimodal_hz1: f64,
    bimodal_pct2: f64,
    bimodal_hz2: f64,
    f0_median: f64,
    f0_mean: f64,
    f0_std_hz: f64,
    f0_std_st: f64,
    f0_p10: f64,
    f0_p25: f64,
    f0_p75: f64,
    f0_p90: f64,
    f0_min: f64,
    f0_max: f64,
    jitter_local_pct: f64,
    shimmer_local_pct: f64,
    f1_median: f64,
    f2_median: f64,
    f3_median: f64,
    f4_median: f64,
    delta_f_hz: f64,
    vtl_cm: f64,
    f1_open_median: f64,
    f2_front_median: f64,
    f2_p75: f64,
    has_h1_h2: bool,
    has_h1_a3: bool,
    h1_h2_median_db: f64,
    h1_h2_mean_db: f64,
    h1_a3_median_db: f64,
    hnr_median_db: f64,
    sibilant_frames: usize,
    sibilant_cog_hz: f64,
    sibilant_peak_hz: f64,
}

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

#[derive(Clone, Debug, Default)]
pub struct PillarText {
    pub name: String,
    pub short_name: String,
    pub status: String,
    pub measured_summary: String,
    pub reference_norms: String,
    pub interpretation: String,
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

#[inline]
fn fin(v: f64) -> f64 {
    if v.is_finite() {
        if v == 0.0 { 0.0 } else { v }
    } else {
        0.0
    }
}

/// Sanitize and snap small negative values that round to `-0.0` at `decimals` decimal places to `+0.0`.
#[inline]
fn fin_round(v: f64, decimals: u32) -> f64 {
    if !v.is_finite() || v.abs() > 1e12 {
        return 0.0;
    }
    let scale = 10f64.powi(decimals as i32);
    let scaled = v * scale;
    if !scaled.is_finite() {
        return 0.0;
    }
    let rounded = scaled.round() / scale;
    if !rounded.is_finite() || rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

fn fmt_signed_1(v: f64) -> String {
    let x = fin_round(v, 1);
    let s = format!("{x:+.1}");
    if s == "-0.0" { "+0.0".to_string() } else { s }
}

fn fmt_signed_2(v: f64) -> String {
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
    let s = scrub_scalars(r_in);
    build_coaching_inner(&s, identity, lang, max_items)
}

fn build_coaching_inner(
    r: &ScrubbedScalars,
    identity: &str,
    lang: &str,
    max_items: usize,
) -> Vec<CoachItem> {
    if max_items == 0 {
        return Vec::new();
    }
    let is_f = identity == "female";
    let is_m = identity == "male";
    let is_nb = identity == "nonbinary";
    if !is_f && !is_m && !is_nb {
        return Vec::new();
    }

    let li = lang_idx(lang);
    let de = li == 1;
    let f0_note = hz_to_note(r.f0_median);
    let p10_note = hz_to_note(r.f0_p10);

    let mut raw: Vec<CoachItem> = Vec::with_capacity(6);
    let mut f_pitch_high = false;
    let mut f_floor_only = false;
    let mut f_fry_only = false;
    let mut m_fry_only = false;
    let mut nb_pitch_dir = 0i32;
    let mut nb_vtl_dir = 0i32;
    let mut nb_vw_dir = 0i32;
    let mut nb_gl_dir = NbGlottalDir::None;
    let mut nb_sib_dir = 0i32;
    let mut nb_pros_dir = 0i32;

    if is_f {
        // 1. Pitch
        if r.f0_median < 175.0 {
            let prio = if r.f0_median < 165.0 { "high" } else { "medium" };
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: prio.into(),
                title: if de { "Sprechtonhöhe & Satzenden anheben" } else { "Raise Base Speaking Pitch & Sentence Floors" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel: 185-230 Hz (F#3-A#3), Tiefpunkt >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target: 185-230 Hz (F#3-A#3), Floor >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                },
                what_to_do: if de {
                    "Hebe deine normale Sprechmelodie leicht an und halte das Satzende stabil über E3 (~165 Hz), statt die Stimme am Ende fallen zu lassen."
                } else {
                    "Lift your conversational pitch center toward F#3-A#3 (~185-230 Hz) and keep the ends of sentences supported above E3 (~165 Hz) rather than letting them drop."
                }.into(),
                exercise_title: if de { "Summ-Treppchen (E3 -> G3 -> A3)" } else { "Humming Pitch Staircase (E3 -> G3 -> A3)" }.into(),
                exercise_steps: if de {
                    "1. Summe sanft ein 'Mmm' auf G3 (~196 Hz), ohne Druck im Hals.\n2. Gehe direkt über in 'Mmm-Hallo, wie geht es dir heute?' und bleibe auf 'heute' leicht oben.\n3. Wiederhole 5x entspannt, ohne ins gepresste Falsett zu kippen."
                } else {
                    "1. Gently hum 'Mmm' around G3 (~196 Hz) with zero throat tension.\n2. Glide smoothly into 'Mmm-Hi, how are you doing today?' while keeping the word 'today' buoyed near A3.\n3. Repeat 5 times softly in Live Mode while watching the Pitch trace stay inside the pink band."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else if r.f0_p10 < 152.0
            && !(r.f0_median >= 182.0 && r.f0_p25 >= 172.0 && r.vocal_fry_pct > 5.0 && r.f0_p10 >= 140.0)
        {
            f_floor_only = true;
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: "medium".into(),
                title: if de { "Satzenden stabil über E3 halten" } else { "Stabilize Sentence-End Pitch Floors" }.into(),
                current_vs_target: if de {
                    format!("Mittel {:.0} Hz ({f0_note}) · Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel P10 >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Median {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target Floor >= 165 Hz (E3)", r.f0_median, r.f0_p10)
                },
                what_to_do: if de {
                    "Deine durchschnittliche Tonhöhe passt bereits, aber einzelne Satzenden fallen deutlich ab. Stütze die letzten Silben leicht über E3 (~165 Hz)."
                } else {
                    "Your average speaking pitch is already on target, while occasional phrase endings dip low. Keep final syllables supported gently above E3 (~165 Hz)."
                }.into(),
                exercise_title: if de { "Satzende-Anker (G3 -> E3)" } else { "Buoyed Phrase-Ending Anchor" }.into(),
                exercise_steps: if de {
                    "1. Lies lockere Alltagssätze und achte besonders auf die letzten zwei Wörter.\n2. Halte das Satzende leicht schwebend über E3 (~165 Hz), statt abrupt abzusacken."
                } else {
                    "1. Read everyday sentences naturally while monitoring the final two words of each phrase.\n2. Keep the closing syllable floating near E3-G3 (~165-195 Hz) instead of dropping abruptly."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else if r.f0_median > 280.0 {
            f_pitch_high = true;
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: "medium".into(),
                title: if de { "Sprechtonhöhe etwas entspannter und natürlicher führen" } else { "Relax Excessively High Pitch Strain" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), Tiefpunkt P10: {:.0} Hz ({p10_note})  ->  Ziel: 185-235 Hz (F#3-A#3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), Floor P10: {:.0} Hz ({p10_note})  ->  Target: 185-235 Hz (F#3-A#3)", r.f0_median, r.f0_p10)
                },
                what_to_do: if de {
                    "Sehr hohe Lagen über ~280 Hz klingen oft angestrengt. Lasse den Grundton locker auf 195-235 Hz sinken und forme Weiblichkeit über helle Resonanz statt reiner Tonhöhe."
                } else {
                    "Pushing base speaking pitch above ~280 Hz often sounds strained or thin. Let your resting pitch settle calmly into 195-235 Hz and let resonance carry feminine brightness."
                }.into(),
                exercise_title: if de { "Entspanntes Herabsummen (A#3)" } else { "Relaxed Settling Hum (A#3)" }.into(),
                exercise_steps: if de {
                    "1. Seufze weich auf 'Mmm' nach unten in den Bereich 200-225 Hz (G3-A3).\n2. Sprich daraus kurze Sätze mit hellem Mundklang ohne Druck im Hals."
                } else {
                    "1. Softly sigh 'Mmm' down into the comfortable 200-225 Hz (G3-A3) band.\n2. Speak casual phrases from that easy height while keeping bright mouth resonance."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else {
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: "strength".into(),
                title: if de { "Sprechtonhöhe liegt optimal im weiblichen Bereich" } else { "Base Speaking Pitch Is Already On Target" }.into(),
                current_vs_target: format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10),
                what_to_do: if de {
                    "Deine Grundtonhöhe liegt bereits genau im weiblichen Zielbereich — hier musst du nicht künstlich höher drücken."
                } else {
                    "Your baseline pitch and sentence floors already sit comfortably inside the typical female range—focus your energy on resonance rather than pushing pitch higher."
                }.into(),
                exercise_title: if de { "Tonhöhe stabil halten" } else { "Pitch Anchoring Check" }.into(),
                exercise_steps: if de {
                    "Halte beim Vorlesen diese entspannte Lage bei (~185-235 Hz), statt dich zu verkrampfen."
                } else {
                    "Maintain this relaxed pitch comfort zone (~185-235 Hz) during normal conversation without extra laryngeal strain."
                }.into(),
                suggested_prompt_idx: 1,
            });
        }

        // 2. Resonance VTL / F3
        if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
            let cvtl = if r.vtl_cm > 0.0 { format!("{:.2} cm", r.vtl_cm) } else { "--".into() };
            let cf3 = if r.f3_median > 0.0 { format!("{:.0} Hz", r.f3_median) } else { "--".into() };
            let vtl_adj = if r.effective_bandwidth_hz >= 5000 && r.vtl_cm > 0.0 {
                r.scores.probs[1] < 0.65
            } else {
                r.f3_median > 0.0 && r.f3_median < 2760.0
            };
            if vtl_adj {
                let prio = if r.scores.probs[1] < 0.35 || r.vtl_cm > 16.2 || (r.f3_median > 0.0 && r.f3_median < 2660.0) {
                    "high"
                } else {
                    "medium"
                };
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: prio.into(),
                    title: if de { "Stimmtrakt-Resonanz aufhellen (Kopf-/Mundklang statt Brust)" } else { "Brighten Throat & Mouth Resonance (Smaller Space)" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 14.3-15.2 cm, F3 >= 2850 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 14.3-15.2 cm, F3 >= 2850 Hz")
                    },
                    what_to_do: if de {
                        "Die Resonanz entscheidet stärker als die reine Tonhöhe: Verkleinere den hinteren Rachenraum sanft (Kehlkopf minimal anheben), damit der Klang heller und weniger hohl/brustig wirkt."
                    } else {
                        "Resonance shapes gender perception even more than pitch: gently brighten your vocal tract by slightly raising the larynx and narrowing the back of the throat so the sound rings forward instead of hollow/chesty."
                    }.into(),
                    exercise_title: if de { "Kleiner-Hund-Hecheln -> Geflüstertes 'Hiii'" } else { "Small Dog Pant -> Whispered 'Hee' Slide" }.into(),
                    exercise_steps: if de {
                        "1. Hechel ganz leise wie ein kleiner Welpe (schnell, leicht, hoch im Hals) und spüre, wie der Kehlkopf leicht hochgleitet.\n2. Halte diese Position für ein helles, flüsterndes 'Hiii' und gib erst dann ganz sanft Stimme dazu.\n3. Sprich aus diesem hellen 'Hiii'-Gefühl kurze Sätze mit 'i' und 'e'."
                    } else {
                        "1. Gently pant like a tiny puppy ('heh-heh-heh') to feel your larynx float upward effortlessly.\n2. Hold that bright, small-space posture on a whispered 'Hee', then add a soft voiced tone without letting the throat drop.\n3. Carry that bright forward sensation directly into words like 'easy', 'see', and 'yes'."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else {
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: "strength".into(),
                    title: if de { "Stimmtrakt-Resonanz ist bereits hell & klar" } else { "Vocal Tract Resonance Is Bright & Feminine" }.into(),
                    current_vs_target: format!("VTL: {cvtl}, F3: {cf3}"),
                    what_to_do: if de {
                        "Deine oberen Formanten und Stimmtrakt-Länge passen bereits sehr gut zum weiblichen Resonanzprofil."
                    } else {
                        "Your upper formants and vocal tract resonance already align naturally with typical female brightness."
                    }.into(),
                    exercise_title: if de { "Resonanz-Konstanz" } else { "Resonance Consistency" }.into(),
                    exercise_steps: if de {
                        "Achte lediglich darauf, auch bei langen Sätzen am Ende hell im Mundraum zu bleiben."
                    } else {
                        "Simply keep this bright forward ring steady even when tired or at the end of longer sentences."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 3. Vowels F1 / F2
        if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
            let cf1 = if r.f1_open_median > 0.0 { format!("{:.0} Hz", r.f1_open_median) } else { "--".into() };
            let cf2 = if r.f2_p75 > 0.0 { format!("{:.0} Hz", r.f2_p75) } else { "--".into() };
            if r.scores.probs[2] < 0.60 {
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "medium".into(),
                    title: if de { "Zungenlage nach vorne bringen & leicht lächelnd sprechen" } else { "Bring Tongue Forward & Brighten Open Vowels (F1/F2)" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: F1-Offen {cf1}, F2-P75 {cf2}  ->  Ziel: F1 >= 660 Hz, F2 >= 1760 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: F1 >= 660 Hz, F2 >= 1760 Hz")
                    },
                    what_to_do: if de {
                        "Vokale klingen dunkler, wenn die Zunge weit hinten liegt. Halte den Zungenrücken leicht weiter vorne Richtung Gaumen und sprich mit einem entspannten Mini-Lächeln."
                    } else {
                        "Dark back-of-the-mouth vowels lower F2. Keep your tongue body slightly higher and further forward near the roof of the mouth, paired with a subtle relaxed half-smile on open vowels."
                    }.into(),
                    exercise_title: if de { "'Nii-Naa'-Zungensitz & Mini-Lächeln" } else { "'Nee-Nah' Forward Tongue Arch" }.into(),
                    exercise_steps: if de {
                        "1. Sprich 'Niii-Naaa-Niii' und spüre bei 'Niii', wie die Zunge hoch vorne am harten Gaumen liegt.\n2. Behalte diesen vorderen Zungensitz bei, während du auf 'Naaa' den Mund locker öffnest."
                    } else {
                        "1. Say 'Nee-Nah-Nee' slowly, feeling how high and forward your tongue sits on 'Nee'.\n2. Keep that forward tongue anchor as you open cleanly into 'Nah' with slightly spread, relaxed lips."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else {
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "strength".into(),
                    title: if de { "Helle, offene Vokal-Artikulation" } else { "Bright, Forward Vowel Placement" }.into(),
                    current_vs_target: if de { format!("F1-Offen: {cf1}, F2-P75: {cf2}") } else { format!("Open F1: {cf1}, F2-P75: {cf2}") },
                    what_to_do: if de {
                        "Deine Vokale nutzen den vorderen Mundraum bereits sehr klar und hell."
                    } else {
                        "Your vowels already sit cleanly forward with clear, bright F1/F2 scaling."
                    }.into(),
                    exercise_title: if de { "Vokal-Erhalt" } else { "Vowel Clarity Check" }.into(),
                    exercise_steps: if de {
                        "Beibehalten: Lockere Lippen und klare Vokale unterstützen deine Stimmwirkung optimal."
                    } else {
                        "Keep up your crisp, unmuffled vowel articulation across casual speech."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            }
        }

        // 4. Glottal H1-H2 & Vocal Fry
        if r.scores.has_prob[3] || r.vocal_fry_pct > 5.0 {
            let chh = if r.has_h1_h2 {
                format!("{} dB", fmt_signed_1(r.h1_h2_median_db))
            } else {
                "--".into()
            };
            let heavy_closure = r.scores.has_prob[3] && r.h1_h2_median_db < 3.0;
            let high_fry = r.vocal_fry_pct > 5.0;
            if heavy_closure || high_fry {
                let (title, cvt, what) = if high_fry && !heavy_closure {
                    f_fry_only = true;
                    let cvt = if r.scores.has_prob[3] {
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
                    (
                        if de { "Knarrstimme (Vocal Fry) am Satzende reduzieren" } else { "Reduce Vocal Fry & Support Phrase Endings" },
                        cvt,
                        if de {
                            "Dein Stimmschluss ist insgesamt angenehm weich, aber am Satzende fällt der Luftstrom manchmal ins Knarren (Vocal Fry). Halte bis zur letzten Silbe ruhigen Atemfluss."
                        } else {
                            "Your modal fold closure is already fairly gentle, but airflow drops into creaky vocal fry near phrase endings. Keep steady, easy breath flowing through final words."
                        },
                    )
                } else {
                    (
                        if de { "Stimmansatz weicher machen & Knarrstimme (Vocal Fry) reduzieren" } else { "Soften Vocal Fold Closure & Reduce Vocal Fry" },
                        if de {
                            format!("Aktuell: H1-H2 {chh}, Vocal Fry {:.1}%  ->  Ziel: H1-H2 +3 bis +7 dB, Fry < 3%", r.vocal_fry_pct)
                        } else {
                            format!("Current: H1-H2 {chh}, Vocal Fry {:.1}%  ->  Target: H1-H2 +3 to +7 dB, Fry < 3%", r.vocal_fry_pct)
                        },
                        if de {
                            "Ein zu fester/knarrender Stimmlippenschluss wirkt schwerer und tiefer. Lasse minimal mehr weichen Atemfluss zu, besonders zu Beginn und am Ende von Sätzen."
                        } else {
                            "Heavy glottal weight or creaky vocal fry lowers perceived femininity. Allow a gentle, slightly softer airflow at phrase starts and endings."
                        },
                    )
                };
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "medium".into(),
                    title: title.into(),
                    current_vs_target: cvt,
                    what_to_do: what.into(),
                    exercise_title: if de { "Weicher 'Haa'-Ansatz" } else { "Gentle 'Haa' Airy Onset" }.into(),
                    exercise_steps: if de {
                        "1. Seufze leise 'Haaa...' auf einem angenehmen Ton (~210 Hz), weich und ohne Knacken.\n2. Verbinde diesen weichen 'H'-Anflug mit normalen Wörtern ('Hallo', 'Heute', 'Haben')."
                    } else {
                        "1. Sigh a soft, effortless 'Haaa...' around 210 Hz with zero throat click or creak.\n2. Carry that gentle 'H' airflow into voiced words ('Hello', 'How', 'Happy') without letting airflow stall."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            } else {
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "strength".into(),
                    title: if de { "Weicher, angenehmer Stimmlippenschluss" } else { "Soft, Feminine Glottal Closure" }.into(),
                    current_vs_target: format!("H1-H2: {chh}, Vocal Fry: {:.1}%", r.vocal_fry_pct),
                    what_to_do: if de {
                        "Deine Stimme klingt weich und sauber ohne störendes Knarren (Vocal Fry)."
                    } else {
                        "Your vocal fold closure is naturally gentle and clear, with minimal creak."
                    }.into(),
                    exercise_title: if de { "Atemfluss-Balance" } else { "Steady Airflow Check" }.into(),
                    exercise_steps: if de {
                        "Behalte diesen ruhigen, entspannten Atemfluss bei."
                    } else {
                        "Continue supporting phrases with easy, steady breath rather than pushing volume."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 5. Sibilants
        if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
            if r.sibilant_cog_hz < 7000.0 {
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "medium".into(),
                    title: if de { "S-Laute feiner und weiter vorne an den Schneidezähnen bilden" } else { "Sharpen 'S' Consonants Forward Near Front Teeth" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 7.200-8.400 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 7,200-8,400 Hz", r.sibilant_cog_hz)
                    },
                    what_to_do: if de {
                        "Forme das 'S' mit der Zungenspitze knapp hinter den oberen Schneidezähnen und leicht zurückgenommenen Mundwinkeln für einen helleren, präziseren S-Klang."
                    } else {
                        "Place the tongue tip slightly closer to the back of your upper front teeth with relaxed, slightly spread lips to shrink the front resonance pocket."
                    }.into(),
                    exercise_title: if de { "Vordere 'Sie-So-Su'-Präzision" } else { "Front-Dental 'See-Say-So' Precision" }.into(),
                    exercise_steps: if de {
                        "Lies den S-Laut-Kalibrierungstext vor und achte auf feine, helle 'S'-Laute ohne Zisch-Rauschen aus dem hinteren Mundraum."
                    } else {
                        "Read the Calibration passage in Live Mode, keeping 'S' sounds crisp and light behind the top front teeth without lip rounding."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else {
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "strength".into(),
                    title: if de { "Klare, weibliche S-Laut-Helligkeit" } else { "Crisp, Bright Female 'S' Articulation" }.into(),
                    current_vs_target: format!("CoG: {:.0} Hz", r.sibilant_cog_hz),
                    what_to_do: if de {
                        "Deine S-Laute liegen im idealen hellen Bereich (>7 kHz)."
                    } else {
                        "Your sibilant sharpness sits cleanly above 7 kHz, reinforcing feminine articulation."
                    }.into(),
                    exercise_title: if de { "Beibehalten" } else { "Maintain Crispness" }.into(),
                    exercise_steps: if de {
                        "Keine Änderung nötig — deine Artikulation klingt natürlich und klar."
                    } else {
                        "No adjustment needed—your natural consonant brightness already reinforces your voice target."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            }
        }

        // 6. Prosody
        if r.f0_std_st < 1.65 {
            raw.push(CoachItem {
                key: "prosody".into(),
                priority: "medium".into(),
                title: if de { "Melodischere Betonung statt reiner Lautstärke-Betonung" } else { "Use Melodic Pitch Glides Instead of Volume Punches" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-2.2-3.8 Halbtöne Melodiespanne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-2.2-3.8 semitones melodic span", r.f0_std_st)
                },
                what_to_do: if de {
                    "Weibliches Sprechen nutzt häufiger sanfte Tonhöhen-Bögen (2-4 Halbtöne rauf und runter) statt harter Lautstärke-Akzente."
                } else {
                    "Feminine prosody typically emphasizes key words using smooth upward/downward pitch glides (2-4 semitones) rather than sudden loudness punches."
                }.into(),
                exercise_title: if de { "Wellen-Lesen" } else { "Smooth Wave Inflection" }.into(),
                exercise_steps: if de {
                    "Lies den Alltags-Text mit weichen, leicht singenden Bögen über betonte Wörter hinweg."
                } else {
                    "Read the Everyday Casual passage slowly, gliding smoothly upward on key words and curving gently at phrase boundaries."
                }.into(),
                suggested_prompt_idx: 2,
            });
        }
    } else if is_m {
        // 1. Pitch
        if r.f0_median > 142.0 {
            let prio = if r.f0_median > 165.0 { "high" } else { "medium" };
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: prio.into(),
                title: if de { "Sprechtonhöhe entspannt absenken & geerdet beenden" } else { "Lower Base Speaking Pitch & Ground Sentence Endings" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: {:.0} Hz ({f0_note})  ->  Ziel: 100-132 Hz (G2-C3), Tiefpunkt 90-115 Hz", r.f0_median)
                } else {
                    format!("Current: {:.0} Hz ({f0_note})  ->  Target: 100-132 Hz (G2-C3), Floor 90-115 Hz", r.f0_median)
                },
                what_to_do: if de {
                    "Lasse die Stimme beim Ausatmen locker nach unten sinken (nicht pressen!), bis sie ruhig in der Brust mitschwingt (~105-130 Hz)."
                } else {
                    "Allow your speaking pitch to settle comfortably lower into your chest register (~100-132 Hz, G2-C3) on a relaxed exhale—never force or strain the throat downward."
                }.into(),
                exercise_title: if de { "Brust-'Mmm-Ahhh'-Sinkflug" } else { "Chest 'Mmm-Ahhh' Gravity Drop" }.into(),
                exercise_steps: if de {
                    "1. Lege eine Hand leicht aufs Brustbein und seufze entspannt 'Mmm...' tief nach unten (~115 Hz / A#2), bis du dort Vibration spürst.\n2. Sprich direkt aus diesem Brummen heraus langsam 'Guten Morgen, alles klar'."
                } else {
                    "1. Rest a hand lightly on your sternum and sigh a relaxed low 'Mmm...' down toward ~115 Hz (A#2) until you feel chest buzz.\n2. Speak directly out of that hum: 'Good morning, how is it going', letting phrases settle downward cleanly."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else {
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: "strength".into(),
                title: if de { "Sprechtonhöhe liegt optimal im männlichen Bereich" } else { "Base Speaking Pitch Is Already Solidly Male" }.into(),
                current_vs_target: format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10),
                what_to_do: if de {
                    "Deine Grundtonhöhe liegt bereits genau im typisch männlichen Bereich."
                } else {
                    "Your baseline pitch already rests squarely in the typical adult male range."
                }.into(),
                exercise_title: if de { "Entspannte Tiefe bewahren" } else { "Relaxed Pitch Anchoring" }.into(),
                exercise_steps: if de {
                    "Halte diese ruhige Tonlage ohne Anstrengung bei."
                } else {
                    "Maintain this easy, unforced chest register without tightening the neck."
                }.into(),
                suggested_prompt_idx: 1,
            });
        }

        // 2. Resonance VTL
        if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
            let cvtl = if r.vtl_cm > 0.0 { format!("{:.2} cm", r.vtl_cm) } else { "--".into() };
            let cf3 = if r.f3_median > 0.0 { format!("{:.0} Hz", r.f3_median) } else { "--".into() };
            if r.scores.probs[1] > 0.35 {
                let prio = if r.scores.probs[1] > 0.65 || (r.vtl_cm > 0.0 && r.vtl_cm < 15.5) || r.f3_median > 2780.0 {
                    "high"
                } else {
                    "medium"
                };
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: prio.into(),
                    title: if de { "Rachenraum weiten & tiefere Brust-Resonanz erzeugen" } else { "Expand Throat Space & Deepen Vocal Tract Resonance" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 16.8-17.8 cm, F3 <= 2550 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 16.8-17.8 cm, F3 <= 2550 Hz")
                    },
                    what_to_do: if de {
                        "Vergrößere den Resonanzraum im Hals: Entspanne den Unterkiefer und öffne den hinteren Rachen leicht wie beim Beginn eines Gähnens — das senkt die Formanten deutlich ab."
                    } else {
                        "Lengthen and widen your vocal tract to lower upper resonances: relax the jaw and gently open the back of the throat (like the very beginning of a yawn) so the voice gains warm chest depth."
                    }.into(),
                    exercise_title: if de { "Gähn-Ansatz ('Oh-Ah')" } else { "Beginning-of-a-Yawn ('Aw-Oh') Open Throat" }.into(),
                    exercise_steps: if de {
                        "1. Atme ein, als würdest du gleich gähnen, und spüre, wie der hintere Gaumen sich hebt und der Kehlkopf sanft sinkt.\n2. Sprich in genau dieser offenen Weite ruhig 'Oh — Alles klar, machen wir so'."
                    } else {
                        "1. Inhale gently as if about to yawn, feeling the back of your throat widen and the larynx settle downward.\n2. Speak directly from that spacious feeling: 'Oh, all right, sounds good to me' while keeping the throat open."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            } else {
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: "strength".into(),
                    title: if de { "Tiefe, warme Stimmtrakt-Resonanz" } else { "Deep, Grounded Vocal Tract Resonance" }.into(),
                    current_vs_target: format!("VTL: {cvtl}, F3: {cf3}"),
                    what_to_do: if de {
                        "Dein Stimmtrakt resoniert bereits voll und warm im männlichen Zielbereich."
                    } else {
                        "Your throat and mouth resonances already exhibit the fuller depth typical of male vocal tracts."
                    }.into(),
                    exercise_title: if de { "Weite halten" } else { "Keep Throat Open" }.into(),
                    exercise_steps: if de {
                        "Beibehalten: Entspannter Kiefer und offener Rachen erhalten diesen warmen Klang."
                    } else {
                        "Keep your jaw and throat relaxed to preserve this natural resonance depth."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 3. Vowels
        if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
            let cf1 = if r.f1_open_median > 0.0 { format!("{:.0} Hz", r.f1_open_median) } else { "--".into() };
            let cf2 = if r.f2_p75 > 0.0 { format!("{:.0} Hz", r.f2_p75) } else { "--".into() };
            if r.scores.probs[2] > 0.40 {
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "medium".into(),
                    title: if de { "Vokale neutraler & dunkler im Mundraum formen" } else { "Ground Vowel Placement & Relax Lip Spread (F1/F2)" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: F1-Offen {cf1}, F2-P75 {cf2}  ->  Ziel: F1 <= 630 Hz, F2 <= 1580 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: F1 <= 630 Hz, F2 <= 1580 Hz")
                    },
                    what_to_do: if de {
                        "Ziehe die Mundwinkel beim Sprechen nicht zu breit und lasse die Zunge etwas ruhiger in der Mundmitte liegen, damit Vokale voller und geerdeter klingen."
                    } else {
                        "Avoid pulling lips back into a bright smile; let your lips stay neutral/slightly rounded and allow the tongue to rest further back/down for darker, fuller vowels."
                    }.into(),
                    exercise_title: if de { "Lockeres 'Uh-Oh-Ah'-Erden" } else { "Relaxed Jaw 'Uh-Oh-Ah' Grounding" }.into(),
                    exercise_steps: if de {
                        "Sprich entspannt mit neutralen Lippen 'Uh — Oh — Ah' und vermeide spitze, grelle Vokale."
                    } else {
                        "Chant slowly with relaxed neutral lips: 'Uh — Oh — Ah', keeping the sound dark and warm in the center of the mouth."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            } else {
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "strength".into(),
                    title: if de { "Geerdete, maskuline Vokal-Färbung" } else { "Grounded Masculine Vowel Coloring" }.into(),
                    current_vs_target: if de { format!("F1-Offen: {cf1}, F2-P75: {cf2}") } else { format!("Open F1: {cf1}, F2-P75: {cf2}") },
                    what_to_do: if de {
                        "Deine Vokalresonanzen liegen bereits im warmen, kompakten männlichen Bereich."
                    } else {
                        "Your vowel resonances already sit naturally in the deeper, compact male range."
                    }.into(),
                    exercise_title: if de { "Konstanz" } else { "Maintain Grounded Vowels" }.into(),
                    exercise_steps: if de {
                        "Ruhige Lippen- und Kieferhaltung beibehalten."
                    } else {
                        "Continue speaking with relaxed, unforced jaw and lip posture."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            }
        }

        // 4. Glottal Closure
        if r.scores.has_prob[3] {
            if r.h1_h2_median_db > 3.0 {
                let prio = if r.h1_h2_median_db > 5.5 { "high" } else { "medium" };
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: prio.into(),
                    title: if de { "Kräftigeren, volleren Stimmlippenschluss aktivieren" } else { "Use Firmer Full-Fold Chest Closure (Less Airiness)" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: H1-H2 {} dB  ->  Ziel: -1.5 bis +2.5 dB", fmt_signed_1(r.h1_h2_median_db))
                    } else {
                        format!("Current: H1-H2 {} dB  ->  Target: -1.5 to +2.5 dB", fmt_signed_1(r.h1_h2_median_db))
                    },
                    what_to_do: if de {
                        "Deine Stimme klingt aktuell relativ weich/hauchig. Ein etwas präziserer, vollerer Schluss der Stimmbänder (ohne Pressen) erzeugt den typischen kernigen Brustklang."
                    } else {
                        "Your voice currently sounds relatively soft/airy. Engaging fuller, cleaner vocal fold contact (without yelling) adds rich upper harmonics typical of male chest voice."
                    }.into(),
                    exercise_title: if de { "Kerniges 'Buh-Duh-Guh'-Brustsummen" } else { "Resonant 'Buh-Duh-Guh' Chest Hum" }.into(),
                    exercise_steps: if de {
                        "1. Sprich deutliche, lockere 'Buh — Duh — Guh'-Silben auf bequemer tiefer Tonhöhe, sodass ein klarer, voller Ton ohne Luftverlust entsteht.\n2. Verbinde diesen klaren Ansatz mit normalen Sätzen."
                    } else {
                        "1. Speak clean, relaxed 'Buh — Duh — Guh' syllables in a comfortable low pitch so the tone feels solid and buzz-rich rather than breathy.\n2. Transition straight into everyday sentences keeping that solid core."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            } else if r.vocal_fry_pct > 18.0 {
                m_fry_only = true;
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "medium".into(),
                    title: if de { "Übermäßiges Knarren (Vocal Fry) durch ruhigen Atemfluss lösen" } else { "Support Low Voice With Airflow (Reduce Heavy Fry)" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: Vocal Fry {:.1}% (H1-H2 {} dB)  ->  Ziel: Fry < 12%", r.vocal_fry_pct, fmt_signed_1(r.h1_h2_median_db))
                    } else {
                        format!("Current: Vocal Fry {:.1}% (H1-H2 {} dB)  ->  Target: Fry < 12%", r.vocal_fry_pct, fmt_signed_1(r.h1_h2_median_db))
                    },
                    what_to_do: if de {
                        "Ein tiefer Stimmklang wirkt am souveränsten, wenn er frei schwingt statt ins gepresste Knarren abzurutschen. Gib am Satzende minimal mehr ruhigen Atemfluss."
                    } else {
                        "Low resonance sounds richest when supported by steady breath rather than pressed throat creak. Keep easy airflow moving right through sentence endings."
                    }.into(),
                    exercise_title: if de { "Freies Brust-'Mmm-Oh'" } else { "Supported Chest 'Mmm-Oh'" }.into(),
                    exercise_steps: if de {
                        "Summe entspannt in bequemer Tiefe ohne Halsdruck und sprich fließend weiter."
                    } else {
                        "Hum comfortably in your chest register with a loose neck and carry smooth breath through full phrases."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            } else {
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "strength".into(),
                    title: if de { "Kerniger, voller Stimmlippenschluss" } else { "Solid, Resonant Chest-Voice Closure" }.into(),
                    current_vs_target: format!("H1-H2: {} dB", fmt_signed_1(r.h1_h2_median_db)),
                    what_to_do: if de {
                        "Deine Stimmbänder schließen bereits voll und obertonreich wie in typischer männlicher Bruststimme."
                    } else {
                        "Your vocal fold closure already produces strong, grounded harmonic energy typical of modal male speech."
                    }.into(),
                    exercise_title: if de { "Kernigen Ton halten" } else { "Maintain Solid Core" }.into(),
                    exercise_steps: if de {
                        "Locker bleiben und ohne Halsdruck sprechen."
                    } else {
                        "Stay relaxed and unstrained while preserving this steady cord closure."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 5. Sibilants
        if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
            if r.sibilant_cog_hz > 6400.0 {
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "medium".into(),
                    title: if de { "S-Laute etwas weicher & minimal weiter hinten bilden" } else { "Soften 'S' Consonants Slightly Further Back" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 5.000-6.200 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 5,000-6,200 Hz", r.sibilant_cog_hz)
                    },
                    what_to_do: if de {
                        "Scharfe, hohe 'S'-Laute wirken oft heller. Setze die Zungenspitze beim 'S' einen Millimeter weiter zurück und halte die Lippen locker, damit das 'S' weicher klingt."
                    } else {
                        "High-pitched 'S' sounds brighten overall voice perception. Retract the tongue tip just slightly toward the alveolar ridge with relaxed lips for a softer, lower-pitched 'S'."
                    }.into(),
                    exercise_title: if de { "Entspanntes 'Sah-Soh-Suh'" } else { "Alveolar 'Sah-Soh-Soo' Softening" }.into(),
                    exercise_steps: if de {
                        "Lies den Kalibrierungstext mit entspannten Lippen und weichen, unauffälligen S-Lauten vor."
                    } else {
                        "Read the Calibration passage in Live Mode with relaxed lips and softer, unforced 'S' sounds."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else {
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "strength".into(),
                    title: if de { "Natürliche, weiche S-Laut-Resonanz" } else { "Naturally Grounded 'S' Resonance" }.into(),
                    current_vs_target: format!("CoG: {:.0} Hz", r.sibilant_cog_hz),
                    what_to_do: if de {
                        "Deine S-Laute liegen im entspannten männlichen Bereich (<6,4 kHz)."
                    } else {
                        "Your sibilants already sit cleanly in the relaxed male frequency range (<6.4 kHz)."
                    }.into(),
                    exercise_title: if de { "Beibehalten" } else { "Maintain Articulation" }.into(),
                    exercise_steps: if de {
                        "Natürliche Artikulation einfach beibehalten."
                    } else {
                        "No adjustment needed—your consonant balance already matches."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            }
        }

        // 6. Prosody
        if r.f0_std_st > 3.2 {
            raw.push(CoachItem {
                key: "prosody".into(),
                priority: "medium".into(),
                title: if de { "Ruhigere Tonhöhen-Führung & Akzent über Betonung statt Hochziehen" } else { "Steady Pitch Baseline & Decisive Downward Endings" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-1.3-2.5 Halbtöne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-1.3-2.5 semitones", r.f0_std_st)
                },
                what_to_do: if de {
                    "Statt einzelne Wörter stark in die Höhe zu ziehen, betone Wörter eher über etwas mehr Klarheit und Länge und beende Aussagesätze ruhig abwärts."
                } else {
                    "Instead of swooping high on emphasized words, lean into steady volume/duration emphasis and finish declarative sentences with a clean downward step."
                }.into(),
                exercise_title: if de { "Ruhiger Nachrichten-Stil" } else { "Grounded Anchor Reading" }.into(),
                exercise_steps: if de {
                    "Lies 'Nordwind und Sonne' in ruhigem, gleichmäßigem Tempo mit klaren Abwärts-Endungen vor."
                } else {
                    "Read 'The North Wind & The Sun' calmly with steady pitch and decisive downward endings at periods."
                }.into(),
                suggested_prompt_idx: 1,
            });
        }
    } else if is_nb {
        // 1. Pitch
        if r.f0_median < 145.0 {
            nb_pitch_dir = -1;
            let prio = if r.f0_median < 130.0 { "high" } else { "medium" };
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: prio.into(),
                title: if de { "Tonhöhe leicht in den neutralen Übergangsbereich anheben" } else { "Raise Pitch Center Into the Neutral Overlap Zone" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Ziel: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Target: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                },
                what_to_do: if de {
                    "Hebe deinen Grundton sanft in den androgynen Bereich (ca. 145-175 Hz), sodass Satzenden weder tief abrutschen noch stark hochgedrückt wirken."
                } else {
                    "Gently lift your everyday pitch toward the middle 145-175 Hz (D3-F3) band where listeners perceive gender neutrally without vocal strain."
                }.into(),
                exercise_title: if de { "Ausgeglichenes 'Mmm-Hallo' auf E3 (~160 Hz)" } else { "Balanced 'Mmm-Hello' Around E3 (~160 Hz)" }.into(),
                exercise_steps: if de {
                    "1. Summe locker ein 'Mmm' auf D3-E3 (~155 Hz).\n2. Gleite direkt in 'Mmm - Wie geht's heute?' und bleibe ruhig in dieser mittleren Lage."
                } else {
                    "1. Gently hum 'Mmm' near D3-E3 (~155 Hz) with a relaxed jaw.\n2. Slide into 'Mmm-Hi, how are things today?' staying inside the amber Neutral Overlap band in Live Mode."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else if r.f0_median > 175.0 {
            nb_pitch_dir = 1;
            let prio = if r.f0_median > 205.0 { "high" } else { "medium" };
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: prio.into(),
                title: if de { "Tonhöhe sanft in den mittleren Bereich absenken" } else { "Lower Pitch Center Into the Neutral Overlap Zone" }.into(),
                current_vs_target: if de {
                    format!("Aktuell: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Ziel: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                } else {
                    format!("Current: {:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})  ->  Target: 145-175 Hz (D3-F3)", r.f0_median, r.f0_p10)
                },
                what_to_do: if de {
                    "Lasse deine Sprechstimme beim Ausatmen entspannt etwas tiefer auf 145-175 Hz sinken, ohne in die Halsmuskulatur zu drücken."
                } else {
                    "Allow your baseline speaking pitch to settle gently downward on an exhale toward 145-175 Hz (D3-F3) for a calm, androgynous center."
                }.into(),
                exercise_title: if de { "Ruhiger 'Aha'-Sinkflug auf E3 (~160 Hz)" } else { "Relaxed Exhale Anchor to E3 (~160 Hz)" }.into(),
                exercise_steps: if de {
                    "1. Seufze leise 'Ahh' bis zur Mitte (~155-165 Hz).\n2. Lies im Live-Modus langsam Sätze und halte die Kurve im gelben Neutralbereich."
                } else {
                    "1. Sigh a soft 'Ahh' down into a comfortable ~155-165 Hz plateau.\n2. Speak everyday sentences smoothly while keeping your pitch trace in the amber overlap band."
                }.into(),
                suggested_prompt_idx: 2,
            });
        } else {
            raw.push(CoachItem {
                key: "pitch".into(),
                priority: "strength".into(),
                title: if de { "Sprechtonhöhe liegt optimal im neutralen Übergangsbereich" } else { "Speaking Pitch Sits Right Inside the Neutral Overlap Zone" }.into(),
                current_vs_target: format!("{:.0} Hz ({f0_note}), P10: {:.0} Hz ({p10_note})", r.f0_median, r.f0_p10),
                what_to_do: if de {
                    "Deine Tonhöhe (145-175 Hz) liegt exakt im geschlechtsneutralen Bereich — hier stimmt das Fundament bereits."
                } else {
                    "Your speaking pitch already sits naturally in the balanced 145-175 Hz overlap zone—great baseline for an androgynous voice."
                }.into(),
                exercise_title: if de { "Mittellage stabil halten" } else { "Hold Balanced Pitch Center" }.into(),
                exercise_steps: if de {
                    "Behalte diese entspannte mittlere Tonhöhe auch bei längeren Sätzen ohne Anstrengung bei."
                } else {
                    "Maintain this easy mid-range comfort zone across longer sentences without drifting too high or low."
                }.into(),
                suggested_prompt_idx: 1,
            });
        }

        // 2. Resonance VTL
        if r.scores.has_prob[1] && (r.vtl_cm > 0.0 || r.f3_median > 0.0) {
            let cvtl = if r.vtl_cm > 0.0 { format!("{:.2} cm", r.vtl_cm) } else { "--".into() };
            let cf3 = if r.f3_median > 0.0 { format!("{:.0} Hz", r.f3_median) } else { "--".into() };
            if r.scores.probs[1] < 0.38 {
                nb_vtl_dir = -1;
                let prio = if r.scores.probs[1] < 0.22 || r.vtl_cm > 17.0 { "high" } else { "medium" };
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: prio.into(),
                    title: if de { "Rachen-Resonanz dezent aufhellen (vom Brust- zum Mittelklang)" } else { "Slightly Brighten Resonance Toward Middle Space" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    },
                    what_to_do: if de {
                        "Bringt man den Klang leicht aus der tiefen Brust nach vorne Richtung Mundmitte, wirkt der Stimmtrakt direkt ausgeglichener und neutraler."
                    } else {
                        "Shifting resonance gently out of deep chest cavity toward the middle mouth cavity softens masculine depth into a balanced, neutral timbre."
                    }.into(),
                    exercise_title: if de { "Sanftes Vorwärts-Summen ('Mmm-Nee')" } else { "Gentle Mid-Mask Hum ('Mmm-Nay')" }.into(),
                    exercise_steps: if de {
                        "1. Summe leicht Richtung Lippen/Wangen (nicht ganz hell ins Falsett, nur weniger brustig).\n2. Sprich klare Alltagssätze aus dieser mittleren Kopf-/Mundbalance."
                    } else {
                        "1. Hum gently feeling buzz near the lips and cheekbones without pushing breath.\n2. Speak casual phrases maintaining that balanced forward/warm blend."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else if r.scores.probs[1] > 0.62 {
                nb_vtl_dir = 1;
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: "medium".into(),
                    title: if de { "Resonanz etwas entspannter und wärmer abrunden" } else { "Add Subtle Throat Warmth to Balance Brightness" }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: VTL {cvtl}, F3 {cf3}  ->  Ziel: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    } else {
                        format!("Current: VTL {cvtl}, F3 {cf3}  ->  Target: VTL 15.3-16.3 cm, F3 2600-2780 Hz")
                    },
                    what_to_do: if de {
                        "Löse leichte Anspannung im Hals und gib dem hinteren Rachen minimal Raum, damit helle Resonanzen weich in die Mitte wandern."
                    } else {
                        "Relax throat elevation slightly and open a touch of space at the back of the mouth so very bright formants blend smoothly into neutral territory."
                    }.into(),
                    exercise_title: if de { "Entspanntes 'Mmm-Oh' mit weichem Kiefer" } else { "Relaxed Jaw 'Mmm-Oh' Balance" }.into(),
                    exercise_steps: if de {
                        "1. Lockere den Unterkiefer leicht und sage ruhig 'Oh - hallo zusammen'.\n2. Halte eine natürliche, unangestrengte Halsweite."
                    } else {
                        "1. Drop slight jaw tension and say calmly 'Oh, hello there' with an open, unforced throat.\n2. Avoid dark swallowing or exaggerated brightening."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            } else {
                raw.push(CoachItem {
                    key: "vtl".into(),
                    priority: "strength".into(),
                    title: if de { "Stimmtrakt-Resonanz liegt genau im neutralen Zielbereich" } else { "Balanced, Gender-Neutral Vocal Tract Resonance" }.into(),
                    current_vs_target: format!("VTL: {cvtl}, F3: {cf3}"),
                    what_to_do: if de {
                        "Deine Resonanzgröße (ca. 15,3-16,3 cm) vereint bereits Helligkeit und Wärme in ausgewogener Mitte."
                    } else {
                        "Your vocal tract resonance already blends warmth and clarity right inside the neutral overlap zone (~15.3-16.3 cm)."
                    }.into(),
                    exercise_title: if de { "Resonanz-Balance halten" } else { "Maintain Mid Resonance Blend" }.into(),
                    exercise_steps: if de {
                        "Behalte diese entspannte Mischung aus Mund- und Rachenklang bei."
                    } else {
                        "Preserve this natural mid-mouth placement without drifting toward heavy chest or sharp head constriction."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 3. Vowel Balance
        if r.scores.has_prob[2] && (r.f1_open_median > 0.0 || r.f2_p75 > 0.0) {
            let cf1 = if r.f1_open_median > 0.0 { format!("{:.0} Hz", r.f1_open_median) } else { "--".into() };
            let cf2 = if r.f2_p75 > 0.0 { format!("{:.0} Hz", r.f2_p75) } else { "--".into() };
            if r.scores.probs[2] < 0.38 || r.scores.probs[2] > 0.62 {
                let too_dark = r.scores.probs[2] < 0.38;
                nb_vw_dir = if too_dark { -1 } else { 1 };
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "medium".into(),
                    title: if de {
                        if too_dark { "Vokale minimal aufhellen in die Mundmitte" } else { "Vokale etwas neutraler & runder formen" }
                    } else if too_dark {
                        "Bring Dark Vowels Gently Forward to Neutral Center"
                    } else {
                        "Relax Overly Wide/Bright Vowels Toward Neutral"
                    }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: F1 {cf1}, F2-P75 {cf2}  ->  Ziel: F1 620-680 Hz, F2-P75 1550-1700 Hz")
                    } else {
                        format!("Current: Open F1 {cf1}, F2 P75 {cf2}  ->  Target: Open F1 620-680 Hz, F2 P75 1550-1700 Hz")
                    },
                    what_to_do: if de {
                        "Bringe Zunge und Lippen in eine ruhige, unübertriebene Mittelstellung für klare, geschlechtsneutrale Vokalfarben."
                    } else {
                        "Aim for relaxed, neutral lips and central tongue posture so vowels neither compress darkly at the back nor sharpen sharply at the teeth."
                    }.into(),
                    exercise_title: if de { "Zentrale Vokal-Reihe 'Eh - Oh - Ah'" } else { "Neutral Vowel Anchor 'Eh - Oh - Ah'" }.into(),
                    exercise_steps: if de {
                        "Sprich langsam 'Eh - Oh - Ah' mit lockeren Lippen (weder breit gezogen noch spitz gerundet)."
                    } else {
                        "Read calmly through 'Eh - Oh - Ah' keeping lips naturally relaxed—neither pulled into a wide grin nor tightly rounded."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            } else {
                raw.push(CoachItem {
                    key: "vowel".into(),
                    priority: "strength".into(),
                    title: if de { "Ausgewogene, neutrale Vokal-Artikulation" } else { "Balanced, Androgynous Vowel Coloring" }.into(),
                    current_vs_target: if de { format!("F1-Offen: {cf1}, F2-P75: {cf2}") } else { format!("Open F1: {cf1}, F2-P75: {cf2}") },
                    what_to_do: if de {
                        "Deine Vokalresonanzen sitzen bereits klar in der geschlechtsneutralen Mitte."
                    } else {
                        "Your vowel formants already sit evenly between typical female and male vowel regions."
                    }.into(),
                    exercise_title: if de { "Natürliche Artikulation beibehalten" } else { "Steady Vowel Posture" }.into(),
                    exercise_steps: if de {
                        "Halte deine lockere Kiefer- und Lippenbewegung einfach bei."
                    } else {
                        "Maintain clean, relaxed articulation across conversational speech."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            }
        }

        // 4. Glottal Closure
        if r.scores.has_prob[3] || r.vocal_fry_pct > 5.0 {
            let chh = if r.has_h1_h2 { format!("{} dB", fmt_signed_1(r.h1_h2_median_db)) } else { "--".into() };
            let too_airy = r.scores.has_prob[3] && r.h1_h2_median_db > 6.0 && (r.hnr_median_db <= -90.0 || r.hnr_median_db < 20.0);
            let too_heavy = r.scores.has_prob[3] && r.h1_h2_median_db < 1.0;
            let high_fry = r.vocal_fry_pct > 5.0;
            if too_airy || too_heavy || high_fry {
                let (title, what) = if too_airy && !high_fry {
                    nb_gl_dir = NbGlottalDir::TooAiry;
                    (
                        if de { "Etwas mehr klaren Stimmkern statt starker Luftigkeit" } else { "Engage Slightly Cleaner Cord Closure (Less Breathiness)" },
                        if de {
                            "Deine Stimme klingt aktuell etwas luftig. Ein sanft fokussierter, ruhiger Stimmschluss bringt mehr Klarheit in den neutralen Bereich."
                        } else {
                            "Your voice is currently quite breathy. Adding slightly clearer, effortless vocal fold contact balances breathiness into a calm androgynous center."
                        },
                    )
                } else if too_airy && high_fry {
                    nb_gl_dir = NbGlottalDir::AiryAndFry;
                    (
                        if de { "Ruhigen Atemfluss ohne Knarren & übermäßigen Hauch finden" } else { "Balance Steady Airflow Without Breathiness or Fry" },
                        if de {
                            "Verbinde weichen, klaren Stimmkern mit gleichmäßigem Atemfluss bis zum Satzende, um Knarren zu vermeiden."
                        } else {
                            "Keep steady airflow supporting phrase endings without alternating between heavy breathiness and vocal fry."
                        },
                    )
                } else {
                    nb_gl_dir = NbGlottalDir::HeavyOrFry;
                    (
                        if de { "Stimmansatz minimal weicher machen & Knarren reduzieren" } else { "Lighten Heavy Glottal Weight & Reduce Vocal Fry" },
                        if de {
                            "Die goldene Mitte bei Stimmgewicht liegt zwischen hartem Brustdruck und hauchiger Weichheit — ruhiger, gleichmäßiger Atemfluss."
                        } else {
                            "Balanced vocal weight sits right between pressed chest buzz and breathy softness—steady gentle airflow gives an effortless androgynous texture."
                        },
                    )
                };
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "medium".into(),
                    title: title.into(),
                    current_vs_target: if de {
                        format!("Aktuell: H1-H2 {chh}, Fry {:.1}%  ->  Ziel: H1-H2 +1.5 bis +4.5 dB, Fry < 4%", r.vocal_fry_pct)
                    } else {
                        format!("Current: H1-H2 {chh}, Fry {:.1}%  ->  Target: H1-H2 +1.5 to +4.5 dB, Fry < 4%", r.vocal_fry_pct)
                    },
                    what_to_do: what.into(),
                    exercise_title: if de { "Ausbalancierter 'Mmm-Maa'-Ansatz" } else { "Smooth 'Mmm-Mah' Balanced Airflow" }.into(),
                    exercise_steps: if de {
                        "Sprich weich und klar 'Mmm - Mah - Mee' mit gleichmäßigem Atemdruck ohne Knarren am Satzende."
                    } else {
                        "Speak smoothly through 'Mmm - Mah - May' using steady airflow, keeping ends of phrases supported and creak-free."
                    }.into(),
                    suggested_prompt_idx: 2,
                });
            } else {
                raw.push(CoachItem {
                    key: "glottal".into(),
                    priority: "strength".into(),
                    title: if de { "Ausgeglichener Stimmansatz (weder schwer noch hauchig)" } else { "Balanced Glottal Weight & Clean Closure" }.into(),
                    current_vs_target: format!("H1-H2: {chh}, Vocal Fry: {:.1}%", r.vocal_fry_pct),
                    what_to_do: if de {
                        "Deine Stimmbänder schließen sauber in angenehmer Mitte ohne Knarren."
                    } else {
                        "Your vocal fold closure shows ideal mid-level clarity with low creak and minimal breath strain."
                    }.into(),
                    exercise_title: if de { "Gleichmäßiger Atemfluss" } else { "Preserve Balanced Airflow" }.into(),
                    exercise_steps: if de {
                        "Diesen angenehmen, mühelosen Stimmansatz beibehalten."
                    } else {
                        "Continue supporting speech naturally with easy breath pacing."
                    }.into(),
                    suggested_prompt_idx: 1,
                });
            }
        }

        // 5. Sibilants
        if r.scores.has_prob[4] && r.sibilant_cog_hz > 0.0 {
            if r.sibilant_cog_hz < 5800.0 || r.sibilant_cog_hz > 7400.0 {
                let sib_low = r.sibilant_cog_hz < 5800.0;
                nb_sib_dir = if sib_low { -1 } else { 1 };
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "medium".into(),
                    title: if de {
                        if sib_low { "S-Laute leicht nach vorne aufhellen (Neutralbereich)" } else { "Scharfe S-Laute minimal weicher in die Mitte rücken" }
                    } else if sib_low {
                        "Gently Brighten Low 'S' Sounds Into Neutral Range"
                    } else {
                        "Slightly Soften Sharp 'S' Sounds Into Neutral Range"
                    }.into(),
                    current_vs_target: if de {
                        format!("Aktuell: {:.0} Hz  ->  Ziel: 6.000-7.100 Hz", r.sibilant_cog_hz)
                    } else {
                        format!("Current: {:.0} Hz  ->  Target: 6,000-7,100 Hz", r.sibilant_cog_hz)
                    },
                    what_to_do: if de {
                        if sib_low {
                            "Platziere die Zungenspitze beim 'S' minimal näher am oberen Zahndamm für einen klareren, ausgewogenen S-Klang."
                        } else {
                            "Setze die Zungenspitze beim 'S' minimal entspannter hinter den Zahndamm mit lockeren Lippen für neutrale S-Schärfe."
                        }
                    } else if sib_low {
                        "Place the tongue tip slightly closer to the upper alveolar ridge so 'S' consonants gain crisp, balanced clarity."
                    } else {
                        "Relax lip tension and let the tongue tip rest comfortably at the alveolar ridge so 'S' sounds crisp yet neutral."
                    }.into(),
                    exercise_title: if de { "Klare 'Soo-See-Sah'-Balance" } else { "Balanced 'Soo-See-Sah' Consonants" }.into(),
                    exercise_steps: if de {
                        "Lies die Alltagssätze mit natürlichen, deutlichen 'S'-Lauten."
                    } else {
                        "Read conversational phrases in Live Mode keeping 'S' effortless and centered."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            } else {
                raw.push(CoachItem {
                    key: "sibilant".into(),
                    priority: "strength".into(),
                    title: if de { "Ausgeglichene, neutrale S-Laut-Schärfe" } else { "Balanced, Gender-Neutral 'S' Articulation" }.into(),
                    current_vs_target: format!("CoG: {:.0} Hz", r.sibilant_cog_hz),
                    what_to_do: if de {
                        "Deine S-Laute liegen genau im neutralen Übergangsbereich (~6-7 kHz)."
                    } else {
                        "Your sibilant sharpness rests squarely in the middle neutral range (~6-7 kHz)."
                    }.into(),
                    exercise_title: if de { "Beibehalten" } else { "Keep Natural Clarity" }.into(),
                    exercise_steps: if de {
                        "Natürliche Artikulation einfach beibehalten."
                    } else {
                        "No change needed—consonant balance already sits in the neutral zone."
                    }.into(),
                    suggested_prompt_idx: 3,
                });
            }
        }

        // 6. Prosody
        if r.f0_std_st < 1.4 || r.f0_std_st > 3.2 {
            let pros_flat = r.f0_std_st < 1.4;
            nb_pros_dir = if pros_flat { -1 } else { 1 };
            raw.push(CoachItem {
                key: "prosody".into(),
                priority: "medium".into(),
                title: if de {
                    if pros_flat { "Sanfte Melodiebewegung ergänzen (+/-1.8-2.8 Halbtöne)" } else { "Große Tonhöhensprünge sanft ausgleichen (+/-1.8-2.8 Halbtöne)" }
                } else if pros_flat {
                    "Add Gentle Melodic Movement (+/-1.8-2.8 Semitones)"
                } else {
                    "Smooth Wide Pitch Swings Into Balanced Melody (+/-1.8-2.8 Semitones)"
                }.into(),
                current_vs_target: if de {
                    format!("Aktuell: +/-{:.1} Halbtöne  ->  Ziel: +/-1.8-2.8 Halbtöne", r.f0_std_st)
                } else {
                    format!("Current: +/-{:.1} semitones  ->  Target: +/-1.8-2.8 semitones", r.f0_std_st)
                },
                what_to_do: if de {
                    if pros_flat {
                        "Deine Sprechmelodie verläuft aktuell recht flach. Hebe Schlüsselwörter mit sanften Bögen von 2-3 Halbtönen im neutralen Fenster (145-175 Hz) hervor."
                    } else {
                        "Dämpfe sehr hohe Ausreißer oder tiefe Abfälle leicht ab und führe die Melodie in ruhigen Bögen im neutralen Fenster (145-175 Hz)."
                    }
                } else if pros_flat {
                    "Your pitch contour is currently fairly flat; add gentle 2-3 semitone arcs on key words while staying centered near the 145-175 Hz overlap window."
                } else {
                    "Moderate steep upward spikes or deep drops into calmer, smoother 2-3 semitone arcs centered near the 145-175 Hz overlap window."
                }.into(),
                exercise_title: if de { "Natürliche Satz-Melodie" } else { "Conversational Neutral Flow" }.into(),
                exercise_steps: if de {
                    "Lies 'Nordwind und Sonne' flüssig mit leichten, aber kontrollierten Tonhöhenbögen."
                } else {
                    "Read 'The North Wind & The Sun' naturally with gentle inflection staying near the overlap band."
                }.into(),
                suggested_prompt_idx: 1,
            });
        }
    }

    // Translate coaching texts cleanly for li >= 2 (es..id)
    if li >= 2 {
        for it in &mut raw {
            let is_str = it.priority == "strength";
            let (t_str, w_str, ex_str): (&str, &str, &str) = if is_str {
                match it.key.as_str() {
                    "pitch" => (coach_str(9, li, 0), coach_str(9, li, 1), coach_str(9, li, 2)),
                    "vtl" => (coach_str(10, li, 0), coach_str(10, li, 1), coach_str(10, li, 2)),
                    "vowel" => {
                        let cf1 = if r.f1_open_median > 0.0 { format!("{:.0} Hz", r.f1_open_median) } else { "--".into() };
                        let cf2 = if r.f2_p75 > 0.0 { format!("{:.0} Hz", r.f2_p75) } else { "--".into() };
                        it.current_vs_target = format!("F1 {cf1} · F2-P75 {cf2}");
                        (coach_extra_str(9, li, 0), coach_extra_str(9, li, 1), coach_extra_str(9, li, 2))
                    }
                    "glottal" => (coach_extra_str(10, li, 0), coach_extra_str(10, li, 1), coach_extra_str(10, li, 2)),
                    "sibilant" => (coach_extra_str(11, li, 0), coach_extra_str(11, li, 1), coach_extra_str(11, li, 2)),
                    _ => (coach_str(11, li, 0), coach_str(11, li, 1), coach_str(11, li, 2)),
                }
            } else {
                match it.key.as_str() {
                    "pitch" => {
                        if is_f && f_pitch_high {
                            it.current_vs_target = format!(
                                "{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  185–235 Hz",
                                r.f0_median, r.f0_p10
                            );
                            (nb_dir_str(4, li, 0), nb_dir_str(4, li, 1), nb_dir_str(4, li, 2))
                        } else if is_f && f_floor_only {
                            it.current_vs_target = format!(
                                "{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  P10 ≥ 165 Hz (E3)",
                                r.f0_median, r.f0_p10
                            );
                            (coach_extra_str(12, li, 0), coach_extra_str(12, li, 1), coach_extra_str(12, li, 2))
                        } else if is_nb && nb_pitch_dir > 0 {
                            it.current_vs_target = format!(
                                "{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  145–175 Hz",
                                r.f0_median, r.f0_p10
                            );
                            (nb_dir_str(0, li, 0), nb_dir_str(0, li, 1), nb_dir_str(0, li, 2))
                        } else {
                            let sl = if is_f { 0 } else if is_m { 3 } else { 6 };
                            let tgt = if is_f {
                                "185–230 Hz (≥165 Hz)"
                            } else if is_m {
                                "100–132 Hz (90–115 Hz)"
                            } else {
                                "145–175 Hz"
                            };
                            it.current_vs_target = format!(
                                "{:.0} Hz ({f0_note}) · P10 {:.0} Hz ({p10_note})  →  {tgt}",
                                r.f0_median, r.f0_p10
                            );
                            (coach_str(sl, li, 0), coach_str(sl, li, 1), coach_str(sl, li, 2))
                        }
                    }
                    "vtl" => {
                        let cvtl = if r.vtl_cm > 0.0 { format!("{:.2} cm", r.vtl_cm) } else { "--".into() };
                        let cf3 = if r.f3_median > 0.0 { format!("{:.0} Hz", r.f3_median) } else { "--".into() };
                        let tgt = if is_f {
                            "14.3–15.2 cm · ≥2850 Hz"
                        } else if is_m {
                            "16.8–17.8 cm · ≤2550 Hz"
                        } else {
                            "15.3–16.3 cm · 2600–2780 Hz"
                        };
                        it.current_vs_target = format!("VTL {cvtl} · F3 {cf3}  →  {tgt}");
                        if is_nb && nb_vtl_dir > 0 {
                            (nb_dir_str(1, li, 0), nb_dir_str(1, li, 1), nb_dir_str(1, li, 2))
                        } else {
                            let sl = if is_f { 1 } else if is_m { 4 } else { 7 };
                            (coach_str(sl, li, 0), coach_str(sl, li, 1), coach_str(sl, li, 2))
                        }
                    }
                    "vowel" => {
                        let cf1 = if r.f1_open_median > 0.0 { format!("{:.0} Hz", r.f1_open_median) } else { "--".into() };
                        let cf2 = if r.f2_p75 > 0.0 { format!("{:.0} Hz", r.f2_p75) } else { "--".into() };
                        let tgt = if is_f {
                            "F1 ≥660 · F2 ≥1760 Hz"
                        } else if is_m {
                            "F1 ≤630 · F2 ≤1580 Hz"
                        } else {
                            "F1 620–680 · F2 1550–1700 Hz"
                        };
                        it.current_vs_target = format!("F1 {cf1} · F2 {cf2}  →  {tgt}");
                        if is_nb && nb_vw_dir > 0 {
                            (nb_dir_str(2, li, 0), nb_dir_str(2, li, 1), nb_dir_str(2, li, 2))
                        } else {
                            let sl = if is_f { 2 } else if is_m { 5 } else { 8 };
                            (coach_str(sl, li, 0), coach_str(sl, li, 1), coach_str(sl, li, 2))
                        }
                    }
                    "glottal" => {
                        let chh = if r.has_h1_h2 {
                            format!("{} dB", fmt_signed_1(r.h1_h2_median_db))
                        } else {
                            "--".into()
                        };
                        if is_m {
                            if m_fry_only {
                                it.current_vs_target = format!("Fry {:.1}% (H1–H2 {chh})  →  Fry <12%", r.vocal_fry_pct);
                            } else {
                                it.current_vs_target = format!("H1–H2 {chh}  →  -1.5 .. +2.5 dB");
                            }
                        } else if is_f && f_fry_only {
                            if r.scores.has_prob[3] {
                                it.current_vs_target = format!("Fry {:.1}% (H1–H2 {chh})  →  Fry <3%", r.vocal_fry_pct);
                            } else {
                                it.current_vs_target = format!("Fry {:.1}%  →  Fry <3%", r.vocal_fry_pct);
                            }
                        } else if !r.has_h1_h2 {
                            let ftgt = if is_f { "Fry <3%" } else { "Fry <4%" };
                            it.current_vs_target = format!("Fry {:.1}%  →  {ftgt}", r.vocal_fry_pct);
                        } else {
                            let tgt = if is_f { "+3 .. +7 dB · Fry <3%" } else { "+1.5 .. +4.5 dB · Fry <4%" };
                            it.current_vs_target = format!("H1–H2 {chh} · Fry {:.1}%  →  {tgt}", r.vocal_fry_pct);
                        }
                        if is_m && m_fry_only {
                            (coach_dir2_str(0, li, 0), coach_dir2_str(0, li, 1), coach_dir2_str(0, li, 2))
                        } else if is_f && f_fry_only {
                            (coach_dir2_str(1, li, 0), coach_dir2_str(1, li, 1), coach_dir2_str(1, li, 2))
                        } else if is_nb && nb_gl_dir == NbGlottalDir::TooAiry {
                            (nb_dir_str(3, li, 0), nb_dir_str(3, li, 1), nb_dir_str(3, li, 2))
                        } else if is_nb && matches!(nb_gl_dir, NbGlottalDir::AiryAndFry | NbGlottalDir::HeavyOrFry) {
                            (coach_extra_str(6, li, 0), coach_extra_str(6, li, 1), coach_extra_str(6, li, 2))
                        } else {
                            let esl = if is_f { 0 } else if is_m { 3 } else { 6 };
                            (coach_extra_str(esl, li, 0), coach_extra_str(esl, li, 1), coach_extra_str(esl, li, 2))
                        }
                    }
                    "sibilant" => {
                        let tgt = if is_f {
                            "7,200–8,400 Hz"
                        } else if is_m {
                            "5,000–6,200 Hz"
                        } else {
                            "6,000–7,100 Hz"
                        };
                        it.current_vs_target = format!("/s/ {:.0} Hz  →  {tgt}", r.sibilant_cog_hz);
                        if is_nb && nb_sib_dir < 0 {
                            (coach_dir2_str(2, li, 0), coach_dir2_str(2, li, 1), coach_dir2_str(2, li, 2))
                        } else if is_nb && nb_sib_dir > 0 {
                            (coach_dir2_str(3, li, 0), coach_dir2_str(3, li, 1), coach_dir2_str(3, li, 2))
                        } else {
                            let esl = if is_f { 1 } else if is_m { 4 } else { 7 };
                            (coach_extra_str(esl, li, 0), coach_extra_str(esl, li, 1), coach_extra_str(esl, li, 2))
                        }
                    }
                    "prosody" => {
                        let tgt = if is_f {
                            "±2.2–3.8 st"
                        } else if is_m {
                            "±1.3–2.5 st"
                        } else {
                            "±1.8–2.8 st"
                        };
                        it.current_vs_target = format!("±{:.1} st  →  {tgt}", r.f0_std_st);
                        if is_nb && nb_pros_dir < 0 {
                            (coach_dir2_str(4, li, 0), coach_dir2_str(4, li, 1), coach_dir2_str(4, li, 2))
                        } else if is_nb && nb_pros_dir > 0 {
                            (coach_dir2_str(5, li, 0), coach_dir2_str(5, li, 1), coach_dir2_str(5, li, 2))
                        } else {
                            let esl = if is_f { 2 } else if is_m { 5 } else { 8 };
                            (coach_extra_str(esl, li, 0), coach_extra_str(esl, li, 1), coach_extra_str(esl, li, 2))
                        }
                    }
                    _ => ("", "", ""),
                }
            };
            if !t_str.is_empty() {
                it.title = t_str.to_string();
            }
            if !w_str.is_empty() {
                it.what_to_do = w_str.to_string();
            }
            it.exercise_title = ui_str(li, U_DRILL_LBL).to_string();
            if !ex_str.is_empty() {
                it.exercise_steps = ex_str.to_string();
            }
        }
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

pub fn build_pillar_text(r_in: &VgaResult, idx: usize, lang: &str, expl_mode: &str) -> PillarText {
    if idx >= 5 {
        return PillarText::default();
    }
    let s = scrub_scalars(r_in);
    build_pillar_text_inner(&s, idx, lang, expl_mode)
}

fn build_pillar_text_inner(
    r: &ScrubbedScalars,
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
    let s = scrub_scalars(r_in);
    build_beginner_summary_inner(&s, lang)
}

fn build_beginner_summary_inner(r: &ScrubbedScalars, lang: &str) -> String {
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
    let r = &scrub_scalars(r_in);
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

    // Warnings
    sb.push_str("  \"warnings\": [");
    let mut first_w = true;
    if r.clipped_pct > 0.5 {
        push_json_str(&mut sb, warn_str(0, li));
        first_w = false;
    }
    if r.snr_db < 10.0 {
        if !first_w {
            sb.push_str(", ");
        }
        push_json_str(&mut sb, warn_str(1, li));
        first_w = false;
    }
    if r.has_bimodal {
        let msg = fmt_c_template(
            warn_str(2, li),
            &[
                FmtArg::Float(fin(r.bimodal_d)),
                FmtArg::Float(fin(r.bimodal_pct1)),
                FmtArg::Float(fin(r.bimodal_hz1)),
                FmtArg::Float(fin(r.bimodal_pct2)),
                FmtArg::Float(fin(r.bimodal_hz2)),
            ],
        );
        if !first_w {
            sb.push_str(", ");
        }
        push_json_str(&mut sb, &msg);
    }
    sb.push_str("],\n");

    // Diagnostics
    sb.push_str("  \"diagnostics\": [");
    let mut first_d = true;
    let mut push_diag = |sb: &mut String, s: &str| {
        if !first_d {
            sb.push_str(", ");
        }
        push_json_str(sb, s);
        first_d = false;
    };
    if r.scores.has_prob[1] && (r.scores.probs[0] - r.scores.probs[1]).abs() >= 0.45 {
        let msg = fmt_c_template(
            diag_str(0, li),
            &[
                FmtArg::Float(fin(r.scores.probs[0] * 100.0)),
                FmtArg::Float(fin(r.scores.probs[1] * 100.0)),
            ],
        );
        push_diag(&mut sb, &msg);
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
        push_diag(&mut sb, diag_str(d_slot, li));
    } else if r.scores.has_prob[1] && r.scores.probs[0] >= 0.75 && r.scores.probs[1] >= 0.75 {
        let has_soft = r.scores.has_prob[3] && r.scores.probs[3] >= 0.60;
        push_diag(&mut sb, diag_str(if has_soft { 5 } else { 6 }, li));
    } else if r.scores.has_prob[1] && r.scores.probs[0] <= 0.25 && r.scores.probs[1] <= 0.25 {
        let has_soft = r.scores.has_prob[3] && r.scores.probs[3] <= 0.40;
        push_diag(
            &mut sb,
            if has_soft {
                diag_str(7, li)
            } else {
                diag_male_basic(li)
            },
        );
    }
    if r.octave_corrections_count > 0 {
        let msg = fmt_c_template(
            diag_str(8, li),
            &[FmtArg::Int(r.octave_corrections_count as i64)],
        );
        push_diag(&mut sb, &msg);
    }
    if r.noise_reduced {
        push_diag(&mut sb, diag_noise_reduced(li));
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

pub fn sanitize_md_inline(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for ch in src.chars() {
        match ch {
            '`' | '|' => out.push('_'),
            '\r' | '\n' | '\u{0085}' | '\u{2028}' | '\u{2029}' => out.push(' '),
            '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => {}
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn scrub_scalars(src: &VgaResult) -> ScrubbedScalars {
    let scrub_pos = |v: f64, dec: u32| -> f64 {
        if v.is_finite() && v > 0.0 && v <= 1e12 {
            fin_round(v, dec)
        } else {
            -1.0
        }
    };
    let (has_h1_h2, h1_h2_median_db, h1_h2_mean_db) = if !src.h1_h2_median_db.is_finite()
        || !src.h1_h2_mean_db.is_finite()
        || src.h1_h2_median_db.abs() > 1e12
        || src.h1_h2_mean_db.abs() > 1e12
    {
        (false, 0.0, 0.0)
    } else {
        (
            src.has_h1_h2,
            fin_round(src.h1_h2_median_db, 2),
            fin_round(src.h1_h2_mean_db, 2),
        )
    };
    let (has_h1_a3, h1_a3_median_db) =
        if !src.h1_a3_median_db.is_finite() || src.h1_a3_median_db.abs() > 1e12 {
            (false, 0.0)
        } else {
            (src.has_h1_a3, fin_round(src.h1_a3_median_db, 2))
        };
    let hnr_median_db = if !src.hnr_median_db.is_finite() || src.hnr_median_db.abs() > 1e12 {
        -100.0
    } else {
        fin_round(src.hnr_median_db, 1)
    };
    let (sibilant_cog_hz, sibilant_peak_hz) = if !src.sibilant_cog_hz.is_finite()
        || !src.sibilant_peak_hz.is_finite()
        || src.sibilant_cog_hz <= 0.0
        || src.sibilant_cog_hz > 1e12
        || src.sibilant_peak_hz > 1e12
    {
        (-1.0, -1.0)
    } else {
        (
            fin_round(src.sibilant_cog_hz, 0),
            fin_round(src.sibilant_peak_hz, 0).max(0.0),
        )
    };
    let mut scores = src.scores.clone();
    for i in 0..5 {
        if !scores.probs[i].is_finite() {
            scores.has_prob[i] = false;
            scores.probs[i] = 0.5;
        } else {
            scores.probs[i] = scores.probs[i].clamp(0.0, 1.0);
        }
        scores.norm_weights[i] = fin(scores.norm_weights[i]).clamp(0.0, 1.0);
    }
    ScrubbedScalars {
        total_duration_s: fin_round(src.total_duration_s, 2).max(0.0),
        analyzed_duration_s: fin_round(src.analyzed_duration_s, 2).max(0.0),
        orig_sr: src.orig_sr,
        orig_ch: src.orig_ch,
        bit_rate: src.bit_rate,
        orig_peak_dbfs: fin_round(src.orig_peak_dbfs, 1),
        orig_rms_dbfs: fin_round(src.orig_rms_dbfs, 1),
        clipped_pct: fin_round(src.clipped_pct, 3).max(0.0),
        snr_db: fin_round(src.snr_db, 1),
        effective_bandwidth_hz: src.effective_bandwidth_hz,
        gain_applied_db: fin_round(src.gain_applied_db, 1),
        noise_reduced: src.noise_reduced,
        scores,
        female_pct: fin_round(src.female_pct, 1).clamp(0.0, 100.0),
        male_pct: fin_round(src.male_pct, 1).clamp(0.0, 100.0),
        voiced_frames_total: src.voiced_frames_total,
        modal_voiced_frames: src.modal_voiced_frames,
        clean_vowel_frames: src.clean_vowel_frames,
        voiced_duration_s: fin_round(src.voiced_duration_s, 2).max(0.0),
        vocal_fry_pct: fin_round(src.vocal_fry_pct, 1).clamp(0.0, 100.0),
        octave_corrections_count: src.octave_corrections_count,
        has_bimodal: src.has_bimodal,
        bimodal_d: fin_round(src.bimodal_d, 2).max(0.0),
        bimodal_pct1: fin_round(src.bimodal_pct1, 0).clamp(0.0, 100.0),
        bimodal_hz1: fin_round(src.bimodal_hz1, 0).max(0.0),
        bimodal_pct2: fin_round(src.bimodal_pct2, 0).clamp(0.0, 100.0),
        bimodal_hz2: fin_round(src.bimodal_hz2, 0).max(0.0),
        f0_median: fin_round(src.f0_median, 1).max(0.0),
        f0_mean: fin_round(src.f0_mean, 1).max(0.0),
        f0_std_hz: fin_round(src.f0_std_hz, 1).max(0.0),
        f0_std_st: fin_round(src.f0_std_st, 2).max(0.0),
        f0_p10: fin_round(src.f0_p10, 1).max(0.0),
        f0_p25: fin_round(src.f0_p25, 1).max(0.0),
        f0_p75: fin_round(src.f0_p75, 1).max(0.0),
        f0_p90: fin_round(src.f0_p90, 1).max(0.0),
        f0_min: fin_round(src.f0_min, 1).max(0.0),
        f0_max: fin_round(src.f0_max, 1).max(0.0),
        jitter_local_pct: fin_round(src.jitter_local_pct, 2).max(0.0),
        shimmer_local_pct: fin_round(src.shimmer_local_pct, 2).max(0.0),
        f1_median: scrub_pos(src.f1_median, 1),
        f2_median: scrub_pos(src.f2_median, 1),
        f3_median: scrub_pos(src.f3_median, 1),
        f4_median: scrub_pos(src.f4_median, 1),
        delta_f_hz: scrub_pos(src.delta_f_hz, 1),
        vtl_cm: scrub_pos(src.vtl_cm, 2),
        f1_open_median: scrub_pos(src.f1_open_median, 1),
        f2_front_median: scrub_pos(src.f2_front_median, 1),
        f2_p75: scrub_pos(src.f2_p75, 1),
        has_h1_h2,
        has_h1_a3,
        h1_h2_median_db,
        h1_h2_mean_db,
        h1_a3_median_db,
        hnr_median_db,
        sibilant_frames: src.sibilant_frames,
        sibilant_cog_hz,
        sibilant_peak_hz,
    }
}

pub fn format_markdown_dated(
    r_in: &VgaResult,
    lang: &str,
    expl_mode: &str,
    proc_ms: f64,
    date_str: &str,
) -> String {
    let s = scrub_scalars(r_in);
    format_markdown_dated_inner(&s, r_in, lang, expl_mode, proc_ms, date_str)
}

fn format_markdown_dated_inner(
    r: &ScrubbedScalars,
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
    let r = scrub_scalars(r_in);
    let mut sb = format_markdown_dated_inner(&r, r_in, lang, expl_mode, proc_ms, date_str);
    let li = lang_idx(lang);

    if !identity.is_empty() {
        let items = build_coaching_inner(&r, identity, lang, 6);
        if !items.is_empty() {
            let goal_hdr = match identity {
                "female" => ui_str(li, U_GOAL_F),
                "male" => ui_str(li, U_GOAL_M),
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
