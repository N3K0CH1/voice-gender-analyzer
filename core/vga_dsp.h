#ifndef VGA_DSP_H
#define VGA_DSP_H

#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>
#include "vga_decoders.h"

/* Shared Psychoacoustic Pitch & Live Target Constants */
#define VGA_PITCH_BAND_MALE_LO     85.0
#define VGA_PITCH_BAND_MALE_HI    150.0
#define VGA_PITCH_BAND_NEUTRAL_LO 150.0
#define VGA_PITCH_BAND_NEUTRAL_HI 175.0
#define VGA_PITCH_BAND_FEMALE_LO  175.0
#define VGA_PITCH_BAND_FEMALE_HI  260.0

#define VGA_LIVE_TARGET_FEMALE_LO 175.0
#define VGA_LIVE_TARGET_FEMALE_HI 255.0
#define VGA_LIVE_TARGET_MALE_LO    85.0
#define VGA_LIVE_TARGET_MALE_HI   145.0
#define VGA_LIVE_TARGET_NB_LO     145.0
#define VGA_LIVE_TARGET_NB_HI     180.0

#define VGA_GATE_QUIET            0.70
#define VGA_GATE_NORMAL           1.00
#define VGA_GATE_NOISY            1.45

typedef struct { double re, im; } vga_cplx;

static inline vga_cplx vga_csub(vga_cplx a, vga_cplx b) { return (vga_cplx){a.re - b.re, a.im - b.im}; }
static inline vga_cplx vga_cmul(vga_cplx a, vga_cplx b) {
    return (vga_cplx){a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re};
}
static inline vga_cplx vga_cdiv(vga_cplx a, vga_cplx b) {
    double den = b.re * b.re + b.im * b.im;
    if (den < 1e-24) den = 1e-24;
    return (vga_cplx){(a.re * b.re + a.im * b.im) / den, (a.im * b.re - a.re * b.im) / den};
}
static inline double vga_cabs(vga_cplx z) { return sqrt(z.re * z.re + z.im * z.im); }

static inline double vga_clamp(double v, double lo, double hi) {
    if (!isfinite(v)) return 0.5 * (lo + hi);
    return (v < lo) ? lo : ((v > hi) ? hi : v);
}

static inline double vga_sigmoid(double z) {
    z = vga_clamp(z, -20.0, 20.0);
    return 1.0 / (1.0 + exp(-z));
}

static double vga_percentile_sorted(const double *s, int n, double q) {
    if (!s || n <= 0) return 0.0;
    double idx = vga_clamp(q, 0.0, 1.0) * (double)(n - 1);
    int lo = (int)floor(idx);
    int hi = (int)ceil(idx);
    if (lo == hi) return s[lo];
    double frac = idx - (double)lo;
    return s[lo] * (1.0 - frac) + s[hi] * frac;
}

static double vga_median_copy(const double *vals, int n) {
    if (!vals || n <= 0) return 0.0;
    double *tmp = (double *)malloc((size_t)n * sizeof(double));
    if (!tmp) return vals[0];
    memcpy(tmp, vals, (size_t)n * sizeof(double));
    qsort(tmp, (size_t)n, sizeof(double), vga_cmp_double_asc);
    double med = (n & 1) ? tmp[n / 2] : 0.5 * (tmp[n / 2 - 1] + tmp[n / 2]);
    free(tmp);
    return med;
}

/* -------------------------------------------------------------------------
   Core C DSP Kernels (exact match to voice_analyzer.py _C_DSP_SOURCE)
   ------------------------------------------------------------------------- */

static int vga_yin_pitch_track(
    const double *x, int n_samples, int sr, int hop, int w_len,
    int tau_min, int tau_max, double *out_f0, double *out_ap,
    double *out_hnr, double *out_rms, double *out_zcr, int n_frames
) {
    double *d = (double *)malloc((size_t)(tau_max + 1) * sizeof(double));
    double *cmndf = (double *)malloc((size_t)(tau_max + 1) * sizeof(double));
    if (!d || !cmndf) {
        free(d);
        free(cmndf);
        for (int f = 0; f < n_frames; ++f) {
            if (out_f0)  out_f0[f]  = -1.0;
            if (out_ap)  out_ap[f]  = 1.0;
            if (out_hnr) out_hnr[f] = -10.0;
            if (out_rms) out_rms[f] = 0.0;
            if (out_zcr) out_zcr[f] = 0.0;
        }
        return 0;
    }

    for (int f = 0; f < n_frames; ++f) {
        int start = f * hop;
        if (start + w_len + tau_max >= n_samples) {
            out_f0[f] = -1.0; out_ap[f] = 1.0; out_hnr[f] = 0.0;
            out_rms[f] = 0.0; out_zcr[f] = 0.0;
            continue;
        }
        double sum_sq = 0.0;
        int zc = 0;
        for (int j = 0; j < w_len; ++j) {
            double v = x[start + j];
            sum_sq += v * v;
            if (j > 0 && ((x[start + j] >= 0.0) != (x[start + j - 1] >= 0.0))) zc++;
        }
        double rms = sqrt(sum_sq / (double)w_len);
        double zcr = (double)zc / (double)w_len;
        out_rms[f] = rms;
        out_zcr[f] = zcr;

        if (rms < 0.004) {
            out_f0[f] = -1.0; out_ap[f] = 1.0; out_hnr[f] = -10.0;
            continue;
        }

        d[0] = 0.0;
        for (int tau = 1; tau <= tau_max; ++tau) {
            double s = 0.0;
            for (int j = 0; j < w_len; ++j) {
                double diff = x[start + j] - x[start + j + tau];
                s += diff * diff;
            }
            d[tau] = s;
        }

        cmndf[0] = 1.0;
        double rsum = 0.0;
        for (int tau = 1; tau <= tau_max; ++tau) {
            rsum += d[tau];
            cmndf[tau] = (rsum > 1e-18) ? (d[tau] * (double)tau / rsum) : 1.0;
        }

        int tau_est = -1;
        for (int tau = tau_min; tau <= tau_max; ++tau) {
            if (cmndf[tau] < 0.15) {
                if (tau >= 1 && cmndf[tau] > cmndf[tau - 1] &&
                    (tau == tau_max || cmndf[tau] <= cmndf[tau + 1])) {
                    continue;
                }
                while (tau + 1 <= tau_max && cmndf[tau + 1] < cmndf[tau]) tau++;
                /* Guard against high-formant (F3/F4) side-ripples on the shoulder of the fundamental valley:
                   check within +22% lag (same pitch period, well below 1.5x/2x subharmonics) for the true valley floor. */
                int valley_lim = tau + (tau / 5) + 3;
                if (valley_lim > tau_max) valley_lim = tau_max;
                for (int k = tau + 1; k <= valley_lim; ++k) {
                    if (cmndf[k] < cmndf[tau]) tau = k;
                }
                while (tau + 1 <= tau_max && cmndf[tau + 1] < cmndf[tau]) tau++;
                tau_est = tau;
                break;
            }
        }
        if (tau_est == -1) {
            int best_tau = tau_min;
            for (int tau = tau_min + 1; tau <= tau_max; ++tau) {
                if (cmndf[tau] < cmndf[best_tau]) best_tau = tau;
            }
            if (cmndf[best_tau] < 0.25) {
                tau_est = best_tau;
            } else {
                out_f0[f] = -1.0; out_ap[f] = cmndf[best_tau]; out_hnr[f] = -10.0;
                continue;
            }
        }

        int t15 = (tau_est * 3 + 1) / 2;
        if (tau_est > 0 && tau_est < 75 && t15 + 2 <= tau_max && cmndf[tau_est] > 0.04) {
            int best15 = t15;
            for (int k = t15 - 2; k <= t15 + 2; ++k) {
                if (k >= tau_min && k <= tau_max && cmndf[k] < cmndf[best15]) best15 = k;
            }
            if (cmndf[best15] < 0.04 && cmndf[best15] < 0.40 * cmndf[tau_est]) {
                while (best15 + 1 <= tau_max && cmndf[best15 + 1] < cmndf[best15]) best15++;
                tau_est = best15;
            }
        }
        int t20 = tau_est * 2;
        if (tau_est > 0 && t20 + 2 <= tau_max && cmndf[tau_est] > 0.10) {
            int best20 = t20;
            for (int k = t20 - 2; k <= t20 + 2; ++k) {
                if (k >= tau_min && k <= tau_max && cmndf[k] < cmndf[best20]) best20 = k;
            }
            if (cmndf[best20] < 0.045 && cmndf[best20] < 0.35 * cmndf[tau_est]) {
                while (best20 + 1 <= tau_max && cmndf[best20 + 1] < cmndf[best20]) best20++;
                tau_est = best20;
            }
        }

        double ap = cmndf[tau_est];
        double tau_refined = (double)tau_est;
        if (tau_est >= 1 && tau_est < tau_max) {
            double y0 = cmndf[tau_est - 1], y1 = cmndf[tau_est], y2 = cmndf[tau_est + 1];
            double curv = y0 + y2 - 2.0 * y1;
            if (curv > 1e-12) {
                double delta = (y0 - y2) / (2.0 * curv);
                if (fabs(delta) < 1.0) tau_refined += delta;
            }
        }

        int i_tau = (int)floor(tau_refined);
        double frac_t = tau_refined - (double)i_tau;
        double m1 = 0.0, m2 = 0.0;
        for (int j = 0; j < w_len; ++j) {
            int j2 = start + j + i_tau;
            int j2n = (j2 + 1 < n_samples) ? (j2 + 1) : j2;
            m1 += x[start + j];
            m2 += x[j2] * (1.0 - frac_t) + x[j2n] * frac_t;
        }
        m1 /= (double)w_len;
        m2 /= (double)w_len;

        double e0 = 0.0, et = 0.0, cross = 0.0;
        for (int j = 0; j < w_len; ++j) {
            int j2 = start + j + i_tau;
            int j2n = (j2 + 1 < n_samples) ? (j2 + 1) : j2;
            double v1 = x[start + j] - m1;
            double v2 = (x[j2] * (1.0 - frac_t) + x[j2n] * frac_t) - m2;
            e0 += v1 * v1;
            et += v2 * v2;
            cross += v1 * v2;
        }
        double denom_r = sqrt(e0 * et);
        double r_val = (denom_r > 1e-12) ? (cross / denom_r) : 0.0;
        double hnr = -10.0;
        if (r_val >= 0.9999) hnr = 40.0;
        else if (r_val > 0.0909) hnr = 10.0 * log10(r_val / (1.0 - r_val));

        out_f0[f] = (double)sr / tau_refined;
        out_ap[f] = ap;
        out_hnr[f] = hnr;
    }

    free(d);
    free(cmndf);
    return 1;
}

/* Exact Goertzel power |X(omega)|^2 on pre-windowed real buffer (1 cos call vs 2*N sin/cos) */
static inline double vga_goertzel_power_prewin(const double *seg_w, int win_len, int sr, double freq) {
    if (freq <= 20.0 || freq >= 0.49 * (double)sr) return 0.0;
    double omega = 2.0 * M_PI * freq / (double)sr;
    double two_cos = 2.0 * cos(omega);
    double s1 = 0.0, s2 = 0.0;
    for (int n = 0; n < win_len; ++n) {
        double s0 = seg_w[n] + two_cos * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    double p = s1 * s1 + s2 * s2 - two_cos * s1 * s2;
    return (p > 0.0 && isfinite(p)) ? p : 0.0;
}

static double vga_local_harmonic_peak_prewin(const double *seg_w, double inv_half_wsum, int win_len, int sr, double f_center) {
    double best_p = 0.0;
    for (int k = -4; k <= 4; ++k) {
        double p = vga_goertzel_power_prewin(seg_w, win_len, sr, f_center + (double)k * 2.5);
        if (p > best_p) best_p = p;
    }
    return (best_p > 0.0) ? (sqrt(best_p) * inv_half_wsum) : 0.0;
}

static void vga_dft_harmonics_batch(
    const double *x, int n_samples, int sr, const int *frame_starts,
    const double *f0s, int n_frames, int win_len, const double *f3_hints,
    double *out_h05, double *out_h1, double *out_h2, double *out_a3
) {
    double *hann = (double *)malloc((size_t)win_len * sizeof(double));
    double *seg_w = (double *)malloc((size_t)win_len * sizeof(double));
    if (!hann || !seg_w) { free(hann); free(seg_w); return; }
    double w_sum = 0.0;
    for (int n = 0; n < win_len; ++n) {
        hann[n] = 0.5 * (1.0 - cos(2.0 * M_PI * (double)n / (double)(win_len - 1)));
        w_sum += hann[n];
    }
    double inv_half_wsum = (w_sum > 1e-12) ? (1.0 / (w_sum * 0.5)) : 0.0;
    for (int i = 0; i < n_frames; ++i) {
        int s = frame_starts[i];
        double f0 = f0s[i];
        if (s < 0 || s + win_len > n_samples || f0 <= 30.0 || inv_half_wsum <= 0.0) {
            if (out_h05) out_h05[i] = 0.0;
            if (out_h1)  out_h1[i]  = 0.0;
            if (out_h2)  out_h2[i]  = 0.0;
            if (out_a3)  out_a3[i]  = 0.0;
            continue;
        }
        const double *seg = x + s;
        for (int n = 0; n < win_len; ++n) seg_w[n] = seg[n] * hann[n];
        if (out_h05) out_h05[i] = vga_local_harmonic_peak_prewin(seg_w, inv_half_wsum, win_len, sr, 0.5 * f0);
        if (out_h1)  out_h1[i]  = vga_local_harmonic_peak_prewin(seg_w, inv_half_wsum, win_len, sr, f0);
        if (out_h2)  out_h2[i]  = vga_local_harmonic_peak_prewin(seg_w, inv_half_wsum, win_len, sr, 2.0 * f0);

        if (out_a3) {
            double f3_c = f3_hints ? f3_hints[i] : 2750.0;
            if (f3_c < 1800.0 || f3_c > 3600.0) f3_c = 2750.0;
            double best_a3_p = 0.0;
            double nyq_lim = 0.49 * (double)sr;
            for (double f = f3_c - 240.0; f <= f3_c + 240.0; f += 30.0) {
                if (f <= 0.0 || f >= nyq_lim) continue;
                double p = vga_goertzel_power_prewin(seg_w, win_len, sr, f);
                if (p > best_a3_p) best_a3_p = p;
            }
            out_a3[i] = (best_a3_p > 0.0) ? (sqrt(best_a3_p) * inv_half_wsum) : 0.0;
        }
    }
    free(hann);
    free(seg_w);
}

static void vga_lpc_autocorr_batch(
    const double *x, int n_samples, const int *frame_starts, int n_frames,
    int win_len, int order, double preemph, double *out_coeffs, int *out_valid
) {
    double *hann = (double *)malloc((size_t)win_len * sizeof(double));
    double *seg = (double *)malloc((size_t)win_len * sizeof(double));
    double *r = (double *)malloc((size_t)(order + 1) * sizeof(double));
    double *a = (double *)malloc((size_t)(order + 1) * sizeof(double));
    double *new_a = (double *)malloc((size_t)(order + 1) * sizeof(double));
    if (!hann || !seg || !r || !a || !new_a) {
        free(hann); free(seg); free(r); free(a); free(new_a);
        return;
    }
    for (int n = 0; n < win_len; ++n) {
        hann[n] = 0.5 * (1.0 - cos(2.0 * M_PI * (double)n / (double)(win_len - 1)));
    }
    int stride = order + 1;
    for (int f = 0; f < n_frames; ++f) {
        int s = frame_starts[f];
        out_valid[f] = 0;
        if (s < 0 || s + win_len + 1 >= n_samples) continue;
        for (int n = 0; n < win_len; ++n) {
            seg[n] = (x[s + n + 1] - preemph * x[s + n]) * hann[n];
        }
        for (int lag = 0; lag <= order; ++lag) {
            double acc = 0.0;
            for (int n = 0; n < win_len - lag; ++n) acc += seg[n] * seg[n + lag];
            r[lag] = acc;
        }
        double e = r[0];
        if (e <= 1e-15) continue;
        a[0] = 1.0;
        for (int k = 1; k <= order; ++k) a[k] = 0.0;
        int ok = 1;
        for (int i = 1; i <= order; ++i) {
            double acc = r[i];
            for (int j = 1; j < i; ++j) acc += a[j] * r[i - j];
            double k = -acc / e;
            if (fabs(k) >= 0.999999) { ok = 0; break; }
            new_a[0] = 1.0;
            for (int j = 1; j < i; ++j) new_a[j] = a[j] + k * a[i - j];
            new_a[i] = k;
            for (int j = 0; j <= i; ++j) a[j] = new_a[j];
            e *= (1.0 - k * k);
            if (e <= 1e-15) { ok = 0; break; }
        }
        if (ok) {
            out_valid[f] = 1;
            for (int j = 0; j <= order; ++j) out_coeffs[f * stride + j] = a[j];
        }
    }
    free(hann); free(seg); free(r); free(a); free(new_a);
}

static void vga_spectrum_band_powers(
    const double *x, int n_samples, int sr, int start, int win_len,
    const double *freqs, int n_freqs, double *out_powers
) {
    if (start < 0 || start + win_len > n_samples) {
        for (int i = 0; i < n_freqs; ++i) out_powers[i] = 0.0;
        return;
    }
    double *seg_w = (double *)malloc((size_t)win_len * sizeof(double));
    if (!seg_w) {
        for (int i = 0; i < n_freqs; ++i) out_powers[i] = 0.0;
        return;
    }
    for (int n = 0; n < win_len; ++n) {
        double h = 0.5 * (1.0 - cos(2.0 * M_PI * (double)n / (double)(win_len - 1)));
        seg_w[n] = x[start + n] * h;
    }
    for (int i = 0; i < n_freqs; ++i) {
        out_powers[i] = vga_goertzel_power_prewin(seg_w, win_len, sr, freqs[i]);
    }
    free(seg_w);
}

static int vga_extract_pole_formants(const double *coeffs, int order, int sr, double max_freq, double *out_poles) {
    int p = order;
    if (p <= 0 || p > 16) return 0;
    vga_cplx roots[16];
    for (int k = 0; k < p; ++k) {
        double ang = 2.0 * M_PI * ((double)k + 0.17) / (double)p;
        roots[k] = (vga_cplx){0.75 * cos(ang), 0.75 * sin(ang)};
    }
    for (int iter = 0; iter < 75; ++iter) {
        double max_step = 0.0;
        for (int i = 0; i < p; ++i) {
            vga_cplx ri = roots[i];
            vga_cplx val = {coeffs[0], 0.0};
            for (int c = 1; c <= p; ++c) {
                val = vga_cmul(val, ri);
                val.re += coeffs[c];
            }
            vga_cplx prod = {1.0, 0.0};
            for (int j = 0; j < p; ++j) {
                if (i != j) {
                    vga_cplx diff = vga_csub(ri, roots[j]);
                    if (vga_cabs(diff) < 1e-12) diff = (vga_cplx){1e-12, 0.0};
                    prod = vga_cmul(prod, diff);
                }
            }
            vga_cplx step = vga_cdiv(val, prod);
            vga_cplx nr = vga_csub(ri, step);
            if (!isfinite(nr.re) || !isfinite(nr.im)) {
                roots[i] = ri;
                continue;
            }
            roots[i] = nr;
            double sm = vga_cabs(step);
            if (sm > max_step) max_step = sm;
        }
        if (max_step < 1e-9) break;
    }
    int cnt = 0;
    for (int i = 0; i < p; ++i) {
        vga_cplx z = roots[i];
        if (z.im > 1e-6) {
            double mag = vga_cabs(z);
            if (mag > 0.0 && mag < 1.0) {
                double freq = atan2(z.im, z.re) * (double)sr / (2.0 * M_PI);
                double bw = -((double)sr / M_PI) * log(mag);
                if (freq > 180.0 && freq < max_freq && bw < 600.0) {
                    out_poles[cnt++] = freq;
                }
            }
        }
    }
    qsort(out_poles, (size_t)cnt, sizeof(double), vga_cmp_double_asc);
    return cnt;
}

static double vga_lpc_inv_gain_sq(const double *coeffs, int order, int sr, double freq) {
    if (!coeffs || order <= 0 || sr <= 0) return 1.0;
    double w = 2.0 * M_PI * freq / (double)sr;
    double re = coeffs[0], im = 0.0;
    for (int k = 1; k <= order; ++k) {
        re += coeffs[k] * cos(w * (double)k);
        im -= coeffs[k] * sin(w * (double)k);
    }
    double d = re * re + im * im;
    return (d > 1e-18 && isfinite(d)) ? d : 1e-18;
}

static void vga_assign_band_formants_ex(
    const double *c_ref, int order_ref, int sr_ref,
    const double *p10, int n10, const double *p12, int n12, double f0_hint,
    double *out_f1, double *out_f2, double *out_f3, double *out_f4
) {
    const double *poles = (n10 >= 3) ? p10 : p12;
    int np = (n10 >= 3) ? n10 : n12;
    int has_cref = (c_ref != NULL && order_ref > 0 && sr_ref > 0 && ((n10 >= 3) || sr_ref >= 14000));
    double f1 = -1.0, f2 = -1.0, f3 = -1.0, f4 = -1.0;
    double f1_lo = 220.0;
    if (f0_hint > 0.0 && 0.90 * f0_hint > f1_lo) {
        f1_lo = 0.90 * f0_hint;
        if (f1_lo > 340.0) f1_lo = 340.0;
    }

    int start_idx = 0;
    /* Guard 1a: Reject spurious H1 glottal / voice-bar pole on soft or high-F0 voices.
       When poles[0] hugs H1 (<= 1.33*F0 and <= 375 Hz) and poles[1] lies in F1 range [420..1080 Hz],
       skip poles[0] if poles[1..] forms a complete F1-F2-F3 formant sequence (either poles[2] sits in
       mid F2 [1050..2580 Hz], or in open back vowels where F1/F2 merge, LPC gain at poles[1] is prominent). */
    if (np >= 3 && f0_hint >= 160.0 && poles[0] <= 1.33 * f0_hint && poles[0] <= 375.0 &&
        poles[1] >= 420.0 && poles[1] <= 1080.0) {
        int has_mid_f2 = (poles[2] > poles[1] + 200.0 && poles[2] >= 1050.0 && poles[2] <= 2580.0);
        int strong_open_f1 = 0;
        if (!has_mid_f2 && has_cref && poles[1] >= 560.0 && poles[2] >= 2200.0) {
            double d0 = vga_lpc_inv_gain_sq(c_ref, order_ref, sr_ref, poles[0]);
            double d1 = vga_lpc_inv_gain_sq(c_ref, order_ref, sr_ref, poles[1]);
            if ((d0 / d1) >= 0.35) strong_open_f1 = 1;
        }
        if (has_mid_f2 || strong_open_f1) {
            start_idx = 1;
        }
    }
    /* Guard 1b: On high-F0 voices (>= 220 Hz, e.g. 260-310 Hz), LPC can place a broad sub-formant
       glottal/H1-H2 source pole below 500 Hz (<= 1.75*F0) ahead of the full open-vowel formant triad
       poles[1..3] = [F1: 620..1080, F2: 1150..2650, F3: 2500..3680]. Skip poles[0] while keeping
       genuine close back /u/ ([~360, ~900, ~2850]) and mid /e/ ([~460, ~2100, ~2900]) untouched. */
    if (start_idx == 0 && np >= 4 && f0_hint >= 220.0 &&
        poles[0] <= 1.75 * f0_hint && poles[0] < 500.0 &&
        poles[1] >= 620.0 && poles[1] <= 1080.0 &&
        poles[2] > poles[1] + 220.0 && poles[2] >= 1150.0 && poles[2] <= 2650.0 &&
        poles[3] > poles[2] + 220.0 && poles[3] >= 2500.0 && poles[3] <= 3680.0) {
        start_idx = 1;
    }

    if (np > start_idx) {
        int f1_idx = -1;
        for (int i = start_idx; i < np; ++i) {
            if (poles[i] >= f1_lo && poles[i] <= 1100.0) { f1 = poles[i]; f1_idx = i; break; }
        }
        /* Guard 2: At high F0 (>= 220 Hz), merge harmonic-split F1 poles (2*F0 and 3*F0 straddling open F1)
           when both sit in F1 territory and a full F2+F3 structure still follows above them. */
        int f2_start = (f1_idx >= 0) ? (f1_idx + 1) : start_idx;
        int has_f2_f3_above = (f1_idx >= 0 && f1_idx + 3 < np &&
                               poles[f1_idx + 2] >= 1350.0 && poles[f1_idx + 2] <= 2650.0 &&
                               poles[f1_idx + 3] > poles[f1_idx + 2] + 220.0 &&
                               poles[f1_idx + 3] >= 2500.0 && poles[f1_idx + 3] <= 3680.0);
        if (f1_idx >= 0 && f0_hint >= 220.0 && f1_idx + 2 < np &&
            (fabs(f1 - 2.0 * f0_hint) <= 0.18 * f0_hint ||
             (has_f2_f3_above && f1 >= 1.55 * f0_hint && f1 <= 2.35 * f0_hint)) &&
            poles[f1_idx + 1] >= 620.0 && poles[f1_idx + 1] <= 1020.0 &&
            (poles[f1_idx + 1] - f1) <= 1.25 * f0_hint &&
            poles[f1_idx + 2] >= 1200.0 && poles[f1_idx + 2] <= 2650.0) {
            double w_a = 1.0, w_b = 1.0;
            if (has_cref) {
                w_a = 1.0 / sqrt(vga_lpc_inv_gain_sq(c_ref, order_ref, sr_ref, f1));
                w_b = 1.0 / sqrt(vga_lpc_inv_gain_sq(c_ref, order_ref, sr_ref, poles[f1_idx + 1]));
            }
            f1 = (w_a * f1 + w_b * poles[f1_idx + 1]) / (w_a + w_b);
            f2_start = f1_idx + 2;
        } else if (f1 > 0.0 && f0_hint >= 215.0 && f1 < 1.12 * f0_hint && f1 < 320.0) {
            /* De-bias close-vowel F1 (/i/, /u/) when pulled downward onto H1 */
            double floor_close = 0.5 * f1 + 0.5 * fmin(335.0, 1.28 * f0_hint);
            if (floor_close > f1) f1 = floor_close;
        }

        double f1b = (f1 > 0.0) ? f1 : 0.0;
        for (int i = f2_start; i < np; ++i) {
            if (poles[i] > f1b + 150.0 && poles[i] >= 700.0 && poles[i] <= 3100.0) { f2 = poles[i]; break; }
        }
        double f2b = (f2 > 0.0) ? f2 : ((f1 > 0.0) ? f1 : 0.0);
        for (int i = f2_start; i < np; ++i) {
            if (poles[i] > f2b + 200.0 && poles[i] >= 1900.0 && poles[i] <= 3650.0) { f3 = poles[i]; break; }
        }
        double f3b = (f3 > 0.0) ? f3 : ((f2 > 0.0) ? f2 : 0.0);
        for (int i = f2_start; i < np; ++i) {
            if (poles[i] > f3b + 250.0 && poles[i] >= 3150.0 && poles[i] <= 4750.0) { f4 = poles[i]; break; }
        }
    }
    if (n12 > 0) {
        double f4_floor = ((f3 > 0.0) ? f3 : ((f2 > 0.0) ? f2 : 2900.0)) + 250.0;
        if (f4_floor < 3150.0) f4_floor = 3150.0;
        double first_hi = -1.0, nearest = -1.0, best_dist = 1e9;
        for (int i = 0; i < n12; ++i) {
            if (p12[i] >= f4_floor && p12[i] <= 4750.0) {
                if (first_hi < 0.0) first_hi = p12[i];
                if (f4 > 0.0) {
                    double d = fabs(p12[i] - f4);
                    if (d < best_dist) { best_dist = d; nearest = p12[i]; }
                }
            }
        }
        if (f4 < 0.0 && first_hi > 0.0) f4 = first_hi;
        else if (f4 > 3650.0 && nearest > 0.0 && best_dist < 420.0 && nearest > f4) f4 = nearest;
    }
    *out_f1 = f1; *out_f2 = f2; *out_f3 = f3; *out_f4 = f4;
}

static double vga_h1_h2_formant_corr_db(double f0, double f1, double f2) {
    if (f0 <= 50.0 || f1 <= 150.0) return 0.0;
    double corr = 0.0;
    double forms[2] = {f1, f2};
    double bws[2] = {80.0 + 0.05 * f1, 90.0 + 0.06 * (f2 > 0.0 ? f2 : 1500.0)};
    int nf = (f2 > f1 + 150.0) ? 2 : 1;
    for (int i = 0; i < nf; ++i) {
        double fi = forms[i], bi = bws[i];
        double num = (fi * fi + 0.25 * bi * bi);
        num = num * num;
        double d1 = (fi * fi - f0 * f0);
        d1 = d1 * d1 + f0 * f0 * bi * bi;
        double f2h = 2.0 * f0;
        double d2 = (fi * fi - f2h * f2h);
        d2 = d2 * d2 + f2h * f2h * bi * bi;
        if (d1 > 1e-12 && d2 > 1e-12) {
            double l1 = 10.0 * log10(num / d1);
            double l2 = 10.0 * log10(num / d2);
            corr += (l1 - l2);
        }
    }
    return vga_clamp(corr, -10.0, 13.0);
}

static double vga_upper_quartile_f1(const double *f1_sorted, int n) {
    if (!f1_sorted || n <= 0) return -1.0;
    if (n < 4) return vga_percentile_sorted(f1_sorted, n, 0.78);
    int i0 = (int)floor(0.75 * (double)(n - 1));
    int i1 = (n >= 20) ? (int)floor(0.97 * (double)(n - 1)) : (n - 1);
    if (i1 < i0) i1 = i0;
    double sum = 0.0;
    int cnt = 0;
    for (int i = i0; i <= i1; ++i) {
        sum += f1_sorted[i];
        cnt++;
    }
    return (cnt > 0) ? (sum / (double)cnt) : f1_sorted[i0];
}

static int vga_estimate_bandwidth(const double *x44, int n44, const double *x16, int n16, int orig_sr) {
    const double *sig = (x44 && n44 > 1764) ? x44 : x16;
    int n_sig = (x44 && n44 > 1764) ? n44 : n16;
    double sr_sig = (x44 && n44 > 1764) ? 44100.0 : 16000.0;
    int win_s = (x44 && n44 > 1764) ? 1764 : 640;
    int hop = win_s / 2;
    typedef struct { double rms, t, zcr; } Cand;
    int max_cands = (n_sig > win_s) ? ((n_sig - win_s) / hop + 1) : 0;
    if (max_cands <= 0) return (orig_sr / 2 < 20000) ? (orig_sr / 2) : 20000;
    Cand *cands = (Cand *)malloc((size_t)max_cands * sizeof(Cand));
    if (!cands) return 16000;
    int nc = 0;
    for (int s = 0; s < n_sig - win_s; s += hop) {
        double ss = 0.0;
        int zc = 0;
        for (int j = 0; j < win_s; ++j) {
            double v = sig[s + j];
            ss += v * v;
            if (j > 0 && ((v >= 0.0) != (sig[s + j - 1] >= 0.0))) zc++;
        }
        double rms = sqrt(ss / (double)win_s);
        double zcr = (double)zc / (double)win_s;
        if (rms > 0.002) {
            cands[nc].rms = rms;
            cands[nc].zcr = zcr;
            cands[nc].t = (double)s / sr_sig;
            nc++;
        }
    }
    /* Find up to 6 loudest vowel frames + up to 6 high-ZCR fricative frames (heap scratch keeps stack < 512B) */
    typedef struct {
        double chosen_t[12];
        double quiet_t[4];
        double freqs[40];
        double band_max[40];
        double noise_floor[40];
        double pw[40];
        int band_ok[40];
    } VgaBwWork;
    VgaBwWork *bw = (VgaBwWork *)calloc(1, sizeof(VgaBwWork));
    if (!bw) {
        free(cands);
        return (orig_sr / 2 < 16000) ? (orig_sr / 2) : 16000;
    }
    int n_chosen = 0;
    for (int pass = 0; pass < 6 && nc > 0; ++pass) {
        int best_i = -1;
        for (int i = 0; i < nc; ++i) {
            if (cands[i].rms <= 0.025) continue;
            int ok = 1;
            for (int c = 0; c < n_chosen; ++c) {
                if (fabs(cands[i].t - bw->chosen_t[c]) < 0.22) { ok = 0; break; }
            }
            if (ok && (best_i < 0 || cands[i].rms > cands[best_i].rms)) best_i = i;
        }
        if (best_i < 0) break;
        bw->chosen_t[n_chosen++] = cands[best_i].t;
    }
    for (int pass = 0; pass < 6 && nc > 0 && n_chosen < 12; ++pass) {
        int best_i = -1;
        for (int i = 0; i < nc; ++i) {
            if (cands[i].zcr <= 0.14 || cands[i].rms <= 0.003) continue;
            int ok = 1;
            for (int c = 0; c < n_chosen; ++c) {
                if (fabs(cands[i].t - bw->chosen_t[c]) < 0.08) { ok = 0; break; }
            }
            if (ok && (best_i < 0 || cands[i].zcr * cands[i].rms > cands[best_i].zcr * cands[best_i].rms)) best_i = i;
        }
        if (best_i < 0) break;
        bw->chosen_t[n_chosen++] = cands[best_i].t;
    }
    /* Collect truly quiet broadband frames to estimate background hiss floor (exclude high-ZCR fricatives) */
    int n_quiet = 0;
    double max_cand_rms = 0.0;
    for (int i = 0; i < nc; ++i) if (cands[i].rms > max_cand_rms) max_cand_rms = cands[i].rms;
    for (int pass = 0; pass < 4 && nc > 0; ++pass) {
        int best_q = -1;
        for (int i = 0; i < nc; ++i) {
            if (cands[i].zcr > 0.22) continue;
            if (cands[i].rms > 0.016 && cands[i].rms > 0.20 * max_cand_rms) continue;
            int ok = 1;
            for (int q = 0; q < n_quiet; ++q) {
                if (fabs(cands[i].t - bw->quiet_t[q]) < 0.15) { ok = 0; break; }
            }
            if (ok && (best_q < 0 || cands[i].rms < cands[best_q].rms)) best_q = i;
        }
        if (best_q < 0) break;
        bw->quiet_t[n_quiet++] = cands[best_q].t;
    }

    free(cands);
    if (n_chosen == 0) {
        free(bw);
        return (orig_sr / 2 < 20000) ? (orig_sr / 2) : 20000;
    }

    for (int i = 0; i < 40; ++i) bw->freqs[i] = 500.0 * (double)(i + 1);
    int win44 = (int)(0.035 * 44100.0);
    if (!x44 || n44 < win44) {
        free(bw);
        int nyq = orig_sr / 2;
        return (nyq < 8000) ? nyq : 8000;
    }
    for (int c = 0; c < n_chosen; ++c) {
        int s44 = (int)(bw->chosen_t[c] * 44100.0);
        if (s44 >= 0 && s44 + win44 <= n44) {
            vga_spectrum_band_powers(x44, n44, 44100, s44, win44, bw->freqs, 40, bw->pw);
            for (int i = 0; i < 40; ++i) {
                if (bw->pw[i] > bw->band_max[i]) bw->band_max[i] = bw->pw[i];
            }
        }
    }
    int has_quiet_spec = 0;
    for (int q = 0; q < n_quiet; ++q) {
        int s44 = (int)(bw->quiet_t[q] * 44100.0);
        if (s44 >= 0 && s44 + win44 <= n44) {
            vga_spectrum_band_powers(x44, n44, 44100, s44, win44, bw->freqs, 40, bw->pw);
            has_quiet_spec = 1;
            for (int i = 0; i < 40; ++i) {
                if (bw->pw[i] > bw->noise_floor[i]) bw->noise_floor[i] = bw->pw[i];
            }
        }
    }
    double mx = 1e-18;
    for (int i = 0; i < 40; ++i) if (bw->band_max[i] > mx) mx = bw->band_max[i];
    double peak_db = 10.0 * log10(mx);
    for (int i = 0; i < 40; ++i) {
        double db = 10.0 * log10(bw->band_max[i] > 1e-18 ? bw->band_max[i] : 1e-18);
        bw->band_ok[i] = (mx > 1e-18 && bw->band_max[i] > 1e-18) &&
                         (db >= peak_db - 50.0) &&
                         (!has_quiet_spec || bw->band_max[i] > bw->noise_floor[i] * 4.0);
    }
    int eff_f = 3000;
    for (int i = 0; i < 40; ++i) {
        if (!bw->band_ok[i]) continue;
        if (bw->freqs[i] <= 6000.0) {
            eff_f = (int)bw->freqs[i];
        } else {
            int nbr = (i > 0 && bw->band_ok[i - 1]) + bw->band_ok[i] + (i + 1 < 40 && bw->band_ok[i + 1]);
            if (nbr >= 2) eff_f = (int)bw->freqs[i];
        }
    }
    free(bw);
    if (eff_f < 3400) eff_f = 3400;
    int nyq = orig_sr / 2;
    return (eff_f < nyq) ? eff_f : nyq;
}

typedef struct {
    double female_pct;
    double male_pct;
    char verdict_code[24];
    char conf_code[16];
    int has_prob[5];
    double probs[5];
    double norm_weights[5];
} VgaCalibratedScores;

static void vga_compute_calibrated_scores(
    int voiced_count, int modal_count, int clean_count, double snr_db,
    int eff_bw_hz, double clipped_pct, double f0_med, double f0_p10,
    double f3_med, double f4_med, double vtl_med, double f1_open_med,
    double f2_p75, int has_h1_h2, double h1_h2_med,
    int sib_count, double sib_cog_med, VgaCalibratedScores *out
) {
    if (!out) return;
    memset(out, 0, sizeof(*out));
    double snr_factor = vga_clamp((snr_db - 4.0) / 14.0, 0.45, 1.0);
    double sample_factor = vga_clamp((double)modal_count / 40.0, 0.45, 1.0);

    /* Pillar 1: F0 Pitch */
    double s_f0 = 12.0 * log2((f0_med > 40.0 ? f0_med : 40.0) / 160.0);
    double s_p10 = 12.0 * log2((f0_p10 > 40.0 ? f0_p10 : 40.0) / 140.0);
    double z_f0 = vga_clamp(0.78 * (s_f0 / 1.45) + 0.22 * (s_p10 / 1.60), -5.0, 5.0);
    double p_f0 = vga_sigmoid(z_f0);
    double w1 = 0.38 * (0.7 + 0.3 * sample_factor);

    /* Pillar 2: Vocal Tract (F3, F4, VTL) */
    double vt_w_sum = 0.0, vt_wz_sum = 0.0;
    if (f3_med > 0.0) { vt_w_sum += 0.35; vt_wz_sum += 0.35 * ((f3_med - 2685.0) / 140.0); }
    if (f4_med > 0.0 && eff_bw_hz >= 5000) { vt_w_sum += 0.35; vt_wz_sum += 0.35 * ((f4_med - 3750.0) / 190.0); }
    if (vtl_med > 0.0 && eff_bw_hz >= 3600) {
        double w_vtl = (eff_bw_hz >= 5000) ? 0.30 : 0.20;
        vt_w_sum += w_vtl;
        vt_wz_sum += w_vtl * ((15.95 - vtl_med) / 0.85);
    }
    double z_vt = 0.0, p_vt = 0.5, w2 = 0.0;
    int has_vt = 0;
    if (vt_w_sum > 0.0 && clean_count >= 5) {
        z_vt = vga_clamp(vt_wz_sum / vt_w_sum, -4.0, 4.0);
        p_vt = vga_sigmoid(z_vt);
        has_vt = 1;
        double bw_vt = (eff_bw_hz >= 5000) ? 1.0 : 0.55;
        w2 = 0.24 * vga_clamp((double)clean_count / 25.0, 0.4, 1.0) * bw_vt * snr_factor;
    }

    /* Pillar 3: Vowel Space */
    double vw_w_sum = 0.0, vw_wz_sum = 0.0;
    if (f1_open_med > 0.0) { vw_w_sum += 0.60; vw_wz_sum += 0.60 * ((f1_open_med - 650.0) / 65.0); }
    if (f2_p75 > 0.0) { vw_w_sum += 0.40; vw_wz_sum += 0.40 * ((f2_p75 - 1620.0) / 150.0); }
    double z_vw = 0.0, p_vw = 0.5, w3 = 0.0;
    int has_vw = 0;
    if (vw_w_sum > 0.0 && clean_count >= 5) {
        z_vw = vga_clamp(vw_wz_sum / vw_w_sum, -3.5, 3.5);
        p_vw = vga_sigmoid(z_vw);
        has_vw = 1;
        w3 = 0.14 * vga_clamp((double)clean_count / 25.0, 0.4, 1.0) * snr_factor;
    }

    /* Pillar 4: Glottal H1-H2 */
    double z_gl = 0.0, p_gl = 0.5, w4 = 0.0;
    int has_gl = 0;
    if (has_h1_h2 && clean_count >= 5 && eff_bw_hz >= 3400) {
        z_gl = vga_clamp((h1_h2_med - 3.2) / 2.8, -3.0, 3.0);
        p_gl = vga_sigmoid(z_gl);
        has_gl = 1;
        double clip_pen = (clipped_pct > 0.5) ? 0.5 : 1.0;
        double bw_gl = (eff_bw_hz >= 4500) ? 1.0 : 0.75;
        w4 = 0.12 * vga_clamp((double)clean_count / 25.0, 0.4, 1.0) * bw_gl * snr_factor * clip_pen;
    }

    /* Pillar 5: Sibilant CoG */
    double z_sb = 0.0, p_sb = 0.5, w5 = 0.0;
    int has_sb = 0;
    if (eff_bw_hz >= 9200 && sib_cog_med > 0.0 && sib_count >= 2) {
        z_sb = vga_clamp((sib_cog_med - 6500.0) / 650.0, -3.0, 3.0);
        p_sb = vga_sigmoid(z_sb);
        has_sb = 1;
        w5 = 0.12 * vga_clamp((double)sib_count / 6.0, 0.35, 1.0) * snr_factor;
    }

    double rw[5] = {w1, w2, w3, w4, w5};
    double zs[5] = {z_f0, z_vt, z_vw, z_gl, z_sb};
    double ps[5] = {p_f0, p_vt, p_vw, p_gl, p_sb};
    int hs[5] = {1, has_vt, has_vw, has_gl, has_sb};

    double wt = rw[0] + rw[1] + rw[2] + rw[3] + rw[4];
    for (int i = 0; i < 5; ++i) {
        out->has_prob[i] = hs[i];
        out->probs[i] = ps[i];
        out->norm_weights[i] = (wt > 0.0) ? (rw[i] / wt) : (i == 0 ? 1.0 : 0.0);
    }

    double p_lin = 0.0, z_comb = 0.0;
    for (int i = 0; i < 5; ++i) {
        if (hs[i]) {
            p_lin += out->norm_weights[i] * ps[i];
            z_comb += out->norm_weights[i] * zs[i];
        }
    }
    double p_final = vga_clamp(0.25 * p_lin + 0.75 * vga_sigmoid(z_comb), 0.01, 0.99);
    out->female_pct = round(p_final * 1000.0) / 10.0;
    out->male_pct = round((100.0 - out->female_pct) * 10.0) / 10.0;

    if (out->female_pct >= 75.0) snprintf(out->verdict_code, sizeof(out->verdict_code), "v_likely_f");
    else if (out->female_pct <= 25.0) snprintf(out->verdict_code, sizeof(out->verdict_code), "v_likely_m");
    else if (out->female_pct >= 60.0) snprintf(out->verdict_code, sizeof(out->verdict_code), "v_leaning_f");
    else if (out->female_pct <= 40.0) snprintf(out->verdict_code, sizeof(out->verdict_code), "v_leaning_m");
    else snprintf(out->verdict_code, sizeof(out->verdict_code), "v_ambiguous");

    double margin = fabs(out->female_pct - 50.0);
    if (margin >= 35.0 && voiced_count >= 120 && snr_db >= 10.0 && (has_vt || has_vw) &&
        clipped_pct < 2.0 && (!has_vt || fabs(p_f0 - p_vt) < 0.50)) {
        snprintf(out->conf_code, sizeof(out->conf_code), "c_high");
    } else if (margin >= 18.0 && voiced_count >= 50 && snr_db >= 6.0 && clipped_pct < 8.0) {
        snprintf(out->conf_code, sizeof(out->conf_code), "c_mod");
    } else {
        snprintf(out->conf_code, sizeof(out->conf_code), "c_low");
    }
}

/* -------------------------------------------------------------------------
   Full Structured Result Object
   ------------------------------------------------------------------------- */

typedef struct {
    double t_start, t_end, rms;
    double f0_median, hnr_median, f1, f2, f3, f4, local_female_pct;
} VgaTimelineSeg;

typedef struct {
    double t, f0, rms;
} VgaPitchPt;

typedef struct {
    double f1, f2;
} VgaVowelPt;

typedef struct {
    char filename[256];
    char filepath[512];
    char format_name[32];
    char codec[32];
    double total_duration_s;
    double analyzed_duration_s;
    int orig_sr;
    int orig_ch;
    int bit_rate;
    double orig_peak_dbfs;
    double orig_rms_dbfs;
    double clipped_pct;
    double snr_db;
    int effective_bandwidth_hz;
    double gain_applied_db;
    int noise_reduced;

    VgaCalibratedScores scores;
    double female_pct;
    double male_pct;
    int voiced_frames_total;
    int modal_voiced_frames;
    int clean_vowel_frames;
    double voiced_duration_s;
    double vocal_fry_pct;
    int octave_corrections_count;

    int has_bimodal;
    double bimodal_d, bimodal_pct1, bimodal_hz1, bimodal_pct2, bimodal_hz2;

    double f0_median, f0_mean, f0_std_hz, f0_std_st;
    double f0_p10, f0_p25, f0_p75, f0_p90, f0_min, f0_max;
    double jitter_local_pct, shimmer_local_pct;

    double f1_median, f2_median, f3_median, f4_median;
    double delta_f_hz, vtl_cm;
    double f1_open_median, f2_front_median, f2_p75;

    int has_h1_h2, has_h1_a3;
    double h1_h2_median_db, h1_h2_mean_db, h1_a3_median_db, hnr_median_db;

    int sibilant_frames;
    double sibilant_cog_hz, sibilant_peak_hz;

    VgaTimelineSeg *segments;
    int n_segments;
    VgaPitchPt *pitch_curve;
    int n_pitch_curve;
    double *modal_f0_values;
    int n_modal_f0;
    VgaVowelPt *vowel_points;
    int n_vowel_points;
} VgaResult;

static void vga_free_result(VgaResult *r) {
    if (!r) return;
    free(r->segments);
    free(r->pitch_curve);
    free(r->modal_f0_values);
    free(r->vowel_points);
    memset(r, 0, sizeof(*r));
}

static void vga_butterworth_hp70_f64(double *buf, int n, int sr) {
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
    double x0 = isfinite(buf[0]) ? buf[0] : 0.0;
    double z1 = -b0 * x0, z2 = b2 * x0;
    for (int i = 0; i < n; ++i) {
        double x = isfinite(buf[i]) ? buf[i] : 0.0;
        double y = b0 * x + z1;
        z1 = b1 * x - a1 * y + z2;
        z2 = b2 * x - a2 * y;
        if (!isfinite(z1) || fabs(z1) < 1e-30) z1 = 0.0;
        if (!isfinite(z2) || fabs(z2) < 1e-30) z2 = 0.0;
        buf[i] = (isfinite(y) && fabs(y) >= 1e-30) ? y : 0.0;
    }
}

static double vga_frame_diff_ratio_f64(const double *x, int start, int win_len) {
    if (!x || win_len < 4) return 1.0;
    double s_sq = 0.0, d_sq = 0.0;
    for (int j = 0; j < win_len; ++j) {
        double v = x[start + j];
        s_sq += v * v;
        if (j > 0) {
            double dv = v - x[start + j - 1];
            d_sq += dv * dv;
        }
    }
    if (s_sq <= 1e-18) return 0.0;
    return sqrt(d_sq / s_sq);
}

static void vga_fft_radix2(double *re, double *im, int n, int inv) {
    if (!re || !im || n < 2) return;
    for (int i = 1, j = 0; i < n; ++i) {
        int bit = n >> 1;
        for (; j & bit; bit >>= 1) j ^= bit;
        j ^= bit;
        if (i < j) {
            double tr = re[i]; re[i] = re[j]; re[j] = tr;
            double ti = im[i]; im[i] = im[j]; im[j] = ti;
        }
    }
    for (int len = 2; len <= n; len <<= 1) {
        double ang = (inv ? 2.0 : -2.0) * M_PI / (double)len;
        double wlen_re = cos(ang), wlen_im = sin(ang);
        int half = len >> 1;
        for (int i = 0; i < n; i += len) {
            double w_re = 1.0, w_im = 0.0;
            for (int j = 0; j < half; ++j) {
                int u_idx = i + j, v_idx = u_idx + half;
                double vr = re[v_idx] * w_re - im[v_idx] * w_im;
                double vi = re[v_idx] * w_im + im[v_idx] * w_re;
                double ur = re[u_idx], ui = im[u_idx];
                re[u_idx] = ur + vr; im[u_idx] = ui + vi;
                re[v_idx] = ur - vr; im[v_idx] = ui - vi;
                double nw_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = nw_re;
            }
        }
    }
    if (inv) {
        double inv_n = 1.0 / (double)n;
        for (int i = 0; i < n; ++i) { re[i] *= inv_n; im[i] *= inv_n; }
    }
}

/* Conservative STFT Wiener spectral denoiser; bypasses clean or continuous speech */
static int vga_spectral_denoise_f64(double *buf, int n, int sr, double *out_snr_db) {
    int nfft = (sr > 24000) ? 1024 : 512;
    int hop = nfft / 4;
    int nbins = nfft / 2 + 1;
    if (!buf || n < nfft + hop || sr < 2000) return 0;

    int step_f = sr / 50;
    if (step_f < 64) step_f = 64;
    int nf_rms = n / step_f;
    if (nf_rms < 10) return 0;
    double *frm_rms = (double *)malloc((size_t)nf_rms * sizeof(double));
    if (!frm_rms) return 0;
    for (int f = 0; f < nf_rms; ++f) {
        double ss = 0.0;
        int off = f * step_f;
        for (int j = 0; j < step_f; ++j) {
            double v = buf[off + j];
            ss += v * v;
        }
        frm_rms[f] = sqrt(ss / (double)step_f);
    }
    qsort(frm_rms, (size_t)nf_rms, sizeof(double), vga_cmp_double_asc);
    double p03 = vga_percentile_sorted(frm_rms, nf_rms, 0.03);
    double p08 = vga_percentile_sorted(frm_rms, nf_rms, 0.08);
    double p90 = vga_percentile_sorted(frm_rms, nf_rms, 0.90);
    free(frm_rms);

    if (p90 < 1e-6) return 0;
    double snr_est = 20.0 * log10(fmax(p90, 1e-7) / fmax(p08, 1e-7));
    double snr_p03 = 20.0 * log10(fmax(p90, 1e-7) / fmax(p03, 1e-7));
    if (out_snr_db) *out_snr_db = snr_est;

    /* Preserve clean speech and uninterrupted continuous speech (plosive closures in p03 reveal clean floor) */
    if (p03 < 1.5e-4 || (p90 / fmax(p08, 1e-7)) < 1.45 || snr_est >= 27.0 || snr_p03 >= 26.5) return 0;

    int n_stft = (n - nfft) / hop + 1;
    if (n_stft < 8) return 0;

    double *win = (double *)malloc((size_t)nfft * sizeof(double));
    double *re = (double *)malloc((size_t)nfft * sizeof(double));
    double *im = (double *)malloc((size_t)nfft * sizeof(double));
    double *noise_P = (double *)calloc((size_t)nbins, sizeof(double));
    double *prev_clean_P = (double *)calloc((size_t)nbins, sizeof(double));
    double *gain = (double *)malloc((size_t)nbins * sizeof(double));
    double *gain_sm = (double *)malloc((size_t)nbins * sizeof(double));
    double *frm_e = (double *)malloc((size_t)n_stft * sizeof(double));
    double *frm_e_sort = (double *)malloc((size_t)n_stft * sizeof(double));
    double *out_acc = (double *)calloc((size_t)n, sizeof(double));
    double *w_sum = (double *)calloc((size_t)n, sizeof(double));

    if (!win || !re || !im || !noise_P || !prev_clean_P || !gain || !gain_sm || !frm_e || !frm_e_sort || !out_acc || !w_sum) {
        free(win); free(re); free(im); free(noise_P); free(prev_clean_P);
        free(gain); free(gain_sm); free(frm_e); free(frm_e_sort); free(out_acc); free(w_sum);
        return 0;
    }

    for (int i = 0; i < nfft; ++i) {
        double h = 0.5 * (1.0 - cos(2.0 * M_PI * (double)i / (double)nfft));
        win[i] = sqrt(h > 0.0 ? h : 0.0);
    }
    for (int t = 0; t < n_stft; ++t) {
        int off = t * hop;
        double e = 0.0;
        for (int j = 0; j < nfft; ++j) {
            double v = buf[off + j] * win[j];
            e += v * v;
        }
        frm_e[t] = e;
        frm_e_sort[t] = e;
    }
    qsort(frm_e_sort, (size_t)n_stft, sizeof(double), vga_cmp_double_asc);
    int p10_idx = (int)(0.10 * (double)(n_stft - 1));
    if (p10_idx < 2 && n_stft >= 3) p10_idx = 2;
    double eth_noise = frm_e_sort[p10_idx];

    int noise_cnt = 0;
    for (int t = 0; t < n_stft; ++t) {
        if (frm_e[t] > eth_noise) continue;
        int off = t * hop;
        for (int j = 0; j < nfft; ++j) { re[j] = buf[off + j] * win[j]; im[j] = 0.0; }
        vga_fft_radix2(re, im, nfft, 0);
        for (int k = 0; k < nbins; ++k) noise_P[k] += re[k] * re[k] + im[k] * im[k];
        noise_cnt++;
    }
    if (noise_cnt < 1) {
        free(win); free(re); free(im); free(noise_P); free(prev_clean_P);
        free(gain); free(gain_sm); free(frm_e); free(frm_e_sort); free(out_acc); free(w_sum);
        return 0;
    }
    double inv_nc = 1.15 / (double)noise_cnt;
    for (int k = 0; k < nbins; ++k) {
        noise_P[k] *= inv_nc;
        if (noise_P[k] < 1e-18) noise_P[k] = 1e-18;
        prev_clean_P[k] = noise_P[k] * 0.5;
    }

    const double alpha_dd = 0.90;
    const double g_min = 0.25;
    for (int t = 0; t < n_stft; ++t) {
        int off = t * hop;
        for (int j = 0; j < nfft; ++j) { re[j] = buf[off + j] * win[j]; im[j] = 0.0; }
        vga_fft_radix2(re, im, nfft, 0);
        for (int k = 0; k < nbins; ++k) {
            double p_obs = re[k] * re[k] + im[k] * im[k];
            double np = noise_P[k];
            double gamma = p_obs / np;
            double xi_inst = (gamma > 1.0) ? (gamma - 1.0) : 0.0;
            double xi = alpha_dd * (prev_clean_P[k] / np) + (1.0 - alpha_dd) * xi_inst;
            double g = xi / (1.0 + xi);
            if (g < g_min) g = g_min;
            if (g > 1.0) g = 1.0;
            gain[k] = g;
            prev_clean_P[k] = g * g * p_obs;
        }
        gain_sm[0] = 0.8 * gain[0] + 0.2 * gain[1];
        for (int k = 1; k < nbins - 1; ++k) {
            gain_sm[k] = 0.2 * gain[k - 1] + 0.6 * gain[k] + 0.2 * gain[k + 1];
        }
        gain_sm[nbins - 1] = 0.2 * gain[nbins - 2] + 0.8 * gain[nbins - 1];

        re[0] *= gain_sm[0]; im[0] = 0.0;
        for (int k = 1; k < nbins - 1; ++k) {
            re[k] *= gain_sm[k];
            im[k] *= gain_sm[k];
            re[nfft - k] = re[k];
            im[nfft - k] = -im[k];
        }
        re[nbins - 1] *= gain_sm[nbins - 1]; im[nbins - 1] = 0.0;
        vga_fft_radix2(re, im, nfft, 1);

        for (int j = 0; j < nfft; ++j) {
            out_acc[off + j] += re[j] * win[j];
            w_sum[off + j] += win[j] * win[j];
        }
    }

    for (int i = 0; i < n; ++i) {
        if (w_sum[i] > 1e-12) buf[i] = out_acc[i] / w_sum[i];
    }

    free(win); free(re); free(im); free(noise_P); free(prev_clean_P);
    free(gain); free(gain_sm); free(frm_e); free(frm_e_sort); free(out_acc); free(w_sum);
    return 1;
}

static inline int vga_denoise_live_pcm_f32(float *pcm, int n, int sr) {
    if (!pcm || n < 2048 || sr < 8000) return 0;
    double *d = (double *)malloc((size_t)n * sizeof(double));
    if (!d) return 0;
    double mean = 0.0;
    for (int i = 0; i < n; ++i) {
        double v = isfinite(pcm[i]) ? (double)pcm[i] : 0.0;
        d[i] = v;
        mean += v;
    }
    mean /= (double)n;
    for (int i = 0; i < n; ++i) d[i] -= mean;
    vga_butterworth_hp70_f64(d, n, sr);
    int applied = vga_spectral_denoise_f64(d, n, sr, NULL);
    if (applied) {
        for (int i = 0; i < n; ++i) {
            double v = vga_clamp(d[i], -1.0, 1.0);
            pcm[i] = (float)v;
        }
    }
    free(d);
    return applied;
}

static int vga_analyze_audio(
    const VgaAudioData *a, const char *filename, const char *filepath,
    double noise_gate_mult, VgaResult *out, char *err_buf, int err_cap
) {
    if (!out) return 0;
    memset(out, 0, sizeof(*out));
    if (!a || !a->x44 || !a->x16 || !a->x12 || !a->x10 ||
        a->n44 <= 0 || a->n16 < 600 || a->n12 <= 0 || a->n10 <= 0) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Invalid or empty audio buffers.");
        return 0;
    }
    out->f1_median = out->f2_median = out->f3_median = out->f4_median = -1.0;
    out->delta_f_hz = out->vtl_cm = -1.0;
    out->f1_open_median = out->f2_front_median = out->f2_p75 = -1.0;
    out->sibilant_cog_hz = out->sibilant_peak_hz = -1.0;
    out->hnr_median_db = -99.0;
    out->noise_reduced = a->pre_denoised ? 1 : 0;

    snprintf(out->filename, sizeof(out->filename), "%s", filename ? filename : "audio");
    snprintf(out->filepath, sizeof(out->filepath), "%s", filepath ? filepath : "audio");
    snprintf(out->format_name, sizeof(out->format_name), "%s", a->format_name);
    snprintf(out->codec, sizeof(out->codec), "%s", a->codec);
    out->total_duration_s = a->total_duration_s;
    out->analyzed_duration_s = a->analyzed_duration_s;
    out->orig_sr = a->orig_sr;
    out->orig_ch = a->orig_ch;
    out->bit_rate = a->bit_rate;
    out->orig_peak_dbfs = a->orig_peak_dbfs;
    out->orig_rms_dbfs = a->orig_rms_dbfs;
    out->clipped_pct = a->clipped_pct;
    out->snr_db = a->snr_db;
    out->gain_applied_db = a->gain_applied_db;
    out->effective_bandwidth_hz = vga_estimate_bandwidth(a->x44, a->n44, a->x16, a->n16, a->orig_sr);

    int sr16 = 16000, hop16 = 160, w16 = 320, tau_min = 36, tau_max = 260;
    int n_frames = (a->n16 - w16 - tau_max) / hop16;
    if (n_frames <= 0) {
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Audio too short for frame analysis.");
        return 0;
    }

    double *x16_w = (double *)malloc((size_t)a->n16 * sizeof(double));
    double *x12_w = (double *)malloc((size_t)a->n12 * sizeof(double));
    double *x10_w = (double *)malloc((size_t)a->n10 * sizeof(double));
    double *f0_raw = (double *)malloc((size_t)n_frames * sizeof(double));
    double *ap_raw = (double *)malloc((size_t)n_frames * sizeof(double));
    double *hnr_raw = (double *)malloc((size_t)n_frames * sizeof(double));
    double *rms_raw = (double *)malloc((size_t)n_frames * sizeof(double));
    double *zcr_raw = (double *)malloc((size_t)n_frames * sizeof(double));
    double *f0_corr = (double *)malloc((size_t)n_frames * sizeof(double));
    int *voiced_idx = (int *)malloc((size_t)n_frames * sizeof(int));
    uint8_t *is_voiced = (uint8_t *)calloc((size_t)n_frames, 1);
    uint8_t *is_modal = (uint8_t *)calloc((size_t)n_frames, 1);

    if (!x16_w || !x12_w || !x10_w || !f0_raw || !ap_raw || !hnr_raw || !rms_raw || !zcr_raw || !f0_corr || !voiced_idx || !is_voiced || !is_modal) {
        free(x16_w); free(x12_w); free(x10_w);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory during pitch analysis.");
        return 0;
    }
    memcpy(x16_w, a->x16, (size_t)a->n16 * sizeof(double));
    memcpy(x12_w, a->x12, (size_t)a->n12 * sizeof(double));
    memcpy(x10_w, a->x10, (size_t)a->n10 * sizeof(double));

    int dn16 = (!a->pre_denoised) ? vga_spectral_denoise_f64(x16_w, a->n16, 16000, NULL) : 0;
    if (dn16) {
        vga_spectral_denoise_f64(x12_w, a->n12, 12000, NULL);
        vga_spectral_denoise_f64(x10_w, a->n10, 10000, NULL);
        out->noise_reduced = 1;
    }

    if (!vga_yin_pitch_track(x16_w, a->n16, sr16, hop16, w16, tau_min, tau_max, f0_raw, ap_raw, hnr_raw, rms_raw, zcr_raw, n_frames)) {
        free(x16_w); free(x12_w); free(x10_w);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory during pitch analysis.");
        return 0;
    }
    memcpy(f0_corr, f0_raw, (size_t)n_frames * sizeof(double));

    double p95_rms = 0.0, p10_rms = 0.0, noise_rms = 0.0;
    {
        double *r_sort = (double *)malloc((size_t)n_frames * sizeof(double));
        double *uv_rms = (double *)malloc((size_t)n_frames * sizeof(double));
        if (r_sort) {
            memcpy(r_sort, rms_raw, (size_t)n_frames * sizeof(double));
            qsort(r_sort, (size_t)n_frames, sizeof(double), vga_cmp_double_asc);
            p95_rms = vga_percentile_sorted(r_sort, n_frames, 0.95);
            p10_rms = vga_percentile_sorted(r_sort, n_frames, 0.10);
            free(r_sort);
        } else {
            for (int i = 0; i < n_frames; ++i) if (rms_raw[i] > p95_rms) p95_rms = rms_raw[i];
        }
        noise_rms = p10_rms;
        int n_uv = 0;
        if (uv_rms) {
            for (int i = 0; i < n_frames; ++i) {
                if (ap_raw[i] >= 0.25 || hnr_raw[i] < 4.0 || f0_raw[i] <= 0.0) {
                    uv_rms[n_uv++] = rms_raw[i];
                }
            }
            if (n_uv >= 8) {
                qsort(uv_rms, (size_t)n_uv, sizeof(double), vga_cmp_double_asc);
                double p20_uv = vga_percentile_sorted(uv_rms, n_uv, 0.20);
                if (p20_uv > noise_rms) noise_rms = p20_uv;
            }
            free(uv_rms);
        }
        double max_noise_cap = (n_uv > (int)(0.80 * (double)n_frames)) ? (0.65 * p95_rms) : (0.18 * p95_rms);
        if (noise_rms > max_noise_cap) noise_rms = max_noise_cap;
    }
    double ng_mult = vga_clamp(noise_gate_mult, 0.70, 1.45);
    double ng_clip = (ng_mult < 1.3) ? ng_mult : 1.3;
    double eth1 = 0.015 * ng_mult;
    double eth2 = 0.08 * p95_rms * ng_clip;
    double eth_noise = 1.85 * noise_rms * ng_mult;
    double energy_thresh = (eth1 > eth2) ? eth1 : eth2;
    if (eth_noise > energy_thresh) energy_thresh = eth_noise;

    for (int i = 0; i < n_frames; ++i) {
        if (rms_raw[i] >= energy_thresh && zcr_raw[i] < 0.35 &&
            ap_raw[i] < 0.20 && hnr_raw[i] >= 2.0 && f0_raw[i] > 65.0) {
            if (f0_raw[i] < 140.0 && i * hop16 + w16 <= a->n16 &&
                vga_frame_diff_ratio_f64(x16_w, i * hop16, w16) < 0.060) {
                continue;
            }
            is_voiced[i] = 1;
        }
    }
    /* Bridge 1-2 frame dropouts surrounded by valid speech, then reject < 30ms islands */
    for (int i = 1; i + 1 < n_frames; ++i) {
        if (is_voiced[i]) continue;
        int right_v = (is_voiced[i + 1] || (i + 2 < n_frames && is_voiced[i + 2]));
        if (is_voiced[i - 1] && right_v &&
            rms_raw[i] >= 0.65 * energy_thresh && zcr_raw[i] < 0.40 &&
            ap_raw[i] < 0.28 && hnr_raw[i] >= 0.5 && f0_raw[i] > 65.0) {
            if (f0_raw[i] < 140.0 && i * hop16 + w16 <= a->n16 &&
                vga_frame_diff_ratio_f64(x16_w, i * hop16, w16) < 0.060) {
                continue;
            }
            is_voiced[i] = 1;
        }
    }
    for (int i = 0; i < n_frames; ) {
        if (!is_voiced[i]) { ++i; continue; }
        int j = i;
        while (j < n_frames && is_voiced[j]) ++j;
        if (j - i < 3) {
            for (int k = i; k < j; ++k) is_voiced[k] = 0;
        }
        i = j;
    }
    int n_voiced = 0;
    for (int i = 0; i < n_frames; ++i) {
        if (is_voiced[i]) voiced_idx[n_voiced++] = i;
    }
    if (n_voiced < 5) {
        free(x16_w); free(x12_w); free(x10_w);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Insufficient voiced human speech detected (only %d voiced frames).", n_voiced);
        return 0;
    }

    /* Subharmonic & Octave-Doubling Guard */
    int *v_idx40 = (int *)malloc((size_t)n_voiced * sizeof(int));
    int *v_starts = (int *)malloc((size_t)n_voiced * sizeof(int));
    double *v_f0s = (double *)malloc((size_t)n_voiced * sizeof(double));
    double *h05 = (double *)calloc((size_t)n_voiced, sizeof(double));
    double *h1 = (double *)calloc((size_t)n_voiced, sizeof(double));
    double *h2 = (double *)calloc((size_t)n_voiced, sizeof(double));
    if (!v_idx40 || !v_starts || !v_f0s || !h05 || !h1 || !h2) {
        free(x16_w); free(x12_w); free(x10_w);
        free(v_idx40); free(v_starts); free(v_f0s);
        free(h05); free(h1); free(h2);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory during harmonic analysis.");
        return 0;
    }
    int n_v40 = 0;
    for (int k = 0; k < n_voiced; ++k) {
        int idx = voiced_idx[k];
        if (idx * hop16 + 640 <= a->n16) {
            v_idx40[n_v40] = idx;
            v_starts[n_v40] = idx * hop16;
            v_f0s[n_v40] = f0_corr[idx];
            n_v40++;
        }
    }
    vga_dft_harmonics_batch(x16_w, a->n16, sr16, v_starts, v_f0s, n_v40, 640, NULL, h05, h1, h2, NULL);

    int octave_fixes = 0;
    double *hann640 = NULL;
    double hann_inv_hw = 0.0;
    for (int k = 0; k < n_v40; ++k) {
        int idx = v_idx40[k];
        if (h1[k] > 1e-9 && f0_corr[idx] > 156.0 && (h05[k] / h1[k]) > 0.45) {
            /* Also require odd subharmonic multiple (1.5 * f0 = 3 * f0_true) to rule out 100 Hz hum */
            if (!hann640) {
                hann640 = (double *)malloc(1280 * sizeof(double));
                if (hann640) {
                    double ws = 0.0;
                    for (int n = 0; n < 640; ++n) {
                        hann640[n] = 0.5 * (1.0 - cos(2.0 * M_PI * (double)n / 639.0));
                        ws += hann640[n];
                    }
                    hann_inv_hw = (ws > 1e-12) ? (1.0 / (ws * 0.5)) : 0.0;
                }
            }
            double h15 = 0.0;
            if (hann640 && hann_inv_hw > 0.0 && v_starts[k] + 640 <= a->n16) {
                double *seg_w = hann640 + 640;
                const double *seg = x16_w + v_starts[k];
                for (int n = 0; n < 640; ++n) seg_w[n] = seg[n] * hann640[n];
                h15 = vga_local_harmonic_peak_prewin(seg_w, hann_inv_hw, 640, sr16, 1.5 * f0_corr[idx]);
            }
            if (hann640 && (h15 / h1[k]) > 0.25) {
                f0_corr[idx] *= 0.5;
                octave_fixes++;
            }
        }
    }
    free(hann640);

    /* Single-frame octave glitch despiker between consistent voiced neighbors */
    for (int i = 1; i + 1 < n_frames; ++i) {
        if (!is_voiced[i - 1] || !is_voiced[i] || !is_voiced[i + 1]) continue;
        double fl = f0_corr[i - 1], fc = f0_corr[i], fr = f0_corr[i + 1];
        if (fl <= 65.0 || fc <= 65.0 || fr <= 65.0) continue;
        if (fabs(12.0 * log2(fl / fr)) <= 2.5) {
            double ref = sqrt(fl * fr);
            double rat = fc / ref;
            if (rat >= 1.88 && rat <= 2.12 && fc * 0.5 >= 65.0) {
                f0_corr[i] = fc * 0.5;
                octave_fixes++;
            } else if (rat >= 0.47 && rat <= 0.53 && fc * 2.0 <= 440.0) {
                f0_corr[i] = fc * 2.0;
                octave_fixes++;
            }
        }
    }

    if (octave_fixes > 0) {
        for (int k = 0; k < n_v40; ++k) v_f0s[k] = f0_corr[v_idx40[k]];
        vga_dft_harmonics_batch(x16_w, a->n16, sr16, v_starts, v_f0s, n_v40, 640, NULL, NULL, h1, h2, NULL);
    }

    /* Vocal Fry Separation */
    double *tmp_v = (double *)malloc((size_t)n_voiced * sizeof(double));
    int *modal_idx = (int *)malloc((size_t)n_voiced * sizeof(int));
    if (!tmp_v || !modal_idx) {
        free(x16_w); free(x12_w); free(x10_w);
        free(tmp_v); free(modal_idx);
        free(v_idx40); free(v_starts); free(v_f0s);
        free(h05); free(h1); free(h2);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory during vocal fry separation.");
        return 0;
    }
    for (int k = 0; k < n_voiced; ++k) tmp_v[k] = f0_corr[voiced_idx[k]];
    double prelim_med = vga_median_copy(tmp_v, n_voiced);
    free(tmp_v);

    /* Vocal Fry & End-of-Phrase Creak Separation:
       Separates both sub-90 Hz pulse fry and brief/aperiodic/fading phrase-end period-doubled creak
       (90..138 Hz >7.5 st below conversational median), while preserving sustained clean modal chest
       register segments so intentional bimodal speech (Ashman's D) stays intact. */
    for (int k = 0; k < n_voiced; ++k) is_modal[voiced_idx[k]] = 1;
    for (int k = 0; k < n_voiced; ) {
        int idx = voiced_idx[k];
        double f0 = f0_corr[idx];
        double ap = ap_raw[idx];
        double st_below = 12.0 * log2((prelim_med > 1e-6 ? prelim_med : 1e-6) / (f0 > 1e-6 ? f0 : 1e-6));
        if (f0 < 90.0 && (st_below > 6.5 || (f0 < 78.0 && ap > 0.12))) {
            is_modal[idx] = 0;
            k++;
        } else if (prelim_med >= 155.0 && f0 < 138.0 && st_below > 7.5) {
            int j = k;
            double ap_sum = 0.0, hnr_sum = 0.0, rms_sum = 0.0;
            while (j < n_voiced) {
                int jdx = voiced_idx[j];
                if (j > k && jdx - voiced_idx[j - 1] > 3) break;
                double jf0 = f0_corr[jdx];
                double jst = 12.0 * log2(prelim_med / (jf0 > 1e-6 ? jf0 : 1e-6));
                if (!(jf0 < 138.0 && jst > 7.5)) break;
                ap_sum += ap_raw[jdx];
                hnr_sum += hnr_raw[jdx];
                rms_sum += rms_raw[jdx];
                j++;
            }
            int run_len = j - k;
            double mean_ap = ap_sum / (double)run_len;
            double mean_hnr = hnr_sum / (double)run_len;
            double mean_rms = rms_sum / (double)run_len;
            int sustained_clean_chest = (run_len > 24 && mean_ap < 0.080 && mean_hnr >= 10.5 && mean_rms >= 0.32 * p95_rms);
            if (!sustained_clean_chest) {
                for (int m = k; m < j; ++m) is_modal[voiced_idx[m]] = 0;
            }
            k = j;
        } else {
            k++;
        }
    }
    /* Absorb immediate 1-2 frame phrase-tail glissando frames directly adjacent to detected fry */
    for (int pass = 0; pass < 2; ++pass) {
        for (int k = 0; k < n_voiced; ++k) {
            int idx = voiced_idx[k];
            if (!is_modal[idx]) continue;
            int adj_fry = 0;
            if (k > 0 && !is_modal[voiced_idx[k - 1]] && (idx - voiced_idx[k - 1]) <= 3) adj_fry = 1;
            if (k + 1 < n_voiced && !is_modal[voiced_idx[k + 1]] && (voiced_idx[k + 1] - idx) <= 3) adj_fry = 1;
            if (adj_fry) {
                double f0 = f0_corr[idx];
                double st_below = 12.0 * log2((prelim_med > 1e-6 ? prelim_med : 1e-6) / (f0 > 1e-6 ? f0 : 1e-6));
                if (st_below > 5.0 && (rms_raw[idx] < 0.32 * p95_rms || ap_raw[idx] > 0.095 || hnr_raw[idx] < 9.0)) {
                    is_modal[idx] = 0;
                }
            }
        }
    }
    int n_modal = 0, n_fry = 0;
    for (int k = 0; k < n_voiced; ++k) {
        int idx = voiced_idx[k];
        if (is_modal[idx]) modal_idx[n_modal++] = idx;
        else n_fry++;
    }
    double vocal_fry_pct = 100.0 * (double)n_fry / (double)n_voiced;
    int min_modal = (int)(0.25 * (double)n_voiced);
    if (min_modal < 5) min_modal = 5;
    if (n_modal < min_modal) {
        n_modal = n_voiced;
        int n_deep_fry = 0;
        for (int k = 0; k < n_voiced; ++k) {
            int idx = voiced_idx[k];
            modal_idx[k] = idx;
            is_modal[idx] = 1;
            double f0 = f0_corr[idx];
            double st_below = 12.0 * log2((prelim_med > 1e-6 ? prelim_med : 1e-6) / (f0 > 1e-6 ? f0 : 1e-6));
            if (st_below > 7.0) n_deep_fry++;
        }
        vocal_fry_pct = 100.0 * (double)n_deep_fry / (double)n_voiced;
    }

    double *modal_f0s = (double *)malloc((size_t)n_modal * sizeof(double));
    if (!modal_f0s) {
        free(x16_w); free(x12_w); free(x10_w);
        free(modal_idx);
        free(v_idx40); free(v_starts); free(v_f0s);
        free(h05); free(h1); free(h2);
        free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
        free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
        if (err_buf && err_cap > 0) snprintf(err_buf, (size_t)err_cap, "Out of memory storing modal pitch.");
        return 0;
    }
    for (int k = 0; k < n_modal; ++k) modal_f0s[k] = f0_corr[modal_idx[k]];
    qsort(modal_f0s, (size_t)n_modal, sizeof(double), vga_cmp_double_asc);

    double f0_med = (n_modal & 1) ? modal_f0s[n_modal / 2] : 0.5 * (modal_f0s[n_modal / 2 - 1] + modal_f0s[n_modal / 2]);
    double f0_sum = 0.0;
    for (int k = 0; k < n_modal; ++k) f0_sum += modal_f0s[k];
    double f0_mean = f0_sum / (double)n_modal;
    double var_hz = 0.0, var_st = 0.0, sum_st = 0.0;
    for (int k = 0; k < n_modal; ++k) {
        double d = modal_f0s[k] - f0_mean;
        var_hz += d * d;
        sum_st += 12.0 * log2(modal_f0s[k] / f0_med);
    }
    double mean_st = sum_st / (double)n_modal;
    for (int k = 0; k < n_modal; ++k) {
        double d = 12.0 * log2(modal_f0s[k] / f0_med) - mean_st;
        var_st += d * d;
    }
    double f0_std_hz = (n_modal > 1) ? sqrt(var_hz / (double)n_modal) : 0.0;
    double f0_std_st = (n_modal > 1) ? sqrt(var_st / (double)n_modal) : 0.0;

    out->modal_f0_values = modal_f0s;
    out->n_modal_f0 = n_modal;
    out->f0_median = round(f0_med * 10.0) / 10.0;
    out->f0_mean = round(f0_mean * 10.0) / 10.0;
    out->f0_std_hz = round(f0_std_hz * 10.0) / 10.0;
    out->f0_std_st = round(f0_std_st * 100.0) / 100.0;
    double f0_p10_raw = vga_percentile_sorted(modal_f0s, n_modal, 0.10);
    out->f0_p10 = round(f0_p10_raw * 10.0) / 10.0;
    out->f0_p25 = round(vga_percentile_sorted(modal_f0s, n_modal, 0.25) * 10.0) / 10.0;
    out->f0_p75 = round(vga_percentile_sorted(modal_f0s, n_modal, 0.75) * 10.0) / 10.0;
    out->f0_p90 = round(vga_percentile_sorted(modal_f0s, n_modal, 0.90) * 10.0) / 10.0;
    out->f0_min = round(modal_f0s[0] * 10.0) / 10.0;
    out->f0_max = round(modal_f0s[n_modal - 1] * 10.0) / 10.0;
    out->voiced_frames_total = n_voiced;
    out->modal_voiced_frames = n_modal;
    out->voiced_duration_s = round((double)n_voiced * 0.010 * 100.0) / 100.0;
    out->vocal_fry_pct = round(vocal_fry_pct * 10.0) / 10.0;
    out->octave_corrections_count = octave_fixes;

    /* Jitter & Shimmer */
    double j_sum = 0.0, s_sum = 0.0;
    int js_cnt = 0;
    for (int k = 0; k < n_modal; ++k) {
        int idx = modal_idx[k];
        if (idx + 1 < n_frames && is_modal[idx + 1] && ap_raw[idx] < 0.08 && ap_raw[idx + 1] < 0.08) {
            double ta = 1.0 / f0_corr[idx], tb = 1.0 / f0_corr[idx + 1];
            j_sum += fabs(tb - ta) / ((ta + tb) * 0.5);
            double ra = rms_raw[idx], rb = rms_raw[idx + 1];
            s_sum += fabs(rb - ra) / ((ra + rb) * 0.5);
            js_cnt++;
        }
    }
    out->jitter_local_pct = js_cnt > 0 ? (round((100.0 * j_sum / (double)js_cnt) * 100.0) / 100.0) : 0.0;
    out->shimmer_local_pct = js_cnt > 0 ? (round((100.0 * s_sum / (double)js_cnt) * 100.0) / 100.0) : 0.0;

    /* Ashman's D Bimodality Detection via 1D 2-Component EM GMM (avoids unimodal hard-split artifact) */
    if (n_modal >= 30) {
        double *st = (double *)malloc((size_t)n_modal * sizeof(double));
        if (st) {
            for (int i = 0; i < n_modal; ++i) st[i] = 12.0 * log2(modal_f0s[i] / 100.0);
            double mu1 = vga_percentile_sorted(st, n_modal, 0.25);
            double mu2 = vga_percentile_sorted(st, n_modal, 0.75);
            if (mu2 - mu1 < 1.0) { mu1 -= 0.5; mu2 += 0.5; }
            double base_v = f0_std_st * f0_std_st;
            double v1 = (base_v * 0.25 > 0.8) ? (base_v * 0.25) : 0.8;
            double v2 = v1, pi1 = 0.5;
            for (int it = 0; it < 20; ++it) {
                double n1 = 0.0, n2 = 0.0, s1 = 0.0, s2 = 0.0, q1 = 0.0, q2 = 0.0;
                double lv1 = log(v1), lv2 = log(v2);
                double lp1 = log(pi1), lp2 = log(1.0 - pi1);
                for (int i = 0; i < n_modal; ++i) {
                    double d1 = st[i] - mu1, d2 = st[i] - mu2;
                    double lw1 = lp1 - 0.5 * (lv1 + (d1 * d1) / v1);
                    double lw2 = lp2 - 0.5 * (lv2 + (d2 * d2) / v2);
                    double g2 = 1.0 / (1.0 + exp(vga_clamp(lw1 - lw2, -40.0, 40.0)));
                    double g1 = 1.0 - g2;
                    n1 += g1; n2 += g2;
                    s1 += g1 * st[i]; s2 += g2 * st[i];
                }
                if (n1 < 1.0 || n2 < 1.0) break;
                double nm1 = s1 / n1, nm2 = s2 / n2;
                for (int i = 0; i < n_modal; ++i) {
                    double d1 = st[i] - mu1, d2 = st[i] - mu2;
                    double lw1 = lp1 - 0.5 * (lv1 + (d1 * d1) / v1);
                    double lw2 = lp2 - 0.5 * (lv2 + (d2 * d2) / v2);
                    double g2 = 1.0 / (1.0 + exp(vga_clamp(lw1 - lw2, -40.0, 40.0)));
                    double g1 = 1.0 - g2;
                    double e1 = st[i] - nm1, e2 = st[i] - nm2;
                    q1 += g1 * e1 * e1; q2 += g2 * e2 * e2;
                }
                mu1 = nm1; mu2 = nm2;
                v1 = vga_clamp(q1 / n1, 0.30, 100.0);
                v2 = vga_clamp(q2 / n2, 0.30, 100.0);
                pi1 = vga_clamp(n1 / (double)n_modal, 0.05, 0.95);
            }
            if (mu1 > mu2) {
                double tm = mu1; mu1 = mu2; mu2 = tm;
                double tv = v1; v1 = v2; v2 = tv;
                pi1 = 1.0 - pi1;
            }
            double sep = mu2 - mu1;
            double min_pi = (pi1 < (1.0 - pi1)) ? pi1 : (1.0 - pi1);
            double d_val = sqrt(2.0) * sep / sqrt(v1 + v2);
            if (sep > 5.0 && min_pi >= 0.18 && d_val > 2.2) {
                double p1 = round(100.0 * pi1);
                out->has_bimodal = 1;
                out->bimodal_d = round(d_val * 100.0) / 100.0;
                out->bimodal_pct1 = p1;
                out->bimodal_hz1 = round(100.0 * pow(2.0, mu1 / 12.0));
                out->bimodal_pct2 = round(100.0 - p1);
                out->bimodal_hz2 = round(100.0 * pow(2.0, mu2 / 12.0));
            }
            free(st);
        }
    }

    /* Clean Vowel Selection & Dual-Rate LPC Formants */
    int *clean_pos = (int *)malloc((size_t)(n_v40 > 0 ? n_v40 : 1) * sizeof(int));
    int n_clean = 0;
    if (clean_pos) {
        for (int k = 0; k < n_v40; ++k) {
            int idx = v_idx40[k];
            if (is_modal[idx] && ap_raw[idx] < 0.08 && hnr_raw[idx] > 10.0 && rms_raw[idx] > 0.18 * p95_rms) {
                clean_pos[n_clean++] = k;
            }
        }
        if (n_clean < 12) {
            n_clean = 0;
            for (int k = 0; k < n_v40; ++k) {
                int idx = v_idx40[k];
                if (is_modal[idx] && ap_raw[idx] < 0.14 && hnr_raw[idx] > 6.0 && rms_raw[idx] > 0.12 * p95_rms) {
                    clean_pos[n_clean++] = k;
                }
            }
        }
    }
    out->clean_vowel_frames = n_clean;

    double *ff_f1 = (double *)malloc((size_t)n_frames * sizeof(double));
    double *ff_f2 = (double *)malloc((size_t)n_frames * sizeof(double));
    double *ff_f3 = (double *)malloc((size_t)n_frames * sizeof(double));
    double *ff_f4 = (double *)malloc((size_t)n_frames * sizeof(double));
    if (ff_f1 && ff_f2 && ff_f3 && ff_f4) {
        for (int i = 0; i < n_frames; ++i) ff_f1[i] = ff_f2[i] = ff_f3[i] = ff_f4[i] = -1.0;
    }

    double *f1_v = NULL, *f2_v = NULL, *f3_v = NULL, *f4_v = NULL, *vtl_v = NULL, *df_v = NULL;
    int nf12 = 0, nf3 = 0, nf4 = 0, nvtl = 0;

    if (n_clean > 0 && ff_f1 && ff_f2 && ff_f3 && ff_f4) {
        int *s10 = (int *)malloc((size_t)n_clean * sizeof(int));
        int *s12 = (int *)malloc((size_t)n_clean * sizeof(int));
        double *c10 = (double *)malloc((size_t)n_clean * 13 * sizeof(double));
        double *c12 = (double *)malloc((size_t)n_clean * 15 * sizeof(double));
        int *v10 = (int *)calloc((size_t)n_clean, sizeof(int));
        int *v12 = (int *)calloc((size_t)n_clean, sizeof(int));

        f1_v = (double *)malloc((size_t)n_clean * sizeof(double));
        f2_v = (double *)malloc((size_t)n_clean * sizeof(double));
        f3_v = (double *)malloc((size_t)n_clean * sizeof(double));
        f4_v = (double *)malloc((size_t)n_clean * sizeof(double));
        vtl_v = (double *)malloc((size_t)n_clean * sizeof(double));
        df_v = (double *)malloc((size_t)n_clean * sizeof(double));
        out->vowel_points = (VgaVowelPt *)malloc((size_t)n_clean * sizeof(VgaVowelPt));

        if (s10 && s12 && c10 && c12 && v10 && v12 && f1_v && f2_v && f3_v && f4_v && vtl_v && df_v) {
            for (int p = 0; p < n_clean; ++p) {
                int fidx = v_idx40[clean_pos[p]];
                s10[p] = fidx * 100;
                s12[p] = fidx * 120;
            }
            vga_lpc_autocorr_batch(x10_w, a->n10, s10, n_clean, 250, 12, 0.97, c10, v10);
            vga_lpc_autocorr_batch(x12_w, a->n12, s12, n_clean, 300, 14, 0.97, c12, v12);

            double nyq_cap = 0.94 * 0.5 * (double)(a->orig_sr > 0 ? a->orig_sr : 16000);
            double max_p10 = (nyq_cap < 4650.0) ? nyq_cap : 4650.0;
            double max_p12 = (nyq_cap < 4950.0) ? nyq_cap : 4950.0;

            for (int p = 0; p < n_clean; ++p) {
                int fidx = v_idx40[clean_pos[p]];
                double p10[16], p12[16];
                int np10 = v10[p] ? vga_extract_pole_formants(c10 + p * 13, 12, 10000, max_p10, p10) : 0;
                int np12 = v12[p] ? vga_extract_pole_formants(c12 + p * 15, 14, 12000, max_p12, p12) : 0;
                double f1, f2, f3, f4;
                vga_assign_band_formants_ex(
                    v10[p] ? (c10 + p * 13) : NULL, 12, 10000,
                    p10, np10, p12, np12, f0_corr[fidx], &f1, &f2, &f3, &f4
                );
                ff_f1[fidx] = f1; ff_f2[fidx] = f2; ff_f3[fidx] = f3;
                ff_f4[fidx] = (out->effective_bandwidth_hz >= 5000) ? f4 : -1.0;
                if (f1 > 0.0 && f2 > 0.0) {
                    f1_v[nf12] = f1;
                    f2_v[nf12] = f2;
                    if (out->vowel_points) {
                        out->vowel_points[nf12].f1 = round(f1 * 10.0) / 10.0;
                        out->vowel_points[nf12].f2 = round(f2 * 10.0) / 10.0;
                    }
                    nf12++;
                }
                if (f3 > 0.0) f3_v[nf3++] = f3;
                if (out->effective_bandwidth_hz >= 5000 && f4 > 0.0) {
                    f4_v[nf4++] = f4;
                    if (f1 > 0.0 && f2 > 0.0 && f3 > 0.0 && f1 < f2 && f2 < f3 && f3 < f4) {
                        double cs[4] = {0.5, 1.5, 2.5, 3.5};
                        double fs[4] = {f1, f2, f3, f4};
                        double num = 0.0, den = 0.0;
                        for (int q = 0; q < 4; ++q) { num += cs[q] * fs[q]; den += cs[q] * cs[q]; }
                        double df = num / den;
                        double vtl = 35000.0 / (2.0 * df);
                        if (vtl >= 11.5 && vtl <= 21.0) {
                            df_v[nvtl] = df;
                            vtl_v[nvtl] = vtl;
                            nvtl++;
                        }
                    }
                }
            }
            out->n_vowel_points = out->vowel_points ? nf12 : 0;
        } else if (out->vowel_points) {
            free(out->vowel_points);
            out->vowel_points = NULL;
        }
        free(s10); free(s12); free(c10); free(c12); free(v10); free(v12);
    }

    double f3_med_raw = (nf3 > 0) ? vga_median_copy(f3_v, nf3) : -1.0;
    double f4_med_raw = (out->effective_bandwidth_hz >= 5000 && nf4 > 0) ? vga_median_copy(f4_v, nf4) : -1.0;
    double df_med_raw = (out->effective_bandwidth_hz >= 5000 && nvtl > 0) ? vga_median_copy(df_v, nvtl) : -1.0;
    double vtl_med_raw = (out->effective_bandwidth_hz >= 5000 && nvtl > 0) ? vga_median_copy(vtl_v, nvtl) : -1.0;
    if (nf12 > 0) {
        out->f1_median = round(vga_median_copy(f1_v, nf12) * 10.0) / 10.0;
        out->f2_median = round(vga_median_copy(f2_v, nf12) * 10.0) / 10.0;
    }
    if (f3_med_raw > 0.0) out->f3_median = round(f3_med_raw * 10.0) / 10.0;
    if (f4_med_raw > 0.0) out->f4_median = round(f4_med_raw * 10.0) / 10.0;
    if (vtl_med_raw <= 0.0 && out->effective_bandwidth_hz >= 3600
        && out->f1_median > 0.0 && out->f2_median > 0.0 && f3_med_raw > 0.0
        && out->f1_median < out->f2_median && out->f2_median < f3_med_raw) {
        double df3 = (0.5 * out->f1_median + 1.5 * out->f2_median + 2.5 * f3_med_raw) / 8.75;
        double vtl3 = 35000.0 / (2.0 * df3);
        if (vtl3 >= 11.5 && vtl3 <= 21.0) {
            df_med_raw = df3;
            vtl_med_raw = vtl3;
        }
    }
    if (vtl_med_raw > 0.0) {
        out->delta_f_hz = round(df_med_raw * 10.0) / 10.0;
        out->vtl_cm = round(vtl_med_raw * 100.0) / 100.0;
    }

    double f1_open_raw = -1.0, f2_front_raw = -1.0, f2_p75_raw = -1.0;
    if (nf12 > 0 && f1_v && f2_v) {
        double *front_f2 = (double *)malloc((size_t)nf12 * sizeof(double));
        double *f2_sorted = (double *)malloc((size_t)nf12 * sizeof(double));
        double *f1_sorted = (double *)malloc((size_t)nf12 * sizeof(double));
        if (front_f2 && f2_sorted && f1_sorted) {
            int nfr = 0;
            for (int i = 0; i < nf12; ++i) {
                if (f2_v[i] > 1550.0) front_f2[nfr++] = f2_v[i];
                f1_sorted[i] = f1_v[i];
                f2_sorted[i] = f2_v[i];
            }
            qsort(f1_sorted, (size_t)nf12, sizeof(double), vga_cmp_double_asc);
            qsort(f2_sorted, (size_t)nf12, sizeof(double), vga_cmp_double_asc);
            f1_open_raw = vga_upper_quartile_f1(f1_sorted, nf12);
            if (nfr >= 3) f2_front_raw = vga_median_copy(front_f2, nfr);
            f2_p75_raw = vga_percentile_sorted(f2_sorted, nf12, 0.75);
            out->f1_open_median = round(f1_open_raw * 10.0) / 10.0;
            if (f2_front_raw > 0.0) out->f2_front_median = round(f2_front_raw * 10.0) / 10.0;
            out->f2_p75 = round(f2_p75_raw * 10.0) / 10.0;
        }
        free(front_f2); free(f2_sorted); free(f1_sorted);
    }
    free(f1_v); free(f2_v); free(f3_v); free(f4_v); free(vtl_v); free(df_v);

    /* Glottal Source H1*-H2* (Iseli-Shue-Alwan F1/F2 formant-corrected) & F3-Targeted H1-A3 */
    double h1h2_med_raw = 0.0;
    if (n_clean > 0 && clean_pos) {
        double *h1h2 = (double *)malloc((size_t)n_clean * sizeof(double));
        double *h1a3 = (double *)malloc((size_t)n_clean * sizeof(double));
        int *cl_st = (int *)malloc((size_t)n_clean * sizeof(int));
        double *cl_f0 = (double *)malloc((size_t)n_clean * sizeof(double));
        double *cl_f3 = (double *)malloc((size_t)n_clean * sizeof(double));
        double *ca3 = (double *)calloc((size_t)n_clean, sizeof(double));
        if (h1h2 && h1a3 && cl_st && cl_f0 && cl_f3 && ca3) {
            for (int p = 0; p < n_clean; ++p) {
                int k = clean_pos[p];
                int fidx = v_idx40[k];
                cl_st[p] = v_starts[k];
                cl_f0[p] = f0_corr[fidx];
                double f3h = (ff_f3 && ff_f3[fidx] > 0.0) ? ff_f3[fidx] : (f3_med_raw > 0.0 ? f3_med_raw : 2750.0);
                cl_f3[p] = f3h;
            }
            vga_dft_harmonics_batch(x16_w, a->n16, sr16, cl_st, cl_f0, n_clean, 640, cl_f3, NULL, NULL, NULL, ca3);
            int nh12 = 0, nha3 = 0;
            double h12_sum = 0.0;
            for (int p = 0; p < n_clean; ++p) {
                int k = clean_pos[p];
                int fidx = v_idx40[k];
                if (h1[k] > 1e-9 && h2[k] > 1e-9) {
                    double d = 20.0 * log10(h1[k] / h2[k]);
                    double f1_fr = (ff_f1 && ff_f1[fidx] > 0.0) ? ff_f1[fidx] : out->f1_median;
                    double f2_fr = (ff_f2 && ff_f2[fidx] > 0.0) ? ff_f2[fidx] : out->f2_median;
                    d -= vga_h1_h2_formant_corr_db(cl_f0[p], f1_fr, f2_fr);
                    h1h2[nh12++] = d;
                    h12_sum += d;
                }
                if (a->orig_sr >= 6500 && h1[k] > 1e-9 && ca3[p] > 1e-9) {
                    h1a3[nha3++] = 20.0 * log10(h1[k] / ca3[p]);
                }
            }
            if (nh12 > 0) {
                h1h2_med_raw = vga_median_copy(h1h2, nh12);
                out->has_h1_h2 = 1;
                out->h1_h2_median_db = round(h1h2_med_raw * 100.0) / 100.0;
                out->h1_h2_mean_db = round((h12_sum / (double)nh12) * 100.0) / 100.0;
            }
            if (nha3 > 0) {
                out->has_h1_a3 = 1;
                out->h1_a3_median_db = round(vga_median_copy(h1a3, nha3) * 100.0) / 100.0;
            }
        }
        free(h1h2); free(h1a3); free(cl_st); free(cl_f0); free(cl_f3); free(ca3);
    }

    double *hnr_modal = (double *)malloc((size_t)n_modal * sizeof(double));
    if (hnr_modal) {
        for (int k = 0; k < n_modal; ++k) hnr_modal[k] = hnr_raw[modal_idx[k]];
        out->hnr_median_db = round(vga_median_copy(hnr_modal, n_modal) * 10.0) / 10.0;
        free(hnr_modal);
    }

    /* Sibilants: Welch 2x512-sample (17.4ms, 86.1Hz bin) Hann FFT directly on 44.1kHz x44
     * Handles unvoiced [s] and voiced/coarticulated [z]/[s], excludes postalveolar [sh],
     * and rejects stationary fan hiss (P20 HF floor) and impulsive mouth clicks (crest factor + >=2 frame cluster). */
    double sib_cog_raw = -1.0, sib_peak_raw = -1.0;
    if (out->effective_bandwidth_hz >= 9200 && a->orig_sr >= 22050 && a->x44 && a->n44 >= 2048) {
        const int nfft_s = 512;
        const int span44 = 768; /* 2 half-overlapped 512-pt Hann windows = 17.41 ms */
        const double df_s = 44100.0 / (double)nfft_s; /* 86.1328125 Hz */
        double f_top = (double)out->effective_bandwidth_hz;
        if (f_top > 14000.0) f_top = 14000.0;
        if (f_top < 9200.0) f_top = 9200.0;

        double *sib_c = (double *)malloc((size_t)n_frames * sizeof(double));
        double *sib_p = (double *)malloc((size_t)n_frames * sizeof(double));
        double *cand_c = (double *)malloc((size_t)n_frames * sizeof(double));
        double *cand_p = (double *)malloc((size_t)n_frames * sizeof(double));
        uint8_t *near_speech = (uint8_t *)calloc((size_t)n_frames, 1);
        uint8_t *sib_flag = (uint8_t *)calloc((size_t)n_frames, 1);
        double *hann512 = (double *)malloc((size_t)nfft_s * sizeof(double));
        double *re512 = (double *)malloc((size_t)nfft_s * sizeof(double));
        double *im512 = (double *)malloc((size_t)nfft_s * sizeof(double));
        double *pw257 = (double *)malloc(257 * sizeof(double));
        int nsib = 0;

        if (sib_c && sib_p && cand_c && cand_p && near_speech && sib_flag && hann512 && re512 && im512 && pw257) {
            for (int j = 0; j < nfft_s; ++j) {
                hann512[j] = 0.5 * (1.0 - cos(2.0 * M_PI * (double)j / (double)(nfft_s - 1)));
            }
            /* Proximity mask: candidate sibilants must fall within +-0.55s (55 frames) of voiced speech */
            int last_v = -999999;
            for (int i = 0; i < n_frames; ++i) {
                if (is_voiced[i]) last_v = i;
                if (i - last_v <= 55) near_speech[i] = 1;
            }
            last_v = 999999;
            for (int i = n_frames - 1; i >= 0; --i) {
                if (is_voiced[i]) last_v = i;
                if (last_v - i <= 55) near_speech[i] = 1;
            }

            /* Broadband 4.3-14kHz background noise floor from P20 of strided frames (heap scratch avoids stack bloat) */
            double *bg_hf_samples = (double *)malloc(240 * sizeof(double));
            double *bg_rms_samples = bg_hf_samples ? (bg_hf_samples + 120) : NULL;
            int n_bg = 0;
            int stride_bg = (n_frames > 120) ? (n_frames / 100) : 1;
            if (stride_bg < 1) stride_bg = 1;
            for (int idx = 0; bg_hf_samples && idx < n_frames && n_bg < 120; idx += stride_bg) {
                int center44 = (int)(((double)idx * 0.010 + 0.010) * 44100.0);
                int s44 = center44 - span44 / 2;
                if (s44 < 0) s44 = 0;
                if (s44 + span44 > a->n44) continue;
                double ss44 = 0.0;
                for (int j = 0; j < span44; ++j) {
                    double v = a->x44[s44 + j];
                    ss44 += v * v;
                }
                bg_rms_samples[n_bg] = sqrt(ss44 / (double)span44);

                for (int k = 0; k <= 256; ++k) pw257[k] = 0.0;
                for (int w = 0; w < 2; ++w) {
                    int off = s44 + w * 256;
                    for (int j = 0; j < nfft_s; ++j) { re512[j] = a->x44[off + j] * hann512[j]; im512[j] = 0.0; }
                    vga_fft_radix2(re512, im512, nfft_s, 0);
                    for (int k = 0; k <= 256; ++k) pw257[k] += 0.5 * (re512[k] * re512[k] + im512[k] * im512[k]);
                }
                double best_win24 = 0.0;
                for (int k0 = 50; k0 <= 256; k0 += 6) {
                    if ((double)k0 * df_s > f_top - 1500.0) break;
                    double wsum = 0.0;
                    int wcnt = 0;
                    for (int k = k0; k < k0 + 24 && k <= 256 && (double)k * df_s <= f_top; ++k) {
                        wsum += pw257[k];
                        wcnt++;
                    }
                    if (wcnt >= 12 && (wsum / (double)wcnt) > best_win24) best_win24 = wsum / (double)wcnt;
                }
                bg_hf_samples[n_bg] = best_win24;
                n_bg++;
            }
            double bg_sib_mean = 0.0, bg_rms44 = 0.0;
            if (bg_hf_samples && n_bg >= 5) {
                qsort(bg_hf_samples, (size_t)n_bg, sizeof(double), vga_cmp_double_asc);
                qsort(bg_rms_samples, (size_t)n_bg, sizeof(double), vga_cmp_double_asc);
                bg_sib_mean = vga_percentile_sorted(bg_hf_samples, n_bg, 0.20);
                bg_rms44 = vga_percentile_sorted(bg_rms_samples, n_bg, 0.15);
            }
            free(bg_hf_samples);

            double gate_sc = vga_clamp(noise_gate_mult, 0.70, 1.45);
            double rms44_gate = fmax(0.0032 * gate_sc, 1.55 * bg_rms44 * gate_sc);
            double hf_bg_gate = fmax(1.5e-7, 6.0 * bg_sib_mean * gate_sc);

            for (int idx = 0; idx < n_frames; ++idx) {
                if (!near_speech[idx]) continue;
                int center44 = (int)(((double)idx * 0.010 + 0.010) * 44100.0);
                int s44 = center44 - span44 / 2;
                if (s44 < 0) s44 = 0;
                if (s44 + span44 > a->n44) continue;

                double ss44 = 0.0, pk44 = 0.0;
                for (int j = 0; j < span44; ++j) {
                    double v = a->x44[s44 + j];
                    double av = fabs(v);
                    ss44 += v * v;
                    if (av > pk44) pk44 = av;
                }
                double rms44 = sqrt(ss44 / (double)span44);
                if (rms44 < rms44_gate) continue;
                double crest = pk44 / (rms44 > 1e-12 ? rms44 : 1e-12);
                if (crest > 5.6) continue; /* Reject transient mouth clicks */

                for (int k = 0; k <= 256; ++k) pw257[k] = 0.0;
                for (int w = 0; w < 2; ++w) {
                    int off = s44 + w * 256;
                    for (int j = 0; j < nfft_s; ++j) { re512[j] = a->x44[off + j] * hann512[j]; im512[j] = 0.0; }
                    vga_fft_radix2(re512, im512, nfft_s, 0);
                    for (int k = 0; k <= 256; ++k) pw257[k] += 0.5 * (re512[k] * re512[k] + im512[k] * im512[k]);
                }

                double e_lf = 0.0, e_sh = 0.0, e_hi = 0.0, e_tot = 0.0, cog_num = 0.0, cog_den = 0.0;
                int n_lf = 0, n_sh = 0, n_sib = 0;
                double best_ps = -1.0, peak_hz = 0.0;
                for (int k = 1; k <= 256; ++k) {
                    double fk = (double)k * df_s;
                    if (fk > f_top) break;
                    double pk = pw257[k];
                    if (fk >= 300.0 && fk < 2500.0) { e_lf += pk; n_lf++; }
                    if (fk >= 2500.0 && fk < 4200.0) { e_sh += pk; n_sh++; }
                    if (fk >= 4300.0) n_sib++;
                    if (fk >= 1500.0) e_tot += pk;
                    if (fk >= 3500.0) e_hi += pk;
                    if (fk >= 2500.0) { cog_num += fk * pk; cog_den += pk; }
                    if (fk >= 2800.0) {
                        double p_sm = (k > 1 && k < 256)
                            ? (0.25 * pw257[k - 1] + 0.50 * pk + 0.25 * pw257[k + 1]) : pk;
                        if (p_sm > best_ps) { best_ps = p_sm; peak_hz = fk; }
                    }
                }
                if (n_sib <= 0 || cog_den <= 1e-18 || e_tot <= 1e-18) continue;
                double best_sib24 = 0.0;
                for (int k0 = 50; k0 <= 256; k0 += 6) {
                    if ((double)k0 * df_s > f_top - 1500.0) break;
                    double wsum = 0.0;
                    int wcnt = 0;
                    for (int k = k0; k < k0 + 24 && k <= 256 && (double)k * df_s <= f_top; ++k) {
                        wsum += pw257[k];
                        wcnt++;
                    }
                    if (wcnt >= 12 && (wsum / (double)wcnt) > best_sib24) best_sib24 = wsum / (double)wcnt;
                }
                double mean_lf = (n_lf > 0) ? (e_lf / (double)n_lf) : 0.0;
                double mean_sh = (n_sh > 0) ? (e_sh / (double)n_sh) : 0.0;
                double hi_ratio = e_hi / e_tot;

                if (best_sib24 < hf_bg_gate) continue;
                if (peak_hz < 4200.0 || best_sib24 < 1.10 * mean_sh) continue; /* Exclude low postalveolar [sh] */

                int pass_unvoiced = (!is_voiced[idx] && hi_ratio >= 0.56 && best_sib24 >= 1.80 * mean_lf);
                int pass_coartic = (peak_hz >= 4700.0 && hi_ratio >= 0.60 &&
                                    best_sib24 >= 0.45 * mean_lf && best_sib24 >= 2.0 * hf_bg_gate);
                if (pass_unvoiced || pass_coartic) {
                    sib_flag[idx] = 1;
                    cand_c[idx] = cog_num / cog_den;
                    cand_p[idx] = peak_hz;
                }
            }

            /* Require >= 2 consecutive 10ms frames (>= 27.4ms span) to reject isolated single-frame transients,
               and trim vowel-transition edge dips on longer (>= 5 frame) sibilant clusters. */
            for (int i = 0; i < n_frames; ) {
                if (!sib_flag[i]) { ++i; continue; }
                int j = i;
                while (j < n_frames && sib_flag[j]) ++j;
                if (j - i >= 2) {
                    int ks = i, ke = j;
                    if (j - i >= 5) {
                        if (cand_c[ks] + 700.0 < cand_c[ks + 1]) ks++;
                        if (ke - ks >= 4 && cand_c[ke - 1] + 700.0 < cand_c[ke - 2]) ke--;
                    }
                    for (int k = ks; k < ke; ++k) {
                        sib_c[nsib] = cand_c[k];
                        sib_p[nsib] = cand_p[k];
                        nsib++;
                    }
                }
                i = j;
            }

            /* Adaptive 1D 2-means bimodal /s/ vs /sh/ separation:
               In mixed speech (e.g. "Sixteen shiny seashells sat softly..."), palato-alveolar /sh/ (~4.2-5.5 kHz)
               sits ~1.5-3.0 kHz below the speaker's alveolar /s/ (~6.2-9.0 kHz), whereas a speaker with only
               low-CoG male /s/ (~5.0-6.2 kHz) has a unimodal sibilant distribution. When a distinct higher
               alveolar /s/ mode exists alongside a lower (<6.4 kHz) /sh/ cluster, isolate the /s/ mode. */
            if (nsib >= 6) {
                double *cs = (double *)malloc((size_t)nsib * sizeof(double));
                if (cs) {
                    memcpy(cs, sib_c, (size_t)nsib * sizeof(double));
                    qsort(cs, (size_t)nsib, sizeof(double), vga_cmp_double_asc);
                    double mu_lo = vga_percentile_sorted(cs, nsib, 0.25);
                    int hi_idx = nsib - 4;
                    int p85_idx = (int)(0.85 * (double)(nsib - 1));
                    if (p85_idx < hi_idx) hi_idx = p85_idx;
                    if (hi_idx < 0) hi_idx = 0;
                    double mu_hi = cs[hi_idx];
                    free(cs);
                    if (mu_hi - mu_lo >= 900.0) {
                        int n_lo = 0, n_hi = 0;
                        for (int it = 0; it < 12; ++it) {
                            double split = 0.5 * (mu_lo + mu_hi);
                            double slo = 0.0, shi = 0.0;
                            n_lo = 0; n_hi = 0;
                            for (int i = 0; i < nsib; ++i) {
                                if (sib_c[i] < split) { slo += sib_c[i]; n_lo++; }
                                else { shi += sib_c[i]; n_hi++; }
                            }
                            if (n_lo == 0 || n_hi == 0) break;
                            mu_lo = slo / (double)n_lo;
                            mu_hi = shi / (double)n_hi;
                        }
                        if (n_lo >= 2 && n_hi >= 4 && n_hi * 7 >= nsib &&
                            mu_lo < 6400.0 && (mu_hi - mu_lo) >= 1050.0) {
                            double cut = 0.5 * (mu_lo + mu_hi);
                            int w = 0;
                            for (int i = 0; i < nsib; ++i) {
                                if (sib_c[i] >= cut) {
                                    sib_c[w] = sib_c[i];
                                    sib_p[w] = sib_p[i];
                                    w++;
                                }
                            }
                            nsib = w;
                        }
                    }
                }
            }

            out->sibilant_frames = nsib;
            if (nsib >= 2) {
                sib_cog_raw = vga_median_copy(sib_c, nsib);
                sib_peak_raw = vga_median_copy(sib_p, nsib);
                out->sibilant_cog_hz = round(sib_cog_raw);
                out->sibilant_peak_hz = round(sib_peak_raw);
            }
        }
        free(sib_c); free(sib_p); free(cand_c); free(cand_p); free(near_speech); free(sib_flag);
        free(hann512); free(re512); free(im512); free(pw257);
    }

    /* Final Calibrated Scores */
    vga_compute_calibrated_scores(
        n_voiced, n_modal, n_clean, out->snr_db, out->effective_bandwidth_hz,
        out->clipped_pct, f0_med, f0_p10_raw,
        f3_med_raw, f4_med_raw, vtl_med_raw, f1_open_raw, f2_p75_raw,
        out->has_h1_h2, h1h2_med_raw, out->sibilant_frames, sib_cog_raw, &out->scores
    );
    out->female_pct = out->scores.female_pct;
    out->male_pct = out->scores.male_pct;

    /* Pitch curve */
    out->pitch_curve = (VgaPitchPt *)malloc((size_t)n_frames * sizeof(VgaPitchPt));
    if (out->pitch_curve) {
        out->n_pitch_curve = n_frames;
        for (int i = 0; i < n_frames; ++i) {
            out->pitch_curve[i].t = round((double)i * 0.010 * 1000.0) / 1000.0;
            out->pitch_curve[i].f0 = is_voiced[i] ? (round(f0_corr[i] * 100.0) / 100.0) : -1.0;
            out->pitch_curve[i].rms = round(rms_raw[i] * 10000.0) / 10000.0;
        }
    }

    /* 0.5s Timeline Segments (heap scratch keeps stack < 1 KB) */
    int bin_len = 50;
    int n_seg = (n_frames + bin_len - 1) / bin_len;
    out->segments = (VgaTimelineSeg *)malloc((size_t)(n_seg > 0 ? n_seg : 1) * sizeof(VgaTimelineSeg));
    double *seg_work = (double *)malloc(300 * sizeof(double));
    if (out->segments && seg_work) {
        out->n_segments = n_seg;
        double *s_f0 = seg_work + 0;
        double *s_hnr = seg_work + 50;
        double *s_f1 = seg_work + 100;
        double *s_f2 = seg_work + 150;
        double *s_f3 = seg_work + 200;
        double *s_f4 = seg_work + 250;
        for (int b = 0; b < n_seg; ++b) {
            int s = b * bin_len;
            int e = (s + bin_len < n_frames) ? (s + bin_len) : n_frames;
            int cnt_r = e - s;
            VgaTimelineSeg *seg = &out->segments[b];
            seg->t_start = round((double)s * 0.010 * 100.0) / 100.0;
            seg->t_end = round((double)e * 0.010 * 100.0) / 100.0;
            seg->rms = round(vga_median_copy(rms_raw + s, cnt_r) * 10000.0) / 10000.0;

            int nf = 0, nh = 0, c1 = 0, c2 = 0, c3 = 0, c4 = 0;
            for (int i = s; i < e; ++i) {
                if (is_voiced[i]) {
                    if (is_modal[i]) s_f0[nf++] = f0_corr[i];
                    s_hnr[nh++] = hnr_raw[i];
                }
                if (ff_f1 && ff_f1[i] > 0.0) s_f1[c1++] = ff_f1[i];
                if (ff_f2 && ff_f2[i] > 0.0) s_f2[c2++] = ff_f2[i];
                if (ff_f3 && ff_f3[i] > 0.0) s_f3[c3++] = ff_f3[i];
                if (ff_f4 && ff_f4[i] > 0.0) s_f4[c4++] = ff_f4[i];
            }
            seg->f0_median = nf ? (round(vga_median_copy(s_f0, nf) * 10.0) / 10.0) : -1.0;
            seg->hnr_median = nh ? (round(vga_median_copy(s_hnr, nh) * 10.0) / 10.0) : -99.0;
            seg->f1 = c1 ? round(vga_median_copy(s_f1, c1)) : -1.0;
            seg->f2 = c2 ? round(vga_median_copy(s_f2, c2)) : -1.0;
            seg->f3 = c3 ? round(vga_median_copy(s_f3, c3)) : -1.0;
            seg->f4 = c4 ? round(vga_median_copy(s_f4, c4)) : -1.0;
            if (seg->f0_median > 0.0) {
                double z = vga_clamp(12.0 * log2(seg->f0_median / 160.0) / 1.5, -4.5, 4.5);
                if (seg->f3 > 0.0) z = 0.72 * z + 0.28 * vga_clamp((seg->f3 - 2685.0) / 150.0, -3.0, 3.0);
                seg->local_female_pct = round(vga_sigmoid(z) * 1000.0) / 10.0;
            } else {
                seg->local_female_pct = -1.0;
            }
        }
    } else if (out->segments) {
        free(out->segments);
        out->segments = NULL;
    }
    free(seg_work);

    free(x16_w); free(x12_w); free(x10_w);
    free(f0_raw); free(ap_raw); free(hnr_raw); free(rms_raw); free(zcr_raw);
    free(f0_corr); free(voiced_idx); free(is_voiced); free(is_modal);
    free(v_idx40); free(v_starts); free(v_f0s);
    free(h05); free(h1); free(h2);
    free(modal_idx); free(clean_pos);
    free(ff_f1); free(ff_f2); free(ff_f3); free(ff_f4);
    return 1;
}

/* Fast real-time rolling evaluation for Live Microphone Mode */
typedef struct {
    double elapsed_s;
    double voiced_s;
    double level_rms;
    double cur_f0;
    double f0_median;
    double f1;
    double f2;
    double f3;
    double vtl_cm;
    double cur_female_pct;
    double overall_female_pct;
    double overall_male_pct;
    int voiced_count;
} VgaLiveSnapshot;

static void vga_eval_live_buffer(
    const float *pcm, int total_samples, int sr, double noise_gate_mult, VgaLiveSnapshot *out
) {
    if (!out) return;
    memset(out, 0, sizeof(*out));
    out->cur_f0 = -1.0;
    out->f0_median = -1.0;
    out->f1 = out->f2 = out->f3 = out->vtl_cm = -1.0;
    out->cur_female_pct = -1.0;
    out->overall_female_pct = 50.0;
    out->overall_male_pct = 50.0;

    if (sr <= 0) sr = 44100;
    if (sr < 4000) sr = 4000;
    if (sr > 384000) sr = 384000;
    int min_req = sr / 40;
    if (!pcm || total_samples < min_req) return;
    out->elapsed_s = (double)total_samples / (double)sr;

    /* Latest 40ms DC-removed level RMS directly at native rate */
    int lvl_n = sr / 25;
    if (lvl_n > total_samples) lvl_n = total_samples;
    int lvl_s = total_samples - lvl_n;
    double lmean = 0.0;
    for (int i = 0; i < lvl_n; ++i) {
        double v = isfinite(pcm[lvl_s + i]) ? (double)pcm[lvl_s + i] : 0.0;
        lmean += v;
    }
    lmean /= (double)lvl_n;
    double ss_lvl = 0.0;
    for (int i = 0; i < lvl_n; ++i) {
        double v = (isfinite(pcm[lvl_s + i]) ? (double)pcm[lvl_s + i] : 0.0) - lmean;
        ss_lvl += v * v;
    }
    out->level_rms = sqrt(ss_lvl / (double)lvl_n);

    /* Evaluate trailing up to 10s window, downsampled to 16 kHz */
    int max_tail = sr * 10;
    int tail_n = (total_samples > max_tail) ? max_tail : total_samples;
    int tail_off = total_samples - tail_n;
    int win_n = (sr == 16000) ? tail_n : (int)((double)tail_n * 16000.0 / (double)sr);
    if (win_n < 1024) return;

    float *tail_f32 = (float *)malloc((size_t)tail_n * sizeof(float));
    if (!tail_f32) return;
    double tail_mean = 0.0;
    for (int i = 0; i < tail_n; ++i) {
        double v = isfinite(pcm[tail_off + i]) ? (double)pcm[tail_off + i] : 0.0;
        tail_mean += v;
    }
    tail_mean /= (double)tail_n;
    for (int i = 0; i < tail_n; ++i) {
        double v = isfinite(pcm[tail_off + i]) ? ((double)pcm[tail_off + i] - tail_mean) : 0.0;
        tail_f32[i] = (float)v;
    }

    int rs_n = 0;
    double *x = vga_resample_sinc(tail_f32, tail_n, sr, 16000, &rs_n);
    free(tail_f32);
    if (!x || rs_n < 1024) { free(x); return; }
    win_n = rs_n;

    vga_butterworth_hp70_f64(x, win_n, 16000);
    double max_abs = 0.0;
    for (int i = 0; i < win_n; ++i) {
        double av = fabs(x[i]);
        if (av > max_abs) max_abs = av;
    }
    if (max_abs < 0.0025) { free(x); return; }

    /* Impulse-resilient P99.5 normalization (ignores mic/button-tap clicks) */
    double norm_ref = max_abs;
    int *lhist = (int *)calloc(256, sizeof(int));
    if (lhist) {
        for (int i = 0; i < win_n; ++i) {
            int b = (int)((fabs(x[i]) / max_abs) * 255.0);
            if (b < 0) b = 0;
            if (b > 255) b = 255;
            lhist[b]++;
        }
        int tgt_c = (int)(0.995 * (double)win_n);
        int cum = 0, pbin = 255;
        for (int b = 0; b < 256; ++b) {
            cum += lhist[b];
            if (cum >= tgt_c) { pbin = b; break; }
        }
        free(lhist);
        double p995 = max_abs * ((double)(pbin + 1) / 256.0);
        norm_ref = fmax(p995, 0.30 * max_abs);
        if (norm_ref < 1e-9) norm_ref = max_abs;
    }
    double sc = 0.85 / norm_ref;
    if (sc > 25.0) sc = 25.0;
    for (int i = 0; i < win_n; ++i) x[i] = vga_soft_limit_095(x[i] * sc);

    int hop = 320, w = 320, tau_min = 36, tau_max = 260;
    int nf = (win_n - w - tau_max) / hop;
    if (nf <= 0) { free(x); return; }

    double *f0 = (double *)malloc((size_t)nf * sizeof(double));
    double *ap = (double *)malloc((size_t)nf * sizeof(double));
    double *hnr = (double *)malloc((size_t)nf * sizeof(double));
    double *rms = (double *)malloc((size_t)nf * sizeof(double));
    double *zcr = (double *)malloc((size_t)nf * sizeof(double));
    if (!f0 || !ap || !hnr || !rms || !zcr) {
        free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr); return;
    }
    if (!vga_yin_pitch_track(x, win_n, 16000, hop, w, tau_min, tau_max, f0, ap, hnr, rms, zcr, nf)) {
        free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr); return;
    }

    /* Estimate live SNR, P95 RMS & background noise floor (matching offline noise-gate parity) */
    double live_snr = 18.0, live_p95 = 0.1, live_noise_rms = 0.0;
    {
        double *rs = (double *)malloc((size_t)nf * sizeof(double));
        double *uv = (double *)malloc((size_t)nf * sizeof(double));
        if (rs) {
            memcpy(rs, rms, (size_t)nf * sizeof(double));
            qsort(rs, (size_t)nf, sizeof(double), vga_cmp_double_asc);
            double p90 = vga_percentile_sorted(rs, nf, 0.90);
            double p10 = vga_percentile_sorted(rs, nf, 0.10);
            live_p95 = vga_percentile_sorted(rs, nf, 0.95);
            live_noise_rms = p10;
            if (p90 > 1e-6 && p10 > 1e-6) {
                live_snr = vga_clamp(20.0 * log10(p90 / p10), 6.0, 35.0);
            }
            free(rs);
        }
        int n_uv = 0;
        if (uv) {
            for (int i = 0; i < nf; ++i) {
                if (ap[i] >= 0.25 || hnr[i] < 4.0 || f0[i] <= 0.0) uv[n_uv++] = rms[i];
            }
            if (n_uv >= 5) {
                qsort(uv, (size_t)n_uv, sizeof(double), vga_cmp_double_asc);
                double p20_uv = vga_percentile_sorted(uv, n_uv, 0.20);
                if (p20_uv > live_noise_rms) live_noise_rms = p20_uv;
            }
            free(uv);
        }
        double max_noise_cap = (n_uv > (int)(0.80 * (double)nf)) ? (0.65 * live_p95) : (0.18 * live_p95);
        if (live_noise_rms > max_noise_cap) live_noise_rms = max_noise_cap;
    }

    double ng_mult = vga_clamp(noise_gate_mult, 0.70, 1.45);
    double ng_clip = (ng_mult < 1.3) ? ng_mult : 1.3;
    double eth = fmax(0.015 * ng_mult, 0.08 * live_p95 * ng_clip);
    double eth_n = 1.85 * live_noise_rms * ng_mult;
    if (eth_n > eth) eth = eth_n;

    double *vf0 = (double *)malloc((size_t)(nf > 0 ? nf : 1) * sizeof(double));
    int *vidx = (int *)malloc((size_t)(nf > 0 ? nf : 1) * sizeof(int));
    uint8_t *lv_flag = (uint8_t *)calloc((size_t)nf, 1);
    if (!vf0 || !vidx || !lv_flag) {
        free(vf0); free(vidx); free(lv_flag); free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr);
        return;
    }
    for (int i = 0; i < nf; ++i) {
        if (rms[i] >= eth && zcr[i] < 0.35 && ap[i] < 0.18 && hnr[i] >= 2.0 && f0[i] > 65.0) {
            if (f0[i] < 140.0 && i * hop + w <= win_n &&
                vga_frame_diff_ratio_f64(x, i * hop, w) < 0.060) {
                continue;
            }
            lv_flag[i] = 1;
        }
    }
    if (nf >= 3) {
        for (int i = 0; i < nf; ++i) {
            if (!lv_flag[i]) continue;
            int left_on = (i > 0 && lv_flag[i - 1]);
            int right_on = (i + 1 < nf && lv_flag[i + 1]);
            if (!left_on && !right_on) lv_flag[i] = 0;
        }
    }
    int nv = 0;
    for (int i = 0; i < nf; ++i) {
        if (lv_flag[i]) {
            vf0[nv] = f0[i];
            vidx[nv] = i;
            nv++;
        }
    }
    out->voiced_count = nv;
    double voiced_frac = (nf > 0) ? ((double)nv / (double)nf) : 0.0;
    out->voiced_s = (total_samples > max_tail) ? (out->elapsed_s * voiced_frac) : ((double)nv * 0.020);

    if (nv >= 1) {
        /* Apply harmonic octave-doubling guard & single-frame despiker across ALL vf0[0..nv-1]
           and f0[] first so cur_f0, clean_f0s, f0_median, f0_p10, and overall_female_pct all agree. */
        double *oct_work = (double *)malloc(1280 * sizeof(double));
        if (oct_work && win_n >= 640) {
            double *hann_lv = oct_work;
            double *seg_w = oct_work + 640;
            double w_sum = 0.0;
            for (int n = 0; n < 640; ++n) {
                hann_lv[n] = 0.5 * (1.0 - cos(2.0 * M_PI * (double)n / 639.0));
                w_sum += hann_lv[n];
            }
            double inv_hw = (w_sum > 1e-12) ? (1.0 / (w_sum * 0.5)) : 0.0;
            if (inv_hw > 0.0) {
                for (int k = 0; k < nv; ++k) {
                    if (vf0[k] <= 156.0) continue;
                    int s = vidx[k] * hop;
                    if (s + 640 > win_n) s = win_n - 640;
                    for (int n = 0; n < 640; ++n) seg_w[n] = x[s + n] * hann_lv[n];
                    double vh1 = vga_local_harmonic_peak_prewin(seg_w, inv_hw, 640, 16000, vf0[k]);
                    if (vh1 > 1e-9) {
                        double vh05 = vga_local_harmonic_peak_prewin(seg_w, inv_hw, 640, 16000, 0.5 * vf0[k]);
                        if ((vh05 / vh1) > 0.45) {
                            double vh15 = vga_local_harmonic_peak_prewin(seg_w, inv_hw, 640, 16000, 1.5 * vf0[k]);
                            if ((vh15 / vh1) > 0.25) {
                                vf0[k] *= 0.5;
                                f0[vidx[k]] = vf0[k];
                            }
                        }
                    }
                }
            }
        }
        free(oct_work);

        for (int k = 1; k + 1 < nv; ++k) {
            if (vidx[k] != vidx[k - 1] + 1 || vidx[k + 1] != vidx[k] + 1) continue;
            double fl = vf0[k - 1], fc = vf0[k], fr = vf0[k + 1];
            if (fl <= 65.0 || fc <= 65.0 || fr <= 65.0) continue;
            if (fabs(12.0 * log2(fl / fr)) <= 2.5) {
                double ref = sqrt(fl * fr);
                double rat = fc / ref;
                if (rat >= 1.88 && rat <= 2.12 && fc * 0.5 >= 65.0) {
                    vf0[k] = fc * 0.5;
                    f0[vidx[k]] = vf0[k];
                } else if (rat >= 0.47 && rat <= 0.53 && fc * 2.0 <= 440.0) {
                    vf0[k] = fc * 2.0;
                    f0[vidx[k]] = vf0[k];
                }
            }
        }

        double raw_cur_f0 = -1.0;
        for (int i = nf - 1; i >= 0 && i >= nf - 6; --i) {
            if (lv_flag[i]) {
                raw_cur_f0 = f0[i];
                break;
            }
        }
        free(lv_flag);
        lv_flag = NULL;

        /* Heap scratch struct keeps vga_eval_live_buffer stack frame < 1 KB */
        typedef struct {
            int clean_s[32];
            int val[32];
            double clean_f0s[32];
            double f1a[32], f2a[32], f3a[32], f4a[32], vtla[32];
            double h1[32], h2[32], hhd[32];
            double p_f1[32], p_f2[32];
            double sort_tmp[32];
            VgaCalibratedScores sc_all;
        } VgaLiveLpcWork;
        VgaLiveLpcWork *lw = (VgaLiveLpcWork *)calloc(1, sizeof(VgaLiveLpcWork));
        if (!lw) {
            free(vf0); free(vidx);
            free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr);
            return;
        }

        /* Collect up to 32 clean frames spread evenly across all clean voiced candidates */
        int *cand_s = (int *)malloc((size_t)(nv > 0 ? nv : 1) * sizeof(int));
        double *cand_f0 = (double *)malloc((size_t)(nv > 0 ? nv : 1) * sizeof(double));
        int n_cand = 0;
        if (cand_s && cand_f0) {
            for (int k = 0; k < nv; ++k) {
                int i = vidx[k];
                if (ap[i] < 0.10 && hnr[i] > 7.0) {
                    int s = i * hop;
                    if (s + 640 <= win_n) {
                        cand_f0[n_cand] = f0[i];
                        cand_s[n_cand] = s;
                        n_cand++;
                    }
                }
            }
        }
        int n_cl = 0;
        if (cand_s && cand_f0) {
            if (n_cand <= 32) {
                for (int k = 0; k < n_cand; ++k) { lw->clean_s[n_cl] = cand_s[k]; lw->clean_f0s[n_cl] = cand_f0[k]; n_cl++; }
            } else {
                for (int m = 0; m < 32; ++m) {
                    int idx = (m * (n_cand - 1)) / 31;
                    lw->clean_s[n_cl] = cand_s[idx]; lw->clean_f0s[n_cl] = cand_f0[idx]; n_cl++;
                }
            }
        }
        free(cand_s); free(cand_f0);

        double pre_med = vga_median_copy(vf0, nv);

        int c1 = 0, c2 = 0, c3 = 0, c4 = 0, cvtl = 0;
        int has_hh = 0;
        double hh_med = 0.0;
        if (n_cl > 0) {
            vga_dft_harmonics_batch(x, win_n, 16000, lw->clean_s, lw->clean_f0s, n_cl, 640, NULL, NULL, lw->h1, lw->h2, NULL);
            int lpc_ord = (sr < 12000) ? 12 : ((pre_med >= 215.0) ? 14 : 16);
            int lpc_stride = lpc_ord + 1;
            double *coeffs = (double *)malloc((size_t)n_cl * (size_t)lpc_stride * sizeof(double));
            for (int p = 0; p < 32; ++p) { lw->p_f1[p] = -1.0; lw->p_f2[p] = -1.0; }
            if (coeffs) {
                double max_pole = 0.94 * 0.5 * (double)sr;
                if (max_pole > 4700.0) max_pole = 4700.0;
                vga_lpc_autocorr_batch(x, win_n, lw->clean_s, n_cl, 400, lpc_ord, 0.97, coeffs, lw->val);
                for (int p = 0; p < n_cl; ++p) {
                    if (!lw->val[p]) continue;
                    double poles[16];
                    int np = vga_extract_pole_formants(coeffs + p * lpc_stride, lpc_ord, 16000, max_pole, poles);
                    double fa, fb, fc, fd;
                    vga_assign_band_formants_ex(
                        coeffs + p * lpc_stride, lpc_ord, 16000,
                        poles, np, poles, np, lw->clean_f0s[p], &fa, &fb, &fc, &fd
                    );
                    lw->p_f1[p] = fa;
                    lw->p_f2[p] = fb;
                    if (fa > 0.0) lw->f1a[c1++] = fa;
                    if (fb > 0.0) lw->f2a[c2++] = fb;
                    if (fc > 0.0) lw->f3a[c3++] = fc;
                    if (fd > 0.0 && sr >= 10000) lw->f4a[c4++] = fd;
                    if (fa > 0.0 && fb > 0.0 && fc > 0.0 && fd > 0.0 && sr >= 10000 && fa < fb && fb < fc && fc < fd) {
                        double df = (0.5 * fa + 1.5 * fb + 2.5 * fc + 3.5 * fd) / 21.0;
                        double vtl = 35000.0 / (2.0 * df);
                        if (vtl >= 11.5 && vtl <= 21.0) lw->vtla[cvtl++] = vtl;
                    }
                }
                free(coeffs);
            }
            int nh = 0;
            for (int p = 0; p < n_cl; ++p) {
                if (lw->h1[p] > 1e-9 && lw->h2[p] > 1e-9) {
                    double d = 20.0 * log10(lw->h1[p] / lw->h2[p]);
                    d -= vga_h1_h2_formant_corr_db(lw->clean_f0s[p], lw->p_f1[p], lw->p_f2[p]);
                    lw->hhd[nh++] = d;
                }
            }
            if (nh > 0) { has_hh = 1; hh_med = vga_median_copy(lw->hhd, nh); }
        }
        if (raw_cur_f0 > 0.0) out->cur_f0 = round(raw_cur_f0 * 10.0) / 10.0;

        /* Filter live vocal fry & phrase-end creak similarly to offline before computing F0 median/P10 */
        double *modal_live = (double *)malloc((size_t)nv * sizeof(double));
        int nm_live = 0;
        if (modal_live) {
            for (int k = 0; k < nv; ++k) {
                int idx = vidx[k];
                double st_b = 12.0 * log2((pre_med > 1e-6 ? pre_med : 1e-6) / (vf0[k] > 1e-6 ? vf0[k] : 1e-6));
                int is_fry_lv = (vf0[k] < 90.0 && (st_b > 6.5 || (vf0[k] < 78.0 && ap[idx] > 0.12))) ||
                                (pre_med >= 155.0 && vf0[k] < 138.0 && st_b > 7.5 &&
                                 (ap[idx] > 0.085 || hnr[idx] < 10.0 || rms[idx] < 0.32 * live_p95));
                if (!is_fry_lv) modal_live[nm_live++] = vf0[k];
            }
            if (nm_live < 4) {
                memcpy(modal_live, vf0, (size_t)nv * sizeof(double));
                nm_live = nv;
            }
            qsort(modal_live, (size_t)nm_live, sizeof(double), vga_cmp_double_asc);
        }
        double f0_med = modal_live ? ((nm_live & 1) ? modal_live[nm_live / 2] : 0.5 * (modal_live[nm_live / 2 - 1] + modal_live[nm_live / 2])) : pre_med;
        double f0_p10 = modal_live ? vga_percentile_sorted(modal_live, nm_live, 0.10) : f0_med;
        free(modal_live);
        out->f0_median = round(f0_med * 10.0) / 10.0;

        double f3m = c3 ? vga_median_copy(lw->f3a, c3) : -1.0;
        double f4m = c4 ? vga_median_copy(lw->f4a, c4) : -1.0;
        double f1m = c1 ? vga_median_copy(lw->f1a, c1) : -1.0;
        double f2m = c2 ? vga_median_copy(lw->f2a, c2) : -1.0;
        double vtlm = (cvtl > 0) ? vga_median_copy(lw->vtla, cvtl) : -1.0;
        if (c1) out->f1 = round(f1m);
        if (c2) out->f2 = round(f2m);
        if (f3m > 0.0) out->f3 = round(f3m);
        if (vtlm > 0.0) {
            out->vtl_cm = round(vtlm * 100.0) / 100.0;
        } else if (f1m > 0.0 && f2m > 0.0 && f3m > 0.0 && f1m < f2m && f2m < f3m) {
            double df = (0.5 * f1m + 1.5 * f2m + 2.5 * f3m) / 8.75;
            double vtl = 35000.0 / (2.0 * df);
            if (vtl >= 11.5 && vtl <= 21.0) out->vtl_cm = round(vtl * 100.0) / 100.0;
        } else if (f3m > 0.0) {
            double vtl = 35000.0 / (2.0 * (f3m / 2.5));
            if (vtl >= 11.5 && vtl <= 21.0) out->vtl_cm = round(vtl * 100.0) / 100.0;
        }

        double f1_open_live = -1.0, f2_p75_live = -1.0;
        if (c1 > 0) {
            memcpy(lw->sort_tmp, lw->f1a, (size_t)c1 * sizeof(double));
            qsort(lw->sort_tmp, (size_t)c1, sizeof(double), vga_cmp_double_asc);
            f1_open_live = vga_upper_quartile_f1(lw->sort_tmp, c1);
        }
        if (c2 > 0) {
            memcpy(lw->sort_tmp, lw->f2a, (size_t)c2 * sizeof(double));
            qsort(lw->sort_tmp, (size_t)c2, sizeof(double), vga_cmp_double_asc);
            f2_p75_live = vga_percentile_sorted(lw->sort_tmp, c2, 0.75);
        }

        double f0_inst = (out->cur_f0 > 0.0) ? out->cur_f0 : f0_med;
        double z_inst = vga_clamp(12.0 * log2(f0_inst / 160.0) / 1.5, -4.5, 4.5);
        if (f3m > 0.0) z_inst = 0.72 * z_inst + 0.28 * vga_clamp((f3m - 2685.0) / 150.0, -3.0, 3.0);
        out->cur_female_pct = (out->cur_f0 > 0.0) ? (round(vga_sigmoid(z_inst) * 1000.0) / 10.0) : -1.0;

        int eff_live_bw = (sr >= 16000) ? 8000 : (sr / 2);
        int eq_voiced = nv * 2;
        int eq_modal = (nm_live > 0 ? nm_live : nv) * 2;
        vga_compute_calibrated_scores(
            eq_voiced, eq_modal, n_cl, live_snr, eff_live_bw, 0.0, f0_med, f0_p10,
            f3m, (eff_live_bw >= 5000 ? f4m : -1.0), (out->vtl_cm > 0.0 ? out->vtl_cm : -1.0), f1_open_live, f2_p75_live,
            has_hh, hh_med, 0, -1.0, &lw->sc_all
        );
        out->overall_female_pct = lw->sc_all.female_pct;
        out->overall_male_pct = lw->sc_all.male_pct;
        free(lw);
    }

    free(lv_flag);
    free(vf0); free(vidx);
    free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr);
}

/* Incremental live voiced-duration counter on int16 slices (shares core live noise-floor & hum guards). */
static inline double vga_count_voiced_sec_i16(
    const int16_t *raw_pcm, int n_samples, int sr, double ref_peak, double noise_gate_mult
) {
    if (!raw_pcm || n_samples <= 0 || sr < 4000 || sr > 384000) return 0.0;
    float *flt = (float *)malloc((size_t)n_samples * sizeof(float));
    if (!flt) return 0.0;

    double mean = 0.0;
    for (int i = 0; i < n_samples; ++i) mean += (double)raw_pcm[i] / 32768.0;
    mean /= (double)n_samples;
    double ref_pk = (isfinite(ref_peak) && ref_peak > 1e-6) ? ref_peak : 0.0;
    double max_abs = (ref_pk > 1e-6) ? ref_pk : 1e-6;
    for (int i = 0; i < n_samples; ++i) {
        double v = (double)raw_pcm[i] / 32768.0 - mean;
        flt[i] = (float)v;
        double av = fabs(v);
        if (av > max_abs) max_abs = av;
    }
    if (max_abs < 0.0025) {
        free(flt);
        return 0.0;
    }

    int win_n = 0;
    double *x = vga_resample_sinc(flt, n_samples, sr, 16000, &win_n);
    free(flt);
    if (!x || win_n < 581) {
        free(x);
        return 0.0;
    }

    vga_butterworth_hp70_f64(x, win_n, 16000);
    double filt_max = 0.0;
    for (int i = 0; i < win_n; ++i) {
        double av = fabs(x[i]);
        if (av > filt_max) filt_max = av;
    }
    if ((filt_max < 0.0025 && ref_pk < 0.0025) || filt_max < 1e-9) {
        free(x);
        return 0.0;
    }

    double norm_ref = filt_max;
    int *vhist = (int *)calloc(256, sizeof(int));
    if (vhist) {
        for (int i = 0; i < win_n; ++i) {
            int b = (int)((fabs(x[i]) / filt_max) * 255.0);
            if (b < 0) b = 0;
            if (b > 255) b = 255;
            vhist[b]++;
        }
        int tgt_c = (int)(0.995 * (double)win_n);
        int cum = 0, pbin = 255;
        for (int b = 0; b < 256; ++b) {
            cum += vhist[b];
            if (cum >= tgt_c) { pbin = b; break; }
        }
        free(vhist);
        double p995 = filt_max * ((double)(pbin + 1) / 256.0);
        norm_ref = fmax(p995, 0.30 * filt_max);
    }
    if (ref_pk > 0.0 && norm_ref < 0.35 * ref_pk) norm_ref = 0.35 * ref_pk;
    if (norm_ref < 0.0025) { free(x); return 0.0; }
    double sc = 0.85 / norm_ref;
    if (sc > 25.0) sc = 25.0;
    for (int i = 0; i < win_n; ++i) x[i] = vga_soft_limit_095(x[i] * sc);

    int hop = 320, w = 320, tau_min = 36, tau_max = 260;
    int nf = (win_n - w - tau_max) / hop;
    if (nf <= 0) { free(x); return 0.0; }

    double *f0 = (double *)malloc((size_t)nf * sizeof(double));
    double *ap = (double *)malloc((size_t)nf * sizeof(double));
    double *hnr = (double *)malloc((size_t)nf * sizeof(double));
    double *rms = (double *)malloc((size_t)nf * sizeof(double));
    double *zcr = (double *)malloc((size_t)nf * sizeof(double));
    uint8_t *lv_flag = (uint8_t *)calloc((size_t)nf, 1);
    int nv = 0;
    if (f0 && ap && hnr && rms && zcr && lv_flag &&
        vga_yin_pitch_track(x, win_n, 16000, hop, w, tau_min, tau_max, f0, ap, hnr, rms, zcr, nf)) {
        double live_p95 = 0.1, noise_rms = 0.0;
        double *rs = (double *)malloc((size_t)nf * sizeof(double));
        double *uv = (double *)malloc((size_t)nf * sizeof(double));
        if (rs) {
            memcpy(rs, rms, (size_t)nf * sizeof(double));
            qsort(rs, (size_t)nf, sizeof(double), vga_cmp_double_asc);
            live_p95 = vga_percentile_sorted(rs, nf, 0.95);
            noise_rms = vga_percentile_sorted(rs, nf, 0.10);
            free(rs);
        }
        int n_uv = 0;
        if (uv) {
            for (int i = 0; i < nf; ++i) {
                if (ap[i] >= 0.25 || hnr[i] < 4.0 || f0[i] <= 0.0) uv[n_uv++] = rms[i];
            }
            if (n_uv >= 5) {
                qsort(uv, (size_t)n_uv, sizeof(double), vga_cmp_double_asc);
                double p20_uv = vga_percentile_sorted(uv, n_uv, 0.20);
                if (p20_uv > noise_rms) noise_rms = p20_uv;
            }
            free(uv);
        }
        double max_noise_cap = (n_uv > (int)(0.80 * (double)nf)) ? (0.65 * live_p95) : (0.18 * live_p95);
        if (noise_rms > max_noise_cap) noise_rms = max_noise_cap;

        double gm = vga_clamp((noise_gate_mult > 0.1) ? noise_gate_mult : 1.0, VGA_GATE_QUIET, VGA_GATE_NOISY);
        double ng_clip = (gm < 1.3) ? gm : 1.3;
        double eth = fmax(0.015 * gm, 0.08 * live_p95 * ng_clip);
        double eth_n = 1.85 * noise_rms * gm;
        if (eth_n > eth) eth = eth_n;
        for (int i = 0; i < nf; ++i) {
            if (rms[i] >= eth && zcr[i] < 0.35 && ap[i] < 0.18 && hnr[i] >= 2.0 && f0[i] > 65.0) {
                if (f0[i] < 140.0 && i * hop + w <= win_n &&
                    vga_frame_diff_ratio_f64(x, i * hop, w) < 0.060) {
                    continue;
                }
                lv_flag[i] = 1;
            }
        }
        if (nf >= 3) {
            for (int i = 0; i < nf; ++i) {
                if (!lv_flag[i]) continue;
                int left_on = (i > 0 && lv_flag[i - 1]);
                int right_on = (i + 1 < nf && lv_flag[i + 1]);
                if (!left_on && !right_on) lv_flag[i] = 0;
            }
        }
        for (int i = 0; i < nf; ++i) {
            if (lv_flag[i]) nv++;
        }
    }
    free(x); free(f0); free(ap); free(hnr); free(rms); free(zcr); free(lv_flag);
    return (double)nv * 0.020;
}

#endif
