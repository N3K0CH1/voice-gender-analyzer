/* Voice Gender & Acoustic Analyzer — Native Frameless Windows x86_64 Desktop & CLI Entry Point
   Pure System32 DLL imports (KERNEL32, MSVCRT, USER32, GDI32, COMDLG32, SHELL32, WINMM). */

#include "win_io_dialogs.h"

#define TIMER_ANIM 1U
#define TIMER_LIVE 2U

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
        g_px = NULL;
        g_mem_w = 0;
        g_mem_h = 0;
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
    if (wp == VK_RETURN) return VKEY_ENTER;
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
    return VKEY_NONE;
}

static int g_releasing_capture = 0;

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
                int wa_w = wa.right - wa.left;
                int wa_h = wa.bottom - wa.top;
                double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
                int min_w = (int)floor(980.0 * sc + 0.5);
                int min_h = (int)floor(660.0 * sc + 0.5);
                if (wa_w > 320 && min_w > wa_w) min_w = wa_w;
                if (wa_h > 240 && min_h > wa_h) min_h = wa_h;
                mmi->ptMaxPosition.x = wa.left - mr.left;
                mmi->ptMaxPosition.y = wa.top - mr.top;
                mmi->ptMaxSize.x = wa_w;
                mmi->ptMaxSize.y = wa_h;
                mmi->ptMinTrackSize.x = min_w;
                mmi->ptMinTrackSize.y = min_h;
            }
            return 0;
        }

        case WM_NCHITTEST: {
            POINT pt;
            pt.x = VGA_GET_X_LPARAM(lp);
            pt.y = VGA_GET_Y_LPARAM(lp);
            __imp_ScreenToClient(hwnd, &pt);

            g_is_maximized = __imp_IsZoomed(hwnd) ? 1 : 0;
            int z = vga_hit_resize_zone(pt.x, pt.y);
            if (z > 0) {
                static const LRESULT ht_map[9] = {
                    HTCLIENT, HTTOPLEFT, HTTOP, HTTOPRIGHT, HTRIGHT,
                    HTBOTTOMRIGHT, HTBOTTOM, HTBOTTOMLEFT, HTLEFT
                };
                return ht_map[z];
            }
            int lmx = vga_phys_to_log(pt.x), lmy = vga_phys_to_log(pt.y);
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
                               g_hits[g_hover_idx].w < vga_log_client_w() - 4);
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
            g_is_maximized = __imp_IsZoomed(hwnd) ? 1 : 0;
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
            TRACKMOUSEEVENT tme = {sizeof(TRACKMOUSEEVENT), TME_LEAVE, hwnd, 0, 0};
            __imp_TrackMouseEvent(&tme);
            vga_on_pointer_move(vga_phys_to_log(VGA_GET_X_LPARAM(lp)), vga_phys_to_log(VGA_GET_Y_LPARAM(lp)));
            return 0;
        }

        case WM_MOUSELEAVE:
            vga_on_pointer_leave();
            return 0;

        case WM_LBUTTONDOWN: {
            int mx = vga_phys_to_log(VGA_GET_X_LPARAM(lp)), my = vga_phys_to_log(VGA_GET_Y_LPARAM(lp));
            __imp_SetCapture(hwnd);
            vga_on_pointer_down(mx, my, find_hit_at(mx, my));
            return 0;
        }

        case WM_LBUTTONUP:
            g_releasing_capture = 1;
            __imp_ReleaseCapture();
            g_releasing_capture = 0;
            vga_on_pointer_up(vga_phys_to_log(VGA_GET_X_LPARAM(lp)), vga_phys_to_log(VGA_GET_Y_LPARAM(lp)));
            return 0;

        case WM_CAPTURECHANGED:
            if (!g_releasing_capture) {
                g_scrub_act = 0;
                g_scrub_dragged = 0;
                g_down_idx = -1;
                __imp_InvalidateRect(hwnd, NULL, 0);
            }
            return 0;

        case WM_DPICHANGED: {
            uint32_t new_dpi = (uint32_t)(wp & 0xFFFFU);
            if (new_dpi >= 72U && new_dpi <= 480U) {
                g_ui_scale_pct = normalize_scale_pct((int)((new_dpi * 100U + 48U) / 96U));
                RECT *nr = (RECT *)lp;
                if (nr) {
                    __imp_SetWindowPos(hwnd, NULL, nr->left, nr->top,
                                       nr->right - nr->left, nr->bottom - nr->top,
                                       SWP_NOZORDER | SWP_NOACTIVATE);
                }
                __imp_InvalidateRect(hwnd, NULL, 0);
            }
            return 0;
        }

        case WM_MOUSEWHEEL: {
            int delta = VGA_GET_WHEEL_DELTA(wp);
            vga_handle_scroll_notches(-(double)delta / 120.0);
            return 0;
        }

        case WM_KEYUP:
            return 0;

        case WM_KILLFOCUS:
            return 0;

        case WM_KEYDOWN: {
            int vk = win_vk_to_vkey(wp);
            int ctrl_now = (__imp_GetKeyState(VK_CONTROL) & (int16_t)0x8000) != 0;
            if (vk != VKEY_NONE) vga_handle_key(vk, ctrl_now);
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
            if (g_live_active && !g_shutting_down && g_wave_in && (HWAVEIN)wp == g_wave_in &&
                hdr && hdr->dwUser == g_capture_gen) {
                if (hdr->dwBytesRecorded >= 2) {
                    int ns = (int)(hdr->dwBytesRecorded / 2);
                    if (ns > LIVE_CHUNK_SAMPLES) ns = LIVE_CHUNK_SAMPLES;
                    const int16_t *pcm16 = (const int16_t *)hdr->lpData;
                    for (int i = 0; i < ns; ++i) g_winmm_fbuf[i] = (float)pcm16[i] / 32768.0f;
                    vga_live_append_samples(g_winmm_fbuf, ns);
                }
                if (g_live_active && !g_shutting_down && g_wave_in && hdr->dwUser == g_capture_gen) {
                    hdr->dwBytesRecorded = 0;
                    if (__imp_waveInAddBuffer(g_wave_in, hdr, sizeof(WAVEHDR)) != 0) {
                        stop_winmm_capture();
                        vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_NO_MIC), 1, 4000.0);
                    }
                }
            }
            return 0;
        }

        case MM_WIM_CLOSE:
            if (g_live_active && !g_shutting_down && g_wave_in && (HWAVEIN)wp == g_wave_in) {
                stop_winmm_capture();
                vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_NO_MIC), 1, 4000.0);
            }
            return 0;

        case WM_DROPFILES: {
            void *hdrop = (void *)wp;
            uint16_t *wpath = (uint16_t *)calloc(1024, sizeof(uint16_t));
            if (wpath) {
                if (!(g_show_onboarding && !g_identity_confirmed) && !g_analyzing &&
                    __imp_DragQueryFileW(hdrop, 0, wpath, 1024) > 0 && wpath[0]) {
                    char *fpath = win_utf16_to_utf8_alloc(wpath);
                    if (fpath && fpath[0]) {
                        g_show_settings = 0;
                        g_show_help = 0;
                        g_show_onboarding = 0;
                        vga_close_popovers();
                        vga_launch_async_file_analysis(fpath);
                    }
                    free(fpath);
                }
                free(wpath);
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
                char emsg[256] = "";
                VGA_LOCK();
                if (g_error_msg[0]) snprintf(emsg, sizeof(emsg), "%s", g_error_msg);
                VGA_UNLOCK();
                if (emsg[0]) vga_set_toast(emsg, 1, 4500.0);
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
            if (!stop_win_audio_playback(3000U)) g_skip_cs_delete = 1;
            join_finished_win_analyze_thread(INFINITE);
            destroy_fonts();
            vga_free_studio_icon_cache();
            if (g_mem_dc && g_old_mem_bmp) {
                __imp_SelectObject(g_mem_dc, g_old_mem_bmp);
                g_old_mem_bmp = NULL;
            }
            if (g_mem_bmp) { __imp_DeleteObject(g_mem_bmp); g_mem_bmp = NULL; }
            if (g_mem_dc)  { __imp_DeleteDC(g_mem_dc); g_mem_dc = NULL; }
            g_px = NULL;
            g_mem_w = 0;
            g_mem_h = 0;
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
            g_hwnd = NULL;
            __imp_PostQuitMessage(0);
            return 0;
    }
    return __imp_DefWindowProcA(hwnd, msg, wp, lp);
}

static int parse_cmdline_tokens(const char *cmd, char *pool, size_t pool_cap, char **argv, int max_args) {
    if (!cmd || !pool || pool_cap < 4 || !argv || max_args <= 0) return 0;
    int argc = 0;
    size_t po = 0;
    const char *p = cmd;
    while (*p && argc < max_args && po + 2 < pool_cap) {
        while (*p == ' ' || *p == '\t') p++;
        if (!*p || po + 2 >= pool_cap) break;
        argv[argc++] = pool + po;
        int in_q = 0;
        while (*p && po + 2 < pool_cap) {
            if (*p == '\\') {
                size_t nbs = 0;
                while (*p == '\\') { nbs++; p++; }
                if (*p == '"') {
                    for (size_t k = 0; k < nbs / 2 && po + 2 < pool_cap; ++k) pool[po++] = '\\';
                    if (nbs & 1U) {
                        if (po + 2 < pool_cap) pool[po++] = '"';
                        p++;
                    }
                } else {
                    for (size_t k = 0; k < nbs && po + 2 < pool_cap; ++k) pool[po++] = '\\';
                }
                continue;
            }
            if (*p == '"') {
                if (in_q && p[1] == '"') {
                    pool[po++] = '"';
                    p += 2;
                    continue;
                }
                in_q = !in_q;
                p++;
                continue;
            }
            if (!in_q && (*p == ' ' || *p == '\t')) break;
            pool[po++] = *p++;
        }
        pool[po++] = '\0';
        if (*p) while (*p && *p != ' ' && *p != '\t') p++;
    }
    return argc;
}

static void detect_win_initial_dpi_scale(void) {
    HDC sdc = __imp_GetDC(NULL);
    if (!sdc) return;
    int dpi = __imp_GetDeviceCaps(sdc, LOGPIXELSX);
    __imp_ReleaseDC(NULL, sdc);
    if (dpi > 96) {
        int pct = (dpi * 100 + 48) / 96;
        g_ui_scale_pct = normalize_scale_pct(pct);
    }
}

__attribute__((section(".text.startup"))) void MSABI mainCRTStartup(void) {
    __imp_SetProcessDPIAware();
    __imp_InitializeCriticalSection(&g_cs);

    char *cmd_utf8 = win_utf16_to_utf8_alloc(__imp_GetCommandLineW());
    size_t pool_cap = (cmd_utf8 ? strlen(cmd_utf8) : 0U) + 64U;
    char *arg_pool = (char *)calloc(1, pool_cap);
    char **argv = (char **)calloc(128, sizeof(char *));
    int argc = (cmd_utf8 && arg_pool && argv) ? parse_cmdline_tokens(cmd_utf8, arg_pool, pool_cap, argv, 128) : 0;
    free(cmd_utf8);

    VgaCliArgs args;
    vga_parse_cli_args(argc, argv, &args);
    if (args.invalid_err) {
        __imp_DeleteCriticalSection(&g_cs);
        free(arg_pool); free(argv);
        __imp_ExitProcess(1);
    }
    if (args.show_version) {
        const char *vs = "Voice Gender & Acoustic Analyzer " VGA_APP_VERSION " (Author: N3K0CH1) [Native Windows x86_64]\n";
        win_write_console(vs, strlen(vs));
        __imp_DeleteCriticalSection(&g_cs);
        free(arg_pool); free(argv);
        __imp_ExitProcess(0);
    }
    if (args.show_help) {
        vga_print_cli_usage((argc > 0) ? argv[0] : "VoiceGenderAnalyzer.exe", "Native Windows Edition", 0);
        __imp_DeleteCriticalSection(&g_cs);
        free(arg_pool); free(argv);
        __imp_ExitProcess(0);
    }
    if (args.cli_mode || args.json_mode) {
        vga_apply_cli_overrides(&args);
        int rc = vga_run_cli_mode(&args);
        __imp_DeleteCriticalSection(&g_cs);
        free(arg_pool); free(argv);
        __imp_ExitProcess((uint32_t)rc);
    }

    detect_win_initial_dpi_scale();
    load_win_settings();
    vga_apply_cli_overrides(&args);
    enumerate_winmm_devices();

    if (args.input_path) {
        char init_err[256] = "";
        if (!vga_sync_load_and_analyze_path(args.input_path, g_gate, init_err, sizeof(init_err)) && init_err[0]) {
            vga_set_toast(init_err, 1, 5000.0);
        }
    }
    if (!g_identity_confirmed) g_show_onboarding = 1;

    HINSTANCE hInst = __imp_GetModuleHandleA(NULL);
    HICON hAppIcon = __imp_LoadIconA(hInst, (const char *)(uintptr_t)1);
    WNDCLASSEXA wc;
    memset(&wc, 0, sizeof(wc));
    wc.cbSize = sizeof(wc);
    wc.style = CS_HREDRAW | CS_VREDRAW;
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
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    int pref_w = (int)floor(1320.0 * sc + 0.5);
    int pref_h = (int)floor(880.0 * sc + 0.5);
    if (pref_w < 1320) pref_w = 1320;
    if (pref_h < 880)  pref_h = 880;
    int ww = (wa_w - 40 < pref_w) ? (wa_w - 40) : pref_w;
    int wh = (wa_h - 48 < pref_h) ? (wa_h - 48) : pref_h;
    if (ww < 980) ww = 980;
    if (wh < 660) wh = 660;
    if (ww > wa_w) ww = wa_w;
    if (wh > wa_h) wh = wa_h;
    int wx = wa.left + (wa_w - ww) / 2;
    int wy = wa.top + (wa_h - wh) / 2;

    uint32_t style = WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN;
    g_hwnd = __imp_CreateWindowExA(WS_EX_APPWINDOW, wc.lpszClassName, "Voice Gender & Acoustic Analyzer",
                                   style, wx, wy, ww, wh, NULL, NULL, hInst, NULL);
    if (!g_hwnd) {
        __imp_DeleteCriticalSection(&g_cs);
        free(arg_pool);
        free(argv);
        __imp_ExitProcess(1);
    }
    __imp_ShowWindow(g_hwnd, SW_SHOW);
    __imp_UpdateWindow(g_hwnd);

    MSG msg;
    memset(&msg, 0, sizeof(msg));
    int gm = 0;
    while ((gm = __imp_GetMessageA(&msg, NULL, 0, 0)) > 0) {
        __imp_TranslateMessage(&msg);
        __imp_DispatchMessageA(&msg);
    }

    if (!g_skip_cs_delete) __imp_DeleteCriticalSection(&g_cs);
    free(arg_pool);
    free(argv);
    __imp_ExitProcess(gm < 0 ? 1U : (uint32_t)msg.wParam);
}
