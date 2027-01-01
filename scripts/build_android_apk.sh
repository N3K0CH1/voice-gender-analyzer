#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
AND_DIR="$ROOT_DIR/android"
TOOLCHAIN_ROOT="${VGA_ANDROID_TOOLCHAIN:-$HOME/.local/vga-android-toolchain}"

# Single source of truth for versionName & monotonic versionCode (maj*10000 + min*100 + pat)
CARGO_VER="$(awk -F'"' '/^version =/{print $2; exit}' "$ROOT_DIR/Cargo.toml")"
BASE_VER="${CARGO_VER%%[-+]*}"
IFS='.' read -r VER_MAJ VER_MIN VER_PAT <<< "$BASE_VER"
VER_CODE="$(( 10#$VER_MAJ * 10000 + 10#$VER_MIN * 100 + 10#${VER_PAT:-0} ))"

# Auto-detect JDK 17+: prefer local user-space toolchain, fall back to system JAVA_HOME / PATH (e.g. GitHub Actions)
JDK_DIR=""
if [ -x "$TOOLCHAIN_ROOT/jdk-17/bin/javac" ]; then
    JDK_DIR="$TOOLCHAIN_ROOT/jdk-17"
elif [ -n "${JAVA_HOME:-}" ] && [ -x "$JAVA_HOME/bin/javac" ]; then
    JDK_DIR="$JAVA_HOME"
elif command -v javac >/dev/null 2>&1; then
    CAND_JDK="$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")"
    if [ -x "$CAND_JDK/bin/javac" ] && [ -x "$CAND_JDK/bin/keytool" ]; then
        JDK_DIR="$CAND_JDK"
    fi
fi

# Auto-detect Android SDK: prefer local user-space toolchain, fall back to ANDROID_HOME / ANDROID_SDK_ROOT
SDK_DIR=""
if [ -d "$TOOLCHAIN_ROOT/sdk/build-tools" ]; then
    SDK_DIR="$TOOLCHAIN_ROOT/sdk"
elif [ -n "${ANDROID_HOME:-}" ] && [ -d "$ANDROID_HOME/build-tools" ]; then
    SDK_DIR="$ANDROID_HOME"
elif [ -n "${ANDROID_SDK_ROOT:-}" ] && [ -d "$ANDROID_SDK_ROOT/build-tools" ]; then
    SDK_DIR="$ANDROID_SDK_ROOT"
fi

if [ -z "$JDK_DIR" ] || [ -z "$SDK_DIR" ]; then
    echo "Android toolchain not found at $TOOLCHAIN_ROOT (nor via JAVA_HOME/ANDROID_HOME). Run bash scripts/setup_android_toolchain.sh first." >&2
    exit 1
fi

export JAVA_HOME="$JDK_DIR"
export ANDROID_HOME="$SDK_DIR"
export ANDROID_SDK_ROOT="$SDK_DIR"
export PATH="$HOME/.cargo/bin:$JAVA_HOME/bin:$PATH"

BT_DIR=""
if [ -x "$SDK_DIR/build-tools/35.0.0/aapt2" ]; then
    BT_DIR="$SDK_DIR/build-tools/35.0.0"
else
    BT_DIR="$(find "$SDK_DIR/build-tools" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1)"
fi
ANDROID_JAR="$SDK_DIR/platforms/android-35/android.jar"
if [ -z "$BT_DIR" ] || [ ! -x "$BT_DIR/aapt2" ] || [ ! -f "$ANDROID_JAR" ]; then
    echo "Android SDK build-tools (aapt2/d8/zipalign/apksigner) or android-35 platform missing under $SDK_DIR." >&2
    exit 1
fi
AAPT2="$BT_DIR/aapt2"
D8="$BT_DIR/d8"
ZIPALIGN="$BT_DIR/zipalign"
APKSIGNER="$BT_DIR/apksigner"
KEYTOOL="$JDK_DIR/bin/keytool"

NDK_DIR=""
if [ -n "${VGA_ANDROID_NDK_ROOT:-}" ] && [ -x "$VGA_ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
    NDK_DIR="$VGA_ANDROID_NDK_ROOT"
fi
if [ -z "$NDK_DIR" ] && [ -d "$SDK_DIR/ndk" ]; then
    # Prefer NDK r30 (matches prebuilt skia-bindings 0.157 libc++ ABI), then fall back to highest installed NDK
    while IFS= read -r CAND_NDK; do
        if [ -x "$CAND_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
            NDK_DIR="$CAND_NDK"
            break
        fi
    done < <(find "$SDK_DIR/ndk" -mindepth 1 -maxdepth 1 -type d -name '30.*' | sort -Vr)
    if [ -z "$NDK_DIR" ]; then
        while IFS= read -r CAND_NDK; do
            if [ -x "$CAND_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
                NDK_DIR="$CAND_NDK"
                break
            fi
        done < <(find "$SDK_DIR/ndk" -mindepth 1 -maxdepth 1 -type d | sort -Vr)
    fi
fi
if [ -z "$NDK_DIR" ] && [ -f "$TOOLCHAIN_ROOT/ndk_path.txt" ]; then
    CAND_NDK="$(cat "$TOOLCHAIN_ROOT/ndk_path.txt")"
    if [ -x "$CAND_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
        NDK_DIR="$CAND_NDK"
    fi
fi
for CAND_NDK in "${ANDROID_NDK_ROOT:-}" "${ANDROID_NDK_HOME:-}" "${ANDROID_NDK_LATEST_HOME:-}"; do
    if [ -z "$NDK_DIR" ] && [ -n "$CAND_NDK" ] && [ -x "$CAND_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
        NDK_DIR="$CAND_NDK"
    fi
done
LLVM_BIN="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [ -z "$NDK_DIR" ] || [ ! -x "$LLVM_BIN/aarch64-linux-android24-clang" ]; then
    echo "Android NDK not found under $SDK_DIR/ndk. Run bash scripts/setup_android_toolchain.sh first." >&2
    exit 1
fi
export ANDROID_NDK="$NDK_DIR"
export ANDROID_NDK_ROOT="$NDK_DIR"
STRIP_BIN="$LLVM_BIN/llvm-strip"

echo "=== Using Android Slint Toolchain ==="
echo "Rust: $(rustc --version)"
echo "Ver:  $CARGO_VER (versionCode=$VER_CODE)"
echo "JDK:  $JDK_DIR"
echo "SDK:  $SDK_DIR (android-35 / build-tools $(basename "$BT_DIR"))"
echo "NDK:  $NDK_DIR"

# 1. Regenerate unified Rust icons if any mipmap density is missing, stale vs vga-icon source, or requested
NEED_ICON_REGEN=0
if [ "${REGEN_ANDROID_ICONS:-0}" = "1" ]; then
    NEED_ICON_REGEN=1
else
    for DENSITY in mdpi hdpi xhdpi xxhdpi xxxhdpi; do
        ICON_F="$AND_DIR/res/mipmap-${DENSITY}/ic_launcher.png"
        if [ ! -f "$ICON_F" ] \
            || [ "$ROOT_DIR/crates/vga-icon/src/lib.rs" -nt "$ICON_F" ] \
            || [ "$ROOT_DIR/crates/vga-icon/src/bin/gen_android_icons.rs" -nt "$ICON_F" ]; then
            NEED_ICON_REGEN=1
            break
        fi
    done
fi
if [ "$NEED_ICON_REGEN" = "1" ]; then
    (
        cd "$ROOT_DIR"
        cargo run --quiet --profile qa -p vga-icon --features png --bin vga-gen-android-icons -- "$AND_DIR/res"
    )
fi

BUILD_DIR="$AND_DIR/build"
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/gen" "$BUILD_DIR/classes" "$BUILD_DIR/dex" \
         "$BUILD_DIR/so/arm64-v8a" "$BUILD_DIR/so/x86_64"

# 2. Cross-compile Rust + Slint libvga_native.so (arm64-v8a & x86_64) with 16KB ELF alignment + APS2 reloc packing
echo "=== Building Rust + Slint libvga_native.so (arm64-v8a, x86_64) ==="
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LLVM_BIN/aarch64-linux-android24-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$LLVM_BIN/x86_64-linux-android24-clang"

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
# Enforce -Wl,--no-undefined so any NDK / prebuilt Skia libc++ ABI mismatch fails immediately at link time
ANDROID_COMMON_RUSTFLAGS="-C link-arg=-Wl,--no-undefined -C link-arg=-Wl,--icf=safe -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--pack-dyn-relocs=android -C link-arg=-Wl,--build-id=none ${REMAP_FLAGS}"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS:+${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS} }${ANDROID_COMMON_RUSTFLAGS}"
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS:+${CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS} }${ANDROID_COMMON_RUSTFLAGS}"

export CC_aarch64_linux_android="$LLVM_BIN/aarch64-linux-android24-clang"
export CC_x86_64_linux_android="$LLVM_BIN/x86_64-linux-android24-clang"
export CXX_aarch64_linux_android="$LLVM_BIN/aarch64-linux-android24-clang++"
export CXX_x86_64_linux_android="$LLVM_BIN/x86_64-linux-android24-clang++"
export AR_aarch64_linux_android="$LLVM_BIN/llvm-ar"
export AR_x86_64_linux_android="$LLVM_BIN/llvm-ar"

(
    cd "$ROOT_DIR"
    cargo build --profile release-android -p vga-android --target aarch64-linux-android
    cargo build --profile release-android -p vga-android --target x86_64-linux-android
)

cp "$ROOT_DIR/target/aarch64-linux-android/release-android/libvga_native.so" "$BUILD_DIR/so/arm64-v8a/libvga_native.so"
cp "$ROOT_DIR/target/x86_64-linux-android/release-android/libvga_native.so" "$BUILD_DIR/so/x86_64/libvga_native.so"

# Copy libc++_shared.so if dynamically linked by skia-safe
for ABI_PAIR in "arm64-v8a:aarch64-linux-android" "x86_64:x86_64-linux-android"; do
    ABI="${ABI_PAIR%%:*}"
    TRIPLE="${ABI_PAIR##*:}"
    "$STRIP_BIN" --strip-unneeded "$BUILD_DIR/so/$ABI/libvga_native.so"
    DYN_OUT="$(LC_ALL=C "$LLVM_BIN/llvm-readelf" -d "$BUILD_DIR/so/$ABI/libvga_native.so")"
    if grep -q 'libc++_shared\.so' <<< "$DYN_OUT"; then
        CPP_SO="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/lib/$TRIPLE/libc++_shared.so"
        if [ ! -f "$CPP_SO" ]; then
            echo "ERROR: $ABI libvga_native.so links libc++_shared.so, but $CPP_SO is missing!" >&2
            exit 1
        fi
        cp "$CPP_SO" "$BUILD_DIR/so/$ABI/libc++_shared.so"
        "$STRIP_BIN" --strip-unneeded "$BUILD_DIR/so/$ABI/libc++_shared.so"
    fi
done

# 3. Compile & Link Android Resources via aapt2 (single-source versionCode/versionName from Cargo.toml)
echo "=== Linking Resources (aapt2) ==="
"$AAPT2" compile --dir "$AND_DIR/res" -o "$BUILD_DIR/res.zip"
"$AAPT2" link \
    -o "$BUILD_DIR/base_res.apk" \
    -I "$ANDROID_JAR" \
    --manifest "$AND_DIR/AndroidManifest.xml" \
    --version-code "$VER_CODE" \
    --version-name "$CARGO_VER" \
    --java "$BUILD_DIR/gen" \
    "$BUILD_DIR/res.zip" \
    --auto-add-overlay \
    -0 arsc

# 4. Compile thin Java NativeActivity shim -> classes -> classes.dex
echo "=== Compiling Thin Java Shim & D8 Dexing ==="
mapfile -d '' JAVA_SRCS < <(find "$AND_DIR/java" "$BUILD_DIR/gen" -name "*.java" -print0 | sort -z)
javac -encoding UTF-8 -source 1.8 -target 1.8 -Xlint:all,-serial,-options -Werror \
    -bootclasspath "$ANDROID_JAR" -classpath "$ANDROID_JAR" \
    -proc:none -d "$BUILD_DIR/classes" "${JAVA_SRCS[@]}"

mapfile -d '' CLASS_FILES < <(find "$BUILD_DIR/classes" -name "*.class" -print0 | sort -z)
"$D8" --release --min-api 24 --lib "$ANDROID_JAR" --output "$BUILD_DIR/dex" "${CLASS_FILES[@]}"

# 5. Prepare release keystore (defaults outside source tree under ~/.config, with seamless legacy fallback)
if [ -n "${VGA_ANDROID_KEYSTORE:-}" ]; then
    KEYSTORE="$VGA_ANDROID_KEYSTORE"
elif [ -f "$HOME/.config/vga-release.keystore" ]; then
    KEYSTORE="$HOME/.config/vga-release.keystore"
elif [ -f "$AND_DIR/vga_release.keystore" ]; then
    KEYSTORE="$AND_DIR/vga_release.keystore"
    echo "[Hint] Using legacy keystore at $KEYSTORE; consider moving it to $HOME/.config/vga-release.keystore." >&2
else
    KEYSTORE="$HOME/.config/vga-release.keystore"
fi
KEY_ALIAS="${VGA_ANDROID_KEY_ALIAS:-vga_release}"
KEY_PASS="${VGA_ANDROID_KEY_PASS:-}"
if [ -z "$KEY_PASS" ]; then
    PASS_FILE="${VGA_ANDROID_KEY_PASS_FILE:-$HOME/.config/vga-release-signing.pass}"
    if [ -r "$PASS_FILE" ]; then
        KEY_PASS="$(tr -d '\r\n' < "$PASS_FILE")"
    fi
fi
if [ -z "$KEY_PASS" ]; then
    echo "ERROR: Signing password not configured. Set VGA_ANDROID_KEY_PASS or VGA_ANDROID_KEY_PASS_FILE." >&2
    exit 1
fi
if [ ! -f "$KEYSTORE" ]; then
    echo "=== Creating release signing keystore at $KEYSTORE ==="
    mkdir -p "$(dirname "$KEYSTORE")"
    (
        umask 077
        VGA_SIGN_PASS="$KEY_PASS" "$KEYTOOL" -genkeypair -v -keystore "$KEYSTORE" -storetype PKCS12 \
            -alias "$KEY_ALIAS" -keyalg RSA -keysize 2048 -validity 10000 \
            -storepass:env VGA_SIGN_PASS -keypass:env VGA_SIGN_PASS \
            -dname "CN=N3K0CH1, OU=VoiceGenderAnalyzer, O=N3K0CH1, L=Online, S=Online, C=DE"
    )
fi
chmod 600 "$KEYSTORE" 2>/dev/null || true

# 6. Package, 16KB zipalign, sign & verify per-ABI + 64-bit universal APKs (normalized timestamps for reproducibility)
package_apk() {
    local VARIANT="$1"
    local OUT_APK="$2"
    shift 2
    local STAGE="$BUILD_DIR/stage_${VARIANT}"
    rm -rf "$STAGE"
    mkdir -p "$STAGE/lib" "$STAGE/assets/licenses"
    cp "$BUILD_DIR/dex/classes.dex" "$STAGE/classes.dex"
    cp "$ROOT_DIR/LICENSE" "$STAGE/assets/licenses/LICENSE"
    cp "$ROOT_DIR/NOTICE" "$STAGE/assets/licenses/NOTICE"
    cp "$ROOT_DIR/assets/fonts/OFL-SpaceGrotesk.txt" \
       "$ROOT_DIR/assets/fonts/OFL-Inter.txt" \
       "$ROOT_DIR/assets/fonts/OFL-JetBrainsMono.txt" \
       "$STAGE/assets/licenses/"
    for ABI in "$@"; do
        cp -a "$BUILD_DIR/so/$ABI" "$STAGE/lib/$ABI"
    done
    find "$STAGE" -exec touch -h -d '2026-01-01 00:00:00 UTC' {} +

    local UNALIGNED="$BUILD_DIR/unaligned_${VARIANT}.apk"
    local ALIGNED="$BUILD_DIR/aligned_${VARIANT}.apk"
    cp "$BUILD_DIR/base_res.apk" "$UNALIGNED"
    (
        export TZ=UTC
        cd "$STAGE"
        zip -q -X -u "$UNALIGNED" classes.dex
        find assets -type f | LC_ALL=C sort | zip -q -X -u -@ "$UNALIGNED"
        find lib -type f | LC_ALL=C sort | zip -q -X -u -0 -@ "$UNALIGNED"
    )
    "$ZIPALIGN" -f -P 16 4 "$UNALIGNED" "$ALIGNED"
    mkdir -p "$(dirname "$OUT_APK")"
    local TMP_APK="${OUT_APK}.tmp.$$"
    rm -f "$TMP_APK" "${TMP_APK}.idsig"
    if ! TZ=UTC VGA_SIGN_PASS="$KEY_PASS" "$APKSIGNER" sign \
        --ks "$KEYSTORE" \
        --ks-key-alias "$KEY_ALIAS" \
        --ks-pass env:VGA_SIGN_PASS \
        --key-pass env:VGA_SIGN_PASS \
        --v1-signing-enabled true \
        --v2-signing-enabled true \
        --v3-signing-enabled true \
        --out "$TMP_APK" \
        "$ALIGNED" \
        || ! "$ZIPALIGN" -c -P 16 4 "$TMP_APK" \
        || ! "$APKSIGNER" verify --print-certs "$TMP_APK" >/dev/null; then
        rm -f "$TMP_APK" "${TMP_APK}.idsig"
        return 1
    fi
    rm -f "${TMP_APK}.idsig"
    mv -f "$TMP_APK" "$OUT_APK"
    echo "SUCCESS: Built $(du -h "$OUT_APK" | cut -f1) $OUT_APK"
}

echo "=== Packaging, 16KB Aligning & Signing 3 Android APKs ==="
package_apk "arm64"     "${VGA_ANDROID_ARM64_OUT:-$ROOT_DIR/VoiceGenderAnalyzer-android-arm64-v8a.apk}"   "arm64-v8a"
package_apk "x86_64"    "${VGA_ANDROID_X86_64_OUT:-$ROOT_DIR/VoiceGenderAnalyzer-android-x86_64.apk}"     "x86_64"
package_apk "universal" "${VGA_ANDROID_OUT:-$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk}"         "arm64-v8a" "x86_64"

if [ "${KEEP_ANDROID_BUILD:-0}" != "1" ]; then
    rm -rf "$BUILD_DIR"
fi
