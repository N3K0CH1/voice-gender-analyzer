#ifndef VGA_CANVAS_H
#define VGA_CANVAS_H

#include "vga_desktop_state.h"

/* Platform text & clip backend hooks implemented by linux_text_pango.h / win_os_gdi.h */
static inline void ensure_px_ready(void);
static inline int  vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1);
static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1);
static void gdi_text_w(VgaCtx hdc, int x, int y, const char *utf8, VgaFont fnt, uint32_t col);
static int  gdi_draw_rect_w(VgaCtx hdc, int x, int y, int w, int h, const char *utf8, VgaFont fnt, uint32_t col, uint32_t flags);
static int  gdi_measure_text_w(VgaCtx hdc, const char *utf8, VgaFont fnt);
static int  gdi_measure_wrapped_h(VgaCtx hdc, const char *utf8, int w, VgaFont fnt);

static inline uint32_t rgb(int r, int g, int b) {
    if (r < 0) r = 0; else if (r > 255) r = 255;
    if (g < 0) g = 0; else if (g > 255) g = 255;
    if (b < 0) b = 0; else if (b > 255) b = 255;
    return ((uint32_t)r) | ((uint32_t)g << 8) | ((uint32_t)b << 16);
}

static uint32_t blend_rgb(uint32_t c1, uint32_t c2, double t) {
    if (t < 0.0) t = 0.0; else if (t > 1.0) t = 1.0;
    int r1 = (int)(c1 & 0xFF), g1 = (int)((c1 >> 8) & 0xFF), b1 = (int)((c1 >> 16) & 0xFF);
    int r2 = (int)(c2 & 0xFF), g2 = (int)((c2 >> 8) & 0xFF), b2 = (int)((c2 >> 16) & 0xFF);
    return rgb((int)(r1 + (r2 - r1) * t + 0.5),
               (int)(g1 + (g2 - g1) * t + 0.5),
               (int)(b1 + (b2 - b1) * t + 0.5));
}


/* -------------------------------------------------------------------------
   Adwaita Dark / Light Design System & GDI Primitives
   ------------------------------------------------------------------------- */
typedef struct {
    uint32_t win_bg;
    uint32_t header_bg;
    uint32_t header_line;
    uint32_t card_bg;
    uint32_t card_border;
    uint32_t sum_bg;
    uint32_t sum_border;
    uint32_t chart_bg;
    uint32_t grid;
    uint32_t primary_bg;
    uint32_t primary_hov;
    uint32_t sec_bg;
    uint32_t sec_hov;
    uint32_t tab_act;
    uint32_t text;
    uint32_t muted;
    uint32_t female;
    uint32_t female_glow;
    uint32_t female_bg;
    uint32_t male;
    uint32_t male_glow;
    uint32_t male_bg;
    uint32_t iris_glow;
    uint32_t overlap;
    uint32_t overlap_bg;
    uint32_t purple_bg;
    uint32_t purple_txt;
    uint32_t mint;
    uint32_t green;
    uint32_t green_bg;
    uint32_t coral;
    uint32_t coral_bg;
    uint32_t needle;
} ThemePal;

static ThemePal get_theme_pal(void) {
    ThemePal p;
    int dark = (strcmp(g_theme, "dark") == 0);
    if (dark) {
        p.win_bg      = rgb(13, 15, 23);
        p.header_bg   = rgb(19, 22, 33);
        p.header_line = rgb(43, 50, 70);
        p.card_bg     = rgb(25, 29, 43);
        p.card_border = rgb(52, 60, 84);
        p.sum_bg      = rgb(28, 32, 54);
        p.sum_border  = rgb(98, 96, 186);
        p.chart_bg    = rgb(16, 19, 29);
        p.grid        = rgb(44, 52, 72);
        p.primary_bg  = rgb(99, 102, 241);
        p.primary_hov = rgb(121, 124, 252);
        p.sec_bg      = rgb(38, 44, 62);
        p.sec_hov     = rgb(54, 61, 84);
        p.tab_act     = rgb(43, 50, 72);
        p.text        = rgb(242, 245, 252);
        p.muted       = rgb(160, 170, 194);
        p.female      = rgb(244, 114, 182);
        p.female_glow = rgb(244, 92, 174);
        p.female_bg   = rgb(78, 34, 64);
        p.male        = rgb(86, 174, 254);
        p.male_glow   = rgb(56, 162, 255);
        p.male_bg     = rgb(26, 56, 92);
        p.iris_glow   = rgb(139, 92, 246);
        p.overlap     = rgb(245, 176, 65);
        p.overlap_bg  = rgb(72, 53, 26);
        p.purple_bg   = rgb(66, 42, 98);
        p.purple_txt  = rgb(198, 152, 252);
        p.mint        = rgb(78, 222, 186);
        p.green       = rgb(52, 211, 153);
        p.green_bg    = rgb(22, 62, 52);
        p.coral       = rgb(244, 78, 96);
        p.coral_bg    = rgb(78, 28, 38);
        p.needle      = rgb(255, 255, 255);
    } else {
        p.win_bg      = rgb(242, 245, 253);
        p.header_bg   = rgb(255, 255, 255);
        p.header_line = rgb(218, 225, 241);
        p.card_bg     = rgb(255, 255, 255);
        p.card_border = rgb(216, 223, 240);
        p.sum_bg      = rgb(244, 243, 255);
        p.sum_border  = rgb(162, 158, 242);
        p.chart_bg    = rgb(249, 251, 255);
        p.grid        = rgb(216, 223, 238);
        p.primary_bg  = rgb(79, 70, 229);
        p.primary_hov = rgb(99, 102, 241);
        p.sec_bg      = rgb(236, 240, 249);
        p.sec_hov     = rgb(221, 227, 242);
        p.tab_act     = rgb(234, 237, 252);
        p.text        = rgb(20, 26, 43);
        p.muted       = rgb(84, 95, 118);
        p.female      = rgb(222, 38, 122);
        p.female_glow = rgb(246, 72, 158);
        p.female_bg   = rgb(254, 231, 243);
        p.male        = rgb(34, 104, 226);
        p.male_glow   = rgb(58, 146, 255);
        p.male_bg     = rgb(226, 240, 255);
        p.iris_glow   = rgb(139, 92, 246);
        p.overlap     = rgb(202, 122, 8);
        p.overlap_bg  = rgb(254, 243, 214);
        p.purple_bg   = rgb(241, 232, 255);
        p.purple_txt  = rgb(124, 58, 237);
        p.mint        = rgb(13, 148, 136);
        p.green       = rgb(21, 128, 61);
        p.green_bg    = rgb(214, 250, 231);
        p.coral       = rgb(220, 38, 56);
        p.coral_bg    = rgb(254, 228, 234);
        p.needle      = rgb(20, 26, 43);
    }
    return p;
}

static inline double vga_sdf_corner_len(double ox, double oy) {
    return (ox == 0.0) ? oy : ((oy == 0.0) ? ox : sqrt(ox * ox + oy * oy));
}

/* Shared 32-bit Software Canvas State */
static uint32_t *g_px = NULL;
static int       g_mem_w = 0, g_mem_h = 0;
static int       g_clip_x0 = 0, g_clip_y0 = 0, g_clip_x1 = 0, g_clip_y1 = 0;
static int       g_header_h = 52;
static int       g_painting_export = 0;

static inline double vga_sc(void) { return (g_draw_scale > 0.5) ? g_draw_scale : 1.0; }
static inline int vga_sx(double v) { return (int)floor(v * vga_sc() + 0.5); }

static inline void set_sw_clip_phys(int x0, int y0, int x1, int y1) {
    g_clip_x0 = (x0 > 0) ? x0 : 0;
    g_clip_y0 = (y0 > 0) ? y0 : 0;
    g_clip_x1 = (x1 < g_mem_w) ? x1 : g_mem_w;
    g_clip_y1 = (y1 < g_mem_h) ? y1 : g_mem_h;
}

static inline void set_sw_clip(int x0, int y0, int x1, int y1) {
    double s = vga_sc();
    set_sw_clip_phys((int)floor((double)x0 * s), (int)floor((double)y0 * s),
                     (int)ceil((double)x1 * s), (int)ceil((double)y1 * s));
}

static inline uint32_t col_to_dib(uint32_t colref) {
    return ((colref & 0xFFU) << 16) | (colref & 0xFF00U) | ((colref >> 16) & 0xFFU) | 0xFF000000U;
}

static inline void blend_px_raw(int x, int y, uint32_t sr, uint32_t sg, uint32_t sb, double a) {
    if (!g_px || x < g_clip_x0 || x >= g_clip_x1 || y < g_clip_y0 || y >= g_clip_y1 || a <= 0.002) return;
    int idx = y * g_mem_w + x;
    if (a >= 0.996) {
        g_px[idx] = 0xFF000000U | (sr << 16) | (sg << 8) | sb;
        return;
    }
    uint32_t dst = g_px[idx];
    uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
    double ia = 1.0 - a;
    uint32_t nr = (uint32_t)((double)dr * ia + (double)sr * a + 0.5);
    uint32_t ng = (uint32_t)((double)dg * ia + (double)sg * a + 0.5);
    uint32_t nb = (uint32_t)((double)db * ia + (double)sb * a + 0.5);
    if (nr > 255U) nr = 255U;
    if (ng > 255U) ng = 255U;
    if (nb > 255U) nb = 255U;
    g_px[idx] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
}

static void gdi_dim_backdrop(int top_y, int W, int H, int dark) {
    (void)W; (void)H;
    if (!g_px || g_mem_w <= 0 || g_mem_h <= 0) return;
    ensure_px_ready();
    int py_start = vga_sx((double)top_y);
    uint32_t a = dark ? 116U : 68U; /* ~45% dark / ~27% light dim */
    uint32_t ia = 256U - a;
    uint32_t sr = dark ? 6U : 16U, sg = dark ? 8U : 20U, sb = dark ? 14U : 34U;
    int x0 = (0 > g_clip_x0) ? 0 : g_clip_x0;
    int y0 = (py_start > g_clip_y0) ? py_start : g_clip_y0;
    int x1 = (g_mem_w < g_clip_x1) ? g_mem_w : g_clip_x1;
    int y1 = (g_mem_h < g_clip_y1) ? g_mem_h : g_clip_y1;
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_card_shadow(VgaCtx hdc, int x, int y, int w, int h, int rad, int dark) {
    (void)hdc;
    if (!g_px || w <= 4 || h <= 4) return;
    ensure_px_ready();
    double s = vga_sc();
    uint32_t sc = dark ? rgb(4, 6, 12) : rgb(18, 24, 42);
    int passes[2][3] = {{6, 8, dark ? 28 : 16}, {3, 4, dark ? 44 : 24}};
    int ix0_skip = (int)ceil(((double)x + 4.0) * s);
    int ix1_skip = (int)floor(((double)(x + w) - 4.0) * s);
    int iy0_skip = (int)ceil(((double)y + 4.0) * s);
    int iy1_skip = (int)floor(((double)(y + h) - 4.0) * s);
    for (int p = 0; p < 2; ++p) {
        double pad = (double)passes[p][0] * s;
        double yoff = (double)passes[p][1] * s;
        double alpha = (double)passes[p][2] / 255.0;
        double sx = (double)x * s - pad;
        double sy = (double)y * s - pad + yoff;
        double sw = (double)w * s + pad * 2.0;
        double sh = (double)h * s + pad * 2.0;
        double hx = 0.5 * sw, hy = 0.5 * sh;
        double cx = sx + hx, cy = sy + hy;
        double rr = 0.5 * (double)rad * s + pad;
        if (rr > hx) rr = hx;
        if (rr > hy) rr = hy;
        int x0 = (int)floor(sx) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
        int y0 = (int)floor(sy) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
        int x1 = (int)ceil(sx + sw) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
        int y1 = (int)ceil(sy + sh) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
        uint32_t sr = sc & 0xFFU, sg = (sc >> 8) & 0xFFU, sb = (sc >> 16) & 0xFFU;
        for (int py = y0; py < y1; ++py) {
            double qy = fabs(((double)py + 0.5) - cy) - hy + rr;
            double oy = (qy > 0.0) ? qy : 0.0;
            int row_skip = (py >= iy0_skip && py < iy1_skip && ix1_skip > ix0_skip);
            for (int px = x0; px < x1; ++px) {
                if (row_skip && px >= ix0_skip && px < ix1_skip) {
                    px = ix1_skip - 1;
                    continue;
                }
                double qx = fabs(((double)px + 0.5) - cx) - hx + rr;
                double ox = (qx > 0.0) ? qx : 0.0;
                double m = (qx > qy) ? qx : qy;
                double d = vga_sdf_corner_len(ox, oy) + ((m < 0.0) ? m : 0.0) - rr;
                if (d < 0.5) {
                    double cov = 0.5 - d; if (cov > 1.0) cov = 1.0;
                    blend_px_raw(px, py, sr, sg, sb, cov * alpha);
                }
            }
        }
    }
}


static void gdi_fill_rect(VgaCtx hdc, int x, int y, int w, int h, uint32_t col) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x), py0 = vga_sx((double)y);
    int px1 = vga_sx((double)(x + w)), py1 = vga_sx((double)(y + h));
    if (px1 <= px0 && w > 0) px1 = px0 + 1;
    if (py1 <= py0 && h > 0) py1 = py0 + 1;
    int x0 = (px0 > g_clip_x0) ? px0 : g_clip_x0;
    int y0 = (py0 > g_clip_y0) ? py0 : g_clip_y0;
    int x1 = (px1 < g_clip_x1) ? px1 : g_clip_x1;
    int y1 = (py1 < g_clip_y1) ? py1 : g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t dc = col_to_dib(col);
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) row[px] = dc;
    }
}

static void gdi_fill_rect_alpha(VgaCtx hdc, int x, int y, int w, int h, uint32_t col, double alpha) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0 || alpha <= 0.003) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x), py0 = vga_sx((double)y);
    int px1 = vga_sx((double)(x + w)), py1 = vga_sx((double)(y + h));
    if (px1 <= px0 && w > 0) px1 = px0 + 1;
    if (py1 <= py0 && h > 0) py1 = py0 + 1;
    int x0 = (px0 > g_clip_x0) ? px0 : g_clip_x0;
    int y0 = (py0 > g_clip_y0) ? py0 : g_clip_y0;
    int x1 = (px1 < g_clip_x1) ? px1 : g_clip_x1;
    int y1 = (py1 < g_clip_y1) ? py1 : g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t a = (uint32_t)(vga_clamp(alpha, 0.0, 1.0) * 256.0 + 0.5);
    if (a == 0) return;
    if (a >= 256U) {
        gdi_fill_rect(hdc, x, y, w, h, col);
        return;
    }
    uint32_t ia = 256U - a;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_radial_glow(int cx_log, int cy_log, int rad_log, uint32_t col, double peak_alpha) {
    if (!g_px || rad_log <= 2 || peak_alpha <= 0.004) return;
    ensure_px_ready();
    double s = vga_sc();
    double cx = (double)cx_log * s, cy = (double)cy_log * s;
    double rad = (double)rad_log * s;
    double inv_r2 = 1.0 / (rad * rad);
    int x0 = (int)floor(cx - rad); if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(cy - rad); if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(cx + rad);  if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(cy + rad);  if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    double pk256 = vga_clamp(peak_alpha, 0.0, 1.0) * 256.0;
    for (int py = y0; py < y1; ++py) {
        double dy = ((double)py + 0.5) - cy;
        double dy2 = dy * dy;
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            double dx = ((double)px + 0.5) - cx;
            double u = (dx * dx + dy2) * inv_r2;
            if (u >= 1.0) continue;
            double om = 1.0 - u;
            uint32_t a = (uint32_t)(pk256 * om * om + 0.5);
            if (a == 0) continue;
            uint32_t ia = 256U - a;
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_ambient_aurora(int W, int H, const ThemePal *pal) {
    int dark = (strcmp(g_theme, "dark") == 0);
    int rad = (W > 900) ? 380 : 280;
    gdi_radial_glow(W * 16 / 100, g_header_h + 90, rad, pal->female_glow, dark ? 0.095 : 0.135);
    gdi_radial_glow(W * 84 / 100, g_header_h + 90, rad, pal->male_glow,   dark ? 0.095 : 0.135);
    gdi_radial_glow(W / 2, H - 40, rad, pal->iris_glow, dark ? 0.060 : 0.080);
}

static void gdi_line_aa(double x1, double y1, double x2, double y2, uint32_t col, double width, double alpha);

static void gdi_round_rect_grad(
    VgaCtx hdc, int x, int y, int w, int h, int r,
    uint32_t fill_top, uint32_t fill_bot, uint32_t border, int bw, int spec_top_dark
) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    double s = vga_sc();

    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double cx = (double)x * s + hx, cy = (double)y * s + hy;
    double rad = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rad < 0.0) rad = 0.0;
    if (rad > min_h) rad = min_h;
    if (bw < 0) bw = 0;
    double bwf = (double)bw * s;

    int x0 = (int)floor((double)x * s) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor((double)y * s) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil((double)(x + w) * s) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil((double)(y + h) * s) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    double inner_r = hx - rad - bwf - 1.5;
    double inner_ry = hy - rad - bwf - 1.5;
    int fast_ix0 = (int)ceil(cx - inner_r);
    int fast_ix1 = (int)floor(cx + inner_r);
    if (fast_ix0 < x0) fast_ix0 = x0;
    if (fast_ix1 > x1) fast_ix1 = x1;
    double top_y = cy - hy;
    double span_y = (hy * 2.0 > 1.0) ? (hy * 2.0) : 1.0;

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double ty = vga_clamp((fy - top_y) / span_y, 0.0, 1.0);
        uint32_t fill = blend_rgb(fill_top, fill_bot, ty);
        uint32_t fill_dib = col_to_dib(fill);
        uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;

        double dy = fabs(fy - cy);
        int do_fast = (inner_r > 2.0 && inner_ry > 0.5 && dy <= hy - bwf - 1.5 && dy <= hy - rad + 0.5 && fast_ix1 > fast_ix0);
        uint32_t *row = g_px + py * g_mem_w;
        double qy = dy - hy + rad;
        double oy = (qy > 0.0) ? qy : 0.0;

        for (int px = x0; px < x1; ++px) {
            if (do_fast && px == fast_ix0) {
                for (int kx = fast_ix0; kx < fast_ix1; ++kx) row[kx] = fill_dib;
                px = fast_ix1 - 1;
                continue;
            }
            double fx = (double)px + 0.5;
            double qx = fabs(fx - cx) - hx + rad;
            double ox = (qx > 0.0) ? qx : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = vga_sdf_corner_len(ox, oy) + ((m < 0.0) ? m : 0.0) - rad;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;

            if (bw > 0) {
                double icov = 0.5 - (d + bwf);
                if (icov < 0.0) icov = 0.0;
                else if (icov > 1.0) icov = 1.0;
                if (icov >= 0.998 && outer >= 0.998) {
                    row[px] = fill_dib;
                } else {
                    uint32_t sr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                    uint32_t sg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                    uint32_t sb = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                    blend_px_raw(px, py, sr, sg, sb, outer);
                }
            } else {
                if (outer >= 0.998) row[px] = fill_dib;
                else blend_px_raw(px, py, fr, fg, fb, outer);
            }
        }
    }
    /* Subtle center-brightened inner top glassmorphic specular highlight */
    if (spec_top_dark >= 0 && w > r + 8 && h > 16) {
        int inset = (r / 2) + 3;
        uint32_t scol = rgb(255, 255, 255);
        double salpha_edge = spec_top_dark ? 0.065 : 0.62;
        double salpha_peak = spec_top_dark ? 0.130 : 0.88;
        gdi_line_aa((double)(x + inset), (double)(y + 1) + 0.5, (double)(x + w - inset), (double)(y + 1) + 0.5, scol, 1.0, salpha_edge);
        int mid_inset = inset + (w - 2 * inset) / 5;
        if (x + w - mid_inset > x + mid_inset + 8) {
            gdi_line_aa((double)(x + mid_inset), (double)(y + 1) + 0.5, (double)(x + w - mid_inset), (double)(y + 1) + 0.5, scol, 1.0, salpha_peak - salpha_edge);
        }
    }
}

static void gdi_studio_card(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t base_bg, uint32_t border, int bw) {
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t top_c = dark ? blend_rgb(base_bg, rgb(255, 255, 255), 0.050) : base_bg;
    uint32_t bot_c = dark ? blend_rgb(base_bg, rgb(6, 8, 15), 0.20) : blend_rgb(base_bg, rgb(232, 237, 250), 0.26);
    gdi_round_rect_grad(hdc, x, y, w, h, r, top_c, bot_c, border, bw, dark ? 1 : 0);
}

static void gdi_elevated_card(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t base_bg, uint32_t border, int bw) {
    if (!g_painting_export) {
        int dark = (strcmp(g_theme, "dark") == 0);
        gdi_card_shadow(hdc, x, y, w, h, r, dark);
    }
    gdi_studio_card(hdc, x, y, w, h, r, base_bg, border, bw);
}

static void gdi_radial_glow_in_rrect(
    int x, int y, int w, int h, int r, int bw,
    int cx_log, int cy_log, int rad_log, uint32_t col, double peak_alpha
) {
    if (!g_px || w <= 4 || h <= 4 || rad_log <= 2 || peak_alpha <= 0.004) return;
    ensure_px_ready();
    double s = vga_sc();
    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double rcx = (double)x * s + hx, rcy = (double)y * s + hy;
    double rr = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rr < 0.0) rr = 0.0;
    if (rr > min_h) rr = min_h;
    double bwf = (bw > 0 ? (double)bw : 0.0) * s;

    double cx = (double)cx_log * s, cy = (double)cy_log * s;
    double rad = (double)rad_log * s;
    double inv_r2 = 1.0 / (rad * rad);

    int bx0 = (int)floor((double)x * s + bwf);
    int by0 = (int)floor((double)y * s + bwf);
    int bx1 = (int)ceil((double)(x + w) * s - bwf);
    int by1 = (int)ceil((double)(y + h) * s - bwf);
    int x0 = (int)floor(cx - rad); if (x0 < bx0) x0 = bx0; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(cy - rad); if (y0 < by0) y0 = by0; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(cx + rad);  if (x1 > bx1) x1 = bx1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(cy + rad);  if (y1 > by1) y1 = by1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    double pk256 = vga_clamp(peak_alpha, 0.0, 1.0) * 256.0;
    int safe_x0 = (int)ceil(rcx - hx + bwf + 1.0);
    int safe_x1 = (int)floor(rcx + hx - bwf - 1.0);

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double qy = fabs(fy - rcy) - hy + rr;
        double oy = (qy > 0.0) ? qy : 0.0;
        int fast_row = (qy <= -1.5 && safe_x1 > safe_x0);
        double dy = fy - cy;
        double dy2 = dy * dy;
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            double fx = (double)px + 0.5;
            double dx = fx - cx;
            double u = (dx * dx + dy2) * inv_r2;
            if (u >= 1.0) continue;
            double icov = 1.0;
            if (!(fast_row && px >= safe_x0 && px < safe_x1)) {
                double qx = fabs(fx - rcx) - hx + rr;
                double ox = (qx > 0.0) ? qx : 0.0;
                double m = (qx > qy) ? qx : qy;
                double d = vga_sdf_corner_len(ox, oy) + ((m < 0.0) ? m : 0.0) - rr;
                icov = 0.5 - (d + bwf);
                if (icov <= 0.0) continue;
                if (icov > 1.0) icov = 1.0;
            }
            double om = 1.0 - u;
            uint32_t a = (uint32_t)(pk256 * om * om * icov + 0.5);
            if (a == 0) continue;
            uint32_t ia = 256U - a;
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_radiance_card(
    VgaCtx hdc, int x, int y, int w, int h, int r,
    uint32_t base_bg, uint32_t border, int bw, const ThemePal *pal, double strength
) {
    int dark = (strcmp(g_theme, "dark") == 0);
    if (!g_painting_export) gdi_card_shadow(hdc, x, y, w, h, r, dark);
    gdi_studio_card(hdc, x, y, w, h, r, base_bg, border, bw);
    if (w <= 24 || h <= 20 || strength <= 0.01) return;
    int rad = (w > 540) ? 235 : (w / 2 + 36);
    int off_x = (w < 460) ? 58 : 108;
    double a_lr = (dark ? 0.175 : 0.215) * strength;
    double a_mid = (dark ? 0.085 : 0.110) * strength;
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + off_x, y + 42, rad, pal->female_glow, a_lr);
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + w - off_x, y + 42, rad, pal->male_glow, a_lr);
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + w / 2, y + h - 12, rad - 25, pal->iris_glow, a_mid);
}

static void gdi_round_rect(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t fill, uint32_t border, int bw) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    double s = vga_sc();

    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double cx = (double)x * s + hx, cy = (double)y * s + hy;
    double rad = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rad < 0.0) rad = 0.0;
    if (rad > min_h) rad = min_h;
    if (bw < 0) bw = 0;
    double bwf = (double)bw * s;

    int x0 = (int)floor((double)x * s) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor((double)y * s) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil((double)(x + w) * s) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil((double)(y + h) * s) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t fill_dib = col_to_dib(fill);
    uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;
    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    double inner_r = hx - rad - bwf - 1.5;
    double inner_ry = hy - rad - bwf - 1.5;
    int fast_ix0 = (int)ceil(cx - (hx - rad - bwf - 1.5));
    int fast_ix1 = (int)floor(cx + (hx - rad - bwf - 1.5));
    if (fast_ix0 < x0) fast_ix0 = x0;
    if (fast_ix1 > x1) fast_ix1 = x1;

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double dy = fabs(fy - cy);
        int do_fast = (inner_r > 2.0 && inner_ry > 0.5 && dy <= hy - bwf - 1.5 && dy <= hy - rad + 0.5 && fast_ix1 > fast_ix0);
        uint32_t *row = g_px + py * g_mem_w;
        double qy = dy - hy + rad;
        double oy = (qy > 0.0) ? qy : 0.0;

        for (int px = x0; px < x1; ++px) {
            if (do_fast && px == fast_ix0) {
                for (int kx = fast_ix0; kx < fast_ix1; ++kx) row[kx] = fill_dib;
                px = fast_ix1 - 1;
                continue;
            }
            double fx = (double)px + 0.5;
            double qx = fabs(fx - cx) - hx + rad;
            double ox = (qx > 0.0) ? qx : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = vga_sdf_corner_len(ox, oy) + ((m < 0.0) ? m : 0.0) - rad;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;

            if (bw > 0) {
                double icov = 0.5 - (d + bwf);
                if (icov < 0.0) icov = 0.0;
                else if (icov > 1.0) icov = 1.0;
                if (icov >= 0.998 && outer >= 0.998) {
                    row[px] = fill_dib;
                } else {
                    uint32_t sr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                    uint32_t sg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                    uint32_t sb = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                    blend_px_raw(px, py, sr, sg, sb, outer);
                }
            } else {
                if (outer >= 0.998) row[px] = fill_dib;
                else blend_px_raw(px, py, fr, fg, fb, outer);
            }
        }
    }
}

static void gdi_line_aa(double x1, double y1, double x2, double y2, uint32_t col, double width, double alpha) {
    if (!g_px || width <= 0.0 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double ax1 = x1 * s, ay1 = y1 * s, ax2 = x2 * s, ay2 = y2 * s;
    double hw = 0.5 * width * s;
    double pad = hw + 1.5;
    double minx = (ax1 < ax2 ? ax1 : ax2) - pad, maxx = (ax1 > ax2 ? ax1 : ax2) + pad;
    double miny = (ay1 < ay2 ? ay1 : ay2) - pad, maxy = (ay1 > ay2 ? ay1 : ay2) + pad;
    int ix0 = (int)floor(minx); if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(miny); if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(maxx);  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(maxy);  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    double vx = ax2 - ax1, vy = ay2 - ay1;
    double vlen2 = vx * vx + vy * vy;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;

    for (int py = iy0; py < iy1; ++py) {
        double fy = (double)py + 0.5;
        for (int px = ix0; px < ix1; ++px) {
            double fx = (double)px + 0.5;
            double wx = fx - ax1, wy = fy - ay1;
            double dist;
            if (vlen2 < 1e-9) {
                dist = sqrt(wx * wx + wy * wy);
            } else {
                double t = (wx * vx + wy * vy) / vlen2;
                if (t < 0.0) t = 0.0; else if (t > 1.0) t = 1.0;
                double dx = fx - (ax1 + t * vx), dy = fy - (ay1 + t * vy);
                dist = sqrt(dx * dx + dy * dy);
            }
            double cov = 0.5 - (dist - hw);
            if (cov > 0.0) {
                if (cov > 1.0) cov = 1.0;
                blend_px_raw(px, py, sr, sg, sb, cov * alpha);
            }
        }
    }
}

static void gdi_line(VgaCtx hdc, int x1, int y1, int x2, int y2, uint32_t col, int w) {
    (void)hdc;
    gdi_line_aa((double)x1 + 0.5, (double)y1 + 0.5, (double)x2 + 0.5, (double)y2 + 0.5, col, (double)w, 1.0);
}

static void gdi_dashed_line(VgaCtx hdc, int x1, int y1, int x2, int y2, uint32_t col) {
    (void)hdc;
    double dx = (double)(x2 - x1), dy = (double)(y2 - y1);
    double len = sqrt(dx * dx + dy * dy);
    if (len < 1.0) return;
    double ux = dx / len, uy = dy / len;
    for (double pos = 0.0; pos < len; pos += 9.0) {
        double end = pos + 5.0;
        if (end > len) end = len;
        gdi_line_aa((double)x1 + 0.5 + ux * pos, (double)y1 + 0.5 + uy * pos,
                    (double)x1 + 0.5 + ux * end, (double)y1 + 0.5 + uy * end, col, 1.2, 0.85);
    }
}

static void gdi_circle_f(double cx, double cy, double r, uint32_t fill, uint32_t border, double bw, double alpha) {
    if (!g_px || r <= 0.0 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double scx = cx * s, scy = cy * s, sr = r * s, sbw = bw * s;
    int ix0 = (int)floor(scx - sr - 1.5); if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(scy - sr - 1.5); if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(scx + sr + 1.5);  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(scy + sr + 1.5);  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;
    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    for (int py = iy0; py < iy1; ++py) {
        double dy = ((double)py + 0.5) - scy;
        for (int px = ix0; px < ix1; ++px) {
            double dx = ((double)px + 0.5) - scx;
            double d = sqrt(dx * dx + dy * dy) - sr;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;
            if (bw > 0.0) {
                double icov = 0.5 - (d + sbw);
                if (icov < 0.0) icov = 0.0; else if (icov > 1.0) icov = 1.0;
                uint32_t dr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                uint32_t dg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                uint32_t db = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                blend_px_raw(px, py, dr, dg, db, outer * alpha);
            } else {
                blend_px_raw(px, py, fr, fg, fb, outer * alpha);
            }
        }
    }
}

static void gdi_circle(VgaCtx hdc, int cx, int cy, int r, uint32_t fill, uint32_t border, int bw) {
    (void)hdc;
    gdi_circle_f((double)cx + 0.5, (double)cy + 0.5, (double)r + 0.25, fill, border, (double)bw, 1.0);
}

static void gdi_fill_polygon_aa(const double *pts_x, const double *pts_y, int n_pts, uint32_t fill, double alpha) {
    if (!g_px || n_pts < 3 || n_pts > 32 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double vx[32], vy[32];
    vx[0] = pts_x[0] * s; vy[0] = pts_y[0] * s;
    double minx = vx[0], maxx = vx[0], miny = vy[0], maxy = vy[0];
    for (int i = 1; i < n_pts; ++i) {
        double px = pts_x[i] * s, py = pts_y[i] * s;
        vx[i] = px; vy[i] = py;
        if (px < minx) minx = px;
        if (px > maxx) maxx = px;
        if (py < miny) miny = py;
        if (py > maxy) maxy = py;
    }
    int ix0 = (int)floor(minx) - 1; if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(miny) - 1; if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(maxx) + 1;  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(maxy) + 1;  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    int span_w = ix1 - ix0;
    uint8_t *cov_row = (uint8_t *)malloc((size_t)span_w);
    if (!cov_row) return;

    uint32_t sr = fill & 0xFFU, sg = (fill >> 8) & 0xFFU, sb = (fill >> 16) & 0xFFU;
    double x_int[32];
    for (int py = iy0; py < iy1; ++py) {
        memset(cov_row, 0, (size_t)span_w);
        for (int sy = 0; sy < 4; ++sy) {
            double qy = (double)py + ((double)sy + 0.5) * 0.25;
            int ni = 0;
            for (int i = 0, j = n_pts - 1; i < n_pts; j = i++) {
                double yi = vy[i], yj = vy[j];
                if ((yi > qy) != (yj > qy)) {
                    x_int[ni++] = vx[i] + (vx[j] - vx[i]) * (qy - yi) / (yj - yi);
                }
            }
            for (int a = 1; a < ni; ++a) {
                double key = x_int[a];
                int b = a - 1;
                while (b >= 0 && x_int[b] > key) { x_int[b + 1] = x_int[b]; b--; }
                x_int[b + 1] = key;
            }
            for (int k = 0; k + 1 < ni; k += 2) {
                double x0_f = x_int[k], x1_f = x_int[k + 1];
                if (x1_f <= (double)ix0 || x0_f >= (double)ix1) continue;
                int pxl = (int)floor(x0_f);
                int pxr = (int)floor(x1_f);
                if (pxl < ix0) pxl = ix0;
                if (pxr >= ix1) pxr = ix1 - 1;
                if (pxl == pxr) {
                    int h = 0;
                    for (int sx = 0; sx < 4; ++sx) {
                        double qx = (double)pxl + ((double)sx + 0.5) * 0.25;
                        if (qx >= x0_f && qx < x1_f) h++;
                    }
                    cov_row[pxl - ix0] = (uint8_t)(cov_row[pxl - ix0] + h);
                } else {
                    int hl = 0, hr = 0;
                    for (int sx = 0; sx < 4; ++sx) {
                        double qxl = (double)pxl + ((double)sx + 0.5) * 0.25;
                        if (qxl >= x0_f && qxl < x1_f) hl++;
                        double qxr = (double)pxr + ((double)sx + 0.5) * 0.25;
                        if (qxr >= x0_f && qxr < x1_f) hr++;
                    }
                    cov_row[pxl - ix0] = (uint8_t)(cov_row[pxl - ix0] + hl);
                    for (int px = pxl + 1; px < pxr; ++px) {
                        cov_row[px - ix0] = (uint8_t)(cov_row[px - ix0] + 4);
                    }
                    cov_row[pxr - ix0] = (uint8_t)(cov_row[pxr - ix0] + hr);
                }
            }
        }
        for (int px = ix0; px < ix1; ++px) {
            uint8_t hits = cov_row[px - ix0];
            if (hits > 0) blend_px_raw(px, py, sr, sg, sb, ((double)hits * 0.0625) * alpha);
        }
    }
    free(cov_row);
}

/* Draws smooth per-pixel horizontal gradient bar (Female Pink -> Overlap -> Male Blue) with AA rounded corners */
static void gdi_draw_f2m_gradient_bar(VgaCtx hdc, int x, int y, int w, int h, int rad, const ThemePal *pal) {
    (void)hdc;
    if (!g_px || w <= 4 || h <= 2) return;
    ensure_px_ready();
    double s = vga_sc();

    double gx = (double)x * s, gy = (double)y * s, gw = (double)w * s, gh = (double)h * s;
    double hx = 0.5 * gw, hy = 0.5 * gh;
    double cx = gx + hx, cy = gy + hy;
    double rr = 0.5 * (double)rad * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rr < 0.0) rr = 0.0;
    if (rr > min_h) rr = min_h;

    int x0 = (int)floor(gx) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(gy) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(gx + gw) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(gy + gh) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t mid_l = blend_rgb(pal->female, pal->overlap, 0.45);
    uint32_t mid_r = blend_rgb(pal->male, pal->overlap, 0.45);

    for (int px = x0; px < x1; ++px) {
        double fx = (double)px + 0.5;
        double u = (fx - gx) / gw;
        if (u < 0.0) u = 0.0; else if (u > 1.0) u = 1.0;
        uint32_t c = (u < 0.5) ? blend_rgb(pal->female, mid_l, u * 2.0) : blend_rgb(mid_r, pal->male, (u - 0.5) * 2.0);
        uint32_t sr = c & 0xFFU, sg = (c >> 8) & 0xFFU, sb = (c >> 16) & 0xFFU;
        double qx = fabs(fx - cx) - hx + rr;
        double ox = (qx > 0.0) ? qx : 0.0;

        for (int py = y0; py < y1; ++py) {
            double fy = (double)py + 0.5;
            double qy = fabs(fy - cy) - hy + rr;
            double oy = (qy > 0.0) ? qy : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = vga_sdf_corner_len(ox, oy) + ((m < 0.0) ? m : 0.0) - rr;
            if (d < 0.5) {
                double cov = 0.5 - d;
                if (cov > 1.0) cov = 1.0;
                blend_px_raw(px, py, sr, sg, sb, cov);
            }
        }
    }
    if (h >= 8 && w > rad + 12) {
        int gin = (rad / 2) + 3;
        gdi_line_aa((double)(x + gin), (double)(y + 1) + 0.5, (double)(x + w - gin), (double)(y + 1) + 0.5, rgb(255, 255, 255), 1.0, 0.24);
    }
}

/* Vector icons matching Adwaita symbolic set (smooth anti-aliased geometry) */
static void draw_adw_icon(VgaCtx hdc, int id, int cx, int cy, uint32_t col, uint32_t cutout_bg) {
    (void)hdc;
    double dcx = (double)cx + 0.5, dcy = (double)cy + 0.5;
    if (id == 1) { /* Overview 2x2 grid */
        gdi_round_rect(hdc, cx - 5, cy - 5, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx + 1, cy - 5, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx - 5, cy + 1, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx + 1, cy + 1, 4, 4, 2, col, col, 0);
    } else if (id == 2) { /* Voice Coaching 5-point star */
        double sx[10], sy[10];
        for (int i = 0; i < 10; ++i) {
            double ang = -M_PI * 0.5 + (double)i * (M_PI / 5.0);
            double rad = (i % 2 == 0) ? 6.2 : 2.7;
            sx[i] = dcx + rad * cos(ang);
            sy[i] = dcy + rad * sin(ang);
        }
        gdi_fill_polygon_aa(sx, sy, 10, col, 1.0);
    } else if (id == 3) { /* Pitch wave */
        gdi_line_aa(dcx - 6.0, dcy + 1.0, dcx - 3.0, dcy - 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx - 3.0, dcy - 4.0, dcx + 1.0, dcy + 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx + 1.0, dcy + 4.0, dcx + 4.0, dcy - 3.0, col, 1.8, 1.0);
        gdi_line_aa(dcx + 4.0, dcy - 3.0, dcx + 6.0, dcy + 1.0, col, 1.8, 1.0);
    } else if (id == 4) { /* Resonance concentric rings */
        gdi_circle_f(dcx, dcy, 5.2, col, col, 0.0, 1.0);
        gdi_circle_f(dcx, dcy, 2.2, cutout_bg, cutout_bg, 0.0, 1.0);
    } else if (id == 5) { /* Details lines */
        gdi_line_aa(dcx - 5.0, dcy - 4.0, dcx + 5.0, dcy - 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx - 5.0, dcy,       dcx + 5.0, dcy,       col, 1.8, 1.0);
        gdi_line_aa(dcx - 5.0, dcy + 4.0, dcx + 2.5, dcy + 4.0, col, 1.8, 1.0);
    } else if (id == 6) { /* Play triangle */
        double px[3] = {dcx - 3.2, dcx + 5.2, dcx - 3.2};
        double py[3] = {dcy - 5.2, dcy,       dcy + 5.2};
        gdi_fill_polygon_aa(px, py, 3, col, 1.0);
    } else if (id == 7) { /* Stop square */
        gdi_round_rect(hdc, cx - 4, cy - 4, 8, 8, 3, col, col, 0);
    } else if (id == 8) { /* 8-tooth Adwaita gear */
        for (int k = 0; k < 4; ++k) {
            double ang = (double)k * (M_PI / 4.0);
            double dx = 6.6 * cos(ang), dy = 6.6 * sin(ang);
            gdi_line_aa(dcx - dx, dcy - dy, dcx + dx, dcy + dy, col, 2.2, 1.0);
        }
        gdi_circle_f(dcx, dcy, 5.0, col, col, 0.0, 1.0);
        gdi_circle_f(dcx, dcy, 2.1, cutout_bg, cutout_bg, 0.0, 1.0);
    } else if (id == 9) { /* Large curved welcome mic matching Linux GTK4 */
        gdi_round_rect(hdc, cx - 8, cy - 22, 17, 29, 17, col, col, 0);
        double ux = 0.0, uy = 0.0;
        for (int s = 0; s <= 24; ++s) {
            double ang = M_PI * (double)s / 24.0;
            double vx = dcx - 14.5 * cos(ang);
            double vy = (dcy - 2.0) + 14.5 * sin(ang);
            if (s > 0) gdi_line_aa(ux, uy, vx, vy, col, 3.2, 1.0);
            ux = vx; uy = vy;
        }
        gdi_line_aa(dcx - 14.5, dcy - 7.0, dcx - 14.5, dcy - 2.0, col, 3.2, 1.0);
        gdi_line_aa(dcx + 14.5, dcy - 7.0, dcx + 14.5, dcy - 2.0, col, 3.2, 1.0);
        gdi_line_aa(dcx, dcy + 12.5, dcx, dcy + 22.0, col, 3.2, 1.0);
        gdi_line_aa(dcx - 10.5, dcy + 22.0, dcx + 10.5, dcy + 22.0, col, 3.2, 1.0);
    } else if (id == 10) { /* Padlock (Coaching Gate) */
        double ux = 0.0, uy = 0.0;
        for (int s = 0; s <= 16; ++s) {
            double ang = M_PI * (double)s / 16.0;
            double vx = dcx - 5.2 * cos(ang);
            double vy = (dcy - 4.0) - 5.8 * sin(ang);
            if (s > 0) gdi_line_aa(ux, uy, vx, vy, col, 2.1, 1.0);
            ux = vx; uy = vy;
        }
        gdi_round_rect(hdc, cx - 8, cy - 3, 17, 13, 6, col, col, 0);
    } else if (id == 11) { /* Help info/question circle */
        gdi_circle_f(dcx, dcy, 8.2, cutout_bg, col, 1.4, 1.0);
        gdi_draw_rect_w(hdc, cx - 7, cy - 8, 15, 16, "?", g_fnt_small, col, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    } else if (id == 12) { /* Export tray + upward arrow */
        gdi_line_aa(dcx - 5.5, dcy + 1.5, dcx - 5.5, dcy + 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx - 5.5, dcy + 5.5, dcx + 5.5, dcy + 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx + 5.5, dcy + 5.5, dcx + 5.5, dcy + 1.5, col, 1.7, 1.0);
        gdi_line_aa(dcx, dcy + 2.5, dcx, dcy - 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx - 3.2, dcy - 2.3, dcx, dcy - 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx + 3.2, dcy - 2.3, dcx, dcy - 5.5, col, 1.7, 1.0);
    } else if (id == 13) { /* Audio waveform bars */
        gdi_line_aa(dcx - 5.0, dcy - 2.0, dcx - 5.0, dcy + 2.0, col, 2.0, 1.0);
        gdi_line_aa(dcx - 1.7, dcy - 5.2, dcx - 1.7, dcy + 5.2, col, 2.0, 1.0);
        gdi_line_aa(dcx + 1.7, dcy - 3.5, dcx + 1.7, dcy + 3.5, col, 2.0, 1.0);
        gdi_line_aa(dcx + 5.0, dcy - 5.5, dcx + 5.0, dcy + 5.5, col, 2.0, 1.0);
    } else if (id == 14) { /* Image card chart frame */
        gdi_round_rect(hdc, cx - 6, cy - 5, 13, 11, 3, cutout_bg, col, 1);
        gdi_line_aa(dcx - 4.0, dcy + 3.0, dcx - 1.0, dcy - 1.0, col, 1.6, 1.0);
        gdi_line_aa(dcx - 1.0, dcy - 1.0, dcx + 1.5, dcy + 1.5, col, 1.6, 1.0);
        gdi_line_aa(dcx + 1.5, dcy + 1.5, dcx + 4.0, dcy - 2.0, col, 1.6, 1.0);
    } else if (id == 15) { /* Document report */
        gdi_round_rect(hdc, cx - 5, cy - 6, 11, 13, 3, cutout_bg, col, 1);
        gdi_line_aa(dcx - 3.0, dcy - 2.5, dcx + 3.0, dcy - 2.5, col, 1.4, 1.0);
        gdi_line_aa(dcx - 3.0, dcy + 0.5, dcx + 3.0, dcy + 0.5, col, 1.4, 1.0);
        gdi_line_aa(dcx - 3.0, dcy + 3.5, dcx + 1.0, dcy + 3.5, col, 1.4, 1.0);
    } else if (id == 16) { /* Close X cross */
        gdi_line_aa(dcx - 4.2, dcy - 4.2, dcx + 4.2, dcy + 4.2, col, 1.8, 1.0);
        gdi_line_aa(dcx - 4.2, dcy + 4.2, dcx + 4.2, dcy - 4.2, col, 1.8, 1.0);
    } else if (id == 17) { /* Sun icon (switch to Light mode) */
        for (int k = 0; k < 8; ++k) {
            double ang = (double)k * (M_PI / 4.0);
            double c = cos(ang), s = sin(ang);
            gdi_line_aa(dcx + 5.0 * c, dcy + 5.0 * s, dcx + 7.4 * c, dcy + 7.4 * s, col, 1.7, 1.0);
        }
        gdi_circle_f(dcx, dcy, 3.4, col, col, 0.0, 1.0);
    } else if (id == 18) { /* Crescent Moon icon (switch to Dark mode) */
        gdi_circle_f(dcx - 0.5, dcy + 0.3, 6.2, col, col, 0.0, 1.0);
        gdi_circle_f(dcx + 2.4, dcy - 2.2, 5.2, cutout_bg, cutout_bg, 0.0, 1.0);
    } else if (id == 19) { /* Globe / Language icon */
        gdi_circle_f(dcx, dcy, 6.2, cutout_bg, col, 1.35, 1.0);
        gdi_line_aa(dcx - 5.6, dcy, dcx + 5.6, dcy, col, 1.15, 0.90);
        double ux = 0.0, uy = 0.0;
        for (int s = 0; s <= 12; ++s) {
            double ang = -M_PI * 0.5 + M_PI * (double)s / 12.0;
            double vx = dcx + 2.8 * cos(ang), vy = dcy + 5.8 * sin(ang);
            if (s > 0) {
                gdi_line_aa(ux, uy, vx, vy, col, 1.15, 0.90);
                gdi_line_aa(2.0 * dcx - ux, uy, 2.0 * dcx - vx, vy, col, 1.15, 0.90);
            }
            ux = vx; uy = vy;
        }
    }
}

static inline double vga_ic_clamp01(double v) {
    return (v < 0.0) ? 0.0 : ((v > 1.0) ? 1.0 : v);
}

static inline void vga_ic_add_glow(double *r, double *g, double *b, double sr, double sg, double sb, double a) {
    a = vga_ic_clamp01(a);
    *r = 255.0 - (255.0 - *r) * (1.0 - (sr / 255.0) * a);
    *g = 255.0 - (255.0 - *g) * (1.0 - (sg / 255.0) * a);
    *b = 255.0 - (255.0 - *b) * (1.0 - (sb / 255.0) * a);
}

static inline void vga_ic_blend(double *r, double *g, double *b, double sr, double sg, double sb, double a) {
    a = vga_ic_clamp01(a);
    double ia = 1.0 - a;
    *r = *r * ia + sr * a;
    *g = *g * ia + sg * a;
    *b = *b * ia + sb * a;
}

static inline double vga_ic_sd_rrect(double px, double py, double cx, double cy, double hx, double hy, double rad) {
    double qx = fabs(px - cx) - hx + rad;
    double qy = fabs(py - cy) - hy + rad;
    double ox = (qx > 0.0) ? qx : 0.0;
    double oy = (qy > 0.0) ? qy : 0.0;
    double mx = (qx > qy) ? qx : qy;
    return vga_sdf_corner_len(ox, oy) + ((mx < 0.0) ? mx : 0.0) - rad;
}

static const uint32_t *vga_get_studio_icon_argb(int phys_sz) {
    static int      s_sz[8]  = {0};
    static uint32_t *s_buf[8] = {NULL};
    static int      s_next   = 0;
    if (phys_sz <= 0) {
        for (int i = 0; i < 8; ++i) {
            free(s_buf[i]);
            s_buf[i] = NULL;
            s_sz[i] = 0;
        }
        s_next = 0;
        return NULL;
    }
    if (phys_sz < 12) phys_sz = 12;
    if (phys_sz > 256) phys_sz = 256;
    for (int i = 0; i < 8; ++i) {
        if (s_sz[i] == phys_sz && s_buf[i] != NULL) return s_buf[i];
    }

    uint32_t *out = (uint32_t *)calloc((size_t)phys_sz * (size_t)phys_sz, sizeof(uint32_t));
    if (!out) return NULL;

    const int show_arcs = (phys_sz >= 26) ? 1 : 0;
    static const double bars_arc[5][11] = {
        {18.6, 2.20,  6.8, 255,154,212, 236, 64,150, 255, 77},
        {25.3, 2.20, 13.4, 245,182,255, 168, 85,247, 192,110},
        {32.0, 2.45, 19.2, 245,255,252,  45,212,191,  89,232},
        {38.7, 2.20, 13.4, 172,220,255,  99,102,241,  96,165},
        {45.4, 2.20,  6.8, 132,216,255,  37,104,238,  56,189}
    };
    static const double bars_g_b[5] = {166.0, 255.0, 198.0, 250.0, 248.0};
    static const double bars_sm_x[5] = {14.0, 23.0, 32.0, 41.0, 50.0};
    static const double bars_sm_hw[5] = {2.15, 2.15, 2.35, 2.15, 2.15};
    static const double bars_sm_hh[5] = {7.5, 14.5, 20.5, 14.5, 7.5};

    const int ss = (phys_sz <= 40) ? 3 : 2;
    const double inv_ss2 = 1.0 / (double)(ss * ss);
    const double px_scale = (double)(phys_sz * ss) / 64.0;
    const double aa = 0.85 / px_scale;
    const double half_ang = 0.52;
    const double sc_x = cos(half_ang), sc_y = sin(half_ang);

    for (int py = 0; py < phys_sz; ++py) {
        for (int px = 0; px < phys_sz; ++px) {
            double acc_r = 0.0, acc_g = 0.0, acc_b = 0.0, acc_a = 0.0;
            for (int sy = 0; sy < ss; ++sy) {
                double y = ((double)(py * ss + sy) + 0.5) / px_scale;
                for (int sx = 0; sx < ss; ++sx) {
                    double x = ((double)(px * ss + sx) + 0.5) / px_scale;
                    double d_outer = vga_ic_sd_rrect(x, y, 32.0, 32.0, 29.8, 29.8, 15.0);
                    double cov = vga_ic_clamp01(0.5 - d_outer / (2.0 * aa));
                    if (cov <= 0.001) continue;

                    double vy = vga_ic_clamp01(y / 64.0);
                    double cr = 22.0 + (10.0 - 22.0) * vy;
                    double cg = 26.0 + (12.0 - 26.0) * vy;
                    double cb = 46.0 + (22.0 - 46.0) * vy;

                    double dp = 1.0 - vga_ic_clamp01(sqrt((x - 11.5) * (x - 11.5) + (y - 13.0) * (y - 13.0)) / 43.0);
                    double db_rad = 1.0 - vga_ic_clamp01(sqrt((x - 52.5) * (x - 52.5) + (y - 51.0) * (y - 51.0)) / 43.0);
                    double dc = 1.0 - vga_ic_clamp01(sqrt((x - 32.0) * (x - 32.0) + (y - 32.0) * (y - 32.0)) / 26.0);
                    vga_ic_add_glow(&cr, &cg, &cb, 255.0, 72.0, 160.0, dp * dp * 0.64);
                    vga_ic_add_glow(&cr, &cg, &cb, 48.0, 164.0, 255.0, db_rad * db_rad * 0.64);
                    vga_ic_add_glow(&cr, &cg, &cb, 139.0, 110.0, 255.0, dc * dc * 0.24);

                    double d_ring = fabs(sqrt((x - 32.0) * (x - 32.0) + (y - 32.0) * (y - 32.0)) - 24.4);
                    if (d_ring < 1.0) {
                        vga_ic_add_glow(&cr, &cg, &cb, 220.0, 232.0, 255.0, (1.0 - d_ring) * 0.08);
                    }

                    if (show_arcs) {
                        for (int s_idx = 0; s_idx < 2; ++s_idx) {
                            double side = (s_idx == 0) ? -1.0 : 1.0;
                            double dx = (x - 32.0) * side;
                            double dy = fabs(y - 32.0);
                            double ang = atan2(dy, dx);
                            double u_arc, d_arc;
                            if (ang <= half_ang) {
                                u_arc = ang / half_ang;
                                double ht = 1.30 * (1.0 - 0.38 * u_arc * u_arc);
                                d_arc = fabs(sqrt(dx * dx + dy * dy) - 24.4) - ht;
                            } else {
                                u_arc = 1.0;
                                double ht = 1.30 * 0.62;
                                double ex = dx - 24.4 * sc_x, ey = dy - 24.4 * sc_y;
                                d_arc = sqrt(ex * ex + ey * ey) - ht;
                            }
                            if (d_arc < 5.5) {
                                double u2 = u_arc * u_arc;
                                double aglow = exp(-((d_arc > 0.0) ? d_arc : 0.0) * 0.62) * 0.26 * (1.0 - 0.35 * u2);
                                double acov = vga_ic_clamp01(0.5 - d_arc / (2.0 * aa)) * (1.0 - 0.12 * u2);
                                if (s_idx == 0) {
                                    vga_ic_add_glow(&cr, &cg, &cb, 255.0, 77.0, 166.0, aglow);
                                    if (acov > 0.0) {
                                        double ar = 255.0 + (246.0 - 255.0) * u2;
                                        double ag = 192.0 + (88.0 - 192.0) * u2;
                                        double ab = 228.0 + (170.0 - 228.0) * u2;
                                        vga_ic_blend(&cr, &cg, &cb, ar, ag, ab, acov);
                                    }
                                } else {
                                    vga_ic_add_glow(&cr, &cg, &cb, 56.0, 189.0, 248.0, aglow);
                                    if (acov > 0.0) {
                                        double ar = 188.0 + (52.0 - 188.0) * u2;
                                        double ag = 234.0 + (164.0 - 234.0) * u2;
                                        double ab = 255.0;
                                        vga_ic_blend(&cr, &cg, &cb, ar, ag, ab, acov);
                                    }
                                }
                            }
                        }
                    }

                    for (int i = 0; i < 5; ++i) {
                        double bx  = show_arcs ? bars_arc[i][0] : bars_sm_x[i];
                        double bhw = show_arcs ? bars_arc[i][1] : bars_sm_hw[i];
                        double bhh = show_arcs ? bars_arc[i][2] : bars_sm_hh[i];
                        double db = vga_ic_sd_rrect(x, y, bx, 32.0, bhw, bhh, bhw);
                        if (db < 6.5) {
                            double bglow = exp(-((db > 0.0) ? db : 0.0) * 0.55) * 0.28;
                            vga_ic_add_glow(&cr, &cg, &cb, bars_arc[i][9], bars_arc[i][10], bars_g_b[i], bglow);
                            double bcov = vga_ic_clamp01(0.5 - db / (2.0 * aa));
                            if (bcov > 0.0) {
                                double bt = vga_ic_clamp01((y - (32.0 - bhh)) / (2.0 * bhh));
                                double br = bars_arc[i][3] + (bars_arc[i][6] - bars_arc[i][3]) * bt;
                                double bg = bars_arc[i][4] + (bars_arc[i][7] - bars_arc[i][4]) * bt;
                                double bb = bars_arc[i][5] + (bars_arc[i][8] - bars_arc[i][5]) * bt;
                                double gleam = (1.0 - vga_ic_clamp01(bt / 0.35)) * (1.0 - vga_ic_clamp01(fabs(x - bx) / bhw) * 0.5) * 0.28;
                                vga_ic_blend(&br, &bg, &bb, 255.0, 255.0, 255.0, gleam);
                                vga_ic_blend(&cr, &cg, &cb, br, bg, bb, bcov);
                            }
                        }
                    }

                    double bw_half = (phys_sz >= 32) ? 0.72 : 1.15;
                    double d_rim = fabs(d_outer + bw_half) - bw_half;
                    double rim_cov = vga_ic_clamp01(0.5 - d_rim / (2.0 * aa));
                    if (rim_cov > 0.0) {
                        double gt = vga_ic_clamp01(((x - 3.0) + (y - 3.0) * 0.85) / 106.0);
                        double rr, rg, rb;
                        if (gt < 0.5) {
                            double u = gt * 2.0;
                            rr = 252.0 + (148.0 - 252.0) * u;
                            rg = 96.0  + (112.0 - 96.0)  * u;
                            rb = 174.0 + (255.0 - 174.0) * u;
                        } else {
                            double u = (gt - 0.5) * 2.0;
                            rr = 148.0 + (62.0 - 148.0)  * u;
                            rg = 112.0 + (182.0 - 112.0) * u;
                            rb = 255.0;
                        }
                        double top_spec = (1.0 - vga_ic_clamp01((y - 2.2) / 12.0)) * 0.38;
                        vga_ic_blend(&rr, &rg, &rb, 255.0, 255.0, 255.0, top_spec);
                        vga_ic_blend(&cr, &cg, &cb, rr, rg, rb, rim_cov * 0.88);
                    }

                    acc_r += cr * cov;
                    acc_g += cg * cov;
                    acc_b += cb * cov;
                    acc_a += cov;
                }
            }
            if (acc_a > 0.002) {
                uint32_t sr = (uint32_t)(acc_r / acc_a + 0.5); if (sr > 255U) sr = 255U;
                uint32_t sg = (uint32_t)(acc_g / acc_a + 0.5); if (sg > 255U) sg = 255U;
                uint32_t sb = (uint32_t)(acc_b / acc_a + 0.5); if (sb > 255U) sb = 255U;
                uint32_t sa = (uint32_t)(acc_a * inv_ss2 * 255.0 + 0.5); if (sa > 255U) sa = 255U;
                out[py * phys_sz + px] = (sa << 24) | (sr << 16) | (sg << 8) | sb;
            }
        }
    }

    int slot = s_next & 7;
    s_next++;
    if (s_buf[slot]) free(s_buf[slot]);
    s_buf[slot] = out;
    s_sz[slot] = phys_sz;
    return out;
}

static inline void vga_free_studio_icon_cache(void) {
    (void)vga_get_studio_icon_argb(0);
}

static void draw_app_icon_badge(VgaCtx hdc, int x, int y, int sz, const ThemePal *pal) {
    (void)hdc; (void)pal;
    if (!g_px || sz <= 4) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x);
    int py0 = vga_sx((double)y);
    int psz = vga_sx((double)sz);
    if (psz < 12) psz = 12;
    const uint32_t *ibuf = vga_get_studio_icon_argb(psz);
    if (!ibuf) return;
    for (int iy = 0; iy < psz; ++iy) {
        int dy = py0 + iy;
        if (dy < g_clip_y0 || dy >= g_clip_y1) continue;
        const uint32_t *srow = ibuf + iy * psz;
        for (int ix = 0; ix < psz; ++ix) {
            int dx = px0 + ix;
            if (dx < g_clip_x0 || dx >= g_clip_x1) continue;
            uint32_t p = srow[ix];
            uint32_t sa = (p >> 24) & 0xFFU;
            if (sa == 0U) continue;
            blend_px_raw(dx, dy, (p >> 16) & 0xFFU, (p >> 8) & 0xFFU, p & 0xFFU, (double)sa / 255.0);
        }
    }
}

static void clear_hits(void) { g_n_hits = 0; g_hit_clip_on = 0; }

static int add_hit(int x, int y, int w, int h, int act, int param, int in_header) {
    if (g_n_hits >= MAX_HITS) return -1;
    if (g_hit_clip_on && !in_header) {
        int y0 = (y > g_hit_clip_y0) ? y : g_hit_clip_y0;
        int y1 = (y + h < g_hit_clip_y1) ? (y + h) : g_hit_clip_y1;
        if (y1 <= y0) return -1;
        y = y0;
        h = y1 - y0;
    }
    int idx = g_n_hits++;
    g_hits[idx].x = x; g_hits[idx].y = y; g_hits[idx].w = w; g_hits[idx].h = h;
    g_hits[idx].act = act; g_hits[idx].param = param; g_hits[idx].in_header = in_header;
    return idx;
}

static int find_hit_at(int mx, int my) {
    for (int i = g_n_hits - 1; i >= 0; --i) {
        const HitRect *r = &g_hits[i];
        if (!vga_modal_active() && !r->in_header && my < g_header_h) continue;
        if (mx >= r->x && mx < r->x + r->w && my >= r->y && my < r->y + r->h) return i;
    }
    return -1;
}

/* Keep frameless Minimize / Maximize / Close circles reachable above modal backdrops */
static void rebind_window_control_hits(int W) {
    int rx = W - 12;
    add_hit(rx - 28, 12, 28, 28, ACT_WIN_CLOSE, 0, 1);
    rx -= 34;
    add_hit(rx - 28, 12, 28, 28, ACT_WIN_MAX, 0, 1);
    rx -= 34;
    add_hit(rx - 28, 12, 28, 28, ACT_WIN_MIN, 0, 1);
}

static void draw_btn(
    VgaCtx hdc, int x, int y, int w, int h, int rad, const char *label, int icon_id,
    uint32_t bg, uint32_t bg_hov, uint32_t border, int bw, uint32_t txt_col,
    VgaFont fnt, int act, int param, int in_header, int enabled
) {
    int idx = enabled ? add_hit(x, y, w, h, act, param, in_header) : -1;
    int hov = (idx >= 0 && g_hover_idx == idx);
    int pressed = (idx >= 0 && g_down_idx == idx && hov);
    uint32_t fill = pressed ? blend_rgb(bg_hov, rgb(0, 0, 0), 0.16) : (hov ? bg_hov : bg);
    int dy = pressed ? 1 : 0;
    uint32_t top_c = enabled ? blend_rgb(fill, rgb(255, 255, 255), 0.06) : fill;
    uint32_t bot_c = enabled ? blend_rgb(fill, rgb(0, 0, 0), 0.07) : fill;
    gdi_round_rect_grad(hdc, x, y + dy, w, h, rad, top_c, bot_c, border, bw, -1);
    if (icon_id > 0 && (!label || !label[0])) {
        draw_adw_icon(hdc, icon_id, x + w / 2, y + dy + h / 2, txt_col, fill);
    } else if (icon_id > 0) {
        draw_adw_icon(hdc, icon_id, x + 13, y + dy + h / 2, txt_col, fill);
        gdi_draw_rect_w(hdc, x + 22, y + dy, w - 27, h, label, fnt, txt_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    } else {
        gdi_draw_rect_w(hdc, x + 8, y + dy, w - 16, h, label, fnt, txt_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

#endif /* VGA_CANVAS_H */
