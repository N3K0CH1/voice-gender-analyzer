<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/banner-github-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/banner-github-light.png">
  <img alt="Voice Gender & Acoustic Analyzer — Vocal Core v3.0 Optical Kinetic Studio" src="docs/screenshots/banner-github-dark.png" width="100%">
</picture>

<br><br>

[![Release v3.2.4](https://img.shields.io/badge/Release-v3.2.4-7c5cff?style=flat-square)](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.4)
[![CI](https://img.shields.io/github/actions/workflow/status/N3K0CH1/voice-gender-analyzer/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/N3K0CH1/voice-gender-analyzer/actions/workflows/ci.yml)
[![Security Audit](https://img.shields.io/github/actions/workflow/status/N3K0CH1/voice-gender-analyzer/security.yml?branch=main&label=Security_Audit&style=flat-square)](https://github.com/N3K0CH1/voice-gender-analyzer/actions/workflows/security.yml)
[![Downloads](https://img.shields.io/github/downloads/N3K0CH1/voice-gender-analyzer/total?color=3b82f6&style=flat-square)](https://github.com/N3K0CH1/voice-gender-analyzer/releases)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-2563eb?style=flat-square)](LICENSE)
![100% Offline · Zero Telemetry](https://img.shields.io/badge/Privacy-100%25_Offline_%C2%B7_Zero_Telemetry-10b981?style=flat-square)
![16 Languages](https://img.shields.io/badge/Localization-16_Languages-f59e0b?style=flat-square)
![Rust + Slint 1.19](https://img.shields.io/badge/Engine-Rust_%2B_Slint_1.19-ec4899?style=flat-square)

<br>

**3-layer OpenGL Optical Kinetic Acoustic Studio · Voice Journey Observatory · Focus Mirror · WCAG AAA High Contrast · Privacy-Gated Coaching**

[**Downloads**](#direct-binary-downloads) · [**Visual Tour**](#visual-feature-tour) · [**5-Pillar Engine**](#5-pillar-psychoacoustic-dsp-architecture) · [**Security & Privacy**](#security-privacy-and-verification) · [**CLI & Shortcuts**](#keyboard-shortcuts-and-cli-automation) · [**Build & Contribute**](#build-from-source)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/hero-desktop-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/hero-desktop-light.png">
  <img alt="Voice Gender & Acoustic Analyzer — Vocal Core v3.2.4" src="docs/screenshots/hero-desktop-dark.png" width="100%">
</picture>

<br>

| :lock: 100% Offline & Private | :studio_microphone: 5-Pillar Psychoacoustics | :sparkles: Optical Kinetic Studio v3 | :shield: Verified Supply Chain |
| :--- | :--- | :--- | :--- |
| Zero cloud uploads, zero accounts, zero telemetry. Android APKs declare `0` `INTERNET` permissions and disable cloud backup. | Models **Pitch (`F0`)**, **Vocal Tract (`VTL`)**, **Vowels (`F1`/`F2`)**, **Softness (`H1-H2`/`HNR`)**, and **Sibilants (`CoG`)** with dynamic SNR & bandwidth weighting. | 3-layer Desktop OpenGL shaders + zero-`unsafe` CPU canvas fallback, 5 Studio Atmospheres, **Voice Journey Observatory**, **Focus Mirror**, `Ctrl+K` Command Palette & WCAG AAA High Contrast. | Signed releases with `SHA256SUMS.txt`, GitHub Build Provenance Attestations, `cargo-audit`, `cargo-deny`, and automated `vga-qa` binary verification. |

> [!TIP]
> **Adaptive Theme Preview:** Both the header banner and hero studio showcase above automatically switch between **Obsidian Dark** and **Porcelain Light** to match your GitHub theme. Coaching advice remains hidden until you explicitly choose a Voice Goal (`Female`, `Male`, or `Nonbinary`).

---

## Direct Binary Downloads

All three platforms are built from the **Unified Multi-Platform Rust + Slint Monorepo (`v3.2.4`)** on `main`, sharing one zero-`unsafe` [`crates/vga-core/`](crates/vga-core/) 5-pillar psychoacoustic engine, one [`crates/vga-tokens/`](crates/vga-tokens/) design-token & contrast compiler, one [`crates/vga-charts/`](crates/vga-charts/) HiDPI chart & report-card renderer, one modular [`crates/vga-gpu/`](crates/vga-gpu/) OpenGL shader pipeline, and one shared [`crates/vga-ui/`](crates/vga-ui/) mobile-adaptive Slint UI:

| Platform | Platform Source | Direct `v3.2.4` Binary Download | Size | Runtime & System Requirements |
| :--- | :--- | :--- | :---: | :--- |
| **Linux (`x86_64`)** | [`vga-desktop`](crates/vga-desktop/) + [`vga-gpu`](crates/vga-gpu/) + [`vga-ui`](crates/vga-ui/) + [`vga-app`](crates/vga-app/) + [`vga-charts`](crates/vga-charts/) + [`vga-core`](crates/vga-core/) | [**`VoiceGenderAnalyzer-linux-x86_64`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-linux-x86_64) | `31.4 MB` | Portable `GLIBC <= 2.28` (`x86_64`); X11 or Wayland (`--wayland`); 3-layer OpenGL (`glow`) + FemtoVG + Software fallback; runtime-`dlopen` PulseAudio/PipeWire-first + ALSA fallback (`0` `libasound.so.2` `DT_NEEDED`, `0` RPATH) |
| **Windows (`x86_64`)** | [`vga-desktop`](crates/vga-desktop/) + [`vga-gpu`](crates/vga-gpu/) + [`vga-ui`](crates/vga-ui/) + [`vga-app`](crates/vga-app/) + [`vga-charts`](crates/vga-charts/) + [`vga-core`](crates/vga-core/) | [**`VoiceGenderAnalyzer-windows-x86_64.exe`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-windows-x86_64.exe) | `26.4 MB` | Windows 10 / 11 (`x64`); standalone `PerMonitorV2` HiDPI PE32+ executable with frameless / DWM dark titlebar & 4-size Optical Harmonic Prism RGBA icon (`0` MinGW DLLs) |
| **Android (`arm64-v8a`, Recommended)** | [`vga-android`](crates/vga-android/) + [`android/`](android/) + shared [`vga-ui`](crates/vga-ui/) & [`vga-core`](crates/vga-core/) | [**`VoiceGenderAnalyzer-android-arm64-v8a.apk`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-android-arm64-v8a.apk) | `28.1 MB` | Android 7.0 – 15+ (`API 24–35`); 64-bit ARM phones & tablets; Skia OpenGL + Slint; `16 KB` page-aligned; GrapheneOS-ready (`0` internet permissions) |
| **Android (`x86_64`)** | [`vga-android`](crates/vga-android/) + [`android/`](android/) + shared [`vga-ui`](crates/vga-ui/) & [`vga-core`](crates/vga-core/) | [**`VoiceGenderAnalyzer-android-x86_64.apk`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-android-x86_64.apk) | `34.1 MB` | Android `x86_64` Chromebooks & emulators (`API 24–35`); `16 KB` page-aligned (`0` internet permissions) |
| **Android (`Universal`)** | [`vga-android`](crates/vga-android/) + [`android/`](android/) + shared [`vga-ui`](crates/vga-ui/) & [`vga-core`](crates/vga-core/) | [**`VoiceGenderAnalyzer-android-universal.apk`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-android-universal.apk) | `61.8 MB` | Combined `arm64-v8a` + `x86_64` APK (`API 24–35`); `16 KB` page-aligned (`0` internet permissions) |

**Quick Start — Linux (`x86_64`) & Android (`adb`):**

```bash
# Linux (x86_64) — portable single-file Rust + Slint binary (GLIBC <= 2.28)
curl -fLO https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-linux-x86_64
chmod +x VoiceGenderAnalyzer-linux-x86_64 && ./VoiceGenderAnalyzer-linux-x86_64

# Android (arm64-v8a — recommended for modern phones; or use universal APK)
curl -fLO https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/VoiceGenderAnalyzer-android-arm64-v8a.apk
adb install -r VoiceGenderAnalyzer-android-arm64-v8a.apk
```

<details>
<summary><strong>Verify Checksums &amp; GitHub Build Provenance Attestations</strong> — click to expand</summary>
<br>

Every official release on the [**GitHub Release `v3.2.4` Page**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.4) ships with `SHA256SUMS.txt`, full license notices (`LICENSE`, `NOTICE`, `OFL-*.txt`), and verifiable SLSA Build Provenance Attestations (full release history in [`CHANGELOG.md`](CHANGELOG.md)):

```bash
# Verify SHA-256 checksum
curl -fLO https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v3.2.4/SHA256SUMS.txt
sha256sum -c SHA256SUMS.txt --ignore-missing

# Verify cryptographic GitHub Build Provenance Attestation (requires `gh` CLI)
gh attestation verify VoiceGenderAnalyzer-linux-x86_64 --owner N3K0CH1
gh attestation verify VoiceGenderAnalyzer-android-arm64-v8a.apk --owner N3K0CH1
```
</details>

---

## Visual Feature Tour

### Desktop Studio — Vocal Core v3 Optical Kinetic Studio, Observatory & Live Microphone (`Linux` · `Windows`)

Explore the **Vocal Core v3** Optical Kinetic workspace rendered with a **3-layer hardware-accelerated OpenGL pipeline (`glow`) + Slint 1.19 + `tiny-skia` + `parley`/`swash`** (with full-parity zero-`unsafe` CPU canvas fallbacks, **5 Studio Atmospheres**, **Obsidian Dark / Porcelain Light**, **WCAG AAA High Contrast**, and **Reduced Motion**): **Overview & 5-Corner Voice Profile Radar** (with frameless unified chrome, collapsible Vocal Rail, spectrum target zone, multi-take `Δ %` / `Δ F0` / `Δ VTL` progress chips, and 16-language switching), **Focus Mirror** (distraction-free reactive Vocal Core orb + 3+2 acoustic satellites), **Voice Journey Observatory** (multi-take constellation map with pinnable A/B baseline and breakthrough markers), **Real-Time Live Microphone Studio** (24-LED dBFS meter, live Pitch Ribbon, target pitch wash, and guided passages), plus dedicated **Coaching**, **Pitch**, **Resonance**, **Details**, **Settings**, and **`Ctrl+K` Command Palette** views.

<p align="center">
  <img src="docs/screenshots/desktop-analytics-grid.png" alt="Desktop Vocal Core v3: Focus Mirror, Voice Journey Observatory, Live Studio, and Pitch & Coaching Analytics (v3.2.4)" width="100%">
</p>

<br>

### Android Mobile Studio — Unified Rust + Slint UI, Skia OpenGL & Adaptive Layouts

Powered by the **exact same shared Rust + Slint UI ([`crates/vga-ui/`](crates/vga-ui/))**, [`crates/vga-tokens/`](crates/vga-tokens/) design system, [`crates/vga-charts/`](crates/vga-charts/) renderer, and pure-Rust [`crates/vga-core/`](crates/vga-core/) DSP engine via [`crates/vga-android/`](crates/vga-android/) (`backend-android-activity-06` + `renderer-skia-opengl`, uncompressed `16 KB` page-aligned `libvga_native.so` for Android 15+ and GrapheneOS):

<p align="center">
  <img src="docs/screenshots/android-showcase.png" alt="Android Unified Rust + Slint Mobile Studio: Overview, Focus Mirror, and Live Microphone Studio (v3.2.4)" width="100%">
</p>

- **Full Feature Parity with Desktop Studio:** Identical Optical Kinetic surfaces, 5 Studio Atmospheres, WCAG AAA High Contrast, 5-Corner Voice Profile Radar, Voice Journey Observatory (`up to 5 takes` with pinnable A/B baseline), Focus Mirror, 24-LED Live Signal Meter, Privacy-Gated Coaching Roadmap, `1400×1540` PNG Report Card export, and instant 16-language switching.
- **Mobile-Adaptive Layouts, Mic Mode & Save/Share Exports:** Automatically adapts between phone portrait (`< 600 dp`, bottom navigation bar, stacked narrow-phone pills, safe-area cutout insets, Android 14/15 predictive-back handling) and tablet/landscape (`>= 600 dp`) layouts, with OS **Voice Filter vs. Raw/Studio** mic mode selection (avoiding double-denoising) and a 1-tap **Save / Share** toggle inside the Export menu.
- **Zero-Copy FD Pipeline & Thin Java Platform Shim:** Hands off seekable `AssetFileDescriptor` file descriptors directly to Rust (`nativeOnAudioFd`) with fast 64-byte header probing (instant `MediaCodec` fallback for M4A/Opus/video without heap spikes), caches raw/boosted playback buffers once per clip, bundles `LICENSE` + `NOTICE` + `OFL-*.txt` under `assets/licenses/`, and declares only optional `RECORD_AUDIO` in [`android/AndroidManifest.xml`](android/AndroidManifest.xml) (`android:allowBackup="false"`, `android:dataExtractionRules="@xml/data_extraction_rules"`).

<details>
<summary><strong>1-Click High-Resolution Studio Report Card (<code>1400×1540</code> PNG Export)</strong> — click to expand</summary>
<br>

Export self-contained visual report cards (`1400×1540` PNG), normalized `44.1 kHz` WAV recordings, localized Markdown reports with coaching drills (`.md`), or complete structured metrics (`.json`) in milliseconds on a background thread:

<p align="center">
  <img src="docs/screenshots/report-card-preview.png" alt="Exported 1400x1540 PNG Studio Report Card (v3.2.4)" width="74%">
</p>
</details>

---

## 5-Pillar Psychoacoustic DSP Architecture

Unlike simplistic pitch-only meters that misclassify bright baritones or warm contraltos, **Voice Gender & Acoustic Analyzer** models human voice perception across **five orthogonal acoustic dimensions**, dynamically weighted by signal-to-noise ratio (`SNR`), modal voiced frame count, and effective audio bandwidth:

```mermaid
flowchart LR
    A["Audio Input (WAV / MP3 / FLAC / OGG / M4A / MKV / AIFF / Live Mic)"] --> B["Blackman-Sinc Resampler & 70 Hz HP Conditioning"]
    B --> C["Silence/Hum Guard & Adaptive Room Gate (0.70x / 1.00x / 1.45x)"]
    C --> P1["Pillar 1: Pitch F0 (38% Weight) - YIN + Subharmonic Guard"]
    C --> P2["Pillar 2: Vocal Tract / VTL (24% Weight) - LPC Formants F3 & F4"]
    C --> P3["Pillar 3: Vowel Brightness (14% Weight) - Open F1 & Front F2"]
    C --> P4["Pillar 4: Vocal Softness (12% Weight) - Goertzel H1-H2 & HNR"]
    C --> P5["Pillar 5: Sibilant Sharpness (12% Weight) - Adaptive /s/ CoG"]
    P1 --> F["SNR & Bandwidth-Calibrated Psychoacoustic Fusion"]
    P2 --> F
    P3 --> F
    P4 --> F
    P5 --> F
    F --> O["5-Corner Radar + Multi-Take Deltas + Coaching + Exports"]
```

### Acoustic Pillars & Perceptual Weights

| Pillar | Base Weight | Primary Acoustic Metrics | DSP Method & Perceptual Role |
| :--- | :---: | :--- | :--- |
| **1. Pitch (`F0`)** | **38%** | Median `F0` (`Hz` & note), `P10`–`P90` range, `F0` SD (`st`), Jitter, Shimmer | `CMNDF` YIN pitch tracker with `>156 Hz` strong-`H2` subharmonic doubling guard and octave despiker (`160 Hz` / `140 Hz` perceptual pivots). |
| **2. Vocal Tract Resonance (`VTL`)** | **24%** | `F3` median, `F4` median, estimated `VTL` (`cm`) | Pre-emphasized Burg / LPC root-solving of upper vocal tract resonances (`2685 Hz` `F3` & `3750 Hz` `F4` pivots) with high-`F0` (`>= 220 Hz`) sub-formant source-pole guards. |
| **3. Vowel Brightness (`F1` / `F2`)** | **14%** | Open-vowel `F1` median, `F2` `P75` advancement | Tracks jaw/pharyngeal openness (`F1`) and forward tongue carriage (`F2`) across `/i/`, `/a/`, and `/u/` vowel clusters with harmonic-split `F1` protection. |
| **4. Vocal Softness (`H1-H2` & `HNR`)** | **12%** | Glottal spectral tilt `H1-H2` (`dB`), `HNR` (`dB`), Vocal Fry `%` | Pre-windowed Goertzel harmonic differential (`H1` vs. `H2`) paired with `HNR` and end-of-phrase creaky fry vs. modal `P10` floor separation. |
| **5. Sibilant Sharpness (`CoG`)** | **12%** | Fricative spectral Center of Gravity (`Hz`) | Adaptive 2-means `/s/` vs. `/ʃ/` fricative centroid clustering (auto-engaged when effective signal bandwidth `>= 9.2 kHz`, centered at `6500 Hz`). |

### Multi-Take Biofeedback, Room Noise Gate & 16 Languages

- **In-Session Multi-Take History (`Up to 5 Takes`):** Compare consecutive recordings or audio files side-by-side in memory with goal-aware `Δ %`, `Δ F0 Hz`, and `Δ VTL cm` progress badges, spectrum gauge reference ghost markers, instant `Take N/M ▾` switching, and full 16-language re-localization on archived takes.
- **Expanded Pure-Rust Multi-Format Input:** Decodes **WAV** (`8/16/24/32-bit` PCM, `32/64-bit` float, A-law, mu-law, IMA/MS ADPCM, `WAVEFORMATEXTENSIBLE`), **MP3**, **FLAC**, **OGG** (Vorbis & FLAC), **M4A / MP4 / MOV** (AAC, ALAC, LPCM), **MKV / WebM**, **AIFF / AIFC**, and raw **ADTS AAC** natively in pure Rust across `4 kHz – 384 kHz` (`1–32` channels), with `-66 dBFS` dead-room silence & stationary hum rejection and a hardened offline `ffmpeg` fallback for exotic containers.
- **3 Room Noise-Gate Profiles:**
  - `Quiet Room (0.70x)` — High sensitivity for studio booths and soft-spoken practice.
  - `Normal Room (1.00x, Recommended)` — Filters light ambient hum while preserving natural phrase endings.
  - `Noisy Room (1.45x)` — Suppresses PC fans, air conditioning, and room rumble.
- **Privacy-Gated Coaching (`Female` · `Male` · `Nonbinary`):** Directional exercises and target ranges remain hidden until you explicitly choose a Voice Goal during startup onboarding (switchable anytime in 1 click from the transport or live studio bar), with **Beginner**, **Combined**, and **Expert** explanation modes.
- **16 Built-In Languages:** Instant runtime switching via the top-bar `🌐` pill across English (`en`), Deutsch (`de`), Español (`es`), Français (`fr`), Italiano (`it`), Português (`pt`), Nederlands (`nl`), Polski (`pl`), Русский (`ru`), 日本語 (`ja`), 中文 (`zh`), 한국어 (`ko`), Türkçe (`tr`), Українська (`uk`), Svenska (`sv`), and Bahasa Indonesia (`id`).

---

## Security, Privacy, and Verification

Built for sensitive voice work where privacy and parser safety matter — see [`SECURITY.md`](SECURITY.md) for full details and vulnerability disclosure:

- **Zero `unsafe` Core Crates:** `vga-tokens`, `vga-core`, `vga-icon`, `vga-charts`, and `vga-qa` contain zero `unsafe` blocks (`#![forbid(unsafe_code)]`).
- **Pre-Validated Container Sanitizers:** Every untrusted audio file passes strict structural, box/packet/memory/CPU bounds validation ([`crates/vga-core/src/decoders/sanitize/`](crates/vga-core/src/decoders/sanitize/)) before reaching `Symphonia`, defending against crafted MP4/MKV/OGG/WAV/ADPCM/FLAC/ADTS/MP3 OOM and parser-differential attacks.
- **Hardened OS Boundaries:** Symlink/FIFO-safe atomic `0600` config writes, offline `-protocol_whitelist file,pipe` + `-format_whitelist` `ffmpeg` fallback, Android canonical URI & own-provider confinement (`validateReadableUri`), `android:allowBackup="false"`, and API 31+ [`data_extraction_rules.xml`](android/res/xml/data_extraction_rules.xml).
- **Automated Supply-Chain & Binary Audits:** Every release runs `cargo-audit`, `cargo-deny` (SPDX GPL-3.0 compatibility + crates.io-only + yanked checks), cross-platform Clippy (`-D warnings`), `javac -Werror`, native Windows & macOS checks, and [`vga-qa`](crates/vga-qa/) ELF64 / PE32+ / 3-APK verification before signing provenance attestations.

---

## Keyboard Shortcuts and CLI Automation

### Desktop Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` | Open the fuzzy-searchable **Command Palette** (views, atmospheres, theme, accessibility, exports, languages) |
| `Ctrl+O` | Open audio file (`WAV`, `MP3`, `FLAC`, `OGG`, `M4A`, `MKV`, `AIFF`, `AAC`) |
| `Ctrl+R` or `Ctrl+L` | Switch to **Live Microphone Studio** |
| `Ctrl+F` | Toggle distraction-free **Focus Mirror** practice sanctuary |
| `Ctrl+,` | Open full-view **Settings** (Appearance, 5 Atmospheres, High Contrast AAA, Reduced Motion, Audio, Language) |
| `Space` | Play / Pause loaded audio (in Results view) or Start / Stop recording (in Live Studio) |
| `Left` / `Right` | Scrub playhead `-2s` / `+2s` (`Ctrl+Left` / `Ctrl+Right` for `-5s` / `+5s`), while playing or paused |
| `[` / `]` | Switch to previous / next analyzed take in multi-take session history |
| `1` – `5` | Jump directly between analysis tabs (**Overview**, **Coaching**, **Pitch**, **Resonance**, **Details**) |
| `Ctrl+E` | Open the 1-click **Export** menu (`PNG` Report Card, `WAV` Audio, `Markdown`, `JSON`) |
| `Ctrl+C` | Copy formatted Markdown analysis report directly to the system clipboard |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Step HiDPI interface scale (`100%`, `115%`, `125%`, `150%`, `175%`) or reset to `100%` |
| `F1` or `?` / `Esc` | Open **Help & Quick Guide** / Close active modal, command palette, popover, Focus Mirror, or Live view |

### Headless CLI & JSON Pipeline (`--cli` / `--json`)

Run batch acoustic analysis in scripts, CI pipelines, or terminal workflows without opening a GUI window:

```bash
# Formatted Markdown report localized in German with Female coaching drills
./VoiceGenderAnalyzer-linux-x86_64 --cli sample.wav --lang de --identity female --expl combined

# Machine-readable JSON metrics with Noisy Room gate (1.45x) + frame arrays
./VoiceGenderAnalyzer-linux-x86_64 --json sample.m4a --noise-gate 1.45 --identity nonbinary --arrays > metrics.json
```

| CLI Option | Values / Description |
| :--- | :--- |
| `--cli <audio_file>` | Analyze audio headlessly and print a localized Markdown report to `stdout` |
| `--json <audio_file>` | Analyze audio headlessly and print structured JSON metrics to `stdout` |
| `--arrays` | Include per-frame contour arrays (`f0`, `rms`, vowel scatter coordinates) in `--json` output |
| `--lang <code>` | `en`, `de`, `es`, `fr`, `it`, `pt`, `nl`, `pl`, `ru`, `ja`, `zh`, `ko`, `tr`, `uk`, `sv`, `id` (plus BCP-47 prefixes such as `zh-CN`, `pt-BR`) |
| `--expl <mode>` | `beginner` *(default)*, `combined`, `expert` |
| `--identity <goal>` | Opt-in coaching goal: `female`, `male`, or `nonbinary` (omitted = neutral acoustic report only) |
| `--noise-gate <mult>` | `0.70` *(quiet room)*, `1.00` *(normal room)*, `1.45` *(noisy room)* |
| `--scale <pct>` | Initial desktop UI scale: `100`, `115`, `125`, `150`, `175` |
| `--wayland` | Prefer native Wayland (`winit` Wayland backend) over X11 on Linux |
| `--native-frame` | Use native OS window decorations instead of the frameless unified desktop title bar |
| `--license` | Print full GNU GPL-3.0 + Section 7(b)/(c) + SIL OFL 1.1 typography notices and exit |
| `--version`, `--help` | Print version / CLI usage summary and exit |

<details>
<summary><strong>Sample <code>--json</code> Output Structure</strong> — click to expand</summary>

```json
{
  "metadata": {
    "filename": "studio_sample.wav",
    "format_name": "wav",
    "total_duration_s": 6.00,
    "analyzed_duration_s": 6.00,
    "orig_sample_rate": 44100,
    "snr_db": 60.0,
    "effective_bandwidth_hz": 20000
  },
  "verdict_code": "v_likely_f",
  "verdict": "LIKELY FEMALE",
  "confidence_label": "High Confidence",
  "female_pct": 85.2,
  "male_pct": 14.8,
  "f0_median": 221.0,
  "f0_note": "A3",
  "f0_p10": 204.0,
  "f0_p90": 235.0,
  "jitter_local_pct": 0.36
}
```
</details>

---

## Build from Source

The unified `main` Cargo workspace builds **Linux (`x86_64`, `GLIBC <= 2.28`)**, **Windows (`x86_64` PE32+ via `x86_64-pc-windows-gnu` or native MSVC)**, and **3 signed 16 KB-aligned Android Slint APKs (`arm64-v8a`, `x86_64`, `universal`)** from a single codebase using Rust ([`rust-toolchain.toml`](rust-toolchain.toml) pins `1.100.1`; workspace MSRV `1.96`), `zig cc` (for `GLIBC <= 2.28` Linux portability), and a self-contained user-space JDK 17 + Android SDK 35 + NDK r30 toolchain (`make toolchain`). See [`CONTRIBUTING.md`](CONTRIBUTING.md) for contributor guidelines and translation workflows.

> [!NOTE]
> **Linux build/test prerequisites:** Building or testing `vga-charts` / `vga-desktop` (including `cargo test --workspace`) on Linux requires Fontconfig development headers and `pkg-config` (`sudo apt-get install libfontconfig1-dev pkg-config` on Debian/Ubuntu, or `fontconfig-devel pkgconf` on Fedora). Core DSP and audio tests (`cargo test -p vga-core -p vga-app`) require no system C headers.

### Unified Cargo Workspace & Android Monorepo Layout (`main`)

```text
.
├── Cargo.toml                    # Workspace manifest (10 crates: vga-tokens, vga-icon, vga-core, vga-charts, vga-app, vga-ui, vga-gpu, vga-desktop, vga-android, vga-qa)
├── assets/fonts/                 # Bundled SIL OFL 1.1 typography (Space Grotesk, Inter, JetBrains Mono) & OFL-*.txt license files
├── crates/
│   ├── vga-tokens/               # Zero-unsafe build-time design-token & WCAG contrast compiler (`tokens.toml` → `ResolvedTheme`, Rust/Slint tokens & OFL notices)
│   ├── vga-icon/                 # Zero-dependency Optical Harmonic Prism procedural icon rasterizer (RGBA, Windows ICO, Android adaptive PNGs)
│   ├── vga-core/                 # Zero-unsafe 5-pillar DSP (realfft), hardened Symphonia decoders, coaching, JSON i18n -> packed blob, WAV/PNG
│   ├── vga-charts/               # Zero-unsafe tiny-skia + parley/fontique/swash cached HiDPI charts (incl. WCAG AAA) & 1400×1540 PNG Report Card
│   ├── vga-app/                  # Shared lock-free audio state (PulseAudio/ALSA dlopen + cpal), atomic prefs, 5-take ring & offline media fallback
│   ├── vga-ui/                   # Shared Desktop + Android Slint 1.19 Optical Kinetic UI (`ui/`), `tiny-skia` icon atlas, CPU canvas, spring motion & typed `StudioController`
│   ├── vga-gpu/                  # Modular 3-layer OpenGL ES 3.0 / Desktop GL 3.3 shader pipeline (`glow 0.18` + 6 external GLSL shaders in `src/shaders/`)
│   ├── vga-desktop/              # Thin Rust + Slint Desktop Studio host (X11/Wayland, Windows DWM, macOS, CLI & 39-shot headless self-test)
│   ├── vga-android/              # Thin Rust + Slint Android NativeActivity cdylib (`libvga_native.so`, Skia OpenGL, `jni 0.22`)
│   └── vga-qa/                   # Zero-unsafe native Rust parallel ELF64, PE32+ (.rsrc & subsystem), 3-APK ZIP/signature & zero-path-leak QA verifier
├── android/
│   ├── AndroidManifest.xml       # API 24–35 NativeActivity manifest (RECORD_AUDIO only, 16 KB extractNativeLibs=false, dataExtractionRules)
│   ├── java/com/n3k0ch1/vga/     # Thin 5-class Java OS service shim (MainActivity, AudioEngine, AudioMediaHelper, ExportController, VgaShareProvider)
│   └── res/                      # Adaptive/round launcher icons, themes, and backup/data-extraction rules
├── scripts/                      # Build & codegen scripts (Linux GLIBC 2.28 ELF, Windows PE32+, Android 3-APK, toolchain & gen_i18n.py)
├── tests/                        # Unified 4-phase automated QA runner (`run_qa_all.sh`)
├── docs/screenshots/             # Adaptive Obsidian Dark / Porcelain Light desktop, Focus/Journey/Live & Android studio screenshots + RGBA icon
├── CHANGELOG.md                  # Release history (v1.2.0 – v3.2.4)
├── CONTRIBUTING.md               # Development setup, translation workflow & project invariants
├── SECURITY.md                   # Threat model, provenance verification & vulnerability reporting
├── Makefile                      # `make`, `make all`, `make linux`, `make windows`, `make android`, `make test`, `make test-core`
└── README.md
```

### Build & QA Commands

```bash
git clone https://github.com/N3K0CH1/voice-gender-analyzer.git
cd voice-gender-analyzer

make linux              # Builds portable GLIBC <= 2.28 Rust + Slint VoiceGenderAnalyzer-linux-x86_64
make windows            # Cross-compiles standalone VoiceGenderAnalyzer-windows-x86_64.exe (0 MinGW DLLs)
make toolchain          # (Optional, first run) Installs checksum-verified JDK 17 + Android SDK 35 + NDK
VGA_ANDROID_KEY_PASS=... make android  # Builds 3 signed 16 KB-aligned APKs (arm64-v8a, x86_64, universal)
make test-core          # Fast workspace i18n check, Clippy (-D warnings) & Rust parallel unit/security suite
make test               # Runs all 4 automated QA phases (Clippy + 103 unit tests + parallel vga-qa across all 5 binaries)
make run                # Builds and launches the Linux desktop studio GUI
make clean              # Cleans intermediate build artifacts
```

- **Linux (`scripts/build_linux.sh`):** Builds `vga-desktop` in release mode (`panic = "unwind"`, fat LTO, stripped symbols) via `zig cc` (`x86_64-unknown-linux-gnu.2.28`) with FemtoVG + Software renderers, X11 + Wayland support, runtime-`dlopen` PulseAudio/PipeWire-first + ALSA fallback (`0` `libasound.so.2` `DT_NEEDED`, `0` `RPATH`), and non-blocking native file dialogs.
- **Windows (`scripts/build_windows.sh`):** Cross-compiles `vga-desktop` for `x86_64-pc-windows-gnu` with statically linked libgcc/libstdc++/winpthread (`0` MinGW DLLs), `PerMonitorV2` DPI manifest, 4-size transparent RGBA PNG-in-ICO icon, Windows 10/11 DWM dark titlebar, and `VS_VERSION_INFO` (`3.2.4.0`), and also supports native `x86_64-pc-windows-msvc` builds (`rc.exe`).
- **Android (`scripts/build_android_apk.sh`):** Cross-compiles `vga-android` (`libvga_native.so`) across `aarch64-linux-android` and `x86_64-linux-android` with `16 KB` ELF page alignment (`-Wl,-z,max-page-size=16384`, `zipalign -P 16`), links resources with `aapt2`, dexes the thin Java shim with `d8` (`63 KB` `classes.dex`, compiled with `javac -Werror`), and signs all 3 APKs (`arm64-v8a`, `x86_64`, `universal`) via `apksigner` v2/v3 using `VGA_ANDROID_KEY_PASS` or `VGA_ANDROID_KEY_PASS_FILE`.

---

## License & Attribution

- **License:** Licensed under the **GNU General Public License v3.0 (`GPL-3.0`)** — see [`LICENSE`](LICENSE).
- **Copyright & Author Attribution:** `Copyright (C) 2026 N3K0CH1` (original 5-pillar psychoacoustic DSP engine, architecture, and studio UI by **N3K0CH1**) — see [`NOTICE`](NOTICE).
- **Additional Terms (GNU GPL v3.0 Section 5(d) & Section 7(b)/(c)):** Pursuant to Section 7 of GNU GPL v3.0 (detailed in [`NOTICE`](NOTICE)):
  - **Section 7(b) — Preservation of Attribution:** All copies, redistributions, and modified or derivative works (in source or binary form, and within interactive user interfaces such as Help/About dialogs per Section 5(d)) must conspicuously preserve `Copyright (C) 2026 N3K0CH1` and attribution to `N3K0CH1` as the original author.
  - **Section 7(c) — Marking of Modified Versions:** The origin of this software must not be misrepresented, and any modified versions must be clearly and conspicuously marked as modified versions distinct from official releases by `N3K0CH1`.
- **Third-Party Open-Source Crates & Bundled Typography:** Built with GPL-3.0-compatible Rust crates including `Slint` (`GPL-3.0`), `Symphonia` (`MPL-2.0`), `realfft` (`MIT`), `tiny-skia` (`BSD-3-Clause`), `glow` (`MIT OR Apache-2.0 OR Zlib`), `parley` / `fontique` / `swash` (`MIT OR Apache-2.0`), `cpal` (`Apache-2.0`), `rfd` (`MIT`), `arboard` (`MIT OR Apache-2.0`), `png` (`MIT OR Apache-2.0`), `chrono` (`MIT OR Apache-2.0`), `jni` (`MIT OR Apache-2.0`), and `libc` (`MIT OR Apache-2.0`), plus bundled **Space Grotesk**, **Inter**, and **JetBrains Mono** typefaces under **SIL Open Font License 1.1** (`assets/fonts/OFL-*.txt`) — see [`NOTICE`](NOTICE) or run `--license`.
