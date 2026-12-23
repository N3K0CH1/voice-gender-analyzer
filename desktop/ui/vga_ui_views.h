#ifndef VGA_UI_VIEWS_H
#define VGA_UI_VIEWS_H

#include "vga_ui_charts.h"

/* -------------------------------------------------------------------------
   Paint Routines: HeaderBar, Welcome, Live Studio, Verdict + 5 Tabs, Settings
   ------------------------------------------------------------------------- */
static __attribute__((noinline)) void paint_header(VgaCtx hdc, int W, const ThemePal *pal, int li) {
    int dark_hdr = (strcmp(g_theme, "dark") == 0);
    gdi_fill_rect(hdc, 0, 0, W, g_header_h, pal->header_bg);
    gdi_radial_glow(W * 12 / 100, 0, 220, pal->female_glow, dark_hdr ? 0.065 : 0.085);
    gdi_radial_glow(W * 88 / 100, 0, 220, pal->male_glow,   dark_hdr ? 0.065 : 0.085);
    gdi_line(hdc, 0, g_header_h - 1, W, g_header_h - 1, pal->header_line, 1);

    /* Responsive Row-1 Cluster Measurement (prevents overlap at 150%-175% scale & narrow widths) */
    int compact_r1 = (W < 860);
    const char *open_s = vga_ui(li, U_OPEN_AUDIO);
    const char *live_s = vga_ui(li, U_LIVE_RECORD);
    int open_w = gdi_measure_text_w(hdc, open_s, g_fnt_bold) + 24;
    if (open_w < 92) open_w = 92;
    if (open_w > 148) open_w = 148;
    int live_w = gdi_measure_text_w(hdc, live_s, g_fnt_bold) + (g_live_active ? 36 : 24);
    if (live_w < (g_live_active ? 104 : 92)) live_w = (g_live_active ? 104 : 92);
    int live_cap = g_live_active ? 164 : 148;
    if (live_w > live_cap) live_w = live_cap;

    char exp_lbl[48];
    snprintf(exp_lbl, sizeof(exp_lbl), "%s  ▾", vga_ui(li, U_EXPORT_BTN));
    int exp_w = gdi_measure_text_w(hdc, exp_lbl, g_fnt_bold) + 34;
    if (exp_w < 94) exp_w = 94;
    if (exp_w > 140) exp_w = 140;

    char lang_code_up[8];
    const char *lc_src = (li >= 0 && li < VGA_NUM_LANGS) ? VGA_LANG_CODES[li] : "en";
    lang_code_up[0] = (char)toupper((unsigned char)lc_src[0]);
    lang_code_up[1] = lc_src[1] ? (char)toupper((unsigned char)lc_src[1]) : '\0';
    lang_code_up[2] = '\0';
    char lang_pill_lbl[24];
    snprintf(lang_pill_lbl, sizeof(lang_pill_lbl), "%s ▾", lang_code_up);
    int lang_pw = compact_r1 ? 52 : 72;

    int gap_btn = compact_r1 ? 4 : 6;
    int step_ic = compact_r1 ? 35 : 38;
    int fixed_r1 = (10 + 36) + gap_btn + 14 + (12 + 34 + 34 + (compact_r1 ? 34 : 40)) + 3 * step_ic + lang_pw + gap_btn;
    int max_text_btns = W - fixed_r1;
    if (max_text_btns < 192) max_text_btns = 192;
    int cur_text_btns = open_w + live_w + exp_w;
    if (cur_text_btns > max_text_btns) {
        double sc_b = (double)max_text_btns / (double)cur_text_btns;
        open_w = (int)((double)open_w * sc_b);
        live_w = (int)((double)live_w * sc_b);
        exp_w  = max_text_btns - open_w - live_w;
        if (open_w < 64) open_w = 64;
        if (live_w < 64) live_w = 64;
        if (exp_w < 64)  exp_w  = 64;
    }

    /* Left Action Cluster: App Icon + Open Audio + Live Record */
    int lx = 10;
    add_hit(lx, 11, 30, 30, ACT_OPEN_HELP, 0, 1);
    draw_app_icon_badge(hdc, lx, 11, 30, pal);
    lx += compact_r1 ? 34 : 36;

    int can_open_or_live = !g_analyzing;
    draw_btn(hdc, lx, 10, open_w, 32, 7, open_s, 0,
             can_open_or_live ? pal->primary_bg : pal->sec_bg, pal->primary_hov, pal->primary_bg, 0,
             can_open_or_live ? rgb(255, 255, 255) : pal->muted,
             g_fnt_bold, ACT_OPEN_FILE, 0, 1, can_open_or_live);
    lx += open_w + gap_btn;
    draw_btn(hdc, lx, 10, live_w, 32, 7, g_live_active ? "" : live_s, 0,
             g_live_active ? pal->coral : pal->sec_bg, g_live_active ? pal->coral : pal->sec_hov,
             pal->sec_bg, 0, g_live_active ? rgb(255, 255, 255) : (can_open_or_live ? pal->text : pal->muted),
             g_fnt_bold, ACT_GO_LIVE, 0, 1, can_open_or_live);
    if (g_live_active) {
        gdi_circle_f((double)(lx + 12), 26.0, 3.6, rgb(255, 255, 255), rgb(255, 255, 255), 0.0, 0.95);
        gdi_draw_rect_w(hdc, lx + 20, 10, live_w - 27, 32, live_s, g_fnt_bold, rgb(255, 255, 255),
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    int left_end = lx + live_w + 10;

    /* Right Action Cluster + Adwaita Circular Window Controls */
    int rx = W - 12;
    /* Close circle */
    int c_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_CLOSE, 0, 1);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double wcx = (double)(rx - 14), wcy = 26.0;
    gdi_circle_f(wcx, wcy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.0, wcy - 4.0, wcx + 4.0, wcy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(wcx - 4.0, wcy + 4.0, wcx + 4.0, wcy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    rx -= 34;

    /* Maximize / Restore circle (up chevron) */
    int m_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_MAX, 0, 1);
    int m_hov = (m_idx >= 0 && g_hover_idx == m_idx);
    wcx = (double)(rx - 14);
    gdi_circle_f(wcx, wcy, 13.0, m_hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.5, wcy + 2.0, wcx,       wcy - 2.5, pal->text, 1.7, 1.0);
    gdi_line_aa(wcx,       wcy - 2.5, wcx + 4.5, wcy + 2.0, pal->text, 1.7, 1.0);
    rx -= 34;

    /* Minimize circle (down chevron) */
    int n_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_MIN, 0, 1);
    int n_hov = (n_idx >= 0 && g_hover_idx == n_idx);
    wcx = (double)(rx - 14);
    gdi_circle_f(wcx, wcy, 13.0, n_hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.5, wcy - 2.0, wcx,       wcy + 2.5, pal->text, 1.7, 1.0);
    gdi_line_aa(wcx,       wcy + 2.5, wcx + 4.5, wcy - 2.0, pal->text, 1.7, 1.0);
    rx -= compact_r1 ? 34 : 40;

    /* Settings Gear + Quick Theme Toggle (Sun/Moon) + Help (?) + Quick Language Pill (EN ▾) + Export ▾ Menu */
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", 8, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, pal->text, g_fnt_bold, ACT_OPEN_SETTINGS, 0, 1, 1);
    rx -= step_ic;
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", dark_hdr ? 17 : 18, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0,
             dark_hdr ? pal->overlap : pal->primary_bg, g_fnt_bold, ACT_SET_THEME, dark_hdr ? 1 : 0, 1, 1);
    rx -= step_ic;
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", 11, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, pal->text, g_fnt_bold, ACT_OPEN_HELP, 0, 1, 1);
    rx -= step_ic;

    g_hdr_lang_btn_x = rx - lang_pw;
    g_hdr_lang_btn_w = lang_pw;
    draw_btn(hdc, g_hdr_lang_btn_x, 10, lang_pw, 32, 7, lang_pill_lbl, compact_r1 ? 0 : 19,
             g_show_hdr_lang_menu ? pal->tab_act : pal->sec_bg, pal->sec_hov,
             g_show_hdr_lang_menu ? pal->primary_bg : pal->card_border,
             g_show_hdr_lang_menu ? 1 : 0,
             g_show_hdr_lang_menu ? pal->mint : pal->text,
             g_fnt_small, ACT_TOGGLE_HDR_LANG_MENU, 0, 1, 1);
    rx = g_hdr_lang_btn_x - gap_btn;

    int can_export = (!g_analyzing && !g_live_active && (g_has_result || g_play_n > 0 || g_live_len >= 4410));
    g_export_btn_x = rx - exp_w;
    g_export_btn_w = exp_w;

    draw_btn(hdc, g_export_btn_x, 10, exp_w, 32, 7, exp_lbl, 12,
             can_export ? (g_show_export_menu ? pal->tab_act : pal->sec_bg) : pal->header_bg,
             pal->sec_hov,
             g_show_export_menu ? pal->primary_bg : pal->card_border,
             (can_export && !g_show_export_menu) ? 0 : 1,
             can_export ? pal->text : pal->muted, g_fnt_bold, ACT_TOGGLE_EXPORT_MENU, 0, 1, can_export);
    int right_start = g_export_btn_x - 10;

    /* Two-row divider when narrow logical width triggers compact 92px header */
    int two_row = (g_header_h > 52);
    if (two_row) gdi_line(hdc, 0, 51, W, 51, pal->header_line, 1);

    /* Center / Row-2 5-Tab Switcher — clean fit + active bottom accent indicator */
    int avail = two_row ? (W - 24) : (right_start - left_end);
    int area_x = two_row ? 12 : left_end;
    int tab_y = two_row ? 56 : 10;
    int tab_h = two_row ? 30 : 32;
    int ul_y  = tab_y + tab_h - 2;
    if (avail >= 260) {
        static const int tab_keys[5] = {U_TAB_OVERVIEW, U_TAB_COACHING, U_TAB_PITCH, U_TAB_FORMANTS, U_TAB_DETAILS};
        int tw_full[5];
        int sum_w = 0;
        for (int i = 0; i < 5; ++i) {
            tw_full[i] = gdi_measure_text_w(hdc, vga_ui(li, tab_keys[i]), g_fnt_bold) + 34;
            sum_w += tw_full[i] + 4;
        }
        sum_w -= 4;
        double scale = (avail < sum_w) ? ((double)avail / (double)sum_w) : 1.0;
        int actual_w = (int)((double)sum_w * scale);
        int tx = area_x + (avail - actual_w) / 2;
        for (int i = 0; i < 5; ++i) {
            int bw = (int)((double)tw_full[i] * scale);
            int act = (g_mode == MODE_RESULT && g_tab == i);
            uint32_t bg = act ? pal->tab_act : pal->header_bg;
            uint32_t t_col = act ? pal->text : (g_has_result ? pal->text : blend_rgb(pal->muted, pal->header_bg, 0.25));
            draw_btn(hdc, tx, tab_y, bw, tab_h, 7, vga_ui(li, tab_keys[i]), i + 1,
                     bg, pal->sec_bg, act ? pal->card_border : bg, act ? 1 : 0,
                     t_col, g_fnt_bold, ACT_TAB_SELECT, i, 1, 1);
            if (act && bw > 24) {
                gdi_draw_f2m_gradient_bar(hdc, tx + 10, ul_y, bw - 20, 2, 2, pal);
            }
            tx += bw + (int)(4.0 * scale);
        }
    }
}

static __attribute__((noinline)) void paint_welcome(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    gdi_ambient_aurora(W, H, pal);
    int card_w = (W - 48 < 720) ? (W - 48) : 720;
    if (card_w < 320) card_w = W - 24;
    int card_x = (W - card_w) / 2;
    int dw = card_w - 56;
    int compact = (H - g_header_h < 510);
    int show_trust = (H - g_header_h >= 560);
    int pad_v = compact ? 14 : 22;
    int wh = compact ? 68 : 108;
    int dh = gdi_measure_wrapped_h(hdc, vga_ui(li, U_WELCOME_DESC), dw, g_fnt_body);
    int title_off = pad_v + wh + (compact ? 12 : 20);
    int desc_off  = title_off + (compact ? 36 : 42);
    int btn_off   = desc_off + dh + (compact ? 14 : 22);
    int goal_off  = btn_off + (compact ? 48 : 54);
    int card_h    = goal_off + 28 + pad_v;
    int tot_h     = card_h + (show_trust ? 40 : 0);
    int y0 = g_header_h + ((H - 36) - g_header_h - tot_h) / 2;
    if (y0 < g_header_h + 10) y0 = g_header_h + 10;

    /* 1. Luminous Studio Hero Card with Dual Pink & Blue Radiance */
    gdi_radiance_card(hdc, card_x, y0, card_w, card_h, 22, pal->card_bg, pal->card_border, 1, pal, 1.20);
    gdi_draw_f2m_gradient_bar(hdc, card_x + 18, y0 + 1, card_w - 36, 3, 2, pal);

    /* 2. Inner Animated Studio Wave Stage */
    int ww = card_w - 40;
    int wx = card_x + 20;
    int wy = y0 + pad_v;
    int dark_w = (strcmp(g_theme, "dark") == 0);
    gdi_studio_card(hdc, wx, wy, ww, wh, 16, pal->chart_bg, pal->sum_border, 1);
    gdi_radial_glow_in_rrect(wx, wy, ww, wh, 16, 1, wx + ww / 4, wy + wh / 2, 160, pal->female_glow, dark_w ? 0.14 : 0.18);
    gdi_radial_glow_in_rrect(wx, wy, ww, wh, 16, 1, wx + (3 * ww) / 4, wy + wh / 2, 160, pal->male_glow, dark_w ? 0.14 : 0.18);

    int n_bars = 36;
    double step = (double)(ww - 40) / (double)n_bars;
    int mid_y = wy + wh / 2;
    for (int i = 0; i < n_bars; ++i) {
        int bx = wx + 20 + (int)(i * step + step * 0.3);
        double env = sin(M_PI * (i + 0.5) / (double)n_bars);
        double amp = (0.30 + 0.65 * fabs(sin(g_anim_phase * 1.15 + i * 0.34))) * (wh * 0.36) * env;
        uint32_t base_c = (i < n_bars * 0.4) ? pal->female : ((i < n_bars * 0.65) ? pal->mint : pal->male);
        uint32_t col = blend_rgb(pal->chart_bg, base_c, dark_w ? 0.34 : 0.38);
        int bw = (int)(step * 0.42); if (bw < 3) bw = 3;
        gdi_round_rect(hdc, bx, mid_y - (int)amp, bw, (int)(amp * 2.0), 3, col, col, 0);
    }
    const struct { double freq, spd, amp_r; int ci; } waves[3] = {
        {2.2,  1.0, 0.28, 0},
        {3.1, -1.4, 0.20, 1},
        {1.7,  0.7, 0.24, 2}
    };
    for (int l = 0; l < 3; ++l) {
        uint32_t wc = (waves[l].ci == 0) ? pal->female : ((waves[l].ci == 1) ? pal->mint : pal->male);
        double px0 = 0.0, py0 = (double)mid_y;
        for (int ox = 16; ox <= ww - 16; ox += 2) {
            double u = (double)(ox - 16) / (double)(ww - 32);
            double env = pow(sin(M_PI * u), 1.2);
            double yy = (double)mid_y + sin(u * M_PI * 2.0 * waves[l].freq + g_anim_phase * waves[l].spd) * ((double)wh * waves[l].amp_r * env);
            if (ox > 16) gdi_line_aa((double)wx + px0, py0, (double)(wx + ox), yy, wc, 2.2, 0.94);
            px0 = (double)ox; py0 = yy;
        }
    }

    /* 3. Title, Description, Primary/Secondary Pill CTAs & Voice Goal Pill */
    gdi_draw_rect_w(hdc, card_x + 24, y0 + title_off, card_w - 48, 36,
                    vga_ui(li, U_APP_TITLE),
                    g_fnt_big, pal->text, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    gdi_draw_rect_w(hdc, (W - dw) / 2, y0 + desc_off, dw, dh + 10,
                    vga_ui(li, U_WELCOME_DESC), g_fnt_body, pal->muted, DT_CENTER | DT_WORDBREAK);

    const char *bf = vga_ui(li, U_CHOOSE_FILE);
    const char *bl = vga_ui(li, U_RECORD_LIVE);
    int w1 = gdi_measure_text_w(hdc, bf, g_fnt_title) + 42;
    if (w1 < 188) w1 = 188;
    if (w1 > 286) w1 = 286;
    int w2 = gdi_measure_text_w(hdc, bl, g_fnt_title) + 42;
    if (w2 < 196) w2 = 196;
    if (w2 > 296) w2 = 296;
    if (w1 + w2 + 14 > card_w - 36) {
        int avail_b = card_w - 50;
        w1 = avail_b / 2;
        w2 = avail_b - w1;
    }
    int bx1 = W / 2 - (w1 + w2 + 14) / 2;
    int bx2 = bx1 + w1 + 14;
    draw_btn(hdc, bx1, y0 + btn_off, w1, 42, 40, bf, 0,
             pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_title, ACT_OPEN_FILE, 0, 0, 1);
    draw_btn(hdc, bx2, y0 + btn_off, w2, 42, 40, bl, 0,
             pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_title, ACT_GO_LIVE, 0, 0, 1);

    /* Clickable active Voice Goal pill */
    int gy = y0 + goal_off;
    const char *id_name = vga_ui(li, U_NA);
    uint32_t id_col = pal->muted;
    uint32_t id_bg  = pal->sec_bg;
    if (strcmp(g_identity, "female") == 0) { id_name = vga_desk_str(li, DS_ONB_FEMALE); id_col = pal->female; id_bg = pal->female_bg; }
    else if (strcmp(g_identity, "male") == 0) { id_name = vga_desk_str(li, DS_ONB_MALE); id_col = pal->male; id_bg = pal->male_bg; }
    else if (strcmp(g_identity, "nonbinary") == 0) {
        id_name = vga_desk_str(li, DS_ONB_NB);
        id_col = dark_w ? pal->purple_txt : rgb(124, 58, 237);
        id_bg  = pal->purple_bg;
    }
    char goal_s[128];
    snprintf(goal_s, sizeof(goal_s), "%s: %s  ▾", vga_desk_str(li, DS_GOAL_LBL), id_name);
    int gw = gdi_measure_text_w(hdc, goal_s, g_fnt_small) + 44;
    if (gw < 168) gw = 168;
    if (gw > card_w - 40) gw = card_w - 40;
    int gx = (W - gw) / 2;
    int g_idx = add_hit(gx, gy, gw, 28, ACT_OPEN_ONBOARDING, 0, 0);
    int g_hov = (g_idx >= 0 && g_hover_idx == g_idx);
    gdi_round_rect(hdc, gx, gy, gw, 28, 28, g_hov ? pal->sec_hov : id_bg, id_col, 1);
    gdi_circle_f((double)(gx + 15), (double)(gy + 14), 4.2, id_col, id_col, 0.0, 1.0);
    gdi_draw_rect_w(hdc, gx + 25, gy, gw - 35, 28, goal_s, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    if (show_trust) {
        const char *tp[3] = {
            vga_desk_str(li, DS_TRUST_OFFLINE),
            vga_desk_str(li, DS_TRUST_FORMATS),
            vga_desk_str(li, DS_TRUST_PILLARS)
        };
        uint32_t tfg[3] = {pal->mint, pal->male, pal->female};
        uint32_t tbg[3] = {pal->green_bg, pal->male_bg, pal->female_bg};
        int tpw[3], tot_tp = 0;
        for (int i = 0; i < 3; ++i) {
            tpw[i] = gdi_measure_text_w(hdc, tp[i], g_fnt_small) + 24;
            if (tpw[i] < 100) tpw[i] = 100;
            tot_tp += tpw[i] + ((i < 2) ? 10 : 0);
        }
        int tx = (W - tot_tp) / 2, ty = y0 + card_h + 14;
        for (int i = 0; i < 3; ++i) {
            gdi_round_rect(hdc, tx, ty, tpw[i], 25, 25, dark_w ? pal->card_bg : tbg[i], dark_w ? pal->card_border : tfg[i], 1);
            gdi_draw_rect_w(hdc, tx, ty, tpw[i], 25, tp[i], g_fnt_small, tfg[i], DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            tx += tpw[i] + 10;
        }
    }

    gdi_draw_rect_w(hdc, 24, H - 32, W - 48, 20, vga_ui(li, U_HINT_SHORTCUTS), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    g_scroll_max = 0.0;
}

static __attribute__((noinline)) void paint_live_signal_meter(
    VgaCtx hdc, int cx, int y_m, int cw, const ThemePal *pal, int li
) {
    double eff_rms = (g_live_smooth_rms > g_live_snap.level_rms) ? g_live_smooth_rms : g_live_snap.level_rms;
    double eff_pk  = (g_live_peak_lvl > eff_rms * 1.414) ? g_live_peak_lvl : (eff_rms * 1.414);
    if (eff_pk > 1.0) eff_pk = 1.0;
    double dbfs = (eff_rms > 1e-5) ? (20.0 * log10(eff_rms)) : -60.0;
    double pk_db = (eff_pk > 1e-5) ? (20.0 * log10(eff_pk)) : -60.0;

    int sig_key = DS_SIG_READY;
    uint32_t sig_fg = pal->muted;
    uint32_t sig_bg = pal->sec_bg;
    int active_sig = (g_live_active || eff_rms > 0.002);
    if (active_sig) {
        if (eff_pk >= 0.96 || dbfs >= -2.5) {
            sig_key = DS_SIG_HOT; sig_fg = pal->coral; sig_bg = pal->coral_bg;
        } else if (dbfs >= -34.0) {
            sig_key = DS_SIG_GOOD; sig_fg = pal->green; sig_bg = pal->green_bg;
        } else if (dbfs >= -47.0) {
            sig_key = DS_SIG_LOW; sig_fg = pal->overlap; sig_bg = pal->overlap_bg;
        } else {
            sig_key = DS_SIG_SILENT; sig_fg = pal->muted; sig_bg = pal->sec_bg;
        }
    }

    char badge_s[96];
    if (active_sig && dbfs > -55.0) {
        snprintf(badge_s, sizeof(badge_s), "%s · %.0f dB", vga_desk_str(li, sig_key), dbfs);
    } else {
        snprintf(badge_s, sizeof(badge_s), "%s", vga_desk_str(li, sig_key));
    }
    int bw = gdi_measure_text_w(hdc, badge_s, g_fnt_small) + 26;
    if (bw < 104) bw = 104;
    if (bw > cw / 2) bw = cw / 2;

    int show_badge = (cw >= 240);
    int mw_bar = show_badge ? (cw - bw - 8) : cw;
    if (mw_bar < 80) mw_bar = cw;

    gdi_round_rect(hdc, cx, y_m + 3, mw_bar, 14, 7, pal->chart_bg, pal->card_border, 1);
    double u_rms = active_sig ? vga_clamp((dbfs + 54.0) / 54.0, 0.0, 1.0) : 0.0;
    double u_pk  = active_sig ? vga_clamp((pk_db + 54.0) / 54.0, 0.0, 1.0) : 0.0;
    const int n_seg = 24;
    int inner_w = mw_bar - 8;
    for (int s = 0; s < n_seg && inner_w >= 48; ++s) {
        int sx0 = cx + 4 + (s * inner_w) / n_seg;
        int sx1 = cx + 4 + ((s + 1) * inner_w) / n_seg - 2;
        if (sx1 <= sx0) sx1 = sx0 + 1;
        double su = ((double)s + 0.5) / (double)n_seg;
        uint32_t zone_c = (s >= 20) ? pal->coral : ((s >= 15) ? pal->overlap : pal->mint);
        int lit = (u_rms >= su);
        uint32_t fill = lit ? zone_c : blend_rgb(pal->chart_bg, zone_c, 0.16);
        gdi_round_rect(hdc, sx0, y_m + 5, sx1 - sx0, 10, 2, fill, fill, 0);
    }
    if (active_sig && u_pk > 0.04 && inner_w >= 48) {
        int px_pk = cx + 4 + (int)(u_pk * (double)(inner_w - 2));
        uint32_t pk_c = (u_pk >= 0.84) ? pal->coral : pal->needle;
        gdi_round_rect(hdc, px_pk, y_m + 4, 2, 12, 1, pk_c, pk_c, 0);
    }

    if (show_badge && mw_bar < cw) {
        int bx = cx + mw_bar + 8;
        gdi_round_rect(hdc, bx, y_m, bw, 20, 14, sig_bg, sig_fg, 1);
        gdi_circle_f((double)(bx + 10), (double)(y_m + 10), 3.2, sig_fg, sig_fg, 0.0, 1.0);
        gdi_draw_rect_w(hdc, bx + 16, y_m, bw - 22, 20, badge_s, g_fnt_small, sig_fg,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static __attribute__((noinline)) void paint_live_mode(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    gdi_ambient_aurora(W, H, pal);
    int mw = (W - 44 > 1160) ? 1160 : (W - 44);
    int mx = (W - mw) / 2;
    int y0 = g_header_h + 14;
    int y = y0 - (int)g_scroll_y;
    int dark = (strcmp(g_theme, "dark") == 0);

    int sv_live = vga_clip_push(hdc, 1, g_header_h, W - 1, H - 1);
    g_hit_clip_on = 1; g_hit_clip_y0 = g_header_h; g_hit_clip_y1 = H - 1;

    /* 0. Optional Active Practice Drill Banner */
    if (g_has_active_drill) {
        const char *ex_t = g_active_drill.exercise_title;
        const char *drill_name = (ex_t[0] && strcmp(ex_t, vga_ui(li, U_DRILL_LBL)) != 0)
            ? ex_t : g_active_drill.title;
        char banner_title[256];
        snprintf(banner_title, sizeof(banner_title), "%s: %s", vga_desk_str(li, DS_ACTIVE_DRILL), drill_name);
        int sh = gdi_measure_wrapped_h(hdc, g_active_drill.exercise_steps, mw - 40, g_fnt_body);
        int has_tgt = (g_active_drill.current_vs_target[0] != '\0');
        int dcard_h = 52 + (has_tgt ? 20 : 0) + sh;
        gdi_elevated_card(hdc, mx, y, mw, dcard_h, 14, pal->sum_bg, pal->sum_border, 1);
        gdi_draw_rect_w(hdc, mx + 18, y + 12, mw - 64, 22, banner_title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        draw_btn(hdc, mx + mw - 40, y + 8, 28, 28, 8, "", 16,
                 pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_bold, ACT_DISMISS_DRILL, 0, 0, 1);
        int ty = y + 38;
        if (has_tgt) {
            gdi_draw_rect_w(hdc, mx + 18, ty, mw - 36, 18, g_active_drill.current_vs_target, g_fnt_small, pal->mint, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
            ty += 20;
        }
        gdi_draw_rect_w(hdc, mx + 18, ty, mw - 36, sh + 6, g_active_drill.exercise_steps, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);
        y += dcard_h + 10;
    }

    /* 1. Prompt Card matching Linux GTK4 (larger prompt text + dynamic Speaking Mode dropdown) */
    const char *pbody = vga_get_passage_body(g_lang, g_prompt_idx);
    int bh = gdi_measure_wrapped_h(hdc, pbody, mw - 40, g_fnt_prompt);
    int pcard_h = bh + 76;
    gdi_elevated_card(hdc, mx, y, mw, pcard_h, 14, pal->card_bg, pal->card_border, 1);
    const char *live_t = vga_ui(li, U_LIVE_TITLE);
    int lt_w = gdi_measure_text_w(hdc, live_t, g_fnt_h2);

    char dd_lbl[144];
    snprintf(dd_lbl, sizeof(dd_lbl), "%s  ▾", vga_get_passage_title(g_lang, g_prompt_idx));
    int dd_w = gdi_measure_text_w(hdc, dd_lbl, g_fnt_bold) + 32;
    if (dd_w < 230) dd_w = 230;
    int max_dd = mw - lt_w - 44;
    if (max_dd < 170) max_dd = 170;
    if (dd_w > 340) dd_w = 340;
    if (dd_w > max_dd) dd_w = max_dd;
    int dd_x = mx + mw - dd_w - 16;
    int lt_max_w = dd_x - (mx + 20) - 10;
    if (lt_max_w < 60) lt_max_w = 60;
    gdi_draw_rect_w(hdc, mx + 20, y + 14, lt_max_w, 26, live_t, g_fnt_h2, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (dd_x - (mx + 20 + lt_w) > 190) {
        gdi_draw_rect_w(hdc, dd_x - 210, y + 10, 200, 32,
                        vga_ui(li, U_PROMPT_MODE),
                        g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    }
    g_prompt_btn_x = dd_x;
    g_prompt_btn_w = dd_w;
    g_prompt_btn_y = y + 46;
    draw_btn(hdc, dd_x, y + 10, dd_w, 32, 14, dd_lbl, 0,
             pal->sec_bg, pal->sec_hov, g_show_prompt_menu ? pal->primary_bg : pal->card_border, 1,
             pal->text, g_fnt_bold, ACT_TOGGLE_PROMPT_MENU, 0, 0, 1);

    gdi_draw_rect_w(hdc, mx + 20, y + 52, mw - 40, bh + 10, pbody, g_fnt_prompt, pal->text, DT_LEFT | DT_WORDBREAK);
    y += pcard_h + 12;

    /* 2. Verdict/Control Card with Dual Pink & Blue Studio Radiance */
    gdi_radiance_card(hdc, mx, y, mw, 168, 14, pal->card_bg, pal->card_border, 1, pal, 1.05);
    gdi_draw_f2m_gradient_bar(hdc, mx + 14, y + 1, mw - 28, 3, 2, pal);
    char lf[24], lm[24];
    if (g_live_snap.voiced_count > 0) {
        snprintf(lf, sizeof(lf), "%.1f%%", g_live_snap.overall_female_pct);
        snprintf(lm, sizeof(lm), "%.1f%%", g_live_snap.overall_male_pct);
    } else {
        snprintf(lf, sizeof(lf), "--%%");
        snprintf(lm, sizeof(lm), "--%%");
    }
    int side_w = (mw < 760) ? 124 : 196;
    gdi_text_w(hdc, mx + 24, y + 14, lf, g_fnt_hero, pal->female);
    gdi_draw_rect_w(hdc, mx + 24, y + 56, side_w, 18, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_draw_rect_w(hdc, mx + mw - 24 - side_w, y + 14, side_w, 40, lm, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 24 - side_w, y + 56, side_w, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);

    int cx = mx + 24 + side_w + 12;
    int cw = mw - 2 * (side_w + 36);
    if (cw < 160) {
        cw = (mw >= 400) ? (mw - 260) : (mw - 48);
        cx = mx + (mw - cw) / 2;
    }
    char el_str[24];
    vga_fmt_mm2_ss_tenths(g_live_snap.elapsed_s, el_str, sizeof(el_str));
    char lmeta[224];
    snprintf(lmeta, sizeof(lmeta),
             "%s: %s   %s: %.1fs   %s: %.28s",
             vga_ui(li, U_ELAPSED_WORD), el_str,
             vga_ui(li, U_VOICED_WORD), g_live_snap.voiced_s,
             vga_ui(li, U_INPUT_WORD), g_in_dev_names[g_mic_dev_idx]);
    gdi_draw_rect_w(hdc, cx, y + 14, cw, 18, lmeta, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    paint_live_signal_meter(hdc, cx, y + 35, cw, pal, li);

    char st[256];
    if (g_live_active && g_auto_stop_s > 0) {
        int rem = g_auto_stop_s - (int)g_live_snap.elapsed_s; if (rem < 0) rem = 0;
        snprintf(st, sizeof(st), vga_ui(li, U_AUTOSTOP_FMT), rem);
    } else if (g_live_active) {
        snprintf(st, sizeof(st), "%s", vga_ui(li, U_LISTENING));
    } else {
        snprintf(st, sizeof(st), "%s", vga_ui(li, U_LIVE_WAIT));
    }
    gdi_draw_rect_w(hdc, cx, y + 57, cw, 18, st, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Live Pitch + Live Resonance + 1-Click Active Voice Goal pills */
    char lp_s[96], lv_s[96], lg_s[128], lp_nt[16];
    double f0_show = (g_live_snap.cur_f0 > 0.0) ? g_live_snap.cur_f0 : g_live_snap.f0_median;
    if (f0_show > 0.0) {
        vga_hz_to_note(f0_show, lp_nt, sizeof(lp_nt));
        snprintf(lp_s, sizeof(lp_s), "%s: %.0f Hz (%s)", vga_desk_str(li, DS_LIVE_PITCH), f0_show, lp_nt);
    } else {
        snprintf(lp_s, sizeof(lp_s), "%s: --", vga_desk_str(li, DS_LIVE_PITCH));
    }
    if (g_live_snap.vtl_cm > 0.0) {
        snprintf(lv_s, sizeof(lv_s), "%s: %.1f cm", vga_desk_str(li, DS_LIVE_RES), g_live_snap.vtl_cm);
    } else {
        snprintf(lv_s, sizeof(lv_s), "%s: --", vga_desk_str(li, DS_LIVE_RES));
    }
    const char *lg_id = vga_ui(li, U_NA);
    uint32_t lg_col = pal->muted, lg_bg = pal->win_bg;
    if (strcmp(g_identity, "female") == 0) {
        lg_id = vga_desk_str(li, DS_ONB_FEMALE); lg_col = pal->female; lg_bg = pal->female_bg;
    } else if (strcmp(g_identity, "male") == 0) {
        lg_id = vga_desk_str(li, DS_ONB_MALE); lg_col = pal->male; lg_bg = pal->male_bg;
    } else if (strcmp(g_identity, "nonbinary") == 0) {
        lg_id = vga_desk_str(li, DS_ONB_NB); lg_col = dark ? pal->purple_txt : rgb(124, 58, 237); lg_bg = pal->purple_bg;
    }
    snprintf(lg_s, sizeof(lg_s), "%s: %s  ⟳", vga_desk_str(li, DS_GOAL_SHORT), lg_id);

    int pw1 = gdi_measure_text_w(hdc, lp_s, g_fnt_small) + 20; if (pw1 < 114) pw1 = 114;
    int pw2 = gdi_measure_text_w(hdc, lv_s, g_fnt_small) + 20; if (pw2 < 120) pw2 = 120;
    int pw3 = gdi_measure_text_w(hdc, lg_s, g_fnt_small) + 32; if (pw3 < 124) pw3 = 124;
    int show_lg = (pw1 + pw2 + pw3 + 20 <= mw - 36);
    int tot_pw = pw1 + 8 + pw2 + (show_lg ? (8 + pw3) : 0);
    int px_pills = mx + (mw - tot_pw) / 2;
    gdi_round_rect(hdc, px_pills, y + 78, pw1, 24, 24, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, px_pills + 4, y + 78, pw1 - 8, 24, lp_s, g_fnt_small, (f0_show > 0.0) ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_round_rect(hdc, px_pills + pw1 + 8, y + 78, pw2, 24, 24, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, px_pills + pw1 + 12, y + 78, pw2 - 8, 24, lv_s, g_fnt_small, (g_live_snap.vtl_cm > 0.0) ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (show_lg) {
        int gx_l = px_pills + pw1 + 8 + pw2 + 8;
        int g_idx = add_hit(gx_l, y + 78, pw3, 24, ACT_CYCLE_GOAL, 0, 0);
        int g_hov = (g_idx >= 0 && g_hover_idx == g_idx);
        gdi_round_rect(hdc, gx_l, y + 78, pw3, 24, 24, g_hov ? pal->sec_hov : lg_bg, lg_col, 1);
        gdi_circle_f((double)(gx_l + 12), (double)(y + 90), 3.6, lg_col, lg_col, 0.0, 1.0);
        gdi_draw_rect_w(hdc, gx_l + 20, y + 78, pw3 - 26, 24, lg_s, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    int by = y + 114;
    const char *bs1 = vga_ui(li, U_START_REC);
    const char *bs2 = vga_ui(li, U_STOP_REEVAL);
    const char *bs3 = g_live_active ? vga_desk_str(li, DS_CANCEL) : vga_ui(li, U_BACK);
    int bw1 = gdi_measure_text_w(hdc, bs1, g_fnt_bold) + 34; if (bw1 < 156) bw1 = 156; if (bw1 > 210) bw1 = 210;
    int bw2 = gdi_measure_text_w(hdc, bs2, g_fnt_bold) + 34; if (bw2 < 220) bw2 = 220; if (bw2 > 300) bw2 = 300;
    int bw3 = gdi_measure_text_w(hdc, bs3, g_fnt_bold) + 34; if (bw3 < 96) bw3 = 96; if (bw3 > 144) bw3 = 144;
    if (bw1 + bw2 + bw3 + 20 > mw - 24) {
        double bs = (double)(mw - 44) / (double)(bw1 + bw2 + bw3);
        bw1 = (int)(bw1 * bs); bw2 = (int)(bw2 * bs); bw3 = (int)(bw3 * bs);
    }
    int bx0 = mx + (mw - (bw1 + bw2 + bw3 + 20)) / 2;

    uint32_t stop_idle_bg = dark ? rgb(78, 44, 48) : rgb(248, 224, 226);
    uint32_t stop_idle_fg = dark ? rgb(210, 120, 126) : rgb(185, 70, 78);
    draw_btn(hdc, bx0, by, bw1, 38, 38, bs1, 0,
             (g_live_active || g_analyzing) ? pal->sec_bg : pal->primary_bg, pal->primary_hov, pal->primary_bg, 0,
             (g_live_active || g_analyzing) ? pal->muted : rgb(255, 255, 255), g_fnt_bold, ACT_LIVE_START, 0, 0, !g_live_active && !g_analyzing);
    draw_btn(hdc, bx0 + bw1 + 10, by, bw2, 38, 38, bs2, 0,
             g_live_active ? pal->coral : stop_idle_bg, pal->coral, pal->coral, 0,
             g_live_active ? rgb(255, 255, 255) : stop_idle_fg, g_fnt_bold, ACT_LIVE_STOP, 0, 0, g_live_active && !g_analyzing);
    draw_btn(hdc, bx0 + bw1 + bw2 + 20, by, bw3, 38, 38, bs3, 0,
             pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, g_analyzing ? pal->muted : pal->text, g_fnt_bold, ACT_LIVE_BACK, 0, 0, !g_analyzing);
    y += 180;

    /* 3. Dual Real-Time Charts Matching GTK4 _draw_live_charts */
    int y_unscrolled = y + (int)g_scroll_y;
    int ch = H - y_unscrolled - 16;
    if (ch < 340) ch = 340;
    gdi_elevated_card(hdc, mx, y, mw, ch, 12, pal->chart_bg, pal->card_border, 1);

    int ml = 60, mr = 20, mt = 28, mb = 24;
    int pw = mw - ml - mr;
    int half = (ch - 14) / 2;
    int ph1 = half - mt - mb;
    int px0 = mx + ml, py1 = y + mt;

    double t_end = (g_live_hist_n > 0) ? g_live_hist[g_live_hist_n - 1].t : 12.0;
    double t_start = (t_end > 12.0) ? (t_end - 12.0) : 0.0;
    double t_span = (t_end - t_start > 12.0) ? (t_end - t_start) : 12.0;

    /* Pitch bands + Active Voice Goal Target Zone highlight */
    const double f_lo = 60.0, f_hi = 340.0;
    int goal_id = (strcmp(g_identity, "female") == 0) ? 1
                : ((strcmp(g_identity, "male") == 0) ? 2
                : ((strcmp(g_identity, "nonbinary") == 0) ? 3 : 0));
    const struct { double lo, hi; uint32_t col; int k; } lbands[3] = {
        {VGA_PITCH_BAND_FEMALE_LO, VGA_PITCH_BAND_FEMALE_HI, pal->female,  U_BAND_F},
        {VGA_PITCH_BAND_MALE_HI,   VGA_PITCH_BAND_FEMALE_LO, pal->overlap, U_BAND_N},
        {VGA_PITCH_BAND_MALE_LO,   VGA_PITCH_BAND_MALE_HI,   pal->male,    U_BAND_M}
    };
    for (int b = 0; b < 3; ++b) {
        int by1 = py1 + (int)(ph1 * (1.0 - (lbands[b].hi - f_lo) / (f_hi - f_lo)));
        int by2 = py1 + (int)(ph1 * (1.0 - (lbands[b].lo - f_lo) / (f_hi - f_lo)));
        double bal = (goal_id > 0) ? 0.065 : 0.12;
        gdi_fill_rect_alpha(hdc, px0, by1, pw, by2 - by1, lbands[b].col, bal);
        uint32_t lbl_c = (goal_id > 0) ? blend_rgb(pal->chart_bg, lbands[b].col, 0.65) : lbands[b].col;
        if (b == 1) {
            int ny = by1 + ((by2 - by1) - 14) / 2 + ((goal_id == 1) ? 2 : 0);
            if (goal_id != 3) {
                gdi_draw_rect_w(hdc, px0 + 8, ny, pw - 16, 15, vga_ui(li, lbands[b].k), g_fnt_small, lbl_c, DT_RIGHT | DT_SINGLELINE);
            }
        } else if (b == 2) {
            if (goal_id != 2) {
                gdi_text_w(hdc, px0 + 8, by2 - 16, vga_ui(li, lbands[b].k), g_fnt_small, lbl_c);
            }
        } else {
            if (goal_id != 1) {
                gdi_text_w(hdc, px0 + 8, by1 + 2, vga_ui(li, lbands[b].k), g_fnt_small, lbl_c);
            }
        }
    }

    if (goal_id > 0) {
        double tgt_lo = (goal_id == 1) ? VGA_LIVE_TARGET_FEMALE_LO : ((goal_id == 2) ? VGA_LIVE_TARGET_MALE_LO : VGA_LIVE_TARGET_NB_LO);
        double tgt_hi = (goal_id == 1) ? VGA_LIVE_TARGET_FEMALE_HI : ((goal_id == 2) ? VGA_LIVE_TARGET_MALE_HI : VGA_LIVE_TARGET_NB_HI);
        uint32_t tgt_col = (goal_id == 1) ? pal->female : ((goal_id == 2) ? pal->male : (dark ? pal->purple_txt : rgb(124, 58, 237)));
        uint32_t tgt_bg  = (goal_id == 1) ? pal->female_bg : ((goal_id == 2) ? pal->male_bg : pal->purple_bg);
        const char *tgt_nm = vga_desk_str(li, (goal_id == 1) ? DS_ONB_FEMALE : ((goal_id == 2) ? DS_ONB_MALE : DS_ONB_NB));
        int ty1 = py1 + (int)(ph1 * (1.0 - (tgt_hi - f_lo) / (f_hi - f_lo)));
        int ty2 = py1 + (int)(ph1 * (1.0 - (tgt_lo - f_lo) / (f_hi - f_lo)));
        if (ty2 > ty1 + 4) {
            gdi_fill_rect_alpha(hdc, px0, ty1, pw, ty2 - ty1, tgt_col, dark ? 0.18 : 0.14);
            gdi_dashed_line(hdc, px0, ty1, px0 + pw, ty1, tgt_col);
            gdi_dashed_line(hdc, px0, ty2, px0 + pw, ty2, tgt_col);
            gdi_round_rect(hdc, px0, ty1, 4, ty2 - ty1, 2, tgt_col, tgt_col, 0);

            int in_zone = (f0_show >= tgt_lo && f0_show <= tgt_hi);
            char tz_lbl[144], tz_full[160];
            snprintf(tz_lbl, sizeof(tz_lbl), vga_desk_str(li, DS_TARGET_BAND_FMT), tgt_nm, (int)tgt_lo, (int)tgt_hi);
            if (in_zone) snprintf(tz_full, sizeof(tz_full), "%s  ✓", tz_lbl);
            else snprintf(tz_full, sizeof(tz_full), "%s", tz_lbl);
            int tzw = gdi_measure_text_w(hdc, tz_full, g_fnt_small) + 18;
            if (tzw < 120) tzw = 120;
            if (tzw > pw - 24) tzw = pw - 24;
            int tzx = px0 + pw - tzw - 6;
            int tzy = (goal_id == 3) ? (ty1 + ((ty2 - ty1) - 18) / 2) : (ty1 + 4);
            if (tzy < py1 + 2) tzy = py1 + 2;
            if (tzy + 18 > py1 + ph1 - 2) tzy = py1 + ph1 - 20;
            gdi_round_rect(hdc, tzx, tzy, tzw, 18, 12, in_zone ? pal->green_bg : tgt_bg, in_zone ? pal->green : tgt_col, 1);
            gdi_draw_rect_w(hdc, tzx + 6, tzy, tzw - 12, 18, tz_full, g_fnt_small,
                            in_zone ? pal->green : tgt_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
    }

    for (int fg = 80; fg <= 320; fg += 60) {
        double gy = (double)py1 + (double)ph1 * (1.0 - ((double)fg - f_lo) / 280.0);
        gdi_line_aa((double)px0, gy, (double)(px0 + pw), gy, pal->grid, 1.0, 0.70);
        char b[16]; snprintf(b, sizeof(b), "%d Hz", fg);
        gdi_text_w(hdc, mx + 8, (int)gy - 6, b, g_fnt_small, pal->muted);
    }

    double px_prev = 0.0, py_prev = 0.0, t_prev = 0.0, f_prev = 0.0;
    int has_prev = 0;
    for (int i = 0; i < g_live_hist_n; ++i) {
        if (g_live_hist[i].t < t_start) continue;
        double xx = (double)px0 + (double)pw * (g_live_hist[i].t - t_start) / t_span;
        double eh = vga_clamp(g_live_hist[i].rms * 3.5, 0.0, 1.0) * ((double)ph1 * 0.25);
        if (eh > 1.0) gdi_line_aa(xx, (double)(py1 + ph1), xx, (double)(py1 + ph1) - eh, blend_rgb(pal->chart_bg, pal->mint, 0.30), 2.5, 0.85);
        double f0 = g_live_hist[i].f0;
        if (f0 >= 60.0 && f0 <= 340.0) {
            double yy = (double)py1 + (double)ph1 * (1.0 - (f0 - f_lo) / 280.0);
            uint32_t col = (f0 >= VGA_PITCH_BAND_FEMALE_LO) ? pal->female : ((f0 <= VGA_PITCH_BAND_MALE_HI) ? pal->male : pal->overlap);
            if (has_prev && (g_live_hist[i].t - t_prev) <= 0.35 && fabs(f0 - f_prev) < 60.0) {
                gdi_line_aa(px_prev, py_prev, xx, yy, col, 2.3, 0.96);
            } else {
                gdi_circle_f(xx, yy, 2.5, col, col, 0.0, 0.96);
            }
            px_prev = xx; py_prev = yy; t_prev = g_live_hist[i].t; f_prev = f0; has_prev = 1;
        } else {
            has_prev = 0;
        }
    }
    const char *lp_title = vga_ui(li, U_CHART_LIVE_F0);
    int lt_title_w = gdi_measure_text_w(hdc, lp_title, g_fnt_small) + 12;
    if (lt_title_w > pw / 2) lt_title_w = pw / 2;
    gdi_draw_rect_w(hdc, px0, y + 6, lt_title_w, 16, lp_title, g_fnt_small, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (g_live_snap.f0_median > 0.0) {
        char cur_s[64], vtl_s[48], now_s[160], nt[16];
        if (g_live_snap.cur_f0 > 0.0) {
            vga_hz_to_note(g_live_snap.cur_f0, nt, sizeof(nt));
            snprintf(cur_s, sizeof(cur_s), "%.0f Hz (%s)", g_live_snap.cur_f0, nt);
        } else {
            snprintf(cur_s, sizeof(cur_s), "—");
        }
        if (g_live_snap.vtl_cm > 0.0) snprintf(vtl_s, sizeof(vtl_s), "  |  VTL: %.1f cm", g_live_snap.vtl_cm);
        else vtl_s[0] = '\0';
        snprintf(now_s, sizeof(now_s), "%s: %s  |  %s: %.1f Hz%s",
                 vga_desk_str(li, DS_LIVE_NOW), cur_s, vga_desk_str(li, DS_LIVE_MED), g_live_snap.f0_median, vtl_s);
        int now_x = px0 + lt_title_w;
        int now_w = (px0 + pw) - now_x - 4;
        if (now_w > 60) gdi_draw_rect_w(hdc, now_x, y + 6, now_w, 16, now_s, g_fnt_small, pal->mint, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Bottom Half: Rolling % Female + 75% F / 75% M Grid Lines + Per-Frame Scatter Dots */
    int py2 = y + half + 14 + mt;
    int ph2 = (y + ch - py2 - mb);
    if (ph2 < 40) ph2 = 40;
    gdi_fill_rect(hdc, px0, py2, pw, ph2 / 2, blend_rgb(pal->chart_bg, pal->female, 0.10));
    gdi_fill_rect(hdc, px0, py2 + ph2 / 2, pw, ph2 - ph2 / 2, blend_rgb(pal->chart_bg, pal->male, 0.10));
    if (goal_id == 1) {
        int gy_f = py2 + (int)(ph2 * (1.0 - 0.65));
        gdi_fill_rect_alpha(hdc, px0, py2, pw, gy_f - py2, pal->female, dark ? 0.10 : 0.08);
        gdi_dashed_line(hdc, px0, gy_f, px0 + pw, gy_f, pal->female);
    } else if (goal_id == 2) {
        int gy_m = py2 + (int)(ph2 * (1.0 - 0.35));
        gdi_fill_rect_alpha(hdc, px0, gy_m, pw, (py2 + ph2) - gy_m, pal->male, dark ? 0.10 : 0.08);
        gdi_dashed_line(hdc, px0, gy_m, px0 + pw, gy_m, pal->male);
    } else if (goal_id == 3) {
        int gy_hi = py2 + (int)(ph2 * (1.0 - 0.62));
        int gy_lo = py2 + (int)(ph2 * (1.0 - 0.38));
        uint32_t nbc = dark ? pal->purple_txt : rgb(124, 58, 237);
        gdi_fill_rect_alpha(hdc, px0, gy_hi, pw, gy_lo - gy_hi, nbc, dark ? 0.13 : 0.10);
        gdi_dashed_line(hdc, px0, gy_hi, px0 + pw, gy_hi, nbc);
        gdi_dashed_line(hdc, px0, gy_lo, px0 + pw, gy_lo, nbc);
    }

    const struct { int pct; const char *lbl; } pgrids[5] = {
        {100, "100% F"}, {75, "75% F"}, {50, "50%"}, {25, "75% M"}, {0, "100% M"}
    };
    for (int g = 0; g < 5; ++g) {
        int pg = pgrids[g].pct;
        double yp = (double)py2 + (double)ph2 * (1.0 - (double)pg / 100.0);
        if (pg == 50) gdi_dashed_line(hdc, px0, (int)yp, px0 + pw, (int)yp, pal->grid);
        else gdi_line_aa((double)px0, yp, (double)(px0 + pw), yp, pal->grid, 1.0, 0.55);
        gdi_text_w(hdc, mx + 8, (int)yp - 6, pgrids[g].lbl, g_fnt_small, pal->muted);
    }

    double lx = 0.0, ly = 0.0, lf_prev = 50.0;
    int has_p = 0;
    for (int i = 0; i < g_live_hist_n; ++i) {
        if (g_live_hist[i].t < t_start) continue;
        double xx = (double)px0 + (double)pw * (g_live_hist[i].t - t_start) / t_span;
        double yy = (double)py2 + (double)ph2 * (1.0 - vga_clamp(g_live_hist[i].f_pct / 100.0, 0.0, 1.0));
        if (has_p) {
            double mid_f = 0.5 * (lf_prev + g_live_hist[i].f_pct);
            uint32_t seg_c = (mid_f >= 60.0) ? pal->female : ((mid_f <= 40.0) ? pal->male : pal->purple_txt);
            gdi_line_aa(lx, ly, xx, yy, seg_c, 2.3, 0.95);
        }
        if (g_live_hist[i].inst_pct >= 0.0) {
            double sy = (double)py2 + (double)ph2 * (1.0 - vga_clamp(g_live_hist[i].inst_pct / 100.0, 0.0, 1.0));
            gdi_circle_f(xx, sy, 2.3, pal->mint, pal->mint, 0.0, 0.55);
        }
        lx = xx; ly = yy; lf_prev = g_live_hist[i].f_pct; has_p = 1;
    }
    gdi_text_w(hdc, px0, y + half + 18, vga_ui(li, U_CHART_LIVE_PROB), g_fnt_small, pal->text);
    g_hit_clip_on = 0;
    vga_clip_pop(hdc, sv_live, 1, g_header_h, W - 1, H - 1);
    int end_y = y_unscrolled + ch + 14;
    g_scroll_max = (end_y > H) ? (double)(end_y - H) : 0.0;
    if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
}

static void fmt_hz_opt(double val, const char *na_s, char *out, int cap) {
    if (val > 0.0) snprintf(out, (size_t)cap, "%.0f Hz", val);
    else snprintf(out, (size_t)cap, "%s", na_s);
}

static void fmt_detail_row(int card_id, int row_idx, int li, char *k, int kcap, char *v, int vcap) {
    const char *na_s = vga_ui(li, U_NA);
    k[0] = '\0'; v[0] = '\0';
    if (card_id == 0) {
        if (row_idx < 5) snprintf(k, (size_t)kcap, "%s", vga_det_key_str(li, row_idx));
        else snprintf(k, (size_t)kcap, "%s", vga_desk_str(li, DS_NOISE_FILTER_ON));
        if (row_idx == 0) {
            char brs[24];
            if (g_res.bit_rate > 0) snprintf(brs, sizeof(brs), "%d kbps", g_res.bit_rate / 1000);
            else snprintf(brs, sizeof(brs), "--");
            snprintf(v, (size_t)vcap, "%s / %s  (%d Hz, %d ch, %s)", g_res.format_name, g_res.codec, g_res.orig_sr, g_res.orig_ch, brs);
        } else if (row_idx == 1) {
            if (g_res.total_duration_s > g_res.analyzed_duration_s + 0.5) {
                snprintf(v, (size_t)vcap, "%.2fs / %.2fs  (%s %.2fs / %d)",
                         g_res.analyzed_duration_s, g_res.total_duration_s,
                         vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.voiced_frames_total);
            } else {
                snprintf(v, (size_t)vcap, "%.2fs  (%s %.2fs / %d)",
                         g_res.analyzed_duration_s > 0.05 ? g_res.analyzed_duration_s : g_res.total_duration_s,
                         vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.voiced_frames_total);
            }
        } else if (row_idx == 2) {
            snprintf(v, (size_t)vcap, "~%d Hz  |  SNR %.1f dB", g_res.effective_bandwidth_hz, g_res.snr_db);
        } else if (row_idx == 3) {
            snprintf(v, (size_t)vcap, "%.1f dBFS / %.1f dBFS  (Gain %+.1f dB, Clip %.3f%%)",
                     g_res.orig_peak_dbfs, g_res.orig_rms_dbfs, g_res.gain_applied_db, g_res.clipped_pct);
        } else if (row_idx == 4) {
            snprintf(v, (size_t)vcap, vga_desk_str(li, DS_ENG_NATIVE_FMT), g_last_proc_ms);
        } else {
            snprintf(v, (size_t)vcap, "%s", VGA_DIAG_NOISE_REDUCED[li]);
        }
        return;
    }
    int key_idx = 5 + row_idx;
    if (key_idx >= 5 && key_idx < 14) {
        snprintf(k, (size_t)kcap, "%s", vga_det_key_str(li, key_idx));
    }

    if (row_idx == 0) {
        char note[16];
        vga_hz_to_note(g_res.f0_median, note, sizeof(note));
        snprintf(v, (size_t)vcap, "%.1f Hz (%s)  /  %.1f Hz", g_res.f0_median, note, g_res.f0_mean);
    } else if (row_idx == 1) {
        snprintf(v, (size_t)vcap, "±%.1f Hz  (%.2f st)", g_res.f0_std_hz, g_res.f0_std_st);
    } else if (row_idx == 2) {
        snprintf(v, (size_t)vcap, "%.1f  ·  %.1f–%.1f  ·  %.1f Hz", g_res.f0_min, g_res.f0_p10, g_res.f0_p90, g_res.f0_max);
    } else if (row_idx == 3) {
        snprintf(v, (size_t)vcap, "%.1f – %.1f Hz", g_res.f0_p25, g_res.f0_p75);
    } else if (row_idx == 4) {
        snprintf(v, (size_t)vcap, "%.2f%%  /  %.2f%%  /  %.1f%%", g_res.jitter_local_pct, g_res.shimmer_local_pct, g_res.vocal_fry_pct);
    } else if (row_idx == 5) {
        char s1[20], s1o[20], s2[20], s3[20], s4[20];
        fmt_hz_opt(g_res.f1_median, na_s, s1, sizeof(s1));
        fmt_hz_opt(g_res.f1_open_median, na_s, s1o, sizeof(s1o));
        fmt_hz_opt(g_res.f2_median, na_s, s2, sizeof(s2));
        fmt_hz_opt(g_res.f3_median, na_s, s3, sizeof(s3));
        fmt_hz_opt(g_res.f4_median, na_s, s4, sizeof(s4));
        snprintf(v, (size_t)vcap, "F1=%s (Open %s)  ·  F2=%s  ·  F3=%s  ·  F4=%s", s1, s1o, s2, s3, s4);
    } else if (row_idx == 6) {
        char vtls[24], dfs[20];
        if (g_res.vtl_cm > 0.0) snprintf(vtls, sizeof(vtls), "%.2f cm", g_res.vtl_cm);
        else snprintf(vtls, sizeof(vtls), "%s", na_s);
        fmt_hz_opt(g_res.delta_f_hz, na_s, dfs, sizeof(dfs));
        snprintf(v, (size_t)vcap, "%s  |  ΔF=%s  (%d)", vtls, dfs, g_res.clean_vowel_frames);
    } else if (row_idx == 7) {
        char hs[24], hnrs[24];
        if (g_res.has_h1_h2) snprintf(hs, sizeof(hs), "%+.2f dB", g_res.h1_h2_median_db);
        else snprintf(hs, sizeof(hs), "%s", na_s);
        if (g_res.hnr_median_db > -90.0) snprintf(hnrs, sizeof(hnrs), "%.1f dB", g_res.hnr_median_db);
        else snprintf(hnrs, sizeof(hnrs), "%s", na_s);
        snprintf(v, (size_t)vcap, "H1–H2 %s  |  HNR %s", hs, hnrs);
    } else {
        char sc[20], sp[20];
        fmt_hz_opt(g_res.sibilant_cog_hz, na_s, sc, sizeof(sc));
        fmt_hz_opt(g_res.sibilant_peak_hz, na_s, sp, sizeof(sp));
        snprintf(v, (size_t)vcap, "%s  /  %s  (%d)", sc, sp, g_res.sibilant_frames);
    }
}

static __attribute__((noinline)) int paint_details_tab(VgaCtx hdc, int mx, int mw, int y, int H, const ThemePal *pal, int li) {
    int is_copied = (vga_now_ms() < g_copied_until_ms);
    const char *cbtn_s = vga_ui(li, is_copied ? U_COPIED : U_COPY_REPORT);
    int cbw = gdi_measure_text_w(hdc, cbtn_s, g_fnt_bold) + 32;
    if (cbw < 160) cbw = 160;
    if (cbw > 240) cbw = 240;
    if (g_analysis_date[0]) {
        char dbuf[96];
        snprintf(dbuf, sizeof(dbuf), "%s: %s", vga_ui(li, U_RPT_DATE), g_analysis_date);
        gdi_draw_rect_w(hdc, mx + 6, y, mw - cbw - 24, 34, dbuf, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    draw_btn(hdc, mx + mw - cbw, y, cbw, 34, 8, cbtn_s, 0,
             is_copied ? pal->green_bg : pal->sec_bg, pal->sec_hov,
             is_copied ? pal->green : pal->card_border, 1,
             is_copied ? pal->green : pal->text, g_fnt_bold, ACT_COPY_REPORT, 0, 0, 1);
    y += 42;

    uint32_t row_even = blend_rgb(pal->card_bg, pal->win_bg, 0.48);
    int lw = (int)(mw * 0.36);
    if (lw < 180) lw = 180;
    if (lw > 340) lw = 340;
    int vx = mx + 24 + lw;
    int vw = mw - 42 - lw;
    if (vw < 120) vw = 120;

    const int card_rows[2] = {g_res.noise_reduced ? 6 : 5, 9};
    for (int cid = 0; cid < 2; ++cid) {
        int n = card_rows[cid];
        int total_rows_h = 0;
        char kbuf[96], vbuf[320];
        for (int r = 0; r < n; ++r) {
            fmt_detail_row(cid, r, li, kbuf, sizeof(kbuf), vbuf, sizeof(vbuf));
            int vh = gdi_measure_wrapped_h(hdc, vbuf, vw, g_fnt_bold);
            int rh = (vh + 10 > 28) ? (vh + 10) : 28;
            total_rows_h += rh;
        }
        int card_h = 46 + total_rows_h + 12;
        if (y + card_h >= g_header_h && y <= H) {
            gdi_elevated_card(hdc, mx, y, mw, card_h, 14, pal->card_bg, pal->card_border, 1);
            const char *ctitle = vga_ui(li, (cid == 0) ? U_DET_SEC1 : U_DET_SEC2);
            gdi_text_w(hdc, mx + 18, y + 14, ctitle, g_fnt_title, pal->text);

            int ry = y + 42;
            for (int r = 0; r < n; ++r) {
                fmt_detail_row(cid, r, li, kbuf, sizeof(kbuf), vbuf, sizeof(vbuf));
                int vh = gdi_measure_wrapped_h(hdc, vbuf, vw, g_fnt_bold);
                int rh = (vh + 10 > 28) ? (vh + 10) : 28;
                if (ry + rh >= g_header_h && ry <= H) {
                    if (r % 2 == 0) gdi_round_rect(hdc, mx + 14, ry, mw - 28, rh - 1, 6, row_even, row_even, 0);
                    gdi_draw_rect_w(hdc, mx + 22, ry + 5, lw - 8, rh - 8, kbuf, g_fnt_body, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, vx, ry + 5, vw, rh - 8, vbuf, g_fnt_bold, pal->text, DT_RIGHT | DT_WORDBREAK);
                }
                ry += rh;
            }
        }
        y += card_h + 12;
    }

    /* Card 3: Structured Timeline Segment Breakdown Table */
    int n_seg = g_res.n_segments;
    int seg_card_h = (n_seg > 0) ? (82 + n_seg * 28 + 14) : 106;
    if (y + seg_card_h >= g_header_h && y <= H) {
        gdi_elevated_card(hdc, mx, y, mw, seg_card_h, 14, pal->card_bg, pal->card_border, 1);
        gdi_text_w(hdc, mx + 18, y + 14, vga_ui(li, U_DET_SEC3), g_fnt_title, pal->text);

        int tw = mw - 28;
        int tx = mx + 14;
        int c0w = (tw * 16) / 100, c1w = (tw * 10) / 100, c2w = (tw * 15) / 100;
        int c3w = (tw * 14) / 100, c5w = (tw * 16) / 100;
        int c4w = tw - (c0w + c1w + c2w + c3w + c5w);
        int cx0 = tx, cx1 = cx0 + c0w, cx2 = cx1 + c1w, cx3 = cx2 + c2w, cx4 = cx3 + c3w, cx5 = cx4 + c4w;

        int hy = y + 44;
        uint32_t hdr_bg = blend_rgb(pal->card_bg, pal->primary_bg, 0.14);
        gdi_round_rect(hdc, tx, hy, tw, 30, 8, hdr_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, cx0 + 10, hy, c0w - 10, 30, vga_ui(li, U_COL_WIN), g_fnt_small, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx1, hy, c1w, 30, "RMS", g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx2, hy, c2w, 30, vga_ui(li, U_COL_F0), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx3, hy, c3w, 30, vga_ui(li, U_COL_HNR), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx4, hy, c4w, 30, vga_ui(li, U_COL_FMT), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx5, hy, c5w, 30, vga_ui(li, U_COL_LOCF), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        if (n_seg <= 0) {
            gdi_draw_rect_w(hdc, tx + 12, hy + 38, tw - 24, 24,
                            vga_ui(li, U_DET_NOSEG),
                            g_fnt_body, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        } else {
            int ry = hy + 34;
            double cur_ps = (g_play_n > 0) ? vga_get_play_pos_s_locked() : -1.0;
            for (int i = 0; i < n_seg; ++i) {
                if (ry + 28 >= g_header_h && ry <= H) {
                    const VgaTimelineSeg *s = &g_res.segments[i];
                    int s_idx = (g_play_n > 0) ? add_hit(tx, ry, tw, 27, ACT_SEEK_SEGMENT, i, 0) : -1;
                    int s_hov = (s_idx >= 0 && g_hover_idx == s_idx);
                    int s_act = ((g_playing || cur_ps > 0.015) && cur_ps >= s->t_start && cur_ps < s->t_end);
                    if (s_act) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, blend_rgb(pal->card_bg, pal->mint, 0.16), pal->mint, 1);
                    } else if (s_hov) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, pal->sec_hov, pal->primary_bg, 1);
                    } else if (i % 2 == 0) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, row_even, row_even, 0);
                    }

                    char b_win[40], b_rms[16], b_f0[24], b_hnr[24], b_fmt[56], b_loc[16];
                    snprintf(b_win, sizeof(b_win), "%s%.1f–%.1fs", (s_act || s_hov) ? "▶ " : "", s->t_start, s->t_end);
                    snprintf(b_rms, sizeof(b_rms), "%.3f", s->rms);
                    if (s->f0_median > 0.0) snprintf(b_f0, sizeof(b_f0), "%.1f Hz", s->f0_median);
                    else snprintf(b_f0, sizeof(b_f0), "--");
                    if (s->hnr_median > -90.0) snprintf(b_hnr, sizeof(b_hnr), "%.1f dB", s->hnr_median);
                    else snprintf(b_hnr, sizeof(b_hnr), "--");

                    char fs1[12], fs2[12], fs3[12], fs4[12];
                    if (s->f1 > 0.0) snprintf(fs1, sizeof(fs1), "%.0f", s->f1); else snprintf(fs1, sizeof(fs1), "--");
                    if (s->f2 > 0.0) snprintf(fs2, sizeof(fs2), "%.0f", s->f2); else snprintf(fs2, sizeof(fs2), "--");
                    if (s->f3 > 0.0) snprintf(fs3, sizeof(fs3), "%.0f", s->f3); else snprintf(fs3, sizeof(fs3), "--");
                    if (s->f4 > 0.0) snprintf(fs4, sizeof(fs4), "%.0f", s->f4); else snprintf(fs4, sizeof(fs4), "--");
                    snprintf(b_fmt, sizeof(b_fmt), "%s / %s / %s / %s", fs1, fs2, fs3, fs4);

                    gdi_draw_rect_w(hdc, cx0 + 10, ry, c0w - 12, 27, b_win, g_fnt_bold, (s_act || s_hov) ? pal->mint : pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, cx1, ry, c1w, 27, b_rms, g_fnt_body, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, cx2, ry, c2w, 27, b_f0, g_fnt_bold, (s->f0_median > 0.0) ? pal->text : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, cx3, ry, c3w, 27, b_hnr, g_fnt_body, (s->hnr_median > -90.0) ? pal->text : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, cx4, ry, c4w, 27, b_fmt, g_fnt_body, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

                    uint32_t bg = pal->sec_bg, bdr = pal->card_border, fg = pal->muted;
                    if (s->local_female_pct >= 0.0) {
                        snprintf(b_loc, sizeof(b_loc), "%.1f%%", s->local_female_pct);
                        if (s->local_female_pct >= 62.0) {
                            bg = pal->female_bg; bdr = pal->female; fg = pal->female;
                        } else if (s->local_female_pct <= 38.0) {
                            bg = pal->male_bg; bdr = pal->male; fg = pal->male;
                        } else {
                            bg = pal->purple_bg; bdr = pal->purple_txt; fg = pal->purple_txt;
                        }
                    } else {
                        snprintf(b_loc, sizeof(b_loc), "--");
                    }
                    int pw = (c5w - 20 < 84) ? (c5w - 12) : 84;
                    int px = cx5 + (c5w - pw) / 2;
                    gdi_round_rect(hdc, px, ry + 3, pw, 21, 18, bg, bdr, 1);
                    gdi_draw_rect_w(hdc, px, ry + 3, pw, 21, b_loc, g_fnt_small, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                }
                ry += 28;
            }
        }
    }
    return y + seg_card_h + 16;
}

static void append_bullet(char *dst, int cap, const char *line) {
    if (!line || !line[0]) return;
    size_t cur = strlen(dst);
    if ((int)cur >= cap - 8) return;
    snprintf(dst + cur, (size_t)cap - cur, "%s• %s", (cur > 0) ? "\n" : "", line);
}

static void build_observations_text(int li, char *out, int cap) {
    out[0] = '\0';
    char tmp[192];
    if (g_res.clipped_pct > 0.5) {
        snprintf(tmp, sizeof(tmp), "%s (%.2f%%)", vga_desk_str(li, DS_WARN_CLIP), g_res.clipped_pct);
        append_bullet(out, cap, tmp);
    }
    if (g_res.snr_db < 10.0) {
        snprintf(tmp, sizeof(tmp), "%s (SNR %.1f dB)", vga_desk_str(li, DS_WARN_SNR), g_res.snr_db);
        append_bullet(out, cap, tmp);
    }
    if (g_res.voiced_duration_s < 1.5) {
        snprintf(tmp, sizeof(tmp), "%s (%.1fs)", vga_desk_str(li, DS_WARN_SHORT), g_res.voiced_duration_s);
        append_bullet(out, cap, tmp);
    }
    if (g_res.effective_bandwidth_hz > 0 && g_res.effective_bandwidth_hz < 7500) {
        snprintf(tmp, sizeof(tmp), "%s (~%d Hz)", vga_desk_str(li, DS_WARN_BW), g_res.effective_bandwidth_hz);
        append_bullet(out, cap, tmp);
    }
    if (g_res.has_bimodal) {
        snprintf(tmp, sizeof(tmp), VGA_WARN_TBL[2][li],
                 g_res.bimodal_d, g_res.bimodal_pct1, g_res.bimodal_hz1, g_res.bimodal_pct2, g_res.bimodal_hz2);
        append_bullet(out, cap, tmp);
    }
    if (g_res.scores.has_prob[0] && g_res.scores.has_prob[1] && fabs(g_res.scores.probs[0] - g_res.scores.probs[1]) >= 0.30) {
        snprintf(tmp, sizeof(tmp), vga_desk_str(li, DS_OBS_DIVERGE_FMT),
                 g_res.scores.probs[0] * 100.0, g_res.scores.probs[1] * 100.0);
        append_bullet(out, cap, tmp);
    }
    if (g_res.octave_corrections_count > 0) {
        snprintf(tmp, sizeof(tmp), vga_desk_str(li, DS_OBS_OCTAVE_FMT), g_res.octave_corrections_count);
        append_bullet(out, cap, tmp);
    }
    if (!out[0]) {
        append_bullet(out, cap, vga_ui(li, U_OBS_CLEAN));
    }
}

static int measure_pillar_card_h(
    VgaCtx hdc, int i, int cw, const ThemePal *pal, int li, int beg_only
) {
    (void)pal;
    ensure_scratch();
    vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                          g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                          g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                          g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));
    int title_w = cw - 206; if (title_w < 140) title_w = 140;
    int th = gdi_measure_wrapped_h(hdc, g_sc->name, title_w, g_fnt_title);
    int hdr_h = (th > 30) ? (th + 6) : 34;
    int has_p = g_res.scores.has_prob[i];
    double fp = g_res.scores.probs[i] * 100.0;
    const char *tlbl = !has_p ? vga_ui(li, U_NOT_MEASURED)
                              : (fp >= 62.0 ? vga_ui(li, U_LEANS_F)
                                            : (fp <= 38.0 ? vga_ui(li, U_LEANS_M)
                                                          : vga_ui(li, U_NEUTRAL_OV)));
    int pw = gdi_measure_text_w(hdc, tlbl, g_fnt_small) + 18;
    if (pw < 88) pw = 88;
    if (pw > 158) pw = 158;
    int meas_w = cw - pw - 44; if (meas_w < 120) meas_w = 120;
    snprintf(g_sc->meas_full, sizeof(g_sc->meas_full), "%s: %s", vga_ui(li, U_MEASURED), g_sc->meas);
    int mh = gdi_measure_wrapped_h(hdc, g_sc->meas_full, meas_w, g_fnt_small);
    if (mh < 20) mh = 20;
    int ih = gdi_measure_wrapped_h(hdc, g_sc->interp, cw - 36, g_fnt_body);
    int nh = 0;
    if (!beg_only) {
        snprintf(g_sc->norm_full, sizeof(g_sc->norm_full), "%s: %s", vga_ui(li, U_TYP_RANGE), g_sc->norms);
        nh = gdi_measure_wrapped_h(hdc, g_sc->norm_full, cw - 36, g_fnt_small) + 5;
    }
    return 12 + hdr_h + 16 + mh + 5 + ih + nh + 12;
}

static void draw_pillar_card(
    VgaCtx hdc, int i, int x, int y, int cw, int ch, const ThemePal *pal, int li, int prof, int beg_only
) {
    static const int target_tabs[5] = {TAB_PITCH, TAB_FORMANTS, TAB_FORMANTS, TAB_DETAILS, TAB_DETAILS};
    ensure_scratch();
    vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                          g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                          g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                          g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));

    int hidx = add_hit(x, y, cw, ch, ACT_TAB_SELECT, target_tabs[i], 0);
    int hov = (hidx >= 0 && g_hover_idx == hidx);
    int dy = hov ? -2 : 0;
    int yd = y + dy;
    int has_p = g_res.scores.has_prob[i];
    double fp = g_res.scores.probs[i] * 100.0;
    uint32_t tcol = !has_p ? pal->muted : (fp >= 62.0 ? pal->female : (fp <= 38.0 ? pal->male : pal->purple_txt));
    uint32_t tbg  = !has_p ? pal->sec_bg : (fp >= 62.0 ? pal->female_bg : (fp <= 38.0 ? pal->male_bg : pal->purple_bg));

    uint32_t c_bg = hov ? blend_rgb(pal->card_bg, pal->sec_hov, 0.52) : pal->card_bg;
    uint32_t c_bdr = hov ? blend_rgb(has_p ? tcol : pal->mint, pal->mint, 0.45) : pal->card_border;
    gdi_elevated_card(hdc, x, yd, cw, ch, 14, c_bg, c_bdr, hov ? 2 : 1);
    if (hov || has_p) {
        gdi_radial_glow_in_rrect(x, yd, cw, ch, 14, hov ? 2 : 1, x + cw - 72, yd + 26, 132,
                                 has_p ? tcol : pal->mint, hov ? 0.135 : 0.045);
    }
    gdi_round_rect(hdc, x + 6, yd + 13, 4, ch - 26, 4, has_p ? tcol : pal->grid, has_p ? tcol : pal->grid, 0);

    int title_w = cw - 206; if (title_w < 140) title_w = 140;
    int th = gdi_measure_wrapped_h(hdc, g_sc->name, title_w, g_fnt_title);
    int hdr_h = (th > 30) ? (th + 6) : 34;
    gdi_draw_rect_w(hdc, x + 20, yd + 10, title_w, hdr_h + 2, g_sc->name, g_fnt_title, pal->text, DT_LEFT | DT_WORDBREAK);

    const char *tlbl = !has_p ? vga_ui(li, U_NOT_MEASURED)
                              : (fp >= 62.0 ? vga_ui(li, U_LEANS_F)
                                            : (fp <= 38.0 ? vga_ui(li, U_LEANS_M)
                                                          : vga_ui(li, U_NEUTRAL_OV)));

    char sstr[72], wstr[48];
    if (!has_p) {
        snprintf(sstr, sizeof(sstr), "%s  ›", vga_ui(li, U_NA));
        snprintf(wstr, sizeof(wstr), "%s: 0%%", vga_ui(li, U_WEIGHT));
    } else if (prof == 1) {
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", 100.0 - fp, vga_ui(li, U_MALE_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    } else if (prof == 2) {
        double nb = 100.0 - fabs(fp - 50.0) * 2.0; if (nb < 0.0) nb = 0.0;
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", nb, vga_ui(li, U_NEUTRAL_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    } else {
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", fp, vga_ui(li, U_FEMALE_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    }
    gdi_draw_rect_w(hdc, x + cw - 178, yd + 10, 160, 18, sstr, g_fnt_bold, hov ? pal->mint : (has_p ? tcol : pal->muted), DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_draw_rect_w(hdc, x + cw - 178, yd + 27, 160, 16, wstr, g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);

    int pbx = x + 18, pbw = cw - 36, pby = yd + 12 + hdr_h;
    if (has_p) {
        gdi_draw_f2m_gradient_bar(hdc, pbx, pby, pbw, 10, 5, pal);
        gdi_line(hdc, pbx + pbw / 2, pby - 1, pbx + pbw / 2, pby + 11, pal->muted, 1);
        double af = 50.0 + (fp - 50.0) * g_anim_result_t;
        int tx = pbx + (int)(vga_clamp((100.0 - af) / 100.0, 0.01, 0.99) * pbw);
        gdi_round_rect(hdc, tx - 3, pby - 2, 6, 14, 3, pal->needle, pal->needle, 0);
    } else {
        gdi_round_rect(hdc, pbx, pby, pbw, 10, 5, pal->chart_bg, pal->card_border, 1);
    }

    int my_m = pby + 16;
    int pw = gdi_measure_text_w(hdc, tlbl, g_fnt_small) + 18;
    if (pw < 88) pw = 88;
    if (pw > 158) pw = 158;
    int px_pill = x + cw - 18 - pw;
    gdi_round_rect(hdc, px_pill, my_m - 2, pw, 20, 18, tbg, tcol, 1);
    gdi_draw_rect_w(hdc, px_pill + 4, my_m - 2, pw - 8, 20, tlbl, g_fnt_small, tcol, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    snprintf(g_sc->meas_full, sizeof(g_sc->meas_full), "%s: %s", vga_ui(li, U_MEASURED), g_sc->meas);
    int meas_w = cw - pw - 44; if (meas_w < 120) meas_w = 120;
    int mh = gdi_measure_wrapped_h(hdc, g_sc->meas_full, meas_w, g_fnt_small);
    if (mh < 20) mh = 20;
    gdi_draw_rect_w(hdc, x + 18, my_m, meas_w, mh + 2, g_sc->meas_full, g_fnt_small, pal->text, DT_LEFT | DT_WORDBREAK);

    int iy = my_m + mh + 5;
    int ih = gdi_measure_wrapped_h(hdc, g_sc->interp, cw - 36, g_fnt_body);
    gdi_draw_rect_w(hdc, x + 18, iy, cw - 36, ih + 4, g_sc->interp, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
    if (!beg_only) {
        snprintf(g_sc->norm_full, sizeof(g_sc->norm_full), "%s: %s", vga_ui(li, U_TYP_RANGE), g_sc->norms);
        gdi_draw_rect_w(hdc, x + 18, iy + ih + 5, cw - 36, ch - (iy + ih + 5 - yd) - 5,
                        g_sc->norm_full, g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
    }
}

static void paint_kpi_strip(
    VgaCtx hdc, int mx, int mw, int y, const ThemePal *pal,
    const char *const labels[4], const char *const vals[4]
) {
    int cols = (mw >= 700) ? 4 : 2;
    int gap = 10;
    int cw = (mw - (cols - 1) * gap) / cols;
    int ch = 66;
    const uint32_t acc[4] = {pal->female, pal->primary_bg, pal->mint, pal->male};
    for (int i = 0; i < 4; ++i) {
        int col = i % cols, row = i / cols;
        int cx = mx + col * (cw + gap);
        int cy = y + row * (ch + 10);
        gdi_elevated_card(hdc, cx, cy, cw, ch, 12, pal->card_bg, pal->card_border, 1);
        gdi_round_rect(hdc, cx + 14, cy + 1, cw - 28, 3, 2, acc[i], acc[i], 0);
        gdi_draw_rect_w(hdc, cx + 14, cy + 12, cw - 28, 16, labels[i], g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, cy + 32, cw - 28, 22, vals[i], g_fnt_h2, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

/* Insert active Voice Goal before trailing UTF-8 arrow ('→') in U_OPEN_COACHING */
static void fmt_coaching_cta_btn(int li, char *out, size_t cap) {
    const char *base = vga_ui(li, U_OPEN_COACHING);
    const char *goal = NULL;
    if (strcmp(g_identity, "female") == 0) goal = vga_desk_str(li, DS_ONB_FEMALE);
    else if (strcmp(g_identity, "male") == 0) goal = vga_desk_str(li, DS_ONB_MALE);
    else if (strcmp(g_identity, "nonbinary") == 0) goal = vga_desk_str(li, DS_ONB_NB);
    if (!goal || !goal[0]) {
        snprintf(out, cap, "%s", base);
        return;
    }
    const char *arr = strstr(base, "\xE2\x86\x92");
    if (arr) {
        size_t pfx = (size_t)(arr - base);
        while (pfx > 0 && base[pfx - 1] == ' ') pfx--;
        snprintf(out, cap, "%.*s (%s) \xE2\x86\x92", (int)pfx, base, goal);
    } else {
        snprintf(out, cap, "%s (%s)", base, goal);
    }
}

static void paint_studio_transport_strip(VgaCtx hdc, int x, int y, int w, const ThemePal *pal, int li) {
    int can_play = (g_play_n > 0 && !g_analyzing);
    int dark_st = (strcmp(g_theme, "dark") == 0);
    double tot_s = vga_play_total_dur_s_locked();
    double pos_s = (g_play_n > 0) ? vga_get_play_pos_s_locked() : 0.0;
    double frac = (tot_s > 0.01) ? vga_clamp(pos_s / tot_s, 0.0, 1.0) : 0.0;

    gdi_round_rect(hdc, x, y, w, 32, 10, pal->chart_bg, pal->card_border, 1);

    /* Play / Pause Pill Button */
    const char *p_lbl = vga_desk_str(li, g_playing ? DS_PAUSE_BTN : DS_PLAY_BTN);
    int pb_w = gdi_measure_text_w(hdc, p_lbl, g_fnt_bold) + 34;
    if (pb_w < 78) pb_w = 78;
    if (pb_w > 118) pb_w = 118;
    draw_btn(hdc, x + 4, y + 3, pb_w, 26, 8, p_lbl, g_playing ? 7 : 6,
             g_playing ? pal->coral : (can_play ? pal->primary_bg : pal->sec_bg),
             g_playing ? pal->coral : pal->primary_hov,
             pal->card_border, 0,
             can_play ? rgb(255, 255, 255) : pal->muted,
             g_fnt_bold, ACT_PLAY_TOGGLE, 0, 0, can_play);

    /* Right-side Boost Toggle Pill */
    const char *bst_s = vga_desk_str(li, g_auto_boost ? DS_BOOST_ON : DS_BOOST_OFF);
    int bst_w = gdi_measure_text_w(hdc, bst_s, g_fnt_small) + 20;
    if (bst_w < 84) bst_w = 84;
    if (bst_w > 168) bst_w = 168;
    int bst_x = x + w - bst_w - 4;
    draw_btn(hdc, bst_x, y + 4, bst_w, 24, 16, bst_s, 0,
             g_auto_boost ? pal->green_bg : pal->sec_bg, pal->sec_hov,
             g_auto_boost ? pal->green : pal->card_border, 1,
             g_auto_boost ? pal->green : pal->muted, g_fnt_small, ACT_SET_BOOST, 0, 0, 1);

    /* Prominent 1-Click Voice Goal Switcher right in the Studio Header Flow */
    static const int g_keys[3] = {DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB};
    static const char *const g_codes[3] = {"female", "male", "nonbinary"};
    uint32_t nb_fill = dark_st ? rgb(139, 92, 246) : rgb(124, 58, 237);
    uint32_t nb_hov  = dark_st ? rgb(124, 58, 237) : rgb(109, 40, 217);
    int seg_w[3], seg_tot = 6;
    for (int gi = 0; gi < 3; ++gi) {
        seg_w[gi] = gdi_measure_text_w(hdc, vga_desk_str(li, g_keys[gi]), g_fnt_small) + 22;
        if (seg_w[gi] < 60) seg_w[gi] = 60;
        if (seg_w[gi] > 124) seg_w[gi] = 124;
        seg_tot += seg_w[gi] + ((gi < 2) ? 2 : 0);
    }
    char glbl_s[48];
    snprintf(glbl_s, sizeof(glbl_s), "%s:", vga_desk_str(li, DS_GOAL_SHORT));
    int glbl_w = gdi_measure_text_w(hdc, glbl_s, g_fnt_small) + 10;

    char t_cur[24], t_tot[24], t_lbl[56];
    fmt_mm_ss_tenths(pos_s, t_cur, sizeof(t_cur));
    fmt_mm_ss_tenths(tot_s, t_tot, sizeof(t_tot));
    snprintf(t_lbl, sizeof(t_lbl), "%s / %s", t_cur, t_tot);
    int tw = gdi_measure_text_w(hdc, t_lbl, g_fnt_small) + 12;
    if (tw < 88) tw = 88;

    int goal_left = bst_x;
    int free_for_goal_and_sb = bst_x - (x + pb_w + 14) - tw - 14;
    if (free_for_goal_and_sb >= glbl_w + seg_tot + 148) {
        /* Full 3-segment 1-click capsule: Goal: [ Female | Male | Nonbinary ] */
        int cap_x = bst_x - seg_tot - 6;
        gdi_round_rect(hdc, cap_x, y + 3, seg_tot, 26, 14, pal->win_bg, pal->card_border, 1);
        int gx_i = cap_x + 3;
        for (int gi = 0; gi < 3; ++gi) {
            int sel = (strcmp(g_identity, g_codes[gi]) == 0);
            uint32_t abg  = (gi == 0) ? pal->female : ((gi == 1) ? pal->primary_bg : nb_fill);
            uint32_t ahov = (gi == 0) ? blend_rgb(pal->female, rgb(255, 255, 255), 0.14) : ((gi == 1) ? pal->primary_hov : nb_hov);
            draw_btn(hdc, gx_i, y + 5, seg_w[gi], 22, 11, vga_desk_str(li, g_keys[gi]), 0,
                     sel ? abg : pal->win_bg, sel ? ahov : pal->sec_hov,
                     sel ? abg : pal->win_bg, 0,
                     sel ? rgb(255, 255, 255) : pal->muted,
                     g_fnt_small, ACT_ID_SELECT, gi + 1, 0, 1);
            gx_i += seg_w[gi] + 2;
        }
        goal_left = cap_x - glbl_w - 2;
        gdi_draw_rect_w(hdc, goal_left, y, glbl_w, 32, glbl_s, g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    } else if (free_for_goal_and_sb >= 196) {
        /* Compact 1-click cycle pill on narrower widths / 150%-175% scale */
        const char *id_nm = vga_ui(li, U_NA);
        uint32_t id_c = pal->muted, id_b = pal->sec_bg;
        if (strcmp(g_identity, "female") == 0) { id_nm = vga_desk_str(li, DS_ONB_FEMALE); id_c = pal->female; id_b = pal->female_bg; }
        else if (strcmp(g_identity, "male") == 0) { id_nm = vga_desk_str(li, DS_ONB_MALE); id_c = pal->male; id_b = pal->male_bg; }
        else if (strcmp(g_identity, "nonbinary") == 0) { id_nm = vga_desk_str(li, DS_ONB_NB); id_c = nb_fill; id_b = pal->purple_bg; }
        char cp_s[64];
        snprintf(cp_s, sizeof(cp_s), "%s  ⟳", id_nm);
        int cp_w = gdi_measure_text_w(hdc, cp_s, g_fnt_small) + 28;
        if (cp_w < 92) cp_w = 92;
        if (cp_w > 136) cp_w = 136;
        int cp_x = bst_x - cp_w - 6;
        int c_id = add_hit(cp_x, y + 4, cp_w, 24, ACT_CYCLE_GOAL, 0, 0);
        int c_hv = (c_id >= 0 && g_hover_idx == c_id);
        gdi_round_rect(hdc, cp_x, y + 4, cp_w, 24, 16, c_hv ? pal->sec_hov : id_b, id_c, 1);
        gdi_circle_f((double)(cp_x + 11), (double)(y + 16), 3.5, id_c, id_c, 0.0, 1.0);
        gdi_draw_rect_w(hdc, cp_x + 18, y + 4, cp_w - 23, 24, cp_s, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        goal_left = cp_x;
    }

    /* Time Readout */
    int tx = goal_left - tw - 6;
    gdi_draw_rect_w(hdc, tx, y, tw, 32, t_lbl, g_fnt_small, g_playing ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    /* Interactive Mini Waveform Scrubber + Hover Time/Hz Preview */
    int sb_x = x + pb_w + 12;
    int sb_w = tx - sb_x - 6;
    if (sb_w >= 60) {
        g_seekbar_x = sb_x;
        g_seekbar_w = sb_w;
        int sb_idx = can_play ? add_hit(sb_x, y + 2, sb_w, 28, ACT_SEEK_TRANSPORT, 0, 0) : -1;
        int sb_hov = (!g_painting_export && !vga_modal_active() && sb_idx >= 0 && g_mouse_x >= sb_x && g_mouse_x <= sb_x + sb_w && g_mouse_y >= y && g_mouse_y <= y + 32);

        int n_bars = sb_w / 5;
        if (n_bars < 16) n_bars = 16;
        if (n_bars > 120) n_bars = 120;
        double max_rms = 0.05;
        for (int i = 0; i < g_res.n_pitch_curve; ++i) {
            if (g_res.pitch_curve[i].rms > max_rms) max_rms = g_res.pitch_curve[i].rms;
        }
        int mid_y = y + 16;
        for (int b = 0; b < n_bars; ++b) {
            double u0 = (double)b / (double)n_bars;
            double u1 = (double)(b + 1) / (double)n_bars;
            int bx = sb_x + (int)(u0 * (double)sb_w) + 1;
            int bw_b = (int)((u1 - u0) * (double)sb_w) - 2;
            if (bw_b < 2) bw_b = 2;

            double r_val = 0.14;
            double f_val = -1.0;
            if (g_res.n_pitch_curve > 0) {
                int idx0 = (int)(u0 * (double)g_res.n_pitch_curve);
                int idx1 = (int)(u1 * (double)g_res.n_pitch_curve);
                if (idx1 <= idx0) idx1 = idx0 + 1;
                if (idx1 > g_res.n_pitch_curve) idx1 = g_res.n_pitch_curve;
                double rmax = 0.0, fsum = 0.0;
                int fcnt = 0;
                for (int k = idx0; k < idx1; ++k) {
                    if (g_res.pitch_curve[k].rms > rmax) rmax = g_res.pitch_curve[k].rms;
                    if (g_res.pitch_curve[k].f0 > 60.0) { fsum += g_res.pitch_curve[k].f0; fcnt++; }
                }
                r_val = rmax / max_rms;
                if (fcnt > 0) f_val = fsum / (double)fcnt;
            }
            int bh = 3 + (int)(vga_clamp(r_val, 0.0, 1.0) * 17.0);
            int played = (u0 <= frac && (g_playing || pos_s > 0.015));
            uint32_t act_c = (f_val >= VGA_PITCH_BAND_FEMALE_LO) ? pal->female : ((f_val > 0.0 && f_val <= VGA_PITCH_BAND_MALE_HI) ? pal->male : (f_val > 0.0 ? pal->overlap : pal->mint));
            uint32_t idle_c = blend_rgb(pal->chart_bg, f_val > 0.0 ? act_c : pal->muted, 0.36);
            uint32_t col = played ? act_c : idle_c;
            gdi_round_rect(hdc, bx, mid_y - bh / 2, bw_b, bh, 2, col, col, 0);
        }
        if (can_play && (g_playing || pos_s > 0.015)) {
            int sx = sb_x + (int)(frac * (double)sb_w);
            gdi_round_rect(hdc, sx - 2, y + 4, 4, 24, 2, pal->needle, pal->mint, 1);
        }
        if (sb_hov && tot_s > 0.05) {
            double hv_u = vga_clamp((double)(g_mouse_x - sb_x) / (double)sb_w, 0.0, 1.0);
            double hv_s = hv_u * tot_s;
            gdi_line_aa((double)g_mouse_x, (double)(y + 3), (double)g_mouse_x, (double)(y + 29), pal->primary_bg, 1.5, 0.85);
            double hv_f0 = -1.0, best_dt = 0.08;
            for (int i = 0; i < g_res.n_pitch_curve; ++i) {
                if (g_res.pitch_curve[i].f0 < 60.0 || g_res.pitch_curve[i].f0 > 340.0) continue;
                double dt = fabs(g_res.pitch_curve[i].t - hv_s);
                if (dt < best_dt) { best_dt = dt; hv_f0 = g_res.pitch_curve[i].f0; }
            }
            char st_tip[48];
            if (hv_f0 > 0.0) snprintf(st_tip, sizeof(st_tip), "%.2fs · %.0f Hz", hv_s, hv_f0);
            else snprintf(st_tip, sizeof(st_tip), "%.2fs", hv_s);
            int st_w = gdi_measure_text_w(hdc, st_tip, g_fnt_small) + 14;
            if (st_w < 54) st_w = 54;
            int st_x = g_mouse_x - st_w / 2;
            if (st_x < x + 4) st_x = x + 4;
            if (st_x + st_w > x + w - 4) st_x = x + w - 4 - st_w;
            gdi_round_rect(hdc, st_x, y - 21, st_w, 19, 10, pal->card_bg, pal->mint, 1);
            gdi_draw_rect_w(hdc, st_x + 4, y - 21, st_w - 8, 19, st_tip, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
}

static inline int vga_result_vcard_h(void) {
    return (!g_painting_export && g_n_takes >= 2 && g_cur_take >= 0 && g_cur_take < g_n_takes) ? 212 : 182;
}

static __attribute__((noinline)) void paint_session_delta_strip(
    VgaCtx hdc, int x, int y, int w, const ThemePal *pal, int li
) {
    if (g_n_takes < 2 || g_cur_take < 0 || g_cur_take >= g_n_takes) return;

    /* Right-aligned compact Take Switcher Capsule: [ ‹ ] [ Take 2/3 ▾ ] [ › ] */
    char tk_lbl[48], tk_btn_s[56];
    snprintf(tk_lbl, sizeof(tk_lbl), vga_desk_str(li, DS_TAKE_CHIP_FMT), g_cur_take + 1, g_n_takes);
    snprintf(tk_btn_s, sizeof(tk_btn_s), "%s  ▾", tk_lbl);
    int mid_w = gdi_measure_text_w(hdc, tk_btn_s, g_fnt_small) + 22;
    if (mid_w < 88) mid_w = 88;
    if (mid_w > 136) mid_w = 136;
    int nav_tot = 26 + 3 + mid_w + 3 + 26;
    int nav_x = x + w - nav_tot;
    if (nav_x < x) nav_x = x;

    int can_prev = (g_cur_take > 0);
    int can_next = (g_cur_take + 1 < g_n_takes);
    draw_btn(hdc, nav_x, y, 26, 24, 8, "‹", 0,
             can_prev ? pal->sec_bg : pal->win_bg, pal->sec_hov, pal->card_border, 1,
             can_prev ? pal->text : pal->muted, g_fnt_bold, ACT_TAKE_PREV, 0, 0, can_prev);

    g_take_btn_x = nav_x + 29;
    g_take_btn_w = mid_w;
    g_take_btn_y = y + 26;
    draw_btn(hdc, g_take_btn_x, y, mid_w, 24, 8, tk_btn_s, 0,
             g_show_take_menu ? pal->tab_act : pal->sec_bg, pal->sec_hov,
             g_show_take_menu ? pal->primary_bg : pal->card_border, 1,
             g_show_take_menu ? pal->mint : pal->text, g_fnt_bold, ACT_TOGGLE_TAKE_MENU, 0, 0, 1);

    draw_btn(hdc, nav_x + 29 + mid_w + 3, y, 26, 24, 8, "›", 0,
             can_next ? pal->sec_bg : pal->win_bg, pal->sec_hov, pal->card_border, 1,
             can_next ? pal->text : pal->muted, g_fnt_bold, ACT_TAKE_NEXT, 0, 0, can_next);

    /* Left-side Progress Delta Biofeedback Chips */
    int avail_l = nav_x - x - 10;
    if (avail_l < 90) return;

    if (g_cur_take == 0) {
        const char *base_s = vga_desk_str(li, DS_TAKE_BASELINE);
        int bw = gdi_measure_text_w(hdc, base_s, g_fnt_small) + 22;
        if (bw > avail_l) bw = avail_l;
        gdi_round_rect(hdc, x, y + 1, bw, 22, 14, pal->sec_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, x + 6, y + 1, bw - 12, 22, base_s, g_fnt_small, pal->muted,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        return;
    }

    const VgaResult *cur  = &g_takes[g_cur_take].res;
    const VgaResult *prev = &g_takes[g_cur_take - 1].res;
    int goal_m  = (strcmp(g_identity, "male") == 0);
    int goal_f  = (strcmp(g_identity, "female") == 0);
    int goal_nb = (strcmp(g_identity, "nonbinary") == 0);

    char vs_s[32];
    snprintf(vs_s, sizeof(vs_s), vga_desk_str(li, DS_VS_TAKE_FMT), g_cur_take);
    int cx_d = x;
    int vs_w = gdi_measure_text_w(hdc, vs_s, g_fnt_small) + 8;
    if (cx_d + vs_w + 84 <= x + avail_l) {
        gdi_draw_rect_w(hdc, cx_d, y, vs_w, 24, vs_s, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        cx_d += vs_w + 4;
    }

    char c_txt[3][44];
    uint32_t c_fg[3], c_bg[3], c_bdr[3];
    int n_chips = 0;

    /* Chip 1: Verdict Likelihood Delta */
    {
        double dv = goal_m ? (cur->male_pct - prev->male_pct) : (cur->female_pct - prev->female_pct);
        if (goal_nb) {
            double d_now = fabs(cur->female_pct - 50.0), d_prv = fabs(prev->female_pct - 50.0);
            snprintf(c_txt[n_chips], sizeof(c_txt[0]), "Δ %+.1f%% F (%+.1f%%)", cur->female_pct - prev->female_pct, d_now - d_prv);
        } else {
            snprintf(c_txt[n_chips], sizeof(c_txt[0]), "Δ %+.1f%% %s", dv, goal_m ? "M" : "F");
        }
        int good = 0, away = 0;
        if (goal_f)      { good = (dv >= 0.4);  away = (dv <= -0.8); }
        else if (goal_m) { good = (dv >= 0.4);  away = (dv <= -0.8); }
        else if (goal_nb) {
            double d_now = fabs(cur->female_pct - 50.0), d_prv = fabs(prev->female_pct - 50.0);
            good = (d_now <= d_prv - 0.4); away = (d_now >= d_prv + 0.8);
        } else {
            good = (fabs(dv) >= 0.5);
        }
        if (good) {
            c_fg[n_chips] = (goal_f || goal_m || goal_nb) ? pal->green : ((dv >= 0.0) ? pal->female : pal->male);
            c_bg[n_chips] = (goal_f || goal_m || goal_nb) ? pal->green_bg : ((dv >= 0.0) ? pal->female_bg : pal->male_bg);
            c_bdr[n_chips] = c_fg[n_chips];
        } else if (away) {
            c_fg[n_chips] = pal->overlap; c_bg[n_chips] = pal->overlap_bg; c_bdr[n_chips] = pal->overlap;
        } else {
            c_fg[n_chips] = pal->text; c_bg[n_chips] = pal->sec_bg; c_bdr[n_chips] = pal->card_border;
        }
        n_chips++;
    }

    /* Chip 2: Modal F0 Delta */
    if (cur->f0_median > 0.0 && prev->f0_median > 0.0) {
        double df0 = cur->f0_median - prev->f0_median;
        snprintf(c_txt[n_chips], sizeof(c_txt[0]), "Δ F0 %+.0f Hz", df0);
        int good = (goal_f && df0 >= 1.5 && cur->f0_median <= 255.0) ||
                   (goal_m && df0 <= -1.5 && cur->f0_median >= 82.0) ||
                   (goal_nb && fabs(cur->f0_median - 162.5) + 1.5 < fabs(prev->f0_median - 162.5));
        if (good) {
            c_fg[n_chips] = pal->mint; c_bg[n_chips] = pal->green_bg; c_bdr[n_chips] = pal->mint;
        } else {
            c_fg[n_chips] = pal->text; c_bg[n_chips] = pal->sec_bg; c_bdr[n_chips] = pal->card_border;
        }
        n_chips++;
    }

    /* Chip 3: VTL Resonance Delta */
    if (cur->vtl_cm > 0.0 && prev->vtl_cm > 0.0) {
        double dvtl = cur->vtl_cm - prev->vtl_cm;
        snprintf(c_txt[n_chips], sizeof(c_txt[0]), "Δ VTL %+.1f cm", dvtl);
        int good = (goal_f && dvtl <= -0.08) ||
                   (goal_m && dvtl >= 0.08) ||
                   (goal_nb && fabs(cur->vtl_cm - 15.85) + 0.08 < fabs(prev->vtl_cm - 15.85));
        if (good) {
            c_fg[n_chips] = pal->mint; c_bg[n_chips] = pal->green_bg; c_bdr[n_chips] = pal->mint;
        } else {
            c_fg[n_chips] = pal->text; c_bg[n_chips] = pal->sec_bg; c_bdr[n_chips] = pal->card_border;
        }
        n_chips++;
    }

    for (int ci = 0; ci < n_chips; ++ci) {
        int cw_c = gdi_measure_text_w(hdc, c_txt[ci], g_fnt_small) + 18;
        if (cw_c < 72) cw_c = 72;
        if (cx_d + cw_c > x + avail_l) break;
        gdi_round_rect(hdc, cx_d, y + 1, cw_c, 22, 14, c_bg[ci], c_bdr[ci], 1);
        gdi_draw_rect_w(hdc, cx_d + 5, y + 1, cw_c - 10, 22, c_txt[ci], g_fnt_small, c_fg[ci],
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        cx_d += cw_c + 6;
    }
}

static __attribute__((noinline)) void paint_result_views(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    ensure_scratch();
    gdi_ambient_aurora(W, H, pal);
    int mw = (W - 36 > 1220) ? 1220 : (W - 36);
    int mx = (W - mw) / 2;
    int vy = g_header_h + 10;
    int dark_rv = (strcmp(g_theme, "dark") == 0);

    /* 1. Persistent Pinned Studio Verdict + Audio Transport Card (Dual Pink & Blue Radiance in Dark & Light) */
    int multi_take = (!g_painting_export && g_n_takes >= 2 && g_cur_take >= 0 && g_cur_take < g_n_takes);
    int vcard_h = vga_result_vcard_h();
    gdi_radiance_card(hdc, mx, vy, mw, vcard_h, 16, pal->card_bg, pal->card_border, 1, pal, 1.25);
    gdi_draw_f2m_gradient_bar(hdc, mx + 14, vy + 1, mw - 28, 3, 2, pal);

    char fp_s[24], mp_s[24];
    snprintf(fp_s, sizeof(fp_s), "%.1f%%", g_res.female_pct);
    snprintf(mp_s, sizeof(mp_s), "%.1f%%", g_res.male_pct);
    int vside_w = (mw < 780) ? 146 : 196;
    gdi_text_w(hdc, mx + 22, vy + 14, fp_s, g_fnt_hero, pal->female);
    gdi_draw_rect_w(hdc, mx + 22, vy + 55, vside_w, 18, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    gdi_draw_rect_w(hdc, mx + mw - 22 - vside_w, vy + 14, vside_w, 40, mp_s, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 22 - vside_w, vy + 55, vside_w, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Center Verdict Pill + Confidence + Clean Acoustic Summary Line */
    const char *verd = vga_tr_verdict(g_res.scores.verdict_code, g_lang);
    const char *conf = vga_tr_conf(g_res.scores.conf_code, g_lang);
    uint32_t vc = (g_res.female_pct >= 60.0) ? pal->female : ((g_res.male_pct >= 60.0) ? pal->male : pal->overlap);
    uint32_t vbg = (g_res.female_pct >= 60.0) ? pal->female_bg : ((g_res.male_pct >= 60.0) ? pal->male_bg : pal->overlap_bg);
    char clbl[80]; snprintf(clbl, sizeof(clbl), "·  %s", conf);
    int c_x0 = mx + 22 + vside_w + 8;
    int c_x1 = mx + mw - 22 - vside_w - 8;
    int c_avail = c_x1 - c_x0;
    int pill_w = gdi_measure_text_w(hdc, verd, g_fnt_small) + 30;
    if (pill_w < 120) pill_w = 120;
    if (pill_w > c_avail) pill_w = c_avail;
    int conf_w = gdi_measure_text_w(hdc, clbl, g_fnt_body);
    int tot_cw = pill_w + ((c_avail - pill_w >= 54) ? (10 + conf_w) : 0);
    if (tot_cw > c_avail) tot_cw = c_avail;
    int pill_x = c_x0 + (c_avail - tot_cw) / 2;
    gdi_round_rect(hdc, pill_x, vy + 17, pill_w, 26, 24, vbg, vc, 1);
    gdi_draw_rect_w(hdc, pill_x + 6, vy + 17, pill_w - 12, 26, verd, g_fnt_small, vc, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int conf_rem = c_x1 - (pill_x + pill_w + 10);
    if (conf_rem >= 44) {
        gdi_draw_rect_w(hdc, pill_x + pill_w + 10, vy + 20, conf_rem, 20, clbl, g_fnt_body, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    char note[16], vtl_part[32], fn_short[48], meta[256];
    vga_hz_to_note(g_res.f0_median, note, sizeof(note));
    fmt_filename_compact(g_res.filename, fn_short, sizeof(fn_short));
    if (g_res.vtl_cm > 0.0) snprintf(vtl_part, sizeof(vtl_part), "VTL %.1f cm  ·  ", g_res.vtl_cm);
    else vtl_part[0] = '\0';
    snprintf(meta, sizeof(meta), "%s  ·  F0 %.0f Hz (%s)  ·  %s%s %.1fs  ·  SNR %.0f dB",
             fn_short, g_res.f0_median, note, vtl_part,
             vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.snr_db);
    gdi_draw_rect_w(hdc, c_x0, vy + 49, (c_avail > 140) ? c_avail : (mw - 44), 20, meta, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Optional Multi-Take Biofeedback Delta & Switcher Strip (zero clutter when 1 clip loaded) */
    int gauge_shift = 0;
    if (multi_take) {
        paint_session_delta_strip(hdc, mx + 24, vy + 76, mw - 48, pal, li);
        gauge_shift = 30;
    }

    /* Horizontal Spectrum Slider Bar + Active Goal Target Marker + Ambient Glow */
    int bar_x = mx + 24, bar_w = mw - 48, bar_y = vy + 82 + gauge_shift, bar_h = 15;
    gdi_radial_glow(bar_x + bar_w / 6, bar_y + bar_h / 2, 72, pal->female_glow, dark_rv ? 0.11 : 0.14);
    gdi_radial_glow(bar_x + (5 * bar_w) / 6, bar_y + bar_h / 2, 72, pal->male_glow, dark_rv ? 0.11 : 0.14);
    gdi_draw_f2m_gradient_bar(hdc, bar_x, bar_y, bar_w, bar_h, 8, pal);
    gdi_line(hdc, bar_x + bar_w / 2, bar_y - 2, bar_x + bar_w / 2, bar_y + bar_h + 2, pal->muted, 1);
    if (strcmp(g_identity, "female") == 0 || strcmp(g_identity, "male") == 0 || strcmp(g_identity, "nonbinary") == 0) {
        double g_u = (strcmp(g_identity, "female") == 0) ? 0.14 : ((strcmp(g_identity, "male") == 0) ? 0.86 : 0.50);
        uint32_t g_tc = (strcmp(g_identity, "female") == 0) ? pal->female : ((strcmp(g_identity, "male") == 0) ? pal->male : pal->iris_glow);
        double gtx = (double)bar_x + g_u * (double)bar_w;
        double tri_x[3] = {gtx - 4.5, gtx + 4.5, gtx};
        double tri_y[3] = {(double)(bar_y - 6), (double)(bar_y - 6), (double)(bar_y - 1)};
        gdi_fill_polygon_aa(tri_x, tri_y, 3, g_tc, 0.92);
    }

    double anim_f = 50.0 + (g_res.female_pct - 50.0) * g_anim_result_t;
    int nx = bar_x + (int)(vga_clamp((100.0 - anim_f) / 100.0, 0.005, 0.995) * bar_w);
    if (multi_take && g_cur_take > 0) {
        double prev_f = g_takes[g_cur_take - 1].res.female_pct;
        int pnx = bar_x + (int)(vga_clamp((100.0 - prev_f) / 100.0, 0.005, 0.995) * bar_w);
        if (abs(nx - pnx) >= 3) {
            int x_lo = (nx < pnx) ? nx : pnx;
            int span = abs(nx - pnx);
            gdi_fill_rect_alpha(hdc, x_lo, bar_y - 3, span, bar_h + 6, pal->needle, dark_rv ? 0.18 : 0.24);
            gdi_round_rect(hdc, pnx - 2, bar_y - 3, 4, bar_h + 6, 2, pal->card_bg, pal->needle, 1);
        }
    }
    uint32_t thumb_acc = (anim_f >= 58.0) ? pal->female : ((anim_f <= 42.0) ? pal->male : pal->iris_glow);
    gdi_radial_glow(nx, bar_y + bar_h / 2, 26, thumb_acc, 0.34);
    gdi_round_rect(hdc, nx - 6, bar_y - 5, 12, bar_h + 10, 6, pal->card_bg, thumb_acc, 2);
    gdi_round_rect(hdc, nx - 2, bar_y - 1, 4, bar_h + 2, 2, pal->needle, pal->needle, 0);

    gdi_draw_rect_w(hdc, bar_x, bar_y + 19, bar_w / 3, 16, vga_ui(li, U_GAUGE_L), g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + bar_w / 3, bar_y + 19, bar_w / 3, 16, vga_ui(li, U_GAUGE_M), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + (2 * bar_w) / 3, bar_y + 19, bar_w / 3, 16, vga_ui(li, U_GAUGE_R), g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);

    /* Integrated Studio Audio Transport & Pitch-Colored Scrubber Strip */
    paint_studio_transport_strip(hdc, mx + 20, vy + 141 + gauge_shift, mw - 40, pal, li);

    /* Clip scrollable tab body cleanly underneath the pinned Verdict Card */
    int tab_top = vy + vcard_h + 8;
    int sv_tab = vga_clip_push(hdc, 1, tab_top, W - 1, H - 1);
    g_hit_clip_on = 1; g_hit_clip_y0 = tab_top; g_hit_clip_y1 = H - 1;
    int y = tab_top + 2 - (int)g_scroll_y;

    /* 2. Active Tab Content */
    if (g_tab == TAB_OVERVIEW) {
        /* Compact recording quality warning banner when triggered */
        char warn_line[256] = "";
        size_t wn = 0;
        if (g_res.clipped_pct > 0.5 && wn + 1 < sizeof(warn_line)) {
            int r = snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s", vga_desk_str(li, DS_WARN_CLIP));
            if (r > 0) wn += ((size_t)r < sizeof(warn_line) - wn) ? (size_t)r : (sizeof(warn_line) - wn - 1U);
        }
        if (g_res.snr_db < 10.0 && wn + 1 < sizeof(warn_line)) {
            int r = snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_SNR));
            if (r > 0) wn += ((size_t)r < sizeof(warn_line) - wn) ? (size_t)r : (sizeof(warn_line) - wn - 1U);
        }
        if (g_res.voiced_duration_s < 1.5 && wn + 1 < sizeof(warn_line)) {
            int r = snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_SHORT));
            if (r > 0) wn += ((size_t)r < sizeof(warn_line) - wn) ? (size_t)r : (sizeof(warn_line) - wn - 1U);
        }
        if (g_res.effective_bandwidth_hz > 0 && g_res.effective_bandwidth_hz < 7500 && wn + 1 < sizeof(warn_line)) {
            snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_BW));
        }
        if (warn_line[0]) {
            int wh = gdi_measure_wrapped_h(hdc, warn_line, mw - 48, g_fnt_small);
            int wcard_h = (wh + 18 > 34) ? (wh + 18) : 34;
            gdi_round_rect(hdc, mx, y, mw, wcard_h, 10, pal->overlap_bg, pal->overlap, 1);
            gdi_draw_rect_w(hdc, mx + 16, y + 6, mw - 32, wcard_h - 12, warn_line, g_fnt_small, pal->overlap, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
            y += wcard_h + 10;
        }

        int top_y = y;
        int stacked = (mw < 740);
        int rw = stacked ? mw : ((mw >= 780) ? 336 : 310);
        int lw = stacked ? mw : (mw - rw - 12);

        const char *mode_raw = (strcmp(g_expl, "combined") == 0)
            ? vga_ui(li, U_EXPL_COMB)
            : ((strcmp(g_expl, "expert") == 0) ? vga_ui(li, U_EXPL_EXP) : vga_ui(li, U_EXPL_BEG));
        char mode_lbl[64];
        snprintf(mode_lbl, sizeof(mode_lbl), "%s  ⟳", mode_raw);
        int mode_w = gdi_measure_text_w(hdc, mode_lbl, g_fnt_small) + 26;
        if (mode_w < 96) mode_w = 96;
        if (mode_w > 164) mode_w = 164;

        int is_exp = (strcmp(g_expl, "expert") == 0);
        const char *cb_txt = vga_ui(li, U_COACH_CALLOUT);
        char cb_btn_buf[112];
        fmt_coaching_cta_btn(li, cb_btn_buf, sizeof(cb_btn_buf));
        const char *cb_btn = cb_btn_buf;
        int cb_bw = gdi_measure_text_w(hdc, cb_btn, g_fnt_bold) + 28;
        if (cb_bw < 168) cb_bw = 168;
        if (cb_bw > 328) cb_bw = 328;
        if (cb_bw > lw - 36) cb_bw = lw - 36;

        int sh = 0, footer_h = 0, sum_h = 0, cb_th = 0, cb_h = 0;
        int avail_cb_tw = lw - cb_bw - (is_exp ? (mode_w + 10) : 0) - 56;
        if (!is_exp) {
            vga_build_beginner_summary(&g_res, g_lang, g_sc->summary, sizeof(g_sc->summary));
            sh = gdi_measure_wrapped_h(hdc, g_sc->summary, lw - 36, g_fnt_body);
            if (avail_cb_tw < 180) {
                cb_th = gdi_measure_wrapped_h(hdc, cb_txt, lw - 54, g_fnt_bold);
                footer_h = 10 + cb_th + 8 + 32 + 10;
            } else {
                cb_th = gdi_measure_wrapped_h(hdc, cb_txt, avail_cb_tw, g_fnt_bold);
                footer_h = (cb_th + 18 > 46) ? (cb_th + 18) : 46;
            }
            sum_h = 38 + sh + 10 + footer_h;
            if (sum_h < 186) sum_h = 186;
        } else {
            if (avail_cb_tw < 180) {
                cb_th = gdi_measure_wrapped_h(hdc, cb_txt, lw - 36, g_fnt_bold);
                cb_h = 12 + cb_th + 10 + 34 + 12;
            } else {
                cb_th = gdi_measure_wrapped_h(hdc, cb_txt, avail_cb_tw, g_fnt_bold);
                cb_h = (cb_th + 22 > 58) ? (cb_th + 22) : 58;
            }
        }

        int radar_h = 222;
        if (!stacked) {
            int left_tot = is_exp ? cb_h : sum_h;
            if (!is_exp && left_tot < radar_h) {
                sum_h = radar_h;
            } else if (left_tot > radar_h) {
                radar_h = left_tot;
            }
            draw_overview_radar(hdc, mx + mw - rw, top_y, rw, radar_h, pal, li);
        }

        int ly = top_y;
        if (!is_exp) {
            /* Streamlined Unified Summary & Integrated Voice Coaching Roadmap Card */
            gdi_elevated_card(hdc, mx, ly, lw, sum_h, 14, pal->sum_bg, pal->sum_border, 1);
            static const int exp_keys[3] = {U_EXPL_BEG, U_EXPL_COMB, U_EXPL_EXP};
            static const char *const exp_ids[3] = {"beginner", "combined", "expert"};
            static const int exp_prms[3] = {1, 0, 2};
            int seg_tot = 0, seg_w[3];
            for (int m = 0; m < 3; ++m) {
                seg_w[m] = gdi_measure_text_w(hdc, vga_ui(li, exp_keys[m]), g_fnt_small) + 18;
                if (seg_w[m] < 66) seg_w[m] = 66;
                seg_tot += seg_w[m] + ((m < 2) ? 4 : 0);
            }
            int sum_title_w = gdi_measure_text_w(hdc, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title);
            if (lw - seg_tot - 42 >= sum_title_w) {
                gdi_draw_rect_w(hdc, mx + 18, ly + 11, lw - seg_tot - 36, 22, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                int sx = mx + lw - seg_tot - 14;
                for (int m = 0; m < 3; ++m) {
                    int msel = (strcmp(g_expl, exp_ids[m]) == 0);
                    draw_btn(hdc, sx, ly + 9, seg_w[m], 24, 14, vga_ui(li, exp_keys[m]), 0,
                             msel ? pal->primary_bg : pal->sec_bg, msel ? pal->primary_hov : pal->sec_hov,
                             msel ? pal->primary_bg : pal->card_border, msel ? 0 : 1,
                             msel ? rgb(255, 255, 255) : pal->muted, g_fnt_small, ACT_SET_EXPL, exp_prms[m], 0, 1);
                    sx += seg_w[m] + 4;
                }
            } else {
                gdi_draw_rect_w(hdc, mx + 18, ly + 11, lw - mode_w - 42, 22, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_btn(hdc, mx + lw - mode_w - 14, ly + 9, mode_w, 24, 24, mode_lbl, 0,
                         pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
            }
            gdi_draw_rect_w(hdc, mx + 18, ly + 38, lw - 36, sh + 6, g_sc->summary, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);

            int fy = ly + sum_h - footer_h;
            gdi_line(hdc, mx + 16, fy, mx + lw - 16, fy, blend_rgb(pal->sum_bg, pal->sum_border, 0.42), 1);
            if (avail_cb_tw < 180) {
                draw_adw_icon(hdc, 2, mx + 24, fy + 18, pal->mint, pal->sum_bg);
                gdi_draw_rect_w(hdc, mx + 36, fy + 8, lw - 54, cb_th + 4, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_WORDBREAK);
                draw_btn(hdc, mx + lw - cb_bw - 14, fy + 8 + cb_th + 6, cb_bw, 32, 32,
                         cb_btn, 0, pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                         g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            } else {
                draw_adw_icon(hdc, 2, mx + 25, fy + footer_h / 2, pal->mint, pal->sum_bg);
                gdi_draw_rect_w(hdc, mx + 38, fy + 6, avail_cb_tw, footer_h - 12, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
                draw_btn(hdc, mx + lw - cb_bw - 14, fy + (footer_h - 32) / 2, cb_bw, 32, 32,
                         cb_btn, 0, pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                         g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            }
            ly += sum_h;
        } else {
            /* Expert Mode: Compact Coaching CTA + Mode Switcher Card */
            int exp_card_y = stacked ? ly : (top_y + (radar_h - cb_h) / 2);
            gdi_elevated_card(hdc, mx, exp_card_y, lw, cb_h, 14, pal->sum_bg, pal->sum_border, 1);
            if (avail_cb_tw < 180) {
                gdi_draw_rect_w(hdc, mx + 18, exp_card_y + 10, lw - 36, cb_th + 4, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_WORDBREAK);
                int row_by = exp_card_y + 10 + cb_th + 8;
                int max_cb = lw - mode_w - 42;
                int eff_cb_bw = (max_cb >= 130 && cb_bw > max_cb) ? max_cb : cb_bw;
                draw_btn(hdc, mx + 18, row_by + 3, mode_w, 28, 28,
                         mode_lbl, 0, pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
                draw_btn(hdc, mx + lw - eff_cb_bw - 14, row_by, eff_cb_bw, 34, 34,
                         cb_btn, 0, pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                         g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            } else {
                gdi_draw_rect_w(hdc, mx + 18, exp_card_y + 8, avail_cb_tw, cb_h - 16, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
                draw_btn(hdc, mx + lw - cb_bw - mode_w - 24, exp_card_y + (cb_h - 28) / 2, mode_w, 28, 28,
                         mode_lbl, 0, pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
                draw_btn(hdc, mx + lw - cb_bw - 14, exp_card_y + (cb_h - 34) / 2, cb_bw, 34, 34,
                         cb_btn, 0, pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                         g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            }
            ly = exp_card_y + cb_h;
        }

        if (stacked) {
            ly += 10;
            draw_overview_radar(hdc, mx, ly, mw, 232, pal, li);
            y = ly + 242;
        } else {
            y = (ly > top_y + radar_h) ? (ly + 10) : (top_y + radar_h + 10);
        }

        /* 5 Clickable Acoustic Pillar Cards + Observations (2-col on wide desktop, 1-col on narrow) */
        int prof = get_effective_profile_mode();
        int beg_only = (strcmp(g_expl, "beginner") == 0);
        build_observations_text(li, g_sc->obs_txt, sizeof(g_sc->obs_txt));

        if (mw >= 920) {
            int col_gap = 12;
            int cw = (mw - col_gap) / 2;
            for (int r_idx = 0; r_idx < 3; ++r_idx) {
                int i0 = r_idx * 2;
                int h0 = measure_pillar_card_h(hdc, i0, cw, pal, li, beg_only);
                int h1 = (i0 + 1 < 5)
                    ? measure_pillar_card_h(hdc, i0 + 1, cw, pal, li, beg_only)
                    : (46 + gdi_measure_wrapped_h(hdc, g_sc->obs_txt, cw - 36, g_fnt_body) + 12);
                int row_h = (h0 > h1) ? h0 : h1;
                if (row_h < 118) row_h = 118;

                draw_pillar_card(hdc, i0, mx, y, cw, row_h, pal, li, prof, beg_only);
                if (i0 + 1 < 5) {
                    draw_pillar_card(hdc, i0 + 1, mx + cw + col_gap, y, cw, row_h, pal, li, prof, beg_only);
                } else {
                    int ox = mx + cw + col_gap;
                    gdi_elevated_card(hdc, ox, y, cw, row_h, 14, pal->card_bg, pal->card_border, 1);
                    gdi_text_w(hdc, ox + 18, y + 14, vga_ui(li, U_OBS_TITLE), g_fnt_title, pal->text);
                    gdi_draw_rect_w(hdc, ox + 18, y + 40, cw - 36, row_h - 48, g_sc->obs_txt, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
                }
                y += row_h + 10;
            }
        } else {
            for (int i = 0; i < 5; ++i) {
                int ch = measure_pillar_card_h(hdc, i, mw, pal, li, beg_only);
                draw_pillar_card(hdc, i, mx, y, mw, ch, pal, li, prof, beg_only);
                y += ch + 10;
            }
            int oh = gdi_measure_wrapped_h(hdc, g_sc->obs_txt, mw - 36, g_fnt_body);
            int och = 46 + oh + 14; if (och < 74) och = 74;
            gdi_elevated_card(hdc, mx, y, mw, och, 14, pal->card_bg, pal->card_border, 1);
            gdi_text_w(hdc, mx + 18, y + 14, vga_ui(li, U_OBS_TITLE), g_fnt_title, pal->text);
            gdi_draw_rect_w(hdc, mx + 18, y + 40, mw - 36, och - 48, g_sc->obs_txt, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
            y += och + 14;
        }
    } else if (g_tab == TAB_COACHING) {
        /* Strictly Identity-Gated Privacy Banner */
        int id_f = (strcmp(g_identity, "female") == 0);
        int id_m = (strcmp(g_identity, "male") == 0);
        int id_nb = (strcmp(g_identity, "nonbinary") == 0);
        int any_id = (id_f || id_m || id_nb);

        const char *lbl_f  = vga_ui(li, U_ID_F);
        const char *lbl_m  = vga_ui(li, U_ID_M);
        const char *lbl_nb = vga_ui(li, U_ID_NB);
        const char *lbl_rs = vga_ui(li, U_HIDE_TIPS);
        int w_f   = gdi_measure_text_w(hdc, lbl_f,  g_fnt_bold) + 32; if (w_f < 210) w_f = 210;
        int w_m   = gdi_measure_text_w(hdc, lbl_m,  g_fnt_bold) + 32; if (w_m < 200) w_m = 200;
        int w_nb  = gdi_measure_text_w(hdc, lbl_nb, g_fnt_bold) + 32; if (w_nb < 200) w_nb = 200;
        int w_rst = gdi_measure_text_w(hdc, lbl_rs, g_fnt_bold) + 28; if (w_rst < 140) w_rst = 140;

        int bx = mx + 20, max_r = mx + mw - 20;
        int rows_used = 1;
        if (bx + w_f > max_r) { rows_used++; bx = mx + 20; } else { bx += w_f + 10; }
        if (bx + w_m > max_r) { rows_used++; bx = mx + 20 + w_m + 10; } else { bx += w_m + 10; }
        if (bx + w_nb > max_r) { rows_used++; bx = mx + 20 + w_nb + 10; } else { bx += w_nb + 10; }
        if (any_id && bx + w_rst > max_r) rows_used++;

        int banner_h = 74 + rows_used * 42;
        gdi_radiance_card(hdc, mx, y, mw, banner_h, 14, pal->card_bg, pal->card_border, 1, pal, 0.85);
        gdi_text_w(hdc, mx + 20, y + 14, vga_ui(li, U_COACH_TITLE), g_fnt_h2, pal->text);
        gdi_draw_rect_w(hdc, mx + 20, y + 40, mw - 40, 22, vga_ui(li, U_COACH_DESC), g_fnt_body, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

        int dark = (strcmp(g_theme, "dark") == 0);
        uint32_t nb_fill = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);
        uint32_t nb_hov  = dark ? rgb(124, 58, 237) : rgb(109, 40, 217);

        bx = mx + 20;
        int by = y + 68;
        uint32_t f_hov  = id_f  ? blend_rgb(pal->female, rgb(255, 255, 255), 0.14) : pal->sec_hov;
        uint32_t nb_h_u = id_nb ? nb_hov : pal->sec_hov;
        draw_btn(hdc, bx, by, w_f, 34, 34, lbl_f, 0,
                 id_f ? pal->female : pal->sec_bg, f_hov, pal->female, id_f ? 0 : 1,
                 id_f ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 1, 0, 1);
        bx += w_f + 10;
        if (bx + w_m > max_r) { bx = mx + 20; by += 42; }
        draw_btn(hdc, bx, by, w_m, 34, 34, lbl_m, 0,
                 id_m ? pal->primary_bg : pal->sec_bg, id_m ? pal->primary_hov : pal->sec_hov, pal->primary_bg, id_m ? 0 : 1,
                 id_m ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 2, 0, 1);
        bx += w_m + 10;
        if (bx + w_nb > max_r) { bx = mx + 20; by += 42; }
        draw_btn(hdc, bx, by, w_nb, 34, 34, lbl_nb, 0,
                 id_nb ? nb_fill : pal->sec_bg, nb_h_u, nb_fill, id_nb ? 0 : 1,
                 id_nb ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 3, 0, 1);
        bx += w_nb + 10;
        if (any_id) {
            if (bx + w_rst > max_r) { bx = mx + 20; by += 42; }
            draw_btn(hdc, bx, by, w_rst, 34, 34, lbl_rs, 0,
                     pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->muted, g_fnt_bold, ACT_ID_SELECT, 0, 0, 1);
        }
        y += banner_h + 12;

        if (!any_id) {
            gdi_round_rect(hdc, mx, y, mw, 130, 14, pal->card_bg, pal->card_border, 1);
            draw_adw_icon(hdc, 10, mx + mw / 2, y + 46, pal->muted, pal->card_bg);
            gdi_draw_rect_w(hdc, mx + 40, y + 74, mw - 80, 40,
                            vga_ui(li, U_LOCKED_MSG),
                            g_fnt_body, pal->muted, DT_CENTER | DT_WORDBREAK);
            y += 144;
        } else {
            const char *goal_hdr = id_f
                ? vga_ui(li, U_GOAL_F)
                : (id_m ? vga_ui(li, U_GOAL_M) : vga_ui(li, U_GOAL_NB));
            gdi_text_w(hdc, mx + 4, y + 2, goal_hdr, g_fnt_title, pal->text);
            y += 28;
            g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
            for (int i = 0; i < g_sc->n_coach; ++i) {
                const VgaCoachItem *it = &g_sc->coach[i];
                int h1 = gdi_measure_wrapped_h(hdc, it->what_to_do, mw - 44, g_fnt_body);
                int h2 = gdi_measure_wrapped_h(hdc, it->exercise_steps, mw - 64, g_fnt_body);
                int ch = 132 + h1 + h2;
                gdi_elevated_card(hdc, mx, y, mw, ch, 14, pal->card_bg, pal->card_border, 1);

                uint32_t pc = (strcmp(it->priority, "high") == 0) ? pal->coral : ((strcmp(it->priority, "strength") == 0) ? pal->green : pal->overlap);
                uint32_t pbg = (strcmp(it->priority, "high") == 0) ? pal->coral_bg : ((strcmp(it->priority, "strength") == 0) ? pal->green_bg : pal->overlap_bg);
                gdi_round_rect(hdc, mx + 6, y + 14, 4, ch - 28, 4, pc, pc, 0);

                const char *pl = (strcmp(it->priority, "high") == 0) ? vga_ui(li, U_PRIO_HIGH)
                                 : ((strcmp(it->priority, "strength") == 0) ? vga_ui(li, U_PRIO_STR) : vga_ui(li, U_PRIO_MED));
                int pb_w = gdi_measure_text_w(hdc, pl, g_fnt_small) + 22;
                if (pb_w < 104) pb_w = 104;
                if (pb_w > 180) pb_w = 180;
                gdi_round_rect(hdc, mx + 20, y + 14, pb_w, 22, 18, pbg, pc, 1);
                gdi_draw_rect_w(hdc, mx + 20, y + 14, pb_w, 22, pl, g_fnt_small, pc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                gdi_draw_rect_w(hdc, mx + 30 + pb_w, y + 15, mw - 48 - pb_w, 22, it->title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

                const char *arrow = strstr(it->current_vs_target, "  ->  ");
                int arrow_len = 6;
                if (!arrow) { arrow = strstr(it->current_vs_target, " -> "); arrow_len = 4; }
                if (!arrow) { arrow = strstr(it->current_vs_target, "  \xE2\x86\x92  "); arrow_len = 7; }
                if (!arrow) { arrow = strstr(it->current_vs_target, " \xE2\x86\x92 "); arrow_len = 5; }
                if (arrow) {
                    char cur_b[160], tgt_b[160];
                    size_t clen = (size_t)(arrow - it->current_vs_target);
                    while (clen > 0 && it->current_vs_target[clen - 1] == ' ') clen--;
                    if (clen >= sizeof(cur_b)) clen = sizeof(cur_b) - 1;
                    memcpy(cur_b, it->current_vs_target, clen);
                    cur_b[clen] = '\0';
                    const char *tp = arrow + arrow_len;
                    while (*tp == ' ') tp++;
                    snprintf(tgt_b, sizeof(tgt_b), "%s", tp);
                    int cw_p = gdi_measure_text_w(hdc, cur_b, g_fnt_small) + 20;
                    int tw_p = gdi_measure_text_w(hdc, tgt_b, g_fnt_small) + 20;
                    int max_pw = (mw - 70) / 2;
                    if (cw_p > max_pw) cw_p = max_pw;
                    if (tw_p > max_pw) tw_p = max_pw;
                    gdi_round_rect(hdc, mx + 20, y + 42, cw_p, 22, 14, pal->sec_bg, pal->card_border, 1);
                    gdi_draw_rect_w(hdc, mx + 26, y + 42, cw_p - 12, 22, cur_b, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, mx + 24 + cw_p, y + 42, 20, 22, "→", g_fnt_bold, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    gdi_round_rect(hdc, mx + 46 + cw_p, y + 42, tw_p, 22, 14, pal->green_bg, pal->mint, 1);
                    gdi_draw_rect_w(hdc, mx + 52 + cw_p, y + 42, tw_p - 12, 22, tgt_b, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                } else {
                    int sw_p = gdi_measure_text_w(hdc, it->current_vs_target, g_fnt_small) + 22;
                    if (sw_p > mw - 40) sw_p = mw - 40;
                    gdi_round_rect(hdc, mx + 20, y + 42, sw_p, 22, 14, pal->green_bg, pal->green, 1);
                    gdi_draw_rect_w(hdc, mx + 26, y + 42, sw_p - 12, 22, it->current_vs_target, g_fnt_small, pal->green, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                }
                gdi_draw_rect_w(hdc, mx + 20, y + 70, mw - 40, h1 + 4, it->what_to_do, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);

                int exy = y + 78 + h1;
                gdi_round_rect(hdc, mx + 20, exy, mw - 40, h2 + 42, 10, pal->sum_bg, pal->sum_border, 1);
                const char *dlbl = vga_ui(li, U_DRILL_LBL);
                char exhdr[200];
                if (!it->exercise_title[0] || strcmp(it->exercise_title, dlbl) == 0) {
                    snprintf(exhdr, sizeof(exhdr), "%s", dlbl);
                } else {
                    snprintf(exhdr, sizeof(exhdr), "%s: %s", dlbl, it->exercise_title);
                }
                const char *plive_s = vga_ui(li, U_PRACTICE_LIVE);
                int pl_w = gdi_measure_text_w(hdc, plive_s, g_fnt_small) + 26;
                if (pl_w < 150) pl_w = 150;
                if (pl_w > 220) pl_w = 220;
                gdi_draw_rect_w(hdc, mx + 30, exy + 10, mw - 68 - pl_w, 20, exhdr, g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_btn(hdc, mx + mw - 30 - pl_w, exy + 6, pl_w, 28, 28, plive_s, 0,
                         pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_small, ACT_PRACTICE_LIVE, i, 0, 1);
                gdi_draw_rect_w(hdc, mx + 30, exy + 34, mw - 60, h2 + 4, it->exercise_steps, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
                y += ch + 10;
            }
        }
    } else if (g_tab == TAB_PITCH) {
        char k1[40], k2[40], k3[40], k4[40], n1[16];
        vga_hz_to_note(g_res.f0_median, n1, sizeof(n1));
        snprintf(k1, sizeof(k1), "%.1f Hz (%s)", g_res.f0_median, n1);
        snprintf(k2, sizeof(k2), "±%.1f Hz (%.2f st)", g_res.f0_std_hz, g_res.f0_std_st);
        snprintf(k3, sizeof(k3), "%.0f – %.0f Hz", g_res.f0_p10, g_res.f0_p90);
        snprintf(k4, sizeof(k4), "%.2f%% / %.1f%%", g_res.jitter_local_pct, g_res.vocal_fry_pct);
        const char *lbls[4] = {vga_ui(li, U_AX_PITCH), vga_det_key_str(li, 6), "P10–P90", vga_ext_str(li, X_AND_METRIC_JITTER_FRY)};
        const char *vals[4] = {k1, k2, k3, k4};
        paint_kpi_strip(hdc, mx, mw, y, pal, lbls, vals);
        y += (mw >= 700) ? 74 : 148;
        draw_pitch_timeline(hdc, mx, y, mw, 286, &g_res, pal, li);
        y += 298;
        draw_pitch_histogram(hdc, mx, y, mw, 250, &g_res, pal, li);
        y += 264;
    } else if (g_tab == TAB_FORMANTS) {
        const char *na_s = vga_ui(li, U_NA);
        char k1[40], k2[40], k3[40], k4[40], s1[16], s2[16], sh[16], ss[16];
        if (g_res.vtl_cm > 0.0) snprintf(k1, sizeof(k1), "%.2f cm", g_res.vtl_cm);
        else snprintf(k1, sizeof(k1), "%s", na_s);
        if (g_res.delta_f_hz > 0.0) snprintf(k2, sizeof(k2), "%.0f Hz", g_res.delta_f_hz);
        else snprintf(k2, sizeof(k2), "%s", na_s);
        fmt_hz_opt(g_res.f1_open_median, na_s, s1, sizeof(s1));
        fmt_hz_opt(g_res.f2_p75, na_s, s2, sizeof(s2));
        snprintf(k3, sizeof(k3), "%s / %s", s1, s2);
        if (g_res.has_h1_h2) snprintf(sh, sizeof(sh), "%+.1f dB", g_res.h1_h2_median_db);
        else snprintf(sh, sizeof(sh), "%s", na_s);
        fmt_hz_opt(g_res.sibilant_cog_hz, na_s, ss, sizeof(ss));
        snprintf(k4, sizeof(k4), "%s / %s", sh, ss);
        const char *lbls[4] = {vga_ui(li, U_AX_VTL), "ΔF (F1–F4)", "F1 / F2 P75", "H1–H2 / /s/"};
        const char *vals[4] = {k1, k2, k3, k4};
        paint_kpi_strip(hdc, mx, mw, y, pal, lbls, vals);
        y += (mw >= 700) ? 74 : 148;
        if (mw < 760) {
            draw_vowel_space(hdc, mx, y, mw, 360, &g_res, pal, li);
            y += 372;
            draw_vtl_ladder(hdc, mx, y, mw, 360, &g_res, pal, li);
            y += 376;
        } else {
            int half = (mw - 12) / 2;
            int y_unscrolled = y + (int)g_scroll_y;
            int ch = H - y_unscrolled - 20;
            if (ch < 380) ch = 380;
            if (ch > 460) ch = 460;
            draw_vowel_space(hdc, mx, y, half, ch, &g_res, pal, li);
            draw_vtl_ladder(hdc, mx + half + 12, y, half, ch, &g_res, pal, li);
            y += ch + 16;
        }
    } else if (g_tab == TAB_DETAILS) {
        y = paint_details_tab(hdc, mx, mw, y, H, pal, li);
    }

    g_hit_clip_on = 0;
    vga_clip_pop(hdc, sv_tab, 1, g_header_h, W - 1, H - 1);
    int end_y = y + (int)g_scroll_y;
    int view_h = H - 16;
    g_scroll_max = (end_y > view_h) ? (double)(end_y - view_h) : 0.0;
    if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
}

#endif /* VGA_UI_VIEWS_H */
