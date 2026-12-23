#ifndef VGA_COACHING_H
#define VGA_COACHING_H

#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "vga_dsp.h"
#include "vga_i18n.h"

typedef struct {
    char key[24];
    char priority[16]; /* "high" | "medium" | "strength" */
    char title[192];
    char current_vs_target[256];
    char what_to_do[512];
    char exercise_title[160];
    char exercise_steps[640];
    int suggested_prompt_idx;
} VgaCoachItem;

static void vga_hz_to_note(double hz, char *out, int cap) {
    if (!out || cap <= 0) return;
    if (!isfinite(hz) || hz <= 16.0 || hz > 25000.0) {
        snprintf(out, (size_t)cap, "--");
        return;
    }
    static const char *notes[12] = {"C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"};
    double midi_f = 69.0 + 12.0 * log2(hz / 440.0);
    int midi = (int)round(midi_f);
    int note_idx = midi % 12;
    if (note_idx < 0) note_idx += 12;
    int octave = (midi / 12) - 1;
    snprintf(out, (size_t)cap, "%s%d", notes[note_idx], octave);
}

static const char *vga_tr_verdict(const char *code, const char *lang) {
    int li = vga_lang_idx(lang);
    if (!code) return VGA_VERDICT_TBL[4][li];
    if (strcmp(code, "v_likely_f") == 0) return VGA_VERDICT_TBL[0][li];
    if (strcmp(code, "v_leaning_f") == 0) return VGA_VERDICT_TBL[1][li];
    if (strcmp(code, "v_likely_m") == 0) return VGA_VERDICT_TBL[2][li];
    if (strcmp(code, "v_leaning_m") == 0) return VGA_VERDICT_TBL[3][li];
    return VGA_VERDICT_TBL[4][li];
}

static const char *vga_tr_conf(const char *code, const char *lang) {
    int li = vga_lang_idx(lang);
    if (!code) return VGA_CONF_TBL[2][li];
    if (strcmp(code, "c_high") == 0) return VGA_CONF_TBL[0][li];
    if (strcmp(code, "c_mod") == 0) return VGA_CONF_TBL[1][li];
    return VGA_CONF_TBL[2][li];
}

/* Strictly identity-gated personalized coaching generator.
   Returns 0 when identity is NULL, "", or not "female"/"male"/"nonbinary". */
static int vga_build_coaching(
    const VgaResult *r, const char *identity, const char *lang,
    VgaCoachItem *out_items, int max_items
) {
    if (!r || !identity || !out_items || max_items <= 0) return 0;
    int is_f = (strcmp(identity, "female") == 0);
    int is_m = (strcmp(identity, "male") == 0);
    int is_nb = (strcmp(identity, "nonbinary") == 0);
    if (!is_f && !is_m && !is_nb) return 0;

    int li = vga_lang_idx(lang);
    int de = (li == 1);
    char f0_note[16], p10_note[16];
    vga_hz_to_note(r->f0_median, f0_note, sizeof(f0_note));
    vga_hz_to_note(r->f0_p10, p10_note, sizeof(p10_note));

    VgaCoachItem *raw = (VgaCoachItem *)calloc(6, sizeof(VgaCoachItem));
    if (!raw) return 0;
    int n = 0;
    int f_pitch_high = 0, f_floor_only = 0, f_fry_only = 0, m_fry_only = 0;
    int nb_pitch_dir = 0, nb_vtl_dir = 0, nb_vw_dir = 0, nb_gl_dir = 0, nb_sib_dir = 0, nb_pros_dir = 0;

    if (is_f) {
        /* 1. Pitch */
        VgaCoachItem *it = &raw[n++];
        memset(it, 0, sizeof(*it));
        snprintf(it->key, sizeof(it->key), "pitch");
        if (r->f0_median < 175.0) {
            snprintf(it->priority, sizeof(it->priority), "%s", r->f0_median < 165.0 ? "high" : "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe & Satzenden anheben" : "Raise Base Speaking Pitch & Sentence Floors");
            if (de) {
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         "Aktuell: %.0f Hz (%s), Tiefpunkt P10: %.0f Hz (%s)  ->  Ziel: 185-230 Hz (F#3-A#3), Tiefpunkt >= 165 Hz (E3)",
                         r->f0_median, f0_note, r->f0_p10, p10_note);
                snprintf(it->what_to_do, sizeof(it->what_to_do),
                         "Hebe deine normale Sprechmelodie leicht an und halte das Satzende stabil über E3 (~165 Hz), statt die Stimme am Ende fallen zu lassen.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "Summ-Treppchen (E3 -> G3 -> A3)");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps),
                         "1. Summe sanft ein 'Mmm' auf G3 (~196 Hz), ohne Druck im Hals.\n2. Gehe direkt über in 'Mmm-Hallo, wie geht es dir heute?' und bleibe auf 'heute' leicht oben.\n3. Wiederhole 5x entspannt, ohne ins gepresste Falsett zu kippen.");
            } else {
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         "Current: %.0f Hz (%s), Floor P10: %.0f Hz (%s)  ->  Target: 185-230 Hz (F#3-A#3), Floor >= 165 Hz (E3)",
                         r->f0_median, f0_note, r->f0_p10, p10_note);
                snprintf(it->what_to_do, sizeof(it->what_to_do),
                         "Lift your conversational pitch center toward F#3-A#3 (~185-230 Hz) and keep the ends of sentences supported above E3 (~165 Hz) rather than letting them drop.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "Humming Pitch Staircase (E3 -> G3 -> A3)");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps),
                         "1. Gently hum 'Mmm' around G3 (~196 Hz) with zero throat tension.\n2. Glide smoothly into 'Mmm-Hi, how are you doing today?' while keeping the word 'today' buoyed near A3.\n3. Repeat 5 times softly in Live Mode while watching the Pitch trace stay inside the pink band.");
            }
            it->suggested_prompt_idx = 2;
        } else if (r->f0_p10 < 152.0 &&
                   !(r->f0_median >= 182.0 && r->f0_p25 >= 172.0 && r->vocal_fry_pct > 5.0 && r->f0_p10 >= 140.0)) {
            f_floor_only = 1;
            snprintf(it->priority, sizeof(it->priority), "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Satzenden stabil über E3 halten" : "Stabilize Sentence-End Pitch Floors");
            if (de) {
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         "Mittel %.0f Hz (%s) · Tiefpunkt P10: %.0f Hz (%s)  ->  Ziel P10 >= 165 Hz (E3)",
                         r->f0_median, f0_note, r->f0_p10, p10_note);
                snprintf(it->what_to_do, sizeof(it->what_to_do),
                         "Deine durchschnittliche Tonhöhe passt bereits, aber einzelne Satzenden fallen deutlich ab. Stütze die letzten Silben leicht über E3 (~165 Hz).");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "Satzende-Anker (G3 -> E3)");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps),
                         "1. Lies lockere Alltagssätze und achte besonders auf die letzten zwei Wörter.\n2. Halte das Satzende leicht schwebend über E3 (~165 Hz), statt abrupt abzusacken.");
            } else {
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         "Median %.0f Hz (%s), Floor P10: %.0f Hz (%s)  ->  Target Floor >= 165 Hz (E3)",
                         r->f0_median, f0_note, r->f0_p10, p10_note);
                snprintf(it->what_to_do, sizeof(it->what_to_do),
                         "Your average speaking pitch is already on target, while occasional phrase endings dip low. Keep final syllables supported gently above E3 (~165 Hz).");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "Buoyed Phrase-Ending Anchor");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps),
                         "1. Read everyday sentences naturally while monitoring the final two words of each phrase.\n2. Keep the closing syllable floating near E3-G3 (~165-195 Hz) instead of dropping abruptly.");
            }
            it->suggested_prompt_idx = 2;
        } else if (r->f0_median > 280.0) {
            f_pitch_high = 1;
            snprintf(it->priority, sizeof(it->priority), "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe etwas entspannter und natürlicher führen" : "Relax Excessively High Pitch Strain");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: %.0f Hz (%s), Tiefpunkt P10: %.0f Hz (%s)  ->  Ziel: 185-235 Hz (F#3-A#3)"
                        : "Current: %.0f Hz (%s), Floor P10: %.0f Hz (%s)  ->  Target: 185-235 Hz (F#3-A#3)",
                     r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Sehr hohe Lagen über ~280 Hz klingen oft angestrengt. Lasse den Grundton locker auf 195-235 Hz sinken und forme Weiblichkeit über helle Resonanz statt reiner Tonhöhe."
                        : "Pushing base speaking pitch above ~280 Hz often sounds strained or thin. Let your resting pitch settle calmly into 195-235 Hz and let resonance carry feminine brightness.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Entspanntes Herabsummen (A#3)" : "Relaxed Settling Hum (A#3)");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "1. Seufze weich auf 'Mmm' nach unten in den Bereich 200-225 Hz (G3-A3).\n2. Sprich daraus kurze Sätze mit hellem Mundklang ohne Druck im Hals."
                        : "1. Softly sigh 'Mmm' down into the comfortable 200-225 Hz (G3-A3) band.\n2. Speak casual phrases from that easy height while keeping bright mouth resonance.");
            it->suggested_prompt_idx = 2;
        } else {
            snprintf(it->priority, sizeof(it->priority), "strength");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe liegt optimal im weiblichen Bereich" : "Base Speaking Pitch Is Already On Target");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "%.0f Hz (%s), P10: %.0f Hz (%s)", r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Deine Grundtonhöhe liegt bereits genau im weiblichen Zielbereich — hier musst du nicht künstlich höher drücken."
                        : "Your baseline pitch and sentence floors already sit comfortably inside the typical female range—focus your energy on resonance rather than pushing pitch higher.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Tonhöhe stabil halten" : "Pitch Anchoring Check");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Halte beim Vorlesen diese entspannte Lage bei (~185-235 Hz), statt dich zu verkrampfen."
                        : "Maintain this relaxed pitch comfort zone (~185-235 Hz) during normal conversation without extra laryngeal strain.");
            it->suggested_prompt_idx = 1;
        }

        /* 2. Resonance VTL / F3 */
        if (r->scores.has_prob[1] && (r->vtl_cm > 0.0 || r->f3_median > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vtl");
            char cvtl[32], cf3[32];
            if (r->vtl_cm > 0.0) snprintf(cvtl, sizeof(cvtl), "%.2f cm", r->vtl_cm); else snprintf(cvtl, sizeof(cvtl), "--");
            if (r->f3_median > 0.0) snprintf(cf3, sizeof(cf3), "%.0f Hz", r->f3_median); else snprintf(cf3, sizeof(cf3), "--");
            int vtl_adj = (r->effective_bandwidth_hz >= 5000 && r->vtl_cm > 0.0)
                ? (r->scores.probs[1] < 0.65)
                : (r->f3_median > 0.0 && r->f3_median < 2760.0);
            if (vtl_adj) {
                snprintf(it->priority, sizeof(it->priority), "%s",
                         ((r->scores.probs[1] < 0.35) || (r->vtl_cm > 16.2) || (r->f3_median > 0.0 && r->f3_median < 2660.0)) ? "high" : "medium");
                snprintf(it->title, sizeof(it->title), "%s",
                         de ? "Stimmtrakt-Resonanz aufhellen (Kopf-/Mundklang statt Brust)" : "Brighten Throat & Mouth Resonance (Smaller Space)");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: VTL %s, F3 %s  ->  Ziel: VTL 14.3-15.2 cm, F3 >= 2850 Hz"
                            : "Current: VTL %s, F3 %s  ->  Target: VTL 14.3-15.2 cm, F3 >= 2850 Hz",
                         cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Die Resonanz entscheidet stärker als die reine Tonhöhe: Verkleinere den hinteren Rachenraum sanft (Kehlkopf minimal anheben), damit der Klang heller und weniger hohl/brustig wirkt."
                            : "Resonance shapes gender perception even more than pitch: gently brighten your vocal tract by slightly raising the larynx and narrowing the back of the throat so the sound rings forward instead of hollow/chesty.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s",
                         de ? "Kleiner-Hund-Hecheln -> Geflüstertes 'Hiii'" : "Small Dog Pant -> Whispered 'Hee' Slide");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Hechel ganz leise wie ein kleiner Welpe (schnell, leicht, hoch im Hals) und spüre, wie der Kehlkopf leicht hochgleitet.\n2. Halte diese Position für ein helles, flüsterndes 'Hiii' und gib erst dann ganz sanft Stimme dazu.\n3. Sprich aus diesem hellen 'Hiii'-Gefühl kurze Sätze mit 'i' und 'e'."
                            : "1. Gently pant like a tiny puppy ('heh-heh-heh') to feel your larynx float upward effortlessly.\n2. Hold that bright, small-space posture on a whispered 'Hee', then add a soft voiced tone without letting the throat drop.\n3. Carry that bright forward sensation directly into words like 'easy', 'see', and 'yes'.");
                it->suggested_prompt_idx = 3;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Stimmtrakt-Resonanz ist bereits hell & klar" : "Vocal Tract Resonance Is Bright & Feminine");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "VTL: %s, F3: %s", cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine oberen Formanten und Stimmtrakt-Länge passen bereits sehr gut zum weiblichen Resonanzprofil."
                            : "Your upper formants and vocal tract resonance already align naturally with typical female brightness.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Resonanz-Konstanz" : "Resonance Consistency");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Achte lediglich darauf, auch bei langen Sätzen am Ende hell im Mundraum zu bleiben."
                            : "Simply keep this bright forward ring steady even when tired or at the end of longer sentences.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 3. Vowels F1 / F2 */
        if (r->scores.has_prob[2] && (r->f1_open_median > 0.0 || r->f2_p75 > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vowel");
            char cf1[24], cf2[24];
            if (r->f1_open_median > 0.0) snprintf(cf1, sizeof(cf1), "%.0f Hz", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
            if (r->f2_p75 > 0.0) snprintf(cf2, sizeof(cf2), "%.0f Hz", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
            if (r->scores.probs[2] < 0.60) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s",
                         de ? "Zungenlage nach vorne bringen & leicht lächelnd sprechen" : "Bring Tongue Forward & Brighten Open Vowels (F1/F2)");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: F1-Offen %s, F2-P75 %s  ->  Ziel: F1 >= 660 Hz, F2 >= 1760 Hz"
                            : "Current: Open F1 %s, F2 P75 %s  ->  Target: F1 >= 660 Hz, F2 >= 1760 Hz",
                         cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Vokale klingen dunkler, wenn die Zunge weit hinten liegt. Halte den Zungenrücken leicht weiter vorne Richtung Gaumen und sprich mit einem entspannten Mini-Lächeln."
                            : "Dark back-of-the-mouth vowels lower F2. Keep your tongue body slightly higher and further forward near the roof of the mouth, paired with a subtle relaxed half-smile on open vowels.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "'Nii-Naa'-Zungensitz & Mini-Lächeln" : "'Nee-Nah' Forward Tongue Arch");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Sprich 'Niii-Naaa-Niii' und spüre bei 'Niii', wie die Zunge hoch vorne am harten Gaumen liegt.\n2. Behalte diesen vorderen Zungensitz bei, während du auf 'Naaa' den Mund locker öffnest."
                            : "1. Say 'Nee-Nah-Nee' slowly, feeling how high and forward your tongue sits on 'Nee'.\n2. Keep that forward tongue anchor as you open cleanly into 'Nah' with slightly spread, relaxed lips.");
                it->suggested_prompt_idx = 3;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Helle, offene Vokal-Artikulation" : "Bright, Forward Vowel Placement");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), de ? "F1-Offen: %s, F2-P75: %s" : "Open F1: %s, F2-P75: %s", cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Vokale nutzen den vorderen Mundraum bereits sehr klar und hell."
                            : "Your vowels already sit cleanly forward with clear, bright F1/F2 scaling.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Vokal-Erhalt" : "Vowel Clarity Check");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Beibehalten: Lockere Lippen und klare Vokale unterstützen deine Stimmwirkung optimal."
                            : "Keep up your crisp, unmuffled vowel articulation across casual speech.");
                it->suggested_prompt_idx = 2;
            }
        }

        /* 4. Glottal H1-H2 & Vocal Fry */
        if (r->scores.has_prob[3] || r->vocal_fry_pct > 5.0) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "glottal");
            char chh[24];
            if (r->has_h1_h2) snprintf(chh, sizeof(chh), "%+.1f dB", r->h1_h2_median_db); else snprintf(chh, sizeof(chh), "--");
            int heavy_closure = (r->scores.has_prob[3] && r->h1_h2_median_db < 3.0);
            int high_fry = (r->vocal_fry_pct > 5.0);
            if (heavy_closure || high_fry) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                if (high_fry && !heavy_closure) {
                    f_fry_only = 1;
                    snprintf(it->title, sizeof(it->title), "%s",
                             de ? "Knarrstimme (Vocal Fry) am Satzende reduzieren" : "Reduce Vocal Fry & Support Phrase Endings");
                    if (r->scores.has_prob[3]) {
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 de ? "Aktuell: Vocal Fry %.1f%% (H1-H2 %s)  ->  Ziel: Fry < 3%%"
                                    : "Current: Vocal Fry %.1f%% (H1-H2 %s)  ->  Target: Fry < 3%%",
                                 r->vocal_fry_pct, chh);
                    } else {
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 de ? "Aktuell: Vocal Fry %.1f%%  ->  Ziel: Fry < 3%%"
                                    : "Current: Vocal Fry %.1f%%  ->  Target: Fry < 3%%",
                                 r->vocal_fry_pct);
                    }
                    snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                             de ? "Dein Stimmschluss ist insgesamt angenehm weich, aber am Satzende fällt der Luftstrom manchmal ins Knarren (Vocal Fry). Halte bis zur letzten Silbe ruhigen Atemfluss."
                                : "Your modal fold closure is already fairly gentle, but airflow drops into creaky vocal fry near phrase endings. Keep steady, easy breath flowing through final words.");
                } else {
                    snprintf(it->title, sizeof(it->title), "%s",
                             de ? "Stimmansatz weicher machen & Knarrstimme (Vocal Fry) reduzieren" : "Soften Vocal Fold Closure & Reduce Vocal Fry");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                             de ? "Aktuell: H1-H2 %s, Vocal Fry %.1f%%  ->  Ziel: H1-H2 +3 bis +7 dB, Fry < 3%%"
                                : "Current: H1-H2 %s, Vocal Fry %.1f%%  ->  Target: H1-H2 +3 to +7 dB, Fry < 3%%",
                             chh, r->vocal_fry_pct);
                    snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                             de ? "Ein zu fester/knarrender Stimmlippenschluss wirkt schwerer und tiefer. Lasse minimal mehr weichen Atemfluss zu, besonders zu Beginn und am Ende von Sätzen."
                                : "Heavy glottal weight or creaky vocal fry lowers perceived femininity. Allow a gentle, slightly softer airflow at phrase starts and endings.");
                }
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Weicher 'Haa'-Ansatz" : "Gentle 'Haa' Airy Onset");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Seufze leise 'Haaa...' auf einem angenehmen Ton (~210 Hz), weich und ohne Knacken.\n2. Verbinde diesen weichen 'H'-Anflug mit normalen Wörtern ('Hallo', 'Heute', 'Haben')."
                            : "1. Sigh a soft, effortless 'Haaa...' around 210 Hz with zero throat click or creak.\n2. Carry that gentle 'H' airflow into voiced words ('Hello', 'How', 'Happy') without letting airflow stall.");
                it->suggested_prompt_idx = 2;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Weicher, angenehmer Stimmlippenschluss" : "Soft, Feminine Glottal Closure");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "H1-H2: %s, Vocal Fry: %.1f%%", chh, r->vocal_fry_pct);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Stimme klingt weich und sauber ohne störendes Knarren (Vocal Fry)."
                            : "Your vocal fold closure is naturally gentle and clear, with minimal creak.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Atemfluss-Balance" : "Steady Airflow Check");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Behalte diesen ruhigen, entspannten Atemfluss bei."
                            : "Continue supporting phrases with easy, steady breath rather than pushing volume.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 5. Sibilants */
        if (r->scores.has_prob[4] && r->sibilant_cog_hz > 0.0) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "sibilant");
            if (r->sibilant_cog_hz < 7000.0) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s",
                         de ? "S-Laute feiner und weiter vorne an den Schneidezähnen bilden" : "Sharpen 'S' Consonants Forward Near Front Teeth");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: %.0f Hz  ->  Ziel: 7.200-8.400 Hz" : "Current: %.0f Hz  ->  Target: 7,200-8,400 Hz",
                         r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Forme das 'S' mit der Zungenspitze knapp hinter den oberen Schneidezähnen und leicht zurückgenommenen Mundwinkeln für einen helleren, präziseren S-Klang."
                            : "Place the tongue tip slightly closer to the back of your upper front teeth with relaxed, slightly spread lips to shrink the front resonance pocket.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Vordere 'Sie-So-Su'-Präzision" : "Front-Dental 'See-Say-So' Precision");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Lies den S-Laut-Kalibrierungstext vor und achte auf feine, helle 'S'-Laute ohne Zisch-Rauschen aus dem hinteren Mundraum."
                            : "Read the Calibration passage in Live Mode, keeping 'S' sounds crisp and light behind the top front teeth without lip rounding.");
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Klare, weibliche S-Laut-Helligkeit" : "Crisp, Bright Female 'S' Articulation");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "CoG: %.0f Hz", r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine S-Laute liegen im idealen hellen Bereich (>7 kHz)."
                            : "Your sibilant sharpness sits cleanly above 7 kHz, reinforcing feminine articulation.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Beibehalten" : "Maintain Crispness");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Keine Änderung nötig — deine Artikulation klingt natürlich und klar."
                            : "No adjustment needed—your natural consonant brightness already reinforces your voice target.");
            }
            it->suggested_prompt_idx = 3;
        }

        /* 6. Prosody */
        if (r->f0_std_st < 1.65) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "prosody");
            snprintf(it->priority, sizeof(it->priority), "medium");
            snprintf(it->title, sizeof(it->title), "%s",
                     de ? "Melodischere Betonung statt reiner Lautstärke-Betonung" : "Use Melodic Pitch Glides Instead of Volume Punches");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: +/-%.1f Halbtöne  ->  Ziel: +/-2.2-3.8 Halbtöne Melodiespanne"
                        : "Current: +/-%.1f semitones  ->  Target: +/-2.2-3.8 semitones melodic span",
                     r->f0_std_st);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Weibliches Sprechen nutzt häufiger sanfte Tonhöhen-Bögen (2-4 Halbtöne rauf und runter) statt harter Lautstärke-Akzente."
                        : "Feminine prosody typically emphasizes key words using smooth upward/downward pitch glides (2-4 semitones) rather than sudden loudness punches.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Wellen-Lesen" : "Smooth Wave Inflection");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Lies den Alltags-Text mit weichen, leicht singenden Bögen über betonte Wörter hinweg."
                        : "Read the Everyday Casual passage slowly, gliding smoothly upward on key words and curving gently at phrase boundaries.");
            it->suggested_prompt_idx = 2;
        }
    } else if (is_m) { /* identity == "male" */
        VgaCoachItem *it = &raw[n++];
        memset(it, 0, sizeof(*it));
        snprintf(it->key, sizeof(it->key), "pitch");
        if (r->f0_median > 142.0) {
            snprintf(it->priority, sizeof(it->priority), "%s", r->f0_median > 165.0 ? "high" : "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe entspannt absenken & geerdet beenden" : "Lower Base Speaking Pitch & Ground Sentence Endings");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: %.0f Hz (%s)  ->  Ziel: 100-132 Hz (G2-C3), Tiefpunkt 90-115 Hz"
                        : "Current: %.0f Hz (%s)  ->  Target: 100-132 Hz (G2-C3), Floor 90-115 Hz",
                     r->f0_median, f0_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Lasse die Stimme beim Ausatmen locker nach unten sinken (nicht pressen!), bis sie ruhig in der Brust mitschwingt (~105-130 Hz)."
                        : "Allow your speaking pitch to settle comfortably lower into your chest register (~100-132 Hz, G2-C3) on a relaxed exhale—never force or strain the throat downward.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Brust-'Mmm-Ahhh'-Sinkflug" : "Chest 'Mmm-Ahhh' Gravity Drop");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "1. Lege eine Hand leicht aufs Brustbein und seufze entspannt 'Mmm...' tief nach unten (~115 Hz / A#2), bis du dort Vibration spürst.\n2. Sprich direkt aus diesem Brummen heraus langsam 'Guten Morgen, alles klar'."
                        : "1. Rest a hand lightly on your sternum and sigh a relaxed low 'Mmm...' down toward ~115 Hz (A#2) until you feel chest buzz.\n2. Speak directly out of that hum: 'Good morning, how is it going', letting phrases settle downward cleanly.");
            it->suggested_prompt_idx = 2;
        } else {
            snprintf(it->priority, sizeof(it->priority), "strength");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe liegt optimal im männlichen Bereich" : "Base Speaking Pitch Is Already Solidly Male");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "%.0f Hz (%s), P10: %.0f Hz (%s)", r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Deine Grundtonhöhe liegt bereits genau im typisch männlichen Bereich."
                        : "Your baseline pitch already rests squarely in the typical adult male range.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Entspannte Tiefe bewahren" : "Relaxed Pitch Anchoring");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Halte diese ruhige Tonlage ohne Anstrengung bei."
                        : "Maintain this easy, unforced chest register without tightening the neck.");
            it->suggested_prompt_idx = 1;
        }

        /* 2. Resonance VTL */
        if (r->scores.has_prob[1] && (r->vtl_cm > 0.0 || r->f3_median > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vtl");
            char cvtl[32], cf3[32];
            if (r->vtl_cm > 0.0) snprintf(cvtl, sizeof(cvtl), "%.2f cm", r->vtl_cm); else snprintf(cvtl, sizeof(cvtl), "--");
            if (r->f3_median > 0.0) snprintf(cf3, sizeof(cf3), "%.0f Hz", r->f3_median); else snprintf(cf3, sizeof(cf3), "--");
            int vtl_adj = (r->scores.probs[1] > 0.35);
            if (vtl_adj) {
                snprintf(it->priority, sizeof(it->priority), "%s",
                         ((r->scores.probs[1] > 0.65) || (r->vtl_cm > 0.0 && r->vtl_cm < 15.5) || r->f3_median > 2780.0) ? "high" : "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Rachenraum weiten & tiefere Brust-Resonanz erzeugen" : "Expand Throat Space & Deepen Vocal Tract Resonance");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: VTL %s, F3 %s  ->  Ziel: VTL 16.8-17.8 cm, F3 <= 2550 Hz"
                            : "Current: VTL %s, F3 %s  ->  Target: VTL 16.8-17.8 cm, F3 <= 2550 Hz",
                         cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Vergrößere den Resonanzraum im Hals: Entspanne den Unterkiefer und öffne den hinteren Rachen leicht wie beim Beginn eines Gähnens — das senkt die Formanten deutlich ab."
                            : "Lengthen and widen your vocal tract to lower upper resonances: relax the jaw and gently open the back of the throat (like the very beginning of a yawn) so the voice gains warm chest depth.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Gähn-Ansatz ('Oh-Ah')" : "Beginning-of-a-Yawn ('Aw-Oh') Open Throat");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Atme ein, als würdest du gleich gähnen, und spüre, wie der hintere Gaumen sich hebt und der Kehlkopf sanft sinkt.\n2. Sprich in genau dieser offenen Weite ruhig 'Oh — Alles klar, machen wir so'."
                            : "1. Inhale gently as if about to yawn, feeling the back of your throat widen and the larynx settle downward.\n2. Speak directly from that spacious feeling: 'Oh, all right, sounds good to me' while keeping the throat open.");
                it->suggested_prompt_idx = 1;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Tiefe, warme Stimmtrakt-Resonanz" : "Deep, Grounded Vocal Tract Resonance");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "VTL: %s, F3: %s", cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Dein Stimmtrakt resoniert bereits voll und warm im männlichen Zielbereich."
                            : "Your throat and mouth resonances already exhibit the fuller depth typical of male vocal tracts.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Weite halten" : "Keep Throat Open");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Beibehalten: Entspannter Kiefer und offener Rachen erhalten diesen warmen Klang."
                            : "Keep your jaw and throat relaxed to preserve this natural resonance depth.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 3. Vowel Space */
        if (r->scores.has_prob[2] && (r->f1_open_median > 0.0 || r->f2_p75 > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vowel");
            char cf1[24], cf2[24];
            if (r->f1_open_median > 0.0) snprintf(cf1, sizeof(cf1), "%.0f Hz", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
            if (r->f2_p75 > 0.0) snprintf(cf2, sizeof(cf2), "%.0f Hz", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
            if (r->scores.probs[2] > 0.40) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Vokale neutraler & dunkler im Mundraum formen" : "Ground Vowel Placement & Relax Lip Spread (F1/F2)");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: F1-Offen %s, F2-P75 %s  ->  Ziel: F1 <= 630 Hz, F2 <= 1580 Hz"
                            : "Current: Open F1 %s, F2 P75 %s  ->  Target: F1 <= 630 Hz, F2 <= 1580 Hz",
                         cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Ziehe die Mundwinkel beim Sprechen nicht zu breit und lasse die Zunge etwas ruhiger in der Mundmitte liegen, damit Vokale voller und geerdeter klingen."
                            : "Avoid pulling lips back into a bright smile; let your lips stay neutral/slightly rounded and allow the tongue to rest further back/down for darker, fuller vowels.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Lockeres 'Uh-Oh-Ah'-Erden" : "Relaxed Jaw 'Uh-Oh-Ah' Grounding");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Sprich entspannt mit neutralen Lippen 'Uh — Oh — Ah' und vermeide spitze, grelle Vokale."
                            : "Chant slowly with relaxed neutral lips: 'Uh — Oh — Ah', keeping the sound dark and warm in the center of the mouth.");
                it->suggested_prompt_idx = 2;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Geerdete, maskuline Vokal-Färbung" : "Grounded Masculine Vowel Coloring");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), de ? "F1-Offen: %s, F2-P75: %s" : "Open F1: %s, F2-P75: %s", cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Vokalresonanzen liegen bereits im warmen, kompakten männlichen Bereich."
                            : "Your vowel resonances already sit naturally in the deeper, compact male range.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Konstanz" : "Maintain Grounded Vowels");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Ruhige Lippen- und Kieferhaltung beibehalten."
                            : "Continue speaking with relaxed, unforced jaw and lip posture.");
                it->suggested_prompt_idx = 2;
            }
        }

        /* 4. Glottal Closure */
        if (r->scores.has_prob[3]) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "glottal");
            if (r->h1_h2_median_db > 3.0) {
                snprintf(it->priority, sizeof(it->priority), "%s", r->h1_h2_median_db > 5.5 ? "high" : "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Kräftigeren, volleren Stimmlippenschluss aktivieren" : "Use Firmer Full-Fold Chest Closure (Less Airiness)");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: H1-H2 %+.1f dB  ->  Ziel: -1.5 bis +2.5 dB" : "Current: H1-H2 %+.1f dB  ->  Target: -1.5 to +2.5 dB",
                         r->h1_h2_median_db);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Stimme klingt aktuell relativ weich/hauchig. Ein etwas präziserer, vollerer Schluss der Stimmbänder (ohne Pressen) erzeugt den typischen kernigen Brustklang."
                            : "Your voice currently sounds relatively soft/airy. Engaging fuller, cleaner vocal fold contact (without yelling) adds rich upper harmonics typical of male chest voice.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Kerniges 'Buh-Duh-Guh'-Brustsummen" : "Resonant 'Buh-Duh-Guh' Chest Hum");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Sprich deutliche, lockere 'Buh — Duh — Guh'-Silben auf bequemer tiefer Tonhöhe, sodass ein klarer, voller Ton ohne Luftverlust entsteht.\n2. Verbinde diesen klaren Ansatz mit normalen Sätzen."
                            : "1. Speak clean, relaxed 'Buh — Duh — Guh' syllables in a comfortable low pitch so the tone feels solid and buzz-rich rather than breathy.\n2. Transition straight into everyday sentences keeping that solid core.");
                it->suggested_prompt_idx = 1;
            } else if (r->vocal_fry_pct > 18.0) {
                m_fry_only = 1;
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Übermäßiges Knarren (Vocal Fry) durch ruhigen Atemfluss lösen" : "Support Low Voice With Airflow (Reduce Heavy Fry)");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: Vocal Fry %.1f%% (H1-H2 %+.1f dB)  ->  Ziel: Fry < 12%%" : "Current: Vocal Fry %.1f%% (H1-H2 %+.1f dB)  ->  Target: Fry < 12%%",
                         r->vocal_fry_pct, r->h1_h2_median_db);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Ein tiefer Stimmklang wirkt am souveränsten, wenn er frei schwingt statt ins gepresste Knarren abzurutschen. Gib am Satzende minimal mehr ruhigen Atemfluss."
                            : "Low resonance sounds richest when supported by steady breath rather than pressed throat creak. Keep easy airflow moving right through sentence endings.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Freies Brust-'Mmm-Oh'" : "Supported Chest 'Mmm-Oh'");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Summe entspannt in bequemer Tiefe ohne Halsdruck und sprich fließend weiter."
                            : "Hum comfortably in your chest register with a loose neck and carry smooth breath through full phrases.");
                it->suggested_prompt_idx = 1;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Kerniger, voller Stimmlippenschluss" : "Solid, Resonant Chest-Voice Closure");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "H1-H2: %+.1f dB", r->h1_h2_median_db);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Stimmbänder schließen bereits voll und obertonreich wie in typischer männlicher Bruststimme."
                            : "Your vocal fold closure already produces strong, grounded harmonic energy typical of modal male speech.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Kernigen Ton halten" : "Maintain Solid Core");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Locker bleiben und ohne Halsdruck sprechen."
                            : "Stay relaxed and unstrained while preserving this steady cord closure.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 5. Sibilants */
        if (r->scores.has_prob[4] && r->sibilant_cog_hz > 0.0) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "sibilant");
            if (r->sibilant_cog_hz > 6400.0) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "S-Laute etwas weicher & minimal weiter hinten bilden" : "Soften 'S' Consonants Slightly Further Back");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: %.0f Hz  ->  Ziel: 5.000-6.200 Hz" : "Current: %.0f Hz  ->  Target: 5,000-6,200 Hz",
                         r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Scharfe, hohe 'S'-Laute wirken oft heller. Setze die Zungenspitze beim 'S' einen Millimeter weiter zurück und halte die Lippen locker, damit das 'S' weicher klingt."
                            : "High-pitched 'S' sounds brighten overall voice perception. Retract the tongue tip just slightly toward the alveolar ridge with relaxed lips for a softer, lower-pitched 'S'.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Entspanntes 'Sah-Soh-Suh'" : "Alveolar 'Sah-Soh-Soo' Softening");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Lies den Kalibrierungstext mit entspannten Lippen und weichen, unauffälligen S-Lauten vor."
                            : "Read the Calibration passage in Live Mode with relaxed lips and softer, unforced 'S' sounds.");
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Natürliche, weiche S-Laut-Resonanz" : "Naturally Grounded 'S' Resonance");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "CoG: %.0f Hz", r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine S-Laute liegen im entspannten männlichen Bereich (<6,4 kHz)."
                            : "Your sibilants already sit cleanly in the relaxed male frequency range (<6.4 kHz).");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Beibehalten" : "Maintain Articulation");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Natürliche Artikulation einfach beibehalten."
                            : "No adjustment needed—your consonant balance already matches.");
            }
            it->suggested_prompt_idx = 3;
        }

        /* 6. Prosody */
        if (r->f0_std_st > 3.2) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "prosody");
            snprintf(it->priority, sizeof(it->priority), "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Ruhigere Tonhöhen-Führung & Akzent über Betonung statt Hochziehen" : "Steady Pitch Baseline & Decisive Downward Endings");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: +/-%.1f Halbtöne  ->  Ziel: +/-1.3-2.5 Halbtöne" : "Current: +/-%.1f semitones  ->  Target: +/-1.3-2.5 semitones",
                     r->f0_std_st);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Statt einzelne Wörter stark in die Höhe zu ziehen, betone Wörter eher über etwas mehr Klarheit und Länge und beende Aussagesätze ruhig abwärts."
                        : "Instead of swooping high on emphasized words, lean into steady volume/duration emphasis and finish declarative sentences with a clean downward step.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Ruhiger Nachrichten-Stil" : "Grounded Anchor Reading");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Lies 'Nordwind und Sonne' in ruhigem, gleichmäßigem Tempo mit klaren Abwärts-Endungen vor."
                        : "Read 'The North Wind & The Sun' calmly with steady pitch and decisive downward endings at periods.");
            it->suggested_prompt_idx = 1;
        }
    } else if (is_nb) {
        /* 1. Pitch F0 (Neutral 145-175 Hz overlap zone) */
        VgaCoachItem *it = &raw[n++];
        memset(it, 0, sizeof(*it));
        snprintf(it->key, sizeof(it->key), "pitch");
        if (r->f0_median < 145.0) {
            nb_pitch_dir = -1;
            snprintf(it->priority, sizeof(it->priority), "%s", r->f0_median < 130.0 ? "high" : "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Tonhöhe leicht in den neutralen Übergangsbereich anheben" : "Raise Pitch Center Into the Neutral Overlap Zone");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: %.0f Hz (%s), P10: %.0f Hz (%s)  ->  Ziel: 145-175 Hz (D3-F3)"
                        : "Current: %.0f Hz (%s), P10: %.0f Hz (%s)  ->  Target: 145-175 Hz (D3-F3)",
                     r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Hebe deinen Grundton sanft in den androgynen Bereich (ca. 145-175 Hz), sodass Satzenden weder tief abrutschen noch stark hochgedrückt wirken."
                        : "Gently lift your everyday pitch toward the middle 145-175 Hz (D3-F3) band where listeners perceive gender neutrally without vocal strain.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Ausgeglichenes 'Mmm-Hallo' auf E3 (~160 Hz)" : "Balanced 'Mmm-Hello' Around E3 (~160 Hz)");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "1. Summe locker ein 'Mmm' auf D3-E3 (~155 Hz).\n2. Gleite direkt in 'Mmm - Wie geht's heute?' und bleibe ruhig in dieser mittleren Lage."
                        : "1. Gently hum 'Mmm' near D3-E3 (~155 Hz) with a relaxed jaw.\n2. Slide into 'Mmm-Hi, how are things today?' staying inside the amber Neutral Overlap band in Live Mode.");
            it->suggested_prompt_idx = 2;
        } else if (r->f0_median > 175.0) {
            nb_pitch_dir = 1;
            snprintf(it->priority, sizeof(it->priority), "%s", r->f0_median > 205.0 ? "high" : "medium");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Tonhöhe sanft in den mittleren Bereich absenken" : "Lower Pitch Center Into the Neutral Overlap Zone");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: %.0f Hz (%s), P10: %.0f Hz (%s)  ->  Ziel: 145-175 Hz (D3-F3)"
                        : "Current: %.0f Hz (%s), P10: %.0f Hz (%s)  ->  Target: 145-175 Hz (D3-F3)",
                     r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Lasse deine Sprechstimme beim Ausatmen entspannt etwas tiefer auf 145-175 Hz sinken, ohne in die Halsmuskulatur zu drücken."
                        : "Allow your baseline speaking pitch to settle gently downward on an exhale toward 145-175 Hz (D3-F3) for a calm, androgynous center.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Ruhiger 'Aha'-Sinkflug auf E3 (~160 Hz)" : "Relaxed Exhale Anchor to E3 (~160 Hz)");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "1. Seufze leise 'Ahh' bis zur Mitte (~155-165 Hz).\n2. Lies im Live-Modus langsam Sätze und halte die Kurve im gelben Neutralbereich."
                        : "1. Sigh a soft 'Ahh' down into a comfortable ~155-165 Hz plateau.\n2. Speak everyday sentences smoothly while keeping your pitch trace in the amber overlap band.");
            it->suggested_prompt_idx = 2;
        } else {
            snprintf(it->priority, sizeof(it->priority), "strength");
            snprintf(it->title, sizeof(it->title), "%s", de ? "Sprechtonhöhe liegt optimal im neutralen Übergangsbereich" : "Speaking Pitch Sits Right Inside the Neutral Overlap Zone");
            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "%.0f Hz (%s), P10: %.0f Hz (%s)", r->f0_median, f0_note, r->f0_p10, p10_note);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? "Deine Tonhöhe (145-175 Hz) liegt exakt im geschlechtsneutralen Bereich — hier stimmt das Fundament bereits."
                        : "Your speaking pitch already sits naturally in the balanced 145-175 Hz overlap zone—great baseline for an androgynous voice.");
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Mittellage stabil halten" : "Hold Balanced Pitch Center");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Behalte diese entspannte mittlere Tonhöhe auch bei längeren Sätzen ohne Anstrengung bei."
                        : "Maintain this easy mid-range comfort zone across longer sentences without drifting too high or low.");
            it->suggested_prompt_idx = 1;
        }

        /* 2. Resonance VTL / F3 */
        if (r->scores.has_prob[1] && (r->vtl_cm > 0.0 || r->f3_median > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vtl");
            char cvtl[32], cf3[32];
            if (r->vtl_cm > 0.0) snprintf(cvtl, sizeof(cvtl), "%.2f cm", r->vtl_cm); else snprintf(cvtl, sizeof(cvtl), "--");
            if (r->f3_median > 0.0) snprintf(cf3, sizeof(cf3), "%.0f Hz", r->f3_median); else snprintf(cf3, sizeof(cf3), "--");
            if (r->scores.probs[1] < 0.38) {
                nb_vtl_dir = -1;
                snprintf(it->priority, sizeof(it->priority), "%s", (r->scores.probs[1] < 0.22 || r->vtl_cm > 17.0) ? "high" : "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Rachen-Resonanz dezent aufhellen (vom Brust- zum Mittelklang)" : "Slightly Brighten Resonance Toward Middle Space");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: VTL %s, F3 %s  ->  Ziel: VTL 15.3-16.3 cm, F3 2600-2780 Hz"
                            : "Current: VTL %s, F3 %s  ->  Target: VTL 15.3-16.3 cm, F3 2600-2780 Hz", cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Bringt man den Klang leicht aus der tiefen Brust nach vorne Richtung Mundmitte, wirkt der Stimmtrakt direkt ausgeglichener und neutraler."
                            : "Shifting resonance gently out of deep chest cavity toward the middle mouth cavity softens masculine depth into a balanced, neutral timbre.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Sanftes Vorwärts-Summen ('Mmm-Nee')" : "Gentle Mid-Mask Hum ('Mmm-Nay')");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Summe leicht Richtung Lippen/Wangen (nicht ganz hell ins Falsett, nur weniger brustig).\n2. Sprich klare Alltagssätze aus dieser mittleren Kopf-/Mundbalance."
                            : "1. Hum gently feeling buzz near the lips and cheekbones without pushing breath.\n2. Speak casual phrases maintaining that balanced forward/warm blend.");
                it->suggested_prompt_idx = 3;
            } else if (r->scores.probs[1] > 0.62) {
                nb_vtl_dir = 1;
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Resonanz etwas entspannter und wärmer abrunden" : "Add Subtle Throat Warmth to Balance Brightness");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: VTL %s, F3 %s  ->  Ziel: VTL 15.3-16.3 cm, F3 2600-2780 Hz"
                            : "Current: VTL %s, F3 %s  ->  Target: VTL 15.3-16.3 cm, F3 2600-2780 Hz", cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Löse leichte Anspannung im Hals und gib dem hinteren Rachen minimal Raum, damit helle Resonanzen weich in die Mitte wandern."
                            : "Relax throat elevation slightly and open a touch of space at the back of the mouth so very bright formants blend smoothly into neutral territory.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Entspanntes 'Mmm-Oh' mit weichem Kiefer" : "Relaxed Jaw 'Mmm-Oh' Balance");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "1. Lockere den Unterkiefer leicht und sage ruhig 'Oh - hallo zusammen'.\n2. Halte eine natürliche, unangestrengte Halsweite."
                            : "1. Drop slight jaw tension and say calmly 'Oh, hello there' with an open, unforced throat.\n2. Avoid dark swallowing or exaggerated brightening.");
                it->suggested_prompt_idx = 1;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Stimmtrakt-Resonanz liegt genau im neutralen Zielbereich" : "Balanced, Gender-Neutral Vocal Tract Resonance");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "VTL: %s, F3: %s", cvtl, cf3);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Resonanzgröße (ca. 15,3-16,3 cm) vereint bereits Helligkeit und Wärme in ausgewogener Mitte."
                            : "Your vocal tract resonance already blends warmth and clarity right inside the neutral overlap zone (~15.3-16.3 cm).");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Resonanz-Balance halten" : "Maintain Mid Resonance Blend");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Behalte diese entspannte Mischung aus Mund- und Rachenklang bei."
                            : "Preserve this natural mid-mouth placement without drifting toward heavy chest or sharp head constriction.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 3. Vowel Balance */
        if (r->scores.has_prob[2] && (r->f1_open_median > 0.0 || r->f2_p75 > 0.0)) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "vowel");
            char cf1[24], cf2[24];
            if (r->f1_open_median > 0.0) snprintf(cf1, sizeof(cf1), "%.0f Hz", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
            if (r->f2_p75 > 0.0) snprintf(cf2, sizeof(cf2), "%.0f Hz", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
            if (r->scores.probs[2] < 0.38 || r->scores.probs[2] > 0.62) {
                int too_dark = (r->scores.probs[2] < 0.38);
                nb_vw_dir = too_dark ? -1 : 1;
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s",
                         de ? (too_dark ? "Vokale minimal aufhellen in die Mundmitte" : "Vokale etwas neutraler & runder formen")
                            : (too_dark ? "Bring Dark Vowels Gently Forward to Neutral Center" : "Relax Overly Wide/Bright Vowels Toward Neutral"));
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: F1 %s, F2-P75 %s  ->  Ziel: F1 620-680 Hz, F2-P75 1550-1700 Hz"
                            : "Current: Open F1 %s, F2 P75 %s  ->  Target: Open F1 620-680 Hz, F2 P75 1550-1700 Hz", cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Bringe Zunge und Lippen in eine ruhige, unübertriebene Mittelstellung für klare, geschlechtsneutrale Vokalfarben."
                            : "Aim for relaxed, neutral lips and central tongue posture so vowels neither compress darkly at the back nor sharpen sharply at the teeth.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Zentrale Vokal-Reihe 'Eh - Oh - Ah'" : "Neutral Vowel Anchor 'Eh - Oh - Ah'");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Sprich langsam 'Eh - Oh - Ah' mit lockeren Lippen (weder breit gezogen noch spitz gerundet)."
                            : "Read calmly through 'Eh - Oh - Ah' keeping lips naturally relaxed—neither pulled into a wide grin nor tightly rounded.");
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Ausgewogene, neutrale Vokal-Artikulation" : "Balanced, Androgynous Vowel Coloring");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), de ? "F1-Offen: %s, F2-P75: %s" : "Open F1: %s, F2-P75: %s", cf1, cf2);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Vokalresonanzen sitzen bereits klar in der geschlechtsneutralen Mitte."
                            : "Your vowel formants already sit evenly between typical female and male vowel regions.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Natürliche Artikulation beibehalten" : "Steady Vowel Posture");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Halte deine lockere Kiefer- und Lippenbewegung einfach bei."
                            : "Maintain clean, relaxed articulation across conversational speech.");
            }
            it->suggested_prompt_idx = 2;
        }

        /* 4. Glottal Closure */
        if (r->scores.has_prob[3] || r->vocal_fry_pct > 5.0) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "glottal");
            char chh[24];
            if (r->has_h1_h2) snprintf(chh, sizeof(chh), "%+.1f dB", r->h1_h2_median_db); else snprintf(chh, sizeof(chh), "--");
            int too_airy  = (r->scores.has_prob[3] && r->h1_h2_median_db > 6.0 && (r->hnr_median_db <= -90.0 || r->hnr_median_db < 20.0));
            int too_heavy = (r->scores.has_prob[3] && r->h1_h2_median_db < 1.0);
            int high_fry  = (r->vocal_fry_pct > 5.0);
            if (too_airy || too_heavy || high_fry) {
                snprintf(it->priority, sizeof(it->priority), "medium");
                if (too_airy && !high_fry) {
                    nb_gl_dir = -1;
                    snprintf(it->title, sizeof(it->title), "%s",
                             de ? "Etwas mehr klaren Stimmkern statt starker Luftigkeit" : "Engage Slightly Cleaner Cord Closure (Less Breathiness)");
                    snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                             de ? "Deine Stimme klingt aktuell etwas luftig. Ein sanft fokussierter, ruhiger Stimmschluss bringt mehr Klarheit in den neutralen Bereich."
                                : "Your voice is currently quite breathy. Adding slightly clearer, effortless vocal fold contact balances breathiness into a calm androgynous center.");
                } else if (too_airy && high_fry) {
                    nb_gl_dir = 2;
                    snprintf(it->title, sizeof(it->title), "%s",
                             de ? "Ruhigen Atemfluss ohne Knarren & übermäßigen Hauch finden" : "Balance Steady Airflow Without Breathiness or Fry");
                    snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                             de ? "Verbinde weichen, klaren Stimmkern mit gleichmäßigem Atemfluss bis zum Satzende, um Knarren zu vermeiden."
                                : "Keep steady airflow supporting phrase endings without alternating between heavy breathiness and vocal fry.");
                } else {
                    nb_gl_dir = 1;
                    snprintf(it->title, sizeof(it->title), "%s",
                             de ? "Stimmansatz minimal weicher machen & Knarren reduzieren" : "Lighten Heavy Glottal Weight & Reduce Vocal Fry");
                    snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                             de ? "Die goldene Mitte bei Stimmgewicht liegt zwischen hartem Brustdruck und hauchiger Weichheit — ruhiger, gleichmäßiger Atemfluss."
                                : "Balanced vocal weight sits right between pressed chest buzz and breathy softness—steady gentle airflow gives an effortless androgynous texture.");
                }
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: H1-H2 %s, Fry %.1f%%  ->  Ziel: H1-H2 +1.5 bis +4.5 dB, Fry < 4%%"
                            : "Current: H1-H2 %s, Fry %.1f%%  ->  Target: H1-H2 +1.5 to +4.5 dB, Fry < 4%%", chh, r->vocal_fry_pct);
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Ausbalancierter 'Mmm-Maa'-Ansatz" : "Smooth 'Mmm-Mah' Balanced Airflow");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Sprich weich und klar 'Mmm - Mah - Mee' mit gleichmäßigem Atemdruck ohne Knarren am Satzende."
                            : "Speak smoothly through 'Mmm - Mah - May' using steady airflow, keeping ends of phrases supported and creak-free.");
                it->suggested_prompt_idx = 2;
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Ausgeglichener Stimmansatz (weder schwer noch hauchig)" : "Balanced Glottal Weight & Clean Closure");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "H1-H2: %s, Vocal Fry: %.1f%%", chh, r->vocal_fry_pct);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine Stimmbänder schließen sauber in angenehmer Mitte ohne Knarren."
                            : "Your vocal fold closure shows ideal mid-level clarity with low creak and minimal breath strain.");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Gleichmäßiger Atemfluss" : "Preserve Balanced Airflow");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Diesen angenehmen, mühelosen Stimmansatz beibehalten."
                            : "Continue supporting speech naturally with easy breath pacing.");
                it->suggested_prompt_idx = 1;
            }
        }

        /* 5. Sibilants */
        if (r->scores.has_prob[4] && r->sibilant_cog_hz > 0.0) {
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "sibilant");
            if (r->sibilant_cog_hz < 5800.0 || r->sibilant_cog_hz > 7400.0) {
                int sib_low = (r->sibilant_cog_hz < 5800.0);
                nb_sib_dir = sib_low ? -1 : 1;
                snprintf(it->priority, sizeof(it->priority), "medium");
                snprintf(it->title, sizeof(it->title), "%s",
                         de ? (sib_low ? "S-Laute leicht nach vorne aufhellen (Neutralbereich)" : "Scharfe S-Laute minimal weicher in die Mitte rücken")
                            : (sib_low ? "Gently Brighten Low 'S' Sounds Into Neutral Range" : "Slightly Soften Sharp 'S' Sounds Into Neutral Range"));
                snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                         de ? "Aktuell: %.0f Hz  ->  Ziel: 6.000-7.100 Hz" : "Current: %.0f Hz  ->  Target: 6,000-7,100 Hz", r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? (sib_low ? "Platziere die Zungenspitze beim 'S' minimal näher am oberen Zahndamm für einen klareren, ausgewogenen S-Klang."
                                       : "Setze die Zungenspitze beim 'S' minimal entspannter hinter den Zahndamm mit lockeren Lippen für neutrale S-Schärfe.")
                            : (sib_low ? "Place the tongue tip slightly closer to the upper alveolar ridge so 'S' consonants gain crisp, balanced clarity."
                                       : "Relax lip tension and let the tongue tip rest comfortably at the alveolar ridge so 'S' sounds crisp yet neutral."));
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Klare 'Soo-See-Sah'-Balance" : "Balanced 'Soo-See-Sah' Consonants");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Lies die Alltagssätze mit natürlichen, deutlichen 'S'-Lauten."
                            : "Read conversational phrases in Live Mode keeping 'S' effortless and centered.");
            } else {
                snprintf(it->priority, sizeof(it->priority), "strength");
                snprintf(it->title, sizeof(it->title), "%s", de ? "Ausgeglichene, neutrale S-Laut-Schärfe" : "Balanced, Gender-Neutral 'S' Articulation");
                snprintf(it->current_vs_target, sizeof(it->current_vs_target), "CoG: %.0f Hz", r->sibilant_cog_hz);
                snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                         de ? "Deine S-Laute liegen genau im neutralen Übergangsbereich (~6-7 kHz)."
                            : "Your sibilant sharpness rests squarely in the middle neutral range (~6-7 kHz).");
                snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Beibehalten" : "Keep Natural Clarity");
                snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                         de ? "Natürliche Artikulation einfach beibehalten."
                            : "No change needed—consonant balance already sits in the neutral zone.");
            }
            it->suggested_prompt_idx = 3;
        }

        /* 6. Prosody */
        if (r->f0_std_st < 1.4 || r->f0_std_st > 3.2) {
            int pros_flat = (r->f0_std_st < 1.4);
            nb_pros_dir = pros_flat ? -1 : 1;
            it = &raw[n++];
            memset(it, 0, sizeof(*it));
            snprintf(it->key, sizeof(it->key), "prosody");
            snprintf(it->priority, sizeof(it->priority), "medium");
            snprintf(it->title, sizeof(it->title), "%s",
                     de ? (pros_flat ? "Sanfte Melodiebewegung ergänzen (+/-1.8-2.8 Halbtöne)" : "Große Tonhöhensprünge sanft ausgleichen (+/-1.8-2.8 Halbtöne)")
                        : (pros_flat ? "Add Gentle Melodic Movement (+/-1.8-2.8 Semitones)" : "Smooth Wide Pitch Swings Into Balanced Melody (+/-1.8-2.8 Semitones)"));
            snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                     de ? "Aktuell: +/-%.1f Halbtöne  ->  Ziel: +/-1.8-2.8 Halbtöne"
                        : "Current: +/-%.1f semitones  ->  Target: +/-1.8-2.8 semitones", r->f0_std_st);
            snprintf(it->what_to_do, sizeof(it->what_to_do), "%s",
                     de ? (pros_flat ? "Deine Sprechmelodie verläuft aktuell recht flach. Hebe Schlüsselwörter mit sanften Bögen von 2-3 Halbtönen im neutralen Fenster (145-175 Hz) hervor."
                                     : "Dämpfe sehr hohe Ausreißer oder tiefe Abfälle leicht ab und führe die Melodie in ruhigen Bögen im neutralen Fenster (145-175 Hz).")
                        : (pros_flat ? "Your pitch contour is currently fairly flat; add gentle 2-3 semitone arcs on key words while staying centered near the 145-175 Hz overlap window."
                                     : "Moderate steep upward spikes or deep drops into calmer, smoother 2-3 semitone arcs centered near the 145-175 Hz overlap window."));
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", de ? "Natürliche Satz-Melodie" : "Conversational Neutral Flow");
            snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s",
                     de ? "Lies 'Nordwind und Sonne' flüssig mit leichten, aber kontrollierten Tonhöhenbögen."
                        : "Read 'The North Wind & The Sun' naturally with gentle inflection staying near the overlap band.");
            it->suggested_prompt_idx = 1;
        }
    }

    /* Translate coaching texts cleanly when selected language is li >= 2 */
    if (li >= 2) {
        for (int i = 0; i < n; ++i) {
            VgaCoachItem *it = &raw[i];
            int is_str = (strcmp(it->priority, "strength") == 0);
            const char *t_str = "", *w_str = "", *ex_str = "";

            if (is_str) {
                if (strcmp(it->key, "pitch") == 0) {
                    t_str = vga_coach_str(9, li, 0); w_str = vga_coach_str(9, li, 1); ex_str = vga_coach_str(9, li, 2);
                } else if (strcmp(it->key, "vtl") == 0) {
                    t_str = vga_coach_str(10, li, 0); w_str = vga_coach_str(10, li, 1); ex_str = vga_coach_str(10, li, 2);
                } else if (strcmp(it->key, "vowel") == 0) {
                    t_str = vga_coach_extra_str(9, li, 0); w_str = vga_coach_extra_str(9, li, 1); ex_str = vga_coach_extra_str(9, li, 2);
                    char cf1[24], cf2[24];
                    if (r->f1_open_median > 0.0) snprintf(cf1, sizeof(cf1), "%.0f Hz", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
                    if (r->f2_p75 > 0.0) snprintf(cf2, sizeof(cf2), "%.0f Hz", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target), "F1 %s · F2-P75 %s", cf1, cf2);
                } else if (strcmp(it->key, "glottal") == 0) {
                    t_str = vga_coach_extra_str(10, li, 0); w_str = vga_coach_extra_str(10, li, 1); ex_str = vga_coach_extra_str(10, li, 2);
                } else if (strcmp(it->key, "sibilant") == 0) {
                    t_str = vga_coach_extra_str(11, li, 0); w_str = vga_coach_extra_str(11, li, 1); ex_str = vga_coach_extra_str(11, li, 2);
                } else {
                    t_str = vga_coach_str(11, li, 0); w_str = vga_coach_str(11, li, 1); ex_str = vga_coach_str(11, li, 2);
                }
            } else {
                if (strcmp(it->key, "pitch") == 0) {
                    if (is_f && f_pitch_high) {
                        t_str = vga_nb_dir_str(4, li, 0); w_str = vga_nb_dir_str(4, li, 1); ex_str = vga_nb_dir_str(4, li, 2);
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 "%.0f Hz (%s) · P10 %.0f Hz (%s)  →  185–235 Hz",
                                 r->f0_median, f0_note, r->f0_p10, p10_note);
                    } else if (is_f && f_floor_only) {
                        t_str = vga_coach_extra_str(12, li, 0); w_str = vga_coach_extra_str(12, li, 1); ex_str = vga_coach_extra_str(12, li, 2);
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 "%.0f Hz (%s) · P10 %.0f Hz (%s)  →  P10 ≥ 165 Hz (E3)",
                                 r->f0_median, f0_note, r->f0_p10, p10_note);
                    } else if (is_nb && nb_pitch_dir > 0) {
                        t_str = vga_nb_dir_str(0, li, 0); w_str = vga_nb_dir_str(0, li, 1); ex_str = vga_nb_dir_str(0, li, 2);
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 "%.0f Hz (%s) · P10 %.0f Hz (%s)  →  145–175 Hz",
                                 r->f0_median, f0_note, r->f0_p10, p10_note);
                    } else {
                        int sl = is_f ? 0 : (is_m ? 3 : 6);
                        t_str = vga_coach_str(sl, li, 0); w_str = vga_coach_str(sl, li, 1); ex_str = vga_coach_str(sl, li, 2);
                        const char *tgt = is_f ? "185–230 Hz (≥165 Hz)" : (is_m ? "100–132 Hz (90–115 Hz)" : "145–175 Hz");
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target),
                                 "%.0f Hz (%s) · P10 %.0f Hz (%s)  →  %s",
                                 r->f0_median, f0_note, r->f0_p10, p10_note, tgt);
                    }
                } else if (strcmp(it->key, "vtl") == 0) {
                    if (is_nb && nb_vtl_dir > 0) {
                        t_str = vga_nb_dir_str(1, li, 0); w_str = vga_nb_dir_str(1, li, 1); ex_str = vga_nb_dir_str(1, li, 2);
                    } else {
                        int sl = is_f ? 1 : (is_m ? 4 : 7);
                        t_str = vga_coach_str(sl, li, 0); w_str = vga_coach_str(sl, li, 1); ex_str = vga_coach_str(sl, li, 2);
                    }
                    char cvtl[32], cf3[32];
                    if (r->vtl_cm > 0.0) snprintf(cvtl, sizeof(cvtl), "%.2f cm", r->vtl_cm); else snprintf(cvtl, sizeof(cvtl), "--");
                    if (r->f3_median > 0.0) snprintf(cf3, sizeof(cf3), "%.0f Hz", r->f3_median); else snprintf(cf3, sizeof(cf3), "--");
                    const char *tgt = is_f ? "14.3–15.2 cm · ≥2850 Hz" : (is_m ? "16.8–17.8 cm · ≤2550 Hz" : "15.3–16.3 cm · 2600–2780 Hz");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target), "VTL %s · F3 %s  →  %s", cvtl, cf3, tgt);
                } else if (strcmp(it->key, "vowel") == 0) {
                    if (is_nb && nb_vw_dir > 0) {
                        t_str = vga_nb_dir_str(2, li, 0); w_str = vga_nb_dir_str(2, li, 1); ex_str = vga_nb_dir_str(2, li, 2);
                    } else {
                        int sl = is_f ? 2 : (is_m ? 5 : 8);
                        t_str = vga_coach_str(sl, li, 0); w_str = vga_coach_str(sl, li, 1); ex_str = vga_coach_str(sl, li, 2);
                    }
                    char cf1[24], cf2[24];
                    if (r->f1_open_median > 0.0) snprintf(cf1, sizeof(cf1), "%.0f Hz", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
                    if (r->f2_p75 > 0.0) snprintf(cf2, sizeof(cf2), "%.0f Hz", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
                    const char *tgt = is_f ? "F1 ≥660 · F2 ≥1760 Hz" : (is_m ? "F1 ≤630 · F2 ≤1580 Hz" : "F1 620–680 · F2 1550–1700 Hz");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target), "F1 %s · F2 %s  →  %s", cf1, cf2, tgt);
                } else if (strcmp(it->key, "glottal") == 0) {
                    if (is_m && m_fry_only) {
                        t_str = vga_coach_dir2_str(0, li, 0); w_str = vga_coach_dir2_str(0, li, 1); ex_str = vga_coach_dir2_str(0, li, 2);
                    } else if (is_f && f_fry_only) {
                        t_str = vga_coach_dir2_str(1, li, 0); w_str = vga_coach_dir2_str(1, li, 1); ex_str = vga_coach_dir2_str(1, li, 2);
                    } else if (is_nb && nb_gl_dir < 0) {
                        t_str = vga_nb_dir_str(3, li, 0); w_str = vga_nb_dir_str(3, li, 1); ex_str = vga_nb_dir_str(3, li, 2);
                    } else {
                        int esl = is_f ? 0 : (is_m ? 3 : 6);
                        t_str = vga_coach_extra_str(esl, li, 0); w_str = vga_coach_extra_str(esl, li, 1); ex_str = vga_coach_extra_str(esl, li, 2);
                    }
                    char chh[24];
                    if (r->has_h1_h2) snprintf(chh, sizeof(chh), "%+.1f dB", r->h1_h2_median_db); else snprintf(chh, sizeof(chh), "--");
                    if (is_m) {
                        if (m_fry_only) {
                            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "Fry %.1f%% (H1–H2 %s)  →  Fry <12%%", r->vocal_fry_pct, chh);
                        } else {
                            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "H1–H2 %s  →  -1.5 .. +2.5 dB", chh);
                        }
                    } else if (is_f && f_fry_only) {
                        if (r->scores.has_prob[3]) {
                            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "Fry %.1f%% (H1–H2 %s)  →  Fry <3%%", r->vocal_fry_pct, chh);
                        } else {
                            snprintf(it->current_vs_target, sizeof(it->current_vs_target), "Fry %.1f%%  →  Fry <3%%", r->vocal_fry_pct);
                        }
                    } else if (!r->has_h1_h2) {
                        const char *ftgt = is_f ? "Fry <3%" : "Fry <4%";
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target), "Fry %.1f%%  →  %s", r->vocal_fry_pct, ftgt);
                    } else {
                        const char *tgt = is_f ? "+3 .. +7 dB · Fry <3%" : "+1.5 .. +4.5 dB · Fry <4%";
                        snprintf(it->current_vs_target, sizeof(it->current_vs_target), "H1–H2 %s · Fry %.1f%%  →  %s", chh, r->vocal_fry_pct, tgt);
                    }
                } else if (strcmp(it->key, "sibilant") == 0) {
                    if (is_nb && nb_sib_dir < 0) {
                        t_str = vga_coach_dir2_str(2, li, 0); w_str = vga_coach_dir2_str(2, li, 1); ex_str = vga_coach_dir2_str(2, li, 2);
                    } else if (is_nb && nb_sib_dir > 0) {
                        t_str = vga_coach_dir2_str(3, li, 0); w_str = vga_coach_dir2_str(3, li, 1); ex_str = vga_coach_dir2_str(3, li, 2);
                    } else {
                        int esl = is_f ? 1 : (is_m ? 4 : 7);
                        t_str = vga_coach_extra_str(esl, li, 0); w_str = vga_coach_extra_str(esl, li, 1); ex_str = vga_coach_extra_str(esl, li, 2);
                    }
                    const char *tgt = is_f ? "7,200–8,400 Hz" : (is_m ? "5,000–6,200 Hz" : "6,000–7,100 Hz");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target), "/s/ %.0f Hz  →  %s", r->sibilant_cog_hz, tgt);
                } else if (strcmp(it->key, "prosody") == 0) {
                    if (is_nb && nb_pros_dir < 0) {
                        t_str = vga_coach_dir2_str(4, li, 0); w_str = vga_coach_dir2_str(4, li, 1); ex_str = vga_coach_dir2_str(4, li, 2);
                    } else if (is_nb && nb_pros_dir > 0) {
                        t_str = vga_coach_dir2_str(5, li, 0); w_str = vga_coach_dir2_str(5, li, 1); ex_str = vga_coach_dir2_str(5, li, 2);
                    } else {
                        int esl = is_f ? 2 : (is_m ? 5 : 8);
                        t_str = vga_coach_extra_str(esl, li, 0); w_str = vga_coach_extra_str(esl, li, 1); ex_str = vga_coach_extra_str(esl, li, 2);
                    }
                    const char *tgt = is_f ? "±2.2–3.8 st" : (is_m ? "±1.3–2.5 st" : "±1.8–2.8 st");
                    snprintf(it->current_vs_target, sizeof(it->current_vs_target), "±%.1f st  →  %s", r->f0_std_st, tgt);
                }
            }

            if (t_str && t_str[0]) snprintf(it->title, sizeof(it->title), "%s", t_str);
            if (w_str && w_str[0]) snprintf(it->what_to_do, sizeof(it->what_to_do), "%s", w_str);
            snprintf(it->exercise_title, sizeof(it->exercise_title), "%s", vga_ui(li, U_DRILL_LBL));
            if (ex_str && ex_str[0]) snprintf(it->exercise_steps, sizeof(it->exercise_steps), "%s", ex_str);
        }
    }

    /* Sort: high -> medium -> strength */
    int out_idx = 0;
    const char *ranks[3] = {"high", "medium", "strength"};
    for (int rk = 0; rk < 3; ++rk) {
        for (int i = 0; i < n; ++i) {
            if (strcmp(raw[i].priority, ranks[rk]) == 0 && out_idx < max_items) {
                out_items[out_idx++] = raw[i];
            }
        }
    }
    free(raw);
    return out_idx;
}

/* Dynamic growable string builder */
typedef struct {
    char *data;
    size_t len;
    size_t cap;
    int failed;
} VgaStrBuf;

static void vga_sb_init(VgaStrBuf *sb, size_t init_cap) {
    sb->cap = init_cap > 256 ? init_cap : 256;
    sb->data = (char *)malloc(sb->cap);
    sb->len = 0;
    sb->failed = (sb->data == NULL) ? 1 : 0;
    if (sb->data) sb->data[0] = '\0';
}

static char *vga_sb_finish(VgaStrBuf *sb) {
    if (sb->failed) {
        free(sb->data);
        sb->data = NULL;
        sb->len = 0;
        sb->cap = 0;
        return NULL;
    }
    return sb->data;
}

static int vga_sb_reserve(VgaStrBuf *sb, size_t extra) {
    if (!sb->data || sb->failed) return 0;
    if (sb->len < sb->cap && extra < sb->cap - sb->len) return 1;
    if (extra > ((size_t)-1) - sb->len - 1U) { sb->failed = 1; return 0; }
    size_t need = sb->len + extra + 1U;
    size_t nc = sb->cap;
    while (nc < need) {
        if (nc > ((size_t)-1) / 2U) {
            nc = need;
            break;
        }
        nc *= 2U;
    }
    char *nb = (char *)realloc(sb->data, nc);
    if (!nb) { sb->failed = 1; return 0; }
    sb->data = nb;
    sb->cap = nc;
    return 1;
}

static void vga_sb_append_len(VgaStrBuf *sb, const char *s, size_t add) {
    if (!sb->data || sb->failed || !s || add == 0) return;
    if (!vga_sb_reserve(sb, add)) return;
    memcpy(sb->data + sb->len, s, add);
    sb->len += add;
    sb->data[sb->len] = '\0';
}

static void vga_sb_append(VgaStrBuf *sb, const char *s) {
    if (s) vga_sb_append_len(sb, s, strlen(s));
}

static size_t vga_sb_vprintf_impl(VgaStrBuf *sb, const char *fmt, va_list ap) {
    if (!sb->data || sb->failed || !fmt) return 0;
    if (!vga_sb_reserve(sb, 2048)) return 0;
    size_t avail = sb->cap - sb->len;
    va_list ap_copy;
    va_copy(ap_copy, ap);
    int n = vsnprintf(sb->data + sb->len, avail, fmt, ap_copy);
    va_end(ap_copy);
    if (n < 0) {
        sb->failed = 1;
        sb->data[sb->len] = '\0';
        return 0;
    }
    if ((size_t)n >= avail) {
        if (!vga_sb_reserve(sb, (size_t)n + 1U)) {
            sb->data[sb->len] = '\0';
            return 0;
        }
        avail = sb->cap - sb->len;
        va_copy(ap_copy, ap);
        n = vsnprintf(sb->data + sb->len, avail, fmt, ap_copy);
        va_end(ap_copy);
        if (n < 0 || (size_t)n >= avail) {
            sb->failed = 1;
            sb->data[sb->len] = '\0';
            return 0;
        }
    }
    size_t adv = (size_t)n;
    sb->len += adv;
    sb->data[sb->len] = '\0';
    return adv;
}

static void vga_sb_printf(VgaStrBuf *sb, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    (void)vga_sb_vprintf_impl(sb, fmt, ap);
    va_end(ap);
}

/* Locale-independent numeric JSON printf: normalizes any LC_NUMERIC decimal comma (digit,digit)
   to '.' (all JSON delimiter commas in format strings are followed by whitespace/newline). */
static void vga_sb_printf_json(VgaStrBuf *sb, const char *fmt, ...) {
    size_t start = sb->len;
    va_list ap;
    va_start(ap, fmt);
    size_t adv = vga_sb_vprintf_impl(sb, fmt, ap);
    va_end(ap);
    if (adv >= 3 && sb->data && !sb->failed) {
        char *p = sb->data + start;
        for (size_t i = 1; i + 1 < adv; ++i) {
            if (p[i] == ',' && p[i - 1] >= '0' && p[i - 1] <= '9' && p[i + 1] >= '0' && p[i + 1] <= '9') {
                p[i] = '.';
            }
        }
    }
}

static void vga_sb_json_str(VgaStrBuf *sb, const char *s) {
    vga_sb_append_len(sb, "\"", 1);
    if (s) {
        const unsigned char *p = (const unsigned char *)s;
        while (*p) {
            const unsigned char *run = p;
            while (*p >= 0x20 && *p != '"' && *p != '\\') ++p;
            if (p > run) {
                vga_sb_append_len(sb, (const char *)run, (size_t)(p - run));
            }
            if (!*p) break;
            if (*p == '"') vga_sb_append_len(sb, "\\\"", 2);
            else if (*p == '\\') vga_sb_append_len(sb, "\\\\", 2);
            else if (*p == '\n') vga_sb_append_len(sb, "\\n", 2);
            else if (*p == '\r') vga_sb_append_len(sb, "\\r", 2);
            else if (*p == '\t') vga_sb_append_len(sb, "\\t", 2);
            else vga_sb_printf(sb, "\\u%04x", (unsigned)*p);
            ++p;
        }
    }
    vga_sb_append_len(sb, "\"", 1);
}

static void vga_build_pillar_text(
    const VgaResult *r, int idx, const char *lang, const char *expl_mode,
    char *out_name, int n_cap, char *out_short, int s_cap,
    char *out_status, int st_cap, char *out_meas, int m_cap,
    char *out_norms, int nr_cap, char *out_interp, int i_cap
) {
    if (!r || idx < 0 || idx >= 5 || !out_name || n_cap <= 0 || !out_short || s_cap <= 0 ||
        !out_status || st_cap <= 0 || !out_meas || m_cap <= 0 || !out_norms || nr_cap <= 0 || !out_interp || i_cap <= 0) {
        return;
    }
    int li = vga_lang_idx(lang);
    int beg = (expl_mode && strcmp(expl_mode, "beginner") == 0);
    int exp_only = (expl_mode && strcmp(expl_mode, "expert") == 0);
    double p = r->scores.probs[idx];
    int has = r->scores.has_prob[idx];
    int bi = !has ? 4 : (p >= 0.62 ? 1 : (p <= 0.38 ? 3 : 2));
    const char *na_s = vga_ui(li, U_NA);

    snprintf(out_name, (size_t)n_cap, "%s", VGA_PILLAR_NAME[idx][li]);
    snprintf(out_short, (size_t)s_cap, "%s", vga_ui(li, U_AX_PITCH + idx));
    snprintf(out_norms, (size_t)nr_cap, "%s", VGA_PILLAR_NORMS[idx][li]);

    if (idx == 0) {
        snprintf(out_status, (size_t)st_cap, "%s", vga_ui(li, U_ACTIVE));
        if (beg) snprintf(out_meas, (size_t)m_cap, VGA_MEAS_FMT_PITCH_BEG[li], r->f0_median, r->f0_p10, r->f0_p90);
        else snprintf(out_meas, (size_t)m_cap, "%s %.1f Hz (P10-P90: %.0f-%.0f Hz, sigma=%.1f st)", VGA_MD_LBL[5][li], r->f0_median, r->f0_p10, r->f0_p90, r->f0_std_st);
    } else if (idx == 1) {
        snprintf(out_status, (size_t)st_cap, "%s", has ? (r->effective_bandwidth_hz >= 5000 ? vga_ui(li, U_ACTIVE) : vga_ui(li, U_LIMITED)) : na_s);
        char cf3[24], cf4[24], cvtl[24];
        if (r->f3_median > 0) snprintf(cf3, sizeof(cf3), "%.0f Hz", r->f3_median); else snprintf(cf3, sizeof(cf3), "%s", na_s);
        if (r->f4_median > 0) snprintf(cf4, sizeof(cf4), "%.0f Hz", r->f4_median); else snprintf(cf4, sizeof(cf4), "%s", na_s);
        if (r->vtl_cm > 0) snprintf(cvtl, sizeof(cvtl), "%.2f cm", r->vtl_cm); else snprintf(cvtl, sizeof(cvtl), "%s", na_s);
        if (!has) snprintf(out_meas, (size_t)m_cap, "%s", VGA_PILLAR_MSG[1][4][li]);
        else if (beg) {
            if (r->vtl_cm > 0) snprintf(out_meas, (size_t)m_cap, "VTL: %s", cvtl);
            else snprintf(out_meas, (size_t)m_cap, "F3: %s", cf3);
        }
        else snprintf(out_meas, (size_t)m_cap, "F3=%s, F4=%s, VTL=%s", cf3, cf4, cvtl);
    } else if (idx == 2) {
        snprintf(out_status, (size_t)st_cap, "%s", has ? vga_ui(li, U_ACTIVE) : na_s);
        char cf1[24], cf2[24];
        if (r->f1_open_median > 0) snprintf(cf1, sizeof(cf1), "%.0f", r->f1_open_median); else snprintf(cf1, sizeof(cf1), "--");
        if (r->f2_p75 > 0) snprintf(cf2, sizeof(cf2), "%.0f", r->f2_p75); else snprintf(cf2, sizeof(cf2), "--");
        if (!has) snprintf(out_meas, (size_t)m_cap, "%s", VGA_PILLAR_MSG[2][4][li]);
        else snprintf(out_meas, (size_t)m_cap, "F1=%s Hz, F2 (P75)=%s Hz", cf1, cf2);
    } else if (idx == 3) {
        snprintf(out_status, (size_t)st_cap, "%s", has ? vga_ui(li, U_ACTIVE) : na_s);
        char chnr[24];
        if (r->hnr_median_db > -90.0) snprintf(chnr, sizeof(chnr), "%.1f dB", r->hnr_median_db); else snprintf(chnr, sizeof(chnr), "%s", na_s);
        if (has) snprintf(out_meas, (size_t)m_cap, "H1-H2=%+.2f dB (HNR=%s)", r->h1_h2_median_db, chnr);
        else snprintf(out_meas, (size_t)m_cap, "HNR=%s (%s)", chnr, na_s);
    } else {
        snprintf(out_status, (size_t)st_cap, "%s", has ? vga_ui(li, U_ACTIVE) : na_s);
        if (has) snprintf(out_meas, (size_t)m_cap, "CoG=%.0f Hz (Peak %.0f Hz) [%d]", r->sibilant_cog_hz, r->sibilant_peak_hz, r->sibilant_frames);
        else if (r->effective_bandwidth_hz < 9200) snprintf(out_meas, (size_t)m_cap, "BW %d Hz (<9.2 kHz)", r->effective_bandwidth_hz);
        else snprintf(out_meas, (size_t)m_cap, "%s (%d)", vga_ui(li, U_NOT_MEASURED), r->sibilant_frames);
    }

    const char *expl = VGA_PILLAR_MSG[idx][0][li];
    const char *interp = (idx == 4 && !has && r->effective_bandwidth_hz < 9200)
        ? VGA_PILLAR_SIB_LOW_BW[li]
        : VGA_PILLAR_MSG[idx][bi][li];
    if (exp_only) snprintf(out_interp, (size_t)i_cap, "%s", interp);
    else snprintf(out_interp, (size_t)i_cap, "%s %s", expl, interp);
}

static const char *vga_get_passage_title(const char *lang, int idx) {
    int li = vga_lang_idx(lang);
    int pi = (idx >= 0 && idx < 4) ? idx : 3;
    return VGA_PASSAGE_TITLES[pi][li];
}

static const char *vga_get_passage_body(const char *lang, int idx) {
    int li = vga_lang_idx(lang);
    int pi = (idx >= 0 && idx < 4) ? idx : 3;
    return VGA_PASSAGE_BODIES[pi][li];
}

static void vga_strip_end_punct(const char *src, char *dst, size_t cap) {
    snprintf(dst, cap, "%s", src ? src : "");
    size_t n = strlen(dst);
    while (n > 0 && dst[n - 1] == '.') dst[--n] = '\0';
    if (n >= 3 && (unsigned char)dst[n - 3] == 0xE3 && (unsigned char)dst[n - 2] == 0x80 && (unsigned char)dst[n - 1] == 0x82) {
        dst[n - 3] = '\0';
    } else if (n >= 3 && (unsigned char)dst[n - 3] == 0xEF && (unsigned char)dst[n - 2] == 0xBC && (unsigned char)dst[n - 1] == 0x8E) {
        dst[n - 3] = '\0';
    }
}

static void vga_build_beginner_summary(const VgaResult *r, const char *lang, char *bsum, int cap) {
    if (!bsum || cap <= 0) return;
    bsum[0] = '\0';
    if (!r) return;
    int li = vga_lang_idx(lang);
    const char *verdict = vga_tr_verdict(r->scores.verdict_code, lang);
    const char *conf = vga_tr_conf(r->scores.conf_code, lang);
    double p0 = r->scores.probs[0];
    const char *p_band_raw = (p0 >= 0.62) ? VGA_PILLAR_MSG[0][1][li]
                           : (p0 <= 0.38 ? VGA_PILLAR_MSG[0][3][li] : VGA_PILLAR_MSG[0][2][li]);
    char *scratch = (char *)malloc(1024);
    if (!scratch) {
        snprintf(bsum, (size_t)cap, VGA_SUM_LINE1[li], r->female_pct, r->male_pct, verdict, conf);
        return;
    }
    char *p_band = scratch;
    char *v_band = scratch + 340;
    char *extra  = scratch + 680;
    extra[0] = '\0';
    vga_strip_end_punct(p_band_raw, p_band, 340);
    int pos = snprintf(bsum, (size_t)cap, VGA_SUM_LINE1[li], r->female_pct, r->male_pct, verdict, conf);
    if (pos < 0 || pos >= cap) pos = cap - 1;
    if (pos < cap - 1) {
        int adv = snprintf(bsum + pos, (size_t)(cap - pos), VGA_SUM_PITCH_FMT[li], r->f0_median, p_band);
        if (adv > 0) pos += adv;
        if (pos >= cap) pos = cap - 1;
    }
    if (r->scores.has_prob[1] && r->vtl_cm > 0.0 && pos < cap - 1) {
        double p1 = r->scores.probs[1];
        const char *v_band_raw = (p1 >= 0.62) ? VGA_PILLAR_MSG[1][1][li]
                               : (p1 <= 0.38 ? VGA_PILLAR_MSG[1][3][li] : VGA_PILLAR_MSG[1][2][li]);
        vga_strip_end_punct(v_band_raw, v_band, 340);
        int adv = snprintf(bsum + pos, (size_t)(cap - pos), VGA_SUM_VTL_FMT[li], r->vtl_cm, v_band);
        if (adv > 0) pos += adv;
        if (pos >= cap) pos = cap - 1;
    }
    int epos = 0;
    if (r->has_h1_h2) {
        int adv = snprintf(extra + epos, 340U - (size_t)epos, "%s (%+.1f dB)", vga_ui(li, U_AX_SOFT), r->h1_h2_median_db);
        if (adv > 0) { epos += adv; if (epos >= 340) epos = 339; }
    }
    if (r->sibilant_cog_hz > 0.0 && epos < 339) {
        int adv = snprintf(extra + epos, 340U - (size_t)epos, "%s%s %.0f Hz", epos > 0 ? VGA_JOIN_AND[li] : "", vga_ui(li, U_AX_SIB), r->sibilant_cog_hz);
        if (adv > 0) epos += adv;
    }
    if (epos > 0 && pos < cap - 1) {
        snprintf(bsum + pos, (size_t)(cap - pos), "%s%s%s", VGA_SUM_CLUES_PFX[li], extra, (li == 9 || li == 10) ? "\xE3\x80\x82" : ".");
    }
    free(scratch);
}

static inline double vga_json_fin(double v) {
    return isfinite(v) ? v : 0.0;
}

static char *vga_format_json(
    const VgaResult *r, const char *lang, const char *expl_mode,
    const char *identity, double proc_ms, int include_arrays
) {
    if (!r) return NULL;
    VgaStrBuf sb;
    vga_sb_init(&sb, 16384);
    int li = vga_lang_idx(lang);
    const char *verdict = vga_tr_verdict(r->scores.verdict_code, lang);
    const char *conf = vga_tr_conf(r->scores.conf_code, lang);
    char f0_note[16];
    vga_hz_to_note(r->f0_median, f0_note, sizeof(f0_note));

    vga_sb_append(&sb, "{\n  \"metadata\": {\n");
    vga_sb_append(&sb, "    \"filename\": "); vga_sb_json_str(&sb, r->filename); vga_sb_append(&sb, ",\n");
    vga_sb_append(&sb, "    \"format_name\": "); vga_sb_json_str(&sb, r->format_name); vga_sb_append(&sb, ",\n");
    vga_sb_append(&sb, "    \"codec\": "); vga_sb_json_str(&sb, r->codec); vga_sb_append(&sb, ",\n");
    vga_sb_printf_json(&sb, "    \"total_duration_s\": %.2f,\n    \"analyzed_duration_s\": %.2f,\n", vga_json_fin(r->total_duration_s), vga_json_fin(r->analyzed_duration_s));
    vga_sb_printf_json(&sb, "    \"orig_sample_rate\": %d,\n    \"orig_channels\": %d,\n    \"bit_rate\": %d,\n", r->orig_sr, r->orig_ch, r->bit_rate);
    vga_sb_printf_json(&sb, "    \"orig_peak_dbfs\": %.1f,\n    \"orig_rms_dbfs\": %.1f,\n    \"clipped_pct\": %.3f,\n", vga_json_fin(r->orig_peak_dbfs), vga_json_fin(r->orig_rms_dbfs), vga_json_fin(r->clipped_pct));
    vga_sb_printf_json(&sb, "    \"snr_db\": %.1f,\n    \"effective_bandwidth_hz\": %d,\n    \"gain_applied_db\": %.1f,\n    \"noise_reduced\": %s\n  },\n",
                  vga_json_fin(r->snr_db), r->effective_bandwidth_hz, vga_json_fin(r->gain_applied_db), r->noise_reduced ? "true" : "false");

    vga_sb_append(&sb, "  \"verdict_code\": "); vga_sb_json_str(&sb, r->scores.verdict_code); vga_sb_append(&sb, ",\n");
    vga_sb_append(&sb, "  \"confidence_code\": "); vga_sb_json_str(&sb, r->scores.conf_code); vga_sb_append(&sb, ",\n");
    vga_sb_append(&sb, "  \"verdict\": "); vga_sb_json_str(&sb, verdict); vga_sb_append(&sb, ",\n");
    vga_sb_append(&sb, "  \"confidence_label\": "); vga_sb_json_str(&sb, conf); vga_sb_append(&sb, ",\n");
    vga_sb_printf_json(&sb, "  \"female_pct\": %.1f,\n  \"male_pct\": %.1f,\n", vga_json_fin(r->female_pct), vga_json_fin(r->male_pct));
    vga_sb_printf_json(&sb, "  \"voiced_frames_total\": %d,\n  \"modal_voiced_frames\": %d,\n  \"clean_vowel_frames\": %d,\n", r->voiced_frames_total, r->modal_voiced_frames, r->clean_vowel_frames);
    vga_sb_printf_json(&sb, "  \"voiced_duration_s\": %.2f,\n  \"vocal_fry_pct\": %.1f,\n  \"octave_corrections_count\": %d,\n", vga_json_fin(r->voiced_duration_s), vga_json_fin(r->vocal_fry_pct), r->octave_corrections_count);

    vga_sb_printf_json(&sb, "  \"f0_median\": %.1f,\n  \"f0_note\": \"%s\",\n  \"f0_mean\": %.1f,\n  \"f0_std_hz\": %.1f,\n  \"f0_std_st\": %.2f,\n",
                  vga_json_fin(r->f0_median), f0_note, vga_json_fin(r->f0_mean), vga_json_fin(r->f0_std_hz), vga_json_fin(r->f0_std_st));
    vga_sb_printf_json(&sb, "  \"f0_p10\": %.1f,\n  \"f0_p25\": %.1f,\n  \"f0_p75\": %.1f,\n  \"f0_p90\": %.1f,\n  \"f0_min\": %.1f,\n  \"f0_max\": %.1f,\n",
                  vga_json_fin(r->f0_p10), vga_json_fin(r->f0_p25), vga_json_fin(r->f0_p75), vga_json_fin(r->f0_p90), vga_json_fin(r->f0_min), vga_json_fin(r->f0_max));
    vga_sb_printf_json(&sb, "  \"jitter_local_pct\": %.2f,\n  \"shimmer_local_pct\": %.2f,\n", vga_json_fin(r->jitter_local_pct), vga_json_fin(r->shimmer_local_pct));

    if (isfinite(r->f1_median) && r->f1_median > 0) vga_sb_printf_json(&sb, "  \"f1_median\": %.1f,\n", r->f1_median); else vga_sb_append(&sb, "  \"f1_median\": null,\n");
    if (isfinite(r->f2_median) && r->f2_median > 0) vga_sb_printf_json(&sb, "  \"f2_median\": %.1f,\n", r->f2_median); else vga_sb_append(&sb, "  \"f2_median\": null,\n");
    if (isfinite(r->f3_median) && r->f3_median > 0) vga_sb_printf_json(&sb, "  \"f3_median\": %.1f,\n", r->f3_median); else vga_sb_append(&sb, "  \"f3_median\": null,\n");
    if (isfinite(r->f4_median) && r->f4_median > 0) vga_sb_printf_json(&sb, "  \"f4_median\": %.1f,\n", r->f4_median); else vga_sb_append(&sb, "  \"f4_median\": null,\n");
    if (isfinite(r->delta_f_hz) && r->delta_f_hz > 0) vga_sb_printf_json(&sb, "  \"delta_f_hz\": %.1f,\n", r->delta_f_hz); else vga_sb_append(&sb, "  \"delta_f_hz\": null,\n");
    if (isfinite(r->vtl_cm) && r->vtl_cm > 0) vga_sb_printf_json(&sb, "  \"vtl_cm\": %.2f,\n", r->vtl_cm); else vga_sb_append(&sb, "  \"vtl_cm\": null,\n");
    if (isfinite(r->f1_open_median) && r->f1_open_median > 0) vga_sb_printf_json(&sb, "  \"f1_open_median\": %.1f,\n", r->f1_open_median); else vga_sb_append(&sb, "  \"f1_open_median\": null,\n");
    if (isfinite(r->f2_front_median) && r->f2_front_median > 0) vga_sb_printf_json(&sb, "  \"f2_front_median\": %.1f,\n", r->f2_front_median); else vga_sb_append(&sb, "  \"f2_front_median\": null,\n");
    if (isfinite(r->f2_p75) && r->f2_p75 > 0) vga_sb_printf_json(&sb, "  \"f2_p75\": %.1f,\n", r->f2_p75); else vga_sb_append(&sb, "  \"f2_p75\": null,\n");

    if (r->has_h1_h2 && isfinite(r->h1_h2_median_db) && isfinite(r->h1_h2_mean_db)) vga_sb_printf_json(&sb, "  \"h1_h2_median_db\": %.2f,\n  \"h1_h2_mean_db\": %.2f,\n", r->h1_h2_median_db, r->h1_h2_mean_db);
    else vga_sb_append(&sb, "  \"h1_h2_median_db\": null,\n  \"h1_h2_mean_db\": null,\n");
    if (r->has_h1_a3 && isfinite(r->h1_a3_median_db)) vga_sb_printf_json(&sb, "  \"h1_a3_median_db\": %.2f,\n", r->h1_a3_median_db);
    else vga_sb_append(&sb, "  \"h1_a3_median_db\": null,\n");
    if (isfinite(r->hnr_median_db) && r->hnr_median_db > -90.0) vga_sb_printf_json(&sb, "  \"hnr_median_db\": %.1f,\n", r->hnr_median_db);
    else vga_sb_append(&sb, "  \"hnr_median_db\": null,\n");
    vga_sb_printf_json(&sb, "  \"sibilant_frames\": %d,\n", r->sibilant_frames);
    if (isfinite(r->sibilant_cog_hz) && isfinite(r->sibilant_peak_hz) && r->sibilant_cog_hz > 0) vga_sb_printf_json(&sb, "  \"sibilant_cog_hz\": %.0f,\n  \"sibilant_peak_hz\": %.0f,\n", r->sibilant_cog_hz, r->sibilant_peak_hz);
    else vga_sb_append(&sb, "  \"sibilant_cog_hz\": null,\n  \"sibilant_peak_hz\": null,\n");
    vga_sb_printf_json(&sb, "  \"processing_time_ms\": %.1f,\n  \"dsp_backend_mode\": \"Native Compiled C (Standalone)\",\n", vga_json_fin(proc_ms));

    /* Heap scratch block keeps MS-ABI stack frame well below 1 KB */
    typedef struct {
        char bsum[1408];
        char pn[224], ps[64], pst[64], pm[320], pnr[320], pi[640];
        char msg[320];
    } VgaJsonFmtWork;
    VgaJsonFmtWork *jw = (VgaJsonFmtWork *)calloc(1, sizeof(VgaJsonFmtWork));
    if (!jw) { free(sb.data); return NULL; }

    /* Beginner Summary */
    vga_build_beginner_summary(r, lang, jw->bsum, sizeof(jw->bsum));
    vga_sb_append(&sb, "  \"beginner_summary\": "); vga_sb_json_str(&sb, jw->bsum); vga_sb_append(&sb, ",\n");

    /* Pillars */
    static const char *pids[5] = {"pitch", "vtl", "vowel", "glottal", "sibilant"};
    vga_sb_append(&sb, "  \"pillars\": [\n");
    for (int i = 0; i < 5; ++i) {
        vga_build_pillar_text(r, i, lang, expl_mode, jw->pn, sizeof(jw->pn), jw->ps, sizeof(jw->ps),
                              jw->pst, sizeof(jw->pst), jw->pm, sizeof(jw->pm), jw->pnr, sizeof(jw->pnr), jw->pi, sizeof(jw->pi));
        vga_sb_append(&sb, "    {\n      \"pillar_id\": "); vga_sb_json_str(&sb, pids[i]);
        vga_sb_append(&sb, ",\n      \"name\": "); vga_sb_json_str(&sb, jw->pn);
        vga_sb_append(&sb, ",\n      \"short_name\": "); vga_sb_json_str(&sb, jw->ps);
        if (r->scores.has_prob[i] && isfinite(r->scores.probs[i])) vga_sb_printf_json(&sb, ",\n      \"score_female_pct\": %.1f", round(r->scores.probs[i] * 1000.0) / 10.0);
        else vga_sb_append(&sb, ",\n      \"score_female_pct\": null");
        vga_sb_printf_json(&sb, ",\n      \"weight_pct\": %.1f", vga_json_fin(round(r->scores.norm_weights[i] * 1000.0) / 10.0));
        vga_sb_append(&sb, ",\n      \"status\": "); vga_sb_json_str(&sb, jw->pst);
        vga_sb_append(&sb, ",\n      \"measured_summary\": "); vga_sb_json_str(&sb, jw->pm);
        vga_sb_append(&sb, ",\n      \"reference_norms\": "); vga_sb_json_str(&sb, jw->pnr);
        vga_sb_append(&sb, ",\n      \"interpretation\": "); vga_sb_json_str(&sb, jw->pi);
        vga_sb_printf(&sb, "\n    }%s\n", (i < 4) ? "," : "");
    }
    vga_sb_append(&sb, "  ],\n");

    /* Coaching (strictly identity-gated!) */
    VgaCoachItem *coach = (VgaCoachItem *)calloc(8, sizeof(VgaCoachItem));
    int n_coach = coach ? vga_build_coaching(r, identity, lang, coach, 8) : 0;
    vga_sb_append(&sb, "  \"coaching\": [\n");
    for (int i = 0; i < n_coach; ++i) {
        vga_sb_append(&sb, "    {\"key\": "); vga_sb_json_str(&sb, coach[i].key);
        vga_sb_append(&sb, ", \"priority\": "); vga_sb_json_str(&sb, coach[i].priority);
        vga_sb_append(&sb, ", \"title\": "); vga_sb_json_str(&sb, coach[i].title);
        vga_sb_append(&sb, ", \"current_vs_target\": "); vga_sb_json_str(&sb, coach[i].current_vs_target);
        vga_sb_append(&sb, ", \"what_to_do\": "); vga_sb_json_str(&sb, coach[i].what_to_do);
        vga_sb_append(&sb, ", \"exercise_title\": "); vga_sb_json_str(&sb, coach[i].exercise_title);
        vga_sb_append(&sb, ", \"exercise_steps\": "); vga_sb_json_str(&sb, coach[i].exercise_steps);
        vga_sb_printf(&sb, ", \"suggested_prompt_idx\": %d}%s\n", coach[i].suggested_prompt_idx, (i < n_coach - 1) ? "," : "");
    }
    free(coach);
    vga_sb_append(&sb, "  ],\n");

    /* Diagnostics & Warnings */
    vga_sb_append(&sb, "  \"warnings\": [");
    int first_w = 1;
    if (r->clipped_pct > 0.5) {
        vga_sb_json_str(&sb, VGA_WARN_TBL[0][li]);
        first_w = 0;
    }
    if (r->snr_db < 10.0) {
        if (!first_w) vga_sb_append(&sb, ", ");
        vga_sb_json_str(&sb, VGA_WARN_TBL[1][li]);
        first_w = 0;
    }
    if (r->has_bimodal) {
        snprintf(jw->msg, sizeof(jw->msg), VGA_WARN_TBL[2][li],
                 r->bimodal_d, r->bimodal_pct1, r->bimodal_hz1, r->bimodal_pct2, r->bimodal_hz2);
        if (!first_w) vga_sb_append(&sb, ", ");
        vga_sb_json_str(&sb, jw->msg);
    }
    vga_sb_append(&sb, "],\n");

    vga_sb_append(&sb, "  \"diagnostics\": [");
    int first_d = 1;
    if (r->scores.has_prob[1] && fabs(r->scores.probs[0] - r->scores.probs[1]) >= 0.45) {
        snprintf(jw->msg, sizeof(jw->msg), VGA_DIAG_TBL[0][li],
                 r->scores.probs[0] * 100.0, r->scores.probs[1] * 100.0);
        vga_sb_json_str(&sb, jw->msg);
        first_d = 0;
    } else if (r->scores.has_prob[1] && r->scores.probs[0] >= 0.85 && r->scores.probs[1] >= 0.42 && r->scores.probs[1] <= 0.65) {
        if (!first_d) vga_sb_append(&sb, ", ");
        int has_soft = (r->scores.has_prob[3] && r->scores.probs[3] >= 0.60);
        int has_sib  = (r->scores.has_prob[4] && r->scores.probs[4] >= 0.60);
        int d_slot = (has_soft && has_sib) ? 1 : (has_soft ? 2 : (has_sib ? 3 : 4));
        vga_sb_json_str(&sb, VGA_DIAG_TBL[d_slot][li]);
        first_d = 0;
    } else if (r->scores.has_prob[1] && r->scores.probs[0] >= 0.75 && r->scores.probs[1] >= 0.75) {
        if (!first_d) vga_sb_append(&sb, ", ");
        int has_soft = (r->scores.has_prob[3] && r->scores.probs[3] >= 0.60);
        vga_sb_json_str(&sb, VGA_DIAG_TBL[has_soft ? 5 : 6][li]);
        first_d = 0;
    } else if (r->scores.has_prob[1] && r->scores.probs[0] <= 0.25 && r->scores.probs[1] <= 0.25) {
        if (!first_d) vga_sb_append(&sb, ", ");
        int has_soft = (r->scores.has_prob[3] && r->scores.probs[3] <= 0.40);
        vga_sb_json_str(&sb, has_soft ? VGA_DIAG_TBL[7][li] : VGA_DIAG_MALE_BASIC[li]);
        first_d = 0;
    }
    if (r->octave_corrections_count > 0) {
        snprintf(jw->msg, sizeof(jw->msg), VGA_DIAG_TBL[8][li], r->octave_corrections_count);
        if (!first_d) vga_sb_append(&sb, ", ");
        vga_sb_json_str(&sb, jw->msg);
        first_d = 0;
    }
    if (r->noise_reduced) {
        if (!first_d) vga_sb_append(&sb, ", ");
        vga_sb_json_str(&sb, VGA_DIAG_NOISE_REDUCED[li]);
        first_d = 0;
    }
    free(jw);
    vga_sb_append(&sb, "],\n");

    /* Timeline Segments */
    vga_sb_append(&sb, "  \"timeline_segments\": [\n");
    if (r->segments) {
        for (int i = 0; i < r->n_segments; ++i) {
            const VgaTimelineSeg *s = &r->segments[i];
            vga_sb_printf_json(&sb, "    {\"t_start\": %.2f, \"t_end\": %.2f, \"rms\": %.4f, ", vga_json_fin(s->t_start), vga_json_fin(s->t_end), vga_json_fin(s->rms));
            if (isfinite(s->f0_median) && s->f0_median > 0) vga_sb_printf_json(&sb, "\"f0_median\": %.1f, ", s->f0_median); else vga_sb_append(&sb, "\"f0_median\": null, ");
            if (isfinite(s->hnr_median) && s->hnr_median > -90.0) vga_sb_printf_json(&sb, "\"hnr_median\": %.1f, ", s->hnr_median); else vga_sb_append(&sb, "\"hnr_median\": null, ");
            if (isfinite(s->f1) && s->f1 > 0) vga_sb_printf_json(&sb, "\"f1\": %.0f, ", s->f1); else vga_sb_append(&sb, "\"f1\": null, ");
            if (isfinite(s->f2) && s->f2 > 0) vga_sb_printf_json(&sb, "\"f2\": %.0f, ", s->f2); else vga_sb_append(&sb, "\"f2\": null, ");
            if (isfinite(s->f3) && s->f3 > 0) vga_sb_printf_json(&sb, "\"f3\": %.0f, ", s->f3); else vga_sb_append(&sb, "\"f3\": null, ");
            if (isfinite(s->f4) && s->f4 > 0) vga_sb_printf_json(&sb, "\"f4\": %.0f, ", s->f4); else vga_sb_append(&sb, "\"f4\": null, ");
            if (isfinite(s->local_female_pct) && s->local_female_pct >= 0) vga_sb_printf_json(&sb, "\"local_female_pct\": %.1f}%s\n", s->local_female_pct, (i < r->n_segments - 1) ? "," : "");
            else vga_sb_printf(&sb, "\"local_female_pct\": null}%s\n", (i < r->n_segments - 1) ? "," : "");
        }
    }
    vga_sb_append(&sb, "  ]");

    if (include_arrays) {
        vga_sb_append(&sb, ",\n  \"pitch_curve\": [");
        int step = (r->n_pitch_curve > 1200) ? (r->n_pitch_curve / 1200) : 1;
        int first_p = 1;
        if (r->pitch_curve) {
            for (int i = 0; i < r->n_pitch_curve; i += step) {
                if (!first_p) vga_sb_append(&sb, ",");
                first_p = 0;
                if (isfinite(r->pitch_curve[i].f0) && r->pitch_curve[i].f0 > 0)
                    vga_sb_printf_json(&sb, "[%.2f, %.1f, %.3f]", vga_json_fin(r->pitch_curve[i].t), r->pitch_curve[i].f0, vga_json_fin(r->pitch_curve[i].rms));
                else
                    vga_sb_printf_json(&sb, "[%.2f, null, %.3f]", vga_json_fin(r->pitch_curve[i].t), vga_json_fin(r->pitch_curve[i].rms));
            }
        }
        vga_sb_append(&sb, "],\n  \"vowel_points\": [");
        int vstep = (r->n_vowel_points > 400) ? (r->n_vowel_points / 400) : 1;
        int first_vp = 1;
        if (r->vowel_points) {
            for (int i = 0; i < r->n_vowel_points; i += vstep) {
                if (!first_vp) vga_sb_append(&sb, ",");
                first_vp = 0;
                vga_sb_printf_json(&sb, "[%.0f, %.0f]", vga_json_fin(r->vowel_points[i].f1), vga_json_fin(r->vowel_points[i].f2));
            }
        }
        vga_sb_append(&sb, "],\n  \"modal_f0_values\": [");
        int mstep = (r->n_modal_f0 > 600) ? (r->n_modal_f0 / 600) : 1;
        int first_m = 1;
        if (r->modal_f0_values) {
            for (int i = 0; i < r->n_modal_f0; i += mstep) {
                if (!first_m) vga_sb_append(&sb, ",");
                first_m = 0;
                vga_sb_printf_json(&sb, "%.1f", vga_json_fin(r->modal_f0_values[i]));
            }
        }
        vga_sb_append(&sb, "]");
    }

    vga_sb_append(&sb, "\n}\n");
    return vga_sb_finish(&sb);
}

static void vga_sanitize_md_inline(const char *src, char *dst, size_t cap) {
    if (!dst || cap == 0) return;
    size_t o = 0;
    if (src) {
        for (size_t i = 0; src[i] && o + 1 < cap; ++i) {
            char c = src[i];
            if (c == '`' || c == '|') c = '_';
            else if (c == '\r' || c == '\n') c = ' ';
            dst[o++] = c;
        }
    }
    dst[o] = '\0';
}

static void vga_scrub_result_scalars(const VgaResult *src, VgaResult *dst) {
    *dst = *src;
    dst->total_duration_s = vga_json_fin(dst->total_duration_s);
    dst->analyzed_duration_s = vga_json_fin(dst->analyzed_duration_s);
    dst->orig_peak_dbfs = vga_json_fin(dst->orig_peak_dbfs);
    dst->orig_rms_dbfs = vga_json_fin(dst->orig_rms_dbfs);
    dst->clipped_pct = vga_json_fin(dst->clipped_pct);
    dst->snr_db = vga_json_fin(dst->snr_db);
    dst->gain_applied_db = vga_json_fin(dst->gain_applied_db);
    dst->female_pct = vga_json_fin(dst->female_pct);
    dst->male_pct = vga_json_fin(dst->male_pct);
    dst->voiced_duration_s = vga_json_fin(dst->voiced_duration_s);
    dst->vocal_fry_pct = vga_json_fin(dst->vocal_fry_pct);
    dst->f0_median = vga_json_fin(dst->f0_median);
    dst->f0_mean = vga_json_fin(dst->f0_mean);
    dst->f0_std_hz = vga_json_fin(dst->f0_std_hz);
    dst->f0_std_st = vga_json_fin(dst->f0_std_st);
    dst->f0_p10 = vga_json_fin(dst->f0_p10);
    dst->f0_p25 = vga_json_fin(dst->f0_p25);
    dst->f0_p75 = vga_json_fin(dst->f0_p75);
    dst->f0_p90 = vga_json_fin(dst->f0_p90);
    dst->f0_min = vga_json_fin(dst->f0_min);
    dst->f0_max = vga_json_fin(dst->f0_max);
    dst->jitter_local_pct = vga_json_fin(dst->jitter_local_pct);
    dst->shimmer_local_pct = vga_json_fin(dst->shimmer_local_pct);
    if (!isfinite(dst->f1_median)) dst->f1_median = -1.0;
    if (!isfinite(dst->f2_median)) dst->f2_median = -1.0;
    if (!isfinite(dst->f3_median)) dst->f3_median = -1.0;
    if (!isfinite(dst->f4_median)) dst->f4_median = -1.0;
    if (!isfinite(dst->delta_f_hz)) dst->delta_f_hz = -1.0;
    if (!isfinite(dst->vtl_cm)) dst->vtl_cm = -1.0;
    if (!isfinite(dst->f1_open_median)) dst->f1_open_median = -1.0;
    if (!isfinite(dst->f2_front_median)) dst->f2_front_median = -1.0;
    if (!isfinite(dst->f2_p75)) dst->f2_p75 = -1.0;
    if (!isfinite(dst->h1_h2_median_db) || !isfinite(dst->h1_h2_mean_db)) {
        dst->has_h1_h2 = 0;
        dst->h1_h2_median_db = 0.0;
        dst->h1_h2_mean_db = 0.0;
    }
    if (!isfinite(dst->h1_a3_median_db)) {
        dst->has_h1_a3 = 0;
        dst->h1_a3_median_db = 0.0;
    }
    if (!isfinite(dst->hnr_median_db)) dst->hnr_median_db = -100.0;
    if (!isfinite(dst->sibilant_cog_hz) || !isfinite(dst->sibilant_peak_hz)) {
        dst->sibilant_cog_hz = -1.0;
        dst->sibilant_peak_hz = -1.0;
    }
    for (int i = 0; i < 5; ++i) {
        if (!isfinite(dst->scores.probs[i])) {
            dst->scores.has_prob[i] = 0;
            dst->scores.probs[i] = 0.5;
        }
        dst->scores.norm_weights[i] = vga_json_fin(dst->scores.norm_weights[i]);
    }
}

static char *vga_format_markdown_dated(
    const VgaResult *r_in, const char *lang, const char *expl_mode, double proc_ms, const char *date_str
) {
    if (!r_in) return NULL;
    VgaResult *r = (VgaResult *)malloc(sizeof(VgaResult));
    if (!r) return NULL;
    vga_scrub_result_scalars(r_in, r);
    proc_ms = vga_json_fin(proc_ms);
    VgaStrBuf sb;
    vga_sb_init(&sb, 8192);
    int li = vga_lang_idx(lang);
    const char *na_s = vga_ui(li, U_NA);
    const char *verdict = vga_tr_verdict(r->scores.verdict_code, lang);
    const char *conf = vga_tr_conf(r->scores.conf_code, lang);
    char f0_note[16], safe_fn[260], safe_fmt[64], safe_codec[64], safe_date[96];
    vga_hz_to_note(r->f0_median, f0_note, sizeof(f0_note));
    vga_sanitize_md_inline(r->filename, safe_fn, sizeof(safe_fn));
    vga_sanitize_md_inline(r->format_name, safe_fmt, sizeof(safe_fmt));
    vga_sanitize_md_inline(r->codec, safe_codec, sizeof(safe_codec));
    vga_sanitize_md_inline(date_str ? date_str : "", safe_date, sizeof(safe_date));

    vga_sb_printf(&sb, "# %s (%s)\n**%s:** `%s`\n", vga_ui(li, U_APP_TITLE), VGA_APP_VERSION, VGA_MD_LBL[0][li], safe_fn);
    if (safe_date[0]) {
        vga_sb_printf(&sb, "**%s:** %s\n", vga_ui(li, U_RPT_DATE), safe_date);
    }
    vga_sb_printf(&sb, "**%s:** **%s** (%s)\n**%s / %s:** **%.1f%% %s** / **%.1f%% %s**\n\n",
                  VGA_MD_LBL[1][li], verdict, conf,
                  vga_ui(li, U_FEMALE_W), vga_ui(li, U_MALE_W),
                  r->female_pct, vga_ui(li, U_FEMALE_W), r->male_pct, vga_ui(li, U_MALE_W));
    vga_sb_printf(&sb, "## %s\n- **%s:** `%s` / `%s` (%d Hz, %d ch, %d kbps)\n- **%s:** %.2fs (%.2fs / %d)\n- **BW / SNR:** ~%d Hz | %.1f dB\n- **%s:** Native Compiled C (%.1f ms)\n",
                  vga_ui(li, U_DET_SEC1),
                  vga_ui(li, U_INPUT_WORD),
                  safe_fmt, safe_codec, r->orig_sr, r->orig_ch, r->bit_rate / 1000,
                  vga_ui(li, U_VOICED_WORD), r->total_duration_s, r->voiced_duration_s, r->voiced_frames_total,
                  r->effective_bandwidth_hz, r->snr_db, VGA_MD_LBL[4][li], proc_ms);
    if (r->noise_reduced) {
        vga_sb_printf(&sb, "- %s\n", VGA_DIAG_NOISE_REDUCED[li]);
    }
    vga_sb_append(&sb, "\n");
    vga_sb_printf(&sb, "## %s\n| %s | %s | %s | %% %s | %s |\n| :--- | :--- | :---: | :---: | :--- |\n",
                  vga_ui(li, U_TAB_OVERVIEW), VGA_MD_LBL[2][li], VGA_MD_LBL[3][li], vga_ui(li, U_WEIGHT), vga_ui(li, U_FEMALE_W), vga_ui(li, U_MEASURED));

    typedef struct {
        char pn[224], ps[64], pst[64], pm[320], pnr[320], pi[640];
    } VgaMdFmtWork;
    VgaMdFmtWork *mw = (VgaMdFmtWork *)calloc(1, sizeof(VgaMdFmtWork));
    if (mw) {
        for (int i = 0; i < 5; ++i) {
            vga_build_pillar_text(r, i, lang, expl_mode, mw->pn, sizeof(mw->pn), mw->ps, sizeof(mw->ps),
                                  mw->pst, sizeof(mw->pst), mw->pm, sizeof(mw->pm), mw->pnr, sizeof(mw->pnr), mw->pi, sizeof(mw->pi));
            vga_sanitize_md_inline(mw->pn, mw->pn, sizeof(mw->pn));
            vga_sanitize_md_inline(mw->pst, mw->pst, sizeof(mw->pst));
            vga_sanitize_md_inline(mw->pm, mw->pm, sizeof(mw->pm));
            vga_sanitize_md_inline(mw->pi, mw->pi, sizeof(mw->pi));
            char pct[24];
            if (r->scores.has_prob[i]) snprintf(pct, sizeof(pct), "%.1f%%", round(r->scores.probs[i] * 1000.0) / 10.0);
            else snprintf(pct, sizeof(pct), "%s", na_s);
            vga_sb_printf(&sb, "| %s | %s | %.1f%% | %s | %s — %s |\n",
                          mw->pn, mw->pst, round(r->scores.norm_weights[i] * 1000.0) / 10.0, pct, mw->pm, mw->pi);
        }
        free(mw);
    }

    char s_f1[24], s_f2[24], s_f3[24], s_f4[24], s_vtl[24], s_hh[24], s_hnr[24], s_sib[24];
    if (r->f1_median > 0) snprintf(s_f1, sizeof(s_f1), "%.0f Hz", r->f1_median); else snprintf(s_f1, sizeof(s_f1), "%s", na_s);
    if (r->f2_median > 0) snprintf(s_f2, sizeof(s_f2), "%.0f Hz", r->f2_median); else snprintf(s_f2, sizeof(s_f2), "%s", na_s);
    if (r->f3_median > 0) snprintf(s_f3, sizeof(s_f3), "%.0f Hz", r->f3_median); else snprintf(s_f3, sizeof(s_f3), "%s", na_s);
    if (r->f4_median > 0) snprintf(s_f4, sizeof(s_f4), "%.0f Hz", r->f4_median); else snprintf(s_f4, sizeof(s_f4), "%s", na_s);
    if (r->vtl_cm > 0) snprintf(s_vtl, sizeof(s_vtl), "%.2f cm", r->vtl_cm); else snprintf(s_vtl, sizeof(s_vtl), "%s", na_s);
    if (r->has_h1_h2) snprintf(s_hh, sizeof(s_hh), "%+.2f dB", r->h1_h2_median_db); else snprintf(s_hh, sizeof(s_hh), "%s", na_s);
    if (r->hnr_median_db > -90.0) snprintf(s_hnr, sizeof(s_hnr), "%.1f dB", r->hnr_median_db); else snprintf(s_hnr, sizeof(s_hnr), "%s", na_s);
    if (r->sibilant_cog_hz > 0) snprintf(s_sib, sizeof(s_sib), "%.0f Hz", r->sibilant_cog_hz); else snprintf(s_sib, sizeof(s_sib), "%s", na_s);

    vga_sb_printf(&sb, "\n## %s\n- **%s:** %s %.1f Hz (%s), Mean %.1f Hz, SD %.1f Hz (%.2f st) | %.1f-%.1f Hz | Jitter %.2f%% | Shimmer %.2f%% | Vocal Fry %.1f%%\n",
                  vga_ui(li, U_DET_SEC2), vga_ui(li, U_COL_F0), VGA_MD_LBL[5][li],
                  r->f0_median, f0_note, r->f0_mean, r->f0_std_hz, r->f0_std_st, r->f0_min, r->f0_max,
                  r->jitter_local_pct, r->shimmer_local_pct, r->vocal_fry_pct);
    vga_sb_printf(&sb, "- **%s (%d):** F1=%s, F2=%s, F3=%s, F4=%s, VTL=%s | H1-H2=%s | HNR=%s | %s=%s\n",
                  vga_ui(li, U_AX_VOWEL), r->clean_vowel_frames,
                  s_f1, s_f2, s_f3, s_f4, s_vtl, s_hh, s_hnr, vga_ui(li, U_AX_SIB), s_sib);

    free(r);
    return vga_sb_finish(&sb);
}

static char *vga_format_markdown_ex(
    const VgaResult *r_in, const char *lang, const char *expl_mode,
    const char *identity, double proc_ms, const char *date_str
) {
    if (!r_in) return NULL;
    VgaResult *r = (VgaResult *)malloc(sizeof(VgaResult));
    if (!r) return NULL;
    vga_scrub_result_scalars(r_in, r);
    char *base = vga_format_markdown_dated(r, lang, expl_mode, proc_ms, date_str);
    if (!base) { free(r); return NULL; }
    int li = vga_lang_idx(lang);
    VgaStrBuf sb;
    vga_sb_init(&sb, strlen(base) + 4096U);
    vga_sb_append(&sb, base);
    free(base);

    if (identity && identity[0]) {
        VgaCoachItem *items = (VgaCoachItem *)calloc(6, sizeof(VgaCoachItem));
        int nc = items ? vga_build_coaching(r, identity, lang, items, 6) : 0;
        if (nc > 0) {
            const char *goal_hdr = (strcmp(identity, "female") == 0) ? vga_ui(li, U_GOAL_F)
                                 : ((strcmp(identity, "male") == 0) ? vga_ui(li, U_GOAL_M) : vga_ui(li, U_GOAL_NB));
            vga_sb_printf(&sb, "\n## %s — %s\n", vga_ui(li, U_TAB_COACHING), goal_hdr);
            for (int ci = 0; ci < nc; ++ci) {
                const char *pl = (strcmp(items[ci].priority, "high") == 0) ? vga_ui(li, U_PRIO_HIGH)
                               : ((strcmp(items[ci].priority, "strength") == 0) ? vga_ui(li, U_PRIO_STR) : vga_ui(li, U_PRIO_MED));
                char s_title[256], s_cvt[256], s_what[640], s_et[160], s_es[640];
                vga_sanitize_md_inline(items[ci].title, s_title, sizeof(s_title));
                vga_sanitize_md_inline(items[ci].current_vs_target, s_cvt, sizeof(s_cvt));
                vga_sanitize_md_inline(items[ci].what_to_do, s_what, sizeof(s_what));
                vga_sanitize_md_inline(items[ci].exercise_title, s_et, sizeof(s_et));
                vga_sanitize_md_inline(items[ci].exercise_steps, s_es, sizeof(s_es));
                vga_sb_printf(&sb, "\n### [%s] %s\n", pl, s_title);
                if (s_cvt[0]) {
                    vga_sb_printf(&sb, "- %s\n", s_cvt);
                }
                if (s_what[0]) {
                    vga_sb_printf(&sb, "- %s\n", s_what);
                }
                if (s_es[0]) {
                    vga_sb_printf(&sb, "- **%s:** %s\n", s_et, s_es);
                }
            }
        }
        free(items);
    }
    free(r);
    vga_sb_printf(&sb, "\n---\n*%s*\n", vga_ui(li, U_RPT_FOOTER));
    return vga_sb_finish(&sb);
}

#endif
