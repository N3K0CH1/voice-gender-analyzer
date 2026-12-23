#ifndef VGA_WIN_OS_GDI_H
#define VGA_WIN_OS_GDI_H

#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <math.h>
#include <ctype.h>
#include <windows_min.h>

/* -------------------------------------------------------------------------
   Minimal Freestanding CRT Glue
   ------------------------------------------------------------------------- */
int _fltused = 1;

void *MSABI memcpy(void *d, const void *s, size_t n) { return __imp_memcpy(d, s, n); }
void *MSABI memmove(void *d, const void *s, size_t n) { return __imp_memmove(d, s, n); }
void *MSABI memset(void *d, int c, size_t n) { return __imp_memset(d, c, n); }
int   MSABI memcmp(const void *a, const void *b, size_t n) { return __imp_memcmp(a, b, n); }

/* -------------------------------------------------------------------------
   Win32 Constants
   ------------------------------------------------------------------------- */
#ifndef MAX_PATH
#define MAX_PATH 260
#endif
#ifndef STD_OUTPUT_HANDLE
#define STD_OUTPUT_HANDLE ((uint32_t)-11)
#define STD_ERROR_HANDLE  ((uint32_t)-12)
#endif
#ifndef GENERIC_READ
#define GENERIC_READ          0x80000000U
#define GENERIC_WRITE         0x40000000U
#define FILE_SHARE_READ       0x00000001U
#define OPEN_EXISTING         3U
#define CREATE_ALWAYS         2U
#define FILE_ATTRIBUTE_NORMAL 0x00000080U
#endif
#ifndef OFN_FILEMUSTEXIST
#define OFN_OVERWRITEPROMPT   0x00000002U
#define OFN_NOCHANGEDIR       0x00000008U
#define OFN_PATHMUSTEXIST     0x00000800U
#define OFN_FILEMUSTEXIST     0x00001000U
#endif
#ifndef SW_SHOW
#define SW_SHOW 5
#endif
#ifndef SW_MAXIMIZE
#define SW_MAXIMIZE 3
#endif
#ifndef WM_CREATE
#define WM_CREATE      0x0001U
#define WM_DESTROY     0x0002U
#define WM_SIZE        0x0005U
#define WM_KILLFOCUS   0x0008U
#define WM_PAINT       0x000FU
#define WM_ERASEBKGND  0x0014U
#define WM_SETCURSOR   0x0020U
#define WM_KEYUP       0x0101U
#define WM_CHAR        0x0102U
#define WM_TIMER       0x0113U
#define WM_DROPFILES   0x0233U
#endif
#define WM_APP_ANALYSIS_DONE 0x8001U
#define WM_APP_PLAY_DONE     0x8002U
#ifndef DT_LEFT
#define DT_LEFT         0x00000000U
#define DT_CENTER       0x00000001U
#define DT_RIGHT        0x00000002U
#define DT_VCENTER      0x00000004U
#define DT_WORDBREAK    0x00000010U
#define DT_SINGLELINE   0x00000020U
#define DT_CALCRECT     0x00000400U
#define DT_NOPREFIX     0x00000800U
#define DT_END_ELLIPSIS 0x00008000U
#endif
#ifndef TRANSPARENT
#define TRANSPARENT 1
#endif
#ifndef SRCCOPY
#define SRCCOPY 0x00CC0020U
#endif
#ifndef CS_VREDRAW
#define CS_VREDRAW 0x0001U
#define CS_HREDRAW 0x0002U
#define CS_DBLCLKS 0x0008U
#endif
#ifndef IDC_ARROW
#define IDC_ARROW ((const char *)32512)
#define IDC_HAND  ((const char *)32649)
#endif
#ifndef VK_ESCAPE
#define VK_RETURN  0x0DU
#define VK_CONTROL 0x11U
#define VK_ESCAPE  0x1BU
#define VK_SPACE   0x20U
#endif
#ifndef WS_EX_APPWINDOW
#define WS_EX_APPWINDOW 0x00040000U
#endif
#ifndef CALLBACK_WINDOW
#define CALLBACK_WINDOW   0x00010000U
#define WAVE_FORMAT_PCM   1
#ifndef MM_WIM_DATA
#define MM_WIM_DATA       0x03C0U
#endif
#define WAVE_MAPPER       ((uint32_t)-1)
#define WHDR_DONE         0x00000001U
#endif
#ifndef INFINITE
#define INFINITE 0xFFFFFFFFU
#endif
#ifndef FW_NORMAL
#define FW_NORMAL          400
#define FW_SEMIBOLD        600
#define FW_BOLD            700
#define DEFAULT_CHARSET    1
#define OUT_DEFAULT_PRECIS 0
#define CLIP_DEFAULT_PRECIS 0
#define CLEARTYPE_QUALITY  5
#define DEFAULT_PITCH      0
#endif

/* -------------------------------------------------------------------------
   Helpers: Time, UTF-8 <-> UTF-16LE, Console & Wide File I/O
   ------------------------------------------------------------------------- */
static int64_t g_qpc_freq = 0;

static double win_now_ms(void) {
    if (g_qpc_freq == 0) __imp_QueryPerformanceFrequency(&g_qpc_freq);
    int64_t c = 0;
    __imp_QueryPerformanceCounter(&c);
    return (g_qpc_freq > 0) ? ((double)c * 1000.0 / (double)g_qpc_freq) : (double)__imp_GetTickCount();
}

static int win_utf8_to_utf16(const char *src, uint16_t *dst, int cap);

static void win_write_console_w_chunks(HANDLE h, const char *s, size_t len) {
    uint16_t wchunk[512];
    size_t off = 0;
    while (off < len) {
        size_t part = len - off;
        if (part > 380U) {
            part = 380U;
            while (part > 1U && (((unsigned char)s[off + part] & 0xC0U) == 0x80U)) part--;
        }
        char tmp[388];
        memcpy(tmp, s + off, part);
        tmp[part] = '\0';
        int wn = win_utf8_to_utf16(tmp, wchunk, 512);
        if (wn > 0) {
            uint32_t wr = 0;
            __imp_WriteConsoleW(h, wchunk, (uint32_t)wn, &wr, NULL);
        }
        off += part;
    }
}

static void win_write_handle(uint32_t std_id, const char *s, size_t len) {
    if (!s || len == 0) return;
    static int s_attached = 0;
    HANDLE h = __imp_GetStdHandle(std_id);
    if (!h || h == INVALID_HANDLE_VALUE) {
        if (!s_attached) {
            s_attached = 1;
            __imp_AttachConsole(0xFFFFFFFFU /* ATTACH_PARENT_PROCESS */);
        }
        h = __imp_GetStdHandle(std_id);
    }
    uint32_t cmode = 0;
    if (h && h != INVALID_HANDLE_VALUE && __imp_GetConsoleMode(h, &cmode)) {
        win_write_console_w_chunks(h, s, len);
        return;
    }
    if (h && h != INVALID_HANDLE_VALUE) {
        size_t off = 0;
        uint32_t wr = 0;
        uint32_t first_chunk = (len > 65536U) ? 65536U : (uint32_t)len;
        if (__imp_WriteFile(h, s, first_chunk, &wr, NULL) && wr > 0) {
            off = (size_t)wr;
            while (off < len) {
                uint32_t chunk = (len - off > 65536U) ? 65536U : (uint32_t)(len - off);
                wr = 0;
                if (!__imp_WriteFile(h, s + off, chunk, &wr, NULL) || wr == 0) break;
                off += (size_t)wr;
            }
            return;
        }
    }
    /* Fallback for GUI-subsystem apps inheriting an unattached/invalid console pseudo-handle */
    if (!s_attached) {
        s_attached = 1;
        __imp_AttachConsole(0xFFFFFFFFU /* ATTACH_PARENT_PROCESS */);
    }
    h = __imp_GetStdHandle(std_id);
    if (h && h != INVALID_HANDLE_VALUE && __imp_GetConsoleMode(h, &cmode)) {
        win_write_console_w_chunks(h, s, len);
        return;
    }
    static const uint16_t conout_w[] = {'C','O','N','O','U','T','$',0};
    HANDLE hc = __imp_CreateFileW(conout_w, GENERIC_WRITE, 3U /* FILE_SHARE_READ|WRITE */, NULL, OPEN_EXISTING, 0, NULL);
    if (hc && hc != INVALID_HANDLE_VALUE) {
        if (__imp_GetConsoleMode(hc, &cmode)) {
            win_write_console_w_chunks(hc, s, len);
        }
        __imp_CloseHandle(hc);
    }
}

static void win_write_console(const char *s, size_t len) {
    win_write_handle(STD_OUTPUT_HANDLE, s, len);
}

static void win_write_stderr(const char *s) {
    if (s && s[0]) win_write_handle(STD_ERROR_HANDLE, s, strlen(s));
}

static int win_utf8_to_utf16(const char *src, uint16_t *dst, int cap) {
    if (!dst || cap <= 0) return 0;
    if (!src) { dst[0] = 0; return 0; }
    const unsigned char *p = (const unsigned char *)src;
    int di = 0;
    while (*p && di < cap - 1) {
        uint32_t cp;
        if (p[0] < 0x80) {
            cp = p[0]; p += 1;
        } else if ((p[0] & 0xE0) == 0xC0 && p[0] >= 0xC2 && (p[1] & 0xC0) == 0x80) {
            cp = ((uint32_t)(p[0] & 0x1F) << 6) | (uint32_t)(p[1] & 0x3F);
            p += 2;
        } else if ((p[0] & 0xF0) == 0xE0 && (p[1] & 0xC0) == 0x80 && (p[2] & 0xC0) == 0x80) {
            cp = ((uint32_t)(p[0] & 0x0F) << 12) | ((uint32_t)(p[1] & 0x3F) << 6) | (uint32_t)(p[2] & 0x3F);
            if (cp < 0x800U || (cp >= 0xD800U && cp <= 0xDFFFU)) cp = 0xFFFDU;
            p += 3;
        } else if ((p[0] & 0xF8) == 0xF0 && p[0] <= 0xF4 && (p[1] & 0xC0) == 0x80 && (p[2] & 0xC0) == 0x80 && (p[3] & 0xC0) == 0x80) {
            cp = ((uint32_t)(p[0] & 0x07) << 18) | ((uint32_t)(p[1] & 0x3F) << 12) | ((uint32_t)(p[2] & 0x3F) << 6) | (uint32_t)(p[3] & 0x3F);
            if (cp < 0x10000U || cp > 0x10FFFFU) cp = 0xFFFDU;
            p += 4;
        } else {
            cp = 0xFFFDU; p += 1;
        }
        if (cp <= 0xFFFFU) {
            dst[di++] = (uint16_t)cp;
        } else if (di + 2 < cap) {
            cp -= 0x10000U;
            dst[di++] = (uint16_t)(0xD800U | (cp >> 10));
            dst[di++] = (uint16_t)(0xDC00U | (cp & 0x3FFU));
        } else {
            break;
        }
    }
    dst[di] = 0;
    return di;
}

static uint16_t *win_utf8_to_utf16_alloc(const char *src) {
    if (!src) return NULL;
    int cap = (int)strlen(src) + 4;
    uint16_t *w = (uint16_t *)malloc((size_t)cap * sizeof(uint16_t));
    if (!w) return NULL;
    win_utf8_to_utf16(src, w, cap);
    return w;
}

static int win_utf16_to_utf8(const uint16_t *src, char *dst, size_t cap) {
    if (!dst || cap == 0) return 0;
    if (!src) { dst[0] = '\0'; return 0; }
    size_t di = 0, si = 0;
    while (src[si] != 0 && di + 1 < cap) {
        uint32_t cp = src[si++];
        if (cp >= 0xD800U && cp <= 0xDBFFU && src[si] >= 0xDC00U && src[si] <= 0xDFFFU) {
            cp = 0x10000U + (((cp - 0xD800U) << 10) | ((uint32_t)src[si++] - 0xDC00U));
        } else if (cp >= 0xD800U && cp <= 0xDFFFU) {
            cp = 0xFFFDU;
        }
        if (cp < 0x80U) {
            dst[di++] = (char)cp;
        } else if (cp < 0x800U) {
            if (di + 2 >= cap) break;
            dst[di++] = (char)(0xC0U | (cp >> 6));
            dst[di++] = (char)(0x80U | (cp & 0x3FU));
        } else if (cp < 0x10000U) {
            if (di + 3 >= cap) break;
            dst[di++] = (char)(0xE0U | (cp >> 12));
            dst[di++] = (char)(0x80U | ((cp >> 6) & 0x3FU));
            dst[di++] = (char)(0x80U | (cp & 0x3FU));
        } else {
            if (di + 4 >= cap) break;
            dst[di++] = (char)(0xF0U | (cp >> 18));
            dst[di++] = (char)(0x80U | ((cp >> 12) & 0x3FU));
            dst[di++] = (char)(0x80U | ((cp >> 6) & 0x3FU));
            dst[di++] = (char)(0x80U | (cp & 0x3FU));
        }
    }
    dst[di] = '\0';
    return (int)di;
}

static char *win_utf16_to_utf8_alloc(const uint16_t *src) {
    if (!src) return NULL;
    size_t wlen = 0;
    while (src[wlen] != 0) wlen++;
    size_t cap = wlen * 3U + 4U;
    char *out = (char *)malloc(cap);
    if (!out) return NULL;
    win_utf16_to_utf8(src, out, cap);
    return out;
}

static uint8_t *win_read_file_alloc(const char *path, size_t *out_sz) {
    *out_sz = 0;
    if (!path || !path[0]) return NULL;
    uint16_t *wpath = win_utf8_to_utf16_alloc(path);
    if (!wpath) return NULL;
    HANDLE hf = __imp_CreateFileW(wpath, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE,
                                  NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN, NULL);
    free(wpath);
    if (hf == INVALID_HANDLE_VALUE) return NULL;
    int64_t fsz = 0;
    if (!__imp_GetFileSizeEx(hf, &fsz) || fsz <= 0 || fsz > 512LL * 1024LL * 1024LL) {
        __imp_CloseHandle(hf);
        return NULL;
    }
    size_t cap = (size_t)fsz;
    uint8_t *buf = (uint8_t *)malloc(cap);
    if (!buf) { __imp_CloseHandle(hf); return NULL; }
    size_t off = 0;
    int read_ok = 1;
    while (off < cap) {
        uint32_t want = (cap - off > 4U * 1024U * 1024U) ? (4U * 1024U * 1024U) : (uint32_t)(cap - off);
        uint32_t got = 0;
        if (!__imp_ReadFile(hf, buf + off, want, &got, NULL)) { read_ok = 0; break; }
        if (got == 0) break;
        off += (size_t)got;
    }
    __imp_CloseHandle(hf);
    if (!read_ok || off != cap) { free(buf); return NULL; }
    *out_sz = off;
    return buf;
}

static int win_write_file_bytes(const char *path, const void *data, size_t len) {
    if (!path || !path[0] || (!data && len > 0)) return 0;
    uint16_t *wpath = win_utf8_to_utf16_alloc(path);
    if (!wpath) return 0;
    HANDLE hf = __imp_CreateFileW(wpath, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS,
                                  FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN, NULL);
    free(wpath);
    if (hf == INVALID_HANDLE_VALUE) return 0;
    const uint8_t *p = (const uint8_t *)data;
    size_t off = 0;
    while (off < len) {
        uint32_t chunk = (len - off > 4U * 1024U * 1024U) ? (4U * 1024U * 1024U) : (uint32_t)(len - off);
        uint32_t wr = 0;
        if (!__imp_WriteFile(hf, p + off, chunk, &wr, NULL) || wr == 0) {
            __imp_CloseHandle(hf);
            return 0;
        }
        off += (size_t)wr;
    }
    __imp_CloseHandle(hf);
    return 1;
}

typedef HDC   VgaCtx;
typedef HFONT VgaFont;

static CRITICAL_SECTION g_cs;
#define VGA_LOCK()   __imp_EnterCriticalSection(&g_cs)
#define VGA_UNLOCK() __imp_LeaveCriticalSection(&g_cs)

static inline double vga_now_ms(void) { return win_now_ms(); }

static HWND         g_hwnd           = NULL;
static HANDLE       g_play_thread    = NULL;
static HANDLE       g_analyze_thread = NULL;
static volatile int g_shutting_down  = 0;

static uint32_t g_in_dev_ids[16];
static uint32_t g_out_dev_ids[16];

static HFONT g_fnt_title = NULL, g_fnt_hero = NULL, g_fnt_big = NULL, g_fnt_h2 = NULL,
             g_fnt_prompt = NULL, g_fnt_bold = NULL, g_fnt_body = NULL, g_fnt_small = NULL;
static double g_win_font_scale = 0.0;
static char   g_win_font_lang[8] = "";

/* 32-Bit DIB Backbuffer State */
static HDC     g_mem_dc      = NULL;
static HBITMAP g_mem_bmp     = NULL;
static HBITMAP g_old_mem_bmp = NULL;
static int     g_gdi_dirty   = 0;

#include "vga_desktop_state.h"

static void win_capture_local_datetime(char *date_out, size_t dcap, char *stamp_out, size_t scap) {
    SYSTEMTIME st;
    memset(&st, 0, sizeof(st));
    __imp_GetLocalTime(&st);
    if (date_out && dcap) {
        snprintf(date_out, dcap, "%04u-%02u-%02u %02u:%02u:%02u",
                 st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond);
    }
    if (stamp_out && scap) {
        snprintf(stamp_out, scap, "%04u%02u%02u_%02u%02u%02u",
                 st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond);
    }
}

static void get_win_cfg_path(char *out, size_t cap) {
    static const uint16_t k_appdata_w[8] = {'A', 'P', 'P', 'D', 'A', 'T', 'A', 0};
    uint16_t *wval = (uint16_t *)calloc(1024, sizeof(uint16_t));
    if (wval) {
        uint32_t n = __imp_GetEnvironmentVariableW(k_appdata_w, wval, 1024);
        if (n > 0 && n < 1020) {
            char *u8 = win_utf16_to_utf8_alloc(wval);
            if (u8 && u8[0]) {
                snprintf(out, cap, "%s\\VoiceGenderAnalyzer.ini", u8);
                free(u8);
                free(wval);
                return;
            }
            free(u8);
        }
        free(wval);
    }
    snprintf(out, cap, "VoiceGenderAnalyzer.ini");
}

static const char *win_ui_font_face(const char *lang) {
    if (lang && strcmp(lang, "ja") == 0) return "Yu Gothic UI";
    if (lang && strcmp(lang, "zh") == 0) return "Microsoft YaHei UI";
    if (lang && strcmp(lang, "ko") == 0) return "Malgun Gothic";
    return "Segoe UI";
}

static void destroy_fonts(void) {
    HFONT *fptrs[8] = {
        &g_fnt_hero, &g_fnt_big, &g_fnt_prompt, &g_fnt_h2,
        &g_fnt_title, &g_fnt_bold, &g_fnt_body, &g_fnt_small
    };
    for (int i = 0; i < 8; ++i) {
        if (*fptrs[i]) {
            __imp_DeleteObject(*fptrs[i]);
            *fptrs[i] = NULL;
        }
    }
    g_win_font_scale = 0.0;
    g_win_font_lang[0] = '\0';
}

static void init_fonts_for_scale(double sc) {
    if (sc <= 0.1) sc = 1.0;
    if (g_fnt_body && fabs(sc - g_win_font_scale) <= 0.001 && strcmp(g_lang, g_win_font_lang) == 0) return;
    destroy_fonts();
    const char *ui_face = win_ui_font_face(g_lang);
    static const struct { int px, wt; } fspec[8] = {
        {34, FW_BOLD},
        {24, FW_BOLD},
        {21, FW_SEMIBOLD},
        {17, FW_BOLD},
        {14, FW_BOLD},
        {13, FW_SEMIBOLD},
        {13, FW_NORMAL},
        {11, FW_SEMIBOLD}
    };
    HFONT *fptrs[8] = {
        &g_fnt_hero, &g_fnt_big, &g_fnt_prompt, &g_fnt_h2,
        &g_fnt_title, &g_fnt_bold, &g_fnt_body, &g_fnt_small
    };
    for (int i = 0; i < 8; ++i) {
        int hpx = (int)floor((double)fspec[i].px * sc + 0.5);
        if (hpx < 8) hpx = 8;
        *fptrs[i] = __imp_CreateFontA(-hpx, 0, 0, 0, fspec[i].wt, 0, 0, 0, DEFAULT_CHARSET,
                                      OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
                                      DEFAULT_PITCH, ui_face);
    }
    g_win_font_scale = sc;
    snprintf(g_win_font_lang, sizeof(g_win_font_lang), "%s", g_lang);
}

static void init_fonts(void) {
    init_fonts_for_scale((g_draw_scale > 0.5) ? g_draw_scale : 1.0);
}

#include "vga_canvas.h"

static inline void ensure_px_ready(void) {
    if (g_gdi_dirty) {
        __imp_GdiFlush();
        g_gdi_dirty = 0;
    }
}

static inline int vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1) {
    double s = vga_sc();
    int sv = __imp_SaveDC(ctx);
    __imp_IntersectClipRect(ctx, (int)floor((double)x0 * s), (int)floor((double)y0 * s),
                            (int)ceil((double)x1 * s), (int)ceil((double)y1 * s));
    set_sw_clip(x0, y0, x1, y1);
    return sv;
}

static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1) {
    __imp_RestoreDC(ctx, tok);
    set_sw_clip(rx0, ry0, rx1, ry1);
}

static void gdi_text_w(HDC hdc, int x, int y, const char *utf8, HFONT fnt, uint32_t col) {
    double s = vga_sc();
    ensure_scratch();
    int wlen = win_utf8_to_utf16(utf8, g_sc->wbuf, 4096);
    HGDIOBJ old_f = __imp_SelectObject(hdc, fnt);
    __imp_SetTextColor(hdc, col);
    __imp_TextOutW(hdc, (int)floor((double)x * s + 0.5), (int)floor((double)y * s + 0.5), g_sc->wbuf, wlen);
    __imp_SelectObject(hdc, old_f);
    g_gdi_dirty = 1;
}

static int gdi_draw_rect_w(HDC hdc, int x, int y, int w, int h, const char *utf8, HFONT fnt, uint32_t col, uint32_t flags) {
    if (!utf8) return 0;
    double s = vga_sc();
    RECT rc = {
        (int)floor((double)x * s + 0.5),
        (int)floor((double)y * s + 0.5),
        (int)ceil((double)(x + w) * s),
        (int)ceil((double)(y + h) * s)
    };
    if (rc.right <= rc.left) rc.right = rc.left + 1;
    if (rc.bottom <= rc.top) rc.bottom = rc.top + 1;
    size_t slen = strlen(utf8);
    uint16_t *dyn = NULL;
    const uint16_t *wptr = NULL;
    int wlen = 0;
    if (slen < 3900) {
        ensure_scratch();
        wlen = win_utf8_to_utf16(utf8, g_sc->wbuf, 4096);
        wptr = g_sc->wbuf;
    } else {
        int cap = (int)slen + 16;
        dyn = (uint16_t *)malloc((size_t)cap * sizeof(uint16_t));
        if (!dyn) return 0;
        wlen = win_utf8_to_utf16(utf8, dyn, cap);
        wptr = dyn;
    }
    HGDIOBJ old_f = __imp_SelectObject(hdc, fnt);
    __imp_SetTextColor(hdc, col);
    uint32_t dflags = flags | DT_NOPREFIX;
    if ((flags & DT_VCENTER) && !(flags & DT_SINGLELINE)) {
        RECT crc = {0, 0, rc.right - rc.left, 0};
        uint32_t cflags = (flags & ~(DT_VCENTER | DT_END_ELLIPSIS)) | DT_CALCRECT | DT_NOPREFIX;
        __imp_DrawTextW(hdc, wptr, wlen, &crc, cflags);
        int ch = crc.bottom - crc.top;
        int ah = rc.bottom - rc.top;
        if (ch < ah) rc.top += (ah - ch) / 2;
        dflags &= ~DT_VCENTER;
    }
    int res = __imp_DrawTextW(hdc, wptr, wlen, &rc, dflags);
    __imp_SelectObject(hdc, old_f);
    free(dyn);
    g_gdi_dirty = 1;
    return (int)ceil((double)res / s);
}

static int gdi_measure_text_w(HDC hdc, const char *utf8, HFONT fnt) {
    if (!utf8 || !utf8[0]) return 0;
    double s = vga_sc();
    ensure_scratch();
    int wlen = win_utf8_to_utf16(utf8, g_sc->wbuf, 4096);
    RECT rc = {0, 0, 0, 0};
    HGDIOBJ old_f = __imp_SelectObject(hdc, fnt);
    __imp_DrawTextW(hdc, g_sc->wbuf, wlen, &rc, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
    __imp_SelectObject(hdc, old_f);
    return (int)ceil((double)rc.right / s);
}

static int gdi_measure_wrapped_h(HDC hdc, const char *utf8, int w, HFONT fnt) {
    if (!utf8 || !utf8[0] || w <= 4) return 0;
    double s = vga_sc();
    int sw = (int)floor((double)w * s + 0.5); if (sw < 1) sw = 1;
    size_t slen = strlen(utf8);
    if (slen < 3900) {
        ensure_scratch();
        int wlen = win_utf8_to_utf16(utf8, g_sc->wbuf, 4096);
        RECT rc = {0, 0, sw, 0};
        HGDIOBJ old_f = __imp_SelectObject(hdc, fnt);
        __imp_DrawTextW(hdc, g_sc->wbuf, wlen, &rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        __imp_SelectObject(hdc, old_f);
        return (int)ceil((double)rc.bottom / s);
    }
    int cap = (int)slen + 16;
    uint16_t *dyn = (uint16_t *)malloc((size_t)cap * sizeof(uint16_t));
    if (!dyn) return 100;
    int wlen = win_utf8_to_utf16(utf8, dyn, cap);
    RECT rc = {0, 0, sw, 0};
    HGDIOBJ old_f = __imp_SelectObject(hdc, fnt);
    __imp_DrawTextW(hdc, dyn, wlen, &rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
    __imp_SelectObject(hdc, old_f);
    free(dyn);
    return (int)ceil((double)rc.bottom / s);
}

#endif /* VGA_WIN_OS_GDI_H */
