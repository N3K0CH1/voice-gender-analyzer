#ifndef VGA_WIN_INC_STRING_H
#define VGA_WIN_INC_STRING_H

#include <stddef.h>

#define MSABI __attribute__((ms_abi))

extern void * (MSABI *__imp_memcpy)(void *, const void *, size_t);
extern void * (MSABI *__imp_memmove)(void *, const void *, size_t);
extern void * (MSABI *__imp_memset)(void *, int, size_t);
extern int    (MSABI *__imp_memcmp)(const void *, const void *, size_t);
extern size_t (MSABI *__imp_strlen)(const char *);
extern int    (MSABI *__imp_strcmp)(const char *, const char *);
extern int    (MSABI *__imp_strncmp)(const char *, const char *, size_t);
extern int    (MSABI *__imp__stricmp)(const char *, const char *);
extern char * (MSABI *__imp_strcpy)(char *, const char *);
extern char * (MSABI *__imp_strncpy)(char *, const char *, size_t);
extern char * (MSABI *__imp_strcat)(char *, const char *);
extern char * (MSABI *__imp_strchr)(const char *, int);
extern char * (MSABI *__imp_strrchr)(const char *, int);
extern char * (MSABI *__imp_strstr)(const char *, const char *);

void *MSABI memcpy(void *d, const void *s, size_t n);
void *MSABI memmove(void *d, const void *s, size_t n);
void *MSABI memset(void *d, int c, size_t n);
int   MSABI memcmp(const void *a, const void *b, size_t n);
static inline size_t strlen(const char *s) { return __imp_strlen(s); }
static inline int   strcmp(const char *a, const char *b) { return __imp_strcmp(a, b); }
static inline int   strncmp(const char *a, const char *b, size_t n) { return __imp_strncmp(a, b, n); }
static inline int   strcasecmp(const char *a, const char *b) { return __imp__stricmp(a, b); }
static inline char *strcpy(char *d, const char *s) { return __imp_strcpy(d, s); }
static inline char *strncpy(char *d, const char *s, size_t n) { return __imp_strncpy(d, s, n); }
static inline char *strcat(char *d, const char *s) { return __imp_strcat(d, s); }
static inline char *strchr(const char *s, int c) { return __imp_strchr(s, c); }
static inline char *strrchr(const char *s, int c) { return __imp_strrchr(s, c); }
static inline char *strstr(const char *h, const char *n) { return __imp_strstr(h, n); }

#endif
