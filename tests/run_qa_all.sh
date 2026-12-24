#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"
if [ -d "/home/linuxbrew/.linuxbrew/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="/home/linuxbrew/.linuxbrew/lib/pkgconfig:/home/linuxbrew/.linuxbrew/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

CORE_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --core-only) CORE_ONLY=1 ;;
        *) echo "Unknown option: $arg" >&2; exit 1 ;;
    esac
done

EXPECTED_RAW="$(awk -F'"' '/^version =/{print $2; exit}' "$ROOT_DIR/Cargo.toml")"
EXPECTED_VER="v${EXPECTED_RAW}"

echo "==================================================================="
echo " [Phase 1/4] Rust Workspace Clippy (-D warnings) & Fast Parallel Tests"
echo "==================================================================="
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

if [ "$CORE_ONLY" -eq 1 ]; then
    echo ""
    echo "==================================================================="
    echo " RUST WORKSPACE SUITE PASSED (--core-only, ${EXPECTED_VER})"
    echo "==================================================================="
    exit 0
fi

# Ensure all 5 release artifacts exist AND match the current Cargo.toml version before parallel binary QA
LIN_BIN="$ROOT_DIR/VoiceGenderAnalyzer-linux-x86_64"
if [ ! -x "$LIN_BIN" ] || ! "$LIN_BIN" --version 2>/dev/null | grep -Fq "$EXPECTED_VER"; then
    make linux
fi

WIN_BIN="$ROOT_DIR/VoiceGenderAnalyzer-windows-x86_64.exe"
if [ ! -f "$WIN_BIN" ] || ! python3 -c "import sys; d=open(sys.argv[1],'rb').read(); sys.exit(0 if (sys.argv[2]+'.0').encode('utf-16le') in d else 1)" "$WIN_BIN" "$EXPECTED_RAW"; then
    make windows
fi

NEED_ANDROID=0
for APK_F in \
    "$ROOT_DIR/VoiceGenderAnalyzer-android-arm64-v8a.apk" \
    "$ROOT_DIR/VoiceGenderAnalyzer-android-x86_64.apk" \
    "$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk"; do
    if [ ! -f "$APK_F" ] || ! python3 -c "import sys; d=open(sys.argv[1],'rb').read(); sys.exit(0 if sys.argv[2].encode() in d else 1)" "$APK_F" "$EXPECTED_VER"; then
        NEED_ANDROID=1
        break
    fi
done
if [ "$NEED_ANDROID" -eq 1 ]; then
    make android
fi

echo ""
echo "==================================================================="
echo " [Phases 2-4/4] Parallel Pure-Rust QA (Linux + Windows + 3 Android APKs)"
echo "==================================================================="
cargo run --quiet --release -p vga-qa -- "$ROOT_DIR"

echo ""
echo "==================================================================="
echo " ALL 4 UNIFIED QA PHASES PASSED SUCCESSFULLY (${EXPECTED_VER})"
echo "==================================================================="
