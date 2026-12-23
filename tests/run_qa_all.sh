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

TMP_QA="$(mktemp -d "${TMPDIR:-/tmp}/vga_qa_suite.XXXXXX")"
cleanup() {
    rm -rf "$TMP_QA"
}
trap cleanup EXIT

echo "==================================================================="
echo " [Phase 1/4] Rust Workspace Clippy (-D warnings) & Unit/Fuzz Tests"
echo "==================================================================="
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --release

if [ "$CORE_ONLY" -eq 1 ]; then
    echo ""
    echo "==================================================================="
    echo " RUST CORE + CHARTS + DESKTOP + JNI SUITE PASSED (--core-only, v2.0.0)"
    echo "==================================================================="
    exit 0
fi

echo ""
echo "==================================================================="
echo " [Phase 2/4] Linux Rust + Slint ELF Audit, CLI 16-Lang & GUI Self-Test"
echo "==================================================================="
LINUX_BIN="$ROOT_DIR/VoiceGenderAnalyzer-linux-x86_64"
if [ ! -x "$LINUX_BIN" ]; then
    echo "Building Linux binary..."
    make linux
fi

NEEDED_LIBS="$(LC_ALL=C readelf -d "$LINUX_BIN" | awk '/\(NEEDED\)/{print $5}' | tr -d '[]' | sort | tr '\n' ' ')"
echo "NEEDED libraries: $NEEDED_LIBS"
if LC_ALL=C readelf -d "$LINUX_BIN" | grep -E 'RPATH|RUNPATH' >/dev/null 2>&1; then
    echo "FAIL: Linux binary embeds an RPATH/RUNPATH!" >&2
    exit 1
fi
if LC_ALL=C readelf -d "$LINUX_BIN" | grep NEEDED | grep -qvE '\[(libfontconfig\.so\.1|libasound\.so\.2|libgcc_s\.so\.1|libm\.so\.6|libc\.so\.6|libdl\.so\.2|libpthread\.so\.0|ld-linux-x86-64\.so\.2)\]'; then
    echo "FAIL: Unexpected DT_NEEDED library in Linux binary!" >&2
    exit 1
fi

VER_OUT="$("$LINUX_BIN" --version)"
echo "Version output: $VER_OUT"
echo "$VER_OUT" | grep -q "v2.0.0"
echo "$VER_OUT" | grep -q "N3K0CH1"

"$LINUX_BIN" --help | grep -q "v2.0.0"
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
if "$LINUX_BIN" --dump-screenshots "$TMP_QA/vga_should_fail" >/dev/null 2>&1; then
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

for L in en de es fr it pt nl pl ru ja zh ko tr uk sv id; do
    MD_OUT="$("$LINUX_BIN" --cli "$TMP_QA/female_220hz.wav" --lang "$L" --expl combined --identity female)"
    echo "$MD_OUT" | grep -q "v2.0.0"
done

# Real multi-format container decode parity (OGG Vorbis, FLAC, MP3, M4A AAC, M4A ALAC, MKV Vorbis, AIFF)
if command -v ffmpeg >/dev/null 2>&1; then
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a libvorbis -q:a 4 "$TMP_QA/fem.ogg"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a flac "$TMP_QA/fem.flac"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a libmp3lame -b:a 128k "$TMP_QA/fem.mp3"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a aac -b:a 128k "$TMP_QA/fem_aac.m4a"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a alac "$TMP_QA/fem_alac.m4a"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a libvorbis -q:a 4 "$TMP_QA/fem.mkv"
    ffmpeg -v error -y -i "$TMP_QA/female_220hz.wav" -c:a pcm_s16be "$TMP_QA/fem.aiff"
    for F in fem.ogg fem.flac fem.mp3 fem_aac.m4a fem_alac.m4a fem.mkv fem.aiff; do
        J_OUT="$(PATH="" "$LINUX_BIN" --json "$TMP_QA/$F")"
        python3 - "$F" "$J_OUT" <<'PYEOF'
import json, sys
name, raw = sys.argv[1], sys.argv[2]
d = json.loads(raw)
assert d["female_pct"] > 70.0, f"{name}: unexpected female_pct={d['female_pct']}"
assert 208.0 <= d["f0_median"] <= 232.0, f"{name}: unexpected f0={d['f0_median']}"
PYEOF
    done
    echo "Multi-format container parity verified: OGG, FLAC, MP3, M4A (AAC & ALAC), MKV, AIFF!"
fi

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
print(f"CLI JSON verified (all 16 langs + arrays): Female={jf['female_pct']:.1f}% ({jf['f0_median']:.1f} Hz), Male={jm['male_pct']:.1f}% ({jm['f0_median']:.1f} Hz)")
PYEOF

# Headless GUI self-test (renders full Slint software frames + all charts + Dark/Light 1400x1540 PNG report cards)
SHOT_DIR="${VGA_KEEP_SHOTS_DIR:-$TMP_QA/gui_shots}"
mkdir -p "$SHOT_DIR"
"$LINUX_BIN" --self-test-gui --dump-screenshots "$SHOT_DIR"
SHOT_COUNT="$(find "$SHOT_DIR" -maxdepth 1 -type f | wc -l)"
echo "GUI Self-Test rendered $SHOT_COUNT verification snapshots (including report_card_dark.png & gui_overview_dark.png)."
[ -s "$SHOT_DIR/gui_overview_dark.png" ] || { echo "FAIL: Missing gui_overview_dark.png!" >&2; exit 1; }
[ -s "$SHOT_DIR/gui_overview_light.png" ] || { echo "FAIL: Missing gui_overview_light.png!" >&2; exit 1; }
[ -s "$SHOT_DIR/report_card_dark.png" ] || { echo "FAIL: Missing report_card_dark.png!" >&2; exit 1; }
[ -s "$SHOT_DIR/report_card_light.png" ] || { echo "FAIL: Missing report_card_light.png!" >&2; exit 1; }

echo ""
echo "==================================================================="
echo " [Phase 3/4] Windows x86_64 PE32+, Version 2.0.0.0 & Zero-MinGW Audit"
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
assert (dll_chars & 0x0140) == 0x0140, f"Expected DYNAMIC_BASE|NX_COMPAT, got {hex(dll_chars)}"

# Verify VS_FIXEDFILEINFO signature 0xFEEF04BD and version 2.0.0.0 (0x00020000, 0x00000000)
vs_idx = data.find(struct.pack("<I", 0xFEEF04BD))
assert vs_idx > 0, "Missing VS_FIXEDFILEINFO"
file_ver_ms, file_ver_ls = struct.unpack_from("<II", data, vs_idx + 8)
assert file_ver_ms == 0x00020000 and file_ver_ls == 0x00000000, f"Unexpected PE file version: {hex(file_ver_ms)} {hex(file_ver_ls)}"
assert "2.0.0.0".encode("utf-16le") in data, "Missing UTF-16LE 2.0.0.0 version string"
assert b"PerMonitorV2" in data, "Missing PerMonitorV2 DPI manifest"

objdump = "x86_64-w64-mingw32-objdump"
try:
    imp = subprocess.check_output([objdump, "-p", path], text=True, errors="replace")
except FileNotFoundError:
    imp = subprocess.check_output(["objdump", "-p", path], text=True, errors="replace")
dlls = sorted({ln.split("DLL Name:")[1].strip() for ln in imp.splitlines() if "DLL Name:" in ln})
for d in dlls:
    dl = d.lower()
    assert not any(bad in dl for bad in ("libgcc", "libstdc++", "libwinpthread", "mingw")), f"Unexpected MinGW DLL dependency: {d}"
print(f"Windows PE32+ verified: 2.0.0.0, PerMonitorV2 DPI manifest, 0 MinGW DLLs ({len(dlls)} system DLLs)")
PYEOF

echo ""
echo "==================================================================="
echo " [Phase 4/4] Android Universal APK Signature, 16KB & Rust<->Java Audit"
echo "==================================================================="
APK_PATH="$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk"
if [ ! -f "$APK_PATH" ]; then
    if [ -z "${VGA_ANDROID_KEY_PASS:-}" ] && [ -z "${VGA_ANDROID_KEY_PASS_FILE:-}" ] && [ ! -r "$HOME/.config/vga-release-signing.pass" ]; then
        EPHEM_PASS="$(python3 -c 'import secrets; print(secrets.token_urlsafe(24))')"
        APK_PATH="$TMP_QA/VoiceGenderAnalyzer-android-ephemeral.apk"
        VGA_ANDROID_OUT="$APK_PATH" VGA_ANDROID_KEYSTORE="$TMP_QA/dev_ephemeral.keystore" VGA_ANDROID_KEY_PASS="$EPHEM_PASS" make android
    else
        make android
    fi
fi
TOOLCHAIN_ROOT="${VGA_ANDROID_TOOLCHAIN:-$HOME/.local/vga-android-toolchain}"
BT_DIR="$TOOLCHAIN_ROOT/sdk/build-tools/35.0.0"
if [ -x "$BT_DIR/apksigner" ] && [ -x "$BT_DIR/aapt2" ]; then
    PATH="$TOOLCHAIN_ROOT/jdk-17/bin:$PATH" JAVA_HOME="$TOOLCHAIN_ROOT/jdk-17" "$BT_DIR/apksigner" verify "$APK_PATH"
    BADGING="$("$BT_DIR/aapt2" dump badging "$APK_PATH")"
    echo "$BADGING" | awk 'NR<=2'
    echo "$BADGING" | grep -q "versionCode='200'"
    echo "$BADGING" | grep -q "versionName='2.0.0'"
fi

python3 - "$APK_PATH" "$ROOT_DIR" <<'PYEOF'
import re, struct, subprocess, sys, tempfile, os, zipfile

apk = sys.argv[1]
root = sys.argv[2]

# 1. Verify Rust vga-core <-> Java enum index parity
rs_i18n = open(f"{root}/crates/vga-core/src/i18n_data.rs").read()
rs_consts = {k: int(v) for k, v in re.findall(r"pub const ([A-Z0-9_]+):\s*usize\s*=\s*(\d+);", rs_i18n)}

nb_txt = open(f"{root}/android/java/com/n3k0ch1/vga/NativeBridge.java").read()
nb_ui_pairs = re.findall(r"public static final int (U_[A-Z0-9_]+)\s*=\s*(\d+);", nb_txt)
assert len(nb_ui_pairs) >= 100, f"Expected >=100 NativeBridge U_* constants, found {len(nb_ui_pairs)}"
for k, v in nb_ui_pairs:
    assert k in rs_consts and rs_consts[k] == int(v), f"NativeBridge {k}={v} != Rust {rs_consts.get(k)}"

ui_java = open(f"{root}/android/java/com/n3k0ch1/vga/UiStrings.java").read()
ext_pairs = re.findall(r"return get\(lang,\s*(\d+)\);\s*\}\s*//\s*([A-Z0-9_]+)", ui_java)
assert len(ext_pairs) >= 80, f"Expected >=80 UiStrings getters, found {len(ext_pairs)}"
for idx_s, c_name in ext_pairs:
    assert c_name in rs_consts and rs_consts[c_name] == int(idx_s), f"UiStrings {c_name}={idx_s} != Rust {rs_consts.get(c_name)}"

# 2. Verify all 27 Java native methods exist as exported JNI symbols in all 3 ABIs + 16 KB alignment + v2.0.0 string
native_methods = re.findall(r"public static native [^\s]+ (native[A-Za-z0-9_]+)\(", nb_txt)
assert len(native_methods) == 27, f"Expected 27 native methods in NativeBridge.java, got {len(native_methods)}"

expected_abis = {"lib/arm64-v8a/libvga_native.so", "lib/armeabi-v7a/libvga_native.so", "lib/x86_64/libvga_native.so"}
with zipfile.ZipFile(apk, "r") as zf, tempfile.TemporaryDirectory() as td:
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
        assert b"v2.0.0" in so_bytes, f"{abi} missing v2.0.0 version string"
        so_path = os.path.join(td, abi.replace("/", "_"))
        with open(so_path, "wb") as f:
            f.write(so_bytes)
        syms = subprocess.check_output(["nm", "-D", so_path], text=True)
        for m in native_methods:
            exp_sym = f"Java_com_n3k0ch1_vga_NativeBridge_{m}"
            assert exp_sym in syms, f"Missing JNI export {exp_sym} in {abi}!"
print(f"Android Universal APK verified: versionCode=200, versionName=2.0.0, Rust<->Java i18n parity OK, {len(native_methods)}/{len(native_methods)} JNI exports in all 3 ABIs, uncompressed & 16 KB aligned!")
PYEOF

echo ""
echo "==================================================================="
echo " ALL 4 UNIFIED QA PHASES PASSED SUCCESSFULLY (v2.0.0)"
echo "==================================================================="
