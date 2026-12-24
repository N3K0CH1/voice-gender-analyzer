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

echo "==================================================================="
echo " [Phase 1/4] Rust Workspace Clippy (-D warnings) & Fast Parallel Tests"
echo "==================================================================="
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

if [ "$CORE_ONLY" -eq 1 ]; then
    echo ""
    echo "==================================================================="
    echo " RUST WORKSPACE SUITE PASSED (--core-only, v2.1.1)"
    echo "==================================================================="
    exit 0
fi

# Ensure all 5 release artifacts exist before launching parallel binary QA
[ -x "$ROOT_DIR/VoiceGenderAnalyzer-linux-x86_64" ] || make linux
[ -f "$ROOT_DIR/VoiceGenderAnalyzer-windows-x86_64.exe" ] || make windows
if [ ! -f "$ROOT_DIR/VoiceGenderAnalyzer-android-arm64-v8a.apk" ] \
    || [ ! -f "$ROOT_DIR/VoiceGenderAnalyzer-android-x86_64.apk" ] \
    || [ ! -f "$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk" ]; then
    make android
fi

echo ""
echo "==================================================================="
echo " [Phases 2-4/4] Parallel Pure-Rust QA (Linux + Windows + 3 Android APKs)"
echo "==================================================================="
cargo run --quiet --release -p vga-qa -- "$ROOT_DIR"

echo ""
echo "==================================================================="
echo " ALL 4 UNIFIED QA PHASES PASSED SUCCESSFULLY (v2.1.1)"
echo "==================================================================="
