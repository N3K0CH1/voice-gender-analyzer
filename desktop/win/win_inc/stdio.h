#ifndef VGA_WIN_INC_STDIO_H
#define VGA_WIN_INC_STDIO_H

#include <stddef.h>
#include <stdarg.h>

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

typedef struct _VGA_FILE { int unused; } FILE;

#ifndef EOF
#define EOF (-1)
#endif
#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#endif

extern int (MSABI *__imp__vsnprintf)(char *, size_t, const char *, va_list);
extern int (MSABI *__imp_sscanf)(const char *, const char *, ...);
extern int (MSABI *__imp_puts)(const char *);
extern FILE * (MSABI *__imp_fopen)(const char *, const char *);
extern int    (MSABI *__imp_fclose)(FILE *);
extern size_t (MSABI *__imp_fread)(void *, size_t, size_t, FILE *);
extern size_t (MSABI *__imp_fwrite)(const void *, size_t, size_t, FILE *);
extern int    (MSABI *__imp_fseek)(FILE *, long, int);
extern long   (MSABI *__imp_ftell)(FILE *);

static inline int vsnprintf(char *buf, size_t sz, const char *fmt, va_list ap) {
    if (!buf || sz == 0) {
        return __imp__vsnprintf((char *)0, 0, fmt, ap);
    }
    int r = __imp__vsnprintf(buf, sz - 1, fmt, ap);
    if (r < 0 || (size_t)r >= sz) {
        buf[sz - 1] = '\0';
        return (r < 0) ? (int)(sz - 1) : r;
    }
    buf[r] = '\0';
    return r;
}

static inline int snprintf(char *buf, size_t sz, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int r = vsnprintf(buf, sz, fmt, ap);
    va_end(ap);
    return r;
}

static inline int sprintf(char *buf, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    int r = __imp__vsnprintf(buf, (size_t)0x3fffffff, fmt, ap);
    va_end(ap);
    if (r >= 0 && buf) buf[r] = '\0';
    return r;
}

#define sscanf __imp_sscanf
static inline FILE *fopen(const char *p, const char *m) { return __imp_fopen(p, m); }
static inline int fclose(FILE *f) { return __imp_fclose(f); }
static inline size_t fread(void *p, size_t s, size_t n, FILE *f) { return __imp_fread(p, s, n, f); }
static inline size_t fwrite(const void *p, size_t s, size_t n, FILE *f) { return __imp_fwrite(p, s, n, f); }
static inline int fseek(FILE *f, long o, int w) { return __imp_fseek(f, o, w); }
static inline long ftell(FILE *f) { return __imp_ftell(f); }

#endif
