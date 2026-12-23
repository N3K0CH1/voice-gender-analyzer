#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"
mkdir -p "$(dirname "${OUT}")"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"
if [ -d "/home/linuxbrew/.linuxbrew/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="/home/linuxbrew/.linuxbrew/lib/pkgconfig:/home/linuxbrew/.linuxbrew/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

echo "=== Building Linux x86_64 Rust + Slint Desktop Studio ==="
(
    cd "${ROOT_DIR}"
    cargo build --release -p vga-desktop
)

cp "${ROOT_DIR}/target/release/voice-gender-analyzer" "${OUT}"
chmod 755 "${OUT}"

echo "=== Linux ELF Portability Audit ==="
if command -v file >/dev/null 2>&1; then
    file "${OUT}"
fi
LC_ALL=C readelf -d "${OUT}" | grep -E 'NEEDED|RPATH|RUNPATH'

if LC_ALL=C readelf -d "${OUT}" | grep -E 'RPATH|RUNPATH' >/dev/null 2>&1; then
    echo "ERROR: Unexpected RPATH/RUNPATH embedded in Linux release binary!" >&2
    exit 1
fi

if LC_ALL=C readelf -d "${OUT}" | grep NEEDED | grep -qvE '\[(libfontconfig\.so\.1|libasound\.so\.2|libgcc_s\.so\.1|libm\.so\.6|libc\.so\.6|libdl\.so\.2|libpthread\.so\.0|ld-linux-x86-64\.so\.2)\]'; then
    echo "ERROR: Unexpected DT_NEEDED library detected!" >&2
    exit 1
fi

echo "SUCCESS: Built portable native ${OUT} ($(du -h "${OUT}" | cut -f1))"
