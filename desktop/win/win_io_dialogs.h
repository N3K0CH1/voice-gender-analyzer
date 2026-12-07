#ifndef VGA_WIN_IO_DIALOGS_H
#define VGA_WIN_IO_DIALOGS_H

#include "win_audio.h"

static void vga_launch_async_file_analysis(const char *path);
static uint8_t *vga_build_export_wav_mem(size_t *out_len);

static void open_audio_file_dialog(void) {
    char *path = (char *)calloc(1, 512);
    if (!path) return;
    OPENFILENAMEA *ofn = (OPENFILENAMEA *)calloc(1, sizeof(OPENFILENAMEA));
    if (!ofn) { free(path); return; }
    ofn->lStructSize = sizeof(*ofn);
    ofn->hwndOwner = g_hwnd;
    ofn->lpstrFilter = "Audio Files (*.wav;*.mp3;*.flac;*.ogg;*.oga)\0*.wav;*.mp3;*.flac;*.ogg;*.oga\0All Files (*.*)\0*.*\0";
    ofn->lpstrFile = path;
    ofn->nMaxFile = 512;
    ofn->lpstrTitle = vga_ui(vga_lang_idx(g_lang), U_OPEN_AUDIO);
    ofn->Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if (__imp_GetOpenFileNameA(ofn)) {
        vga_launch_async_file_analysis(path);
    }
    free(ofn);
    free(path);
}

static void export_report_dialog(int is_json) {
    int li = vga_lang_idx(g_lang);
    char st_copy[24] = "";
    VGA_LOCK();
    int has = g_has_result;
    char *out = NULL;
    if (has) {
        out = is_json
            ? vga_format_json(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, 0)
            : get_cached_or_format_markdown_locked();
        snprintf(st_copy, sizeof(st_copy), "%s", g_analysis_stamp[0] ? g_analysis_stamp : "latest");
    }
    VGA_UNLOCK();
    if (!has || !out) { free(out); return; }

    char *path = (char *)calloc(1, 512);
    OPENFILENAMEA *ofn = (OPENFILENAMEA *)calloc(1, sizeof(OPENFILENAMEA));
    if (!path || !ofn) { free(path); free(ofn); free(out); return; }
    snprintf(path, 512, is_json ? "voice_data_%s.json" : "voice_report_%s.md", st_copy);
    ofn->lStructSize = sizeof(*ofn);
    ofn->hwndOwner = g_hwnd;
    ofn->lpstrFilter = is_json ? "JSON Data (*.json)\0*.json\0" : "Markdown Text Report (*.md)\0*.md\0";
    ofn->lpstrDefExt = is_json ? "json" : "md";
    ofn->lpstrFile = path;
    ofn->nMaxFile = 512;
    ofn->Flags = OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;
    if (__imp_GetSaveFileNameA(ofn)) {
        int ok = win_write_file_bytes(path, out, strlen(out));
        set_win_toast_str(vga_ui(li, ok ? (is_json ? U_TOAST_SAVED_JSON : U_TOAST_SAVED_TXT) : U_TOAST_SAVE_ERR), !ok, 3200.0);
    }
    free(ofn);
    free(path);
    free(out);
}

static void export_audio_dialog(void) {
    int li = vga_lang_idx(g_lang);
    size_t wav_len = 0;
    uint8_t *wav = vga_build_export_wav_mem(&wav_len);
    if (!wav || wav_len == 0) { free(wav); return; }

    char *path = (char *)calloc(1, 512);
    OPENFILENAMEA *ofn = (OPENFILENAMEA *)calloc(1, sizeof(OPENFILENAMEA));
    if (!path || !ofn) { free(path); free(ofn); free(wav); return; }
    char ts[24] = "";
    VGA_LOCK();
    if (g_analysis_stamp[0]) snprintf(ts, sizeof(ts), "%s", g_analysis_stamp);
    VGA_UNLOCK();
    if (!ts[0]) win_capture_local_datetime(NULL, 0, ts, sizeof(ts));
    snprintf(path, 512, "voice_recording_%s.wav", ts);

    ofn->lStructSize = sizeof(*ofn);
    ofn->hwndOwner = g_hwnd;
    ofn->lpstrFilter = "WAV Audio Recording (*.wav)\0*.wav\0";
    ofn->lpstrDefExt = "wav";
    ofn->lpstrFile = path;
    ofn->nMaxFile = 512;
    ofn->Flags = OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;
    if (__imp_GetSaveFileNameA(ofn)) {
        int ok = win_write_file_bytes(path, wav, wav_len);
        set_win_toast_str(vga_ui(li, ok ? U_TOAST_SAVED_AUD : U_TOAST_SAVE_ERR), !ok, 3200.0);
    }
    free(ofn);
    free(path);
    free(wav);
}

static void export_image_dialog(HDC ref_dc) {
    int li = vga_lang_idx(g_lang);
    const int rw = 1400, rh = 1540;
    HDC rep_dc = __imp_CreateCompatibleDC(ref_dc);
    if (!rep_dc) return;

    BITMAPINFO bmi;
    memset(&bmi, 0, sizeof(bmi));
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = rw;
    bmi.bmiHeader.biHeight = -rh;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = 0;

    void *bits = NULL;
    HBITMAP rep_bmp = __imp_CreateDIBSection(ref_dc, &bmi, DIB_RGB_COLORS, &bits, NULL, 0);
    if (!rep_bmp || !bits) {
        if (rep_bmp) __imp_DeleteObject(rep_bmp);
        __imp_DeleteDC(rep_dc);
        return;
    }
    HGDIOBJ old_rep = __imp_SelectObject(rep_dc, rep_bmp);
    __imp_SetBkMode(rep_dc, TRANSPARENT);
    init_fonts();
    ensure_scratch();

    uint32_t *sv_px = g_px;
    int sv_w = g_mem_w, sv_h = g_mem_h, sv_hits = g_n_hits;
    int sv_mx = g_mouse_x, sv_my = g_mouse_y, sv_hov = g_hover_idx;
    double sv_at = g_anim_result_t, sv_ds = g_draw_scale;

    int rendered_ok = 0;
    char st_copy[24] = "";
    VGA_LOCK();
    if (g_has_result) {
        snprintf(st_copy, sizeof(st_copy), "%s", g_analysis_stamp[0] ? g_analysis_stamp : "latest");
        g_draw_scale = 1.0;
        init_fonts_for_scale(1.0);
        g_px = (uint32_t *)bits;
        g_mem_w = rw; g_mem_h = rh;
        g_mouse_x = -1; g_mouse_y = -1; g_hover_idx = -1; g_anim_result_t = 1.0;
        ThemePal pal = get_theme_pal();
        paint_report_image(rep_dc, rw, rh, &pal, li, g_analysis_date);
        __imp_GdiFlush();
        rendered_ok = 1;
        g_px = sv_px;
        g_mem_w = sv_w; g_mem_h = sv_h; g_n_hits = sv_hits;
        g_mouse_x = sv_mx; g_mouse_y = sv_my; g_hover_idx = sv_hov; g_anim_result_t = sv_at;
        g_draw_scale = sv_ds;
        init_fonts_for_scale(sv_ds);
        set_sw_clip_phys(0, 0, g_mem_w, g_mem_h);
    }
    VGA_UNLOCK();

    size_t png_len = 0;
    uint8_t *png = rendered_ok ? vga_encode_png_bgra_mem((const uint32_t *)bits, rw, rh, &png_len) : NULL;

    __imp_SelectObject(rep_dc, old_rep);
    __imp_DeleteObject(rep_bmp);
    __imp_DeleteDC(rep_dc);

    if (!png || png_len == 0) { free(png); return; }

    char *path = (char *)calloc(1, 512);
    OPENFILENAMEA *ofn = (OPENFILENAMEA *)calloc(1, sizeof(OPENFILENAMEA));
    if (!path || !ofn) { free(path); free(ofn); free(png); return; }
    snprintf(path, 512, "voice_report_%s.png", st_copy);

    ofn->lStructSize = sizeof(*ofn);
    ofn->hwndOwner = g_hwnd;
    ofn->lpstrFilter = "PNG Report Image (*.png)\0*.png\0";
    ofn->lpstrDefExt = "png";
    ofn->lpstrFile = path;
    ofn->nMaxFile = 512;
    ofn->Flags = OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;
    if (__imp_GetSaveFileNameA(ofn)) {
        int ok = win_write_file_bytes(path, png, png_len);
        set_win_toast_str(vga_ui(li, ok ? U_TOAST_SAVED_IMG : U_TOAST_SAVE_ERR), !ok, 3200.0);
    }
    free(ofn);
    free(path);
    free(png);
}

static void copy_report_to_clipboard(void) {
    VGA_LOCK();
    char *md = get_cached_or_format_markdown_locked();
    VGA_UNLOCK();
    if (!md) return;

    size_t ml = strlen(md) + 16;
    void *hmem = __imp_GlobalAlloc(GMEM_MOVEABLE, ml * sizeof(uint16_t));
    if (hmem) {
        uint16_t *wptr = (uint16_t *)__imp_GlobalLock(hmem);
        if (wptr) {
            win_utf8_to_utf16(md, wptr, (int)ml);
            __imp_GlobalUnlock(hmem);
            if (__imp_OpenClipboard(g_hwnd)) {
                __imp_EmptyClipboard();
                if (__imp_SetClipboardData(CF_UNICODETEXT, hmem)) {
                    hmem = NULL;
                    g_copied_until_ms = win_now_ms() + 1600.0;
                }
                __imp_CloseClipboard();
            }
        }
        if (hmem) __imp_GlobalFree(hmem);
    }
    free(md);
}

/* Platform Bridge Implementations for vga_desktop_ctrl.h */
static void save_win_settings(void);
static void load_win_settings(void);

static uint8_t    *vga_plat_read_file_alloc(const char *path, size_t *out_sz) { return win_read_file_alloc(path, out_sz); }
static const char *vga_plat_basename(const char *path) { return win_basename(path); }
static int         vga_plat_decode_fallback(const char *path, VgaAudioData *audio, char *err, int err_cap) {
    (void)path; (void)audio; (void)err; (void)err_cap;
    return 0;
}
static void        vga_plat_capture_datetime(char *d, size_t dc, char *s, size_t sc) { win_capture_local_datetime(d, dc, s, sc); }
static void        vga_plat_request_redraw(void) { if (g_hwnd) __imp_InvalidateRect(g_hwnd, NULL, 0); }
static void        vga_plat_set_toast(const char *msg, int is_err, double dur_ms) { set_win_toast_str(msg, is_err, dur_ms); }
static void        vga_plat_save_settings(void) { save_win_settings(); }
static void        vga_plat_enumerate_devices(void) { enumerate_winmm_devices(); }
static int         vga_plat_start_capture(int dev_idx) { return start_winmm_capture(dev_idx); }
static void        vga_plat_stop_capture(void) { stop_winmm_capture(); }
static void        vga_plat_start_playback_at(double start_sec) { start_audio_playback_at(start_sec); }
static void        vga_plat_stop_playback(void) { stop_audio_playback(); }
static void        vga_plat_open_file_dialog(void) { open_audio_file_dialog(); }
static void        vga_plat_export_audio_dialog(void) { export_audio_dialog(); }
static void        vga_plat_export_image_dialog(void) { export_image_dialog(g_mem_dc); }
static void        vga_plat_export_report_dialog(int is_json) { export_report_dialog(is_json); }
static void        vga_plat_copy_clipboard(void) { copy_report_to_clipboard(); }
static void        vga_plat_win_minimize(void) { if (g_hwnd) __imp_ShowWindow(g_hwnd, SW_MINIMIZE); }
static void        vga_plat_win_toggle_max(void) { if (g_hwnd) __imp_ShowWindow(g_hwnd, __imp_IsZoomed(g_hwnd) ? SW_RESTORE : SW_MAXIMIZE); }
static void        vga_plat_win_close(void) { if (g_hwnd) __imp_DestroyWindow(g_hwnd); }
static void        vga_plat_handle_fdlg_action(int act, int param) { (void)act; (void)param; }
static void        vga_plat_handle_fdlg_scroll(double dy_notches) { (void)dy_notches; }
static int         vga_plat_handle_fdlg_key(int vkey) { (void)vkey; return 0; }
static void        vga_plat_paint_extra_modal(VgaCtx ctx, int LW, int LH, const ThemePal *pal) { (void)ctx; (void)LW; (void)LH; (void)pal; }
static void        vga_plat_write_stdout(const char *s, size_t len) { win_write_console(s, len); }
static void        vga_plat_write_stderr(const char *s) { win_write_stderr(s); }

static int vga_execute_analyze_job(AnalyzeJob *job);
static uint32_t MSABI win_analyze_thread_entry(void *arg) {
    vga_execute_analyze_job((AnalyzeJob *)arg);
    return 0;
}

static void vga_plat_spawn_analyze_job(AnalyzeJob *job) {
    join_finished_win_analyze_thread(INFINITE);
    g_analyze_thread = __imp_CreateThread(NULL, 0, win_analyze_thread_entry, job, 0, NULL);
    if (!g_analyze_thread) vga_execute_analyze_job(job);
}

static void vga_plat_on_analysis_finished(int ok) {
    if (!g_shutting_down && g_hwnd) __imp_PostMessageA(g_hwnd, WM_APP_ANALYSIS_DONE, (WPARAM)ok, 0);
}

#include "vga_desktop_ctrl.h"

static void save_win_settings(void) {
    char path[MAX_PATH + 32], buf[320];
    get_win_cfg_path(path, sizeof(path));
    int n = vga_serialize_desktop_prefs(buf, sizeof(buf));
    if (n > 0) win_write_file_bytes(path, buf, (size_t)n);
}

static void load_win_settings(void) {
    char path[MAX_PATH + 32];
    get_win_cfg_path(path, sizeof(path));
    size_t sz = 0;
    uint8_t *raw = win_read_file_alloc(path, &sz);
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

#endif /* VGA_WIN_IO_DIALOGS_H */
