#ifndef VGA_LINUX_X11_H
#define VGA_LINUX_X11_H

#include "linux_fdlg.h"

static void write_ppm_snapshot(const char *dir, const char *name);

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
            unsigned long bv = strtoul(hx, NULL, 16);
            if (bv == 0) return 0;
            out[i++] = (char)bv;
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
    struct { int type; unsigned long serial; int send_event; void *display; XID window; Atom atom; unsigned long time; int state; } xproperty;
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
    int      (*XLookupString)(void *, char *, int, unsigned long *, void *);

    XDisplay dpy;
    int scr, depth;
    void *vis;
    XID root, win;
    XGC gc;
    XImageHead *ximg;
    int ximg_w, ximg_h;

    Atom wm_protocols, wm_del, motif, wm_state, wm_max_h, wm_max_v, wm_moveresize;
    Atom net_wm_name, utf8_str, net_wm_icon, xdnd_aware, xdnd_enter, xdnd_pos, xdnd_status, xdnd_drop, xdnd_sel, xdnd_fin, xdnd_uri, xdnd_type_list, clipboard, targets;
    XID xdnd_src;
    int xdnd_has_uri;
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
    XSYM(XLookupString);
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
    g_x11.XFlush(g_x11.dpy);
}

static void x11_sync_maximized_state(void) {
    if (!g_x11.dpy || !g_x11.win || !g_x11.wm_state || !g_x11.XGetWindowProperty) return;
    Atom act_t = 0; int act_f = 0; unsigned long ni = 0, ba = 0; unsigned char *data = NULL;
    if (g_x11.XGetWindowProperty(g_x11.dpy, g_x11.win, g_x11.wm_state, 0, 64, 0, 4 /* XA_ATOM */,
                                 &act_t, &act_f, &ni, &ba, &data) == 0) {
        int has_h = 0, has_v = 0;
        if (data && act_f == 32 && ni > 0) {
            const Atom *atoms = (const Atom *)data;
            for (unsigned long i = 0; i < ni; ++i) {
                if (atoms[i] == g_x11.wm_max_h) has_h = 1;
                else if (atoms[i] == g_x11.wm_max_v) has_v = 1;
            }
        }
        int nm = (has_h && has_v) ? 1 : 0;
        if (nm != g_is_maximized) {
            g_is_maximized = nm;
            g_need_redraw = 1;
        }
        if (data) g_x11.XFree(data);
    }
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
    int z = vga_hit_resize_zone(mx, my);
    if (z == 1 || z == 5) target = g_x11.cur_nwse;
    else if (z == 3 || z == 7) target = g_x11.cur_nesw;
    else if (z == 2 || z == 6) target = g_x11.cur_ns;
    else if (z == 4 || z == 8) target = g_x11.cur_ew;
    else if (g_hover_idx >= 0 && g_hover_idx < g_n_hits && g_hits[g_hover_idx].act != ACT_NONE && g_hits[g_hover_idx].w < vga_log_client_w() - 4) {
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
                        (unsigned int)g_mem_w, (unsigned int)g_mem_h);
        g_x11.XFlush(g_x11.dpy);
    }
}

static void run_self_test_snapshots(const char *dump_dir, void (*present_fn)(void)) {
    if (!dump_dir || !dump_dir[0] || !present_fn) return;
    mkdir_p(dump_dir);

    int sm = g_mode, st = g_tab, ss = g_show_settings, shv = g_show_help, sf = g_show_fdlg,
        se = g_show_export_menu, so = g_show_onboarding, ssc = g_ui_scale_pct;
    char sth[8]; snprintf(sth, sizeof(sth), "%s", g_theme);
    g_show_settings = g_show_help = g_show_fdlg = g_show_export_menu = g_show_onboarding = 0;
    vga_close_popovers();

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
        vga_trigger_action(ACT_PRACTICE_LIVE, 0);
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

static void headless_present(void) {
    g_need_redraw = 0;
    paint_frame_to_buf(g_client_w, g_client_h);
}

static int run_headless_self_test(const char *initial_audio, const char *dump_dir) {
    g_client_w = 1320;
    g_client_h = 900;
    headless_present();
    if (initial_audio && initial_audio[0]) {
        vga_launch_async_file_analysis(initial_audio);
        double t0 = linux_now_ms();
        while (linux_now_ms() - t0 < 8000.0) {
            if (!g_analyzing && g_has_result) break;
            usleep(5000);
        }
        join_finished_analyze_thread();
    }
    g_anim_result_t = 1.0;
    headless_present();
    run_self_test_snapshots(dump_dir, headless_present);
    return 0;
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
    if (!g_x11.win) { g_x11.XCloseDisplay(g_x11.dpy); g_x11.dpy = NULL; return -1; }

    g_wops.win_minimize   = x11_minimize;
    g_wops.win_toggle_max = x11_toggle_max;
    g_wops.win_close      = x11_close;

    g_x11.wm_protocols  = g_x11.XInternAtom(g_x11.dpy, "WM_PROTOCOLS", 0);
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
    g_x11.xdnd_type_list = g_x11.XInternAtom(g_x11.dpy, "XdndTypeList", 0);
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

    long mask = (1L << 0) | (1L << 2) | (1L << 3) | (1L << 5) | (1L << 6) | (1L << 15) | (1L << 17) | (1L << 22);
    g_x11.XSelectInput(g_x11.dpy, g_x11.win, mask);
    g_x11.XMapWindow(g_x11.dpy, g_x11.win);
    x11_present();

    if (initial_audio && initial_audio[0]) vga_launch_async_file_analysis(initial_audio);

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
                        g_need_redraw = 1;
                    }
                    break;
                case 28 /* PropertyNotify */:
                    if (ev.xproperty.atom == g_x11.wm_state) x11_sync_maximized_state();
                    break;
                case 6 /* MotionNotify */: {
                    int px = ev.xmotion.x, py = ev.xmotion.y;
                    vga_on_pointer_move(vga_phys_to_log(px), vga_phys_to_log(py));
                    x11_update_cursor(px, py);
                    break;
                }
                case 8 /* LeaveNotify */:
                    vga_on_pointer_leave();
                    break;
                case 4 /* ButtonPress */:
                    if (ev.xbutton.button == 4) { vga_handle_scroll_notches(-1.0); break; }
                    if (ev.xbutton.button == 5) { vga_handle_scroll_notches(+1.0); break; }
                    if (ev.xbutton.button == 1) {
                        int px = ev.xbutton.x, py = ev.xbutton.y;
                        int z = vga_hit_resize_zone(px, py);
                        if (z > 0) {
                            static const int mr_dir[9] = {0, 0, 1, 2, 3, 4, 5, 6, 7};
                            x11_wm_moveresize(ev.xbutton.x_root, ev.xbutton.y_root, mr_dir[z]);
                            break;
                        }
                        int mx = vga_phys_to_log(px), my = vga_phys_to_log(py);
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
                        vga_on_pointer_down(mx, my, hidx);
                    }
                    break;
                case 5 /* ButtonRelease */:
                    if (ev.xbutton.button == 1) {
                        vga_on_pointer_up(vga_phys_to_log(ev.xbutton.x), vga_phys_to_log(ev.xbutton.y));
                    }
                    break;
                case 2 /* KeyPress */: {
                    unsigned long ks = 0;
                    if (g_x11.XLookupString) {
                        char kbuf[16];
                        g_x11.XLookupString(&ev.xkey, kbuf, (int)sizeof(kbuf), &ks, NULL);
                    }
                    if (!ks) ks = g_x11.XLookupKeysym(&ev, (ev.xkey.state & 1U) ? 1 : 0);
                    int ctrl = (ev.xkey.state & (1U << 2)) != 0;
                    handle_key_press((uint32_t)ks, ctrl);
                    break;
                }
                case 33 /* ClientMessage */:
                    if (ev.xclient.message_type == g_x11.wm_protocols && ev.xclient.format == 32 &&
                        (Atom)ev.xclient.data.l[0] == g_x11.wm_del) {
                        g_running = 0;
                    } else if (ev.xclient.message_type == g_x11.xdnd_enter && ev.xclient.data.l[0]) {
                        g_x11.xdnd_src = (XID)ev.xclient.data.l[0];
                        g_x11.xdnd_has_uri = 0;
                        if (ev.xclient.data.l[1] & 1L) {
                            Atom act_t = 0; int act_f = 0; unsigned long ni = 0, ba = 0; unsigned char *tdata = NULL;
                            if (g_x11.XGetWindowProperty(g_x11.dpy, g_x11.xdnd_src, g_x11.xdnd_type_list, 0, 128, 0,
                                                         4 /* XA_ATOM */, &act_t, &act_f, &ni, &ba, &tdata) == 0 && tdata) {
                                if (act_f == 32) {
                                    const Atom *atoms = (const Atom *)tdata;
                                    for (unsigned long i = 0; i < ni; ++i) {
                                        if (atoms[i] == g_x11.xdnd_uri) { g_x11.xdnd_has_uri = 1; break; }
                                    }
                                }
                                g_x11.XFree(tdata);
                            }
                        } else {
                            for (int i = 2; i <= 4; ++i) {
                                if ((Atom)ev.xclient.data.l[i] == g_x11.xdnd_uri) { g_x11.xdnd_has_uri = 1; break; }
                            }
                        }
                    } else if (ev.xclient.message_type == g_x11.xdnd_pos && ev.xclient.data.l[0]) {
                        g_x11.xdnd_src = (XID)ev.xclient.data.l[0];
                        int can_accept = g_x11.xdnd_has_uri && !(g_show_onboarding && !g_identity_confirmed) && !g_analyzing;
                        XEvent st; memset(&st, 0, sizeof(st));
                        st.xclient.type = 33; st.xclient.window = g_x11.xdnd_src;
                        st.xclient.message_type = g_x11.xdnd_status; st.xclient.format = 32;
                        st.xclient.data.l[0] = (long)g_x11.win; st.xclient.data.l[1] = can_accept ? 1 : 0;
                        st.xclient.data.l[4] = can_accept ? (long)ev.xclient.data.l[4] : 0;
                        g_x11.XSendEvent(g_x11.dpy, g_x11.xdnd_src, 0, 0, &st);
                    } else if (ev.xclient.message_type == g_x11.xdnd_drop && ev.xclient.data.l[0]) {
                        g_x11.xdnd_src = (XID)ev.xclient.data.l[0];
                        g_x11.XConvertSelection(g_x11.dpy, g_x11.xdnd_sel, g_x11.xdnd_uri, g_x11.xdnd_sel, g_x11.win, (unsigned long)ev.xclient.data.l[2]);
                    }
                    break;
                case 31 /* SelectionNotify */:
                    if (ev.xselection.selection == g_x11.xdnd_sel) {
                        int accepted = 0;
                        if (ev.xselection.property) {
                            Atom act_t = 0; int act_f = 0; unsigned long ni = 0, ba = 0; unsigned char *data = NULL;
                            if (g_x11.XGetWindowProperty(g_x11.dpy, g_x11.win, ev.xselection.property, 0, 4096, 1, 0, &act_t, &act_f, &ni, &ba, &data) == 0 && data) {
                                if (act_f == 8 && ni > 0) {
                                    size_t clen = (ni < 4095UL) ? (size_t)ni : 4095U;
                                    char *ubuf = (char *)malloc(clen + 1U);
                                    if (ubuf) {
                                        memcpy(ubuf, data, clen);
                                        ubuf[clen] = '\0';
                                        char dropped[1024] = "";
                                        if (!(g_show_onboarding && !g_identity_confirmed) && !g_analyzing && extract_dropped_filepath(ubuf, dropped, sizeof(dropped))) {
                                            if (g_show_fdlg) vga_plat_handle_fdlg_action(ACT_FDLG_CLOSE, 0);
                                            g_show_settings = 0; g_show_help = 0; g_show_onboarding = 0;
                                            vga_close_popovers();
                                            vga_launch_async_file_analysis(dropped);
                                            accepted = 1;
                                        }
                                        free(ubuf);
                                    }
                                }
                                g_x11.XFree(data);
                            }
                        }
                        if (g_x11.xdnd_src) {
                            XEvent fin; memset(&fin, 0, sizeof(fin));
                            fin.xclient.type = 33; fin.xclient.window = g_x11.xdnd_src;
                            fin.xclient.message_type = g_x11.xdnd_fin; fin.xclient.format = 32;
                            fin.xclient.data.l[0] = (long)g_x11.win; fin.xclient.data.l[1] = accepted ? 1 : 0;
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
                    Atom prop = ev.xselectionrequest.property ? ev.xselectionrequest.property : ev.xselectionrequest.target;
                    if (ev.xselectionrequest.selection == g_x11.clipboard && g_clip_text && prop) {
                        if (ev.xselectionrequest.target == g_x11.targets) {
                            Atom tlist[3] = {g_x11.targets, g_x11.utf8_str, 31 /* XA_STRING */};
                            g_x11.XChangeProperty(g_x11.dpy, ev.xselectionrequest.requestor, prop, 4 /* XA_ATOM */, 32, 0, (const unsigned char *)tlist, 3);
                            sn.xselection.property = prop;
                        } else if (ev.xselectionrequest.target == g_x11.utf8_str || ev.xselectionrequest.target == 31 /* XA_STRING */) {
                            g_x11.XChangeProperty(g_x11.dpy, ev.xselectionrequest.requestor, prop, ev.xselectionrequest.target, 8, 0, (const unsigned char *)g_clip_text, (int)strlen(g_clip_text));
                            sn.xselection.property = prop;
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
    if (g_x11.XFreeCursor) {
        if (g_x11.cur_arrow) g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_arrow);
        if (g_x11.cur_hand)  g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_hand);
        if (g_x11.cur_nwse)  g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_nwse);
        if (g_x11.cur_nesw)  g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_nesw);
        if (g_x11.cur_ns)    g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_ns);
        if (g_x11.cur_ew)    g_x11.XFreeCursor(g_x11.dpy, g_x11.cur_ew);
    }
    if (g_x11.gc) g_x11.XFreeGC(g_x11.dpy, g_x11.gc);
    g_x11.XDestroyWindow(g_x11.dpy, g_x11.win);
    g_x11.XCloseDisplay(g_x11.dpy);
    return 0;
}

static void write_ppm_snapshot(const char *dir, const char *name) {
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

#endif /* VGA_LINUX_X11_H */
