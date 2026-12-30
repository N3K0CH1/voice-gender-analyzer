.PHONY: default all linux windows android toolchain test test-core test-matrix run clean distclean

default: linux
	@if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 || uname -s | grep -q '^MINGW64_NT'; then \
		$(MAKE) windows; \
	else \
		echo "[Hint] Skipping Windows build (install mingw-w64 / x86_64-w64-mingw32-gcc to also build Windows PE32+)."; \
	fi
	@TC="$${VGA_ANDROID_TOOLCHAIN:-$$HOME/.local/vga-android-toolchain}"; \
	SDK_OK=0; \
	if [ -d "$$TC/sdk/build-tools" ] || [ -d "$${ANDROID_HOME:-/nonexistent}/build-tools" ] || [ -d "$${ANDROID_SDK_ROOT:-/nonexistent}/build-tools" ]; then SDK_OK=1; fi; \
	JDK_OK=0; \
	if [ -x "$$TC/jdk-17/bin/javac" ] || [ -x "$${JAVA_HOME:-/nonexistent}/bin/javac" ] || command -v javac >/dev/null 2>&1; then JDK_OK=1; fi; \
	if [ "$$SDK_OK" = "1" ] && [ "$$JDK_OK" = "1" ] && \
	   { [ -n "$${VGA_ANDROID_KEY_PASS:-}" ] || [ -n "$${VGA_ANDROID_KEY_PASS_FILE:-}" ] || [ -r "$$HOME/.config/vga-release-signing.pass" ]; }; then \
		$(MAKE) android; \
	else \
		echo "[Hint] Run 'make toolchain && VGA_ANDROID_KEY_PASS=... make android' to also build the Android APKs."; \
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

test-matrix:
	cargo test -p vga-tokens --no-default-features
	cargo test -p vga-core --no-default-features
	cargo test -p vga-core --no-default-features --features png-export
	cargo test -p vga-charts --no-default-features
	cargo test -p vga-app --no-default-features
	cargo test -p vga-app --no-default-features --features desktop-audio
	cargo test -p vga-icon --features png

clean:
	rm -rf android/build build tests/build target scripts/__pycache__

distclean: clean
	rm -f VoiceGenderAnalyzer-linux-x86_64 VoiceGenderAnalyzer-windows-x86_64.exe \
	      VoiceGenderAnalyzer-android-arm64-v8a.apk VoiceGenderAnalyzer-android-x86_64.apk \
	      VoiceGenderAnalyzer-android-universal.apk SHA256SUMS.txt
