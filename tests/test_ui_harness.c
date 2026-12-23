/* Headless Pure-C Shared Desktop UI & Controller Stress Harness
 * Exercises vga_canvas.h, vga_ui_charts.h, vga_ui_views.h, vga_ui_modals.h,
 * and vga_desktop_ctrl.h under ASan/UBSan with zero OS windowing dependencies. */
#define _GNU_SOURCE
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int g_checks_passed = 0;

/* Minimal platform definitions required before vga_desktop_state.h */
typedef void *VgaCtx;
typedef int   VgaFont;

static VgaFont g_fnt_hero   = 30;
static VgaFont g_fnt_big    = 21;
static VgaFont g_fnt_prompt = 18;
static VgaFont g_fnt_h2     = 15;
static VgaFont g_fnt_title  = 13;
static VgaFont g_fnt_bold   = 12;
static VgaFont g_fnt_body   = 12;
static VgaFont g_fnt_small  = 11;

static int g_lock_depth = 0;
#define VGA_LOCK() do { \
    if (g_lock_depth != 0) { \
        fprintf(stderr, "FAIL [%s:%d]: Non-recursive VGA_LOCK re-entry deadlock (depth=%d)!\n", __FILE__, __LINE__, g_lock_depth); \
        exit(1); \
    } \
    g_lock_depth = 1; \
} while (0)
#define VGA_UNLOCK() do { \
    if (g_lock_depth != 1) { \
        fprintf(stderr, "FAIL [%s:%d]: Unbalanced VGA_UNLOCK (depth=%d)!\n", __FILE__, __LINE__, g_lock_depth); \
        exit(1); \
    } \
    g_lock_depth = 0; \
} while (0)

static double g_fake_now_ms = 1000.0;
static inline double vga_now_ms(void) { return g_fake_now_ms; }

#include "vga_canvas.h"

/* Stubbed graphics text & clip backend hooks declared at top of vga_canvas.h */
static int g_clip_depth = 0;

static inline void ensure_px_ready(void) {}

static inline int vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1) {
    (void)ctx;
    g_clip_depth++;
    set_sw_clip(x0, y0, x1, y1);
    return g_clip_depth;
}

static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1) {
    (void)ctx; (void)tok;
    if (g_clip_depth > 0) g_clip_depth--;
    set_sw_clip(rx0, ry0, rx1, ry1);
}

static int utf8_approx_chars(const char *utf8) {
    if (!utf8) return 0;
    int n = 0;
    for (const unsigned char *p = (const unsigned char *)utf8; *p; ++p) {
        if ((*p & 0xC0U) != 0x80U) n++;
    }
    return n;
}

static void gdi_text_w(VgaCtx hdc, int x, int y, const char *utf8, VgaFont fnt, uint32_t col) {
    (void)hdc; (void)x; (void)y; (void)fnt; (void)col;
    if (!utf8) return;
    /* Touch string bytes so ASan validates every rendered text pointer */
    volatile size_t len = strlen(utf8);
    (void)len;
}

static int gdi_draw_rect_w(VgaCtx hdc, int x, int y, int w, int h, const char *utf8, VgaFont fnt, uint32_t col, uint32_t flags) {
    (void)hdc; (void)x; (void)y; (void)col; (void)flags;
    if (!utf8) return (fnt > 0 ? fnt + 4 : 16);
    int chars = utf8_approx_chars(utf8);
    int cw = (fnt > 0 ? (fnt * 6) / 10 : 7);
    if (cw < 4) cw = 4;
    int lines = 1;
    if (w > cw && chars > 0) {
        int cpl = w / cw;
        if (cpl < 1) cpl = 1;
        lines = (chars + cpl - 1) / cpl;
    }
    int lh = (fnt > 0 ? fnt + 5 : 17);
    int out = lines * lh;
    if (h > 0 && out > h) return h;
    return out;
}

static int gdi_measure_text_w(VgaCtx hdc, const char *utf8, VgaFont fnt) {
    (void)hdc;
    int cw = (fnt > 0 ? (fnt * 6) / 10 : 7);
    if (cw < 4) cw = 4;
    return utf8_approx_chars(utf8) * cw;
}

static int gdi_measure_wrapped_h(VgaCtx hdc, const char *utf8, int w, VgaFont fnt) {
    return gdi_draw_rect_w(hdc, 0, 0, w, 0, utf8, fnt, 0, DT_WORDBREAK);
}

static void vga_plat_update_def_dev_labels(const char *lbl) {
    if (lbl && lbl[0]) {
        snprintf(g_in_dev_names[0], sizeof(g_in_dev_names[0]), "%s", lbl);
        snprintf(g_out_dev_names[0], sizeof(g_out_dev_names[0]), "%s", lbl);
    }
}

#include "vga_desktop_ctrl.h"

#undef CHECK
#define CHECK(cond, msg, ...) do { \
    if (!(cond)) { \
        fprintf(stderr, "FAIL [%s:%d]: " msg "\n", __FILE__, __LINE__, ##__VA_ARGS__); \
        exit(1); \
    } \
    g_checks_passed++; \
} while (0)

/* Instrumented platform callbacks */
static int g_stub_redraws = 0;
static int g_stub_saves = 0;
static int g_stub_stop_play_calls = 0;
static int g_stub_start_play_calls = 0;
static int g_stub_spawn_job_calls = 0;
static int g_stub_start_cap_calls = 0;
static int g_stub_stop_cap_calls = 0;

static uint8_t *vga_plat_read_file_alloc(const char *path, size_t *out_sz) {
    (void)path;
    if (out_sz) *out_sz = 0;
    return NULL;
}
static int vga_plat_decode_fallback(const char *path, VgaAudioData *audio, char *err, int err_cap) {
    (void)path; (void)audio; (void)err; (void)err_cap;
    return 0;
}
static void vga_plat_capture_datetime(char *date_out, size_t dcap, char *stamp_out, size_t scap) {
    if (date_out && dcap > 0) snprintf(date_out, dcap, "2026-12-22 12:00:00");
    if (stamp_out && scap > 0) snprintf(stamp_out, scap, "20261222-120000");
}
static void vga_plat_request_redraw(void) { g_stub_redraws++; }
static void vga_plat_save_settings(void) { g_stub_saves++; }
static void vga_plat_enumerate_devices(void) {
    g_in_dev_count = 2;
    g_out_dev_count = 2;
    snprintf(g_in_dev_names[0], sizeof(g_in_dev_names[0]), "Default Mic");
    snprintf(g_in_dev_names[1], sizeof(g_in_dev_names[1]), "USB Mic");
    snprintf(g_out_dev_names[0], sizeof(g_out_dev_names[0]), "Default Speakers");
    snprintf(g_out_dev_names[1], sizeof(g_out_dev_names[1]), "Headphones");
}
static int vga_plat_start_capture(int dev_idx) {
    (void)dev_idx;
    g_stub_start_cap_calls++;
    g_live_active = 1;
    return 1;
}
static void vga_plat_stop_capture(void) {
    g_stub_stop_cap_calls++;
    g_live_active = 0;
}
static void vga_plat_start_playback_at(double start_sec) {
    g_stub_start_play_calls++;
    g_playing = 1;
    g_play_pos_s = start_sec;
    g_play_anchor_pos_s = start_sec;
    g_play_anchor_ms = vga_now_ms();
}
static void vga_plat_stop_playback(void) {
    g_stub_stop_play_calls++;
    g_playing = 0;
}
static void vga_plat_spawn_analyze_job(AnalyzeJob *job) {
    g_stub_spawn_job_calls++;
    g_analyzing = 0;
    free(job);
}
static void vga_plat_on_analysis_finished(int ok) { (void)ok; }
static void vga_plat_open_file_dialog(void) {}
static void vga_plat_export_audio_dialog(void) {}
static void vga_plat_export_image_dialog(void) {}
static void vga_plat_export_report_dialog(int is_json) { (void)is_json; }
static void vga_plat_copy_clipboard(void) {}
static void vga_plat_win_minimize(void) {}
static void vga_plat_win_toggle_max(void) { g_is_maximized = !g_is_maximized; }
static void vga_plat_win_close(void) {}
static void vga_plat_handle_fdlg_action(int act, int param) { (void)act; (void)param; }
static void vga_plat_handle_fdlg_scroll(double dy_notches) { (void)dy_notches; }
static int  vga_plat_handle_fdlg_key(int vkey) { (void)vkey; return 0; }
static void vga_plat_paint_extra_modal(VgaCtx ctx, int LW, int LH, const ThemePal *pal) {
    (void)ctx; (void)LW; (void)LH; (void)pal;
}
static void vga_plat_write_stdout(const char *s, size_t len) { (void)s; (void)len; }
static void vga_plat_write_stderr(const char *s) { (void)s; }

static void stub_prepare_fonts(double sc) { (void)sc; }

static void alloc_surface(int pw, int ph) {
    free(g_px);
    g_mem_w = pw;
    g_mem_h = ph;
    g_client_w = pw;
    g_client_h = ph;
    g_px = (uint32_t *)calloc((size_t)pw * (size_t)ph, sizeof(uint32_t));
    CHECK(g_px != NULL, "alloc surface %dx%d", pw, ph);
    set_sw_clip_phys(0, 0, pw, ph);
}

static void paint_frame(int pw, int ph, int scale_pct) {
    if (g_mem_w != pw || g_mem_h != ph || !g_px) alloc_surface(pw, ph);
    g_ui_scale_pct = scale_pct;
    vga_paint_desktop_scene(NULL, pw, ph, stub_prepare_fonts);
    CHECK(g_clip_depth == 0, "Unbalanced clip stack after paint (depth=%d)", g_clip_depth);
    CHECK(g_n_hits >= 0 && g_n_hits <= MAX_HITS, "g_n_hits out of bounds: %d", g_n_hits);
}

static void build_synthetic_result(VgaResult *out_r, VgaAudioData *out_ad) {
    const int sr = 44100;
    const int n = sr * 2;
    float *pcm = (float *)calloc((size_t)n, sizeof(float));
    CHECK(pcm != NULL, "alloc synth pcm");
    const double pi = 3.14159265358979323846;
    const double fmts[4] = {790.0, 1980.0, 2940.0, 3980.0};
    const double bws[4]  = {90.0, 120.0, 170.0, 240.0};
    double y1[4] = {0}, y2[4] = {0}, b0[4], a1[4], a2[4];
    for (int k = 0; k < 4; ++k) {
        double r = exp(-pi * bws[k] / sr), w = 2.0 * pi * fmts[k] / sr;
        a1[k] = -2.0 * r * cos(w); a2[k] = r * r; b0[k] = (1.0 - r) * 2.0 * sin(w);
    }
    double phase = 0.0;
    for (int i = 0; i < n; ++i) {
        double t = (double)i / sr;
        if (fmod(t, 0.7) > 0.55) { pcm[i] = 0.0f; continue; }
        phase += 215.0 * (1.0 + 0.02 * sin(2.0 * pi * 5.0 * t)) / sr;
        if (phase >= 1.0) phase -= 1.0;
        double exc = 0.0;
        for (int h = 1; h <= 24; ++h) exc += pow((double)h, -1.25) * sin(2.0 * pi * phase * h);
        double sig = exc * 0.08;
        for (int k = 0; k < 4; ++k) {
            double o = b0[k] * exc - a1[k] * y1[k] - a2[k] * y2[k];
            y2[k] = y1[k]; y1[k] = o; sig += o * 0.15;
        }
        pcm[i] = (float)vga_clamp(sig, -0.9, 0.9);
    }
    char err[256] = "";
    memset(out_ad, 0, sizeof(*out_ad));
    CHECK(vga_prepare_audio_from_pcm(pcm, n, sr, 1, sr * 16, 2.0, "wav", "pcm_s16le", out_ad, err, sizeof(err)) == 1,
          "prepare synth audio: %s", err);
    memset(out_r, 0, sizeof(*out_r));
    CHECK(vga_analyze_audio(out_ad, "harness_clip.wav", "/tmp/harness_clip.wav", 1.0, out_r, err, sizeof(err)) == 1,
          "analyze synth audio: %s", err);
    free(pcm);
}

static void test_reanalysis_preserves_playback_guard(void) {
    /* Regression test for Audit #11: gate re-analysis must NOT stop playback when cached audio is missing or <0.25s */
    g_analyzing = 0;
    g_has_cached_audio = 0;
    memset(&g_cached_audio, 0, sizeof(g_cached_audio));
    g_playing = 1;
    g_stub_stop_play_calls = 0;
    g_stub_spawn_job_calls = 0;

    vga_launch_reanalysis_with_gate();
    CHECK(g_stub_stop_play_calls == 0 && g_playing == 1, "No-cache re-analysis must not stop playback!");
    CHECK(g_stub_spawn_job_calls == 0, "No-cache re-analysis must not spawn job!");

    /* Short (<0.25s = <4000 samples at 16kHz) cached audio must also preserve playback */
    double short_buf[16] = {0};
    g_has_cached_audio = 1;
    g_cached_audio.x16 = short_buf;
    g_cached_audio.n16 = 1000;
    vga_launch_reanalysis_with_gate();
    CHECK(g_stub_stop_play_calls == 0 && g_playing == 1, "<0.25s cache re-analysis must not stop playback!");
    CHECK(g_stub_spawn_job_calls == 0, "<0.25s cache re-analysis must not spawn job!");

    /* Short (<0.25s = <11025 samples at 44.1kHz) take PCM must also preserve playback */
    int16_t dummy_pcm[4] = {0};
    g_has_cached_audio = 0;
    g_cached_from_take_pcm = 1;
    g_play_pcm_raw = dummy_pcm;
    g_play_n = 4000;
    vga_launch_reanalysis_with_gate();
    CHECK(g_stub_stop_play_calls == 0 && g_playing == 1, "<0.25s take PCM re-analysis must not stop playback!");
    CHECK(g_stub_spawn_job_calls == 0, "<0.25s take PCM re-analysis must not spawn job!");
    g_cached_from_take_pcm = 0;
    g_play_pcm_raw = NULL;
    g_play_n = 0;

    /* Valid >=0.25s cached audio MUST stop playback and spawn the job */
    g_has_cached_audio = 1;
    g_cached_audio.x16 = short_buf;
    g_cached_audio.n16 = 8000;
    vga_launch_reanalysis_with_gate();
    CHECK(g_stub_stop_play_calls == 1 && g_playing == 0, "Valid re-analysis must stop playback!");
    CHECK(g_stub_spawn_job_calls == 1, "Valid re-analysis must spawn job!");

    /* Regression test for v1.5.4: gate change while g_analyzing==1 queues g_reanalyze_pending and fires when done */
    g_analyzing = 1;
    g_reanalyze_pending = 0;
    vga_launch_reanalysis_with_gate();
    CHECK(g_reanalyze_pending == 1 && g_stub_spawn_job_calls == 1, "In-flight gate change must queue g_reanalyze_pending!");
    g_analyzing = 0;
    vga_tick_anim_20ms(vga_now_ms());
    CHECK(g_reanalyze_pending == 0 && g_stub_spawn_job_calls == 2, "Queued gate re-analysis did not trigger on tick!");

    /* Clear borrowed pointer before cleanup */
    g_has_cached_audio = 0;
    memset(&g_cached_audio, 0, sizeof(g_cached_audio));
}

static void test_prefs_and_cli_parser(void) {
    snprintf(g_lang, sizeof(g_lang), "ja");
    snprintf(g_theme, sizeof(g_theme), "light");
    snprintf(g_expl, sizeof(g_expl), "combined");
    snprintf(g_identity, sizeof(g_identity), "nonbinary");
    g_identity_confirmed = 1;
    g_gate_idx = 2; g_gate = 1.45;
    g_auto_stop_s = 30;
    g_auto_boost = 0;
    g_ui_scale_pct = 150;

    char ini[512];
    int n = vga_serialize_desktop_prefs(ini, sizeof(ini));
    CHECK(n > 20, "serialize prefs");

    /* Reset and roundtrip parse */
    snprintf(g_lang, sizeof(g_lang), "en");
    snprintf(g_theme, sizeof(g_theme), "dark");
    snprintf(g_expl, sizeof(g_expl), "beginner");
    g_identity[0] = '\0';
    g_identity_confirmed = 0;
    g_gate_idx = 1; g_auto_stop_s = 0; g_auto_boost = 1; g_ui_scale_pct = 100;
    vga_parse_desktop_prefs(ini);
    CHECK(strcmp(g_lang, "ja") == 0 && strcmp(g_theme, "light") == 0 &&
          strcmp(g_expl, "combined") == 0 && strcmp(g_identity, "nonbinary") == 0 &&
          g_identity_confirmed == 1 && g_gate_idx == 2 && g_auto_stop_s == 30 &&
          g_auto_boost == 0 && g_ui_scale_pct == 150, "INI roundtrip mismatch");

    /* Malformed / hostile INI lines must not crash or corrupt valid fields */
    vga_parse_desktop_prefs("# comment\n; semi\nlang=INVALID_XX\nscale=-9999\ngate_idx=99\n=noval\nnoequals\n");
    CHECK(strcmp(g_lang, "ja") == 0 && g_gate_idx == 2, "Hostile INI corrupted valid state");

    /* CLI argument parser checks */
    VgaCliArgs a;
    char *argv_ok[] = {"vga", "--json", "clip.wav", "--lang", "de", "--identity", "female", "--scale", "125", "--arrays"};
    vga_parse_cli_args(10, argv_ok, &a);
    CHECK(a.invalid_err == 0 && a.json_mode == 1 && a.include_arrays == 1 &&
          strcmp(a.lang, "de") == 0 && strcmp(a.identity, "female") == 0 && a.scale_pct == 125,
          "CLI valid parse failed");
    vga_apply_cli_overrides(&a);
    CHECK(strcmp(g_lang, "de") == 0 && strcmp(g_identity, "female") == 0 && g_ui_scale_pct == 125,
          "CLI overrides failed");
    vga_print_cli_usage("vga", "Harness", 1);

    char *argv_bad[] = {"vga", "--cli", "clip.wav", "--lang", "zz"};
    vga_parse_cli_args(5, argv_bad, &a);
    CHECK(a.invalid_err != 0, "Invalid --lang should set invalid_err");

    char *argv_empty_lang[] = {"vga", "--cli", "clip.wav", "--lang", ""};
    vga_parse_cli_args(5, argv_empty_lang, &a);
    CHECK(a.invalid_err != 0, "Empty --lang must fail cleanly without OOB read");

    /* Verify clipped chart hover guard (v1.5.4) */
    g_hit_clip_on = 1; g_hit_clip_y0 = 180; g_hit_clip_y1 = 800;
    g_mouse_y = 120;
    CHECK(vga_mouse_in_clip() == 0, "Mouse above scroll clip must be rejected");
    g_mouse_y = 240;
    CHECK(vga_mouse_in_clip() == 1, "Mouse inside scroll clip must be accepted");
    g_hit_clip_on = 0;

    /* Silence unused-function warnings for entry points only invoked by platform main() */
    (void)vga_execute_analyze_job;
    (void)vga_launch_async_file_analysis;
    (void)vga_run_cli_mode;
}

static void test_ui_states_and_interactions(void) {
    vga_plat_enumerate_devices();
    vga_plat_capture_datetime(g_analysis_date, sizeof(g_analysis_date), g_analysis_stamp, sizeof(g_analysis_stamp));

    /* 1. Welcome & Onboarding views (normal, tiny 320x240, hi-scale 175%, both themes) */
    g_mode = MODE_WELCOME;
    g_has_result = 0;
    snprintf(g_theme, sizeof(g_theme), "dark");
    snprintf(g_lang, sizeof(g_lang), "en");
    paint_frame(1220, 880, 100);
    paint_frame(320, 240, 100);
    paint_frame(1220, 880, 175);

    g_show_onboarding = 1;
    g_show_onb_lang_menu = 1;
    paint_frame(1220, 880, 100);
    paint_frame(320, 240, 125);
    g_show_onb_lang_menu = 0;
    g_show_onboarding = 0;

    /* 2. Live mode with valid + NaN/Inf live history and active drill banner */
    g_mode = MODE_LIVE;
    g_live_active = 1;
    {
        float live_chunk[4410];
        for (int i = 0; i < 4410; ++i) {
            live_chunk[i] = 0.2f * sinf(2.0f * 3.14159265f * 215.0f * (float)i / 44100.0f);
        }
        vga_live_append_samples(live_chunk, 4410);
        vga_tick_live_100ms();
    }
    g_live_snap.voiced_count = 42;
    g_live_snap.cur_f0 = 215.0;
    g_live_snap.f0_median = 212.0;
    g_live_snap.vtl_cm = 14.2;
    g_live_snap.cur_female_pct = 86.0;
    g_live_snap.overall_female_pct = 86.0;
    g_live_snap.overall_male_pct = 14.0;
    g_live_snap.voiced_s = 1.8;
    g_live_snap.elapsed_s = 2.4;
    g_live_snap.level_rms = 0.14;
    g_live_hist_n = 40;
    for (int i = 0; i < g_live_hist_n; ++i) {
        g_live_hist[i].t = (double)i * 0.1;
        g_live_hist[i].f0 = (i % 5 == 0) ? NAN : ((i % 7 == 0) ? INFINITY : (200.0 + (double)i));
        g_live_hist[i].rms = (i % 6 == 0) ? NAN : 0.12;
        g_live_hist[i].f_pct = (i % 8 == 0) ? NAN : 82.0;
        g_live_hist[i].inst_pct = (i % 9 == 0) ? -INFINITY : 80.0;
    }
    g_has_active_drill = 1;
    snprintf(g_active_drill.title, sizeof(g_active_drill.title), "Brighten Resonance");
    snprintf(g_active_drill.what_to_do, sizeof(g_active_drill.what_to_do), "Keep forward placement.");
    g_show_prompt_menu = 1;
    paint_frame(1220, 880, 100);
    g_show_prompt_menu = 0;
    paint_frame(480, 360, 150);
    g_live_active = 0;

    /* 3. Full Result mode across all 5 tabs, 5-take ring, popovers, modals, themes, scales, and all 16 languages */
    VgaResult r;
    VgaAudioData ad;
    build_synthetic_result(&r, &ad);
    g_res = r;
    g_has_result = 1;
    g_cached_audio = ad;
    g_has_cached_audio = 1;
    vga_update_playable_pcm_from_audio_locked(&g_cached_audio);
    g_last_proc_ms = 14.5;
    vga_session_record_current_locked(0);
    g_last_proc_ms = 13.2;
    vga_session_record_current_locked(0);

    g_mode = MODE_RESULT;
    snprintf(g_identity, sizeof(g_identity), "female");
    g_identity_confirmed = 1;

    /* Paint all 5 tabs in dark & light themes + tiny window + scrolled states */
    for (int th = 0; th < 2; ++th) {
        snprintf(g_theme, sizeof(g_theme), th == 0 ? "dark" : "light");
        for (int tab = TAB_OVERVIEW; tab <= TAB_DETAILS; ++tab) {
            g_tab = tab;
            g_scroll_y = 0.0;
            paint_frame(1220, 880, 100);
            if (g_scroll_max > 0.0) {
                g_scroll_y = g_scroll_max;
                paint_frame(1220, 880, 100);
            }
        }
    }
    paint_frame(320, 240, 100);
    paint_frame(1220, 880, 175);

    /* Modals and popovers */
    g_show_settings = 1; paint_frame(1220, 880, 100); g_show_settings = 0;
    g_show_help = 1;     paint_frame(1220, 880, 100); g_show_help = 0;
    g_show_export_menu = 1;   paint_frame(1220, 880, 100); g_show_export_menu = 0;
    g_show_hdr_lang_menu = 1; paint_frame(1220, 880, 100); g_show_hdr_lang_menu = 0;
    g_show_take_menu = 1;     paint_frame(1220, 880, 100); g_show_take_menu = 0;

    /* Paint all 16 languages across Overview + Coaching + Details */
    for (int li = 0; li < VGA_NUM_LANGS; ++li) {
        snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[li]);
        g_tab = TAB_OVERVIEW; paint_frame(1000, 720, 100);
        g_tab = TAB_COACHING; paint_frame(1000, 720, 100);
    }
    snprintf(g_lang, sizeof(g_lang), "en");

    /* Report card offscreen render + PNG encode + WAV export + Markdown cache */
    {
        size_t wlen = 0;
        uint8_t *wmem = vga_build_export_wav_mem(&wlen);
        CHECK(wmem != NULL && wlen > 44U, "vga_build_export_wav_mem failed");
        free(wmem);
        char *md1 = get_cached_or_format_markdown_locked();
        char *md2 = get_cached_or_format_markdown_locked();
        CHECK(md1 && md2 && strcmp(md1, md2) == 0 && strstr(md1, "v1.5.4") != NULL, "cached markdown check");
        free(md1);
        free(md2);
    }
    const int rw = 1080, rh = 720;
    uint32_t *rep_px = (uint32_t *)calloc((size_t)rw * (size_t)rh, sizeof(uint32_t));
    CHECK(rep_px != NULL, "alloc report card buffer");
    char stamp[32] = "";
    CHECK(vga_render_report_card_locked(NULL, rep_px, rw, rh, stub_prepare_fonts, stamp, sizeof(stamp)) == 1,
          "vga_render_report_card_locked failed");
    size_t png_len = 0;
    uint8_t *png = vga_encode_png_bgra_mem(rep_px, rw, rh, &png_len);
    CHECK(png != NULL && png_len > 128, "report card PNG encode failed");
    free(png);
    free(rep_px);

    /* Adversarial NaN/Inf fields in VgaResult during Pitch & Formants chart rendering */
    {
        VgaResult saved = g_res;
        double sv_t = 0.0, sv_f0_2 = 0.0, sv_f0_3 = 0.0, sv_vf1 = 0.0, sv_vf2 = 0.0;
        g_res.f0_median = NAN;
        g_res.vtl_cm = INFINITY;
        g_res.f1_median = NAN;
        g_res.f2_median = -INFINITY;
        g_res.h1_h2_median_db = NAN;
        g_res.sibilant_cog_hz = NAN;
        if (g_res.n_pitch_curve > 4 && g_res.pitch_curve) {
            sv_t = g_res.pitch_curve[1].t;
            sv_f0_2 = g_res.pitch_curve[2].f0;
            sv_f0_3 = g_res.pitch_curve[3].f0;
            g_res.pitch_curve[1].t = NAN;
            g_res.pitch_curve[2].f0 = NAN;
            g_res.pitch_curve[3].f0 = INFINITY;
        }
        if (g_res.n_vowel_points > 2 && g_res.vowel_points) {
            sv_vf1 = g_res.vowel_points[0].f1;
            sv_vf2 = g_res.vowel_points[1].f2;
            g_res.vowel_points[0].f1 = NAN;
            g_res.vowel_points[1].f2 = INFINITY;
        }
        g_tab = TAB_OVERVIEW; paint_frame(1220, 880, 100);
        g_tab = TAB_PITCH;    paint_frame(1220, 880, 100);
        g_tab = TAB_FORMANTS; paint_frame(1220, 880, 100);
        g_tab = TAB_DETAILS;  paint_frame(1220, 880, 100);
        if (g_res.n_pitch_curve > 4 && g_res.pitch_curve) {
            g_res.pitch_curve[1].t = sv_t;
            g_res.pitch_curve[2].f0 = sv_f0_2;
            g_res.pitch_curve[3].f0 = sv_f0_3;
        }
        if (g_res.n_vowel_points > 2 && g_res.vowel_points) {
            g_res.vowel_points[0].f1 = sv_vf1;
            g_res.vowel_points[1].f2 = sv_vf2;
        }
        g_res = saved;
    }

    /* Interactive controller actions, pointer moves, scroll, keyboard shortcuts & timers */
    g_tab = TAB_PITCH;
    paint_frame(1220, 880, 100);
    vga_on_pointer_move(200, 200);
    vga_on_pointer_down(200, 200, -1);
    vga_on_pointer_up(200, 200);
    vga_on_pointer_leave();
    vga_handle_scroll_notches(-3.0);
    vga_handle_scroll_notches(3.0);

    static const int keys[] = {
        VKEY_DIGIT_1, VKEY_DIGIT_2, VKEY_DIGIT_3, VKEY_DIGIT_4, VKEY_DIGIT_5,
        VKEY_SPACE, VKEY_SPACE, VKEY_LBRACKET, VKEY_RBRACKET,
        VKEY_F1, VKEY_ESCAPE, VKEY_DOWN, VKEY_UP, VKEY_PAGEDOWN, VKEY_PAGEUP, VKEY_HOME, VKEY_END
    };
    for (size_t i = 0; i < sizeof(keys) / sizeof(keys[0]); ++i) {
        vga_handle_key(keys[i], 0);
        g_fake_now_ms += 20.0;
        vga_tick_anim_20ms(g_fake_now_ms);
    }
    vga_handle_key(VKEY_PLUS, 1);
    vga_handle_key(VKEY_MINUS, 1);
    vga_handle_key(VKEY_ZERO, 1);
    vga_trigger_action(ACT_CYCLE_EXPL, 0);
    vga_trigger_action(ACT_CYCLE_GOAL, 0);
    vga_trigger_action(ACT_SET_THEME, 1);
    vga_trigger_action(ACT_SET_THEME, 0);
    vga_trigger_action(ACT_TAKE_PREV, 0);
    vga_trigger_action(ACT_TAKE_NEXT, 0);
    vga_trigger_action(ACT_RESET_SETTINGS, 0);

    /* Free all session & global allocations cleanly so LSan checks 0 leaks */
    vga_session_free_all();
    vga_free_result(&g_res);
    vga_free_audio_data(&g_cached_audio);
    free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
    free(g_play_pcm_boost); g_play_pcm_boost = NULL;
    free(g_live_pcm);       g_live_pcm = NULL;
    invalidate_md_cache();
    free(g_sc);             g_sc = NULL;
    free(g_px);             g_px = NULL;
}

int main(void) {
    printf("[UI 1/3] Testing gate re-analysis playback preservation guard...\n");
    test_reanalysis_preserves_playback_guard();
    printf("[UI 2/3] Testing INI preferences roundtrip & CLI argument parser...\n");
    test_prefs_and_cli_parser();
    printf("[UI 3/3] Stress-painting 30+ adversarial UI states, 16 langs, NaN charts & controller events...\n");
    test_ui_states_and_interactions();
    printf("SUCCESS: All %d desktop UI & controller harness checks passed with 0 errors!\n", g_checks_passed);
    return 0;
}
