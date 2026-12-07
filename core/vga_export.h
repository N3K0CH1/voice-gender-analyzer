#ifndef VGA_EXPORT_H
#define VGA_EXPORT_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

/* -------------------------------------------------------------------------
   Unified Pure-C Exporters (Overflow-Safe Mono 16-bit WAV & High-Throughput
   Adaptive Sub/Up 24-bit RGB PNG with 256-entry CRC32 & Single-Buffer IDAT)
   All significant buffers live on the heap so Windows MS-ABI stack frames
   stay well under 2 KB (-Werror=frame-larger-than=2048 / 0 chkstk).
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

static const uint8_t VGA_REV8[256] = {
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

static const uint32_t VGA_PNG_CRC32[256] = {
    0x00000000U,0x77073096U,0xEE0E612CU,0x990951BAU,0x076DC419U,0x706AF48FU,0xE963A535U,0x9E6495A3U,
    0x0EDB8832U,0x79DCB8A4U,0xE0D5E91EU,0x97D2D988U,0x09B64C2BU,0x7EB17CBDU,0xE7B82D07U,0x90BF1D91U,
    0x1DB71064U,0x6AB020F2U,0xF3B97148U,0x84BE41DEU,0x1ADAD47DU,0x6DDDE4EBU,0xF4D4B551U,0x83D385C7U,
    0x136C9856U,0x646BA8C0U,0xFD62F97AU,0x8A65C9ECU,0x14015C4FU,0x63066CD9U,0xFA0F3D63U,0x8D080DF5U,
    0x3B6E20C8U,0x4C69105EU,0xD56041E4U,0xA2677172U,0x3C03E4D1U,0x4B04D447U,0xD20D85FDU,0xA50AB56BU,
    0x35B5A8FAU,0x42B2986CU,0xDBBBC9D6U,0xACBCF940U,0x32D86CE3U,0x45DF5C75U,0xDCD60DCFU,0xABD13D59U,
    0x26D930ACU,0x51DE003AU,0xC8D75180U,0xBFD06116U,0x21B4F4B5U,0x56B3C423U,0xCFBA9599U,0xB8BDA50FU,
    0x2802B89EU,0x5F058808U,0xC60CD9B2U,0xB10BE924U,0x2F6F7C87U,0x58684C11U,0xC1611DABU,0xB6662D3DU,
    0x76DC4190U,0x01DB7106U,0x98D220BCU,0xEFD5102AU,0x71B18589U,0x06B6B51FU,0x9FBFE4A5U,0xE8B8D433U,
    0x7807C9A2U,0x0F00F934U,0x9609A88EU,0xE10E9818U,0x7F6A0DBBU,0x086D3D2DU,0x91646C97U,0xE6635C01U,
    0x6B6B51F4U,0x1C6C6162U,0x856530D8U,0xF262004EU,0x6C0695EDU,0x1B01A57BU,0x8208F4C1U,0xF50FC457U,
    0x65B0D9C6U,0x12B7E950U,0x8BBEB8EAU,0xFCB9887CU,0x62DD1DDFU,0x15DA2D49U,0x8CD37CF3U,0xFBD44C65U,
    0x4DB26158U,0x3AB551CEU,0xA3BC0074U,0xD4BB30E2U,0x4ADFA541U,0x3DD895D7U,0xA4D1C46DU,0xD3D6F4FBU,
    0x4369E96AU,0x346ED9FCU,0xAD678846U,0xDA60B8D0U,0x44042D73U,0x33031DE5U,0xAA0A4C5FU,0xDD0D7CC9U,
    0x5005713CU,0x270241AAU,0xBE0B1010U,0xC90C2086U,0x5768B525U,0x206F85B3U,0xB966D409U,0xCE61E49FU,
    0x5EDEF90EU,0x29D9C998U,0xB0D09822U,0xC7D7A8B4U,0x59B33D17U,0x2EB40D81U,0xB7BD5C3BU,0xC0BA6CADU,
    0xEDB88320U,0x9ABFB3B6U,0x03B6E20CU,0x74B1D29AU,0xEAD54739U,0x9DD277AFU,0x04DB2615U,0x73DC1683U,
    0xE3630B12U,0x94643B84U,0x0D6D6A3EU,0x7A6A5AA8U,0xE40ECF0BU,0x9309FF9DU,0x0A00AE27U,0x7D079EB1U,
    0xF00F9344U,0x8708A3D2U,0x1E01F268U,0x6906C2FEU,0xF762575DU,0x806567CBU,0x196C3671U,0x6E6B06E7U,
    0xFED41B76U,0x89D32BE0U,0x10DA7A5AU,0x67DD4ACCU,0xF9B9DF6FU,0x8EBEEFF9U,0x17B7BE43U,0x60B08ED5U,
    0xD6D6A3E8U,0xA1D1937EU,0x38D8C2C4U,0x4FDFF252U,0xD1BB67F1U,0xA6BC5767U,0x3FB506DDU,0x48B2364BU,
    0xD80D2BDAU,0xAF0A1B4CU,0x36034AF6U,0x41047A60U,0xDF60EFC3U,0xA867DF55U,0x316E8EEFU,0x4669BE79U,
    0xCB61B38CU,0xBC66831AU,0x256FD2A0U,0x5268E236U,0xCC0C7795U,0xBB0B4703U,0x220216B9U,0x5505262FU,
    0xC5BA3BBEU,0xB2BD0B28U,0x2BB45A92U,0x5CB36A04U,0xC2D7FFA7U,0xB5D0CF31U,0x2CD99E8BU,0x5BDEAE1DU,
    0x9B64C2B0U,0xEC63F226U,0x756AA39CU,0x026D930AU,0x9C0906A9U,0xEB0E363FU,0x72076785U,0x05005713U,
    0x95BF4A82U,0xE2B87A14U,0x7BB12BAEU,0x0CB61B38U,0x92D28E9BU,0xE5D5BE0DU,0x7CDCEFB7U,0x0BDBDF21U,
    0x86D3D2D4U,0xF1D4E242U,0x68DDB3F8U,0x1FDA836EU,0x81BE16CDU,0xF6B9265BU,0x6FB077E1U,0x18B74777U,
    0x88085AE6U,0xFF0F6A70U,0x66063BCAU,0x11010B5CU,0x8F659EFFU,0xF862AE69U,0x616BFFD3U,0x166CCF45U,
    0xA00AE278U,0xD70DD2EEU,0x4E048354U,0x3903B3C2U,0xA7672661U,0xD06016F7U,0x4969474DU,0x3E6E77DBU,
    0xAED16A4AU,0xD9D65ADCU,0x40DF0B66U,0x37D83BF0U,0xA9BCAE53U,0xDEBB9EC5U,0x47B2CF7FU,0x30B5FFE9U,
    0xBDBDF21CU,0xCABAC28AU,0x53B39330U,0x24B4A3A6U,0xBAD03605U,0xCDD70693U,0x54DE5729U,0x23D967BFU,
    0xB3667A2EU,0xC4614AB8U,0x5D681B02U,0x2A6F2B94U,0xB40BBE37U,0xC30C8EA1U,0x5A05DF1BU,0x2D02EF8DU
};

static inline uint32_t vga_fast_crc32(const uint8_t *data, size_t len) {
    uint32_t c = 0xFFFFFFFFU;
    for (size_t i = 0; i < len; ++i) {
        c = VGA_PNG_CRC32[(c ^ data[i]) & 0xFFU] ^ (c >> 8);
    }
    return c ^ 0xFFFFFFFFU;
}

static inline uint32_t vga_fast_adler32(const uint8_t *data, size_t len) {
    uint32_t a = 1U, b = 0U;
    size_t i = 0;
    while (i < len) {
        size_t chunk = len - i;
        if (chunk > 5552U) chunk = 5552U;
        for (size_t k = 0; k < chunk; ++k) {
            a += data[i + k];
            b += a;
        }
        a %= 65521U;
        b %= 65521U;
        i += chunk;
    }
    return (b << 16) | a;
}

static inline uint32_t vga_rev_huff(uint32_t code, int nbits) {
    uint32_t r16 = ((uint32_t)VGA_REV8[code & 0xFFU] << 8) | (uint32_t)VGA_REV8[(code >> 8) & 0xFFU];
    return r16 >> (16 - nbits);
}

static uint8_t *vga_encode_png_bgra_mem(const uint32_t *bgra, int w, int h, size_t *out_len) {
    if (out_len) *out_len = 0;
    if (!bgra || w <= 0 || h <= 0 || w > 16384 || h > 16384) return NULL;

    size_t row_bytes = (size_t)w * 3U;
    size_t raw_len = (row_bytes + 1U) * (size_t)h;
    uint8_t *raw = (uint8_t *)malloc(raw_len + 16U);
    uint8_t *work = (uint8_t *)calloc(row_bytes * 3U, 1U);
    int32_t *head = (int32_t *)malloc(32768U * sizeof(int32_t));
    int32_t *chain = (int32_t *)malloc(32768U * sizeof(int32_t));
    size_t out_cap = raw_len / 2U + 65536U;
    uint8_t *out = (uint8_t *)malloc(out_cap);
    if (!raw || !work || !head || !chain || !out) {
        free(raw); free(work); free(head); free(chain); free(out);
        return NULL;
    }

    /* 1. Adaptive Sub/Up row filtering */
    uint8_t *prev = work;
    uint8_t *cur  = work + row_bytes;
    uint8_t *sub  = work + row_bytes * 2U;
    for (int y = 0; y < h; ++y) {
        const uint32_t *src = bgra + (size_t)y * (size_t)w;
        for (int x = 0; x < w; ++x) {
            uint32_t p = src[x];
            size_t o = (size_t)x * 3U;
            cur[o + 0] = (uint8_t)((p >> 16) & 0xFFU);
            cur[o + 1] = (uint8_t)((p >> 8) & 0xFFU);
            cur[o + 2] = (uint8_t)(p & 0xFFU);
        }
        uint32_t sum_sub = 0U, sum_up = 0U;
        for (size_t i = 0; i < row_bytes; ++i) {
            uint8_t left = (i >= 3U) ? cur[i - 3U] : 0U;
            uint8_t ds = (uint8_t)(cur[i] - left);
            uint8_t du = (uint8_t)(cur[i] - prev[i]);
            sub[i] = ds;
            sum_sub += (ds < 128U) ? ds : (uint32_t)(256U - ds);
            sum_up  += (du < 128U) ? du : (uint32_t)(256U - du);
        }
        uint8_t *dst = raw + (size_t)y * (row_bytes + 1U);
        if (sum_up <= sum_sub) {
            dst[0] = 2U; /* Up */
            for (size_t i = 0; i < row_bytes; ++i) dst[1U + i] = (uint8_t)(cur[i] - prev[i]);
        } else {
            dst[0] = 1U; /* Sub */
            memcpy(dst + 1U, sub, row_bytes);
        }
        memcpy(prev, cur, row_bytes);
    }
    memset(raw + raw_len, 0, 16U);

    /* 2. PNG Signature + IHDR + IDAT Header */
    static const uint8_t png_sig[8] = {137, 80, 78, 71, 13, 10, 26, 10};
    memcpy(out, png_sig, 8);
    size_t pos = 8U;

    vga_exp_wr_u32be(out + pos, 13U);
    memcpy(out + pos + 4U, "IHDR", 4U);
    vga_exp_wr_u32be(out + pos + 8U, (uint32_t)w);
    vga_exp_wr_u32be(out + pos + 12U, (uint32_t)h);
    out[pos + 16U] = 8U; out[pos + 17U] = 2U; /* 8-bit RGB truecolor */
    out[pos + 18U] = 0U; out[pos + 19U] = 0U; out[pos + 20U] = 0U;
    vga_exp_wr_u32be(out + pos + 21U, vga_fast_crc32(out + pos + 4U, 17U));
    pos += 25U;

    size_t idat_len_off = pos;
    pos += 4U;
    memcpy(out + pos, "IDAT", 4U);
    pos += 4U;
    size_t z_start = pos;
    out[pos++] = 0x78U;
    out[pos++] = 0x5EU;

    /* 3. Fast 64-bit Bitstream Fixed-Huffman LZ77 Deflate */
    static const uint16_t lbase[29] = {
        3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258
    };
    static const uint8_t lext[29] = {
        0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0
    };
    static const uint16_t dbase[30] = {
        1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,
        1025,1537,2049,3073,4097,6145,8193,12289,16385,24577
    };
    static const uint8_t dext[30] = {
        0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13
    };

    for (int i = 0; i < 32768; ++i) head[i] = -1;
    uint64_t bitbuf = 3ULL;
    int bitcnt = 3;

    #define VGA_FLUSH_BITS() do { \
        if (pos + 64U > out_cap) { \
            size_t nc = out_cap * 2U; \
            uint8_t *nb = (uint8_t *)realloc(out, nc); \
            if (!nb) { free(raw); free(work); free(head); free(chain); free(out); return NULL; } \
            out = nb; out_cap = nc; \
        } \
        while (bitcnt >= 8) { \
            out[pos++] = (uint8_t)(bitbuf & 0xFFU); \
            bitbuf >>= 8; \
            bitcnt -= 8; \
        } \
    } while (0)

    size_t ip = 0;
    while (ip < raw_len) {
        int best_len = 0, best_dist = 0;
        if (ip + 3U <= raw_len) {
            uint32_t h3 = ((((uint32_t)raw[ip] << 16) | ((uint32_t)raw[ip + 1U] << 8) | raw[ip + 2U]) * 2654435761U) >> 17;
            int32_t cand = head[h3];
            head[h3] = (int32_t)ip;
            chain[ip & 32767U] = cand;

            int max_l = (raw_len - ip < 258U) ? (int)(raw_len - ip) : 258;
            int steps = 0;
            while (cand >= 0 && (ip - (size_t)cand) <= 32768U && best_len < max_l && steps < 12) {
                if (raw[(size_t)cand + (size_t)best_len] == raw[ip + (size_t)best_len] &&
                    raw[(size_t)cand] == raw[ip] && raw[(size_t)cand + 1U] == raw[ip + 1U] && raw[(size_t)cand + 2U] == raw[ip + 2U]) {
                    int ml = 3;
                    while (ml + 8 <= max_l) {
                        uint64_t a8, b8;
                        memcpy(&a8, raw + (size_t)cand + (size_t)ml, 8U);
                        memcpy(&b8, raw + ip + (size_t)ml, 8U);
                        if (a8 != b8) break;
                        ml += 8;
                    }
                    while (ml < max_l && raw[(size_t)cand + (size_t)ml] == raw[ip + (size_t)ml]) ml++;
                    if (ml > best_len) {
                        best_len = ml;
                        best_dist = (int)(ip - (size_t)cand);
                        if (ml >= 64 || ml >= max_l) break;
                    }
                }
                int32_t prev_c = chain[(size_t)cand & 32767U];
                if (prev_c >= cand) break;
                cand = prev_c;
                steps++;
            }
        }

        if (best_len >= 4) {
            int li_c = 28;
            for (int k = 0; k < 28; ++k) {
                if (best_len >= lbase[k] && best_len < lbase[k + 1]) { li_c = k; break; }
            }
            int sym = 257 + li_c;
            uint32_t hc = (sym <= 279) ? vga_rev_huff((uint32_t)(sym - 256), 7) : vga_rev_huff((uint32_t)(0xC0 + (sym - 280)), 8);
            int hb = (sym <= 279) ? 7 : 8;
            bitbuf |= ((uint64_t)hc << bitcnt); bitcnt += hb;
            int leb = lext[li_c];
            if (leb > 0) {
                bitbuf |= ((uint64_t)(uint32_t)(best_len - lbase[li_c]) << bitcnt);
                bitcnt += leb;
            }

            int di_c = 29;
            for (int k = 0; k < 29; ++k) {
                if (best_dist >= dbase[k] && best_dist < dbase[k + 1]) { di_c = k; break; }
            }
            uint32_t dc = (uint32_t)(VGA_REV8[di_c] >> 3);
            bitbuf |= ((uint64_t)dc << bitcnt); bitcnt += 5;
            int deb = dext[di_c];
            if (deb > 0) {
                bitbuf |= ((uint64_t)(uint32_t)(best_dist - dbase[di_c]) << bitcnt);
                bitcnt += deb;
            }
            VGA_FLUSH_BITS();

            if (best_len <= 16) {
                for (int s = 1; s < best_len; ++s) {
                    size_t p2 = ip + (size_t)s;
                    if (p2 + 3U <= raw_len) {
                        uint32_t h2 = ((((uint32_t)raw[p2] << 16) | ((uint32_t)raw[p2 + 1U] << 8) | raw[p2 + 2U]) * 2654435761U) >> 17;
                        chain[p2 & 32767U] = head[h2];
                        head[h2] = (int32_t)p2;
                    }
                }
            } else {
                size_t p2 = ip + (size_t)(best_len - 2);
                if (p2 + 3U <= raw_len) {
                    uint32_t h2 = ((((uint32_t)raw[p2] << 16) | ((uint32_t)raw[p2 + 1U] << 8) | raw[p2 + 2U]) * 2654435761U) >> 17;
                    chain[p2 & 32767U] = head[h2];
                    head[h2] = (int32_t)p2;
                }
            }
            ip += (size_t)best_len;
        } else {
            uint8_t lit = raw[ip];
            if (lit <= 143U) {
                bitbuf |= ((uint64_t)VGA_REV8[0x30U + lit] << bitcnt);
                bitcnt += 8;
            } else {
                uint32_t hc = vga_rev_huff(0x190U + (uint32_t)(lit - 144U), 9);
                bitbuf |= ((uint64_t)hc << bitcnt);
                bitcnt += 9;
            }
            if (bitcnt >= 32) VGA_FLUSH_BITS();
            ip++;
        }
    }

    bitcnt += 7;
    if (bitcnt & 7) bitcnt += (8 - (bitcnt & 7));
    VGA_FLUSH_BITS();
    #undef VGA_FLUSH_BITS

    if (pos + 32U > out_cap || (pos - z_start) > 0x7FFFFFFFU - 64U) {
        size_t nc = pos + 64U;
        if ((pos - z_start) > 0x7FFFFFFFU - 64U) { free(raw); free(work); free(head); free(chain); free(out); return NULL; }
        uint8_t *nb = (uint8_t *)realloc(out, nc);
        if (!nb) { free(raw); free(work); free(head); free(chain); free(out); return NULL; }
        out = nb; out_cap = nc;
    }
    vga_exp_wr_u32be(out + pos, vga_fast_adler32(raw, raw_len));
    pos += 4U;

    size_t idat_payload_len = pos - z_start;
    vga_exp_wr_u32be(out + idat_len_off, (uint32_t)idat_payload_len);
    vga_exp_wr_u32be(out + pos, vga_fast_crc32(out + idat_len_off + 4U, 4U + idat_payload_len));
    pos += 4U;

    vga_exp_wr_u32be(out + pos, 0U);
    memcpy(out + pos + 4U, "IEND", 4U);
    vga_exp_wr_u32be(out + pos + 8U, 0xAE426082U);
    pos += 12U;

    free(raw); free(work); free(head); free(chain);
    if (out_len) *out_len = pos;
    return out;
}

static inline uint8_t *vga_fast_encode_png_bgra_mem(const uint32_t *bgra, int w, int h, size_t *out_len) {
    return vga_encode_png_bgra_mem(bgra, w, h, out_len);
}

static inline uint8_t *vga_fast_encode_wav_pcm16_mem(const int16_t *pcm, int n_samples, int sr, size_t *out_len) {
    return vga_encode_wav_pcm16_mem(pcm, n_samples, sr, out_len);
}

#endif /* VGA_EXPORT_H */
