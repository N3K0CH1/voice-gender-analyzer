#ifndef VGA_LINUX_FDLG_H
#define VGA_LINUX_FDLG_H

#include "linux_audio.h"
#include "vga_ui_modals.h"

static void vga_set_toast(const char *msg, int is_err, double dur_ms);
static void vga_launch_async_file_analysis(const char *path);
static uint8_t *vga_build_export_wav_mem(size_t *out_len);
static int vga_render_report_card_locked(
    VgaCtx rep_ctx, uint32_t *rep_px, int rw, int rh,
    void (*prepare_fonts_fn)(double), char *stamp_out, size_t stamp_cap
);
static void vga_trigger_action(int act, int param);

static void copy_report_to_clipboard(void) {
    VGA_LOCK();
    char *md = get_cached_or_format_markdown_locked();
    VGA_UNLOCK();
    if (!md) return;

    free(g_clip_text);
    g_clip_text = md;

    /* Prefer wl-copy on Wayland sessions, xclip/xsel on X11, using double-fork to avoid zombies */
    const char *wl_disp = getenv("WAYLAND_DISPLAY");
    int is_wl = g_using_wayland || (wl_disp && wl_disp[0] != '\0');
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
    int tool_ok = 0;
    for (int t = 0; t < 3; ++t) {
        if (!find_in_path(tools[t][0], tool_path, sizeof(tool_path))) continue;
        int pfd[2];
        if (pipe(pfd) != 0) break;
        pid_t pid = fork();
        if (pid == 0) {
            signal(SIGPIPE, SIG_DFL);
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
            size_t len = strlen(md), off = 0;
            while (off < len) {
                ssize_t w = write(pfd[1], md + off, len - off);
                if (w < 0 && errno == EINTR) continue;
                if (w <= 0) break;
                off += (size_t)w;
            }
            close(pfd[1]);
            while (waitpid(pid, NULL, 0) < 0 && errno == EINTR) {}
            if (off == len) tool_ok = 1;
        } else {
            close(pfd[1]);
        }
        if (tool_ok) break;
    }
    if (tool_ok) {
        g_clip_owner_pending = 0;
        g_copied_until_ms = linux_now_ms() + 1600.0;
    } else if (!g_using_wayland) {
        /* Fallback to in-process X11 CLIPBOARD ownership when xclip/xsel is absent */
        g_clip_owner_pending = 1;
        g_copied_until_ms = linux_now_ms() + 1600.0;
    } else {
        g_clip_owner_pending = 0;
        g_copied_until_ms = 0.0;
        vga_set_toast("Install wl-copy or xclip to copy on Wayland.", 1, 3200.0);
    }
    request_redraw();
}

typedef struct {
    char name[256];
    int is_dir;
} FdlgEntry;

typedef struct {
    int save_mode;
    int save_fmt; /* 0 = md, 1 = json, 2 = wav, 3 = png */
    int audio_filter;
    char dir[512];
    char sel_name[256];
    char title[96];
    FdlgEntry *entries;
    int cap_entries;
    int n_entries;
    int sel_idx;
    int scroll_row;
    double scroll_accum;
    char confirm_overwrite[1024];
    uint8_t *pending_export;
    size_t pending_export_len;
    double last_click_ms;
    int last_click_idx;
} FdlgState;

static FdlgState g_fdlg;

static int is_audio_filename(const char *n) {
    static const char *const exts[] = {".wav", ".mp3", ".flac", ".ogg", ".oga", ".m4a", ".aac", ".opus", ".webm", ".mp4", ".mkv"};
    size_t nl = strlen(n);
    for (int i = 0; i < 11; ++i) {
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
    g_fdlg.last_click_idx = -1;
    g_fdlg.last_click_ms = 0.0;
    DIR *d = opendir(g_fdlg.dir);
    if (!d) return;
    struct dirent *de;
    while ((de = readdir(d)) != NULL) {
        if (de->d_name[0] == '.') continue;
        char full[1024];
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

        if (g_fdlg.n_entries >= g_fdlg.cap_entries) {
            if (g_fdlg.cap_entries >= 16384) break;
            int ncap = g_fdlg.cap_entries > 0 ? g_fdlg.cap_entries * 2 : 256;
            FdlgEntry *ne = (FdlgEntry *)realloc(g_fdlg.entries, (size_t)ncap * sizeof(FdlgEntry));
            if (!ne) break;
            g_fdlg.entries = ne;
            g_fdlg.cap_entries = ncap;
        }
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
    vga_set_toast(vga_ui(li, key), !ok, 3200.0);
}

static void open_builtin_fdlg(int save_mode, int save_fmt, void *export_buf, size_t export_len, const char *def_name) {
    free(g_fdlg.entries);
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
        char row_lbl[272];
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
        if (r < 0) {
            if (errno == EINTR) continue;
            break;
        }
        if (r == 0) break;
        pos += (size_t)r;
    }
    out_path[pos] = '\0';
    close(pfd[0]);
    while (pos > 0 && (out_path[pos - 1] == '\n' || out_path[pos - 1] == '\r')) out_path[--pos] = '\0';
    int st = 1;
    while (waitpid(pid, &st, 0) < 0 && errno == EINTR) {}
    if (!WIFEXITED(st)) return -1;
    int code = WEXITSTATUS(st);
    if (code == 0 && out_path[0]) return 1; /* selected */
    if (code == 1) return 0;                /* explicit user cancel */
    return -1;                              /* missing binary / display or tool error -> fallback */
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
        if (rc >= 0) {
            if (rc == 1 && save_mode && out_path[0]) {
                static const char *const exts[4] = {".md", ".json", ".wav", ".png"};
                const char *ext = exts[fi];
                size_t pl = strlen(out_path), el = strlen(ext);
                int has_ext = (pl > el);
                if (has_ext) {
                    const char *s = out_path + pl - el;
                    for (size_t k = 0; k < el; ++k) {
                        if (tolower((unsigned char)s[k]) != tolower((unsigned char)ext[k])) { has_ext = 0; break; }
                    }
                }
                if (!has_ext && pl + el + 1 < cap) {
                    memcpy(out_path + pl, ext, el + 1);
                    if (access(out_path, F_OK) == 0) {
                        /* Appending extension hit an existing file not confirmed by zenity/kdialog -> use built-in overwrite guard */
                        return -1;
                    }
                }
            }
            return rc;
        }
    }
    return -1; /* neither tool available -> open built-in modal */
}

static void open_audio_file_dialog(void) {
    char path[1024] = "";
    int rc = try_system_file_dialog(0, 0, NULL, path, sizeof(path));
    if (rc == 1 && path[0]) vga_launch_async_file_analysis(path);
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
    char st_copy[24] = "";
    snprintf(st_copy, sizeof(st_copy), "%s", g_analysis_stamp[0] ? g_analysis_stamp : "latest");
    VGA_UNLOCK();
    if (!has || !out) { free(out); return; }
    char def_name[96];
    snprintf(def_name, sizeof(def_name), is_json ? "voice_data_%s.json" : "voice_report_%s.md", st_copy);
    save_export_bytes_via_dialog(is_json ? 1 : 0, out, strlen(out), def_name);
}

static void export_audio_dialog(void) {
    size_t wav_len = 0;
    uint8_t *wav = vga_build_export_wav_mem(&wav_len);
    if (!wav || wav_len == 0) { free(wav); return; }
    char ts[24] = "", def_name[96];
    VGA_LOCK();
    if (g_analysis_stamp[0]) snprintf(ts, sizeof(ts), "%s", g_analysis_stamp);
    VGA_UNLOCK();
    if (!ts[0]) linux_capture_local_datetime(NULL, 0, ts, sizeof(ts));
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
    void *sv_surf = g_pc.surf, *sv_cr = g_pc.cr;
    int sv_cd = g_cairo_dirty;
    g_cairo_dirty = 0;

    void *rep_surf = NULL, *rep_cr = NULL;
    if (g_pc.ready) {
        rep_surf = g_pc.cairo_image_surface_create_for_data((unsigned char *)rep_px, 0, rw, rh, rw * 4);
        if (rep_surf) rep_cr = g_pc.cairo_create(rep_surf);
    }
    g_pc.surf = rep_surf;
    g_pc.cr = rep_cr;

    int rendered_ok = vga_render_report_card_locked(NULL, rep_px, rw, rh, ensure_pangocairo_fonts_for_scale, NULL, 0);

    if (rep_cr)   g_pc.cairo_destroy(rep_cr);
    if (rep_surf) g_pc.cairo_surface_destroy(rep_surf);
    g_pc.surf = sv_surf;
    g_pc.cr = sv_cr;
    g_cairo_dirty = sv_cd;
    VGA_UNLOCK();

    uint8_t *png = rendered_ok ? vga_encode_png_bgra_mem((const uint32_t *)rep_px, rw, rh, out_len) : NULL;
    free(rep_px);
    return png;
}

static void export_image_dialog(void) {
    size_t png_len = 0;
    uint8_t *png = export_image_to_png_mem(&png_len);
    if (!png || png_len == 0) { free(png); return; }
    char st_copy[24] = "", def_name[96];
    VGA_LOCK();
    snprintf(st_copy, sizeof(st_copy), "%s", g_analysis_stamp[0] ? g_analysis_stamp : "latest");
    VGA_UNLOCK();
    snprintf(def_name, sizeof(def_name), "voice_report_%s.png", st_copy);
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
    uint8_t *wav = vga_build_export_wav_mem(&wav_len);
    if (wav && wav_len > 0) {
        snprintf(p, sizeof(p), "%s/exported_audio.wav", dump_dir);
        linux_write_file_bytes(p, wav, wav_len);
    }
    free(wav);
}

/* Platform Bridge Implementations for vga_desktop_ctrl.h */
static void save_linux_settings(void);
static void load_linux_settings(void);

static uint8_t    *vga_plat_read_file_alloc(const char *path, size_t *out_sz) { return linux_read_file_alloc(path, out_sz); }
static int         vga_plat_decode_fallback(const char *path, VgaAudioData *audio, char *err, int err_cap) {
    return linux_decode_with_optional_ffmpeg(path, audio, err, err_cap);
}
static void        vga_plat_capture_datetime(char *d, size_t dc, char *s, size_t sc) { linux_capture_local_datetime(d, dc, s, sc); }
static void        vga_plat_request_redraw(void) { request_redraw(); }
static void        vga_plat_enumerate_devices(void) { enumerate_linux_audio_devices(); }
static int         vga_plat_start_capture(int dev_idx) { return start_linux_capture(dev_idx); }
static void        vga_plat_stop_capture(void) { stop_linux_capture(); }
static void        vga_plat_start_playback_at(double start_sec) { start_audio_playback_at(start_sec); }
static void        vga_plat_stop_playback(void) { stop_audio_playback(); }
static void        vga_plat_open_file_dialog(void) { open_audio_file_dialog(); }
static void        vga_plat_export_audio_dialog(void) { export_audio_dialog(); }
static void        vga_plat_export_image_dialog(void) { export_image_dialog(); }
static void        vga_plat_export_report_dialog(int is_json) { export_report_dialog(is_json); }
static void        vga_plat_copy_clipboard(void) { copy_report_to_clipboard(); }
static void        vga_plat_win_minimize(void) { if (g_wops.win_minimize) g_wops.win_minimize(); }
static void        vga_plat_win_toggle_max(void) { if (g_wops.win_toggle_max) g_wops.win_toggle_max(); }
static void        vga_plat_win_close(void) { if (g_wops.win_close) g_wops.win_close(); g_running = 0; }
static void        vga_plat_paint_extra_modal(VgaCtx ctx, int LW, int LH, const ThemePal *pal) { paint_fdlg_modal(ctx, LW, LH, pal); }
static void        vga_plat_write_stdout(const char *s, size_t len) { if (s && len > 0) (void)fwrite(s, 1, len, stdout); fflush(stdout); }
static void        vga_plat_write_stderr(const char *s) { if (s && s[0]) { (void)fwrite(s, 1, strlen(s), stderr); fflush(stderr); } }

static int vga_execute_analyze_job(AnalyzeJob *job);
static void *linux_analyze_thread_entry(void *arg) {
    vga_execute_analyze_job((AnalyzeJob *)arg);
    return NULL;
}

static void vga_plat_spawn_analyze_job(AnalyzeJob *job) {
    join_finished_analyze_thread();
    if (pthread_create(&g_analyze_thread, NULL, linux_analyze_thread_entry, job) == 0) {
        g_analyze_thread_ok = 1;
    } else {
        vga_execute_analyze_job(job);
    }
}

static void vga_plat_on_analysis_finished(int ok) {
    if (!ok) {
        char emsg[256] = "";
        VGA_LOCK();
        if (g_error_msg[0]) snprintf(emsg, sizeof(emsg), "%s", g_error_msg);
        VGA_UNLOCK();
        if (emsg[0]) vga_set_toast(emsg, 1, 4500.0);
    }
    request_redraw();
}

static void vga_plat_handle_fdlg_scroll(double dy_notches) {
    if (dy_notches == 0.0) return;
    g_fdlg.scroll_accum += dy_notches * 2.0;
    int delta = (int)g_fdlg.scroll_accum;
    if (delta == 0) return;
    g_fdlg.scroll_accum -= (double)delta;
    g_fdlg.scroll_row += delta;
    if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;
    request_redraw();
}

static int vga_plat_handle_fdlg_key(int vkey) {
    if (vkey == VKEY_ENTER) {
        vga_trigger_action(ACT_FDLG_CONFIRM, 0);
        return 1;
    }
    if (vkey == VKEY_UP || vkey == VKEY_DOWN || vkey == VKEY_PAGEUP || vkey == VKEY_PAGEDOWN) {
        if (vkey == VKEY_UP) g_fdlg.scroll_row -= 1;
        else if (vkey == VKEY_DOWN) g_fdlg.scroll_row += 1;
        else if (vkey == VKEY_PAGEUP) g_fdlg.scroll_row -= 6;
        else g_fdlg.scroll_row += 6;
        if (g_fdlg.scroll_row < 0) g_fdlg.scroll_row = 0;
        request_redraw();
        return 1;
    }
    return 0;
}

static void vga_plat_handle_fdlg_action(int act, int param) {
    switch (act) {
        case ACT_FDLG_CLOSE:
            g_fdlg.confirm_overwrite[0] = '\0';
            free(g_fdlg.pending_export); g_fdlg.pending_export = NULL; g_fdlg.pending_export_len = 0;
            g_show_fdlg = 0;
            break;
        case ACT_FDLG_UP: {
            char *sl_c = strrchr(g_fdlg.dir, '/');
            if (sl_c && sl_c != g_fdlg.dir) *sl_c = '\0';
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
                    g_fdlg.confirm_overwrite[0] = '\0';
                    snprintf(g_fdlg.sel_name, sizeof(g_fdlg.sel_name), "%.223s", g_fdlg.entries[param].name);
                    if (dbl) vga_trigger_action(ACT_FDLG_CONFIRM, 0);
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
                        if (access(full, F_OK) == 0 && strcmp(g_fdlg.confirm_overwrite, full) != 0) {
                            snprintf(g_fdlg.confirm_overwrite, sizeof(g_fdlg.confirm_overwrite), "%s", full);
                            char wmsg[256];
                            snprintf(wmsg, sizeof(wmsg), "File exists — press Save again to overwrite: %.160s", g_fdlg.sel_name);
                            vga_set_toast(wmsg, 1, 4000.0);
                            free(full);
                            break;
                        }
                        g_fdlg.confirm_overwrite[0] = '\0';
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
                        vga_launch_async_file_analysis(full);
                    }
                    free(full);
                }
            }
            break;
        default:
            break;
    }
}

static void vga_plat_save_settings(void) { save_linux_settings(); }

static void vga_plat_update_def_dev_labels(const char *def_lbl) {
    if (!def_lbl) return;
    if (g_in_dev_count > 0 && !g_in_dev_ids[0][0]) snprintf(g_in_dev_names[0], sizeof(g_in_dev_names[0]), "%s", def_lbl);
    if (g_out_dev_count > 0 && !g_out_dev_ids[0][0]) snprintf(g_out_dev_names[0], sizeof(g_out_dev_names[0]), "%s", def_lbl);
}

#include "vga_desktop_ctrl.h"

static void save_linux_settings(void) {
    char p[512], buf[320];
    get_settings_path(p, sizeof(p));
    if (!p[0]) return;
    int n = vga_serialize_desktop_prefs(buf, sizeof(buf));
    if (n > 0) linux_write_file_bytes_nofollow(p, buf, (size_t)n);
}

static void load_linux_settings(void) {
    char p[512];
    get_settings_path(p, sizeof(p));
    if (!p[0]) return;
    size_t sz = 0;
    uint8_t *raw = linux_read_file_alloc(p, &sz);
    if (!raw) return;
    if (sz > 1024) sz = 1024;
    char *txt = (char *)calloc(1, sz + 1);
    if (txt) {
        memcpy(txt, raw, sz);
        vga_parse_desktop_prefs(txt);
        free(txt);
    }
    free(raw);
}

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
    g_cairo_dirty = 0;
    vga_paint_desktop_scene(NULL, bw, bh, ensure_pangocairo_fonts_for_scale);
    ensure_px_ready();
}

static void tick_periodic(double *last_anim_ms, double *last_live_ms) {
    double now = linux_now_ms();
    if (now - *last_anim_ms >= 20.0) {
        *last_anim_ms = now;
        if (vga_tick_anim_20ms(now)) request_redraw();
    }
    if (now - *last_live_ms >= 100.0) {
        *last_live_ms = now;
        vga_tick_live_100ms();
    }
}

static int linux_keysym_to_vkey(uint32_t ks) {
    if (ks == 0xFF1BU) return VKEY_ESCAPE;
    if (ks == 0xFF0DU || ks == 0xFF8DU) return VKEY_ENTER;
    if (ks == 0x0020U) return VKEY_SPACE;
    if (ks == 0xFFBEU) return VKEY_F1;
    if (ks == 0xFF52U) return VKEY_UP;
    if (ks == 0xFF54U) return VKEY_DOWN;
    if (ks == 0xFF51U) return VKEY_LEFT;
    if (ks == 0xFF53U) return VKEY_RIGHT;
    if (ks == 0xFF55U) return VKEY_PAGEUP;
    if (ks == 0xFF56U) return VKEY_PAGEDOWN;
    if (ks == 0xFF50U) return VKEY_HOME;
    if (ks == 0xFF57U) return VKEY_END;
    if (ks == '+' || ks == '=' || ks == 0xFFABU) return VKEY_PLUS;
    if (ks == '-' || ks == '_' || ks == 0xFFADU) return VKEY_MINUS;
    if (ks == '0' || ks == 0xFFB0U) return VKEY_ZERO;
    if (ks == 'o' || ks == 'O') return VKEY_O;
    if (ks == 'l' || ks == 'L') return VKEY_L;
    if (ks == 'r' || ks == 'R') return VKEY_R;
    if (ks == 'e' || ks == 'E') return VKEY_E;
    if (ks == 'c' || ks == 'C') return VKEY_C;
    if (ks == '?') return VKEY_QUESTION;
    if (ks == '[') return VKEY_LBRACKET;
    if (ks == ']') return VKEY_RBRACKET;
    if (ks >= '1' && ks <= '5') return VKEY_DIGIT_1 + (int)(ks - '1');
    if (ks >= 0xFFB1U && ks <= 0xFFB5U) return VKEY_DIGIT_1 + (int)(ks - 0xFFB1U);
    return VKEY_NONE;
}

static inline void handle_key_press(uint32_t keysym, int ctrl_down) {
    int vk = linux_keysym_to_vkey(keysym);
    if (vk != VKEY_NONE) vga_handle_key(vk, ctrl_down);
}

#endif /* VGA_LINUX_FDLG_H */
