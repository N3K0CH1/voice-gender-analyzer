/* Voice Gender & Acoustic Analyzer — Native Frameless Windows x86_64 Desktop & CLI Entry Point
   Pure System32 DLL imports (KERNEL32, MSVCRT, USER32, GDI32, COMDLG32, SHELL32, WINMM). */

#include "win_io_dialogs.h"

#define TIMER_ANIM 1U
#define TIMER_LIVE 2U

static inline int win_phys_to_log(int v) {
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    return (int)floor((double)v / sc);
}

static inline int win_log_w(void) {
    double sc = vga_win_sc();
    int lw = (int)floor((double)g_client_w / sc + 0.5);
    return (lw > 320) ? lw : 320;
}

static void paint_frame(HDC dst_dc, int W, int H) {
    ensure_scratch();
    int bw = (W > 1) ? W : 1, bh = (H > 1) ? H : 1;
    if (!g_mem_dc || bw != g_mem_w || bh != g_mem_h || !g_px) {
        if (g_mem_dc && g_old_mem_bmp) {
            __imp_SelectObject(g_mem_dc, g_old_mem_bmp);
            g_old_mem_bmp = NULL;
        }
        if (g_mem_bmp) { __imp_DeleteObject(g_mem_bmp); g_mem_bmp = NULL; }
        if (g_mem_dc)  { __imp_DeleteDC(g_mem_dc); g_mem_dc = NULL; }
        g_mem_dc = __imp_CreateCompatibleDC(dst_dc);
        BITMAPINFO bmi;
        memset(&bmi, 0, sizeof(bmi));
        bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bmi.bmiHeader.biWidth = bw;
        bmi.bmiHeader.biHeight = -bh; /* top-down DIB */
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = 0;
        void *bits = NULL;
        g_mem_bmp = __imp_CreateDIBSection(dst_dc, &bmi, DIB_RGB_COLORS, &bits, NULL, 0);
        g_px = (uint32_t *)bits;
        if (g_mem_dc && g_mem_bmp) g_old_mem_bmp = (HBITMAP)__imp_SelectObject(g_mem_dc, g_mem_bmp);
        g_mem_w = bw; g_mem_h = bh;
    }
    if (!g_mem_dc || !g_px) return;
    g_gdi_dirty = 0;
    __imp_SetBkMode(g_mem_dc, TRANSPARENT);
    g_is_maximized = (g_hwnd && __imp_IsZoomed(g_hwnd)) ? 1 : 0;
    vga_paint_desktop_scene(g_mem_dc, bw, bh, init_fonts_for_scale);
    ensure_px_ready();
    __imp_BitBlt(dst_dc, 0, 0, bw, bh, g_mem_dc, 0, 0, SRCCOPY);
}

static int win_vk_to_vkey(WPARAM wp) {
    if (wp == VK_ESCAPE) return VKEY_ESCAPE;
    if (wp == VK_SPACE)  return VKEY_SPACE;
    if (wp == 0x70U /* VK_F1 */) return VKEY_F1;
    if (wp == 0x26U /* VK_UP */) return VKEY_UP;
    if (wp == 0x28U /* VK_DOWN */) return VKEY_DOWN;
    if (wp == 0x25U /* VK_LEFT */) return VKEY_LEFT;
    if (wp == 0x27U /* VK_RIGHT */) return VKEY_RIGHT;
    if (wp == 0x21U /* VK_PRIOR */) return VKEY_PAGEUP;
    if (wp == 0x22U /* VK_NEXT */) return VKEY_PAGEDOWN;
    if (wp == 0x24U /* VK_HOME */) return VKEY_HOME;
    if (wp == 0x23U /* VK_END */) return VKEY_END;
    if (wp == 0xBBU || wp == 0x6BU) return VKEY_PLUS;
    if (wp == 0xBDU || wp == 0x6DU) return VKEY_MINUS;
    if (wp == '0'   || wp == 0x60U) return VKEY_ZERO;
    if (wp >= 0x61U && wp <= 0x65U) return VKEY_DIGIT_1 + (int)(wp - 0x61U);
    return VKEY_NONE;
}

static LRESULT MSABI wnd_proc(HWND hwnd, uint32_t msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
        case WM_NCCALCSIZE:
            if (wp) return 0;
            return __imp_DefWindowProcA(hwnd, msg, wp, lp);

        case WM_GETMINMAXINFO: {
            MINMAXINFO *mmi = (MINMAXINFO *)lp;
            if (mmi) {
                RECT wa = {0, 0, 1920, 1080};
                HANDLE mon = __imp_MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                MONITORINFO mi;
                memset(&mi, 0, sizeof(mi));
                mi.cbSize = sizeof(mi);
                if (mon && __imp_GetMonitorInfoA(mon, &mi)) wa = mi.rcWork;
                else __imp_SystemParametersInfoA(SPI_GETWORKAREA, 0, &wa, 0);
                RECT mr = (mi.rcMonitor.right > mi.rcMonitor.left) ? mi.rcMonitor : wa;
                mmi->ptMaxPosition.x = wa.left - mr.left;
                mmi->ptMaxPosition.y = wa.top - mr.top;
                mmi->ptMaxSize.x = wa.right - wa.left;
                mmi->ptMaxSize.y = wa.bottom - wa.top;
                mmi->ptMinTrackSize.x = 980;
                mmi->ptMinTrackSize.y = 660;
            }
            return 0;
        }

        case WM_NCHITTEST: {
            POINT pt;
            pt.x = VGA_GET_X_LPARAM(lp);
            pt.y = VGA_GET_Y_LPARAM(lp);
            __imp_ScreenToClient(hwnd, &pt);

            if (!__imp_IsZoomed(hwnd)) {
                const int b = 6;
                int el = (pt.x < b), er = (pt.x >= g_client_w - b);
                int et = (pt.y < b), eb = (pt.y >= g_client_h - b);
                if (et && el) return HTTOPLEFT;
                if (et && er) return HTTOPRIGHT;
                if (eb && el) return HTBOTTOMLEFT;
                if (eb && er) return HTBOTTOMRIGHT;
                if (el) return HTLEFT;
                if (er) return HTRIGHT;
                if (et) return HTTOP;
                if (eb) return HTBOTTOM;
            }
            int lmx = win_phys_to_log(pt.x), lmy = win_phys_to_log(pt.y);
            if (!vga_modal_active() && lmy >= 0 && lmy < g_header_h) {
                int hidx = find_hit_at(lmx, lmy);
                if (hidx < 0 || !g_hits[hidx].in_header) return HTCAPTION;
            }
            return HTCLIENT;
        }

        case WM_SETCURSOR:
            if (((uint32_t)lp & 0xFFFFU) == HTCLIENT) {
                int is_hand = (g_hover_idx >= 0 && g_hover_idx < g_n_hits &&
                               g_hits[g_hover_idx].act != ACT_NONE &&
                               g_hits[g_hover_idx].w < win_log_w() - 4);
                __imp_SetCursor(__imp_LoadCursorA(NULL, is_hand ? IDC_HAND : IDC_ARROW));
                return 1;
            }
            return __imp_DefWindowProcA(hwnd, msg, wp, lp);

        case WM_CREATE:
            __imp_DragAcceptFiles(hwnd, 1);
            __imp_SetTimer(hwnd, TIMER_ANIM, 20U, NULL);
            __imp_SetTimer(hwnd, TIMER_LIVE, 100U, NULL);
            return 0;

        case WM_SIZE: {
            RECT rc;
            __imp_GetClientRect(hwnd, &rc);
            g_client_w = rc.right - rc.left;
            g_client_h = rc.bottom - rc.top;
            __imp_InvalidateRect(hwnd, NULL, 0);
            return 0;
        }

        case WM_ERASEBKGND:
            return 1;

        case WM_PAINT: {
            PAINTSTRUCT ps;
            HDC hdc = __imp_BeginPaint(hwnd, &ps);
            paint_frame(hdc, g_client_w, g_client_h);
            __imp_EndPaint(hwnd, &ps);
            return 0;
        }

        case WM_MOUSEMOVE: {
            int mx = win_phys_to_log(VGA_GET_X_LPARAM(lp)), my = win_phys_to_log(VGA_GET_Y_LPARAM(lp));
            g_mouse_x = mx; g_mouse_y = my;
            TRACKMOUSEEVENT tme = {sizeof(TRACKMOUSEEVENT), TME_LEAVE, hwnd, 0, 0};
            __imp_TrackMouseEvent(&tme);

            if (g_scrub_act == ACT_SEEK_PITCH_PLOT || g_scrub_act == ACT_SEEK_TRANSPORT) {
                if (abs(mx - g_scrub_start_mx) >= 2) g_scrub_dragged = 1;
                if (g_scrub_dragged) vga_seek_from_mouse_x(g_scrub_act, mx, 1);
            }
            int nh = find_hit_at(mx, my);
            int over_chart = (g_mode == MODE_RESULT && (g_tab == TAB_OVERVIEW || g_tab == TAB_PITCH || g_tab == TAB_FORMANTS ||
                              (my >= g_header_h + 135 && my <= g_header_h + 228)));
            if (nh != g_hover_idx || over_chart) {
                g_hover_idx = nh;
                __imp_InvalidateRect(hwnd, NULL, 0);
            }
            return 0;
        }

        case WM_MOUSELEAVE:
            g_hover_idx = -1; g_mouse_x = -1; g_mouse_y = -1;
            __imp_InvalidateRect(hwnd, NULL, 0);
            return 0;

        case WM_LBUTTONDOWN: {
            int mx = win_phys_to_log(VGA_GET_X_LPARAM(lp)), my = win_phys_to_log(VGA_GET_Y_LPARAM(lp));
            g_mouse_x = mx; g_mouse_y = my;
            int hidx = find_hit_at(mx, my);
            __imp_SetCapture(hwnd);
            if (hidx >= 0 && hidx < g_n_hits &&
                (g_hits[hidx].act == ACT_SEEK_PITCH_PLOT || g_hits[hidx].act == ACT_SEEK_TRANSPORT)) {
                g_scrub_act = g_hits[hidx].act;
                g_scrub_start_mx = mx;
                g_scrub_dragged = 0;
                g_down_idx = -1;
                vga_close_popovers();
                vga_seek_from_mouse_x(g_scrub_act, mx, 0);
                return 0;
            }
            g_down_idx = hidx;
            __imp_InvalidateRect(hwnd, NULL, 0);
            return 0;
        }

        case WM_LBUTTONUP: {
            int mx = win_phys_to_log(VGA_GET_X_LPARAM(lp)), my = win_phys_to_log(VGA_GET_Y_LPARAM(lp));
            __imp_ReleaseCapture();
            if (g_scrub_act != 0) {
                int sa = g_scrub_act;
                int was_drag = g_scrub_dragged;
                g_scrub_act = 0;
                g_scrub_dragged = 0;
                if (was_drag) vga_seek_from_mouse_x(sa, mx, 0);
                return 0;
            }
            int up_idx = find_hit_at(mx, my);
            int d = g_down_idx;
            g_down_idx = -1;
            __imp_InvalidateRect(hwnd, NULL, 0);
            if (d >= 0 && up_idx == d && d < g_n_hits) {
                vga_trigger_action(g_hits[d].act, g_hits[d].param);
            }
            return 0;
        }

        case WM_MOUSEWHEEL: {
            int delta = VGA_GET_WHEEL_DELTA(wp);
            vga_handle_scroll_notches(-(double)delta / 120.0);
            return 0;
        }

        case WM_KEYUP:
            if (wp == VK_CONTROL) g_ctrl_down = 0;
            return 0;

        case WM_KILLFOCUS:
            g_ctrl_down = 0;
            return 0;

        case WM_KEYDOWN: {
            if (wp == VK_CONTROL) { g_ctrl_down = 1; return 0; }
            int vk = win_vk_to_vkey(wp);
            if (vk != VKEY_NONE) vga_handle_key(vk, g_ctrl_down);
            return 0;
        }

        case WM_CHAR:
            if (g_show_onboarding && !g_identity_confirmed) return 0;
            if (wp == 15) vga_handle_key(VKEY_O, 1);
            else if (wp == 18) vga_handle_key(VKEY_R, 1);
            else if (wp == 12) vga_handle_key(VKEY_L, 1);
            else if (wp == 5)  vga_handle_key(VKEY_E, 1);
            else if (wp == 3)  vga_handle_key(VKEY_C, 1);
            else if (wp == '?') vga_handle_key(VKEY_QUESTION, 0);
            else if (wp == '[') vga_handle_key(VKEY_LBRACKET, 0);
            else if (wp == ']') vga_handle_key(VKEY_RBRACKET, 0);
            else if (wp >= '1' && wp <= '5') vga_handle_key(VKEY_DIGIT_1 + (int)(wp - '1'), 0);
            return 0;

        case MM_WIM_DATA: {
            WAVEHDR *hdr = (WAVEHDR *)lp;
            if (g_live_active && !g_shutting_down && g_wave_in && (HWAVEIN)wp == g_wave_in && hdr) {
                if (hdr->dwBytesRecorded >= 2) {
                    int ns = (int)(hdr->dwBytesRecorded / 2);
                    if (ns > LIVE_CHUNK_SAMPLES) ns = LIVE_CHUNK_SAMPLES;
                    const int16_t *pcm16 = (const int16_t *)hdr->lpData;
                    for (int i = 0; i < ns; ++i) g_winmm_fbuf[i] = (float)pcm16[i] / 32768.0f;
                    vga_live_append_samples(g_winmm_fbuf, ns);
                }
                if (g_live_active && !g_shutting_down && g_wave_in) {
                    hdr->dwBytesRecorded = 0;
                    __imp_waveInAddBuffer(g_wave_in, hdr, sizeof(WAVEHDR));
                }
            }
            return 0;
        }

        case WM_DROPFILES: {
            void *hdrop = (void *)wp;
            char *fpath = (char *)calloc(1, 512);
            if (fpath) {
                if (!(g_show_onboarding && !g_identity_confirmed) && !g_analyzing &&
                    __imp_DragQueryFileA(hdrop, 0, fpath, 512) > 0 && fpath[0]) {
                    g_show_settings = 0;
                    g_show_help = 0;
                    g_show_onboarding = 0;
                    vga_close_popovers();
                    vga_launch_async_file_analysis(fpath);
                }
                free(fpath);
            }
            __imp_DragFinish(hdrop);
            return 0;
        }

        case WM_TIMER:
            if (wp == TIMER_ANIM) {
                if (vga_tick_anim_20ms(win_now_ms())) __imp_InvalidateRect(hwnd, NULL, 0);
            } else if (wp == TIMER_LIVE) {
                vga_tick_live_100ms();
            }
            return 0;

        case WM_APP_ANALYSIS_DONE:
            if (!wp) {
                VGA_LOCK();
                if (g_error_msg[0]) set_win_toast_str(g_error_msg, 1, 4500.0);
                VGA_UNLOCK();
            }
            __imp_InvalidateRect(hwnd, NULL, 0);
            return 0;

        case WM_APP_PLAY_DONE:
            __imp_InvalidateRect(hwnd, NULL, 0);
            return 0;

        case WM_DESTROY:
            g_shutting_down = 1;
            __imp_KillTimer(hwnd, TIMER_ANIM);
            __imp_KillTimer(hwnd, TIMER_LIVE);
            stop_winmm_capture();
            stop_audio_playback();
            join_finished_win_analyze_thread(5000U);
            destroy_fonts();
            if (g_mem_dc && g_old_mem_bmp) {
                __imp_SelectObject(g_mem_dc, g_old_mem_bmp);
                g_old_mem_bmp = NULL;
            }
            if (g_mem_bmp) { __imp_DeleteObject(g_mem_bmp); g_mem_bmp = NULL; }
            if (g_mem_dc)  { __imp_DeleteDC(g_mem_dc); g_mem_dc = NULL; }
            VGA_LOCK();
            free(g_live_pcm); g_live_pcm = NULL;
            vga_free_audio_data(&g_cached_audio);
            g_has_cached_audio = 0;
            vga_session_free_all();
            free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
            free(g_play_pcm_boost); g_play_pcm_boost = NULL;
            vga_free_result(&g_res);
            VGA_UNLOCK();
            invalidate_md_cache();
            free(g_sc); g_sc = NULL;
            __imp_PostQuitMessage(0);
            return 0;
    }
    return __imp_DefWindowProcA(hwnd, msg, wp, lp);
}

static int parse_cmdline_tokens(const char *cmd, char *pool, int pool_cap, char **argv, int max_args) {
    int argc = 0, po = 0;
    const char *p = cmd;
    while (*p && argc < max_args) {
        while (*p == ' ' || *p == '\t') p++;
        if (!*p) break;
        argv[argc++] = pool + po;
        int in_q = 0;
        while (*p && po + 2 < pool_cap) {
            if (*p == '"') { in_q = !in_q; p++; continue; }
            if (!in_q && (*p == ' ' || *p == '\t')) break;
            pool[po++] = *p++;
        }
        pool[po++] = '\0';
        if (*p) p++;
    }
    return argc;
}

__attribute__((section(".text.startup"))) void MSABI mainCRTStartup(void) {
    __imp_SetProcessDPIAware();
    __imp_InitializeCriticalSection(&g_cs);
    load_win_settings();
    enumerate_winmm_devices();

    char *arg_pool = (char *)calloc(1, 2048);
    char **argv = (char **)calloc(64, sizeof(char *));
    int argc = (arg_pool && argv) ? parse_cmdline_tokens(__imp_GetCommandLineA(), arg_pool, 2048, argv, 64) : 0;

    VgaCliArgs args;
    vga_parse_cli_args(argc, argv, &args);
    if (args.invalid_err) {
        free(arg_pool); free(argv);
        __imp_ExitProcess(1);
    }
    if (args.show_version) {
        const char *vs = "Voice Gender & Acoustic Analyzer " VGA_APP_VERSION " (Author: N3K0CH1) [Native Windows x86_64]\n";
        win_write_console(vs, strlen(vs));
        free(arg_pool); free(argv);
        __imp_ExitProcess(0);
    }
    if (args.show_help) {
        vga_print_cli_usage((argc > 0) ? argv[0] : "VoiceGenderAnalyzer.exe", "Native Windows Edition", 0);
        free(arg_pool); free(argv);
        __imp_ExitProcess(0);
    }
    if (args.cli_mode || args.json_mode) {
        int rc = vga_run_cli_mode(&args);
        free(arg_pool); free(argv);
        __imp_ExitProcess((uint32_t)rc);
    }

    if (args.input_path) vga_sync_load_and_analyze_path(args.input_path, g_gate, NULL, 0);
    if (!g_identity_confirmed) g_show_onboarding = 1;

    HINSTANCE hInst = __imp_GetModuleHandleA(NULL);
    HICON hAppIcon = __imp_LoadIconA(hInst, (const char *)(uintptr_t)1);
    WNDCLASSEXA wc;
    memset(&wc, 0, sizeof(wc));
    wc.cbSize = sizeof(wc);
    wc.style = CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS;
    wc.lpfnWndProc = wnd_proc;
    wc.hInstance = hInst;
    wc.hIcon = hAppIcon;
    wc.hIconSm = hAppIcon;
    wc.hCursor = __imp_LoadCursorA(NULL, IDC_ARROW);
    wc.lpszClassName = "VGAAdwaitaDesktopWnd";
    __imp_RegisterClassExA(&wc);

    RECT wa = {0, 0, 1280, 900};
    __imp_SystemParametersInfoA(SPI_GETWORKAREA, 0, &wa, 0);
    int wa_w = wa.right - wa.left, wa_h = wa.bottom - wa.top;
    int ww = (wa_w - 40 < 1500) ? (wa_w - 40) : 1500;
    int wh = (wa_h - 48 < 900) ? (wa_h - 48) : 900;
    if (ww < 980) ww = 980;
    if (wh < 660) wh = 660;
    int wx = wa.left + (wa_w - ww) / 2;
    int wy = wa.top + (wa_h - wh) / 2;

    uint32_t style = WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN;
    g_hwnd = __imp_CreateWindowExA(WS_EX_APPWINDOW, wc.lpszClassName, "Voice Gender & Acoustic Analyzer",
                                   style, wx, wy, ww, wh, NULL, NULL, hInst, NULL);
    __imp_ShowWindow(g_hwnd, SW_SHOW);
    __imp_UpdateWindow(g_hwnd);

    MSG msg;
    while (__imp_GetMessageA(&msg, NULL, 0, 0) > 0) {
        __imp_TranslateMessage(&msg);
        __imp_DispatchMessageA(&msg);
    }

    __imp_DeleteCriticalSection(&g_cs);
    free(arg_pool);
    free(argv);
    __imp_ExitProcess((uint32_t)msg.wParam);
}
