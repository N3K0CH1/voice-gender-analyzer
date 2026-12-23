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

#ifndef VGA_NO_DECODER_IMPL
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-function"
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
#define DR_FLAC_BUFFER_SIZE 1024
#include "dr_flac.h"

#define STB_VORBIS_NO_STDIO
#define STB_VORBIS_NO_PUSHDATA_API
#include "stb_vorbis.c"

#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#endif
/* Prevent stb_vorbis.c internal single-letter/helper macros from polluting downstream TUs */
#undef C
#undef L
#undef R
#undef CHECK
#undef DECODE
#undef EOP
#undef TRUE
#undef FALSE
#endif /* VGA_NO_DECODER_IMPL */

#if defined(__x86_64__) && !defined(__SANITIZE_ADDRESS__)
/* Touch stack in <=1 KB increments before third-party decoders (minimp3/dr_flac/stb_vorbis)
   so freestanding Windows (-mno-stack-arg-probe) commits guard pages safely with 0 chkstk. */
static int __attribute__((noinline)) vga_pretouch_stack_step(int depth) {
    volatile uint8_t probe[1024];
    probe[0] = (uint8_t)depth;
    probe[1023] = (uint8_t)(depth ^ 0x5AU);
    int acc = (depth > 1) ? vga_pretouch_stack_step(depth - 1) : 0;
    return acc + (int)probe[0] + (int)probe[1023];
}
static inline void vga_pretouch_decoder_stack(void) {
    (void)vga_pretouch_stack_step(24);
}
#else
static inline void vga_pretouch_decoder_stack(void) {}
#endif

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

static uint64_t vga_rd_u64le(const uint8_t *p) {
    return (uint64_t)vga_rd_u32le(p) | ((uint64_t)vga_rd_u32le(p + 4) << 32);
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

static double vga_decode_alaw_byte(uint8_t a_val) {
    a_val ^= 0x55U;
    int t = (int)(a_val & 0x0FU) << 4;
    int seg = ((unsigned)a_val & 0x70U) >> 4;
    if (seg == 0) t += 8;
    else if (seg == 1) t += 0x108;
    else { t += 0x108; t <<= (seg - 1); }
    int pcm = (a_val & 0x80U) ? t : -t;
    return (double)pcm / 32768.0;
}

static double vga_decode_ulaw_byte(uint8_t u_val) {
    u_val = (uint8_t)(~u_val);
    int t = (((int)(u_val & 0x0FU) << 3) + 0x84) << (((unsigned)u_val & 0x70U) >> 4);
    int pcm = (u_val & 0x80U) ? (0x84 - t) : (t - 0x84);
    return (double)pcm / 32768.0;
}

/* Blackman-windowed sinc anti-aliased resampler using precomputed 2048-subdivision LUT */
static double *vga_resample_sinc_f64(const double *in_f64, const float *in_f32, int n_in, int sr_in, int sr_out, int *out_n) {
    if (out_n) *out_n = 0;
    if ((!in_f64 && !in_f32) || n_in <= 0 || n_in > 40000000 || sr_in <= 0 || sr_out <= 0) {
        return NULL;
    }
    if (sr_in == sr_out) {
        double *out = (double *)malloc((size_t)n_in * sizeof(double));
        if (!out) return NULL;
        if (in_f64) {
            for (int i = 0; i < n_in; ++i) {
                double v = in_f64[i];
                out[i] = (isfinite(v) && fabs(v) >= 1e-30) ? v : 0.0;
            }
        } else {
            for (int i = 0; i < n_in; ++i) {
                double v = (double)in_f32[i];
                out[i] = (isfinite(v) && fabs(v) >= 1e-30) ? v : 0.0;
            }
        }
        if (out_n) *out_n = n_in;
        return out;
    }

    double ratio = (double)sr_in / (double)sr_out;
    double cutoff = (sr_out < sr_in) ? (0.45 * (double)sr_out / (double)sr_in) : 0.475;
    int half_taps = (sr_out < sr_in) ? (int)ceil(8.0 / (2.0 * cutoff)) : 20;
    if (half_taps < 6) half_taps = 6;
    if (half_taps > 256) half_taps = 256;

    double n_out_f = floor((double)n_in * (double)sr_out / (double)sr_in + 1e-9);
    if (!isfinite(n_out_f) || n_out_f < 1.0 || n_out_f > 40000000.0) return NULL;
    int n_out = (int)n_out_f;
    double *out = (double *)malloc((size_t)n_out * sizeof(double));
    if (!out) return NULL;

    const int n_sub = 2048;
    int tbl_len = half_taps * n_sub + 2;
    double *ktbl = (double *)malloc((size_t)tbl_len * sizeof(double));
    if (!ktbl) { free(out); return NULL; }

    double two_fc = 2.0 * cutoff;
    double inv_sub = 1.0 / (double)n_sub;
    double inv_two_ht = 1.0 / (2.0 * (double)half_taps);
    for (int k = 0; k < tbl_len; ++k) {
        double d = (double)k * inv_sub;
        if (d > (double)half_taps) {
            ktbl[k] = 0.0;
            continue;
        }
        double sinc_v;
        if (d < 1e-9) {
            sinc_v = two_fc;
        } else {
            double x = M_PI * two_fc * d;
            sinc_v = two_fc * sin(x) / x;
        }
        double u = 0.5 + d * inv_two_ht;
        double win = 0.42 - 0.5 * cos(2.0 * M_PI * u) + 0.08 * cos(4.0 * M_PI * u);
        ktbl[k] = sinc_v * win;
    }

    double sub_scale = (double)n_sub;
    int max_k = half_taps * n_sub;
    for (int i = 0; i < n_out; ++i) {
        double center = (double)i * ratio;
        int c_idx = (int)center;
        int j_start = c_idx - half_taps + 1;
        int j_end = c_idx + half_taps;
        if (j_start < 0) j_start = 0;
        if (j_end >= n_in) j_end = n_in - 1;

        double acc = 0.0;
        double wsum = 0.0;
        if (in_f64) {
            for (int j = j_start; j <= j_end; ++j) {
                double ad = fabs(center - (double)j) * sub_scale;
                int ki = (int)ad;
                if (ki >= max_k) continue;
                double frac = ad - (double)ki;
                double w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                acc += in_f64[j] * w;
                wsum += w;
            }
        } else {
            for (int j = j_start; j <= j_end; ++j) {
                double ad = fabs(center - (double)j) * sub_scale;
                int ki = (int)ad;
                if (ki >= max_k) continue;
                double frac = ad - (double)ki;
                double w = ktbl[ki] + frac * (ktbl[ki + 1] - ktbl[ki]);
                acc += (double)in_f32[j] * w;
                wsum += w;
            }
        }
        int fb_idx = (c_idx < n_in) ? c_idx : (n_in - 1);
        double fb = in_f64 ? in_f64[fb_idx] : (double)in_f32[fb_idx];
        double val = (wsum > 1e-12) ? (acc / wsum) : fb;
        out[i] = (isfinite(val) && fabs(val) >= 1e-30) ? val : 0.0;
    }

    free(ktbl);
    if (out_n) *out_n = n_out;
    return out;
}

static double *vga_resample_sinc(const float *in, int n_in, int sr_in, int sr_out, int *out_n) {
    return vga_resample_sinc_f64(NULL, in, n_in, sr_in, sr_out, out_n);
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
    struct { const uint8_t *ptr; uint32_t len; } data_spans[32];
    int n_data_spans = 0;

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
            if (audio_fmt == 0xFFFE) {
                static const uint8_t ks_guid_tail[14] = {
                    0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00,
                    0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71
                };
                if (avail >= 40) {
                    if (memcmp(buf + pos + 26, ks_guid_tail, 14) == 0) {
                        audio_fmt = vga_rd_u16le(buf + pos + 24);
                    }
                }
            }
            found_fmt = 1;
        } else if (memcmp(ch_hdr, "data", 4) == 0 && avail > 0 && n_data_spans < 32) {
            data_spans[n_data_spans].ptr = buf + pos;
            data_spans[n_data_spans].len = avail;
            n_data_spans++;
        }
        size_t rem = len - pos;
        if ((uint64_t)ch_sz >= (uint64_t)rem) break;
        size_t adv = (size_t)ch_sz + ((ch_sz & 1u) ? 1u : 0u);
        if (adv > rem) break;
        pos += adv;
    }

    int fmt_ok = (audio_fmt == 1 || audio_fmt == 3 || audio_fmt == 6 || audio_fmt == 7);
    if (!found_fmt || n_data_spans == 0 || ch == 0 || ch > 32 || sr < 4000u || sr > 384000u || !fmt_ok) {
        return 0;
    }
    if ((bits % 8u) != 0) return 0;

    int bps = bits / 8;
    if (audio_fmt == 1) {
        if (bps != 1 && bps != 2 && bps != 3 && bps != 4) return 0;
    } else if (audio_fmt == 3) {
        if (bps != 4 && bps != 8) return 0;
    } else { /* G.711 A-law (6) or mu-law (7) */
        if (bps != 1) return 0;
    }
    int min_frame_bytes = (int)ch * bps;
    int frame_bytes = (block_align >= (uint16_t)min_frame_bytes) ? (int)block_align : min_frame_bytes;
    if (frame_bytes <= 0) return 0;

    size_t total_frames = 0;
    for (int s = 0; s < n_data_spans; ++s) {
        total_frames += (size_t)data_spans[s].len / (size_t)frame_bytes;
    }
    double total_dur = (double)total_frames / (double)sr;
    size_t max_frames = (size_t)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);
    int n_frames = (total_frames > max_frames) ? (int)max_frames : (int)total_frames;
    if (n_frames <= 0) return 0;

    float *mono = (float *)malloc((size_t)n_frames * sizeof(float));
    if (!mono) return 0;

    int out_f = 0;
    for (int s = 0; s < n_data_spans && out_f < n_frames; ++s) {
        size_t span_frames = (size_t)data_spans[s].len / (size_t)frame_bytes;
        for (size_t sf = 0; sf < span_frames && out_f < n_frames; ++sf) {
            const uint8_t *fp = data_spans[s].ptr + sf * (size_t)frame_bytes;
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
                } else if (audio_fmt == 3) { /* IEEE float */
                    if (bps == 4) {
                        uint32_t u32 = vga_rd_u32le(sp);
                        float f32;
                        memcpy(&f32, &u32, 4);
                        v = (double)f32;
                    } else if (bps == 8) {
                        uint64_t u64 = vga_rd_u64le(sp);
                        double f64;
                        memcpy(&f64, &u64, 8);
                        v = f64;
                    }
                } else if (audio_fmt == 6) {
                    v = vga_decode_alaw_byte(sp[0]);
                } else if (audio_fmt == 7) {
                    v = vga_decode_ulaw_byte(sp[0]);
                }
                if (!isfinite(v) || fabs(v) < 1e-30) v = 0.0;
                if (v > 1.0) v = 1.0;
                if (v < -1.0) v = -1.0;
                acc += v;
            }
            mono[out_f++] = (float)(acc / (double)ch);
        }
    }

    uint64_t br64 = (byte_rate > 0) ? ((uint64_t)byte_rate * 8ULL) : ((uint64_t)sr * (uint64_t)ch * (uint64_t)bits);
    if (br64 > 2000000000ULL) br64 = 2000000000ULL;

    *out_mono = mono;
    *out_n = n_frames;
    *out_sr = (int)sr;
    *out_ch = (int)ch;
    *out_bitrate = (int)br64;
    *out_total_dur = total_dur;
    if (audio_fmt == 6) snprintf(out_codec, (size_t)codec_cap, "pcm_alaw");
    else if (audio_fmt == 7) snprintf(out_codec, (size_t)codec_cap, "pcm_mulaw");
    else snprintf(out_codec, (size_t)codec_cap, "%s_%d", (audio_fmt == 3) ? "pcm_f" : "pcm_s", (int)bits);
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

static size_t vga_skip_id3v2_all(const uint8_t *buf, size_t len) {
    size_t off = 0;
    for (int tags = 0; tags < 8 && off + 10 <= len; ++tags) {
        size_t s = vga_skip_id3v2(buf + off, len - off);
        if (!s || s >= len - off) break;
        off += s;
    }
    return off;
}

static int vga_is_mp3_header_bytes(const uint8_t *p) {
    return (p[0] == 0xFFU && (p[1] & 0xE0U) == 0xE0U &&
            (p[1] & 0x18U) != 0x08U && (p[1] & 0x06U) != 0x00U &&
            (p[2] & 0xF0U) != 0xF0U && (p[2] & 0x0CU) != 0x0CU);
}

static int vga_try_decode_mp3(
    const uint8_t *buf, size_t len, const char *filename,
    float **out_mono, int *out_n, int *out_sr, int *out_ch,
    int *out_bitrate, double *out_total_dur, char *out_codec, int codec_cap
) {
    if (!buf || len < 16) return 0;
    /* Never misidentify known non-MP3 media containers as raw MP3 sync streams */
    if ((len >= 4 && (memcmp(buf, "RIFF", 4) == 0 || memcmp(buf, "OggS", 4) == 0 ||
                      memcmp(buf, "fLaC", 4) == 0 || memcmp(buf, "\x1A\x45\xDF\xA3", 4) == 0 ||
                      memcmp(buf, "FORM", 4) == 0)) ||
        (len >= 12 && memcmp(buf + 4, "ftyp", 4) == 0)) {
        return 0;
    }

    size_t skip = vga_skip_id3v2_all(buf, len);
    int mp3_sync = 0;
    size_t scan_end = skip + 4096U;
    if (scan_end > len) scan_end = len;
    for (size_t s = skip; s + 4 <= scan_end; ++s) {
        if (buf[s] == 0x00U) continue;
        if (vga_is_mp3_header_bytes(buf + s)) {
            mp3_sync = 1;
            break;
        }
    }
    int ext_mp3 = vga_eq_nocase_ext(filename, "mp3");
    int looks_mp3 = (skip > 0) || mp3_sync || ext_mp3;
    if (!looks_mp3) return 0;

    vga_pretouch_decoder_stack();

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
    size_t cap = 65536U;
    float *mono = (float *)malloc(cap * sizeof(float));
    if (!mono) { free(mp3d); free(pcm); return 0; }
    size_t n_frames = 0;
    size_t max_frames = 0;
    int64_t kbps_sum = 0;
    int frame_cnt = 0;

    while (pos < len) {
        int left = (int)((len - pos > 0x7FFFFFFFUL) ? 0x7FFFFFFFUL : (len - pos));
        int samples = mp3dec_decode_frame(mp3d, buf + pos, left, pcm, &info);
        if (info.frame_bytes <= 0) break;
        pos += (size_t)info.frame_bytes;
        if (samples <= 0) continue;

        if (sr == 0 && info.hz >= 4000 && info.hz <= 384000 && info.channels >= 1 && info.channels <= 8) {
            sr = info.hz;
            ch = info.channels;
            max_frames = (size_t)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);
        }
        if (sr == 0 || info.channels != ch || info.hz != sr) continue;
        kbps_sum += (int64_t)info.bitrate_kbps;
        frame_cnt++;

        int use_samples = samples;
        if (max_frames > 0 && n_frames + (size_t)use_samples > max_frames) {
            use_samples = (int)(max_frames - n_frames);
        }
        if (use_samples <= 0) break;

        if (n_frames + (size_t)use_samples > cap) {
            size_t new_cap = cap * 2U;
            while (new_cap < n_frames + (size_t)use_samples) new_cap *= 2U;
            if (max_frames > 0 && new_cap > max_frames + 4096U) new_cap = max_frames + 4096U;
            float *nb = (float *)realloc(mono, new_cap * sizeof(float));
            if (!nb) { free(mono); free(mp3d); free(pcm); return 0; }
            mono = nb;
            cap = new_cap;
        }

        for (int i = 0; i < use_samples; ++i) {
            double acc = 0.0;
            for (int c = 0; c < ch; ++c) {
                acc += (double)pcm[i * ch + c] / 32768.0;
            }
            double v = acc / (double)ch;
            if (!isfinite(v) || fabs(v) < 1e-30) v = 0.0;
            if (v > 1.0) v = 1.0;
            if (v < -1.0) v = -1.0;
            mono[n_frames++] = (float)v;
        }
        if (max_frames > 0 && n_frames >= max_frames) {
            break;
        }
    }
    free(mp3d);
    free(pcm);

    /* Require >= 2 valid MP3 frames when extension was not .mp3 to reject false syncs */
    if (n_frames == 0 || sr < 4000 || ch <= 0 || (!ext_mp3 && skip == 0 && frame_cnt < 2)) {
        free(mono);
        return 0;
    }
    bitrate_kbps = (frame_cnt > 0) ? (int)(kbps_sum / (int64_t)frame_cnt) : 128;
    if (bitrate_kbps <= 0) bitrate_kbps = 128;
    double decoded_dur = (double)n_frames / (double)sr;
    double total_dur = decoded_dur;
    if (max_frames > 0 && n_frames >= max_frames && pos < len && bitrate_kbps > 0) {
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
    if (!buf || len < 16) return 0;
    size_t skip = vga_skip_id3v2_all(buf, len);
    if (skip + 16 > len || memcmp(buf + skip, "fLaC", 4) != 0) return 0;

    vga_pretouch_decoder_stack();

    drflac *flac = drflac_open_memory(buf + skip, len - skip, NULL);
    if (!flac || flac->sampleRate < 4000 || flac->sampleRate > 384000 ||
        flac->channels == 0 || flac->channels > 32) {
        if (flac) drflac_close(flac);
        return 0;
    }

    uint64_t total_frames = flac->totalPCMFrameCount;
    uint64_t max_frames = (uint64_t)(VGA_MAX_ANALYSIS_SECONDS * (double)flac->sampleRate);
    size_t n_read_target = (size_t)((total_frames > 0 && total_frames < max_frames) ? total_frames : max_frames);
    if (n_read_target == 0) n_read_target = (size_t)max_frames;

    int ch = (int)flac->channels;
    const size_t chunk_frames = 4096U;
    size_t cap = (n_read_target < 65536U) ? n_read_target : 65536U;
    if (cap < 4096U) cap = 4096U;
    float *chunk_buf = (float *)malloc(chunk_frames * (size_t)ch * sizeof(float));
    float *mono = (float *)malloc(cap * sizeof(float));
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
        if (got_total + (size_t)got > cap) {
            size_t new_cap = cap * 2U;
            while (new_cap < got_total + (size_t)got) new_cap *= 2U;
            if (new_cap > n_read_target + 4096U) new_cap = n_read_target + 4096U;
            float *nb = (float *)realloc(mono, new_cap * sizeof(float));
            if (!nb) {
                free(mono);
                free(chunk_buf);
                drflac_close(flac);
                return 0;
            }
            mono = nb;
            cap = new_cap;
        }
        for (drflac_uint64 f = 0; f < got; ++f) {
            double acc = 0.0;
            for (int c = 0; c < ch; ++c) {
                double s = (double)chunk_buf[f * (drflac_uint64)ch + (drflac_uint64)c];
                if (isfinite(s)) acc += s;
            }
            double v = acc / (double)ch;
            if (!isfinite(v) || fabs(v) < 1e-30) v = 0.0;
            if (v > 1.0) v = 1.0;
            if (v < -1.0) v = -1.0;
            mono[got_total++] = (float)v;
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
    *out_bitrate = (total_dur > 0.1) ? (int)(((double)(len - skip) * 8.0 / total_dur) < 2e9 ? ((double)(len - skip) * 8.0 / total_dur) : 2e9) : 0;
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

    vga_pretouch_decoder_stack();

    int err = 0;
    stb_vorbis *v = stb_vorbis_open_memory(buf, (int)len, &err, NULL);
    if (!v) return 0;

    stb_vorbis_info info = stb_vorbis_get_info(v);
    if (info.sample_rate < 4000 || info.sample_rate > 384000 ||
        info.channels <= 0 || info.channels > 32) {
        stb_vorbis_close(v);
        return 0;
    }
    int sr = (int)info.sample_rate;
    int ch = info.channels;
    uint32_t total_samples = stb_vorbis_stream_length_in_samples(v);
    int max_frames = (int)(VGA_MAX_ANALYSIS_SECONDS * (double)sr);
    if (max_frames <= 0) { stb_vorbis_close(v); return 0; }

    size_t target = (total_samples > 0 && total_samples < (uint32_t)max_frames) ? ((size_t)total_samples + 1024U) : (size_t)max_frames;
    size_t cap = (target < 65536U) ? target : 65536U;
    if (cap < 4096U) cap = 4096U;
    float *mono = (float *)malloc(cap * sizeof(float));
    if (!mono) { stb_vorbis_close(v); return 0; }

    int n_frames = 0;
    for (;;) {
        float **outputs = NULL;
        int n_ch = 0;
        int n_s = stb_vorbis_get_frame_float(v, &n_ch, &outputs);
        if (n_s <= 0 || n_ch <= 0 || !outputs) break;
        int use_s = n_s;
        if (n_frames + use_s > max_frames) use_s = max_frames - n_frames;
        if (use_s <= 0) break;
        if ((size_t)(n_frames + use_s) > cap) {
            size_t new_cap = cap * 2U;
            while (new_cap < (size_t)(n_frames + use_s)) new_cap *= 2U;
            if (new_cap > (size_t)max_frames + 4096U) new_cap = (size_t)max_frames + 4096U;
            float *nb = (float *)realloc(mono, new_cap * sizeof(float));
            if (!nb) {
                free(mono);
                stb_vorbis_close(v);
                return 0;
            }
            mono = nb;
            cap = new_cap;
        }
        for (int i = 0; i < use_s; ++i) {
            double acc = 0.0;
            for (int c = 0; c < n_ch; ++c) {
                double s = (double)outputs[c][i];
                if (isfinite(s)) acc += s;
            }
            double val = acc / (double)n_ch;
            if (!isfinite(val) || fabs(val) < 1e-30) val = 0.0;
            if (val > 1.0) val = 1.0;
            if (val < -1.0) val = -1.0;
            mono[n_frames++] = (float)val;
        }
        if (n_frames >= max_frames) break;
    }

    if (n_frames <= 0) {
        free(mono);
        *out_mono = NULL;
        stb_vorbis_close(v);
        return 0;
    }

    double total_dur = (total_samples > 0 && total_samples != 0xFFFFFFFFU)
        ? ((double)total_samples / (double)sr)
        : ((double)n_frames / (double)sr);
    if (total_dur < (double)n_frames / (double)sr) total_dur = (double)n_frames / (double)sr;
    *out_mono = mono;
    *out_n = n_frames;
    *out_sr = sr;
    *out_ch = ch;
    *out_bitrate = (total_dur > 0.1) ? (int)(((double)len * 8.0 / total_dur) < 2e9 ? ((double)len * 8.0 / total_dur) : 2e9) : 0;
    *out_total_dur = total_dur;
    snprintf(out_codec, (size_t)codec_cap, "vorbis");
    stb_vorbis_close(v);
    return 1;
}

static int vga_cmp_double_asc(const void *a, const void *b) {
    double da = *(const double *)a;
    double db = *(const double *)b;
    int na = isnan(da), nb = isnan(db);
    if (na || nb) return na - nb;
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
    double x0 = isfinite(buf[0]) ? (double)buf[0] : 0.0;
    double z1 = -b0 * x0, z2 = b2 * x0;
    for (int i = 0; i < n; ++i) {
        double x = isfinite(buf[i]) ? (double)buf[i] : 0.0;
        double y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        if (!isfinite(z1) || fabs(z1) < 1e-30) z1 = 0.0;
        if (!isfinite(z2) || fabs(z2) < 1e-30) z2 = 0.0;
        buf[i] = (isfinite(y) && fabs(y) >= 1e-20) ? (float)y : 0.0f;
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
    if (!mono || n_mono <= 0 || orig_sr < 4000 || orig_sr > 384000) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio decode failed or unsupported sample rate.");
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
    if (!(max_abs >= 0.0005)) {
        free(clean_mono);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio contains only silence or faint background floor (peak < -66 dBFS).");
        return 0;
    }

    out->x44 = vga_resample_sinc(clean_mono, use_n, orig_sr, 44100, &out->n44);
    if (orig_sr > 48000 && out->x44 && out->n44 > 0) {
        /* Cascade from anti-aliased 44.1 kHz signal for cleaner high-SR stopband & speed */
        out->x16 = vga_resample_sinc_f64(out->x44, NULL, out->n44, 44100, 16000, &out->n16);
        out->x12 = vga_resample_sinc_f64(out->x44, NULL, out->n44, 44100, 12000, &out->n12);
        out->x10 = vga_resample_sinc_f64(out->x44, NULL, out->n44, 44100, 10000, &out->n10);
    } else {
        out->x16 = vga_resample_sinc(clean_mono, use_n, orig_sr, 16000, &out->n16);
        out->x12 = vga_resample_sinc(clean_mono, use_n, orig_sr, 12000, &out->n12);
        out->x10 = vga_resample_sinc(clean_mono, use_n, orig_sr, 10000, &out->n10);
    }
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
            double p90 = frm[(int)(0.90 * (double)(n_frm - 1))];
            double p05 = frm[(int)(0.05 * (double)(n_frm - 1))];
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
    /* Impulse-resilient 99.5th-percentile magnitude normalization (heap hist avoids stack bloat) */
    int *hist = (int *)calloc(256, sizeof(int));
    int p_bin = 255;
    if (hist) {
        for (int i = 0; i < out->n16; ++i) {
            double av = fabs(out->x16[i]);
            int b = (int)((av / peak_scale_ref) * 255.0);
            if (b < 0) b = 0;
            if (b > 255) b = 255;
            hist[b]++;
        }
        int target_cnt = (int)(0.995 * (double)out->n16);
        int cum = 0;
        for (int b = 0; b < 256; ++b) {
            cum += hist[b];
            if (cum >= target_cnt) { p_bin = b; break; }
        }
        free(hist);
    }
    double p995_abs = peak_scale_ref * ((double)(p_bin + 1) / 256.0);
    double norm_ref = fmax(p995_abs, 0.30 * peak_scale_ref);
    if (norm_ref < 1e-9) norm_ref = peak_scale_ref;
    double scale = 0.85 / norm_ref;
    if (scale > 50.0) scale = 50.0;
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
    if (out) memset(out, 0, sizeof(*out));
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
        if (err_buf && err_cap > 0) {
            snprintf(err_buf, (size_t)err_cap, "Unsupported audio format (built-in native decoders support WAV, MP3, FLAC, OGG).");
        }
        return 0;
    }

    int ok = vga_prepare_audio_from_pcm(mono, n_mono, sr, ch, bitrate, total_dur, fmt, codec, out, err_buf, err_cap);
    free(mono);
    return ok;
}

#endif
