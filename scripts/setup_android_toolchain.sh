#!/usr/bin/env bash
set -euo pipefail

TOOLCHAIN_ROOT="${VGA_ANDROID_TOOLCHAIN:-$HOME/.local/vga-android-toolchain}"
JDK_DIR="$TOOLCHAIN_ROOT/jdk-17"
SDK_DIR="$TOOLCHAIN_ROOT/sdk"
CMDLINE_LATEST="$SDK_DIR/cmdline-tools/latest"

mkdir -p "$TOOLCHAIN_ROOT" "$SDK_DIR"

# Create a same-FS temp workspace so final directory moves into $JDK_DIR / $CMDLINE_LATEST
# are instant atomic renames (without clobbering any concurrent setup run's temp workspace).
TMP_WORK="$(mktemp -d "$TOOLCHAIN_ROOT/.tmp_setup.XXXXXX")"
JDK_PID=""
CMD_PID=""
cleanup() {
    [ -n "${JDK_PID:-}" ] && kill "$JDK_PID" 2>/dev/null || true
    [ -n "${CMD_PID:-}" ] && kill "$CMD_PID" 2>/dev/null || true
    rm -rf "$TMP_WORK" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

echo "=== Toolchain target: $TOOLCHAIN_ROOT ==="

install_jdk17() {
    echo "=== [JDK 17] Resolving Adoptium Temurin JDK 17 LTS ==="
    local jdk_meta jdk_url jdk_sha256
    jdk_meta=$(curl -fsSL --proto '=https' --tlsv1.2 --compressed --retry 3 --retry-delay 1 --connect-timeout 15 \
        "https://api.adoptium.net/v3/assets/latest/17/hotspot?architecture=x64&image_type=jdk&os=linux&vendor=eclipse" | python3 -c "
import json, sys
for item in json.load(sys.stdin):
    pkg = item.get('binary', {}).get('package', {})
    if pkg.get('name', '').endswith('.tar.gz'):
        print(pkg.get('link', ''))
        print(pkg.get('checksum', ''))
        break
")
    jdk_url="$(printf '%s\n' "$jdk_meta" | sed -n '1p')"
    jdk_sha256="$(printf '%s\n' "$jdk_meta" | sed -n '2p')"
    if [ -z "$jdk_url" ] || [ -z "$jdk_sha256" ]; then
        echo "ERROR: Could not resolve Adoptium JDK 17 download URL or SHA-256 checksum" >&2
        return 1
    fi

    local tmp_jdk="$TMP_WORK/jdk"
    mkdir -p "$tmp_jdk/unpack"
    echo "=== [JDK 17] Downloading $jdk_url ==="
    curl -fSL --http2 --proto '=https' --tlsv1.2 --retry 5 --retry-all-errors --retry-delay 2 \
        --connect-timeout 20 --speed-time 30 --speed-limit 1024 -C - \
        -o "$tmp_jdk/jdk17.tar.gz" "$jdk_url"

    echo "=== [JDK 17] Verifying SHA-256 checksum ==="
    printf '%s  %s\n' "$jdk_sha256" "$tmp_jdk/jdk17.tar.gz" | sha256sum -c -

    echo "=== [JDK 17] Extracting archive ==="
    if command -v pigz >/dev/null 2>&1; then
        tar -I pigz -xf "$tmp_jdk/jdk17.tar.gz" -C "$tmp_jdk/unpack"
    else
        tar -xzf "$tmp_jdk/jdk17.tar.gz" -C "$tmp_jdk/unpack"
    fi
    rm -f "$tmp_jdk/jdk17.tar.gz"

    local extracted_jdk
    extracted_jdk=$(find "$tmp_jdk/unpack" -mindepth 1 -maxdepth 1 -type d | head -n 1)
    if [ -z "$extracted_jdk" ] || [ ! -x "$extracted_jdk/bin/javac" ]; then
        echo "ERROR: Extracted JDK 17 archive is invalid" >&2
        return 1
    fi

    rm -rf "$JDK_DIR"
    mv "$extracted_jdk" "$JDK_DIR"
    echo "=== [JDK 17] Installed into $JDK_DIR ==="
}

install_cmdline_tools() {
    echo "=== [Cmdline-Tools] Resolving Google Android Command Line Tools ==="
    local cmdline_meta cmdline_zip cmdline_sha1
    cmdline_meta=$(curl -fsSL --proto '=https' --tlsv1.2 --compressed --retry 3 --retry-delay 1 --connect-timeout 15 \
        "https://dl.google.com/android/repository/repository2-3.xml" | python3 -c "
import re, sys, xml.etree.ElementTree as ET
root = ET.fromstring(sys.stdin.read())
cands = []
for arch in root.iter():
    if arch.tag.endswith('complete'):
        url = checksum = ''
        for ch in arch:
            if ch.tag.endswith('url') and ch.text:
                url = ch.text.strip()
            elif ch.tag.endswith('checksum') and ch.text:
                checksum = ch.text.strip()
        m = re.fullmatch(r'commandlinetools-linux-(\d+)_latest\.zip', url)
        if m and checksum:
            cands.append((int(m.group(1)), url, checksum))
if cands:
    cands.sort(key=lambda x: x[0])
    print(cands[-1][1])
    print(cands[-1][2])
" || true)
    cmdline_zip="$(printf '%s\n' "$cmdline_meta" | sed -n '1p')"
    cmdline_sha1="$(printf '%s\n' "$cmdline_meta" | sed -n '2p')"
    if [ -z "$cmdline_zip" ] || [ -z "$cmdline_sha1" ]; then
        echo "ERROR: Could not resolve Android Command Line Tools URL and checksum from Google repository metadata" >&2
        return 1
    fi

    local cmdline_url="https://dl.google.com/android/repository/$cmdline_zip"
    local tmp_cmd="$TMP_WORK/cmdline"
    mkdir -p "$tmp_cmd/unpack"
    echo "=== [Cmdline-Tools] Downloading $cmdline_url ==="
    curl -fSL --http2 --proto '=https' --tlsv1.2 --retry 5 --retry-all-errors --retry-delay 2 \
        --connect-timeout 20 --speed-time 30 --speed-limit 1024 -C - \
        -o "$tmp_cmd/cmdline.zip" "$cmdline_url"

    echo "=== [Cmdline-Tools] Verifying checksum ==="
    if [ "${#cmdline_sha1}" -eq 64 ]; then
        printf '%s  %s\n' "$cmdline_sha1" "$tmp_cmd/cmdline.zip" | sha256sum -c -
    else
        printf '%s  %s\n' "$cmdline_sha1" "$tmp_cmd/cmdline.zip" | sha1sum -c -
    fi

    echo "=== [Cmdline-Tools] Extracting archive ==="
    if command -v unzip >/dev/null 2>&1; then
        unzip -q "$tmp_cmd/cmdline.zip" -d "$tmp_cmd/unpack"
    else
        python3 -m zipfile -e "$tmp_cmd/cmdline.zip" "$tmp_cmd/unpack"
    fi
    rm -f "$tmp_cmd/cmdline.zip"

    mkdir -p "$SDK_DIR/cmdline-tools"
    rm -rf "$CMDLINE_LATEST"
    if [ -d "$tmp_cmd/unpack/cmdline-tools" ]; then
        mv "$tmp_cmd/unpack/cmdline-tools" "$CMDLINE_LATEST"
    else
        mv "$tmp_cmd/unpack" "$CMDLINE_LATEST"
    fi
    chmod +x "$CMDLINE_LATEST/bin/"*
    if [ ! -x "$CMDLINE_LATEST/bin/sdkmanager" ]; then
        echo "ERROR: sdkmanager binary missing after extraction" >&2
        return 1
    fi
    echo "=== [Cmdline-Tools] Installed into $CMDLINE_LATEST ==="
}

# 1 & 2. Download and extract OpenJDK 17 + Android cmdline-tools concurrently in parallel
JDK_PID=""
CMD_PID=""

if [ ! -x "$JDK_DIR/bin/java" ] || [ ! -x "$JDK_DIR/bin/javac" ]; then
    install_jdk17 &
    JDK_PID=$!
else
    echo "JDK 17 already installed: $JDK_DIR"
fi

if [ ! -x "$CMDLINE_LATEST/bin/sdkmanager" ]; then
    install_cmdline_tools &
    CMD_PID=$!
else
    echo "Android cmdline-tools already installed: $CMDLINE_LATEST"
fi

DL_FAIL=0
if [ -n "$JDK_PID" ]; then
    wait "$JDK_PID" || DL_FAIL=1
    JDK_PID=""
fi
if [ -n "$CMD_PID" ]; then
    wait "$CMD_PID" || DL_FAIL=1
    CMD_PID=""
fi
if [ "$DL_FAIL" -ne 0 ]; then
    echo "ERROR: Parallel toolchain download/setup failed." >&2
    exit 1
fi

export JAVA_HOME="$JDK_DIR"
export ANDROID_HOME="$SDK_DIR"
export ANDROID_SDK_ROOT="$SDK_DIR"
export PATH="$JAVA_HOME/bin:$CMDLINE_LATEST/bin:$PATH"
SDKMANAGER="$CMDLINE_LATEST/bin/sdkmanager"

# 3. Fast-path check if required SDK + pinned NDK r30 version are already installed
NDK_VER="${VGA_ANDROID_NDK_VER:-30.0.16248370}"
PINNED_NDK="$SDK_DIR/ndk/$NDK_VER"

if [ "${FORCE_SDK_UPDATE:-0}" != "1" ] \
    && [ -x "$SDKMANAGER" ] \
    && [ -x "$SDK_DIR/platform-tools/adb" ] \
    && [ -f "$SDK_DIR/platforms/android-35/android.jar" ] \
    && [ -x "$SDK_DIR/build-tools/35.0.0/aapt2" ] \
    && [ -x "$SDK_DIR/build-tools/35.0.0/d8" ] \
    && [ -x "$SDK_DIR/build-tools/35.0.0/zipalign" ] \
    && [ -x "$SDK_DIR/build-tools/35.0.0/apksigner" ] \
    && [ -x "$PINNED_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ]; then
    NDK_DIR="$PINNED_NDK"
    echo "$NDK_DIR" > "$TOOLCHAIN_ROOT/ndk_path.txt"
    echo "SDK & pinned NDK ($NDK_VER) already installed: $NDK_DIR"
else
    echo "=== Accepting Android SDK licenses ==="
    set +o pipefail
    yes | "$SDKMANAGER" --sdk_root="$SDK_DIR" --licenses >/dev/null
    set -o pipefail

    # Use the pinned NDK r30 version matching prebuilt skia-bindings 0.157 & CI/Release (overridable)
    NDK_PKG="ndk;${NDK_VER}"

    echo "=== Installing SDK packages: platform-tools, platforms;android-35, build-tools;35.0.0, $NDK_PKG ==="
    SDK_OK=0
    for attempt in 1 2 3; do
        if "$SDKMANAGER" --sdk_root="$SDK_DIR" --install \
            "platform-tools" "platforms;android-35" "build-tools;35.0.0" "$NDK_PKG"; then
            SDK_OK=1
            break
        fi
        echo "WARNING: sdkmanager attempt ${attempt}/3 failed; retrying in 3s..." >&2
        sleep 3
    done
    if [ "$SDK_OK" -ne 1 ]; then
        echo "ERROR: sdkmanager failed after 3 attempts." >&2
        exit 1
    fi

    NDK_DIR="$PINNED_NDK"
    echo "$NDK_DIR" > "$TOOLCHAIN_ROOT/ndk_path.txt"
fi

echo "=== Tool Verification ==="
java -version
javac -version
"$SDK_DIR/build-tools/35.0.0/aapt2" version
"$SDK_DIR/build-tools/35.0.0/d8" --version
"$SDK_DIR/build-tools/35.0.0/apksigner" --version
"$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" --version
echo "SUCCESS: Android toolchain ready at $TOOLCHAIN_ROOT"
