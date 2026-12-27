#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"
mkdir -p "$(dirname "${OUT}")"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"
if ! pkg-config --exists fontconfig 2>/dev/null && [ -d "/home/linuxbrew/.linuxbrew/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="/home/linuxbrew/.linuxbrew/lib/pkgconfig:/home/linuxbrew/.linuxbrew/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

# Pin Linux x86_64 glibc symbol versions to <= GLIBC 2.28 via a deterministic zig cc wrapper
# path inside target/ (avoids busting Cargo's linker & C-crate fingerprints on every rebuild).
if command -v zig >/dev/null 2>&1; then
    mkdir -p "${ROOT_DIR}/target"
    ZIG_WRAPPER="${ROOT_DIR}/target/.vga-zig-cc.sh"
    WRAPPER_CONTENT=$'#!/usr/bin/env bash\nexec zig cc -target x86_64-linux-gnu.2.28 "$@"\n'
    if [ ! -f "${ZIG_WRAPPER}" ] || ! printf '%s' "${WRAPPER_CONTENT}" | cmp -s - "${ZIG_WRAPPER}"; then
        printf '%s' "${WRAPPER_CONTENT}" > "${ZIG_WRAPPER}"
    fi
    chmod 755 "${ZIG_WRAPPER}"
    export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="${ZIG_WRAPPER}"
    export CC_x86_64_unknown_linux_gnu="${ZIG_WRAPPER}"
    echo "=== Building Linux x86_64 Rust + Slint Desktop Studio (GLIBC <= 2.28 via zig cc) ==="
else
    echo "WARNING: zig not found in PATH; linking against host glibc." >&2
    echo "=== Building Linux x86_64 Rust + Slint Desktop Studio ==="
fi

ROOT_REAL="$(cd "${ROOT_DIR}" && pwd -P)"
HOME_REAL="$(cd "${HOME}" && pwd -P)"
# Note: rustc applies --remap-path-prefix in reverse (last-match-wins) order, so broad prefixes
# ($HOME, $CARGO_HOME) MUST precede the specific workspace prefix ($ROOT_DIR -> /vga).
REMAP_FLAGS="--remap-path-prefix=${HOME}=/home/builder --remap-path-prefix=${HOME_REAL}=/home/builder"
if [ -n "${CARGO_HOME:-}" ]; then
    CARGO_HOME_REAL="$(cd "${CARGO_HOME}" 2>/dev/null && pwd -P || printf '%s' "${CARGO_HOME}")"
    REMAP_FLAGS="${REMAP_FLAGS} --remap-path-prefix=${CARGO_HOME}=/home/builder/.cargo --remap-path-prefix=${CARGO_HOME_REAL}=/home/builder/.cargo"
fi
REMAP_FLAGS="${REMAP_FLAGS} --remap-path-prefix=${ROOT_DIR}=/vga --remap-path-prefix=${ROOT_REAL}=/vga"
LINK_OPT_FLAGS="-C link-arg=-Wl,--build-id=none"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS:+${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS} }${LINK_OPT_FLAGS} ${REMAP_FLAGS}"

(
    cd "${ROOT_DIR}"
    cargo build --release --target x86_64-unknown-linux-gnu -p vga-desktop
)

TMP_OUT="${OUT}.tmp.$$"
trap 'rm -f "${TMP_OUT}"' EXIT
cp "${ROOT_DIR}/target/x86_64-unknown-linux-gnu/release/voice-gender-analyzer" "${TMP_OUT}"
chmod 755 "${TMP_OUT}"

echo "=== Linux ELF Portability & GLIBC <= 2.28 Audit ==="
if command -v file >/dev/null 2>&1; then
    file "${TMP_OUT}"
fi
DYN_OUT="$(LC_ALL=C readelf -d "${TMP_OUT}")"
NEEDED_OUT="$(printf '%s\n' "${DYN_OUT}" | grep '(NEEDED)' || true)"
printf '%s\n' "${DYN_OUT}" | grep -E 'NEEDED|RPATH|RUNPATH' || true

if [ -z "${NEEDED_OUT}" ] || ! grep -Fq '[libc.so.6]' <<< "${NEEDED_OUT}"; then
    echo "ERROR: Failed to parse DT_NEEDED table (empty or missing libc.so.6)!" >&2
    exit 1
fi

if grep -qE 'RPATH|RUNPATH' <<< "${DYN_OUT}"; then
    echo "ERROR: Unexpected RPATH/RUNPATH embedded in Linux release binary!" >&2
    exit 1
fi

if grep -q 'libasound\.so\.2' <<< "${NEEDED_OUT}"; then
    echo "ERROR: libasound.so.2 must NOT be in DT_NEEDED (Linux audio uses dlopen PulseAudio/ALSA)!" >&2
    exit 1
fi

if grep -qvE '\[(libfontconfig\.so\.1|libgcc_s\.so\.1|libm\.so\.6|libc\.so\.6|libdl\.so\.2|libpthread\.so\.0|ld-linux-x86-64\.so\.2)\]' <<< "${NEEDED_OUT}"; then
    echo "ERROR: Unexpected DT_NEEDED library detected!" >&2
    exit 1
fi

# Strict GLIBC <= 2.28.0 symbol version ceiling check (and reject GLIBC_PRIVATE / GLIBC_ABI_*)
VERS_OUT="$(LC_ALL=C readelf -V "${TMP_OUT}")"
if grep -qE 'GLIBC_(PRIVATE|ABI_)' <<< "${VERS_OUT}"; then
    echo "ERROR: Linux binary references non-portable GLIBC_PRIVATE or GLIBC_ABI_* symbols!" >&2
    exit 1
fi
GLIBC_VERS="$(printf '%s\n' "${VERS_OUT}" | grep -oE 'GLIBC_[0-9]+\.[0-9]+(\.[0-9]+)?' | sort -u || true)"
if [ -z "${GLIBC_VERS}" ]; then
    echo "ERROR: Could not parse any GLIBC symbol versions from Linux binary!" >&2
    exit 1
fi
BAD_SYMVERS="$(printf '%s\n' "${GLIBC_VERS}" | awk -F'[_.]' '{
    maj=$2+0; min=$3+0; pat=(NF>=4 ? $4+0 : 0);
    if (maj > 2 || (maj == 2 && min > 28) || (maj == 2 && min == 28 && pat > 0)) print $0
}')"
if [ -n "${BAD_SYMVERS}" ]; then
    echo "ERROR: Linux binary requires GLIBC newer than 2.28.0:" >&2
    echo "${BAD_SYMVERS}" >&2
    exit 1
fi
MAX_GLIBC="$(printf '%s\n' "${GLIBC_VERS}" | sort -V | tail -n 1)"
mv -f "${TMP_OUT}" "${OUT}"
echo "Max required GLIBC version: ${MAX_GLIBC} (PASS <= GLIBC_2.28)"
echo "SUCCESS: Built portable native ${OUT} ($(du -h "${OUT}" | cut -f1))"
