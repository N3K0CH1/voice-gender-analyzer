#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"
mkdir -p "$(dirname "${OUT}")"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"
if [ -d "/home/linuxbrew/.linuxbrew/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="/home/linuxbrew/.linuxbrew/lib/pkgconfig:/home/linuxbrew/.linuxbrew/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

# Pin Linux x86_64 glibc symbol versions to <= GLIBC 2.28 via zig cc wrapper
# so the release binary runs on Ubuntu 20.04+, Debian 10+, Fedora 32+, RHEL/Rocky 8+, SteamOS, etc.
ZIG_WRAPPER=""
if command -v zig >/dev/null 2>&1; then
    ZIG_WRAPPER="$(mktemp /tmp/vga_zig_cc_XXXXXX.sh)"
    trap 'rm -f "${ZIG_WRAPPER}"' EXIT
    cat > "${ZIG_WRAPPER}" <<'EOF'
#!/usr/bin/env bash
exec zig cc -target x86_64-linux-gnu.2.28 "$@"
EOF
    chmod 755 "${ZIG_WRAPPER}"
    export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="${ZIG_WRAPPER}"
    export CC_x86_64_unknown_linux_gnu="${ZIG_WRAPPER}"
    echo "=== Building Linux x86_64 Rust + Slint Desktop Studio (GLIBC <= 2.28 via zig cc) ==="
else
    echo "WARNING: zig not found in PATH; linking against host glibc." >&2
    echo "=== Building Linux x86_64 Rust + Slint Desktop Studio ==="
fi

(
    cd "${ROOT_DIR}"
    cargo build --release --target x86_64-unknown-linux-gnu -p vga-desktop
)

cp "${ROOT_DIR}/target/x86_64-unknown-linux-gnu/release/voice-gender-analyzer" "${OUT}"
chmod 755 "${OUT}"

echo "=== Linux ELF Portability & GLIBC <= 2.28 Audit ==="
if command -v file >/dev/null 2>&1; then
    file "${OUT}"
fi
LC_ALL=C readelf -d "${OUT}" | grep -E 'NEEDED|RPATH|RUNPATH' || true

if LC_ALL=C readelf -d "${OUT}" | grep -E 'RPATH|RUNPATH' >/dev/null 2>&1; then
    echo "ERROR: Unexpected RPATH/RUNPATH embedded in Linux release binary!" >&2
    exit 1
fi

if LC_ALL=C readelf -d "${OUT}" | grep NEEDED | grep -q 'libasound\.so\.2'; then
    echo "ERROR: libasound.so.2 must NOT be in DT_NEEDED (Linux audio uses dlopen PulseAudio/ALSA)!" >&2
    exit 1
fi

if LC_ALL=C readelf -d "${OUT}" | grep NEEDED | grep -qvE '\[(libfontconfig\.so\.1|libgcc_s\.so\.1|libm\.so\.6|libc\.so\.6|libdl\.so\.2|libpthread\.so\.0|ld-linux-x86-64\.so\.2)\]'; then
    echo "ERROR: Unexpected DT_NEEDED library detected!" >&2
    exit 1
fi

# Strict GLIBC <= 2.28 symbol version ceiling check
BAD_SYMVERS="$(LC_ALL=C readelf -V "${OUT}" | grep -oE 'GLIBC_[0-9]+\.[0-9]+(\.[0-9]+)?' | sort -u | awk -F'[_.]' '{
    maj=$2+0; min=$3+0;
    if (maj > 2 || (maj == 2 && min > 28)) print $0
}')"
if [ -n "${BAD_SYMVERS}" ]; then
    echo "ERROR: Linux binary requires GLIBC newer than 2.28:" >&2
    echo "${BAD_SYMVERS}" >&2
    exit 1
fi
MAX_GLIBC="$(LC_ALL=C readelf -V "${OUT}" | grep -oE 'GLIBC_[0-9]+\.[0-9]+(\.[0-9]+)?' | sort -Vu | tail -n 1)"
echo "Max required GLIBC version: ${MAX_GLIBC:-none} (PASS <= GLIBC_2.28)"
echo "SUCCESS: Built portable native ${OUT} ($(du -h "${OUT}" | cut -f1))"
