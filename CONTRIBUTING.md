# Contributing to Voice Gender & Acoustic Analyzer

Thank you for your interest in contributing! This guide covers setting up the unified Rust + Slint workspace, running the automated QA suite, and submitting clean pull requests.

## Architecture Overview

The repository is a single Cargo workspace (`Cargo.toml`) serving **Linux**, **Windows**, and **Android** from `main`:

- [`crates/vga-tokens/`](crates/vga-tokens/) — Zero-`unsafe` build-time design-token compiler (`tokens.toml` → Rust & Slint constants for 5 Studio Atmospheres, Porcelain Light, WCAG AAA High Contrast, typography, and SIL OFL 1.1 font notices).
- [`crates/vga-core/`](crates/vga-core/) — Zero-`unsafe` 5-pillar psychoacoustic DSP engine (`realfft`), hardened pure-Rust container sanitizers & decoders, coaching engine, packed 16-language i18n, and WAV/PNG encoders.
- [`crates/vga-icon/`](crates/vga-icon/) — Zero-`unsafe`, zero-dependency procedural studio icon rasterizer (RGBA, multi-size Windows ICO, Android adaptive PNGs).
- [`crates/vga-charts/`](crates/vga-charts/) — Zero-`unsafe` `tiny-skia` + `parley` + `swash` HiDPI chart & `1400×1540` PNG report card renderer.
- [`crates/vga-app/`](crates/vga-app/) — Shared lock-free audio state (Linux `dlopen` PulseAudio/ALSA + Windows/macOS `cpal`), atomic `settings.ini` persistence, 5-take session ring, and offline `ffmpeg` fallback.
- [`crates/vga-ui/`](crates/vga-ui/) — Shared Desktop + Android Slint 1.19 declarative UI (`ui/`), `tiny-skia` vector-rasterized icon atlas (`icons.rs`), Rust-resolved `Theme` sync (`theme_sync.rs`), `PlatformHost` trait, `ChartCache`, `ShortcutRouter`, and typed `StudioController`.
- [`crates/vga-gpu/`](crates/vga-gpu/) — Modular 3-layer OpenGL ES 3.0 / Desktop GL 3.3 shader pipeline (`glow 0.18`, 6 external GLSL shaders in `src/shaders/`).
- [`crates/vga-desktop/`](crates/vga-desktop/) — Thin Desktop host (Linux X11/Wayland, Windows DWM/Win32, macOS CoreAudio, CLI, headless GUI self-test).
- [`crates/vga-android/`](crates/vga-android/) + [`android/`](android/) — Thin Android `NativeActivity` Rust bridge (`jni 0.22`) + 5-class zero-Gradle Java OS service shim.
- [`crates/vga-qa/`](crates/vga-qa/) — Native Rust parallel ELF64, PE32+ (`.rsrc`), and 3-APK ZIP/signature QA verifier.

## Development Prerequisites

- **Rust:** Uses the toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (workspace MSRV `1.96`).
- **Linux system headers:** `libfontconfig1-dev` and `pkg-config` (Debian/Ubuntu) or `fontconfig-devel` and `pkgconf` (Fedora).
- **Optional cross-build tools:**
  - `zig` (`0.17+`) for `GLIBC <= 2.28` portable Linux release builds (`make linux`).
  - `gcc-mingw-w64-x86-64` and `binutils-mingw-w64-x86-64` for Windows cross-builds (`make windows`).
  - `make toolchain` for the self-contained user-space JDK 17 + Android SDK 35 + NDK r30 toolchain (`make android`).

## Running Checks & Tests

```bash
# Fast workspace checks (i18n codegen, Clippy -D warnings, full unit/security & feature-matrix tests)
make test-core

# Full 4-phase automated QA across Linux, Windows, and all 3 Android APKs
make test
```

## Adding or Improving Translations

All 16 languages live as structured JSON catalogs under [`crates/vga-core/i18n/`](crates/vga-core/i18n/) (with `UiStrings` mappings in `ui_strings_manifest.json`). After editing any JSON catalog or manifest, regenerate and verify all generated Rust & Slint files:

```bash
python3 scripts/gen_i18n.py
python3 scripts/gen_i18n.py --check
```

## Project Invariants

Please preserve these core guarantees in every PR:

1. **Zero `unsafe` in Core Crates:** `vga-tokens`, `vga-core`, `vga-icon`, `vga-charts`, and `vga-qa` must remain 100% safe Rust (`#![forbid(unsafe_code)]` / zero `unsafe` blocks).
2. **100% Offline & Private:** No network calls, telemetry, or Android `INTERNET` permissions.
3. **Zero Warnings:** `cargo clippy --workspace --all-targets -- -D warnings` (plus Windows/Android targets) and `javac -Xlint:all,-serial,-options -Werror` must pass cleanly.
4. **Portability:** Linux release binaries must maintain `GLIBC <= 2.28` with zero `libasound.so.2` `DT_NEEDED` or `RPATH`; Windows binaries must have zero MinGW DLL dependencies; Android APKs must keep `16 KB` alignment and zero-Gradle builds.

## License & Attribution

All contributions are licensed under the **GNU General Public License v3.0 (`GPL-3.0`)** with the original author attribution and origin-marking terms in [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE) (`Copyright (C) 2026 N3K0CH1`).
