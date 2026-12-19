#ifndef VGA_LINUX_TEXT_PANGO_H
#define VGA_LINUX_TEXT_PANGO_H

#include "linux_os.h"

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

static const double VGA_LINUX_FONT_PX[VGA_NUM_FONTS]     = {30.0, 21.0, 18.0, 15.0, 13.0, 12.2, 12.2, 10.6};
static const int    VGA_LINUX_FONT_WEIGHT[VGA_NUM_FONTS] = { 700,  700,  600,  700,  700,  600,  400,  600};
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
        !g_pc.cairo_destroy || !g_pc.cairo_surface_destroy ||
        !g_pc.cairo_surface_flush || !g_pc.cairo_surface_mark_dirty ||
        !g_pc.cairo_save || !g_pc.cairo_restore ||
        !g_pc.cairo_rectangle || !g_pc.cairo_clip ||
        !g_pc.cairo_set_source_rgb || !g_pc.cairo_move_to ||
        !g_pc.pango_cairo_create_layout || !g_pc.pango_cairo_show_layout ||
        !g_pc.pango_font_description_new || !g_pc.pango_font_description_free ||
        !g_pc.pango_font_description_set_family || !g_pc.pango_font_description_set_weight ||
        !g_pc.pango_font_description_set_absolute_size ||
        !g_pc.pango_layout_set_font_description || !g_pc.pango_layout_set_text ||
        !g_pc.pango_layout_set_width || !g_pc.pango_layout_set_wrap ||
        !g_pc.pango_layout_set_alignment || !g_pc.pango_layout_set_ellipsize ||
        !g_pc.pango_layout_get_pixel_size || !g_pc.g_object_unref) return;

    const char *ui_fam = pango_ui_family_for_lang(g_lang);
    for (int i = 0; i < VGA_NUM_FONTS; ++i) {
        void *d = g_pc.pango_font_description_new();
        if (!d) {
            for (int k = 0; k < i; ++k) {
                g_pc.pango_font_description_free(g_pc.descs[k]);
                g_pc.descs[k] = NULL;
            }
            return;
        }
        g_pc.pango_font_description_set_family(d, ui_fam);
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
            if (lang_chg) {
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

static void destroy_pangocairo(void) {
    if (!g_pc.ready) return;
    if (g_pc.cr && g_pc.cairo_destroy) { g_pc.cairo_destroy(g_pc.cr); g_pc.cr = NULL; }
    if (g_pc.surf && g_pc.cairo_surface_destroy) { g_pc.cairo_surface_destroy(g_pc.surf); g_pc.surf = NULL; }
    if (g_pc.pango_font_description_free) {
        for (int i = 0; i < VGA_NUM_FONTS; ++i) {
            if (g_pc.descs[i]) {
                g_pc.pango_font_description_free(g_pc.descs[i]);
                g_pc.descs[i] = NULL;
            }
        }
    }
    g_pc.ready = 0;
}

#include "vga_canvas.h"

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
        double cw = (cx1 > cx0) ? (cx1 - cx0) : 0.0;
        double ch = (cy1 > cy0) ? (cy1 - cy0) : 0.0;
        g_pc.cairo_save(g_pc.cr);
        g_pc.cairo_rectangle(g_pc.cr, cx0, cy0, cw, ch);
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
    if ((c & 0xF8U) == 0xF0U &&
        (p[1] & 0xC0U) == 0x80U && (p[2] & 0xC0U) == 0x80U && (p[3] & 0xC0U) == 0x80U) {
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

#endif /* VGA_LINUX_TEXT_PANGO_H */
