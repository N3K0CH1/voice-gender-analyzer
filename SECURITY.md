# Security Policy

## Supported Versions

Only the latest release line receives active security updates:

| Version | Supported |
| :--- | :---: |
| `v3.2.x` | :white_check_mark: |
| `v3.1.x` | :x: |
| `v3.0.x` | :x: |
| `v2.2.x` | :x: |
| `v2.1.x` | :x: |
| `v2.0.x` | :x: |
| `v1.x` | :x: |

## Privacy & Threat Model

**Voice Gender & Acoustic Analyzer** is designed from the ground up as a **100% offline, zero-telemetry** acoustic studio:

- **Zero Network Access:** The desktop and Android applications make no outbound network requests and collect zero analytics or crash reports. Android APKs declare only optional `RECORD_AUDIO` (`0` `INTERNET` permissions), `android:allowBackup="false"`, and API 31+ `dataExtractionRules` disabling cloud backup and device transfer.
- **Hardened Untrusted Media Parsing:** All pure-Rust container/codec sanitizers (`crates/vga-core/src/decoders/sanitize/`) pre-validate WAV/ADPCM, FLAC, OGG/Vorbis, MP3, MP4/M4A/MOV, MKV/WebM, AIFF/AIFC, and ADTS headers with strict bounds and CPU/memory caps before invoking `Symphonia`. Core DSP, design-token, icon, and chart crates (`vga-core`, `vga-tokens`, `vga-icon`, `vga-charts`) contain **zero `unsafe` blocks**.
- **Sandboxed Fallbacks:** Desktop `ffmpeg` fallback runs offline with `-protocol_whitelist file,pipe`, explicit format whitelisting, `O_NONBLOCK` regular-file verification, and a hard timeout. Android `content://` and `file://` URI loaders enforce canonical path and provider confinement (`validateReadableUri`).

## Verifying Official Release Artifacts

Every official release published on [GitHub Releases](https://github.com/N3K0CH1/voice-gender-analyzer/releases) includes `SHA256SUMS.txt` and verifiable **GitHub Build Provenance Attestations**:

```bash
# 1. Verify SHA-256 checksum
sha256sum -c SHA256SUMS.txt --ignore-missing

# 2. Verify GitHub Build Provenance Attestation (requires GitHub CLI `gh`)
gh attestation verify VoiceGenderAnalyzer-linux-x86_64 --owner N3K0CH1
gh attestation verify VoiceGenderAnalyzer-windows-x86_64.exe --owner N3K0CH1
gh attestation verify VoiceGenderAnalyzer-android-arm64-v8a.apk --owner N3K0CH1
```

## Reporting a Vulnerability

If you discover a security flaw (such as a container parser crash/OOM/DoS, Android URI confinement bypass, or build/supply-chain issue), please report it privately so it can be fixed before public disclosure:

- **Preferred:** Open a private [GitHub Security Advisory](https://github.com/N3K0CH1/voice-gender-analyzer/security/advisories/new).
- **Please include:** Affected version and platform, minimal reproduction steps or malformed test input, and impact summary.
- **Do not** open a public GitHub Issue for undisclosed security vulnerabilities.

Thank you for helping keep Voice Gender & Acoustic Analyzer safe and private for everyone.
