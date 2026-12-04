# Voice Gender & Acoustic Analyzer — Linux Source (`v1.2.2`)

> **Platform Branches:** `main` holds the **Linux** edition, [`windows`](../../tree/windows) holds the **Windows** edition, and [`android`](../../tree/android) holds the **Android** edition. Prebuilt binaries are distributed via GitHub Releases rather than tracked in source branches.

Standalone C/X11 source workspace for the native Linux x86_64 desktop application. Drag this folder directly into **Visual Studio Code** (or another IDE/editor) to browse, edit, build, run, and debug.

## Folder Structure

```text
source_linux/
├── .vscode/                  # VS Code IntelliSense, build/clean tasks, and GDB launch config
├── scripts/
│   └── build.sh              # Portable GLIBC <= 2.17 native build & ELF symbol audit script
├── src/
│   ├── core/                 # Shared DSP, decoders wrapper, i18n, coaching, export, and UI engine
│   ├── platform/             # Native X11/PulseAudio/ALSA entry point & GLIBC symver compat layer
│   └── third_party/          # Vendored MP3 (minimp3), FLAC (dr_flac), OGG/Vorbis (stb_vorbis)
├── Makefile                  # `make`, `make run`, `make clean`
└── README.md
```

## Requirements

- **Compiler & binutils:** `gcc`, `binutils` (`readelf`), `file`, `bash`, `make` (optional)
- **No dev header packages required:** X11 (`libX11.so.6`), PulseAudio (`libpulse-simple.so.0`), and ALSA (`libasound.so.2`) are loaded dynamically at runtime via `dlopen`.

## Building & Running

### Command Line
```bash
make            # builds build/VoiceGenderAnalyzer-linux-x86_64
make run        # builds and launches the GUI app
make clean      # removes build/
```
Or invoke the build script directly:
```bash
bash scripts/build.sh
./build/VoiceGenderAnalyzer-linux-x86_64 --version
```

### Visual Studio Code
1. Open or drag `source_linux/` into VS Code.
2. Accept the recommended C/C++ extension (`ms-vscode.cpptools`) if prompted.
3. Press `Ctrl+Shift+B` to run **Build Linux Binary**, or `F5` to build and launch under GDB.
