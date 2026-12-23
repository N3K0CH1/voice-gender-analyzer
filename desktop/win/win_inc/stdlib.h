#ifndef VGA_WIN_INC_STDLIB_H
#define VGA_WIN_INC_STDLIB_H

#include <stddef.h>

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

extern void * (MSABI *__imp_malloc)(size_t);
extern void * (MSABI *__imp_calloc)(size_t, size_t);
extern void * (MSABI *__imp_realloc)(void *, size_t);
extern void   (MSABI *__imp_free)(void *);
extern void   (MSABI *__imp_qsort)(void *, size_t, size_t, int (MSABI *)(const void *, const void *));
extern double (MSABI *__imp_strtod)(const char *, char **);
extern int    (MSABI *__imp_atoi)(const char *);

static inline void  *malloc(size_t sz) { return __imp_malloc(sz ? sz : 1); }
static inline void  *calloc(size_t n, size_t sz) { return __imp_calloc(n ? n : 1, sz ? sz : 1); }
static inline void  *realloc(void *p, size_t sz) {
    if (sz == 0) { if (p) __imp_free(p); return NULL; }
    return __imp_realloc(p, sz);
}
static inline void   free(void *p) { if (p) __imp_free(p); }
static inline int    abs(int x) { return x < 0 ? -x : x; }
static inline int    atoi(const char *s) { return __imp_atoi(s); }
static inline double strtod(const char *s, char **e) { return __imp_strtod(s, e); }

static inline void qsort(void *base, size_t n, size_t sz, int (*cmp)(const void *, const void *)) {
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
