#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

# Prevent inherited output-path overrides from diverting `make` outputs away from `vga-qa`
unset VGA_LINUX_OUT VGA_WIN_OUT VGA_ANDROID_OUT VGA_ANDROID_ARM64_OUT VGA_ANDROID_X86_64_OUT

export PATH="$HOME/.cargo/bin:/home/linuxbrew/.linuxbrew/bin:$PATH"
if ! pkg-config --exists fontconfig 2>/dev/null && [ -d "/home/linuxbrew/.linuxbrew/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="/home/linuxbrew/.linuxbrew/lib/pkgconfig:/home/linuxbrew/.linuxbrew/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

CORE_ONLY=0
SKIP_BUILD=0
for arg in "$@"; do
    case "$arg" in
        --core-only) CORE_ONLY=1 ;;
        --skip-build) SKIP_BUILD=1 ;;
        *) echo "Unknown option: $arg" >&2; exit 1 ;;
    esac
done

EXPECTED_RAW="$(awk -F'"' '/^version =/{print $2; exit}' "$ROOT_DIR/Cargo.toml")"
EXPECTED_BASE="${EXPECTED_RAW%%-*}"
EXPECTED_VER="v${EXPECTED_RAW}"
EXPECTED_VER_RE="${EXPECTED_VER//./\\.}"

echo "==================================================================="
echo " [Phase 1/4] i18n Codegen, Clippy (-D warnings) & Feature-Matrix Tests"
echo "==================================================================="
python3 scripts/gen_i18n.py --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p vga-tokens --no-default-features
cargo test -p vga-core --no-default-features
cargo test -p vga-core --no-default-features --features png-export
cargo test -p vga-charts --no-default-features
cargo test -p vga-app --no-default-features
cargo test -p vga-app --no-default-features --features desktop-audio
cargo test -p vga-icon --features png

if [ "$CORE_ONLY" -eq 1 ]; then
    echo ""
    echo "==================================================================="
    echo " RUST WORKSPACE SUITE PASSED (--core-only, ${EXPECTED_VER})"
    echo "==================================================================="
    exit 0
fi

# Detect if any workspace source/UI/Java/manifest/Cargo file is newer than a built artifact
artifact_stale() {
    local artifact="$1"
    [ ! -f "$artifact" ] && return 0
    local newer
    newer="$(find "$ROOT_DIR/crates" "$ROOT_DIR/assets" "$ROOT_DIR/android/java" "$ROOT_DIR/android/res" \
        "$ROOT_DIR/android/AndroidManifest.xml" "$ROOT_DIR/scripts" "$ROOT_DIR/Makefile" \
        "$ROOT_DIR/.cargo/config.toml" "$ROOT_DIR/rust-toolchain.toml" \
        "$ROOT_DIR/Cargo.toml" "$ROOT_DIR/Cargo.lock" "$ROOT_DIR/LICENSE" "$ROOT_DIR/NOTICE" \
        -path "$ROOT_DIR/crates/vga-qa" -prune -o \
        -type f -newer "$artifact" -print -quit)"
    [ -n "$newer" ]
}

if [ "$SKIP_BUILD" -eq 0 ]; then
    LIN_BIN="$ROOT_DIR/VoiceGenderAnalyzer-linux-x86_64"
    if [ ! -x "$LIN_BIN" ] || artifact_stale "$LIN_BIN" || ! "$LIN_BIN" --version 2>/dev/null | grep -Eq "(^|[[:space:]])${EXPECTED_VER_RE}($|[[:space:]])"; then
        make linux
    fi

    WIN_BIN="$ROOT_DIR/VoiceGenderAnalyzer-windows-x86_64.exe"
    if [ ! -f "$WIN_BIN" ] || artifact_stale "$WIN_BIN" || ! python3 -c "import sys; d=open(sys.argv[1],'rb').read(); sys.exit(0 if (sys.argv[2]+'.0').encode('utf-16le') in d else 1)" "$WIN_BIN" "$EXPECTED_BASE"; then
        make windows
    fi

    NEED_ANDROID=0
    for APK_F in \
        "$ROOT_DIR/VoiceGenderAnalyzer-android-arm64-v8a.apk" \
        "$ROOT_DIR/VoiceGenderAnalyzer-android-x86_64.apk" \
        "$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk"; do
        if [ ! -f "$APK_F" ] || artifact_stale "$APK_F" || ! python3 -c "import sys; d=open(sys.argv[1],'rb').read(); sys.exit(0 if sys.argv[2].encode() in d else 1)" "$APK_F" "$EXPECTED_VER"; then
            NEED_ANDROID=1
            break
        fi
    done
    if [ "$NEED_ANDROID" -eq 1 ]; then
        make android
    fi
fi

echo ""
echo "==================================================================="
echo " [Phases 2-4/4] Parallel Pure-Rust QA (Linux + Windows + 3 Android APKs)"
echo "==================================================================="
cargo run --quiet --profile qa -p vga-qa -- "$ROOT_DIR"

echo ""
echo "==================================================================="
echo " ALL 4 UNIFIED QA PHASES PASSED SUCCESSFULLY (${EXPECTED_VER})"
echo "==================================================================="
