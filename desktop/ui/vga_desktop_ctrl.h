#ifndef VGA_DESKTOP_CTRL_H
#define VGA_DESKTOP_CTRL_H

#include "vga_ui_modals.h"

/* -------------------------------------------------------------------------
   Shared Desktop Controller (Linux X11/Wayland & Freestanding Windows Win32)
   Unifies INI preferences, playable PCM & WAV export builders, seek/playback
   state machine, async analysis worker, frame compositor, 50+ UI action
   dispatcher, 20ms/100ms tickers, scroll/keyboard navigation, and CLI runner.
   ------------------------------------------------------------------------- */

/* Platform callbacks implemented by desktop/linux/ and desktop/win/ */
static uint8_t    *vga_plat_read_file_alloc(const char *path, size_t *out_sz);
static int         vga_plat_decode_fallback(const char *path, VgaAudioData *audio, char *err, int err_cap);
static void        vga_plat_capture_datetime(char *date_out, size_t dcap, char *stamp_out, size_t scap);
static void        vga_plat_request_redraw(void);
static void        vga_plat_save_settings(void);
static void        vga_plat_enumerate_devices(void);
static int         vga_plat_start_capture(int dev_idx);
static void        vga_plat_stop_capture(void);
static void        vga_plat_start_playback_at(double start_sec);
static void        vga_plat_stop_playback(void);
static void        vga_plat_spawn_analyze_job(AnalyzeJob *job);
static void        vga_plat_on_analysis_finished(int ok);
static void        vga_plat_open_file_dialog(void);
static void        vga_plat_export_audio_dialog(void);
static void        vga_plat_export_image_dialog(void);
static void        vga_plat_export_report_dialog(int is_json);
static void        vga_plat_copy_clipboard(void);
static void        vga_plat_win_minimize(void);
static void        vga_plat_win_toggle_max(void);
static void        vga_plat_win_close(void);
static void        vga_plat_handle_fdlg_action(int act, int param);
static void        vga_plat_handle_fdlg_scroll(double dy_notches);
static int         vga_plat_handle_fdlg_key(int vkey);
static void        vga_plat_paint_extra_modal(VgaCtx ctx, int LW, int LH, const ThemePal *pal);
static void        vga_plat_write_stdout(const char *s, size_t len);
static void        vga_plat_write_stderr(const char *s);

static void vga_set_toast(const char *msg, int is_err, double dur_ms) {
    VGA_LOCK();
    snprintf(g_toast_msg, sizeof(g_toast_msg), "%s", msg ? msg : "");
    g_toast_is_err = is_err;
    g_toast_until_ms = (msg && msg[0]) ? (vga_now_ms() + dur_ms) : 0.0;
    VGA_UNLOCK();
    vga_plat_request_redraw();
}

/* 1. Unified Line-by-Line INI Preferences Serializer & Parser */
static int vga_serialize_desktop_prefs(char *buf, size_t cap) {
    if (!buf || cap == 0) return 0;
    int n = snprintf(
        buf, cap,
        "lang=%s\ntheme=%s\nexpl=%s\nidentity=%s\nidentity_confirmed=%d\n"
        "gate_idx=%d\nauto_stop=%d\nauto_boost=%d\nscale=%d\n",
        g_lang, g_theme, g_expl, g_identity, g_identity_confirmed ? 1 : 0,
        g_gate_idx, g_auto_stop_s, g_auto_boost ? 1 : 0, g_ui_scale_pct
    );
    return (n > 0 && (size_t)n < cap) ? n : 0;
}

static void vga_parse_desktop_prefs(const char *txt) {
    if (!txt || !txt[0]) return;
    int saw_idc = 0;
    const char *p = txt;
    while (*p) {
        while (*p == '\r' || *p == '\n' || *p == ' ' || *p == '\t') p++;
        if (!*p) break;
        const char *eol = p;
        while (*eol && *eol != '\r' && *eol != '\n') eol++;
        size_t len = (size_t)(eol - p);
        if (len > 0 && len < 120 && p[0] != '#' && p[0] != ';') {
            char line[128];
            memcpy(line, p, len);
            line[len] = '\0';
            while (len > 0 && (line[len - 1] == ' ' || line[len - 1] == '\t')) {
                line[--len] = '\0';
            }
            char *eq = strchr(line, '=');
            if (eq) {
                *eq = '\0';
                const char *k = line;
                const char *v = eq + 1;
                if (strcmp(k, "lang") == 0) {
                    for (int li = 0; li < VGA_NUM_LANGS; ++li) {
                        if (strcmp(v, VGA_LANG_CODES[li]) == 0) {
                            snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[li]);
                            break;
                        }
                    }
                } else if (strcmp(k, "theme") == 0) {
                    if (strcmp(v, "light") == 0) snprintf(g_theme, sizeof(g_theme), "light");
                    else if (strcmp(v, "dark") == 0) snprintf(g_theme, sizeof(g_theme), "dark");
                } else if (strcmp(k, "expl") == 0) {
                    if (strcmp(v, "beginner") == 0 || strcmp(v, "expert") == 0 || strcmp(v, "combined") == 0) {
                        snprintf(g_expl, sizeof(g_expl), "%.15s", v);
                    }
                } else if (strcmp(k, "identity") == 0) {
                    if (strcmp(v, "female") == 0 || strcmp(v, "male") == 0 || strcmp(v, "nonbinary") == 0) {
                        snprintf(g_identity, sizeof(g_identity), "%.15s", v);
                    }
                } else if (strcmp(k, "identity_confirmed") == 0) {
                    saw_idc = 1;
                    g_identity_confirmed = (atoi(v) != 0);
                } else if (strcmp(k, "gate_idx") == 0 || strcmp(k, "gate") == 0) {
                    int gi = atoi(v);
                    if (gi >= 0 && gi <= 2) {
                        static const double gvals[3] = {0.70, 1.00, 1.45};
                        g_gate_idx = gi;
                        g_gate = gvals[gi];
                    }
                } else if (strcmp(k, "auto_stop") == 0 || strcmp(k, "stop") == 0) {
                    int as = atoi(v);
                    if (as == 0 || as == 10 || as == 15 || as == 30 || as == 60) g_auto_stop_s = as;
                } else if (strcmp(k, "auto_boost") == 0 || strcmp(k, "boost") == 0) {
                    g_auto_boost = (atoi(v) != 0);
                } else if (strcmp(k, "scale") == 0) {
                    g_ui_scale_pct = normalize_scale_pct(atoi(v));
                }
            }
        }
        p = eol;
    }
    if (!saw_idc && (strcmp(g_identity, "female") == 0 || strcmp(g_identity, "male") == 0 || strcmp(g_identity, "nonbinary") == 0)) {
        g_identity_confirmed = 1;
    }
}

/* 2. Playable PCM & WAV Export Memory Builders */
static void vga_update_playable_pcm_from_audio_locked(const VgaAudioData *audio) {
    free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
    free(g_play_pcm_boost); g_play_pcm_boost = NULL;
    g_play_n = 0;
    if (audio && vga_build_playable_pcm16_pair(audio, 90, &g_play_pcm_raw, &g_play_pcm_boost, &g_play_n)) {
        g_play_sr = 44100;
    }
    g_play_pos_s = 0.0;
    g_play_anchor_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_play_sample_idx = 0;
}

static uint8_t *vga_build_export_wav_mem(size_t *out_len) {
    if (out_len) *out_len = 0;
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr;
    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
    int prefer_live = (g_mode == MODE_LIVE && g_live_pcm && g_live_len >= 4410);
    int16_t *pcm_copy = NULL;
    if (prefer_live || ((!src || n <= 0) && g_live_pcm && g_live_len >= 4410)) {
        n = g_live_len;
        sr = 44100;
        pcm_copy = (int16_t *)malloc((size_t)n * sizeof(int16_t));
        if (pcm_copy) {
            double gain = 1.0;
            if (g_auto_boost) {
                double pk = 0.0;
                for (int i = 0; i < n; ++i) {
                    double a = fabs((double)g_live_pcm[i]);
                    if (a > pk) pk = a;
                }
                if (pk > 1e-4 && pk < 0.89) {
                    gain = 0.89 / pk;
                    if (gain > 10.0) gain = 10.0;
                }
            }
            for (int i = 0; i < n; ++i) {
                double v = vga_clamp((double)g_live_pcm[i] * gain, -1.0, 1.0);
                pcm_copy[i] = (int16_t)(v * 32767.0);
            }
        }
    } else if (src && n > 0) {
        pcm_copy = (int16_t *)malloc((size_t)n * sizeof(int16_t));
        if (pcm_copy) memcpy(pcm_copy, src, (size_t)n * sizeof(int16_t));
    }
    VGA_UNLOCK();

    uint8_t *wav = (pcm_copy && n > 0) ? vga_encode_wav_pcm16_mem(pcm_copy, n, sr, out_len) : NULL;
    free(pcm_copy);
    return wav;
}

/* 3. Unified Seek & Toggle Playback State Machine */
static void vga_seek_or_start_playback(double target_sec, int is_drag_motion) {
    if (g_analyzing) return;
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr;
    int has_pcm = ((g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw) != NULL && n > 0 && sr > 0);
    VGA_UNLOCK();
    if (!has_pcm) return;

    double tot = (double)n / (double)sr;
    double cl_s = vga_clamp(target_sec, 0.0, (tot > 0.04) ? (tot - 0.02) : 0.0);
    if (g_playing) {
        double now = vga_now_ms();
        VGA_LOCK();
        g_play_pos_s = cl_s;
        g_play_anchor_pos_s = cl_s;
        g_play_anchor_ms = now;
        if (!is_drag_motion || (now - g_last_seek_cmd_ms) >= 45.0) {
            int s_idx = (int)(cl_s * (double)sr + 0.5);
            if (s_idx < 0) s_idx = 0;
            if (s_idx >= n) s_idx = n - 1;
            g_play_sample_idx = s_idx;
            g_play_seek_gen++;
            g_last_seek_cmd_ms = now;
        }
        VGA_UNLOCK();
        vga_plat_request_redraw();
    } else {
        if (is_drag_motion) {
            VGA_LOCK();
            g_play_pos_s = cl_s;
            VGA_UNLOCK();
            vga_plat_request_redraw();
        } else {
            vga_plat_start_playback_at(cl_s);
            vga_plat_request_redraw();
        }
    }
}

static void vga_seek_from_mouse_x(int act, int mx, int is_drag_motion) {
    double sec = 0.0;
    if (act == ACT_SEEK_PITCH_PLOT) {
        double u = vga_clamp((double)(mx - g_pitch_plot_x) / (double)(g_pitch_plot_w > 1 ? g_pitch_plot_w : 1), 0.0, 1.0);
        sec = u * g_pitch_plot_tmax;
    } else if (act == ACT_SEEK_TRANSPORT) {
        double u = vga_clamp((double)(mx - g_seekbar_x) / (double)(g_seekbar_w > 1 ? g_seekbar_w : 1), 0.0, 1.0);
        sec = u * vga_play_total_dur_s();
    } else {
        return;
    }
    vga_seek_or_start_playback(sec, is_drag_motion);
}

static void vga_toggle_audio_playback(void) {
    if (g_analyzing) return;
    if (g_playing) {
        double cur = vga_get_play_pos_s();
        double tot = vga_play_total_dur_s();
        vga_plat_stop_playback();
        VGA_LOCK();
        g_play_pos_s = (cur > 0.02 && cur < tot - 0.08) ? cur : 0.0;
        VGA_UNLOCK();
        return;
    }
    double tot = vga_play_total_dur_s();
    double resume_s = (g_play_pos_s > 0.02 && g_play_pos_s < tot - 0.08) ? g_play_pos_s : 0.0;
    vga_plat_start_playback_at(resume_s);
}

/* 4. Unified Async & Sync Analysis Pipeline */
typedef struct {
    char err[256];
    char cached_nm[128];
    char cached_pt[512];
    char dstr[32];
    char tstamp[24];
    char live_name[64];
    VgaAudioData audio;
    VgaResult r;
    VgaCoachItem tmp_c[6];
} AnalyzeWorkerScratch;

static int vga_execute_analyze_job(AnalyzeJob *job) {
    double t0 = vga_now_ms();
    AnalyzeWorkerScratch *ws = (AnalyzeWorkerScratch *)calloc(1, sizeof(AnalyzeWorkerScratch));
    if (!ws) {
        VGA_LOCK();
        g_analyzing = 0;
        VGA_UNLOCK();
        free(job);
        vga_plat_on_analysis_finished(0);
        return 0;
    }

    int ok = 0;
    int live_denoised = 0;
    int prev_noise_reduced = 0;

    if (job->is_live == 2) {
        float *take_f32 = NULL;
        int take_ns = 0, take_sr = 44100;
        VGA_LOCK();
        prev_noise_reduced = g_res.noise_reduced;
        snprintf(ws->cached_nm, sizeof(ws->cached_nm), "%s", g_cached_name);
        snprintf(ws->cached_pt, sizeof(ws->cached_pt), "%s", g_cached_path);
        if (!g_cached_from_take_pcm && g_has_cached_audio) {
            ok = vga_clone_audio_data(&g_cached_audio, &ws->audio);
        } else if (g_play_pcm_raw && g_play_n >= 11025 && g_play_sr > 0) {
            take_ns = g_play_n;
            take_sr = g_play_sr;
            take_f32 = (float *)malloc((size_t)take_ns * sizeof(float));
            if (take_f32) {
                for (int i = 0; i < take_ns; ++i) take_f32[i] = (float)g_play_pcm_raw[i] * (1.0f / 32768.0f);
            }
        }
        VGA_UNLOCK();
        if (take_f32) {
            ok = vga_prepare_audio_from_pcm(
                take_f32, take_ns, take_sr, 1, take_sr * 16,
                (double)take_ns / (double)take_sr, "wav",
                prev_noise_reduced ? "pcm_live_dn" : "pcm_s16le",
                &ws->audio, ws->err, sizeof(ws->err)
            );
            free(take_f32);
        }
        if (!ok && !ws->err[0]) snprintf(ws->err, sizeof(ws->err), "No cached audio available.");
    } else if (job->is_live == 1) {
        VGA_LOCK();
        int ns = g_live_len;
        int li_loc = vga_lang_idx(g_lang);
        float *copy = (ns > 0 && g_live_pcm) ? (float *)malloc((size_t)ns * sizeof(float)) : NULL;
        if (copy) memcpy(copy, g_live_pcm, (size_t)ns * sizeof(float));
        VGA_UNLOCK();
        if (!copy || ns < 11025) {
            free(copy);
            snprintf(ws->err, sizeof(ws->err), "%s", vga_ui(li_loc, U_SHORT_REC));
        } else {
            live_denoised = vga_denoise_live_pcm_f32(copy, ns, 44100);
            ok = vga_prepare_audio_from_pcm(
                copy, ns, 44100, 1, 705600, (double)ns / 44100.0,
                "wav", live_denoised ? "pcm_live_dn" : "pcm_s16le",
                &ws->audio, ws->err, sizeof(ws->err)
            );
            free(copy);
        }
    } else {
        size_t sz = 0;
        uint8_t *buf = vga_plat_read_file_alloc(job->path, &sz);
        if (!buf) {
            snprintf(ws->err, sizeof(ws->err), "Could not open file: %.180s", job->path);
        } else {
            ok = vga_decode_memory_file(buf, sz, vga_path_basename(job->path), &ws->audio, ws->err, sizeof(ws->err));
            free(buf);
            if (!ok) ok = vga_plat_decode_fallback(job->path, &ws->audio, ws->err, sizeof(ws->err));
        }
    }

    if (ok) {
        vga_plat_capture_datetime(ws->dstr, sizeof(ws->dstr), ws->tstamp, sizeof(ws->tstamp));
        snprintf(ws->live_name, sizeof(ws->live_name), "live_recording_%s.wav", ws->tstamp);
        const char *fname = (job->is_live == 2) ? ws->cached_nm : (job->is_live ? ws->live_name : vga_path_basename(job->path));
        const char *fpath = (job->is_live == 2) ? ws->cached_pt : (job->is_live ? ws->live_name : job->path);
        if (!vga_analyze_audio(&ws->audio, fname, fpath, job->gate, &ws->r, ws->err, sizeof(ws->err))) {
            vga_free_audio_data(&ws->audio);
            ok = 0;
        } else {
            if (live_denoised || prev_noise_reduced || strcmp(ws->audio.codec, "pcm_live_dn") == 0) {
                ws->r.noise_reduced = 1;
            }
            double el = vga_now_ms() - t0;
            VGA_LOCK();
            if (job->is_live != 2) {
                vga_update_playable_pcm_from_audio_locked(&ws->audio);
                vga_free_audio_data(&g_cached_audio);
                g_has_cached_audio = vga_clone_audio_data(&ws->audio, &g_cached_audio);
                g_cached_from_take_pcm = 0;
                snprintf(g_cached_name, sizeof(g_cached_name), "%.127s", fname ? fname : "audio");
                snprintf(g_cached_path, sizeof(g_cached_path), "%.511s", fpath ? fpath : "audio");
                g_has_active_drill = 0;
            }
            vga_free_result(&g_res);
            g_res = ws->r;
            g_has_result = 1;
            g_last_proc_ms = el;
            if (job->is_live == 2 && g_has_active_drill && g_identity[0]) {
                int nc = vga_build_coaching(&g_res, g_identity, g_lang, ws->tmp_c, 6);
                int matched = 0;
                for (int ci = 0; ci < nc; ++ci) {
                    if (strcmp(ws->tmp_c[ci].key, g_active_drill.key) == 0) {
                        g_active_drill = ws->tmp_c[ci];
                        matched = 1;
                        break;
                    }
                }
                if (!matched) g_has_active_drill = 0;
            }
            if (job->is_live != 2 || !g_analysis_date[0]) {
                snprintf(g_analysis_date, sizeof(g_analysis_date), "%s", ws->dstr);
                snprintf(g_analysis_stamp, sizeof(g_analysis_stamp), "%s", ws->tstamp);
            }
            vga_session_record_current_locked(job->is_live == 2);
            g_mode = MODE_RESULT;
            if (job->is_live != 2) g_scroll_y = 0.0;
            g_anim_result_t = (job->is_live == 2) ? 1.0 : 0.0;
            g_show_export_menu = 0;
            g_show_hdr_lang_menu = 0;
            g_show_take_menu = 0;
            g_error_msg[0] = '\0';
            invalidate_md_cache_locked();
            VGA_UNLOCK();
            vga_free_audio_data(&ws->audio);
        }
    }

    if (!ok) {
        VGA_LOCK();
        snprintf(g_error_msg, sizeof(g_error_msg), "%s", ws->err[0] ? ws->err : "Analysis failed.");
        VGA_UNLOCK();
    }

    VGA_LOCK();
    g_analyzing = 0;
    VGA_UNLOCK();

    free(ws);
    free(job);
    vga_plat_on_analysis_finished(ok);
    return ok;
}

static void vga_launch_async_file_analysis(const char *path) {
    if (!path || !path[0]) return;
    VGA_LOCK();
    if (g_analyzing) {
        VGA_UNLOCK();
        vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_ANALYZING), 0, 1500.0);
        return;
    }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    g_has_active_drill = 0;
    VGA_UNLOCK();

    vga_plat_stop_playback();
    vga_plat_stop_capture();
    job->is_live = 0;
    snprintf(job->path, sizeof(job->path), "%s", path);
    job->gate = g_gate;
    vga_plat_request_redraw();
    vga_plat_spawn_analyze_job(job);
}

static void vga_stop_live_and_analyze_gui(void) {
    VGA_LOCK();
    if (g_analyzing) { VGA_UNLOCK(); return; }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    VGA_UNLOCK();

    vga_plat_stop_capture();
    job->is_live = 1;
    job->gate = g_gate;
    vga_plat_request_redraw();
    vga_plat_spawn_analyze_job(job);
}

static inline int vga_can_reanalyze_locked(void) {
    int has_full = (g_has_cached_audio && g_cached_audio.x16 != NULL && g_cached_audio.n16 >= 4000);
    int has_take = (g_cached_from_take_pcm && g_play_n >= 11025 &&
                    (g_play_pcm_raw != NULL || g_play_pcm_boost != NULL));
    return (has_full || has_take) && !g_analyzing;
}

static void vga_launch_reanalysis_with_gate(void) {
    VGA_LOCK();
    if (!vga_can_reanalyze_locked()) {
        int has_full = (g_has_cached_audio && g_cached_audio.x16 != NULL && g_cached_audio.n16 >= 4000);
        int has_take = (g_cached_from_take_pcm && g_play_n >= 11025 &&
                        (g_play_pcm_raw != NULL || g_play_pcm_boost != NULL));
        if (g_analyzing && (has_full || has_take)) {
            g_reanalyze_pending = 1;
        }
        VGA_UNLOCK();
        return;
    }
    VGA_UNLOCK();

    vga_plat_stop_playback();

    VGA_LOCK();
    if (!vga_can_reanalyze_locked()) {
        int has_full = (g_has_cached_audio && g_cached_audio.x16 != NULL && g_cached_audio.n16 >= 4000);
        int has_take = (g_cached_from_take_pcm && g_play_n >= 11025 &&
                        (g_play_pcm_raw != NULL || g_play_pcm_boost != NULL));
        if (g_analyzing && (has_full || has_take)) {
            g_reanalyze_pending = 1;
        }
        VGA_UNLOCK();
        return;
    }
    AnalyzeJob *job = (AnalyzeJob *)calloc(1, sizeof(AnalyzeJob));
    if (!job) { VGA_UNLOCK(); return; }
    job->is_live = 2;
    job->gate = g_gate;
    g_reanalyze_pending = 0;
    g_analyzing = 1;
    g_error_msg[0] = '\0';
    VGA_UNLOCK();

    vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_TOAST_REANALYZING), 0, 2100.0);
    vga_plat_request_redraw();
    vga_plat_spawn_analyze_job(job);
}

typedef struct {
    char err[256];
    VgaAudioData audio;
    VgaResult r;
} VgaSyncAnalyzeScratch;

static int vga_sync_load_and_analyze_path(const char *path, double gate, char *err_out, size_t err_cap) {
    if (err_out && err_cap > 0) err_out[0] = '\0';
    if (!path || !path[0]) return 0;
    double t0 = vga_now_ms();
    VgaSyncAnalyzeScratch *ss = (VgaSyncAnalyzeScratch *)calloc(1, sizeof(VgaSyncAnalyzeScratch));
    if (!ss) return 0;

    size_t sz = 0;
    uint8_t *buf = vga_plat_read_file_alloc(path, &sz);
    const char *base = vga_path_basename(path);
    int ok = 0;
    if (buf) {
        ok = vga_decode_memory_file(buf, sz, base, &ss->audio, ss->err, sizeof(ss->err));
        free(buf);
    }
    if (!ok) {
        ok = vga_plat_decode_fallback(path, &ss->audio, ss->err, sizeof(ss->err));
    }
    if (!ok) {
        if (err_out && err_cap > 0) snprintf(err_out, err_cap, "%s", ss->err[0] ? ss->err : "Could not read audio file.");
        free(ss);
        return 0;
    }
    if (!vga_analyze_audio(&ss->audio, base, path, gate, &ss->r, ss->err, sizeof(ss->err))) {
        if (err_out && err_cap > 0) snprintf(err_out, err_cap, "%s", ss->err[0] ? ss->err : "Analysis failed.");
        vga_free_audio_data(&ss->audio);
        free(ss);
        return 0;
    }

    double el = vga_now_ms() - t0;
    VGA_LOCK();
    vga_update_playable_pcm_from_audio_locked(&ss->audio);
    vga_free_audio_data(&g_cached_audio);
    g_has_cached_audio = vga_clone_audio_data(&ss->audio, &g_cached_audio);
    snprintf(g_cached_name, sizeof(g_cached_name), "%.127s", base ? base : "audio");
    snprintf(g_cached_path, sizeof(g_cached_path), "%.511s", path ? path : "audio");
    g_has_active_drill = 0;
    vga_plat_capture_datetime(g_analysis_date, sizeof(g_analysis_date), g_analysis_stamp, sizeof(g_analysis_stamp));
    vga_free_result(&g_res);
    g_res = ss->r;
    g_has_result = 1;
    g_last_proc_ms = el;
    vga_session_record_current_locked(0);
    g_mode = MODE_RESULT;
    invalidate_md_cache_locked();
    VGA_UNLOCK();

    vga_free_audio_data(&ss->audio);
    free(ss);
    return 1;
}

/* 5. Unified Scene Compositor (Paints logical UI into bound g_px + VgaCtx) */
static __attribute__((noinline)) void vga_paint_desktop_scene(
    VgaCtx ctx, int bw, int bh, void (*prepare_fonts_fn)(double)
) {
    double sc = (g_ui_scale_pct > 50) ? ((double)g_ui_scale_pct / 100.0) : 1.0;
    int LW = (int)floor((double)bw / sc + 0.5);
    int LH = (int)floor((double)bh / sc + 0.5);
    if (LW < 320) LW = 320;
    if (LH < 240) LH = 240;

    g_draw_scale = sc;
    g_header_h = (LW < 1180) ? 92 : 52;
    if (prepare_fonts_fn) prepare_fonts_fn(sc);

    ThemePal pal = get_theme_pal();
    int li = vga_lang_idx(g_lang);
    clear_hits();
    set_sw_clip_phys(0, 0, bw, bh);
    gdi_fill_rect(ctx, 0, 0, LW + 6, LH + 6, pal.win_bg);

    int tok = vga_clip_push(ctx, 1, g_header_h, LW - 1, LH - 1);
    double sv_sy = g_scroll_y;
    VGA_LOCK();
    if (g_mode == MODE_LIVE) {
        paint_live_mode(ctx, LW, LH, &pal, li);
    } else if (g_mode == MODE_RESULT && g_has_result) {
        paint_result_views(ctx, LW, LH, &pal, li);
    } else {
        paint_welcome(ctx, LW, LH, &pal, li);
    }
    int scroll_clamped = (fabs(g_scroll_y - sv_sy) > 0.5);

    if (g_scroll_max > 1.0 && !vga_modal_active() && (g_mode == MODE_RESULT || g_mode == MODE_LIVE)) {
        int track_top = (g_mode == MODE_LIVE) ? (g_header_h + 10) : (g_header_h + vga_result_vcard_h() + 26);
        int track_h = LH - track_top - 14;
        if (track_h > 40) {
            double ratio = (double)track_h / ((double)track_h + g_scroll_max);
            int th = (int)(track_h * ratio);
            if (th < 32) th = 32;
            int ty = track_top + (int)((track_h - th) * (g_scroll_y / g_scroll_max));
            gdi_round_rect(ctx, LW - 9, ty, 5, th, 4, pal.grid, pal.grid, 0);
        }
    }
    vga_clip_pop(ctx, tok, 0, 0, LW, LH);

    paint_header(ctx, LW, &pal, li);

    if (g_analyzing) {
        gdi_round_rect(ctx, LW / 2 - 180, LH - 56, 360, 38, 18, pal.card_bg, pal.primary_bg, 2);
        gdi_draw_rect_w(ctx, LW / 2 - 170, LH - 56, 340, 38, vga_ui(li, U_ANALYZING), g_fnt_bold, pal.text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    if (g_mode != MODE_RESULT || g_n_takes < 2) g_show_take_menu = 0;
    if (g_show_export_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg) {
        paint_export_popover(ctx, LW, LH, &pal, li);
    }
    if (g_show_hdr_lang_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu) {
        paint_hdr_lang_popover(ctx, LW, LH, &pal, li);
    }
    if (g_mode == MODE_RESULT && g_show_take_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu && !g_show_hdr_lang_menu) {
        paint_take_popover(ctx, LW, LH, &pal, li);
    }
    if (g_mode == MODE_LIVE && g_show_prompt_menu && !g_show_settings && !g_show_help && !g_show_onboarding && !g_show_fdlg && !g_show_export_menu && !g_show_hdr_lang_menu) {
        paint_prompt_popover(ctx, LW, LH, &pal, li);
    }
    if (!g_show_settings && !g_show_help && !g_show_onboarding) {
        g_modal_scroll_y = 0.0;
        g_modal_scroll_max = 0.0;
    }
    if (g_show_settings) paint_settings_modal(ctx, LW, LH, &pal, li);
    if (g_show_help)     paint_help_modal(ctx, LW, LH, &pal, li);
    if (g_show_onboarding) {
        paint_onboarding_modal(ctx, LW, LH, &pal, li);
        if (g_show_onb_lang_menu) paint_onb_lang_popover(ctx, LW, LH, &pal, li);
    } else {
        g_show_onb_lang_menu = 0;
    }
    if (g_show_fdlg) vga_plat_paint_extra_modal(ctx, LW, LH, &pal);
    if (!g_analyzing) paint_toast(ctx, LW, LH, &pal);
    VGA_UNLOCK();

    int post_hov = (g_mouse_x >= 0 && g_mouse_y >= 0) ? find_hit_at(g_mouse_x, g_mouse_y) : -1;
    if (post_hov != g_hover_idx || scroll_clamped) {
        g_hover_idx = post_hov;
        vga_plat_request_redraw();
    }

    /* Crisp 1px outer frameless window border in physical pixels */
    g_draw_scale = 1.0;
    set_sw_clip_phys(0, 0, bw, bh);
    gdi_fill_rect(ctx, 0, 0, bw, 1, pal.card_border);
    gdi_fill_rect(ctx, 0, bh - 1, bw, 1, pal.card_border);
    gdi_fill_rect(ctx, 0, 0, 1, bh, pal.card_border);
    gdi_fill_rect(ctx, bw - 1, 0, 1, bh, pal.card_border);
    g_draw_scale = sc;
}

/* Shared offscreen 1400x1540 PNG Report Card compositor (called under VGA_LOCK) */
static int vga_render_report_card_locked(
    VgaCtx rep_ctx, uint32_t *rep_px, int rw, int rh,
    void (*prepare_fonts_fn)(double), char *stamp_out, size_t stamp_cap
) {
    if (!g_has_result || !rep_px || rw <= 0 || rh <= 0) return 0;
    if (stamp_out && stamp_cap > 0) {
        snprintf(stamp_out, stamp_cap, "%s", g_analysis_stamp[0] ? g_analysis_stamp : "latest");
    }
    uint32_t *sv_px = g_px;
    int sv_w = g_mem_w, sv_h = g_mem_h, sv_hits = g_n_hits;
    int sv_mx = g_mouse_x, sv_my = g_mouse_y, sv_hov = g_hover_idx;
    double sv_at = g_anim_result_t, sv_ds = g_draw_scale;

    g_draw_scale = 1.0;
    if (prepare_fonts_fn) prepare_fonts_fn(1.0);
    g_px = rep_px;
    g_mem_w = rw;
    g_mem_h = rh;
    g_mouse_x = -1;
    g_mouse_y = -1;
    g_hover_idx = -1;
    g_anim_result_t = 1.0;

    ThemePal pal = get_theme_pal();
    paint_report_image(rep_ctx, rw, rh, &pal, vga_lang_idx(g_lang), g_analysis_date);
    ensure_px_ready();

    g_px = sv_px;
    g_mem_w = sv_w;
    g_mem_h = sv_h;
    g_n_hits = sv_hits;
    g_mouse_x = sv_mx;
    g_mouse_y = sv_my;
    g_hover_idx = sv_hov;
    g_anim_result_t = sv_at;
    g_draw_scale = sv_ds;
    if (prepare_fonts_fn) prepare_fonts_fn(sv_ds);
    set_sw_clip_phys(0, 0, g_mem_w, g_mem_h);
    return 1;
}

/* 6. Unified Action Dispatcher, Tickers, Scale, Scroll & Keyboard Handler */
static inline void vga_close_popovers(void) {
    g_show_export_menu = 0;
    g_show_prompt_menu = 0;
    g_show_hdr_lang_menu = 0;
    g_show_take_menu = 0;
    g_show_onb_lang_menu = 0;
}

static void vga_select_session_take_ui(int target_idx) {
    if (g_analyzing) return;
    vga_plat_stop_playback();
    vga_close_popovers();
    char fn_short[48] = "";
    int switched = 0, cur_n = 0, tot_n = 0;
    VGA_LOCK();
    if (target_idx >= 0 && target_idx < g_n_takes && target_idx != g_cur_take) {
        if (vga_session_select_take_locked(target_idx)) {
            switched = 1;
            cur_n = g_cur_take + 1;
            tot_n = g_n_takes;
            fmt_filename_compact(g_res.filename, fn_short, sizeof(fn_short));
        }
    }
    VGA_UNLOCK();
    if (switched) {
        g_mode = MODE_RESULT;
        int li_t = vga_lang_idx(g_lang);
        char tmsg[128];
        snprintf(tmsg, sizeof(tmsg), vga_desk_str(li_t, DS_TAKE_TOAST_FMT), cur_n, tot_n, fn_short);
        vga_set_toast(tmsg, 0, 1800.0);
        vga_plat_request_redraw();
    }
}

static void vga_step_ui_scale(int delta) {
    static const int presets[5] = {100, 115, 125, 150, 175};
    if (delta == 0) {
        g_ui_scale_pct = 100;
    } else {
        int cur = 0;
        for (int i = 0; i < 5; ++i) {
            if (g_ui_scale_pct == presets[i]) { cur = i; break; }
        }
        int nxt = cur + ((delta > 0) ? 1 : -1);
        if (nxt < 0) nxt = 0;
        if (nxt > 4) nxt = 4;
        g_ui_scale_pct = presets[nxt];
    }
    g_scroll_y = 0.0;
    vga_plat_save_settings();
    vga_plat_request_redraw();
}

static __attribute__((noinline)) void vga_trigger_action(int act, int param) {
    if (act >= ACT_FDLG_CLOSE && act <= ACT_FDLG_SCROLL_DOWN) {
        vga_plat_handle_fdlg_action(act, param);
        vga_plat_request_redraw();
        return;
    }
    switch (act) {
        case ACT_WIN_MIN:
            vga_plat_win_minimize();
            break;
        case ACT_WIN_MAX:
            vga_plat_win_toggle_max();
            break;
        case ACT_WIN_CLOSE:
            vga_plat_win_close();
            break;
        case ACT_OPEN_FILE:
            if (g_analyzing || (g_show_onboarding && !g_identity_confirmed)) break;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0; g_show_onboarding = 0;
            vga_close_popovers();
            vga_plat_open_file_dialog();
            break;
        case ACT_GO_LIVE:
            if (g_analyzing || (g_show_onboarding && !g_identity_confirmed)) break;
            vga_plat_stop_playback();
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0; g_show_onboarding = 0;
            vga_close_popovers();
            if (g_mode == MODE_LIVE && g_live_active) {
                vga_stop_live_and_analyze_gui();
            } else {
                g_mode = MODE_LIVE;
                g_scroll_y = 0.0;
            }
            break;
        case ACT_PLAY_TOGGLE:
            vga_close_popovers();
            vga_toggle_audio_playback();
            break;
        case ACT_TOGGLE_EXPORT_MENU:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_prompt_menu = 0; g_show_fdlg = 0;
            g_show_hdr_lang_menu = 0; g_show_take_menu = 0;
            g_show_export_menu = !g_show_export_menu;
            break;
        case ACT_CLOSE_EXPORT_MENU:
            g_show_export_menu = 0;
            break;
        case ACT_TOGGLE_HDR_LANG_MENU:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            g_show_export_menu = 0; g_show_prompt_menu = 0; g_show_take_menu = 0;
            g_show_hdr_lang_menu = !g_show_hdr_lang_menu;
            break;
        case ACT_CLOSE_HDR_LANG_MENU:
            g_show_hdr_lang_menu = 0;
            break;
        case ACT_TOGGLE_TAKE_MENU:
            if (g_n_takes < 2 || (g_show_onboarding && !g_identity_confirmed)) break;
            g_show_onboarding = 0; g_show_onb_lang_menu = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            g_show_export_menu = 0; g_show_prompt_menu = 0; g_show_hdr_lang_menu = 0;
            g_show_take_menu = !g_show_take_menu;
            break;
        case ACT_CLOSE_TAKE_MENU:
            g_show_take_menu = 0;
            break;
        case ACT_TAKE_PREV:
            if (g_cur_take > 0) vga_select_session_take_ui(g_cur_take - 1);
            break;
        case ACT_TAKE_NEXT:
            if (g_cur_take + 1 < g_n_takes) vga_select_session_take_ui(g_cur_take + 1);
            break;
        case ACT_TAKE_SELECT:
            vga_select_session_take_ui(param);
            break;
        case ACT_EXPORT_AUDIO:
            g_show_export_menu = 0;
            vga_plat_export_audio_dialog();
            break;
        case ACT_EXPORT_IMAGE:
            g_show_export_menu = 0;
            vga_plat_export_image_dialog();
            break;
        case ACT_EXPORT_MD:
            g_show_export_menu = 0;
            vga_plat_export_report_dialog(0);
            break;
        case ACT_EXPORT_JSON:
            g_show_export_menu = 0;
            vga_plat_export_report_dialog(1);
            break;
        case ACT_DISMISS_TOAST:
            VGA_LOCK();
            g_toast_until_ms = 0.0;
            g_toast_msg[0] = '\0';
            g_error_msg[0] = '\0';
            VGA_UNLOCK();
            break;
        case ACT_OPEN_SETTINGS:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_help = 0; g_show_fdlg = 0;
            vga_close_popovers();
            g_show_settings = !g_show_settings;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_SETTINGS:
            g_show_settings = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_OPEN_HELP:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_settings = 0; g_show_fdlg = 0;
            vga_close_popovers();
            g_show_help = !g_show_help;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_HELP:
            g_show_help = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_TOGGLE_PROMPT_MENU:
            g_show_export_menu = 0; g_show_hdr_lang_menu = 0; g_show_take_menu = 0;
            g_show_prompt_menu = !g_show_prompt_menu;
            break;
        case ACT_CLOSE_PROMPT_MENU:
            g_show_prompt_menu = 0;
            break;
        case ACT_TAB_SELECT:
            if (g_show_onboarding && !g_identity_confirmed) break;
            g_show_onboarding = 0;
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            vga_close_popovers();
            if (param >= 0 && param <= 4) {
                if (g_has_result) {
                    if (g_live_active) {
                        vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_TOAST_NEED_AUDIO), 1, 2200.0);
                        break;
                    }
                    g_tab = param;
                    g_mode = MODE_RESULT;
                    g_scroll_y = 0.0;
                } else {
                    vga_set_toast(vga_ui(vga_lang_idx(g_lang), U_TOAST_NEED_AUDIO), 1, 2800.0);
                }
            }
            break;
        case ACT_ID_SELECT:
            VGA_LOCK();
            if (param == 1) snprintf(g_identity, sizeof(g_identity), "female");
            else if (param == 2) snprintf(g_identity, sizeof(g_identity), "male");
            else if (param == 3) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            else g_identity[0] = '\0';
            if (param >= 1 && param <= 3) g_identity_confirmed = 1;
            g_has_active_drill = 0;
            invalidate_md_cache_locked();
            VGA_UNLOCK();
            vga_plat_save_settings();
            break;
        case ACT_CYCLE_GOAL: {
            VGA_LOCK();
            if (strcmp(g_identity, "female") == 0) snprintf(g_identity, sizeof(g_identity), "male");
            else if (strcmp(g_identity, "male") == 0) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            else snprintf(g_identity, sizeof(g_identity), "female");
            g_identity_confirmed = 1;
            g_has_active_drill = 0;
            invalidate_md_cache_locked();
            int li_g = vga_lang_idx(g_lang);
            int gk = (strcmp(g_identity, "female") == 0) ? DS_ONB_FEMALE
                   : ((strcmp(g_identity, "male") == 0) ? DS_ONB_MALE : DS_ONB_NB);
            VGA_UNLOCK();
            vga_plat_save_settings();
            char gmsg[128];
            snprintf(gmsg, sizeof(gmsg), vga_desk_str(li_g, DS_GOAL_TOAST_FMT), vga_desk_str(li_g, gk));
            vga_set_toast(gmsg, 0, 1800.0);
            break;
        }
        case ACT_OPEN_ONBOARDING:
            g_show_settings = 0; g_show_help = 0; g_show_fdlg = 0;
            vga_close_popovers();
            g_show_onboarding = 1;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            break;
        case ACT_CLOSE_ONBOARDING:
            g_show_onb_lang_menu = 0;
            if (g_identity_confirmed) {
                g_show_onboarding = 0;
                g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            }
            break;
        case ACT_ONB_PICK:
            VGA_LOCK();
            if (param == 1) snprintf(g_identity, sizeof(g_identity), "female");
            else if (param == 2) snprintf(g_identity, sizeof(g_identity), "male");
            else if (param == 3) snprintf(g_identity, sizeof(g_identity), "nonbinary");
            g_identity_confirmed = 1;
            g_show_onb_lang_menu = 0;
            g_show_onboarding = 0;
            g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
            g_has_active_drill = 0;
            invalidate_md_cache_locked();
            VGA_UNLOCK();
            vga_plat_save_settings();
            break;
        case ACT_TOGGLE_ONB_LANG_MENU:
            g_show_onb_lang_menu = !g_show_onb_lang_menu;
            break;
        case ACT_CLOSE_ONB_LANG_MENU:
            g_show_onb_lang_menu = 0;
            break;
        case ACT_SEEK_PITCH_PLOT:
        case ACT_SEEK_TRANSPORT:
            vga_close_popovers();
            vga_seek_from_mouse_x(act, g_mouse_x, 0);
            break;
        case ACT_SEEK_SEGMENT: {
            VGA_LOCK();
            double seg_t = (g_has_result && param >= 0 && param < g_res.n_segments) ? g_res.segments[param].t_start : -1.0;
            VGA_UNLOCK();
            if (seg_t >= 0.0) {
                vga_close_popovers();
                if (g_playing) vga_seek_or_start_playback(seg_t, 0);
                else vga_plat_start_playback_at(seg_t);
            }
            break;
        }
        case ACT_LIVE_START:
            if (g_analyzing) break;
            vga_close_popovers();
            if (!vga_plat_start_capture(g_mic_dev_idx)) {
                snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
            }
            break;
        case ACT_LIVE_STOP:
            if (g_analyzing) break;
            vga_close_popovers();
            vga_stop_live_and_analyze_gui();
            break;
        case ACT_LIVE_BACK:
            if (g_analyzing) break;
            vga_close_popovers();
            vga_plat_stop_capture();
            VGA_LOCK();
            g_live_len = 0;
            memset(&g_live_snap, 0, sizeof(g_live_snap));
            g_live_hist_n = 0;
            g_live_smooth_rms = 0.0;
            g_live_peak_lvl = 0.0;
            VGA_UNLOCK();
            g_mode = g_has_result ? MODE_RESULT : MODE_WELCOME;
            g_scroll_y = 0.0;
            break;
        case ACT_LIVE_PROMPT:
            if (param >= 0 && param <= 3) g_prompt_idx = param;
            g_show_prompt_menu = 0;
            break;
        case ACT_COPY_REPORT:
            vga_plat_copy_clipboard();
            break;
        case ACT_SET_LANG:
            g_show_onb_lang_menu = 0;
            g_show_hdr_lang_menu = 0;
            if (param >= 0 && param < VGA_NUM_LANGS) {
                ensure_scratch();
                VGA_LOCK();
                snprintf(g_lang, sizeof(g_lang), "%s", VGA_LANG_CODES[param]);
                if (g_has_active_drill) {
                    if (g_has_result && g_identity[0]) {
                        g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
                        int matched = 0;
                        for (int ci = 0; ci < g_sc->n_coach; ++ci) {
                            if (strcmp(g_sc->coach[ci].key, g_active_drill.key) == 0) {
                                g_active_drill = g_sc->coach[ci];
                                matched = 1;
                                break;
                            }
                        }
                        if (!matched) g_has_active_drill = 0;
                    } else {
                        g_has_active_drill = 0;
                    }
                }
                invalidate_md_cache_locked();
                VGA_UNLOCK();
                vga_plat_update_def_dev_labels(vga_ui(param, U_SYS_DEF));
                vga_plat_save_settings();
            }
            break;
        case ACT_SET_THEME:
            snprintf(g_theme, sizeof(g_theme), (param == 1) ? "light" : "dark");
            vga_plat_save_settings();
            break;
        case ACT_SET_EXPL:
            VGA_LOCK();
            if (param == 1) snprintf(g_expl, sizeof(g_expl), "beginner");
            else if (param == 2) snprintf(g_expl, sizeof(g_expl), "expert");
            else snprintf(g_expl, sizeof(g_expl), "combined");
            invalidate_md_cache_locked();
            VGA_UNLOCK();
            vga_plat_save_settings();
            break;
        case ACT_SET_MIC_PREV:
            if (g_in_dev_count > 1) g_mic_dev_idx = (g_mic_dev_idx + g_in_dev_count - 1) % g_in_dev_count;
            break;
        case ACT_SET_MIC_NEXT:
            if (g_in_dev_count > 1) g_mic_dev_idx = (g_mic_dev_idx + 1) % g_in_dev_count;
            break;
        case ACT_SET_OUT_PREV:
            if (g_out_dev_count > 1) g_out_dev_idx = (g_out_dev_idx + g_out_dev_count - 1) % g_out_dev_count;
            break;
        case ACT_SET_OUT_NEXT:
            if (g_out_dev_count > 1) g_out_dev_idx = (g_out_dev_idx + 1) % g_out_dev_count;
            break;
        case ACT_SET_BOOST:
            g_auto_boost = !g_auto_boost;
            vga_plat_save_settings();
            break;
        case ACT_SET_REFRESH_DEV:
            vga_plat_enumerate_devices();
            break;
        case ACT_SET_AUTOSTOP:
            g_auto_stop_s = param;
            vga_plat_save_settings();
            break;
        case ACT_SET_GATE:
            if (param >= 0 && param <= 2) {
                static const double gvals[3] = {0.70, 1.00, 1.45};
                g_gate_idx = param;
                g_gate = gvals[param];
                vga_plat_save_settings();
                if (g_has_result && (g_has_cached_audio || g_cached_from_take_pcm) && !g_live_active) {
                    vga_launch_reanalysis_with_gate();
                }
            }
            break;
        case ACT_SET_SCALE:
            g_ui_scale_pct = normalize_scale_pct(param);
            g_scroll_y = 0.0;
            vga_plat_save_settings();
            break;
        case ACT_CYCLE_EXPL: {
            VGA_LOCK();
            if (strcmp(g_expl, "beginner") == 0) snprintf(g_expl, sizeof(g_expl), "combined");
            else if (strcmp(g_expl, "combined") == 0) snprintf(g_expl, sizeof(g_expl), "expert");
            else snprintf(g_expl, sizeof(g_expl), "beginner");
            invalidate_md_cache_locked();
            int li = vga_lang_idx(g_lang);
            int ek = (strcmp(g_expl, "combined") == 0) ? U_EXPL_COMB
                   : ((strcmp(g_expl, "expert") == 0) ? U_EXPL_EXP : U_EXPL_BEG);
            VGA_UNLOCK();
            vga_plat_save_settings();
            char msg[128];
            snprintf(msg, sizeof(msg), "%s: %s", vga_desk_str(li, DS_MODE_TOAST), vga_ui(li, ek));
            vga_set_toast(msg, 0, 1800.0);
            break;
        }
        case ACT_DISMISS_DRILL:
            VGA_LOCK();
            g_has_active_drill = 0;
            VGA_UNLOCK();
            break;
        case ACT_RESET_SETTINGS: {
            int gate_changed = (g_gate_idx != 1);
            vga_plat_stop_playback();
            VGA_LOCK();
            g_play_pos_s = 0.0;
            snprintf(g_theme, sizeof(g_theme), "dark");
            snprintf(g_expl, sizeof(g_expl), "beginner");
            g_ui_scale_pct = 100;
            g_auto_boost = 1;
            g_auto_stop_s = 0;
            g_has_active_drill = 0;
            g_gate_idx = 1;
            g_gate = 1.00;
            g_scroll_y = 0.0;
            invalidate_md_cache_locked();
            int li_r = vga_lang_idx(g_lang);
            VGA_UNLOCK();
            vga_plat_save_settings();
            vga_set_toast(vga_desk_str(li_r, DS_RESET_TOAST), 0, 2200.0);
            if (gate_changed && g_has_result && (g_has_cached_audio || g_cached_from_take_pcm) && !g_live_active) {
                vga_launch_reanalysis_with_gate();
            }
            break;
        }
        case ACT_PRACTICE_LIVE:
            if (g_analyzing) break;
            vga_plat_stop_playback();
            vga_close_popovers();
            ensure_scratch();
            VGA_LOCK();
            if (g_has_result && g_identity[0]) {
                g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
                if (param >= 0 && param < g_sc->n_coach) {
                    g_active_drill = g_sc->coach[param];
                    g_has_active_drill = 1;
                    if (g_active_drill.suggested_prompt_idx >= 0 && g_active_drill.suggested_prompt_idx <= 3) {
                        g_prompt_idx = g_active_drill.suggested_prompt_idx;
                    }
                } else {
                    g_has_active_drill = 0;
                    if (param >= 0 && param <= 3) g_prompt_idx = param;
                }
            } else if (param >= 0 && param <= 3) {
                g_prompt_idx = param;
            }
            g_mode = MODE_LIVE;
            g_scroll_y = 0.0;
            VGA_UNLOCK();
            break;
        default:
            break;
    }
    vga_plat_request_redraw();
}

static int vga_tick_anim_20ms(double now) {
    int dirty = 0;
    if (g_mode == MODE_WELCOME && !vga_modal_active()) { g_anim_phase += 0.04; dirty = 1; }
    if (g_anim_result_t < 1.0) {
        g_anim_result_t += 0.06;
        if (g_anim_result_t > 1.0) g_anim_result_t = 1.0;
        dirty = 1;
    }
    if (g_analyzing || g_playing) dirty = 1;
    if (g_mode == MODE_LIVE && g_live_active) dirty = 1;
    else if (!g_live_active && (g_live_smooth_rms > 0.0005 || g_live_peak_lvl > 0.0005)) {
        VGA_LOCK();
        g_live_smooth_rms *= 0.80;
        g_live_peak_lvl   *= 0.80;
        if (g_live_smooth_rms < 0.0006) g_live_smooth_rms = 0.0;
        if (g_live_peak_lvl   < 0.0006) g_live_peak_lvl   = 0.0;
        VGA_UNLOCK();
        if (g_mode == MODE_LIVE) dirty = 1;
    }
    if (g_copied_until_ms > 0.0 && now >= g_copied_until_ms) { g_copied_until_ms = 0.0; dirty = 1; }
    VGA_LOCK();
    if (g_toast_until_ms > 0.0 && now >= g_toast_until_ms) { g_toast_until_ms = 0.0; g_toast_msg[0] = '\0'; dirty = 1; }
    int do_pending_re = (g_reanalyze_pending && !g_analyzing && !g_live_active);
    if (do_pending_re) g_reanalyze_pending = 0;
    VGA_UNLOCK();
    if (do_pending_re) {
        vga_launch_reanalysis_with_gate();
        dirty = 1;
    }
    return dirty;
}

static void vga_tick_live_100ms(void) {
    if (g_mode == MODE_LIVE && g_live_active) {
        VGA_LOCK();
        vga_eval_live_buffer(g_live_pcm, g_live_len, 44100, g_gate, &g_live_snap);
        if (g_live_hist_n >= LIVE_HIST_CAP) {
            memmove(g_live_hist, g_live_hist + 1, (LIVE_HIST_CAP - 1) * sizeof(LivePt));
            g_live_hist_n = LIVE_HIST_CAP - 1;
        }
        g_live_hist[g_live_hist_n].t = g_live_snap.elapsed_s;
        g_live_hist[g_live_hist_n].f0 = (g_live_snap.cur_f0 > 0.0) ? g_live_snap.cur_f0 : -1.0;
        g_live_hist[g_live_hist_n].rms = g_live_snap.level_rms;
        g_live_hist[g_live_hist_n].f_pct = (g_live_snap.voiced_count > 0) ? g_live_snap.overall_female_pct : 50.0;
        g_live_hist[g_live_hist_n].inst_pct = g_live_snap.cur_female_pct;
        g_live_hist_n++;
        double elapsed = g_live_snap.elapsed_s;
        VGA_UNLOCK();
        if ((g_auto_stop_s > 0 && elapsed >= (double)g_auto_stop_s) || elapsed >= 90.0) vga_stop_live_and_analyze_gui();
        else vga_plat_request_redraw();
    }
}

static void vga_on_pointer_move(int lmx, int lmy) {
    g_mouse_x = lmx;
    g_mouse_y = lmy;
    if (g_scrub_act == ACT_SEEK_PITCH_PLOT || g_scrub_act == ACT_SEEK_TRANSPORT) {
        if (abs(lmx - g_scrub_start_mx) >= 2) g_scrub_dragged = 1;
        if (g_scrub_dragged) vga_seek_from_mouse_x(g_scrub_act, lmx, 1);
    }
    int nh = find_hit_at(lmx, lmy);
    int over_chart = (g_mode == MODE_RESULT &&
                      (g_tab == TAB_OVERVIEW || g_tab == TAB_PITCH || g_tab == TAB_FORMANTS ||
                       (lmy >= g_header_h + 135 && lmy <= g_header_h + 228)));
    if (nh != g_hover_idx || over_chart) {
        g_hover_idx = nh;
        vga_plat_request_redraw();
    }
}

static void vga_on_pointer_leave(void) {
    g_hover_idx = -1;
    if (g_scrub_act == 0) g_down_idx = -1;
    g_mouse_x = -1;
    g_mouse_y = -1;
    vga_plat_request_redraw();
}

static void vga_on_pointer_down(int lmx, int lmy, int hidx) {
    g_mouse_x = lmx;
    g_mouse_y = lmy;
    if (hidx >= 0 && hidx < g_n_hits &&
        (g_hits[hidx].act == ACT_SEEK_PITCH_PLOT || g_hits[hidx].act == ACT_SEEK_TRANSPORT)) {
        g_scrub_act = g_hits[hidx].act;
        g_scrub_start_mx = lmx;
        g_scrub_dragged = 0;
        g_down_idx = -1;
        vga_close_popovers();
        vga_seek_from_mouse_x(g_scrub_act, lmx, 0);
        return;
    }
    g_down_idx = hidx;
    vga_plat_request_redraw();
}

static void vga_on_pointer_up(int lmx, int lmy) {
    if (g_scrub_act != 0) {
        int sa = g_scrub_act;
        int was_drag = g_scrub_dragged;
        g_scrub_act = 0;
        g_scrub_dragged = 0;
        if (was_drag) vga_seek_from_mouse_x(sa, lmx, 0);
        return;
    }
    int up_idx = find_hit_at(lmx, lmy);
    int d = g_down_idx;
    g_down_idx = -1;
    vga_plat_request_redraw();
    if (d >= 0 && up_idx == d && d < g_n_hits) {
        vga_trigger_action(g_hits[d].act, g_hits[d].param);
    }
}

static void vga_handle_scroll_notches(double dy_notches) {
    if (g_show_fdlg) {
        vga_plat_handle_fdlg_scroll(dy_notches);
        return;
    }
    if ((g_show_settings || g_show_help || g_show_onboarding) && !g_show_onb_lang_menu && g_modal_scroll_max > 0.0) {
        g_modal_scroll_y += dy_notches * 48.0;
        if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0;
        if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max;
        vga_plat_request_redraw();
        return;
    }
    if (!vga_modal_active() && g_scroll_max > 0.0) {
        g_scroll_y += dy_notches * 52.0;
        if (g_scroll_y < 0.0) g_scroll_y = 0.0;
        if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
        vga_plat_request_redraw();
    }
}

static void vga_handle_key(int vkey, int ctrl_down) {
    if (vkey == VKEY_ESCAPE) {
        if (g_show_fdlg) vga_trigger_action(ACT_FDLG_CLOSE, 0);
        else if (g_show_onb_lang_menu) { g_show_onb_lang_menu = 0; vga_plat_request_redraw(); }
        else if (g_show_onboarding) {
            if (g_identity_confirmed) {
                g_show_onboarding = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0;
                vga_plat_request_redraw();
            }
        }
        else if (g_show_export_menu) { g_show_export_menu = 0; vga_plat_request_redraw(); }
        else if (g_show_hdr_lang_menu) { g_show_hdr_lang_menu = 0; vga_plat_request_redraw(); }
        else if (g_show_take_menu) { g_show_take_menu = 0; vga_plat_request_redraw(); }
        else if (g_show_settings) { g_show_settings = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0; vga_plat_request_redraw(); }
        else if (g_show_help)     { g_show_help = 0; g_modal_scroll_y = 0.0; g_modal_scroll_max = 0.0; vga_plat_request_redraw(); }
        else if (g_show_prompt_menu) { g_show_prompt_menu = 0; vga_plat_request_redraw(); }
        else {
            VGA_LOCK();
            int has_banner = (g_toast_until_ms > 0.0 || g_error_msg[0] != '\0');
            VGA_UNLOCK();
            if (has_banner) vga_trigger_action(ACT_DISMISS_TOAST, 0);
            else if (g_mode == MODE_LIVE) vga_trigger_action(ACT_LIVE_BACK, 0);
        }
        return;
    }
    if (g_show_fdlg) {
        vga_plat_handle_fdlg_key(vkey);
        return;
    }
    if ((g_show_settings || g_show_help || g_show_onboarding) && !g_show_fdlg) {
        if (vkey == VKEY_UP)             vga_handle_scroll_notches(-1.0);
        else if (vkey == VKEY_DOWN)      vga_handle_scroll_notches(+1.0);
        else if (vkey == VKEY_PAGEUP)    { g_modal_scroll_y -= 220.0; if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0; vga_plat_request_redraw(); }
        else if (vkey == VKEY_PAGEDOWN)  { g_modal_scroll_y += 220.0; if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max; vga_plat_request_redraw(); }
        else if (vkey == VKEY_HOME)      { g_modal_scroll_y = 0.0; vga_plat_request_redraw(); }
        else if (vkey == VKEY_END)       { g_modal_scroll_y = g_modal_scroll_max; vga_plat_request_redraw(); }
        else if (vkey == VKEY_F1 && g_identity_confirmed) vga_trigger_action(ACT_OPEN_HELP, 0);
        return;
    }
    if (g_show_onboarding && !g_identity_confirmed) return;

    if (ctrl_down && vkey == VKEY_PLUS)  { vga_step_ui_scale(+1); return; }
    if (ctrl_down && vkey == VKEY_MINUS) { vga_step_ui_scale(-1); return; }
    if (ctrl_down && vkey == VKEY_ZERO)  { vga_step_ui_scale(0);  return; }
    if (ctrl_down && vkey == VKEY_O)     { vga_trigger_action(ACT_OPEN_FILE, 0); return; }
    if (ctrl_down && (vkey == VKEY_L || vkey == VKEY_R)) { vga_trigger_action(ACT_GO_LIVE, 0); return; }
    if (ctrl_down && vkey == VKEY_E) {
        if (!g_analyzing && !g_live_active && (g_has_result || g_play_n > 0 || g_live_len >= 4410)) {
            vga_trigger_action(ACT_TOGGLE_EXPORT_MENU, 0);
        }
        return;
    }
    if (ctrl_down && vkey == VKEY_C && g_has_result && !vga_modal_active()) {
        vga_trigger_action(ACT_COPY_REPORT, 0);
        return;
    }
    if ((vkey == VKEY_F1 || (!ctrl_down && vkey == VKEY_QUESTION)) && !(g_show_onboarding && !g_identity_confirmed)) {
        vga_trigger_action(ACT_OPEN_HELP, 0);
        return;
    }
    if (vkey == VKEY_SPACE && !vga_modal_active()) {
        if (g_mode == MODE_RESULT) { vga_toggle_audio_playback(); vga_plat_request_redraw(); }
        else if (g_mode == MODE_LIVE) { vga_trigger_action(g_live_active ? ACT_LIVE_STOP : ACT_LIVE_START, 0); }
        return;
    }
    if ((vkey == VKEY_LEFT || vkey == VKEY_RIGHT) && g_mode == MODE_RESULT && !vga_modal_active() && g_play_n > 0) {
        double step_s = ctrl_down ? 5.0 : 2.0;
        double cur_s = vga_get_play_pos_s();
        double tot_s = vga_play_total_dur_s();
        double tgt_s = vga_clamp(cur_s + ((vkey == VKEY_RIGHT) ? step_s : -step_s), 0.0, (tot_s > 0.04) ? (tot_s - 0.02) : 0.0);
        if (g_playing) vga_seek_or_start_playback(tgt_s, 0);
        else { VGA_LOCK(); g_play_pos_s = tgt_s; VGA_UNLOCK(); vga_plat_request_redraw(); }
        return;
    }
    if (!ctrl_down && !vga_modal_active() && g_mode == MODE_RESULT && g_n_takes >= 2 && (vkey == VKEY_LBRACKET || vkey == VKEY_RBRACKET)) {
        vga_trigger_action((vkey == VKEY_LBRACKET) ? ACT_TAKE_PREV : ACT_TAKE_NEXT, 0);
        return;
    }
    if (!ctrl_down && !vga_modal_active() && vkey >= VKEY_DIGIT_1 && vkey <= VKEY_DIGIT_5) {
        if (g_has_result) vga_trigger_action(ACT_TAB_SELECT, vkey - VKEY_DIGIT_1);
        return;
    }
    if ((g_mode == MODE_RESULT || g_mode == MODE_LIVE) && !vga_modal_active() && g_scroll_max > 0.0) {
        if (vkey == VKEY_UP)             vga_handle_scroll_notches(-1.1);
        else if (vkey == VKEY_DOWN)      vga_handle_scroll_notches(+1.1);
        else if (vkey == VKEY_PAGEUP)    { g_scroll_y -= 260.0; if (g_scroll_y < 0.0) g_scroll_y = 0.0; vga_plat_request_redraw(); }
        else if (vkey == VKEY_PAGEDOWN)  { g_scroll_y += 260.0; if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max; vga_plat_request_redraw(); }
        else if (vkey == VKEY_HOME)      { g_scroll_y = 0.0; vga_plat_request_redraw(); }
        else if (vkey == VKEY_END)       { g_scroll_y = g_scroll_max; vga_plat_request_redraw(); }
    }
}

/* 7. Unified CLI Runner (--cli, --json, --arrays, --help, --version) */
typedef struct {
    int cli_mode;
    int json_mode;
    int include_arrays;
    int self_test;
    int prefer_wl;
    int show_version;
    int show_help;
    int invalid_err;
    int has_lang;
    int has_expl;
    int has_scale;
    int has_identity;
    int has_gate;
    char lang[8];
    char expl[16];
    char identity[16];
    int scale_pct;
    int gate_idx;
    double gate;
    const char *input_path;
    const char *dump_dir;
} VgaCliArgs;

static void vga_print_cli_usage(const char *prog, const char *edition_name, int is_linux) {
    char *buf = (char *)calloc(1, 2048);
    if (!buf) return;
    const char *p = (prog && prog[0]) ? prog : "VoiceGenderAnalyzer";
    int n = snprintf(
        buf, 2048,
        "Voice Gender & Acoustic Analyzer %s (Author: N3K0CH1) - %s\n\n"
        "Usage:\n"
        "  %s [audio_file]                  Launch native Adwaita desktop GUI\n"
        "  %s --cli <audio_file> [options]  Run CLI analysis and print Markdown\n"
        "  %s --json <audio_file> [options] Run CLI analysis and print JSON\n\n"
        "Options:\n"
        "  --lang <code>        en, de, es, fr, it, pt, nl, pl, ru, ja, zh, ko, tr, uk, sv, id\n"
        "  --expl <mode>        beginner (default), combined, expert\n"
        "  --scale <pct>        100, 115, 125, 150, 175\n"
        "  --identity <id>      female, male, nonbinary\n"
        "  --noise-gate <mult>  0.70 (quiet), 1.00 (normal), 1.45 (noisy)\n"
        "  --arrays             Include full timeline/pitch/vowel arrays in --json\n"
        "%s"
        "  --version, --help    Show version / help\n",
        VGA_APP_VERSION, edition_name, p, p, p,
        is_linux
            ? "  --wayland            Prefer Pure Wayland backend\n"
              "  --self-test-gui      Verify native GUI rendering & exit\n"
              "  --dump-screenshots <dir> Save rendered verification frames (with --self-test-gui)\n"
            : ""
    );
    if (n > 0) vga_plat_write_stdout(buf, (size_t)n);
    free(buf);
}

static void vga_parse_cli_args(int argc, char **argv, VgaCliArgs *out) {
    memset(out, 0, sizeof(*out));
    int after_ddash = 0;
    for (int i = 1; i < argc; ++i) {
        const char *a = argv[i];
        if (!a || !a[0]) continue;
        if (after_ddash) {
            if (out->input_path) {
                vga_plat_write_stderr("Error: Multiple input files specified.\n");
                out->invalid_err = 1;
                return;
            }
            out->input_path = a;
            continue;
        }
        if (strcmp(a, "--") == 0) { after_ddash = 1; continue; }
        if (strcmp(a, "--cli") == 0) out->cli_mode = 1;
        else if (strcmp(a, "--json") == 0) out->json_mode = 1;
        else if (strcmp(a, "--arrays") == 0) out->include_arrays = 1;
        else if (strcmp(a, "--self-test-gui") == 0) out->self_test = 1;
        else if (strcmp(a, "--wayland") == 0) out->prefer_wl = 1;
        else if (strcmp(a, "--version") == 0 || strcmp(a, "-v") == 0) {
            out->show_version = 1;
            return;
        } else if (strcmp(a, "--help") == 0 || strcmp(a, "-h") == 0) {
            out->show_help = 1;
            return;
        } else if (strcmp(a, "--dump-screenshots") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing directory argument after --dump-screenshots.\n");
                out->invalid_err = 1;
                return;
            }
            out->dump_dir = argv[++i];
        } else if (strcmp(a, "--lang") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing language code after --lang.\n");
                out->invalid_err = 1;
                return;
            }
            const char *lv = argv[++i];
            int matched = -1;
            if (lv && lv[0] && lv[1]) {
                for (int k = 0; k < VGA_NUM_LANGS; ++k) {
                    const char *code = VGA_LANG_CODES[k];
                    unsigned char c0 = (unsigned char)lv[0], c1 = (unsigned char)lv[1];
                    if (c0 >= 'A' && c0 <= 'Z') c0 = (unsigned char)(c0 + 32);
                    if (c1 >= 'A' && c1 <= 'Z') c1 = (unsigned char)(c1 + 32);
                    if (c0 == (unsigned char)code[0] &&
                        c1 == (unsigned char)code[1] &&
                        (lv[2] == '\0' || lv[2] == '-' || lv[2] == '_')) {
                        matched = k;
                        break;
                    }
                }
            }
            if (matched < 0) {
                vga_plat_write_stderr("Error: Invalid --lang value (see --help for supported codes).\n");
                out->invalid_err = 1;
                return;
            }
            snprintf(out->lang, sizeof(out->lang), "%s", VGA_LANG_CODES[matched]);
            out->has_lang = 1;
        } else if (strcmp(a, "--expl") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing mode after --expl (expected beginner, combined, or expert).\n");
                out->invalid_err = 1;
                return;
            }
            const char *ev = argv[++i];
            if (strcmp(ev, "beginner") == 0 || strcmp(ev, "combined") == 0 || strcmp(ev, "expert") == 0) {
                snprintf(out->expl, sizeof(out->expl), "%s", ev);
                out->has_expl = 1;
            } else {
                vga_plat_write_stderr("Error: Invalid --expl value (expected beginner, combined, or expert).\n");
                out->invalid_err = 1;
                return;
            }
        } else if (strcmp(a, "--scale") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing percentage after --scale.\n");
                out->invalid_err = 1;
                return;
            }
            const char *sv = argv[++i];
            int sp = 0, s_ok = (sv[0] >= '0' && sv[0] <= '9');
            for (const char *q = sv; *q; ++q) {
                if (*q < '0' || *q > '9' || sp > 1000) { s_ok = 0; break; }
                sp = sp * 10 + (*q - '0');
            }
            if (!s_ok || sp < 50 || sp > 300) {
                vga_plat_write_stderr("Error: Invalid --scale value (expected 100, 115, 125, 150, or 175).\n");
                out->invalid_err = 1;
                return;
            }
            out->scale_pct = normalize_scale_pct(sp);
            out->has_scale = 1;
        } else if (strcmp(a, "--identity") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing value after --identity (expected female, male, or nonbinary).\n");
                out->invalid_err = 1;
                return;
            }
            const char *iv = argv[++i];
            if (strcmp(iv, "female") == 0 || strcmp(iv, "male") == 0 || strcmp(iv, "nonbinary") == 0) {
                snprintf(out->identity, sizeof(out->identity), "%s", iv);
                out->has_identity = 1;
            } else {
                vga_plat_write_stderr("Error: Invalid --identity value (expected female, male, or nonbinary).\n");
                out->invalid_err = 1;
                return;
            }
        } else if (strcmp(a, "--noise-gate") == 0) {
            if (i + 1 >= argc) {
                vga_plat_write_stderr("Error: Missing numeric multiplier after --noise-gate.\n");
                out->invalid_err = 1;
                return;
            }
            const char *gv_s = argv[++i];
            char *ep = NULL;
            double gv = strtod(gv_s, &ep);
            if (!gv_s[0] || !ep || *ep != '\0' || !isfinite(gv) || gv < 0.50 || gv > 2.00) {
                vga_plat_write_stderr("Error: Invalid --noise-gate value (expected 0.50 to 2.00).\n");
                out->invalid_err = 1;
                return;
            }
            out->gate = gv;
            out->gate_idx = (gv < 0.85) ? 0 : ((gv > 1.22) ? 2 : 1);
            out->has_gate = 1;
        } else if (a[0] == '-' && a[1] != '\0') {
            char ubuf[160];
            snprintf(ubuf, sizeof(ubuf), "Error: Unknown option '%.96s' (see --help).\n", a);
            vga_plat_write_stderr(ubuf);
            out->invalid_err = 1;
            return;
        } else {
            if (out->input_path) {
                vga_plat_write_stderr("Error: Multiple input files specified.\n");
                out->invalid_err = 1;
                return;
            }
            out->input_path = a;
        }
    }
    if (out->dump_dir && !out->self_test) {
        vga_plat_write_stderr("Error: --dump-screenshots requires --self-test-gui.\n");
        out->invalid_err = 1;
    }
}

static void vga_apply_cli_overrides(const VgaCliArgs *args) {
    if (!args) return;
    if (args->has_lang)     snprintf(g_lang, sizeof(g_lang), "%s", args->lang);
    if (args->has_expl)     snprintf(g_expl, sizeof(g_expl), "%s", args->expl);
    if (args->has_scale)    g_ui_scale_pct = args->scale_pct;
    if (args->has_identity) {
        snprintf(g_identity, sizeof(g_identity), "%s", args->identity);
        g_identity_confirmed = 1;
    }
    if (args->has_gate) {
        g_gate = args->gate;
        g_gate_idx = args->gate_idx;
    }
}

static int vga_run_cli_mode(const VgaCliArgs *args) {
    if (!args->input_path || !args->input_path[0]) {
        vga_plat_write_stderr("Error: Please provide an audio file path.\n");
        return 1;
    }
    char err[256] = "";
    if (!vga_sync_load_and_analyze_path(args->input_path, g_gate, err, sizeof(err))) {
        char *emsg = (char *)calloc(1, 360);
        if (emsg) {
            snprintf(emsg, 360, "Error: %s\n", err[0] ? err : "Could not decode or analyze audio file.");
            vga_plat_write_stderr(emsg);
            free(emsg);
        }
        return 1;
    }
    char *out = args->json_mode
        ? vga_format_json(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, args->include_arrays)
        : vga_format_markdown_ex(&g_res, g_lang, g_expl, g_identity, g_last_proc_ms, g_analysis_date);
    if (out) {
        size_t olen = strlen(out);
        vga_plat_write_stdout(out, olen);
        if (olen == 0 || out[olen - 1] != '\n') vga_plat_write_stdout("\n", 1);
        free(out);
    }
    vga_session_free_all();
    vga_free_audio_data(&g_cached_audio);
    g_has_cached_audio = 0;
    free(g_play_pcm_raw);   g_play_pcm_raw = NULL;
    free(g_play_pcm_boost); g_play_pcm_boost = NULL;
    g_play_n = 0;
    vga_free_result(&g_res);
    return 0;
}

#endif /* VGA_DESKTOP_CTRL_H */
