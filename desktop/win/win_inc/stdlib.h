#ifndef VGA_WIN_INC_STDLIB_H
#define VGA_WIN_INC_STDLIB_H

#include <stddef.h>

#define MSABI __attribute__((ms_abi))

extern void * (MSABI *__imp_malloc)(size_t);
extern void * (MSABI *__imp_calloc)(size_t, size_t);
extern void * (MSABI *__imp_realloc)(void *, size_t);
extern void   (MSABI *__imp_free)(void *);
extern void   (MSABI *__imp_qsort)(void *, size_t, size_t, int (MSABI *)(const void *, const void *));
extern double (MSABI *__imp_strtod)(const char *, char **);
extern long   (MSABI *__imp_strtol)(const char *, char **, int);
extern int    (MSABI *__imp_atoi)(const char *);
extern char * (MSABI *__imp_getenv)(const char *);

static inline void *malloc(size_t sz) { return __imp_malloc(sz ? sz : 1); }
static inline void *calloc(size_t n, size_t sz) { return __imp_calloc(n ? n : 1, sz ? sz : 1); }
static inline void *realloc(void *p, size_t sz) { return __imp_realloc(p, sz ? sz : 1); }
static inline void  free(void *p) { if (p) __imp_free(p); }
static inline int   abs(int x) { return x < 0 ? -x : x; }
static inline long  labs(long x) { return x < 0 ? -x : x; }
static inline double atof(const char *s) { return __imp_strtod(s, (char **)0); }
static inline int   atoi(const char *s) { return __imp_atoi(s); }
static inline double strtod(const char *s, char **e) { return __imp_strtod(s, e); }
static inline long   strtol(const char *s, char **e, int b) { return __imp_strtol(s, e, b); }
static inline char  *getenv(const char *s) { return __imp_getenv(s); }

typedef int (*_vga_cmp_fn)(const void *, const void *);
static _vga_cmp_fn _vga_qsort_cb = 0;
static int MSABI _vga_qsort_tramp(const void *a, const void *b) {
    return _vga_qsort_cb(a, b);
}
static inline void qsort(void *base, size_t n, size_t sz, int (*cmp)(const void *, const void *)) {
    /* Wait: on -mabi=ms builds, function pointers without explicit sysv_abi are ALREADY ms_abi,
       so we can pass cmp directly when compiled with -mabi=ms! Keep direct cast: */
    (void)_vga_qsort_tramp;
    __imp_qsort(base, n, sz, (int (MSABI *)(const void *, const void *))cmp);
}

#ifndef alloca
#define alloca(sz) __builtin_alloca(sz)
#endif

#ifndef EXIT_SUCCESS
#define EXIT_SUCCESS 0
#define EXIT_FAILURE 1
#endif

#endif
