#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_WIN_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-windows-x86_64.exe}"
mkdir -p "$(dirname "${OUT}")"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"

# Preserve MinGW static-link flags even when caller pre-sets RUSTFLAGS, while remapping builder paths
ROOT_REAL="$(cd "${ROOT_DIR}" && pwd -P)"
HOME_REAL="$(cd "${HOME}" && pwd -P)"
STATIC_FLAGS="-C link-arg=-static-libgcc -C link-arg=-static-libstdc++ -C link-arg=-Wl,-Bstatic -C link-arg=-lwinpthread -C link-arg=-Wl,-Bdynamic"
# Note: rustc applies --remap-path-prefix in reverse (last-match-wins) order, so broad prefixes
# ($HOME, $CARGO_HOME) MUST precede the specific workspace prefix ($ROOT_DIR -> /vga).
REMAP_FLAGS="--remap-path-prefix=${HOME}=/home/builder --remap-path-prefix=${HOME_REAL}=/home/builder"
if [ -n "${CARGO_HOME:-}" ]; then
    CARGO_HOME_REAL="$(cd "${CARGO_HOME}" 2>/dev/null && pwd -P || printf '%s' "${CARGO_HOME}")"
    REMAP_FLAGS="${REMAP_FLAGS} --remap-path-prefix=${CARGO_HOME}=/home/builder/.cargo --remap-path-prefix=${CARGO_HOME_REAL}=/home/builder/.cargo"
fi
REMAP_FLAGS="${REMAP_FLAGS} --remap-path-prefix=${ROOT_DIR}=/vga --remap-path-prefix=${ROOT_REAL}=/vga"
USER_FLAGS="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS:-}"
if [[ "${USER_FLAGS}" != *"-lwinpthread"* ]]; then
    USER_FLAGS="${STATIC_FLAGS}${USER_FLAGS:+ ${USER_FLAGS}}"
fi
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="${USER_FLAGS} ${REMAP_FLAGS}"

echo "=== Cross-Compiling Windows x86_64 Rust + Slint Desktop Studio (MinGW-w64) ==="
(
    cd "${ROOT_DIR}"
    cargo build --release --target x86_64-pc-windows-gnu -p vga-desktop
)

TMP_OUT="${OUT}.tmp.$$"
trap 'rm -f "${TMP_OUT}"' EXIT
cp "${ROOT_DIR}/target/x86_64-pc-windows-gnu/release/voice-gender-analyzer.exe" "${TMP_OUT}"

echo "=== Windows PE32+ Zero-MinGW-DLL Audit ==="
OBJDUMP="x86_64-w64-mingw32-objdump"
if ! command -v "$OBJDUMP" >/dev/null 2>&1; then
    OBJDUMP="objdump"
fi
if ! command -v "$OBJDUMP" >/dev/null 2>&1; then
    echo "ERROR: Neither x86_64-w64-mingw32-objdump nor objdump found in PATH!" >&2
    exit 1
fi
DLLS="$(LC_ALL=C "$OBJDUMP" -p "${TMP_OUT}" | awk '/DLL Name:/{print $3}' | sort -u)"
echo "$DLLS"
if [ -z "$DLLS" ] || ! grep -iq '^KERNEL32\.dll$' <<< "$DLLS"; then
    echo "ERROR: Failed to parse Windows PE32+ import table (empty or missing KERNEL32.dll)!" >&2
    exit 1
fi
if grep -iqE '(libgcc|libstdc\+\+|libwinpthread|mingw)' <<< "$DLLS"; then
    echo "ERROR: Windows binary dynamically links a MinGW runtime DLL!" >&2
    exit 1
fi

mv -f "${TMP_OUT}" "${OUT}"
echo "SUCCESS: Built standalone Windows ${OUT} ($(du -h "${OUT}" | cut -f1))"
