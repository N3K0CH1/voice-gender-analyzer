#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"
mkdir -p "$(dirname "${OUT}")"

STUBDIR="$(mktemp -d)"
trap 'rm -rf "$STUBDIR"' EXIT

cat > "${STUBDIR}/dl.map" << 'EOF'
GLIBC_2.2.5 { global: dlopen; dlsym; local: *; };
EOF
cat > "${STUBDIR}/pt.map" << 'EOF'
GLIBC_2.2.5 { global: pthread_create; pthread_join; pthread_mutex_lock; pthread_mutex_unlock; local: *; };
EOF
cat > "${STUBDIR}/dl.c" << 'EOF'
void *dlopen(const char *f, int m) { (void)f; (void)m; return 0; }
void *dlsym(void *h, const char *s) { (void)h; (void)s; return 0; }
EOF
cat > "${STUBDIR}/pt.c" << 'EOF'
int pthread_create(void *a, void *b, void *(*c)(void *), void *d) { (void)a;(void)b;(void)c;(void)d; return 0; }
int pthread_join(unsigned long t, void **r) { (void)t;(void)r; return 0; }
int pthread_mutex_lock(void *m) { (void)m; return 0; }
int pthread_mutex_unlock(void *m) { (void)m; return 0; }
EOF

gcc -shared -fPIC -Wl,-soname,libdl.so.2 -Wl,--version-script="${STUBDIR}/dl.map" "${STUBDIR}/dl.c" -o "${STUBDIR}/libdl.so"
gcc -shared -fPIC -Wl,-soname,libpthread.so.0 -Wl,--version-script="${STUBDIR}/pt.map" "${STUBDIR}/pt.c" -o "${STUBDIR}/libpthread.so"

gcc -std=gnu11 -O2 -no-pie -s \
    -Wall -Wextra -Wno-unused-parameter \
    -Wframe-larger-than=2048 -Werror=frame-larger-than=2048 \
    -DVGA_LINUX_SYMVERS \
    -I"${ROOT_DIR}/core" \
    -I"${ROOT_DIR}/core/third_party" \
    -I"${ROOT_DIR}/desktop/ui" \
    -I"${ROOT_DIR}/desktop/linux" \
    "${ROOT_DIR}/desktop/linux/linux_main.c" \
    -o "${OUT}" \
    -Wl,--wrap=__libc_start_main \
    -Wl,--wrap=exp -Wl,--wrap=log -Wl,--wrap=log2 -Wl,--wrap=pow \
    -L"${STUBDIR}" -Wl,--no-as-needed -ldl -lpthread -lm

chmod 755 "${OUT}"

echo "=== ELF Audit ==="
if command -v file >/dev/null 2>&1; then
    file "${OUT}"
fi
LC_ALL=C readelf -d "${OUT}" | grep NEEDED

if LC_ALL=C readelf -d "${OUT}" | grep NEEDED | grep -qvE '\[(libdl\.so\.2|libpthread\.so\.0|libm\.so\.6|libc\.so\.6)\]'; then
    echo "ERROR: Unexpected DT_NEEDED library detected!"
    exit 1
fi

BAD_SYMVERS="$(LC_ALL=C readelf --dyn-syms -W "${OUT}" | grep -oE '@GLIBC_[^[:space:]()]+' | sort -u | grep -vE '^@GLIBC_2\.(2\.5|3(\.[234])?|4|5|6|7|8|9|1[0-7])$' || true)"
if [ -n "${BAD_SYMVERS}" ]; then
    echo "ERROR: Disallowed >GLIBC_2.17 symbol versions found:"
    echo "${BAD_SYMVERS}"
    exit 1
fi

LC_ALL=C readelf -V "${OUT}" | grep -E 'Version needs|File:|Name:'
echo "SUCCESS: Built portable native ${OUT} ($(wc -c < "${OUT}") bytes)"
