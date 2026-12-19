#ifndef VGA_WIN_INC_MATH_H
#define VGA_WIN_INC_MATH_H

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

extern double (MSABI *__imp_sin)(double);
extern double (MSABI *__imp_cos)(double);
extern double (MSABI *__imp_atan2)(double, double);
extern double (MSABI *__imp_sqrt)(double);
extern double (MSABI *__imp_pow)(double, double);
extern double (MSABI *__imp_exp)(double);
extern double (MSABI *__imp_log)(double);
extern double (MSABI *__imp_log10)(double);
extern double (MSABI *__imp_floor)(double);
extern double (MSABI *__imp_ceil)(double);
extern double (MSABI *__imp_ldexp)(double, int);

static inline double sin(double x) { return __imp_sin(x); }
static inline double cos(double x) { return __imp_cos(x); }
static inline double atan2(double y, double x) { return __imp_atan2(y, x); }
static inline double sqrt(double x) {
    if (x >= 0.0) {
        double r;
        __asm__ ("sqrtsd %1, %0" : "=x"(r) : "x"(x));
        return r;
    }
    return __imp_sqrt(x);
}
static inline double pow(double a, double b) { return __imp_pow(a, b); }
static inline double exp(double x) { return __imp_exp(x); }
static inline double log(double x) { return __imp_log(x); }
static inline double log10(double x) { return __imp_log10(x); }
static inline double fabs(double x) { return __builtin_fabs(x); }
static inline double floor(double x) { return __imp_floor(x); }
static inline double ceil(double x) { return __imp_ceil(x); }
static inline double ldexp(double x, int e) { return __imp_ldexp(x, e); }

/* C99 helpers implemented in terms of SSE2 / guaranteed ANSI C89 MSVCRT exports */
static inline double log2(double x) { return __imp_log(x) * 1.44269504088896340736; }
static inline double round(double x) {
    if (__builtin_isnan(x) || __builtin_isinf(x)) return x;
    if (x >= 0.0) {
        double f = __imp_floor(x);
        return (x - f >= 0.5) ? (f + 1.0) : f;
    }
    double c = __imp_ceil(x);
    return (c - x >= 0.5) ? (c - 1.0) : c;
}
static inline double fmax(double a, double b) {
    if (__builtin_isnan(a)) return b;
    if (__builtin_isnan(b)) return a;
    return a >= b ? a : b;
}
static inline double fmin(double a, double b) {
    if (__builtin_isnan(a)) return b;
    if (__builtin_isnan(b)) return a;
    return a <= b ? a : b;
}

static inline float sinf(float x) { return (float)__imp_sin((double)x); }
static inline float cosf(float x) { return (float)__imp_cos((double)x); }
static inline float atan2f(float y, float x) { return (float)__imp_atan2((double)y, (double)x); }
static inline float sqrtf(float x) {
    if (x >= 0.0f) {
        float r;
        __asm__ ("sqrtss %1, %0" : "=x"(r) : "x"(x));
        return r;
    }
    return (float)__imp_sqrt((double)x);
}
static inline float powf(float a, float b) { return (float)__imp_pow((double)a, (double)b); }
static inline float expf(float x) { return (float)__imp_exp((double)x); }
static inline float logf(float x) { return (float)__imp_log((double)x); }
static inline float fabsf(float x) { return __builtin_fabsf(x); }
static inline float floorf(float x) { return (float)__imp_floor((double)x); }
static inline float ceilf(float x) { return (float)__imp_ceil((double)x); }

#define isnan(x) __builtin_isnan(x)
#define isinf(x) __builtin_isinf(x)
#define isfinite(x) (!__builtin_isnan(x) && !__builtin_isinf(x))
#define HUGE_VAL (__builtin_huge_val())

#endif
