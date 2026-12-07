#ifndef VGA_WIN_INC_CTYPE_H
#define VGA_WIN_INC_CTYPE_H

static inline int toupper(int c) { return (c >= 'a' && c <= 'z') ? (c - ('a' - 'A')) : c; }

#endif
