#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"
mkdir -p "$(dirname "${OUT}")"

STUBDIR="$(mktemp -d)"
trap 'rm -rf "$STUBDIR"' EXIT

cat > "${STUBDIR}/dl.map" << 'EOF'
GLIBC_2.2.5 { global: dlopen; dlsym; dlclose; dlerror; local: *; };
EOF
cat > "${STUBDIR}/pt.map" << 'EOF'
GLIBC_2.2.5 { global: pthread_create; pthread_join; pthread_detach; pthread_mutex_init; pthread_mutex_lock; pthread_mutex_unlock; pthread_mutex_destroy; local: *; };
EOF
cat > "${STUBDIR}/dl.c" << 'EOF'
void *dlopen(const char *f, int m) { (void)f; (void)m; return 0; }
void *dlsym(void *h, const char *s) { (void)h; (void)s; return 0; }
int dlclose(void *h) { (void)h; return 0; }
char *dlerror(void) { return 0; }
EOF
cat > "${STUBDIR}/pt.c" << 'EOF'
int pthread_create(void *a, void *b, void *(*c)(void *), void *d) { (void)a;(void)b;(void)c;(void)d; return 0; }
int pthread_join(unsigned long t, void **r) { (void)t;(void)r; return 0; }
int pthread_detach(unsigned long t) { (void)t; return 0; }
int pthread_mutex_init(void *m, void *a) { (void)m;(void)a; return 0; }
int pthread_mutex_lock(void *m) { (void)m; return 0; }
int pthread_mutex_unlock(void *m) { (void)m; return 0; }
int pthread_mutex_destroy(void *m) { (void)m; return 0; }
EOF

gcc -shared -fPIC -Wl,-soname,libdl.so.2 -Wl,--version-script="${STUBDIR}/dl.map" "${STUBDIR}/dl.c" -o "${STUBDIR}/libdl.so"
gcc -shared -fPIC -Wl,-soname,libpthread.so.0 -Wl,--version-script="${STUBDIR}/pt.map" "${STUBDIR}/pt.c" -o "${STUBDIR}/libpthread.so"

gcc -std=gnu11 -O2 -no-pie -s \
    -Wall -Wextra -Wno-unused-function -Wno-unused-parameter \
    -Wframe-larger-than=2048 -Werror=frame-larger-than=2048 \
    -DVGA_LINUX_SYMVERS \
    -I"${ROOT_DIR}/core" \
    -I"${ROOT_DIR}/core/third_party" \
    -I"${ROOT_DIR}/desktop/ui" \
    -I"${ROOT_DIR}/desktop/linux" \
    "${ROOT_DIR}/desktop/linux/linux_main.c" \
    -o "${OUT}" \
    -Wl,--wrap=__libc_start_main \
    -Wl,--wrap=exp -Wl,--wrap=exp2 -Wl,--wrap=log -Wl,--wrap=log2 \
    -Wl,--wrap=cosh -Wl,--wrap=sinh -Wl,--wrap=pow -Wl,--wrap=fmod -Wl,--wrap=hypot \
    -Wl,--wrap=acosf -Wl,--wrap=asinf -Wl,--wrap=coshf -Wl,--wrap=sinhf \
    -Wl,--wrap=expf -Wl,--wrap=exp2f -Wl,--wrap=logf -Wl,--wrap=log2f -Wl,--wrap=log10f \
    -Wl,--wrap=sqrtf -Wl,--wrap=atan2f -Wl,--wrap=powf -Wl,--wrap=fmodf -Wl,--wrap=hypotf \
    -L"${STUBDIR}" -Wl,--no-as-needed -ldl -lpthread -lm

chmod 755 "${OUT}"

echo "=== ELF Audit ==="
file "${OUT}"
readelf -d "${OUT}" | grep NEEDED

if readelf -d "${OUT}" | grep NEEDED | grep -qvE '\[(libdl\.so\.2|libpthread\.so\.0|libm\.so\.6|libc\.so\.6)\]'; then
    echo "ERROR: Unexpected DT_NEEDED library detected!"
    exit 1
fi

BAD_SYMVERS="$(readelf --dyn-syms -W "${OUT}" | grep -E '@GLIBC_2\.(1[89]|[2-9][0-9])' || true)"
if [ -n "${BAD_SYMVERS}" ]; then
    echo "ERROR: Disallowed >GLIBC_2.17 symbol versions found:"
    echo "${BAD_SYMVERS}"
    exit 1
fi

readelf -V "${OUT}" | grep -E 'Version needs|File:|Name:'
echo "SUCCESS: Built portable native ${OUT} ($(wc -c < "${OUT}") bytes)"
