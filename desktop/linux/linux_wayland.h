#ifndef VGA_LINUX_WAYLAND_H
#define VGA_LINUX_WAYLAND_H

#include "linux_x11.h"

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
    uint32_t last_serial;
    int configured, pending_w, pending_h;
    int mx, my, ctrl_down, shift_down;
    double last_hdr_click_ms;

    void *bufs[2];
    uint32_t *shm_px[2];
    size_t shm_sz[2];
    int buf_busy[2], buf_w, buf_h;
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
    int idx = (int)(intptr_t)d;
    if (idx >= 0 && idx < 2) {
        if (g_wl.bufs[idx] == buf) g_wl.buf_busy[idx] = 0;
        else if (buf) g_wl.wl_proxy_destroy(buf);
    } else if (buf) {
        g_wl.wl_proxy_destroy(buf);
    }
}
static const void *wl_buf_cbs[1] = {(const void *)wl_on_buf_release};

static void wl_on_ptr_enter(void *d, void *p, uint32_t ser, void *s, int32_t sx, int32_t sy) {
    (void)d; (void)p; (void)s;
    g_wl.last_serial = ser;
    g_wl.mx = sx >> 8; g_wl.my = sy >> 8;
    int lmx = vga_phys_to_log(g_wl.mx), lmy = vga_phys_to_log(g_wl.my);
    g_mouse_x = lmx; g_mouse_y = lmy;
    g_hover_idx = find_hit_at(lmx, lmy);
    g_need_redraw = 1;
}
static void wl_on_ptr_leave(void *d, void *p, uint32_t ser, void *s) {
    (void)d; (void)p; (void)ser; (void)s;
    vga_on_pointer_leave();
}
static void wl_on_ptr_motion(void *d, void *p, uint32_t t, int32_t sx, int32_t sy) {
    (void)d; (void)p; (void)t;
    g_wl.mx = sx >> 8; g_wl.my = sy >> 8;
    vga_on_pointer_move(vga_phys_to_log(g_wl.mx), vga_phys_to_log(g_wl.my));
}
static void wl_on_ptr_button(void *d, void *p, uint32_t ser, uint32_t t, uint32_t btn, uint32_t st) {
    (void)d; (void)p; (void)t;
    g_wl.last_serial = ser;
    if (btn != 272 /* BTN_LEFT */) return;
    int lmx = vga_phys_to_log(g_wl.mx), lmy = vga_phys_to_log(g_wl.my);
    if (st == 1) {
        int z = vga_hit_resize_zone(g_wl.mx, g_wl.my);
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
        vga_on_pointer_down(lmx, lmy, hidx);
    } else {
        vga_on_pointer_up(lmx, lmy);
    }
}
static void wl_on_ptr_axis(void *d, void *p, uint32_t t, uint32_t axis, int32_t val) {
    (void)d; (void)p; (void)t;
    if (axis == 0) vga_handle_scroll_notches((double)val / 2560.0);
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
    else if (key == 53 /* KEY_SLASH */ && g_wl.shift_down && !g_wl.ctrl_down) handle_key_press('?', 0);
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
    g_wl.shift_down = (dep & 1U) != 0;
    g_wl.ctrl_down  = (dep & 4U) != 0;
}
static void wl_on_kbd_leave(void *d, void *k, uint32_t ser, void *s) {
    (void)d; (void)k; (void)ser; (void)s;
    g_wl.ctrl_down = 0;
    g_wl.shift_down = 0;
}
static const void *wl_kbd_cbs[6] = {
    (const void *)wl_noop_v, (const void *)wl_noop_v, (const void *)wl_on_kbd_leave,
    (const void *)wl_on_kbd_key, (const void *)wl_on_kbd_mods, (const void *)wl_noop_v
};

static void wl_on_seat_caps(void *d, void *seat, uint32_t caps) {
    (void)d;
    if ((caps & 1U) && !g_wl.pointer) {
        g_wl.pointer = g_wl.wl_proxy_marshal_constructor(seat, 0, g_wl.i_pointer, NULL);
        if (g_wl.pointer) g_wl.wl_proxy_add_listener(g_wl.pointer, (void (**)(void))wl_ptr_cbs, NULL);
    } else if (!(caps & 1U) && g_wl.pointer) {
        g_wl.wl_proxy_destroy(g_wl.pointer);
        g_wl.pointer = NULL;
    }
    if ((caps & 2U) && !g_wl.keyboard) {
        g_wl.keyboard = g_wl.wl_proxy_marshal_constructor(seat, 1, g_wl.i_keyboard, NULL);
        if (g_wl.keyboard) g_wl.wl_proxy_add_listener(g_wl.keyboard, (void (**)(void))wl_kbd_cbs, NULL);
    } else if (!(caps & 2U) && g_wl.keyboard) {
        g_wl.wl_proxy_destroy(g_wl.keyboard);
        g_wl.keyboard = NULL;
        g_wl.ctrl_down = 0;
        g_wl.shift_down = 0;
    }
}
static const void *wl_seat_cbs[2] = {(const void *)wl_on_seat_caps, (const void *)wl_noop_v};
static const void *wl_shm_cbs[1]  = {(const void *)wl_on_shm_fmt};
static const void *wl_xdg_wm_cbs[1] = {(const void *)wl_on_ping};

static void wl_on_top_cfg(void *d, void *top, int32_t w, int32_t h, WlArray *states) {
    (void)d; (void)top;
    int is_max = 0;
    if (states && states->data) {
        size_t n = states->size / sizeof(uint32_t);
        const uint32_t *st = (const uint32_t *)states->data;
        for (size_t i = 0; i < n; ++i) {
            if (st[i] == 1U /* XDG_TOPLEVEL_STATE_MAXIMIZED */) { is_max = 1; break; }
        }
    }
    g_is_maximized = is_max;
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
    if (g_wl.bufs[slot] && !g_wl.buf_busy[slot]) { g_wl.wl_proxy_destroy(g_wl.bufs[slot]); }
    g_wl.bufs[slot] = NULL;
    g_wl.buf_busy[slot] = 0;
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
    if (g_wl.buf_w == g_client_w && g_wl.buf_h == g_client_h && g_wl.buf_busy[0] && g_wl.buf_busy[1]) {
        g_need_redraw = 1;
        return;
    }
    g_need_redraw = 0;
    paint_frame_to_buf(g_client_w, g_client_h);
    if (!g_px || !g_mem_w || !g_mem_h) return;

    if (g_wl.buf_w != g_mem_w || g_wl.buf_h != g_mem_h) {
        if (!wl_alloc_shm_slot(0, g_mem_w, g_mem_h) || !wl_alloc_shm_slot(1, g_mem_w, g_mem_h)) return;
        g_wl.buf_w = g_mem_w; g_wl.buf_h = g_mem_h;
    }
    int slot = !g_wl.buf_busy[0] ? 0 : (!g_wl.buf_busy[1] ? 1 : -1);
    if (slot < 0 || !g_wl.bufs[slot] || !g_wl.shm_px[slot]) {
        g_need_redraw = 1;
        return;
    }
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
}
static void wl_close(void) { g_running = 0; }

static int run_wayland_gui(const char *initial_audio, int self_test, const char *dump_dir) {
    static const char *const libs[] = {"libwayland-client.so.0", "libwayland-client.so"};
    g_wl.h = try_dlopen_list(libs, 2);
    if (!g_wl.h) return -1;

    #define WSYM(s) *(void **)(&g_wl.s) = dlsym(g_wl.h, #s)
    WSYM(wl_display_connect); WSYM(wl_display_disconnect); WSYM(wl_display_get_fd);
    WSYM(wl_display_flush); WSYM(wl_display_roundtrip);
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
    if (!g_wl.reg) {
        g_wl.wl_display_disconnect(g_wl.dpy);
        g_wl.dpy = NULL;
        return -1;
    }
    g_wl.wl_proxy_add_listener(g_wl.reg, (void (**)(void))wl_reg_cbs, NULL);
    g_wl.wl_display_roundtrip(g_wl.dpy);
    if (!g_wl.comp || !g_wl.shm || !g_wl.xdg_base) {
        if (g_wl.reg) g_wl.wl_proxy_destroy(g_wl.reg);
        g_wl.wl_display_disconnect(g_wl.dpy);
        memset(&g_wl, 0, sizeof(g_wl));
        return -1;
    }
    g_wl.wl_display_roundtrip(g_wl.dpy);

    g_wops.win_minimize   = wl_minimize;
    g_wops.win_toggle_max = wl_toggle_max;
    g_wops.win_close      = wl_close;

    g_wl.surf = g_wl.wl_proxy_marshal_constructor(g_wl.comp, 0 /* create_surface */, g_wl.i_surface, NULL);
    g_wl.xdg_surf = g_wl.surf ? g_wl.wl_proxy_marshal_constructor(g_wl.xdg_base, 2 /* get_xdg_surface */, &xdg_surface_iface, NULL, g_wl.surf) : NULL;
    if (g_wl.xdg_surf) g_wl.wl_proxy_add_listener(g_wl.xdg_surf, (void (**)(void))wl_xs_cbs, NULL);
    g_wl.xdg_top = g_wl.xdg_surf ? g_wl.wl_proxy_marshal_constructor(g_wl.xdg_surf, 1 /* get_toplevel */, &xdg_toplevel_iface, NULL) : NULL;
    if (!g_wl.surf || !g_wl.xdg_surf || !g_wl.xdg_top) {
        if (g_wl.xdg_top)  g_wl.wl_proxy_destroy(g_wl.xdg_top);
        if (g_wl.xdg_surf) g_wl.wl_proxy_destroy(g_wl.xdg_surf);
        if (g_wl.surf)     g_wl.wl_proxy_destroy(g_wl.surf);
        if (g_wl.reg)      g_wl.wl_proxy_destroy(g_wl.reg);
        g_wl.wl_display_disconnect(g_wl.dpy);
        memset(&g_wl, 0, sizeof(g_wl));
        return -1;
    }
    g_wl.wl_proxy_add_listener(g_wl.xdg_top, (void (**)(void))wl_top_cbs, NULL);

    g_wl.wl_proxy_marshal(g_wl.xdg_top, 2 /* set_title */, "Voice Gender & Acoustic Analyzer");
    g_wl.wl_proxy_marshal(g_wl.xdg_top, 3 /* set_app_id */, "VoiceGenderAnalyzer");
    g_wl.wl_proxy_marshal(g_wl.xdg_top, 8 /* set_min_size */, 980, 660);
    g_wl.wl_proxy_marshal(g_wl.surf, 6 /* commit */);
    g_wl.wl_display_flush(g_wl.dpy);

    int wfd = g_wl.wl_display_get_fd(g_wl.dpy);
    double cfg_t0 = linux_now_ms();
    while (g_running && !g_wl.configured) {
        while (g_wl.wl_display_prepare_read(g_wl.dpy) != 0) {
            if (g_wl.wl_display_dispatch_pending(g_wl.dpy) < 0) { g_running = 0; break; }
        }
        if (!g_running || g_wl.configured) {
            g_wl.wl_display_cancel_read(g_wl.dpy);
            break;
        }
        g_wl.wl_display_flush(g_wl.dpy);
        struct pollfd cpfd = {wfd, POLLIN, 0};
        if (poll(&cpfd, 1, 250) > 0) {
            if (cpfd.revents & (POLLHUP | POLLERR | POLLNVAL)) {
                g_wl.wl_display_cancel_read(g_wl.dpy);
                g_running = 0;
                break;
            }
            if (cpfd.revents & POLLIN) {
                if (g_wl.wl_display_read_events(g_wl.dpy) == 0) g_wl.wl_display_dispatch_pending(g_wl.dpy);
                else { g_running = 0; break; }
            } else {
                g_wl.wl_display_cancel_read(g_wl.dpy);
            }
        } else {
            g_wl.wl_display_cancel_read(g_wl.dpy);
        }
        if (!g_wl.configured && (linux_now_ms() - cfg_t0) > 1500.0) {
            if (g_wl.xdg_top)  g_wl.wl_proxy_destroy(g_wl.xdg_top);
            if (g_wl.xdg_surf) g_wl.wl_proxy_destroy(g_wl.xdg_surf);
            if (g_wl.surf)     g_wl.wl_proxy_destroy(g_wl.surf);
            g_wl.wl_display_disconnect(g_wl.dpy);
            memset(&g_wl, 0, sizeof(g_wl));
            return -1;
        }
    }
    wl_present();

    if (initial_audio && initial_audio[0]) vga_launch_async_file_analysis(initial_audio);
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

    double last_a = linux_now_ms(), last_l = linux_now_ms();
    while (g_running) {
        while (g_wl.wl_display_prepare_read(g_wl.dpy) != 0) {
            if (g_wl.wl_display_dispatch_pending(g_wl.dpy) < 0) { g_running = 0; break; }
        }
        if (!g_running) break;
        g_wl.wl_display_flush(g_wl.dpy);

        struct pollfd pfd = {wfd, POLLIN, 0};
        if (poll(&pfd, 1, 16) > 0) {
            if (pfd.revents & (POLLHUP | POLLERR | POLLNVAL)) {
                g_wl.wl_display_cancel_read(g_wl.dpy);
                g_running = 0;
                break;
            }
            if (pfd.revents & POLLIN) {
                if (g_wl.wl_display_read_events(g_wl.dpy) == 0) g_wl.wl_display_dispatch_pending(g_wl.dpy);
                else { g_running = 0; break; }
            } else {
                g_wl.wl_display_cancel_read(g_wl.dpy);
            }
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
    if (g_wl.pointer)  g_wl.wl_proxy_destroy(g_wl.pointer);
    if (g_wl.keyboard) g_wl.wl_proxy_destroy(g_wl.keyboard);
    if (g_wl.xdg_top)  g_wl.wl_proxy_destroy(g_wl.xdg_top);
    if (g_wl.xdg_surf) g_wl.wl_proxy_destroy(g_wl.xdg_surf);
    if (g_wl.surf)     g_wl.wl_proxy_destroy(g_wl.surf);
    if (g_wl.xdg_base) g_wl.wl_proxy_destroy(g_wl.xdg_base);
    if (g_wl.seat)     g_wl.wl_proxy_destroy(g_wl.seat);
    if (g_wl.shm)      g_wl.wl_proxy_destroy(g_wl.shm);
    if (g_wl.comp)     g_wl.wl_proxy_destroy(g_wl.comp);
    if (g_wl.reg)      g_wl.wl_proxy_destroy(g_wl.reg);
    if (g_wl.dpy)      g_wl.wl_display_disconnect(g_wl.dpy);
    return 0;
}

#endif /* VGA_LINUX_WAYLAND_H */
