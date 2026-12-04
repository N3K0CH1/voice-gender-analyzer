.PHONY: all run clean

all:
	bash scripts/build.sh

run: all
	./build/VoiceGenderAnalyzer-linux-x86_64

clean:
	rm -rf build
