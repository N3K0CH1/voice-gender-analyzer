#define _POSIX_C_SOURCE 200809L
#define _DEFAULT_SOURCE

#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <ctype.h>
#include <math.h>
#include <time.h>
#include <sys/time.h>
#include <unistd.h>
#include <fcntl.h>
#include <errno.h>
#include <signal.h>
#include <dirent.h>
#include <dlfcn.h>
#include <pthread.h>
#include <poll.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>

#include "linux_compat.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wframe-larger-than="
#include "vga_coaching.h"
#include "vga_export.h"
#pragma GCC diagnostic pop

/* -------------------------------------------------------------------------
   Lock-Free Monotonic Millisecond Timer (uses GLIBC_2.2.5 gettimeofday)
   ------------------------------------------------------------------------- */
static double linux_now_ms(void) {
    struct timeval tv;
    static int64_t g_prev_us = 0;
    gettimeofday(&tv, NULL);
    int64_t cur_us = (int64_t)tv.tv_sec * 1000000LL + (int64_t)tv.tv_usec;
    int64_t prev = __atomic_load_n(&g_prev_us, __ATOMIC_RELAXED);
    while (cur_us > prev) {
        if (__atomic_compare_exchange_n(&g_prev_us, &prev, cur_us, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
            prev = cur_us;
            break;
        }
    }
    return (double)prev * 0.001;
}

static double vga_now_ms(void) { return linux_now_ms(); }

/* -------------------------------------------------------------------------
   Shared UI Types & State Contract with vga_ui_core.h
   ------------------------------------------------------------------------- */
typedef void *VgaCtx;
typedef int   VgaFont;

#define DT_LEFT         0x00000000U
#define DT_CENTER       0x00000001U
#define DT_RIGHT        0x00000002U
#define DT_VCENTER      0x00000004U
#define DT_WORDBREAK    0x00000010U
#define DT_SINGLELINE   0x00000020U
#define DT_END_ELLIPSIS 0x00008000U

enum { MODE_WELCOME = 0, MODE_RESULT = 1, MODE_LIVE = 2 };
enum { TAB_OVERVIEW = 0, TAB_COACHING = 1, TAB_PITCH = 2, TAB_FORMANTS = 3, TAB_DETAILS = 4 };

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

static int normalize_scale_pct(int v) {
    static const int presets[5] = {100, 115, 125, 150, 175};
    int best = 100, best_d = 999999;
    for (int i = 0; i < 5; ++i) {
        int d = abs(v - presets[i]);
        if (d < best_d) { best_d = d; best = presets[i]; }
    }
    return best;
}

static int       g_mode             = MODE_WELCOME;
static int       g_tab              = TAB_OVERVIEW;
static int       g_show_settings    = 0;
static int       g_show_help        = 0;
static int       g_show_prompt_menu = 0;
static int       g_show_export_menu = 0;
static int       g_show_fdlg        = 0;
static int       g_identity_confirmed = 0;
static int       g_show_onboarding  = 0;
#define VGA_ONB_LANG_MENU_DECLARED 1
static int       g_show_onb_lang_menu = 0;
#define VGA_EXTRA_MENUS_DECLARED 1
static int       g_show_hdr_lang_menu = 0;
static int       g_show_take_menu     = 0;
static int       g_analyzing        = 0;
static char      g_error_msg[256]   = "";
static double    g_copied_until_ms  = 0.0;
static char      g_analysis_date[32]  = "";
static char      g_analysis_stamp[24] = "";
static char      g_toast_msg[256]   = "";
static int       g_toast_is_err     = 0;
static double    g_toast_until_ms   = 0.0;

static double    g_scroll_y      = 0.0;
static double    g_scroll_max    = 0.0;
static double    g_anim_phase    = 0.0;
static double    g_anim_result_t = 1.0;

static pthread_mutex_t g_cs = PTHREAD_MUTEX_INITIALIZER;
#define VGA_LOCK()   pthread_mutex_lock(&g_cs)
#define VGA_UNLOCK() pthread_mutex_unlock(&g_cs)

/* Audio playback state */
static int16_t      *g_play_pcm_raw   = NULL;
static int16_t      *g_play_pcm_boost = NULL;
static int           g_play_n         = 0;
static int           g_play_sr        = 44100;
static volatile int  g_playing        = 0;
static double        g_play_t0_ms     = 0.0;
static double        g_play_dur_s     = 0.0;
static int           g_play_thread_ok = 0;
static pthread_t     g_play_thread;

/* Cached lossless decoded PCM buffers for live Noise Filter re-analysis */
static VgaAudioData  g_cached_audio;
static int           g_has_cached_audio = 0;
static char          g_cached_name[128] = "";
static char          g_cached_path[512] = "";

/* Active Coaching -> Live Practice Drill Banner */
static VgaCoachItem  g_active_drill;
static int           g_has_active_drill = 0;

/* Live capture state */
static volatile int    g_live_active = 0;
static int             g_live_thread_ok = 0;
static pthread_t       g_live_thread;
static float          *g_live_pcm = NULL;
static int             g_live_len = 0;
static int             g_live_cap = 0;
static VgaLiveSnapshot g_live_snap;
typedef struct { double t, f0, rms, f_pct, inst_pct; } LivePt;
#define LIVE_HIST_CAP 240
static LivePt g_live_hist[LIVE_HIST_CAP];
static int    g_live_hist_n = 0;

/* Audio device names & backend identifiers */
static int  g_in_dev_count = 1;
static int  g_out_dev_count = 1;
static char g_in_dev_names[16][64];
static char g_out_dev_names[16][64];
static char g_in_dev_ids[16][128];
static char g_out_dev_ids[16][128];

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

static void ensure_scratch(void) {
    if (!g_sc) g_sc = (UiScratch *)calloc(1, sizeof(UiScratch));
}

static void invalidate_md_cache(void) {
    if (g_sc && g_sc->md_cache) {
        free(g_sc->md_cache);
        g_sc->md_cache = NULL;
        g_sc->md_valid = 0;
    }
}

#define vga_modal_active() (g_show_settings || g_show_help || g_show_prompt_menu || g_show_export_menu || g_show_fdlg || g_show_onboarding || g_show_onb_lang_menu || g_show_hdr_lang_menu || g_show_take_menu)

static void linux_capture_local_datetime(char *date_out, size_t dcap, char *stamp_out, size_t scap) {
    time_t t = time(NULL);
    struct tm lt;
    memset(&lt, 0, sizeof(lt));
    localtime_r(&t, &lt);
    unsigned yr  = (unsigned)((lt.tm_year + 1900) % 10000);
    unsigned mon = (unsigned)((lt.tm_mon + 1) % 100);
    unsigned day = (unsigned)(lt.tm_mday % 100);
    unsigned hr  = (unsigned)(lt.tm_hour % 100);
    unsigned min = (unsigned)(lt.tm_min % 100);
    unsigned sec = (unsigned)(lt.tm_sec % 100);
    if (date_out && dcap > 0) {
        snprintf(date_out, dcap, "%04u-%02u-%02u %02u:%02u:%02u", yr, mon, day, hr, min, sec);
    }
    if (stamp_out && scap > 0) {
        snprintf(stamp_out, scap, "%04u%02u%02u_%02u%02u%02u", yr, mon, day, hr, min, sec);
    }
}

static void request_redraw(void);
static void set_linux_toast_str(const char *msg, int is_err, double dur_ms) {
    if (!msg || !msg[0]) return;
    snprintf(g_toast_msg, sizeof(g_toast_msg), "%s", msg);
    g_toast_is_err = is_err;
    g_toast_until_ms = linux_now_ms() + dur_ms;
    request_redraw();
}

/* Font indices matching g_fnt_* globals expected by vga_ui_core.h */
static VgaFont g_fnt_hero   = 0;
static VgaFont g_fnt_big    = 1;
static VgaFont g_fnt_prompt = 2;
static VgaFont g_fnt_h2     = 3;
static VgaFont g_fnt_title  = 4;
static VgaFont g_fnt_bold   = 5;
static VgaFont g_fnt_body   = 6;
static VgaFont g_fnt_small  = 7;
__attribute__((unused)) static VgaFont g_fnt_mono = 8;
#define VGA_NUM_FONTS 9

/* Forward declarations for paint surface, text, audio, and dialogs */
static int g_cairo_dirty = 0;
static volatile int g_need_redraw = 1;
static char *g_clip_text = NULL;
static int   g_clip_owner_pending = 0;

static void request_redraw(void) { g_need_redraw = 1; }
static inline void ensure_px_ready(void);
static inline void set_sw_clip(int x0, int y0, int x1, int y1);
static inline int  vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1);
static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1);
static void gdi_text_w(VgaCtx hdc, int x, int y, const char *utf8, VgaFont fnt, uint32_t col);
static int  gdi_draw_rect_w(VgaCtx hdc, int x, int y, int w, int h, const char *utf8, VgaFont fnt, uint32_t col, uint32_t flags);
static int  gdi_measure_text_w(VgaCtx hdc, const char *utf8, VgaFont fnt);
static int  gdi_measure_wrapped_h(VgaCtx hdc, const char *utf8, int w, VgaFont fnt);
static void fb_draw_char(int x, int y, int sc, char ch, uint32_t dib_col, int cx0, int cy0, int cx1, int cy1);

/* -------------------------------------------------------------------------
   dlopen Wrapper Helpers & Path / File Utilities (Zero GLIBC > 2.2.5)
   ------------------------------------------------------------------------- */
static void *try_dlopen_list(const char *const *names, int n) {
    for (int i = 0; i < n; ++i) {
        void *h = dlopen(names[i], RTLD_LAZY | RTLD_LOCAL);
        if (h) return h;
    }
    return NULL;
}

static const char *linux_basename(const char *p) {
    if (!p) return "";
    const char *s = strrchr(p, '/');
    return s ? s + 1 : p;
}

static int path_is_dir(const char *path) {
    if (!path || !path[0]) return 0;
    DIR *d = opendir(path);
    if (d) { closedir(d); return 1; }
    return 0;
}

static uint8_t *linux_read_file_alloc(const char *path, size_t *out_sz) {
    *out_sz = 0;
    if (!path || !path[0] || path_is_dir(path)) return NULL;
    int fd = open(path, O_RDONLY);
    if (fd < 0) return NULL;
    off_t fsz = lseek(fd, 0, SEEK_END);
    if (fsz <= 0 || fsz > 256LL * 1024LL * 1024LL || lseek(fd, 0, SEEK_SET) < 0) {
        close(fd);
        return NULL;
    }
    size_t sz = (size_t)fsz;
    uint8_t *buf = (uint8_t *)malloc(sz);
    if (!buf) { close(fd); return NULL; }
    size_t off = 0;
    while (off < sz) {
        ssize_t r = read(fd, buf + off, sz - off);
        if (r < 0) {
            if (errno == EINTR) continue;
            break;
        }
        if (r == 0) break;
        off += (size_t)r;
    }
    close(fd);
    if (off == 0) { free(buf); return NULL; }
    *out_sz = off;
    return buf;
}

static int linux_write_file_bytes(const char *path, const void *data, size_t len) {
    if (!path || !path[0] || (!data && len > 0)) return 0;
    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) return 0;
    const uint8_t *p = (const uint8_t *)data;
    size_t off = 0;
    while (off < len) {
        size_t chunk = len - off;
        if (chunk > 4U * 1024U * 1024U) chunk = 4U * 1024U * 1024U;
        ssize_t w = write(fd, p + off, chunk);
        if (w < 0) {
            if (errno == EINTR) continue;
            close(fd);
            return 0;
        }
        if (w == 0) {
            close(fd);
            return 0;
        }
        off += (size_t)w;
    }
    return (close(fd) == 0);
}

static int find_in_path(const char *exe, char *out_buf, size_t cap) {
    const char *path_env = getenv("PATH");
    if (!path_env || !exe || !exe[0]) return 0;
    const char *p = path_env;
    while (*p) {
        const char *c = strchr(p, ':');
        size_t len = c ? (size_t)(c - p) : strlen(p);
        if (len > 0 && len + strlen(exe) + 2 < cap) {
            memcpy(out_buf, p, len);
            out_buf[len] = '/';
            snprintf(out_buf + len + 1, cap - len - 1, "%s", exe);
            if (access(out_buf, X_OK) == 0 && !path_is_dir(out_buf)) return 1;
        }
        if (!c) break;
        p = c + 1;
    }
    return 0;
}

static void mkdir_p(const char *dir) {
    char tmp[512];
    snprintf(tmp, sizeof(tmp), "%s", dir);
    for (char *p = tmp + 1; *p; ++p) {
        if (*p == '/') {
            *p = '\0';
            mkdir(tmp, 0755);
            *p = '/';
        }
    }
    mkdir(tmp, 0755);
}

/* -------------------------------------------------------------------------
   PangoCairo Dynamic Typography + Built-in 5x7 Pixel Fallback Font
   ------------------------------------------------------------------------- */
typedef struct {
    int ready;
    void *h_cairo;
    void *h_pango;
    void *h_pangocairo;
    void *h_gobj;

    void *(*cairo_image_surface_create_for_data)(unsigned char *, int, int, int, int);
    void *(*cairo_create)(void *);
    void  (*cairo_destroy)(void *);
    void  (*cairo_surface_destroy)(void *);
    void  (*cairo_surface_flush)(void *);
    void  (*cairo_surface_mark_dirty)(void *);
    void  (*cairo_save)(void *);
    void  (*cairo_restore)(void *);
    void  (*cairo_rectangle)(void *, double, double, double, double);
    void  (*cairo_clip)(void *);
    void  (*cairo_set_source_rgb)(void *, double, double, double);
    void  (*cairo_move_to)(void *, double, double);

    void *(*pango_cairo_create_layout)(void *);
    void  (*pango_cairo_show_layout)(void *, void *);
    void  (*pango_cairo_update_layout)(void *, void *);

    void *(*pango_font_description_new)(void);
    void  (*pango_font_description_free)(void *);
    void  (*pango_font_description_set_family)(void *, const char *);
    void  (*pango_font_description_set_weight)(void *, int);
    void  (*pango_font_description_set_absolute_size)(void *, double);

    void  (*pango_layout_set_font_description)(void *, const void *);
    void  (*pango_layout_set_text)(void *, const char *, int);
    void  (*pango_layout_set_width)(void *, int);
    void  (*pango_layout_set_wrap)(void *, int);
    void  (*pango_layout_set_alignment)(void *, int);
    void  (*pango_layout_set_ellipsize)(void *, int);
    void  (*pango_layout_get_pixel_size)(void *, int *, int *);

    void  (*g_object_unref)(void *);

    void *surf;
    void *cr;
    void *descs[VGA_NUM_FONTS];
} PangoCairoApi;

static PangoCairoApi g_pc;
static int g_fonts_init = 0;

static const double VGA_LINUX_FONT_PX[VGA_NUM_FONTS]     = {30.0, 21.0, 18.0, 15.0, 13.0, 12.2, 12.2, 10.6, 12.0};
static const int    VGA_LINUX_FONT_WEIGHT[VGA_NUM_FONTS] = { 700,  700,  600,  700,  700,  600,  400,  600,  400};
static double g_pc_font_scale = 0.0;
static char   g_pc_font_lang[8] = "";

static const char *pango_ui_family_for_lang(const char *lang) {
    if (lang && strcmp(lang, "ja") == 0) {
        return "Cantarell, Noto Sans, Noto Sans CJK JP, Noto Sans CJK SC, Noto Sans CJK KR, Liberation Sans, DejaVu Sans, Sans";
    }
    if (lang && strcmp(lang, "ko") == 0) {
        return "Cantarell, Noto Sans, Noto Sans CJK KR, Noto Sans CJK SC, Noto Sans CJK JP, Liberation Sans, DejaVu Sans, Sans";
    }
    return "Cantarell, Noto Sans, Noto Sans CJK SC, Noto Sans CJK JP, Noto Sans CJK KR, Liberation Sans, DejaVu Sans, Sans";
}

static void init_pangocairo(void) {
    if (g_fonts_init) return;
    g_fonts_init = 1;

    static const char *const cairo_libs[] = {"libcairo.so.2", "libcairo.so"};
    static const char *const pango_libs[] = {"libpango-1.0.so.0", "libpango-1.0.so"};
    static const char *const pc_libs[]    = {"libpangocairo-1.0.so.0", "libpangocairo-1.0.so"};
    static const char *const gobj_libs[]  = {"libgobject-2.0.so.0", "libgobject-2.0.so"};

    g_pc.h_cairo      = try_dlopen_list(cairo_libs, 2);
    g_pc.h_pango      = try_dlopen_list(pango_libs, 2);
    g_pc.h_pangocairo = try_dlopen_list(pc_libs, 2);
    g_pc.h_gobj       = try_dlopen_list(gobj_libs, 2);
    if (!g_pc.h_cairo || !g_pc.h_pango || !g_pc.h_pangocairo || !g_pc.h_gobj) return;

    #define LOAD_SYM(h, fn) *(void **)(&g_pc.fn) = dlsym((h), #fn)
    LOAD_SYM(g_pc.h_cairo, cairo_image_surface_create_for_data);
    LOAD_SYM(g_pc.h_cairo, cairo_create);
    LOAD_SYM(g_pc.h_cairo, cairo_destroy);
    LOAD_SYM(g_pc.h_cairo, cairo_surface_destroy);
    LOAD_SYM(g_pc.h_cairo, cairo_surface_flush);
    LOAD_SYM(g_pc.h_cairo, cairo_surface_mark_dirty);
    LOAD_SYM(g_pc.h_cairo, cairo_save);
    LOAD_SYM(g_pc.h_cairo, cairo_restore);
    LOAD_SYM(g_pc.h_cairo, cairo_rectangle);
    LOAD_SYM(g_pc.h_cairo, cairo_clip);
    LOAD_SYM(g_pc.h_cairo, cairo_set_source_rgb);
    LOAD_SYM(g_pc.h_cairo, cairo_move_to);

    LOAD_SYM(g_pc.h_pangocairo, pango_cairo_create_layout);
    LOAD_SYM(g_pc.h_pangocairo, pango_cairo_show_layout);
    LOAD_SYM(g_pc.h_pangocairo, pango_cairo_update_layout);

    LOAD_SYM(g_pc.h_pango, pango_font_description_new);
    LOAD_SYM(g_pc.h_pango, pango_font_description_free);
    LOAD_SYM(g_pc.h_pango, pango_font_description_set_family);
    LOAD_SYM(g_pc.h_pango, pango_font_description_set_weight);
    LOAD_SYM(g_pc.h_pango, pango_font_description_set_absolute_size);

    LOAD_SYM(g_pc.h_pango, pango_layout_set_font_description);
    LOAD_SYM(g_pc.h_pango, pango_layout_set_text);
    LOAD_SYM(g_pc.h_pango, pango_layout_set_width);
    LOAD_SYM(g_pc.h_pango, pango_layout_set_wrap);
    LOAD_SYM(g_pc.h_pango, pango_layout_set_alignment);
    LOAD_SYM(g_pc.h_pango, pango_layout_set_ellipsize);
    LOAD_SYM(g_pc.h_pango, pango_layout_get_pixel_size);

    LOAD_SYM(g_pc.h_gobj, g_object_unref);
    #undef LOAD_SYM

    if (!g_pc.cairo_image_surface_create_for_data || !g_pc.cairo_create ||
        !g_pc.pango_cairo_create_layout || !g_pc.pango_cairo_show_layout ||
        !g_pc.pango_font_description_new || !g_pc.pango_layout_get_pixel_size ||
        !g_pc.g_object_unref) return;

    const char *ui_fam = pango_ui_family_for_lang(g_lang);
    for (int i = 0; i < VGA_NUM_FONTS; ++i) {
        void *d = g_pc.pango_font_description_new();
        if (!d) return;
        const char *fam = (i == 8)
            ? "JetBrains Mono, Liberation Mono, DejaVu Sans Mono, Monospace"
            : ui_fam;
        g_pc.pango_font_description_set_family(d, fam);
        g_pc.pango_font_description_set_weight(d, VGA_LINUX_FONT_WEIGHT[i]);
        g_pc.pango_font_description_set_absolute_size(d, VGA_LINUX_FONT_PX[i] * 1024.0);
        g_pc.descs[i] = d;
    }
    g_pc_font_scale = 1.0;
    snprintf(g_pc_font_lang, sizeof(g_pc_font_lang), "%s", g_lang);
    g_pc.ready = 1;
}

static void ensure_pangocairo_fonts_for_scale(double sc) {
    if (!g_pc.ready || sc <= 0.1) return;
    int scale_chg = (fabs(sc - g_pc_font_scale) > 0.001);
    int lang_chg  = (strcmp(g_lang, g_pc_font_lang) != 0);
    if (!scale_chg && !lang_chg) return;
    const char *ui_fam = pango_ui_family_for_lang(g_lang);
    for (int i = 0; i < VGA_NUM_FONTS; ++i) {
        if (g_pc.descs[i]) {
            if (lang_chg && i != 8) {
                g_pc.pango_font_description_set_family(g_pc.descs[i], ui_fam);
            }
            if (scale_chg) {
                g_pc.pango_font_description_set_absolute_size(g_pc.descs[i], VGA_LINUX_FONT_PX[i] * sc * 1024.0);
            }
        }
    }
    g_pc_font_scale = sc;
    snprintf(g_pc_font_lang, sizeof(g_pc_font_lang), "%s", g_lang);
}

#include "vga_ui_core.h"

static inline int phys_to_log(int v) {
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    return (int)floor((double)v / sc);
}
static inline int log_client_w(void) {
    double sc = vga_sc();
    int lw = (int)floor((double)g_client_w / sc + 0.5);
    return (lw > 320) ? lw : 320;
}
static inline int log_client_h(void) {
    double sc = vga_sc();
    int lh = (int)floor((double)g_client_h / sc + 0.5);
    return (lh > 240) ? lh : 240;
}

static void pangocairo_bind_buffer(int W, int H) {
    if (!g_pc.ready || !g_px) return;
    if (g_pc.cr)   { g_pc.cairo_destroy(g_pc.cr); g_pc.cr = NULL; }
    if (g_pc.surf) { g_pc.cairo_surface_destroy(g_pc.surf); g_pc.surf = NULL; }
    g_pc.surf = g_pc.cairo_image_surface_create_for_data((unsigned char *)g_px, 0, W, H, W * 4);
    if (g_pc.surf) g_pc.cr = g_pc.cairo_create(g_pc.surf);
}

static inline void ensure_px_ready(void) {
    if (g_cairo_dirty && g_pc.ready && g_pc.surf && g_pc.cairo_surface_flush) {
        g_pc.cairo_surface_flush(g_pc.surf);
        g_cairo_dirty = 0;
    }
}

static inline int vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1) {
    (void)ctx;
    double s = vga_sc();
    if (g_pc.ready && g_pc.cr) {
        double cx0 = floor((double)x0 * s), cy0 = floor((double)y0 * s);
        double cx1 = ceil((double)x1 * s),  cy1 = ceil((double)y1 * s);
        g_pc.cairo_save(g_pc.cr);
        g_pc.cairo_rectangle(g_pc.cr, cx0, cy0, cx1 - cx0, cy1 - cy0);
        g_pc.cairo_clip(g_pc.cr);
    }
    set_sw_clip(x0, y0, x1, y1);
    return 1;
}

static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1) {
    (void)ctx; (void)tok;
    if (g_pc.ready && g_pc.cr) g_pc.cairo_restore(g_pc.cr);
    set_sw_clip(rx0, ry0, rx1, ry1);
}

/* Built-in compact 5x7 ASCII bitmap font fallback (used only if PangoCairo absent) */
static const uint8_t FB_FONT_5X7[96][5] = {
    {0x00,0x00,0x00,0x00,0x00},{0x00,0x00,0x5F,0x00,0x00},{0x00,0x07,0x00,0x07,0x00},{0x14,0x7F,0x14,0x7F,0x14},
    {0x24,0x2A,0x7F,0x2A,0x12},{0x23,0x13,0x08,0x64,0x62},{0x36,0x49,0x55,0x22,0x50},{0x00,0x05,0x03,0x00,0x00},
    {0x00,0x1C,0x22,0x41,0x00},{0x00,0x41,0x22,0x1C,0x00},{0x14,0x08,0x3E,0x08,0x14},{0x08,0x08,0x3E,0x08,0x08},
    {0x00,0x50,0x30,0x00,0x00},{0x08,0x08,0x08,0x08,0x08},{0x00,0x60,0x60,0x00,0x00},{0x20,0x10,0x08,0x04,0x02},
    {0x3E,0x51,0x49,0x45,0x3E},{0x00,0x42,0x7F,0x40,0x00},{0x42,0x61,0x51,0x49,0x46},{0x21,0x41,0x45,0x4B,0x31},
    {0x18,0x14,0x12,0x7F,0x10},{0x27,0x45,0x45,0x45,0x39},{0x3C,0x4A,0x49,0x49,0x30},{0x01,0x71,0x09,0x05,0x03},
    {0x36,0x49,0x49,0x49,0x36},{0x06,0x49,0x49,0x29,0x1E},{0x00,0x36,0x36,0x00,0x00},{0x00,0x56,0x36,0x00,0x00},
    {0x08,0x14,0x22,0x41,0x00},{0x14,0x14,0x14,0x14,0x14},{0x00,0x41,0x22,0x14,0x08},{0x02,0x01,0x51,0x09,0x06},
    {0x32,0x49,0x79,0x41,0x3E},{0x7E,0x11,0x11,0x11,0x7E},{0x7F,0x49,0x49,0x49,0x36},{0x3E,0x41,0x41,0x41,0x22},
    {0x7F,0x41,0x41,0x22,0x1C},{0x7F,0x49,0x49,0x49,0x41},{0x7F,0x09,0x09,0x09,0x01},{0x3E,0x41,0x49,0x49,0x7A},
    {0x7F,0x08,0x08,0x08,0x7F},{0x00,0x41,0x7F,0x41,0x00},{0x20,0x40,0x41,0x3F,0x01},{0x7F,0x08,0x14,0x22,0x41},
    {0x7F,0x40,0x40,0x40,0x40},{0x7F,0x02,0x0C,0x02,0x7F},{0x7F,0x04,0x08,0x10,0x7F},{0x3E,0x41,0x41,0x41,0x3E},
    {0x7F,0x09,0x09,0x09,0x06},{0x3E,0x41,0x51,0x21,0x5E},{0x7F,0x09,0x19,0x29,0x46},{0x46,0x49,0x49,0x49,0x31},
    {0x01,0x01,0x7F,0x01,0x01},{0x3F,0x40,0x40,0x40,0x3F},{0x1F,0x20,0x40,0x20,0x1F},{0x3F,0x40,0x38,0x40,0x3F},
    {0x63,0x14,0x08,0x14,0x63},{0x07,0x08,0x70,0x08,0x07},{0x61,0x51,0x49,0x45,0x43},{0x00,0x7F,0x41,0x41,0x00},
    {0x02,0x04,0x08,0x10,0x20},{0x00,0x41,0x41,0x7F,0x00},{0x04,0x02,0x01,0x02,0x04},{0x40,0x40,0x40,0x40,0x40},
    {0x00,0x01,0x02,0x04,0x00},{0x20,0x54,0x54,0x54,0x78},{0x7F,0x48,0x44,0x44,0x38},{0x38,0x44,0x44,0x44,0x20},
    {0x38,0x44,0x44,0x48,0x7F},{0x38,0x54,0x54,0x54,0x18},{0x08,0x7E,0x09,0x01,0x02},{0x0C,0x52,0x52,0x52,0x3E},
    {0x7F,0x08,0x04,0x04,0x78},{0x00,0x44,0x7D,0x40,0x00},{0x20,0x40,0x44,0x3D,0x00},{0x7F,0x10,0x28,0x44,0x00},
    {0x00,0x41,0x7F,0x40,0x00},{0x7C,0x04,0x18,0x04,0x78},{0x7C,0x08,0x04,0x04,0x78},{0x38,0x44,0x44,0x44,0x38},
    {0x7C,0x14,0x14,0x14,0x08},{0x08,0x14,0x14,0x18,0x7C},{0x7C,0x08,0x04,0x04,0x08},{0x48,0x54,0x54,0x54,0x20},
    {0x04,0x3F,0x44,0x40,0x20},{0x3C,0x40,0x40,0x20,0x7C},{0x1C,0x20,0x40,0x20,0x1C},{0x3C,0x40,0x30,0x40,0x3C},
    {0x44,0x28,0x10,0x28,0x44},{0x0C,0x50,0x50,0x50,0x3C},{0x44,0x64,0x54,0x4C,0x44},{0x00,0x08,0x36,0x41,0x00},
    {0x00,0x00,0x7F,0x00,0x00},{0x00,0x41,0x36,0x08,0x00},{0x10,0x08,0x08,0x10,0x08},{0x7F,0x7F,0x7F,0x7F,0x7F}
};

static uint32_t next_utf8_cp(const char **sp) {
    const unsigned char *p = (const unsigned char *)*sp;
    uint32_t c = p[0];
    if (c < 0x80U) { (*sp) += 1; return c; }
    if ((c & 0xE0U) == 0xC0U && (p[1] & 0xC0U) == 0x80U) {
        (*sp) += 2;
        return ((c & 0x1FU) << 6) | (p[1] & 0x3FU);
    }
    if ((c & 0xF0U) == 0xE0U && (p[1] & 0xC0U) == 0x80U && (p[2] & 0xC0U) == 0x80U) {
        (*sp) += 3;
        return ((c & 0x0FU) << 12) | ((p[1] & 0x3FU) << 6) | (p[2] & 0x3FU);
    }
    if ((c & 0xF8U) == 0xF0U && p[1] && p[2] && p[3]) {
        (*sp) += 4;
        return ((c & 0x07U) << 18) | ((p[1] & 0x3FU) << 12) | ((p[2] & 0x3FU) << 6) | (p[3] & 0x3FU);
    }
    (*sp) += 1;
    return '?';
}

static char fold_cp_ascii(uint32_t cp) {
    if (cp >= 32 && cp < 127) return (char)cp;
    if (cp == 0x2014 || cp == 0x2013) return '-';
    if (cp == 0x2022 || cp == 0x00B7) return '*';
    if (cp == 0x2192 || cp == 0x203A) return '>';
    if (cp == 0x2039) return '<';
    if (cp == 0x0394) return 'D';
    if (cp == 0x2713) return '*';
    if (cp == 0x25B2 || cp == 0x25BE || cp == 0x25BC) return 'v';
    if (cp == 0x00A0 || cp == 0x202F) return ' ';
    if (cp >= 0xC0 && cp <= 0xC5) return 'A';
    if (cp == 0xE4 || cp == 0xE0 || cp == 0xE1 || cp == 0xE2 || cp == 0xE3 || cp == 0xE5) return 'a';
    if (cp == 0xF6 || cp == 0xF2 || cp == 0xF3 || cp == 0xF4 || cp == 0xF5) return 'o';
    if (cp == 0xFC || cp == 0xF9 || cp == 0xFA || cp == 0xFB) return 'u';
    if (cp == 0xDF) return 's';
    if (cp == 0xE7) return 'c';
    if (cp >= 0xE8 && cp <= 0xEB) return 'e';
    if (cp >= 0xEC && cp <= 0xEF) return 'i';
    if (cp == 0xF1) return 'n';
    return '?';
}

static int fb_scale_for_font(VgaFont f) {
    if (f == g_fnt_hero) return 4;
    if (f == g_fnt_big || f == g_fnt_prompt) return 3;
    return 2;
}

static void fb_draw_char(int x, int y, int sc, char ch, uint32_t dib_col, int cx0, int cy0, int cx1, int cy1) {
    int idx = ((unsigned char)ch >= 32 && (unsigned char)ch < 127) ? ((unsigned char)ch - 32) : ('?' - 32);
    for (int col = 0; col < 5; ++col) {
        uint8_t bits = FB_FONT_5X7[idx][col];
        for (int row = 0; row < 7; ++row) {
            if (!(bits & (1U << row))) continue;
            for (int dy = 0; dy < sc; ++dy) {
                int py = y + row * sc + dy;
                if (py < cy0 || py >= cy1) continue;
                for (int dx = 0; dx < sc; ++dx) {
                    int px = x + col * sc + dx;
                    if (px >= cx0 && px < cx1) g_px[py * g_mem_w + px] = dib_col;
                }
            }
        }
    }
}

static void gdi_text_w(VgaCtx hdc, int x, int y, const char *utf8, VgaFont fnt, uint32_t col) {
    (void)hdc;
    if (!utf8 || !utf8[0] || fnt < 0 || fnt >= VGA_NUM_FONTS) return;
    double s = vga_sc();
    if (g_pc.ready && g_pc.cr && g_pc.surf) {
        g_pc.cairo_surface_mark_dirty(g_pc.surf);
        void *lay = g_pc.pango_cairo_create_layout(g_pc.cr);
        if (!lay) return;
        g_pc.pango_layout_set_font_description(lay, g_pc.descs[fnt]);
        g_pc.pango_layout_set_width(lay, -1);
        g_pc.pango_layout_set_ellipsize(lay, 0);
        g_pc.pango_layout_set_alignment(lay, 0);
        g_pc.pango_layout_set_text(lay, utf8, -1);
        g_pc.cairo_set_source_rgb(
            g_pc.cr,
            (double)(col & 0xFFU) / 255.0,
            (double)((col >> 8) & 0xFFU) / 255.0,
            (double)((col >> 16) & 0xFFU) / 255.0
        );
        g_pc.cairo_move_to(g_pc.cr, (double)x * s, (double)y * s);
        g_pc.pango_cairo_show_layout(g_pc.cr, lay);
        g_pc.g_object_unref(lay);
        g_cairo_dirty = 1;
        return;
    }
    int sc = fb_scale_for_font(fnt);
    uint32_t dc = 0xFF000000U | ((col & 0xFFU) << 16) | (col & 0xFF00U) | ((col >> 16) & 0xFFU);
    const char *p = utf8;
    int bsc = (int)floor((double)sc * s + 0.5); if (bsc < 1) bsc = 1;
    int cx0 = vga_sx((double)x), cy = vga_sx((double)y), cx = cx0;
    int icx0 = (g_clip_x0 > 0) ? g_clip_x0 : 0;
    int icy0 = (g_clip_y0 > 0) ? g_clip_y0 : 0;
    int icx1 = (g_clip_x1 > 0 && g_clip_x1 < g_mem_w) ? g_clip_x1 : g_mem_w;
    int icy1 = (g_clip_y1 > 0 && g_clip_y1 < g_mem_h) ? g_clip_y1 : g_mem_h;
    while (*p) {
        uint32_t cp = next_utf8_cp(&p);
        if (cp == '\n') { cx = cx0; cy += bsc * 9; continue; }
        char c = fold_cp_ascii(cp);
        fb_draw_char(cx, cy, bsc, c, dc, icx0, icy0, icx1, icy1);
        cx += bsc * 6;
    }
}

static int gdi_measure_text_w(VgaCtx hdc, const char *utf8, VgaFont fnt) {
    (void)hdc;
    if (!utf8 || !utf8[0] || fnt < 0 || fnt >= VGA_NUM_FONTS) return 0;
    double s = vga_sc();
    if (g_pc.ready && g_pc.cr) {
        void *lay = g_pc.pango_cairo_create_layout(g_pc.cr);
        if (!lay) return 0;
        g_pc.pango_layout_set_font_description(lay, g_pc.descs[fnt]);
        g_pc.pango_layout_set_width(lay, -1);
        g_pc.pango_layout_set_ellipsize(lay, 0);
        g_pc.pango_layout_set_text(lay, utf8, -1);
        int pw = 0, ph = 0;
        g_pc.pango_layout_get_pixel_size(lay, &pw, &ph);
        g_pc.g_object_unref(lay);
        return (int)ceil((double)pw / s);
    }
    int sc = fb_scale_for_font(fnt), cnt = 0;
    const char *p = utf8;
    while (*p) { next_utf8_cp(&p); cnt++; }
    return cnt * sc * 6;
}

static int gdi_measure_wrapped_h(VgaCtx hdc, const char *utf8, int w, VgaFont fnt) {
    (void)hdc;
    if (!utf8 || !utf8[0] || w <= 4 || fnt < 0 || fnt >= VGA_NUM_FONTS) return 0;
    double s = vga_sc();
    if (g_pc.ready && g_pc.cr) {
        void *lay = g_pc.pango_cairo_create_layout(g_pc.cr);
        if (!lay) return 24;
        int sw = (int)floor((double)w * s + 0.5); if (sw < 1) sw = 1;
        g_pc.pango_layout_set_font_description(lay, g_pc.descs[fnt]);
        g_pc.pango_layout_set_width(lay, sw * 1024);
        g_pc.pango_layout_set_wrap(lay, 2 /* PANGO_WRAP_WORD_CHAR */);
        g_pc.pango_layout_set_ellipsize(lay, 0);
        g_pc.pango_layout_set_text(lay, utf8, -1);
        int pw = 0, ph = 0;
        g_pc.pango_layout_get_pixel_size(lay, &pw, &ph);
        g_pc.g_object_unref(lay);
        return (int)ceil((double)ph / s);
    }
    int sc = fb_scale_for_font(fnt);
    int cpl = w / (sc * 6); if (cpl < 1) cpl = 1;
    int lines = 1, col = 0;
    const char *p = utf8;
    while (*p) {
        uint32_t cp = next_utf8_cp(&p);
        if (cp == '\n' || col >= cpl) { lines++; col = 0; }
        if (cp != '\n') col++;
    }
    return lines * (sc * 9);
}

static int gdi_draw_rect_w(VgaCtx hdc, int x, int y, int w, int h, const char *utf8, VgaFont fnt, uint32_t col, uint32_t flags) {
    (void)hdc;
    if (!utf8 || !utf8[0] || w <= 0 || h <= 0 || fnt < 0 || fnt >= VGA_NUM_FONTS) return 0;
    double s = vga_sc();
    if (g_pc.ready && g_pc.cr && g_pc.surf) {
        g_pc.cairo_surface_mark_dirty(g_pc.surf);
        void *lay = g_pc.pango_cairo_create_layout(g_pc.cr);
        if (!lay) return 0;
        g_pc.pango_layout_set_font_description(lay, g_pc.descs[fnt]);
        g_pc.pango_layout_set_text(lay, utf8, -1);

        int sx = (int)floor((double)x * s + 0.5);
        int sy = (int)floor((double)y * s + 0.5);
        int sw = (int)ceil((double)w * s); if (sw < 1) sw = 1;
        int sh = (int)ceil((double)h * s); if (sh < 1) sh = 1;

        int align = (flags & DT_CENTER) ? 1 : ((flags & DT_RIGHT) ? 2 : 0);
        int wrap = (flags & DT_WORDBREAK) ? 1 : 0;
        int ellip = (!wrap && (flags & DT_END_ELLIPSIS)) ? 1 : 0;

        if (wrap) {
            g_pc.pango_layout_set_width(lay, sw * 1024);
            g_pc.pango_layout_set_wrap(lay, 2 /* WORD_CHAR */);
            g_pc.pango_layout_set_ellipsize(lay, 0);
            g_pc.pango_layout_set_alignment(lay, align);
        } else if (ellip) {
            g_pc.pango_layout_set_width(lay, sw * 1024);
            g_pc.pango_layout_set_ellipsize(lay, 3 /* PANGO_ELLIPSIZE_END */);
            g_pc.pango_layout_set_alignment(lay, align);
        } else {
            g_pc.pango_layout_set_width(lay, -1);
            g_pc.pango_layout_set_ellipsize(lay, 0);
            g_pc.pango_layout_set_alignment(lay, 0);
        }

        int pw = 0, ph = 0;
        g_pc.pango_layout_get_pixel_size(lay, &pw, &ph);
        int tx = sx;
        int ty = (flags & DT_VCENTER) ? (sy + (sh - ph) / 2) : sy;
        if (!wrap && !ellip) {
            if (flags & DT_CENTER) tx = sx + (sw - pw) / 2;
            else if (flags & DT_RIGHT) tx = sx + sw - pw;
        }

        g_pc.cairo_save(g_pc.cr);
        g_pc.cairo_rectangle(g_pc.cr, (double)sx, (double)sy, (double)sw, (double)sh);
        g_pc.cairo_clip(g_pc.cr);
        g_pc.cairo_set_source_rgb(
            g_pc.cr,
            (double)(col & 0xFFU) / 255.0,
            (double)((col >> 8) & 0xFFU) / 255.0,
            (double)((col >> 16) & 0xFFU) / 255.0
        );
        g_pc.cairo_move_to(g_pc.cr, (double)tx, (double)ty);
        g_pc.pango_cairo_show_layout(g_pc.cr, lay);
        g_pc.cairo_restore(g_pc.cr);
        g_pc.g_object_unref(lay);
        g_cairo_dirty = 1;
        return (int)ceil((double)ph / s);
    }

    int sc = fb_scale_for_font(fnt);
    int bsc = (int)floor((double)sc * s + 0.5); if (bsc < 1) bsc = 1;
    int sx = vga_sx((double)x), sy = vga_sx((double)y);
    int sw = vga_sx((double)w), sh = vga_sx((double)h);
    int ix0 = (g_clip_x0 > sx) ? g_clip_x0 : sx;
    int iy0 = (g_clip_y0 > sy) ? g_clip_y0 : sy;
    int ix1 = (g_clip_x1 > 0 && g_clip_x1 < sx + sw) ? g_clip_x1 : (sx + sw);
    int iy1 = (g_clip_y1 > 0 && g_clip_y1 < sy + sh) ? g_clip_y1 : (sy + sh);
    if (ix1 > g_mem_w) ix1 = g_mem_w;
    if (iy1 > g_mem_h) iy1 = g_mem_h;
    int lh = bsc * 9;
    uint32_t dc = 0xFF000000U | ((col & 0xFFU) << 16) | (col & 0xFF00U) | ((col >> 16) & 0xFFU);
    if (flags & DT_WORDBREAK) {
        int cpl = sw / (bsc * 6); if (cpl < 1) cpl = 1;
        int cx = sx, cy = sy, line_c = 0;
        const char *p = utf8;
        while (*p && cy + lh <= sy + sh + bsc * 7) {
            uint32_t cp = next_utf8_cp(&p);
            if (cp == '\n' || line_c >= cpl) { cx = sx; cy += lh; line_c = 0; }
            if (cp != '\n') {
                fb_draw_char(cx, cy, bsc, fold_cp_ascii(cp), dc, ix0, iy0, ix1, iy1);
                cx += bsc * 6; line_c++;
            }
        }
        return (int)ceil((double)((cy - sy) + lh) / s);
    }
    int tw = gdi_measure_text_w(hdc, utf8, fnt) * bsc / sc;
    int tx = sx;
    if (flags & DT_CENTER) tx = sx + (sw - tw) / 2;
    else if (flags & DT_RIGHT) tx = sx + sw - tw;
    int ty = (flags & DT_VCENTER) ? (sy + (sh - bsc * 7) / 2) : sy;
    const char *p = utf8;
    while (*p) {
        uint32_t cp = next_utf8_cp(&p);
        if (cp == '\n') { tx = sx; ty += lh; continue; }
        fb_draw_char(tx, ty, bsc, fold_cp_ascii(cp), dc, ix0, iy0, ix1, iy1);
        tx += bsc * 6;
    }
    return sc * 7;
}

/* -------------------------------------------------------------------------
   Settings INI Persistence ($XDG_CONFIG_HOME / ~/.config)
   ------------------------------------------------------------------------- */
static void get_settings_path(char *buf, size_t cap) {
    const char *xdg = getenv("XDG_CONFIG_HOME");
    const char *home = getenv("HOME");
    char dir[460];
    if (xdg && xdg[0]) {
        snprintf(dir, sizeof(dir), "%s/voice-gender-analyzer", xdg);
    } else if (home && home[0]) {
        snprintf(dir, sizeof(dir), "%s/.config/voice-gender-analyzer", home);
    } else {
        snprintf(dir, sizeof(dir), "/tmp/voice-gender-analyzer-cfg");
    }
    mkdir_p(dir);
    snprintf(buf, cap, "%s/settings.ini", dir);
}

static void save_linux_settings(void) {
    char p[512];
    get_settings_path(p, sizeof(p));
    FILE *f = fopen(p, "wb");
    if (!f) return;
    fprintf(f, "lang=%s\ntheme=%s\nexpl=%s\nidentity=%s\nidentity_confirmed=%d\ngate_idx=%d\nauto_stop=%d\nauto_boost=%d\nscale=%d\n",
            g_lang, g_theme, g_expl, g_identity, g_identity_confirmed ? 1 : 0, g_gate_idx, g_auto_stop_s, g_auto_boost, g_ui_scale_pct);
    fclose(f);
}

static void step_ui_scale(int delta) {
    static const int presets[5] = {100, 115, 125, 150, 175};
    if (delta == 0) {
        g_ui_scale_pct = 100;
    } else {
        int cur = 0;
        for (int i = 0; i < 5; ++i) {
            if (g_ui_scale_pct == presets[i]) { cur = i; break; }
        }
        int nxt = cur + ((delta > 0) ? 1 : -1);
        if (nxt < 0) nxt = 0;
        if (nxt > 4) nxt = 4;
        g_ui_scale_pct = presets[nxt];
    }
    g_scroll_y = 0.0;
    save_linux_settings();
    request_redraw();
}

static void load_linux_settings(void) {
    char p[512];
    get_settings_path(p, sizeof(p));
    FILE *f = fopen(p, "rb");
    if (!f) return;
    char line[128];
    int saw_idc = 0;
    while (fgets(line, sizeof(line), f)) {
        char *nl = strchr(line, '\n'); if (nl) *nl = '\0';
        char *cr = strchr(line, '\r'); if (cr) *cr = '\0';
        if (strncmp(line, "lang=", 5) == 0) {
            for (int li = 0; li < VGA_NUM_LANGS; ++li) {
                if (strcmp(line + 5, VGA_LANG_CODES[li]) == 0) {
                    snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[li]);
                    break;
                }
            }
        } else if (strncmp(line, "theme=", 6) == 0) {
            snprintf(g_theme, sizeof(g_theme), (strcmp(line + 6, "light") == 0) ? "light" : "dark");
        } else if (strncmp(line, "expl=", 5) == 0) {
            if (strcmp(line + 5, "beginner") == 0 || strcmp(line + 5, "expert") == 0 || strcmp(line + 5, "combined") == 0) {
                snprintf(g_expl, sizeof(g_expl), "%.15s", line + 5);
            }
        } else if (strncmp(line, "identity=", 9) == 0) {
            if (strcmp(line + 9, "female") == 0 || strcmp(line + 9, "male") == 0 || strcmp(line + 9, "nonbinary") == 0) {
                snprintf(g_identity, sizeof(g_identity), "%.15s", line + 9);
            }
        } else if (strncmp(line, "identity_confirmed=", 19) == 0) {
            saw_idc = 1;
            g_identity_confirmed = (atoi(line + 19) != 0);
        } else if (strncmp(line, "gate_idx=", 9) == 0) {
            int gi = atoi(line + 9);
            if (gi >= 0 && gi <= 2) {
                static const double gvals[3] = {0.70, 1.00, 1.45};
                g_gate_idx = gi; g_gate = gvals[gi];
            }
        } else if (strncmp(line, "auto_stop=", 10) == 0) {
            int as = atoi(line + 10);
            if (as == 0 || as == 10 || as == 15 || as == 30 || as == 60) g_auto_stop_s = as;
        } else if (strncmp(line, "auto_boost=", 11) == 0) {
            g_auto_boost = (atoi(line + 11) != 0);
        } else if (strncmp(line, "scale=", 6) == 0) {
            g_ui_scale_pct = normalize_scale_pct(atoi(line + 6));
        }
    }
    if (!saw_idc && (strcmp(g_identity, "female") == 0 || strcmp(g_identity, "male") == 0 || strcmp(g_identity, "nonbinary") == 0)) {
        g_identity_confirmed = 1;
    }
    fclose(f);
}

/* -------------------------------------------------------------------------
   Audio Decode + Optional ffmpeg Container Fallback + Analysis Worker
   ------------------------------------------------------------------------- */
static int linux_decode_with_optional_ffmpeg(
    const char *path, VgaAudioData *audio, char *err_buf, int err_cap
) {
    char ff_path[512];
    if (!find_in_path("ffmpeg", ff_path, sizeof(ff_path))) return 0;

    int pfd[2];
    if (pipe(pfd) != 0) return 0;
    pid_t pid = fork();
    if (pid < 0) { close(pfd[0]); close(pfd[1]); return 0; }
    if (pid == 0) {
        close(pfd[0]);
        dup2(pfd[1], STDOUT_FILENO);
        int dn = open("/dev/null", O_WRONLY);
        if (dn >= 0) { dup2(dn, STDERR_FILENO); close(dn); }
        close(pfd[1]);
        execlp("ffmpeg", "ffmpeg", "-v", "error", "-nostdin", "-i", path,
               "-vn", "-sn", "-dn", "-t", "90", "-ac", "1", "-ar", "44100",
               "-f", "f32le", "pipe:1", (char *)NULL);
        _exit(127);
    }
    close(pfd[1]);

    size_t cap = 44100 * 16;
    float *pcm = (float *)malloc(cap * sizeof(float));
    uint8_t *byte_buf = (uint8_t *)malloc(16384U);
    if (!pcm || !byte_buf) { free(pcm); free(byte_buf); close(pfd[0]); waitpid(pid, NULL, 0); return 0; }

    size_t cnt = 0, carry = 0;
    for (;;) {
        ssize_t r = read(pfd[0], byte_buf + carry, 16384U - carry);
        if (r <= 0) break;
        size_t tot = carry + (size_t)r;
        size_t nf = tot / sizeof(float);
        if (nf > 0) {
            if (cnt + nf > cap) {
                size_t nc = cap * 2;
                while (nc < cnt + nf) nc *= 2;
                float *nb = (float *)realloc(pcm, nc * sizeof(float));
                if (!nb) break;
                pcm = nb; cap = nc;
            }
            memcpy(pcm + cnt, byte_buf, nf * sizeof(float));
            cnt += nf;
        }
        carry = tot - nf * sizeof(float);
        if (carry > 0) memmove(byte_buf, byte_buf + nf * sizeof(float), carry);
        if (cnt >= (size_t)(44100 * 90)) break;
    }
    free(byte_buf);
    close(pfd[0]);
    int status = 1;
    waitpid(pid, &status, 0);
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0 || cnt < 11025) {
        free(pcm);
        return 0;
    }
    int ok = vga_prepare_audio_from_pcm(
        pcm, (int)cnt, 44100, 1, 0, (double)cnt / 44100.0,
        "ffmpeg_container", "pcm_f32", audio, err_buf, err_cap
    );
    free(pcm);
    return ok;
}

static void build_playable_pcm_from_mono(const double *pcm, int ns, int sr, double gain_applied_db) {
    if (g_play_pcm_raw)   { free(g_play_pcm_raw); g_play_pcm_raw = NULL; }
    if (g_play_pcm_boost) { free(g_play_pcm_boost); g_play_pcm_boost = NULL; }
    g_play_n = 0;
    if (!pcm || ns <= 0 || sr <= 0) return;

    int out_sr = sr;
    int max_s = out_sr * 90;
    int out_n = ns;
    if (out_n > max_s) out_n = max_s;
    if (out_n < 100) return;

    /* audio.x44 is already peak-normalized by gain_applied_db; recover original level for raw playback */
    double unboost = pow(10.0, -gain_applied_db / 20.0);
    if (unboost <= 0.0 || unboost > 100.0) unboost = 1.0;

    int16_t *raw = (int16_t *)malloc((size_t)out_n * sizeof(int16_t));
    int16_t *bst = (int16_t *)malloc((size_t)out_n * sizeof(int16_t));
    if (!raw || !bst) { free(raw); free(bst); return; }

    for (int i = 0; i < out_n; ++i) {
        double vb = vga_clamp(pcm[i], -1.0, 1.0);
        double vr = vga_clamp(pcm[i] * unboost, -1.0, 1.0);
        raw[i] = (int16_t)(vr * 32767.0);
        bst[i] = (int16_t)(vb * 32767.0);
    }
    g_play_pcm_raw = raw;
    g_play_pcm_boost = bst;
    g_play_n = out_n;
    g_play_sr = out_sr;
    g_play_pos_s = 0.0;
    g_play_anchor_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_play_sample_idx = 0;
}

/* -------------------------------------------------------------------------
   Runtime dlopen Audio Engine (PulseAudio / PipeWire + ALSA Fallback)
   ------------------------------------------------------------------------- */
typedef struct {
    int ready;
    void *h_pa;
    void *h_pas;
    void *(*pa_mainloop_new)(void);
    void *(*pa_mainloop_get_api)(void *);
    int   (*pa_mainloop_iterate)(void *, int, int *);
    void  (*pa_mainloop_free)(void *);
    void *(*pa_context_new)(void *, const char *);
    int   (*pa_context_connect)(void *, const char *, int, void *);
    int   (*pa_context_get_state)(void *);
    void  (*pa_context_disconnect)(void *);
    void  (*pa_context_unref)(void *);
    void *(*pa_context_get_source_info_list)(void *, void *, void *);
    void *(*pa_context_get_sink_info_list)(void *, void *, void *);
    int   (*pa_operation_get_state)(void *);
    void  (*pa_operation_unref)(void *);

    void *(*pa_simple_new)(const char *, const char *, int, const char *, const char *, const void *, const void *, const void *, int *);
    void  (*pa_simple_free)(void *);
    int   (*pa_simple_read)(void *, void *, size_t, int *);
    int   (*pa_simple_write)(void *, const void *, size_t, int *);
    int   (*pa_simple_drain)(void *, int *);
    int   (*pa_simple_flush)(void *, int *);
} PulseApi;

typedef struct {
    int ready;
    void *h_alsa;
    int   (*snd_pcm_open)(void **, const char *, int, int);
    int   (*snd_pcm_close)(void *);
    int   (*snd_pcm_set_params)(void *, int, int, unsigned int, unsigned int, int, unsigned int);
    long  (*snd_pcm_readi)(void *, void *, unsigned long);
    long  (*snd_pcm_writei)(void *, const void *, unsigned long);
    int   (*snd_pcm_prepare)(void *);
    int   (*snd_pcm_recover)(void *, int, int);
    int   (*snd_pcm_drain)(void *);
    int   (*snd_pcm_drop)(void *);
    int   (*snd_device_name_hint)(int, const char *, void ***);
    char *(*snd_device_name_get_hint)(const void *, const char *);
    int   (*snd_device_name_free_hint)(void **);
} AlsaApi;

static PulseApi g_pa;
static AlsaApi  g_alsa;
static int g_audio_init_done = 0;

static void init_linux_audio_libs(void) {
    if (g_audio_init_done) return;
    g_audio_init_done = 1;

    static const char *const pa_libs[]  = {"libpulse.so.0", "libpulse.so"};
    static const char *const pas_libs[] = {"libpulse-simple.so.0", "libpulse-simple.so"};
    g_pa.h_pa  = try_dlopen_list(pa_libs, 2);
    g_pa.h_pas = try_dlopen_list(pas_libs, 2);
    if (g_pa.h_pa && g_pa.h_pas) {
        #define PSYM(h, s) *(void **)(&g_pa.s) = dlsym((h), #s)
        PSYM(g_pa.h_pa, pa_mainloop_new);
        PSYM(g_pa.h_pa, pa_mainloop_get_api);
        PSYM(g_pa.h_pa, pa_mainloop_iterate);
        PSYM(g_pa.h_pa, pa_mainloop_free);
        PSYM(g_pa.h_pa, pa_context_new);
        PSYM(g_pa.h_pa, pa_context_connect);
        PSYM(g_pa.h_pa, pa_context_get_state);
        PSYM(g_pa.h_pa, pa_context_disconnect);
        PSYM(g_pa.h_pa, pa_context_unref);
        PSYM(g_pa.h_pa, pa_context_get_source_info_list);
        PSYM(g_pa.h_pa, pa_context_get_sink_info_list);
        PSYM(g_pa.h_pa, pa_operation_get_state);
        PSYM(g_pa.h_pa, pa_operation_unref);
        PSYM(g_pa.h_pas, pa_simple_new);
        PSYM(g_pa.h_pas, pa_simple_free);
        PSYM(g_pa.h_pas, pa_simple_read);
        PSYM(g_pa.h_pas, pa_simple_write);
        PSYM(g_pa.h_pas, pa_simple_drain);
        PSYM(g_pa.h_pas, pa_simple_flush);
        #undef PSYM
        if (g_pa.pa_mainloop_new && g_pa.pa_context_new && g_pa.pa_simple_new &&
            g_pa.pa_simple_read && g_pa.pa_simple_write) {
            g_pa.ready = 1;
        }
    }

    static const char *const alsa_libs[] = {"libasound.so.2", "libasound.so"};
    g_alsa.h_alsa = try_dlopen_list(alsa_libs, 2);
    if (g_alsa.h_alsa) {
        #define ASYM(s) *(void **)(&g_alsa.s) = dlsym(g_alsa.h_alsa, #s)
        ASYM(snd_pcm_open);
        ASYM(snd_pcm_close);
        ASYM(snd_pcm_set_params);
        ASYM(snd_pcm_readi);
        ASYM(snd_pcm_writei);
        ASYM(snd_pcm_prepare);
        ASYM(snd_pcm_recover);
        ASYM(snd_pcm_drain);
        ASYM(snd_pcm_drop);
        ASYM(snd_device_name_hint);
        ASYM(snd_device_name_get_hint);
        ASYM(snd_device_name_free_hint);
        #undef ASYM
        if (g_alsa.snd_pcm_open && g_alsa.snd_pcm_set_params &&
            g_alsa.snd_pcm_readi && g_alsa.snd_pcm_writei) {
            g_alsa.ready = 1;
        }
    }
}

typedef struct { const char *name; uint32_t index; const char *description; } PaDevInfoHead;

static void pa_on_source(void *c, const void *info, int eol, void *ud) {
    (void)c; (void)ud;
    if (eol || !info || g_in_dev_count >= 16) return;
    const PaDevInfoHead *h = (const PaDevInfoHead *)info;
    if (!h->name || !h->name[0]) return;
    size_t nl = strlen(h->name);
    if (nl > 8 && strcmp(h->name + nl - 8, ".monitor") == 0) return;
    snprintf(g_in_dev_ids[g_in_dev_count], 128, "%s", h->name);
    snprintf(g_in_dev_names[g_in_dev_count], 64, "%.60s", (h->description && h->description[0]) ? h->description : h->name);
    g_in_dev_count++;
}

static void pa_on_sink(void *c, const void *info, int eol, void *ud) {
    (void)c; (void)ud;
    if (eol || !info || g_out_dev_count >= 16) return;
    const PaDevInfoHead *h = (const PaDevInfoHead *)info;
    if (!h->name || !h->name[0]) return;
    snprintf(g_out_dev_ids[g_out_dev_count], 128, "%s", h->name);
    snprintf(g_out_dev_names[g_out_dev_count], 64, "%.60s", (h->description && h->description[0]) ? h->description : h->name);
    g_out_dev_count++;
}

static void enumerate_linux_audio_devices(void) {
    init_linux_audio_libs();
    int li = vga_lang_idx(g_lang);
    g_in_dev_count = 1;
    snprintf(g_in_dev_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    g_in_dev_ids[0][0] = '\0';

    g_out_dev_count = 1;
    snprintf(g_out_dev_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    g_out_dev_ids[0][0] = '\0';

    int pa_enumerated = 0;
    if (g_pa.ready) {
        void *ml = g_pa.pa_mainloop_new();
        void *api = ml ? g_pa.pa_mainloop_get_api(ml) : NULL;
        void *ctx = api ? g_pa.pa_context_new(api, "VoiceGenderAnalyzer") : NULL;
        if (ctx && g_pa.pa_context_connect(ctx, NULL, 1 /* PA_CONTEXT_NOAUTOSPAWN */, NULL) >= 0) {
            void *op1 = NULL, *op2 = NULL;
            double t0 = linux_now_ms();
            int phase = 0;
            while (linux_now_ms() - t0 < 400.0) {
                int r = 0;
                g_pa.pa_mainloop_iterate(ml, 0, &r);
                int st = g_pa.pa_context_get_state(ctx);
                if (st == 5 || st == 6) break; /* FAILED / TERMINATED */
                if (st == 4 /* READY */) {
                    if (phase == 0) {
                        op1 = g_pa.pa_context_get_source_info_list(ctx, (void *)pa_on_source, NULL);
                        op2 = g_pa.pa_context_get_sink_info_list(ctx, (void *)pa_on_sink, NULL);
                        phase = 1;
                    } else if (phase == 1) {
                        int d1 = (!op1 || g_pa.pa_operation_get_state(op1) != 0);
                        int d2 = (!op2 || g_pa.pa_operation_get_state(op2) != 0);
                        if (d1 && d2) { pa_enumerated = 1; break; }
                    }
                }
                usleep(2000);
            }
            if (op1) g_pa.pa_operation_unref(op1);
            if (op2) g_pa.pa_operation_unref(op2);
            g_pa.pa_context_disconnect(ctx);
        }
        if (ctx) g_pa.pa_context_unref(ctx);
        if (ml) g_pa.pa_mainloop_free(ml);
    }

    if (!pa_enumerated && g_alsa.ready && g_alsa.snd_device_name_hint && g_alsa.snd_device_name_get_hint) {
        void **hints = NULL;
        if (g_alsa.snd_device_name_hint(-1, "pcm", &hints) == 0 && hints) {
            for (int i = 0; hints[i]; ++i) {
                char *name = g_alsa.snd_device_name_get_hint(hints[i], "NAME");
                char *desc = g_alsa.snd_device_name_get_hint(hints[i], "DESC");
                char *ioid = g_alsa.snd_device_name_get_hint(hints[i], "IOID");
                if (name && strcmp(name, "null") != 0 &&
                    (strncmp(name, "default", 7) == 0 || strncmp(name, "hw:", 3) == 0 ||
                     strncmp(name, "plughw:", 7) == 0 || strncmp(name, "pulse", 5) == 0 ||
                     strncmp(name, "pipewire", 8) == 0)) {
                    const char *lbl = desc ? desc : name;
                    if ((!ioid || strcmp(ioid, "Input") == 0) && g_in_dev_count < 16) {
                        snprintf(g_in_dev_ids[g_in_dev_count], 128, "%s", name);
                        snprintf(g_in_dev_names[g_in_dev_count], 64, "%.60s", lbl);
                        for (char *q = g_in_dev_names[g_in_dev_count]; *q; ++q) if (*q == '\n') *q = ' ';
                        g_in_dev_count++;
                    }
                    if ((!ioid || strcmp(ioid, "Output") == 0) && g_out_dev_count < 16) {
                        snprintf(g_out_dev_ids[g_out_dev_count], 128, "%s", name);
                        snprintf(g_out_dev_names[g_out_dev_count], 64, "%.60s", lbl);
                        for (char *q = g_out_dev_names[g_out_dev_count]; *q; ++q) if (*q == '\n') *q = ' ';
                        g_out_dev_count++;
                    }
                }
                free(name); free(desc); free(ioid);
            }
            g_alsa.snd_device_name_free_hint(hints);
        }
    }
    if (g_mic_dev_idx >= g_in_dev_count) g_mic_dev_idx = 0;
    if (g_out_dev_idx >= g_out_dev_count) g_out_dev_idx = 0;
}

typedef struct { int fmt; uint32_t rate; uint8_t ch; } PaSampleSpec;
typedef struct { uint32_t maxlength, tlength, prebuf, minreq, fragsize; } PaBufferAttr;

typedef struct {
    int n_samples;
    int sr;
    int dev_idx;
} PlayJob;

static void *playback_worker_thread(void *arg) {
    PlayJob *pj = (PlayJob *)arg;
    init_linux_audio_libs();
    char dev_buf[128] = "";
    VGA_LOCK();
    if (pj->dev_idx > 0 && pj->dev_idx < g_out_dev_count && g_out_dev_ids[pj->dev_idx][0]) {
        snprintf(dev_buf, sizeof(dev_buf), "%s", g_out_dev_ids[pj->dev_idx]);
    }
    VGA_UNLOCK();
    const char *dev = dev_buf[0] ? dev_buf : NULL;
    int played = 0;
    int natural_end = 0;
    int16_t *chunk_buf = (int16_t *)malloc(1024U * sizeof(int16_t));
    if (!chunk_buf) {
        VGA_LOCK();
        g_play_anchor_ms = 0.0;
        g_playing = 0;
        g_play_dur_s = 0.0;
        VGA_UNLOCK();
        free(pj);
        request_redraw();
        return NULL;
    }

    if (g_pa.ready) {
        PaSampleSpec ss = {3 /* PA_SAMPLE_S16LE */, (uint32_t)pj->sr, 1};
        PaBufferAttr ba = {0xFFFFFFFFU, 8192U, 0xFFFFFFFFU, 2048U, 0xFFFFFFFFU};
        int err = 0;
        void *s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1 /* PLAYBACK */, dev, "Playback", &ss, NULL, &ba, &err);
        if (!s) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, dev, "Playback", &ss, NULL, NULL, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, NULL, "Playback", &ss, NULL, &ba, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, NULL, "Playback", &ss, NULL, NULL, &err);
        if (s) {
            VGA_LOCK();
            int seen_gen = g_play_seek_gen;
            int pos = g_play_sample_idx;
            if (pos < 0) pos = 0;
            if (pos > pj->n_samples) pos = pj->n_samples;
            g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
            g_play_anchor_ms = linux_now_ms();
            VGA_UNLOCK();

            while (g_playing) {
                if (g_play_seek_gen != seen_gen) {
                    if (g_pa.pa_simple_flush) g_pa.pa_simple_flush(s, &err);
                    VGA_LOCK();
                    seen_gen = g_play_seek_gen;
                    pos = g_play_sample_idx;
                    if (pos < 0) pos = 0;
                    if (pos > pj->n_samples) pos = pj->n_samples;
                    g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                    g_play_anchor_ms = linux_now_ms();
                    VGA_UNLOCK();
                }
                if (pos >= pj->n_samples) {
                    if (g_playing) g_pa.pa_simple_drain(s, &err);
                    if (g_playing && g_play_seek_gen != seen_gen) continue;
                    natural_end = g_playing ? 1 : 0;
                    break;
                }
                int chunk = pj->n_samples - pos;
                if (chunk > 1024) chunk = 1024;
                VGA_LOCK();
                const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                if (ok_cp) memcpy(chunk_buf, src + pos, (size_t)chunk * sizeof(int16_t));
                VGA_UNLOCK();
                if (!ok_cp) break;
                if (g_pa.pa_simple_write(s, chunk_buf, (size_t)chunk * 2U, &err) < 0) break;
                pos += chunk;
            }
            if (!g_playing && g_pa.pa_simple_flush) g_pa.pa_simple_flush(s, &err);
            g_pa.pa_simple_free(s);
            played = 1;
        }
    }
    if (!played && g_alsa.ready) {
        void *pcm = NULL;
        const char *adev = dev ? dev : "default";
        if (g_alsa.snd_pcm_open(&pcm, adev, 0 /* PLAYBACK */, 0) < 0 && dev) {
            g_alsa.snd_pcm_open(&pcm, "default", 0, 0);
        }
        if (pcm) {
            if (g_alsa.snd_pcm_set_params(pcm, 2 /* S16_LE */, 3 /* RW_INTERLEAVED */, 1, (unsigned)pj->sr, 1, 80000) >= 0) {
                VGA_LOCK();
                int seen_gen = g_play_seek_gen;
                int pos = g_play_sample_idx;
                if (pos < 0) pos = 0;
                if (pos > pj->n_samples) pos = pj->n_samples;
                g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                g_play_anchor_ms = linux_now_ms();
                VGA_UNLOCK();

                while (g_playing) {
                    if (g_play_seek_gen != seen_gen) {
                        if (g_alsa.snd_pcm_drop) g_alsa.snd_pcm_drop(pcm);
                        if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                        VGA_LOCK();
                        seen_gen = g_play_seek_gen;
                        pos = g_play_sample_idx;
                        if (pos < 0) pos = 0;
                        if (pos > pj->n_samples) pos = pj->n_samples;
                        g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                        g_play_anchor_ms = linux_now_ms();
                        VGA_UNLOCK();
                    }
                    if (pos >= pj->n_samples) {
                        if (g_playing && g_alsa.snd_pcm_drain) g_alsa.snd_pcm_drain(pcm);
                        if (g_playing && g_play_seek_gen != seen_gen) {
                            if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                            continue;
                        }
                        natural_end = g_playing ? 1 : 0;
                        break;
                    }
                    int chunk = pj->n_samples - pos;
                    if (chunk > 1024) chunk = 1024;
                    VGA_LOCK();
                    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                    int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                    if (ok_cp) memcpy(chunk_buf, src + pos, (size_t)chunk * sizeof(int16_t));
                    VGA_UNLOCK();
                    if (!ok_cp) break;
                    long w = g_alsa.snd_pcm_writei(pcm, chunk_buf, (unsigned long)chunk);
                    if (w < 0) {
                        if (g_alsa.snd_pcm_recover(pcm, (int)w, 1) < 0) break;
                    } else pos += (int)w;
                }
                if (!g_playing && g_alsa.snd_pcm_drop) g_alsa.snd_pcm_drop(pcm);
            }
            g_alsa.snd_pcm_close(pcm);
        }
    }
    VGA_LOCK();
    if (natural_end || !played) g_play_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_playing = 0;
    g_play_dur_s = 0.0;
    VGA_UNLOCK();
    free(chunk_buf);
    free(pj);
    request_redraw();
    return NULL;
}

static void stop_audio_playback(void) {
    g_playing = 0;
    g_play_anchor_ms = 0.0;
    g_play_dur_s = 0.0;
    if (g_play_thread_ok) {
        pthread_join(g_play_thread, NULL);
        g_play_thread_ok = 0;
    }
}

static void start_audio_playback_at(double start_sec) {
    if (g_analyzing) return;
    stop_audio_playback();
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr, dev_idx = g_out_dev_idx;
    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
    if (!src || n <= 0 || sr <= 0) {
        VGA_UNLOCK();
        return;
    }
    double tot = (double)n / (double)sr;
    double cl_s = vga_clamp(start_sec, 0.0, (tot > 0.04) ? (tot - 0.02) : 0.0);
    int s_idx = (int)(cl_s * (double)sr + 0.5);
    if (s_idx < 0) s_idx = 0;
    if (s_idx >= n) s_idx = n - 1;
    g_play_sample_idx = s_idx;
    g_play_pos_s = cl_s;
    g_play_anchor_pos_s = cl_s;
    g_play_anchor_ms = 0.0;
    g_play_seek_gen++;
    VGA_UNLOCK();

    PlayJob *pj = (PlayJob *)calloc(1, sizeof(PlayJob));
    if (!pj) return;
    pj->n_samples = n; pj->sr = sr; pj->dev_idx = dev_idx;
    g_play_t0_ms = linux_now_ms();
    g_play_dur_s = tot;
    g_playing = 1;
    if (pthread_create(&g_play_thread, NULL, playback_worker_thread, pj) == 0) {
        g_play_thread_ok = 1;
    } else {
        g_playing = 0; g_play_dur_s = 0.0; free(pj);
    }
}

static void seek_or_start_playback(double target_sec, int is_drag_motion) {
    if (g_analyzing) return;
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr;
    int has_pcm = ((g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw) != NULL && n > 0 && sr > 0);
    VGA_UNLOCK();
    if (!has_pcm) return;

    double tot = (double)n / (double)sr;
    double cl_s = vga_clamp(target_sec, 0.0, (tot > 0.04) ? (tot - 0.02) : 0.0);
    if (g_playing) {
        double now = linux_now_ms();
        VGA_LOCK();
        g_play_pos_s = cl_s;
        g_play_anchor_pos_s = cl_s;
        g_play_anchor_ms = now;
        if (!is_drag_motion || (now - g_last_seek_cmd_ms) >= 45.0) {
            int s_idx = (int)(cl_s * (double)sr + 0.5);
            if (s_idx < 0) s_idx = 0;
            if (s_idx >= n) s_idx = n - 1;
            g_play_sample_idx = s_idx;
            g_play_seek_gen++;
            g_last_seek_cmd_ms = now;
        }
        VGA_UNLOCK();
        request_redraw();
    } else {
        if (is_drag_motion) {
            VGA_LOCK();
            g_play_pos_s = cl_s;
            VGA_UNLOCK();
            request_redraw();
        } else {
            start_audio_playback_at(cl_s);
            request_redraw();
        }
    }
}

static void seek_from_mouse_x(int act, int mx, int is_drag_motion) {
    double sec = 0.0;
    if (act == ACT_SEEK_PITCH_PLOT) {
        double u = vga_clamp((double)(mx - g_pitch_plot_x) / (double)(g_pitch_plot_w > 1 ? g_pitch_plot_w : 1), 0.0, 1.0);
        sec = u * g_pitch_plot_tmax;
    } else if (act == ACT_SEEK_TRANSPORT) {
        double u = vga_clamp((double)(mx - g_seekbar_x) / (double)(g_seekbar_w > 1 ? g_seekbar_w : 1), 0.0, 1.0);
        sec = u * vga_play_total_dur_s();
    } else {
        return;
    }
    seek_or_start_playback(sec, is_drag_motion);
}

static void toggle_audio_playback(void) {
    if (g_analyzing) return;
    if (g_playing) {
        double cur = vga_get_play_pos_s();
        double tot = vga_play_total_dur_s();
        stop_audio_playback();
        VGA_LOCK();
        g_play_pos_s = (cur > 0.02 && cur < tot - 0.08) ? cur : 0.0;
        VGA_UNLOCK();
        return;
    }
    double tot = vga_play_total_dur_s();
    double resume_s = (g_play_pos_s > 0.02 && g_play_pos_s < tot - 0.08) ? g_play_pos_s : 0.0;
    start_audio_playback_at(resume_s);
}

static void live_append_samples(const float *s, int n) {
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
    int max_s = 44100 * 120;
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

typedef struct {
    int16_t ibuf[1024];
    float   fbuf[1024];
} LiveCapScratch;

static void *live_capture_worker(void *arg) {
    int dev_idx = (int)(intptr_t)arg;
    char dev_buf[128] = "";
    VGA_LOCK();
    if (dev_idx > 0 && dev_idx < g_in_dev_count && g_in_dev_ids[dev_idx][0]) {
        snprintf(dev_buf, sizeof(dev_buf), "%s", g_in_dev_ids[dev_idx]);
    }
    VGA_UNLOCK();
    const char *dev = dev_buf[0] ? dev_buf : NULL;
    LiveCapScratch *cs = (LiveCapScratch *)malloc(sizeof(LiveCapScratch));
    if (!cs) {
        g_live_active = 0;
        request_redraw();
        return NULL;
    }

    if (g_pa.ready) {
        PaSampleSpec ss = {3 /* PA_SAMPLE_S16LE */, 44100, 1};
        PaBufferAttr ba = {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 2048};
        int err = 0;
        void *s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 2 /* RECORD */, dev, "Live Mic", &ss, NULL, &ba, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 2, NULL, "Live Mic", &ss, NULL, &ba, &err);
        if (s) {
            while (g_live_active) {
                if (g_pa.pa_simple_read(s, cs->ibuf, sizeof(cs->ibuf), &err) < 0) break;
                for (int i = 0; i < 1024; ++i) cs->fbuf[i] = (float)cs->ibuf[i] * (1.0f / 32768.0f);
                live_append_samples(cs->fbuf, 1024);
            }
            g_pa.pa_simple_free(s);
            free(cs);
            return NULL;
        }
    }
    if (g_alsa.ready) {
        void *pcm = NULL;
        const char *adev = dev ? dev : "default";
        if (g_alsa.snd_pcm_open(&pcm, adev, 1 /* CAPTURE */, 0) < 0 && dev) {
            g_alsa.snd_pcm_open(&pcm, "default", 1, 0);
        }
        if (pcm) {
            if (g_alsa.snd_pcm_set_params(pcm, 2, 3, 1, 44100, 1, 60000) >= 0) {
                if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                while (g_live_active) {
                    long r = g_alsa.snd_pcm_readi(pcm, cs->ibuf, 1024);
                    if (r < 0) {
                        if (g_alsa.snd_pcm_recover(pcm, (int)r, 1) < 0) break;
                    } else if (r > 0) {
                        for (long i = 0; i < r; ++i) cs->fbuf[i] = (float)cs->ibuf[i] * (1.0f / 32768.0f);
                        live_append_samples(cs->fbuf, (int)r);
                    }
                }
            }
            g_alsa.snd_pcm_close(pcm);
            free(cs);
            return NULL;
        }
    }
    free(cs);
    VGA_LOCK();
    snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
    VGA_UNLOCK();
    g_live_active = 0;
    request_redraw();
    return NULL;
}

static void stop_linux_capture(void) {
    g_live_active = 0;
    if (g_live_thread_ok) {
        pthread_join(g_live_thread, NULL);
        g_live_thread_ok = 0;
    }
}

static int start_linux_capture(int dev_idx) {
    init_linux_audio_libs();
    stop_linux_capture();
    stop_audio_playback();
    if (!g_pa.ready && !g_alsa.ready) return 0;

    VGA_LOCK();
    g_live_len = 0;
    memset(&g_live_snap, 0, sizeof(g_live_snap));
    g_live_hist_n = 0;
    g_live_smooth_rms = 0.0;
    g_live_peak_lvl = 0.0;
    VGA_UNLOCK();

    g_live_active = 1;
    if (pthread_create(&g_live_thread, NULL, live_capture_worker, (void *)(intptr_t)dev_idx) == 0) {
        g_live_thread_ok = 1;
        return 1;
    }
    g_live_active = 0;
    return 0;
}

/* -------------------------------------------------------------------------
   Async Analysis Pipeline (File Path & Stopped Live Recording)
   ------------------------------------------------------------------------- */
static pthread_t g_analyze_thread;
static int       g_analyze_thread_ok = 0;

static void join_finished_analyze_thread(void) {
    if (g_analyze_thread_ok) {
        pthread_join(g_analyze_thread, NULL);
        g_analyze_thread_ok = 0;
    }
}

static int copy_vga_audio_data(const VgaAudioData *src, VgaAudioData *dst) {
    memset(dst, 0, sizeof(*dst));
    if (!src || !src->x44 || src->n44 <= 0) return 0;
    *dst = *src;
    dst->x44 = dst->x16 = dst->x12 = dst->x10 = NULL;
    if (src->x44 && src->n44 > 0) {
        dst->x44 = (double *)malloc((size_t)src->n44 * sizeof(double));
        if (!dst->x44) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x44, src->x44, (size_t)src->n44 * sizeof(double));
    }
    if (src->x16 && src->n16 > 0) {
        dst->x16 = (double *)malloc((size_t)src->n16 * sizeof(double));
        if (!dst->x16) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x16, src->x16, (size_t)src->n16 * sizeof(double));
    }
    if (src->x12 && src->n12 > 0) {
        dst->x12 = (double *)malloc((size_t)src->n12 * sizeof(double));
        if (!dst->x12) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x12, src->x12, (size_t)src->n12 * sizeof(double));
    }
    if (src->x10 && src->n10 > 0) {
        dst->x10 = (double *)malloc((size_t)src->n10 * sizeof(double));
        if (!dst->x10) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x10, src->x10, (size_t)src->n10 * sizeof(double));
    }
    return 1;
}

typedef struct {
    int is_live; /* 0 = file path, 1 = live recording buffer, 2 = re-analyze cached PCM */
    char path[1024];
    double gate;
} AnalyzeJob;

typedef struct {
    char err[256];
    char cached_nm[128];
    char cached_pt[512];
    VgaAudioData audio;
    VgaResult r;
    VgaCoachItem tmp_c[6];
} AnalyzeWorkerScratch;

static void *analyze_worker_thread(void *arg) {
    AnalyzeJob *job = (AnalyzeJob *)arg;
    double t0 = linux_now_ms();
    AnalyzeWorkerScratch *ws = (AnalyzeWorkerScratch *)calloc(1, sizeof(AnalyzeWorkerScratch));
    if (!ws) {
        VGA_LOCK();
        g_analyzing = 0;
        VGA_UNLOCK();
        free(job);
        request_redraw();
        return NULL;
    }
    int ok = 0;
    int live_denoised = 0;

    if (job->is_live == 2) {
        float *take_f32 = NULL;
        int take_ns = 0, take_sr = 44100;
        VGA_LOCK();
        snprintf(ws->cached_nm, sizeof(ws->cached_nm), "%s", g_cached_name);
        snprintf(ws->cached_pt, sizeof(ws->cached_pt), "%s", g_cached_path);
        if (!g_cached_from_take_pcm && g_has_cached_audio) {
            ok = copy_vga_audio_data(&g_cached_audio, &ws->audio);
        } else if (g_play_pcm_raw && g_play_n >= 11025 && g_play_sr > 0) {
            take_ns = g_play_n;
            take_sr = g_play_sr;
            take_f32 = (float *)malloc((size_t)take_ns * sizeof(float));
            if (take_f32) {
                for (int i = 0; i < take_ns; ++i) take_f32[i] = (float)g_play_pcm_raw[i] * (1.0f / 32768.0f);
            }
        }
        VGA_UNLOCK();
        if (take_f32) {
            ok = vga_prepare_audio_from_pcm(take_f32, take_ns, take_sr, 1, take_sr * 16,
                                            (double)take_ns / (double)take_sr, "wav", "pcm_s16le",
                                            &ws->audio, ws->err, sizeof(ws->err));
            free(take_f32);
        }
        if (!ok && !ws->err[0]) snprintf(ws->err, sizeof(ws->err), "No cached audio available.");
    } else if (job->is_live == 1) {
        VGA_LOCK();
        int ns = g_live_len;
        int li_loc = vga_lang_idx(g_lang);
        float *copy = (ns > 0 && g_live_pcm) ? (float *)malloc((size_t)ns * sizeof(float)) : NULL;
        if (copy) memcpy(copy, g_live_pcm, (size_t)ns * sizeof(float));
        VGA_UNLOCK();
        if (!copy || ns < 11025) {
            free(copy);
            snprintf(ws->err, sizeof(ws->err), "%s", vga_ui(li_loc, U_SHORT_REC));
        } else {
            live_denoised = vga_denoise_live_pcm_f32(copy, ns, 44100);
            ok = vga_prepare_audio_from_pcm(copy, ns, 44100, 1, 705600, (double)ns / 44100.0,
                                            "wav", live_denoised ? "pcm_live_dn" : "pcm_s16le", &ws->audio, ws->err, sizeof(ws->err));
            free(copy);
        }
    } else {
        size_t sz = 0;
        uint8_t *buf = linux_read_file_alloc(job->path, &sz);
        if (!buf) {
            snprintf(ws->err, sizeof(ws->err), "Could not open file: %.180s", job->path);
        } else {
            ok = vga_decode_memory_file(buf, sz, linux_basename(job->path), &ws->audio, ws->err, sizeof(ws->err));
            free(buf);
            if (!ok) ok = linux_decode_with_optional_ffmpeg(job->path, &ws->audio, ws->err, sizeof(ws->err));
        }
    }

    if (ok) {
        char dstr[32] = "", tstamp[24] = "", live_name[64] = "";
        linux_capture_local_datetime(dstr, sizeof(dstr), tstamp, sizeof(tstamp));
        snprintf(live_name, sizeof(live_name), "live_recording_%s.wav", tstamp);
        const char *fname = (job->is_live == 2) ? ws->cached_nm : (job->is_live ? live_name : linux_basename(job->path));
        const char *fpath = (job->is_live == 2) ? ws->cached_pt : (job->is_live ? live_name : job->path);
        if (!vga_analyze_audio(&ws->audio, fname, fpath, job->gate, &ws->r, ws->err, sizeof(ws->err))) {
            vga_free_audio_data(&ws->audio);
            ok = 0;
        } else {
            if (live_denoised || strcmp(ws->audio.codec, "pcm_live_dn") == 0) ws->r.noise_reduced = 1;
            double el = linux_now_ms() - t0;
            VGA_LOCK();
            if (job->is_live != 2) {
                build_playable_pcm_from_mono(ws->audio.x44, ws->audio.n44, 44100, ws->audio.gain_applied_db);
                vga_free_audio_data(&g_cached_audio);
                g_has_cached_audio = copy_vga_audio_data(&ws->audio, &g_cached_audio);
                snprintf(g_cached_name, sizeof(g_cached_name), "%.127s", fname ? fname : "audio");
                snprintf(g_cached_path, sizeof(g_cached_path), "%.511s", fpath ? fpath : "audio");
                g_has_active_drill = 0;
            }
            vga_free_result(&g_res);
            g_res = ws->r;
            g_has_result = 1;
            g_last_proc_ms = el;
            if (job->is_live == 2 && g_has_active_drill && g_identity[0]) {
                int nc = vga_build_coaching(&g_res, g_identity, g_lang, ws->tmp_c, 6);
                int matched = 0;
                for (int ci = 0; ci < nc; ++ci) {
                    if (strcmp(ws->tmp_c[ci].key, g_active_drill.key) == 0) {
                        g_active_drill = ws->tmp_c[ci];
                        matched = 1;
                        break;
                    }
                }
                if (!matched) g_has_active_drill = 0;
            }
            g_mode = MODE_RESULT;
            if (job->is_live != 2) g_scroll_y = 0.0;
            g_anim_result_t = (job->is_live == 2) ? 1.0 : 0.0;
            if (job->is_live != 2 || !g_analysis_date[0]) {
                snprintf(g_analysis_date, sizeof(g_analysis_date), "%s", dstr);
                snprintf(g_analysis_stamp, sizeof(g_analysis_stamp), "%s", tstamp);
            }
            vga_session_record_current_locked(job->is_live == 2);
            g_show_export_menu = 0;
            g_show_hdr_lang_menu = 0;
            g_show_take_menu = 0;
            g_error_msg[0] = '\0';
            invalidate_md_cache();
            VGA_UNLOCK();
            vga_free_audio_data(&ws->audio);
        }
    }

    if (!ok) {
        VGA_LOCK();
        snprintf(g_error_msg, sizeof(g_error_msg), "%s", ws->err[0] ? ws->err : "Analysis failed.");
        set_linux_toast_str(g_error_msg, 1, 4500.0);
        VGA_UNLOCK();
    }
    VGA_LOCK();
    g_analyzing = 0;
    VGA_UNLOCK();
    free(ws);
    free(job);
    request_redraw();
    return NULL;
}

static void spawn_analyze_job(AnalyzeJob *job) {
    join_finished_analyze_thread();
    if (pthread_create(&g_analyze_thread, NULL, analyze_worker_thread, job) == 0) {
        g_analyze_thread_ok = 1;
    } else {
        analyze_worker_thread(job);
    }
}

static void launch_reanalysis_with_gate(void) {
    VGA_LOCK();
    if ((!g_has_cached_audio && !(g_cached_from_take_pcm && g_play_n >= 11025)) || g_analyzing) { VGA_UNLOCK(); return; }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    job->is_live = 2;
    job->gate = g_gate;
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    VGA_UNLOCK();
    set_linux_toast_str(vga_ui(vga_lang_idx(g_lang), U_TOAST_REANALYZING), 0, 2200.0);
    spawn_analyze_job(job);
}

static void launch_async_file_analysis(const char *path) {
    if (!path || !path[0]) return;
    VGA_LOCK();
    if (g_analyzing) {
        VGA_UNLOCK();
        set_linux_toast_str(vga_ui(vga_lang_idx(g_lang), U_ANALYZING), 0, 1500.0);
        return;
    }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    g_has_active_drill = 0;
    VGA_UNLOCK();

    stop_audio_playback();
    stop_linux_capture();
    job->is_live = 0;
    snprintf(job->path, sizeof(job->path), "%s", path);
    job->gate = g_gate;
    request_redraw();
    spawn_analyze_job(job);
}

static void stop_live_and_analyze_gui(void) {
    VGA_LOCK();
    if (g_analyzing) { VGA_UNLOCK(); return; }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    VGA_UNLOCK();

    stop_linux_capture();
    job->is_live = 1;
    job->gate = g_gate;
    request_redraw();
    spawn_analyze_job(job);
}

/* -------------------------------------------------------------------------
   Clipboard Support (In-Memory X11 Selection + wl-copy / xclip / xsel)
   ------------------------------------------------------------------------- */
static char *get_cached_or_format_markdown_locked(void) {
    if (!g_has_result) return NULL;
    ensure_scratch();
    if (g_sc && g_sc->md_valid && g_sc->md_cache) {
        size_t n = strlen(g_sc->md_cache) + 1U;
        char *dup = (char *)malloc(n);
        if (dup) memcpy(dup, g_sc->md_cache, n);
        return dup;
    }
    char *md = vga_format_markdown_dated(&g_res, g_lang, g_expl, g_last_proc_ms, g_analysis_date);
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

static void copy_report_to_clipboard(void) {
    VGA_LOCK();
    char *md = get_cached_or_format_markdown_locked();
    VGA_UNLOCK();
    if (!md) return;

    free(g_clip_text);
    g_clip_text = md;
    g_clip_owner_pending = 1;
    g_copied_until_ms = linux_now_ms() + 1600.0;

    /* Prefer wl-copy on Wayland sessions, xclip/xsel on X11, using double-fork to avoid zombies */
    const char *wl_disp = getenv("WAYLAND_DISPLAY");
    int is_wl = (wl_disp && wl_disp[0] != '\0');
    static const char *const wl_tools[3][4] = {
        {"wl-copy", "wl-copy", NULL, NULL},
        {"xclip",   "xclip",   "-selection", "clipboard"},
        {"xsel",    "xsel",    "--clipboard", "--input"}
    };
    static const char *const x11_tools[3][4] = {
        {"xclip",   "xclip",   "-selection", "clipboard"},
        {"xsel",    "xsel",    "--clipboard", "--input"},
        {"wl-copy", "wl-copy", NULL, NULL}
    };
    const char *const (*tools)[4] = is_wl ? wl_tools : x11_tools;
    char tool_path[512];
    for (int t = 0; t < 3; ++t) {
        if (!find_in_path(tools[t][0], tool_path, sizeof(tool_path))) continue;
        int pfd[2];
        if (pipe(pfd) != 0) break;
        pid_t pid = fork();
        if (pid == 0) {
            close(pfd[1]);
            pid_t gpid = fork();
            if (gpid != 0) _exit(0);
            dup2(pfd[0], STDIN_FILENO);
            int dn = open("/dev/null", O_WRONLY);
            if (dn >= 0) { dup2(dn, STDOUT_FILENO); dup2(dn, STDERR_FILENO); close(dn); }
            close(pfd[0]);
            execl(tool_path, tools[t][1], tools[t][2], tools[t][3], (char *)NULL);
            _exit(127);
        }
        close(pfd[0]);
        if (pid > 0) {
            signal(SIGPIPE, SIG_IGN);
            size_t len = strlen(md), off = 0;
            while (off < len) {
                ssize_t w = write(pfd[1], md + off, len - off);
                if (w <= 0) break;
                off += (size_t)w;
            }
            close(pfd[1]);
            waitpid(pid, NULL, 0);
        } else {
            close(pfd[1]);
        }
        break;
    }
    request_redraw();
}

/* -------------------------------------------------------------------------
   Native File Dialogs (kdialog / zenity) + Pure-C Adwaita File Browser Modal
   ------------------------------------------------------------------------- */
enum {
    ACT_FDLG_CLOSE = 100,
    ACT_FDLG_UP,
    ACT_FDLG_HOME,
    ACT_FDLG_FILTER,
    ACT_FDLG_SELECT,
    ACT_FDLG_CONFIRM,
    ACT_FDLG_SCROLL_UP,
    ACT_FDLG_SCROLL_DOWN
};

typedef struct {
    char name[224];
    int is_dir;
} FdlgEntry;

typedef struct {
    int save_mode;
    int save_fmt; /* 0 = md, 1 = json, 2 = wav, 3 = png */
    int audio_filter;
    char dir[512];
    char sel_name[224];
    char title[96];
    FdlgEntry entries[1024];
    int n_entries;
    int sel_idx;
    int scroll_row;
    uint8_t *pending_export;
    size_t pending_export_len;
    double last_click_ms;
    int last_click_idx;
} FdlgState;

static FdlgState g_fdlg;

static int is_audio_filename(const char *n) {
    static const char *const exts[] = {".wav", ".mp3", ".flac", ".ogg", ".oga", ".m4a", ".aac", ".opus", ".webm", ".mp4"};
    size_t nl = strlen(n);
    for (int i = 0; i < 10; ++i) {
        size_t el = strlen(exts[i]);
        if (nl > el) {
            const char *s = n + nl - el;
            int eq = 1;
            for (size_t k = 0; k < el; ++k) {
                if (tolower((unsigned char)s[k]) != tolower((unsigned char)exts[i][k])) { eq = 0; break; }
            }
            if (eq) return 1;
        }
    }
    return 0;
}

static int cmp_fdlg_entry(const void *a, const void *b) {
    const FdlgEntry *ea = (const FdlgEntry *)a;
    const FdlgEntry *eb = (const FdlgEntry *)b;
    if (ea->is_dir != eb->is_dir) return ea->is_dir ? -1 : 1;
    return strcmp(ea->name, eb->name);
}

static void fdlg_scan_dir(void) {
    g_fdlg.n_entries = 0;
    g_fdlg.scroll_row = 0;
    g_fdlg.sel_idx = -1;
    DIR *d = opendir(g_fdlg.dir);
    if (!d) return;
    struct dirent *de;
    while ((de = readdir(d)) != NULL && g_fdlg.n_entries < 1024) {
        if (de->d_name[0] == '.') continue;
        char full[768];
        if (strcmp(g_fdlg.dir, "/") == 0) snprintf(full, sizeof(full), "/%s", de->d_name);
        else snprintf(full, sizeof(full), "%s/%s", g_fdlg.dir, de->d_name);

        int is_d = 0;
#ifdef DT_DIR
        if (de->d_type == DT_DIR) is_d = 1;
        else if (de->d_type == DT_UNKNOWN || de->d_type == DT_LNK) is_d = path_is_dir(full);
#else
        is_d = path_is_dir(full);
#endif
        if (!is_d && access(full, R_OK) != 0) continue;
        if (!is_d && !g_fdlg.save_mode && g_fdlg.audio_filter && !is_audio_filename(de->d_name)) continue;

        FdlgEntry *e = &g_fdlg.entries[g_fdlg.n_entries++];
        snprintf(e->name, sizeof(e->name), "%s", de->d_name);
        e->is_dir = is_d;
    }
    closedir(d);
    if (g_fdlg.n_entries > 1) qsort(g_fdlg.entries, (size_t)g_fdlg.n_entries, sizeof(FdlgEntry), cmp_fdlg_entry);
}

static const char *fdlg_save_title(int li, int save_fmt) {
    if (save_fmt == 2) return vga_ui(li, U_EXP_AUDIO_T);
    if (save_fmt == 3) return vga_ui(li, U_EXP_IMG_T);
    if (save_fmt == 1) return vga_ui(li, U_EXP_JSON_T);
    return vga_ui(li, U_EXP_TXT_T);
}

static void toast_export_result(int save_fmt, int ok) {
    int li = vga_lang_idx(g_lang);
    int key = U_TOAST_SAVE_ERR;
    if (ok) {
        if (save_fmt == 2) key = U_TOAST_SAVED_AUD;
        else if (save_fmt == 3) key = U_TOAST_SAVED_IMG;
        else if (save_fmt == 1) key = U_TOAST_SAVED_JSON;
        else key = U_TOAST_SAVED_TXT;
    }
    set_linux_toast_str(vga_ui(li, key), !ok, 3200.0);
}

static void open_builtin_fdlg(int save_mode, int save_fmt, void *export_buf, size_t export_len, const char *def_name) {
    free(g_fdlg.pending_export);
    memset(&g_fdlg, 0, sizeof(g_fdlg));
    g_fdlg.save_mode = save_mode;
    g_fdlg.save_fmt = save_fmt;
    g_fdlg.audio_filter = !save_mode;
    g_fdlg.pending_export = (uint8_t *)export_buf;
    g_fdlg.pending_export_len = export_len;
    const char *home = getenv("HOME");
    if (!getcwd(g_fdlg.dir, sizeof(g_fdlg.dir))) snprintf(g_fdlg.dir, sizeof(g_fdlg.dir), "%s", (home && home[0]) ? home : "/");
    int li = vga_lang_idx(g_lang);
    snprintf(g_fdlg.title, sizeof(g_fdlg.title), "%s",
             save_mode ? fdlg_save_title(li, save_fmt) : vga_ui(li, U_OPEN_AUDIO));
    if (save_mode) {
        static const char *const fallback_names[4] = {
            "voice_report.md", "voice_data.json", "voice_recording.wav", "voice_report.png"
        };
        int fi = (save_fmt >= 0 && save_fmt <= 3) ? save_fmt : 0;
        snprintf(g_fdlg.sel_name, sizeof(g_fdlg.sel_name), "%.223s",
                 (def_name && def_name[0]) ? def_name : fallback_names[fi]);
    }
    fdlg_scan_dir();
    g_show_fdlg = 1;
    request_redraw();
}

static void paint_fdlg_modal(VgaCtx hdc, int W, int H, const ThemePal *pal) {
    int mw = 640, mh = 500;
    if (mw > W - 40) mw = W - 40;
    int max_mh = (H - 60 > 200) ? (H - 60) : (H - 16);
    if (mh > max_mh) mh = max_mh;
    int mx = (W - mw) / 2;
    int my = 48 + ((H - 60 > mh) ? ((H - 60 - mh) / 2) : 0);
    if (my < 48 && H >= 240) my = 48;
    int dark = (strcmp(g_theme, "dark") == 0);

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, ACT_FDLG_CLOSE, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, mx, my, mw, mh, 16, dark);
    gdi_round_rect(hdc, mx, my, mw, mh, 16, pal->win_bg, pal->card_border, 2);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, mx + 20, my + 14, mw - 80, 28, g_fdlg.title, g_fnt_h2, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_FDLG_CLOSE, 0, 0);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double fcx = (double)(mx + mw - 28), fcy = (double)(my + 26);
    gdi_circle_f(fcx, fcy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(fcx - 4.0, fcy - 4.0, fcx + 4.0, fcy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(fcx - 4.0, fcy + 4.0, fcx + 4.0, fcy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);

    /* Path bar & localized Up / Home / Filter buttons */
    int li = vga_lang_idx(g_lang);
    const char *home_s = vga_desk_str(li, DS_FDLG_HOME);
    const char *flt_s  = vga_desk_str(li, g_fdlg.audio_filter ? DS_FDLG_AUDIO_ONLY : DS_FDLG_ALL_FILES);
    int home_w = gdi_measure_text_w(hdc, home_s, g_fnt_bold) + 22;
    if (home_w < 68) home_w = 68;
    if (home_w > 116) home_w = 116;
    int flt_w = gdi_measure_text_w(hdc, flt_s, g_fnt_small) + 22;
    if (flt_w < 92) flt_w = 92;
    if (flt_w > 148) flt_w = 148;

    draw_btn(hdc, mx + 20, my + 52, 52, 30, 8, "..", -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_bold, ACT_FDLG_UP, 0, 0, 1);
    draw_btn(hdc, mx + 78, my + 52, home_w, 30, 8, home_s, -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_bold, ACT_FDLG_HOME, 0, 0, 1);
    int path_x = mx + 78 + home_w + 6;
    int path_r = g_fdlg.save_mode ? (mx + mw - 20) : (mx + mw - 20 - flt_w - 6);
    int path_w = (path_r - path_x > 80) ? (path_r - path_x) : 80;
    gdi_round_rect(hdc, path_x, my + 52, path_w, 30, 8, pal->chart_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, path_x + 8, my + 52, path_w - 16, 30, g_fdlg.dir, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (!g_fdlg.save_mode) {
        draw_btn(hdc, mx + mw - 20 - flt_w, my + 52, flt_w, 30, 8, flt_s,
                 -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_small, ACT_FDLG_FILTER, 0, 0, 1);
    }

    /* Directory entry list */
    int lx = mx + 20, ly = my + 92, lw = mw - 40, lh = mh - 180;
    gdi_round_rect(hdc, lx, ly, lw, lh, 10, pal->chart_bg, pal->card_border, 1);
    int row_h = 28, vis_rows = (lh - 12) / row_h;
    if (g_fdlg.scroll_row > g_fdlg.n_entries - vis_rows) g_fdlg.scroll_row = g_fdlg.n_entries - vis_rows;
    if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;

    for (int r = 0; r < vis_rows && g_fdlg.scroll_row + r < g_fdlg.n_entries; ++r) {
        int idx = g_fdlg.scroll_row + r;
        int ry = ly + 6 + r * row_h;
        int hit_id = add_hit(lx + 6, ry, lw - 38, row_h - 2, ACT_FDLG_SELECT, idx, 0);
        int is_sel = (idx == g_fdlg.sel_idx);
        int is_hov = (g_hover_idx == hit_id);
        if (is_sel || is_hov) {
            gdi_round_rect(hdc, lx + 6, ry, lw - 38, row_h - 2, 6, is_sel ? pal->primary_bg : pal->sec_hov, 0, 0);
        }
        char row_lbl[256];
        snprintf(row_lbl, sizeof(row_lbl), g_fdlg.entries[idx].is_dir ? "[DIR]  %s" : "       %s", g_fdlg.entries[idx].name);
        uint32_t fg = is_sel ? rgb(255, 255, 255) : (g_fdlg.entries[idx].is_dir ? pal->male : pal->text);
        gdi_draw_rect_w(hdc, lx + 14, ry, lw - 54, row_h - 2, row_lbl, g_fnt_body, fg, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    /* Up / Down scroll buttons for list */
    draw_btn(hdc, lx + lw - 28, ly + 6, 22, 26, 6, "^", -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_small, ACT_FDLG_SCROLL_UP, 0, 0, g_fdlg.scroll_row > 0);
    draw_btn(hdc, lx + lw - 28, ly + lh - 32, 22, 26, 6, "v", -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_small, ACT_FDLG_SCROLL_DOWN, 0, 0, g_fdlg.scroll_row + vis_rows < g_fdlg.n_entries);

    /* Selected filename bar & action buttons */
    gdi_round_rect(hdc, mx + 20, my + mh - 76, mw - 40, 26, 6, pal->chart_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, mx + 28, my + mh - 76, mw - 56, 26, g_fdlg.sel_name[0] ? g_fdlg.sel_name : "--", g_fnt_small, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    draw_btn(hdc, mx + mw - 230, my + mh - 42, 100, 30, 8, vga_desk_str(li, DS_CANCEL), -1, pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_bold, ACT_FDLG_CLOSE, 0, 0, 1);
    int dir_sel = (g_fdlg.sel_idx >= 0 && g_fdlg.sel_idx < g_fdlg.n_entries && g_fdlg.entries[g_fdlg.sel_idx].is_dir);
    int can_ok = (g_fdlg.sel_name[0] != '\0') || dir_sel;
    draw_btn(hdc, mx + mw - 120, my + mh - 42, 100, 30, 8, vga_desk_str(li, g_fdlg.save_mode ? DS_SAVE : DS_OPEN), -1, pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_bold, ACT_FDLG_CONFIRM, 0, 0, can_ok);
}

static int run_native_picker_cmd(char *const argv[], char *out_path, size_t cap) {
    char exe[512];
    if (!find_in_path(argv[0], exe, sizeof(exe))) return -1; /* binary absent */
    int pfd[2];
    if (pipe(pfd) != 0) return -1;
    pid_t pid = fork();
    if (pid < 0) { close(pfd[0]); close(pfd[1]); return -1; }
    if (pid == 0) {
        close(pfd[0]);
        dup2(pfd[1], STDOUT_FILENO);
        int dn = open("/dev/null", O_WRONLY);
        if (dn >= 0) { dup2(dn, STDERR_FILENO); close(dn); }
        close(pfd[1]);
        execvp(exe, argv);
        _exit(127);
    }
    close(pfd[1]);
    size_t pos = 0;
    while (pos + 1 < cap) {
        ssize_t r = read(pfd[0], out_path + pos, cap - 1 - pos);
        if (r <= 0) break;
        pos += (size_t)r;
    }
    out_path[pos] = '\0';
    close(pfd[0]);
    while (pos > 0 && (out_path[pos - 1] == '\n' || out_path[pos - 1] == '\r')) out_path[--pos] = '\0';
    int st = 1;
    waitpid(pid, &st, 0);
    if (!WIFEXITED(st)) return 0;
    if (WEXITSTATUS(st) == 127) return -1;
    return (WEXITSTATUS(st) == 0 && out_path[0]) ? 1 : 0; /* 1=selected, 0=cancelled */
}

static int try_system_file_dialog(int save_mode, int save_fmt, const char *def_name, char *out_path, size_t cap) {
    const char *desk = getenv("XDG_CURRENT_DESKTOP");
    int prefer_kde = (desk && (strstr(desk, "KDE") || strstr(desk, "kde") || strstr(desk, "LXQt")));
    int li = vga_lang_idx(g_lang);
    const char *title = save_mode ? fdlg_save_title(li, save_fmt) : vga_ui(li, U_OPEN_AUDIO);
    static const char *const k_filters[4] = {
        "*.md|Markdown Report", "*.json|JSON Data", "*.wav|WAV Audio", "*.png|PNG Image"
    };
    static const char *const fallback_names[4] = {
        "voice_report.md", "voice_data.json", "voice_recording.wav", "voice_report.png"
    };
    int fi = (save_fmt >= 0 && save_fmt <= 3) ? save_fmt : 0;
    const char *fn = (def_name && def_name[0]) ? def_name : fallback_names[fi];

    for (int pass = 0; pass < 2; ++pass) {
        int use_kd = prefer_kde ? (pass == 0) : (pass == 1);
        int rc = -1;
        if (use_kd) {
            if (save_mode) {
                char *const av[] = {(char *)"kdialog", (char *)"--getsavefilename",
                                    (char *)fn, (char *)k_filters[fi],
                                    (char *)"--title", (char *)title, NULL};
                rc = run_native_picker_cmd(av, out_path, cap);
            } else {
                char *const av[] = {(char *)"kdialog", (char *)"--getopenfilename", (char *)".",
                                    (char *)"*.wav *.mp3 *.flac *.ogg *.oga *.m4a *.aac *.opus *.mp4 *.webm *.mkv|Audio & Video Files",
                                    (char *)"--title", (char *)title, NULL};
                rc = run_native_picker_cmd(av, out_path, cap);
            }
        } else {
            if (save_mode) {
                char *const av[] = {(char *)"zenity", (char *)"--file-selection", (char *)"--save",
                                    (char *)"--confirm-overwrite",
                                    (char *)"--filename", (char *)fn,
                                    (char *)"--title", (char *)title, NULL};
                rc = run_native_picker_cmd(av, out_path, cap);
            } else {
                char *const av[] = {(char *)"zenity", (char *)"--file-selection",
                                    (char *)"--file-filter=Audio & Video Files | *.wav *.mp3 *.flac *.ogg *.oga *.m4a *.aac *.opus *.mp4 *.webm *.mkv",
                                    (char *)"--file-filter=All Files | *",
                                    (char *)"--title", (char *)title, NULL};
                rc = run_native_picker_cmd(av, out_path, cap);
            }
        }
        if (rc >= 0) return rc;
    }
    return -1; /* neither tool available -> open built-in modal */
}

static void open_audio_file_dialog(void) {
    char path[1024] = "";
    int rc = try_system_file_dialog(0, 0, NULL, path, sizeof(path));
    if (rc == 1 && path[0]) launch_async_file_analysis(path);
    else if (rc < 0) open_builtin_fdlg(0, 0, NULL, 0, NULL);
}

static void save_export_bytes_via_dialog(int save_fmt, void *buf, size_t len, const char *def_name) {
    if (!buf || len == 0) { free(buf); return; }
    char path[1024] = "";
    int rc = try_system_file_dialog(1, save_fmt, def_name, path, sizeof(path));
    if (rc == 1 && path[0]) {
        int ok = linux_write_file_bytes(path, buf, len);
        free(buf);
        toast_export_result(save_fmt, ok);
    } else if (rc < 0) {
        open_builtin_fdlg(1, save_fmt, buf, len, def_name);
    } else {
        free(buf);
    }
}

static void export_report_dialog(int is_json) {
    VGA_LOCK();
    int has = g_has_result;
    char *out = NULL;
    if (has) {
        out = is_json
            ? vga_format_json(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, 0)
            : get_cached_or_format_markdown_locked();
    }
    VGA_UNLOCK();
    if (!has || !out) { free(out); return; }
    char def_name[96];
    const char *st = g_analysis_stamp[0] ? g_analysis_stamp : "latest";
    snprintf(def_name, sizeof(def_name), is_json ? "voice_data_%s.json" : "voice_report_%s.md", st);
    save_export_bytes_via_dialog(is_json ? 1 : 0, out, strlen(out), def_name);
}

static uint8_t *export_audio_to_wav_mem(size_t *out_len) {
    *out_len = 0;
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr;
    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
    int prefer_live = (g_mode == MODE_LIVE && g_live_pcm && g_live_len >= 4410);
    int16_t *pcm_copy = NULL;
    if (prefer_live || ((!src || n <= 0) && g_live_pcm && g_live_len >= 4410)) {
        n = g_live_len; sr = 44100;
        pcm_copy = (int16_t *)malloc((size_t)n * sizeof(int16_t));
        if (pcm_copy) {
            double gain = 1.0;
            if (g_auto_boost) {
                double pk = 0.0;
                for (int i = 0; i < n; ++i) {
                    double a = fabs((double)g_live_pcm[i]);
                    if (a > pk) pk = a;
                }
                if (pk > 1e-4 && pk < 0.89) {
                    gain = 0.89 / pk;
                    if (gain > 10.0) gain = 10.0;
                }
            }
            for (int i = 0; i < n; ++i) {
                double v = vga_clamp((double)g_live_pcm[i] * gain, -1.0, 1.0);
                pcm_copy[i] = (int16_t)(v * 32767.0);
            }
        }
    } else if (src && n > 0) {
        pcm_copy = (int16_t *)malloc((size_t)n * sizeof(int16_t));
        if (pcm_copy) memcpy(pcm_copy, src, (size_t)n * sizeof(int16_t));
    }
    VGA_UNLOCK();
    uint8_t *wav = (pcm_copy && n > 0) ? vga_fast_encode_wav_pcm16_mem(pcm_copy, n, sr, out_len) : NULL;
    free(pcm_copy);
    return wav;
}

static void export_audio_dialog(void) {
    size_t wav_len = 0;
    uint8_t *wav = export_audio_to_wav_mem(&wav_len);
    if (!wav || wav_len == 0) { free(wav); return; }
    char ts[24], def_name[96];
    if (g_analysis_stamp[0]) snprintf(ts, sizeof(ts), "%s", g_analysis_stamp);
    else linux_capture_local_datetime(NULL, 0, ts, sizeof(ts));
    snprintf(def_name, sizeof(def_name), "voice_recording_%s.wav", ts);
    save_export_bytes_via_dialog(2, wav, wav_len, def_name);
}

static uint8_t *export_image_to_png_mem(size_t *out_len) {
    *out_len = 0;
    init_pangocairo();
    ensure_scratch();
    const int rw = 1400, rh = 1540;
    uint32_t *rep_px = (uint32_t *)calloc((size_t)rw * (size_t)rh, sizeof(uint32_t));
    if (!rep_px) return NULL;

    VGA_LOCK();
    if (!g_has_result) {
        VGA_UNLOCK();
        free(rep_px);
        return NULL;
    }
    uint32_t *sv_px = g_px;
    int sv_w = g_mem_w, sv_h = g_mem_h, sv_hits = g_n_hits;
    int sv_mx = g_mouse_x, sv_my = g_mouse_y, sv_hov = g_hover_idx;
    double sv_at = g_anim_result_t, sv_ds = g_draw_scale;
    void *sv_surf = g_pc.surf, *sv_cr = g_pc.cr;
    int sv_cd = g_cairo_dirty;

    g_draw_scale = 1.0;
    ensure_pangocairo_fonts_for_scale(1.0);
    g_px = rep_px;
    g_mem_w = rw; g_mem_h = rh;
    g_mouse_x = -1; g_mouse_y = -1; g_hover_idx = -1; g_anim_result_t = 1.0; g_cairo_dirty = 0;

    void *rep_surf = NULL, *rep_cr = NULL;
    if (g_pc.ready) {
        rep_surf = g_pc.cairo_image_surface_create_for_data((unsigned char *)rep_px, 0, rw, rh, rw * 4);
        if (rep_surf) rep_cr = g_pc.cairo_create(rep_surf);
    }
    g_pc.surf = rep_surf;
    g_pc.cr = rep_cr;

    ThemePal pal = get_theme_pal();
    int li = vga_lang_idx(g_lang);
    paint_report_image(NULL, rw, rh, &pal, li, g_analysis_date);
    ensure_px_ready();

    if (rep_cr)   g_pc.cairo_destroy(rep_cr);
    if (rep_surf) g_pc.cairo_surface_destroy(rep_surf);

    g_pc.surf = sv_surf;
    g_pc.cr = sv_cr;
    g_cairo_dirty = sv_cd;
    g_px = sv_px;
    g_mem_w = sv_w; g_mem_h = sv_h; g_n_hits = sv_hits;
    g_mouse_x = sv_mx; g_mouse_y = sv_my; g_hover_idx = sv_hov; g_anim_result_t = sv_at;
    g_draw_scale = sv_ds;
    ensure_pangocairo_fonts_for_scale(sv_ds);
    set_sw_clip_phys(0, 0, g_mem_w, g_mem_h);
    VGA_UNLOCK();

    uint8_t *png = vga_fast_encode_png_bgra_mem((const uint32_t *)rep_px, rw, rh, out_len);
    free(rep_px);
    return png;
}

static void export_image_dialog(void) {
    size_t png_len = 0;
    uint8_t *png = export_image_to_png_mem(&png_len);
    if (!png || png_len == 0) { free(png); return; }
    char def_name[96];
    const char *st = g_analysis_stamp[0] ? g_analysis_stamp : "latest";
    snprintf(def_name, sizeof(def_name), "voice_report_%s.png", st);
    save_export_bytes_via_dialog(3, png, png_len, def_name);
}

static void dump_self_test_exports(const char *dump_dir) {
    if (!dump_dir || !dump_dir[0] || !g_has_result) return;
    char p[512];
    size_t png_len = 0;
    uint8_t *png = export_image_to_png_mem(&png_len);
    if (png && png_len > 0) {
        snprintf(p, sizeof(p), "%s/report_card.png", dump_dir);
        linux_write_file_bytes(p, png, png_len);
    }
    free(png);

    size_t wav_len = 0;
    uint8_t *wav = export_audio_to_wav_mem(&wav_len);
    if (wav && wav_len > 0) {
        snprintf(p, sizeof(p), "%s/exported_audio.wav", dump_dir);
        linux_write_file_bytes(p, wav, wav_len);
    }
    free(wav);
}

/* -------------------------------------------------------------------------
   Shared Paint Frame & Hit Action Dispatcher
   ------------------------------------------------------------------------- */
static void paint_frame_to_buf(int W, int H) {
    init_pangocairo();
    ensure_scratch();
    int bw = (W > 1) ? W : 1, bh = (H > 1) ? H : 1;
    if (!g_px || bw != g_mem_w || bh != g_mem_h) {
        if (g_pc.cr)   { g_pc.cairo_destroy(g_pc.cr); g_pc.cr = NULL; }
        if (g_pc.surf) { g_pc.cairo_surface_destroy(g_pc.surf); g_pc.surf = NULL; }
        free(g_px);
        g_px = (uint32_t *)calloc((size_t)bw * (size_t)bh, sizeof(uint32_t));
        g_mem_w = bw; g_mem_h = bh;
        pangocairo_bind_buffer(bw, bh);
    }
    if (!g_px) return;

    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    int LW = (int)floor((double)bw / sc + 0.5);
    int LH = (int)floor((double)bh / sc + 0.5);
    if (LW < 320) LW = 320;
    if (LH < 240) LH = 240;

    g_draw_scale = sc;
    g_header_h = (LW < 1180) ? 92 : 52;
    ensure_pangocairo_fonts_for_scale(sc);

    ThemePal pal = get_theme_pal();
    int li = vga_lang_idx(g_lang);
    clear_hits();
    g_cairo_dirty = 0;
    set_sw_clip_phys(0, 0, bw, bh);
    gdi_fill_rect(NULL, 0, 0, LW + 6, LH + 6, pal.win_bg);

    int tok = vga_clip_push(NULL, 1, g_header_h, LW - 1, LH - 1);
    double sv_sy = g_scroll_y;
    VGA_LOCK();
    if (g_mode == MODE_LIVE) {
        paint_live_mode(NULL, LW, LH, &pal, li);
    } else if (g_mode == MODE_RESULT && g_has_result) {
        paint_result_views(NULL, LW, LH, &pal, li);
    } else {
        paint_welcome(NULL, LW, LH, &pal, li);
    }
    if (fabs(g_scroll_y - sv_sy) > 0.5) g_need_redraw = 1;

    if (g_scroll_max > 1.0 && !vga_modal_active() && (g_mode == MODE_RESULT || g_mode == MODE_LIVE)) {
        int track_top = (g_mode == MODE_LIVE) ? (g_header_h + 10) : (g_header_h + vga_result_vcard_h() + 26);
        int track_h = LH - track_top - 14;
        if (track_h > 40) {
            double ratio = (double)track_h / ((double)track_h + g_scroll_max);
            int th = (int)(track_h * ratio); if (th < 32) th = 32;
            int ty = track_top + (int)((track_h - th) * (g_scroll_y / g_scroll_max));
            gdi_round_rect(NULL, LW - 9, ty, 5, th, 4, pal.grid, pal.grid, 0);
        }
    }
    vga_clip_pop(NULL, tok, 0, 0, LW, LH);

    paint_header(NULL, LW, &pal, li);

    if (g_analyzing) {
        gdi_round_rect(NULL, LW / 2 - 180, LH - 56, 360, 38, 18, pal.card_bg, pal.primary_bg, 2);
        gdi_draw_rect_w(NULL, LW / 2 - 170, LH - 56, 340, 38, vga_ui(li, U_ANALYZING), g_fnt_bold, pal.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    if (g_mode != MODE_RESULT || g_n_takes < 2) g_show_take_menu = 0;
    if (g_show_export_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg) {
        paint_export_popover(NULL, LW, LH, &pal, li);
    }
    if (g_show_hdr_lang_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu) {
        paint_hdr_lang_popover(NULL, LW, LH, &pal, li);
    }
    if (g_mode == MODE_RESULT && g_show_take_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu && !g_show_hdr_lang_menu) {
        paint_take_popover(NULL, LW, LH, &pal, li);
    }
    if (g_mode == MODE_LIVE && g_show_prompt_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu && !g_show_hdr_lang_menu) {
        paint_prompt_popover(NULL, LW, LH, &pal, li);
    }
    if (!g_show_settings && !g_show_help && !g_show_onboarding) {
        g_modal_scroll_y = 0.0;
        g_modal_scroll_max = 0.0;
    }
    if (g_show_settings)   paint_settings_modal(NULL, LW, LH, &pal, li);
    if (g_show_help)       paint_help_modal(NULL, LW, LH, &pal, li);
    if (g_show_onboarding) {
        paint_onboarding_modal(NULL, LW, LH, &pal, li);
        if (g_show_onb_lang_menu) paint_onb_lang_popover(NULL, LW, LH, &pal, li);
    } else {
        g_show_onb_lang_menu = 0;
    }
    if (g_show_fdlg)       paint_fdlg_modal(NULL, LW, LH, &pal);
    if (!g_analyzing)      paint_toast(NULL, LW, LH, &pal);
    VGA_UNLOCK();

    /* Keep hover state synchronized after layout/scroll/modal changes */
    int post_hov = (g_mouse_x >= 0 && g_mouse_y >= 0) ? find_hit_at(g_mouse_x, g_mouse_y) : -1;
    if (post_hov != g_hover_idx) {
        g_hover_idx = post_hov;
        g_need_redraw = 1;
    }

    /* Crisp 1px outer frameless window border in physical pixels */
    g_draw_scale = 1.0;
    set_sw_clip_phys(0, 0, bw, bh);
    gdi_fill_rect(NULL, 0, 0, bw, 1, pal.card_border);
    gdi_fill_rect(NULL, 0, bh - 1, bw, 1, pal.card_border);
    gdi_fill_rect(NULL, 0, 0, 1, bh, pal.card_border);
    gdi_fill_rect(NULL, bw - 1, 0, 1, bh, pal.card_border);
    g_draw_scale = sc;
    ensure_px_ready();
}

typedef struct {
    void (*win_minimize)(void);
    void (*win_toggle_max)(void);
    void (*win_close)(void);
} WinOps;

static WinOps g_wops;
static volatile int g_running = 1;
static int g_is_maximized = 0;

static void close_linux_popovers(void) {
    g_show_export_menu = 0;
    g_show_prompt_menu = 0;
    g_show_hdr_lang_menu = 0;
    g_show_take_menu = 0;
    g_show_onb_lang_menu = 0;
}

static void select_session_take_ui(int target_idx) {
    if (g_analyzing) return;
    stop_audio_playback();
    close_linux_popovers();
    char fn_short[48] = "";
    int switched = 0, cur_n = 0, tot_n = 0;
    VGA_LOCK();
    if (target_idx >= 0 && target_idx < g_n_takes && target_idx != g_cur_take) {
        if (vga_session_select_take_locked(target_idx)) {
            switched = 1;
            cur_n = g_cur_take + 1;
            tot_n = g_n_takes;
            fmt_filename_compact(g_res.filename, fn_short, sizeof(fn_short));
        }
    }
    VGA_UNLOCK();
    if (switched) {
        g_mode = MODE_RESULT;
        int li_t = vga_lang_idx(g_lang);
        char tmsg[128];
        snprintf(tmsg, sizeof(tmsg), vga_desk_str(li_t, DS_TAKE_TOAST_FMT), cur_n, tot_n, fn_short);
        set_linux_toast_str(tmsg, 0, 1800.0);
    }
}

static void trigger_hit_action(int act, int param) {
    switch (act) {
        case ACT_WIN_MIN:
            if (g_wops.win_minimize) g_wops.win_minimize();
            break;
        case ACT_WIN_MAX:
            if (g_wops.win_toggle_max) g_wops.win_toggle_max();
            break;
        case ACT_WIN_CLOSE:
            if (g_wops.win_close) g_wops.win_close();
            g_running = 0;
            break;
        case ACT_OPEN_FILE:
            if (g_analyzing || (g_show_onboarding && !g_identity_confirmed)) break;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0; g_show_onboarding = 0;
            close_linux_popovers();
            open_audio_file_dialog();
            break;
        case ACT_GO_LIVE:
            if (g_analyzing || (g_show_onboarding && !g_identity_confirmed)) break;
            stop_audio_playback();
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0; g_show_onboarding = 0;
            close_linux_popovers();
            if (g_mode == MODE_LIVE && g_live_active) {
                stop_live_and_analyze_gui();
            } else {
                g_mode = MODE_LIVE;
                g_scroll_y = 0.0;
            }
            break;
        case ACT_PLAY_TOGGLE:
            close_linux_popovers();
            toggle_audio_playback();
            break;
        case ACT_TOGGLE_EXPORT_MENU:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_prompt_menu = 0; g_show_fdlg = 0;
            g_show_hdr_lang_menu = 0; g_show_take_menu = 0;
            g_show_export_menu = !g_show_export_menu;
            break;
        case ACT_CLOSE_EXPORT_MENU:
            g_show_export_menu = 0;
            break;
        case ACT_TOGGLE_HDR_LANG_MENU:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            g_show_export_menu = 0; g_show_prompt_menu = 0; g_show_take_menu = 0;
            g_show_hdr_lang_menu = !g_show_hdr_lang_menu;
            break;
        case ACT_CLOSE_HDR_LANG_MENU:
            g_show_hdr_lang_menu = 0;
            break;
        case ACT_TOGGLE_TAKE_MENU:
            if (g_n_takes < 2 || (g_show_onboarding && !g_identity_confirmed)) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            g_show_export_menu = 0; g_show_prompt_menu = 0; g_show_hdr_lang_menu = 0;
            g_show_take_menu = !g_show_take_menu;
            break;
        case ACT_CLOSE_TAKE_MENU:
            g_show_take_menu = 0;
            break;
        case ACT_TAKE_PREV:
            if (g_cur_take > 0) select_session_take_ui(g_cur_take - 1);
            break;
        case ACT_TAKE_NEXT:
            if (g_cur_take + 1 < g_n_takes) select_session_take_ui(g_cur_take + 1);
            break;
        case ACT_TAKE_SELECT:
            select_session_take_ui(param);
            break;
        case ACT_EXPORT_AUDIO:
            g_show_export_menu = 0;
            export_audio_dialog();
            break;
        case ACT_EXPORT_IMAGE:
            g_show_export_menu = 0;
            export_image_dialog();
            break;
        case ACT_EXPORT_MD:
            g_show_export_menu = 0;
            export_report_dialog(0);
            break;
        case ACT_EXPORT_JSON:
            g_show_export_menu = 0;
            export_report_dialog(1);
            break;
        case ACT_DISMISS_TOAST:
            g_toast_until_ms = 0.0;
            g_toast_msg[0] = '\0';
            g_error_msg[0] = '\0';
            break;
        case ACT_OPEN_SETTINGS:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_help = 0; g_show_fdlg = 0;
            close_linux_popovers();
            g_show_settings = !g_show_settings;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_SETTINGS:
            g_show_settings = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_OPEN_HELP:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_settings = 0; g_show_fdlg = 0;
            close_linux_popovers();
            g_show_help = !g_show_help;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_HELP:
            g_show_help = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_TOGGLE_PROMPT_MENU:
            g_show_export_menu = 0; g_show_hdr_lang_menu = 0; g_show_take_menu = 0;
            g_show_prompt_menu = !g_show_prompt_menu;
            break;
        case ACT_CLOSE_PROMPT_MENU:
            g_show_prompt_menu = 0;
            break;
        case ACT_TAB_SELECT:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            close_linux_popovers();
            if (param >= 0 && param <= 4) {
                g_tab = param;
                if (g_has_result) {
                    if (g_mode == MODE_LIVE) stop_linux_capture();
                    g_mode = MODE_RESULT;
                    g_scroll_y = 0.0;
                } else {
                    set_linux_toast_str(vga_ui(vga_lang_idx(g_lang), U_TOAST_NEED_AUDIO), 1, 2800.0);
                }
            }
            break;
        case ACT_ID_SELECT:
            if (param == 1) snprintf(g_identity, sizeof(g_identity), "female");
            else if (param == 2) snprintf(g_identity, sizeof(g_identity), "male");
            else if (param == 3) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            else g_identity[0] = '\0';
            if (param >= 1 && param <= 3) g_identity_confirmed = 1;
            g_has_active_drill = 0;
            save_linux_settings();
            break;
        case ACT_CYCLE_GOAL: {
            if (strcmp(g_identity, "female") == 0) snprintf(g_identity, sizeof(g_identity), "male");
            else if (strcmp(g_identity, "male") == 0) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            else snprintf(g_identity, sizeof(g_identity), "female");
            g_identity_confirmed = 1;
            g_has_active_drill = 0;
            save_linux_settings();
            int li_g = vga_lang_idx(g_lang);
            int gk = (strcmp(g_identity, "female") == 0) ? DS_ONB_FEMALE
                   : ((strcmp(g_identity, "male") == 0) ? DS_ONB_MALE : DS_ONB_NB);
            char gmsg[128];
            snprintf(gmsg, sizeof(gmsg), vga_desk_str(li_g, DS_GOAL_TOAST_FMT), vga_desk_str(li_g, gk));
            set_linux_toast_str(gmsg, 0, 1800.0);
            break;
        }
        case ACT_OPEN_ONBOARDING:
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            close_linux_popovers();
            g_show_onboarding = 1;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_ONBOARDING:
            g_show_onb_lang_menu = 0;
            if (g_identity_confirmed) {
                g_show_onboarding = 0;
                g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            }
            break;
        case ACT_ONB_PICK:
            if (param == 1) snprintf(g_identity, sizeof(g_identity), "female");
            else if (param == 2) snprintf(g_identity, sizeof(g_identity), "male");
            else if (param == 3) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            g_identity_confirmed = 1;
            g_show_onb_lang_menu = 0;
            g_show_onboarding = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            g_has_active_drill = 0;
            save_linux_settings();
            break;
        case ACT_TOGGLE_ONB_LANG_MENU:
            g_show_onb_lang_menu = !g_show_onb_lang_menu;
            break;
        case ACT_CLOSE_ONB_LANG_MENU:
            g_show_onb_lang_menu = 0;
            break;
        case ACT_SEEK_PITCH_PLOT:
        case ACT_SEEK_TRANSPORT:
            close_linux_popovers();
            seek_from_mouse_x(act, g_mouse_x, 0);
            break;
        case ACT_SEEK_SEGMENT: {
            VGA_LOCK();
            double seg_t = (g_has_result && param >= 0 && param < g_res.n_segments) ? g_res.segments[param].t_start : -1.0;
            VGA_UNLOCK();
            if (seg_t >= 0.0) {
                close_linux_popovers();
                if (g_playing) seek_or_start_playback(seg_t, 0);
                else start_audio_playback_at(seg_t);
            }
            break;
        }
        case ACT_LIVE_START:
            if (g_analyzing) break;
            close_linux_popovers();
            if (!start_linux_capture(g_mic_dev_idx)) {
                snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
            }
            break;
        case ACT_LIVE_STOP:
            if (g_analyzing) break;
            close_linux_popovers();
            stop_live_and_analyze_gui();
            break;
        case ACT_LIVE_BACK:
            if (g_analyzing) break;
            close_linux_popovers();
            stop_linux_capture();
            VGA_LOCK();
            g_live_len = 0;
            memset(&g_live_snap, 0, sizeof(g_live_snap));
            g_live_hist_n = 0;
            g_live_smooth_rms = 0.0;
            g_live_peak_lvl = 0.0;
            VGA_UNLOCK();
            g_mode = g_has_result ? MODE_RESULT : MODE_WELCOME;
            g_scroll_y = 0.0;
            break;
        case ACT_LIVE_PROMPT:
            if (param >= 0 && param <= 3) g_prompt_idx = param;
            g_show_prompt_menu = 0;
            break;
        case ACT_COPY_REPORT:
            copy_report_to_clipboard();
            break;
        case ACT_SET_LANG:
            g_show_onb_lang_menu = 0;
            g_show_hdr_lang_menu = 0;
            if (param >= 0 && param < VGA_NUM_LANGS) {
                snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[param]);
                enumerate_linux_audio_devices();
                if (g_has_active_drill) {
                    if (g_has_result && g_identity[0]) {
                        ensure_scratch();
                        VGA_LOCK();
                        g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
                        VGA_UNLOCK();
                        int matched = 0;
                        for (int ci = 0; ci < g_sc->n_coach; ++ci) {
                            if (strcmp(g_sc->coach[ci].key, g_active_drill.key) == 0) {
                                g_active_drill = g_sc->coach[ci];
                                matched = 1;
                                break;
                            }
                        }
                        if (!matched) g_has_active_drill = 0;
                    } else {
                        g_has_active_drill = 0;
                    }
                }
                invalidate_md_cache();
                save_linux_settings();
            }
            break;
        case ACT_SET_THEME:
            snprintf(g_theme, sizeof(g_theme), (param == 1) ? "light" : "dark");
            save_linux_settings();
            break;
        case ACT_SET_EXPL:
            if (param == 1) snprintf(g_expl, sizeof(g_expl), "beginner");
            else if (param == 2) snprintf(g_expl, sizeof(g_expl), "expert");
            else snprintf(g_expl, sizeof(g_expl), "combined");
            invalidate_md_cache();
            save_linux_settings();
            break;
        case ACT_SET_MIC_PREV:
            if (g_in_dev_count > 1) g_mic_dev_idx = (g_mic_dev_idx + g_in_dev_count - 1) % g_in_dev_count;
            break;
        case ACT_SET_MIC_NEXT:
            if (g_in_dev_count > 1) g_mic_dev_idx = (g_mic_dev_idx + 1) % g_in_dev_count;
            break;
        case ACT_SET_OUT_PREV:
            if (g_out_dev_count > 1) g_out_dev_idx = (g_out_dev_count + g_out_dev_idx - 1) % g_out_dev_count;
            break;
        case ACT_SET_OUT_NEXT:
            if (g_out_dev_count > 1) g_out_dev_idx = (g_out_dev_idx + 1) % g_out_dev_count;
            break;
        case ACT_SET_BOOST:
            g_auto_boost = !g_auto_boost;
            save_linux_settings();
            break;
        case ACT_SET_REFRESH_DEV:
            enumerate_linux_audio_devices();
            break;
        case ACT_SET_AUTOSTOP:
            g_auto_stop_s = param;
            save_linux_settings();
            break;
        case ACT_SET_GATE:
            if (param >= 0 && param <= 2) {
                static const double gvals[3] = {0.70, 1.00, 1.45};
                g_gate_idx = param; g_gate = gvals[param];
                save_linux_settings();
                if (g_has_result && (g_has_cached_audio || g_cached_from_take_pcm) && g_mode != MODE_LIVE && !g_live_active) launch_reanalysis_with_gate();
            }
            break;
        case ACT_SET_SCALE:
            g_ui_scale_pct = normalize_scale_pct(param);
            g_scroll_y = 0.0;
            save_linux_settings();
            break;
        case ACT_CYCLE_EXPL: {
            if (strcmp(g_expl, "beginner") == 0) snprintf(g_expl, sizeof(g_expl), "combined");
            else if (strcmp(g_expl, "combined") == 0) snprintf(g_expl, sizeof(g_expl), "expert");
            else snprintf(g_expl, sizeof(g_expl), "beginner");
            invalidate_md_cache();
            save_linux_settings();
            int li = vga_lang_idx(g_lang);
            int ek = (strcmp(g_expl, "combined") == 0) ? U_EXPL_COMB
                   : ((strcmp(g_expl, "expert") == 0) ? U_EXPL_EXP : U_EXPL_BEG);
            char msg[128];
            snprintf(msg, sizeof(msg), "%s: %s", vga_desk_str(li, DS_MODE_TOAST), vga_ui(li, ek));
            set_linux_toast_str(msg, 0, 1800.0);
            break;
        }
        case ACT_DISMISS_DRILL:
            g_has_active_drill = 0;
            break;
        case ACT_RESET_SETTINGS: {
            int gate_changed = (g_gate_idx != 1);
            stop_audio_playback();
            g_play_pos_s = 0.0;
            snprintf(g_theme, sizeof(g_theme), "dark");
            snprintf(g_expl, sizeof(g_expl), "beginner");
            g_ui_scale_pct = 100;
            g_auto_boost = 1;
            g_auto_stop_s = 0;
            g_has_active_drill = 0;
            g_gate_idx = 1;
            g_gate = 1.00;
            g_scroll_y = 0.0;
            invalidate_md_cache();
            save_linux_settings();
            set_linux_toast_str(vga_desk_str(vga_lang_idx(g_lang), DS_RESET_TOAST), 0, 2200.0);
            if (gate_changed && g_has_result && (g_has_cached_audio || g_cached_from_take_pcm) && g_mode != MODE_LIVE && !g_live_active) launch_reanalysis_with_gate();
            break;
        }
        case ACT_PRACTICE_LIVE:
            stop_audio_playback();
            close_linux_popovers();
            ensure_scratch();
            if (g_has_result && g_identity[0]) {
                VGA_LOCK();
                g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
                VGA_UNLOCK();
                if (param >= 0 && param < g_sc->n_coach) {
                    g_active_drill = g_sc->coach[param];
                    g_has_active_drill = 1;
                    if (g_active_drill.suggested_prompt_idx >= 0 && g_active_drill.suggested_prompt_idx <= 3) {
                        g_prompt_idx = g_active_drill.suggested_prompt_idx;
                    }
                } else {
                    g_has_active_drill = 0;
                    if (param >= 0 && param <= 3) g_prompt_idx = param;
                }
            } else if (param >= 0 && param <= 3) {
                g_prompt_idx = param;
            }
            g_mode = MODE_LIVE;
            g_scroll_y = 0.0;
            break;
        case ACT_FDLG_CLOSE:
            free(g_fdlg.pending_export); g_fdlg.pending_export = NULL; g_fdlg.pending_export_len = 0;
            g_show_fdlg = 0;
            break;
        case ACT_FDLG_UP: {
            char *sl = strrchr(g_fdlg.dir, '/');
            if (sl && sl != g_fdlg.dir) *sl = '\0';
            else snprintf(g_fdlg.dir, sizeof(g_fdlg.dir), "/");
            if (!g_fdlg.save_mode) g_fdlg.sel_name[0] = '\0';
            fdlg_scan_dir();
            break;
        }
        case ACT_FDLG_HOME: {
            const char *h = getenv("HOME");
            snprintf(g_fdlg.dir, sizeof(g_fdlg.dir), "%s", (h && h[0]) ? h : "/");
            if (!g_fdlg.save_mode) g_fdlg.sel_name[0] = '\0';
            fdlg_scan_dir();
            break;
        }
        case ACT_FDLG_FILTER:
            g_fdlg.audio_filter = !g_fdlg.audio_filter;
            fdlg_scan_dir();
            break;
        case ACT_FDLG_SCROLL_UP:
            if (g_fdlg.scroll_row > 0) g_fdlg.scroll_row -= 3;
            if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;
            break;
        case ACT_FDLG_SCROLL_DOWN:
            g_fdlg.scroll_row += 3;
            break;
        case ACT_FDLG_SELECT:
            if (param >= 0 && param < g_fdlg.n_entries) {
                double now = linux_now_ms();
                int dbl = (param == g_fdlg.last_click_idx && now - g_fdlg.last_click_ms < 400.0);
                g_fdlg.last_click_idx = param; g_fdlg.last_click_ms = now;
                g_fdlg.sel_idx = param;
                if (g_fdlg.entries[param].is_dir) {
                    if (dbl) {
                        char *nxt = (char *)malloc(1024U);
                        if (nxt) {
                            if (strcmp(g_fdlg.dir, "/") == 0) snprintf(nxt, 1024U, "/%s", g_fdlg.entries[param].name);
                            else snprintf(nxt, 1024U, "%s/%s", g_fdlg.dir, g_fdlg.entries[param].name);
                            snprintf(g_fdlg.dir, sizeof(g_fdlg.dir), "%.511s", nxt);
                            free(nxt);
                        }
                        if (!g_fdlg.save_mode) g_fdlg.sel_name[0] = '\0';
                        fdlg_scan_dir();
                    }
                } else {
                    snprintf(g_fdlg.sel_name, sizeof(g_fdlg.sel_name), "%.223s", g_fdlg.entries[param].name);
                    if (dbl) trigger_hit_action(ACT_FDLG_CONFIRM, 0);
                }
            }
            break;
        case ACT_FDLG_CONFIRM:
            if (g_fdlg.sel_idx >= 0 && g_fdlg.sel_idx < g_fdlg.n_entries && g_fdlg.entries[g_fdlg.sel_idx].is_dir) {
                char *nxt = (char *)malloc(1024U);
                if (nxt) {
                    if (strcmp(g_fdlg.dir, "/") == 0) snprintf(nxt, 1024U, "/%s", g_fdlg.entries[g_fdlg.sel_idx].name);
                    else snprintf(nxt, 1024U, "%s/%s", g_fdlg.dir, g_fdlg.entries[g_fdlg.sel_idx].name);
                    snprintf(g_fdlg.dir, sizeof(g_fdlg.dir), "%.511s", nxt);
                    free(nxt);
                }
                if (!g_fdlg.save_mode) g_fdlg.sel_name[0] = '\0';
                fdlg_scan_dir();
            } else if (g_fdlg.sel_name[0]) {
                char *full = (char *)malloc(1024U);
                if (full) {
                    if (strcmp(g_fdlg.dir, "/") == 0) snprintf(full, 1024U, "/%s", g_fdlg.sel_name);
                    else snprintf(full, 1024U, "%s/%s", g_fdlg.dir, g_fdlg.sel_name);
                    if (g_fdlg.save_mode) {
                        int ok = 0;
                        if (g_fdlg.pending_export && g_fdlg.pending_export_len > 0) {
                            ok = linux_write_file_bytes(full, g_fdlg.pending_export, g_fdlg.pending_export_len);
                        }
                        int sfmt = g_fdlg.save_fmt;
                        free(g_fdlg.pending_export); g_fdlg.pending_export = NULL; g_fdlg.pending_export_len = 0;
                        g_show_fdlg = 0;
                        toast_export_result(sfmt, ok);
                    } else {
                        g_show_fdlg = 0;
                        launch_async_file_analysis(full);
                    }
                    free(full);
                }
            }
            break;
        default:
            break;
    }
    request_redraw();
}

static void tick_periodic(double *last_anim_ms, double *last_live_ms) {
    double now = linux_now_ms();
    if (now - *last_anim_ms >= 20.0) {
        *last_anim_ms = now;
        int dirty = 0;
        if (g_mode == MODE_WELCOME && !vga_modal_active()) { g_anim_phase += 0.04; dirty = 1; }
        if (g_anim_result_t < 1.0) {
            g_anim_result_t += 0.06;
            if (g_anim_result_t > 1.0) g_anim_result_t = 1.0;
            dirty = 1;
        }
        if (g_analyzing || g_playing) dirty = 1;
        if (g_mode == MODE_LIVE && g_live_active) dirty = 1;
        else if (!g_live_active && (g_live_smooth_rms > 0.0005 || g_live_peak_lvl > 0.0005)) {
            VGA_LOCK();
            g_live_smooth_rms *= 0.80;
            g_live_peak_lvl   *= 0.80;
            if (g_live_smooth_rms < 0.0006) g_live_smooth_rms = 0.0;
            if (g_live_peak_lvl   < 0.0006) g_live_peak_lvl   = 0.0;
            VGA_UNLOCK();
            if (g_mode == MODE_LIVE) dirty = 1;
        }
        if (g_copied_until_ms > 0.0 && now >= g_copied_until_ms) { g_copied_until_ms = 0.0; dirty = 1; }
        if (g_toast_until_ms > 0.0 && now >= g_toast_until_ms) { g_toast_until_ms = 0.0; g_toast_msg[0] = '\0'; dirty = 1; }
        if (dirty) request_redraw();
    }
    if (now - *last_live_ms >= 100.0) {
        *last_live_ms = now;
        if (g_mode == MODE_LIVE && g_live_active) {
            VGA_LOCK();
            vga_eval_live_buffer(g_live_pcm, g_live_len, 44100, g_gate, &g_live_snap);
            if (g_live_hist_n >= LIVE_HIST_CAP) {
                memmove(g_live_hist, g_live_hist + 1, (LIVE_HIST_CAP - 1) * sizeof(LivePt));
                g_live_hist_n = LIVE_HIST_CAP - 1;
            }
            g_live_hist[g_live_hist_n].t = g_live_snap.elapsed_s;
            g_live_hist[g_live_hist_n].f0 = (g_live_snap.cur_f0 > 0.0) ? g_live_snap.cur_f0 : -1.0;
            g_live_hist[g_live_hist_n].rms = g_live_snap.level_rms;
            g_live_hist[g_live_hist_n].f_pct = (g_live_snap.voiced_count > 0) ? g_live_snap.overall_female_pct : 50.0;
            g_live_hist[g_live_hist_n].inst_pct = g_live_snap.cur_female_pct;
            g_live_hist_n++;
            double elapsed = g_live_snap.elapsed_s;
            VGA_UNLOCK();
            if (g_auto_stop_s > 0 && elapsed >= (double)g_auto_stop_s) stop_live_and_analyze_gui();
            else request_redraw();
        }
    }
}

/* Compute frameless border resize zone: 0=none, 1=TL, 2=T, 3=TR, 4=R, 5=BR, 6=B, 7=BL, 8=L */
static int hit_resize_zone(int mx, int my) {
    if (g_is_maximized || vga_modal_active()) return 0;
    const int b = 6;
    int l = (mx >= 0 && mx < b), r = (mx >= g_client_w - b && mx < g_client_w);
    int t = (my >= 0 && my < b), bo = (my >= g_client_h - b && my < g_client_h);
    if (t && l) return 1;
    if (t && r) return 3;
    if (bo && r) return 5;
    if (bo && l) return 7;
    if (t) return 2;
    if (r) return 4;
    if (bo) return 6;
    if (l) return 8;
    return 0;
}

static void handle_scroll_delta(double dy_notches) {
    if (g_show_fdlg) {
        g_fdlg.scroll_row += (int)(dy_notches > 0 ? 2 : -2);
        if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;
        request_redraw();
        return;
    }
    if ((g_show_settings || g_show_help || g_show_onboarding) && g_modal_scroll_max > 0.0) {
        g_modal_scroll_y += dy_notches * 42.0;
        if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0;
        if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max;
        request_redraw();
        return;
    }
    if (!vga_modal_active() && g_scroll_max > 0.0) {
        g_scroll_y += dy_notches * 48.0;
        if (g_scroll_y < 0.0) g_scroll_y = 0.0;
        if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
        request_redraw();
    }
}

static void handle_key_press(uint32_t keysym, int ctrl_down) {
    if (keysym == 0xFF1B /* Escape */) {
        if (g_show_fdlg) trigger_hit_action(ACT_FDLG_CLOSE, 0);
        else if (g_show_onb_lang_menu) { g_show_onb_lang_menu = 0; request_redraw(); }
        else if (g_show_onboarding) {
            if (g_identity_confirmed) { g_show_onboarding = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0; request_redraw(); }
        }
        else if (g_show_export_menu) { g_show_export_menu = 0; request_redraw(); }
        else if (g_show_hdr_lang_menu) { g_show_hdr_lang_menu = 0; request_redraw(); }
        else if (g_show_take_menu) { g_show_take_menu = 0; request_redraw(); }
        else if (g_show_settings) { g_show_settings = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0; request_redraw(); }
        else if (g_show_help)     { g_show_help = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0; request_redraw(); }
        else if (g_show_prompt_menu) { g_show_prompt_menu = 0; request_redraw(); }
        else if (g_toast_until_ms > 0.0 || g_error_msg[0]) trigger_hit_action(ACT_DISMISS_TOAST, 0);
        else if (g_mode == MODE_LIVE) trigger_hit_action(ACT_LIVE_BACK, 0);
    } else if (g_show_fdlg && (keysym == 0xFF0D /* Return */ || keysym == 0xFF8D /* KP_Enter */)) {
        trigger_hit_action(ACT_FDLG_CONFIRM, 0);
    } else if (g_show_fdlg && (keysym == 0xFF52 /* Up */ || keysym == 0xFF54 /* Down */ || keysym == 0xFF55 /* PageUp */ || keysym == 0xFF56 /* PageDown */)) {
        if (keysym == 0xFF52) g_fdlg.scroll_row -= 1;
        else if (keysym == 0xFF54) g_fdlg.scroll_row += 1;
        else if (keysym == 0xFF55) g_fdlg.scroll_row -= 6;
        else g_fdlg.scroll_row += 6;
        if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;
        request_redraw();
    } else if (g_show_fdlg) {
        return;
    } else if ((g_show_settings || g_show_help || g_show_onboarding) && !g_show_fdlg) {
        if (keysym == 0xFF52 /* Up */)        handle_scroll_delta(-1.0);
        else if (keysym == 0xFF54 /* Down */) handle_scroll_delta(+1.0);
        else if (keysym == 0xFF55 /* PageUp */) {
            g_modal_scroll_y -= 220.0; if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0;
            request_redraw();
        } else if (keysym == 0xFF56 /* PageDown */) {
            g_modal_scroll_y += 220.0; if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max;
            request_redraw();
        } else if (keysym == 0xFF50 /* Home */) {
            g_modal_scroll_y = 0.0; request_redraw();
        } else if (keysym == 0xFF57 /* End */) {
            g_modal_scroll_y = g_modal_scroll_max; request_redraw();
        } else if (keysym == 0xFFBE /* F1 */ && g_identity_confirmed) {
            trigger_hit_action(ACT_OPEN_HELP, 0);
        }
    } else if (g_show_onboarding && !g_identity_confirmed) {
        return;
    } else if (ctrl_down && (keysym == '+' || keysym == '=' || keysym == 0xFFAB /* KP_Add */)) {
        step_ui_scale(+1);
    } else if (ctrl_down && (keysym == '-' || keysym == '_' || keysym == 0xFFAD /* KP_Subtract */)) {
        step_ui_scale(-1);
    } else if (ctrl_down && (keysym == '0' || keysym == 0xFFB0 /* KP_0 */)) {
        step_ui_scale(0);
    } else if (keysym == 0x0020 /* Space */ && g_mode == MODE_RESULT && !vga_modal_active()) {
        toggle_audio_playback();
        request_redraw();
    } else if (keysym == 0x0020 /* Space */ && g_mode == MODE_LIVE && !vga_modal_active()) {
        if (g_live_active) trigger_hit_action(ACT_LIVE_STOP, 0);
        else trigger_hit_action(ACT_LIVE_START, 0);
    } else if (ctrl_down && (keysym == 'o' || keysym == 'O')) {
        trigger_hit_action(ACT_OPEN_FILE, 0);
    } else if (ctrl_down && (keysym == 'l' || keysym == 'L' || keysym == 'r' || keysym == 'R')) {
        trigger_hit_action(ACT_GO_LIVE, 0);
    } else if (ctrl_down && (keysym == 'e' || keysym == 'E')) {
        if (g_has_result || g_play_n > 0 || g_live_len >= 4410) {
            trigger_hit_action(ACT_TOGGLE_EXPORT_MENU, 0);
        }
    } else if ((keysym == 0xFFBE /* F1 */ || (!ctrl_down && keysym == '?')) && !(g_show_onboarding && !g_identity_confirmed)) {
        trigger_hit_action(ACT_OPEN_HELP, 0);
    } else if (ctrl_down && (keysym == 'c' || keysym == 'C') && g_has_result && !vga_modal_active()) {
        trigger_hit_action(ACT_COPY_REPORT, 0);
    } else if ((keysym == 0xFF51 /* Left */ || keysym == 0xFF53 /* Right */) && g_mode == MODE_RESULT && !vga_modal_active() && g_play_n > 0) {
        double step_s = ctrl_down ? 5.0 : 2.0;
        double cur_s = vga_get_play_pos_s();
        double tot_s = vga_play_total_dur_s();
        double tgt_s = vga_clamp(cur_s + ((keysym == 0xFF53) ? step_s : -step_s), 0.0, (tot_s > 0.04) ? (tot_s - 0.02) : 0.0);
        if (g_playing) seek_or_start_playback(tgt_s, 0);
        else { VGA_LOCK(); g_play_pos_s = tgt_s; VGA_UNLOCK(); request_redraw(); }
    } else if (!ctrl_down && !vga_modal_active() && g_mode == MODE_RESULT && g_n_takes >= 2 && (keysym == '[' || keysym == ']')) {
        trigger_hit_action((keysym == '[') ? ACT_TAKE_PREV : ACT_TAKE_NEXT, 0);
    } else if (!ctrl_down && !vga_modal_active() && ((keysym >= '1' && keysym <= '5') || (keysym >= 0xFFB1 && keysym <= 0xFFB5))) {
        int ti = (keysym >= 0xFFB1) ? (int)(keysym - 0xFFB1) : (int)(keysym - '1');
        if (g_has_result) trigger_hit_action(ACT_TAB_SELECT, ti);
    } else if ((g_mode == MODE_RESULT || g_mode == MODE_LIVE) && !vga_modal_active()) {
        if (keysym == 0xFF55 /* PageUp */) {
            g_scroll_y -= 260.0;
            if (g_scroll_y < 0.0) g_scroll_y = 0.0;
            request_redraw();
        } else if (keysym == 0xFF56 /* PageDown */) {
            g_scroll_y += 260.0;
            if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
            request_redraw();
        } else if (keysym == 0xFF50 /* Home */) {
            g_scroll_y = 0.0;
            request_redraw();
        } else if (keysym == 0xFF57 /* End */) {
            g_scroll_y = g_scroll_max;
            request_redraw();
        }
    }
}

/* URL decode file:// path dropped via Xdnd / Wayland DnD */
static int extract_dropped_filepath(const char *uri_list, char *out, size_t cap) {
    if (!uri_list || !uri_list[0]) return 0;
    const char *p = strstr(uri_list, "file://");
    if (!p) p = uri_list;
    else p += 7;
    if (strncmp(p, "localhost/", 10) == 0) p += 9;
    size_t i = 0;
    while (*p && *p != '\r' && *p != '\n' && i + 1 < cap) {
        if (p[0] == '%' && isxdigit((unsigned char)p[1]) && isxdigit((unsigned char)p[2])) {
            char hx[3] = {p[1], p[2], '\0'};
            out[i++] = (char)strtoul(hx, NULL, 16);
            p += 3;
        } else {
            out[i++] = *p++;
        }
    }
    out[i] = '\0';
    return (i > 0 && access(out, R_OK) == 0 && !path_is_dir(out));
}

/* Render rounded studio radiance app icon into _NET_WM_ICON unsigned long stream: w, h, ARGB... */
static size_t append_wm_icon(unsigned long *dst, int sz) {
    const uint32_t *ibuf = vga_get_studio_icon_argb(sz);
    if (!ibuf) return 0;
    dst[0] = (unsigned long)sz;
    dst[1] = (unsigned long)sz;
    size_t n = (size_t)sz * (size_t)sz;
    for (size_t i = 0; i < n; ++i) {
        dst[2 + i] = (unsigned long)ibuf[i];
    }
    return 2 + n;
}

/* -------------------------------------------------------------------------
   Display Backend 1: Pure dlopen X11 / XWayland (Frameless CSD + Xdnd + Clipboard)
   ------------------------------------------------------------------------- */
typedef unsigned long XID;
typedef unsigned long Atom;
typedef void *XDisplay;
typedef void *XGC;

typedef struct {
    int width, height, xoffset, format;
    char *data;
    int byte_order, bitmap_unit, bitmap_bit_order, bitmap_pad, depth, bytes_per_line, bits_per_pixel;
    unsigned long red_mask, green_mask, blue_mask;
    void *obdata;
    struct {
        void *(*create_image)(void *, void *, unsigned int, int, int, char *, unsigned int, unsigned int, int, int);
        int (*destroy_image)(void *);
    } f;
} XImageHead;

typedef struct {
    long flags;
    int x, y, width, height, min_width, min_height, max_width, max_height;
    int width_inc, height_inc;
    struct { int x, y; } min_aspect, max_aspect;
    int base_width, base_height, win_gravity;
} XSizeHints;

typedef union {
    int type;
    struct { int type; unsigned long serial; int send_event; void *display; XID window; } xany;
    struct { int type; unsigned long serial; int send_event; void *display; XID window; XID root; XID subwindow; unsigned long time; int x, y, x_root, y_root; unsigned int state; unsigned int button; int same_screen; } xbutton;
    struct { int type; unsigned long serial; int send_event; void *display; XID window; XID root; XID subwindow; unsigned long time; int x, y, x_root, y_root; unsigned int state; char is_hint; int same_screen; } xmotion;
    struct { int type; unsigned long serial; int send_event; void *display; XID window; XID root; XID subwindow; unsigned long time; int x, y, x_root, y_root; unsigned int state; unsigned int keycode; int same_screen; } xkey;
    struct { int type; unsigned long serial; int send_event; void *display; XID event; XID window; int x, y, width, height, border_width; XID above; int override_redirect; } xconfigure;
    struct { int type; unsigned long serial; int send_event; void *display; XID window; Atom message_type; int format; union { char b[20]; short s[10]; long l[5]; } data; } xclient;
    struct { int type; unsigned long serial; int send_event; void *display; XID owner; XID requestor; Atom selection; Atom target; Atom property; unsigned long time; } xselectionrequest;
    struct { int type; unsigned long serial; int send_event; void *display; XID requestor; Atom selection; Atom target; Atom property; unsigned long time; } xselection;
    long pad[24];
} XEvent;

typedef struct {
    int ready;
    void *h;
    XDisplay (*XOpenDisplay)(const char *);
    int      (*XCloseDisplay)(XDisplay);
    int      (*XDefaultScreen)(XDisplay);
    int      (*XDefaultDepth)(XDisplay, int);
    void    *(*XDefaultVisual)(XDisplay, int);
    XID      (*XRootWindow)(XDisplay, int);
    unsigned long (*XBlackPixel)(XDisplay, int);
    XID      (*XCreateSimpleWindow)(XDisplay, XID, int, int, unsigned int, unsigned int, unsigned int, unsigned long, unsigned long);
    int      (*XDestroyWindow)(XDisplay, XID);
    int      (*XMapWindow)(XDisplay, XID);
    int      (*XIconifyWindow)(XDisplay, XID, int);
    int      (*XSelectInput)(XDisplay, XID, long);
    int      (*XStoreName)(XDisplay, XID, const char *);
    Atom     (*XInternAtom)(XDisplay, const char *, int);
    int      (*XChangeProperty)(XDisplay, XID, Atom, Atom, int, int, const unsigned char *, int);
    int      (*XGetWindowProperty)(XDisplay, XID, Atom, long, long, int, Atom, Atom *, int *, unsigned long *, unsigned long *, unsigned char **);
    int      (*XSetWMProtocols)(XDisplay, XID, Atom *, int);
    XSizeHints *(*XAllocSizeHints)(void);
    void     (*XSetWMNormalHints)(XDisplay, XID, XSizeHints *);
    XGC      (*XCreateGC)(XDisplay, XID, unsigned long, void *);
    int      (*XFreeGC)(XDisplay, XGC);
    XImageHead *(*XCreateImage)(XDisplay, void *, unsigned int, int, int, char *, unsigned int, unsigned int, int, int);
    int      (*XPutImage)(XDisplay, XID, XGC, XImageHead *, int, int, int, int, unsigned int, unsigned int);
    int      (*XFree)(void *);
    int      (*XFlush)(XDisplay);
    int      (*XPending)(XDisplay);
    int      (*XNextEvent)(XDisplay, XEvent *);
    int      (*XConnectionNumber)(XDisplay);
    int      (*XSendEvent)(XDisplay, XID, int, long, XEvent *);
    int      (*XUngrabPointer)(XDisplay, unsigned long);
    int      (*XSetSelectionOwner)(XDisplay, Atom, XID, unsigned long);
    int      (*XConvertSelection)(XDisplay, Atom, Atom, Atom, XID, unsigned long);
    unsigned long (*XCreateFontCursor)(XDisplay, unsigned int);
    int      (*XDefineCursor)(XDisplay, XID, unsigned long);
    int      (*XFreeCursor)(XDisplay, unsigned long);
    unsigned long (*XLookupKeysym)(XEvent *, int);

    XDisplay dpy;
    int scr, depth;
    void *vis;
    XID root, win;
    XGC gc;
    XImageHead *ximg;
    int ximg_w, ximg_h;

    Atom wm_del, motif, wm_state, wm_max_h, wm_max_v, wm_moveresize;
    Atom net_wm_name, utf8_str, net_wm_icon, xdnd_aware, xdnd_enter, xdnd_pos, xdnd_status, xdnd_drop, xdnd_sel, xdnd_fin, xdnd_uri, clipboard, targets;
    XID xdnd_src;
    unsigned long cur_arrow, cur_hand, cur_nwse, cur_nesw, cur_ns, cur_ew, active_cur;
    double last_hdr_click_ms;
} X11Ctx;

static X11Ctx g_x11;

static int load_x11(void) {
    static const char *const libs[] = {"libX11.so.6", "libX11.so"};
    g_x11.h = try_dlopen_list(libs, 2);
    if (!g_x11.h) return 0;
    #define XSYM(s) *(void **)(&g_x11.s) = dlsym(g_x11.h, #s)
    XSYM(XOpenDisplay); XSYM(XCloseDisplay); XSYM(XDefaultScreen); XSYM(XDefaultDepth);
    XSYM(XDefaultVisual); XSYM(XRootWindow); XSYM(XBlackPixel); XSYM(XCreateSimpleWindow);
    XSYM(XDestroyWindow); XSYM(XMapWindow); XSYM(XIconifyWindow); XSYM(XSelectInput);
    XSYM(XStoreName); XSYM(XInternAtom); XSYM(XChangeProperty); XSYM(XGetWindowProperty);
    XSYM(XSetWMProtocols); XSYM(XAllocSizeHints); XSYM(XSetWMNormalHints);
    XSYM(XCreateGC); XSYM(XFreeGC); XSYM(XCreateImage); XSYM(XPutImage); XSYM(XFree);
    XSYM(XFlush); XSYM(XPending); XSYM(XNextEvent); XSYM(XConnectionNumber);
    XSYM(XSendEvent); XSYM(XUngrabPointer); XSYM(XSetSelectionOwner); XSYM(XConvertSelection);
    XSYM(XCreateFontCursor); XSYM(XDefineCursor); XSYM(XFreeCursor); XSYM(XLookupKeysym);
    #undef XSYM
    g_x11.ready = (g_x11.XOpenDisplay && g_x11.XCreateSimpleWindow && g_x11.XCreateImage && g_x11.XPutImage);
    return g_x11.ready;
}

static void x11_minimize(void) {
    if (g_x11.dpy && g_x11.win) {
        g_x11.XIconifyWindow(g_x11.dpy, g_x11.win, g_x11.scr);
        g_x11.XFlush(g_x11.dpy);
    }
}

static void x11_toggle_max(void) {
    if (!g_x11.dpy || !g_x11.win || !g_x11.wm_state) return;
    XEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.xclient.type = 33 /* ClientMessage */;
    ev.xclient.window = g_x11.win;
    ev.xclient.message_type = g_x11.wm_state;
    ev.xclient.format = 32;
    ev.xclient.data.l[0] = 2 /* _NET_WM_STATE_TOGGLE */;
    ev.xclient.data.l[1] = (long)g_x11.wm_max_h;
    ev.xclient.data.l[2] = (long)g_x11.wm_max_v;
    ev.xclient.data.l[3] = 1;
    g_x11.XSendEvent(g_x11.dpy, g_x11.root, 0, (1L << 20) | (1L << 19), &ev);
    g_is_maximized = !g_is_maximized;
    g_x11.XFlush(g_x11.dpy);
}

static void x11_close(void) { g_running = 0; }

static void x11_wm_moveresize(int xr, int yr, int dir) {
    g_x11.XUngrabPointer(g_x11.dpy, 0UL);
    XEvent ev;
    memset(&ev, 0, sizeof(ev));
    ev.xclient.type = 33;
    ev.xclient.window = g_x11.win;
    ev.xclient.message_type = g_x11.wm_moveresize;
    ev.xclient.format = 32;
    ev.xclient.data.l[0] = xr;
    ev.xclient.data.l[1] = yr;
    ev.xclient.data.l[2] = dir;
    ev.xclient.data.l[3] = 1;
    ev.xclient.data.l[4] = 1;
    g_x11.XSendEvent(g_x11.dpy, g_x11.root, 0, (1L << 20) | (1L << 19), &ev);
    g_x11.XFlush(g_x11.dpy);
}

static void x11_update_cursor(int mx, int my) {
    unsigned long target = g_x11.cur_arrow;
    int z = hit_resize_zone(mx, my);
    if (z == 1 || z == 5) target = g_x11.cur_nwse;
    else if (z == 3 || z == 7) target = g_x11.cur_nesw;
    else if (z == 2 || z == 6) target = g_x11.cur_ns;
    else if (z == 4 || z == 8) target = g_x11.cur_ew;
    else if (g_hover_idx >= 0 && g_hover_idx < g_n_hits && g_hits[g_hover_idx].act != ACT_NONE && g_hits[g_hover_idx].w < log_client_w() - 4) {
        target = g_x11.cur_hand;
    }
    if (target != g_x11.active_cur) {
        g_x11.active_cur = target;
        g_x11.XDefineCursor(g_x11.dpy, g_x11.win, target);
    }
}

static void x11_present(void) {
    g_need_redraw = 0;
    paint_frame_to_buf(g_client_w, g_client_h);
    if (!g_px || !g_mem_w || !g_mem_h) return;
    if (!g_x11.ximg || g_x11.ximg_w != g_mem_w || g_x11.ximg_h != g_mem_h) {
        if (g_x11.ximg) {
            g_x11.ximg->data = NULL;
            if (g_x11.ximg->f.destroy_image) g_x11.ximg->f.destroy_image(g_x11.ximg);
            g_x11.ximg = NULL;
        }
        g_x11.ximg = g_x11.XCreateImage(g_x11.dpy, g_x11.vis, (unsigned int)g_x11.depth, 2 /* ZPixmap */, 0,
                                        (char *)g_px, (unsigned int)g_mem_w, (unsigned int)g_mem_h, 32, g_mem_w * 4);
        g_x11.ximg_w = g_mem_w;
        g_x11.ximg_h = g_mem_h;
    } else {
        g_x11.ximg->data = (char *)g_px;
    }
    if (g_x11.ximg) {
        g_x11.XPutImage(g_x11.dpy, g_x11.win, g_x11.gc, g_x11.ximg, 0, 0, 0, 0,
                        (unsigned int)g_client_w, (unsigned int)g_client_h);
        g_x11.XFlush(g_x11.dpy);
    }
}

static void run_self_test_snapshots(const char *dump_dir, void (*present_fn)(void)) {
    if (!dump_dir || !dump_dir[0] || !present_fn) return;
    mkdir_p(dump_dir);
    extern void write_ppm_snapshot(const char *dir, const char *name);

    int sm = g_mode, st = g_tab, ss = g_show_settings, shv = g_show_help, sf = g_show_fdlg,
        se = g_show_export_menu, so = g_show_onboarding, ssc = g_ui_scale_pct;
    char sth[8]; snprintf(sth, sizeof(sth), "%s", g_theme);
    g_show_settings = g_show_help = g_show_fdlg = g_show_export_menu = g_show_onboarding = 0;
    close_linux_popovers();

    g_mode = MODE_WELCOME; g_show_onboarding = 1; present_fn(); write_ppm_snapshot(dump_dir, "00_onboarding.ppm");
    g_show_onb_lang_menu = 1; present_fn(); write_ppm_snapshot(dump_dir, "00b_onboarding_lang.ppm");
    g_show_onb_lang_menu = 0; g_show_onboarding = 0;
    g_mode = MODE_WELCOME; present_fn(); write_ppm_snapshot(dump_dir, "01_welcome.ppm");
    g_show_hdr_lang_menu = 1; present_fn(); write_ppm_snapshot(dump_dir, "01b_hdr_lang_menu.ppm");
    g_show_hdr_lang_menu = 0;

    if (g_has_result) {
        char sid[16], slg[8];
        int spr = g_prompt_idx;
        snprintf(sid, sizeof(sid), "%s", g_identity);
        snprintf(slg, sizeof(slg), "%s", g_lang);

        /* 1. Single-take Overview (verifies zero extra take clutter when g_n_takes == 1) */
        g_mode = MODE_RESULT;
        g_tab = TAB_OVERVIEW; present_fn(); write_ppm_snapshot(dump_dir, "02_overview.ppm");

        snprintf(g_identity, sizeof(g_identity), "female");
        g_tab = TAB_COACHING; present_fn(); write_ppm_snapshot(dump_dir, "03_coaching.ppm");
        snprintf(g_lang, sizeof(g_lang), "es");
        present_fn(); write_ppm_snapshot(dump_dir, "17_coaching_es.ppm");
        snprintf(g_lang, sizeof(g_lang), "%s", slg);
        trigger_hit_action(ACT_PRACTICE_LIVE, 0);
        present_fn(); write_ppm_snapshot(dump_dir, "18_live_drill.ppm");
        g_has_active_drill = 0; g_prompt_idx = spr; g_mode = MODE_RESULT;
        snprintf(g_identity, sizeof(g_identity), "%s", sid);

        g_tab = TAB_PITCH; present_fn(); write_ppm_snapshot(dump_dir, "04_pitch.ppm");
        {
            double sv_ps = g_play_pos_s; int sv_pl = g_playing;
            int sv_mx = g_mouse_x, sv_my = g_mouse_y;
            g_play_pos_s = 5.33; g_playing = 0;
            present_fn(); write_ppm_snapshot(dump_dir, "04b_pitch_playhead_dark.ppm");
            g_mouse_x = g_pitch_plot_x + (int)(g_pitch_plot_w * 0.42);
            g_mouse_y = g_header_h + 380;
            present_fn(); write_ppm_snapshot(dump_dir, "04c_pitch_hover_paused.ppm");
            g_mouse_x = sv_mx; g_mouse_y = sv_my;
            g_play_pos_s = sv_ps; g_playing = sv_pl;
        }
        g_tab = TAB_FORMANTS; present_fn(); write_ppm_snapshot(dump_dir, "05_formants.ppm");
        {
            int sv_mx = g_mouse_x, sv_my = g_mouse_y;
            g_mouse_x = 340; g_mouse_y = g_header_h + 440;
            present_fn(); write_ppm_snapshot(dump_dir, "05b_formants_hover.ppm");
            g_mouse_x = sv_mx; g_mouse_y = sv_my;
        }

        /* 2. 16-Language Multi-Script Verification (Latin, Extended Latin, Cyrillic, CJK, Hangul) */
        {
            static const struct { const char *code; const char *fn; } lshots[] = {
                {"de", "19_overview_de.ppm"}, {"ru", "20_overview_ru.ppm"}, {"ja", "21_overview_ja.ppm"},
                {"zh", "22_overview_zh.ppm"}, {"ko", "23_overview_ko.ppm"}, {"tr", "24_overview_tr.ppm"},
                {"uk", "25_overview_uk.ppm"}, {"sv", "26_overview_sv.ppm"}, {"id", "27_overview_id.ppm"}
            };
            g_tab = TAB_OVERVIEW;
            for (int k = 0; k < 9; ++k) {
                if (vga_lang_idx(lshots[k].code) > 0 || strcmp(lshots[k].code, "en") == 0) {
                    snprintf(g_lang, sizeof(g_lang), "%s", lshots[k].code);
                    present_fn(); write_ppm_snapshot(dump_dir, lshots[k].fn);
                }
            }
            snprintf(g_lang, sizeof(g_lang), "%s", slg);
        }

        /* 3. Multi-Take Session Biofeedback & Progress Delta Verification */
        {
            VgaResult *saved_r = (VgaResult *)calloc(1, sizeof(VgaResult));
            if (saved_r && vga_clone_result(&g_res, saved_r)) {
                snprintf(g_identity, sizeof(g_identity), "female");
                VGA_LOCK();
                vga_session_free_all();
                /* Take 1: baseline before drill */
                g_res.female_pct = vga_clamp(saved_r->female_pct - 9.2, 5.0, 92.0);
                g_res.male_pct   = 100.0 - g_res.female_pct;
                if (saved_r->f0_median > 20.0) g_res.f0_median = saved_r->f0_median - 18.0;
                if (saved_r->vtl_cm > 8.0)     g_res.vtl_cm    = saved_r->vtl_cm + 0.6;
                snprintf(g_res.filename, sizeof(g_res.filename), "take1_baseline.wav");
                vga_session_record_current_locked(0);

                /* Take 2: intermediate drill practice */
                g_res.female_pct = vga_clamp(saved_r->female_pct - 4.8, 5.0, 95.0);
                g_res.male_pct   = 100.0 - g_res.female_pct;
                if (saved_r->f0_median > 20.0) g_res.f0_median = saved_r->f0_median - 11.0;
                if (saved_r->vtl_cm > 8.0)     g_res.vtl_cm    = saved_r->vtl_cm + 0.4;
                snprintf(g_res.filename, sizeof(g_res.filename), "take2_resonance_drill.wav");
                vga_session_record_current_locked(0);

                /* Take 3: current improved take */
                vga_free_result(&g_res);
                vga_clone_result(saved_r, &g_res);
                vga_session_record_current_locked(0);
                VGA_UNLOCK();

                g_tab = TAB_OVERVIEW; g_scroll_y = 0.0;
                present_fn(); write_ppm_snapshot(dump_dir, "28_multitake_delta_dark.ppm");
                g_show_take_menu = 1;
                present_fn(); write_ppm_snapshot(dump_dir, "29_multitake_popover_dark.ppm");
                g_show_take_menu = 0;
                snprintf(g_theme, sizeof(g_theme), "light");
                present_fn(); write_ppm_snapshot(dump_dir, "30_multitake_delta_light.ppm");
                snprintf(g_theme, sizeof(g_theme), "%s", sth);

                VGA_LOCK();
                vga_session_free_all();
                vga_free_result(&g_res);
                g_res = *saved_r;
                vga_session_record_current_locked(0);
                VGA_UNLOCK();
                free(saved_r);
            } else {
                free(saved_r);
            }
            snprintf(g_identity, sizeof(g_identity), "%s", sid);
        }

        g_tab = TAB_DETAILS;  present_fn(); write_ppm_snapshot(dump_dir, "06_details.ppm");
        g_tab = TAB_OVERVIEW;
        g_show_export_menu = 1; present_fn(); write_ppm_snapshot(dump_dir, "12_export_menu.ppm");
        g_show_export_menu = 0;
        g_ui_scale_pct = 125; g_scroll_y = 0.0; present_fn(); write_ppm_snapshot(dump_dir, "13_scale_125_overview.ppm");
        g_ui_scale_pct = 150; g_scroll_y = 0.0; present_fn(); write_ppm_snapshot(dump_dir, "15_scale_150_overview.ppm");
        g_show_settings = 1; present_fn(); write_ppm_snapshot(dump_dir, "14_scale_150_settings.ppm");
        g_show_settings = 0;
        dump_self_test_exports(dump_dir);
        g_ui_scale_pct = 100;
    }

    /* 4. Live Studio Idle + Active Signal Meter & Voice Goal Target Pitch Band */
    g_ui_scale_pct = 175; g_mode = MODE_LIVE; g_scroll_y = 0.0; present_fn(); write_ppm_snapshot(dump_dir, "16_scale_175_live.ppm");
    g_ui_scale_pct = 100; g_scroll_y = 0.0;
    g_mode = MODE_LIVE; present_fn(); write_ppm_snapshot(dump_dir, "07_live.ppm");
    {
        char sv_lg_l[8]; snprintf(sv_lg_l, sizeof(sv_lg_l), "%s", g_lang);
        snprintf(g_lang, sizeof(g_lang), "ru");
        present_fn(); write_ppm_snapshot(dump_dir, "33_live_ru_idle.ppm");
        snprintf(g_lang, sizeof(g_lang), "%s", sv_lg_l);
    }
    {
        char sid_l[16], sv_lg_a[8];
        snprintf(sid_l, sizeof(sid_l), "%s", g_identity);
        snprintf(sv_lg_a, sizeof(sv_lg_a), "%s", g_lang);
        snprintf(g_identity, sizeof(g_identity), "female");
        VGA_LOCK();
        g_live_active = 1;
        g_live_smooth_rms = 0.088;
        g_live_peak_lvl   = 0.29;
        g_live_snap.elapsed_s = 4.6;
        g_live_snap.voiced_s = 3.8;
        g_live_snap.voiced_count = 38;
        g_live_snap.cur_f0 = 198.4;
        g_live_snap.f0_median = 194.2;
        g_live_snap.vtl_cm = 15.1;
        g_live_snap.overall_female_pct = 79.4;
        g_live_snap.overall_male_pct = 20.6;
        g_live_snap.cur_female_pct = 82.1;
        g_live_snap.level_rms = 0.088;
        g_live_hist_n = 46;
        for (int i = 0; i < 46; ++i) {
            double ti = (double)i * 0.1;
            g_live_hist[i].t = ti;
            g_live_hist[i].f0 = (i % 13 == 6) ? -1.0 : (182.0 + 18.0 * sin(ti * 1.9) + 0.35 * (double)i);
            g_live_hist[i].rms = 0.065 + 0.035 * fabs(sin(ti * 2.7));
            g_live_hist[i].f_pct = 71.0 + 0.20 * (double)i;
            g_live_hist[i].inst_pct = 74.0 + 9.0 * sin(ti * 1.7);
        }
        VGA_UNLOCK();
        present_fn(); write_ppm_snapshot(dump_dir, "31_live_active_meter_dark.ppm");
        snprintf(g_lang, sizeof(g_lang), "ru");
        present_fn(); write_ppm_snapshot(dump_dir, "34_live_ru_active_female.ppm");
        snprintf(g_lang, sizeof(g_lang), "de");
        present_fn(); write_ppm_snapshot(dump_dir, "35_live_de_active_female.ppm");
        snprintf(g_lang, sizeof(g_lang), "%s", sv_lg_a);
        snprintf(g_theme, sizeof(g_theme), "light");
        present_fn(); write_ppm_snapshot(dump_dir, "32_live_active_meter_light.ppm");
        snprintf(g_theme, sizeof(g_theme), "%s", sth);
        VGA_LOCK();
        g_live_active = 0;
        g_live_smooth_rms = 0.0;
        g_live_peak_lvl = 0.0;
        memset(&g_live_snap, 0, sizeof(g_live_snap));
        g_live_hist_n = 0;
        VGA_UNLOCK();
        snprintf(g_identity, sizeof(g_identity), "%s", sid_l);
    }

    g_mode = g_has_result ? MODE_RESULT : MODE_WELCOME; g_tab = TAB_OVERVIEW;
    g_show_settings = 1; present_fn(); write_ppm_snapshot(dump_dir, "08_settings.ppm"); g_show_settings = 0;
    g_show_help = 1; g_anim_result_t = 1.0;
    present_fn(); write_ppm_snapshot(dump_dir, "09_help.ppm"); g_show_help = 0;
    open_builtin_fdlg(0, 0, NULL, 0, NULL); present_fn(); write_ppm_snapshot(dump_dir, "10_fdlg.ppm"); g_show_fdlg = 0;
    snprintf(g_theme, sizeof(g_theme), "light"); present_fn(); write_ppm_snapshot(dump_dir, "11_light.ppm");
    {
        int sv_m = g_mode, sv_t = g_tab, sv_pl = g_playing; double sv_ps = g_play_pos_s;
        g_mode = MODE_WELCOME; present_fn(); write_ppm_snapshot(dump_dir, "11a_light_welcome.ppm");
        if (g_has_result) {
            g_mode = MODE_RESULT; g_tab = TAB_PITCH; g_play_pos_s = 5.33; g_playing = 0;
            present_fn(); write_ppm_snapshot(dump_dir, "11b_light_pitch_playhead.ppm");
            g_tab = TAB_COACHING; g_play_pos_s = sv_ps;
            present_fn(); write_ppm_snapshot(dump_dir, "11c_light_coaching.ppm");
        }
        g_mode = MODE_LIVE; present_fn(); write_ppm_snapshot(dump_dir, "11d_light_live.ppm");
        g_mode = sv_m; g_tab = sv_t; g_playing = sv_pl; g_play_pos_s = sv_ps;
    }
    snprintf(g_theme, sizeof(g_theme), "%s", sth);
    g_mode = sm; g_tab = st; g_show_settings = ss; g_show_help = shv; g_show_fdlg = sf;
    g_show_export_menu = se; g_show_onboarding = so; g_ui_scale_pct = ssc;
}

static int run_x11_gui(const char *initial_audio, int self_test, const char *dump_dir) {
    if (!load_x11()) return -1;
    g_x11.dpy = g_x11.XOpenDisplay(NULL);
    if (!g_x11.dpy) return -1;

    g_x11.scr   = g_x11.XDefaultScreen(g_x11.dpy);
    g_x11.depth = g_x11.XDefaultDepth(g_x11.dpy, g_x11.scr);
    g_x11.vis   = g_x11.XDefaultVisual(g_x11.dpy, g_x11.scr);
    g_x11.root  = g_x11.XRootWindow(g_x11.dpy, g_x11.scr);
    g_x11.win   = g_x11.XCreateSimpleWindow(g_x11.dpy, g_x11.root, 120, 80, (unsigned)g_client_w, (unsigned)g_client_h,
                                            0, g_x11.XBlackPixel(g_x11.dpy, g_x11.scr), 0x1E1E24UL);
    if (!g_x11.win) { g_x11.XCloseDisplay(g_x11.dpy); return -1; }

    g_wops.win_minimize   = x11_minimize;
    g_wops.win_toggle_max = x11_toggle_max;
    g_wops.win_close      = x11_close;

    g_x11.wm_del        = g_x11.XInternAtom(g_x11.dpy, "WM_DELETE_WINDOW", 0);
    g_x11.motif         = g_x11.XInternAtom(g_x11.dpy, "_MOTIF_WM_HINTS", 0);
    g_x11.wm_state      = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_STATE", 0);
    g_x11.wm_max_h      = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_STATE_MAXIMIZED_HORZ", 0);
    g_x11.wm_max_v      = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_STATE_MAXIMIZED_VERT", 0);
    g_x11.wm_moveresize = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_MOVERESIZE", 0);
    g_x11.net_wm_name   = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_NAME", 0);
    g_x11.utf8_str      = g_x11.XInternAtom(g_x11.dpy, "UTF8_STRING", 0);
    g_x11.net_wm_icon   = g_x11.XInternAtom(g_x11.dpy, "_NET_WM_ICON", 0);
    g_x11.xdnd_aware    = g_x11.XInternAtom(g_x11.dpy, "XdndAware", 0);
    g_x11.xdnd_enter    = g_x11.XInternAtom(g_x11.dpy, "XdndEnter", 0);
    g_x11.xdnd_pos      = g_x11.XInternAtom(g_x11.dpy, "XdndPosition", 0);
    g_x11.xdnd_status   = g_x11.XInternAtom(g_x11.dpy, "XdndStatus", 0);
    g_x11.xdnd_drop     = g_x11.XInternAtom(g_x11.dpy, "XdndDrop", 0);
    g_x11.xdnd_sel      = g_x11.XInternAtom(g_x11.dpy, "XdndSelection", 0);
    g_x11.xdnd_fin      = g_x11.XInternAtom(g_x11.dpy, "XdndFinished", 0);
    g_x11.xdnd_uri      = g_x11.XInternAtom(g_x11.dpy, "text/uri-list", 0);
    g_x11.clipboard     = g_x11.XInternAtom(g_x11.dpy, "CLIPBOARD", 0);
    g_x11.targets       = g_x11.XInternAtom(g_x11.dpy, "TARGETS", 0);

    const char *title = "Voice Gender & Acoustic Analyzer";
    g_x11.XStoreName(g_x11.dpy, g_x11.win, title);
    g_x11.XChangeProperty(g_x11.dpy, g_x11.win, g_x11.net_wm_name, g_x11.utf8_str, 8, 0, (const unsigned char *)title, (int)strlen(title));
    g_x11.XSetWMProtocols(g_x11.dpy, g_x11.win, &g_x11.wm_del, 1);

    /* Frameless custom headerbar via Motif hints */
    unsigned long mhints[5] = {2 /* MWM_HINTS_DECORATIONS */, 0, 0, 0, 0};
    g_x11.XChangeProperty(g_x11.dpy, g_x11.win, g_x11.motif, g_x11.motif, 32, 0, (const unsigned char *)mhints, 5);

    unsigned long xdnd_ver = 5;
    g_x11.XChangeProperty(g_x11.dpy, g_x11.win, g_x11.xdnd_aware, 4 /* XA_ATOM */, 32, 0, (const unsigned char *)&xdnd_ver, 1);

    XSizeHints *sh = g_x11.XAllocSizeHints ? g_x11.XAllocSizeHints() : NULL;
    if (sh) {
        memset(sh, 0, sizeof(*sh));
        sh->flags = (1L << 4); /* PMinSize */
        sh->min_width = 980; sh->min_height = 660;
        g_x11.XSetWMNormalHints(g_x11.dpy, g_x11.win, sh);
        g_x11.XFree(sh);
    }

    /* Set _NET_WM_ICON (32x32 + 64x64) */
    unsigned long *icon_data = (unsigned long *)calloc(2 + 32 * 32 + 2 + 64 * 64, sizeof(unsigned long));
    if (icon_data) {
        size_t n1 = append_wm_icon(icon_data, 32);
        size_t n2 = append_wm_icon(icon_data + n1, 64);
        g_x11.XChangeProperty(g_x11.dpy, g_x11.win, g_x11.net_wm_icon, 6 /* XA_CARDINAL */, 32, 0, (const unsigned char *)icon_data, (int)(n1 + n2));
        free(icon_data);
    }

    g_x11.gc = g_x11.XCreateGC(g_x11.dpy, g_x11.win, 0, NULL);
    g_x11.cur_arrow = g_x11.XCreateFontCursor(g_x11.dpy, 68);
    g_x11.cur_hand  = g_x11.XCreateFontCursor(g_x11.dpy, 60);
    g_x11.cur_nwse  = g_x11.XCreateFontCursor(g_x11.dpy, 134);
    g_x11.cur_nesw  = g_x11.XCreateFontCursor(g_x11.dpy, 136);
    g_x11.cur_ns    = g_x11.XCreateFontCursor(g_x11.dpy, 116);
    g_x11.cur_ew    = g_x11.XCreateFontCursor(g_x11.dpy, 108);

    long mask = (1L << 0) | (1L << 2) | (1L << 3) | (1L << 5) | (1L << 6) | (1L << 15) | (1L << 17);
    g_x11.XSelectInput(g_x11.dpy, g_x11.win, mask);
    g_x11.XMapWindow(g_x11.dpy, g_x11.win);
    x11_present();

    if (initial_audio && initial_audio[0]) launch_async_file_analysis(initial_audio);

    if (self_test) {
        /* Pump window events & wait for initial analysis if audio provided */
        double t0 = linux_now_ms();
        while (linux_now_ms() - t0 < (initial_audio ? 5000.0 : 400.0)) {
            while (g_x11.XPending(g_x11.dpy)) {
                XEvent ev;
                g_x11.XNextEvent(g_x11.dpy, &ev);
                if (ev.type == 22 && ev.xconfigure.width > 0 && ev.xconfigure.height > 0) {
                    g_client_w = ev.xconfigure.width; g_client_h = ev.xconfigure.height;
                }
            }
            if (!g_analyzing && (!initial_audio || g_has_result)) break;
            usleep(10000);
        }
        g_anim_result_t = 1.0;
        x11_present();
        run_self_test_snapshots(dump_dir, x11_present);
        g_running = 0;
    }

    int xfd = g_x11.XConnectionNumber(g_x11.dpy);
    double last_a = linux_now_ms(), last_l = linux_now_ms();
    while (g_running) {
        while (g_x11.XPending(g_x11.dpy)) {
            XEvent ev;
            g_x11.XNextEvent(g_x11.dpy, &ev);
            switch (ev.type) {
                case 12 /* Expose */:
                    g_need_redraw = 1;
                    break;
                case 22 /* ConfigureNotify */:
                    if (ev.xconfigure.width > 0 && ev.xconfigure.height > 0 &&
                        (ev.xconfigure.width != g_client_w || ev.xconfigure.height != g_client_h)) {
                        g_client_w = ev.xconfigure.width;
                        g_client_h = ev.xconfigure.height;
                        x11_present(); /* first pass recalculates g_scroll_max & clamps g_scroll_y */
                        if (g_need_redraw) g_need_redraw = 1;
                        request_redraw();
                    }
                    break;
                case 6 /* MotionNotify */: {
                    int px = ev.xmotion.x, py = ev.xmotion.y;
                    int mx = phys_to_log(px), my = phys_to_log(py);
                    g_mouse_x = mx; g_mouse_y = my;
                    if (g_scrub_act == ACT_SEEK_PITCH_PLOT || g_scrub_act == ACT_SEEK_TRANSPORT) {
                        if (abs(mx - g_scrub_start_mx) >= 2) g_scrub_dragged = 1;
                        if (g_scrub_dragged) seek_from_mouse_x(g_scrub_act, mx, 1);
                    }
                    int nh = find_hit_at(mx, my);
                    int over_chart = (g_mode == MODE_RESULT && (g_tab == TAB_OVERVIEW || g_tab == TAB_PITCH || g_tab == TAB_FORMANTS ||
                                      (my >= g_header_h + 135 && my <= g_header_h + 228)));
                    if (nh != g_hover_idx || over_chart) {
                        g_hover_idx = nh;
                        g_need_redraw = 1;
                    }
                    x11_update_cursor(px, py);
                    break;
                }
                case 8 /* LeaveNotify */:
                    g_hover_idx = -1; g_mouse_x = -1; g_mouse_y = -1;
                    g_need_redraw = 1;
                    break;
                case 4 /* ButtonPress */:
                    if (ev.xbutton.button == 4) { handle_scroll_delta(-1.0); break; }
                    if (ev.xbutton.button == 5) { handle_scroll_delta(+1.0); break; }
                    if (ev.xbutton.button == 1) {
                        int px = ev.xbutton.x, py = ev.xbutton.y;
                        int z = hit_resize_zone(px, py);
                        if (z > 0) {
                            static const int mr_dir[9] = {0, 0, 1, 2, 3, 4, 5, 6, 7};
                            x11_wm_moveresize(ev.xbutton.x_root, ev.xbutton.y_root, mr_dir[z]);
                            break;
                        }
                        int mx = phys_to_log(px), my = phys_to_log(py);
                        g_mouse_x = mx; g_mouse_y = my;
                        int hidx = find_hit_at(mx, my);
                        if (!vga_modal_active() && my >= 0 && my < g_header_h && (hidx < 0 || !g_hits[hidx].in_header)) {
                            double now = linux_now_ms();
                            if (now - g_x11.last_hdr_click_ms < 350.0) {
                                g_x11.last_hdr_click_ms = 0.0;
                                x11_toggle_max();
                            } else {
                                g_x11.last_hdr_click_ms = now;
                                x11_wm_moveresize(ev.xbutton.x_root, ev.xbutton.y_root, 8 /* MOVE */);
                            }
                            break;
                        }
                        if (hidx >= 0 && hidx < g_n_hits &&
                            (g_hits[hidx].act == ACT_SEEK_PITCH_PLOT || g_hits[hidx].act == ACT_SEEK_TRANSPORT)) {
                            g_scrub_act = g_hits[hidx].act;
                            g_scrub_start_mx = mx;
                            g_scrub_dragged = 0;
                            g_down_idx = -1;
                            close_linux_popovers();
                            seek_from_mouse_x(g_scrub_act, mx, 0);
                            break;
                        }
                        g_down_idx = hidx;
                        g_need_redraw = 1;
                    }
                    break;
                case 5 /* ButtonRelease */:
                    if (ev.xbutton.button == 1) {
                        int mx = phys_to_log(ev.xbutton.x), my = phys_to_log(ev.xbutton.y);
                        if (g_scrub_act != 0) {
                            int sa = g_scrub_act;
                            int was_drag = g_scrub_dragged;
                            g_scrub_act = 0;
                            g_scrub_dragged = 0;
                            if (was_drag) seek_from_mouse_x(sa, mx, 0);
                            break;
                        }
                        int up = find_hit_at(mx, my);
                        int d = g_down_idx;
                        g_down_idx = -1;
                        g_need_redraw = 1;
                        if (d >= 0 && up == d && d < g_n_hits) {
                            trigger_hit_action(g_hits[d].act, g_hits[d].param);
                        }
                    }
                    break;
                case 2 /* KeyPress */: {
                    unsigned long ks = g_x11.XLookupKeysym(&ev, 0);
                    int ctrl = (ev.xkey.state & (1U << 2)) != 0;
                    handle_key_press((uint32_t)ks, ctrl);
                    break;
                }
                case 33 /* ClientMessage */:
                    if ((Atom)ev.xclient.data.l[0] == g_x11.wm_del) {
                        g_running = 0;
                    } else if (ev.xclient.message_type == g_x11.xdnd_pos && ev.xclient.data.l[0]) {
                        g_x11.xdnd_src = (XID)ev.xclient.data.l[0];
                        XEvent st; memset(&st, 0, sizeof(st));
                        st.xclient.type = 33; st.xclient.window = g_x11.xdnd_src;
                        st.xclient.message_type = g_x11.xdnd_status; st.xclient.format = 32;
                        st.xclient.data.l[0] = (long)g_x11.win; st.xclient.data.l[1] = 1;
                        st.xclient.data.l[4] = (long)ev.xclient.data.l[4];
                        g_x11.XSendEvent(g_x11.dpy, g_x11.xdnd_src, 0, 0, &st);
                    } else if (ev.xclient.message_type == g_x11.xdnd_drop && ev.xclient.data.l[0]) {
                        g_x11.xdnd_src = (XID)ev.xclient.data.l[0];
                        g_x11.XConvertSelection(g_x11.dpy, g_x11.xdnd_sel, g_x11.xdnd_uri, g_x11.xdnd_sel, g_x11.win, (unsigned long)ev.xclient.data.l[2]);
                    }
                    break;
                case 31 /* SelectionNotify */:
                    if (ev.xselection.selection == g_x11.xdnd_sel && ev.xselection.property) {
                        Atom act_t = 0; int act_f = 0; unsigned long ni = 0, ba = 0; unsigned char *data = NULL;
                        if (g_x11.XGetWindowProperty(g_x11.dpy, g_x11.win, ev.xselection.property, 0, 4096, 1, 0, &act_t, &act_f, &ni, &ba, &data) == 0 && data) {
                            char dropped[1024] = "";
                            if (!(g_show_onboarding && !g_identity_confirmed) && !g_analyzing && extract_dropped_filepath((const char *)data, dropped, sizeof(dropped))) {
                                g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0; g_show_onboarding = 0;
                                close_linux_popovers();
                                launch_async_file_analysis(dropped);
                            }
                            g_x11.XFree(data);
                        }
                        if (g_x11.xdnd_src) {
                            XEvent fin; memset(&fin, 0, sizeof(fin));
                            fin.xclient.type = 33; fin.xclient.window = g_x11.xdnd_src;
                            fin.xclient.message_type = g_x11.xdnd_fin; fin.xclient.format = 32;
                            fin.xclient.data.l[0] = (long)g_x11.win; fin.xclient.data.l[1] = 1;
                            g_x11.XSendEvent(g_x11.dpy, g_x11.xdnd_src, 0, 0, &fin);
                        }
                    }
                    break;
                case 30 /* SelectionRequest */: {
                    XEvent sn; memset(&sn, 0, sizeof(sn));
                    sn.xselection.type = 31;
                    sn.xselection.requestor = ev.xselectionrequest.requestor;
                    sn.xselection.selection = ev.xselectionrequest.selection;
                    sn.xselection.target = ev.xselectionrequest.target;
                    sn.xselection.time = ev.xselectionrequest.time;
                    sn.xselection.property = 0;
                    if (ev.xselectionrequest.selection == g_x11.clipboard && g_clip_text && ev.xselectionrequest.property) {
                        if (ev.xselectionrequest.target == g_x11.targets) {
                            Atom tlist[2] = {g_x11.targets, g_x11.utf8_str};
                            g_x11.XChangeProperty(g_x11.dpy, ev.xselectionrequest.requestor, ev.xselectionrequest.property, 4 /* XA_ATOM */, 32, 0, (const unsigned char *)tlist, 2);
                            sn.xselection.property = ev.xselectionrequest.property;
                        } else if (ev.xselectionrequest.target == g_x11.utf8_str || ev.xselectionrequest.target == 31 /* XA_STRING */) {
                            g_x11.XChangeProperty(g_x11.dpy, ev.xselectionrequest.requestor, ev.xselectionrequest.property, ev.xselectionrequest.target, 8, 0, (const unsigned char *)g_clip_text, (int)strlen(g_clip_text));
                            sn.xselection.property = ev.xselectionrequest.property;
                        }
                    }
                    g_x11.XSendEvent(g_x11.dpy, ev.xselectionrequest.requestor, 0, 0, &sn);
                    break;
                }
                default: break;
            }
        }
        if (g_clip_owner_pending && g_x11.dpy && g_clip_text) {
            g_x11.XSetSelectionOwner(g_x11.dpy, g_x11.clipboard, g_x11.win, 0UL);
            g_clip_owner_pending = 0;
        }

        tick_periodic(&last_a, &last_l);
        if (g_need_redraw) x11_present();

        struct pollfd pfd = {xfd, POLLIN, 0};
        poll(&pfd, 1, 16);
    }

    stop_linux_capture();
    stop_audio_playback();
    join_finished_analyze_thread();
    if (g_x11.ximg) {
        g_x11.ximg->data = NULL;
        if (g_x11.ximg->f.destroy_image) g_x11.ximg->f.destroy_image(g_x11.ximg);
    }
    if (g_x11.gc) g_x11.XFreeGC(g_x11.dpy, g_x11.gc);
    g_x11.XDestroyWindow(g_x11.dpy, g_x11.win);
    g_x11.XCloseDisplay(g_x11.dpy);
    return 0;
}

/* -------------------------------------------------------------------------
   Display Backend 2: Pure dlopen Wayland + xdg-shell CSD (Zero-X11 Fallback)
   ------------------------------------------------------------------------- */
typedef struct { size_t size, alloc; void *data; } WlArray;
struct wl_interface;
typedef struct { const char *name; const char *signature; const struct wl_interface **types; } WlMessage;
typedef struct wl_interface {
    const char *name; int version; int method_count; const WlMessage *methods; int event_count; const WlMessage *events;
} WlInterface;

typedef struct {
    int ready;
    void *h;
    void *(*wl_display_connect)(const char *);
    void  (*wl_display_disconnect)(void *);
    int   (*wl_display_get_fd)(void *);
    int   (*wl_display_flush)(void *);
    int   (*wl_display_roundtrip)(void *);
    int   (*wl_display_dispatch)(void *);
    int   (*wl_display_dispatch_pending)(void *);
    int   (*wl_display_prepare_read)(void *);
    int   (*wl_display_read_events)(void *);
    void  (*wl_display_cancel_read)(void *);
    void  (*wl_proxy_marshal)(void *, uint32_t, ...);
    void *(*wl_proxy_marshal_constructor)(void *, uint32_t, const WlInterface *, ...);
    void *(*wl_proxy_marshal_constructor_versioned)(void *, uint32_t, const WlInterface *, uint32_t, ...);
    int   (*wl_proxy_add_listener)(void *, void (**)(void), void *);
    void  (*wl_proxy_destroy)(void *);

    const WlInterface *i_registry, *i_compositor, *i_surface, *i_shm, *i_shm_pool, *i_buffer, *i_seat, *i_pointer, *i_keyboard;

    void *dpy, *reg, *comp, *shm, *seat, *pointer, *keyboard;
    void *surf, *xdg_base, *xdg_surf, *xdg_top;
    uint32_t seat_ver, xdg_ver, last_serial;
    int configured, pending_w, pending_h;
    int mx, my, ctrl_down;
    double last_hdr_click_ms;

    void *bufs[2];
    uint32_t *shm_px[2];
    size_t shm_sz[2];
    int buf_busy[2], buf_w, buf_h, cur_buf;
} WlCtx;

static WlCtx g_wl;

/* Minimal frozen xdg-shell protocol interface tables */
static const WlInterface *xdg_null_types[] = {NULL, NULL, NULL, NULL};
static WlInterface xdg_positioner_iface, xdg_surface_iface, xdg_toplevel_iface, xdg_popup_iface, xdg_wm_base_iface;
static const WlInterface *xdg_wm_base_req_t[] = {&xdg_positioner_iface, &xdg_surface_iface, NULL};
static const WlMessage xdg_wm_base_reqs[] = {
    {"destroy", "", xdg_null_types},
    {"create_positioner", "n", &xdg_wm_base_req_t[0]},
    {"get_xdg_surface", "no", xdg_null_types}, /* filled below */
    {"pong", "u", xdg_null_types},
};
static const WlMessage xdg_wm_base_evts[] = {{"ping", "u", xdg_null_types}};
static const WlMessage xdg_surface_reqs[] = {
    {"destroy", "", xdg_null_types},
    {"get_toplevel", "n", xdg_null_types},
    {"get_popup", "n?oo", xdg_null_types},
    {"set_window_geometry", "iiii", xdg_null_types},
    {"ack_configure", "u", xdg_null_types},
};
static const WlMessage xdg_surface_evts[] = {{"configure", "u", xdg_null_types}};
static const WlMessage xdg_toplevel_reqs[] = {
    {"destroy", "", xdg_null_types}, {"set_parent", "?o", xdg_null_types},
    {"set_title", "s", xdg_null_types}, {"set_app_id", "s", xdg_null_types},
    {"show_window_menu", "ouii", xdg_null_types}, {"move", "ou", xdg_null_types},
    {"resize", "ouu", xdg_null_types}, {"set_max_size", "ii", xdg_null_types},
    {"set_min_size", "ii", xdg_null_types}, {"set_maximized", "", xdg_null_types},
    {"unset_maximized", "", xdg_null_types}, {"set_fullscreen", "?o", xdg_null_types},
    {"unset_fullscreen", "", xdg_null_types}, {"set_minimized", "", xdg_null_types},
};
static const WlMessage xdg_toplevel_evts[] = {
    {"configure", "iia", xdg_null_types},
    {"close", "", xdg_null_types},
    {"configure_bounds", "4ii", xdg_null_types},
    {"wm_capabilities", "5a", xdg_null_types},
};
static const WlInterface *xdg_get_surf_t[2];
static const WlInterface *xdg_get_top_t[1];
static WlMessage xdg_wm_base_reqs_init[4];
static WlMessage xdg_surface_reqs_init[5];

static void init_xdg_ifaces(void) {
    memcpy(xdg_wm_base_reqs_init, xdg_wm_base_reqs, sizeof(xdg_wm_base_reqs));
    memcpy(xdg_surface_reqs_init, xdg_surface_reqs, sizeof(xdg_surface_reqs));
    xdg_positioner_iface = (WlInterface){"xdg_positioner", 2, 0, NULL, 0, NULL};
    xdg_popup_iface      = (WlInterface){"xdg_popup", 2, 0, NULL, 0, NULL};
    xdg_get_surf_t[0]    = &xdg_surface_iface;
    xdg_get_surf_t[1]    = g_wl.i_surface;
    xdg_wm_base_reqs_init[2].types = xdg_get_surf_t;
    xdg_get_top_t[0]     = &xdg_toplevel_iface;
    xdg_surface_reqs_init[1].types = xdg_get_top_t;

    xdg_wm_base_iface  = (WlInterface){"xdg_wm_base", 2, 4, xdg_wm_base_reqs_init, 1, xdg_wm_base_evts};
    xdg_surface_iface  = (WlInterface){"xdg_surface", 2, 5, xdg_surface_reqs_init, 1, xdg_surface_evts};
    xdg_toplevel_iface = (WlInterface){"xdg_toplevel", 2, 14, xdg_toplevel_reqs, 4, xdg_toplevel_evts};
}

static void wl_on_ping(void *d, void *b, uint32_t s) { (void)d; g_wl.wl_proxy_marshal(b, 3, s); }
static void wl_on_shm_fmt(void *d, void *shm, uint32_t fmt) { (void)d; (void)shm; (void)fmt; }
static void wl_on_buf_release(void *d, void *buf) {
    (void)buf;
    int idx = (int)(intptr_t)d;
    if (idx >= 0 && idx < 2) g_wl.buf_busy[idx] = 0;
}
static const void *wl_buf_cbs[1] = {(const void *)wl_on_buf_release};

static void wl_on_ptr_enter(void *d, void *p, uint32_t ser, void *s, int32_t sx, int32_t sy) {
    (void)d; (void)p; (void)s;
    g_wl.last_serial = ser;
    g_wl.mx = sx >> 8; g_wl.my = sy >> 8;
    int lmx = phys_to_log(g_wl.mx), lmy = phys_to_log(g_wl.my);
    g_mouse_x = lmx; g_mouse_y = lmy;
    g_hover_idx = find_hit_at(lmx, lmy);
    g_need_redraw = 1;
}
static void wl_on_ptr_leave(void *d, void *p, uint32_t ser, void *s) {
    (void)d; (void)p; (void)ser; (void)s;
    g_hover_idx = -1; g_mouse_x = -1; g_mouse_y = -1;
    g_need_redraw = 1;
}
static void wl_on_ptr_motion(void *d, void *p, uint32_t t, int32_t sx, int32_t sy) {
    (void)d; (void)p; (void)t;
    g_wl.mx = sx >> 8; g_wl.my = sy >> 8;
    int lmx = phys_to_log(g_wl.mx), lmy = phys_to_log(g_wl.my);
    g_mouse_x = lmx; g_mouse_y = lmy;
    if (g_scrub_act == ACT_SEEK_PITCH_PLOT || g_scrub_act == ACT_SEEK_TRANSPORT) {
        if (abs(lmx - g_scrub_start_mx) >= 2) g_scrub_dragged = 1;
        if (g_scrub_dragged) seek_from_mouse_x(g_scrub_act, lmx, 1);
    }
    int nh = find_hit_at(lmx, lmy);
    int over_chart = (g_mode == MODE_RESULT && (g_tab == TAB_OVERVIEW || g_tab == TAB_PITCH || g_tab == TAB_FORMANTS ||
                      (lmy >= g_header_h + 135 && lmy <= g_header_h + 228)));
    if (nh != g_hover_idx || over_chart) { g_hover_idx = nh; g_need_redraw = 1; }
}
static void wl_on_ptr_button(void *d, void *p, uint32_t ser, uint32_t t, uint32_t btn, uint32_t st) {
    (void)d; (void)p; (void)t;
    g_wl.last_serial = ser;
    if (btn != 272 /* BTN_LEFT */) return;
    int lmx = phys_to_log(g_wl.mx), lmy = phys_to_log(g_wl.my);
    if (st == 1) {
        int z = hit_resize_zone(g_wl.mx, g_wl.my);
        if (z > 0 && g_wl.seat) {
            static const uint32_t e_map[9] = {0, 5, 1, 9, 8, 10, 2, 6, 4};
            g_wl.wl_proxy_marshal(g_wl.xdg_top, 6 /* resize */, g_wl.seat, ser, e_map[z]);
            return;
        }
        int hidx = find_hit_at(lmx, lmy);
        if (!vga_modal_active() && lmy >= 0 && lmy < g_header_h && (hidx < 0 || !g_hits[hidx].in_header)) {
            double now = linux_now_ms();
            if (now - g_wl.last_hdr_click_ms < 350.0) {
                g_wl.last_hdr_click_ms = 0.0;
                if (g_wops.win_toggle_max) g_wops.win_toggle_max();
            } else if (g_wl.seat) {
                g_wl.last_hdr_click_ms = now;
                g_wl.wl_proxy_marshal(g_wl.xdg_top, 5 /* move */, g_wl.seat, ser);
            }
            return;
        }
        if (hidx >= 0 && hidx < g_n_hits &&
            (g_hits[hidx].act == ACT_SEEK_PITCH_PLOT || g_hits[hidx].act == ACT_SEEK_TRANSPORT)) {
            g_scrub_act = g_hits[hidx].act;
            g_scrub_start_mx = lmx;
            g_scrub_dragged = 0;
            g_down_idx = -1;
            close_linux_popovers();
            seek_from_mouse_x(g_scrub_act, lmx, 0);
            return;
        }
        g_down_idx = hidx;
        g_need_redraw = 1;
    } else {
        if (g_scrub_act != 0) {
            int sa = g_scrub_act;
            int was_drag = g_scrub_dragged;
            g_scrub_act = 0;
            g_scrub_dragged = 0;
            if (was_drag) seek_from_mouse_x(sa, lmx, 0);
            return;
        }
        int up = find_hit_at(lmx, lmy);
        int dn = g_down_idx;
        g_down_idx = -1;
        g_need_redraw = 1;
        if (dn >= 0 && up == dn && dn < g_n_hits) trigger_hit_action(g_hits[dn].act, g_hits[dn].param);
    }
}
static void wl_on_ptr_axis(void *d, void *p, uint32_t t, uint32_t axis, int32_t val) {
    (void)d; (void)p; (void)t;
    if (axis == 0) handle_scroll_delta((double)val / 2560.0);
}
static void wl_noop_v(void) {}
static const void *wl_ptr_cbs[9] = {
    (const void *)wl_on_ptr_enter, (const void *)wl_on_ptr_leave, (const void *)wl_on_ptr_motion,
    (const void *)wl_on_ptr_button, (const void *)wl_on_ptr_axis, (const void *)wl_noop_v,
    (const void *)wl_noop_v, (const void *)wl_noop_v, (const void *)wl_noop_v
};

static void wl_on_kbd_key(void *d, void *k, uint32_t ser, uint32_t t, uint32_t key, uint32_t st) {
    (void)d; (void)k; (void)ser; (void)t;
    if (st != 1) return;
    if (key == 1 /* KEY_ESC */) handle_key_press(0xFF1BU, 0);
    else if (key == 57 /* KEY_SPACE */) handle_key_press(0x0020U, 0);
    else if (key == 24 /* KEY_O */ && g_wl.ctrl_down) handle_key_press('o', 1);
    else if ((key == 38 /* KEY_L */ || key == 19 /* KEY_R */) && g_wl.ctrl_down) handle_key_press('l', 1);
    else if (key == 18 /* KEY_E */ && g_wl.ctrl_down) handle_key_press('e', 1);
    else if (key == 46 /* KEY_C */ && g_wl.ctrl_down) handle_key_press('c', 1);
    else if (key == 59 /* KEY_F1 */) handle_key_press(0xFFBEU, 0);
    else if ((key == 13 /* KEY_EQUAL */ || key == 78 /* KEY_KPPLUS */) && g_wl.ctrl_down) handle_key_press('+', 1);
    else if ((key == 12 /* KEY_MINUS */ || key == 74 /* KEY_KPMINUS */) && g_wl.ctrl_down) handle_key_press('-', 1);
    else if ((key == 11 /* KEY_0 */ || key == 82 /* KEY_KP0 */) && g_wl.ctrl_down) handle_key_press('0', 1);
    else if (key >= 2 && key <= 6 && !g_wl.ctrl_down) handle_key_press((uint32_t)('1' + (key - 2)), 0);
    else if (key == 79 && !g_wl.ctrl_down) handle_key_press('1', 0);
    else if (key == 80 && !g_wl.ctrl_down) handle_key_press('2', 0);
    else if (key == 81 && !g_wl.ctrl_down) handle_key_press('3', 0);
    else if (key == 75 && !g_wl.ctrl_down) handle_key_press('4', 0);
    else if (key == 76 && !g_wl.ctrl_down) handle_key_press('5', 0);
    else if (key == 26 /* KEY_LEFTBRACE */  && !g_wl.ctrl_down) handle_key_press('[', 0);
    else if (key == 27 /* KEY_RIGHTBRACE */ && !g_wl.ctrl_down) handle_key_press(']', 0);
    else if (key == 105 /* KEY_LEFT */)     handle_key_press(0xFF51U, g_wl.ctrl_down);
    else if (key == 106 /* KEY_RIGHT */)    handle_key_press(0xFF53U, g_wl.ctrl_down);
    else if (key == 104 /* KEY_PAGEUP */)   handle_key_press(0xFF55U, 0);
    else if (key == 109 /* KEY_PAGEDOWN */) handle_key_press(0xFF56U, 0);
    else if (key == 102 /* KEY_HOME */)     handle_key_press(0xFF50U, 0);
    else if (key == 107 /* KEY_END */)      handle_key_press(0xFF57U, 0);
    else if (key == 103 /* KEY_UP */)       handle_key_press(0xFF52U, 0);
    else if (key == 108 /* KEY_DOWN */)     handle_key_press(0xFF54U, 0);
    else if (key == 28  /* KEY_ENTER */ || key == 96 /* KEY_KPENTER */) handle_key_press(0xFF0DU, 0);
}
static void wl_on_kbd_mods(void *d, void *k, uint32_t ser, uint32_t dep, uint32_t lat, uint32_t lck, uint32_t grp) {
    (void)d; (void)k; (void)ser; (void)lat; (void)lck; (void)grp;
    g_wl.ctrl_down = (dep & 4U) != 0;
}
static const void *wl_kbd_cbs[6] = {
    (const void *)wl_noop_v, (const void *)wl_noop_v, (const void *)wl_noop_v,
    (const void *)wl_on_kbd_key, (const void *)wl_on_kbd_mods, (const void *)wl_noop_v
};

static void wl_on_seat_caps(void *d, void *seat, uint32_t caps) {
    (void)d;
    if ((caps & 1U) && !g_wl.pointer) {
        g_wl.pointer = g_wl.wl_proxy_marshal_constructor(seat, 0, g_wl.i_pointer, NULL);
        if (g_wl.pointer) g_wl.wl_proxy_add_listener(g_wl.pointer, (void (**)(void))wl_ptr_cbs, NULL);
    }
    if ((caps & 2U) && !g_wl.keyboard) {
        g_wl.keyboard = g_wl.wl_proxy_marshal_constructor(seat, 1, g_wl.i_keyboard, NULL);
        if (g_wl.keyboard) g_wl.wl_proxy_add_listener(g_wl.keyboard, (void (**)(void))wl_kbd_cbs, NULL);
    }
}
static const void *wl_seat_cbs[2] = {(const void *)wl_on_seat_caps, (const void *)wl_noop_v};
static const void *wl_shm_cbs[1]  = {(const void *)wl_on_shm_fmt};
static const void *wl_xdg_wm_cbs[1] = {(const void *)wl_on_ping};

static void wl_on_top_cfg(void *d, void *top, int32_t w, int32_t h, WlArray *states) {
    (void)d; (void)top; (void)states;
    if (w > 0 && h > 0) { g_wl.pending_w = w; g_wl.pending_h = h; }
}
static void wl_on_top_close(void *d, void *top) { (void)d; (void)top; g_running = 0; }
static const void *wl_top_cbs[4] = {(const void *)wl_on_top_cfg, (const void *)wl_on_top_close, (const void *)wl_noop_v, (const void *)wl_noop_v};

static void wl_on_surf_cfg(void *d, void *xs, uint32_t ser) {
    (void)d;
    g_wl.wl_proxy_marshal(xs, 4 /* ack_configure */, ser);
    if (g_wl.pending_w > 0 && g_wl.pending_h > 0 &&
        (g_wl.pending_w != g_client_w || g_wl.pending_h != g_client_h)) {
        g_client_w = g_wl.pending_w; g_client_h = g_wl.pending_h;
        g_wl.pending_w = g_wl.pending_h = 0;
        g_need_redraw = 1;
    } else {
        g_wl.pending_w = g_wl.pending_h = 0;
    }
    g_wl.configured = 1;
    g_need_redraw = 1;
}
static const void *wl_xs_cbs[1] = {(const void *)wl_on_surf_cfg};

static void wl_on_global(void *d, void *reg, uint32_t name, const char *iface, uint32_t ver) {
    (void)d;
    if (strcmp(iface, "wl_compositor") == 0 && !g_wl.comp) {
        uint32_t v = ver < 4 ? ver : 4;
        g_wl.comp = g_wl.wl_proxy_marshal_constructor_versioned(reg, 0, g_wl.i_compositor, v, name, iface, v, NULL);
    } else if (strcmp(iface, "wl_shm") == 0 && !g_wl.shm) {
        g_wl.shm = g_wl.wl_proxy_marshal_constructor_versioned(reg, 0, g_wl.i_shm, 1, name, iface, 1, NULL);
        if (g_wl.shm) g_wl.wl_proxy_add_listener(g_wl.shm, (void (**)(void))wl_shm_cbs, NULL);
    } else if (strcmp(iface, "wl_seat") == 0 && !g_wl.seat) {
        uint32_t v = ver < 5 ? ver : 5;
        g_wl.seat = g_wl.wl_proxy_marshal_constructor_versioned(reg, 0, g_wl.i_seat, v, name, iface, v, NULL);
        if (g_wl.seat) g_wl.wl_proxy_add_listener(g_wl.seat, (void (**)(void))wl_seat_cbs, NULL);
    } else if (strcmp(iface, "xdg_wm_base") == 0 && !g_wl.xdg_base) {
        uint32_t v = ver < 2 ? ver : 2;
        g_wl.xdg_base = g_wl.wl_proxy_marshal_constructor_versioned(reg, 0, &xdg_wm_base_iface, v, name, iface, v, NULL);
        if (g_wl.xdg_base) g_wl.wl_proxy_add_listener(g_wl.xdg_base, (void (**)(void))wl_xdg_wm_cbs, NULL);
    }
}
static const void *wl_reg_cbs[2] = {(const void *)wl_on_global, (const void *)wl_noop_v};

static int wl_alloc_shm_slot(int slot, int W, int H) {
    size_t sz = (size_t)W * (size_t)H * 4U;
    if (g_wl.bufs[slot]) { g_wl.wl_proxy_destroy(g_wl.bufs[slot]); g_wl.bufs[slot] = NULL; }
    if (g_wl.shm_px[slot]) { munmap(g_wl.shm_px[slot], g_wl.shm_sz[slot]); g_wl.shm_px[slot] = NULL; }

    static uint32_t seq = 0;
    char tmpl[256];
    const char *rt = getenv("XDG_RUNTIME_DIR");
    if (rt && rt[0]) snprintf(tmpl, sizeof(tmpl), "%s/.vga-shm-%d-%u", rt, (int)getpid(), ++seq);
    else snprintf(tmpl, sizeof(tmpl), "/tmp/.vga-shm-%d-%u", (int)getpid(), ++seq);

    int fd = open(tmpl, O_RDWR | O_CREAT | O_EXCL, 0600);
    if (fd < 0) return 0;
    unlink(tmpl);
    if (ftruncate(fd, (off_t)sz) != 0) { close(fd); return 0; }
    void *m = mmap(NULL, sz, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (m == MAP_FAILED) { close(fd); return 0; }

    void *pool = g_wl.wl_proxy_marshal_constructor(g_wl.shm, 0 /* create_pool */, g_wl.i_shm_pool, NULL, fd, (int32_t)sz);
    close(fd);
    if (!pool) { munmap(m, sz); return 0; }
    void *buf = g_wl.wl_proxy_marshal_constructor(pool, 0 /* create_buffer */, g_wl.i_buffer, NULL, 0, W, H, W * 4, 1 /* XRGB8888 */);
    g_wl.wl_proxy_marshal(pool, 1 /* destroy */);
    g_wl.wl_proxy_destroy(pool);
    if (!buf) { munmap(m, sz); return 0; }

    g_wl.wl_proxy_add_listener(buf, (void (**)(void))wl_buf_cbs, (void *)(intptr_t)slot);
    g_wl.bufs[slot] = buf;
    g_wl.shm_px[slot] = (uint32_t *)m;
    g_wl.shm_sz[slot] = sz;
    g_wl.buf_busy[slot] = 0;
    return 1;
}

static void wl_present(void) {
    if (!g_wl.configured) return;
    g_need_redraw = 0;
    paint_frame_to_buf(g_client_w, g_client_h);
    if (!g_px || !g_mem_w || !g_mem_h) return;

    if (g_wl.buf_w != g_mem_w || g_wl.buf_h != g_mem_h) {
        if (!wl_alloc_shm_slot(0, g_mem_w, g_mem_h) || !wl_alloc_shm_slot(1, g_mem_w, g_mem_h)) return;
        g_wl.buf_w = g_mem_w; g_wl.buf_h = g_mem_h;
    }
    int slot = g_wl.buf_busy[0] ? (g_wl.buf_busy[1] ? 0 : 1) : 0;
    if (!g_wl.bufs[slot] || !g_wl.shm_px[slot]) return;
    memcpy(g_wl.shm_px[slot], g_px, (size_t)g_mem_w * (size_t)g_mem_h * 4U);
    g_wl.buf_busy[slot] = 1;

    g_wl.wl_proxy_marshal(g_wl.surf, 1 /* attach */, g_wl.bufs[slot], 0, 0);
    g_wl.wl_proxy_marshal(g_wl.surf, 2 /* damage */, 0, 0, g_mem_w, g_mem_h);
    g_wl.wl_proxy_marshal(g_wl.surf, 6 /* commit */);
    g_wl.wl_display_flush(g_wl.dpy);
}

static void wl_minimize(void) {
    if (g_wl.xdg_top) g_wl.wl_proxy_marshal(g_wl.xdg_top, 13 /* set_minimized */);
}
static void wl_toggle_max(void) {
    if (!g_wl.xdg_top) return;
    if (g_is_maximized) g_wl.wl_proxy_marshal(g_wl.xdg_top, 10 /* unset_maximized */);
    else g_wl.wl_proxy_marshal(g_wl.xdg_top, 9 /* set_maximized */);
    g_is_maximized = !g_is_maximized;
}
static void wl_close(void) { g_running = 0; }

static int run_wayland_gui(const char *initial_audio, int self_test, const char *dump_dir) {
    static const char *const libs[] = {"libwayland-client.so.0", "libwayland-client.so"};
    g_wl.h = try_dlopen_list(libs, 2);
    if (!g_wl.h) return -1;

    #define WSYM(s) *(void **)(&g_wl.s) = dlsym(g_wl.h, #s)
    WSYM(wl_display_connect); WSYM(wl_display_disconnect); WSYM(wl_display_get_fd);
    WSYM(wl_display_flush); WSYM(wl_display_roundtrip); WSYM(wl_display_dispatch);
    WSYM(wl_display_dispatch_pending); WSYM(wl_display_prepare_read);
    WSYM(wl_display_read_events); WSYM(wl_display_cancel_read);
    WSYM(wl_proxy_marshal); WSYM(wl_proxy_marshal_constructor);
    WSYM(wl_proxy_marshal_constructor_versioned); WSYM(wl_proxy_add_listener);
    WSYM(wl_proxy_destroy);
    g_wl.i_registry   = (const WlInterface *)dlsym(g_wl.h, "wl_registry_interface");
    g_wl.i_compositor = (const WlInterface *)dlsym(g_wl.h, "wl_compositor_interface");
    g_wl.i_surface    = (const WlInterface *)dlsym(g_wl.h, "wl_surface_interface");
    g_wl.i_shm        = (const WlInterface *)dlsym(g_wl.h, "wl_shm_interface");
    g_wl.i_shm_pool   = (const WlInterface *)dlsym(g_wl.h, "wl_shm_pool_interface");
    g_wl.i_buffer     = (const WlInterface *)dlsym(g_wl.h, "wl_buffer_interface");
    g_wl.i_seat       = (const WlInterface *)dlsym(g_wl.h, "wl_seat_interface");
    g_wl.i_pointer    = (const WlInterface *)dlsym(g_wl.h, "wl_pointer_interface");
    g_wl.i_keyboard   = (const WlInterface *)dlsym(g_wl.h, "wl_keyboard_interface");
    #undef WSYM

    if (!g_wl.wl_display_connect || !g_wl.wl_proxy_marshal_constructor_versioned ||
        !g_wl.i_compositor || !g_wl.i_surface || !g_wl.i_shm) return -1;

    init_xdg_ifaces();
    g_wl.dpy = g_wl.wl_display_connect(NULL);
    if (!g_wl.dpy) return -1;

    g_wl.reg = g_wl.wl_proxy_marshal_constructor(g_wl.dpy, 1 /* get_registry */, g_wl.i_registry, NULL);
    g_wl.wl_proxy_add_listener(g_wl.reg, (void (**)(void))wl_reg_cbs, NULL);
    g_wl.wl_display_roundtrip(g_wl.dpy);
    if (!g_wl.comp || !g_wl.shm || !g_wl.xdg_base) {
        g_wl.wl_display_disconnect(g_wl.dpy);
        return -1;
    }
    g_wl.wl_display_roundtrip(g_wl.dpy);

    g_wops.win_minimize   = wl_minimize;
    g_wops.win_toggle_max = wl_toggle_max;
    g_wops.win_close      = wl_close;

    g_wl.surf = g_wl.wl_proxy_marshal_constructor(g_wl.comp, 0 /* create_surface */, g_wl.i_surface, NULL);
    g_wl.xdg_surf = g_wl.wl_proxy_marshal_constructor(g_wl.xdg_base, 2 /* get_xdg_surface */, &xdg_surface_iface, NULL, g_wl.surf);
    g_wl.wl_proxy_add_listener(g_wl.xdg_surf, (void (**)(void))wl_xs_cbs, NULL);
    g_wl.xdg_top = g_wl.wl_proxy_marshal_constructor(g_wl.xdg_surf, 1 /* get_toplevel */, &xdg_toplevel_iface, NULL);
    g_wl.wl_proxy_add_listener(g_wl.xdg_top, (void (**)(void))wl_top_cbs, NULL);

    g_wl.wl_proxy_marshal(g_wl.xdg_top, 2 /* set_title */, "Voice Gender & Acoustic Analyzer");
    g_wl.wl_proxy_marshal(g_wl.xdg_top, 3 /* set_app_id */, "VoiceGenderAnalyzer");
    g_wl.wl_proxy_marshal(g_wl.xdg_top, 8 /* set_min_size */, 980, 660);
    g_wl.wl_proxy_marshal(g_wl.surf, 6 /* commit */);
    g_wl.wl_display_flush(g_wl.dpy);

    while (g_running && !g_wl.configured) {
        if (g_wl.wl_display_dispatch(g_wl.dpy) < 0) break;
    }
    wl_present();

    if (initial_audio && initial_audio[0]) launch_async_file_analysis(initial_audio);
    if (self_test) {
        double t0 = linux_now_ms();
        while (linux_now_ms() - t0 < (initial_audio ? 5000.0 : 400.0)) {
            g_wl.wl_display_dispatch_pending(g_wl.dpy);
            if (!g_analyzing && (!initial_audio || g_has_result)) break;
            usleep(10000);
        }
        g_anim_result_t = 1.0;
        wl_present();
        run_self_test_snapshots(dump_dir, wl_present);
        g_running = 0;
    }

    int wfd = g_wl.wl_display_get_fd(g_wl.dpy);
    double last_a = linux_now_ms(), last_l = linux_now_ms();
    while (g_running) {
        while (g_wl.wl_display_prepare_read(g_wl.dpy) != 0) {
            if (g_wl.wl_display_dispatch_pending(g_wl.dpy) < 0) { g_running = 0; break; }
        }
        if (!g_running) break;
        g_wl.wl_display_flush(g_wl.dpy);

        struct pollfd pfd = {wfd, POLLIN, 0};
        if (poll(&pfd, 1, 16) > 0 && (pfd.revents & POLLIN)) {
            if (g_wl.wl_display_read_events(g_wl.dpy) == 0) g_wl.wl_display_dispatch_pending(g_wl.dpy);
        } else {
            g_wl.wl_display_cancel_read(g_wl.dpy);
        }
        tick_periodic(&last_a, &last_l);
        if (g_need_redraw) wl_present();
    }

    stop_linux_capture();
    stop_audio_playback();
    join_finished_analyze_thread();
    for (int i = 0; i < 2; ++i) {
        if (g_wl.bufs[i]) g_wl.wl_proxy_destroy(g_wl.bufs[i]);
        if (g_wl.shm_px[i]) munmap(g_wl.shm_px[i], g_wl.shm_sz[i]);
    }
    if (g_wl.xdg_top)  g_wl.wl_proxy_destroy(g_wl.xdg_top);
    if (g_wl.xdg_surf) g_wl.wl_proxy_destroy(g_wl.xdg_surf);
    if (g_wl.surf)     g_wl.wl_proxy_destroy(g_wl.surf);
    if (g_wl.dpy)      g_wl.wl_display_disconnect(g_wl.dpy);
    return 0;
}

void write_ppm_snapshot(const char *dir, const char *name) {
    if (!g_px || g_mem_w <= 0 || g_mem_h <= 0) return;
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", dir, name);
    char hdr[64];
    int hlen = snprintf(hdr, sizeof(hdr), "P6\n%d %d\n255\n", g_mem_w, g_mem_h);
    if (hlen <= 0) return;
    size_t pix_bytes = (size_t)g_mem_w * (size_t)g_mem_h * 3U;
    uint8_t *buf = (uint8_t *)malloc((size_t)hlen + pix_bytes);
    if (!buf) return;
    memcpy(buf, hdr, (size_t)hlen);
    uint8_t *dst = buf + hlen;
    size_t np = (size_t)g_mem_w * (size_t)g_mem_h;
    for (size_t i = 0; i < np; ++i) {
        uint32_t c = g_px[i];
        dst[i * 3U + 0U] = (uint8_t)((c >> 16) & 0xFFU);
        dst[i * 3U + 1U] = (uint8_t)((c >> 8) & 0xFFU);
        dst[i * 3U + 2U] = (uint8_t)(c & 0xFFU);
    }
    linux_write_file_bytes(path, buf, (size_t)hlen + pix_bytes);
    free(buf);
}

/* -------------------------------------------------------------------------
   CLI Engine & Program Entry Point
   ------------------------------------------------------------------------- */
static int cli_analyze_file(const char *path) {
    double t0 = linux_now_ms();
    char err[256] = "";
    VgaAudioData audio;
    memset(&audio, 0, sizeof(audio));

    size_t sz = 0;
    uint8_t *buf = linux_read_file_alloc(path, &sz);
    int ok = 0;
    if (buf) {
        ok = vga_decode_memory_file(buf, sz, linux_basename(path), &audio, err, sizeof(err));
        free(buf);
    }
    if (!ok) {
        if (!linux_decode_with_optional_ffmpeg(path, &audio, err, sizeof(err))) {
            fprintf(stderr, "Error: %s\n", err[0] ? err : "Could not read audio file.");
            return 1;
        }
    }
    VgaResult r;
    if (!vga_analyze_audio(&audio, linux_basename(path), path, g_gate, &r, err, sizeof(err))) {
        vga_free_audio_data(&audio);
        fprintf(stderr, "Analysis failed: %s\n", err);
        return 1;
    }
    double el = linux_now_ms() - t0;
    vga_free_audio_data(&audio);
    vga_free_result(&g_res);
    g_res = r;
    g_last_proc_ms = el;
    return 0;
}

static void print_usage(const char *prog) {
    printf("Voice Gender & Acoustic Analyzer %s (Author: N3K0CH1) - Native Linux Edition\n\n", VGA_APP_VERSION);
    printf("Usage:\n");
    printf("  %s [audio_file]                  Launch native Adwaita desktop GUI\n", prog);
    printf("  %s --cli <audio_file> [options]  Run CLI analysis and print Markdown\n", prog);
    printf("  %s --json <audio_file> [options] Run CLI analysis and print JSON\n\n", prog);
    printf("Options:\n");
    printf("  --lang <code>        en, de, es, fr, it, pt, nl, pl, ru, ja, zh, ko, tr, uk, sv, id\n");
    printf("  --expl <mode>        beginner (default), combined, expert\n");
    printf("  --scale <pct>        100, 115, 125, 150, 175\n");
    printf("  --identity <id>      female, male, nonbinary\n");
    printf("  --noise-gate <mult>  0.70 (quiet), 1.00 (normal), 1.45 (noisy)\n");
    printf("  --wayland            Prefer Pure Wayland backend\n");
    printf("  --self-test-gui      Verify native GUI rendering & exit\n");
    printf("  --dump-screenshots <dir> Save rendered verification frames (with --self-test-gui)\n");
    printf("  --version, --help    Show version / help\n");
}

int main(int argc, char **argv) {
    int cli_mode = 0, json_mode = 0, include_arrays = 0, self_test = 0, prefer_wl = 0;
    const char *input_path = NULL, *dump_dir = NULL;

    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--self-test-gui") == 0) self_test = 1;
    }
    if (!self_test) load_linux_settings();
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--cli") == 0) cli_mode = 1;
        else if (strcmp(argv[i], "--json") == 0) json_mode = 1;
        else if (strcmp(argv[i], "--arrays") == 0) include_arrays = 1;
        else if (strcmp(argv[i], "--self-test-gui") == 0) self_test = 1;
        else if (strcmp(argv[i], "--wayland") == 0) prefer_wl = 1;
        else if (strcmp(argv[i], "--dump-screenshots") == 0 && i + 1 < argc) dump_dir = argv[++i];
        else if (strcmp(argv[i], "--lang") == 0 && i + 1 < argc) {
            int li_arg = vga_lang_idx(argv[++i]);
            snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[li_arg]);
        }
        else if (strcmp(argv[i], "--expl") == 0 && i + 1 < argc) {
            const char *ev = argv[++i];
            if (strcmp(ev, "beginner") == 0 || strcmp(ev, "combined") == 0 || strcmp(ev, "expert") == 0) {
                snprintf(g_expl, sizeof(g_expl), "%s", ev);
            }
        }
        else if (strcmp(argv[i], "--scale") == 0 && i + 1 < argc) g_ui_scale_pct = normalize_scale_pct(atoi(argv[++i]));
        else if (strcmp(argv[i], "--identity") == 0 && i + 1 < argc) {
            const char *iv = argv[++i];
            if (strcmp(iv, "female") == 0 || strcmp(iv, "male") == 0 || strcmp(iv, "nonbinary") == 0) {
                snprintf(g_identity, sizeof(g_identity), "%s", iv);
                g_identity_confirmed = 1;
            } else {
                fprintf(stderr, "Error: Invalid --identity '%s' (expected female, male, or nonbinary).\n", iv);
                return 1;
            }
        }
        else if (strcmp(argv[i], "--noise-gate") == 0 && i + 1 < argc) {
            g_gate = atof(argv[++i]);
            if (g_gate <= 0.1) g_gate = 1.0;
            g_gate_idx = (g_gate < 0.85) ? 0 : ((g_gate > 1.22) ? 2 : 1);
        }
        else if (strcmp(argv[i], "--version") == 0 || strcmp(argv[i], "-v") == 0) {
            printf("Voice Gender & Acoustic Analyzer %s (Author: N3K0CH1) [Native Linux x86_64]\n", VGA_APP_VERSION);
            return 0;
        } else if (strcmp(argv[i], "--help") == 0 || strcmp(argv[i], "-h") == 0) {
            print_usage(argv[0]);
            return 0;
        } else if (argv[i][0] != '-') {
            input_path = argv[i];
        }
    }

    if (cli_mode || json_mode) {
        if (!input_path) {
            fprintf(stderr, "Error: Please provide an audio file path.\n");
            return 1;
        }
        if (cli_analyze_file(input_path) != 0) return 1;
        char dstr[32] = "";
        if (!json_mode) linux_capture_local_datetime(dstr, sizeof(dstr), NULL, 0);
        char *out = json_mode
            ? vga_format_json(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, include_arrays)
            : vga_format_markdown_dated(&g_res, g_lang, g_expl, g_last_proc_ms, dstr);
        if (out) { printf("%s\n", out); free(out); }
        if (!json_mode && g_identity[0]) {
            VgaCoachItem *items = (VgaCoachItem *)calloc(6, sizeof(VgaCoachItem));
            int nc = items ? vga_build_coaching(&g_res, g_identity, g_lang, items, 6) : 0;
            if (nc > 0) {
                int li = vga_lang_idx(g_lang);
                printf("## %s (%s)\n", vga_ui(li, U_TAB_COACHING), g_identity);
                for (int ci = 0; ci < nc; ++ci) {
                    printf("\n### [%s] %s\n", items[ci].priority, items[ci].title);
                    if (items[ci].current_vs_target[0]) printf("- %s\n", items[ci].current_vs_target);
                    if (items[ci].what_to_do[0]) printf("- %s\n", items[ci].what_to_do);
                    if (items[ci].exercise_steps[0]) printf("- **%s:** %s\n", items[ci].exercise_title, items[ci].exercise_steps);
                }
            }
            free(items);
        }
        vga_free_result(&g_res);
        return 0;
    }

    enumerate_linux_audio_devices();
    if (!g_identity_confirmed && !self_test) {
        g_show_onboarding = 1;
    }

    int rc = -1;
    if (prefer_wl || !getenv("DISPLAY") || !getenv("DISPLAY")[0]) {
        rc = run_wayland_gui(input_path, self_test, dump_dir);
        if (rc != 0 && getenv("DISPLAY") && getenv("DISPLAY")[0]) {
            g_running = 1;
            rc = run_x11_gui(input_path, self_test, dump_dir);
        }
    } else {
        rc = run_x11_gui(input_path, self_test, dump_dir);
        if (rc != 0 && getenv("WAYLAND_DISPLAY") && getenv("WAYLAND_DISPLAY")[0]) {
            g_running = 1;
            rc = run_wayland_gui(input_path, self_test, dump_dir);
        }
    }
    if (rc != 0) {
        fprintf(stderr, "Voice Gender & Acoustic Analyzer: no X11 or Wayland display server available (use --cli or --json for terminal mode).\n");
        return 1;
    }

    free(g_px);
    free(g_clip_text);
    free(g_fdlg.pending_export);
    free(g_live_pcm);
    vga_free_audio_data(&g_cached_audio);
    vga_session_free_all();
    free(g_play_pcm_raw);
    free(g_play_pcm_boost);
    vga_free_result(&g_res);
    invalidate_md_cache();
    free(g_sc);
    return 0;
}
