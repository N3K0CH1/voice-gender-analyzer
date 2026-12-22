#ifndef VGA_WIN_AUDIO_H
#define VGA_WIN_AUDIO_H

#include "win_os_gdi.h"

#define LIVE_CHUNK_SAMPLES 4410
#define LIVE_NUM_HDRS      4

static HWAVEIN g_wave_in = NULL;
static WAVEHDR g_wave_hdrs[LIVE_NUM_HDRS];
static int16_t g_wave_bufs[LIVE_NUM_HDRS][LIVE_CHUNK_SAMPLES];
static float   g_winmm_fbuf[LIVE_CHUNK_SAMPLES];

typedef struct {
    int in_count;
    int out_count;
    uint32_t in_ids[16];
    uint32_t out_ids[16];
    char in_names[16][64];
    char out_names[16][64];
} WinEnumScratch;

static void enumerate_winmm_devices(void) {
    WinEnumScratch *es = (WinEnumScratch *)calloc(1, sizeof(WinEnumScratch));
    if (!es) return;
    int li = vga_lang_idx(g_lang);
    es->in_count = 1;
    es->in_ids[0] = WAVE_MAPPER;
    snprintf(es->in_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    uint32_t nin = __imp_waveInGetNumDevs();
    for (uint32_t i = 0; i < nin && es->in_count < 16; ++i) {
        WAVEINCAPSW caps;
        memset(&caps, 0, sizeof(caps));
        if (__imp_waveInGetDevCapsW(i, &caps, sizeof(caps)) == 0 && caps.szPname[0]) {
            caps.szPname[31] = 0;
            es->in_ids[es->in_count] = i;
            win_utf16_to_utf8(caps.szPname, es->in_names[es->in_count], 64);
            es->in_count++;
        }
    }

    es->out_count = 1;
    es->out_ids[0] = WAVE_MAPPER;
    snprintf(es->out_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    uint32_t nout = __imp_waveOutGetNumDevs();
    for (uint32_t i = 0; i < nout && es->out_count < 16; ++i) {
        WAVEOUTCAPSW caps;
        memset(&caps, 0, sizeof(caps));
        if (__imp_waveOutGetDevCapsW(i, &caps, sizeof(caps)) == 0 && caps.szPname[0]) {
            caps.szPname[31] = 0;
            es->out_ids[es->out_count] = i;
            win_utf16_to_utf8(caps.szPname, es->out_names[es->out_count], 64);
            es->out_count++;
        }
    }

    VGA_LOCK();
    g_in_dev_count = es->in_count;
    g_out_dev_count = es->out_count;
    memcpy(g_in_dev_ids, es->in_ids, sizeof(g_in_dev_ids));
    memcpy(g_out_dev_ids, es->out_ids, sizeof(g_out_dev_ids));
    memcpy(g_in_dev_names, es->in_names, sizeof(g_in_dev_names));
    memcpy(g_out_dev_names, es->out_names, sizeof(g_out_dev_names));
    if (g_mic_dev_idx < 0 || g_mic_dev_idx >= g_in_dev_count) g_mic_dev_idx = 0;
    if (g_out_dev_idx < 0 || g_out_dev_idx >= g_out_dev_count) g_out_dev_idx = 0;
    VGA_UNLOCK();
    free(es);
}

static HWAVEOUT g_active_hwo = NULL;
static int g_hwo_reset_busy = 0;

static void stop_win_audio_playback(uint32_t timeout_ms) {
    VGA_LOCK();
    g_playing = 0;
    g_play_anchor_ms = 0.0;
    HWAVEOUT hwo = g_active_hwo;
    if (hwo) g_hwo_reset_busy++;
    VGA_UNLOCK();
    if (hwo) {
        __imp_waveOutReset(hwo);
        VGA_LOCK();
        g_hwo_reset_busy--;
        VGA_UNLOCK();
    }
    if (g_play_thread) {
        __imp_WaitForSingleObject(g_play_thread, timeout_ms);
        __imp_CloseHandle(g_play_thread);
        g_play_thread = NULL;
    }
}

static void stop_audio_playback(void) {
    stop_win_audio_playback(2500U);
}

#define PLAY_CHUNK_SAMPLES 1024
#define PLAY_NUM_HDRS      4

static volatile int g_play_job_gen = 0;

typedef struct {
    int n_samples;
    int sr;
    int dev_idx;
    int job_gen;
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
        VGA_LOCK();
        if (pj->job_gen == g_play_job_gen) {
            g_playing = 0;
            g_play_anchor_ms = 0.0;
        }
        VGA_UNLOCK();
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
    VGA_LOCK();
    uint32_t dev_id = (pj->dev_idx >= 0 && pj->dev_idx < g_out_dev_count) ? g_out_dev_ids[pj->dev_idx] : WAVE_MAPPER;
    VGA_UNLOCK();
    if (__imp_waveOutOpen(&hwo, dev_id, &wfx, 0, 0, 0) != 0 && dev_id != WAVE_MAPPER) {
        __imp_waveOutOpen(&hwo, WAVE_MAPPER, &wfx, 0, 0, 0);
    }
    if (hwo) {
        VGA_LOCK();
        if (g_playing && pj->job_gen == g_play_job_gen) g_active_hwo = hwo;
        VGA_UNLOCK();
        played = 1;
        int prepared_count = 0;
        for (int i = 0; i < PLAY_NUM_HDRS; ++i) {
            ring->hdrs[i].lpData = (char *)ring->bufs[i];
            ring->hdrs[i].dwBufferLength = (uint32_t)(PLAY_CHUNK_SAMPLES * sizeof(int16_t));
            if (__imp_waveOutPrepareHeader(hwo, &ring->hdrs[i], sizeof(WAVEHDR)) == 0) {
                ring->prepared[i] = 1;
                prepared_count++;
            }
        }
        if (prepared_count > 0) {
            VGA_LOCK();
            int seen_gen = g_play_seek_gen;
            int pos = g_play_sample_idx;
            if (pos < 0) pos = 0;
            if (pos > pj->n_samples) pos = pj->n_samples;
            g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
            g_play_anchor_ms = win_now_ms();
            VGA_UNLOCK();

            while (g_playing && pj->job_gen == g_play_job_gen) {
                if (g_play_seek_gen != seen_gen) {
                    __imp_waveOutReset(hwo);
                    for (int i = 0; i < PLAY_NUM_HDRS; ++i) ring->queued[i] = 0;
                    VGA_LOCK();
                    seen_gen = g_play_seek_gen;
                    pos = g_play_sample_idx;
                    if (pos < 0) pos = 0;
                    if (pos > pj->n_samples) pos = pj->n_samples;
                    g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                    g_play_anchor_ms = win_now_ms();
                    VGA_UNLOCK();
                }

                int aborted = 0;
                for (int i = 0; i < PLAY_NUM_HDRS && pos < pj->n_samples && g_playing && pj->job_gen == g_play_job_gen; ++i) {
                    if (!ring->prepared[i]) continue;
                    if (ring->queued[i] && !(ring->hdrs[i].dwFlags & WHDR_DONE)) continue;
                    int chunk = pj->n_samples - pos;
                    if (chunk > PLAY_CHUNK_SAMPLES) chunk = PLAY_CHUNK_SAMPLES;
                    VGA_LOCK();
                    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                    int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                    if (ok_cp) memcpy(ring->bufs[i], src + pos, (size_t)chunk * sizeof(int16_t));
                    VGA_UNLOCK();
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
                        natural_end = (g_playing && pj->job_gen == g_play_job_gen) ? 1 : 0;
                        break;
                    }
                }
                __imp_Sleep(8U);
            }
        } else {
            played = 0;
        }

        VGA_LOCK();
        if (g_active_hwo == hwo) g_active_hwo = NULL;
        VGA_UNLOCK();
        __imp_waveOutReset(hwo);
        for (int spin = 0; spin < 500; ++spin) {
            VGA_LOCK();
            int busy = g_hwo_reset_busy;
            VGA_UNLOCK();
            if (busy <= 0) break;
            __imp_Sleep(1U);
        }
        for (int i = 0; i < PLAY_NUM_HDRS; ++i) {
            if (ring->prepared[i]) __imp_waveOutUnprepareHeader(hwo, &ring->hdrs[i], sizeof(WAVEHDR));
        }
        __imp_waveOutClose(hwo);
    }

    VGA_LOCK();
    int is_curr = (pj->job_gen == g_play_job_gen);
    if (is_curr) {
        if (natural_end || !played) g_play_pos_s = 0.0;
        g_play_anchor_ms = 0.0;
        g_playing = 0;
    }
    VGA_UNLOCK();
    free(ring);
    free(pj);
    if (is_curr && !g_shutting_down && g_hwnd) __imp_PostMessageA(g_hwnd, WM_APP_PLAY_DONE, 0, 0);
    return 0;
}

static void start_audio_playback_at(double start_sec) {
    if (g_analyzing) return;
    stop_audio_playback();
    VGA_LOCK();
    int n = g_play_n, sr = g_play_sr, dev_idx = g_out_dev_idx;
    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
    if (!src || n <= 0 || sr <= 0) {
        VGA_UNLOCK();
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
    VGA_UNLOCK();

    PlayJob *pj = (PlayJob *)calloc(1, sizeof(PlayJob));
    if (!pj) return;
    VGA_LOCK();
    int jgen = ++g_play_job_gen;
    g_playing = 1;
    VGA_UNLOCK();
    pj->n_samples = n; pj->sr = sr; pj->dev_idx = dev_idx; pj->job_gen = jgen;
    g_play_thread = __imp_CreateThread(NULL, 0, playback_worker_thread, pj, 0, NULL);
    if (!g_play_thread) { g_playing = 0; free(pj); }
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
    VGA_LOCK();
    g_live_len = 0;
    memset(&g_live_snap, 0, sizeof(g_live_snap));
    g_live_hist_n = 0;
    g_live_smooth_rms = 0.0;
    g_live_peak_lvl = 0.0;
    uint32_t dev_id = (dev_idx >= 0 && dev_idx < g_in_dev_count) ? g_in_dev_ids[dev_idx] : WAVE_MAPPER;
    VGA_UNLOCK();

    if (__imp_waveInGetNumDevs() == 0) return 0;

    WAVEFORMATEX wfx;
    memset(&wfx, 0, sizeof(wfx));
    wfx.wFormatTag = WAVE_FORMAT_PCM;
    wfx.nChannels = 1;
    wfx.nSamplesPerSec = 44100;
    wfx.wBitsPerSample = 16;
    wfx.nBlockAlign = 2;
    wfx.nAvgBytesPerSec = 88200;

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
    int queued_cnt = 0;
    for (int i = 0; i < LIVE_NUM_HDRS; ++i) {
        memset(&g_wave_hdrs[i], 0, sizeof(WAVEHDR));
        g_wave_hdrs[i].lpData = (char *)g_wave_bufs[i];
        g_wave_hdrs[i].dwBufferLength = (uint32_t)(LIVE_CHUNK_SAMPLES * sizeof(int16_t));
        if (__imp_waveInPrepareHeader(g_wave_in, &g_wave_hdrs[i], sizeof(WAVEHDR)) == 0 &&
            __imp_waveInAddBuffer(g_wave_in, &g_wave_hdrs[i], sizeof(WAVEHDR)) == 0) {
            queued_cnt++;
        }
    }
    if (queued_cnt == 0 || __imp_waveInStart(g_wave_in) != 0) {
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
