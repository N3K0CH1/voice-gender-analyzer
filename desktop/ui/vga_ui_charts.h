#ifndef VGA_UI_CHARTS_H
#define VGA_UI_CHARTS_H

#include "vga_canvas.h"

static void draw_tooltip_card(VgaCtx hdc, int ax, int ay, int cx0, int cy0, int cx1, int cy1, const char *l1, const char *l2, const ThemePal *pal) {
    int w1 = gdi_measure_text_w(hdc, l1 ? l1 : "", g_fnt_small);
    int w2 = (l2 && l2[0]) ? gdi_measure_text_w(hdc, l2, g_fnt_small) : 0;
    int bw = ((w1 > w2) ? w1 : w2) + 24;
    if (bw < 165) bw = 165;
    int max_bw = (cx1 - cx0) - 16;
    if (max_bw > 40 && bw > max_bw) bw = max_bw;
    int bh = (l2 && l2[0]) ? 44 : 28;
    int bx = ax + 12;
    if (bx + bw > cx1 - 8) bx = ax - bw - 12;
    if (bx < cx0 + 8) bx = cx0 + 8;
    int by = ay - bh / 2;
    if (by < cy0 + 8) by = cy0 + 8;
    if (by + bh > cy1 - 8) by = cy1 - bh - 8;
    gdi_round_rect(hdc, bx, by, bw, bh, 8, pal->card_bg, pal->mint, 1);
    gdi_draw_rect_w(hdc, bx + 10, by + 6, bw - 20, 16, l1 ? l1 : "", g_fnt_small, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (l2 && l2[0]) gdi_draw_rect_w(hdc, bx + 10, by + 23, bw - 20, 16, l2, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
}

static inline int vga_mouse_in_clip(void) {
    return !g_hit_clip_on || (g_mouse_y >= g_hit_clip_y0 && g_mouse_y < g_hit_clip_y1);
}

static void draw_pitch_timeline(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_pt = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 90, y + 32, 180, pal->female_glow, dark_pt ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 90, y + h - 24, 180, pal->male_glow, dark_pt ? 0.08 : 0.11);
    int ml = 60, mr = 24, mt = 34, mb = 32;
    int pw = w - ml - mr, ph = h - mt - mb;
    int px0 = x + ml, py0 = y + mt;
    if (pw < 40 || ph < 40) return;

    double f_lo = 60.0, f_hi = 340.0;
    double curve_end = (r->n_pitch_curve > 0) ? r->pitch_curve[r->n_pitch_curve - 1].t : 0.0;
    double t_max = (r->analyzed_duration_s > curve_end) ? r->analyzed_duration_s : curve_end;
    if (!g_painting_export && vga_play_total_dur_s_locked() > t_max) t_max = vga_play_total_dur_s_locked();
    if (t_max < 0.5) t_max = 0.5;

    if (!g_painting_export) {
        g_pitch_plot_x = px0;
        g_pitch_plot_w = pw;
        g_pitch_plot_tmax = t_max;
        add_hit(px0, py0, pw, ph, ACT_SEEK_PITCH_PLOT, 0, 0);
    }

    /* 3 shaded frequency bands (alpha-blended so studio gradient & radiance shine through) */
    const struct { double lo, hi; uint32_t col, fg; double al; int k; } bands[3] = {
        {85.0,  150.0, pal->male,    pal->male,    dark_pt ? 0.13 : 0.11, U_BAND_M},
        {150.0, 175.0, pal->overlap, pal->overlap, dark_pt ? 0.13 : 0.12, U_BAND_N},
        {175.0, 260.0, pal->female,  pal->female,  dark_pt ? 0.13 : 0.11, U_BAND_F}
    };
    for (int b = 0; b < 3; ++b) {
        int y1 = py0 + (int)(ph * (1.0 - (bands[b].hi - f_lo) / (f_hi - f_lo)));
        int y2 = py0 + (int)(ph * (1.0 - (bands[b].lo - f_lo) / (f_hi - f_lo)));
        gdi_fill_rect_alpha(hdc, px0, y1, pw, y2 - y1, bands[b].col, bands[b].al);
    }

    /* Subtle P25-P75 interquartile comfort zone band */
    if (r->f0_p25 >= f_lo && r->f0_p75 <= f_hi && r->f0_p75 > r->f0_p25 + 2.0) {
        int y_q3 = py0 + (int)(ph * (1.0 - (r->f0_p75 - f_lo) / (f_hi - f_lo)));
        int y_q1 = py0 + (int)(ph * (1.0 - (r->f0_p25 - f_lo) / (f_hi - f_lo)));
        if (y_q1 > y_q3) {
            gdi_fill_rect_alpha(hdc, px0, y_q3, pw, y_q1 - y_q3, pal->primary_bg, dark_pt ? 0.09 : 0.08);
        }
    }

    const int fgrids[7] = {80, 120, 160, 200, 240, 280, 320};
    for (int i = 0; i < 7; ++i) {
        int yg = py0 + (int)(ph * (1.0 - ((double)fgrids[i] - f_lo) / (f_hi - f_lo)));
        gdi_line(hdc, px0, yg, px0 + pw, yg, pal->grid, 1);
        char buf[16]; snprintf(buf, sizeof(buf), "%d Hz", fgrids[i]);
        gdi_text_w(hdc, x + 8, yg - 7, buf, g_fnt_small, pal->muted);
    }
    double t_step = (t_max <= 16.0) ? 1.0 : ((t_max <= 35.0) ? 2.0 : 5.0);
    for (double tc = 0.0; tc <= t_max + 0.01; tc += t_step) {
        int xt = px0 + (int)(pw * (tc / t_max));
        gdi_line(hdc, xt, py0, xt, py0 + ph, pal->grid, 1);
        char buf[16]; snprintf(buf, sizeof(buf), "%.0fs", tc);
        gdi_text_w(hdc, xt - 8, py0 + ph + 6, buf, g_fnt_small, pal->muted);
    }

    /* Translucent played-region wash: preserves 100% of pitch bands, labels, IQR zone & grid lines */
    double play_s = (!g_painting_export && g_play_n > 0) ? vga_get_play_pos_s_locked() : 0.0;
    int show_playhead = (!g_painting_export && g_play_n > 0 && (g_playing || play_s > 0.015));
    int play_x = px0 + (int)(vga_clamp(play_s / t_max, 0.0, 1.0) * (double)pw);
    if (show_playhead && play_x > px0 + 1) {
        gdi_fill_rect_alpha(hdc, px0, py0, play_x - px0, ph, pal->mint, dark_pt ? 0.055 : 0.075);
        int trail_w = (play_x - px0 < 20) ? (play_x - px0) : 20;
        if (trail_w > 2) {
            gdi_fill_rect_alpha(hdc, play_x - trail_w, py0, trail_w, ph, pal->mint, dark_pt ? 0.050 : 0.065);
        }
    }

    /* Smooth speech loudness silhouette along bottom */
    double max_r = 0.05;
    for (int i = 0; i < r->n_pitch_curve; ++i) {
        if (r->pitch_curve[i].rms > max_r) max_r = r->pitch_curve[i].rms;
    }
    uint32_t env_col = blend_rgb(pal->chart_bg, pal->mint, 0.34);
    uint32_t env_top = blend_rgb(pal->chart_bg, pal->mint, 0.58);
    int step_pts = (r->n_pitch_curve > pw / 2) ? (r->n_pitch_curve / (pw / 2 > 1 ? pw / 2 : 1)) : 1;
    if (step_pts < 1) step_pts = 1;
    double prev_ex = -1.0, prev_ey = (double)(py0 + ph);
    for (int i = 0; i < r->n_pitch_curve; i += step_pts) {
        double rx = (double)px0 + (double)pw * (r->pitch_curve[i].t / t_max);
        double eh = (r->pitch_curve[i].rms / max_r) * ((double)ph * 0.21);
        double ey = (double)(py0 + ph) - eh;
        if (eh > 0.8) gdi_line_aa(rx, (double)(py0 + ph), rx, ey, env_col, 2.6, 0.85);
        if (prev_ex >= 0.0 && eh > 0.8) gdi_line_aa(prev_ex, prev_ey, rx, ey, env_top, 1.3, 0.70);
        prev_ex = rx; prev_ey = ey;
    }

    /* Dual-pass Glowing Anti-Aliased Pitch Contour (soft halo + crisp core) */
    int hv_in = !g_painting_export && !vga_modal_active() && vga_mouse_in_clip() &&
                (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    for (int pass = 0; pass < 2; ++pass) {
        int pv = 0;
        double lx = 0.0, ly = 0.0, pt_t = 0.0, pt_f = 0.0;
        double lw = (pass == 0) ? 5.2 : 2.4;
        double la = (pass == 0) ? 0.20 : 0.98;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            double f0 = r->pitch_curve[i].f0, t = r->pitch_curve[i].t;
            if (!(f0 >= f_lo && f0 <= f_hi) || !isfinite(t)) { pv = 0; continue; }
            double px = (double)px0 + (double)pw * (t / t_max);
            double py = (double)py0 + (double)ph * (1.0 - (f0 - f_lo) / (f_hi - f_lo));
            uint32_t col = (f0 >= VGA_PITCH_BAND_FEMALE_LO) ? pal->female : ((f0 <= VGA_PITCH_BAND_MALE_HI) ? pal->male : pal->overlap);
            if (pv && (t - pt_t) <= 0.045 && fabs(f0 - pt_f) < 60.0) {
                gdi_line_aa(lx, ly, px, py, col, lw, la);
            } else if (pass == 1) {
                gdi_circle_f(px, py, 2.2, col, col, 0.0, 0.96);
            }
            lx = px; ly = py; pt_t = t; pt_f = f0; pv = 1;
        }
    }

    /* Clean band micro-badges (Neutral Overlap right-aligned; subtle translucent backing prevents contour clash) */
    for (int b = 0; b < 3; ++b) {
        int y1 = py0 + (int)(ph * (1.0 - (bands[b].hi - f_lo) / (f_hi - f_lo)));
        int y2 = py0 + (int)(ph * (1.0 - (bands[b].lo - f_lo) / (f_hi - f_lo)));
        const char *blbl = vga_ui(li, bands[b].k);
        int bw_l = gdi_measure_text_w(hdc, blbl, g_fnt_small) + 12;
        if (bw_l > pw - 16) bw_l = pw - 16;
        int bx_l = (b == 1) ? (px0 + pw - bw_l - 6) : (px0 + 6);
        int by_l = (b == 1) ? (y1 + ((y2 - y1) - 16) / 2) : (y1 + 3);
        gdi_fill_rect_alpha(hdc, bx_l, by_l, bw_l, 16, pal->chart_bg, dark_pt ? 0.72 : 0.78);
        gdi_draw_rect_w(hdc, bx_l + 5, by_l, bw_l - 10, 16, blbl, g_fnt_small, bands[b].fg,
                        ((b == 1) ? DT_RIGHT : DT_LEFT) | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Dashed median reference line + crisp translucent label pill */
    if (r->f0_median >= f_lo && r->f0_median <= f_hi) {
        int ym = py0 + (int)(ph * (1.0 - (r->f0_median - f_lo) / (f_hi - f_lo)));
        gdi_dashed_line(hdc, px0, ym, px0 + pw, ym, pal->text);
        char note[16], mlbl[80];
        vga_hz_to_note(r->f0_median, note, sizeof(note));
        snprintf(mlbl, sizeof(mlbl), "%s: %.1f Hz (%s)", vga_ui(li, U_YOUR_MEDIAN), r->f0_median, note);
        int mw_lbl = gdi_measure_text_w(hdc, mlbl, g_fnt_small) + 16;
        if (mw_lbl < 110) mw_lbl = 110;
        if (mw_lbl > pw - 20) mw_lbl = pw - 20;
        int mx_lbl = px0 + pw - mw_lbl - 6;
        int my_lbl = (ym - 22 >= py0 + 2) ? (ym - 22) : (ym + 4);
        gdi_round_rect(hdc, mx_lbl, my_lbl, mw_lbl, 19, 14, blend_rgb(pal->card_bg, pal->chart_bg, 0.25), pal->card_border, 1);
        gdi_draw_rect_w(hdc, mx_lbl + 6, my_lbl, mw_lbl - 12, 19, mlbl, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }

    /* Chart title + interactive click-to-seek hint */
    gdi_text_w(hdc, px0, y + 9, vga_ui(li, U_CHART_PITCH_T), g_fnt_title, pal->text);
    if (!g_painting_export && pw >= 420) {
        gdi_draw_rect_w(hdc, px0 + pw / 2 - 20, y + 10, pw / 2 + 20, 18,
                        vga_desk_str(li, DS_CLICK_TIMELINE_HINT), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Live / Seeked Audio Playhead Overlay */
    if (show_playhead) {
        double pxf = (double)px0 + vga_clamp(play_s / t_max, 0.0, 1.0) * (double)pw;
        gdi_line_aa(pxf, (double)py0, pxf, (double)(py0 + ph), pal->mint, 5.5, 0.24);
        gdi_line_aa(pxf, (double)py0, pxf, (double)(py0 + ph), pal->needle, 2.0, 0.96);

        /* Highlight voiced F0 dot at current playhead position */
        double cur_f0 = -1.0;
        double best_dt = 0.065;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            if (r->pitch_curve[i].f0 < f_lo || r->pitch_curve[i].f0 > f_hi) continue;
            double dt = fabs(r->pitch_curve[i].t - play_s);
            if (dt < best_dt) {
                best_dt = dt;
                cur_f0 = r->pitch_curve[i].f0;
            }
        }
        if (cur_f0 >= f_lo && cur_f0 <= f_hi) {
            double pyf = (double)py0 + (double)ph * (1.0 - (cur_f0 - f_lo) / (f_hi - f_lo));
            uint32_t dcol = (cur_f0 >= VGA_PITCH_BAND_FEMALE_LO) ? pal->female : ((cur_f0 <= VGA_PITCH_BAND_MALE_HI) ? pal->male : pal->overlap);
            gdi_circle_f(pxf, pyf, 7.5, dcol, dcol, 0.0, 0.34);
            gdi_circle_f(pxf, pyf, 4.2, pal->needle, dcol, 2.0, 1.0);
        }

        char ph_lbl[48];
        if (cur_f0 >= f_lo && cur_f0 <= f_hi) {
            snprintf(ph_lbl, sizeof(ph_lbl), "%.2fs · %.0f Hz", play_s, cur_f0);
        } else {
            snprintf(ph_lbl, sizeof(ph_lbl), "%.2fs", play_s);
        }
        int plw = gdi_measure_text_w(hdc, ph_lbl, g_fnt_small) + 32;
        if (plw < 74) plw = 74;
        int plx = (int)pxf - plw / 2;
        if (plx < px0) plx = px0;
        if (plx + plw > px0 + pw) plx = px0 + pw - plw;
        gdi_round_rect(hdc, plx, py0 + 3, plw, 20, 16, pal->card_bg, pal->mint, 1);
        if (g_playing) {
            draw_adw_icon(hdc, 6, plx + 12, py0 + 13, pal->mint, pal->card_bg);
        } else {
            gdi_round_rect(hdc, plx + 9,  py0 + 9, 2, 8, 1, pal->mint, pal->mint, 0);
            gdi_round_rect(hdc, plx + 14, py0 + 9, 2, 8, 1, pal->mint, pal->mint, 0);
        }
        gdi_draw_rect_w(hdc, plx + 21, py0 + 3, plw - 27, 20, ph_lbl, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }

    /* Full-width Interactive Hover Scrub Guide & Tooltip (shows time & Hz whether playing or paused!) */
    if (hv_in) {
        double hv_t = vga_clamp((double)(g_mouse_x - px0) / (double)pw, 0.0, 1.0) * t_max;
        int hx = g_mouse_x;
        gdi_dashed_line(hdc, hx, py0, hx, py0 + ph, pal->primary_bg);
        int near_i = -1;
        double best_dt = 0.065;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            if (r->pitch_curve[i].f0 < f_lo || r->pitch_curve[i].f0 > f_hi) continue;
            double dt = fabs(r->pitch_curve[i].t - hv_t);
            if (dt < best_dt) { best_dt = dt; near_i = i; }
        }
        char l1[96], l2[80], note[16];
        int tip_y = g_mouse_y;
        if (near_i >= 0) {
            double f0 = r->pitch_curve[near_i].f0;
            tip_y = py0 + (int)(ph * (1.0 - (f0 - f_lo) / (f_hi - f_lo)));
            gdi_line_aa((double)px0, (double)tip_y, (double)hx, (double)tip_y, pal->mint, 1.0, 0.36);
            gdi_circle_f((double)hx, (double)tip_y, 8.0, pal->mint, pal->mint, 0.0, 0.24);
            gdi_circle(hdc, hx, tip_y, 5, pal->needle, pal->primary_bg, 2);
            vga_hz_to_note(f0, note, sizeof(note));
            snprintf(l1, sizeof(l1), "t = %.2fs  |  %.1f Hz (%s)", hv_t, f0, note);
        } else {
            double cur_hz = vga_clamp(f_hi - ((double)(g_mouse_y - py0) / (double)ph) * (f_hi - f_lo), f_lo, f_hi);
            gdi_line_aa((double)px0, (double)g_mouse_y, (double)(px0 + pw), (double)g_mouse_y, pal->primary_bg, 1.0, 0.28);
            gdi_circle_f((double)hx, (double)g_mouse_y, 3.6, pal->primary_bg, pal->needle, 1.2, 0.90);
            vga_hz_to_note(cur_hz, note, sizeof(note));
            snprintf(l1, sizeof(l1), vga_desk_str(li, DS_CURSOR_HZ_FMT), hv_t, cur_hz, note);
        }
        snprintf(l2, sizeof(l2), vga_desk_str(li, DS_PLAY_FROM_FMT), hv_t);
        draw_tooltip_card(hdc, hx, tip_y, x, y, x + w, y + h, l1, l2, pal);
    }
}

static void draw_pitch_histogram(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_ph = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 90, y + 40, 170, pal->male_glow, dark_ph ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 90, y + 40, 170, pal->female_glow, dark_ph ? 0.08 : 0.11);
    int ml = 60, mr = 24, mt = 30, mb = 34;
    int pw = w - ml - mr, ph = h - mt - mb;
    if (pw <= 0 || ph <= 0) return;
    int px0 = x + ml, py0 = y + mt;

    const double f_min = 60.0, f_max = 320.0;
    const int n_bins = 32;
    const double bw_hz = (f_max - f_min) / (double)n_bins;
    int counts[32];
    memset(counts, 0, sizeof(counts));
    int max_c = 1, tot_c = 0;
    for (int i = 0; i < r->n_modal_f0; ++i) {
        int b = (int)((r->modal_f0_values[i] - f_min) / bw_hz);
        if (b >= 0 && b < n_bins) { counts[b]++; tot_c++; if (counts[b] > max_c) max_c = counts[b]; }
    }
    if (tot_c == 0) tot_c = 1;

    /* Vertical grid lines behind bars */
    for (int fg = 80; fg <= 320; fg += 40) {
        int xg = px0 + (int)(pw * (((double)fg - f_min) / (f_max - f_min)));
        gdi_line(hdc, xg, py0, xg, py0 + ph, pal->grid, 1);
        char bl[16]; snprintf(bl, sizeof(bl), "%d", fg);
        gdi_text_w(hdc, xg - 10, py0 + ph + 6, bl, g_fnt_small, pal->muted);
    }

    int hv_bin = -1;
    int hv_in = !g_painting_export && !vga_modal_active() && vga_mouse_in_clip() && (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    if (hv_in) {
        double f_hv = f_min + ((double)(g_mouse_x - px0) / (double)pw) * (f_max - f_min);
        hv_bin = (int)((f_hv - f_min) / bw_hz);
        if (hv_bin < 0) hv_bin = 0;
        if (hv_bin >= n_bins) hv_bin = n_bins - 1;
    }

    /* Histogram bars over grid (clipped cleanly to baseline py0 + ph) */
    int sv_cx0 = g_clip_x0, sv_cy0 = g_clip_y0, sv_cx1 = g_clip_x1, sv_cy1 = g_clip_y1;
    int bar_y1 = vga_sx((double)(py0 + ph));
    if (bar_y1 < g_clip_y1) g_clip_y1 = bar_y1;
    for (int i = 0; i < n_bins; ++i) {
        if (counts[i] == 0 && i != hv_bin) continue;
        double fc = f_min + (i + 0.5) * bw_hz;
        uint32_t col = (fc >= VGA_PITCH_BAND_FEMALE_LO) ? pal->female : ((fc <= VGA_PITCH_BAND_MALE_HI) ? pal->male : pal->overlap);
        uint32_t fill = blend_rgb(pal->chart_bg, col, (i == hv_bin) ? 0.85 : 0.52);
        int bx1 = px0 + (int)(pw * ((i * bw_hz) / (f_max - f_min))) + 1;
        int bx2 = px0 + (int)(pw * (((i + 1) * bw_hz) / (f_max - f_min))) - 1;
        int bw_col = (bx2 - bx1 > 2) ? (bx2 - bx1) : 2;
        int bh = (int)((double)counts[i] / (double)max_c * (ph * 0.85));
        if (bh > 2) {
            gdi_round_rect(hdc, bx1, py0 + ph - bh, bw_col, bh + 4, 6, fill, fill, 0);
        } else if (bh > 0) {
            gdi_fill_rect(hdc, bx1, py0 + ph - bh, bw_col, bh, fill);
        }
    }
    g_clip_x0 = sv_cx0; g_clip_y0 = sv_cy0; g_clip_x1 = sv_cx1; g_clip_y1 = sv_cy1;
    gdi_line(hdc, px0, py0 + ph, px0 + pw, py0 + ph, pal->grid, 1);

    /* Overlaid Normal Curves (Typical Male ~120 Hz & Typical Female ~212 Hz) */
    const struct { double mu, sd; uint32_t col; int k; } curves[2] = {
        {120.0, 18.0, pal->male,   U_TYP_MALE},
        {212.0, 22.0, pal->female, U_TYP_FEMALE}
    };
    for (int c = 0; c < 2; ++c) {
        double lx = 0.0, ly = 0.0;
        for (int px_i = 0; px_i <= pw; px_i += 2) {
            double f = f_min + ((double)px_i / (double)pw) * (f_max - f_min);
            double z = (f - curves[c].mu) / curves[c].sd;
            double g = exp(-0.5 * z * z);
            double gx = (double)(px0 + px_i);
            double gy = (double)(py0 + ph) - g * (double)ph * 0.86;
            if (px_i > 0) gdi_line_aa(lx, ly, gx, gy, curves[c].col, 1.9, 0.96);
            lx = gx; ly = gy;
        }
        int cx = px0 + (int)(pw * ((curves[c].mu - f_min) / (f_max - f_min)));
        gdi_draw_rect_w(hdc, cx - 64, py0 + 2, 128, 16, vga_ui(li, curves[c].k), g_fnt_small, curves[c].col, DT_CENTER | DT_SINGLELINE);
    }

    if (r->f0_median >= f_min && r->f0_median <= f_max) {
        int xm = px0 + (int)(pw * ((r->f0_median - f_min) / (f_max - f_min)));
        gdi_line(hdc, xm, py0 + 18, xm, py0 + ph, pal->needle, 2);
    }

    char p10_s[64];
    snprintf(p10_s, sizeof(p10_s), "P10–P90: %.0f–%.0f Hz", r->f0_p10, r->f0_p90);
    int ht_w = gdi_measure_text_w(hdc, vga_ui(li, U_CHART_HIST), g_fnt_title) + 12;
    if (ht_w > pw - 120) ht_w = pw - 120;
    gdi_draw_rect_w(hdc, px0, y + 8, ht_w, 18, vga_ui(li, U_CHART_HIST), g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (pw - ht_w >= 110) {
        gdi_draw_rect_w(hdc, px0 + ht_w, y + 9, pw - ht_w, 16, p10_s, g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    if (hv_bin >= 0 && !g_painting_export) {
        double b_lo = f_min + hv_bin * bw_hz;
        char note[16], l1[64], l2[80];
        vga_hz_to_note(b_lo + 0.5 * bw_hz, note, sizeof(note));
        snprintf(l1, sizeof(l1), "%.0f–%.0f Hz (%s)", b_lo, b_lo + bw_hz, note);
        snprintf(l2, sizeof(l2), vga_desk_str(li, DS_HIST_FRAMES_FMT), counts[hv_bin], 100.0 * counts[hv_bin] / tot_c);
        draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x, y, x + w, y + h, l1, l2, pal);
    }
}

static void draw_vowel_space(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_vs = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 80, y + 40, 175, pal->female_glow, dark_vs ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 80, y + h - 36, 175, pal->male_glow, dark_vs ? 0.08 : 0.11);
    int ml = 54, mr = 22, mt = 36, mb = 42;
    int pw = w - ml - mr, ph = h - mt - mb;
    if (pw <= 0 || ph <= 0) return;
    int px0 = x + ml, py0 = y + mt;

    const double f1_min = 200.0, f1_max = 950.0, f2_min = 750.0, f2_max = 2600.0;
    #define V_X(f2) (px0 + (int)((1.0 - (vga_clamp((f2), f2_min, f2_max) - f2_min) / (f2_max - f2_min)) * pw))
    #define V_Y(f1) (py0 + (int)(((vga_clamp((f1), f1_min, f1_max) - f1_min) / (f1_max - f1_min)) * ph))

    for (int f1g = 300; f1g <= 900; f1g += 200) {
        int yg = V_Y(f1g);
        gdi_line(hdc, px0, yg, px0 + pw, yg, pal->grid, 1);
        char b[16]; snprintf(b, sizeof(b), "%d", f1g);
        gdi_text_w(hdc, x + 16, yg - 6, b, g_fnt_small, pal->muted);
    }
    const int f2gs[5] = {1000, 1400, 1800, 2200, 2500};
    for (int i = 0; i < 5; ++i) {
        int xg = V_X(f2gs[i]);
        gdi_line(hdc, xg, py0, xg, py0 + ph, pal->grid, 1);
        char b[16]; snprintf(b, sizeof(b), "%d", f2gs[i]);
        gdi_text_w(hdc, xg - 14, py0 + ph + 6, b, g_fnt_small, pal->muted);
    }

    /* Smooth anti-aliased Male & Female vowel triangles matching Linux Cairo */
    const double mx_tri[3] = {(double)V_X(2250), (double)V_X(1200), (double)V_X(920)};
    const double my_tri[3] = {(double)V_Y(280),  (double)V_Y(680),  (double)V_Y(310)};
    const double fx_tri[3] = {(double)V_X(2600), (double)V_X(1400), (double)V_X(1020)};
    const double fy_tri[3] = {(double)V_Y(320),  (double)V_Y(800),  (double)V_Y(350)};
    for (int pass = 0; pass < 2; ++pass) {
        const double *txp = (pass == 0) ? mx_tri : fx_tri;
        const double *typ = (pass == 0) ? my_tri : fy_tri;
        uint32_t col = (pass == 0) ? pal->male : pal->female;
        gdi_fill_polygon_aa(txp, typ, 3, col, 0.14);
        for (int e = 0; e < 3; ++e) {
            int ne = (e + 1) % 3;
            gdi_line_aa(txp[e], typ[e], txp[ne], typ[ne], col, 1.8, 0.92);
        }
    }
    int hv_in = !g_painting_export && !vga_modal_active() && vga_mouse_in_clip() && (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    int best_i = -1, best_d = 999999;
    for (int i = 0; i < r->n_vowel_points; ++i) {
        int vx = V_X(r->vowel_points[i].f2), vy = V_Y(r->vowel_points[i].f1);
        gdi_circle_f((double)vx + 0.5, (double)vy + 0.5, 2.8, pal->mint, pal->mint, 0.0, 0.78);
        if (hv_in) {
            int d = (vx - g_mouse_x) * (vx - g_mouse_x) + (vy - g_mouse_y) * (vy - g_mouse_y);
            if (d < best_d) { best_d = d; best_i = i; }
        }
    }

    /* Corner vowel markers rendered above scatter dots in crisp micro-pills */
    const struct { double f2, f1; const char *s; } vcorners[3] = {
        {2540.0, 250.0, "/i/"},
        {1340.0, 845.0, "/a/"},
        {860.0,  310.0, "/u/"}
    };
    for (int vc_i = 0; vc_i < 3; ++vc_i) {
        int vcx = V_X(vcorners[vc_i].f2) - 13;
        int vcy = V_Y(vcorners[vc_i].f1) - 8;
        if (vcx < px0 + 4) vcx = px0 + 4;
        if (vcx + 26 > px0 + pw - 4) vcx = px0 + pw - 30;
        if (vcy < py0 + 4) vcy = py0 + 4;
        if (vcy + 17 > py0 + ph - 4) vcy = py0 + ph - 21;
        gdi_round_rect(hdc, vcx, vcy, 26, 17, 8, pal->card_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, vcx, vcy, 26, 17, vcorners[vc_i].s, g_fnt_small, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    if (r->n_vowel_points == 0) {
        const char *es = vga_ui(li, U_NOT_MEASURED);
        int ew = gdi_measure_text_w(hdc, es, g_fnt_small) + 26;
        if (ew < 120) ew = 120;
        if (ew > pw - 20) ew = pw - 20;
        gdi_round_rect(hdc, px0 + (pw - ew) / 2, py0 + ph / 2 - 12, ew, 24, 18, pal->sec_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, px0 + (pw - ew) / 2, py0 + ph / 2 - 12, ew, 24, es, g_fnt_small, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    if (r->f1_open_median > 0.0 && r->f2_median > 0.0) {
        int mx = V_X(r->f2_median), my = V_Y(r->f1_open_median);
        gdi_circle_f((double)mx, (double)my, 9.5, pal->mint, pal->mint, 0.0, 0.28);
        gdi_circle(hdc, mx, my, 5, pal->needle, pal->mint, 2);
        char olbl[48];
        snprintf(olbl, sizeof(olbl), vga_desk_str(li, DS_OPEN_F1_FMT), r->f1_open_median);
        int ow = gdi_measure_text_w(hdc, olbl, g_fnt_small) + 16;
        if (ow < 86) ow = 86;
        if (ow > pw - 12) ow = pw - 12;
        int ox = mx - ow / 2;
        if (ox < px0 + 4) ox = px0 + 4;
        if (ox + ow > px0 + pw - 4) ox = px0 + pw - 4 - ow;
        int oy = (my - 26 >= py0 + 4) ? (my - 26) : (my + 9);
        gdi_round_rect(hdc, ox, oy, ow, 19, 12, pal->card_bg, pal->mint, 1);
        gdi_draw_rect_w(hdc, ox + 5, oy, ow - 10, 19, olbl, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Header title + clean top-right Male / Female triangle legend */
    const char *vt_s = vga_ui(li, U_CHART_VOWEL);
    const char *tm_s = vga_ui(li, U_TYP_MALE);
    const char *tf_s = vga_ui(li, U_TYP_FEMALE);
    int vt_w = gdi_measure_text_w(hdc, vt_s, g_fnt_title) + 10;
    int tm_w = gdi_measure_text_w(hdc, tm_s, g_fnt_small) + 16;
    int tf_w = gdi_measure_text_w(hdc, tf_s, g_fnt_small) + 16;
    if (pw - vt_w >= tm_w + tf_w + 14) {
        gdi_text_w(hdc, px0, y + 8, vt_s, g_fnt_title, pal->text);
        int lx_f = px0 + pw - tf_w;
        int lx_m = lx_f - tm_w - 8;
        gdi_circle_f((double)(lx_m + 5), (double)(y + 16), 3.6, pal->male, pal->male, 0.0, 1.0);
        gdi_text_w(hdc, lx_m + 12, y + 9, tm_s, g_fnt_small, pal->male);
        gdi_circle_f((double)(lx_f + 5), (double)(y + 16), 3.6, pal->female, pal->female, 0.0, 1.0);
        gdi_text_w(hdc, lx_f + 12, y + 9, tf_s, g_fnt_small, pal->female);
    } else {
        gdi_draw_rect_w(hdc, px0, y + 8, pw, 18, vt_s, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        int ly_leg = py0 + ph - 44;
        int leg_w = (tm_w > tf_w ? tm_w : tf_w) + 12;
        gdi_round_rect(hdc, px0 + 6, ly_leg - 3, leg_w, 36, 8, pal->card_bg, pal->card_border, 1);
        gdi_text_w(hdc, px0 + 12, ly_leg, tm_s, g_fnt_small, pal->male);
        gdi_text_w(hdc, px0 + 12, ly_leg + 16, tf_s, g_fnt_small, pal->female);
    }
    gdi_draw_rect_w(hdc, px0, y + h - 20, pw, 16, vga_ui(li, U_F2_AXIS), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    if (hv_in) {
        char l1[72], l2[72];
        if (best_i >= 0 && best_d <= 1936) {
            int vx = V_X(r->vowel_points[best_i].f2), vy = V_Y(r->vowel_points[best_i].f1);
            gdi_line_aa((double)px0, (double)vy, (double)vx, (double)vy, pal->mint, 1.0, 0.34);
            gdi_line_aa((double)vx, (double)vy, (double)vx, (double)(py0 + ph), pal->mint, 1.0, 0.34);
            gdi_circle_f((double)vx, (double)vy, 8.5, pal->mint, pal->mint, 0.0, 0.26);
            gdi_circle(hdc, vx, vy, 5, pal->mint, pal->needle, 2);
            snprintf(l1, sizeof(l1), vga_desk_str(li, DS_VOWEL_F1_FMT), r->vowel_points[best_i].f1);
            snprintf(l2, sizeof(l2), vga_desk_str(li, DS_VOWEL_F2_FMT), r->vowel_points[best_i].f2);
            draw_tooltip_card(hdc, vx, vy, x, y, x + w, y + h, l1, l2, pal);
        } else {
            double cur_f2 = f2_max - ((double)(g_mouse_x - px0) / (double)pw) * (f2_max - f2_min);
            double cur_f1 = f1_min + ((double)(g_mouse_y - py0) / (double)ph) * (f1_max - f1_min);
            gdi_line_aa((double)px0, (double)g_mouse_y, (double)(px0 + pw), (double)g_mouse_y, pal->primary_bg, 1.0, 0.26);
            gdi_line_aa((double)g_mouse_x, (double)py0, (double)g_mouse_x, (double)(py0 + ph), pal->primary_bg, 1.0, 0.26);
            gdi_circle_f((double)g_mouse_x, (double)g_mouse_y, 3.6, pal->primary_bg, pal->needle, 1.2, 0.90);
            snprintf(l1, sizeof(l1), vga_desk_str(li, DS_VOWEL_F1_FMT), cur_f1);
            snprintf(l2, sizeof(l2), vga_desk_str(li, DS_VOWEL_F2_FMT), cur_f2);
            draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x, y, x + w, y + h, l1, l2, pal);
        }
    }
    #undef V_X
    #undef V_Y
}

static void draw_vtl_ladder(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_vl = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 80, y + 40, 175, pal->female_glow, dark_vl ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 80, y + h - 36, 175, pal->male_glow, dark_vl ? 0.08 : 0.11);
    int ml = 56, mr = 24, mt = 40;
    int pw = w - ml - mr;
    if (pw <= 0) return;
    int px0 = x + ml;
    gdi_text_w(hdc, px0, y + 8, vga_ui(li, U_CHART_RES), g_fnt_title, pal->text);

    const struct { const char *id; double mn, fn, spk, top; } rows[4] = {
        {"F1", 500.0,  620.0,  r->f1_median, 1000.0},
        {"F2", 1420.0, 1720.0, r->f2_median, 2600.0},
        {"F3", 2480.0, 2900.0, r->f3_median, 3500.0},
        {"F4", 3480.0, 4050.0, r->f4_median, 4700.0}
    };
    int ladder_h = (int)((h - 140) * 0.95);
    if (ladder_h < 160) ladder_h = 160;
    int step = ladder_h / 4;
    int hv_row = -1;

    for (int i = 0; i < 4; ++i) {
        int ry = y + mt + i * step + step / 2;
        if (!g_painting_export && !vga_modal_active() && vga_mouse_in_clip() && g_mouse_x >= px0 - 20 && g_mouse_x <= px0 + pw && abs(g_mouse_y - ry) <= step / 2 - 2) {
            hv_row = i;
            gdi_round_rect(hdc, px0 - 6, ry - 18, pw + 12, 36, 6, blend_rgb(pal->chart_bg, pal->grid, 0.45), pal->grid, 0);
        }
        gdi_text_w(hdc, px0 - 34, ry - 7, rows[i].id, g_fnt_bold, pal->text);
        gdi_line(hdc, px0, ry, px0 + pw, ry, pal->grid, 3);

        int xm = px0 + (int)((rows[i].mn / rows[i].top) * pw);
        int xf = px0 + (int)((rows[i].fn / rows[i].top) * pw);
        gdi_circle(hdc, xm, ry, 5, pal->male, pal->male, 0);
        char mb[24], fb[24];
        snprintf(mb, sizeof(mb), "M:%.0f", rows[i].mn);
        snprintf(fb, sizeof(fb), "F:%.0f", rows[i].fn);
        gdi_draw_rect_w(hdc, xm - 64, ry - 20, 56, 14, mb, g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);
        gdi_circle(hdc, xf, ry, 5, pal->female, pal->female, 0);
        gdi_draw_rect_w(hdc, xf + 8, ry - 20, 56, 14, fb, g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);

        if (rows[i].spk > 0.0) {
            int xs = px0 + (int)(vga_clamp(rows[i].spk / rows[i].top, 0.02, 0.98) * pw);
            gdi_circle(hdc, xs, ry, 9, blend_rgb(pal->chart_bg, pal->mint, 0.35), pal->mint, 0);
            gdi_circle(hdc, xs, ry, 5, pal->needle, pal->needle, 0);
            char yb[32]; snprintf(yb, sizeof(yb), "%s: %.0f Hz", vga_ui(li, U_YOU_WORD), rows[i].spk);
            int yx = xs - 48;
            if (yx < px0 - 12) yx = px0 - 12;
            if (yx + 96 > px0 + pw + 12) yx = px0 + pw + 12 - 96;
            gdi_draw_rect_w(hdc, yx, ry + 8, 96, 15, yb, g_fnt_small, pal->mint, DT_CENTER | DT_SINGLELINE);
        }
    }

    int vy = y + mt + ladder_h + 24;
    gdi_text_w(hdc, px0, vy - 20, vga_ui(li, U_VTL_SUB), g_fnt_title, pal->text);
    const double v_lo = 13.0, v_hi = 19.0;
    #define VX_CM(cm) (px0 + (int)(vga_clamp(((cm) - v_lo) / (v_hi - v_lo), 0.0, 1.0) * pw))
    gdi_fill_rect(hdc, VX_CM(13.5), vy, VX_CM(15.4) - VX_CM(13.5), 14, blend_rgb(pal->chart_bg, pal->female, 0.35));
    gdi_fill_rect(hdc, VX_CM(15.4), vy, VX_CM(16.3) - VX_CM(15.4), 14, blend_rgb(pal->chart_bg, pal->overlap, 0.35));
    gdi_fill_rect(hdc, VX_CM(16.3), vy, VX_CM(18.5) - VX_CM(16.3), 14, blend_rgb(pal->chart_bg, pal->male, 0.35));
    for (int i = 0; i < 6; ++i) {
        double cm = 13.5 + i * 1.0;
        char b[20]; snprintf(b, sizeof(b), "%.1f cm", cm);
        gdi_draw_rect_w(hdc, VX_CM(cm) - 24, vy + 18, 48, 14, b, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    }
    if (r->vtl_cm > 0.0) {
        int xv = VX_CM(r->vtl_cm);
        gdi_round_rect(hdc, xv - 3, vy - 3, 6, 20, 2, pal->needle, pal->mint, 1);
        char vb[28]; snprintf(vb, sizeof(vb), "%.2f cm", r->vtl_cm);
        int vbw = gdi_measure_text_w(hdc, vb, g_fnt_small) + 18;
        if (vbw < 68) vbw = 68;
        int vbx = xv - vbw / 2;
        if (vbx < px0) vbx = px0;
        if (vbx + vbw > px0 + pw) vbx = px0 + pw - vbw;
        gdi_round_rect(hdc, vbx, vy + 33, vbw, 19, 12, pal->card_bg, pal->mint, 1);
        gdi_draw_rect_w(hdc, vbx, vy + 33, vbw, 19, vb, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    #undef VX_CM

    if (hv_row >= 0 && !g_painting_export) {
        char l1[48], l2[80];
        if (rows[hv_row].spk > 0.0) snprintf(l1, sizeof(l1), "%s: %.0f Hz", rows[hv_row].id, rows[hv_row].spk);
        else snprintf(l1, sizeof(l1), "%s: %s", rows[hv_row].id, vga_ui(li, U_NA));
        snprintf(l2, sizeof(l2), vga_desk_str(li, DS_NORM_FM_FMT), rows[hv_row].fn, rows[hv_row].mn);
        draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x, y, x + w, y + h, l1, l2, pal);
    }
}

/* 0 = female, 1 = male, 2 = nonbinary */
static int get_effective_profile_mode(void) {
    if (strcmp(g_identity, "female") == 0) return 0;
    if (strcmp(g_identity, "male") == 0) return 1;
    if (strcmp(g_identity, "nonbinary") == 0) return 2;
    if (g_res.male_pct >= 55.0) return 1;
    if (g_res.female_pct >= 55.0) return 0;
    return 2;
}

static __attribute__((noinline)) void draw_overview_radar(
    VgaCtx hdc, int x, int y, int w, int h, const ThemePal *pal, int li
) {
    gdi_radiance_card(hdc, x, y, w, h, 14, pal->card_bg, pal->card_border, 1, pal, 0.72);
    int mode = get_effective_profile_mode();
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t poly_col = (mode == 1) ? pal->male
        : ((mode == 2) ? (dark ? rgb(139, 92, 246) : rgb(124, 58, 237)) : pal->female);
    uint32_t glow_col = (mode == 1) ? pal->male_glow : ((mode == 2) ? pal->iris_glow : pal->female_glow);

    gdi_draw_rect_w(hdc, x + 12, y + 10, w - 24, 18,
                    vga_ui(li, U_RADAR_TITLE),
                    g_fnt_title, pal->text, DT_CENTER | DT_SINGLELINE);
    const char *sub_s = (mode == 1)
        ? vga_ui(li, U_RADAR_SUB_M)
        : ((mode == 2) ? vga_ui(li, U_RADAR_SUB_NB) : vga_ui(li, U_RADAR_SUB_F));
    gdi_draw_rect_w(hdc, x + 12, y + 29, w - 24, 15, sub_s, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);

    int cx = x + w / 2;
    int cy = (h > 250) ? (y + h / 2 + 14) : (y + 142);
    int rad = (w < 336) ? 54 : 64;
    gdi_radial_glow(cx, cy, rad + 30, glow_col, dark ? 0.16 : 0.20);

    double vals[5];
    int valid[5];
    double rx_pts[5], ry_pts[5];
    for (int k = 0; k < 5; ++k) {
        valid[k] = g_res.scores.has_prob[k];
        double pf = g_res.scores.probs[k];
        double rv = 0.08;
        if (!valid[k]) {
            vals[k] = 0.0;
        } else if (mode == 1) {
            vals[k] = 1.0 - pf;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        } else if (mode == 2) {
            vals[k] = 1.0 - fabs(pf - 0.5) * 2.0;
            if (vals[k] < 0.0) vals[k] = 0.0;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        } else {
            vals[k] = pf;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        }
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        rx_pts[k] = (double)cx + 0.5 + (double)rad * rv * cos(ang);
        ry_pts[k] = (double)cy + 0.5 + (double)rad * rv * sin(ang);
    }

    /* Smooth anti-aliased soft interior tint + crisp neutral grid rings */
    gdi_fill_polygon_aa(rx_pts, ry_pts, 5, poly_col, 0.28);

    for (int ring = 1; ring <= 4; ++ring) {
        double rf = (double)rad * ((double)ring * 0.25);
        double px0 = 0.0, py0 = 0.0, fx0 = 0.0, fy0 = 0.0;
        uint32_t gcol = (ring == 4) ? pal->muted : pal->grid;
        for (int k = 0; k < 5; ++k) {
            double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
            double vx = (double)cx + 0.5 + rf * cos(ang);
            double vy = (double)cy + 0.5 + rf * sin(ang);
            if (k == 0) { fx0 = vx; fy0 = vy; }
            else gdi_line_aa(px0, py0, vx, vy, gcol, (ring == 2) ? 1.2 : 1.0, (ring == 2) ? 0.92 : 0.80);
            px0 = vx; py0 = vy;
        }
        gdi_line_aa(px0, py0, fx0, fy0, gcol, (ring == 2) ? 1.2 : 1.0, (ring == 2) ? 0.92 : 0.80);
    }
    for (int k = 0; k < 5; ++k) {
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        gdi_line_aa((double)cx + 0.5, (double)cy + 0.5,
                    (double)cx + 0.5 + (double)rad * cos(ang),
                    (double)cy + 0.5 + (double)rad * sin(ang), pal->grid, 1.0, 0.80);
    }

    /* Dual-pass glowing profile polygon outline & vertices */
    for (int k = 0; k < 5; ++k) {
        int nk = (k + 1) % 5;
        gdi_line_aa(rx_pts[k], ry_pts[k], rx_pts[nk], ry_pts[nk], poly_col, 5.0, 0.22);
        gdi_line_aa(rx_pts[k], ry_pts[k], rx_pts[nk], ry_pts[nk], poly_col, 2.2, 0.98);
    }
    for (int k = 0; k < 5; ++k) {
        if (valid[k]) gdi_circle_f(rx_pts[k], ry_pts[k], 6.0, poly_col, poly_col, 0.0, 0.26);
        gdi_circle_f(rx_pts[k], ry_pts[k], 3.5, valid[k] ? pal->needle : pal->muted, poly_col, valid[k] ? 1.8 : 0.0, 1.0);
    }

    static const int ax_keys[5] = {U_AX_PITCH, U_AX_VTL, U_AX_VOWEL, U_AX_SOFT, U_AX_SIB};
    static const int radar_tabs[5] = {TAB_PITCH, TAB_FORMANTS, TAB_FORMANTS, TAB_DETAILS, TAB_DETAILS};
    int hv_k = -1;
    int sel_radar_tab = TAB_PITCH;
    if (!g_painting_export && !vga_modal_active() && vga_mouse_in_clip() && g_mouse_x >= x && g_mouse_x <= x + w && g_mouse_y >= y && g_mouse_y <= y + h) {
        int dx = g_mouse_x - cx, dy = g_mouse_y - cy;
        if (dx * dx + dy * dy <= (rad + 30) * (rad + 30)) {
            double ang_m = atan2((double)dy, (double)dx) + M_PI * 0.5;
            while (ang_m < 0.0) ang_m += 2.0 * M_PI;
            while (ang_m >= 2.0 * M_PI) ang_m -= 2.0 * M_PI;
            hv_k = ((int)floor((ang_m + M_PI / 5.0) / (2.0 * M_PI / 5.0))) % 5;
            sel_radar_tab = radar_tabs[hv_k];
        }
    }
    if (!g_painting_export && !vga_modal_active()) {
        add_hit(x + 8, y + 36, w - 16, h - 44, ACT_TAB_SELECT, sel_radar_tab, 0);
    }

    for (int k = 0; k < 5; ++k) {
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        int lr = rad + 16;
        int lx = cx + (int)(lr * cos(ang));
        int ly = cy + (int)(lr * sin(ang));
        char lbl[52], pct_s[16];
        if (valid[k]) snprintf(pct_s, sizeof(pct_s), "%.0f%%", vals[k] * 100.0);
        else snprintf(pct_s, sizeof(pct_s), "--");
        uint32_t lcol = (k == hv_k) ? pal->mint : pal->text;
        VgaFont lfnt = (k == hv_k) ? g_fnt_bold : g_fnt_small;
        if (k == 0) {
            snprintf(lbl, sizeof(lbl), "%s %s", vga_ui(li, ax_keys[k]), pct_s);
            gdi_draw_rect_w(hdc, cx - 90, ly - 12, 180, 16, lbl, lfnt, lcol, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        } else if (cos(ang) > 0.25) {
            snprintf(lbl, sizeof(lbl), "%s\n%s", vga_ui(li, ax_keys[k]), pct_s);
            int rw_l = (x + w - 6) - (lx - 4);
            if (rw_l < 60) rw_l = 60;
            gdi_draw_rect_w(hdc, lx - 4, ly - 15, rw_l, 32, lbl, lfnt, lcol, DT_LEFT | DT_WORDBREAK);
        } else {
            snprintf(lbl, sizeof(lbl), "%s\n%s", vga_ui(li, ax_keys[k]), pct_s);
            int lw_l = (lx + 4) - (x + 6);
            if (lw_l < 60) lw_l = 60;
            gdi_draw_rect_w(hdc, x + 6, ly - 15, lw_l, 32, lbl, lfnt, lcol, DT_RIGHT | DT_WORDBREAK);
        }
    }

    if (hv_k >= 0) {
        gdi_circle_f(rx_pts[hv_k], ry_pts[hv_k], 9.0, pal->mint, pal->mint, 0.0, 0.30);
        gdi_circle(hdc, (int)(rx_pts[hv_k] + 0.5), (int)(ry_pts[hv_k] + 0.5), 5, pal->needle, pal->mint, 2);
        ensure_scratch();
        vga_build_pillar_text(&g_res, hv_k, g_lang, g_expl,
                              g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                              g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                              g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));
        char l1[112], l2[112];
        if (valid[hv_k]) snprintf(l1, sizeof(l1), "%s: %.0f%%  ·  %s", vga_ui(li, ax_keys[hv_k]), vals[hv_k] * 100.0, g_sc->status);
        else snprintf(l1, sizeof(l1), "%s: %s", vga_ui(li, ax_keys[hv_k]), vga_ui(li, U_NOT_MEASURED));
        snprintf(l2, sizeof(l2), "%.104s", g_sc->meas);
        draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x, y, x + w, y + h, l1, l2, pal);
    }
}

#endif /* VGA_UI_CHARTS_H */
