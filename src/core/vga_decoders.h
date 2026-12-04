#ifndef VGA_DECODERS_H
#define VGA_DECODERS_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

#ifndef VGA_MAX_ANALYSIS_SECONDS
#define VGA_MAX_ANALYSIS_SECONDS 90.0
#endif

#define MINIMP3_IMPLEMENTATION
#define MINIMP3_ONLY_MP3
#define MINIMP3_NO_SIMD
#define get_bits mp3dec_get_bits
#include "minimp3.h"
#undef get_bits

#define DR_FLAC_IMPLEMENTATION
#define DR_FLAC_NO_STDIO
#define DR_FLAC_NO_SIMD
#include "dr_flac.h"

#define STB_VORBIS_NO_STDIO
#define STB_VORBIS_NO_PUSHDATA_API
#include "stb_vorbis.c"

typedef struct {
    double *x44;
    double *x16;
    double *x12;
    double *x10;
    int n44;
    int n16;
    int n12;
    int n10;
    double total_duration_s;
    double analyzed_duration_s;
    int orig_sr;
    int orig_ch;
    int bit_rate;
    double orig_peak_dbfs;
    double orig_rms_dbfs;
    double clipped_pct;
    double snr_db;
    double gain_applied_db;
    int pre_denoised;
    char format_name[32];
    char codec[32];
} VgaAudioData;

static void vga_free_audio_data(VgaAudioData *a) {
    if (!a) return;
    free(a->x44);
    free(a->x16);
    free(a->x12);
    free(a->x10);
    memset(a, 0, sizeof(*a));
}

static uint16_t vga_rd_u16le(const uint8_t *p) {
    return (uint16_t)p[0] | ((uint16_t)p[1] << 8);
}

static uint32_t vga_rd_u32le(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int32_t vga_rd_i24le(const uint8_t *p) {
    uint32_t u = (uint32_t)p[0] | ((uint32_t)p[1] << 8) | ((uint32_t)p[2] << 16);
    if (u & 0x800000u) u |= 0xFF000000u;
    return (int32_t)u;
}

static int vga_eq_nocase_ext(const char *path, const char *ext) {
    if (!path || !ext) return 0;
    const char *dot = strrchr(path, '.');
    if (!dot) return 0;
    dot++;
    while (*dot && *ext) {
        char a = *dot++;
        char b = *ext++;
        if (a >= 'A' && a <= 'Z') a += 'a' - 'A';
        if (b >= 'A' && b <= 'Z') b += 'a' - 'A';
        if (a != b) return 0;
    }
    return (*dot == '\0' && *ext == '\0');
}

/* Blackman-windowed sinc anti-aliased resampler (zero-phase around fractional sample) */
static double *vga_resample_sinc(const float *in, int n_in, int sr_in, int sr_out, int *out_n) {
    if (out_n) *out_n = 0;
    if (!in || n_in <= 0 || sr_in <= 0 || sr_out <= 0) {
        return NULL;
    }
    if (sr_in == sr_out) {
        double *out = (double *)malloc((size_t)n_in * sizeof(double));
        if (!out) return NULL;
        for (int i = 0; i < n_in; ++i) out[i] = (double)in[i];
        if (out_n) *out_n = n_in;
        return out;
    }

    double ratio = (double)sr_in / (double)sr_out;
    double cutoff = (sr_out < sr_in) ? (0.45 * (double)sr_out / (double)sr_in) : 0.475;
    int half_taps = (sr_out < sr_in) ? (int)ceil(8.0 / (2.0 * cutoff)) : 20;
    if (half_taps < 6) half_taps = 6;
    if (half_taps > 96) half_taps = 96;

    int n_out = (int)floor((double)n_in / ratio);
    if (n_out <= 0) return NULL;
    double *out = (double *)malloc((size_t)n_out * sizeof(double));
    if (!out) return NULL;

    double two_fc = 2.0 * cutoff;
    for (int i = 0; i < n_out; ++i) {
        double center = (double)i * ratio;
        int c_idx = (int)floor(center);
        int j_start = c_idx - half_taps + 1;
        int j_end = c_idx + half_taps;
        if (j_start < 0) j_start = 0;
        if (j_end >= n_in) j_end = n_in - 1;

        double acc = 0.0;
        double wsum = 0.0;
        for (int j = j_start; j <= j_end; ++j) {
            double d = center - (double)j;
            double sinc_v;
            if (fabs(d) < 1e-9) {
                sinc_v = two_fc;
            } else {
                double x = M_PI * two_fc * d;
                sinc_v = two_fc * sin(x) / x;
            }
            /* Blackman window on [-half_taps, +half_taps] */
            double u = 0.5 + d / (2.0 * (double)half_taps);
            if (u < 0.0 || u > 1.0) continue;
            double win = 0.42 - 0.5 * cos(2.0 * M_PI * u) + 0.08 * cos(4.0 * M_PI * u);
            double w = sinc_v * win;
            acc += (double)in[j] * w;
            wsum += w;
        }
        out[i] = (wsum > 1e-12) ? (acc / wsum) : (double)in[(c_idx < n_in) ? c_idx : (n_in - 1)];
    }

    *out_n = n_out;
    return out;
}

static int vga_try_decode_wav(
    const uint8_t *buf, size_t len, float **out_mono, int *out_n,
    int *out_sr, int *out_ch, int *out_bitrate, double *out_total_dur,
    char *out_codec, int codec_cap
) {
    if (!buf || len < 44) return 0;
    if (memcmp(buf, "RIFF", 4) != 0 || memcmp(buf + 8, "WAVE", 4) != 0) return 0;

    int found_fmt = 0;
    uint16_t audio_fmt = 0, ch = 0, bits = 0, block_align = 0;
    uint32_t sr = 0, byte_rate = 0;
    const uint8_t *data_ptr = NULL;
    uint32_t data_len = 0;

    size_t pos = 12;
    while (pos + 8 <= len) {
        const uint8_t *ch_hdr = buf + pos;
        uint32_t ch_sz = vga_rd_u32le(ch_hdr + 4);
        pos += 8;
        if (pos > len) break;
        uint32_t avail = (uint32_t)((len - pos < (size_t)ch_sz) ? (len - pos) : (size_t)ch_sz);

        if (memcmp(ch_hdr, "fmt ", 4) == 0 && avail >= 16) {
            audio_fmt = vga_rd_u16le(buf + pos);
            ch = vga_rd_u16le(buf + pos + 2);
            sr = vga_rd_u32le(buf + pos + 4);
            byte_rate = vga_rd_u32le(buf + pos + 8);
            block_align = vga_rd_u16le(buf + pos + 12);
            bits = vga_rd_u16le(buf + pos + 14);
            if (audio_fmt == 0xFFFE && avail >= 26) {
                audio_fmt = vga_rd_u16le(buf + pos + 24);
            }
            found_fmt = 1;
        } else if (memcmp(ch_hdr, "data", 4) == 0 && avail > 0) {
            data_ptr = buf + pos;
            data_len = avail;
        }
        size_t adv = (size_t)ch_sz + (size_t)(ch_sz & 1u);
        if (adv > len - pos) break;
        pos += adv;
    }

    if (!found_fmt || !data_ptr || ch == 0 || sr == 0 || sr > 384000u || (audio_fmt != 1 && audio_fmt != 3)) {
        return 0;
    }
    if ((bits % 8u) != 0) return 0;

    int bps = bits / 8;
    if (bps != 1 && bps != 2 && bps != 3 && bps != 4 && !(audio_fmt == 3 && bps == 8)) {
        return 0;
    }
    int frame_bytes = (block_align >= ch * bps) ? block_align : (ch * bps);
    if (frame_bytes <= 0) return 0;

    size_t total_frames = (size_t)data_len / (size_t)frame_bytes;
    double total_dur = (double)total_frames / (double)sr;
    size_t max_frames = (size_t)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);
    int n_frames = (total_frames > max_frames) ? (int)max_frames : (int)total_frames;
    if (n_frames <= 0) return 0;

    float *mono = (float *)malloc((size_t)n_frames * sizeof(float));
    if (!mono) return 0;

    for (int f = 0; f < n_frames; ++f) {
        const uint8_t *fp = data_ptr + (size_t)f * (size_t)frame_bytes;
        double acc = 0.0;
        for (int c = 0; c < ch; ++c) {
            const uint8_t *sp = fp + (size_t)c * (size_t)bps;
            double v = 0.0;
            if (audio_fmt == 1) {
                if (bps == 1) {
                    v = ((double)sp[0] - 128.0) / 128.0;
                } else if (bps == 2) {
                    int16_t s16 = (int16_t)vga_rd_u16le(sp);
                    v = (double)s16 / 32768.0;
                } else if (bps == 3) {
                    v = (double)vga_rd_i24le(sp) / 8388608.0;
                } else if (bps == 4) {
                    int32_t s32 = (int32_t)vga_rd_u32le(sp);
                    v = (double)s32 / 2147483648.0;
                }
            } else { /* IEEE float */
                if (bps == 4) {
                    float f32;
                    memcpy(&f32, sp, 4);
                    v = (double)f32;
                } else if (bps == 8) {
                    double f64;
                    memcpy(&f64, sp, 8);
                    v = f64;
                }
            }
            if (!isfinite(v)) v = 0.0;
            if (v > 1.0) v = 1.0;
            if (v < -1.0) v = -1.0;
            acc += v;
        }
        mono[f] = (float)(acc / (double)ch);
    }

    *out_mono = mono;
    *out_n = n_frames;
    *out_sr = (int)sr;
    *out_ch = (int)ch;
    *out_bitrate = (int)(byte_rate * 8);
    *out_total_dur = total_dur;
    snprintf(out_codec, (size_t)codec_cap, "%s_%d", (audio_fmt == 3) ? "pcm_f" : "pcm_s", (int)bits);
    return 1;
}

static size_t vga_skip_id3v2(const uint8_t *buf, size_t len) {
    if (len >= 10 && buf[0] == 'I' && buf[1] == 'D' && buf[2] == '3' &&
        (buf[6] & 0x80) == 0 && (buf[7] & 0x80) == 0 && (buf[8] & 0x80) == 0 && (buf[9] & 0x80) == 0) {
        size_t sz = (((size_t)(buf[6] & 0x7f) << 21) | ((size_t)(buf[7] & 0x7f) << 14) |
                     ((size_t)(buf[8] & 0x7f) << 7) | (size_t)(buf[9] & 0x7f)) + 10;
        if (buf[5] & 0x10) sz += 10;
        if (sz < len) return sz;
    }
    return 0;
}

static int vga_try_decode_mp3(
    const uint8_t *buf, size_t len, const char *filename,
    float **out_mono, int *out_n, int *out_sr, int *out_ch,
    int *out_bitrate, double *out_total_dur, char *out_codec, int codec_cap
) {
    if (!buf || len < 16) return 0;
    size_t skip = vga_skip_id3v2(buf, len);
    int mp3_sync = (len >= 2 && buf[0] == 0xFF && (buf[1] & 0xE0) == 0xE0 && (buf[1] & 0x06) != 0);
    int looks_mp3 = (skip > 0) || mp3_sync || vga_eq_nocase_ext(filename, "mp3");
    if (!looks_mp3) return 0;

    mp3dec_t *mp3d = (mp3dec_t *)malloc(sizeof(mp3dec_t));
    mp3d_sample_t *pcm = (mp3d_sample_t *)malloc(MINIMP3_MAX_SAMPLES_PER_FRAME * sizeof(mp3d_sample_t));
    if (!mp3d || !pcm) {
        free(mp3d); free(pcm);
        return 0;
    }
    mp3dec_init(mp3d);
    mp3dec_frame_info_t info;

    size_t pos = skip;
    int sr = 0, ch = 0, bitrate_kbps = 0;
    size_t cap = 44100 * 16;
    float *mono = (float *)malloc(cap * sizeof(float));
    if (!mono) { free(mp3d); free(pcm); return 0; }
    size_t n_frames = 0;
    size_t max_frames = 0;
    int kbps_sum = 0, frame_cnt = 0;

    while (pos < len) {
        int left = (int)((len - pos > 0x7FFFFFFFUL) ? 0x7FFFFFFFUL : (len - pos));
        int samples = mp3dec_decode_frame(mp3d, buf + pos, left, pcm, &info);
        if (info.frame_bytes <= 0) break;
        pos += (size_t)info.frame_bytes;
        if (samples <= 0) continue;

        if (sr == 0 && info.hz > 0 && info.channels > 0) {
            sr = info.hz;
            ch = info.channels;
            max_frames = (size_t)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);
        }
        if (info.channels <= 0 || (sr > 0 && info.hz != sr)) continue;
        kbps_sum += info.bitrate_kbps;
        frame_cnt++;

        if (n_frames + (size_t)samples > cap) {
            size_t new_cap = cap * 2;
            while (new_cap < n_frames + (size_t)samples) new_cap *= 2;
            if (max_frames > 0 && new_cap > max_frames + 4096) new_cap = max_frames + 4096;
            float *nb = (float *)realloc(mono, new_cap * sizeof(float));
            if (!nb) { free(mono); free(mp3d); free(pcm); return 0; }
            mono = nb;
            cap = new_cap;
        }

        int use_samples = samples;
        if (max_frames > 0 && n_frames + (size_t)use_samples > max_frames) {
            use_samples = (int)(max_frames - n_frames);
        }
        for (int i = 0; i < use_samples; ++i) {
            double acc = 0.0;
            for (int c = 0; c < info.channels; ++c) {
                acc += (double)pcm[i * info.channels + c] / 32768.0;
            }
            mono[n_frames++] = (float)(acc / (double)info.channels);
        }
        if (max_frames > 0 && n_frames >= max_frames) {
            /* Decode up to 90s cleanly, estimate total duration from average bitrate */
            break;
        }
    }
    free(mp3d);
    free(pcm);

    if (n_frames == 0 || sr <= 0 || ch <= 0) {
        free(mono);
        return 0;
    }
    bitrate_kbps = (frame_cnt > 0) ? (kbps_sum / frame_cnt) : 128;
    double decoded_dur = (double)n_frames / (double)sr;
    double total_dur = decoded_dur;
    if (pos < len && bitrate_kbps > 0) {
        total_dur = (double)(len - skip) * 8.0 / ((double)bitrate_kbps * 1000.0);
        if (total_dur < decoded_dur) total_dur = decoded_dur;
    }

    *out_mono = mono;
    *out_n = (int)n_frames;
    *out_sr = sr;
    *out_ch = ch;
    *out_bitrate = bitrate_kbps * 1000;
    *out_total_dur = total_dur;
    snprintf(out_codec, (size_t)codec_cap, "mp3");
    return 1;
}

static int vga_try_decode_flac(
    const uint8_t *buf, size_t len, float **out_mono, int *out_n,
    int *out_sr, int *out_ch, int *out_bitrate, double *out_total_dur,
    char *out_codec, int codec_cap
) {
    if (!buf || len < 16 || memcmp(buf, "fLaC", 4) != 0) return 0;
    drflac *flac = drflac_open_memory(buf, len, NULL);
    if (!flac || flac->sampleRate == 0 || flac->channels == 0) {
        if (flac) drflac_close(flac);
        return 0;
    }

    uint64_t total_frames = flac->totalPCMFrameCount;
    uint64_t max_frames = (uint64_t)(VGA_MAX_ANALYSIS_SECONDS * (double)flac->sampleRate);
    size_t n_read_target = (size_t)((total_frames > 0 && total_frames < max_frames) ? total_frames : max_frames);
    if (n_read_target == 0) n_read_target = (size_t)max_frames;

    int ch = (int)flac->channels;
    const size_t chunk_frames = 4096;
    float *chunk_buf = (float *)malloc(chunk_frames * (size_t)ch * sizeof(float));
    float *mono = (float *)malloc(n_read_target * sizeof(float));
    if (!chunk_buf || !mono) {
        free(chunk_buf); free(mono); drflac_close(flac);
        return 0;
    }

    size_t got_total = 0;
    while (got_total < n_read_target) {
        size_t want = n_read_target - got_total;
        if (want > chunk_frames) want = chunk_frames;
        drflac_uint64 got = drflac_read_pcm_frames_f32(flac, (drflac_uint64)want, chunk_buf);
        if (got == 0) break;
        for (drflac_uint64 f = 0; f < got; ++f) {
            double acc = 0.0;
            for (int c = 0; c < ch; ++c) acc += (double)chunk_buf[f * (drflac_uint64)ch + (drflac_uint64)c];
            mono[got_total++] = (float)(acc / (double)ch);
        }
    }
    free(chunk_buf);

    if (got_total == 0) {
        free(mono);
        *out_mono = NULL;
        drflac_close(flac);
        return 0;
    }

    double total_dur = (total_frames > 0)
        ? ((double)total_frames / (double)flac->sampleRate)
        : ((double)got_total / (double)flac->sampleRate);

    *out_mono = mono;
    *out_n = (int)got_total;
    *out_sr = (int)flac->sampleRate;
    *out_ch = ch;
    *out_bitrate = (total_dur > 0.1) ? (int)((double)len * 8.0 / total_dur) : 0;
    *out_total_dur = total_dur;
    snprintf(out_codec, (size_t)codec_cap, "flac");
    drflac_close(flac);
    return 1;
}

static int vga_try_decode_ogg(
    const uint8_t *buf, size_t len, float **out_mono, int *out_n,
    int *out_sr, int *out_ch, int *out_bitrate, double *out_total_dur,
    char *out_codec, int codec_cap
) {
    if (!buf || len < 16 || len > 0x7FFFFFFFUL || memcmp(buf, "OggS", 4) != 0) return 0;
    int err = 0;
    stb_vorbis *v = stb_vorbis_open_memory(buf, (int)len, &err, NULL);
    if (!v) return 0;

    stb_vorbis_info info = stb_vorbis_get_info(v);
    int sr = info.sample_rate > 0 ? (int)info.sample_rate : 44100;
    int ch = info.channels > 0 ? info.channels : 1;
    uint32_t total_samples = stb_vorbis_stream_length_in_samples(v);
    int max_frames = (int)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);

    size_t cap = (total_samples > 0 && total_samples < (uint32_t)max_frames) ? (size_t)total_samples + 1024 : (size_t)max_frames;
    float *mono = (float *)malloc(cap * sizeof(float));
    if (!mono) { stb_vorbis_close(v); return 0; }

    int n_frames = 0;
    for (;;) {
        float **outputs = NULL;
        int n_ch = 0;
        int n_s = stb_vorbis_get_frame_float(v, &n_ch, &outputs);
        if (n_s <= 0 || n_ch <= 0 || !outputs) break;
        if ((size_t)(n_frames + n_s) > cap) {
            size_t new_cap = cap * 2;
            while (new_cap < (size_t)(n_frames + n_s)) new_cap *= 2;
            float *nb = (float *)realloc(mono, new_cap * sizeof(float));
            if (!nb) break;
            mono = nb;
            cap = new_cap;
        }
        for (int i = 0; i < n_s && n_frames < max_frames; ++i) {
            double acc = 0.0;
            for (int c = 0; c < n_ch; ++c) acc += (double)outputs[c][i];
            mono[n_frames++] = (float)(acc / (double)n_ch);
        }
        if (n_frames >= max_frames) break;
    }

    if (n_frames <= 0) {
        free(mono);
        *out_mono = NULL;
        stb_vorbis_close(v);
        return 0;
    }

    double total_dur = (total_samples > 0) ? ((double)total_samples / (double)sr) : ((double)n_frames / (double)sr);
    *out_mono = mono;
    *out_n = n_frames;
    *out_sr = sr;
    *out_ch = ch;
    *out_bitrate = (total_dur > 0.1) ? (int)((double)len * 8.0 / total_dur) : 0;
    *out_total_dur = total_dur;
    snprintf(out_codec, (size_t)codec_cap, "vorbis");
    stb_vorbis_close(v);
    return 1;
}

static int vga_cmp_double_asc(const void *a, const void *b) {
    double da = *(const double *)a;
    double db = *(const double *)b;
    return (da > db) - (da < db);
}

static inline double vga_soft_limit_095(double v) {
    double av = v < 0.0 ? -v : v;
    if (av <= 0.95) return v;
    double z = (av - 0.95) / 0.05;
    double e = (z > 20.0) ? 0.0 : exp(-2.0 * z);
    double lim = 0.95 + 0.05 * ((1.0 - e) / (1.0 + e));
    if (lim > 1.0) lim = 1.0;
    return (v < 0.0) ? -lim : lim;
}

static void vga_butterworth_hp70_f32(float *buf, int n, int sr) {
    if (!buf || n <= 0 || sr <= 160) return;
    double w0 = 2.0 * M_PI * 70.0 / (double)sr;
    if (w0 > M_PI * 0.45) w0 = M_PI * 0.45;
    double c = cos(w0), s = sin(w0);
    double alpha = s / (2.0 * 0.7071067811865475);
    double a0 = 1.0 + alpha;
    double b0 = ((1.0 + c) * 0.5) / a0;
    double b1 = (-(1.0 + c)) / a0;
    double b2 = ((1.0 + c) * 0.5) / a0;
    double a1 = (-2.0 * c) / a0;
    double a2 = (1.0 - alpha) / a0;
    double z1 = 0.0, z2 = 0.0;
    for (int i = 0; i < n; ++i) {
        double x = (double)buf[i];
        double y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        buf[i] = (float)y;
    }
}

static int vga_prepare_audio_from_pcm(
    const float *mono, int n_mono, int orig_sr, int orig_ch, int bit_rate,
    double total_dur, const char *fmt_name, const char *codec_name,
    VgaAudioData *out, char *err_buf, int err_cap
) {
    if (!out) return 0;
    memset(out, 0, sizeof(*out));
    int already_dn = (codec_name && strcmp(codec_name, "pcm_live_dn") == 0);
    if (already_dn) codec_name = "pcm_s16";
    if (!mono || n_mono <= 0 || orig_sr <= 0) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio decode failed or produced no samples.");
        return 0;
    }

    int max_orig = (int)(VGA_MAX_ANALYSIS_SECONDS * (double)orig_sr);
    int use_n = (n_mono > max_orig) ? max_orig : n_mono;
    double analyzed_dur = (double)use_n / (double)orig_sr;
    if (analyzed_dur < 0.25) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio is too short (%.2fs). At least 0.25s is needed.", analyzed_dur);
        return 0;
    }

    float *clean_mono = (float *)malloc((size_t)use_n * sizeof(float));
    if (!clean_mono) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory during audio preparation.");
        return 0;
    }

    double dc_mean = 0.0;
    int clipped_cnt = 0;
    for (int i = 0; i < use_n; ++i) {
        double v = isfinite(mono[i]) ? (double)mono[i] : 0.0;
        if (fabs(v) >= (32755.0 / 32768.0)) clipped_cnt++;
        clean_mono[i] = (float)v;
        dc_mean += v;
    }
    dc_mean /= (double)use_n;

    /* Measure raw AC levels before HPF, subtract DC, then apply 70 Hz 2nd-order Butterworth HPF unless already filtered */
    double orig_max_abs = 0.0, orig_sum_sq = 0.0;
    for (int i = 0; i < use_n; ++i) {
        double y = (double)clean_mono[i] - dc_mean;
        clean_mono[i] = (float)y;
        double av = fabs(y);
        if (av > orig_max_abs) orig_max_abs = av;
        orig_sum_sq += y * y;
    }
    if (!already_dn) {
        vga_butterworth_hp70_f32(clean_mono, use_n, orig_sr);
    }
    out->pre_denoised = already_dn ? 1 : 0;
    double max_abs = 0.0;
    for (int i = 0; i < use_n; ++i) {
        double av = fabs((double)clean_mono[i]);
        if (av > max_abs) max_abs = av;
    }
    if (!(max_abs >= 1e-5)) {
        free(clean_mono);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio contains only silence (peak amplitude < -100 dBFS).");
        return 0;
    }

    out->x44 = vga_resample_sinc(clean_mono, use_n, orig_sr, 44100, &out->n44);
    out->x16 = vga_resample_sinc(clean_mono, use_n, orig_sr, 16000, &out->n16);
    out->x12 = vga_resample_sinc(clean_mono, use_n, orig_sr, 12000, &out->n12);
    out->x10 = vga_resample_sinc(clean_mono, use_n, orig_sr, 10000, &out->n10);
    free(clean_mono);
    if (!out->x44 || !out->x16 || !out->x12 || !out->x10 || out->n16 < 4000) {
        vga_free_audio_data(out);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Resampling failed or audio too short.");
        return 0;
    }

    double rms_all = sqrt(orig_sum_sq / (double)use_n);
    out->orig_peak_dbfs = round(20.0 * log10(orig_max_abs > 1e-9 ? orig_max_abs : 1e-9) * 10.0) / 10.0;
    out->orig_rms_dbfs = round(20.0 * log10(rms_all > 1e-9 ? rms_all : 1e-9) * 10.0) / 10.0;
    out->clipped_pct = round((100.0 * (double)clipped_cnt / (double)use_n) * 1000.0) / 1000.0;

    /* SNR from sorted 20ms frame RMS (P90 / P05 avoids collapsing continuous speech) */
    int step = 320;
    int n_frm = (out->n16 - step) / step;
    double snr_db = 20.0;
    if (n_frm >= 10) {
        double *frm = (double *)malloc((size_t)n_frm * sizeof(double));
        if (frm) {
            for (int f = 0; f < n_frm; ++f) {
                double ss = 0.0;
                int s = f * step;
                for (int j = 0; j < step; ++j) {
                    double v = out->x16[s + j];
                    ss += v * v;
                }
                frm[f] = sqrt(ss / (double)step);
            }
            qsort(frm, (size_t)n_frm, sizeof(double), vga_cmp_double_asc);
            double p90 = frm[(int)(0.90 * (double)n_frm)];
            double p05 = frm[(int)(0.05 * (double)n_frm)];
            if (p90 < 1e-6) p90 = 1e-6;
            if (p05 < 1e-6) p05 = 1e-6;
            snr_db = 20.0 * log10(p90 / p05);
            if (snr_db < 0.0) snr_db = 0.0;
            if (snr_db > 60.0) snr_db = 60.0;
            free(frm);
        }
    }
    out->snr_db = round(snr_db * 10.0) / 10.0;

    double peak_scale_ref = max_abs;
    for (int i = 0; i < out->n44; ++i) {
        double av = fabs(out->x44[i]);
        if (av > peak_scale_ref) peak_scale_ref = av;
    }
    for (int i = 0; i < out->n16; ++i) {
        double av = fabs(out->x16[i]);
        if (av > peak_scale_ref) peak_scale_ref = av;
    }
    /* Impulse-resilient 99.5th-percentile magnitude normalization */
    int hist[256] = {0};
    for (int i = 0; i < out->n16; ++i) {
        double av = fabs(out->x16[i]);
        int b = (int)((av / peak_scale_ref) * 255.0);
        if (b < 0) b = 0;
        if (b > 255) b = 255;
        hist[b]++;
    }
    int target_cnt = (int)(0.995 * (double)out->n16);
    int cum = 0, p_bin = 255;
    for (int b = 0; b < 256; ++b) {
        cum += hist[b];
        if (cum >= target_cnt) { p_bin = b; break; }
    }
    double p995_abs = peak_scale_ref * ((double)(p_bin + 1) / 256.0);
    double norm_ref = fmax(p995_abs, 0.30 * peak_scale_ref);
    if (norm_ref < 1e-9) norm_ref = peak_scale_ref;
    double scale = 0.85 / norm_ref;
    out->gain_applied_db = round(20.0 * log10(scale) * 10.0) / 10.0;

    for (int i = 0; i < out->n44; ++i) out->x44[i] = vga_soft_limit_095(out->x44[i] * scale);
    for (int i = 0; i < out->n16; ++i) out->x16[i] = vga_soft_limit_095(out->x16[i] * scale);
    for (int i = 0; i < out->n12; ++i) out->x12[i] = vga_soft_limit_095(out->x12[i] * scale);
    for (int i = 0; i < out->n10; ++i) out->x10[i] = vga_soft_limit_095(out->x10[i] * scale);

    out->orig_sr = orig_sr;
    out->orig_ch = orig_ch;
    out->bit_rate = bit_rate;
    out->total_duration_s = round(((total_dur > 0.0) ? total_dur : analyzed_dur) * 100.0) / 100.0;
    out->analyzed_duration_s = round(analyzed_dur * 100.0) / 100.0;
    snprintf(out->format_name, sizeof(out->format_name), "%s", fmt_name ? fmt_name : "audio");
    snprintf(out->codec, sizeof(out->codec), "%s", codec_name ? codec_name : "pcm");
    return 1;
}

static int vga_decode_memory_file(
    const uint8_t *buf, size_t len, const char *filename,
    VgaAudioData *out, char *err_buf, int err_cap
) {
    float *mono = NULL;
    int n_mono = 0, sr = 0, ch = 0, bitrate = 0;
    double total_dur = 0.0;
    char fmt[32] = "unknown", codec[32] = "unknown";

    if (vga_try_decode_wav(buf, len, &mono, &n_mono, &sr, &ch, &bitrate, &total_dur, codec, sizeof(codec))) {
        snprintf(fmt, sizeof(fmt), "wav");
    } else if (vga_try_decode_flac(buf, len, &mono, &n_mono, &sr, &ch, &bitrate, &total_dur, codec, sizeof(codec))) {
        snprintf(fmt, sizeof(fmt), "flac");
    } else if (vga_try_decode_ogg(buf, len, &mono, &n_mono, &sr, &ch, &bitrate, &total_dur, codec, sizeof(codec))) {
        snprintf(fmt, sizeof(fmt), "ogg");
    } else if (vga_try_decode_mp3(buf, len, filename, &mono, &n_mono, &sr, &ch, &bitrate, &total_dur, codec, sizeof(codec))) {
        snprintf(fmt, sizeof(fmt), "mp3");
    } else {
        snprintf(err_buf, (size_t)err_cap, "Unsupported audio format (built-in native decoders support WAV, MP3, FLAC, OGG).");
        return 0;
    }

    int ok = vga_prepare_audio_from_pcm(mono, n_mono, sr, ch, bitrate, total_dur, fmt, codec, out, err_buf, err_cap);
    free(mono);
    return ok;
}

#endif
