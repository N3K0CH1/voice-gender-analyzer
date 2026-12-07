#ifndef VGA_WIN_AUDIO_H
#define VGA_WIN_AUDIO_H

#include "win_os_gdi.h"

#define LIVE_CHUNK_SAMPLES 4410
#define LIVE_NUM_HDRS      4

static HWAVEIN g_wave_in = NULL;
static WAVEHDR g_wave_hdrs[LIVE_NUM_HDRS];
static int16_t g_wave_bufs[LIVE_NUM_HDRS][LIVE_CHUNK_SAMPLES];
static float   g_winmm_fbuf[LIVE_CHUNK_SAMPLES];

static void enumerate_winmm_devices(void) {
    int li = vga_lang_idx(g_lang);
    g_in_dev_count = 1;
    g_in_dev_ids[0] = WAVE_MAPPER;
    snprintf(g_in_dev_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    uint32_t nin = __imp_waveInGetNumDevs();
    for (uint32_t i = 0; i < nin && g_in_dev_count < 16; ++i) {
        WAVEINCAPSA caps;
        memset(&caps, 0, sizeof(caps));
        if (__imp_waveInGetDevCapsA(i, &caps, sizeof(caps)) == 0 && caps.szPname[0]) {
            g_in_dev_ids[g_in_dev_count] = i;
            snprintf(g_in_dev_names[g_in_dev_count++], 64, "%.60s", caps.szPname);
        }
    }
    if (g_mic_dev_idx < 0 || g_mic_dev_idx >= g_in_dev_count) g_mic_dev_idx = 0;

    g_out_dev_count = 1;
    g_out_dev_ids[0] = WAVE_MAPPER;
    snprintf(g_out_dev_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    uint32_t nout = __imp_waveOutGetNumDevs();
    for (uint32_t i = 0; i < nout && g_out_dev_count < 16; ++i) {
        WAVEOUTCAPSA caps;
        memset(&caps, 0, sizeof(caps));
        if (__imp_waveOutGetDevCapsA(i, &caps, sizeof(caps)) == 0 && caps.szPname[0]) {
            g_out_dev_ids[g_out_dev_count] = i;
            snprintf(g_out_dev_names[g_out_dev_count++], 64, "%.60s", caps.szPname);
        }
    }
    if (g_out_dev_idx < 0 || g_out_dev_idx >= g_out_dev_count) g_out_dev_idx = 0;
}

static void stop_audio_playback(void) {
    g_playing = 0;
    g_play_anchor_ms = 0.0;
    g_play_dur_s = 0.0;
    if (g_play_thread) {
        __imp_WaitForSingleObject(g_play_thread, 2500U);
        __imp_CloseHandle(g_play_thread);
        g_play_thread = NULL;
    }
}

#define PLAY_CHUNK_SAMPLES 1024
#define PLAY_NUM_HDRS      4

typedef struct {
    int n_samples;
    int sr;
    int dev_idx;
} PlayJob;

typedef struct {
    WAVEHDR hdrs[PLAY_NUM_HDRS];
    int16_t bufs[PLAY_NUM_HDRS][PLAY_CHUNK_SAMPLES];
    int     queued[PLAY_NUM_HDRS];
    int     prepared[PLAY_NUM_HDRS];
} WinPlayRing;

static uint32_t MSABI playback_worker_thread(void *arg) {
    PlayJob *pj = (PlayJob *)arg;
    WinPlayRing *ring = (WinPlayRing *)calloc(1, sizeof(WinPlayRing));
    if (!ring) {
        g_playing = 0;
        g_play_anchor_ms = 0.0;
        g_play_dur_s = 0.0;
        free(pj);
        return 0;
    }

    HWAVEOUT hwo = NULL;
    WAVEFORMATEX wfx;
    memset(&wfx, 0, sizeof(wfx));
    wfx.wFormatTag = WAVE_FORMAT_PCM;
    wfx.nChannels = 1;
    wfx.nSamplesPerSec = (uint32_t)pj->sr;
    wfx.wBitsPerSample = 16;
    wfx.nBlockAlign = 2;
    wfx.nAvgBytesPerSec = (uint32_t)pj->sr * 2U;

    int played = 0;
    int natural_end = 0;
    __imp_EnterCriticalSection(&g_cs);
    uint32_t dev_id = (pj->dev_idx >= 0 && pj->dev_idx < g_out_dev_count) ? g_out_dev_ids[pj->dev_idx] : WAVE_MAPPER;
    __imp_LeaveCriticalSection(&g_cs);
    if (__imp_waveOutOpen(&hwo, dev_id, &wfx, 0, 0, 0) != 0 && dev_id != WAVE_MAPPER) {
        __imp_waveOutOpen(&hwo, WAVE_MAPPER, &wfx, 0, 0, 0);
    }
    if (hwo) {
        played = 1;
        for (int i = 0; i < PLAY_NUM_HDRS; ++i) {
            ring->hdrs[i].lpData = (char *)ring->bufs[i];
            ring->hdrs[i].dwBufferLength = (uint32_t)(PLAY_CHUNK_SAMPLES * sizeof(int16_t));
            if (__imp_waveOutPrepareHeader(hwo, &ring->hdrs[i], sizeof(WAVEHDR)) == 0) {
                ring->prepared[i] = 1;
            }
        }

        __imp_EnterCriticalSection(&g_cs);
        int seen_gen = g_play_seek_gen;
        int pos = g_play_sample_idx;
        if (pos < 0) pos = 0;
        if (pos > pj->n_samples) pos = pj->n_samples;
        g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
        g_play_anchor_ms = win_now_ms();
        __imp_LeaveCriticalSection(&g_cs);

        while (g_playing) {
            if (g_play_seek_gen != seen_gen) {
                __imp_waveOutReset(hwo);
                for (int i = 0; i < PLAY_NUM_HDRS; ++i) ring->queued[i] = 0;
                __imp_EnterCriticalSection(&g_cs);
                seen_gen = g_play_seek_gen;
                pos = g_play_sample_idx;
                if (pos < 0) pos = 0;
                if (pos > pj->n_samples) pos = pj->n_samples;
                g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                g_play_anchor_ms = win_now_ms();
                __imp_LeaveCriticalSection(&g_cs);
            }

            int aborted = 0;
            for (int i = 0; i < PLAY_NUM_HDRS && pos < pj->n_samples && g_playing; ++i) {
                if (!ring->prepared[i]) continue;
                if (ring->queued[i] && !(ring->hdrs[i].dwFlags & WHDR_DONE)) continue;
                int chunk = pj->n_samples - pos;
                if (chunk > PLAY_CHUNK_SAMPLES) chunk = PLAY_CHUNK_SAMPLES;
                __imp_EnterCriticalSection(&g_cs);
                const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                if (ok_cp) memcpy(ring->bufs[i], src + pos, (size_t)chunk * sizeof(int16_t));
                __imp_LeaveCriticalSection(&g_cs);
                if (!ok_cp) { aborted = 1; break; }
                ring->hdrs[i].dwBufferLength = (uint32_t)chunk * 2U;
                ring->hdrs[i].dwFlags &= ~WHDR_DONE;
                if (__imp_waveOutWrite(hwo, &ring->hdrs[i], sizeof(WAVEHDR)) != 0) {
                    aborted = 1;
                    break;
                }
                ring->queued[i] = 1;
                pos += chunk;
            }
            if (aborted) break;

            if (pos >= pj->n_samples) {
                int all_done = 1;
                for (int i = 0; i < PLAY_NUM_HDRS; ++i) {
                    if (ring->queued[i] && !(ring->hdrs[i].dwFlags & WHDR_DONE)) {
                        all_done = 0;
                        break;
                    }
                }
                if (all_done && g_play_seek_gen == seen_gen) {
                    natural_end = g_playing ? 1 : 0;
                    break;
                }
            }
            __imp_Sleep(8U);
        }

        __imp_waveOutReset(hwo);
        for (int i = 0; i < PLAY_NUM_HDRS; ++i) {
            if (ring->prepared[i]) __imp_waveOutUnprepareHeader(hwo, &ring->hdrs[i], sizeof(WAVEHDR));
        }
        __imp_waveOutClose(hwo);
    }

    __imp_EnterCriticalSection(&g_cs);
    if (natural_end || !played) g_play_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_playing = 0;
    g_play_dur_s = 0.0;
    __imp_LeaveCriticalSection(&g_cs);
    free(ring);
    free(pj);
    if (!g_shutting_down && g_hwnd) __imp_PostMessageA(g_hwnd, WM_APP_PLAY_DONE, 0, 0);
    return 0;
}

static void start_audio_playback_at(double start_sec) {
    if (g_analyzing) return;
    stop_audio_playback();
    __imp_EnterCriticalSection(&g_cs);
    int n = g_play_n, sr = g_play_sr, dev_idx = g_out_dev_idx;
    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
    if (!src || n <= 0 || sr <= 0) {
        __imp_LeaveCriticalSection(&g_cs);
        return;
    }
    double tot = (double)n / (double)sr;
    double cl_s = vga_clamp(start_sec, 0.0, (tot > 0.04) ? (tot - 0.02) : 0.0);
    int s_idx = (int)(cl_s * (double)sr + 0.5);
    if (s_idx < 0) s_idx = 0;
    if (s_idx >= n) s_idx = n - 1;
    g_play_sample_idx = s_idx;
    g_play_pos_s = cl_s;
    g_play_anchor_pos_s = cl_s;
    g_play_anchor_ms = 0.0;
    g_play_seek_gen++;
    __imp_LeaveCriticalSection(&g_cs);

    PlayJob *pj = (PlayJob *)calloc(1, sizeof(PlayJob));
    if (!pj) return;
    pj->n_samples = n; pj->sr = sr; pj->dev_idx = dev_idx;
    g_play_t0_ms = win_now_ms();
    g_play_dur_s = tot;
    g_playing = 1;
    g_play_thread = __imp_CreateThread(NULL, 0, playback_worker_thread, pj, 0, NULL);
    if (!g_play_thread) { g_playing = 0; g_play_dur_s = 0.0; free(pj); }
}

static void stop_winmm_capture(void) {
    g_live_active = 0;
    if (g_wave_in) {
        __imp_waveInStop(g_wave_in);
        __imp_waveInReset(g_wave_in);
        for (int i = 0; i < LIVE_NUM_HDRS; ++i) {
            __imp_waveInUnprepareHeader(g_wave_in, &g_wave_hdrs[i], sizeof(WAVEHDR));
        }
        __imp_waveInClose(g_wave_in);
        g_wave_in = NULL;
    }
}

static int start_winmm_capture(int dev_idx) {
    stop_winmm_capture();
    stop_audio_playback();
    if (!g_hwnd) return 0;
    __imp_EnterCriticalSection(&g_cs);
    g_live_len = 0;
    memset(&g_live_snap, 0, sizeof(g_live_snap));
    g_live_hist_n = 0;
    g_live_smooth_rms = 0.0;
    g_live_peak_lvl = 0.0;
    __imp_LeaveCriticalSection(&g_cs);

    if (__imp_waveInGetNumDevs() == 0) return 0;

    WAVEFORMATEX wfx;
    memset(&wfx, 0, sizeof(wfx));
    wfx.wFormatTag = WAVE_FORMAT_PCM;
    wfx.nChannels = 1;
    wfx.nSamplesPerSec = 44100;
    wfx.wBitsPerSample = 16;
    wfx.nBlockAlign = 2;
    wfx.nAvgBytesPerSec = 88200;

    uint32_t dev_id = (dev_idx >= 0 && dev_idx < g_in_dev_count) ? g_in_dev_ids[dev_idx] : WAVE_MAPPER;
    if (__imp_waveInOpen(&g_wave_in, dev_id, &wfx, (uint64_t)g_hwnd, 0, CALLBACK_WINDOW) != 0) {
        if (dev_id != WAVE_MAPPER) {
            if (__imp_waveInOpen(&g_wave_in, WAVE_MAPPER, &wfx, (uint64_t)g_hwnd, 0, CALLBACK_WINDOW) != 0) {
                g_wave_in = NULL;
                return 0;
            }
        } else {
            g_wave_in = NULL;
            return 0;
        }
    }

    g_live_active = 1;
    for (int i = 0; i < LIVE_NUM_HDRS; ++i) {
        memset(&g_wave_hdrs[i], 0, sizeof(WAVEHDR));
        g_wave_hdrs[i].lpData = (char *)g_wave_bufs[i];
        g_wave_hdrs[i].dwBufferLength = (uint32_t)(LIVE_CHUNK_SAMPLES * sizeof(int16_t));
        __imp_waveInPrepareHeader(g_wave_in, &g_wave_hdrs[i], sizeof(WAVEHDR));
        __imp_waveInAddBuffer(g_wave_in, &g_wave_hdrs[i], sizeof(WAVEHDR));
    }
    if (__imp_waveInStart(g_wave_in) != 0) {
        stop_winmm_capture();
        return 0;
    }
    return 1;
}

static void join_finished_win_analyze_thread(uint32_t timeout_ms) {
    if (g_analyze_thread) {
        __imp_WaitForSingleObject(g_analyze_thread, timeout_ms);
        __imp_CloseHandle(g_analyze_thread);
        g_analyze_thread = NULL;
    }
}

#endif /* VGA_WIN_AUDIO_H */
