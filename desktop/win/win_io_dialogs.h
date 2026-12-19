#ifndef VGA_WIN_IO_DIALOGS_H
#define VGA_WIN_IO_DIALOGS_H

#include "win_audio.h"
#include "vga_ui_modals.h"

static void vga_set_toast(const char *msg, int is_err, double dur_ms);
static void vga_launch_async_file_analysis(const char *path);
static uint8_t *vga_build_export_wav_mem(size_t *out_len);
static int vga_render_report_card_locked(
    VgaCtx rep_ctx, uint32_t *rep_px, int rw, int rh,
    void (*prepare_fonts_fn)(double), char *stamp_out, size_t stamp_cap
);

typedef struct {
    OPENFILENAMEW ofn;
    uint16_t file_w[1024];
    uint16_t filter_w[256];
    uint16_t title_w[128];
    uint16_t defext_w[16];
} WinOfnScratch;

/* Converts a '|'-delimited filter spec into a double-NUL-terminated UTF-16LE OPENFILENAMEW filter */
static void win_build_ofn_filter_w(const char *pipe_spec, uint16_t *dst, int cap) {
    int n = win_utf8_to_utf16(pipe_spec, dst, cap - 1);
    for (int i = 0; i < n; ++i) {
        if (dst[i] == (uint16_t)'|') dst[i] = 0;
    }
    dst[n] = 0;
    if (n + 1 < cap) dst[n + 1] = 0;
}

static char *win_run_file_dialog_alloc(
    int is_save, const char *pipe_filter, const char *title_utf8,
    const char *def_name_utf8, const char *def_ext_utf8
) {
    WinOfnScratch *s = (WinOfnScratch *)calloc(1, sizeof(WinOfnScratch));
    if (!s) return NULL;
    win_build_ofn_filter_w(pipe_filter, s->filter_w, 256);
    if (def_name_utf8 && def_name_utf8[0]) win_utf8_to_utf16(def_name_utf8, s->file_w, 1024);
    if (title_utf8 && title_utf8[0])       win_utf8_to_utf16(title_utf8, s->title_w, 128);
    if (def_ext_utf8 && def_ext_utf8[0])   win_utf8_to_utf16(def_ext_utf8, s->defext_w, 16);

    s->ofn.lStructSize = sizeof(s->ofn);
    s->ofn.hwndOwner   = g_hwnd;
    s->ofn.lpstrFilter = s->filter_w;
    s->ofn.lpstrFile   = s->file_w;
    s->ofn.nMaxFile    = 1024;
    s->ofn.lpstrTitle  = s->title_w[0] ? s->title_w : NULL;
    s->ofn.lpstrDefExt = s->defext_w[0] ? s->defext_w : NULL;
    s->ofn.Flags       = is_save
        ? (OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR)
        : (OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR);

    BOOL ok = is_save ? __imp_GetSaveFileNameW(&s->ofn) : __imp_GetOpenFileNameW(&s->ofn);
    char *res = (ok && s->file_w[0]) ? win_utf16_to_utf8_alloc(s->file_w) : NULL;
    free(s);
    return res;
}

static void open_audio_file_dialog(void) {
    int li = vga_lang_idx(g_lang);
    char *path = win_run_file_dialog_alloc(
        0,
        "Audio Files (*.wav;*.mp3;*.flac;*.ogg;*.oga)|*.wav;*.mp3;*.flac;*.ogg;*.oga|All Files (*.*)|*.*|",
        vga_ui(li, U_OPEN_AUDIO),
        NULL,
        NULL
    );
    if (path) {
        vga_launch_async_file_analysis(path);
        free(path);
    }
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

    char def_name[96];
    snprintf(def_name, sizeof(def_name), is_json ? "voice_data_%s.json" : "voice_report_%s.md", st_copy);
    char *path = win_run_file_dialog_alloc(
        1,
        is_json ? "JSON Data (*.json)|*.json|" : "Markdown Text Report (*.md)|*.md|",
        vga_ui(li, is_json ? U_EXP_JSON_T : U_EXP_TXT_T),
        def_name,
        is_json ? "json" : "md"
    );
    if (path) {
        int ok = win_write_file_bytes(path, out, strlen(out));
        vga_set_toast(vga_ui(li, ok ? (is_json ? U_TOAST_SAVED_JSON : U_TOAST_SAVED_TXT) : U_TOAST_SAVE_ERR), !ok, 3200.0);
        free(path);
    }
    free(out);
}

static void export_audio_dialog(void) {
    int li = vga_lang_idx(g_lang);
    size_t wav_len = 0;
    uint8_t *wav = vga_build_export_wav_mem(&wav_len);
    if (!wav || wav_len == 0) { free(wav); return; }

    char ts[24] = "", def_name[96];
    VGA_LOCK();
    if (g_analysis_stamp[0]) snprintf(ts, sizeof(ts), "%s", g_analysis_stamp);
    VGA_UNLOCK();
    if (!ts[0]) win_capture_local_datetime(NULL, 0, ts, sizeof(ts));
    snprintf(def_name, sizeof(def_name), "voice_recording_%s.wav", ts);

    char *path = win_run_file_dialog_alloc(
        1,
        "WAV Audio Recording (*.wav)|*.wav|",
        vga_ui(li, U_EXP_AUDIO_T),
        def_name,
        "wav"
    );
    if (path) {
        int ok = win_write_file_bytes(path, wav, wav_len);
        vga_set_toast(vga_ui(li, ok ? U_TOAST_SAVED_AUD : U_TOAST_SAVE_ERR), !ok, 3200.0);
        free(path);
    }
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

    char st_copy[24] = "";
    VGA_LOCK();
    int sv_gd = g_gdi_dirty;
    g_gdi_dirty = 0;
    int rendered_ok = vga_render_report_card_locked(rep_dc, (uint32_t *)bits, rw, rh, init_fonts_for_scale, st_copy, sizeof(st_copy));
    g_gdi_dirty = sv_gd;
    VGA_UNLOCK();

    size_t png_len = 0;
    uint8_t *png = rendered_ok ? vga_encode_png_bgra_mem((const uint32_t *)bits, rw, rh, &png_len) : NULL;

    __imp_SelectObject(rep_dc, old_rep);
    __imp_DeleteObject(rep_bmp);
    __imp_DeleteDC(rep_dc);

    if (!png || png_len == 0) { free(png); return; }

    char def_name[96];
    snprintf(def_name, sizeof(def_name), "voice_report_%s.png", st_copy);
    char *path = win_run_file_dialog_alloc(
        1,
        "PNG Report Image (*.png)|*.png|",
        vga_ui(li, U_EXP_IMG_T),
        def_name,
        "png"
    );
    if (path) {
        int ok = win_write_file_bytes(path, png, png_len);
        vga_set_toast(vga_ui(li, ok ? U_TOAST_SAVED_IMG : U_TOAST_SAVE_ERR), !ok, 3200.0);
        free(path);
    }
    free(png);
}

static void copy_report_to_clipboard(void) {
    VGA_LOCK();
    char *md = get_cached_or_format_markdown_locked();
    VGA_UNLOCK();
    if (!md) return;

    size_t md_len = strlen(md);
    size_t nl_cnt = 0;
    for (size_t i = 0; i < md_len; ++i) {
        if (md[i] == '\n' && (i == 0 || md[i - 1] != '\r')) nl_cnt++;
    }
    size_t crlf_cap = md_len + nl_cnt + 1U;
    char *crlf = (char *)malloc(crlf_cap);
    const char *clip_src = md;
    if (crlf) {
        size_t o = 0;
        for (size_t i = 0; i < md_len; ++i) {
            if (md[i] == '\n' && (i == 0 || md[i - 1] != '\r')) crlf[o++] = '\r';
            crlf[o++] = md[i];
        }
        crlf[o] = '\0';
        clip_src = crlf;
    }
    size_t ml = strlen(clip_src) + 16;
    void *hmem = __imp_GlobalAlloc(GMEM_MOVEABLE, ml * sizeof(uint16_t));
    if (hmem) {
        uint16_t *wptr = (uint16_t *)__imp_GlobalLock(hmem);
        if (wptr) {
            win_utf8_to_utf16(clip_src, wptr, (int)ml);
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
    free(crlf);
    free(md);
}

/* Platform Bridge Implementations for vga_desktop_ctrl.h */
static void save_win_settings(void);
static void load_win_settings(void);

static uint8_t *vga_plat_read_file_alloc(const char *path, size_t *out_sz) { return win_read_file_alloc(path, out_sz); }
static int      vga_plat_decode_fallback(const char *path, VgaAudioData *audio, char *err, int err_cap) {
    (void)path; (void)audio; (void)err; (void)err_cap;
    return 0;
}
static void     vga_plat_capture_datetime(char *d, size_t dc, char *s, size_t sc) { win_capture_local_datetime(d, dc, s, sc); }
static void     vga_plat_request_redraw(void) { if (g_hwnd) __imp_InvalidateRect(g_hwnd, NULL, 0); }
static void     vga_plat_save_settings(void) { save_win_settings(); }
static void     vga_plat_enumerate_devices(void) { enumerate_winmm_devices(); }
static int      vga_plat_start_capture(int dev_idx) { return start_winmm_capture(dev_idx); }
static void     vga_plat_stop_capture(void) { stop_winmm_capture(); }
static void     vga_plat_start_playback_at(double start_sec) { start_audio_playback_at(start_sec); }
static void     vga_plat_stop_playback(void) { stop_audio_playback(); }
static void     vga_plat_open_file_dialog(void) { open_audio_file_dialog(); }
static void     vga_plat_export_audio_dialog(void) { export_audio_dialog(); }
static void     vga_plat_export_image_dialog(void) { export_image_dialog(g_mem_dc); }
static void     vga_plat_export_report_dialog(int is_json) { export_report_dialog(is_json); }
static void     vga_plat_copy_clipboard(void) { copy_report_to_clipboard(); }
static void     vga_plat_win_minimize(void) { if (g_hwnd) __imp_ShowWindow(g_hwnd, SW_MINIMIZE); }
static void     vga_plat_win_toggle_max(void) { if (g_hwnd) __imp_ShowWindow(g_hwnd, __imp_IsZoomed(g_hwnd) ? SW_RESTORE : SW_MAXIMIZE); }
static void     vga_plat_win_close(void) { if (g_hwnd) __imp_DestroyWindow(g_hwnd); }
static void     vga_plat_handle_fdlg_action(int act, int param) { (void)act; (void)param; }
static void     vga_plat_handle_fdlg_scroll(double dy_notches) { (void)dy_notches; }
static int      vga_plat_handle_fdlg_key(int vkey) { (void)vkey; return 0; }
static void     vga_plat_paint_extra_modal(VgaCtx ctx, int LW, int LH, const ThemePal *pal) { (void)ctx; (void)LW; (void)LH; (void)pal; }
static void     vga_plat_write_stdout(const char *s, size_t len) { win_write_console(s, len); }
static void     vga_plat_write_stderr(const char *s) { win_write_stderr(s); }

static void vga_plat_update_def_dev_labels(const char *def_lbl) {
    if (!def_lbl) return;
    if (g_in_dev_count > 0 && g_in_dev_ids[0] == WAVE_MAPPER) snprintf(g_in_dev_names[0], sizeof(g_in_dev_names[0]), "%s", def_lbl);
    if (g_out_dev_count > 0 && g_out_dev_ids[0] == WAVE_MAPPER) snprintf(g_out_dev_names[0], sizeof(g_out_dev_names[0]), "%s", def_lbl);
}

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
    char *path = (char *)calloc(1, 1088);
    if (!path) return;
    char buf[320];
    get_win_cfg_path(path, 1088);
    int n = vga_serialize_desktop_prefs(buf, sizeof(buf));
    if (n > 0) win_write_file_bytes(path, buf, (size_t)n);
    free(path);
}

static void load_win_settings(void) {
    char *path = (char *)calloc(1, 1088);
    if (!path) return;
    get_win_cfg_path(path, 1088);
    size_t sz = 0;
    uint8_t *raw = win_read_file_alloc(path, &sz);
    free(path);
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
