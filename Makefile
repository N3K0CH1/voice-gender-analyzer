.PHONY: default all linux windows android toolchain test run export-workspaces clean distclean

default: linux
	@if command -v python3 >/dev/null 2>&1; then $(MAKE) windows; fi
	@if [ -x "$${VGA_ANDROID_TOOLCHAIN:-$$HOME/.local/vga-android-toolchain}/jdk-17/bin/javac" ]; then \
		$(MAKE) android; \
	else \
		echo "[Hint] Run 'make toolchain && make android' to also build the Android Universal APK."; \
	fi

all: linux windows android

linux:
	bash scripts/build_linux.sh

windows:
	python3 scripts/build_win_pe.py

android:
	bash scripts/build_android_apk.sh

toolchain:
	bash scripts/setup_android_toolchain.sh

run: linux
	./VoiceGenderAnalyzer-linux-x86_64

test:
	bash tests/run_qa_all.sh

export-workspaces:
	python3 scripts/export_workspaces.py

clean:
	rm -rf android/build build tests/build

distclean: clean
	rm -f VoiceGenderAnalyzer-linux-x86_64 VoiceGenderAnalyzer-windows-x86_64.exe VoiceGenderAnalyzer-android-universal.apk
