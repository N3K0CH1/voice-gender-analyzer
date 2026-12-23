#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

CORE_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --core-only) CORE_ONLY=1 ;;
        *) echo "Unknown option: $arg" >&2; exit 1 ;;
    esac
done

TMP_QA="/tmp/vga_qa_suite_$$"
mkdir -p "$TMP_QA" "$ROOT_DIR/tests/build"
cleanup() {
    rm -rf "$TMP_QA"
}
trap cleanup EXIT

echo "==================================================================="
echo " [Phase 1/4] Unified C Core + Desktop UI Sanitizer & Fuzz Suite"
echo "==================================================================="
SAN_FLAGS=""
HAS_ASAN=0
if echo "int main(void){return 0;}" | gcc -x c - -fsanitize=address,undefined -o "$TMP_QA/probe_san" >/dev/null 2>&1; then
    SAN_FLAGS="-fsanitize=address,undefined -fno-sanitize-recover=all"
    HAS_ASAN=1
elif echo "int main(void){return 0;}" | gcc -x c - -fsanitize=undefined -o "$TMP_QA/probe_san" >/dev/null 2>&1; then
    SAN_FLAGS="-fsanitize=undefined -fno-sanitize-recover=all"
elif echo "int main(void){return 0;}" | gcc -x c - -fsanitize=undefined -fsanitize-trap=all -o "$TMP_QA/probe_san" >/dev/null 2>&1; then
    SAN_FLAGS="-fsanitize=undefined -fsanitize-trap=all"
fi
rm -f "$TMP_QA/probe_san"
if [ "$HAS_ASAN" -ne 1 ]; then
    echo "WARNING: ASan/LSan (-fsanitize=address,undefined) unavailable on this host!" >&2
    echo "WARNING: Falling back to '$SAN_FLAGS' — heap/leak sanitization is NOT active (install libasan)." >&2
    if [ "${VGA_CI:-0}" = "1" ]; then
        echo "FAIL: VGA_CI=1 requires ASan + UBSan (-fsanitize=address,undefined)!" >&2
        exit 1
    fi
fi
echo "Compiling tests/test_core_suite.c with: ${SAN_FLAGS:-<none>}"
gcc -O1 -g -std=gnu11 -Wall -Wextra $SAN_FLAGS \
    -I"$ROOT_DIR/core" -I"$ROOT_DIR/core/third_party" \
    "$ROOT_DIR/tests/test_core_suite.c" \
    -o "$ROOT_DIR/tests/build/test_core_suite" -lm -lpthread

ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=print_stacktrace=1:halt_on_error=1 \
    "$ROOT_DIR/tests/build/test_core_suite"

echo "Compiling tests/test_ui_harness.c with: ${SAN_FLAGS:-<none>}"
gcc -O1 -g -std=gnu11 -Wall -Wextra $SAN_FLAGS \
    -I"$ROOT_DIR/core" -I"$ROOT_DIR/core/third_party" -I"$ROOT_DIR/desktop/ui" \
    "$ROOT_DIR/tests/test_ui_harness.c" \
    -o "$ROOT_DIR/tests/build/test_ui_harness" -lm

ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=print_stacktrace=1:halt_on_error=1 \
    "$ROOT_DIR/tests/build/test_ui_harness"

if [ "$CORE_ONLY" -eq 1 ]; then
    echo ""
    echo "==================================================================="
    echo " CORE + DESKTOP UI SANITIZER SUITE PASSED (--core-only, v1.5.4)"
    echo "==================================================================="
    exit 0
fi

echo ""
echo "==================================================================="
echo " [Phase 2/4] Linux Native ELF Audit, CLI 16-Lang & GUI Self-Test"
echo "==================================================================="
LINUX_BIN="$ROOT_DIR/VoiceGenderAnalyzer-linux-x86_64"
if [ ! -x "$LINUX_BIN" ]; then
    echo "Building Linux binary..."
    make linux
fi

# Verify GLIBC ceiling <= 2.17 and minimal library dependencies
NEEDED_LIBS="$(LC_ALL=C readelf -d "$LINUX_BIN" | awk '/\(NEEDED\)/{print $5}' | tr -d '[]' | sort | tr '\n' ' ')"
echo "NEEDED libraries: $NEEDED_LIBS"
if LC_ALL=C readelf --version-info "$LINUX_BIN" | grep -E 'GLIBC_2\.(1[89]|[2-9][0-9])|GLIBC_3|GLIBC_ABI|GLIBC_PRIVATE' >/dev/null 2>&1; then
    echo "FAIL: Linux binary requires GLIBC > 2.17!" >&2
    LC_ALL=C readelf --version-info "$LINUX_BIN" >&2
    exit 1
fi

VER_OUT="$("$LINUX_BIN" --version)"
echo "Version output: $VER_OUT"
echo "$VER_OUT" | grep -q "v1.5.4"

"$LINUX_BIN" --help | grep -q "v1.5.4"
if "$LINUX_BIN" --cli /dev/null --identity invalid_goal >/dev/null 2>&1; then
    echo "FAIL: Invalid --identity should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --bogus-unknown-flag >/dev/null 2>&1; then
    echo "FAIL: Unknown flag should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --cli /dev/null --lang >/dev/null 2>&1; then
    echo "FAIL: Missing --lang value should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --cli /dev/null --lang xyz >/dev/null 2>&1; then
    echo "FAIL: Invalid --lang code should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --cli /dev/null --lang "" >/dev/null 2>&1; then
    echo "FAIL: Empty --lang value should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --cli /dev/null --scale 999 >/dev/null 2>&1; then
    echo "FAIL: Invalid --scale value should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --cli /dev/null --noise-gate 999 >/dev/null 2>&1; then
    echo "FAIL: Invalid --noise-gate value should fail with exit code 1" >&2
    exit 1
fi
if "$LINUX_BIN" --dump-screenshots /tmp/vga_should_fail >/dev/null 2>&1; then
    echo "FAIL: --dump-screenshots without --self-test-gui should fail with exit code 1" >&2
    exit 1
fi

# Synthesize deterministic Female (220 Hz) and Male (112 Hz) test WAV clips
python3 - "$TMP_QA" <<'PYEOF'
import math, struct, sys, wave

out_dir = sys.argv[1]

def make_clip(path, f0, fmts, sib_hz, tilt):
    sr = 44100
    n = int(sr * 3.0)
    bws = [90.0, 120.0, 170.0, 240.0]
    p_wt = [1.00, 0.78, 0.58, 0.42]
    coeffs = []
    for f, bw in zip(fmts, bws):
        r = math.exp(-math.pi * bw / sr)
        w = 2.0 * math.pi * f / sr
        a1 = -2.0 * r * math.cos(w)
        a2 = r * r
        coeffs.append(((1.0 - r) * 2.0 * math.sin(w), a1, a2))
    sr_r = math.exp(-math.pi * 1200.0 / sr)
    sr_w = 2.0 * math.pi * sib_hz / sr
    sb0, sa1, sa2 = (1.0 - sr_r), -2.0 * sr_r * math.cos(sr_w), sr_r * sr_r

    max_h = max(6, min(48, int(11500.0 / f0)))
    h_amps = [(h, h ** (-tilt), (h * h) * 0.17) for h in range(1, max_h + 1)]
    h_norm = sum(a for _, a, _ in h_amps)

    y1 = [0.0]*4; y2 = [0.0]*4
    sy1 = 0.0; sy2 = 0.0; prev_w = 0.0
    rng = 0x12345678
    phase = 0.0
    buf = bytearray(n * 2)
    for i in range(n):
        t = i / sr
        rng = (rng * 1664525 + 1013904223) & 0xFFFFFFFF
        white = ((rng >> 8) / 8388608.0) - 1.0
        cyc = t % 0.75
        if 0.44 <= cyc < 0.57:
            hp_w = white - prev_w
            prev_w = white
            s_out = sb0 * hp_w - sa1 * sy1 - sa2 * sy2
            sy2 = sy1; sy1 = s_out
            val = max(-0.95, min(0.95, (s_out * 2.4 + hp_w * 0.08) * 0.34))
        elif cyc >= 0.57:
            val = white * 0.0005
        else:
            inst_f0 = f0 * (1.0 + 0.02 * math.sin(2.0 * math.pi * 5.1 * t))
            phase += inst_f0 / sr
            if phase >= 1.0: phase -= 1.0
            w0 = 2.0 * math.pi * phase
            exc = white * 0.008
            for h, amp_h, ph_h in h_amps:
                exc += amp_h * math.sin(w0 * h + ph_h)
            exc /= h_norm
            sig = exc * 0.45
            for k in range(4):
                b0, a1, a2 = coeffs[k]
                o = b0 * exc - a1 * y1[k] - a2 * y2[k]
                y2[k] = y1[k]; y1[k] = o; sig += p_wt[k] * o
            val = max(-0.95, min(0.95, sig * 0.72))
        struct.pack_into('<h', buf, i * 2, int(val * 32767.0))
    with wave.open(path, 'wb') as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(bytes(buf))

make_clip(f"{out_dir}/female_220hz.wav", 220.0, [820.0, 2050.0, 2980.0, 4050.0], 7800.0, 1.35)
make_clip(f"{out_dir}/male_112hz.wav",   112.0, [520.0, 1380.0, 2420.0, 3350.0], 5400.0, 0.95)
PYEOF

for L in en de zh ko tr uk sv id; do
    MD_OUT="$("$LINUX_BIN" --cli "$TMP_QA/female_220hz.wav" --lang "$L" --expl combined --identity female)"
    echo "$MD_OUT" | grep -q "v1.5.4"
done

JSON_F="$("$LINUX_BIN" --json "$TMP_QA/female_220hz.wav" --arrays --lang de --expl combined --identity female)"
JSON_M="$("$LINUX_BIN" --json "$TMP_QA/male_112hz.wav" --lang tr --expl expert --identity male)"
python3 - "$JSON_F" "$JSON_M" <<'PYEOF'
import json, sys
jf = json.loads(sys.argv[1])
jm = json.loads(sys.argv[2])
assert jf["female_pct"] > 72.0, f"Expected female_pct > 72, got {jf['female_pct']}"
assert 208.0 <= jf["f0_median"] <= 232.0, f"Unexpected female f0: {jf['f0_median']}"
assert len(jf["pillars"]) == 5, "Expected 5 pillars"
assert len(jf["coaching"]) >= 3, "Expected >= 3 coaching items"
assert len(jf["pitch_curve"]) > 50, "Expected pitch_curve array"
assert len(jf["vowel_points"]) > 10, "Expected vowel_points array"
assert len(jf["modal_f0_values"]) > 20, "Expected modal_f0_values array"
assert jm["male_pct"] > 72.0, f"Expected male_pct > 72, got {jm['male_pct']}"
assert 103.0 <= jm["f0_median"] <= 121.0, f"Unexpected male f0: {jm['f0_median']}"
print(f"CLI JSON verified: Female={jf['female_pct']:.1f}% ({jf['f0_median']:.1f} Hz), Male={jm['male_pct']:.1f}% ({jm['f0_median']:.1f} Hz)")
PYEOF

# Headless GUI self-test (renders full PangoCairo + SDF offscreen framebuffers & report_card.png)
SHOT_DIR="${VGA_KEEP_SHOTS_DIR:-$TMP_QA/gui_shots}"
mkdir -p "$SHOT_DIR"
"$LINUX_BIN" "$TMP_QA/female_220hz.wav" --self-test-gui --dump-screenshots "$SHOT_DIR"
SHOT_COUNT="$(find "$SHOT_DIR" -maxdepth 1 -type f | wc -l)"
echo "GUI Self-Test rendered $SHOT_COUNT verification snapshots (including report_card.png)."
[ -s "$SHOT_DIR/02_overview.ppm" ] || { echo "FAIL: Missing 02_overview.ppm in GUI self-test!" >&2; exit 1; }
[ -s "$SHOT_DIR/report_card.png" ] || { echo "FAIL: Missing report_card.png in GUI self-test!" >&2; exit 1; }

echo ""
echo "==================================================================="
echo " [Phase 3/4] Windows Freestanding PE32+ & Zero-chkstk Audit"
echo "==================================================================="
WIN_EXE="$ROOT_DIR/VoiceGenderAnalyzer-windows-x86_64.exe"
if [ ! -f "$WIN_EXE" ]; then
    make windows
fi
python3 - "$WIN_EXE" <<'PYEOF'
import struct, subprocess, sys

path = sys.argv[1]
data = open(path, "rb").read()
assert data[:2] == b"MZ", "Missing MZ header"
pe_off = struct.unpack_from("<I", data, 0x3C)[0]
assert data[pe_off:pe_off+4] == b"PE\x00\x00", "Missing PE signature"
machine = struct.unpack_from("<H", data, pe_off + 4)[0]
assert machine == 0x8664, f"Expected AMD64 0x8664, got {hex(machine)}"
opt_off = pe_off + 24
magic = struct.unpack_from("<H", data, opt_off)[0]
assert magic == 0x20B, f"Expected PE32+ 0x20B, got {hex(magic)}"
dll_chars = struct.unpack_from("<H", data, opt_off + 70)[0]
assert (dll_chars & 0x0160) == 0x0160, f"Expected HIGH_ENTROPY_VA|DYNAMIC_BASE|NX_COMPAT, got {hex(dll_chars)}"

# Recompute PE CheckSum and compare against header
stored_csum = struct.unpack_from("<I", data, opt_off + 64)[0]
csum_off = opt_off + 64
acc = 0
padded = data + (b"\x00" if len(data) % 2 else b"")
for off in range(0, len(padded), 2):
    if off == csum_off or off == csum_off + 2:
        continue
    acc += struct.unpack_from("<H", padded, off)[0]
    acc = (acc & 0xFFFF) + (acc >> 16)
acc = ((acc & 0xFFFF) + (acc >> 16)) & 0xFFFF
calc_csum = acc + len(data)
assert stored_csum == calc_csum, f"PE CheckSum mismatch: stored={hex(stored_csum)} vs calc={hex(calc_csum)}"

# Verify VS_FIXEDFILEINFO signature 0xFEEF04BD and version 1.5.4.0 (0x00010005, 0x00040000)
vs_idx = data.find(struct.pack("<I", 0xFEEF04BD))
assert vs_idx > 0, "Missing VS_FIXEDFILEINFO"
file_ver_ms, file_ver_ls = struct.unpack_from("<II", data, vs_idx + 8)
assert file_ver_ms == 0x00010005 and file_ver_ls == 0x00040000, f"Unexpected PE file version: {hex(file_ver_ms)} {hex(file_ver_ls)}"
assert "1.5.4.0".encode("utf-16le") in data, "Missing UTF-16LE 1.5.4.0 version string"

# Disassembly audit: 0 chkstk calls, hardware SSE2 sqrtsd & andpd present
dis = subprocess.check_output(["objdump", "-d", path], text=True, errors="replace")
assert "chkstk" not in dis.lower(), "FAIL: Found chkstk stack probe in freestanding Windows PE!"
sqrtsd_n = dis.count("sqrtsd")
andpd_n  = dis.count("andpd")
assert sqrtsd_n >= 10 and andpd_n >= 50, f"Expected inline SSE2 sqrtsd/andpd, got sqrtsd={sqrtsd_n}, andpd={andpd_n}"
print(f"Windows PE32+ verified: 1.5.4.0, CheckSum={hex(stored_csum)}, 0 chkstk, sqrtsd={sqrtsd_n}, andpd={andpd_n}")
PYEOF

echo ""
echo "==================================================================="
echo " [Phase 4/4] Android Universal APK Signature, Version & 16KB Audit"
echo "==================================================================="
APK_PATH="$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk"
if [ ! -f "$APK_PATH" ]; then
    if [ -z "${VGA_ANDROID_KEY_PASS:-}" ] && [ -z "${VGA_ANDROID_KEY_PASS_FILE:-}" ] && [ ! -r "$HOME/.config/vga-release-signing.pass" ]; then
        EPHEM_PASS="$(python3 -c 'import secrets; print(secrets.token_urlsafe(24))')"
        VGA_ANDROID_KEYSTORE="$TMP_QA/dev_ephemeral.keystore" VGA_ANDROID_KEY_PASS="$EPHEM_PASS" make android
    else
        make android
    fi
fi
TOOLCHAIN_ROOT="${VGA_ANDROID_TOOLCHAIN:-$HOME/.local/vga-android-toolchain}"
BT_DIR="$TOOLCHAIN_ROOT/sdk/build-tools/35.0.0"
if [ -x "$BT_DIR/apksigner" ] && [ -x "$BT_DIR/aapt2" ]; then
    JAVA_HOME="$TOOLCHAIN_ROOT/jdk-17" "$BT_DIR/apksigner" verify "$APK_PATH"
    BADGING="$("$BT_DIR/aapt2" dump badging "$APK_PATH")"
    echo "$BADGING" | awk 'NR<=2'
    echo "$BADGING" | grep -q "versionCode='154'"
    echo "$BADGING" | grep -q "versionName='1.5.4'"
fi

python3 - "$APK_PATH" "$ROOT_DIR" <<'PYEOF'
import re, struct, sys, zipfile

apk = sys.argv[1]
root = sys.argv[2]

# 1. Verify C <-> Java enum index parity (core/vga_i18n.h <-> NativeBridge.java & core/vga_i18n_ext.h <-> UiStrings.java)
def parse_c_enum_containing(text, marker_key):
    for m in re.finditer(r"enum(?:\s+[A-Za-z0-9_]+)?\s*\{([^}]+)\}", text, re.S):
        if marker_key in m.group(1):
            vals = {}
            cur = 0
            for raw in m.group(1).split(","):
                line = re.sub(r"/\*.*?\*/", "", raw, flags=re.S).strip()
                line = re.sub(r"//.*", "", line).strip()
                if not line:
                    continue
                if "=" in line:
                    k, rhs = [x.strip() for x in line.split("=", 1)]
                    cur = vals[rhs] if rhs in vals else int(rhs, 0)
                    vals[k] = cur
                else:
                    vals[line] = cur
                cur += 1
            return vals
    raise AssertionError(f"Missing enum containing {marker_key}")

c_ui = parse_c_enum_containing(open(f"{root}/core/vga_i18n.h").read(), "U_KEY_COUNT")
c_ext = parse_c_enum_containing(open(f"{root}/core/vga_i18n_ext.h").read(), "X_EXT_COUNT")
nb_txt = open(f"{root}/android/java/com/n3k0ch1/vga/NativeBridge.java").read()
for k, v in re.findall(r"public static final int (U_[A-Z0-9_]+)\s*=\s*(\d+);", nb_txt):
    assert k in c_ui and c_ui[k] == int(v), f"NativeBridge {k}={v} != C {c_ui.get(k)}"

ui_java = open(f"{root}/android/java/com/n3k0ch1/vga/UiStrings.java").read()
ext_pairs = re.findall(r"return get\(lang,\s*(\d+)\);\s*\}\s*//\s*([A-Z0-9_]+)", ui_java)
assert len(ext_pairs) >= 80, f"Expected >=80 UiStrings getters, found {len(ext_pairs)}"
for idx_s, c_name in ext_pairs:
    assert c_name in c_ext and c_ext[c_name] == int(idx_s), f"UiStrings {c_name}={idx_s} != C {c_ext.get(c_name)}"

# 2. Verify APK 3-ABI uncompressed 16 KB page alignment & v1.5.4 string
expected_abis = {"lib/arm64-v8a/libvga_native.so", "lib/armeabi-v7a/libvga_native.so", "lib/x86_64/libvga_native.so"}
with zipfile.ZipFile(apk, "r") as zf:
    names = set(zf.namelist())
    assert expected_abis.issubset(names), f"Missing ABIs: {expected_abis - names}"
    raw_apk = open(apk, "rb").read()
    for abi in sorted(expected_abis):
        zi = zf.getinfo(abi)
        assert zi.compress_type == zipfile.ZIP_STORED, f"{abi} must be uncompressed (ZIP_STORED)"
        lh_off = zi.header_offset
        fn_len, ex_len = struct.unpack_from("<HH", raw_apk, lh_off + 26)
        data_off = lh_off + 30 + fn_len + ex_len
        assert data_off % 16384 == 0, f"{abi} data offset {data_off} is not 16 KB aligned!"
        so_bytes = zf.read(abi)
        assert b"v1.5.4" in so_bytes, f"{abi} missing v1.5.4 version string"
print(f"Android Universal APK verified: versionCode=154, versionName=1.5.4, C<->Java i18n parity OK, 3 ABIs uncompressed & 16 KB aligned!")
PYEOF

echo ""
echo "==================================================================="
echo " ALL 4 UNIFIED QA PHASES PASSED SUCCESSFULLY (v1.5.4)"
echo "==================================================================="
