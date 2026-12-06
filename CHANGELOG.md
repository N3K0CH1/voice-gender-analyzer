# Changelog

All notable changes to **Voice Gender & Acoustic Analyzer** across **Linux (`main`)**, **Windows (`windows`)**, and **Android (`android`)** are documented in this file.

---

## [v1.3.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.3.0) — 2026-12-07

### 5-Pillar DSP Engine & Audio Decoders
- **~11x Faster Blackman-Sinc Resampler**: Replaced direct transcendental evaluation with an interpolated lookup-table Blackman-sinc resampler featuring an anti-aliased multi-stage cascade across `4 kHz – 384 kHz` (`1–32` channels), steady-state `70 Hz` high-pass DC conditioning, and denormal flushing.
- **~3x Faster Harmonic Analysis**: Optimized glottal spectral tilt (`H1-H2`) and harmonic tracking via pre-windowed Goertzel DFT evaluation with zero accuracy drift against reference recordings.
- **Pitch & Baritone Subharmonic Accuracy**: Added `>156 Hz` strong-`H2` harmonic subharmonic doubling protection, octave despiking, narrowband LPC / VTL / `H1-H2` bandwidth guards, and full live-microphone vs. offline file F0 parity.
- **Hardened Multi-Format Decoders**: Expanded container and bit-depth resilience across WAV (`8/16/24/32-bit` PCM, `32/64-bit` IEEE float, A-law, mu-law, `WAVEFORMATEXTENSIBLE` GUIDs, odd-padded RIFF chunks), MP3 (ID3v2 / VBR via `minimp3_ex`), FLAC (`dr_flac`), and OGG Vorbis (`stb_vorbis`).

### Desktop & Mobile Studio UI/UX
- **1-Click Inline Voice Goal Switcher**: Switch active coaching targets (`Female`, `Male`, `Nonbinary`) directly from the Overview transport strip and Live Microphone Studio bar while preserving strict opt-in startup onboarding privacy.
- **Paused Pitch Timeline Scrubbing & Full-Chart Hover**: Drag or scrub horizontally across the **Pitch & Trend** timeline while paused without triggering unintended auto-playback, and inspect exact timestamp `t`, `Hz`, and musical note readouts across the chart.
- **Clarified Vowel Space & High-DPI Layout**: Rendered **Vowel Clarity** corner reference pills (`/i/`, `/a/`, `/u/`, `Typical Male/Female`, `Open F1`) cleanly above formant scatter points, refined modal header clearance at `150%–175%` UI scaling, and organized Android phone metrics into responsive `2x2` grids.

### 10-Language Coaching & Instant Exports
- **Directional Coaching Refinements**: Completed natural, idiomatically localized directional coaching strings across all 10 supported UI languages (`en`, `de`, `es`, `fr`, `it`, `pt`, `nl`, `pl`, `ru`, `ja`) across `Beginner`, `Combined`, and `Expert` modes.
- **Zero-Stall Studio Exports**: Accelerated lossless `1400x1540` PNG Studio Report Card encoding and `44.1 kHz` WAV audio export on background worker threads with immutable UI snapshots and Android SAF double-tap debounce.
- **Build & Packaging Hardening**: Parallelized 3-ABI Android NDK builds (`arm64-v8a`, `armeabi-v7a`, `x86_64`) with `16 KB` ELF page alignment (`zipalign -P 16`), verified Windows freestanding MS-ABI stack frames (`< 1.5 KB`, zero `chkstk` dependencies), and maintained Linux `<= GLIBC_2.14` binary portability.

---

## [v1.2.2](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.2.2) — 2026-12-04

### Cross-Platform Standalone Workspaces & Portability
- **Unified Multi-Platform Architecture**: Published standalone, IDE-ready native workspaces for [Linux (`main`)](https://github.com/N3K0CH1/voice-gender-analyzer/tree/main), [Windows (`windows`)](https://github.com/N3K0CH1/voice-gender-analyzer/tree/windows), and [Android (`android`)](https://github.com/N3K0CH1/voice-gender-analyzer/tree/android) sharing the core C psychoacoustic engine.
- **Linux Runtime Dynamic Loading**: Added `GLIBC_2.2.5`–`GLIBC_2.14` symbol-version wrappers and runtime `dlopen` backends for X11, Wayland, PulseAudio, and ALSA without requiring `-dev` headers at compile time.
- **Freestanding Windows PE32+ Builder**: Refined `scripts/build_pe.py` and `scripts/gen_idata.py` for high-entropy ASLR relocations, `.pdata` unwind tables, DPI-aware manifest embedding, and zero MinGW runtime DLL dependencies.
- **Android 16 KB Page-Size Readiness**: Configured `extractNativeLibs="false"` with `16 KB` (`0x4000`) ELF segment alignment and APK Signature Scheme v2/v3 verification targeting Android 7.0 through Android 15 (`API 24–35`).

---

## v1.2.1 — 2026-11-28

### Acoustic Calibration & Localization Polish
- **Room Noise-Gate Presets**: Tuned adaptive RMS/SNR gating multipliers for `Quiet Room (0.70x)`, `Normal Room (1.00x)`, and `Noisy Room (1.45x)` with instant re-analysis when switching room profiles.
- **5-Corner Voice Profile Radar**: Improved perceptual normalization across Pitch (`F0`), Vocal Tract Resonance (`F3`/`F4`/`VTL`), Vowel Brightness (`F1`/`F2`), Glottal Softness (`H1-H2` & `HNR`), and Sibilant Sharpness (`CoG`).
- **Multilingual Typography & CLI Output**: Expanded UTF-8 glyph coverage for Cyrillic (`ru`) and Japanese (`ja`) UI rendering and aligned `--cli` Markdown / `--json` output schemas across desktop platforms.

---

## v1.2.0 — 2026-11-22

### Initial Native C Multi-Platform Release
- **5-Pillar Psychoacoustic Engine**: Introduced native C99/GNU11 implementation of YIN pitch tracking, Burg/LPC formant & vocal tract length estimation, vowel space mapping, glottal `H1-H2` / `HNR` analysis, and sibilant spectral Center of Gravity.
- **Privacy-Gated Voice Coaching**: Added opt-in `Female`, `Male`, and `Nonbinary` voice training roadmaps, actionable vocal exercises, and `Beginner` / `Combined` / `Expert` explanation modes in 10 languages.
- **Studio UI & Offline Exports**: Launched Dark & Light Adwaita-inspired desktop studio (Linux & Windows) and Material Android app with live microphone recording, interactive charts, and offline PNG, WAV, Markdown, and JSON exports.

---

Copyright (C) 2026 N3K0CH1 — Licensed under the [**GNU General Public License v3.0**](LICENSE) (see [`NOTICE`](NOTICE)).
