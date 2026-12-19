#ifndef VGA_SESSION_H
#define VGA_SESSION_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>
#include "vga_dsp.h"

/* -------------------------------------------------------------------------
   Shared Portable Session, Deep-Clone, Playable PCM16 & Time Helpers
   Used across Linux Desktop, Freestanding Windows, and Android JNI.
   All allocations are heap-backed (< 256 B stack frame per function).
   ------------------------------------------------------------------------- */

#define VGA_MAX_SESSION_TAKES 5

static int vga_clone_result(const VgaResult *src, VgaResult *dst) {
    if (!dst) return 0;
    if (src == dst) return 1;
    memset(dst, 0, sizeof(*dst));
    if (!src) return 0;
    *dst = *src;
    dst->segments = NULL;
    dst->pitch_curve = NULL;
    dst->modal_f0_values = NULL;
    dst->vowel_points = NULL;
    dst->n_segments = 0;
    dst->n_pitch_curve = 0;
    dst->n_modal_f0 = 0;
    dst->n_vowel_points = 0;

    if (src->segments && src->n_segments > 0) {
        dst->segments = (VgaTimelineSeg *)malloc((size_t)src->n_segments * sizeof(VgaTimelineSeg));
        if (!dst->segments) { vga_free_result(dst); return 0; }
        memcpy(dst->segments, src->segments, (size_t)src->n_segments * sizeof(VgaTimelineSeg));
        dst->n_segments = src->n_segments;
    }
    if (src->pitch_curve && src->n_pitch_curve > 0) {
        dst->pitch_curve = (VgaPitchPt *)malloc((size_t)src->n_pitch_curve * sizeof(VgaPitchPt));
        if (!dst->pitch_curve) { vga_free_result(dst); return 0; }
        memcpy(dst->pitch_curve, src->pitch_curve, (size_t)src->n_pitch_curve * sizeof(VgaPitchPt));
        dst->n_pitch_curve = src->n_pitch_curve;
    }
    if (src->modal_f0_values && src->n_modal_f0 > 0) {
        dst->modal_f0_values = (double *)malloc((size_t)src->n_modal_f0 * sizeof(double));
        if (!dst->modal_f0_values) { vga_free_result(dst); return 0; }
        memcpy(dst->modal_f0_values, src->modal_f0_values, (size_t)src->n_modal_f0 * sizeof(double));
        dst->n_modal_f0 = src->n_modal_f0;
    }
    if (src->vowel_points && src->n_vowel_points > 0) {
        dst->vowel_points = (VgaVowelPt *)malloc((size_t)src->n_vowel_points * sizeof(VgaVowelPt));
        if (!dst->vowel_points) { vga_free_result(dst); return 0; }
        memcpy(dst->vowel_points, src->vowel_points, (size_t)src->n_vowel_points * sizeof(VgaVowelPt));
        dst->n_vowel_points = src->n_vowel_points;
    }
    return 1;
}

static int vga_clone_audio_data(const VgaAudioData *src, VgaAudioData *dst) {
    if (!dst) return 0;
    if (src == dst) return (src->x44 && src->n44 > 0 && src->x16 && src->n16 > 0) ? 1 : 0;
    memset(dst, 0, sizeof(*dst));
    if (!src || !src->x44 || src->n44 <= 0 || !src->x16 || src->n16 <= 0) return 0;
    *dst = *src;
    dst->x44 = NULL;
    dst->x16 = NULL;
    dst->x12 = NULL;
    dst->x10 = NULL;
    if (src->x44 && src->n44 > 0) {
        dst->x44 = (double *)malloc((size_t)src->n44 * sizeof(double));
        if (!dst->x44) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x44, src->x44, (size_t)src->n44 * sizeof(double));
    }
    if (src->x16 && src->n16 > 0) {
        dst->x16 = (double *)malloc((size_t)src->n16 * sizeof(double));
        if (!dst->x16) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x16, src->x16, (size_t)src->n16 * sizeof(double));
    }
    if (src->x12 && src->n12 > 0) {
        dst->x12 = (double *)malloc((size_t)src->n12 * sizeof(double));
        if (!dst->x12) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x12, src->x12, (size_t)src->n12 * sizeof(double));
    } else {
        dst->n12 = 0;
    }
    if (src->x10 && src->n10 > 0) {
        dst->x10 = (double *)malloc((size_t)src->n10 * sizeof(double));
        if (!dst->x10) { vga_free_audio_data(dst); return 0; }
        memcpy(dst->x10, src->x10, (size_t)src->n10 * sizeof(double));
    } else {
        dst->n10 = 0;
    }
    return 1;
}

/* Generates undo-gain raw PCM16 + peak-normalized (0.90, max +20 dB) boosted PCM16 buffers (44.1 kHz). */
static int vga_build_playable_pcm16_pair(
    const VgaAudioData *audio, int max_sec,
    int16_t **out_raw, int16_t **out_boost, int *out_n
) {
    if (out_raw) *out_raw = NULL;
    if (out_boost) *out_boost = NULL;
    if (out_n) *out_n = 0;
    if (!audio || !audio->x44 || audio->n44 <= 0 || !out_raw || !out_boost || !out_n) return 0;

    int n = audio->n44;
    if (max_sec > 0) {
        int64_t lim = (int64_t)44100 * (int64_t)max_sec;
        if ((int64_t)n > lim) n = (int)lim;
    }

    double undo_scale = pow(10.0, -audio->gain_applied_db / 20.0);
    if (!isfinite(undo_scale) || undo_scale <= 0.0) undo_scale = 1.0;
    if (undo_scale > 100.0) undo_scale = 100.0;

    int16_t *raw = (int16_t *)malloc((size_t)n * sizeof(int16_t));
    int16_t *bst = (int16_t *)malloc((size_t)n * sizeof(int16_t));
    if (!raw || !bst) {
        free(raw);
        free(bst);
        return 0;
    }

    double peak = 0.001;
    for (int i = 0; i < n; ++i) {
        double av = fabs(audio->x44[i]);
        if (isfinite(av) && av > peak) peak = av;
    }
    double boost_gain = 0.90 / peak;
    if (boost_gain > 10.0) boost_gain = 10.0;
    for (int i = 0; i < n; ++i) {
        double s = isfinite(audio->x44[i]) ? audio->x44[i] : 0.0;
        double vr = vga_clamp(s * undo_scale, -1.0, 1.0);
        double vb = vga_clamp(s * boost_gain, -1.0, 1.0);
        raw[i] = (int16_t)(vr * 32767.0);
        bst[i] = (int16_t)(vb * 32767.0);
    }
    *out_raw = raw;
    *out_boost = bst;
    *out_n = n;
    return 1;
}

/* Rollover-safe & locale-independent time formatting (e.g. 59.96s -> "1:00.0", never "0:60.0") */
static inline void vga_fmt_mm_ss_tenths(double sec, char *out, size_t cap) {
    if (!out || cap == 0) return;
    if (sec < 0.0 || !isfinite(sec)) sec = 0.0;
    if (sec > 359999.9) sec = 359999.9;
    long tenths = (long)(sec * 10.0 + 0.5);
    if (tenths < 0L) tenths = 0L;
    long mins = tenths / 600L;
    long rem  = tenths % 600L;
    snprintf(out, cap, "%ld:%02ld.%ld", mins, rem / 10L, rem % 10L);
}

static inline void vga_fmt_mm2_ss_tenths(double sec, char *out, size_t cap) {
    if (!out || cap == 0) return;
    if (sec < 0.0 || !isfinite(sec)) sec = 0.0;
    if (sec > 359999.9) sec = 359999.9;
    long tenths = (long)(sec * 10.0 + 0.5);
    if (tenths < 0L) tenths = 0L;
    long mins = tenths / 600L;
    long rem  = tenths % 600L;
    snprintf(out, cap, "%02ld:%02ld.%ld", mins, rem / 10L, rem % 10L);
}

#endif /* VGA_SESSION_H */
