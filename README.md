<div align="center">

<img src="docs/screenshots/app-icon-256.png" alt="Voice Gender & Acoustic Analyzer Icon" width="96" height="96">

# Voice Gender & Acoustic Analyzer

**Studio-grade, 100% offline 5-pillar psychoacoustic voice resonance, pitch, vowel clarity & privacy-gated coaching suite — unified native C architecture for Linux, Windows, and Android.**

[![Release v1.5.3](https://img.shields.io/badge/Release-v1.5.3-7c5cff?style=flat-square)](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.3)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
![100% Offline · Zero Telemetry](https://img.shields.io/badge/Privacy-100%25_Offline_%C2%B7_Zero_Telemetry-10b981?style=flat-square)
![Linux · Windows · Android](https://img.shields.io/badge/Platforms-Linux_%C2%B7_Windows_%C2%B7_Android-3b82f6?style=flat-square)
![16 Languages](https://img.shields.io/badge/Localization-16_Languages-f59e0b?style=flat-square)
![Unified Native C / Win32 / JNI](https://img.shields.io/badge/Engine-Unified_C_%2F_Win32_%2F_JNI-ec4899?style=flat-square)

[**Download Binaries**](#direct-binary-downloads) · [**Desktop & Android Tour**](#visual-feature-tour) · [**5-Pillar Engine**](#5-pillar-psychoacoustic-dsp-architecture) · [**CLI & Shortcuts**](#keyboard-shortcuts-and-cli-automation) · [**Build & QA Suite**](#build-from-source)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/hero-desktop-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/hero-desktop-light.png">
  <img alt="Voice Gender & Acoustic Analyzer Studio" src="docs/screenshots/hero-desktop-dark.png" width="100%">
</picture>

> [!TIP]
> **Adaptive Theme Preview:** The hero showcase above automatically switches between **Studio Dark** and **Studio Light** modes to match your GitHub appearance settings. Every computation happens **100% locally on your device** — zero cloud uploads, zero accounts, zero telemetry.

---

## Direct Binary Downloads

All three platforms are built from the **Unified Multi-Platform Monorepo (`v1.5.3`)** on `main` sharing one verified [`core/`](core/) 5-pillar C psychoacoustic engine:

| Platform | Platform Source | Direct `v1.5.3` Binary Download | Size | Runtime & System Requirements |
| :--- | :--- | :--- | :--- | :--- |
| **Linux (`x86_64`)** | [`desktop/linux/`](desktop/linux/) + [`core/`](core/) | [**`VoiceGenderAnalyzer-linux-x86_64`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v1.5.3/VoiceGenderAnalyzer-linux-x86_64) | `1.07 MB` | Any `x86_64` distro (`<= GLIBC 2.14`); X11 or Wayland; PulseAudio, PipeWire, or ALSA loaded via `dlopen` |
| **Windows (`x86_64`)** | [`desktop/win/`](desktop/win/) + [`core/`](core/) | [**`VoiceGenderAnalyzer-windows-x86_64.exe`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v1.5.3/VoiceGenderAnalyzer-windows-x86_64.exe) | `1.04 MB` | Windows 10 / 11 (`x64`); standalone ASLR PE32+ executable (`0` external runtime DLLs) |
| **Android (`Universal`)** | [`android/`](android/) + [`core/`](core/) | [**`VoiceGenderAnalyzer-android-universal.apk`**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v1.5.3/VoiceGenderAnalyzer-android-universal.apk) | `3.13 MB` | Android 7.0 – 15+ (`API 24–35`); `arm64-v8a`, `armeabi-v7a`, `x86_64`; `16 KB` page-aligned; GrapheneOS-ready (`0` internet permissions) |

**Quick Start — Linux (`x86_64`) & Android (`adb`):**

```bash
# Linux (x86_64) — portable single-file native binary
curl -fLO https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v1.5.3/VoiceGenderAnalyzer-linux-x86_64
chmod +x VoiceGenderAnalyzer-linux-x86_64 && ./VoiceGenderAnalyzer-linux-x86_64

# Android (arm64-v8a / armeabi-v7a / x86_64) — or tap the APK directly on your device
curl -fLO https://github.com/N3K0CH1/voice-gender-analyzer/releases/download/v1.5.3/VoiceGenderAnalyzer-android-universal.apk
adb install -r VoiceGenderAnalyzer-android-universal.apk
```

Full SHA-256 checksums and release notes are published on the [**GitHub Release `v1.5.3` Page**](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.3) and in [`CHANGELOG.md`](CHANGELOG.md).

---

## Visual Feature Tour

### Desktop Studio — Analytics, Multi-Take Biofeedback & Live Microphone (`Linux` · `Windows`)

Explore five dedicated studio views: **Overview & 5-Corner Voice Profile Radar** (with multi-take `Δ %` / `Δ F0` / `Δ VTL` progress chips, spectrum ghost markers, and 1-click `🌐` 16-language switching), **Privacy-Gated Voice Coaching Roadmap**, **Interactive Pitch & Trend Timeline** (with paused playhead scrubbing and full-chart `t` / `Hz (Note)` hover inspection), **Resonance & Vowel Clarity Map** (`/i/ – /a/ – /u/` `F1`/`F2` scatter + `VTL`), and **Real-Time Live Microphone Studio** featuring a 24-LED dBFS signal meter, Voice Goal target pitch band, and guided reading passages.

<p align="center">
  <img src="docs/screenshots/desktop-analytics-grid.png" alt="Desktop Coaching, Pitch Timeline, Vowel Clarity Map, and Live Studio" width="100%">
</p>

<br>

### Android Mobile Studio — Multi-Take Biofeedback, Adaptive Themes & Decluttered Charts

Powered by the exact same [`core/`](core/) C psychoacoustic engine via [`android/jni/vga_android_jni.c`](android/jni/vga_android_jni.c) (`arm64-v8a`, `armeabi-v7a`, and `x86_64`, uncompressed and `16 KB` page-aligned for Android 15+ and GrapheneOS):

<p align="center">
  <img src="docs/screenshots/android-showcase.png" alt="Android Multi-Take Dark Studio, Daylight Adaptive Studio, and Decluttered Vowel Clarity Map" width="100%">
</p>

- **C-Backed 5-Take Session Ring (`Take N/M ▾`)**: Compare up to 5 takes in memory with goal-aware `Δ %`, `Δ F0 Hz`, and `Δ VTL cm` progress badges, spectrum ghost markers, and instant 16-language re-localization & PNG/Markdown/JSON export on archived takes.
- **Adaptive Dark & Daylight Themes + Responsive Layouts**: Scales cleanly across compact phones (bottom navigation + `2x2` metric grids), foldables (medium navigation rail), and tablets/DeX (expanded sidebar), with compact top-bar `Open` / `Record` pills on deep-dive chart tabs reclaiming ~`56 dp` of chart viewport.
- **Zero Internet or Storage Permissions**: Declares only optional `RECORD_AUDIO` in [`android/AndroidManifest.xml`](android/AndroidManifest.xml) (`android:allowBackup="false"`), opening `WAV`, `MP3`, `FLAC`, `OGG`, `M4A/AAC`, `Opus`, and video tracks via SAF, `ACTION_VIEW` ("Open with"), and `ACTION_SEND` Share targets.

<details>
<summary><strong>1-Click High-Resolution Studio Report Card (<code>1400x1540</code> PNG Export)</strong> — click to expand</summary>
<br>

Export self-contained visual report cards (`1400x1540` PNG), normalized `44.1 kHz` WAV recordings, localized Markdown reports with coaching drills (`.md`), or complete structured metrics (`.json`) in milliseconds on a background thread:

<p align="center">
  <img src="docs/screenshots/report-card-preview.png" alt="Exported 1400x1540 PNG Studio Report Card" width="72%">
</p>
</details>

---

## 5-Pillar Psychoacoustic DSP Architecture

Unlike simplistic pitch-only meters that misclassify bright baritones or warm contraltos, **Voice Gender & Acoustic Analyzer** models human voice perception across **five orthogonal acoustic dimensions**, dynamically weighted by signal-to-noise ratio (`SNR`), modal voiced frame count, and effective audio bandwidth:

```mermaid
flowchart LR
    A["Audio Input (WAV / MP3 / FLAC / OGG / Live Mic)"] --> B["Blackman-Sinc Resampler & 70 Hz HP Conditioning"]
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

- **In-Session Multi-Take History (`Up to 5 Takes`)**: Compare consecutive recordings or audio files side-by-side in memory with goal-aware `Δ %`, `Δ F0 Hz`, and `Δ VTL cm` progress badges, spectrum gauge reference ghost markers, instant `Take N/M ▾` switching, and full 16-language re-localization on archived takes.
- **Multi-Format & High-Sample-Rate Input**: Decodes WAV (`8/16/24/32-bit` PCM, `32/64-bit` float, A-law, mu-law, `WAVEFORMATEXTENSIBLE`), MP3, FLAC, and OGG Vorbis across `4 kHz – 384 kHz` (`1–32` channels), with `-66 dBFS` dead-room silence & stationary hum rejection.
- **3 Room Noise-Gate Profiles**:
  - `Quiet Room (0.70x)` — High sensitivity for studio booths and soft-spoken practice.
  - `Normal Room (1.00x, Recommended)` — Filters light ambient hum while preserving natural phrase endings.
  - `Noisy Room (1.45x)` — Suppresses PC fans, air conditioning, and room rumble.
- **Privacy-Gated Coaching (`Female` · `Male` · `Nonbinary`)**: Directional exercises and target ranges remain hidden until you explicitly choose a Voice Goal during startup onboarding (and can be switched anytime in 1 click from the transport or live studio bar). Choose between **Beginner**, **Combined**, and **Expert** explanation depths.
- **16 Built-In Languages**: Instant runtime switching via the top-bar `🌐` pill across English (`en`), Deutsch (`de`), Español (`es`), Français (`fr`), Italiano (`it`), Português (`pt`), Nederlands (`nl`), Polski (`pl`), Русский (`ru`), 日本語 (`ja`), 中文 (`zh`), 한국어 (`ko`), Türkçe (`tr`), Українська (`uk`), Svenska (`sv`), and Bahasa Indonesia (`id`).

---

## Keyboard Shortcuts and CLI Automation

### Desktop Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` | Open audio file (`WAV`, `MP3`, `FLAC`, `OGG`) — drag-and-drop onto the window is also supported |
| `Ctrl+R` or `Ctrl+L` | Switch to **Live Microphone Studio** |
| `Space` | Play / Pause loaded audio (in Results view) or Start / Stop recording (in Live Studio) |
| `Left` / `Right` | Scrub playhead `-2s` / `+2s` (`Ctrl+Left` / `Ctrl+Right` for `-5s` / `+5s`), while playing or paused |
| `[` / `]` | Switch to previous / next analyzed take in multi-take session history |
| `1` – `5` | Jump directly between analysis tabs (**Overview**, **Coaching**, **Pitch**, **Resonance**, **Details**) |
| `Ctrl+E` | Open the 1-click **Export** menu (`PNG` Report Card, `WAV` Audio, `Markdown`, `JSON`) |
| `Ctrl+C` | Copy formatted Markdown analysis report directly to the system clipboard |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Step HiDPI interface scale (`100%`, `115%`, `125%`, `150%`, `175%`) or reset to `100%` |
| `PageUp` / `PageDown` / `Home` / `End` | Scroll active studio view or open modal dialog |
| `F1` or `?` / `Esc` | Open **Help & Quick Guide** / Close active modal, toast, or Live view |

### Headless CLI & JSON Pipeline (`--cli` / `--json`)

Run batch acoustic analysis in scripts, CI pipelines, or terminal workflows without opening a GUI window:

```bash
# Formatted Markdown report localized in German with Female coaching drills
./VoiceGenderAnalyzer-linux-x86_64 --cli sample.wav --lang de --identity female --expl combined

# Machine-readable JSON metrics with Noisy Room gate (1.45x) + frame arrays
./VoiceGenderAnalyzer-linux-x86_64 --json sample.mp3 --noise-gate 1.45 --identity nonbinary --arrays > metrics.json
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
| `--wayland` | Prefer pure native Wayland (`wl_shm` + `xdg-shell`) backend over X11 |
| `--version`, `--help` | Print version / CLI usage summary and exit |

<details>
<summary><strong>Sample <code>--json</code> Output Structure</strong> — click to expand</summary>

```json
{
  "metadata": {
    "filename": "studio_sample.mp3",
    "format_name": "mp3",
    "total_duration_s": 13.48,
    "analyzed_duration_s": 13.48,
    "orig_sample_rate": 44100,
    "snr_db": 55.3,
    "effective_bandwidth_hz": 13000
  },
  "verdict_code": "v_likely_f",
  "verdict": "LIKELY FEMALE",
  "confidence_label": "High Confidence",
  "female_pct": 87.8,
  "male_pct": 12.2,
  "f0_median": 222.2,
  "f0_note": "A3",
  "f0_p10": 196.0,
  "f0_p90": 262.0,
  "jitter_local_pct": 1.20
}
```
</details>

---

## Build from Source

The unified `main` monorepo builds **Linux (`GLIBC <= 2.14` ELF)** and **Windows (`ASLR PE32+ .exe`)** out-of-the-box on any `x86_64` Linux machine using only standard `gcc`, `binutils`, and `python3` (**zero external `-dev` headers or MinGW runtime DLLs required**), and builds the **3-ABI Android Universal APK** via a self-contained user-space JDK 17 + SDK 35 + NDK toolchain (`make toolchain`).

### Unified Monorepo Layout (`main`)

```text
.
├── .vscode/                      # Unified VS Code C/JNI/Java IntelliSense, build/test tasks & GDB launch
├── core/                         # Shared 5-pillar C engine across Linux, Windows & Android JNI
│   ├── third_party/              # Vendored decoders: MP3 (minimp3), FLAC (dr_flac), OGG Vorbis (stb_vorbis)
│   ├── vga_decoders.h            # Multi-format decoder, LUT Blackman-sinc resampler & silence/hum guard
│   ├── vga_dsp.h                 # 5-pillar YIN, Burg/LPC VTL, vowel space, Goertzel H1-H2 & /s/ CoG engine
│   ├── vga_coaching.h            # Localized coaching roadmaps + unified Markdown & JSON formatters
│   ├── vga_i18n.h                # Core 16-language localization catalog (VGA_APP_VERSION = "v1.5.3")
│   ├── vga_i18n_ext.h            # Unified 16-language extended desktop & Android UI catalog (2,032 strings)
│   ├── vga_export.h              # Canonical 44.1 kHz PCM16 WAV & 1400x1540 PNG memory encoders
│   └── vga_session.h             # 5-take session helpers, playable PCM boost pair & rollover-safe timers
├── desktop/
│   ├── ui/                       # Shared C desktop canvas, charts, views, modals & state/input controller
│   ├── linux/                    # Runtime-dlopen X11, Wayland, PangoCairo, PulseAudio/ALSA & GLIBC compat
│   └── win/                      # Freestanding MS-ABI Win32 GDI, WINMM, Comdlg32 & win_inc/ headers
├── android/
│   ├── AndroidManifest.xml       # API 24–35 manifest (RECORD_AUDIO only, 16 KB extractNativeLibs=false)
│   ├── jni/vga_android_jni.c     # Thread-safe C99 JNI bridge + 5-slot native C take ring
│   ├── java/com/n3k0ch1/vga/     # 19 modular Java UI, Canvas chart, AudioEngine, SAF & export classes
│   └── res/                      # Adaptive/round launcher icons, themes, and resources
├── scripts/                      # Build scripts (Linux ELF, Windows PE32+, Android APK & toolchain)
├── tests/                        # 4-phase automated QA suite (138,890 core + 171 UI harness checks + audits)
├── docs/screenshots/             # Adaptive Dark/Light studio screenshots & app icon
├── CHANGELOG.md                  # Release history (v1.2.0 – v1.5.3)
├── Makefile                      # `make`, `make linux`, `make windows`, `make android`, `make test`, `make test-core`
└── README.md
```

### Build & QA Commands

```bash
git clone https://github.com/N3K0CH1/voice-gender-analyzer.git
cd voice-gender-analyzer

make linux              # Builds portable GLIBC <= 2.14 VoiceGenderAnalyzer-linux-x86_64
make windows            # Cross-compiles freestanding ASLR PE32+ VoiceGenderAnalyzer-windows-x86_64.exe
make toolchain          # (Optional, first run) Installs SHA-256 verified JDK 17 + Android SDK 35 + NDK
VGA_ANDROID_KEY_PASS=... make android  # Builds 16 KB aligned, v2/v3 signed VoiceGenderAnalyzer-android-universal.apk
make test-core          # Fast core C + headless desktop UI/controller sanitizer suite
make test               # Runs all 4 automated QA phases (core/UI suite + ELF/PE/APK + 47 GUI shots)
make run                # Builds and launches the Linux desktop studio GUI
make clean              # Cleans intermediate build artifacts
```

- **Linux (`scripts/build_linux.sh`)**: Resolves X11, Wayland, PangoCairo, PulseAudio, and ALSA at runtime via `dlopen` (`0` `-dev` header packages required) and pins symbol versions to `<= GLIBC_2.14`.
- **Windows (`scripts/build_win_pe.py`)**: Cross-compiles `desktop/win/win_main.c` in freestanding MS-ABI mode (`-mabi=ms -ffreestanding -nostdinc`, `< 1.5 KB` bounded stack frames, `0` `__chkstk` or external DLL dependencies) and packs an ASLR PE32+ `.exe` with `.pdata` unwind tables, Per-Monitor HiDPI manifest, and `VS_VERSION_INFO`.
- **Android (`scripts/build_android_apk.sh`)**: Compiles `libvga_native.so` in parallel across `arm64-v8a`, `armeabi-v7a`, and `x86_64` with `16 KB` ELF page alignment (`zipalign -P 16`), links resources with `aapt2`, dexes Java with `d8`, and signs via `apksigner` v2/v3 using `VGA_ANDROID_KEY_PASS` or `VGA_ANDROID_KEY_PASS_FILE` (defaulting to `$HOME/.config/vga-release-signing.pass`; auto-generating a local PKCS12 keystore when `android/vga_release.keystore` is absent).

---

## License & Attribution

- **License**: Licensed under the **GNU General Public License v3.0 (`GPL-3.0`)** — see [`LICENSE`](LICENSE).
- **Copyright & Author Attribution**: `Copyright (C) 2026 N3K0CH1` (original 5-pillar psychoacoustic DSP engine, architecture, and native studio UI by **N3K0CH1**) — see [`NOTICE`](NOTICE).
- **Additional Terms (GNU GPL v3.0 Section 5(d) & Section 7(b)/(c))**: Pursuant to Section 7 of GNU GPL v3.0 (detailed in [`NOTICE`](NOTICE)):
  - **Section 7(b) — Preservation of Attribution**: All copies, redistributions, and modified or derivative works (in source or binary form, and within interactive user interfaces such as Help/About dialogs per Section 5(d)) must conspicuously preserve `Copyright (C) 2026 N3K0CH1` and attribution to `N3K0CH1` as the original author.
  - **Section 7(c) — Marking of Modified Versions**: The origin of this software must not be misrepresented, and any modified versions must be clearly and conspicuously marked as modified versions distinct from official releases by `N3K0CH1`.
- **Third-Party Permissive / Public-Domain Decoders**: Includes single-file audio decoders `minimp3` by lieff (`CC0 1.0`), `dr_flac` by David Reid (`Public Domain` / `MIT-0`), and `stb_vorbis` by Sean Barrett (`MIT` / `Public Domain`).
