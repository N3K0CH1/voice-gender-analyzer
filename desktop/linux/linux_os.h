#ifndef VGA_LINUX_OS_H
#define VGA_LINUX_OS_H

#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <ctype.h>
#include <math.h>
#include <time.h>
#include <sys/time.h>
#include <unistd.h>
#include <fcntl.h>
#include <errno.h>
#include <signal.h>
#include <dirent.h>
#include <dlfcn.h>
#include <pthread.h>
#include <poll.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>

#include "linux_compat.h"

static double linux_now_ms(void) {
    struct timeval tv;
    static int64_t g_prev_us = 0;
    gettimeofday(&tv, NULL);
    int64_t cur_us = (int64_t)tv.tv_sec * 1000000LL + (int64_t)tv.tv_usec;
    int64_t prev = __atomic_load_n(&g_prev_us, __ATOMIC_RELAXED);
    while (cur_us > prev) {
        if (__atomic_compare_exchange_n(&g_prev_us, &prev, cur_us, 1, __ATOMIC_RELAXED, __ATOMIC_RELAXED)) {
            prev = cur_us;
            break;
        }
    }
    return (double)prev * 0.001;
}

static inline double vga_now_ms(void) { return linux_now_ms(); }

typedef void *VgaCtx;
typedef int   VgaFont;

static VgaFont g_fnt_hero   = 0;
static VgaFont g_fnt_big    = 1;
static VgaFont g_fnt_prompt = 2;
static VgaFont g_fnt_h2     = 3;
static VgaFont g_fnt_title  = 4;
static VgaFont g_fnt_bold   = 5;
static VgaFont g_fnt_body   = 6;
static VgaFont g_fnt_small  = 7;
__attribute__((unused)) static VgaFont g_fnt_mono = 8;
#define VGA_NUM_FONTS 9

static pthread_mutex_t g_cs = PTHREAD_MUTEX_INITIALIZER;
#define VGA_LOCK()   pthread_mutex_lock(&g_cs)
#define VGA_UNLOCK() pthread_mutex_unlock(&g_cs)

static int          g_cairo_dirty = 0;
static volatile int g_need_redraw = 1;
static volatile int g_running     = 1;
static char        *g_clip_text   = NULL;
static int          g_clip_owner_pending = 0;

static inline void request_redraw(void) { g_need_redraw = 1; }

typedef struct {
    void (*win_minimize)(void);
    void (*win_toggle_max)(void);
    void (*win_close)(void);
} WinOps;

static WinOps g_wops;

static char g_in_dev_ids[16][128];
static char g_out_dev_ids[16][128];

static int       g_play_thread_ok    = 0;
static pthread_t g_play_thread;
static int       g_live_thread_ok    = 0;
static pthread_t g_live_thread;
static int       g_analyze_thread_ok = 0;
static pthread_t g_analyze_thread;

/* Forward declarations for software canvas + PangoCairo text hooks */
static inline void ensure_px_ready(void);
static inline void set_sw_clip(int x0, int y0, int x1, int y1);
static inline void set_sw_clip_phys(int x0, int y0, int x1, int y1);
static inline int  vga_clip_push(VgaCtx ctx, int x0, int y0, int x1, int y1);
static inline void vga_clip_pop(VgaCtx ctx, int tok, int rx0, int ry0, int rx1, int ry1);
static void gdi_text_w(VgaCtx hdc, int x, int y, const char *utf8, VgaFont fnt, uint32_t col);
static int  gdi_draw_rect_w(VgaCtx hdc, int x, int y, int w, int h, const char *utf8, VgaFont fnt, uint32_t col, uint32_t flags);
static int  gdi_measure_text_w(VgaCtx hdc, const char *utf8, VgaFont fnt);
static int  gdi_measure_wrapped_h(VgaCtx hdc, const char *utf8, int w, VgaFont fnt);

#include "vga_desktop_state.h"

static void set_linux_toast_str(const char *msg, int is_err, double dur_ms) {
    if (!msg || !msg[0]) return;
    snprintf(g_toast_msg, sizeof(g_toast_msg), "%s", msg);
    g_toast_is_err = is_err;
    g_toast_until_ms = linux_now_ms() + dur_ms;
    request_redraw();
}

static void linux_capture_local_datetime(char *date_out, size_t dcap, char *stamp_out, size_t scap) {
    time_t t = time(NULL);
    struct tm lt;
    memset(&lt, 0, sizeof(lt));
    localtime_r(&t, &lt);
    unsigned yr  = (unsigned)((lt.tm_year + 1900) % 10000);
    unsigned mon = (unsigned)((lt.tm_mon + 1) % 100);
    unsigned day = (unsigned)(lt.tm_mday % 100);
    unsigned hr  = (unsigned)(lt.tm_hour % 100);
    unsigned min = (unsigned)(lt.tm_min % 100);
    unsigned sec = (unsigned)(lt.tm_sec % 100);
    if (date_out && dcap > 0) {
        snprintf(date_out, dcap, "%04u-%02u-%02u %02u:%02u:%02u", yr, mon, day, hr, min, sec);
    }
    if (stamp_out && scap > 0) {
        snprintf(stamp_out, scap, "%04u%02u%02u_%02u%02u%02u", yr, mon, day, hr, min, sec);
    }
}

static void *try_dlopen_list(const char *const *names, int n) {
    for (int i = 0; i < n; ++i) {
        void *h = dlopen(names[i], RTLD_LAZY | RTLD_LOCAL);
        if (h) return h;
    }
    return NULL;
}

static const char *linux_basename(const char *p) {
    if (!p) return "";
    const char *s = strrchr(p, '/');
    return s ? s + 1 : p;
}

static int path_is_dir(const char *path) {
    if (!path || !path[0]) return 0;
    DIR *d = opendir(path);
    if (d) { closedir(d); return 1; }
    return 0;
}

static uint8_t *linux_read_file_alloc(const char *path, size_t *out_sz) {
    *out_sz = 0;
    if (!path || !path[0] || path_is_dir(path)) return NULL;
    int fd = open(path, O_RDONLY);
    if (fd < 0) return NULL;
    off_t fsz = lseek(fd, 0, SEEK_END);
    if (fsz <= 0 || fsz > 256LL * 1024LL * 1024LL || lseek(fd, 0, SEEK_SET) < 0) {
        close(fd);
        return NULL;
    }
    size_t sz = (size_t)fsz;
    uint8_t *buf = (uint8_t *)malloc(sz);
    if (!buf) { close(fd); return NULL; }
    size_t off = 0;
    while (off < sz) {
        ssize_t r = read(fd, buf + off, sz - off);
        if (r < 0) {
            if (errno == EINTR) continue;
            break;
        }
        if (r == 0) break;
        off += (size_t)r;
    }
    close(fd);
    if (off == 0) { free(buf); return NULL; }
    *out_sz = off;
    return buf;
}

static int linux_write_file_bytes(const char *path, const void *data, size_t len) {
    if (!path || !path[0] || (!data && len > 0)) return 0;
    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) return 0;
    const uint8_t *p = (const uint8_t *)data;
    size_t off = 0;
    while (off < len) {
        size_t chunk = len - off;
        if (chunk > 4U * 1024U * 1024U) chunk = 4U * 1024U * 1024U;
        ssize_t w = write(fd, p + off, chunk);
        if (w < 0) {
            if (errno == EINTR) continue;
            close(fd);
            return 0;
        }
        if (w == 0) {
            close(fd);
            return 0;
        }
        off += (size_t)w;
    }
    return (close(fd) == 0);
}

static int find_in_path(const char *exe, char *out_buf, size_t cap) {
    const char *path_env = getenv("PATH");
    if (!path_env || !exe || !exe[0]) return 0;
    const char *p = path_env;
    while (*p) {
        const char *c = strchr(p, ':');
        size_t len = c ? (size_t)(c - p) : strlen(p);
        if (len > 0 && len + strlen(exe) + 2 < cap) {
            memcpy(out_buf, p, len);
            out_buf[len] = '/';
            snprintf(out_buf + len + 1, cap - len - 1, "%s", exe);
            if (access(out_buf, X_OK) == 0 && !path_is_dir(out_buf)) return 1;
        }
        if (!c) break;
        p = c + 1;
    }
    return 0;
}

static void mkdir_p(const char *dir) {
    char tmp[512];
    snprintf(tmp, sizeof(tmp), "%s", dir);
    for (char *p = tmp + 1; *p; ++p) {
        if (*p == '/') {
            *p = '\0';
            mkdir(tmp, 0755);
            *p = '/';
        }
    }
    mkdir(tmp, 0755);
}

static void get_settings_path(char *buf, size_t cap) {
    const char *xdg = getenv("XDG_CONFIG_HOME");
    const char *home = getenv("HOME");
    char dir[460];
    if (xdg && xdg[0]) {
        snprintf(dir, sizeof(dir), "%s/voice-gender-analyzer", xdg);
    } else if (home && home[0]) {
        snprintf(dir, sizeof(dir), "%s/.config/voice-gender-analyzer", home);
    } else {
        snprintf(dir, sizeof(dir), "/tmp/voice-gender-analyzer-cfg");
    }
    mkdir_p(dir);
    snprintf(buf, cap, "%s/settings.ini", dir);
}

static int linux_decode_with_optional_ffmpeg(
    const char *path, VgaAudioData *audio, char *err_buf, int err_cap
) {
    char ff_path[512];
    if (!find_in_path("ffmpeg", ff_path, sizeof(ff_path))) return 0;

    int pfd[2];
    if (pipe(pfd) != 0) return 0;
    pid_t pid = fork();
    if (pid < 0) { close(pfd[0]); close(pfd[1]); return 0; }
    if (pid == 0) {
        close(pfd[0]);
        dup2(pfd[1], STDOUT_FILENO);
        int dn = open("/dev/null", O_WRONLY);
        if (dn >= 0) { dup2(dn, STDERR_FILENO); close(dn); }
        close(pfd[1]);
        execlp("ffmpeg", "ffmpeg", "-v", "error", "-nostdin", "-i", path,
               "-vn", "-sn", "-dn", "-t", "90", "-ac", "1", "-ar", "44100",
               "-f", "f32le", "pipe:1", (char *)NULL);
        _exit(127);
    }
    close(pfd[1]);

    size_t cap = 44100 * 16;
    float *pcm = (float *)malloc(cap * sizeof(float));
    uint8_t *byte_buf = (uint8_t *)malloc(16384U);
    if (!pcm || !byte_buf) { free(pcm); free(byte_buf); close(pfd[0]); waitpid(pid, NULL, 0); return 0; }

    size_t cnt = 0, carry = 0;
    for (;;) {
        ssize_t r = read(pfd[0], byte_buf + carry, 16384U - carry);
        if (r <= 0) break;
        size_t tot = carry + (size_t)r;
        size_t nf = tot / sizeof(float);
        if (nf > 0) {
            if (cnt + nf > cap) {
                size_t nc = cap * 2;
                while (nc < cnt + nf) nc *= 2;
                float *nb = (float *)realloc(pcm, nc * sizeof(float));
                if (!nb) break;
                pcm = nb; cap = nc;
            }
            memcpy(pcm + cnt, byte_buf, nf * sizeof(float));
            cnt += nf;
        }
        carry = tot - nf * sizeof(float);
        if (carry > 0) memmove(byte_buf, byte_buf + nf * sizeof(float), carry);
        if (cnt >= (size_t)(44100 * 90)) break;
    }
    free(byte_buf);
    close(pfd[0]);
    int status = 1;
    waitpid(pid, &status, 0);
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0 || cnt < 11025) {
        free(pcm);
        return 0;
    }
    int ok = vga_prepare_audio_from_pcm(
        pcm, (int)cnt, 44100, 1, 0, (double)cnt / 44100.0,
        "ffmpeg_container", "pcm_f32", audio, err_buf, err_cap
    );
    free(pcm);
    return ok;
}

#endif /* VGA_LINUX_OS_H */
