#ifndef VGA_EXPORT_H
#define VGA_EXPORT_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

/* -------------------------------------------------------------------------
   Pure-C Stand-Alone Exporters (Mono 16-bit WAV & Compressed 24-bit PNG)
   All significant buffers live on the heap so Windows MS-ABI stack frames
   stay well under 3500 bytes (-fno-stack-protector / no __chkstk).
   ------------------------------------------------------------------------- */

static inline void vga_exp_wr_u16le(uint8_t *p, uint16_t v) {
    p[0] = (uint8_t)(v & 0xFFU);
    p[1] = (uint8_t)((v >> 8) & 0xFFU);
}

static inline void vga_exp_wr_u32le(uint8_t *p, uint32_t v) {
    p[0] = (uint8_t)(v & 0xFFU);
    p[1] = (uint8_t)((v >> 8) & 0xFFU);
    p[2] = (uint8_t)((v >> 16) & 0xFFU);
    p[3] = (uint8_t)((v >> 24) & 0xFFU);
}

static inline void vga_exp_wr_u32be(uint8_t *p, uint32_t v) {
    p[0] = (uint8_t)((v >> 24) & 0xFFU);
    p[1] = (uint8_t)((v >> 16) & 0xFFU);
    p[2] = (uint8_t)((v >> 8) & 0xFFU);
    p[3] = (uint8_t)(v & 0xFFU);
}

static uint8_t *vga_encode_wav_pcm16_mem(
    const int16_t *pcm, int n_samples, int sr, size_t *out_len
) {
    if (out_len) *out_len = 0;
    if (!pcm || n_samples <= 0 || sr <= 0 || (size_t)n_samples > (0x7FFFFFFFU - 44U) / 2U) return NULL;
    size_t data_bytes = (size_t)n_samples * 2U;
    size_t total_len = 44U + data_bytes;
    uint8_t *buf = (uint8_t *)malloc(total_len);
    if (!buf) return NULL;

    uint64_t br64 = (uint64_t)(uint32_t)sr * 2ULL;
    uint32_t byte_rate = (br64 > 0xFFFFFFFFULL) ? 0xFFFFFFFFU : (uint32_t)br64;

    memcpy(buf + 0, "RIFF", 4);
    vga_exp_wr_u32le(buf + 4, (uint32_t)(36U + data_bytes));
    memcpy(buf + 8, "WAVE", 4);
    memcpy(buf + 12, "fmt ", 4);
    vga_exp_wr_u32le(buf + 16, 16U);
    vga_exp_wr_u16le(buf + 20, 1U);                 /* PCM */
    vga_exp_wr_u16le(buf + 22, 1U);                 /* 1 channel */
    vga_exp_wr_u32le(buf + 24, (uint32_t)sr);
    vga_exp_wr_u32le(buf + 28, byte_rate);          /* byte rate */
    vga_exp_wr_u16le(buf + 32, 2U);                 /* block align */
    vga_exp_wr_u16le(buf + 34, 16U);                /* bits/sample */
    memcpy(buf + 36, "data", 4);
    vga_exp_wr_u32le(buf + 40, (uint32_t)data_bytes);

#if (defined(__BYTE_ORDER__) && (__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__)) || \
    defined(__x86_64__) || defined(__i386__) || defined(__aarch64__) || defined(__ARMEL__) || defined(_WIN32)
    memcpy(buf + 44U, pcm, data_bytes);
#else
    for (int i = 0; i < n_samples; ++i) {
        vga_exp_wr_u16le(buf + 44U + (size_t)i * 2U, (uint16_t)pcm[i]);
    }
#endif
    if (out_len) *out_len = total_len;
    return buf;
}

/* Fast chunked fwrite helper for large WAV/PNG/JSON/MD exports */
static int vga_fwrite_fast(FILE *fp, const void *data, size_t len) {
    if (!fp || (!data && len > 0)) return 0;
    if (len == 0) return 1;
    const uint8_t *p = (const uint8_t *)data;
    size_t rem = len;
    while (rem > 0) {
        size_t chunk = (rem > 262144U) ? 262144U : rem;
        if (fwrite(p, 1U, chunk, fp) != chunk) return 0;
        p += chunk;
        rem -= chunk;
    }
    return 1;
}

/* -------------------------------------------------------------------------
   RFC 1951 Fixed-Huffman Deflate + PNG (Sub Filter) Encoder
   ------------------------------------------------------------------------- */
typedef struct {
    uint8_t *data;
    size_t   len;
    size_t   cap;
    uint64_t bit_buf;
    int      bit_cnt;
    int      oom;
} VgaBitWriter;

static int vga_bw_ensure(VgaBitWriter *bw, size_t extra) {
    if (bw->oom) return 0;
    if (bw->len + extra <= bw->cap) return 1;
    size_t nc = bw->cap ? (bw->cap * 2U) : 65536U;
    while (nc < bw->len + extra) nc *= 2U;
    uint8_t *nb = (uint8_t *)realloc(bw->data, nc);
    if (!nb) { bw->oom = 1; return 0; }
    bw->data = nb;
    bw->cap = nc;
    return 1;
}

static const uint8_t vga_rev8_lut[256] = {
    0x00,0x80,0x40,0xC0,0x20,0xA0,0x60,0xE0,0x10,0x90,0x50,0xD0,0x30,0xB0,0x70,0xF0,
    0x08,0x88,0x48,0xC8,0x28,0xA8,0x68,0xE8,0x18,0x98,0x58,0xD8,0x38,0xB8,0x78,0xF8,
    0x04,0x84,0x44,0xC4,0x24,0xA4,0x64,0xE4,0x14,0x94,0x54,0xD4,0x34,0xB4,0x74,0xF4,
    0x0C,0x8C,0x4C,0xCC,0x2C,0xAC,0x6C,0xEC,0x1C,0x9C,0x5C,0xDC,0x3C,0xBC,0x7C,0xFC,
    0x02,0x82,0x42,0xC2,0x22,0xA2,0x62,0xE2,0x12,0x92,0x52,0xD2,0x32,0xB2,0x72,0xF2,
    0x0A,0x8A,0x4A,0xCA,0x2A,0xAA,0x6A,0xEA,0x1A,0x9A,0x5A,0xDA,0x3A,0xBA,0x7A,0xFA,
    0x06,0x86,0x46,0xC6,0x26,0xA6,0x66,0xE6,0x16,0x96,0x56,0xD6,0x36,0xB6,0x76,0xF6,
    0x0E,0x8E,0x4E,0xCE,0x2E,0xAE,0x6E,0xEE,0x1E,0x9E,0x5E,0xDE,0x3E,0xBE,0x7E,0xFE,
    0x01,0x81,0x41,0xC1,0x21,0xA1,0x61,0xE1,0x11,0x91,0x51,0xD1,0x31,0xB1,0x71,0xF1,
    0x09,0x89,0x49,0xC9,0x29,0xA9,0x69,0xE9,0x19,0x99,0x59,0xD9,0x39,0xB9,0x79,0xF9,
    0x05,0x85,0x45,0xC5,0x25,0xA5,0x65,0xE5,0x15,0x95,0x55,0xD5,0x35,0xB5,0x75,0xF5,
    0x0D,0x8D,0x4D,0xCD,0x2D,0xAD,0x6D,0xED,0x1D,0x9D,0x5D,0xDD,0x3D,0xBD,0x7D,0xFD,
    0x03,0x83,0x43,0xC3,0x23,0xA3,0x63,0xE3,0x13,0x93,0x53,0xD3,0x33,0xB3,0x73,0xF3,
    0x0B,0x8B,0x4B,0xCB,0x2B,0xAB,0x6B,0xEB,0x1B,0x9B,0x5B,0xDB,0x3B,0xBB,0x7B,0xFB,
    0x07,0x87,0x47,0xC7,0x27,0xA7,0x67,0xE7,0x17,0x97,0x57,0xD7,0x37,0xB7,0x77,0xF7,
    0x0F,0x8F,0x4F,0xCF,0x2F,0xAF,0x6F,0xEF,0x1F,0x9F,0x5F,0xDF,0x3F,0xBF,0x7F,0xFF
};

static inline void vga_bw_put_bits_lsb(VgaBitWriter *bw, uint32_t val, int nbits) {
    if (bw->oom || nbits <= 0) return;
    bw->bit_buf |= ((uint64_t)val << bw->bit_cnt);
    bw->bit_cnt += nbits;
    if (bw->bit_cnt >= 32) {
        if (!vga_bw_ensure(bw, 8U)) return;
        vga_exp_wr_u32le(bw->data + bw->len, (uint32_t)(bw->bit_buf & 0xFFFFFFFFULL));
        bw->len += 4U;
        bw->bit_buf >>= 32;
        bw->bit_cnt -= 32;
    }
}

static inline void vga_bw_flush_bytes(VgaBitWriter *bw) {
    while (bw->bit_cnt >= 8 && !bw->oom) {
        if (!vga_bw_ensure(bw, 1U)) return;
        bw->data[bw->len++] = (uint8_t)(bw->bit_buf & 0xFFULL);
        bw->bit_buf >>= 8;
        bw->bit_cnt -= 8;
    }
    if (bw->bit_cnt > 0 && !bw->oom && vga_bw_ensure(bw, 1U)) {
        bw->data[bw->len++] = (uint8_t)(bw->bit_buf & 0xFFULL);
        bw->bit_buf = 0ULL;
        bw->bit_cnt = 0;
    }
}

static inline void vga_bw_put_huff_msb(VgaBitWriter *bw, uint32_t code, int nbits) {
    uint32_t rev;
    if (nbits <= 8) {
        rev = (uint32_t)(vga_rev8_lut[code & 0xFFU] >> (8 - nbits));
    } else { /* nbits == 9 */
        rev = (uint32_t)vga_rev8_lut[(code >> 1) & 0xFFU] | ((code & 1U) << 8);
    }
    vga_bw_put_bits_lsb(bw, rev, nbits);
}

static void vga_bw_emit_lit(VgaBitWriter *bw, uint32_t sym) {
    if (sym <= 143U) {
        vga_bw_put_huff_msb(bw, 0x30U + sym, 8);
    } else if (sym <= 255U) {
        vga_bw_put_huff_msb(bw, 0x190U + (sym - 144U), 9);
    } else if (sym <= 279U) {
        vga_bw_put_huff_msb(bw, sym - 256U, 7);
    } else {
        vga_bw_put_huff_msb(bw, 0xC0U + (sym - 280U), 8);
    }
}

static void vga_bw_emit_match(VgaBitWriter *bw, int len, int dist) {
    static const uint16_t len_base[29] = {
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31,
        35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258
    };
    static const uint8_t len_ext[29] = {
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2,
        3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0
    };
    static const uint16_t dist_base[30] = {
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193,
        257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577
    };
    static const uint8_t dist_ext[30] = {
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6,
        7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13
    };

    int li = 28;
    for (int i = 0; i < 28; ++i) {
        if (len < (int)len_base[i + 1]) { li = i; break; }
    }
    vga_bw_emit_lit(bw, (uint32_t)(257 + li));
    if (len_ext[li] > 0) {
        vga_bw_put_bits_lsb(bw, (uint32_t)(len - (int)len_base[li]), len_ext[li]);
    }

    int di = 29;
    for (int i = 0; i < 29; ++i) {
        if (dist < (int)dist_base[i + 1]) { di = i; break; }
    }
    vga_bw_put_huff_msb(bw, (uint32_t)di, 5);
    if (dist_ext[di] > 0) {
        vga_bw_put_bits_lsb(bw, (uint32_t)(dist - (int)dist_base[di]), dist_ext[di]);
    }
}

static uint32_t vga_crc32_update(uint32_t crc, const uint8_t *buf, size_t len) {
    static const uint32_t crc_nib[16] = {
        0x00000000U, 0x1DB71064U, 0x3B6E20C8U, 0x26D930ACU,
        0x76DC4190U, 0x6B6B51F4U, 0x4DB26158U, 0x5005713CU,
        0xEDB88320U, 0xF00F9344U, 0xD6D6A3E8U, 0xCB61B38CU,
        0x9B64C2B0U, 0x86D3D2D4U, 0xA00AE278U, 0xBDBDF21CU
    };
    uint32_t c = crc ^ 0xFFFFFFFFU;
    for (size_t i = 0; i < len; ++i) {
        uint8_t b = buf[i];
        c = crc_nib[(c ^ b) & 0x0FU] ^ (c >> 4);
        c = crc_nib[(c ^ (b >> 4)) & 0x0FU] ^ (c >> 4);
    }
    return c ^ 0xFFFFFFFFU;
}

static uint32_t vga_adler32(const uint8_t *buf, size_t len) {
    uint32_t s1 = 1U, s2 = 0U;
    size_t pos = 0;
    while (pos < len) {
        size_t chunk = len - pos;
        if (chunk > 5552U) chunk = 5552U;
        const uint8_t *p = buf + pos;
        for (size_t i = 0; i < chunk; ++i) {
            s1 += (uint32_t)p[i];
            s2 += s1;
        }
        s1 %= 65521U;
        s2 %= 65521U;
        pos += chunk;
    }
    return (s2 << 16) | s1;
}

static inline uint32_t vga_png_hash3(const uint8_t *p) {
    uint32_t v = ((uint32_t)p[0] << 16) | ((uint32_t)p[1] << 8) | (uint32_t)p[2];
    return (v * 0x1E35A7BDU) >> 17; /* 15-bit hash: 0..32767 */
}

static uint8_t *vga_encode_png_bgra_mem(
    const uint32_t *bgra, int w, int h, size_t *out_len
) {
    if (out_len) *out_len = 0;
    if (!bgra || w <= 0 || h <= 0 || w > 16384 || h > 16384) return NULL;

    size_t row_bytes = 1U + (size_t)w * 3U;
    size_t raw_len = row_bytes * (size_t)h;
    uint8_t *raw = (uint8_t *)malloc(raw_len);
    int32_t *head = (int32_t *)malloc(32768U * sizeof(int32_t));
    int32_t *prev = (int32_t *)malloc(32768U * sizeof(int32_t));
    if (!raw || !head || !prev) {
        free(raw); free(head); free(prev);
        return NULL;
    }

    /* Convert 0xFFRRGGBB pixels to RGB with PNG Sub filter (filter byte = 1) */
    for (int y = 0; y < h; ++y) {
        uint8_t *dst = raw + (size_t)y * row_bytes;
        const uint32_t *src = bgra + (size_t)y * (size_t)w;
        dst[0] = 1; /* PNG Sub filter */
        uint8_t pr = 0, pg = 0, pb = 0;
        uint8_t *d = dst + 1;
        for (int x = 0; x < w; ++x) {
            uint32_t p = src[x];
            uint8_t r = (uint8_t)((p >> 16) & 0xFFU);
            uint8_t g = (uint8_t)((p >> 8) & 0xFFU);
            uint8_t b = (uint8_t)(p & 0xFFU);
            d[0] = (uint8_t)(r - pr);
            d[1] = (uint8_t)(g - pg);
            d[2] = (uint8_t)(b - pb);
            pr = r; pg = g; pb = b;
            d += 3;
        }
    }

    memset(head, 0xFF, 32768U * sizeof(int32_t));
    memset(prev, 0xFF, 32768U * sizeof(int32_t));

    VgaBitWriter bw;
    memset(&bw, 0, sizeof(bw));
    bw.cap = raw_len / 3U + 65536U;
    bw.data = (uint8_t *)malloc(bw.cap);
    if (!bw.data) { free(raw); free(head); free(prev); return NULL; }

    /* zlib header (CMF=0x78, FLG=0x01) + final fixed-Huffman block (BFINAL=1, BTYPE=01) */
    bw.data[bw.len++] = 0x78;
    bw.data[bw.len++] = 0x01;
    vga_bw_put_bits_lsb(&bw, 1U, 1); /* BFINAL = 1 */
    vga_bw_put_bits_lsb(&bw, 1U, 2); /* BTYPE = 01 (Fixed Huffman) */

    size_t i = 0;
    while (i < raw_len && !bw.oom) {
        int best_len = 0, best_dist = 0;
        if (i + 3U <= raw_len) {
            size_t max_l = raw_len - i;
            if (max_l > 258U) max_l = 258U;

            /* Fast RLE check on Sub-filtered flat UI background/card spans (dist=1 or dist=3) */
            if (i >= 1U && raw[i] == raw[i - 1] && raw[i + 1] == raw[i] && raw[i + 2] == raw[i]) {
                uint8_t v0 = raw[i];
                int mlen = 3;
                while ((size_t)mlen < max_l && raw[i + (size_t)mlen] == v0) mlen++;
                best_len = mlen;
                best_dist = 1;
            } else if (i >= 3U && raw[i] == raw[i - 3] && raw[i + 1] == raw[i - 2] && raw[i + 2] == raw[i - 1]) {
                int mlen = 3;
                while ((size_t)mlen < max_l && raw[i - 3U + (size_t)mlen] == raw[i + (size_t)mlen]) mlen++;
                best_len = mlen;
                best_dist = 3;
            }

            uint32_t hv = vga_png_hash3(raw + i);
            int cand = head[hv];
            if ((size_t)best_len < max_l) {
                int steps = 0;
                while (cand >= 0 && steps < 10 && ((size_t)i - (size_t)cand) <= 32768U) {
                    int dist = (int)i - cand;
                    if (best_len < 3 || (raw[cand + best_len] == raw[i + best_len] && raw[cand] == raw[i])) {
                        int mlen = 0;
                        while ((size_t)mlen < max_l && raw[cand + mlen] == raw[i + mlen]) mlen++;
                        if (mlen >= 3 && mlen > best_len) {
                            best_len = mlen;
                            best_dist = dist;
                            if ((size_t)mlen >= max_l || mlen >= 128) break;
                        }
                    }
                    cand = prev[cand & 32767];
                    steps++;
                }
            }
            prev[i & 32767] = head[hv];
            head[hv] = (int32_t)i;
        }

        if (best_len >= 3) {
            vga_bw_emit_match(&bw, best_len, best_dist);
            size_t end_m = i + (size_t)best_len;
            if (best_len < 32) {
                for (size_t k = i + 1U; k < end_m && k + 3U <= raw_len; ++k) {
                    uint32_t hv = vga_png_hash3(raw + k);
                    prev[k & 32767] = head[hv];
                    head[hv] = (int32_t)k;
                }
            } else if (end_m >= 2U && (end_m - 1U) + 3U <= raw_len) {
                size_t k = end_m - 1U;
                uint32_t hv = vga_png_hash3(raw + k);
                prev[k & 32767] = head[hv];
                head[hv] = (int32_t)k;
            }
            i = end_m;
        } else {
            vga_bw_emit_lit(&bw, (uint32_t)raw[i]);
            i++;
        }
    }

    vga_bw_emit_lit(&bw, 256U); /* EOB */
    vga_bw_flush_bytes(&bw);

    uint32_t adler = vga_adler32(raw, raw_len);
    free(raw); free(head); free(prev);
    if (bw.oom || bw.len > 0x7FFFFFFFU - 64U || !vga_bw_ensure(&bw, 4U)) {
        free(bw.data);
        return NULL;
    }
    vga_exp_wr_u32be(bw.data + bw.len, adler);
    bw.len += 4U;

    /* Assemble final PNG: 8B sig + 25B IHDR + (12B + bw.len) IDAT + 12B IEND */
    size_t png_sz = 8U + 25U + (12U + bw.len) + 12U;
    uint8_t *png = (uint8_t *)malloc(png_sz);
    if (!png) { free(bw.data); return NULL; }

    size_t pos = 0;
    static const uint8_t png_sig[8] = {0x89, 'P', 'N', 'G', '\r', '\n', 0x1A, '\n'};
    memcpy(png + pos, png_sig, 8); pos += 8U;

    /* IHDR chunk */
    vga_exp_wr_u32be(png + pos, 13U); pos += 4U;
    size_t ihdr_start = pos;
    memcpy(png + pos, "IHDR", 4); pos += 4U;
    vga_exp_wr_u32be(png + pos, (uint32_t)w); pos += 4U;
    vga_exp_wr_u32be(png + pos, (uint32_t)h); pos += 4U;
    png[pos++] = 8; /* bit depth */
    png[pos++] = 2; /* truecolor RGB */
    png[pos++] = 0; /* deflate compression */
    png[pos++] = 0; /* adaptive filtering */
    png[pos++] = 0; /* non-interlaced */
    vga_exp_wr_u32be(png + pos, vga_crc32_update(0U, png + ihdr_start, 17U)); pos += 4U;

    /* IDAT chunk */
    vga_exp_wr_u32be(png + pos, (uint32_t)bw.len); pos += 4U;
    size_t idat_start = pos;
    memcpy(png + pos, "IDAT", 4); pos += 4U;
    memcpy(png + pos, bw.data, bw.len); pos += bw.len;
    vga_exp_wr_u32be(png + pos, vga_crc32_update(0U, png + idat_start, 4U + bw.len)); pos += 4U;
    free(bw.data);

    /* IEND chunk */
    vga_exp_wr_u32be(png + pos, 0U); pos += 4U;
    static const uint8_t iend_body[8] = {'I', 'E', 'N', 'D', 0xAE, 0x42, 0x60, 0x82};
    memcpy(png + pos, iend_body, 8); pos += 8U;

    if (out_len) *out_len = pos;
    return png;
}

#endif /* VGA_EXPORT_H */
