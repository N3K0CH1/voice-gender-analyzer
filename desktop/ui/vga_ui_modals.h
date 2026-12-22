#ifndef VGA_UI_MODALS_H
#define VGA_UI_MODALS_H

#include "vga_ui_views.h"

static __attribute__((noinline)) void paint_prompt_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    (void)li;
    int mw = (W - 44 > 1160) ? 1160 : (W - 44);
    int pw = (mw - 28 < 380) ? (mw - 28) : 380;
    if (pw < 200) pw = W - 24;
    int px = g_prompt_btn_x + g_prompt_btn_w - pw;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    int ph = 18 + 4 * 38;
    int py = g_prompt_btn_y;
    if (py + ph > H - 8) py = H - ph - 8;
    if (py < g_header_h + 6) py = g_header_h + 6;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_PROMPT_MENU, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_round_rect(hdc, px, py, pw, ph, 14, pal->card_bg, pal->card_border, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    for (int i = 0; i < 4; ++i) {
        int ry = py + 8 + i * 38;
        int sel = (g_prompt_idx == i);
        int idx = add_hit(px + 8, ry, pw - 16, 34, ACT_LIVE_PROMPT, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        if (hov || sel) {
            gdi_round_rect(hdc, px + 8, ry, pw - 16, 34, 10, hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0);
        }
        char row_s[160];
        if (sel) snprintf(row_s, sizeof(row_s), "%s   ✓", vga_get_passage_title(g_lang, i));
        else snprintf(row_s, sizeof(row_s), "%s", vga_get_passage_title(g_lang, i));
        gdi_draw_rect_w(hdc, px + 18, ry, pw - 36, 34, row_s, sel ? g_fnt_bold : g_fnt_body,
                        sel ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static double clamp_modal_scroll(int total_h, int body_h) {
    g_modal_scroll_max = (total_h > body_h) ? (double)(total_h - body_h) : 0.0;
    if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0;
    if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max;
    return g_modal_scroll_y;
}

static void draw_modal_scrollbar(VgaCtx hdc, int mx, int mw, int body_top, int body_h, const ThemePal *pal) {
    if (g_modal_scroll_max <= 1.0 || body_h <= 40) return;
    double ratio = (double)body_h / ((double)body_h + g_modal_scroll_max);
    int th = (int)((double)body_h * ratio);
    if (th < 28) th = 28;
    int ty = body_top + (int)((double)(body_h - th) * (g_modal_scroll_y / g_modal_scroll_max));
    gdi_round_rect(hdc, mx + mw - 10, ty, 4, th, 4, pal->grid, pal->grid, 0);
}

/* Preferences Modal (Adw.PreferencesDialog + Symmetric 4x4 16-Language Grid + Interface Scale + Room Noise Filter) */
static __attribute__((noinline)) void paint_settings_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int n_lang_rows = (VGA_NUM_LANGS + 3) / 4;
    int lang_extra_h = (n_lang_rows - 2) * 28;
    if (lang_extra_h < 0) lang_extra_h = 0;

    int total_body_h = 698 + lang_extra_h;
    int mw = (W - 40 < 640) ? (W - 40) : 640;
    int max_mh = (H - 58 > 180) ? (H - 58) : (H - 16);
    int want_mh = total_body_h + 54;
    int mh = (max_mh < want_mh) ? max_mh : want_mh;
    int mx = (W - mw) / 2;
    int my = 48 + ((H - 58 > mh) ? ((H - 58 - mh) / 2) : 0);
    if (my < 48 && H >= 240) my = 48;
    int dark = (strcmp(g_theme, "dark") == 0);

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, ACT_CLOSE_SETTINGS, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, mx, my, mw, mh, 16, dark);
    gdi_round_rect(hdc, mx, my, mw, mh, 16, pal->win_bg, pal->card_border, 2);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, mx, my + 12, mw, 28, vga_ui(li, U_SET_TITLE), g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE);
    int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_SETTINGS, 0, 0);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double scx = (double)(mx + mw - 28), scy = (double)(my + 26);
    gdi_circle_f(scx, scy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(scx - 4.0, scy - 4.0, scx + 4.0, scy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(scx - 4.0, scy + 4.0, scx + 4.0, scy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);

    int body_top = my + 44, body_bot = my + mh - 10, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(total_body_h, body_h);
    int sv_set = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    g_hit_clip_on = 1; g_hit_clip_y0 = body_top; g_hit_clip_y1 = body_bot;

    int gx = mx + 22, gw = mw - 44;
    int cy = my + 46 - (int)ms;

    /* GROUP 1: Language (4x4 symmetric grid), Theme, Explanations, Scale & Voice Identity */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP1), g_fnt_bold, pal->text);
    cy += 18;
    gdi_round_rect(hdc, gx, cy, gw, 238 + lang_extra_h, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: 16 Languages in symmetric 4x4 grid */
    gdi_draw_rect_w(hdc, gx + 14, cy + 3, gw - 28, 22, vga_ui(li, U_SET_LANG), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int lg_gap = 6;
    int cell_w = (gw - 28 - 3 * lg_gap) / 4;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        int col = i % 4, row = i / 4;
        int lx = gx + 14 + col * (cell_w + lg_gap);
        int ly = cy + 26 + row * 28;
        int sel = (strcmp(g_lang, VGA_LANG_CODES[i]) == 0);
        draw_btn(hdc, lx, ly, cell_w, 24, 6, VGA_LANG_NAMES[i], 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_LANG, i, 0, 1);
    }
    int r2_base = cy + 86 + lang_extra_h;
    gdi_line(hdc, gx + 1, r2_base, gx + gw - 1, r2_base, pal->card_border, 1);

    /* Row 2: Theme */
    int dark_sel = (strcmp(g_theme, "dark") == 0);
    int light_sel = (strcmp(g_theme, "light") == 0);
    gdi_draw_rect_w(hdc, gx + 14, r2_base + 5, gw - 230, 28, vga_ui(li, U_SET_THEME), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 208, r2_base + 5, 94, 28, 7, vga_ui(li, U_SET_DARK), 0, dark_sel ? pal->primary_bg : pal->sec_bg, dark_sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, dark_sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_THEME, 0, 0, 1);
    draw_btn(hdc, gx + gw - 108, r2_base + 5, 94, 28, 7, vga_ui(li, U_SET_LIGHT), 0, light_sel ? pal->primary_bg : pal->sec_bg, light_sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, light_sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_THEME, 1, 0, 1);
    gdi_line(hdc, gx + 1, r2_base + 38, gx + gw - 1, r2_base + 38, pal->card_border, 1);

    /* Row 3: Explanation Style (Beginner first as default) */
    gdi_draw_rect_w(hdc, gx + 14, r2_base + 43, gw - 332, 28, vga_ui(li, U_SET_EXPL), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int e_keys[3] = {U_EXPL_BEG, U_EXPL_COMB, U_EXPL_EXP};
    static const char *const e_id[3] = {"beginner", "combined", "expert"};
    static const int e_param[3] = {1, 0, 2};
    for (int i = 0; i < 3; ++i) {
        int sel = (strcmp(g_expl, e_id[i]) == 0);
        draw_btn(hdc, gx + gw - 314 + i * 102, r2_base + 43, 96, 28, 7, vga_ui(li, e_keys[i]), 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_EXPL, e_param[i], 0, 1);
    }
    gdi_line(hdc, gx + 1, r2_base + 76, gx + gw - 1, r2_base + 76, pal->card_border, 1);

    /* Row 4: Interface Scale (100% - 175%) */
    gdi_draw_rect_w(hdc, gx + 14, r2_base + 81, gw - 322, 28, vga_ui(li, U_SET_SCALE), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int scales[5] = {100, 115, 125, 150, 175};
    for (int i = 0; i < 5; ++i) {
        char sl[16]; snprintf(sl, sizeof(sl), "%d%%", scales[i]);
        int sel = (g_ui_scale_pct == scales[i]);
        draw_btn(hdc, gx + gw - 300 + i * 58, r2_base + 81, 54, 28, 7, sl, 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_SCALE, scales[i], 0, 1);
    }
    gdi_line(hdc, gx + 1, r2_base + 114, gx + gw - 1, r2_base + 114, pal->card_border, 1);

    /* Row 5: Voice Identity / Coaching Goal */
    gdi_draw_rect_w(hdc, gx + 14, r2_base + 119, gw - 332, 28, vga_desk_str(li, DS_SET_IDENTITY), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int id_keys[3] = {DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB};
    static const char *const id_codes[3] = {"female", "male", "nonbinary"};
    uint32_t nb_btn = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);
    uint32_t nb_btn_h = dark ? rgb(124, 58, 237) : rgb(109, 40, 217);
    for (int i = 0; i < 3; ++i) {
        int sel = (strcmp(g_identity, id_codes[i]) == 0);
        uint32_t abg = (i == 0) ? pal->female : ((i == 1) ? pal->primary_bg : nb_btn);
        uint32_t ahov = (i == 0) ? blend_rgb(pal->female, rgb(255, 255, 255), 0.14) : ((i == 1) ? pal->primary_hov : nb_btn_h);
        draw_btn(hdc, gx + gw - 314 + i * 102, r2_base + 119, 96, 28, 7, vga_desk_str(li, id_keys[i]), 0,
                 sel ? abg : pal->sec_bg, sel ? ahov : pal->sec_hov, sel ? abg : pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_ID_SELECT, i + 1, 0, 1);
    }
    cy += 246 + lang_extra_h;

    /* GROUP 2: Audio Input & Output Devices (4 rows x 38px = 152px) */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP2), g_fnt_bold, pal->text);
    cy += 18;
    gdi_round_rect(hdc, gx, cy, gw, 152, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: Standard Input Device */
    gdi_draw_rect_w(hdc, gx + 14, cy + 5, gw - 292, 28, vga_ui(li, U_SET_MIC), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 270, cy + 5, 28, 28, 6, "<", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_MIC_PREV, 0, 0, 1);
    gdi_round_rect(hdc, gx + gw - 238, cy + 5, 194, 28, 6, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, gx + gw - 234, cy + 5, 186, 28, g_in_dev_names[g_mic_dev_idx], g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 40,  cy + 5, 28, 28, 6, ">", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_MIC_NEXT, 0, 0, 1);
    gdi_line(hdc, gx + 1, cy + 38, gx + gw - 1, cy + 38, pal->card_border, 1);

    /* Row 2: Standard Output Device */
    gdi_draw_rect_w(hdc, gx + 14, cy + 43, gw - 292, 28, vga_ui(li, U_SET_OUT), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 270, cy + 43, 28, 28, 6, "<", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_OUT_PREV, 0, 0, 1);
    gdi_round_rect(hdc, gx + gw - 238, cy + 43, 194, 28, 6, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, gx + gw - 234, cy + 43, 186, 28, g_out_dev_names[g_out_dev_idx], g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 40,  cy + 43, 28, 28, 6, ">", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_OUT_NEXT, 0, 0, 1);
    gdi_line(hdc, gx + 1, cy + 76, gx + gw - 1, cy + 76, pal->card_border, 1);

    /* Row 3: Auto-Boost Quiet Audio Toggle */
    gdi_draw_rect_w(hdc, gx + 14, cy + 82, gw - 84, 26, vga_ui(li, U_SET_BOOST), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    add_hit(gx + gw - 62, cy + 82, 48, 26, ACT_SET_BOOST, 0, 0);
    gdi_round_rect(hdc, gx + gw - 62, cy + 82, 48, 26, 24, g_auto_boost ? pal->primary_bg : pal->sec_bg, pal->card_border, 0);
    gdi_circle(hdc, g_auto_boost ? (gx + gw - 27) : (gx + gw - 49), cy + 95, 10, rgb(255, 255, 255), rgb(255, 255, 255), 0);
    gdi_line(hdc, gx + 1, cy + 114, gx + gw - 1, cy + 114, pal->card_border, 1);

    /* Row 4: Refresh Devices */
    gdi_draw_rect_w(hdc, gx + 14, cy + 119, gw - 142, 28, vga_ui(li, U_SET_REFR), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 120, cy + 119, 108, 28, 7, vga_ui(li, U_REFR_BTN), 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_small, ACT_SET_REFRESH_DEV, 0, 0, 1);
    cy += 160;

    /* GROUP 3: Live Recording & Self-Explanatory Room Noise Filter */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP3), g_fnt_bold, pal->text);
    cy += 18;
    int g3_h = 188;
    gdi_round_rect(hdc, gx, cy, gw, g3_h, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: Auto-stop timer */
    static const int stops[5] = {0, 10, 15, 30, 60};
    int man_w = gdi_measure_text_w(hdc, vga_ui(li, U_MANUAL), g_fnt_small) + 18;
    if (man_w < 64) man_w = 64;
    if (man_w > 104) man_w = 104;
    int ax = gx + gw - 12 - (man_w + 4 + 4 * 52);
    gdi_draw_rect_w(hdc, gx + 14, cy + 6, ax - (gx + 22), 28, vga_ui(li, U_SET_AUTO), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    for (int i = 0; i < 5; ++i) {
        char sl[24];
        if (stops[i] == 0) snprintf(sl, sizeof(sl), "%s", vga_ui(li, U_MANUAL));
        else snprintf(sl, sizeof(sl), "%ds", stops[i]);
        int bw = (i == 0) ? man_w : 48;
        int sel = (g_auto_stop_s == stops[i]);
        draw_btn(hdc, ax, cy + 6, bw, 28, 7, sl, 0, sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_AUTOSTOP, stops[i], 0, 1);
        ax += bw + 4;
    }
    gdi_line(hdc, gx + 1, cy + 40, gx + gw - 1, cy + 40, pal->card_border, 1);

    /* Row 2: Understandable 3-level Background Noise & Silence Filter */
    gdi_text_w(hdc, gx + 14, cy + 46, vga_ui(li, U_SET_GATE), g_fnt_bold, pal->text);
    gdi_draw_rect_w(hdc, gx + 14, cy + 64, gw - 28, 16, vga_ui(li, U_SET_GATE_SUB), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    static const int g_keys[3] = {U_GATE_0, U_GATE_1, U_GATE_2};
    for (int i = 0; i < 3; ++i) {
        int oy = cy + 86 + i * 32;
        int sel = (g_gate_idx == i);
        int idx = add_hit(gx + 14, oy, gw - 28, 28, ACT_SET_GATE, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        gdi_round_rect(hdc, gx + 14, oy, gw - 28, 28, 8, sel ? pal->sum_bg : (hov ? pal->sec_bg : pal->win_bg), sel ? pal->primary_bg : pal->card_border, 1);
        gdi_circle(hdc, gx + 30, oy + 14, 6, sel ? pal->primary_bg : pal->win_bg, sel ? pal->primary_bg : pal->muted, 2);
        if (sel) gdi_circle(hdc, gx + 30, oy + 14, 3, rgb(255, 255, 255), rgb(255, 255, 255), 0);
        gdi_draw_rect_w(hdc, gx + 44, oy, gw - 66, 28, vga_ui(li, g_keys[i]), g_fnt_small, sel ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    cy += g3_h + 10;
    draw_btn(hdc, gx, cy, gw, 32, 10, vga_desk_str(li, DS_RESET_DEF), 0,
             pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->coral, g_fnt_bold, ACT_RESET_SETTINGS, 0, 0, 1);

    g_hit_clip_on = 0;
    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_set, 0, 0, W, H);
}

static __attribute__((noinline)) void paint_help_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int mw = (W - 40 < 580) ? (W - 40) : 580;
    int max_mh = (H - 60 > 180) ? (H - 60) : (H - 16);
    int mh = (max_mh < 606) ? max_mh : 606;
    int mx = (W - mw) / 2;
    int my = 48 + ((H - 60 > mh) ? ((H - 60 - mh) / 2) : 0);
    if (my < 48 && H >= 240) my = 48;
    int dark = (strcmp(g_theme, "dark") == 0);

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, ACT_CLOSE_HELP, 0, 0);
    rebind_window_control_hits(W);
    gdi_radiance_card(hdc, mx, my, mw, mh, 16, pal->win_bg, pal->card_border, 2, pal, 0.90);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, mx, my + 12, mw, 28, vga_ui(li, U_HELP_TITLE), g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE);
    int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_HELP, 0, 0);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double hcx = (double)(mx + mw - 28), hcy = (double)(my + 26);
    gdi_circle_f(hcx, hcy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(hcx - 4.0, hcy - 4.0, hcx + 4.0, hcy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(hcx - 4.0, hcy + 4.0, hcx + 4.0, hcy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);

    int gx = mx + 22, gw = mw - 44;
    static const int gt_keys[3] = {U_G1_T, U_G2_T, U_G3_T};
    static const int gs_keys[3] = {U_G1_S, U_G2_S, U_G3_S};
    int gh_rows[3], g2_h = 0;
    for (int i = 0; i < 3; ++i) {
        int bh = gdi_measure_wrapped_h(hdc, vga_ui(li, gs_keys[i]), gw - 28, g_fnt_small);
        int ih = 28 + bh + 10;
        if (ih < 62) ih = 62;
        gh_rows[i] = ih;
        g2_h += ih;
    }
    int g1_h = 140;
    int total_h = 128 + 20 + g1_h + 14 + 20 + g2_h + 12;

    int body_top = my + 44, body_bot = my + mh - 52, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(total_h, body_h);
    int sv_help = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    int by = body_top + 2 - (int)ms;

    /* App Icon Badge + Title + Version & Author Pills */
    draw_app_icon_badge(hdc, mx + (mw - 54) / 2, by, 54, pal);
    gdi_draw_rect_w(hdc, mx + 20, by + 60, mw - 40, 26,
                    vga_ui(li, U_APP_TITLE),
                    g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    int pill_y = by + 90;
    char ver_s[64];
    snprintf(ver_s, sizeof(ver_s), "%s %s", vga_ui(li, U_HELP_VER_K), VGA_APP_VERSION);
    const char *auth_s = vga_ui(li, U_AUTHOR_BADGE);
    int vw = gdi_measure_text_w(hdc, ver_s, g_fnt_small) + 26; if (vw < 108) vw = 108;
    int aw = gdi_measure_text_w(hdc, auth_s, g_fnt_small) + 26; if (aw < 156) aw = 156;
    if (vw + 12 + aw > mw - 24) {
        int cap_p = mw - 36;
        if (vw > cap_p / 2) vw = cap_p / 2;
        aw = cap_p - vw;
    }
    int px_start = mx + (mw - (vw + 12 + aw)) / 2;

    gdi_round_rect(hdc, px_start, pill_y, vw, 24, 18, pal->green_bg, pal->green, 1);
    gdi_draw_rect_w(hdc, px_start + 6, pill_y, vw - 12, 24, ver_s, g_fnt_small, pal->green, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    uint32_t ap_bg = dark ? pal->purple_bg : rgb(237, 228, 254);
    gdi_round_rect(hdc, px_start + vw + 12, pill_y, aw, 24, 18, ap_bg, pal->purple_txt, 1);
    gdi_draw_rect_w(hdc, px_start + vw + 18, pill_y, aw - 12, 24,
                    auth_s,
                    g_fnt_small, pal->purple_txt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    int cy = by + 128;

    /* Group 1: About & Credits */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_HELP_ABOUT), g_fnt_bold, pal->text);
    cy += 20;
    gdi_round_rect(hdc, gx, cy, gw, g1_h, 12, pal->card_bg, pal->card_border, 1);
    static const int ak_keys[4] = {U_HELP_APP_K, U_HELP_VER_K, U_HELP_AUTH_K, U_HELP_ENG_K};
    const char *av[4] = {vga_ui(li, U_APP_TITLE), VGA_APP_VERSION, "N3K0CH1", vga_ui(li, U_HELP_ENG_V)};
    int k_w = (int)(gw * 0.40);
    int v_x = gx + k_w + 10, v_w = gw - k_w - 24;
    for (int i = 0; i < 4; ++i) {
        int row_h = (i == 3) ? 44 : 32;
        int ry = cy + i * 32;
        if (i > 0) gdi_line(hdc, gx + 1, ry, gx + gw - 1, ry, pal->card_border, 1);
        gdi_draw_rect_w(hdc, gx + 14, ry, k_w - 14, row_h, vga_ui(li, ak_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, v_x, ry + 2, v_w, row_h - 4, av[i], g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | ((i == 3) ? DT_WORDBREAK : (DT_SINGLELINE | DT_END_ELLIPSIS)));
    }
    cy += g1_h + 14;

    /* Group 2: Quick User Guide */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_HELP_GUIDE), g_fnt_bold, pal->text);
    cy += 20;
    gdi_round_rect(hdc, gx, cy, gw, g2_h, 12, pal->card_bg, pal->card_border, 1);
    int ry = cy;
    for (int i = 0; i < 3; ++i) {
        int ih = gh_rows[i];
        if (i > 0) gdi_line(hdc, gx + 1, ry, gx + gw - 1, ry, pal->card_border, 1);
        gdi_draw_rect_w(hdc, gx + 14, ry + 7, gw - 28, 18, vga_ui(li, gt_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, gx + 14, ry + 27, gw - 28, ih - 32, vga_ui(li, gs_keys[i]), g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
        ry += ih;
    }

    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_help, 0, 0, W, H);

    draw_btn(hdc, mx + (mw - 120) / 2, my + mh - 44, 120, 32, 32, vga_ui(li, U_CLOSE), 0,
             pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_bold, ACT_CLOSE_HELP, 0, 0, 1);
}

/* Startup Identity / Voice Goal Picker Modal (blocking on initial launch; closable once confirmed) */
static __attribute__((noinline)) void paint_onboarding_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int mw = (W - 40 < 540) ? (W - 40) : 540;
    int gw = mw - 44;
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t nb_col = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);

    const char *title_s = vga_desk_str(li, DS_ONB_TITLE);
    const char *sub_s   = vga_desk_str(li, DS_ONB_SUB);
    static const int t_keys[3] = {DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB};
    static const int d_keys[3] = {DS_ONB_FEMALE_DESC, DS_ONB_MALE_DESC, DS_ONB_NB_DESC};
    static const char *const id_codes[3] = {"female", "male", "nonbinary"};

    int th = gdi_measure_wrapped_h(hdc, title_s, gw, g_fnt_h2);
    int sh = gdi_measure_wrapped_h(hdc, sub_s, gw, g_fnt_small);
    int ch[3], cards_tot = 0;
    for (int i = 0; i < 3; ++i) {
        int dh = gdi_measure_wrapped_h(hdc, vga_desk_str(li, d_keys[i]), gw - 62, g_fnt_small);
        ch[i] = 36 + dh + 12;
        if (ch[i] < 60) ch[i] = 60;
        cards_tot += ch[i] + ((i < 2) ? 10 : 0);
    }
    int total_h = 44 + 8 + th + 6 + sh + 16 + cards_tot + 8;
    int mh = 46 + total_h + 12;
    int max_mh = (H - 60 > 180) ? (H - 60) : (H - 16);
    if (mh > max_mh) mh = max_mh;
    int mx = (W - mw) / 2;
    int my = 48 + ((H - 60 > mh) ? ((H - 60 - mh) / 2) : 0);
    if (my < 48 && H >= 240) my = 48;

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, g_identity_confirmed ? ACT_CLOSE_ONBOARDING : ACT_NONE, 0, 0);
    rebind_window_control_hits(W);
    gdi_radiance_card(hdc, mx, my, mw, mh, 18, pal->win_bg, pal->card_border, 2, pal, 1.05);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    /* Top-left language dropdown button + top-right optional Close button */
    char lang_lbl[48];
    snprintf(lang_lbl, sizeof(lang_lbl), "%s  ▾", VGA_LANG_NAMES[li]);
    int lw = gdi_measure_text_w(hdc, lang_lbl, g_fnt_small) + 26;
    if (lw < 90) lw = 90;
    if (lw > 142) lw = 142;
    g_onb_lang_x = mx + 16;
    g_onb_lang_y = my + 42;
    draw_btn(hdc, mx + 16, my + 12, lw, 26, 16, lang_lbl, 0,
             g_show_onb_lang_menu ? pal->tab_act : pal->sec_bg, pal->sec_hov,
             g_show_onb_lang_menu ? pal->primary_bg : pal->card_border, 1, pal->text, g_fnt_small,
             ACT_TOGGLE_ONB_LANG_MENU, 0, 0, 1);

    if (g_identity_confirmed) {
        int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_ONBOARDING, 0, 0);
        int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
        double ocx = (double)(mx + mw - 28), ocy = (double)(my + 26);
        gdi_circle_f(ocx, ocy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
        gdi_line_aa(ocx - 4.0, ocy - 4.0, ocx + 4.0, ocy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
        gdi_line_aa(ocx - 4.0, ocy + 4.0, ocx + 4.0, ocy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    }

    int body_top = my + 46, body_bot = my + mh - 12, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(total_h, body_h);
    int sv_onb = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    g_hit_clip_on = 1; g_hit_clip_y0 = body_top; g_hit_clip_y1 = body_bot;

    int cy = body_top - (int)ms;
    draw_app_icon_badge(hdc, mx + (mw - 44) / 2, cy, 44, pal);
    cy += 52;
    gdi_draw_rect_w(hdc, mx + 22, cy, gw, th + 4, title_s, g_fnt_h2, pal->text, DT_CENTER | DT_WORDBREAK);
    cy += th + 6;
    gdi_draw_rect_w(hdc, mx + 22, cy, gw, sh + 4, sub_s, g_fnt_small, pal->muted, DT_CENTER | DT_WORDBREAK);
    cy += sh + 16;

    for (int i = 0; i < 3; ++i) {
        int gx = mx + 22;
        int sel = (g_identity_confirmed && strcmp(g_identity, id_codes[i]) == 0);
        uint32_t acc = (i == 0) ? pal->female : ((i == 1) ? pal->male : nb_col);
        int idx = add_hit(gx, cy, gw, ch[i], ACT_ONB_PICK, i + 1, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t fill = sel ? blend_rgb(pal->card_bg, acc, 0.16) : (hov ? pal->sec_hov : pal->card_bg);
        gdi_round_rect(hdc, gx, cy, gw, ch[i], 12, fill, (sel || hov) ? acc : pal->card_border, sel ? 2 : 1);
        double dcx = (double)(gx + 24), dcy = (double)cy + (double)ch[i] * 0.5;
        gdi_circle_f(dcx, dcy, 9.0, acc, acc, 0.0, 1.0);
        if (sel) {
            gdi_circle_f(dcx, dcy, 3.6, rgb(255, 255, 255), rgb(255, 255, 255), 0.0, 1.0);
        }
        gdi_draw_rect_w(hdc, gx + 44, cy + 10, gw - 62, 22, vga_desk_str(li, t_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, gx + 44, cy + 33, gw - 62, ch[i] - 42, vga_desk_str(li, d_keys[i]), g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
        cy += ch[i] + 10;
    }

    g_hit_clip_on = 0;
    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_onb, 0, 0, W, H);
}

static __attribute__((noinline)) void paint_onb_lang_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int n_rows = (VGA_NUM_LANGS + 1) / 2;
    int pw = (W - 24 < 312) ? (W - 24) : 312;
    int ph = 14 + n_rows * 33;
    int px = g_onb_lang_x;
    int py = g_onb_lang_y;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    if (py + ph > H - 12) py = H - ph - 12;
    if (py < 12) py = 12;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_ONB_LANG_MENU, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_studio_card(hdc, px, py, pw, ph, 14, pal->card_bg, pal->primary_bg, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    int cell_w = (pw - 24) / 2;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        int col = i % 2, row = i / 2;
        int rx = px + 8 + col * (cell_w + 8);
        int ry = py + 8 + row * 33;
        int sel = (i == li);
        int idx = add_hit(rx, ry, cell_w, 29, ACT_SET_LANG, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t bg = sel ? pal->primary_bg : (hov ? pal->sec_hov : pal->sec_bg);
        uint32_t fg = sel ? rgb(255, 255, 255) : pal->text;
        gdi_round_rect(hdc, rx, ry, cell_w, 29, 8, bg, sel ? pal->primary_bg : pal->card_border, sel ? 0 : 1);
        char lbl[48];
        if (sel) snprintf(lbl, sizeof(lbl), "%s  ✓", VGA_LANG_NAMES[i]);
        else snprintf(lbl, sizeof(lbl), "%s", VGA_LANG_NAMES[i]);
        gdi_draw_rect_w(hdc, rx + 8, ry, cell_w - 16, 29, lbl, sel ? g_fnt_bold : g_fnt_small, fg,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static __attribute__((noinline)) void paint_hdr_lang_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int n_rows = (VGA_NUM_LANGS + 1) / 2;
    int pw = (W - 24 < 324) ? (W - 24) : 324;
    int ph = 38 + n_rows * 33;
    int px = g_hdr_lang_btn_x + g_hdr_lang_btn_w - pw;
    int py = (g_header_h > 46) ? g_header_h : 46;
    if (px < 12) px = 12;
    if (py + ph > H - 8) py = H - ph - 8;
    if (py < 8) py = 8;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_HDR_LANG_MENU, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_studio_card(hdc, px, py, pw, ph, 14, pal->card_bg, pal->primary_bg, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    draw_adw_icon(hdc, 19, px + 18, py + 17, pal->mint, pal->card_bg);
    gdi_draw_rect_w(hdc, px + 30, py + 7, pw - 42, 20, vga_desk_str(li, DS_LANG_TITLE),
                    g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_line(hdc, px + 10, py + 30, px + pw - 10, py + 30, pal->card_border, 1);

    int cell_w = (pw - 24) / 2;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        int col = i % 2, row = i / 2;
        int rx = px + 8 + col * (cell_w + 8);
        int ry = py + 35 + row * 33;
        int sel = (i == li);
        int idx = add_hit(rx, ry, cell_w, 29, ACT_SET_LANG, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t bg = sel ? pal->primary_bg : (hov ? pal->sec_hov : pal->sec_bg);
        uint32_t fg = sel ? rgb(255, 255, 255) : pal->text;
        gdi_round_rect(hdc, rx, ry, cell_w, 29, 8, bg, sel ? pal->primary_bg : pal->card_border, sel ? 0 : 1);
        char lbl[48];
        if (sel) snprintf(lbl, sizeof(lbl), "%s  ✓", VGA_LANG_NAMES[i]);
        else snprintf(lbl, sizeof(lbl), "%s", VGA_LANG_NAMES[i]);
        gdi_draw_rect_w(hdc, rx + 8, ry, cell_w - 16, 29, lbl, sel ? g_fnt_bold : g_fnt_small, fg,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static __attribute__((noinline)) void paint_take_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    if (g_n_takes < 2) return;
    int pw = (W - 24 < 396) ? (W - 24) : 396;
    int ph = 38 + g_n_takes * 46 + 6;
    int px = g_take_btn_x + g_take_btn_w - pw;
    int py = g_take_btn_y;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    if (py + ph > H - 8) py = H - ph - 8;
    if (py < g_header_h + 6) py = g_header_h + 6;
    int dark = (strcmp(g_theme, "dark") == 0);
    int goal_m = (strcmp(g_identity, "male") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_TAKE_MENU, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_studio_card(hdc, px, py, pw, ph, 14, pal->card_bg, pal->primary_bg, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, px + 14, py + 7, pw - 28, 20, vga_desk_str(li, DS_TAKES_TITLE),
                    g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_line(hdc, px + 10, py + 30, px + pw - 10, py + 30, pal->card_border, 1);

    for (int i = 0; i < g_n_takes; ++i) {
        const VgaResult *tr = &g_takes[i].res;
        int ry = py + 35 + i * 46;
        int sel = (i == g_cur_take);
        int idx = add_hit(px + 8, ry, pw - 16, 42, ACT_TAKE_SELECT, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t rbg = sel ? pal->sum_bg : (hov ? pal->sec_hov : pal->win_bg);
        uint32_t rbdr = sel ? pal->primary_bg : pal->card_border;
        gdi_round_rect(hdc, px + 8, ry, pw - 16, 42, 9, rbg, rbdr, 1);

        char idx_s[16];
        snprintf(idx_s, sizeof(idx_s), "#%d", i + 1);
        gdi_round_rect(hdc, px + 15, ry + 8, 28, 26, 7, sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_bg : pal->card_border, 0);
        gdi_draw_rect_w(hdc, px + 15, ry + 8, 28, 26, idx_s, g_fnt_bold, sel ? rgb(255, 255, 255) : pal->text,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE);

        char fn_c[48], l1[80], l2[96], vtl_s[24], dlt_s[28];
        fmt_filename_compact(tr->filename, fn_c, sizeof(fn_c));
        if (sel) snprintf(l1, sizeof(l1), "%s   ✓", fn_c);
        else snprintf(l1, sizeof(l1), "%s", fn_c);

        if (tr->vtl_cm > 0.0) snprintf(vtl_s, sizeof(vtl_s), " · VTL %.1f cm", tr->vtl_cm);
        else vtl_s[0] = '\0';
        if (i > 0) {
            if (strcmp(g_identity, "nonbinary") == 0) {
                double df = tr->female_pct - g_takes[i - 1].res.female_pct;
                snprintf(dlt_s, sizeof(dlt_s), "  (Δ %+.1f%% F)", df);
            } else {
                double dv = goal_m ? (tr->male_pct - g_takes[i - 1].res.male_pct) : (tr->female_pct - g_takes[i - 1].res.female_pct);
                snprintf(dlt_s, sizeof(dlt_s), "  (Δ %+.1f%%)", dv);
            }
        } else {
            dlt_s[0] = '\0';
        }
        if (strcmp(g_identity, "nonbinary") == 0) {
            snprintf(l2, sizeof(l2), "%.1f%% F · F0 %.0f Hz%s%s",
                     tr->female_pct, tr->f0_median, vtl_s, dlt_s);
        } else {
            snprintf(l2, sizeof(l2), "%.1f%% %s · F0 %.0f Hz%s%s",
                     goal_m ? tr->male_pct : tr->female_pct, goal_m ? "M" : "F",
                     tr->f0_median, vtl_s, dlt_s);
        }

        gdi_draw_rect_w(hdc, px + 50, ry + 4, pw - 66, 18, l1, sel ? g_fnt_bold : g_fnt_body,
                        pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, px + 50, ry + 21, pw - 66, 17, l2, g_fnt_small,
                        sel ? pal->mint : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

/* -------------------------------------------------------------------------
   Unified Export Popover Menu, Toast Notifications & 1400x1540 PNG Report Card
   ------------------------------------------------------------------------- */
static __attribute__((noinline)) void paint_export_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int pw = (W - 24 < 368) ? (W - 24) : 368;
    int ph = 286;
    int px = g_export_btn_x + g_export_btn_w - pw;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    int py = (g_header_h > 46) ? g_header_h : 46;
    if (py + ph > H - 8) py = H - ph - 8;
    if (py < 8) py = 8;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_EXPORT_MENU, 0, 0);
    rebind_window_control_hits(W);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_round_rect(hdc, px, py, pw, ph, 14, pal->card_bg, pal->card_border, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    /* Context strip: active clip name + clickable WAV Boost toggle pill */
    int sy = py + 10;
    const char *boost_s = vga_desk_str(li, g_auto_boost ? DS_BOOST_ON : DS_BOOST_OFF);
    int bw_pill = gdi_measure_text_w(hdc, boost_s, g_fnt_small) + 18;
    if (bw_pill < 96) bw_pill = 96;
    if (bw_pill > 164) bw_pill = 164;
    gdi_round_rect(hdc, px + 10, sy, pw - 20, 32, 8, pal->win_bg, pal->card_border, 1);
    int live_exp = (g_mode == MODE_LIVE && g_live_len >= 4410) || (g_play_n <= 0 && g_live_len >= 4410);
    const char *clip_lbl = live_exp ? vga_ui(li, U_LIVE_RECORD) : ((g_has_result && g_res.filename[0]) ? g_res.filename : vga_ui(li, U_LIVE_RECORD));
    gdi_draw_rect_w(hdc, px + 18, sy, pw - bw_pill - 36, 32, clip_lbl, g_fnt_small, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int b_idx = add_hit(px + pw - bw_pill - 14, sy + 5, bw_pill, 22, ACT_SET_BOOST, 0, 0);
    int b_hov = (b_idx >= 0 && g_hover_idx == b_idx);
    gdi_round_rect(hdc, px + pw - bw_pill - 14, sy + 5, bw_pill, 22, 18,
                   b_hov ? pal->sec_hov : (g_auto_boost ? pal->green_bg : pal->sec_bg),
                   g_auto_boost ? pal->green : pal->card_border, 1);
    gdi_draw_rect_w(hdc, px + pw - bw_pill - 14, sy + 5, bw_pill, 22, boost_s, g_fnt_small,
                   g_auto_boost ? pal->green : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    int can_aud = (g_play_n > 0 || g_live_len >= 4410);
    int can_rep = g_has_result && !live_exp;

    const struct {
        int act, icon, enabled, t_k, s_k;
    } items[3] = {
        {ACT_EXPORT_AUDIO, 13, can_aud, U_EXP_AUDIO_T, U_EXP_AUDIO_S},
        {ACT_EXPORT_IMAGE, 14, can_rep, U_EXP_IMG_T,   U_EXP_IMG_S},
        {ACT_EXPORT_MD,    15, can_rep, U_EXP_TXT_T,   U_EXP_TXT_S}
    };

    for (int i = 0; i < 3; ++i) {
        int ry = py + 50 + i * 58;
        int en = items[i].enabled;
        int idx = en ? add_hit(px + 8, ry, pw - 16, 54, items[i].act, 0, 0) : -1;
        int hov = (idx >= 0 && g_hover_idx == idx);
        if (hov) gdi_round_rect(hdc, px + 8, ry, pw - 16, 54, 10, pal->sec_hov, pal->card_border, 1);

        uint32_t badge_bg = (i == 0) ? pal->male_bg : ((i == 1) ? pal->female_bg : pal->green_bg);
        uint32_t badge_fg = (i == 0) ? pal->male    : ((i == 1) ? pal->female    : pal->green);
        if (!en) { badge_bg = pal->sec_bg; badge_fg = pal->muted; }

        gdi_round_rect(hdc, px + 18, ry + 11, 32, 32, 8, badge_bg, badge_bg, 0);
        draw_adw_icon(hdc, items[i].icon, px + 34, ry + 27, badge_fg, badge_bg);

        gdi_draw_rect_w(hdc, px + 60, ry + 9, pw - 78, 18, vga_ui(li, items[i].t_k), g_fnt_bold, en ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, px + 60, ry + 28, pw - 78, 16, vga_ui(li, items[i].s_k), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    gdi_line(hdc, px + 14, py + 228, px + pw - 14, py + 228, pal->card_border, 1);

    int jy = py + 234;
    int j_idx = can_rep ? add_hit(px + 8, jy, pw - 16, 44, ACT_EXPORT_JSON, 0, 0) : -1;
    int j_hov = (j_idx >= 0 && g_hover_idx == j_idx);
    if (j_hov) gdi_round_rect(hdc, px + 8, jy, pw - 16, 44, 10, pal->sec_hov, pal->card_border, 1);
    uint32_t jbg = can_rep ? pal->purple_bg : pal->sec_bg;
    uint32_t jfg = can_rep ? pal->purple_txt : pal->muted;
    gdi_round_rect(hdc, px + 18, jy + 8, 32, 28, 8, jbg, jbg, 0);
    gdi_draw_rect_w(hdc, px + 18, jy + 8, 32, 28, "{ }", g_fnt_small, jfg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, px + 60, jy + 5, pw - 78, 17, vga_ui(li, U_EXP_JSON_T), g_fnt_bold, can_rep ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_draw_rect_w(hdc, px + 60, jy + 22, pw - 78, 16, vga_ui(li, U_EXP_JSON_S), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

static __attribute__((noinline)) void paint_toast(VgaCtx hdc, int W, int H, const ThemePal *pal) {
    const char *msg = NULL;
    int is_err = 0;
    if (g_toast_msg[0] && vga_now_ms() < g_toast_until_ms) {
        msg = g_toast_msg;
        is_err = g_toast_is_err;
    } else if (g_error_msg[0]) {
        msg = g_error_msg;
        is_err = 1;
    }
    if (!msg || !msg[0]) return;

    int dark = (strcmp(g_theme, "dark") == 0);
    int tw = gdi_measure_text_w(hdc, msg, g_fnt_bold) + 54;
    if (tw < 240) tw = 240;
    if (tw > W - 64) tw = W - 64;
    int th = 38, tx = (W - tw) / 2, ty = H - 58;
    uint32_t bg = is_err ? pal->coral_bg : pal->green_bg;
    uint32_t fg = is_err ? pal->coral    : pal->green;

    gdi_card_shadow(hdc, tx, ty, tw, th, 20, dark);
    gdi_round_rect(hdc, tx, ty, tw, th, 20, bg, fg, 1);
    add_hit(tx, ty, tw, th, ACT_DISMISS_TOAST, 0, 0);
    gdi_circle_f((double)(tx + 18), (double)(ty + th / 2), 4.5, fg, fg, 0.0, 1.0);
    gdi_draw_rect_w(hdc, tx + 28, ty, tw - 40, th, msg, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

static __attribute__((noinline)) void paint_report_metrics_strip(
    VgaCtx hdc, int mx, int mw, int y, const ThemePal *pal, int li
) {
    int gap = 16;
    int cw = (mw - 3 * gap) / 4;
    int ch = 148;
    const char *na_s = vga_ui(li, U_NA);
    char l1[96], l2[96], l3[96], l4[96];

    const uint32_t acc_rep[4] = {pal->female, pal->primary_bg, pal->mint, pal->male};
    for (int c = 0; c < 4; ++c) {
        int cx = mx + c * (cw + gap);
        gdi_studio_card(hdc, cx, y, cw, ch, 12, pal->card_bg, pal->card_border, 1);
        gdi_round_rect(hdc, cx + 14, y + 1, cw - 28, 3, 2, acc_rep[c], acc_rep[c], 0);
        const char *title = "";
        l1[0] = l2[0] = l3[0] = l4[0] = '\0';

        if (c == 0) {
            title = vga_ui(li, U_AX_PITCH);
            char note[16]; vga_hz_to_note(g_res.f0_median, note, sizeof(note));
            snprintf(l1, sizeof(l1), "%s: %.1f Hz (%s)", VGA_MD_LBL[5][li], g_res.f0_median, note);
            snprintf(l2, sizeof(l2), "Ø / SD: %.1f / ±%.1f Hz", g_res.f0_mean, g_res.f0_std_hz);
            snprintf(l3, sizeof(l3), "P10–P90: %.0f–%.0f Hz", g_res.f0_p10, g_res.f0_p90);
            snprintf(l4, sizeof(l4), "P25–P75: %.1f–%.1f Hz", g_res.f0_p25, g_res.f0_p75);
        } else if (c == 1) {
            title = vga_ui(li, U_AX_VTL);
            char s1[20], s2[20], s3[20], s4[20], vts[24], dfs[20];
            fmt_hz_opt(g_res.f1_median, na_s, s1, sizeof(s1));
            fmt_hz_opt(g_res.f2_median, na_s, s2, sizeof(s2));
            fmt_hz_opt(g_res.f3_median, na_s, s3, sizeof(s3));
            fmt_hz_opt(g_res.f4_median, na_s, s4, sizeof(s4));
            if (g_res.vtl_cm > 0.0) snprintf(vts, sizeof(vts), "%.2f cm", g_res.vtl_cm);
            else snprintf(vts, sizeof(vts), "%s", na_s);
            fmt_hz_opt(g_res.delta_f_hz, na_s, dfs, sizeof(dfs));
            snprintf(l1, sizeof(l1), "F1 / F2: %s / %s", s1, s2);
            snprintf(l2, sizeof(l2), "F3 / F4: %s / %s", s3, s4);
            snprintf(l3, sizeof(l3), "VTL / ΔF: %s | %s", vts, dfs);
            snprintf(l4, sizeof(l4), "%s: %d", vga_ui(li, U_AX_VOWEL), g_res.clean_vowel_frames);
        } else if (c == 2) {
            title = vga_ui(li, U_AX_SOFT);
            char hs[24], hnrs[20], sc[20];
            if (g_res.has_h1_h2) snprintf(hs, sizeof(hs), "%+.2f dB", g_res.h1_h2_median_db);
            else snprintf(hs, sizeof(hs), "%s", na_s);
            if (g_res.hnr_median_db > -90.0) snprintf(hnrs, sizeof(hnrs), "%.1f dB", g_res.hnr_median_db);
            else snprintf(hnrs, sizeof(hnrs), "%s", na_s);
            fmt_hz_opt(g_res.sibilant_cog_hz, na_s, sc, sizeof(sc));
            snprintf(l1, sizeof(l1), "H1–H2: %s", hs);
            snprintf(l2, sizeof(l2), "HNR: %s", hnrs);
            snprintf(l3, sizeof(l3), "%s: %s (%d)", vga_ui(li, U_AX_SIB), sc, g_res.sibilant_frames);
            snprintf(l4, sizeof(l4), "%s: %.2f%% / %.1f%%", vga_ext_str(li, X_AND_METRIC_JITTER_FRY), g_res.jitter_local_pct, g_res.vocal_fry_pct);
        } else {
            title = vga_ui(li, U_DET_SEC1);
            if (title[0] == '1' && title[1] == '.' && title[2] == ' ') title += 3;
            snprintf(l1, sizeof(l1), "%s / %s · %d Hz", g_res.format_name, g_res.codec, g_res.orig_sr);
            snprintf(l2, sizeof(l2), "%.2fs (%s %.2fs)", g_res.analyzed_duration_s, vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s);
            snprintf(l3, sizeof(l3), "SNR / BW: %.1f dB | ~%d Hz", g_res.snr_db, g_res.effective_bandwidth_hz);
            snprintf(l4, sizeof(l4), "Peak / RMS: %.1f / %.1f dBFS", g_res.orig_peak_dbfs, g_res.orig_rms_dbfs);
        }

        gdi_draw_rect_w(hdc, cx + 14, y + 12, cw - 28, 20, title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_line(hdc, cx + 14, y + 36, cx + cw - 14, y + 36, pal->card_border, 1);
        gdi_draw_rect_w(hdc, cx + 14, y + 44, cw - 28, 18, l1, g_fnt_small, pal->text,  DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 66, cw - 28, 18, l2, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 88, cw - 28, 18, l3, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 110, cw - 28, 18, l4, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static __attribute__((noinline)) void paint_report_image(
    VgaCtx hdc, int W, int H, const ThemePal *pal, int li, const char *date_str
) {
    ensure_scratch();
    g_painting_export = 1;
    set_sw_clip(0, 0, W, H);
    gdi_fill_rect(hdc, 0, 0, W, H, pal->win_bg);
    gdi_ambient_aurora(W, H, pal);

    int mx = 32, mw = W - 64;
    int y = 22;

    /* 1. Top Header Strip (Title, Version, Date/Time, File) */
    gdi_studio_card(hdc, mx, y, mw, 74, 14, pal->header_bg, pal->card_border, 1);
    draw_app_icon_badge(hdc, mx + 14, y + 13, 48, pal);
    gdi_text_w(hdc, mx + 74, y + 14, vga_ui(li, U_APP_TITLE), g_fnt_h2, pal->text);

    char sub[192];
    snprintf(sub, sizeof(sub), "%s  ·  %.160s", VGA_APP_VERSION, g_res.filename);
    gdi_draw_rect_w(hdc, mx + 74, y + 40, mw / 2 - 82, 20, sub, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    char dbadge[96];
    snprintf(dbadge, sizeof(dbadge), "%s: %s", vga_ui(li, U_RPT_DATE), (date_str && date_str[0]) ? date_str : "--");
    gdi_draw_rect_w(hdc, mx + mw / 2, y + 16, mw / 2 - 18, 22, dbadge, g_fnt_bold, pal->mint, DT_RIGHT | DT_SINGLELINE);
    char meta_r[128];
    snprintf(meta_r, sizeof(meta_r), "%.1fs (%s %.1fs)  |  %d Hz  |  SNR %.1f dB",
             g_res.analyzed_duration_s, vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.orig_sr, g_res.snr_db);
    gdi_draw_rect_w(hdc, mx + mw / 2, y + 40, mw / 2 - 18, 20, meta_r, g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE);
    y += 86;

    /* 2. Verdict Hero Card (Dual Pink & Blue Radiance in Dark & Light) */
    int vh = 136;
    gdi_radiance_card(hdc, mx, y, mw, vh, 14, pal->card_bg, pal->card_border, 1, pal, 1.25);
    gdi_draw_f2m_gradient_bar(hdc, mx + 12, y + 1, mw - 24, 3, 2, pal);

    char fp_s[24], mp_s[24], note[16], clbl[96];
    snprintf(fp_s, sizeof(fp_s), "%.1f%%", g_res.female_pct);
    snprintf(mp_s, sizeof(mp_s), "%.1f%%", g_res.male_pct);
    gdi_text_w(hdc, mx + 24, y + 16, fp_s, g_fnt_hero, pal->female);
    gdi_text_w(hdc, mx + 24, y + 56, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted);
    gdi_draw_rect_w(hdc, mx + mw - 244, y + 16, 220, 40, mp_s, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 244, y + 56, 220, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE);

    const char *verd = vga_tr_verdict(g_res.scores.verdict_code, g_lang);
    const char *conf = vga_tr_conf(g_res.scores.conf_code, g_lang);
    uint32_t vc  = (g_res.female_pct >= 60.0) ? pal->female    : ((g_res.male_pct >= 60.0) ? pal->male    : pal->overlap);
    uint32_t vbg = (g_res.female_pct >= 60.0) ? pal->female_bg : ((g_res.male_pct >= 60.0) ? pal->male_bg : pal->overlap_bg);
    snprintf(clbl, sizeof(clbl), "·  %s", conf);
    int pw = gdi_measure_text_w(hdc, verd, g_fnt_small) + 32; if (pw < 136) pw = 136;
    int cw = gdi_measure_text_w(hdc, clbl, g_fnt_body);
    int px0 = mx + mw / 2 - (pw + 10 + cw) / 2;
    gdi_round_rect(hdc, px0, y + 18, pw, 26, 24, vbg, vc, 1);
    gdi_draw_rect_w(hdc, px0, y + 18, pw, 26, verd, g_fnt_small, vc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    gdi_text_w(hdc, px0 + pw + 10, y + 23, clbl, g_fnt_body, pal->muted);

    vga_hz_to_note(g_res.f0_median, note, sizeof(note));
    char vtl_s[24];
    if (g_res.vtl_cm > 0.0) snprintf(vtl_s, sizeof(vtl_s), "%.2f cm", g_res.vtl_cm);
    else snprintf(vtl_s, sizeof(vtl_s), "%s", vga_ui(li, U_NA));
    snprintf(clbl, sizeof(clbl), "F0 %.1f Hz (%s)  |  VTL %s  |  SNR %.1f dB",
             g_res.f0_median, note, vtl_s, g_res.snr_db);
    gdi_draw_rect_w(hdc, mx + 220, y + 52, mw - 440, 20, clbl, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);

    int bar_x = mx + 24, bar_w = mw - 48, bar_y = y + 84, bar_h = 16;
    gdi_draw_f2m_gradient_bar(hdc, bar_x, bar_y, bar_w, bar_h, 8, pal);
    gdi_line(hdc, bar_x + bar_w / 2, bar_y - 2, bar_x + bar_w / 2, bar_y + bar_h + 2, pal->muted, 1);
    int nx = bar_x + (int)(vga_clamp((100.0 - g_res.female_pct) / 100.0, 0.005, 0.995) * bar_w);
    uint32_t rep_acc = (g_res.female_pct >= 58.0) ? pal->female : ((g_res.female_pct <= 42.0) ? pal->male : pal->iris_glow);
    gdi_radial_glow(nx, bar_y + bar_h / 2, 22, rep_acc, 0.28);
    gdi_round_rect(hdc, nx - 6, bar_y - 5, 12, bar_h + 10, 6, pal->card_bg, rep_acc, 2);
    gdi_round_rect(hdc, nx - 2, bar_y - 1, 4, bar_h + 2, 2, pal->needle, pal->needle, 0);
    gdi_draw_rect_w(hdc, bar_x, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_L), g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + bar_w / 3, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_M), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + (2 * bar_w) / 3, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_R), g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);
    y += vh + 12;

    /* 3. Overview Row: Summary + 5-Pillar Compact Bars (left) & 5-Corner Radar (right) */
    int rw = 340, lw = mw - rw - 14;
    vga_build_beginner_summary(&g_res, g_lang, g_sc->summary, sizeof(g_sc->summary));
    int sh_sum = gdi_measure_wrapped_h(hdc, g_sc->summary, lw - 32, g_fnt_small);
    int sum_h = sh_sum + 42;
    if (sum_h < 116) sum_h = 116;
    if (sum_h > 144) sum_h = 144;
    int ov_h = 304;
    if (sum_h > 134) ov_h = sum_h + 10 + 160;
    draw_overview_radar(hdc, mx + mw - rw, y, rw, ov_h, pal, li);

    gdi_round_rect(hdc, mx, y, lw, sum_h, 14, pal->sum_bg, pal->sum_border, 1);
    gdi_text_w(hdc, mx + 16, y + 10, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text);
    gdi_draw_rect_w(hdc, mx + 16, y + 32, lw - 32, sum_h - 38, g_sc->summary, g_fnt_small, pal->text, DT_LEFT | DT_WORDBREAK);

    int pil_y = y + sum_h + 10, pil_h = ov_h - sum_h - 10;
    gdi_round_rect(hdc, mx, pil_y, lw, pil_h, 14, pal->card_bg, pal->card_border, 1);
    int prof = get_effective_profile_mode();
    int row_step = (pil_h - 16) / 5;
    if (row_step < 26) row_step = 26;
    for (int i = 0; i < 5; ++i) {
        vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                              g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                              g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                              g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));
        int ry = pil_y + 8 + i * row_step;
        gdi_draw_rect_w(hdc, mx + 16, ry, 185, 22, g_sc->short_n, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, mx + 206, ry, lw - 526, 22, g_sc->meas, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        int mbx = mx + lw - 310, mbw = 180;
        int has_p = g_res.scores.has_prob[i];
        double fp = g_res.scores.probs[i] * 100.0;
        if (has_p) {
            gdi_draw_f2m_gradient_bar(hdc, mbx, ry + 7, mbw, 8, 4, pal);
            int tx = mbx + (int)(vga_clamp((100.0 - fp) / 100.0, 0.02, 0.98) * mbw);
            gdi_round_rect(hdc, tx - 3, ry + 5, 6, 12, 2, pal->needle, pal->needle, 0);
        } else {
            gdi_round_rect(hdc, mbx, ry + 7, mbw, 8, 4, pal->chart_bg, pal->card_border, 1);
        }
        char pstr[40];
        if (!has_p) snprintf(pstr, sizeof(pstr), "%s", vga_ui(li, U_NA));
        else if (prof == 1) snprintf(pstr, sizeof(pstr), "%.0f%% %s", 100.0 - fp, vga_ui(li, U_MALE_W));
        else if (prof == 2) {
            double nb = 100.0 - fabs(fp - 50.0) * 2.0; if (nb < 0.0) nb = 0.0;
            snprintf(pstr, sizeof(pstr), "%.0f%% %s", nb, vga_ui(li, U_NEUTRAL_W));
        } else snprintf(pstr, sizeof(pstr), "%.0f%% %s", fp, vga_ui(li, U_FEMALE_W));
        uint32_t tc = !has_p ? pal->muted : (fp >= 62.0 ? pal->female : (fp <= 38.0 ? pal->male : pal->purple_txt));
        gdi_draw_rect_w(hdc, mx + lw - 122, ry, 108, 22, pstr, g_fnt_small, tc, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    }
    y += ov_h + 12;

    /* 4. Pitch Graphics Row */
    int pt_w = 720, ph_w = mw - pt_w - 14, row4_h = 328;
    draw_pitch_timeline(hdc, mx, y, pt_w, row4_h, &g_res, pal, li);
    draw_pitch_histogram(hdc, mx + pt_w + 14, y, ph_w, row4_h, &g_res, pal, li);
    y += row4_h + 12;

    /* 5. Resonance & Formants Row */
    int vw = (mw - 14) / 2, row5_h = 402;
    draw_vowel_space(hdc, mx, y, vw, row5_h, &g_res, pal, li);
    draw_vtl_ladder(hdc, mx + vw + 14, y, mw - vw - 14, row5_h, &g_res, pal, li);
    y += row5_h + 12;

    /* 6. Summary Acoustic Metrics Strip & Footer */
    paint_report_metrics_strip(hdc, mx, mw, y, pal, li);
    y += 160;
    gdi_draw_rect_w(hdc, mx + 6, y, mw / 2, 22, vga_ui(li, U_RPT_FOOTER), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw / 2, y, mw / 2 - 6, 22, dbadge, g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    g_painting_export = 0;
}

#endif /* VGA_UI_MODALS_H */
