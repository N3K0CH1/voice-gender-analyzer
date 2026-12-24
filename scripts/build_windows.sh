#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_WIN_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-windows-x86_64.exe}"
mkdir -p "$(dirname "${OUT}")"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"

echo "=== Cross-Compiling Windows x86_64 Rust + Slint Desktop Studio (MinGW-w64) ==="
(
    cd "${ROOT_DIR}"
    cargo build --release --target x86_64-pc-windows-gnu -p vga-desktop
)

cp "${ROOT_DIR}/target/x86_64-pc-windows-gnu/release/voice-gender-analyzer.exe" "${OUT}"

echo "=== Windows PE32+ Zero-MinGW-DLL Audit ==="
OBJDUMP="x86_64-w64-mingw32-objdump"
if ! command -v "$OBJDUMP" >/dev/null 2>&1; then
    OBJDUMP="objdump"
fi
if ! command -v "$OBJDUMP" >/dev/null 2>&1; then
    echo "ERROR: Neither x86_64-w64-mingw32-objdump nor objdump found in PATH!" >&2
    exit 1
fi
DLLS="$(LC_ALL=C "$OBJDUMP" -p "${OUT}" | awk '/DLL Name:/{print $3}' | sort -u)"
echo "$DLLS"
if [ -z "$DLLS" ] || ! echo "$DLLS" | grep -iq '^KERNEL32\.dll$'; then
    echo "ERROR: Failed to parse Windows PE32+ import table (empty or missing KERNEL32.dll)!" >&2
    exit 1
fi
if echo "$DLLS" | grep -iE '(libgcc|libstdc\+\+|libwinpthread|mingw)' >/dev/null 2>&1; then
    echo "ERROR: Windows binary dynamically links a MinGW runtime DLL!" >&2
    exit 1
fi

echo "SUCCESS: Built standalone Windows ${OUT} ($(du -h "${OUT}" | cut -f1))"
