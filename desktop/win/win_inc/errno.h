#ifndef VGA_WIN_INC_ERRNO_H
#define VGA_WIN_INC_ERRNO_H
static int _vga_errno = 0;
#define errno _vga_errno
#endif
