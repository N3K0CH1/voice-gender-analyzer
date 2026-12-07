#!/usr/bin/env python3
"""Exports standalone IDE-ready platform workspaces (source_linux, source_win, source_android)
from the unified Voice Gender & Acoustic Analyzer v1.5.1 monorepo."""
import json
import os
import shutil
import stat
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def copy_tree_clean(src: Path, dst: Path, ignore_names=None):
    ignore_set = set(ignore_names or [])
    if dst.exists():
        shutil.rmtree(dst)
    dst.parent.mkdir(parents=True, exist_ok=True)

    def _ignore(_dir, names):
        out = []
        for n in names:
            if n in ignore_set or n.endswith(".keystore") or n.endswith(".jks") or n == "__pycache__":
                out.append(n)
        return out

    shutil.copytree(src, dst, ignore=_ignore)


def make_executable(p: Path):
    p.chmod(p.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def sync_common_docs(dst_ws: Path):
    for fname in ("LICENSE", "NOTICE", "CHANGELOG.md"):
        src_f = ROOT / fname
        if src_f.exists():
            shutil.copy2(src_f, dst_ws / fname)
    src_docs = ROOT / "docs"
    if src_docs.exists():
        copy_tree_clean(src_docs, dst_ws / "docs")


def export_linux():
    ws = ROOT / "source_linux"
    ws.mkdir(parents=True, exist_ok=True)
    for stale in ("src", "core", "desktop", "build", "VoiceGenderAnalyzer-linux-x86_64"):
        p = ws / stale
        if p.is_dir():
            shutil.rmtree(p)
        elif p.exists():
            p.unlink()

    copy_tree_clean(ROOT / "core", ws / "core")
    copy_tree_clean(ROOT / "desktop" / "ui", ws / "desktop" / "ui")
    copy_tree_clean(ROOT / "desktop" / "linux", ws / "desktop" / "linux")
    sync_common_docs(ws)

    (ws / "scripts").mkdir(parents=True, exist_ok=True)
    build_sh = (ROOT / "scripts" / "build_linux.sh").read_text(encoding="utf-8")
    old_lin = 'OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/VoiceGenderAnalyzer-linux-x86_64}"'
    assert old_lin in build_sh, "Expected VGA_LINUX_OUT line in build_linux.sh"
    build_sh = build_sh.replace(
        old_lin,
        'OUT="${VGA_LINUX_OUT:-${ROOT_DIR}/build/VoiceGenderAnalyzer-linux-x86_64}"',
    )
    (ws / "scripts" / "build.sh").write_text(build_sh, encoding="utf-8")
    make_executable(ws / "scripts" / "build.sh")

    (ws / "Makefile").write_text(
        ".PHONY: all run clean\n\n"
        "all:\n\tbash scripts/build.sh\n\n"
        "run: all\n\t./build/VoiceGenderAnalyzer-linux-x86_64\n\n"
        "clean:\n\trm -rf build\n",
        encoding="utf-8",
    )

    (ws / ".vscode").mkdir(parents=True, exist_ok=True)
    c_props = {
        "version": 4,
        "configurations": [
            {
                "name": "Linux GCC x64",
                "includePath": [
                    "${workspaceFolder}/core",
                    "${workspaceFolder}/core/third_party",
                    "${workspaceFolder}/desktop/ui",
                    "${workspaceFolder}/desktop/linux",
                ],
                "defines": ["VGA_LINUX_SYMVERS"],
                "compilerPath": "/usr/bin/gcc",
                "cStandard": "gnu11",
                "intelliSenseMode": "linux-gcc-x64",
            }
        ],
    }
    (ws / ".vscode" / "c_cpp_properties.json").write_text(
        json.dumps(c_props, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Exported standalone Linux workspace -> {ws}")


def export_windows():
    ws = ROOT / "source_win"
    ws.mkdir(parents=True, exist_ok=True)
    for stale in ("src", "include", "core", "desktop", "build"):
        if (ws / stale).exists():
            shutil.rmtree(ws / stale)

    copy_tree_clean(ROOT / "core", ws / "core")
    copy_tree_clean(ROOT / "desktop" / "ui", ws / "desktop" / "ui")
    copy_tree_clean(ROOT / "desktop" / "win", ws / "desktop" / "win")
    sync_common_docs(ws)

    (ws / "scripts").mkdir(parents=True, exist_ok=True)
    for stale_s in ("build_pe.py", "gen_idata.py", "build_win_pe.py", "gen_win_idata.py"):
        if (ws / "scripts" / stale_s).exists():
            (ws / "scripts" / stale_s).unlink()

    shutil.copy2(ROOT / "scripts" / "gen_win_idata.py", ws / "scripts" / "gen_win_idata.py")
    pe_py = (ROOT / "scripts" / "build_win_pe.py").read_text(encoding="utf-8")
    old_win = 'out_exe = pathlib.Path(os.environ.get("VGA_WIN_OUT", str(base_dir / "VoiceGenderAnalyzer-windows-x86_64.exe")))'
    assert old_win in pe_py, "Expected VGA_WIN_OUT line in build_win_pe.py"
    pe_py = pe_py.replace(
        old_win,
        'out_exe = pathlib.Path(os.environ.get("VGA_WIN_OUT", str(base_dir / "build" / "VoiceGenderAnalyzer-windows-x86_64.exe")))',
    )
    (ws / "scripts" / "build_pe.py").write_text(pe_py, encoding="utf-8")
    make_executable(ws / "scripts" / "build_pe.py")

    (ws / "Makefile").write_text(
        ".PHONY: all clean\n\n"
        "all:\n\tpython3 scripts/build_pe.py\n\n"
        "clean:\n\trm -rf build\n",
        encoding="utf-8",
    )

    (ws / ".vscode").mkdir(parents=True, exist_ok=True)
    c_props = {
        "version": 4,
        "configurations": [
            {
                "name": "Windows x64 Freestanding Cross-Build",
                "includePath": [
                    "${workspaceFolder}/desktop/win/win_inc",
                    "${workspaceFolder}/core",
                    "${workspaceFolder}/core/third_party",
                    "${workspaceFolder}/desktop/ui",
                    "${workspaceFolder}/desktop/win",
                ],
                "defines": [],
                "compilerPath": "/usr/bin/gcc",
                "compilerArgs": ["-mabi=ms", "-ffreestanding", "-nostdinc"],
                "cStandard": "gnu11",
                "intelliSenseMode": "linux-gcc-x64",
            }
        ],
    }
    (ws / ".vscode" / "c_cpp_properties.json").write_text(
        json.dumps(c_props, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Exported standalone Windows workspace -> {ws}")


def export_android():
    ws = ROOT / "source_android"
    ws.mkdir(parents=True, exist_ok=True)
    for stale in ("app", "core", "android", "build"):
        if (ws / stale).exists():
            shutil.rmtree(ws / stale)

    copy_tree_clean(ROOT / "core", ws / "core")
    copy_tree_clean(ROOT / "android", ws / "android", ignore_names={"build"})
    sync_common_docs(ws)

    (ws / "scripts").mkdir(parents=True, exist_ok=True)
    apk_sh = (ROOT / "scripts" / "build_android_apk.sh").read_text(encoding="utf-8")
    apk_sh = (
        apk_sh.replace(
            'OUT_APK="${VGA_ANDROID_OUT:-$ROOT_DIR/VoiceGenderAnalyzer-android-universal.apk}"',
            'mkdir -p "$ROOT_DIR/build"\nOUT_APK="${VGA_ANDROID_OUT:-$ROOT_DIR/build/VoiceGenderAnalyzer-android-universal.apk}"',
        )
        .replace(
            'KEYSTORE="${VGA_ANDROID_KEYSTORE:-$AND_DIR/vga_release.keystore}"',
            'KEYSTORE="${VGA_ANDROID_KEYSTORE:-$ROOT_DIR/signing/vga_release.keystore}"',
        )
        .replace("setup_android_toolchain.sh", "setup_toolchain.sh")
        .replace("generate_android_icons.py", "generate_icons.py")
    )
    (ws / "scripts" / "build_apk.sh").write_text(apk_sh, encoding="utf-8")
    shutil.copy2(ROOT / "scripts" / "setup_android_toolchain.sh", ws / "scripts" / "setup_toolchain.sh")
    shutil.copy2(ROOT / "scripts" / "generate_android_icons.py", ws / "scripts" / "generate_icons.py")
    make_executable(ws / "scripts" / "build_apk.sh")
    make_executable(ws / "scripts" / "setup_toolchain.sh")

    (ws / "Makefile").write_text(
        ".PHONY: all toolchain icons clean\n\n"
        "all:\n\tbash scripts/build_apk.sh\n\n"
        "toolchain:\n\tbash scripts/setup_toolchain.sh\n\n"
        "icons:\n\tpython3 scripts/generate_icons.py android/res\n\n"
        "clean:\n\trm -rf build android/build\n",
        encoding="utf-8",
    )

    (ws / ".vscode").mkdir(parents=True, exist_ok=True)
    c_props = {
        "version": 4,
        "configurations": [
            {
                "name": "Android NDK JNI",
                "includePath": [
                    "${workspaceFolder}/core",
                    "${workspaceFolder}/core/third_party",
                    "${workspaceFolder}/android/jni",
                    "${env:HOME}/.local/vga-android-toolchain/sdk/ndk/*/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/include",
                ],
                "defines": ["__ANDROID__", "_GNU_SOURCE", "_FILE_OFFSET_BITS=64"],
                "cStandard": "c99",
                "intelliSenseMode": "linux-clang-arm64",
            }
        ],
    }
    (ws / ".vscode" / "c_cpp_properties.json").write_text(
        json.dumps(c_props, indent=2) + "\n", encoding="utf-8"
    )
    (ws / ".vscode" / "settings.json").write_text(
        json.dumps({"java.project.sourcePaths": ["android/java"]}, indent=2) + "\n",
        encoding="utf-8",
    )
    and_tasks = {
        "version": "2.0.0",
        "tasks": [
            {
                "label": "Build Android Universal APK",
                "type": "shell",
                "command": "bash",
                "args": ["scripts/build_apk.sh"],
                "options": {"cwd": "${workspaceFolder}"},
                "group": {"kind": "build", "isDefault": True},
                "problemMatcher": [],
            },
            {
                "label": "Setup Android Toolchain",
                "type": "shell",
                "command": "bash",
                "args": ["scripts/setup_toolchain.sh"],
                "options": {"cwd": "${workspaceFolder}"},
                "problemMatcher": [],
            },
            {
                "label": "Regenerate Icons",
                "type": "shell",
                "command": "python3",
                "args": ["scripts/generate_icons.py", "android/res"],
                "options": {"cwd": "${workspaceFolder}"},
                "problemMatcher": [],
            },
            {
                "label": "Clean Build",
                "type": "shell",
                "command": "rm -rf build android/build",
                "options": {"cwd": "${workspaceFolder}"},
                "problemMatcher": [],
            },
        ],
    }
    (ws / ".vscode" / "tasks.json").write_text(json.dumps(and_tasks, indent=2) + "\n", encoding="utf-8")
    print(f"Exported standalone Android workspace -> {ws}")


if __name__ == "__main__":
    export_linux()
    export_windows()
    export_android()
