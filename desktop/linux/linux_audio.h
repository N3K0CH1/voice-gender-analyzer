#ifndef VGA_LINUX_AUDIO_H
#define VGA_LINUX_AUDIO_H

#include "linux_text_pango.h"

typedef struct {
    int ready;
    void *h_pa;
    void *h_pas;
    void *(*pa_mainloop_new)(void);
    void *(*pa_mainloop_get_api)(void *);
    int   (*pa_mainloop_iterate)(void *, int, int *);
    void  (*pa_mainloop_free)(void *);
    void *(*pa_context_new)(void *, const char *);
    int   (*pa_context_connect)(void *, const char *, int, void *);
    int   (*pa_context_get_state)(void *);
    void  (*pa_context_disconnect)(void *);
    void  (*pa_context_unref)(void *);
    void *(*pa_context_get_source_info_list)(void *, void *, void *);
    void *(*pa_context_get_sink_info_list)(void *, void *, void *);
    int   (*pa_operation_get_state)(void *);
    void  (*pa_operation_unref)(void *);

    void *(*pa_simple_new)(const char *, const char *, int, const char *, const char *, const void *, const void *, const void *, int *);
    void  (*pa_simple_free)(void *);
    int   (*pa_simple_read)(void *, void *, size_t, int *);
    int   (*pa_simple_write)(void *, const void *, size_t, int *);
    int   (*pa_simple_drain)(void *, int *);
    int   (*pa_simple_flush)(void *, int *);
} PulseApi;

typedef struct {
    int ready;
    void *h_alsa;
    int   (*snd_pcm_open)(void **, const char *, int, int);
    int   (*snd_pcm_close)(void *);
    int   (*snd_pcm_set_params)(void *, int, int, unsigned int, unsigned int, int, unsigned int);
    long  (*snd_pcm_readi)(void *, void *, unsigned long);
    long  (*snd_pcm_writei)(void *, const void *, unsigned long);
    int   (*snd_pcm_prepare)(void *);
    int   (*snd_pcm_recover)(void *, int, int);
    int   (*snd_pcm_drain)(void *);
    int   (*snd_pcm_drop)(void *);
    int   (*snd_device_name_hint)(int, const char *, void ***);
    char *(*snd_device_name_get_hint)(const void *, const char *);
    int   (*snd_device_name_free_hint)(void **);
} AlsaApi;

static PulseApi g_pa;
static AlsaApi  g_alsa;
static int g_audio_init_done = 0;

static void init_linux_audio_libs(void) {
    if (g_audio_init_done) return;
    g_audio_init_done = 1;

    static const char *const pa_libs[]  = {"libpulse.so.0", "libpulse.so"};
    static const char *const pas_libs[] = {"libpulse-simple.so.0", "libpulse-simple.so"};
    g_pa.h_pa  = try_dlopen_list(pa_libs, 2);
    g_pa.h_pas = try_dlopen_list(pas_libs, 2);
    if (g_pa.h_pa && g_pa.h_pas) {
        #define PSYM(h, s) *(void **)(&g_pa.s) = dlsym((h), #s)
        PSYM(g_pa.h_pa, pa_mainloop_new);
        PSYM(g_pa.h_pa, pa_mainloop_get_api);
        PSYM(g_pa.h_pa, pa_mainloop_iterate);
        PSYM(g_pa.h_pa, pa_mainloop_free);
        PSYM(g_pa.h_pa, pa_context_new);
        PSYM(g_pa.h_pa, pa_context_connect);
        PSYM(g_pa.h_pa, pa_context_get_state);
        PSYM(g_pa.h_pa, pa_context_disconnect);
        PSYM(g_pa.h_pa, pa_context_unref);
        PSYM(g_pa.h_pa, pa_context_get_source_info_list);
        PSYM(g_pa.h_pa, pa_context_get_sink_info_list);
        PSYM(g_pa.h_pa, pa_operation_get_state);
        PSYM(g_pa.h_pa, pa_operation_unref);
        PSYM(g_pa.h_pas, pa_simple_new);
        PSYM(g_pa.h_pas, pa_simple_free);
        PSYM(g_pa.h_pas, pa_simple_read);
        PSYM(g_pa.h_pas, pa_simple_write);
        PSYM(g_pa.h_pas, pa_simple_drain);
        PSYM(g_pa.h_pas, pa_simple_flush);
        #undef PSYM
        if (g_pa.pa_mainloop_new && g_pa.pa_context_new && g_pa.pa_simple_new &&
            g_pa.pa_simple_read && g_pa.pa_simple_write) {
            g_pa.ready = 1;
        }
    }

    static const char *const alsa_libs[] = {"libasound.so.2", "libasound.so"};
    g_alsa.h_alsa = try_dlopen_list(alsa_libs, 2);
    if (g_alsa.h_alsa) {
        #define ASYM(s) *(void **)(&g_alsa.s) = dlsym(g_alsa.h_alsa, #s)
        ASYM(snd_pcm_open);
        ASYM(snd_pcm_close);
        ASYM(snd_pcm_set_params);
        ASYM(snd_pcm_readi);
        ASYM(snd_pcm_writei);
        ASYM(snd_pcm_prepare);
        ASYM(snd_pcm_recover);
        ASYM(snd_pcm_drain);
        ASYM(snd_pcm_drop);
        ASYM(snd_device_name_hint);
        ASYM(snd_device_name_get_hint);
        ASYM(snd_device_name_free_hint);
        #undef ASYM
        if (g_alsa.snd_pcm_open && g_alsa.snd_pcm_set_params &&
            g_alsa.snd_pcm_readi && g_alsa.snd_pcm_writei) {
            g_alsa.ready = 1;
        }
    }
}

typedef struct { const char *name; uint32_t index; const char *description; } PaDevInfoHead;
typedef struct {
    int in_count;
    int out_count;
    char in_ids[16][128];
    char out_ids[16][128];
    char in_names[16][64];
    char out_names[16][64];
} LinuxEnumScratch;

static void pa_on_source(void *c, const void *info, int eol, void *ud) {
    (void)c;
    LinuxEnumScratch *es = (LinuxEnumScratch *)ud;
    if (eol || !info || !es || es->in_count >= 16) return;
    const PaDevInfoHead *h = (const PaDevInfoHead *)info;
    if (!h->name || !h->name[0]) return;
    size_t nl = strlen(h->name);
    if (nl > 8 && strcmp(h->name + nl - 8, ".monitor") == 0) return;
    snprintf(es->in_ids[es->in_count], 128, "%s", h->name);
    snprintf(es->in_names[es->in_count], 64, "%.60s", (h->description && h->description[0]) ? h->description : h->name);
    es->in_count++;
}

static void pa_on_sink(void *c, const void *info, int eol, void *ud) {
    (void)c;
    LinuxEnumScratch *es = (LinuxEnumScratch *)ud;
    if (eol || !info || !es || es->out_count >= 16) return;
    const PaDevInfoHead *h = (const PaDevInfoHead *)info;
    if (!h->name || !h->name[0]) return;
    snprintf(es->out_ids[es->out_count], 128, "%s", h->name);
    snprintf(es->out_names[es->out_count], 64, "%.60s", (h->description && h->description[0]) ? h->description : h->name);
    es->out_count++;
}

static void enumerate_linux_audio_devices(void) {
    init_linux_audio_libs();
    LinuxEnumScratch *es = (LinuxEnumScratch *)calloc(1, sizeof(LinuxEnumScratch));
    if (!es) return;
    int li = vga_lang_idx(g_lang);
    es->in_count = 1;
    snprintf(es->in_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));
    es->out_count = 1;
    snprintf(es->out_names[0], 64, "%s", vga_ui(li, U_SYS_DEF));

    int pa_enumerated = 0;
    if (g_pa.ready) {
        void *ml = g_pa.pa_mainloop_new();
        void *api = ml ? g_pa.pa_mainloop_get_api(ml) : NULL;
        void *ctx = api ? g_pa.pa_context_new(api, "VoiceGenderAnalyzer") : NULL;
        if (ctx && g_pa.pa_context_connect(ctx, NULL, 1 /* PA_CONTEXT_NOAUTOSPAWN */, NULL) >= 0) {
            void *op1 = NULL, *op2 = NULL;
            double t0 = linux_now_ms();
            int phase = 0;
            while (linux_now_ms() - t0 < 400.0) {
                int r = 0;
                g_pa.pa_mainloop_iterate(ml, 0, &r);
                int st = g_pa.pa_context_get_state(ctx);
                if (st == 5 || st == 6) break; /* FAILED / TERMINATED */
                if (st == 4 /* READY */) {
                    if (phase == 0) {
                        op1 = g_pa.pa_context_get_source_info_list(ctx, (void *)pa_on_source, es);
                        op2 = g_pa.pa_context_get_sink_info_list(ctx, (void *)pa_on_sink, es);
                        phase = 1;
                    } else if (phase == 1) {
                        int d1 = (!op1 || g_pa.pa_operation_get_state(op1) != 0);
                        int d2 = (!op2 || g_pa.pa_operation_get_state(op2) != 0);
                        if (d1 && d2) { pa_enumerated = 1; break; }
                    }
                }
                usleep(2000);
            }
            if (op1) g_pa.pa_operation_unref(op1);
            if (op2) g_pa.pa_operation_unref(op2);
            g_pa.pa_context_disconnect(ctx);
        }
        if (ctx) g_pa.pa_context_unref(ctx);
        if (ml) g_pa.pa_mainloop_free(ml);
    }

    if (!pa_enumerated && g_alsa.ready && g_alsa.snd_device_name_hint && g_alsa.snd_device_name_get_hint) {
        void **hints = NULL;
        if (g_alsa.snd_device_name_hint(-1, "pcm", &hints) == 0 && hints) {
            for (int i = 0; hints[i]; ++i) {
                char *name = g_alsa.snd_device_name_get_hint(hints[i], "NAME");
                char *desc = g_alsa.snd_device_name_get_hint(hints[i], "DESC");
                char *ioid = g_alsa.snd_device_name_get_hint(hints[i], "IOID");
                if (name && strcmp(name, "null") != 0 &&
                    (strncmp(name, "default", 7) == 0 || strncmp(name, "hw:", 3) == 0 ||
                     strncmp(name, "plughw:", 7) == 0 || strncmp(name, "pulse", 5) == 0 ||
                     strncmp(name, "pipewire", 8) == 0)) {
                    const char *lbl = desc ? desc : name;
                    if ((!ioid || strcmp(ioid, "Input") == 0) && es->in_count < 16) {
                        snprintf(es->in_ids[es->in_count], 128, "%s", name);
                        snprintf(es->in_names[es->in_count], 64, "%.60s", lbl);
                        for (char *q = es->in_names[es->in_count]; *q; ++q) if (*q == '\n') *q = ' ';
                        es->in_count++;
                    }
                    if ((!ioid || strcmp(ioid, "Output") == 0) && es->out_count < 16) {
                        snprintf(es->out_ids[es->out_count], 128, "%s", name);
                        snprintf(es->out_names[es->out_count], 64, "%.60s", lbl);
                        for (char *q = es->out_names[es->out_count]; *q; ++q) if (*q == '\n') *q = ' ';
                        es->out_count++;
                    }
                }
                free(name); free(desc); free(ioid);
            }
            g_alsa.snd_device_name_free_hint(hints);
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

typedef struct { int fmt; uint32_t rate; uint8_t ch; } PaSampleSpec;
typedef struct { uint32_t maxlength, tlength, prebuf, minreq, fragsize; } PaBufferAttr;

typedef struct {
    int n_samples;
    int sr;
    int dev_idx;
} PlayJob;

static void *playback_worker_thread(void *arg) {
    PlayJob *pj = (PlayJob *)arg;
    init_linux_audio_libs();
    char dev_buf[128] = "";
    VGA_LOCK();
    if (pj->dev_idx > 0 && pj->dev_idx < g_out_dev_count && g_out_dev_ids[pj->dev_idx][0]) {
        snprintf(dev_buf, sizeof(dev_buf), "%s", g_out_dev_ids[pj->dev_idx]);
    }
    VGA_UNLOCK();
    const char *dev = dev_buf[0] ? dev_buf : NULL;
    int played = 0;
    int natural_end = 0;
    int16_t *chunk_buf = (int16_t *)malloc(1024U * sizeof(int16_t));
    if (!chunk_buf) {
        VGA_LOCK();
        g_play_anchor_ms = 0.0;
        g_playing = 0;
        VGA_UNLOCK();
        free(pj);
        request_redraw();
        return NULL;
    }

    if (g_pa.ready) {
        PaSampleSpec ss = {3 /* PA_SAMPLE_S16LE */, (uint32_t)pj->sr, 1};
        PaBufferAttr ba = {0xFFFFFFFFU, 8192U, 0xFFFFFFFFU, 2048U, 0xFFFFFFFFU};
        int err = 0;
        void *s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1 /* PLAYBACK */, dev, "Playback", &ss, NULL, &ba, &err);
        if (!s) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, dev, "Playback", &ss, NULL, NULL, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, NULL, "Playback", &ss, NULL, &ba, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 1, NULL, "Playback", &ss, NULL, NULL, &err);
        if (s) {
            VGA_LOCK();
            int seen_gen = g_play_seek_gen;
            int pos = g_play_sample_idx;
            if (pos < 0) pos = 0;
            if (pos > pj->n_samples) pos = pj->n_samples;
            g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
            g_play_anchor_ms = linux_now_ms();
            VGA_UNLOCK();

            while (g_playing) {
                if (g_play_seek_gen != seen_gen) {
                    if (g_pa.pa_simple_flush) g_pa.pa_simple_flush(s, &err);
                    VGA_LOCK();
                    seen_gen = g_play_seek_gen;
                    pos = g_play_sample_idx;
                    if (pos < 0) pos = 0;
                    if (pos > pj->n_samples) pos = pj->n_samples;
                    g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                    g_play_anchor_ms = linux_now_ms();
                    VGA_UNLOCK();
                }
                if (pos >= pj->n_samples) {
                    if (g_playing) g_pa.pa_simple_drain(s, &err);
                    if (g_playing && g_play_seek_gen != seen_gen) continue;
                    natural_end = g_playing ? 1 : 0;
                    break;
                }
                int chunk = pj->n_samples - pos;
                if (chunk > 1024) chunk = 1024;
                VGA_LOCK();
                const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                if (ok_cp) memcpy(chunk_buf, src + pos, (size_t)chunk * sizeof(int16_t));
                VGA_UNLOCK();
                if (!ok_cp) break;
                if (g_pa.pa_simple_write(s, chunk_buf, (size_t)chunk * 2U, &err) < 0) {
                    natural_end = 1;
                    break;
                }
                pos += chunk;
            }
            if (!g_playing && g_pa.pa_simple_flush) g_pa.pa_simple_flush(s, &err);
            g_pa.pa_simple_free(s);
            played = 1;
        }
    }
    if (!played && g_alsa.ready) {
        void *pcm = NULL;
        const char *adev = dev ? dev : "default";
        if (g_alsa.snd_pcm_open(&pcm, adev, 0 /* PLAYBACK */, 0) < 0 && dev) {
            g_alsa.snd_pcm_open(&pcm, "default", 0, 0);
        }
        if (pcm) {
            if (g_alsa.snd_pcm_set_params(pcm, 2 /* S16_LE */, 3 /* RW_INTERLEAVED */, 1, (unsigned)pj->sr, 1, 80000) >= 0) {
                played = 1;
                VGA_LOCK();
                int seen_gen = g_play_seek_gen;
                int pos = g_play_sample_idx;
                if (pos < 0) pos = 0;
                if (pos > pj->n_samples) pos = pj->n_samples;
                g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                g_play_anchor_ms = linux_now_ms();
                VGA_UNLOCK();

                while (g_playing) {
                    if (g_play_seek_gen != seen_gen) {
                        if (g_alsa.snd_pcm_drop) g_alsa.snd_pcm_drop(pcm);
                        if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                        VGA_LOCK();
                        seen_gen = g_play_seek_gen;
                        pos = g_play_sample_idx;
                        if (pos < 0) pos = 0;
                        if (pos > pj->n_samples) pos = pj->n_samples;
                        g_play_anchor_pos_s = (pj->sr > 0) ? ((double)pos / (double)pj->sr) : 0.0;
                        g_play_anchor_ms = linux_now_ms();
                        VGA_UNLOCK();
                    }
                    if (pos >= pj->n_samples) {
                        if (g_playing && g_alsa.snd_pcm_drain) g_alsa.snd_pcm_drain(pcm);
                        if (g_playing && g_play_seek_gen != seen_gen) {
                            if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                            continue;
                        }
                        natural_end = g_playing ? 1 : 0;
                        break;
                    }
                    int chunk = pj->n_samples - pos;
                    if (chunk > 1024) chunk = 1024;
                    VGA_LOCK();
                    const int16_t *src = g_auto_boost ? g_play_pcm_boost : g_play_pcm_raw;
                    int ok_cp = (src && g_play_n == pj->n_samples && pos + chunk <= g_play_n);
                    if (ok_cp) memcpy(chunk_buf, src + pos, (size_t)chunk * sizeof(int16_t));
                    VGA_UNLOCK();
                    if (!ok_cp) break;
                    long w = g_alsa.snd_pcm_writei(pcm, chunk_buf, (unsigned long)chunk);
                    if (w < 0) {
                        if (g_alsa.snd_pcm_recover(pcm, (int)w, 1) < 0) break;
                    } else if (w == 0) {
                        usleep(2000);
                    } else pos += (int)w;
                }
                if (!g_playing && g_alsa.snd_pcm_drop) g_alsa.snd_pcm_drop(pcm);
            }
            g_alsa.snd_pcm_close(pcm);
        }
    }
    VGA_LOCK();
    if (natural_end || !played) g_play_pos_s = 0.0;
    g_play_anchor_ms = 0.0;
    g_playing = 0;
    VGA_UNLOCK();
    free(chunk_buf);
    free(pj);
    request_redraw();
    return NULL;
}

static void stop_audio_playback(void) {
    g_playing = 0;
    g_play_anchor_ms = 0.0;
    if (g_play_thread_ok) {
        pthread_join(g_play_thread, NULL);
        g_play_thread_ok = 0;
    }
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
    pj->n_samples = n; pj->sr = sr; pj->dev_idx = dev_idx;
    g_playing = 1;
    if (pthread_create(&g_play_thread, NULL, playback_worker_thread, pj) == 0) {
        g_play_thread_ok = 1;
    } else {
        g_playing = 0; free(pj);
    }
}


typedef struct {
    int16_t ibuf[1024];
    float   fbuf[1024];
} LiveCapScratch;

static void *live_capture_worker(void *arg) {
    int dev_idx = (int)(intptr_t)arg;
    char dev_buf[128] = "";
    VGA_LOCK();
    if (dev_idx > 0 && dev_idx < g_in_dev_count && g_in_dev_ids[dev_idx][0]) {
        snprintf(dev_buf, sizeof(dev_buf), "%s", g_in_dev_ids[dev_idx]);
    }
    VGA_UNLOCK();
    const char *dev = dev_buf[0] ? dev_buf : NULL;
    LiveCapScratch *cs = (LiveCapScratch *)malloc(sizeof(LiveCapScratch));
    if (!cs) {
        g_live_active = 0;
        request_redraw();
        return NULL;
    }

    if (g_pa.ready) {
        PaSampleSpec ss = {3 /* PA_SAMPLE_S16LE */, 44100, 1};
        PaBufferAttr ba = {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 2048};
        int err = 0;
        void *s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 2 /* RECORD */, dev, "Live Mic", &ss, NULL, &ba, &err);
        if (!s && dev) s = g_pa.pa_simple_new(NULL, "VoiceGenderAnalyzer", 2, NULL, "Live Mic", &ss, NULL, &ba, &err);
        if (s) {
            int cap_err = 0;
            while (g_live_active) {
                if (g_pa.pa_simple_read(s, cs->ibuf, sizeof(cs->ibuf), &err) < 0) {
                    cap_err = 1;
                    break;
                }
                for (int i = 0; i < 1024; ++i) cs->fbuf[i] = (float)cs->ibuf[i] * (1.0f / 32768.0f);
                vga_live_append_samples(cs->fbuf, 1024);
            }
            g_pa.pa_simple_free(s);
            free(cs);
            if (cap_err && g_live_active) {
                VGA_LOCK();
                snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
                g_live_active = 0;
                VGA_UNLOCK();
                request_redraw();
            }
            return NULL;
        }
    }
    if (g_alsa.ready) {
        void *pcm = NULL;
        const char *adev = dev ? dev : "default";
        if (g_alsa.snd_pcm_open(&pcm, adev, 1 /* CAPTURE */, 0) < 0 && dev) {
            g_alsa.snd_pcm_open(&pcm, "default", 1, 0);
        }
        if (pcm) {
            int cap_err = 0;
            if (g_alsa.snd_pcm_set_params(pcm, 2, 3, 1, 44100, 1, 60000) >= 0) {
                if (g_alsa.snd_pcm_prepare) g_alsa.snd_pcm_prepare(pcm);
                while (g_live_active) {
                    long r = g_alsa.snd_pcm_readi(pcm, cs->ibuf, 1024);
                    if (r < 0) {
                        if (g_alsa.snd_pcm_recover(pcm, (int)r, 1) < 0) {
                            cap_err = 1;
                            break;
                        }
                    } else if (r > 0) {
                        for (long i = 0; i < r; ++i) cs->fbuf[i] = (float)cs->ibuf[i] * (1.0f / 32768.0f);
                        vga_live_append_samples(cs->fbuf, (int)r);
                    } else {
                        usleep(2000);
                    }
                }
            } else {
                cap_err = 1;
            }
            g_alsa.snd_pcm_close(pcm);
            free(cs);
            if (cap_err && g_live_active) {
                VGA_LOCK();
                snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
                g_live_active = 0;
                VGA_UNLOCK();
                request_redraw();
            }
            return NULL;
        }
    }
    free(cs);
    VGA_LOCK();
    snprintf(g_error_msg, sizeof(g_error_msg), "%s", vga_ui(vga_lang_idx(g_lang), U_NO_MIC));
    VGA_UNLOCK();
    g_live_active = 0;
    request_redraw();
    return NULL;
}

static void stop_linux_capture(void) {
    g_live_active = 0;
    if (g_live_thread_ok) {
        pthread_join(g_live_thread, NULL);
        g_live_thread_ok = 0;
    }
}

static int start_linux_capture(int dev_idx) {
    init_linux_audio_libs();
    stop_linux_capture();
    stop_audio_playback();
    if (!g_pa.ready && !g_alsa.ready) return 0;

    VGA_LOCK();
    g_live_len = 0;
    memset(&g_live_snap, 0, sizeof(g_live_snap));
    g_live_hist_n = 0;
    g_live_smooth_rms = 0.0;
    g_live_peak_lvl = 0.0;
    VGA_UNLOCK();

    g_live_active = 1;
    if (pthread_create(&g_live_thread, NULL, live_capture_worker, (void *)(intptr_t)dev_idx) == 0) {
        g_live_thread_ok = 1;
        return 1;
    }
    g_live_active = 0;
    return 0;
}

/* -------------------------------------------------------------------------
   Async Analysis Pipeline (File Path & Stopped Live Recording)
   ------------------------------------------------------------------------- */

static void join_finished_analyze_thread(void) {
    if (g_analyze_thread_ok) {
        pthread_join(g_analyze_thread, NULL);
        g_analyze_thread_ok = 0;
    }
}

#endif /* VGA_LINUX_AUDIO_H */
