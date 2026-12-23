#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
AND_DIR="$ROOT_DIR/android"
TOOLCHAIN_ROOT="${VGA_ANDROID_TOOLCHAIN:-$HOME/.local/vga-android-toolchain}"
JDK_DIR="$TOOLCHAIN_ROOT/jdk-17"
SDK_DIR="$TOOLCHAIN_ROOT/sdk"

if [ ! -x "$JDK_DIR/bin/javac" ] || [ ! -d "$SDK_DIR/build-tools/35.0.0" ]; then
    echo "Android toolchain not found at $TOOLCHAIN_ROOT. Run bash scripts/setup_android_toolchain.sh first." >&2
    exit 1
fi

export JAVA_HOME="$JDK_DIR"
export PATH="$HOME/.cargo/bin:$JAVA_HOME/bin:$PATH"

BT_DIR="$SDK_DIR/build-tools/35.0.0"
ANDROID_JAR="$SDK_DIR/platforms/android-35/android.jar"
AAPT2="$BT_DIR/aapt2"
D8="$BT_DIR/d8"
ZIPALIGN="$BT_DIR/zipalign"
APKSIGNER="$BT_DIR/apksigner"
KEYTOOL="$JDK_DIR/bin/keytool"

NDK_DIR=""
if [ -f "$TOOLCHAIN_ROOT/ndk_path.txt" ]; then
    CAND_NDK="$(cat "$TOOLCHAIN_ROOT/ndk_path.txt")"
    if [ -x "$CAND_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
        NDK_DIR="$CAND_NDK"
    fi
fi
if [ -z "$NDK_DIR" ] && [ -d "$SDK_DIR/ndk" ]; then
    NDK_DIR="$(find "$SDK_DIR/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1)"
fi
LLVM_BIN="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [ -z "$NDK_DIR" ] || [ ! -x "$LLVM_BIN/aarch64-linux-android24-clang" ]; then
    echo "Android NDK not found under $SDK_DIR/ndk. Run bash scripts/setup_android_toolchain.sh first." >&2
    exit 1
fi
STRIP_BIN="$LLVM_BIN/llvm-strip"

echo "=== Using Toolchain ==="
echo "Rust: $(rustc --version)"
echo "JDK:  $JDK_DIR"
echo "SDK:  $SDK_DIR (android-35 / build-tools 35.0.0)"
echo "NDK:  $NDK_DIR"

# 1. Regenerate icons if missing or requested
if [ ! -f "$AND_DIR/res/mipmap-xxxhdpi/ic_launcher.png" ] || [ "${REGEN_ANDROID_ICONS:-0}" = "1" ]; then
    python3 "$ROOT_DIR/scripts/generate_android_icons.py" "$AND_DIR/res"
fi

BUILD_DIR="$AND_DIR/build"
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/gen" "$BUILD_DIR/classes" "$BUILD_DIR/dex" \
         "$BUILD_DIR/apk_stage/lib/arm64-v8a" \
         "$BUILD_DIR/apk_stage/lib/armeabi-v7a" \
         "$BUILD_DIR/apk_stage/lib/x86_64"

# 2. Cross-compile Rust JNI libvga_native.so (vga-core + vga-android-jni) for 3 ABIs with 16KB ELF alignment
echo "=== Building Rust libvga_native.so (arm64-v8a, armeabi-v7a, x86_64) ==="
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LLVM_BIN/aarch64-linux-android24-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$LLVM_BIN/armv7a-linux-androideabi24-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$LLVM_BIN/x86_64-linux-android24-clang"

export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--build-id=none"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--build-id=none"
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,--build-id=none"

export CC_aarch64_linux_android="$LLVM_BIN/aarch64-linux-android24-clang"
export CC_armv7_linux_androideabi="$LLVM_BIN/armv7a-linux-androideabi24-clang"
export CC_x86_64_linux_android="$LLVM_BIN/x86_64-linux-android24-clang"
export AR_aarch64_linux_android="$LLVM_BIN/llvm-ar"
export AR_armv7_linux_androideabi="$LLVM_BIN/llvm-ar"
export AR_x86_64_linux_android="$LLVM_BIN/llvm-ar"

(
    cd "$ROOT_DIR"
    cargo build --profile release-android -p vga-android-jni --target aarch64-linux-android
    cargo build --profile release-android -p vga-android-jni --target armv7-linux-androideabi
    cargo build --profile release-android -p vga-android-jni --target x86_64-linux-android
)

cp "$ROOT_DIR/target/aarch64-linux-android/release-android/libvga_native.so" \
   "$BUILD_DIR/apk_stage/lib/arm64-v8a/libvga_native.so"
cp "$ROOT_DIR/target/armv7-linux-androideabi/release-android/libvga_native.so" \
   "$BUILD_DIR/apk_stage/lib/armeabi-v7a/libvga_native.so"
cp "$ROOT_DIR/target/x86_64-linux-android/release-android/libvga_native.so" \
   "$BUILD_DIR/apk_stage/lib/x86_64/libvga_native.so"

"$STRIP_BIN" --strip-unneeded "$BUILD_DIR/apk_stage/lib/arm64-v8a/libvga_native.so"
"$STRIP_BIN" --strip-unneeded "$BUILD_DIR/apk_stage/lib/armeabi-v7a/libvga_native.so"
"$STRIP_BIN" --strip-unneeded "$BUILD_DIR/apk_stage/lib/x86_64/libvga_native.so"

# 3. Compile & Link Android Resources via aapt2
echo "=== Linking Resources (aapt2) ==="
"$AAPT2" compile --dir "$AND_DIR/res" -o "$BUILD_DIR/res.zip"
"$AAPT2" link \
    -o "$BUILD_DIR/base_res.apk" \
    -I "$ANDROID_JAR" \
    --manifest "$AND_DIR/AndroidManifest.xml" \
    --java "$BUILD_DIR/gen" \
    "$BUILD_DIR/res.zip" \
    --auto-add-overlay \
    -0 arsc

# 4. Compile Java sources -> classes -> classes.dex
echo "=== Compiling Java & D8 Dexing ==="
mapfile -d '' JAVA_SRCS < <(find "$AND_DIR/java" "$BUILD_DIR/gen" -name "*.java" -print0 | sort -z)
javac -encoding UTF-8 -source 1.8 -target 1.8 -Xlint:all,-serial,-options \
    -bootclasspath "$ANDROID_JAR" -classpath "$ANDROID_JAR" \
    -proc:none -d "$BUILD_DIR/classes" "${JAVA_SRCS[@]}"

mapfile -d '' CLASS_FILES < <(find "$BUILD_DIR/classes" -name "*.class" -print0 | sort -z)
"$D8" --release --min-api 24 --lib "$ANDROID_JAR" --output "$BUILD_DIR/dex" "${CLASS_FILES[@]}"

# 5. Assemble APK (uncompressed .so for extractNativeLibs=false + compressed dex)
echo "=== Assembling & Aligning APK ==="
cp "$BUILD_DIR/base_res.apk" "$BUILD_DIR/unaligned.apk"
cp "$BUILD_DIR/dex/classes.dex" "$BUILD_DIR/apk_stage/classes.dex"
(
    cd "$BUILD_DIR/apk_stage"
    zip -q -u -r "$BUILD_DIR/unaligned.apk" classes.dex
    zip -q -u -0 -r "$BUILD_DIR/unaligned.apk" lib/
)

if ("$ZIPALIGN" 2>&1 || true) | grep -q -- "-P <pagesize_kb>"; then
    "$ZIPALIGN" -f -P 16 4 "$BUILD_DIR/unaligned.apk" "$BUILD_DIR/aligned.apk"
else
    "$ZIPALIGN" -f -p 4 "$BUILD_DIR/unaligned.apk" "$BUILD_DIR/aligned.apk"
fi

# 6. Sign APK with persistent keystore (password from env or chmod-600 file; never committed)
KEYSTORE="${VGA_ANDROID_KEYSTORE:-$AND_DIR/vga_release.keystore}"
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
    echo "=== Creating release signing keystore ==="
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

OUT_APK="${VGA_ANDROID_OUT:-$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk}"
mkdir -p "$(dirname "$OUT_APK")"
VGA_SIGN_PASS="$KEY_PASS" "$APKSIGNER" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias "$KEY_ALIAS" \
    --ks-pass env:VGA_SIGN_PASS \
    --key-pass env:VGA_SIGN_PASS \
    --v1-signing-enabled true \
    --v2-signing-enabled true \
    --v3-signing-enabled true \
    --out "$OUT_APK" \
    "$BUILD_DIR/aligned.apk"

"$APKSIGNER" verify --verbose --print-certs "$OUT_APK"
rm -f "${OUT_APK}.idsig"
if [ "${KEEP_ANDROID_BUILD:-0}" != "1" ]; then
    rm -rf "$BUILD_DIR"
fi
echo "SUCCESS: Built $(du -h "$OUT_APK" | cut -f1) $OUT_APK"
