.PHONY: default all linux windows android toolchain test test-core run clean distclean

default: linux
	@if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 || uname -s | grep -q '^MINGW64_NT'; then \
		$(MAKE) windows; \
	else \
		echo "[Hint] Skipping Windows build (install mingw-w64 / x86_64-w64-mingw32-gcc to also build Windows PE32+)."; \
	fi
	@TC="$${VGA_ANDROID_TOOLCHAIN:-$$HOME/.local/vga-android-toolchain}"; \
	if [ -x "$$TC/jdk-17/bin/javac" ] && [ -x "$$TC/sdk/build-tools/35.0.0/aapt2" ] && \
	   { [ -n "$${VGA_ANDROID_KEY_PASS:-}" ] || [ -n "$${VGA_ANDROID_KEY_PASS_FILE:-}" ] || [ -r "$$HOME/.config/vga-release-signing.pass" ]; }; then \
		$(MAKE) android; \
	else \
		echo "[Hint] Run 'make toolchain && VGA_ANDROID_KEY_PASS=... make android' to also build the Android Universal APK."; \
	fi

all: linux windows android

linux:
	bash scripts/build_linux.sh

windows:
	bash scripts/build_windows.sh

android:
	bash scripts/build_android_apk.sh

toolchain:
	bash scripts/setup_android_toolchain.sh

run: linux
	"$${VGA_LINUX_OUT:-./VoiceGenderAnalyzer-linux-x86_64}"

test:
	bash tests/run_qa_all.sh

test-core:
	bash tests/run_qa_all.sh --core-only

clean:
	rm -rf android/build build tests/build target

distclean: clean
	rm -f VoiceGenderAnalyzer-linux-x86_64 VoiceGenderAnalyzer-windows-x86_64.exe \
	      VoiceGenderAnalyzer-android-arm64-v8a.apk VoiceGenderAnalyzer-android-x86_64.apk \
	      VoiceGenderAnalyzer-android-universal.apk
