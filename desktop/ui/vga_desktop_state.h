#ifndef VGA_DESKTOP_STATE_H
#define VGA_DESKTOP_STATE_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>
#include <ctype.h>

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wframe-larger-than="
#include "vga_i18n.h"
#include "vga_i18n_ext.h"
#include "vga_coaching.h"
#include "vga_export.h"
#include "vga_session.h"
#pragma GCC diagnostic pop

/* -------------------------------------------------------------------------
   Shared Desktop State, Enums, Hit-Testing Metadata & 5-Take Session Engine
   (Included after platform defines VgaCtx, VgaFont, g_fnt_*, VGA_LOCK/UNLOCK,
    and vga_now_ms())
   ------------------------------------------------------------------------- */

#ifndef DT_LEFT
#define DT_LEFT         0x00000000U
#define DT_CENTER       0x00000001U
#define DT_RIGHT        0x00000002U
#define DT_VCENTER      0x00000004U
#define DT_WORDBREAK    0x00000010U
#define DT_SINGLELINE   0x00000020U
#define DT_END_ELLIPSIS 0x00008000U
#endif

enum { MODE_WELCOME = 0, MODE_RESULT = 1, MODE_LIVE = 2 };
enum { TAB_OVERVIEW = 0, TAB_COACHING = 1, TAB_PITCH = 2, TAB_FORMANTS = 3, TAB_DETAILS = 4 };

typedef struct {
    int is_live; /* 0 = file path, 1 = live recording buffer, 2 = re-analyze cached PCM */
    char path[1024];
    double gate;
} AnalyzeJob;

enum {
    ACT_NONE = 0,
    ACT_WIN_MIN,
    ACT_WIN_MAX,
    ACT_WIN_CLOSE,
    ACT_OPEN_FILE,
    ACT_GO_LIVE,
    ACT_PLAY_TOGGLE,
    ACT_TOGGLE_EXPORT_MENU,
    ACT_CLOSE_EXPORT_MENU,
    ACT_EXPORT_AUDIO,
    ACT_EXPORT_IMAGE,
    ACT_EXPORT_MD,
    ACT_EXPORT_JSON,
    ACT_DISMISS_TOAST,
    ACT_OPEN_SETTINGS,
    ACT_CLOSE_SETTINGS,
    ACT_OPEN_HELP,
    ACT_CLOSE_HELP,
    ACT_TOGGLE_PROMPT_MENU,
    ACT_CLOSE_PROMPT_MENU,
    ACT_TAB_SELECT,     /* param = 0..4 */
    ACT_ID_SELECT,      /* param = 0 (unset), 1 (female), 2 (male), 3 (nonbinary) */
    ACT_LIVE_START,
    ACT_LIVE_STOP,
    ACT_LIVE_BACK,
    ACT_LIVE_PROMPT,    /* param = 0..3 */
    ACT_COPY_REPORT,
    ACT_SET_LANG,       /* param = 0..15 */
    ACT_SET_THEME,      /* param = 0 (dark), 1 (light) */
    ACT_SET_EXPL,       /* param = 0 (combined), 1 (beginner), 2 (expert) */
    ACT_SET_MIC_PREV,
    ACT_SET_MIC_NEXT,
    ACT_SET_OUT_PREV,
    ACT_SET_OUT_NEXT,
    ACT_SET_BOOST,
    ACT_SET_REFRESH_DEV,
    ACT_SET_AUTOSTOP,   /* param = 0, 10, 15, 30, 60 */
    ACT_SET_GATE,       /* param = 0 (low/quiet), 1 (norm), 2 (high/noisy) */
    ACT_SET_SCALE,      /* param = 100, 115, 125, 150, 175 */
    ACT_PRACTICE_LIVE,
    ACT_CYCLE_EXPL,
    ACT_DISMISS_DRILL,
    ACT_RESET_SETTINGS,
    ACT_OPEN_ONBOARDING,
    ACT_CLOSE_ONBOARDING,
    ACT_ONB_PICK,       /* param = 1 (female), 2 (male), 3 (nonbinary) */
    ACT_TOGGLE_ONB_LANG_MENU,
    ACT_CLOSE_ONB_LANG_MENU,
    ACT_SEEK_PITCH_PLOT,
    ACT_SEEK_TRANSPORT,
    ACT_SEEK_SEGMENT,   /* param = segment index 0..n_segments-1 */
    ACT_CYCLE_GOAL,
    ACT_TOGGLE_HDR_LANG_MENU,
    ACT_CLOSE_HDR_LANG_MENU,
    ACT_TAKE_PREV,
    ACT_TAKE_NEXT,
    ACT_TAKE_SELECT,    /* param = 0..4 */
    ACT_TOGGLE_TAKE_MENU,
    ACT_CLOSE_TAKE_MENU,

    /* Linux Adwaita Software File Browser Actions */
    ACT_FDLG_CLOSE = 100,
    ACT_FDLG_UP,
    ACT_FDLG_HOME,
    ACT_FDLG_FILTER,
    ACT_FDLG_SELECT,
    ACT_FDLG_CONFIRM,
    ACT_FDLG_SCROLL_UP,
    ACT_FDLG_SCROLL_DOWN
};

enum {
    VKEY_NONE = 0,
    VKEY_ESCAPE = 1,
    VKEY_ENTER,
    VKEY_SPACE,
    VKEY_F1,
    VKEY_UP,
    VKEY_DOWN,
    VKEY_LEFT,
    VKEY_RIGHT,
    VKEY_PAGEUP,
    VKEY_PAGEDOWN,
    VKEY_HOME,
    VKEY_END,
    VKEY_PLUS,
    VKEY_MINUS,
    VKEY_ZERO,
    VKEY_O,
    VKEY_L,
    VKEY_R,
    VKEY_E,
    VKEY_C,
    VKEY_QUESTION,
    VKEY_LBRACKET,
    VKEY_RBRACKET,
    VKEY_DIGIT_1,
    VKEY_DIGIT_2,
    VKEY_DIGIT_3,
    VKEY_DIGIT_4,
    VKEY_DIGIT_5
};

/* Core Analysis & User Preferences */
static VgaResult g_res;
static int       g_has_result = 0;
static double    g_last_proc_ms = 0.0;

static char      g_lang[8]      = "en";
static char      g_theme[8]     = "dark";
static char      g_expl[16]     = "beginner";
static char      g_identity[16] = "";
static int       g_gate_idx     = 1;
static double    g_gate         = 1.00;
static int       g_auto_stop_s  = 0;
static int       g_auto_boost   = 1;
static int       g_mic_dev_idx  = 0;
static int       g_out_dev_idx  = 0;
static int       g_prompt_idx   = 0;
static int       g_ui_scale_pct = 100;
static double    g_draw_scale   = 1.0;

static inline int normalize_scale_pct(int v) {
    static const int presets[5] = {100, 115, 125, 150, 175};
    int best = 100, best_d = 999999;
    for (int i = 0; i < 5; ++i) {
        int d = v - presets[i];
        if (d < 0) d = -d;
        if (d < best_d) { best_d = d; best = presets[i]; }
    }
    return best;
}

/* View, Modal, Toast & Scroll State */
static int       g_mode               = MODE_WELCOME;
static int       g_tab                = TAB_OVERVIEW;
static int       g_show_settings      = 0;
static int       g_show_help          = 0;
static int       g_show_prompt_menu   = 0;
static int       g_show_export_menu   = 0;
static int       g_show_fdlg          = 0;
static int       g_identity_confirmed = 0;
static int       g_show_onboarding    = 0;
static int       g_show_onb_lang_menu = 0;
static int       g_show_hdr_lang_menu = 0;
static int       g_show_take_menu     = 0;
static volatile int g_analyzing          = 0;
static int          g_reanalyze_pending  = 0;
static int          g_is_maximized       = 0;

static char      g_error_msg[256]      = "";
static double    g_copied_until_ms     = 0.0;
static char      g_analysis_date[32]   = "";
static char      g_analysis_stamp[24]  = "";
static char      g_toast_msg[256]      = "";
static int       g_toast_is_err        = 0;
static double    g_toast_until_ms      = 0.0;

static double    g_scroll_y         = 0.0;
static double    g_scroll_max       = 0.0;
static double    g_modal_scroll_y   = 0.0;
static double    g_modal_scroll_max = 0.0;
static double    g_anim_phase       = 0.0;
static double    g_anim_result_t    = 1.0;

static inline int vga_modal_active(void) {
    return g_show_settings || g_show_help || g_show_prompt_menu ||
           g_show_export_menu || g_show_fdlg || g_show_onboarding ||
           g_show_onb_lang_menu || g_show_hdr_lang_menu || g_show_take_menu;
}

/* Audio Playback & Seek State */
static int16_t        *g_play_pcm_raw      = NULL;
static int16_t        *g_play_pcm_boost    = NULL;
static int             g_play_n            = 0;
static int             g_play_sr           = 44100;
static volatile int    g_playing           = 0;
static volatile double g_play_pos_s        = 0.0;
static volatile double g_play_anchor_pos_s = 0.0;
static volatile double g_play_anchor_ms    = 0.0;
static volatile int    g_play_seek_gen     = 0;
static volatile int    g_play_sample_idx   = 0;

/* Cached Decoded Audio for Live Noise Filter Re-Analysis */
static VgaAudioData g_cached_audio;
static int          g_has_cached_audio     = 0;
static int          g_cached_from_take_pcm = 0;
static char         g_cached_name[128]     = "";
static char         g_cached_path[512]     = "";

/* Active Coaching -> Live Practice Drill */
static VgaCoachItem g_active_drill;
static int          g_has_active_drill = 0;

/* Live Microphone Capture State */
static volatile int    g_live_active     = 0;
static float          *g_live_pcm        = NULL;
static int             g_live_len        = 0;
static int             g_live_cap        = 0;
static VgaLiveSnapshot g_live_snap;
static volatile double g_live_smooth_rms = 0.0;
static volatile double g_live_peak_lvl   = 0.0;

typedef struct { double t, f0, rms, f_pct, inst_pct; } LivePt;
#define LIVE_HIST_CAP 240
static LivePt g_live_hist[LIVE_HIST_CAP];
static int    g_live_hist_n = 0;

/* Audio Device Names */
static int  g_in_dev_count  = 1;
static int  g_out_dev_count = 1;
static char g_in_dev_names[16][64];
static char g_out_dev_names[16][64];

/* Reusable Heap Scratch Buffer (keeps all stack frames < 2 KB on Win64 MS-ABI) */
typedef struct {
    uint16_t wbuf[4096];
    char name[256], short_n[64], status[64];
    char meas[512], norms[512], interp[1024], summary[2048];
    char obs_txt[768];
    char meas_full[600];
    char norm_full[600];
    VgaCoachItem coach[6];
    int n_coach;
    char *md_cache;
    int md_valid;
} UiScratch;

static UiScratch *g_sc = NULL;

static inline void ensure_scratch(void) {
    if (!g_sc) g_sc = (UiScratch *)calloc(1, sizeof(UiScratch));
}

static inline void invalidate_md_cache_locked(void) {
    if (g_sc && g_sc->md_cache) {
        free(g_sc->md_cache);
        g_sc->md_cache = NULL;
        g_sc->md_valid = 0;
    }
}

static inline void invalidate_md_cache(void) {
    VGA_LOCK();
    invalidate_md_cache_locked();
    VGA_UNLOCK();
}

static char *get_cached_or_format_markdown_locked(void) {
    if (!g_has_result) return NULL;
    ensure_scratch();
    if (g_sc && g_sc->md_valid && g_sc->md_cache) {
        size_t n = strlen(g_sc->md_cache) + 1U;
        char *dup = (char *)malloc(n);
        if (dup) memcpy(dup, g_sc->md_cache, n);
        return dup;
    }
    char *md = vga_format_markdown_ex(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, g_analysis_date);
    if (md && g_sc) {
        free(g_sc->md_cache);
        size_t n = strlen(md) + 1U;
        g_sc->md_cache = (char *)malloc(n);
        if (g_sc->md_cache) {
            memcpy(g_sc->md_cache, md, n);
            g_sc->md_valid = 1;
        }
    }
    return md;
}

/* Hit-Testing & Scrub Layout State */
typedef struct {
    int x, y, w, h;
    int act;
    int param;
    int in_header;
} HitRect;

#define MAX_HITS 512
static HitRect g_hits[MAX_HITS];
static int g_n_hits = 0;
static int g_hover_idx = -1;
static int g_down_idx = -1;
static int g_mouse_x = -1, g_mouse_y = -1;
static int g_client_w = 1220, g_client_h = 880;
static int g_export_btn_x = 860, g_export_btn_w = 104;
static int g_hdr_lang_btn_x = 980, g_hdr_lang_btn_w = 66;
static int g_take_btn_x = 600, g_take_btn_w = 110, g_take_btn_y = 140;
static int g_prompt_btn_x = 60, g_prompt_btn_w = 240, g_prompt_btn_y = 60;
static int g_onb_lang_x = 60, g_onb_lang_y = 60;

static int    g_pitch_plot_x = 0, g_pitch_plot_w = 1;
static double g_pitch_plot_tmax = 1.0;
static int    g_seekbar_x = 0, g_seekbar_w = 1;
static int    g_scrub_act = 0;
static int    g_scrub_start_mx = -1;
static int    g_scrub_dragged = 0;
static double g_last_seek_cmd_ms = 0.0;
static int    g_hit_clip_on = 0, g_hit_clip_y0 = 0, g_hit_clip_y1 = 0;

/* In-Session 5-Take Biofeedback Ring */
typedef struct {
    VgaResult res;
    double    proc_ms;
    char      analysis_date[32];
    char      analysis_stamp[24];
    int16_t  *play_pcm_raw;
    int16_t  *play_pcm_boost;
    int       play_n;
    int       play_sr;
} VgaSessionTake;

static VgaSessionTake g_takes[VGA_MAX_SESSION_TAKES];
static int            g_n_takes  = 0;
static int            g_cur_take = -1;

static void vga_free_session_take(VgaSessionTake *tk) {
    if (!tk) return;
    vga_free_result(&tk->res);
    free(tk->play_pcm_raw);
    free(tk->play_pcm_boost);
    memset(tk, 0, sizeof(*tk));
}

static void vga_session_free_all(void) {
    for (int i = 0; i < VGA_MAX_SESSION_TAKES; ++i) {
        vga_free_session_take(&g_takes[i]);
    }
    g_n_takes = 0;
    g_cur_take = -1;
}

static void vga_session_record_current_locked(int is_reanalysis) {
    if (!g_has_result) return;
    if (is_reanalysis && g_n_takes > 0 && g_cur_take >= 0 && g_cur_take < g_n_takes) {
        VgaResult *nr = (VgaResult *)calloc(1, sizeof(VgaResult));
        if (nr) {
            if (vga_clone_result(&g_res, nr)) {
                vga_free_result(&g_takes[g_cur_take].res);
                g_takes[g_cur_take].res = *nr;
                g_takes[g_cur_take].proc_ms = g_last_proc_ms;
            }
            free(nr);
        }
        return;
    }
    int slot = 0;
    if (g_n_takes < VGA_MAX_SESSION_TAKES) {
        slot = g_n_takes++;
    } else {
        vga_free_session_take(&g_takes[0]);
        memmove(&g_takes[0], &g_takes[1], (VGA_MAX_SESSION_TAKES - 1) * sizeof(VgaSessionTake));
        memset(&g_takes[VGA_MAX_SESSION_TAKES - 1], 0, sizeof(VgaSessionTake));
        slot = VGA_MAX_SESSION_TAKES - 1;
    }
    VgaSessionTake *tk = &g_takes[slot];
    memset(tk, 0, sizeof(*tk));
    if (!vga_clone_result(&g_res, &tk->res)) {
        if (g_n_takes > 0) g_n_takes--;
        if (g_cur_take >= g_n_takes) g_cur_take = g_n_takes - 1;
        return;
    }
    tk->proc_ms = g_last_proc_ms;
    snprintf(tk->analysis_date, sizeof(tk->analysis_date), "%s", g_analysis_date);
    snprintf(tk->analysis_stamp, sizeof(tk->analysis_stamp), "%s", g_analysis_stamp);
    if (g_play_n > 0 && g_play_pcm_raw && g_play_pcm_boost) {
        size_t pbytes = (size_t)g_play_n * sizeof(int16_t);
        int16_t *pr = (int16_t *)malloc(pbytes);
        int16_t *pb = (int16_t *)malloc(pbytes);
        if (pr && pb) {
            memcpy(pr, g_play_pcm_raw, pbytes);
            memcpy(pb, g_play_pcm_boost, pbytes);
            tk->play_pcm_raw = pr;
            tk->play_pcm_boost = pb;
            tk->play_n = g_play_n;
            tk->play_sr = g_play_sr;
        } else {
            free(pr);
            free(pb);
        }
    }
    g_cur_take = slot;
    g_cached_from_take_pcm = 0;
}

static int vga_session_select_take_locked(int idx) {
    if (idx < 0 || idx >= g_n_takes) return 0;
    if (idx == g_cur_take && g_has_result) return 1;
    const VgaSessionTake *tk = &g_takes[idx];
    VgaResult *nr = (VgaResult *)calloc(1, sizeof(VgaResult));
    if (!nr) return 0;
    if (!vga_clone_result(&tk->res, nr)) {
        free(nr);
        return 0;
    }
    vga_free_result(&g_res);
    g_res = *nr;
    free(nr);

    g_has_result = 1;
    g_last_proc_ms = tk->proc_ms;
    snprintf(g_analysis_date, sizeof(g_analysis_date), "%s", tk->analysis_date);
    snprintf(g_analysis_stamp, sizeof(g_analysis_stamp), "%s", tk->analysis_stamp);

    /* Free previous take's lossless cached audio so Noise Filter re-analysis never cross-contaminates takes! */
    vga_free_audio_data(&g_cached_audio);
    g_has_cached_audio = 0;

    free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
    free(g_play_pcm_boost); g_play_pcm_boost = NULL;
    g_play_n = 0;
    if (tk->play_n > 0 && tk->play_pcm_raw && tk->play_pcm_boost) {
        size_t pbytes = (size_t)tk->play_n * sizeof(int16_t);
        int16_t *pr = (int16_t *)malloc(pbytes);
        int16_t *pb = (int16_t *)malloc(pbytes);
        if (pr && pb) {
            memcpy(pr, tk->play_pcm_raw, pbytes);
            memcpy(pb, tk->play_pcm_boost, pbytes);
            g_play_pcm_raw = pr;
            g_play_pcm_boost = pb;
            g_play_n = tk->play_n;
            g_play_sr = tk->play_sr;
        } else {
            free(pr);
            free(pb);
        }
    }
    g_play_pos_s = 0.0;
    g_play_anchor_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_play_sample_idx = 0;
    g_play_seek_gen++;
    g_cur_take = idx;
    g_anim_result_t = 1.0;
    g_has_active_drill = 0;
    g_cached_from_take_pcm = (g_play_n >= 11025) ? 1 : 0;
    snprintf(g_cached_name, sizeof(g_cached_name), "%.127s", g_res.filename);
    snprintf(g_cached_path, sizeof(g_cached_path), "%.511s", g_res.filepath);
    invalidate_md_cache_locked();
    return 1;
}

static inline double vga_play_total_dur_s_locked(void) {
    if (g_play_n > 0 && g_play_sr > 0) return (double)g_play_n / (double)g_play_sr;
    if (g_has_result && g_res.analyzed_duration_s > 0.05) return g_res.analyzed_duration_s;
    return 0.0;
}

static inline double vga_get_play_pos_s_locked(void) {
    double tot = vga_play_total_dur_s_locked();
    if (tot <= 0.0) return 0.0;
    if (g_playing && g_play_anchor_ms > 0.0) {
        double el = g_play_anchor_pos_s + (vga_now_ms() - g_play_anchor_ms) * 0.001;
        return vga_clamp(el, 0.0, tot);
    }
    return vga_clamp(g_play_pos_s, 0.0, tot);
}

static inline double vga_play_total_dur_s(void) {
    VGA_LOCK();
    double res = vga_play_total_dur_s_locked();
    VGA_UNLOCK();
    return res;
}

static inline double vga_get_play_pos_s(void) {
    VGA_LOCK();
    double res = vga_get_play_pos_s_locked();
    VGA_UNLOCK();
    return res;
}

static inline void fmt_mm_ss_tenths(double sec, char *out, size_t cap) {
    vga_fmt_mm_ss_tenths(sec, out, cap);
}

static inline const char *vga_path_basename(const char *p) {
    if (!p) return "";
    const char *a = strrchr(p, '/');
    const char *b = strrchr(p, '\\');
    const char *m = (a && b) ? ((a > b) ? a : b) : (a ? a : b);
    return m ? (m + 1) : p;
}

static inline int vga_phys_to_log(int v) {
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    return (int)floor((double)v / sc);
}

static inline int vga_log_client_w(void) {
    double sc = (g_draw_scale > 0.5) ? g_draw_scale : 1.0;
    int lw = (int)floor((double)g_client_w / sc + 0.5);
    return (lw > 320) ? lw : 320;
}

/* Frameless window border resize hit-test (1=TL, 2=T, 3=TR, 4=R, 5=BR, 6=B, 7=BL, 8=L), scaled for HiDPI */
static inline int vga_hit_resize_zone(int phys_x, int phys_y) {
    if (g_is_maximized) return 0;
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    int b = (int)floor(6.0 * sc + 0.5);
    if (b < 6) b = 6;
    int l  = (phys_x >= 0 && phys_x < b);
    int r  = (phys_x >= g_client_w - b && phys_x < g_client_w);
    int t  = (phys_y >= 0 && phys_y < b);
    int bo = (phys_y >= g_client_h - b && phys_y < g_client_h);
    if (t && l)  return 1;
    if (t && r)  return 3;
    if (bo && r) return 5;
    if (bo && l) return 7;
    if (t)       return 2;
    if (r)       return 4;
    if (bo)      return 6;
    if (l)       return 8;
    return 0;
}

static void fmt_filename_compact(const char *fn, char *out, size_t cap) {
    if (!fn || !fn[0] || cap < 8) {
        if (cap > 0) out[0] = '\0';
        return;
    }
    size_t len = strlen(fn);
    if (len <= 25) {
        snprintf(out, cap, "%s", fn);
        return;
    }
    const char *dot = strrchr(fn, '.');
    size_t tail_len = (dot && strlen(dot) <= 6) ? (strlen(dot) + 4) : 7;
    if (tail_len >= len - 6) tail_len = 6;
    size_t head_len = 13;
    while (head_len > 1 && ((unsigned char)fn[head_len] & 0xC0) == 0x80) head_len--;
    size_t tail_pos = len - tail_len;
    while (tail_pos < len && ((unsigned char)fn[tail_pos] & 0xC0) == 0x80) tail_pos++;
    snprintf(out, cap, "%.*s…%s", (int)head_len, fn, fn + tail_pos);
}

static void vga_live_append_samples(const float *s, int n) {
    double sum_sq = 0.0, pk = 0.0;
    if (s && n > 0) {
        for (int i = 0; i < n; ++i) {
            double v = (double)s[i];
            double av = fabs(v);
            sum_sq += v * v;
            if (av > pk) pk = av;
        }
    }
    VGA_LOCK();
    if (s && n > 0) {
        double rms = sqrt(sum_sq / (double)n);
        double alpha = (rms > g_live_smooth_rms) ? 0.45 : 0.18;
        g_live_smooth_rms = g_live_smooth_rms * (1.0 - alpha) + rms * alpha;
        double dpk = g_live_peak_lvl * 0.94;
        g_live_peak_lvl = (pk > dpk) ? pk : dpk;
    }
    int max_s = 44100 * 90;
    if (g_live_len + n > max_s) n = max_s - g_live_len;
    if (n > 0) {
        if (g_live_len + n > g_live_cap) {
            int nc = g_live_cap > 0 ? g_live_cap * 2 : 44100 * 16;
            while (nc < g_live_len + n) nc *= 2;
            float *nb = (float *)realloc(g_live_pcm, (size_t)nc * sizeof(float));
            if (nb) { g_live_pcm = nb; g_live_cap = nc; }
        }
        if (g_live_pcm && g_live_len + n <= g_live_cap) {
            memcpy(g_live_pcm + g_live_len, s, (size_t)n * sizeof(float));
            g_live_len += n;
        }
    }
    VGA_UNLOCK();
}

#endif /* VGA_DESKTOP_STATE_H */
