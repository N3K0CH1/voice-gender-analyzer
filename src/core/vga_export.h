#ifndef VGA_EXPORT_H
#define VGA_EXPORT_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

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
    if (!pcm || n_samples <= 0 || sr <= 0) return NULL;
    size_t data_bytes = (size_t)n_samples * 2U;
    size_t total_len = 44U + data_bytes;
    uint8_t *buf = (uint8_t *)malloc(total_len);
    if (!buf) return NULL;

    memcpy(buf + 0, "RIFF", 4);
    vga_exp_wr_u32le(buf + 4, (uint32_t)(36U + data_bytes));
    memcpy(buf + 8, "WAVE", 4);
    memcpy(buf + 12, "fmt ", 4);
    vga_exp_wr_u32le(buf + 16, 16U);
    vga_exp_wr_u16le(buf + 20, 1U);                 /* PCM */
    vga_exp_wr_u16le(buf + 22, 1U);                 /* 1 channel */
    vga_exp_wr_u32le(buf + 24, (uint32_t)sr);
    vga_exp_wr_u32le(buf + 28, (uint32_t)sr * 2U);  /* byte rate */
    vga_exp_wr_u16le(buf + 32, 2U);                 /* block align */
    vga_exp_wr_u16le(buf + 34, 16U);                /* bits/sample */
    memcpy(buf + 36, "data", 4);
    vga_exp_wr_u32le(buf + 40, (uint32_t)data_bytes);

    for (int i = 0; i < n_samples; ++i) {
        vga_exp_wr_u16le(buf + 44U + (size_t)i * 2U, (uint16_t)pcm[i]);
    }
    if (out_len) *out_len = total_len;
    return buf;
}

/* -------------------------------------------------------------------------
   RFC 1951 Fixed-Huffman Deflate + PNG (Sub Filter) Encoder
   ------------------------------------------------------------------------- */
typedef struct {
    uint8_t *data;
    size_t   len;
    size_t   cap;
    uint32_t bit_buf;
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

static inline void vga_bw_put_bits_lsb(VgaBitWriter *bw, uint32_t val, int nbits) {
    if (bw->oom || nbits <= 0) return;
    bw->bit_buf |= (val << bw->bit_cnt);
    bw->bit_cnt += nbits;
    while (bw->bit_cnt >= 8) {
        if (!vga_bw_ensure(bw, 1U)) return;
        bw->data[bw->len++] = (uint8_t)(bw->bit_buf & 0xFFU);
        bw->bit_buf >>= 8;
        bw->bit_cnt -= 8;
    }
}

static inline void vga_bw_put_huff_msb(VgaBitWriter *bw, uint32_t code, int nbits) {
    uint32_t rev = 0U;
    for (int i = 0; i < nbits; ++i) {
        if (code & (1U << (nbits - 1 - i))) rev |= (1U << i);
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
    uint32_t c = crc ^ 0xFFFFFFFFU;
    for (size_t i = 0; i < len; ++i) {
        c ^= (uint32_t)buf[i];
        for (int b = 0; b < 8; ++b) {
            c = (c & 1U) ? ((c >> 1) ^ 0xEDB88320U) : (c >> 1);
        }
    }
    return c ^ 0xFFFFFFFFU;
}

static uint32_t vga_adler32(const uint8_t *buf, size_t len) {
    uint32_t s1 = 1U, s2 = 0U;
    for (size_t i = 0; i < len; ++i) {
        s1 += (uint32_t)buf[i];
        if (s1 >= 65521U) s1 -= 65521U;
        s2 += s1;
        if (s2 >= 65521U) s2 -= 65521U;
    }
    return (s2 << 16) | s1;
}

static uint8_t *vga_encode_png_bgra_mem(
    const uint32_t *bgra, int w, int h, size_t *out_len
) {
    if (out_len) *out_len = 0;
    if (!bgra || w <= 0 || h <= 0) return NULL;

    size_t row_bytes = 1U + (size_t)w * 3U;
    size_t raw_len = row_bytes * (size_t)h;
    uint8_t *raw = (uint8_t *)malloc(raw_len);
    int32_t *head = (int32_t *)malloc(4096U * sizeof(int32_t));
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
        for (int x = 0; x < w; ++x) {
            uint32_t p = src[x];
            uint8_t r = (uint8_t)((p >> 16) & 0xFFU);
            uint8_t g = (uint8_t)((p >> 8) & 0xFFU);
            uint8_t b = (uint8_t)(p & 0xFFU);
            dst[1 + x * 3 + 0] = (uint8_t)(r - pr);
            dst[1 + x * 3 + 1] = (uint8_t)(g - pg);
            dst[1 + x * 3 + 2] = (uint8_t)(b - pb);
            pr = r; pg = g; pb = b;
        }
    }

    for (int i = 0; i < 4096; ++i) head[i] = -1;
    for (int i = 0; i < 32768; ++i) prev[i] = -1;

    VgaBitWriter bw;
    memset(&bw, 0, sizeof(bw));
    bw.cap = raw_len / 2U + 65536U;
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
            uint32_t hv = (((uint32_t)raw[i] << 8) ^ ((uint32_t)raw[i + 1] << 4) ^ (uint32_t)raw[i + 2]) & 0xFFFU;
            int cand = head[hv];
            int steps = 0;
            size_t max_l = raw_len - i;
            if (max_l > 258U) max_l = 258U;

            while (cand >= 0 && steps < 12 && ((size_t)i - (size_t)cand) <= 32768U) {
                int dist = (int)i - cand;
                if (best_len < 3 || raw[cand + best_len] == raw[i + best_len]) {
                    int mlen = 0;
                    while ((size_t)mlen < max_l && raw[cand + mlen] == raw[i + mlen]) mlen++;
                    if (mlen >= 3 && mlen > best_len) {
                        best_len = mlen;
                        best_dist = dist;
                        if (mlen == 258) break;
                    }
                }
                cand = prev[cand & 32767];
                steps++;
            }
            prev[i & 32767] = head[hv];
            head[hv] = (int32_t)i;
        }

        if (best_len >= 3) {
            vga_bw_emit_match(&bw, best_len, best_dist);
            size_t end_m = i + (size_t)best_len;
            for (size_t k = i + 1U; k < end_m && k + 2U < raw_len; ++k) {
                uint32_t hv = (((uint32_t)raw[k] << 8) ^ ((uint32_t)raw[k + 1] << 4) ^ (uint32_t)raw[k + 2]) & 0xFFFU;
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
    if (bw.bit_cnt > 0 && vga_bw_ensure(&bw, 1U)) {
        bw.data[bw.len++] = (uint8_t)(bw.bit_buf & 0xFFU);
        bw.bit_buf = 0U;
        bw.bit_cnt = 0;
    }

    uint32_t adler = vga_adler32(raw, raw_len);
    free(raw); free(head); free(prev);
    if (bw.oom || !vga_bw_ensure(&bw, 4U)) {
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
