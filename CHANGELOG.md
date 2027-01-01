# Changelog

All notable changes to **Voice Gender & Acoustic Analyzer** across **Linux**, **Windows**, and **Android** are documented in this file.

---

## [v3.2.5](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.5) — 2027-01-01

### Live Studio State, DSP Edge Cases & Localization (`vga-core`, `vga-charts`, `vga-app`, `vga-ui`, `vga-gpu`)
- **Live Goal Streak, Worker Race & Playback Guards (`vga-ui`, `vga-app`)**:
  - Added gentle silence decay for the Champagne Gold `>= 3.0s` goal streak in `controller/live.rs` so brief breaths preserve momentum while sustained silence clears the badge (and resets when coaching goal is off).
  - Prevented unread completed live-DSP snapshots in `live_dsp_rx` from being overwritten on overlapping `tick_100ms` cycles, and moved `spawn_analyze_pcm`'s single-flight guard ahead of the short-PCM check so concurrent file analyses never receive spurious `U_SHORT_REC` toasts.
  - Made `start_playback_at` return `false` with a localized toast when PCM buffers are absent; persisted selected reading passage `prompt_idx` in `AppPrefs` INI (`serialize_ini`/`parse_ini`) and `save_prefs()`.
  - Gated software Observatory Sky rendering on `ui.get_starmap_visible()` (skipping hidden raster work on `force_all` syncs), passed measured Focus Pitch Ribbon container width (`ribbon-logical-w`) into software canvas rendering to avoid `image-fit: fill` stretch, and lowered `vga-gpu` ribbon FBO height floor to `48 px`.
- **DSP Boundary Polish, Chart Monotonicity & `fmt_c_template` (`vga-core`, `vga-charts`)**:
  - Included the final full 320-sample frame in `conditioning.rs` SNR estimation (`x16.len() / step`), evaluated exact-fitting terminal windows in `estimate_bandwidth` (`while s + win_s <= n_sig`), anchored a final STFT frame at `n - nfft` in `spectral_denoise_unchecked_f64` to cover `< hop` tails, added a `debug_assert!` guard on `cached_real_fft_plans`, skipped the live octave guard when `s + 640 > win_n` instead of shifting the window early, and preserved `-1.0` sibilant sentinel in `VgaSummary::scrubbed()` when `sibilant_peak_hz <= 0.0`.
  - Verified full monotonicity in `vga-charts` `nearest_voiced_f0` before taking the binary-search fast path; honored `width`/`zero_pad` flags for `%s`/`%f`/`%g` in `fmt_c_template`; localized Desktop's missing file-picker toast (`X_NO_FILE_PICKER`) across all 16 languages.

### Android, Tooling & Release CI Hardening (`vga-android`, `android/`, `scripts/`, `.github/`)
- **Android Playback Position & Export/Provider Polish**:
  - Returned `None` from `AndroidPlatformHost::playback_pos_sec` when playback is inactive (matching Desktop and preserving paused playhead position across `LifecyclePause`).
  - Standardized `ExportController.fallbackErrMsg(...)` across all Android export error paths, reported `nativeOnExportResult(false, ...)` if SAF returns `RESULT_OK` with a null URI (while keeping normal user Cancel silent), and returned an empty `MatrixCursor` instead of `null` from `VgaShareProvider.query()` on missing files.
- **Scripts & Strict SemVer 2.0.0 Release Metadata**:
  - Validated `PATH`-detected `JDK_DIR` (`javac` + `keytool`) and checked all 5 mipmap densities for icon regeneration in `scripts/build_android_apk.sh`; added `zipalign`, `apksigner`, `d8`, and `sdkmanager` checks to `scripts/setup_android_toolchain.sh`'s fast-path; added `5x5` shape and `:` spec validation in `scripts/gen_i18n.py`.
  - Tightened `.github/workflows/release.yml` SemVer 2.0.0 tag regex (rejecting leading zeros / trailing `-` or `.`) and fixed `--prerelease` detection (`[[ "${TAG%%+*}" == *-* ]]`) so hyphens inside `+build-1` metadata are not treated as prereleases.

---

## [v3.2.4](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.4) — 2026-12-31

### Build Portability, Acoustic DSP Boundaries & Controller Hardening (`vga-ui`, `vga-core`, `android/`)
- **Multi-Line Font Deduplication for Deep Checkout Paths (`vga-ui`)**:
  - Replaced line-based `include_bytes!` font deduplication in `crates/vga-ui/build.rs` with a statement-level scanner (`crates/vga-ui/font_dedup.rs`) that tracks terminating `;` outside string literals across wrapped lines, fixing hard `rustc` syntax errors when checkout paths exceed `i-slint-compiler`'s 200-column formatter wrap threshold (`MAX_LINE_LENGTH`).
- **Exact-Fit Terminal YIN Frames & ISO C99 `%g` Rounding (`vga-core`)**:
  - Updated caller frame-count guards in `offline.rs` (`analyze_audio`) and `live.rs` (`eval_live_buffer`, `count_voiced_sec_i16`, including the `< 581` -> `< 580` guard) to use `< w + tau_max` and `(len - (w + tau_max)) / hop + 1` so exact-fitting terminal YIN frames are preserved end-to-end.
  - Updated `fmt_c_template` `%g` formatting (`fmt_general_float`) to choose fixed vs. scientific notation from the post-rounding exponent per ISO C99 §7.19.6.1p8 (fixing boundary cases such as `%.3g` on `999.9` -> `1e+03` and `%.1g` on `0.00009999` -> `0.0001`).
- **Controller, Android Recorder & Export Parity (`vga-ui`, `android/`)**:
  - Stopped any already-active host recorder on failed mic start (and before restarting) in `crates/vga-ui/src/controller/live.rs` so rejected Android restarts cannot leak an active `AudioRecord` session.
  - Guarded `start_drill_practice` in `crates/vga-ui/src/controller/actions.rs` to return early on out-of-range drill indices before changing playback, focus mode, or `StudioMode::Live`.
  - Emitted `nativeOnExportResult(false, ...)` in `MainActivity.saveExport()` when the Activity is finishing or destroyed, matching `ExportController.shareBytes`.

### Release Tagging, QA Scripts & CI (`tests/`, `.github/`)
- **SemVer Build-Metadata Support & CI Stability**:
  - Expanded `.github/workflows/release.yml` tag validation regex and `tests/run_qa_all.sh` version-stripping/regex escaping to accept SemVer build metadata (`+build...`) and hyphenated prerelease identifiers cleanly.
  - Raised `macos-check` timeout from 25 to 40 minutes in `.github/workflows/ci.yml` and `.github/workflows/release.yml` to avoid cold-cache timeouts, and expanded `vga-core` and `vga-ui` unit tests for multi-line font dedup, exact-fit live/offline YIN frames, `%g` rounding boundaries, odd/even VTL medians, out-of-range drill/index guards, late export-worker cancellation, and failed Android mic restart cleanup.

---

## [v3.2.3](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.3) — 2026-12-30

### Acoustic DSP, Localization & Controller Hardening (`vga-core`, `vga-ui`, `vga-android`, `android/`)
- **Exact-Fit DSP Boundaries, VTL Consistency & `fmt_c_template` (`vga-core`)**:
  - Fixed off-by-one boundary guards in `yin_pitch_track` (`need > n_samples`, `end <= n_samples`) and `lpc_autocorr_batch` (`s.checked_add(win_len).is_none_or(|last| last >= x.len())`) so exact-fitting terminal frames are tracked rather than dropped.
  - Derived `vtl_cm` directly from median formant spacing `df_med_raw` (`35000.0 / (2.0 * df_med_raw)`) so `vtl_cm == 17500 / delta_f_hz` holds identically across both odd and even frame counts; documented intentional non-denoised `a.x44` sibilant path and transactional `denoise_live_pcm_f32` semantics.
  - Fixed `fmt_c_template` `%u` formatting to emit unsigned `u64` (ignoring `+` sign) and added proper significant-digit general float formatting for `%g`; added 16-language `U_TOAST_EXPORT_CANCELLED` toast key.
- **UI State Integrity, Negative-Index Guards & Export Feedback (`vga-ui`)**:
  - Guarded all Slint `i32` index callbacks (`on_set_lang`, `on_select_take`, `on_select_baseline_take`, `on_practice_drill`, `on_practice_drill_focus`, `on_select_prompt`, `on_seek_segment`) against negative sentinel values before `usize` casts.
  - Returned early on `start_live_recording` failure so a failed microphone open preserves the active studio mode instead of forcing `StudioMode::Live`.
  - Kept `ResultState.hovered_journey_idx` synced across `clear_hovers()` and mode/focus transitions; surfaced localized `U_TOAST_EXPORT_CANCELLED` toast whenever an in-flight async PNG/WAV export is cancelled by starting Live recording or a new analysis (and `U_ANALYZING` when export is clicked during analysis).
- **Android Event Queue Bounds, Sample-Rate Clamp & Share Edge Case (`vga-android`, `android/`)**:
  - Enforced strict `<= 64` event queue cap in `push_event` even when injecting a synthetic `AudioErrorCode`, and prioritized preserving `ExportResult` toasts over non-export events during overflow.
  - Unified `nativeOnAudioPcm` sample-rate clamping (`sr.clamp(4000, 48_000)`) across buffer length cap and stored sample rate; surfaced `nativeOnExportResult(false, ...)` if `ExportController.shareBytes` aborts on a destroyed/finishing activity mid-write.

### Build, CI & QA Verification Improvements (`vga-qa`, `Makefile`, `scripts/`, `.github/`)
- **Base-10 `versionCode` Arithmetic & Shared Feature Matrix**:
  - Propagated base-10 (`10#$`) and prerelease/build-metadata stripping (`%%[-+]*`) to `.github/workflows/release.yml` and `scripts/build_android_apk.sh`.
  - Factored the duplicated 7-command feature-matrix suite into a single `make test-matrix` target shared by `tests/run_qa_all.sh`, `.github/workflows/ci.yml`, and `.github/workflows/release.yml`.
- **Structural `aapt2` Verification, Expanded `vga-qa` Unit Tests & API 35 Smoke Polling**:
  - Replaced loose substring checks in `crates/vga-qa/src/android.rs` with structural `aapt2 dump badging` and indented `aapt2 dump xmltree` `<application>` attribute parsing plus unit tests; added unit tests in `crates/vga-qa/src/main.rs` for `check_no_builder_path_leak`, `check_no_duplicate_embedded_fonts`, and `parse_version_parts`.
  - Replaced fixed `sleep 6` in `.github/workflows/ci.yml` `android-emulator-smoke` with a `pidof` startup poll loop + 3s stability check and upgraded the emulator smoke test to Android API 35.

---

## [v3.2.2](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.2) — 2026-12-29

### Visual Craft, WCAG AAA High Contrast, OpenGL Shaders & Chart Rendering (`vga-tokens`, `vga-gpu`, `vga-charts`, `vga-icon`, `vga-ui`)
- **WCAG 2.1 AA/AAA Token Contrast & Zero-Flat Light-Mode Craft (`vga-tokens`, `vga-ui`)**:
  - Lightened High Contrast Light secondary surfaces (`pill_bg`, `pill_hover`, `pill_pressed`, `segment_bg`, `card_selected`) and deepened `[hc.light]` semantic chromatic tokens so every HC Light surface/token pairing passes WCAG AAA `>= 7.0:1` with distinct hover and pressed states; raised standard AA dips (`prism`, `aurora`, `velvet`, `mint`, `mono`) above `4.5:1` and expanded `wcag_aa_and_aaa_contrast_invariants` to verify all 5 atmospheres and all HC surfaces automatically.
  - Added minimum drop-shadow blur floors on coral `StudioButton`, `ModalCloseBtn`, and `AtmospherePill` (fixing solid unblurred slabs in Porcelain Light and `Glow=None`), softened Light-mode shadows on `KeyCap` and `F2MBar` needle, clamped `F2MBar` large needle cleanly inside track bounds, and guarded HC card `drop-shadow-color` with `transparent`.
- **OpenGL Shader Crispness, Light-Mode Color Accuracy & Software/GPU Parity (`vga-gpu`, `vga-ui`, `vga-desktop`, `vga-icon`)**:
  - Fixed Porcelain Light negative CMY star rendering in `starmap.frag` (`lightAbsorb = 1.0 - lightInk`) and preserved purple tint on Light-mode meteor #2; fixed vertical `u_parallax` sign for `atmosphere.frag` & `starmap.frag` and unshifted `mousePool` pointer coordinates.
  - Added mipmap generation (`GL_LINEAR_MIPMAP_LINEAR`) on `core_target` (`384×384` default, initialized from HiDPI `scale_factor()`), added FBO border fade and tightened satellite orbit radii (`max 0.75`) so hovered halos stay inside FBO bounds, filled zero-alpha texels with theme surface tint to prevent dark edge fringes, widened `pitch_ribbon.frag` (`1520×168`, `u_aspect`, `padRight = 0.072`) so lead beacons are never clipped, and unified Focus Pitch Ribbon `260 / 165 / 90 Hz` `JetBrains Mono` ticks as crisp Slint overlays over both GPU and Software.
  - Eliminated bar-bloom AA fringe discontinuity at `< 68 px` in `vga-icon`, upgraded desktop window icon resolution from `64` to `128 px`, scaled software `render_observatory_sky_scaled` corner radius to live logical height, and dimmed unmeasured live satellite filaments/halos in `software_canvas/core.rs`.
- **Chart Typography, Collision Guards & Localization Polish (`vga-charts`, `vga-core/i18n`)**:
  - Added `'Inter'` fallback to `FontRole::Mono` (fixing `‖` `U+2016` on Android), fixed HiDPI wrapped-text measurement (`measure_wrapped_height_scaled`), added `11.0 → 9.5 pt` tooltip headline shrinking, replaced asymmetric `<--->` with `↔` in `U_F2_AXIS` across all 16 locales, and measured Report Card unmeasured pillar summaries (`> 445 px`) to prevent Turkish/Indonesian clipping.
  - Stacked Pitch Histogram and Live Monitor headers when tight, shifted Live Monitor band labels clear of the 4 px goal bar, suppressed colliding `U_BAND_N` labels at compact heights, clamped Pitch Timeline & Vowel Space geometry strictly inside plot borders, scaled VTL Ladder / Vowel Space titles and compact ticks, and relaxed Radar `min_rad` on short panes.

### Keyboard Focus, Responsive Layout, Security & Platform Hardening (`vga-ui`, `vga-core`, `vga-desktop`, `android/`, `.github/`)
- **Focus Integrity, Hover Ownership & Reduced Motion (`vga-ui`)**:
  - Restored global `kb` shortcut focus whenever modals, popovers, modes, tabs, or Focus Mode transition; trapped `Tab`/`Backtab` inside open modals/popovers; gated `OnboardingModal` keyboard shortcuts when its inline language picker is open and restored focus on `ModalCloseBtn` click.
  - Added ownership guards to `set_pillar_hover_owned` and `set_journey_hover_owned` so leaving a previous card/row never clears the newly hovered target; gated `ToggleCompactHero` (`H` / `Ctrl+K`) off on Journey tab and compact layouts; kept software Vocal Core animating on compact layouts even when `compact_hero` is enabled; respected Reduced Motion (`high_contrast` / `glow == "none"`) by snapping result animations and suppressing shockwave/supernova FX.
  - Fixed responsive layout details across compact/mobile views: `ModalShell.fit-h` header accounting, Inspector drawer open-state shadow clipping, frameless outer border z-order over Focus/scrims, `CommandPalette` placeholder clipping, TitleBar `Command Palette` pill padding, Welcome shortcut hint & trust pill bounds, mobile Verdict take selector centering & delta pill caps, landscape `800×360` Focus Mirror dock clearance & pill overflow caps, Voice Journey compact empty-state CTA stacking & high-contrast legend pill, Settings Noise Gate vertical padding, Details tab misleading drag hint removal & uniform `t-scale`, and `AnalyzingOverlay` dynamic height.
- **Matroska Overflow Guards, Android Edge-to-Edge, Windows 11 & CI (`vga-core`, `vga-desktop`, `android/`, `.github/`)**:
  - Added `i64::MAX` Cluster Timestamp cap, `cluster_ts + rel_ts` overflow check, universal `SeekHead` `SeekPosition` overflow checks, and `Cues` `CueClusterPosition` (`0xF1`) validation in `crates/vga-core/src/decoders/sanitize/mkv.rs`.
  - Added Android API 24–34 edge-to-edge system bar opt-in (`setDecorFitsSystemWindows(false)`, display cutout short-edges, contrast scrim disable) and dynamic dark/light window backgrounds in `MainActivity.java`; added Windows 11 `DWMWA_WINDOW_CORNER_PREFERENCE` (`DWMWCP_ROUND`) and cleaned up orphan partial export files on fallback write failure in `vga-desktop/src/platform.rs`; hardened `security.yml` `versionCode` arithmetic for prerelease tags and base-10 parsing.

---

## [v3.2.1](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.1) — 2026-12-27

### Security, Container Pre-Validator & OpenGL Resilience Hardening (`vga-core`, `vga-gpu`, `vga-desktop`, `android/`)
- **Strict Container Pre-Validation & Panic Classification (`vga-core`)**:
  - Unified `WAVE_FORMAT_EXTENSIBLE` `KS_GUID_TAIL` (`[u8; 14]`) from `wav.rs` into `riff_aiff.rs` so malformed extensible PCM/IEEE/G.711 WAVs classify as `MalformedContainer` instead of falling through to external decoders.
  - Mapped `catch_unwind` Symphonia panics to `VgaError::MalformedContainer` (never `UnsupportedFormat`), preventing crafted crash payloads from being forwarded to `ffmpeg` or Android `MediaCodec`.
  - Added strict overflow/underflow guards for MP4 `stsc` (`first_sample` `u32` accumulation, monotonic `first_chunk`, `samples_per_chunk > 0`), MP4 `stts` (`u32` sample total & `u64` duration accumulation), and Matroska/WebM `SimpleBlock`/`Block` relative timestamps (`rel_ts == i16::MIN` and negative `rel_ts` exceeding Cluster `0xE7` timestamp); enforced chunk-ordering and duplicate-header checks in ADPCM WAV (`fmt ` before `data`) and AIFF/AIFC (`COMM` before `SSND`).
- **Safe OpenGL Startup Fallback, Atomic Unix Exports & Android Monotonic Clocks**:
  - Verified `gl.version()` requires OpenGL `>= 3.3` or OpenGL ES `>= 3.0` before invoking `SavedGlState::capture` / `create_vertex_array` in `vga-gpu`, cleanly falling back to `software_canvas` on GL 2.1 / GLES 2.0 contexts (e.g. RDP/VMs/legacy drivers); freed partial shader handles on `compile_program` error paths.
  - Unified Unix and Windows Save-As export paths in `vga-desktop` (`write_export_file`) using `symlink_metadata` FIFO/symlink rejection plus fixed-length sibling temp files (`.vga_exp_{pid}_{attempt}.tmp`, safe up to 255-char filenames) and atomic `fs::rename`.
  - Switched Android `AudioPlayer` EOF drain timeout (`AudioEngine.java`) from wall-clock `System.currentTimeMillis()` to monotonic `SystemClock.elapsedRealtime()`; aligned `AppPrefs::serialize_ini()` fallback with `AppPrefs::default()`.

### Keyboard Accessibility, Layout Overflow, Live Satellite & Software/GPU Parity Fixes (`vga-ui`, `vga-charts`, `vga-core`)
- **Keyboard Accessibility & Command Palette Precision**:
  - Made first-launch `OnboardingModal` fully keyboard-operable (`FocusScope` with `Tab`/`Up`/`Down`/`1`/`2`/`3`/`0`/`Enter`/`Space`/`Esc`, visible focus rings, and automatic focus restoration on modal close), and added `FocusScope` + focus rings + `Enter`/`Space` activation to `StudioButton` and `ToggleSwitch`.
  - Gated Command Palette (`Ctrl+K`) `take:prev`, `take:next`, `play`, and `export:wav` strictly on actual actionability (`CommandPaletteContext`), fixed `take:prev`/`take:next` label/subtitle order, and transitioned to `Result` mode before switching takes from Settings/Live.
- **UI/UX, Charting & Cross-Renderer Fixes**:
  - Fixed Focus Mode live satellite pills to display live computed `F1/F2` formants and honestly dim unmeasured live pillars (`H1-H2` softness and `/s/` sibilance) instead of showing raw overall `% F`; aligned software `core.rs` 3D orbital Y-projection with OpenGL `vocal_core.frag`; upgraded software `render_pitch_ribbon_scaled` to HiDPI-scaled typography/strokes with vertical pitch-height gradient and under-curve fill matching `pitch_ribbon.frag`.
  - Prevented horizontal overflow on wide `VerdictTransportCard`, `LiveStudioView`, `FocusModeOverlay`, `DropHoverOverlay`, and `RadialGauge` in verbose locales (e.g. German); fixed duplicate `(H) (H)` horizon tooltips, deferred breakthrough shockwave/comet launch by 1 full layout tick, refreshed Observatory/Pitch Ribbon on Android rotation/resize while idle, enabled clicking active Settings goal pill to clear to Neutral (`""`) and pinning default `cur - 1` baseline in Voice Journey, and updated `VerdictTransportCard` top hairline for `breakthrough-active`.
  - Fixed Pitch Timeline uneven tick rounding on `1–4 s` clips (`pitch_timeline.rs`), eliminated a redundant `2.15 MB` `tiny_skia::Mask` allocation in `render_report_card_png`, fixed `Nonbinary` glottal coaching when Pillar 3 (`H1-H2`) is absent, and sanitized `scores.female_pct`/`male_pct` in `VgaSummary::scrubbed()`.
- **CI Coverage**: Added `-p vga-app` to Windows cross-clippy (`audio_cpal.rs` now linted on every push/PR) and added `android:versionCode` parity checks to `security.yml`.

---

## [v3.2.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.2.0) — 2026-12-27

### Zero-Flat 3D Optical Glass Craft, Unified Visual Parity & UX Polish (`vga-ui`, `vga-gpu`, `vga-charts`, `vga-tokens`)
- **Zero-Flat 3D Machined Surfaces, Directional Rims & Tactile Micro-Feedback**:
  - Upgraded every studio surface, button tone, segmented track, LED bar, popover, toggle switch, and keycap with directional bevel gradients (`card-grad`, `inset-grad`, `chrome-grad`, `btn-*-grad`), machined glass rims (`rim-glass`, `rim-recessed`, `rim-cta`), subtle hover/press spring feedback, and derived semantic hover colors (preventing light-mode washout and transparent-ghost drop-shadow artifacts).
  - Upgraded `vga-charts` with transparent glass chart floors, atmosphere-aware palette tinting (`with_atmosphere`), and unified **Space Grotesk** headings + **JetBrains Mono** numeric telemetry across all 6 live charts and the `1400×1540` PNG Report Card; added dynamic Radar side margins (`10.5 → 9.0 pt` step) and compact VTL tick adaptation to eliminate edge label clipping.
  - Deepened WCAG 2.1 AA/AAA token contrast across Porcelain Light (`gold`, `prism`, `mint`), Obsidian Dark (`velvet`), `Mono` light swatch dot visibility, and High Contrast opaque borders across all `PillBadge`, `StudioButton`, `TabBarItems`, `WaveformScrubber`, and popover components (enforced by expanded `vga-tokens` automated contrast tests).
- **1:1 CPU ↔ OpenGL Shader & Cross-Platform Parity**:
  - Aligned `vga-gpu` shaders (`starmap.frag`, `vocal_core.frag`, `pitch_ribbon.frag`) 1:1 with `software_canvas`: semantic Female/Male/Balanced Goal Target Pitch Horizon Band + A/B baseline L1 diamond reticle in Observatory Sky; spinning analyzing arc, HC semantic colors, and unmeasured satellite dimming in Vocal Core; resting harmonic idle wave and exact `90 / 165 / 260 Hz` gridlines in Pitch Ribbon.
  - Fixed Neutral-mode Male voice mislabeling (`% F` → `% M`) across Verdict, Inspector, Focus Mirror, Voice Journey, and Takes Popover via canonical `format_primary_pct`; completed 16-language localization for Expert-mode telemetry headers, Command Palette subtitles, Report Card Peak/RMS labels, Journey baseline chips, and worker error toasts; refined mobile `360×800` Focus top bar, dock icons, Inspector close-animation width sync (zero horizontal overflow), Welcome Help access, and Observatory Sky star hover/click hit-testing.

### Faster Downloads, Smaller Binaries & Faster DSP (`vga-core`, `vga-ui`, `scripts/`, `.github/`)
- **Embedded Font Deduplication & Smaller Release Artifacts**:
  - Eliminated duplicate bundled TTF font embedding in `vga-ui/build.rs` (sharing the single font pool across Slint and `vga-charts`), enabled `opt-level = "z"` for `vga-ui` + `--icf=safe` linker folding, stripped copied `libc++_shared.so` in Android builds, and enforced `<= 1` embedded copy of each bundled TTF across Linux ELF64, Windows PE32+, and Android `libvga_native.so` inside `vga-qa`.
  - Accelerated toolchain & CI downloads (`curl --http2 --retry 5 -C -`, SHA-pinned Android SDK cache, resilient `sdkmanager` retries, preserved caller `CARGO_TARGET_*_RUSTFLAGS`).
- **Faster Parallel Psychoacoustic DSP & Non-Blocking Studio Workflows**:
  - Accelerated `vga-core` analysis with a cached Blackman-sinc resampler LUT, FFT-accelerated YIN pitch tracking (with DC-mean subtraction, zero-AC-variance flatline gating, and relative roundoff-dust clamping), and multi-threaded conditioning, denoising, and parallel sibilant/formant extraction (`std::thread::scope`).
  - Offloaded heavy `PNG`/`WAV` exports and Live 100ms DSP updates onto background worker threads with automatic cancellation/re-enable guards, and added multi-file drag-and-drop queueing (`up to 5` session takes) with live drag-filename previews.

### Two-Cycle Deep Bug, Security & Platform Hardening (`vga-core`, `vga-ui`, `vga-desktop`, `android/`)
- **Acoustic Decoder & Signal Correctness**:
  - Added strict `MalformedContainer` vs. `UnsupportedFormat` classification (unconditionally validating RIFF/WAVE headers across Desktop and Android so corrupt WAVs never fall through to `ffmpeg`/`MediaCodec`), added 3-way 64-byte `NativeHeaderProbe` rejecting non-audio files (`PNG`/`JPEG`/`PDF`/`ZIP`/`GIF`/`WebP`) and free-format MPEG (`br_idx == 0`) immediately, and fixed polarity-inverted stereo (`R ≈ -L`) detection even when clips begin with `>= 2 s` of silence.
- **Desktop, Windows 11, Android & Controller State Machine Hardening**:
  - Replaced Windows `FILE_ATTRIBUTE_REPARSE_POINT` export rejection (which blocked OneDrive Files On-Demand folders on Windows 11) with symlink/directory checks plus unique sibling temp-file atomic rename (`create_new(true)` + `rename`); modularized `vga-desktop` (`main`, `host`, `gpu_bridge`, `window_chrome`) and `vga-ui/software_canvas/`.
  - Fixed Android `AudioMediaHelper` `352.8`/`384 kHz` 8× decimation (preventing octave shift), mid-stream stereo→mono zero-overwrite, SBR sample-rate buffer reallocation, and delayed-silence stereo inversion; added dynamic light/dark Android system bar styling (replayed on window attach/focus, with API 24–25 light nav scrim).
  - Fixed live-recording `ResultState` hero overwrite when cycling goal/theme/language mid-capture, gated Inspector toggles to `>= 1120px`, decoupled playback tracking/reset from `mode == Result`, woke background workers even while occluded, preserved `0 Hz` idle freeze in High Contrast and Glow=None across Focus & Journey, and expanded automated tests across all crates.

---

## [v3.1.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.1.0) — 2026-12-26

### Architectural Modernization & Binary Footprint Optimization
- **Single-Source Rust-Resolved Theme & WCAG Contrast Engine (`crates/vga-tokens/`, `crates/vga-ui/`)**:
  - Consolidated all 5 Studio Atmospheres (`Prism`, `Aurora`, `Velvet`, `Mint`, `Mono`), Obsidian Dark / Porcelain Light surfaces, and WCAG AAA High Contrast palettes into `crates/vga-tokens/tokens.toml` with strict build-time validation and a pure-Rust `ResolvedTheme::resolve(...)` engine (`crates/vga-ui/src/theme_sync.rs`), replacing 113 nested reactive Slint ternary/`err-tint` binding trees with flat `Theme` properties and eliminating all hardcoded hex literals outside `theme.slint`.
  - Added automated WCAG 2.1 AA (`>= 4.5:1`) and AAA (`>= 7.0:1`) contrast invariant tests covering all 5 atmospheres, CTA hover states, high-contrast pills/gold highlights, and premultiplied-alpha crimson `err_tint` glass washes.
- **Slint Codegen Shrink, Vector-Rasterized Icon Atlas & Unified Responsive Settings (`crates/vga-ui/`)**:
  - Replaced 31 conditional `if kind == ...: Path` Slint icon sub-components (~2,933 generated expansions) with a zero-`unsafe` `tiny-skia` `64×64` HiDPI icon atlas (`crates/vga-ui/src/icons.rs`, cached once per process in `OnceLock`) rendered via a single `Image { source: Icons.get(kind); colorize: tint; }`.
  - Deleted the duplicate `SettingsModal` (`474L`) and unified Desktop, Compact, and Android settings into one responsive `SettingsView` (`mode == 3`), stripped redundant inner/non-CTA `BoxShadow` layers (`BoxShadow` codegen `-79%`, `inner_shadow` `-96%`, generated `app.rs` `33.5 MB → 27.0 MB`), and added manifest-driven `UiStrings` codegen (`crates/vga-core/i18n/ui_strings_manifest.json` + `scripts/gen_i18n.py --check`).
- **Modular `vga-gpu` OpenGL Shader Crate & Typed Controller State Machine (`crates/vga-gpu/`, `crates/vga-ui/`)**:
  - Extracted Desktop's 2,749-line `gpu_renderer.rs` into a dedicated 10th workspace crate (`crates/vga-gpu/`) with 6 external GLSL shaders (`src/shaders/*.{vert,frag}`), focused `state`/`fbo`/`uniforms`/`pipeline` modules, shared CPU/GPU satellite & goal-arc geometry (`vga_ui::motion`), direct `vga_tokens` atmosphere triad uniforms, `GL_MAX_TEXTURE_SIZE` clamping, HiDPI `core_target` resizing, and automated shader uniform parity + GLSL ES 3.00 safety tests.
  - Replaced raw integer `mode` and `active_tab` fields in `StudioController` with typed `StudioMode` / `ResultTab` enums, `DirtyFlags`, `HoverState`, and centralized `transition_mode(...)` invariant enforcement.

### 4-Round Exhaustive Codebase, Visual, Accessibility & Platform Audit (0 Remaining Issues)
- **Visual & Accessibility Fixes (`vga-ui`, `vga-gpu`, `vga-charts`, `vga-tokens`)**:
  - Fixed crescent `moon` (exact circle-circle intersection) and `⌘` (`cmd`) loop connectivity in `icons.rs`; highlighted the mobile/compact header Settings button when active; aligned the Observatory Voice Goal pitch horizon band exactly onto the `80..300 Hz` star scale (and hid it when no goal is set); fixed `ObservatoryStar.verdict_kind` (`1/2/3`) WCAG AAA star color parity across CPU & GPU; fixed software Vocal Core satellite spacing & edge halo clipping; lifted `ToastBanner` above the Focus Mode dock; eliminated narrow-mobile text overflow in `SettingsView`, `LiveStudioView`, and `FocusModeOverlay`; added screen-reader labels on Command Palette input and mobile Focus prompt button; fixed `Live` chart label z-order & isolated-point rendering, `PitchTimeline` sub-second X ticks, `PitchHistogram` hover outline, compact `VTL` readout docking, and WCAG 1.4.11 (`>= 3.0:1`) high-contrast chart graphics.
- **State Machine, Desktop & Android Platform Hardening (`vga-ui`, `vga-desktop`, `vga-app`, `vga-core`, `vga-android`, `android/`)**:
  - Fixed spurious mid-analysis live-mic reset ticks, stale clipping banners after live capture stops, `open_settings_view` from Focus Mode entered via Settings, `reanalyze_pending` idle-freeze leak while in Settings, Welcome wave animation gating in High Contrast / Glow=None / Command Palette, idle fractional-DPI viewport churn, `Ctrl+E` blocking in Settings & Focus Mode, newest-sample pitch ribbon resampling, HiDPI double-click tolerance, `media_decode` 128 MiB buffer release before `ffmpeg` fallback, and friendly INI boolean/alias parsing + sanitized serialization.
  - Added best-effort Android `AudioFocus` (`Api26FocusHelper` isolated for API 24–25 ART verification & `javac -Werror` safety) to `LiveRecorder`, cleared `liveMicWanted` on async mic errors and `pendingSave` on `onDestroy`, and added constant-RAM (`128 KB`) streaming SAF spool fallback with fresh `MediaExtractor` in `decodeWithMediaCodec`.
- **CI, Supply-Chain & Binary QA Hardening (`vga-qa`, `scripts/`, `.github/workflows/`)**:
  - Updated `vga-qa` to verify 39 headless GUI screenshot states (adding Light Settings, Mobile Settings, and Light Mobile Overview), reject non-numeric `GLIBC_ABI_*` (e.g. `GLIBC_ABI_DT_RELR`) tags, require `libc.so.6` in Linux `DT_NEEDED`, and reject `RPATH`/`RUNPATH` in Android `.so` libs; added `-p vga-gpu` to Windows & macOS CI/Release checks, guarded Linuxbrew `PKG_CONFIG_PATH` as a fallback only, and added automated zero-`unsafe`, legal-notice, and manifest-version parity checks to `security.yml`.

---

## [v3.0.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v3.0.0) — 2026-12-26

### Vocal Core v3 — Optical Kinetic Acoustic Studio Redesign
- **Living Optical Kinetic Architecture & 3-Layer Desktop OpenGL Pipeline (`vga-desktop`, `vga-ui`)**:
  - Redesigned the entire desktop & mobile studio around a calm **Obsidian Dark / Porcelain Light** glass visual hierarchy with **5 Studio Atmospheres** (`Prism`, `Aurora`, `Velvet`, `Mint`, `Mono`), a frameless unified title bar on desktop (with `--native-frame` opt-in), a collapsible **Vocal Rail** (`Studio`, `Live Mic`, `Journey`, `Focus Mirror`, `Settings`), and bundled SIL OFL 1.1 typography (**Space Grotesk** display, **Inter** UI, **JetBrains Mono** tabular telemetry; `--license` prints full GPL-3.0 + Section 7(b)/(c) + OFL notices).
  - Implemented a 3-layer hardware-accelerated OpenGL ES 3.0 / desktop GL pipeline (`crates/vga-desktop/src/gpu_renderer.rs` via `glow 0.18`) compositing a living ambient aurora background (Layer 1), real-time FBO shaders for the **Vocal Core** harmonic prism orb, **Pitch Ribbon**, and **Voice Journey Observatory Star Map** (Layer 2), and crisp optical refraction/breakthrough overlays (Layer 3) — with full-parity zero-`unsafe` CPU software canvas fallbacks (`crates/vga-ui/src/software_canvas.rs`) for software renderers and Android.
  - Designed the new **Optical Harmonic Prism** procedural app icon (`crates/vga-icon/`) rasterized identically across Linux RGBA, 4-size Windows ICO, and Android adaptive launcher icons.
- **New Signature Practice & Analysis Surfaces (`vga-ui`, `vga-tokens`)**:
  - **Voice Journey Observatory (`Journey` view):** Interactive multi-take constellation map plotting analyzed takes (`up to 5` in-session takes) with goal-alignment stars, pinnable A/B baseline (`is_pinned_baseline` toggle/unpin), breakthrough markers, and side-by-side `Δ %` / `Δ F0` / `Δ VTL` progress deltas.
  - **Focus Mirror (`Ctrl+F` / `Focus` view):** Distraction-free, full-stage practice sanctuary centering the reactive Vocal Core orb, live F0 pitch + musical note readout, target alignment gauge, and 3+2 acoustic satellite pills.
  - **Command Palette (`Ctrl+K`) & Full Keyboard Studio:** Instant fuzzy-searchable Unicode command palette covering views, atmospheres, theme/accessibility toggles, file open, live mic, exports, and language selection, alongside spring-physics motion (`crates/vga-ui/src/motion.rs`) and a global **Reduced Motion** toggle that cleanly disables every transition and animation.
  - **Dedicated Settings View & WCAG AAA High Contrast Mode:** Full-view Settings panel (Appearance, Studio Atmosphere, High Contrast AAA, Reduced Motion, Audio Devices, Noise Gate, Explanation Mode, Voice Goal, 16 Languages, Licensing) with dedicated high-contrast dark (`#000000`) and light (`#ffffff`) palettes synchronized across Slint surfaces, `vga-charts` plots, CPU canvases, and OpenGL shaders.
  - **Single-Source Design Token Compiler (`crates/vga-tokens/`):** Added a zero-`unsafe` build-time token generator compiling `tokens.toml` into synchronized Rust and Slint constants plus embedded SIL OFL 1.1 notices.

### 5-Pass Exhaustive Codebase, Security, Accessibility & Visual QA Hardening (0 Remaining Issues)
- **Visual Contrast, Chart Legibility & Accessibility (`vga-tokens`, `vga-charts`, `vga-ui`)**:
  - Deepened Porcelain Light and Obsidian Dark AA/AAA token contrast across all 5 atmospheres, card hover/selected states, CTA gradients, toggle switches, radio dots, and focus indicators; gated 100% of Slint animations and press-scale effects on `Theme.motion-enabled`.
  - Added full WCAG AAA High Contrast palettes + RAII `with_high_contrast` guard in `vga-charts`, fixed Android `fontique` multilingual fallback registration, added narrow-width pill stagger and 3-band Median collision avoidance in pitch charts, improved Live Studio draw order and Y-tick spacing, unclipped the Help modal on compact viewports, rounded the software Observatory Sky canvas without `unsafe`, and added complete `accessible-*` semantics across all custom Slint controls.
- **State Machine, Desktop OpenGL & Platform Hardening (`vga-ui`, `vga-desktop`, `vga-android`)**:
  - Fixed Focus Mode / Settings / Live Studio transitions, deferred `mode == 2` gate/reset reanalysis, playhead preservation on Android lifecycle pause, hero & pitch-ribbon cleanup on failed live mic starts or worker disconnects, global hover-state clearing across view switches, and Best Goal Alignment calculations for all goal modes (`Female`, `Male`, `Nonbinary`).
  - Hardened the OpenGL renderer against GLSL undefined behavior, zero-size viewports, blend-equation clobbering, and startup FBO resizes; detached GL textures unconditionally during window teardown; eliminated frameless double-click maximize echo jitter; hardened desktop export file creation with `O_NOFOLLOW` + collision-safe retries; replaced Linux clipboard fallback with a latest-wins `Mutex + Condvar` worker; and fixed Windows resource compilation (`rc.exe` / `llvm-rc` / `windres`) with working-directory-relative paths.
  - Added explicit Android sync mic-rejection toasts (`LiveMicStart::Rejected`), export failure propagation (`save_export`/`share_export -> bool`), and restored the Android `logcat` panic hook.
- **Reproducible Packaging, Legal Compliance & `vga-qa` Verification**:
  - Fixed `--remap-path-prefix` precedence across Linux, Windows, and Android build scripts so zero builder paths leak into shipped binaries, and verified all 5 binaries with `vga-qa` (including 37 GUI screenshot states, `--license` output, and `LICENSE` + `NOTICE` + 3 `OFL-*.txt` packaged inside Android APK `assets/licenses/` and GitHub Releases).

---

## [v2.2.1](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.2.1) — 2026-12-25

### UI/UX Polish: Spectrum Bar Voice Goal Target Zone
- **Redesigned `F2MBar` Voice Goal Target Indicator (`crates/vga-ui/ui/components.slint`)**:
  - Replaced the unlabeled `8×4 px` floating goal dash (which could sit awkwardly against the needle around `86%`) with a clear, self-explanatory **framed target zone** hugging the active psychoacoustic goal band on the spectrum bar (`65–100%` Female, `65–100%` Male, or `38–62%` Balanced/Nonbinary — matching Live Studio's probability monitor).
  - Added a localized labeled goal pill (`Goal: 65–100% ✓` / `Goal: 38–62%`) cleanly above the bar with a connector stem (zero needle overlap across desktop, compact, and mobile viewports) that switches to emerald green with a checkmark (`✓`) when your voice lands inside the target zone and uses the goal's signature color when outside it.
  - Preserves a clean minimal bar with zero extra height when no Voice Goal is selected (`privacy-locked` mode).

---

## [v2.2.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.2.0) — 2026-12-25

### Major Workspace Unification, Modular Architecture & Cross-Platform Parity
- **Extracted Shared Slint UI & Controller Crate (`crates/vga-ui/`, ~96% Shared Desktop + Android UI Code)**:
  - Unified the previously duplicated Desktop and Android Slint controllers into a single generic `StudioController<H: PlatformHost>` + `ShortcutRouter` + granular per-chart `ChartCache` + modular `crates/vga-ui/ui/` component library (`globals.slint`, `shells.slint`, `components.slint`, `views/*`, `modals/*`).
  - Reduced `vga-desktop` and `vga-android` to ultra-thin OS host shells (~500 lines each), eliminating cross-platform behavior drift (including onboarding toast parity, hover/seek/scrubber alignment, narrow-phone responsive stacking, and shared headless `MockHost` end-to-end tests).
- **Modularized Core DSP, Decoders, Coaching & Procedural Icon Crates (`vga-core`, `vga-icon`, `vga-app`, `vga-charts`, `vga-qa`)**:
  - Split monolithic `vga-core` modules cleanly into focused submodules (`decoders/{mod,wav,symphonia,sanitize/*}`, `dsp/{mod,math,types,denoise,yin,formants,scoring,live,offline}`, `coaching/{mod,report_text,format_md,format_json}`), moved the JSON-driven 16-language catalog (`crates/vga-core/i18n/*.json`) to verified build-time codegen (`scripts/gen_i18n.py --check`), and added a pure-Rust `vga-icon` crate for identical RGBA icons, 4-size Windows ICOs, and Android adaptive icons.
  - Added lock-free wait-free SPSC `LiveCaptureShared` and atomic `PlaybackShared` state in `vga-app`, modularized `vga-qa` into parallel pure-Rust ELF64, PE32+ (`.rsrc` 3-level tree), and ZIP/APK verifiers, and added `Android` OS-vs-Raw microphone mode selection (`NoiseSuppressor` vs. `UNPROCESSED`) with zero double-denoising.
- **Zero-Copy Android Detached FD Pipeline & Cached Playback Buffers (`vga-android`, `android/`)**:
  - Added zero-Java-heap `AssetFileDescriptor` detached FD handoff (`nativeOnAudioFd`) with fast 64-byte header probing (including Ogg page-0 BOS Vorbis/FLAC inspection so Android Ogg/Opus falls back to `MediaCodec` immediately without reading large files into RAM).
  - Cached raw and boosted PCM16 playback buffers once per clip in Java `AudioPlayer` (zero JNI array copies on play/boost toggle), offloaded `AudioRecord`/`AudioTrack` teardown joins onto a dedicated background control executor (`VgaAudioCtl`), and made clipboard writes non-blocking.

### 2-Pass Deep Security, Concurrency, UI/UX & CI/QA Hardening (Zero Remaining Issues)
- **Container Parser & DSP Security Hardening (`vga-core`, `vga-icon`)**:
  - Added `Mp4Limits` caps (`trak <= 32`, `trex <= 32`, `stts <= 8,192/box` & `16,384` total, `trun` duration entries `<= 4,096`, cumulative `trun <= 250,000`) and strict `elst` validation, preventing O(N²) CPU-DoS and `u32` overflow in Symphonia `0.5.5`; added `MAX_SKIPPED_PACKETS = 16,384` for unselected-track packet DoS; validated Vorbis `Floor0` `rate`/`bark_map_size`/`cb_used`; rejected odd-length RIFF `LIST` chunks in ADPCM WAVs (closing Symphonia double-pad chunk-stream desync); added explicit Step-6b container rejection + ISO 2-frame MPEG audio stride verification (and consecutive ADTS sync check at `off > 0` for mid-frame MP3s).
  - Fixed `resample_sinc_generic` non-finite kernel weight accumulation, dynamic sample-rate scaling for YIN `sub15_max_tau` + `frac_t == 0.0` guard, `Option<usize>` sibilant adjacency tracking, `U+061C` Arabic Letter Mark Markdown sanitization, Male vocal fry coaching gate & formatting when H1-H2 is unavailable, and exact-size `vga-icon` rendering.
- **Audio Engine, Media Fallback & Responsive UI/Accessibility Polish (`vga-app`, `vga-charts`, `vga-ui`, `vga-desktop`)**:
  - Clamped live capture sample rates (`8–384 kHz`), eliminated cross-thread `eof_drain_remaining` race, added `capture_detached` fresh SPSC allocation on timed-out Linux capture joins, opened ALSA playback with `SND_PCM_NONBLOCK` + bounded `snd_pcm_state` `DRAINING` poll (no EOF truncation and instant stop/seek), added `cpal` `U32`/`I64`/`U64` support, hardened `ffmpeg` fallback with `-format_whitelist` + `O_NONBLOCK`/`is_file()` checks, stripped UTF-8 BOM in `settings.ini`, and guarded empty boosted PCM buffers.
  - Added 16 MP chart allocation cap (`vga-charts`), tiny-height guards in VTL ladder & live charts, 6 px scrubber seek inset alignment, full Slint accessibility (`accessible-role`, `accessible-label`, `accessible-checked`, `accessible-action-default`) across buttons, switches, tabs, modals, cards, popovers, and segment rows, stacked narrow-phone (`< 390 px`) delta/trust badges, multi-line auto-height toast wrapping, onboarding backdrop & `Key.Back` lock, and Welcome vertical centering.
  - Hardened Desktop `build.rs` (`processorArchitecture="*"` + prerelease `FILEVERSION` quad), CLI stdout write-error exit codes, `kdialog`/`zenity` filename sanitization, overwrite-safe extension/fallback saving, non-blocking background Linux clipboard fallback, drop-while-dialog guards, and light-mode dark-ink + Android mobile `self_test.rs` checks.
- **Android 14/15 Back Gesture, Lifecycle & URI Security Fixes (`vga-android`, `android/`)**:
  - Registered `Api33BackHelper` at `OnBackInvokedDispatcher.PRIORITY_OVERLAY` so Back reliably routes to Slint / `moveTaskToBack(true)` instead of being shadowed by Slint's `PRIORITY_DEFAULT` callback on Android 14/15.
  - Added `android:dataExtractionRules="@xml/data_extraction_rules"` (disabling cloud backup & device transfer on Android 12+), removed `CATEGORY_BROWSABLE` from offline `ACTION_VIEW`, hardened `validateReadableUri` (NUL rejection, `resolveProviderCompat` own-package check, external app-private dirs, and rethrown `SecurityException` for device-protected storage), sanitized display/export filenames with `SHARE_LOCK` serialization, fixed `LiveRecorder` `(oldRec, oldThread)` snapshot & `onStarted` race, unconditionally abandoned granted `AudioFocus`, guarded `MediaCodec` `CODEC_CONFIG` / `Float.isFinite` / `elapsedRealtime`, fixed `UnsatisfiedLinkError`-only detached FD cleanup, and added JNI `exception_clear` + panic logging + exact `seq` pass-through + smart `EVENT_QUEUE` eviction + generation-keyed wakeup tokens.
- **Build Scripts, `vga-qa` & CI/Release Pipeline Hardening**:
  - Eliminated `pipefail` + `grep -q` SIGPIPE inversions via bash here-strings, added atomic temp staging (`build_linux.sh`, `build_windows.sh`, `build_android_apk.sh`), `GLIBC_PRIVATE` & 3-part `(2, 28, 0)` checks, strict `vga-qa` ELF64/PE32+/ZIP/APK checks (exact `libc++_shared.so` & ABI parity, `dataExtractionRules`, `XDG_CONFIG_HOME` isolation, all 26 fresh GUI shots, private `0o700` temp dir), `deny.toml` `yanked`/`unmaintained` checks, `persist-credentials: false`, immutable `github.sha` release checkouts, and a mandatory `security-audit` gate in `.github/workflows/release.yml`. Updated workspace MSRV to `1.96` and documented `libc` in `NOTICE`.

---

## [v2.1.2](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.1.2) — 2026-12-24

### External Audit Follow-Up: Decoder Compatibility, Bounded Audio Teardown & CI/QA Hardening
- **Pure-Rust ADPCM WAV `LIST/INFO` Support & Positive Decoder Tests (`vga-core`)**:
  - Replaced blanket `LIST` rejection in `validate_adpcm_wav()` (`crates/vga-core/src/decoders.rs`) with bounded RIFF `LIST` / `INFO` subchunk framing validation (preserving the OOM guard against Symphonia `0.5.5`'s unbounded `InfoChunk` allocation while restoring native pure-Rust decoding for `ffmpeg`-generated ADPCM WAVs carrying `LIST/INFO/ISFT`).
  - Added self-contained pure-Rust positive unit tests in `crates/vga-core/src/tests.rs` covering valid MS-ADPCM (`0x0002`) with `LIST/INFO/ISFT` (+ oversized `LIST` OOM rejection) and valid OGG-FLAC streams.
- **Bounded Audio Teardown & PulseAudio Enumeration Budget (`vga-app`, `android/`)**:
  - Bounded Linux `AudioEngine::stop_playback()` thread join to `150 ms` (mirroring `stop_capture()`) and gave PulseAudio `pa_context_get_source/sink_info_list` its own `300 ms` deadline separate from daemon connection (`crates/vga-app/src/audio_linux.rs`).
  - Capped Android UI-thread teardown joins in `AudioEngine.java` (`LiveRecorder.joinThread` / `AudioPlayer.joinPlayThread`) to `100 ms` on the main looper and tightened `MainActivity.copyToClipboard()` latch timeout from `1500 ms` to `300 ms`.
  - Emitted explicit `nativeOnExportResult(false, ...)` feedback when a concurrent export is attempted while a SAF picker is already open or when an activity finishes before sharing (`android/java/com/n3k0ch1/vga/ExportController.java`), and tightened `on_on_set_gate` clamping (`g.clamp(0, 2) as usize`) in both `vga-desktop` and `vga-android`.
- **Self-Healing QA, Strict APK Signature Verification, Build Scripts & CI/Release Hardening**:
  - Updated `tests/run_qa_all.sh` to verify version parity of existing Linux, Windows, and Android artifacts and rebuild stale binaries automatically.
  - Made `crates/vga-qa` fail by default if `apksigner`/`aapt2` are absent (unless `VGA_QA_ALLOW_UNVERIFIED_SIG=1` is explicitly set).
  - Hardened `scripts/build_linux.sh` (`readelf -d | grep || true`), `scripts/build_windows.sh` (explicit `objdump` availability + non-empty `KERNEL32.dll` import check), and `scripts/build_android_apk.sh` (prefer NDK `30.*` matching prebuilt `skia-bindings 0.157` before falling back to highest installed NDK).
  - Added `concurrency` (`cancel-in-progress: false`), stricter semver tag glob (`v[0-9]+.[0-9]+.[0-9]+*`), and job `timeout-minutes` across `.github/workflows/{ci,release,security}.yml`, added `rust-toolchain.toml` (`1.100.1`), updated workspace MSRV in `Cargo.toml` to `1.95` (matching `slint 1.19.1`), added Windows skip hints in `Makefile`, and documented `libfontconfig1-dev` / `pkg-config` prerequisites in `README.md`.

---

## [v2.1.1](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.1.1) — 2026-12-24

### Critical Android Boot & JNI Fixes (Galaxy S25 Ultra / Android 15+ Verified)
- **Fixed Immediate Startup Crash (`UnsatisfiedLinkError: cannot locate symbol "_ZNSt6__ndk113__hash_memoryEPKvm"`)**:
  - Prebuilt `skia-bindings 0.157.0` (`libskia.a`, compiled with Android NDK r30 / Clang `r574158c`) references `std::__ndk1::__hash_memory`, which was missing from older NDK r29/r27 `libc++_static.a`. Upgraded Android builds, `scripts/setup_android_toolchain.sh`, `scripts/build_android_apk.sh`, and GitHub Actions CI/Release workflows to **Android NDK r30 (`30.0.16248370`)**.
  - Added `-Wl,--no-undefined` to Android linker flags plus an unresolved C++/NDK dynamic-symbol guard in `crates/vga-qa/` so ABI mismatches fail immediately at link/QA time and can never ship in an APK again.
- **Fixed Missing ART ClassLoader Registration for Java→Rust JNI Callbacks (`MainActivity.java`)**:
  - Added `static { System.loadLibrary("vga_native"); }` to `MainActivity` so ART binds all 8 Java `native*` callbacks (`nativeOnUriSelected`, `nativeOnAudioBytes`, `nativeOnAudioPcm`, `nativeOnAudioError`, `nativeOnLivePcmChunk`, `nativeOnLiveError`, `nativeOnExportResult`, `nativeOnLifecyclePause`) on `MainActivity`'s `ClassLoader` (`NativeActivity.onCreate()` only opens the library via internal `dlopen` without ClassLoader binding).
  - Added an Android `logcat` panic hook and startup error diagnostics (`__android_log_write`, tag `VGA`) in `crates/vga-android/src/lib.rs`, and updated Android 11–15+ display-cutout handling to `LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS` on API 30+ (while keeping API 28–29 on `DEFAULT` so landscape camera cutouts never overlap content).
- **Android Single-Instance Lifecycle, Background Battery & JNI Hardening**:
  - Switched `MainActivity` from `launchMode="singleTop"` to `launchMode="singleTask"` (`android/AndroidManifest.xml`), preventing external `ACTION_VIEW` / `ACTION_SEND` intents from spawning a competing second `MainActivity` + `android_main` thread in the same process.
  - Wired `slint::android::init_with_event_listener` to pause the `20 ms` / `100 ms` Slint timers and skip Welcome-wave rasterization when backgrounded or when the surface is destroyed (`MainEvent::Pause | Stop | TerminateWindow`), eliminating background CPU/battery drain and resuming immediately on `Resume | InitWindow`.
  - Wrapped the borrowed `ANativeActivity` global reference in `std::mem::ManuallyDrop` inside `AndroidHost::new` (`crates/vga-android/src/bridge.rs`) to eliminate error-path `DeleteLocalRef` UB.

### Cross-Platform UI, Audio & Accuracy Fixes (Single-Pass Codebase Audit)
- **Eliminated Android Roboto Missing-Glyph Boxes (`▾`, `↻`) & Stretched Pill Buttons (`ui/*.slint`)**:
  - Replaced all Unicode `▾` (`U+25BE`) and `↻` (`U+21BB`) UI characters with crisp 24×24 vector SVG paths (`chevron-down` and `cycle`) inside `StudioIcon` / `StudioButton`.
  - Added `vertical-stretch: 0` to `StudioButton` and explicit height caps on the Onboarding language pill, Export popover `WAV Boost` pill, Help modal Close button, and Overview Coaching CTA button so pills never stretch vertically across mobile, CJK, or scaled desktop viewports.
- **Linux Audio EOF Drain Fix (`crates/vga-app/src/audio_linux.rs`)**:
  - Kept `AudioEngine::is_playing()` true through `PLAY_STATE_EOF` until `pa_simple_drain()` / `snd_pcm_drain()` completes and transitions to `PLAY_STATE_STOPPED`, preventing the UI poll timer from flushing/dropping the trailing ~40–52 ms of audio on natural playback completion.
- **Positional Formant Column Alignment (`crates/vga-app/src/session.rs`)**:
  - Preserved all 4 `F1/F2/F3/F4` positional slots (using `"--"` for unmeasured bands) in the Details 0.5 s segment table so missing interior/leading formants never shift higher formants into lower columns.
- **Dynamic Version Derivation in `vga-qa`**:
  - Derived expected Windows PE32+ `VS_FIXEDFILEINFO` and Android `versionCode`/`versionName` directly from `CARGO_PKG_VERSION` in `crates/vga-qa/src/main.rs`.

---

## [v2.1.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.1.0) — 2026-12-24

### Unified Rust + Slint Architecture Across All 3 Platforms (Including Full Android Slint Port)
- **Android Studio Ported to Shared Rust + Slint (`crates/vga-android/` + Thin Java Platform Shim)**:
  - Replaced the legacy 19-class Java Material UI (~5,400 lines) with the exact same declarative Slint 1.19 mobile-adaptive UI (`crates/vga-desktop/ui/*.slint`) and shared `tiny-skia` + `parley` + `swash` chart/report renderer (`crates/vga-charts/`), powered by `backend-android-activity-06` + `renderer-skia-opengl` and `jni 0.22`.
  - Reduced the Java layer to a minimal 5-class OS service shim (`classes.dex` ~53 KB: `MainActivity`, `AudioEngine`, `AudioMediaHelper`, `ExportController`, `VgaShareProvider`) for SAF pickers, `MediaCodec` fallback, `RECORD_AUDIO`, `AudioRecord`/`AudioTrack`, clipboard, `SharedPreferences`, and `ACTION_VIEW`/`ACTION_SEND` intents.
  - Ships **3 signed `16 KB` page-aligned APKs** (`versionCode = 210`, `versionName = 2.1.0`): `arm64-v8a` (`19.7 MB`, recommended for phones/tablets), `x86_64` (`22.3 MB`, emulators/Chromebooks), and `universal` (`41.6 MB`), featuring responsive phone (`< 600 dp` bottom nav) vs. tablet/landscape (`>= 600 dp`) layouts, safe-area cutout handling, Save vs. Share export toggle, and zero internet permissions.
- **Extracted Shared App Layer (`crates/vga-app/`) & Desktop Studio Overhaul (`crates/vga-desktop/`)**:
  - Consolidated lock-free audio ring/playback state (`audio_core.rs`), symlink/FIFO-safe atomic `settings.ini` persistence (`prefs.rs`), 5-take session ring (`session.rs`), and CLI/offline `ffmpeg` fallback (`cli.rs`) into `crates/vga-app/`.
  - **Linux Portability (`GLIBC <= 2.28`)**: Built via `zig cc` targeting `x86_64-unknown-linux-gnu.2.28` (~`34%` smaller binary: `31.8 MB -> 21.0 MB`), switching to runtime-`dlopen` **PulseAudio/PipeWire-first** + ALSA fallback (`0` `libasound.so.2` `DT_NEEDED`, `0` `RPATH`), lightweight non-blocking native file pickers (`zenity` / `kdialog` / `yad` / `qarma`), and X11/XWayland drag-and-drop with a visual drop-target overlay.
  - **Windows Native Polish (`23.3 MB -> 16.9 MB`)**: Added a 4-size transparent RGBA PNG-in-ICO application icon (`16/32/48/256 px`), Windows 10/11 DWM immersive dark titlebar (`dwmapi.dll`), selective `AttachConsole` for CLI output without flashing a console window in GUI mode, and `VS_VERSION_INFO` `2.1.0.0` (`0` MinGW DLLs).
- **DSP, Chart Caching & Pure-Rust QA Acceleration (`vga-core`, `vga-charts`, `vga-qa`)**:
  - Accelerated `vga-core` spectral analysis with `realfft`, added IMA & MS ADPCM WAV decoding with strict header bounds, and packed the 16-language localization catalog into a compact binary blob (eliminating thousands of static string-pointer relocations).
  - Rebuilt `vga-charts` on `parley` + `fontique` + `swash` with LRU glyph caching and HiDPI base-pixmap caching (`Base` + fast dynamic playhead/hover compositing) plus true transparent RGBA studio icon rendering.
  - Added [`crates/vga-qa/`](crates/vga-qa/), a zero-dependency native Rust ELF64, PE32+, and ZIP/APK binary verifier executing Linux, Windows, and all 3 Android APK QA suites in parallel (~`1.9s` wall time) alongside 58 granular parallel unit/security tests.

### 7-Pass Whole-Codebase Security, Concurrency & Responsive UI Audit (Zero Remaining Issues)
- **Core Container & Decoder Hardening (`vga-core`)**: Fixed an OGG mid-stream `is_bos` physical-stream smuggling vector (aligned `validate_ogg_stream` 1-to-1 with Symphonia `OggReader` Loop 1 & Loop 2 and `mappings::detect`), closed a quadratic O(N²) CPU DoS on repeated `\x05vorbis` setup packets and post-`is_last` OGG-FLAC metadata packets, extended `validate_vorbis_setup_packet` to validate codebook Kraft sums (`len == 32` underflow), `entries == 0`, Floor0 `nb_m1 >= 15`, Floor1 `mult == 3` / subclass range / per-Mode `max_x < n`, Residue VQ `dims == 0`, and Mapping Type-2 `deinterleave_2` 3+ch corruption, blocked MP4/MKV/AIFF/ADTS container smuggling into raw MPA sync scanning when `full-codecs` is disabled, disabled MPA gapless underflow on Xing/Lavf headers, clamped negative `processing_time_ms`, and bounded ADPCM `u16` `block_align` & stereo interleaving.
- **Audio, Chart & Platform Reliability (`vga-app`, `vga-charts`, `vga-desktop`)**: Eliminated Stacked/Tree Borrows aliasing UB in PulseAudio device enumeration (`Box::into_raw` raw-pointer ownership until after `pa_mainloop_free`), added PulseAudio system-default fallback on disconnected devices, fixed ALSA seek-during-drain via `snd_pcm_prepare`, cleared `cpal` capture/playback state on stream errors, fixed `yad` `--file` flag & exit-code `252` cancel handling, added Desktop DPI/viewport chart redraw and unexpected mic-disconnect sync, prevented Pitch Timeline Median/Neutral pill overlaps, aligned VTL ladder hit-testing & bottom-pill bounds, added bounded/wrapped tooltip clamping across tiny charts, and eliminated narrow-width title clipping across all 16 languages.
- **Android Concurrency & Shared Slint Responsive Layout Polish (`vga-android`, `android/`, `ui/*.slint`)**: Added monotonic `AUDIO_ACTION_SEQ` fencing for `LifecyclePause` across rapid pause/resume taps, unified `LiveRecorder` & `AudioPlayer` `setPaused`/synchronization & thread-start rollback, guarded `VgaUriLoader` against Activity recreation (`activityDestroyed`), routed `onActivityResult`/`onNewIntent` through single-flight `UriSelected` + latest-wins `pending_uri`, guarded `setKeepScreenOn` and `startLiveMic` cancellation, added `horizontal-stretch: 0` & intrinsic `preferred-width` to `StudioButton`, aligned Android landscape safe-area cutouts across `mobile-layout`/`compact-layout`/`HeaderBar`/`ToastBanner`, and verified zero text clipping across `320px–1220px+`, `100%–175%` scales, and all 16 languages.

---

## [v2.0.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v2.0.0) — 2026-12-23

### Complete Rust + Slint Architectural Rewrite ("Option A" — Shared Pure-Rust Engine Across Linux, Windows & Android)
- **Pure-Rust 5-Pillar Psychoacoustic Core (`crates/vga-core/`, 0 `unsafe` blocks)**:
  - Rewrote the entire 5-pillar DSP engine (`dsp.rs`: YIN + subharmonic doubling guard, Burg/LPC root-solving VTL, `/i/-/a/-/u/` vowel brightness, Goertzel `H1-H2`/`HNR` vocal softness, adaptive 2-means `/s/` vs. `/ʃ/` sibilant CoG, STFT Wiener denoiser, `-66 dBFS` dead-room/hum guard, and live evaluation), coaching & RFC 8259 JSON / Markdown formatters (`coaching.rs`), 16-language localization catalog (`i18n.rs`, `i18n_data.rs`), lossless `44.1 kHz` WAV & PNG memory encoders (`export.rs`), and multi-take session helpers (`session.rs`) in memory-safe Rust with bit-for-bit differential DSP parity against `v1.5.4` (`Δ% = 0.0000`, `ΔF0 = 0.0000`).
  - Expanded native offline container/codec decoding (`decoders.rs`) via Symphonia 0.5.5 with direct offset-0 reader dispatch and full pre-parse structural validation: **WAV** (`8/16/24/32-bit` PCM, `32/64-bit` float, A-law, mu-law, `WAVEFORMATEXTENSIBLE`), **MP3** (with ID3v2 skip), **FLAC**, **OGG** (Vorbis & FLAC-in-OGG), **MP4 / M4A / MOV** (AAC, ALAC, LPCM, QuickTime metadata), **MKV / WebM**, **AIFF / AIFC**, and raw **ADTS AAC** across `4–384 kHz` (`1–32` channels).
- **Pure-Rust Vector Chart & Report Card Engine (`crates/vga-charts/`, 0 `unsafe` blocks)**:
  - Replaced legacy platform-specific C/Cairo/Win32 GDI drawing with a single shared `tiny-skia` + `cosmic-text` renderer producing identical antialiased charts across Linux, Windows, and macOS: Welcome Waveform, Transport Waveform Scrubber, 5-Corner Voice Profile Radar, Interactive Pitch & Loudness Timeline, Pitch Distribution Histogram, `/i/ – /a/ – /u/` Vowel Clarity Map (with smart responsive legend placement and foreground `/i/` `/a/` `/u/` reference pills), F1–F4 Resonance & VTL Ladder, Dual 12-Second Live Studio Monitors, SDF Studio Icon, and `1400×1540` Dark/Light PNG Studio Report Cards.
- **Native Rust + Slint 1.19 Desktop Studio (`crates/vga-desktop/`, Linux & Windows)**:
  - Rebuilt the desktop studio in declarative Slint (`ui/*.slint`) with FemtoVG GPU + Software renderer fallback, native X11 and `--wayland` (`winit` Wayland builder) support on Linux, native `PerMonitorV2` HiDPI + embedded icon/`VS_VERSION_INFO` on Windows (`0` MinGW DLLs), native OS file dialogs (`rfd` + XDG Desktop Portal), Wayland/X11/Win32 clipboard (`arboard`), lock-free cross-platform `cpal` audio playback & live capture (`0` `unsafe` blocks in `audio.rs`) with continuous fractional-phase resampling and an atomic linearizable playback/seek/EOF state machine.
  - Added fully responsive compact viewport layouts (`< 980px * scale` and `< 1060px * scale`) with 2-row compact header tabs, 2×2 KPI & Coaching identity grids, stacked compact Overview/Resonance/Details cards, pixel-aligned 5-column segment tables and 4×4 / 2×8 language grids, and dynamic button sizing (`min-btn-width` / `shrinkable`) verified across all 16 languages and `100%–175%` UI scales.
- **Rust JNI Bridge for Preserved Native Android Studio (`crates/vga-android-jni/` + `android/`)**:
  - Replaced the legacy C99 JNI implementation (`android/jni/vga_android_jni.c`) with a panic-safe Rust `cdylib` (`libvga_native.so`, `panic = "unwind"`, `catch_unwind` + JNI `exception_clear()` on all 27 JNI entry points) compiled across `arm64-v8a`, `armeabi-v7a`, and `x86_64` with `16 KB` ELF page alignment (`zipalign -P 16`), powering the preserved native Android Material UI (`versionCode = 200`, `versionName = 2.0.0`).
  - Added atomic `PendingAnalysis` + `nativeCommitAnalysis(seq)` take commits and per-instance `ownAnalysisSeq` lifecycle cancellation in `MainActivity.java`.

### 9-Pass Whole-Codebase Security, Logic & UI/UX Audit (Zero Remaining Issues)
- **Container Parser & Memory-Exhaustion Hardening (`vga-core`)**: Eliminated every Symphonia 0.5.5 pre-parse OOM amplification, infinite-loop, integer underflow, and parser-differential bypass across MP4/QuickTime (`sz32 == 0`, `esds` `0xE0` flags & `SLConfigDescriptor 0x06`, `stsd` empty/v2 `lpcm_frames_per_packet`, `mdhd` `timescale == 0`, `stsc` `first_chunk == 0`, trailing container bytes), MKV/EBML (`CodecID` NUL truncation, `parent_eid` strict scoping, `SeekHead` deduplication & 128-target cap, `A_FLAC` StreamInfo-first, `A_VORBIS` exact 30-byte ident & 512 KiB cap, EBML `0xFF`/negative lacing, `cur_end` VINT bounds), OGG (CRC-32, BOS single-packet, duplicate `seq == prev_seq`, multiplexed `OpusHead`/`OpusTags`, Unicode Kelvin-sign `METADATA_BLOCK_PICTURE`, cumulative Vorbis codebook caps), AIFF (80-bit IEEE-754 sample rate), and ADTS (`0xFFF1` sync). Configured `panic = "unwind"` on both `release` and `release-android` profiles.
- **Desktop & Android Security Hardening**: Enforced symlink/FIFO-safe atomic `O_NOFOLLOW` `0o600`/`0o700` `settings.ini` persistence, strictly offline bounded/20s-timeout `ffmpeg` fallback (`-protocol_whitelist file,pipe`), non-reentrant `rfd` dialog borrowing (`PendingExport`), live-capture state hygiene on tab/back transitions, strict Android `validateReadableUri()` authority/canonical-path confinement, `VgaShareProvider` strict `"r"` mode & `isFile()` enforcement, `LiveRecorder` dual-lock synchronization, `AudioPlayer` session/bounds guards, and unconditional `0600` Android release keystore permissions.
- **Automated 4-Phase QA Suite (`tests/run_qa_all.sh`)**: Verified zero Clippy `-D warnings` across all 4 crates, debug & release unit/regression test suites (including 21 container/DSP security regression cases), pure-Rust (`PATH=""`, no `ffmpeg`) 7-format container parity (`OGG`, `FLAC`, `MP3`, `M4A AAC`, `M4A ALAC`, `MKV`, `AIFF`), 16-language CLI & JSON validation, 22 headless Slint software-rendered GUI & compact-viewport snapshots, Windows PE32+ zero-MinGW DLL audit, and signed 3-ABI `16 KB`-aligned Android APK + 27/27 JNI symbol + Rust↔Java i18n parity checks.

---

## [v1.5.4](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.4) — 2026-12-23

### Whole-Codebase Deep Bug Hunt & Cross-Platform Reliability Fixes
- **Windows PE32+ Critical Click, WinMM & Stack-Probing Fixes (`desktop/win/`, `scripts/`)**:
  - Fixed a critical regression in `desktop/win/win_main.c` where `WM_LBUTTONUP` called `ReleaseCapture()` before `vga_on_pointer_up()`, causing Win32's synchronous `WM_CAPTURECHANGED` notification to clear `g_down_idx` and `g_scrub_act` and swallow left-mouse clicks and seek-bar releases; added a `g_releasing_capture` re-entrancy guard and removed `CS_DBLCLKS` so rapid client-area clicks are never dropped.
  - Eliminated cross-thread WinMM `HWAVEOUT` handle/header teardown races (`desktop/win/win_audio.h`) by restoring single-thread worker ownership of `hwo`, validating both `waveOutOpen` return codes, and skipping `DeleteCriticalSection(&g_cs)` on shutdown if a playback thread join ever timed out.
  - Fixed stale asynchronous `MM_WIM_DATA` / `MM_WIM_CLOSE` messages from a closed capture session aborting a newly started recording by stamping a monotonic `g_capture_gen` into `WAVEHDR.dwUser`, draining queued `MM_WIM_*` messages via `PeekMessageA` (`134` DLL imports), and verifying `(HWAVEIN)wp == g_wave_in`.
  - Enabled `-fstack-clash-protection` in `scripts/build_win_pe.py` so `>4 KB` frames in vendored decoders and Vorbis `alloca()` emit inline 4 KB stack-probing loops (`7` probe loops, `0` `__chkstk`), hardened `win_write_handle()` console fallback (`CONOUT$`), added `CreateWindowExA`/`GetMessageA` failure checks, and fixed LP64 `LONG_MAX` and `realloc(p, 0)` in `desktop/win/win_inc/`.
- **Core C DSP, Coaching & Decoder Fixes (`core/`)**:
  - Fixed YIN `tau_min` rising-shoulder guard (`core/vga_dsp.h`) to skip the entire monotonically rising shoulder of a `< tau_min` valley (preventing false ~432 Hz pitch lock on strong-H2 female vowels) and descended to the true local minimum after the `+22%` shoulder-ripple scan (fixing F0/aperiodicity bias on low-male H5 vowels).
  - Fixed a potential NULL dereference when `out->vowel_points` allocation fails (`out->n_vowel_points = out->vowel_points ? nf12 : 0`) plus NULL array pointer guards in `vga_format_json()`, added `x44 != NULL` and silent-band guards in `vga_estimate_bandwidth()`, fixed nonbinary breathy+fry coaching (`nb_gl_dir == 2`) in 14 non-EN/DE languages accidentally emitting the female 210 Hz card (`core/vga_coaching.h`), aligned Pillar 2's `Active`/`Limited` bandwidth threshold to `5000 Hz`, and guarded MP3 bitrate duration estimation to only run when hitting the 90s frame cap (`core/vga_decoders.h`).
- **Desktop Shared UI & Linux Wayland/X11/Audio Fixes (`desktop/ui/`, `desktop/linux/`, `scripts/`)**:
  - Split `invalidate_md_cache()` into locked/unlocked variants to eliminate main/worker double-free and non-recursive mutex re-entry deadlocks, synchronized `g_lang`/`g_identity`/`g_expl`/`g_active_drill`/`g_toast_*`/`g_error_msg` mutations under `VGA_LOCK()`, guarded `ACT_PRACTICE_LIVE` during analysis, queued rapid Noise Filter clicks via `g_reanalyze_pending`, fixed a 1-byte OOB read on `--lang ""`, clamped scrolled chart hover hit-testing (`vga_mouse_in_clip()`), aligned pillar card measurement width (`cw - 206`), and prevented Expert-mode CTA button overlap at medium widths.
  - Fixed Wayland compositor SHM `wl_buffer` leaks (sending `wl_buffer::destroy` before `wl_proxy_destroy`), `wl_pointer`/`wl_keyboard` release opcodes, `wl_keyboard::keymap` FD leak, `wl_display_cancel_read` imbalance + X11 fallback on configure disconnect, unmaximize dimension restoration, and added `wp_cursor_shape_manager_v1` cursor support (`desktop/linux/linux_wayland.h`).
  - Switched `linux_now_ms()` to `CLOCK_MONOTONIC` (`SYS_clock_gettime`), fixed X11 `XLookupString` for NumLock/AltGr `[`/`]`, X11 `_NET_WM_STATE` deletion on unmaximize, X11 clipboard race with `xclip`/`xsel` + ICCCM `TARGETS`/`property==None`, X11 `XdndEnter`/`XdndFinished` protocol handling, ALSA playback `played = 1`, FFmpeg relative-path colon guard, built-in file dialog 256-byte names / `.mkv` / overwrite guard / double-click reset, and `LC_ALL=C` `readelf` auditing in `scripts/build_linux.sh`.
- **Android Studio, JNI & Build Security Fixes (`android/`, `scripts/`)**:
  - Fixed tablet/landscape Sidebar & Nav Rail tabs, Play, and Export remaining clickable during Live Recording and Analyzing (preventing silent background mic & wake-lock leaks), fixed `enterLiveMode()` duplicate taps, always released `LiveRecorder` in `onDestroy()`, and added `keyboard|navigation|mcc|mnc` to `android:configChanges`.
  - Fixed `AudioTrack.write()` negative error codes (`ERROR_DEAD_OBJECT`) spinning indefinitely in `AudioEngine.AudioPlayer`, fixed `AudioPlayer.seekToSec()` playhead jump window, moved `LiveRecorder.joinThreads()` outside `synchronized` with OOM cleanup, and fixed `MediaCodec` `outBuf.limit()` ordering, negative `getSampleTime()`, `AssetFileDescriptor` offsets, `>80 MB` MediaCodec fallback, and `resolveLocalFileUri()` error classification.
  - Replaced fragile raw-JSON substring checks (`"\"CANCELLED\""`, `"\"error\""`) with structural `JSONObject` parsing (preventing filenames like `CANCELLED.wav` from stalling analysis), fixed multi-line exception JSON escaping, ignored `FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY`, guarded stale `fetchPlaybackPcmAndRun`/`onFinished` callbacks, fixed JNI pending-exception `ExceptionClear` on OOM and trailing high-surrogate handling, fixed API 24–25 Light Status Bar icons, blocked TalkBack/focus behind modals, capped export filename stems, fixed `ExportController` `Throwable` cleanup, and eliminated signing password exposure in `ps` argv via `env:` pass modes in `scripts/build_android_apk.sh` plus signal-safe cleanup in `scripts/setup_android_toolchain.sh`.

---

## [v1.5.3](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.3) — 2026-12-22

### Security Hardening, Audit-Driven Reliability Fixes & Expanded QA Harness
- **Supply-Chain & Signing Security (`scripts/`, `desktop/linux/`)**:
  - Removed the hardcoded keystore password from `scripts/build_android_apk.sh`; release builds now read `VGA_ANDROID_KEY_PASS` or `VGA_ANDROID_KEY_PASS_FILE` (defaulting to a private `chmod 600` `$HOME/.config/vga-release-signing.pass` file outside the repository) and fail loudly if unset.
  - Added SHA-256 checksum verification for both Adoptium JDK 17 (`binary.package.checksum`) and Google `cmdline-tools` (`repository2-3.xml`) downloads in `scripts/setup_android_toolchain.sh` prior to archive extraction.
  - Eliminated the world-writable `/tmp/voice-gender-analyzer-cfg` settings fallback in `desktop/linux/linux_os.h` (preferring `$XDG_CONFIG_HOME`, `$HOME/.config`, or `$XDG_RUNTIME_DIR` with `0700` permissions) and switched Linux settings writes to `O_NOFOLLOW` + `0600` (`linux_write_file_bytes_nofollow`).
- **Core C Decoders & Report Safety (`core/`)**:
  - Zeroed `out` (`memset(out, 0, sizeof(*out))`) at entry of `vga_decode_memory_file()` so failed decodes leave uninitialized caller structs safe for `vga_free_audio_data()`.
  - Extended `vga_try_decode_wav()` to collect and concatenate multiple sequential `data` chunks (up to 32 chunks) instead of truncating at the first chunk.
  - Added `vga_scrub_result_scalars()` to sanitize non-finite (`NaN`/`Inf`) scalar fields across `vga_format_markdown_dated()` and `vga_format_markdown_ex()` while keeping Win64 MS-ABI stack frames `< 2 KB`.
- **Linux, Windows & Shared Desktop UI (`desktop/ui/`, `desktop/linux/`, `desktop/win/`, `scripts/`)**:
  - Fixed Linux built-in file dialog `g_fdlg.entries` memory leak on reopen and shutdown (`desktop/linux/linux_fdlg.h`, `linux_main.c`), moved `signal(SIGPIPE, SIG_IGN)` to one-time startup initialization (restoring `SIG_DFL` in clipboard/ffmpeg child processes), added `usleep(2000)` backoff on ALSA `snd_pcm_readi() == 0`, and hardened X11 `WM_PROTOCOLS` + Xdnd `XGetWindowProperty` format/bounds checks (`desktop/linux/linux_x11.h`).
  - Hardened Windows audio teardown (`desktop/win/win_audio.h`, `win_main.c`): `stop_win_audio_playback()` now resets the active `HWAVEOUT` with a race-free busy counter before waiting, `WM_DESTROY` uses a bounded `3000 ms` timeout instead of `INFINITE`, and `scripts/build_win_pe.py` raises `RuntimeError` instead of silently falling back to a stale version tuple if `VGA_APP_VERSION` fails to parse.
  - Fixed `vga_launch_reanalysis_with_gate()` (`desktop/ui/vga_desktop_ctrl.h`) so changing room noise gate never interrupts active audio playback when cached audio is missing or `< 0.25s`, added NaN-safe range checks in `desktop/ui/vga_ui_charts.h`, and widened take-popover index buffer (`desktop/ui/vga_ui_modals.h`) for zero `-Wformat-truncation` warnings.
- **Android High-Sample-Rate Memory Cap & Session Guard (`android/`)**:
  - Added integer-factor boxcar decimation in `AudioMediaHelper.decodeWithMediaCodec()` for high-sample-rate streams (`> 48 kHz`, e.g., `96 / 192 / 384 kHz`), keeping full `90s` analysis duration and `<= 0.0%` acoustic delta while bounding Java + JNI PCM memory to `<= 48 kHz × 90s` (~17 MB instead of ~276 MB).
  - Added an `AtomicInteger sessionGen` generation token to `AudioEngine.LiveRecorder` checked across capture/eval threads and under `synchronized` buffer writes so a stalled HAL thread can never interleave samples into a subsequent recording session.
- **Expanded QA Suite & New Desktop UI Harness (`tests/`, `Makefile`)**:
  - Added `tests/test_ui_harness.c` (`171` checks) exercising the shared desktop canvas, charts, modals, controller, INI roundtrip, CLI parser, NaN chart inputs, and gate re-analysis playback guard directly in pure C without windowing dependencies.
  - Added `make test-core` (`tests/run_qa_all.sh --core-only`), honest sanitizer fallback warnings + strict `VGA_CI=1` ASan/UBSan enforcement, runtime printf-format-token parity checks across all 16-language tables in `core/vga_i18n.h` (`138,890` core checks), and ephemeral dev-keystore support for fresh-clone `make test`.

---

## [v1.5.2](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.2) — 2026-12-19

### Whole-Codebase Bug Hunt & Reliability Fixes (Core C, Linux, Windows, Android)
- **Core C DSP, Decoders, Session & Formatters (`core/`)**:
  - Fixed `vga_yin_pitch_track()` returning early without initializing outputs on OOM (now returns `int` with safe sentinel initialization and caller checks) and fixed `hann640` subharmonic guard blindly halving `F0` on OOM.
  - Fixed exact `0.25s` clips at `96/192/384 kHz` being wrongly rejected after `-> 44100 -> 16000` cascade resampling (`floor(n_in * sr_out / sr_in + 1e-9)`).
  - Fixed self-clone destruction/leak in `vga_clone_result()` and `vga_clone_audio_data()` (`if (src == dst)` guard before `memset`), added `isfinite()` guards to `vga_build_playable_pcm16_pair()` peak scan and `vga_format_json()` numeric serialization (eliminating invalid `nan`/`inf` JSON tokens).
  - Hardened `WAVE_FORMAT_EXTENSIBLE` WAV parsing (require `>= 40` bytes + KS GUID match), extensionless MP3 sync scanning (scan full 4 KB window), little-endian IEEE float/double reads, FLAC/OGG `realloc` OOM failure propagation, `H1-A3` Nyquist guard (`orig_sr >= 6500`), `vga_eval_live_buffer()` sample-rate clamping (`4–384 kHz`), and `vga_sb_reserve()`/`vga_sb_vprintf_impl()` overflow and error propagation.
  - Fixed `vga_build_coaching()` for `1 <= max_items < 6`, sanitized `format_name`/`codec`/`date_str`/multi-line coaching text in Markdown reports, and aligned `li >= 2` nonbinary airy+fry and female fry-only coaching messages with EN/DE.
- **Desktop Shared UI & Linux Backend (`desktop/ui/`, `desktop/linux/`)**:
  - Fixed global `SIGPIPE` staying `SIG_IGN` after copying report to clipboard (which broke `ffmpeg` `>90s` pipe decoding in the child process); restored `SIG_DFL` in `ffmpeg` child and saved/restored `SIGPIPE` around clipboard writes.
  - Fixed non-recursive mutex deadlock inside `vga_paint_desktop_scene()` by splitting `vga_play_total_dur_s_locked()` / `vga_get_play_pos_s_locked()`, and added `VGA_LOCK()` synchronization around `vga_set_toast()` and toast expiry in `vga_tick_anim_20ms()`.
  - Fixed Russian/Ukrainian `Details` noise-reduction truncation (`char vbuf[160] -> char vbuf[320]`), header popover `y`-anchor (`g_header_h`), PNG Report Card left subtitle width, Live prompt title width, nonbinary take delta chips, tooltip viewport clamping, unconditional radar hit-rect registration, `ACT_SET_LANG` non-blocking default device relabeling, `ACT_TAB_SELECT` active-recording safety, and strict CLI validation (`--lang`, `--scale`, `--noise-gate`, `--`, duplicate positional args, `--dump-screenshots` requiring `--self-test-gui`).
  - Hardened Linux capture error reporting (PulseAudio/ALSA unplug clears `g_live_active` with toast), Wayland `POLLHUP|POLLERR` disconnect exit, deferred busy `wl_buffer` destruction, seat unplug & keyboard-leave modifier clearing, X11 `%00` URI rejection, `XdndFinished` accuracy, `ConfigureNotify` coalescing, dynamic `>1024`-entry built-in file dialog with overwrite confirmation & fractional scroll accumulation, and full PangoCairo symbol/clip/UTF-8 validation.
- **Windows Freestanding PE32+ (`desktop/win/`, `scripts/`)**:
  - Fixed `MSVCRT._vsnprintf` silent JSON/Markdown truncation by importing `_vscprintf` (`133` total DLL imports across `7` System32 DLLs), added `AttachConsole`/`GetConsoleMode`/`WriteConsoleW` for interactive console CLI/error output, and implemented exact `CommandLineToArgvW` backslash/quote escaping in `parse_cmdline_tokens()`.
  - Fixed `CreateFontA` em-height (`-hpx`), C99 `NaN` handling in `fmax`/`fmin` and exact halfway `round()`, strict UTF-8/UTF-16 surrogate & overlong validation, `win_read_file_alloc()` short-read rejection, `\r\n` clipboard conversion, `waveInOpen`/`waveOutOpen` `uint64_t` device IDs, per-playback-job generation token + `prepared_count == 0` guard, `MM_WIM_CLOSE`/`waveInAddBuffer` error handling, `GetKeyState(VK_CONTROL)`, `WM_CAPTURECHANGED`, `WM_DPICHANGED`, startup error toast, and explicit relocation-type error in `build_win_pe.py`.
- **Android JNI, Java & Build Script (`android/`, `scripts/`)**:
  - Replaced dual-`volatile` `UiStrings` cache race with immutable `LangCache` + `AtomicReferenceArray<String[]>`, added `ACTION_VIEW`/`ACTION_SEND` stale-modal dismissal & `stopLiveMeterTicker()`, `pendingRevertGateIdx` rollback on Back cancel, async playback PCM fetch (eliminating UI-thread ANR risk on 90s clips), and fixed `resetSettingsToDefaults()` theme/system-bar/boost refresh when `gateChanged == true`.
  - Scoped `LiveRecorder` session lifecycle (`AtomicBoolean sessionActive`, local `NoiseSuppressor`/`AcousticEchoCanceler`) and synchronized `AudioPlayer.thread` shutdown, distinguished JNI decode errors (`"error_kind":"decode"`) for `MediaCodec` fallback, hardened `MediaCodec` sample-rate/offset/limit bounds and MPEG header probing, fixed `TransportScrubberView` time-binned waveform bars, narrow-width live band label overlap, `ChartViews` `NaN`/tooltip width capping, `ExportController` `ApplicationContext` & share-sheet `safPickerOpen` handling, `VgaShareProvider` `.txt` MIME type, API 30+ `getCurrentWindowMetrics()`, and array-safe quoting in `build_android_apk.sh`.

---

## [v1.5.1](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.1) — 2026-12-08

### Cross-Platform Unification Completion & Verified Dead-Code Pruning
- **Unified Native Report Card, Voiced-Speech Counter & Playable PCM Pair**:
  - Routed Android `1400x1540` PNG Studio Report Card encoding directly through `core/vga_export.h` (`vga_encode_png_bgra_mem` via `NativeBridge.nativeEncodePngArgb`), eliminating the duplicate Java PNG encoder and duplicated Canvas helpers in `ReportCardRenderer.java`.
  - Extracted the rolling live voiced-duration analyzer into `core/vga_dsp.h` (`vga_count_voiced_sec_i16`), replacing the 125-line copy-pasted JNI copy in `vga_android_jni.c`.
  - Unified desktop and Android `44.1 kHz` raw/boosted playback buffer generation onto `vga_build_playable_pcm16_pair` (`core/vga_session.h`), unified Linux & Win32 pointer/resize/DPI-coordinate/offscreen report-card rendering into `desktop/ui/`, and auto-derived Windows `VS_VERSION_INFO` (`1.5.1.0`) directly from `VGA_APP_VERSION` in `core/vga_i18n.h`.
- **Deduplicated 16-Language Extended Catalog & Compiler-Enforced Pruning**:
  - Merged 29 identical desktop/Android extended UI entries (`544` redundant localized strings) in `core/vga_i18n_ext.h`, removed zero-caller UI/extended keys, and upgraded `UiStrings.java` with pure-Java volatile-cached locale resolution (`0` JNI calls during `onDraw()`).
  - Enabled strict `-Wunused-function` across GCC Linux, freestanding MS-ABI Win64, and 3-ABI Clang NDK builds plus `javac -Xlint:all` across all 19 Android Java classes (`0` compiler warnings), pruning verified dead functions, write-only fields, unused Linux `--wrap`/stub symbols, and `31` unused Win32 `.idata` DLL imports (`158 -> 127` imports).

### Edge-Case Bug Fixes, Unicode/Locale Hardening & QA Expansion
- **Android Multi-Take, Live Pause & Accessibility Fixes**:
  - Guarded **Settings -> Room Noise Gate** re-analysis when viewing an archived session take so changing room sensitivity saves the preference without overwriting the latest take's metadata.
  - Held last voiced live metrics (`%F / %M`, median `F0`, `VTL`) smoothly across brief speech pauses (`>3s` breaths) instead of snapping the live spectrum gauge back to `50% / 50%`.
  - Routed Android UI typography through `COMPLEX_UNIT_DIP` scaled by `ThemePalette.fontScale` (`0.85x–1.50x` clamp) so OS `200%` accessibility font scale never clips cards or controls, disabled automatic cloud preference backup (`android:allowBackup="false"`), and cleaned up empty orphan SAF files on write errors.
- **Win32 Full UTF-16 Wide I/O, Dynamic CLI Tokenizer & HiDPI Startup**:
  - Replaced fixed-buffer Win32 command-line tokenization with dynamic `GetCommandLineW` UTF-16 -> UTF-8 allocation and switched file I/O, Open/Save dialogs, Explorer drag-and-drop, and WinMM device names to Wide (`*W`) APIs so arbitrary Unicode paths work regardless of Windows ANSI codepage.
  - Added startup `GetDeviceCaps(LOGPIXELSX)` HiDPI scale auto-detection, fixed numpad `1..5` tab double-dispatch, and joined background Win32 threads cleanly before `DeleteCriticalSection`.
- **Linux Wayland/X11, `ffmpeg` Pipe & Core Sanitizer Hardening**:
  - Fixed Linux `>90s` `ffmpeg` fallback false failures on intentional `90s` pipe close (`SIGPIPE`), added Wayland unmaximize dimension restoration and double-busy `wl_shm` buffer protection, tracked X11 `_NET_WM_STATE` maximize changes, hardened `vga_hz_to_note(NaN/Inf)` and `VgaStrBuf` OOM/comma-decimal locale safety (`vga_sb_printf_json`), sanitized Markdown filenames, and expanded `make test` with C <-> Java enum parity and `de_DE.UTF-8` RFC 8259 JSON skeleton verification.

---

## [v1.5.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.5.0) — 2026-12-07

### Unified Cross-Platform Architecture ("Approach A" Monorepo & Modular Refactor)
- **Unified Multi-Platform Core (`core/`)**: Consolidated all shared psychoacoustic DSP, multi-format decoders (`vga_decoders.h`, `core/third_party/`), coaching & unified localized Markdown/JSON formatters (`vga_coaching.h`), lossless `1400x1540` PNG & `44.1 kHz` WAV memory encoders (`vga_export.h`), rollover-safe session take & time utilities (`vga_session.h`), and a single 16-language UI + extended string catalog (`vga_i18n.h` + `vga_i18n_ext.h`, `2,576` extended strings) shared natively across Linux, Windows, and Android JNI.
- **Shared Desktop Controller & Submodules (`desktop/ui/`, `desktop/linux/`, `desktop/win/`)**: Decomposed monolithic desktop entry points into clean, focused submodules — shared SDF software canvas (`vga_canvas.h`), charts (`vga_ui_charts.h`), studio views (`vga_ui_views.h`), modals & report card renderer (`vga_ui_modals.h`), and unified state/input controller (`vga_desktop_state.h`, `vga_desktop_ctrl.h`) backed by modular Linux (`X11`, `Wayland`, `PangoCairo`, `PulseAudio`/`ALSA`, native file dialog) and freestanding Windows (`Win32 GDI`, `WINMM`, `Comdlg32`) OS layers.
- **Modular Android Native Studio & JNI Take Ring (`android/`)**: Split the Android frontend into 19 focused Java classes under `com.n3k0ch1.vga`, eliminated duplicated Java translation tables by routing all 16-language extended strings through JNI (`NativeBridge.nativeGetExtStrings`), and introduced a native C 5-slot session take ring (`g_jni_takes[5]`) enabling instant re-localization (`nativeReformatTake`) and localized Markdown/JSON/PNG export on archived takes.
- **1-Command Monorepo Build, Standalone Exporters & 4-Phase QA Suite**: Added top-level `Makefile` targets (`make`, `make all`, `make linux`, `make windows`, `make android`, `make test`, `make export-workspaces`) plus `tests/` (`138,145` UBSan/trap assertions, `PROT_NONE` page-guarded WAV/MP3/FLAC/OGG decoder fuzzing, offscreen headless GUI snapshot verification, PE32+ zero-`chkstk` audit, and `16 KB` Android ELF alignment audit).

### DSP Precision, Reliability & UX Improvements
- **Dead-Room Silence & Stationary Background Hum Protection**: Added a `-66 dBFS` post-HPF silence floor guard, a `+34.0 dB` normalization gain ceiling, and adaptive high-unvoiced-ratio noise-floor gating so silent rooms or faint `50/60/100 Hz` ADC/mains hum are cleanly rejected instead of over-amplified into phantom voiced frames, while preserving `-38 dBFS` quiet distant-mic speech accuracy.
- **Unified 90-Second Live Capture Ceiling & Duration Transparency**: Aligned live microphone capture auto-completion on Linux, Windows, and Android to the `90.0s` DSP & playback window so live recordings never record past the analysis boundary, and added `analyzed / total` duration readouts when external files exceed `90s`.
- **Cross-Mode Scroll State & Export Sheet Consistency**: Tagged Android scroll containers by active screen mode and tab so launching **Practice in Live Mode** from a scrolled **Voice Coach** card opens Live Studio cleanly at the top (revealing the Active Coaching Drill banner immediately) and restores the exact coaching scroll offset upon returning; hid `WAV Boost` status pills on archived-take export sheets; added a `1.5s` Wayland initial `xdg_surface.configure` poll timeout; and upgraded time formatting (`59.96s -> 1:00.0`) to integer-tenths rollover-safe math.

---

## [v1.4.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.4.0) — 2026-12-07

### 16-Language Global Localization & Instant Header Switcher
- **6 New Full-Stack Languages (`16` Total)**: Added complete native translations for Simplified Chinese (`zh` — 中文), Korean (`ko` — 한국어), Turkish (`tr` — Türkçe), Ukrainian (`uk` — Українська), Swedish (`sv` — Svenska), and Indonesian (`id` — Bahasa Indonesia) alongside `en`, `de`, `es`, `fr`, `it`, `pt`, `nl`, `pl`, `ru`, and `ja` across UI chrome, 5-pillar cards, directional coaching roadmaps, report card exports, and headless CLI output.
- **1-Click `🌐` Top-Bar Language Pill & Locale Aliasing**: Switch UI and coaching language immediately from Onboarding or the main Studio header (`4x4` / `8x2` desktop grids and native Android popup menu) with CJK/Hangul/Cyrillic system font discovery and automatic BCP-47 locale prefix mapping (`zh-CN`, `zh-TW`, `pt-BR`, `in-ID`, `uk-UA`, etc.).

### Multi-Take Session Biofeedback & Live Studio Signal Metering
- **In-Session Multi-Take Progress Comparison**: Retains up to 5 analyzed takes in memory per session (`Take N/M ▾` switcher plus `[` / `]` keyboard shortcuts on desktop) with goal-aware progress delta chips (`Δ %`, `Δ F0 Hz`, `Δ VTL cm`) and a shaded reference ghost marker on the main voice spectrum gauge.
- **Real-Time Microphone Level Meter & Voice Goal Target Zone**: Added a 24-segment desktop dBFS LED meter and 22 fps Android VU bar (`Too Quiet`, `Optimal`, `Clipping` peak hold) paired with a shaded Voice Goal target pitch band (`Female 175–255 Hz`, `Male 85–150 Hz`, `Nonbinary 135–195 Hz`) and live target-lock readout on the scrolling `F0` timeline.
- **Streamlined Studio Layout & Decluttered Mobile Charts**: Replaced verbose Overview coaching callouts with a compact 1-line coaching CTA, moved Android `Open` and `Record` controls into compact top-bar icon pills on **Pitch & Trend**, **Resonance**, and **Details** (~`56 dp` of reclaimed vertical chart space), and added subtle glassmorphic top-edge specular card highlights.

### Psychoacoustic DSP Accuracy & Safety Hardening
- **Adaptive `/s/` vs. `/ʃ/` Sibilant Separation**: Upgraded fricative spectral Center of Gravity (`CoG`) analysis with 1D 2-means centroid clustering when broad sibilant spread is detected, isolating crisp alveolar `/s/` energy from postalveolar `/ʃ/` ("sh") words in mixed reading passages.
- **High-`F0` Formant & End-of-Phrase Fry Resilience**: Added glottal source-pole and harmonic-split `F1` guards in Burg/LPC band assignment for high-pitched voices (`F0 >= 220 Hz`), and decoupled trailing end-of-phrase creaky vocal fry from modal sentence-floor (`P10`) pitch coaching.
- **Decoder & Comparator Hardening**: Fortified 32-bit RIFF/WAV chunk boundary arithmetic against integer wraparound and hardened internal percentile sorting comparators for strict `NaN`-safe ordering across `GLIBC <= 2.14` ELF, freestanding MS-ABI PE32+ (`< 1.5 KB` stack frames, `0` `chkstk`), and `16 KB` page-aligned 3-ABI Android NDK builds.

---

## [v1.3.0](https://github.com/N3K0CH1/voice-gender-analyzer/releases/tag/v1.3.0) — 2026-12-07

### 5-Pillar DSP Engine & Audio Decoders
- **~11x Faster Blackman-Sinc Resampler**: Replaced direct transcendental evaluation with an interpolated lookup-table Blackman-sinc resampler featuring an anti-aliased multi-stage cascade across `4 kHz – 384 kHz` (`1–32` channels), steady-state `70 Hz` high-pass DC conditioning, and denormal flushing.
- **~3x Faster Harmonic Analysis**: Optimized glottal spectral tilt (`H1-H2`) and harmonic tracking via pre-windowed Goertzel DFT evaluation with zero accuracy drift against reference recordings.
- **Pitch & Baritone Subharmonic Accuracy**: Added `>156 Hz` strong-`H2` harmonic subharmonic doubling protection, octave despiking, narrowband LPC / VTL / `H1-H2` bandwidth guards, and full live-microphone vs. offline file F0 parity.
- **Hardened Multi-Format Decoders**: Expanded container and bit-depth resilience across WAV (`8/16/24/32-bit` PCM, `32/64-bit` IEEE float, A-law, mu-law, `WAVEFORMATEXTENSIBLE` GUIDs, odd-padded RIFF chunks), MP3 (ID3v2 / VBR via `minimp3`), FLAC (`dr_flac`), and OGG Vorbis (`stb_vorbis`).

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
- **Unified Multi-Platform Architecture**: Published standalone, IDE-ready native workspaces for Linux (`main`), Windows (`windows`), and Android (`android`) sharing the core C psychoacoustic engine.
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
