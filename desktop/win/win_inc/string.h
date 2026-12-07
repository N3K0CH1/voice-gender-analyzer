#ifndef VGA_WIN_INC_STRING_H
#define VGA_WIN_INC_STRING_H

#include <stddef.h>

#ifndef MSABI
#define MSABI __attribute__((ms_abi))
#endif

extern void * (MSABI *__imp_memcpy)(void *, const void *, size_t);
extern void * (MSABI *__imp_memmove)(void *, const void *, size_t);
extern void * (MSABI *__imp_memset)(void *, int, size_t);
extern int    (MSABI *__imp_memcmp)(const void *, const void *, size_t);
extern size_t (MSABI *__imp_strlen)(const char *);
extern int    (MSABI *__imp_strcmp)(const char *, const char *);
extern char * (MSABI *__imp_strchr)(const char *, int);
extern char * (MSABI *__imp_strrchr)(const char *, int);
extern char * (MSABI *__imp_strstr)(const char *, const char *);

void *MSABI memcpy(void *d, const void *s, size_t n);
void *MSABI memmove(void *d, const void *s, size_t n);
void *MSABI memset(void *d, int c, size_t n);
int   MSABI memcmp(const void *a, const void *b, size_t n);

static inline size_t strlen(const char *s) { return __imp_strlen(s); }
static inline int    strcmp(const char *a, const char *b) { return __imp_strcmp(a, b); }
static inline char  *strchr(const char *s, int c) { return __imp_strchr(s, c); }
static inline char  *strrchr(const char *s, int c) { return __imp_strrchr(s, c); }
static inline char  *strstr(const char *h, const char *n) { return __imp_strstr(h, n); }

#endif
