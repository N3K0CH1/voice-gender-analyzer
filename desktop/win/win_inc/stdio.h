#ifndef VGA_WIN_INC_STDIO_H
#define VGA_WIN_INC_STDIO_H

#include <stddef.h>
#include <stdarg.h>

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

extern int (MSABI *__imp__vsnprintf)(char *, size_t, const char *, va_list);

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

#endif
