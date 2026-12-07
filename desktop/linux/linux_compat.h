#ifndef VGA_LINUX_COMPAT_H
#define VGA_LINUX_COMPAT_H

/*
 * GLIBC <= 2.17 Compatibility Layer (effectively GLIBC_2.2.5 / GLIBC_2.14 ceiling)
 * --------------------------------------------------------------------------------
 * Pins newer glibc symbol versions introduced in glibc 2.27..2.44 back to
 * their universal GLIBC_2.2.5 baselines via ld --wrap + .symver aliases,
 * so binaries compiled on modern hosts (e.g. Fedora/Bazzite glibc 2.44)
 * run cleanly on old and modern x86_64 Linux distributions alike
 * (Ubuntu 16.04/18.04/20.04/22.04/24.04, Debian 9-13, Mint, Pop!_OS,
 * Fedora, Arch, openSUSE, RHEL/CentOS 7+, SteamOS).
 *
 * Also avoids GLIBC_2.27+ APIs (memfd_create, stat/fstat@@GLIBC_2.33,
 * __isoc23_*, fcntl64) in all callers.
 */

#ifdef VGA_LINUX_SYMVERS

#define VGA_WRAP_FN1(ret, fn, t1) \
    __asm__(".symver __vga_sym_" #fn ", " #fn "@GLIBC_2.2.5"); \
    extern ret __vga_sym_##fn(t1); \
    ret __wrap_##fn(t1 a) { return __vga_sym_##fn(a); }

#define VGA_WRAP_FN2(ret, fn, t1, t2) \
    __asm__(".symver __vga_sym_" #fn ", " #fn "@GLIBC_2.2.5"); \
    extern ret __vga_sym_##fn(t1, t2); \
    ret __wrap_##fn(t1 a, t2 b) { return __vga_sym_##fn(a, b); }

__asm__(".symver __vga_sym_libc_start_main, __libc_start_main@GLIBC_2.2.5");
extern int __vga_sym_libc_start_main(
    int (*main_fn)(int, char **, char **), int argc, char **ubp_av,
    void (*init)(void), void (*fini)(void), void (*rtld_fini)(void), void *stack_end
);
int __wrap___libc_start_main(
    int (*main_fn)(int, char **, char **), int argc, char **ubp_av,
    void (*init)(void), void (*fini)(void), void (*rtld_fini)(void), void *stack_end
) {
    return __vga_sym_libc_start_main(main_fn, argc, ubp_av, init, fini, rtld_fini, stack_end);
}

/* Active double math functions whose default symver became > GLIBC_2.2.5 */
VGA_WRAP_FN1(double, exp, double)
VGA_WRAP_FN1(double, log, double)
VGA_WRAP_FN1(double, log2, double)
VGA_WRAP_FN2(double, pow, double, double)

#endif /* VGA_LINUX_SYMVERS */

#endif /* VGA_LINUX_COMPAT_H */
