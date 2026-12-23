/* Unified C Core Sanitizer, Accuracy, i18n Parity & Page-Guarded Decoder Fuzz Suite
 * Compiles with -fsanitize=undefined,address -fno-sanitize-recover=all */
#define _GNU_SOURCE
#include <assert.h>
#include <locale.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

#include "vga_i18n.h"
#include "vga_i18n_ext.h"
#include "vga_decoders.h"
#include "vga_dsp.h"
#include "vga_coaching.h"
#include "vga_export.h"
#include "vga_session.h"

static int g_checks_passed = 0;

#undef CHECK
#define CHECK(cond, msg, ...) do { \
    if (!(cond)) { \
        fprintf(stderr, "FAIL [%s:%d]: " msg "\n", __FILE__, __LINE__, ##__VA_ARGS__); \
        exit(1); \
    } \
    g_checks_passed++; \
} while (0)

/* Extract printf format tokens (excluding literal %%) in appearance order */
static int extract_printf_tokens(const char *s, char tokens[16][16]) {
    int count = 0;
    if (!s) return 0;
    for (size_t i = 0; s[i]; ++i) {
        if (s[i] != '%') continue;
        if (s[i + 1] == '%') { i++; continue; }
        /* Ignore standalone "100%" style literal percent before whitespace/punctuation/end */
        size_t j = i + 1;
        while (s[j] == '-' || s[j] == '+' || s[j] == '0' || s[j] == '#') j++;
        while (s[j] >= '0' && s[j] <= '9') j++;
        if (s[j] == '.') {
            j++;
            while (s[j] >= '0' && s[j] <= '9') j++;
        }
        if (s[j] == 'l' || s[j] == 'z' || s[j] == 'h') {
            j++;
            if (s[j] == 'l' || s[j] == 'h') j++;
        }
        char conv = s[j];
        if (conv == 'd' || conv == 'i' || conv == 'u' || conv == 'f' || conv == 's' || conv == 'c' || conv == 'g' || conv == 'x' || conv == 'X') {
            if (count < 16) {
                size_t len = (j - i) + 1;
                if (len >= 16) len = 15;
                memcpy(tokens[count], s + i, len);
                tokens[count][len] = '\0';
                count++;
            }
            i = j;
        }
    }
    return count;
}

static void check_fmt_row_parity(const char *tbl_name, int row_idx, const char *const row[VGA_NUM_LANGS]) {
    char en_tok[16][16];
    const char *en_s = row[0];
    CHECK(en_s && en_s[0] != '\0', "Empty English %s[%d]", tbl_name, row_idx);
    int en_n = extract_printf_tokens(en_s, en_tok);
    for (int li = 0; li < VGA_NUM_LANGS; ++li) {
        const char *s = row[li];
        CHECK(s && s[0] != '\0', "Empty %s[%d][%d]", tbl_name, row_idx, li);
        char tok[16][16];
        int n = extract_printf_tokens(s, tok);
        CHECK(n == en_n, "Format token count mismatch %s[%d][%d]: %d != %d (%s vs %s)", tbl_name, row_idx, li, n, en_n, s, en_s);
        for (int t = 0; t < n; ++t) {
            char c1 = en_tok[t][strlen(en_tok[t]) - 1];
            char c2 = tok[t][strlen(tok[t]) - 1];
            CHECK(c1 == c2, "Format specifier mismatch %s[%d][%d] arg %d: %s vs %s", tbl_name, row_idx, li, t, tok[t], en_tok[t]);
        }
    }
}

static void test_i18n_and_ext_catalog(void) {
    CHECK(strcmp(VGA_APP_VERSION, "v1.5.4") == 0, "Expected VGA_APP_VERSION v1.5.4, got %s", VGA_APP_VERSION);
    CHECK(VGA_NUM_LANGS == 16, "Expected 16 languages, got %d", VGA_NUM_LANGS);

    CHECK(vga_lang_idx("en") == 0, "en idx");
    CHECK(vga_lang_idx("de_DE.UTF-8") == 1, "de idx");
    CHECK(vga_lang_idx("zh-CN") == 10, "zh idx");
    CHECK(vga_lang_idx("ko_KR") == 11, "ko idx");
    CHECK(vga_lang_idx("tr") == 12, "tr idx");
    CHECK(vga_lang_idx("uk_UA") == 13, "uk idx");
    CHECK(vga_lang_idx("sv-SE") == 14, "sv idx");
    CHECK(vga_lang_idx("id_ID") == 15, "id idx");
    CHECK(vga_lang_idx("in_ID") == 15, "legacy Android Indonesian idx");
    CHECK(vga_lang_idx("unknown") == 0, "fallback idx");

    for (int k = 0; k < U_KEY_COUNT; ++k) {
        char en_tok[16][16];
        const char *en_s = vga_ui(0, k);
        CHECK(en_s && en_s[0] != '\0', "Empty English UI key %d", k);
        int en_n = extract_printf_tokens(en_s, en_tok);
        for (int li = 0; li < VGA_NUM_LANGS; ++li) {
            const char *s = vga_ui(li, k);
            CHECK(s && s[0] != '\0', "Empty UI key %d lang %d", k, li);
            if (k == U_RPT_FOOTER) {
                CHECK(strstr(s, "v1.5.4") != NULL, "U_RPT_FOOTER[%d] missing v1.5.4: %s", li, s);
            }
            char tok[16][16];
            int n = extract_printf_tokens(s, tok);
            CHECK(n == en_n, "Format token count mismatch UI key %d lang %d: %d != %d (%s vs %s)", k, li, n, en_n, s, en_s);
            for (int t = 0; t < n; ++t) {
                char c1 = en_tok[t][strlen(en_tok[t]) - 1];
                char c2 = tok[t][strlen(tok[t]) - 1];
                CHECK(c1 == c2, "Format specifier mismatch UI key %d lang %d arg %d: %s vs %s", k, li, t, tok[t], en_tok[t]);
            }
        }
    }

    for (int k = 0; k < X_EXT_COUNT; ++k) {
        char en_tok[16][16];
        const char *en_s = vga_ext_str(0, k);
        CHECK(en_s && en_s[0] != '\0', "Empty English EXT key %d", k);
        int en_n = extract_printf_tokens(en_s, en_tok);
        for (int li = 0; li < VGA_NUM_LANGS; ++li) {
            const char *s = vga_ext_str(li, k);
            CHECK(s && s[0] != '\0', "Empty EXT key %d lang %d", k, li);
            char tok[16][16];
            int n = extract_printf_tokens(s, tok);
            CHECK(n == en_n, "Format token count mismatch EXT key %d lang %d: %d != %d (%s vs %s)", k, li, n, en_n, s, en_s);
            for (int t = 0; t < n; ++t) {
                char c1 = en_tok[t][strlen(en_tok[t]) - 1];
                char c2 = tok[t][strlen(tok[t]) - 1];
                CHECK(c1 == c2, "Format specifier mismatch EXT key %d lang %d arg %d: %s vs %s", k, li, t, tok[t], en_tok[t]);
            }
        }
    }

    for (int li = 0; li < VGA_NUM_LANGS; ++li) {
        for (int p = 0; p < 4; ++p) {
            const char *pt = vga_get_passage_title(VGA_LANG_CODES[li], p);
            const char *pb = vga_get_passage_body(VGA_LANG_CODES[li], p);
            CHECK(pt && pt[0] != '\0', "Empty passage title p=%d li=%d", p, li);
            CHECK(pb && strlen(pb) > 20, "Short passage body p=%d li=%d", p, li);
        }
        for (int d = 0; d < 14; ++d) {
            const char *dk = vga_det_key_str(li, d);
            CHECK(dk && dk[0] != '\0', "Empty detail key d=%d li=%d", d, li);
        }
        for (int ds = 0; ds < DS_COUNT; ++ds) {
            const char *dv = vga_desk_str(li, ds);
            CHECK(dv && dv[0] != '\0', "Empty desktop string ds=%d li=%d", ds, li);
        }
        for (int ax = X_AND_WELCOME_DESC; ax < X_EXT_COUNT; ++ax) {
            const char *av = vga_ext_str(li, ax);
            CHECK(av && av[0] != '\0', "Empty Android string ax=%d li=%d", ax, li);
        }
    }

    /* Printf format-specifier parity across all runtime formatting tables in core/vga_i18n.h */
    check_fmt_row_parity("VGA_MEAS_FMT_PITCH_BEG", 0, VGA_MEAS_FMT_PITCH_BEG);
    check_fmt_row_parity("VGA_PILLAR_SIB_LOW_BW",  0, VGA_PILLAR_SIB_LOW_BW);
    check_fmt_row_parity("VGA_SUM_LINE1",          0, VGA_SUM_LINE1);
    check_fmt_row_parity("VGA_SUM_PITCH_FMT",      0, VGA_SUM_PITCH_FMT);
    check_fmt_row_parity("VGA_SUM_VTL_FMT",        0, VGA_SUM_VTL_FMT);
    check_fmt_row_parity("VGA_DIAG_MALE_BASIC",    0, VGA_DIAG_MALE_BASIC);
    check_fmt_row_parity("VGA_DIAG_NOISE_REDUCED", 0, VGA_DIAG_NOISE_REDUCED);
    for (int r = 0; r < 3; ++r) check_fmt_row_parity("VGA_WARN_TBL", r, VGA_WARN_TBL[r]);
    for (int r = 0; r < 9; ++r) check_fmt_row_parity("VGA_DIAG_TBL", r, VGA_DIAG_TBL[r]);
    for (int r = 0; r < 5; ++r) check_fmt_row_parity("VGA_VERDICT_TBL", r, VGA_VERDICT_TBL[r]);
    for (int r = 0; r < 3; ++r) check_fmt_row_parity("VGA_CONF_TBL", r, VGA_CONF_TBL[r]);
    for (int r = 0; r < 5; ++r) check_fmt_row_parity("VGA_PILLAR_NAME", r, VGA_PILLAR_NAME[r]);
    for (int r = 0; r < 5; ++r) check_fmt_row_parity("VGA_PILLAR_NORMS", r, VGA_PILLAR_NORMS[r]);
    for (int p = 0; p < 5; ++p)
        for (int b = 0; b < 5; ++b)
            check_fmt_row_parity("VGA_PILLAR_MSG", p * 5 + b, VGA_PILLAR_MSG[p][b]);
    for (int r = 0; r < 6; ++r) check_fmt_row_parity("VGA_MD_LBL", r, VGA_MD_LBL[r]);
}

static uint32_t verify_crc32(const uint8_t *buf, size_t len) {
    uint32_t c = 0xFFFFFFFFU;
    for (size_t i = 0; i < len; ++i) {
        c ^= buf[i];
        for (int b = 0; b < 8; ++b) {
            c = (c >> 1) ^ (0xEDB88320U & (-(int32_t)(c & 1U)));
        }
    }
    return c ^ 0xFFFFFFFFU;
}

static void test_session_formatters_and_exporters(void) {
    char buf[32];
    vga_fmt_mm_ss_tenths(0.0, buf, sizeof(buf));
    CHECK(strcmp(buf, "0:00.0") == 0, "Got %s", buf);
    vga_fmt_mm_ss_tenths(-3.5, buf, sizeof(buf));
    CHECK(strcmp(buf, "0:00.0") == 0, "Got %s", buf);
    vga_fmt_mm_ss_tenths(0.0 / 0.0, buf, sizeof(buf));
    CHECK(strcmp(buf, "0:00.0") == 0, "Got %s", buf);
    vga_fmt_mm_ss_tenths(59.94, buf, sizeof(buf));
    CHECK(strcmp(buf, "0:59.9") == 0, "Got %s", buf);
    vga_fmt_mm_ss_tenths(59.96, buf, sizeof(buf));
    CHECK(strcmp(buf, "1:00.0") == 0, "Rollover bug: got %s instead of 1:00.0", buf);
    vga_fmt_mm2_ss_tenths(59.96, buf, sizeof(buf));
    CHECK(strcmp(buf, "01:00.0") == 0, "MM2 rollover bug: got %s instead of 01:00.0", buf);
    vga_fmt_mm_ss_tenths(1e25, buf, sizeof(buf));
    CHECK(strcmp(buf, "5999:59.9") == 0, "Extreme duration clamp failed: got %s", buf);
    vga_fmt_mm2_ss_tenths(1e25, buf, sizeof(buf));
    CHECK(strcmp(buf, "5999:59.9") == 0, "Extreme MM2 duration clamp failed: got %s", buf);

    char note_buf[16];
    vga_hz_to_note(0.0 / 0.0, note_buf, sizeof(note_buf));
    CHECK(strcmp(note_buf, "--") == 0, "NaN note must be --, got %s", note_buf);
    vga_hz_to_note(1.0 / 0.0, note_buf, sizeof(note_buf));
    CHECK(strcmp(note_buf, "--") == 0, "Inf note must be --, got %s", note_buf);
    vga_hz_to_note(440.0, note_buf, sizeof(note_buf));
    CHECK(strcmp(note_buf, "A4") == 0, "440 Hz note must be A4, got %s", note_buf);

    /* WAV encoder */
    int16_t pcm[1000];
    for (int i = 0; i < 1000; ++i) pcm[i] = (int16_t)(sin(2.0 * 3.1415926535 * 440.0 * i / 44100.0) * 16000.0);
    size_t wav_len = 0;
    uint8_t *wav = vga_encode_wav_pcm16_mem(pcm, 1000, 44100, &wav_len);
    CHECK(wav != NULL && wav_len == 44U + 2000U, "WAV len=%zu", wav_len);
    CHECK(memcmp(wav, "RIFF", 4) == 0 && memcmp(wav + 8, "WAVEfmt ", 8) == 0 && memcmp(wav + 36, "data", 4) == 0, "WAV magic");
    free(wav);
    CHECK(vga_encode_wav_pcm16_mem(pcm, -5, 44100, &wav_len) == NULL, "Negative WAV count must fail");
    CHECK(vga_encode_wav_pcm16_mem(pcm, 0x7FFFFFFF, 44100, &wav_len) == NULL, "Overflow WAV count must fail");

    /* PNG encoder + chunk CRC validation */
    const int pw = 128, ph = 96;
    uint32_t *bgra = (uint32_t *)malloc((size_t)(pw * ph) * sizeof(uint32_t));
    CHECK(bgra != NULL, "alloc bgra");
    for (int y = 0; y < ph; ++y) {
        for (int x = 0; x < pw; ++x) {
            uint8_t r = (uint8_t)((x * 255) / pw);
            uint8_t g = (uint8_t)((y * 255) / ph);
            uint8_t b = (uint8_t)(((x ^ y) * 3) & 0xFF);
            bgra[y * pw + x] = 0xFF000000U | ((uint32_t)r << 16) | ((uint32_t)g << 8) | (uint32_t)b;
        }
    }
    size_t png_len = 0;
    uint8_t *png = vga_encode_png_bgra_mem(bgra, pw, ph, &png_len);
    CHECK(png != NULL && png_len > 64 && png_len < (size_t)(pw * ph * 4), "PNG len=%zu", png_len);
    static const uint8_t sig[8] = {137, 80, 78, 71, 13, 10, 26, 10};
    CHECK(memcmp(png, sig, 8) == 0, "PNG signature");
    size_t off = 8;
    int saw_ihdr = 0, saw_idat = 0, saw_iend = 0;
    while (off + 12 <= png_len) {
        uint32_t clen = ((uint32_t)png[off] << 24) | ((uint32_t)png[off + 1] << 16) |
                        ((uint32_t)png[off + 2] << 8) | (uint32_t)png[off + 3];
        CHECK(off + 12U + clen <= png_len, "PNG chunk bounds");
        uint32_t expected_crc = ((uint32_t)png[off + 8 + clen] << 24) |
                                ((uint32_t)png[off + 9 + clen] << 16) |
                                ((uint32_t)png[off + 10 + clen] << 8) |
                                (uint32_t)png[off + 11 + clen];
        uint32_t actual_crc = verify_crc32(png + off + 4, 4U + clen);
        CHECK(expected_crc == actual_crc, "PNG CRC mismatch");
        if (memcmp(png + off + 4, "IHDR", 4) == 0) saw_ihdr++;
        else if (memcmp(png + off + 4, "IDAT", 4) == 0) saw_idat++;
        else if (memcmp(png + off + 4, "IEND", 4) == 0) saw_iend++;
        off += 12U + clen;
    }
    CHECK(off == png_len && saw_ihdr == 1 && saw_idat == 1 && saw_iend == 1, "PNG single-IDAT structure");
    free(png);
    CHECK(vga_encode_png_bgra_mem(bgra, 20000, 10, &png_len) == NULL, "Oversize PNG width must fail");
    free(bgra);
}

/* Synthesize realistic 4-formant speech + sibilant bursts */
static float *synth_voice_clip(
    int sr, double dur_s, double f0_hz,
    double f1, double f2, double f3, double f4,
    double sib_freq_hz, double glottal_tilt, double amp, int *out_n
) {
    int n = (int)(sr * dur_s);
    *out_n = n;
    float *pcm = (float *)calloc((size_t)n, sizeof(float));
    CHECK(pcm != NULL, "alloc synth");

    const double fmts[4] = {f1, f2, f3, f4};
    const double bws[4]  = {90.0, 120.0, 170.0, 240.0};
    const double p_wt[4] = {1.00, 0.78, 0.58, 0.42};
    double y1[4] = {0}, y2[4] = {0};
    double b0[4], a1[4], a2[4];
    const double pi = 3.14159265358979323846;
    for (int k = 0; k < 4; ++k) {
        double r = exp(-pi * bws[k] / (double)sr);
        double w = 2.0 * pi * fmts[k] / (double)sr;
        a1[k] = -2.0 * r * cos(w);
        a2[k] = r * r;
        b0[k] = (1.0 - r) * 2.0 * sin(w); /* Peak-normalized Klatt parallel formant resonator */
    }

    /* Highpass-excited turbulent sibilant resonator (models alveolar constriction ahead of teeth) */
    double sr_r = exp(-pi * 1200.0 / (double)sr);
    double sr_w = 2.0 * pi * sib_freq_hz / (double)sr;
    double sa1 = -2.0 * sr_r * cos(sr_w), sa2 = sr_r * sr_r, sb0 = (1.0 - sr_r);
    double sy1 = 0.0, sy2 = 0.0, prev_w = 0.0;

    uint32_t rng = 0x12345678U;
    double phase = 0.0;
    double h_amp[52];
    int max_h = (int)(11500.0 / f0_hz);
    if (max_h > 48) max_h = 48;
    if (max_h < 6) max_h = 6;
    double h_norm = 0.0;
    for (int h = 1; h <= max_h; ++h) {
        h_amp[h] = pow((double)h, -glottal_tilt);
        h_norm += h_amp[h];
    }

    for (int i = 0; i < n; ++i) {
        double t = (double)i / (double)sr;
        rng = rng * 1664525U + 1013904223U;
        double white = ((double)(rng >> 8) / 8388608.0) - 1.0;

        /* Alternate 0.44s voiced vowel syllables, 0.13s sibilant bursts, and 0.18s natural breath pauses */
        double cyc = fmod(t, 0.75);
        if (sib_freq_hz > 2000.0 && cyc >= 0.44 && cyc < 0.57) {
            double hp_w = white - prev_w;
            prev_w = white;
            double s_out = sb0 * hp_w - sa1 * sy1 - sa2 * sy2;
            sy2 = sy1;
            sy1 = s_out;
            pcm[i] = (float)vga_clamp((s_out * 2.4 + hp_w * 0.08) * amp, -0.90, 0.90);
            continue;
        }
        if (cyc >= 0.57) {
            pcm[i] = (float)(white * 0.0004);
            continue;
        }

        double vibrato = 1.0 + 0.018 * sin(2.0 * pi * 5.2 * t) + 0.025 * sin(2.0 * pi * 1.3 * t);
        double inst_f0 = f0_hz * vibrato;
        phase += inst_f0 / (double)sr;
        if (phase >= 1.0) phase -= 1.0;

        /* Multi-harmonic glottal source up to 5.2 kHz with controllable spectral tilt */
        double exc = white * 0.008;
        double w0 = 2.0 * pi * phase;
        for (int h = 1; h <= max_h; ++h) {
            exc += h_amp[h] * sin(w0 * (double)h + (double)(h * h) * 0.17);
        }
        exc /= h_norm;

        double sig = exc * 0.45;
        for (int k = 0; k < 4; ++k) {
            double out = b0[k] * exc - a1[k] * y1[k] - a2[k] * y2[k];
            y2[k] = y1[k];
            y1[k] = out;
            sig += p_wt[k] * out;
        }
        pcm[i] = (float)vga_clamp(sig * amp * 2.2, -0.95, 0.95);
    }
    return pcm;
}

static void analyze_synth(
    const char *name, const float *pcm, int n, int sr, double gate, VgaResult *out_r, VgaAudioData *out_ad
) {
    char err[256] = "";
    VgaAudioData ad;
    memset(&ad, 0, sizeof(ad));
    int ok = vga_prepare_audio_from_pcm(pcm, n, sr, 1, sr * 16, (double)n / (double)sr,
                                        "wav", "pcm_s16le", &ad, err, sizeof(err));
    CHECK(ok == 1, "prepare_audio failed for %s: %s", name, err);
    memset(out_r, 0, sizeof(*out_r));
    ok = vga_analyze_audio(&ad, name, name, gate, out_r, err, sizeof(err));
    CHECK(ok == 1, "analyze_audio failed for %s: %s", name, err);
    if (out_ad) *out_ad = ad;
    else vga_free_audio_data(&ad);
}

static void test_dsp_coaching_and_cloning(void) {
    int n = 0;
    /* 1. Typical Female Voice (220 Hz, short VTL, soft H1-H2, 7800 Hz /s/) */
    float *fem_pcm = synth_voice_clip(44100, 3.2, 220.0, 820.0, 2050.0, 2980.0, 4050.0, 7800.0, 1.35, 0.22, &n);
    VgaResult r_fem;
    VgaAudioData ad_fem;
    analyze_synth("female_test.wav", fem_pcm, n, 44100, 1.0, &r_fem, &ad_fem);
    CHECK(r_fem.female_pct > 72.0, "Expected female_pct > 72, got %.2f", r_fem.female_pct);
    CHECK(r_fem.f0_median >= 208.0 && r_fem.f0_median <= 232.0, "Female F0=%.2f", r_fem.f0_median);
    CHECK(r_fem.vtl_cm > 12.5 && r_fem.vtl_cm < 15.6, "Female VTL=%.2f", r_fem.vtl_cm);
    CHECK(r_fem.sibilant_cog_hz > 6700.0, "Female Sib CoG=%.1f (eff_bw=%d sib_frames=%d f0=%.1f vtl=%.2f)",
          r_fem.sibilant_cog_hz, r_fem.effective_bandwidth_hz, r_fem.sibilant_frames, r_fem.f0_median, r_fem.vtl_cm);

    /* Test playable PCM raw vs auto-boost pair + unified vga_count_voiced_sec_i16 */
    int16_t *raw16 = NULL, *bst16 = NULL;
    int out_play_n = 0;
    CHECK(vga_build_playable_pcm16_pair(&ad_fem, 90, &raw16, &bst16, &out_play_n) == 1, "playable pair");
    CHECK(out_play_n == ad_fem.n44 && raw16 != NULL && bst16 != NULL, "playable len");
    double counted_voiced_s = vga_count_voiced_sec_i16(raw16, out_play_n, 44100, 0.25, 1.0);
    CHECK(counted_voiced_s > 1.2 && counted_voiced_s < 3.2, "vga_count_voiced_sec_i16 voiced=%.2fs", counted_voiced_s);
    int max_raw = 0, max_bst = 0;
    for (int i = 0; i < out_play_n; ++i) {
        int ar = abs((int)raw16[i]);
        int ab = abs((int)bst16[i]);
        if (ar > max_raw) max_raw = ar;
        if (ab > max_bst) max_bst = ab;
    }
    CHECK(max_bst >= max_raw, "Boosted peak (%d) should be >= raw peak (%d)", max_bst, max_raw);
    free(raw16);
    free(bst16);

    /* Test deep-clone helpers */
    VgaAudioData ad_clone;
    CHECK(vga_clone_audio_data(&ad_fem, &ad_clone) == 1, "clone audio data");
    vga_free_audio_data(&ad_fem);
    CHECK(ad_clone.n16 > 0 && ad_clone.n44 > 0 && ad_clone.x16 != NULL && ad_clone.x44 != NULL, "cloned audio intact");
    vga_free_audio_data(&ad_clone);

    VgaResult r_clone;
    CHECK(vga_clone_result(&r_fem, &r_clone) == 1, "clone result");
    char *js_orig = vga_format_json(&r_fem, "de", "combined", "female", 12.3, 1);
    vga_free_result(&r_fem);
    char *js_clone = vga_format_json(&r_clone, "de", "combined", "female", 12.3, 1);
    CHECK(js_orig && js_clone && strcmp(js_orig, js_clone) == 0, "Cloned VgaResult JSON must match byte-for-byte");
    /* Verify locale-independent decimal-dot JSON formatting even under comma-decimal LC_NUMERIC */
    if (setlocale(LC_NUMERIC, "de_DE.UTF-8") || setlocale(LC_NUMERIC, "fr_FR.UTF-8")) {
        char *js_comma_loc = vga_format_json(&r_clone, "de", "combined", "female", 12.3, 1);
        setlocale(LC_NUMERIC, "C");
        CHECK(js_comma_loc != NULL && strstr(js_comma_loc, "\"processing_time_ms\": 12.3,") != NULL,
              "Comma-decimal locale broke RFC 8259 JSON numeric dot!");
        /* Strip quoted string literals and assert 100% byte-for-byte identical JSON structure & numbers */
        size_t lo = strlen(js_orig), lc = strlen(js_comma_loc);
        char *sk_o = (char *)malloc(lo + 1), *sk_c = (char *)malloc(lc + 1);
        CHECK(sk_o && sk_c, "alloc json skeleton");
        for (int pass = 0; pass < 2; ++pass) {
            const char *src = (pass == 0) ? js_orig : js_comma_loc;
            char *dst = (pass == 0) ? sk_o : sk_c;
            size_t w = 0;
            int in_str = 0, esc = 0;
            for (size_t k = 0; src[k]; ++k) {
                if (!in_str) {
                    dst[w++] = src[k];
                    if (src[k] == '"') in_str = 1;
                } else if (esc) {
                    esc = 0;
                } else if (src[k] == '\\') {
                    esc = 1;
                } else if (src[k] == '"') {
                    in_str = 0;
                    dst[w++] = '"';
                }
            }
            dst[w] = '\0';
        }
        CHECK(strcmp(sk_o, sk_c) == 0, "Comma-decimal locale altered non-string JSON numbers or structure!");
        free(sk_o);
        free(sk_c);
        free(js_comma_loc);
    }
    free(js_orig);
    free(js_clone);

    /* Test Markdown inline sanitization against backticks/pipes/newlines in filenames */
    {
        VgaResult r_md_inj = r_clone;
        snprintf(r_md_inj.filename, sizeof(r_md_inj.filename), "clip`inj|col\n# fake.wav");
        char *md_inj = vga_format_markdown_ex(&r_md_inj, "en", "beginner", "female", 5.0, "2026-12-08");
        CHECK(md_inj != NULL && strstr(md_inj, "\n# fake.wav") == NULL && strstr(md_inj, "`clip_inj_col # fake.wav`") != NULL,
              "Markdown filename injection was not sanitized!");
        free(md_inj);
    }

    /* Test coaching & Markdown/JSON across all 16 languages and all 3 identities on cloned take */
    const char *ids[3] = {"female", "male", "nonbinary"};
    for (int li = 0; li < VGA_NUM_LANGS; ++li) {
        for (int ii = 0; ii < 3; ++ii) {
            VgaCoachItem items[6];
            int nc = vga_build_coaching(&r_clone, ids[ii], VGA_LANG_CODES[li], items, 6);
            CHECK(nc >= 3 && nc <= 6, "Expected 3..6 coaching items, got %d (lang=%s id=%s)", nc, VGA_LANG_CODES[li], ids[ii]);
            for (int c = 0; c < nc; ++c) {
                CHECK(items[c].title[0] != '\0' && items[c].what_to_do[0] != '\0', "Empty coaching fields");
            }
        }
        char *md = vga_format_markdown_ex(&r_clone, VGA_LANG_CODES[li], "combined", "female", 10.0, "2026-12-08 00:00:00");
        CHECK(md != NULL && strstr(md, "v1.5.4") != NULL && strstr(md, "2026-12-08 00:00:00") != NULL, "Markdown check li=%d", li);
        free(md);
    }
    vga_free_result(&r_clone);
    free(fem_pcm);

    /* 2. Typical Male Voice (112 Hz, long VTL, modal H1-H2, 5400 Hz /s/) */
    float *male_pcm = synth_voice_clip(44100, 3.2, 112.0, 520.0, 1380.0, 2420.0, 3350.0, 5400.0, 0.95, 0.35, &n);
    VgaResult r_male;
    analyze_synth("male_test.wav", male_pcm, n, 44100, 1.0, &r_male, NULL);
    CHECK(r_male.male_pct > 72.0, "Expected male_pct > 72, got %.2f", r_male.male_pct);
    CHECK(r_male.f0_median >= 103.0 && r_male.f0_median <= 121.0, "Male F0=%.2f", r_male.f0_median);
    CHECK(r_male.vtl_cm > 16.2 && r_male.vtl_cm < 19.5, "Male VTL=%.2f", r_male.vtl_cm);
    CHECK(r_male.sibilant_cog_hz > 4200.0 && r_male.sibilant_cog_hz < 6400.0, "Male Sib CoG=%.1f", r_male.sibilant_cog_hz);
    vga_free_result(&r_male);
    free(male_pcm);

    /* 3. Androgynous / Overlap Voice (162 Hz, balanced VTL ~15.8 cm) */
    float *nb_pcm = synth_voice_clip(44100, 3.0, 162.0, 650.0, 1640.0, 2690.0, 3680.0, 6500.0, 1.15, 0.35, &n);
    VgaResult r_nb;
    analyze_synth("overlap_test.wav", nb_pcm, n, 44100, 1.0, &r_nb, NULL);
    CHECK(r_nb.f0_median >= 153.0 && r_nb.f0_median <= 171.0, "Overlap F0=%.2f", r_nb.f0_median);
    CHECK(r_nb.female_pct >= 25.0 && r_nb.female_pct <= 75.0, "Overlap female_pct=%.2f", r_nb.female_pct);
    vga_free_result(&r_nb);
    free(nb_pcm);

    /* 4. High-F0 Female (285 Hz) formant separation guard (F1 must not lock onto 285 Hz F0) */
    float *hi_pcm = synth_voice_clip(44100, 2.6, 285.0, 840.0, 2100.0, 3050.0, 4120.0, 0.0, 1.25, 0.35, &n);
    VgaResult r_hi;
    analyze_synth("high_f0_test.wav", hi_pcm, n, 44100, 1.0, &r_hi, NULL);
    CHECK(r_hi.f0_median >= 270.0 && r_hi.f0_median <= 300.0, "High F0=%.2f", r_hi.f0_median);
    CHECK(r_hi.f1_median > 550.0, "High-F0 F1 locked onto F0! Got F1=%.1f Hz", r_hi.f1_median);
    vga_free_result(&r_hi);
    free(hi_pcm);

    /* 5. 95 Hz Low-Male Live vs Offline Octave Parity + Live Denoiser */
    float *low_pcm = synth_voice_clip(44100, 2.8, 95.0, 500.0, 1320.0, 2380.0, 3300.0, 0.0, 0.95, 0.35, &n);
    VgaLiveSnapshot snap;
    vga_eval_live_buffer(low_pcm, n, 44100, 1.0, &snap);
    CHECK(snap.f0_median >= 86.0 && snap.f0_median <= 105.0, "Live 95Hz octave jump! Got %.2f Hz", snap.f0_median);

    /* Add stationary noise floor and verify vga_denoise_live_pcm_f32 runs cleanly */
    uint32_t nrng = 0xCAFEBABEU;
    for (int i = 0; i < n; ++i) {
        nrng = nrng * 1664525U + 1013904223U;
        double hiss = (((double)(nrng >> 8) / 8388608.0) - 1.0) * 0.02;
        /* First 0.35s pure noise so noise profile estimator engages */
        if (i < (int)(44100 * 0.35)) low_pcm[i] = (float)hiss;
        else low_pcm[i] = (float)vga_clamp((double)low_pcm[i] + hiss, -0.98, 0.98);
    }
    int dn_applied = vga_denoise_live_pcm_f32(low_pcm, n, 44100);
    CHECK(dn_applied == 0 || dn_applied == 1, "denoise return");
    for (int i = 0; i < n; ++i) {
        CHECK(isfinite(low_pcm[i]), "NaN/Inf after vga_denoise_live_pcm_f32 at %d", i);
    }
    VgaResult r_low;
    analyze_synth("low_95hz.wav", low_pcm, n, 44100, 1.0, &r_low, NULL);
    CHECK(r_low.f0_median >= 86.0 && r_low.f0_median <= 105.0, "Offline 95Hz octave jump! Got %.2f Hz", r_low.f0_median);
    vga_free_result(&r_low);
    free(low_pcm);

    /* 6. Dead-room ADC dither (-72 dBFS) and stationary uniform room hum must NEVER hallucinate speech */
    {
        int ns = 44100 * 3;
        float *dither = (float *)calloc((size_t)ns, sizeof(float));
        CHECK(dither != NULL, "dither alloc");
        for (int i = 0; i < ns; ++i) {
            nrng = nrng * 1664525U + 1013904223U;
            double hum = 0.00018 * sin(2.0 * 3.141592653589793 * 100.0 * (double)i / 44100.0);
            double lsb = (((double)(nrng >> 8) / 8388608.0) - 1.0) * 0.00006;
            dither[i] = (float)(hum + lsb);
        }
        VgaAudioData ad_sil;
        char err_sil[256] = "";
        int sil_loaded = vga_prepare_audio_from_pcm(dither, ns, 44100, 1, 705600, 3.0, "wav", "pcm_s16le", &ad_sil, err_sil, sizeof(err_sil));
        CHECK(sil_loaded == 0, "Expected -72 dBFS dead-room dither to be rejected as silence!");

        int16_t *dither16 = (int16_t *)calloc((size_t)ns, sizeof(int16_t));
        CHECK(dither16 != NULL, "dither16 alloc");
        for (int i = 0; i < ns; ++i) dither16[i] = (int16_t)lrint(dither[i] * 32767.0f);
        CHECK(vga_count_voiced_sec_i16(dither16, ns, 44100, 0.0, 1.0) == 0.0, "vga_count_voiced_sec_i16 must reject silence!");
        free(dither16);

        /* Stationary -50 dBFS room noise + faint hum (SNR ~ 0 dB) must also reject phantom speech */
        for (int i = 0; i < ns; ++i) {
            nrng = nrng * 1664525U + 1013904223U;
            double hiss = (((double)(nrng >> 8) / 8388608.0) - 1.0) * 0.0030;
            double hum = 0.0008 * sin(2.0 * 3.141592653589793 * 100.0 * (double)i / 44100.0);
            dither[i] = (float)(hiss + hum);
        }
        VgaAudioData ad_hum;
        memset(&ad_hum, 0, sizeof(ad_hum));
        int hum_loaded = vga_prepare_audio_from_pcm(dither, ns, 44100, 1, 705600, 3.0, "wav", "pcm_s16le", &ad_hum, err_sil, sizeof(err_sil));
        if (hum_loaded) {
            CHECK(ad_hum.gain_applied_db <= 34.5, "Gain cap exceeded: %.1f dB", ad_hum.gain_applied_db);
            VgaResult r_hum;
            int hum_voiced = vga_analyze_audio(&ad_hum, "hum.wav", "hum.wav", 1.0, &r_hum, err_sil, sizeof(err_sil));
            CHECK(hum_voiced == 0, "Stationary room noise hallucinated voiced speech! F0=%.1f", r_hum.f0_median);
            vga_free_result(&r_hum);
            vga_free_audio_data(&ad_hum);
        }
        free(dither);
    }

    /* 7. Quiet distant-mic legitimate speech (-38 dBFS peak = 0.012) must STILL analyze accurately */
    {
        int nq = 0;
        float *qpcm = synth_voice_clip(44100, 3.0, 215.0, 740.0, 1980.0, 2940.0, 3980.0, 7200.0, 1.30, 0.35, &nq);
        for (int i = 0; i < nq; ++i) qpcm[i] *= 0.014f; /* ~ -38 dBFS peak */
        VgaResult r_quiet;
        analyze_synth("quiet_female.wav", qpcm, nq, 44100, 1.0, &r_quiet, NULL);
        CHECK(r_quiet.female_pct > 70.0 && r_quiet.f0_median >= 205.0 && r_quiet.f0_median <= 225.0,
              "Quiet -38 dBFS speech failed! F=%.1f%%, F0=%.1f", r_quiet.female_pct, r_quiet.f0_median);
        vga_free_result(&r_quiet);
        free(qpcm);
    }
}

/* Allocate exact-sized buffer placed right against an unmapped PROT_NONE guard page */
static uint8_t *alloc_page_guarded(size_t len, void **out_map, size_t *out_map_sz) {
    long pg = sysconf(_SC_PAGESIZE);
    if (pg <= 0) pg = 4096;
    size_t data_pages = ((len + (size_t)pg - 1U) / (size_t)pg);
    if (data_pages == 0) data_pages = 1;
    size_t total = (data_pages + 1U) * (size_t)pg;
    uint8_t *base = (uint8_t *)mmap(NULL, total, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    CHECK(base != MAP_FAILED, "mmap failed");
    CHECK(mprotect(base + data_pages * (size_t)pg, (size_t)pg, PROT_NONE) == 0, "mprotect guard failed");
    *out_map = base;
    *out_map_sz = total;
    return base + data_pages * (size_t)pg - len;
}

static void fuzz_one_buffer(const uint8_t *src, size_t len, const char *hint_name) {
    void *map_base = NULL;
    size_t map_sz = 0;
    uint8_t *guarded = alloc_page_guarded(len, &map_base, &map_sz);
    if (len > 0 && src) memcpy(guarded, src, len);

    VgaAudioData ad;
    memset(&ad, 0, sizeof(ad));
    char err[256] = "";
    int ok = vga_decode_memory_file(guarded, len, hint_name, &ad, err, sizeof(err));
    if (ok) {
        vga_free_audio_data(&ad);
    }
    munmap(map_base, map_sz);
}

static void test_page_guarded_decoders(void) {
    /* 1. Valid in-memory WAV round-trip inside page-guarded buffer */
    int16_t pcm[22050];
    for (int i = 0; i < 22050; ++i) {
        pcm[i] = (int16_t)(sin(2.0 * 3.1415926535 * 190.0 * i / 44100.0) * 18000.0);
    }
    size_t wav_len = 0;
    uint8_t *wav = vga_encode_wav_pcm16_mem(pcm, 22050, 44100, &wav_len);
    CHECK(wav != NULL, "encode wav");

    void *map_base = NULL;
    size_t map_sz = 0;
    uint8_t *gwav = alloc_page_guarded(wav_len, &map_base, &map_sz);
    memcpy(gwav, wav, wav_len);
    VgaAudioData ad;
    char err[256] = "";
    CHECK(vga_decode_memory_file(gwav, wav_len, "roundtrip.wav", &ad, err, sizeof(err)) == 1, "WAV decode failed: %s", err);
    CHECK(ad.n44 == 22050 && ad.orig_sr == 44100, "Decoded WAV n44=%d sr=%d", ad.n44, ad.orig_sr);
    vga_free_audio_data(&ad);
    munmap(map_base, map_sz);

    /* 2. Truncated WAV prefixes (0, 1, 4, 12, 35, 43, 44, 45 bytes) */
    const size_t trunc_lens[] = {0, 1, 2, 4, 8, 12, 16, 24, 35, 43, 44, 45, 127};
    for (size_t i = 0; i < sizeof(trunc_lens) / sizeof(trunc_lens[0]); ++i) {
        if (trunc_lens[i] <= wav_len) {
            fuzz_one_buffer(wav, trunc_lens[i], "trunc.wav");
        }
    }

    /* 3. Malformed RIFF chunk size (0xFFFFFFFF) */
    uint8_t bad_wav[64];
    memcpy(bad_wav, wav, 64);
    bad_wav[4] = 0xFF; bad_wav[5] = 0xFF; bad_wav[6] = 0xFF; bad_wav[7] = 0xFF;
    bad_wav[40] = 0xFF; bad_wav[41] = 0xFF; bad_wav[42] = 0xFF; bad_wav[43] = 0x7F;
    fuzz_one_buffer(bad_wav, sizeof(bad_wav), "corrupt.wav");
    free(wav);

    /* 4. Corrupted / truncated MP3, FLAC, OGG headers in page-guarded buffers */
    const uint8_t fake_mp3_id3[] = {'I', 'D', '3', 4, 0, 0, 0x7F, 0x7F, 0x7F, 0x7F, 0xFF, 0xFB, 0x90, 0x64};
    const uint8_t fake_mp3_sync[] = {0xFF, 0xFB, 0x90, 0x64, 0x00, 0x01, 0x02, 0x03, 0xFF, 0xFB};
    const uint8_t fake_flac[] = {'f', 'L', 'a', 'C', 0x80, 0x00, 0x00, 0x22, 0x04, 0x00, 0x10, 0x00, 0xFF};
    const uint8_t fake_ogg[]  = {'O', 'g', 'g', 'S', 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 30};

    for (size_t l = 0; l <= sizeof(fake_mp3_id3); ++l) fuzz_one_buffer(fake_mp3_id3, l, "fuzz.mp3");
    for (size_t l = 0; l <= sizeof(fake_mp3_sync); ++l) fuzz_one_buffer(fake_mp3_sync, l, "sync.mp3");
    for (size_t l = 0; l <= sizeof(fake_flac); ++l) fuzz_one_buffer(fake_flac, l, "fuzz.flac");
    for (size_t l = 0; l <= sizeof(fake_ogg); ++l) fuzz_one_buffer(fake_ogg, l, "fuzz.ogg");

    /* 5. Pseudo-random fuzz payloads across all container hints */
    const char *exts[4] = {"rand.wav", "rand.mp3", "rand.flac", "rand.ogg"};
    uint32_t rng = 0x9E3779B9U;
    uint8_t rbuf[512];
    for (int iter = 0; iter < 64; ++iter) {
        size_t rlen = (size_t)((iter * 7) % sizeof(rbuf));
        for (size_t b = 0; b < rlen; ++b) {
            rng = rng * 1664525U + 1013904223U;
            rbuf[b] = (uint8_t)(rng >> 24);
        }
        fuzz_one_buffer(rbuf, rlen, exts[iter & 3]);
    }
}

int main(void) {
    printf("[1/4] Testing 16-language i18n & extended UI catalog format parity...\n");
    test_i18n_and_ext_catalog();
    printf("[2/4] Testing session time formatters, WAV encoder & PNG CRC/bounds...\n");
    test_session_formatters_and_exporters();
    printf("[3/4] Testing DSP accuracy, high-F0 formants, 95Hz parity, coaching & deep-cloning...\n");
    test_dsp_coaching_and_cloning();
    /* v1.5.2 regression checks */
    {
        /* 1. Exact 0.25s audio at 96 kHz and 192 kHz must prepare cleanly (n16 >= 4000) */
        const int srs[2] = {96000, 192000};
        for (int s = 0; s < 2; ++s) {
            int sr_hi = srs[s];
            int n_hi = sr_hi / 4;
            float *hi = (float *)malloc((size_t)n_hi * sizeof(float));
            CHECK(hi != NULL, "alloc hi-sr");
            for (int i = 0; i < n_hi; ++i) hi[i] = 0.25f * sinf(2.0f * (float)M_PI * 200.0f * (float)i / (float)sr_hi);
            VgaAudioData ad_hi;
            char eh[128] = "";
            int ok_hi = vga_prepare_audio_from_pcm(hi, n_hi, sr_hi, 1, 0, 0.25, "wav", "pcm_f32", &ad_hi, eh, sizeof(eh));
            CHECK(ok_hi == 1 && ad_hi.n16 >= 4000, "0.25s @ %d Hz failed: %s (n16=%d)", sr_hi, eh, ad_hi.n16);
            /* 2. Self-clone safety on VgaAudioData */
            CHECK(vga_clone_audio_data(&ad_hi, &ad_hi) == 1 && ad_hi.n16 >= 4000, "self-clone audio failed");
            /* 3. +Inf sample in playable PCM16 pair must not silence boost */
            if (ad_hi.x44 && ad_hi.n44 > 10) ad_hi.x44[5] = INFINITY;
            int16_t *pr = NULL, *pb = NULL;
            int pn = 0;
            CHECK(vga_build_playable_pcm16_pair(&ad_hi, 10, &pr, &pb, &pn) == 1 && pn > 100, "inf playable pair");
            int mx_b = 0;
            for (int i = 0; i < pn; ++i) if (abs((int)pb[i]) > mx_b) mx_b = abs((int)pb[i]);
            CHECK(mx_b > 1000, "+Inf poisoned boost peak: %d", mx_b);
            free(pr); free(pb);
            vga_free_audio_data(&ad_hi);
            free(hi);
        }

        /* 4. Self-clone safety on VgaResult + NaN/Inf JSON sanitization + partial max_items coaching + MD sanitize */
        VgaResult r_reg;
        VgaAudioData ad_reg;
        int nr = 0;
        float *rpcm = synth_voice_clip(44100, 1.5, 195.0, 740.0, 1900.0, 2850.0, 3900.0, 7400.0, 1.25, 0.25, &nr);
        analyze_synth("reg.wav", rpcm, nr, 44100, 1.0, &r_reg, &ad_reg);
        CHECK(vga_clone_result(&r_reg, &r_reg) == 1 && r_reg.n_pitch_curve > 0, "self-clone result failed");
        VgaCoachItem c3[3];
        int nc3 = vga_build_coaching(&r_reg, "female", "en", c3, 3);
        CHECK(nc3 == 3, "Expected 3 coaching items for max_items=3, got %d", nc3);
        r_reg.f1_median = NAN;
        char *jnan = vga_format_json(&r_reg, "en", "beginner", "female", NAN, 0);
        CHECK(jnan != NULL, "vga_format_json returned NULL");
        CHECK(strstr(jnan, "\"processing_time_ms\": 0.0,") != NULL &&
              strstr(jnan, "\"f1_median\": null,") != NULL &&
              strstr(jnan, ": nan") == NULL && strstr(jnan, ": -nan") == NULL &&
              strstr(jnan, ": inf") == NULL && strstr(jnan, ": -inf") == NULL &&
              strstr(jnan, ": NaN") == NULL && strstr(jnan, ": Infinity") == NULL,
              "vga_format_json emitted non-finite JSON token!");
        free(jnan);
        snprintf(r_reg.format_name, sizeof(r_reg.format_name), "wav`bad\n");
        snprintf(r_reg.codec, sizeof(r_reg.codec), "pcm|bad");
        char *md_s = vga_format_markdown_ex(&r_reg, "en", "beginner", "female", 5.0, "2026-12-19\n#bad");
        CHECK(md_s && strstr(md_s, "wav_bad ") != NULL && strstr(md_s, "pcm_bad") != NULL && strstr(md_s, "\n#bad") == NULL,
              "Markdown metadata/date sanitization failed!");
        free(md_s);
        vga_free_audio_data(&ad_reg);
        vga_free_result(&r_reg);
        free(rpcm);

        /* 5. Out-of-range sample rate in vga_eval_live_buffer must return safely */
        float tiny[2048];
        memset(tiny, 0, sizeof(tiny));
        VgaLiveSnapshot ls;
        vga_eval_live_buffer(tiny, 2048, 100, 1.0, &ls);
        vga_eval_live_buffer(tiny, 2048, 9999999, 1.0, &ls);

        /* 6. Truncated 28-byte WAVE_FORMAT_EXTENSIBLE WAV must be rejected safely */
        uint8_t ext_wav[64];
        memset(ext_wav, 0, sizeof(ext_wav));
        memcpy(ext_wav + 0, "RIFF", 4);
        uint32_t riff_sz = sizeof(ext_wav) - 8;
        memcpy(ext_wav + 4, &riff_sz, 4);
        memcpy(ext_wav + 8, "WAVE", 4);
        memcpy(ext_wav + 12, "fmt ", 4);
        uint32_t fmt_sz = 28;
        memcpy(ext_wav + 16, &fmt_sz, 4);
        uint16_t fmt_tag = 0xFFFE, ch = 1, ba = 2, bps = 16, cb = 10, subfmt = 1;
        uint32_t sr = 44100, br = 88200;
        memcpy(ext_wav + 20, &fmt_tag, 2);
        memcpy(ext_wav + 22, &ch, 2);
        memcpy(ext_wav + 24, &sr, 4);
        memcpy(ext_wav + 28, &br, 4);
        memcpy(ext_wav + 32, &ba, 2);
        memcpy(ext_wav + 34, &bps, 2);
        memcpy(ext_wav + 36, &cb, 2);
        memcpy(ext_wav + 44, &subfmt, 2);
        memcpy(ext_wav + 48, "data", 4);
        uint32_t dsz = 8;
        memcpy(ext_wav + 52, &dsz, 4);
        float *wmono = NULL; int wn = 0, wsr = 0, wch = 0, wbr = 0; double wdur = 0.0; char wcod[32];
        CHECK(vga_try_decode_wav(ext_wav, sizeof(ext_wav), &wmono, &wn, &wsr, &wch, &wbr, &wdur, wcod, (int)sizeof(wcod)) == 0,
              "Truncated 28-byte WAVE_FORMAT_EXTENSIBLE should be rejected!");
        free(wmono);

        /* v1.5.3 regression checks */
        /* 7. Markdown NaN/Inf scalar scrubbing on both vga_format_markdown_ex and vga_format_markdown_dated */
        {
            VgaResult r_nan;
            memset(&r_nan, 0, sizeof(r_nan));
            snprintf(r_nan.filename, sizeof(r_nan.filename), "nan_test.wav");
            snprintf(r_nan.format_name, sizeof(r_nan.format_name), "wav");
            snprintf(r_nan.codec, sizeof(r_nan.codec), "pcm_s16le");
            r_nan.orig_sr = 44100;
            r_nan.orig_ch = 1;
            r_nan.female_pct = NAN;
            r_nan.male_pct = INFINITY;
            r_nan.f0_median = NAN;
            r_nan.f0_mean = -INFINITY;
            r_nan.vtl_cm = NAN;
            r_nan.f1_median = NAN;
            r_nan.f2_median = INFINITY;
            r_nan.has_h1_h2 = 1;
            r_nan.h1_h2_median_db = NAN;
            r_nan.sibilant_frames = 8;
            r_nan.sibilant_cog_hz = NAN;
            r_nan.hnr_median_db = -INFINITY;
            r_nan.snr_db = NAN;
            r_nan.total_duration_s = INFINITY;
            r_nan.analyzed_duration_s = NAN;
            r_nan.voiced_duration_s = NAN;
            for (int pass = 0; pass < 2; ++pass) {
                char *md_nan = (pass == 0)
                    ? vga_format_markdown_ex(&r_nan, "en", "combined", "female", NAN, "2026-12-22")
                    : vga_format_markdown_dated(&r_nan, "de", "combined", INFINITY, "2026-12-22");
                CHECK(md_nan != NULL, "Markdown NaN pass %d returned NULL", pass);
                CHECK(strstr(md_nan, "nan%") == NULL && strstr(md_nan, "inf%") == NULL &&
                      strstr(md_nan, "nan Hz") == NULL && strstr(md_nan, "inf Hz") == NULL &&
                      strstr(md_nan, "nan cm") == NULL && strstr(md_nan, "inf cm") == NULL &&
                      strstr(md_nan, "nan dB") == NULL && strstr(md_nan, "inf dB") == NULL &&
                      strstr(md_nan, "nan ms") == NULL && strstr(md_nan, "inf ms") == NULL &&
                      strstr(md_nan, "nan s") == NULL && strstr(md_nan, "inf s") == NULL &&
                      strstr(md_nan, "-nan") == NULL && strstr(md_nan, "-inf") == NULL &&
                      strstr(md_nan, "NaN") == NULL && strstr(md_nan, "Infinity") == NULL,
                      "Markdown emitted non-finite token on pass %d!", pass);
                free(md_nan);
            }
        }

        /* 8. vga_decode_memory_file must zero dirty caller struct on failure so vga_free_audio_data is safe */
        {
            VgaAudioData dirty;
            memset(&dirty, 0xAA, sizeof(dirty));
            char derr[128] = "";
            const uint8_t bad_bytes[8] = {'N', 'O', 'P', 'E', 1, 2, 3, 4};
            int dok = vga_decode_memory_file(bad_bytes, sizeof(bad_bytes), "bad.wav", &dirty, derr, sizeof(derr));
            CHECK(dok == 0 && dirty.x16 == NULL && dirty.x44 == NULL && dirty.n16 == 0 && dirty.n44 == 0,
                  "vga_decode_memory_file left dirty VgaAudioData on failure!");
            vga_free_audio_data(&dirty);
        }

        /* 9. Multi-data-chunk WAV must decode and concatenate all data chunks cleanly */
        {
            const int c1_samps = 12000, c2_samps = 12000;
            const uint32_t c1_bytes = (uint32_t)c1_samps * 2U;
            const uint32_t c2_bytes = (uint32_t)c2_samps * 2U;
            const uint32_t junk_bytes = 8U;
            const size_t total_len = 12U + 24U + (8U + c1_bytes) + (8U + junk_bytes) + (8U + c2_bytes);
            uint8_t *mw = (uint8_t *)calloc(total_len, 1);
            CHECK(mw != NULL, "alloc multi-data wav");
            memcpy(mw + 0, "RIFF", 4);
            uint32_t rsz = (uint32_t)(total_len - 8U);
            memcpy(mw + 4, &rsz, 4);
            memcpy(mw + 8, "WAVEfmt ", 8);
            uint32_t fsz = 16U; memcpy(mw + 16, &fsz, 4);
            uint16_t ft = 1, mch = 1, mba = 2, mbps = 16;
            uint32_t msr = 44100, mbr = 88200;
            memcpy(mw + 20, &ft, 2); memcpy(mw + 22, &mch, 2); memcpy(mw + 24, &msr, 4);
            memcpy(mw + 28, &mbr, 4); memcpy(mw + 32, &mba, 2); memcpy(mw + 34, &mbps, 2);
            size_t pos = 36;
            memcpy(mw + pos, "data", 4); memcpy(mw + pos + 4, &c1_bytes, 4); pos += 8;
            for (int i = 0; i < c1_samps; ++i) {
                int16_t s = (int16_t)(sin(2.0 * 3.1415926535 * 220.0 * i / 44100.0) * 16000.0);
                memcpy(mw + pos + (size_t)i * 2U, &s, 2);
            }
            pos += c1_bytes;
            memcpy(mw + pos, "JUNK", 4); memcpy(mw + pos + 4, &junk_bytes, 4); pos += 8 + junk_bytes;
            memcpy(mw + pos, "data", 4); memcpy(mw + pos + 4, &c2_bytes, 4); pos += 8;
            for (int i = 0; i < c2_samps; ++i) {
                int16_t s = (int16_t)(sin(2.0 * 3.1415926535 * 220.0 * (c1_samps + i) / 44100.0) * 16000.0);
                memcpy(mw + pos + (size_t)i * 2U, &s, 2);
            }
            void *mb = NULL; size_t msz = 0;
            uint8_t *gmw = alloc_page_guarded(total_len, &mb, &msz);
            memcpy(gmw, mw, total_len);
            VgaAudioData mad;
            char merr[128] = "";
            int mok = vga_decode_memory_file(gmw, total_len, "multi_data.wav", &mad, merr, sizeof(merr));
            CHECK(mok == 1 && mad.n44 == (c1_samps + c2_samps),
                  "Multi-data WAV failed: ok=%d n44=%d err=%s", mok, mad.n44, merr);
            vga_free_audio_data(&mad);
            munmap(mb, msz);
            free(mw);
        }

        /* v1.5.4 regression checks */
        /* 10. YIN tau_min rising shoulder (228 Hz with weak H1 + strong H2 at 456 Hz, valley at tau=35 < tau_min=36)
               & 105 Hz H5 valley floor */
        {
            const int sr16 = 16000;
            const int n16 = 2048;
            double sig[2048];
            const double pi = 3.14159265358979323846;
            for (int i = 0; i < n16; ++i) {
                double t = (double)i / (double)sr16;
                sig[i] = 0.15 * sin(2.0 * pi * 228.0 * t) + 1.0 * sin(2.0 * pi * 456.0 * t);
            }
            double f0s[4] = {0}, aps[4] = {0}, hnrs[4] = {0}, rmss[4] = {0}, zcrs[4] = {0};
            CHECK(vga_yin_pitch_track(sig, n16, sr16, 160, 480, 36, 267, f0s, aps, hnrs, rmss, zcrs, 4) == 1, "yin shoulder ok");
            CHECK(f0s[1] >= 221.0 && f0s[1] <= 235.0, "YIN tau_min rising shoulder locked onto bogus F0=%.1f Hz!", f0s[1]);

            for (int i = 0; i < n16; ++i) {
                double t = (double)i / (double)sr16;
                sig[i] = 0.45 * sin(2.0 * pi * 105.0 * t) + 0.35 * sin(2.0 * pi * 210.0 * t)
                       + 0.25 * sin(2.0 * pi * 315.0 * t) + 1.0 * sin(2.0 * pi * 525.0 * t);
            }
            CHECK(vga_yin_pitch_track(sig, n16, sr16, 160, 480, 36, 267, f0s, aps, hnrs, rmss, zcrs, 4) == 1, "yin valley ok");
            CHECK(f0s[1] >= 103.5 && f0s[1] <= 106.5 && aps[1] < 0.05,
                  "YIN valley floor missed true trough: f0=%.2f ap=%.4f", f0s[1], aps[1]);
        }

        /* 11. NULL array pointers in VgaResult must not crash vga_format_json(..., include_arrays=1) */
        {
            VgaResult r_null;
            memset(&r_null, 0, sizeof(r_null));
            snprintf(r_null.filename, sizeof(r_null.filename), "null_arr.wav");
            r_null.n_segments = 3;
            r_null.n_pitch_curve = 10;
            r_null.n_vowel_points = 5;
            r_null.n_modal_f0 = 8;
            char *jn = vga_format_json(&r_null, "en", "beginner", "female", 1.0, 1);
            CHECK(jn != NULL && strstr(jn, "\"vowel_points\": []") != NULL, "vga_format_json NULL array guard failed");
            free(jn);
        }

        /* 12. vga_estimate_bandwidth NULL x44 safety & strictly sub-400Hz band-silence check */
        {
            double x16_sub[8000];
            for (int i = 0; i < 8000; ++i) x16_sub[i] = 0.3 * sin(2.0 * 3.1415926535 * 180.0 * (double)i / 16000.0);
            int bw_null = vga_estimate_bandwidth(NULL, 0, x16_sub, 8000, 44100);
            CHECK(bw_null > 0 && bw_null <= 8000, "vga_estimate_bandwidth(NULL x44) returned %d", bw_null);
            double x44_low[22050];
            for (int i = 0; i < 22050; ++i) x44_low[i] = 0.3 * sin(2.0 * 3.1415926535 * 180.0 * (double)i / 44100.0);
            int bw_sil = vga_estimate_bandwidth(x44_low, 22050, x16_sub, 8000, 44100);
            CHECK(bw_sil <= 4000, "vga_estimate_bandwidth on 180Hz-only 44.1k falsely returned %d Hz!", bw_sil);
        }

        /* 13. Nonbinary breathy+fry coaching in non-EN/DE languages must NOT emit female 210 Hz card,
               and Pillar 2 status threshold must require >= 5000 Hz */
        {
            VgaResult r_nb_gl;
            memset(&r_nb_gl, 0, sizeof(r_nb_gl));
            r_nb_gl.f0_median = 160.0;
            r_nb_gl.vtl_cm = 15.8;
            r_nb_gl.effective_bandwidth_hz = 4500;
            r_nb_gl.scores.has_prob[0] = 1; r_nb_gl.scores.probs[0] = 0.50;
            r_nb_gl.scores.has_prob[1] = 1; r_nb_gl.scores.probs[1] = 0.50;
            r_nb_gl.scores.has_prob[3] = 1; r_nb_gl.scores.probs[3] = 0.85;
            r_nb_gl.has_h1_h2 = 1;
            r_nb_gl.h1_h2_median_db = 8.5;
            r_nb_gl.vocal_fry_pct = 9.0;
            const char *langs_chk[4] = {"es", "fr", "ja", "ru"};
            for (int i = 0; i < 4; ++i) {
                VgaCoachItem ci[6];
                int nci = vga_build_coaching(&r_nb_gl, "nonbinary", langs_chk[i], ci, 6);
                int found_gl = 0;
                for (int c = 0; c < nci; ++c) {
                    if (strcmp(ci[c].key, "glottal") == 0) {
                        found_gl = 1;
                        CHECK(strstr(ci[c].exercise_steps, "210") == NULL && strstr(ci[c].what_to_do, "210") == NULL,
                              "Nonbinary breathy+fry emitted female 210 Hz card in lang=%s!", langs_chk[i]);
                    }
                }
                CHECK(found_gl == 1, "Missing nonbinary glottal card in lang=%s", langs_chk[i]);
            }
            char nm[64], sn[32], st[32], ms[128], nr_s[128], in_s[256];
            vga_build_pillar_text(&r_nb_gl, 1, "en", "beginner", nm, 64, sn, 32, st, 32, ms, 128, nr_s, 128, in_s, 256);
            CHECK(strcmp(st, vga_ui(0, U_LIMITED)) == 0, "4500 Hz Pillar 2 should be Limited, got %s", st);
            r_nb_gl.effective_bandwidth_hz = 5000;
            vga_build_pillar_text(&r_nb_gl, 1, "en", "beginner", nm, 64, sn, 32, st, 32, ms, 128, nr_s, 128, in_s, 256);
            CHECK(strcmp(st, vga_ui(0, U_ACTIVE)) == 0, "5000 Hz Pillar 2 should be Active, got %s", st);
        }
    }

    printf("[4/4] Testing PROT_NONE page-guarded multi-format audio decoder fuzzing...\n");
    test_page_guarded_decoders();
    printf("SUCCESS: All %d unified core checks passed with 0 sanitizer/guard errors!\n", g_checks_passed);
    return 0;
}
