//! Phase 2: Linux ELF64, GLIBC <= 2.28, Parallel 16-Lang CLI, 7-Format Codec & GUI Self-Test.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use vga_core::{VGA_APP_VERSION, VGA_LANG_CODES};

use crate::elf::{parse_elf64, EM_X86_64};
use crate::synth::make_synth_wav;
use crate::{check_no_builder_path_leak, check_no_duplicate_embedded_fonts};

pub(crate) fn verify_linux(root: &Path, tmp_dir: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let bin = root.join("VoiceGenderAnalyzer-linux-x86_64");
    if !bin.is_file() {
        return Err(format!("Missing Linux binary: {}", bin.display()));
    }
    let elf_bytes = fs::read(&bin).map_err(|e| format!("read linux bin: {e}"))?;
    let elf = parse_elf64(&elf_bytes)?;
    if elf.e_machine != EM_X86_64 {
        return Err(format!(
            "Linux binary expected EM_X86_64 ({EM_X86_64}), got e_machine={}",
            elf.e_machine
        ));
    }
    if elf.has_rpath_or_runpath {
        return Err("Linux binary embeds RPATH or RUNPATH!".into());
    }
    let allowed: HashSet<&str> = [
        "libfontconfig.so.1",
        "libgcc_s.so.1",
        "libm.so.6",
        "libc.so.6",
        "libdl.so.2",
        "libpthread.so.0",
        "ld-linux-x86-64.so.2",
    ]
    .into_iter()
    .collect();
    if elf.needed.is_empty() || !elf.needed.iter().any(|l| l == "libc.so.6") {
        return Err(format!(
            "Linux binary DT_NEEDED table empty or missing libc.so.6 (got: {:?})",
            elf.needed
        ));
    }
    for lib in &elf.needed {
        if !allowed.contains(lib.as_str()) {
            return Err(format!(
                "Unexpected DT_NEEDED in Linux binary: {lib} (all: {:?})",
                elf.needed
            ));
        }
    }
    if elf.has_glibc_private {
        return Err("Linux binary references non-portable GLIBC_PRIVATE or GLIBC_ABI_* symbols!".into());
    }
    let (gmaj, gmin, gpat) = elf
        .max_glibc
        .ok_or("Could not parse GLIBC version from .gnu.version_r")?;
    if (gmaj, gmin, gpat) > (2, 28, 0) {
        return Err(format!(
            "Linux binary requires GLIBC_{gmaj}.{gmin}.{gpat} > GLIBC_2.28.0!"
        ));
    }
    check_no_builder_path_leak(&elf_bytes, root, "Linux ELF64")?;
    check_no_duplicate_embedded_fonts(&elf_bytes, root, "Linux ELF64")?;

    // Version, License, Help & negative flag checks
    let ver_out = Command::new(&bin)
        .arg("--version")
        .output()
        .map_err(|e| e.to_string())?;
    let ver_s = String::from_utf8_lossy(&ver_out.stdout);
    if !ver_out.status.success() || !ver_s.contains(VGA_APP_VERSION) || !ver_s.contains("N3K0CH1") {
        return Err(format!("Bad --version output: {ver_s}"));
    }
    let lic_out = Command::new(&bin)
        .arg("--license")
        .output()
        .map_err(|e| e.to_string())?;
    let lic_s = String::from_utf8_lossy(&lic_out.stdout);
    if !lic_out.status.success()
        || !lic_s.contains("N3K0CH1")
        || !lic_s.contains("SIL OPEN FONT LICENSE")
    {
        return Err("Bad --license output (missing GPL/OFL notices)".into());
    }
    let help_out = Command::new(&bin)
        .arg("--help")
        .output()
        .map_err(|e| e.to_string())?;
    let help_s = String::from_utf8_lossy(&help_out.stdout);
    if !help_out.status.success() || !help_s.contains(VGA_APP_VERSION) {
        return Err("Bad --help output".into());
    }

    let shot_bad = tmp_dir.join("should_fail_shots");
    let shot_bad_s = shot_bad.to_string_lossy().into_owned();
    let bad_arg_cases: Vec<Vec<&str>> = vec![
        vec!["--cli", "/dev/null", "--identity", "invalid_goal"],
        vec!["--bogus-unknown-flag"],
        vec!["--cli", "/dev/null", "--lang"],
        vec!["--cli", "/dev/null", "--lang", "xyz"],
        vec!["--cli", "/dev/null", "--lang", ""],
        vec!["--cli", "/dev/null", "--scale", "999"],
        vec!["--cli", "/dev/null", "--noise-gate", "999"],
        vec!["--dump-screenshots", &shot_bad_s],
    ];
    let bin_ref: &Path = &bin;
    std::thread::scope(|s| -> Result<(), String> {
        let handles: Vec<_> = bad_arg_cases
            .iter()
            .map(|args| {
                s.spawn(move || {
                    let st = Command::new(bin_ref)
                        .args(args)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status()
                        .map_err(|e| e.to_string())?;
                    if st.success() {
                        Err(format!("Flag case unexpectedly succeeded: {args:?}"))
                    } else {
                        Ok(())
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().map_err(|_| "panic in bad-flag check")??;
        }
        Ok(())
    })?;

    // Synthesize Female & Male clips in parallel (~10 ms)
    let fem_wav = tmp_dir.join("female_220hz.wav");
    let male_wav = tmp_dir.join("male_112hz.wav");
    std::thread::scope(|s| -> Result<(), String> {
        let h1 = s.spawn(|| {
            make_synth_wav(
                &fem_wav,
                220.0,
                [820.0, 2050.0, 2980.0, 4050.0],
                7800.0,
                1.35,
                3.0,
            )
        });
        let h2 = s.spawn(|| {
            make_synth_wav(
                &male_wav,
                112.0,
                [520.0, 1380.0, 2420.0, 3350.0],
                5400.0,
                0.95,
                3.0,
            )
        });
        h1.join().map_err(|_| "synth fem panic")??;
        h2.join().map_err(|_| "synth male panic")??;
        Ok(())
    })?;

    // Fail-closed ffmpeg check unless VGA_QA_ALLOW_NO_FFMPEG=1 is explicitly set
    let has_ffmpeg = Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !has_ffmpeg && env::var("VGA_QA_ALLOW_NO_FFMPEG").as_deref() != Ok("1") {
        return Err(
            "ffmpeg not found in PATH — refusing to skip 7-format + 96s MP3 parity checks (set VGA_QA_ALLOW_NO_FFMPEG=1 to override)".into(),
        );
    }

    let shot_dir = env::var("VGA_KEEP_SHOTS_DIR")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(| | tmp_dir.join("gui_shots"));
    fs::create_dir_all(&shot_dir).map_err(|e| e.to_string())?;
    let xdg_cfg_dir = tmp_dir.join("xdg_cfg");
    fs::create_dir_all(&xdg_cfg_dir).map_err(|e| e.to_string())?;

    let fem_ref: &Path = &fem_wav;
    let male_ref: &Path = &male_wav;
    let shot_ref: &Path = &shot_dir;
    let xdg_ref: &Path = &xdg_cfg_dir;

    let (shot_count, fmt_verified) = std::thread::scope(|s| -> Result<(usize, bool), String> {
        // 16 languages in parallel
        let lang_handles: Vec<_> = VGA_LANG_CODES
            .iter()
            .map(|&code| {
                s.spawn(move || -> Result<(), String> {
                    let out = Command::new(bin_ref)
                        .env("XDG_CONFIG_HOME", xdg_ref)
                        .args([
                            "--cli",
                            &fem_ref.to_string_lossy(),
                            "--lang",
                            code,
                            "--expl",
                            "combined",
                            "--identity",
                            "female",
                            "--noise-gate",
                            "1.00",
                        ])
                        .output()
                        .map_err(|e| e.to_string())?;
                    if !out.status.success() {
                        return Err(format!("CLI --lang {code} failed"));
                    }
                    let txt = String::from_utf8_lossy(&out.stdout);
                    if !txt.contains(VGA_APP_VERSION) || !txt.contains("N3K0CH1") {
                        return Err(format!("CLI --lang {code} missing version/author"));
                    }
                    Ok(())
                })
            })
            .collect();

        // JSON Female + Arrays + Male
        let json_f_h = s.spawn(move || -> Result<(), String> {
            let out = Command::new(bin_ref)
                .env("XDG_CONFIG_HOME", xdg_ref)
                .args([
                    "--json",
                    &fem_ref.to_string_lossy(),
                    "--arrays",
                    "--lang",
                    "de",
                    "--expl",
                    "combined",
                    "--identity",
                    "female",
                    "--noise-gate",
                    "1.00",
                ])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err("CLI --json female failed".into());
            }
            let v: serde_json::Value =
                serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
            let fp = v["female_pct"].as_f64().unwrap_or(0.0);
            let f0 = v["f0_median"].as_f64().unwrap_or(0.0);
            if fp <= 72.0 || !(208.0..=232.0).contains(&f0) {
                return Err(format!("Unexpected female JSON: female_pct={fp}, f0={f0}"));
            }
            if v["pillars"].as_array().map(|a| a.len()).unwrap_or(0) != 5 {
                return Err("Expected 5 pillars in JSON".into());
            }
            if v["coaching"].as_array().map(|a| a.len()).unwrap_or(0) < 3 {
                return Err("Expected >=3 coaching items in JSON".into());
            }
            if v["pitch_curve"].as_array().map(|a| a.len()).unwrap_or(0) <= 50
                || v["vowel_points"].as_array().map(|a| a.len()).unwrap_or(0) <= 10
                || v["modal_f0_values"].as_array().map(|a| a.len()).unwrap_or(0) <= 20
            {
                return Err("Missing expected --arrays payload in JSON".into());
            }
            Ok(())
        });

        let json_m_h = s.spawn(move || -> Result<(), String> {
            let out = Command::new(bin_ref)
                .env("XDG_CONFIG_HOME", xdg_ref)
                .args([
                    "--json",
                    &male_ref.to_string_lossy(),
                    "--lang",
                    "tr",
                    "--expl",
                    "expert",
                    "--identity",
                    "male",
                    "--noise-gate",
                    "1.00",
                ])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err("CLI --json male failed".into());
            }
            let v: serde_json::Value =
                serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
            let mp = v["male_pct"].as_f64().unwrap_or(0.0);
            let f0 = v["f0_median"].as_f64().unwrap_or(0.0);
            if mp <= 72.0 || !(103.0..=121.0).contains(&f0) {
                return Err(format!("Unexpected male JSON: male_pct={mp}, f0={f0}"));
            }
            Ok(())
        });

        // Headless GUI self-test
        let gui_h = s.spawn(move || -> Result<usize, String> {
            const EXPECTED_GUI_SHOTS: &[&str] = &[
                "report_card_dark.png",
                "report_card_light.png",
                "studio_icon_256.png",
                "chart_welcome.png",
                "chart_scrubber.png",
                "chart_radar.png",
                "chart_pitch_timeline.png",
                "chart_pitch_hist.png",
                "chart_vowel_space.png",
                "chart_vtl_ladder.png",
                "chart_live_monitor.png",
                "gui_overview_dark.png",
                "gui_overview_inspector_dark.png",
                "gui_coaching_dark.png",
                "gui_pitch_dark.png",
                "gui_resonance_dark.png",
                "gui_details_dark.png",
                "gui_journey_dark.png",
                "gui_live_dark.png",
                "gui_settings_full_dark.png",
                "gui_welcome_dark.png",
                "gui_focus_dark.png",
                "gui_focus_light.png",
                "gui_overview_light.png",
                "gui_overview_velvet_dark.png",
                "gui_overview_hc_dark.png",
                "gui_overview_hc_light.png",
                "gui_cmd_palette_dark.png",
                "gui_settings_light.png",
                "gui_help_dark.png",
                "gui_onboarding_dark.png",
                "gui_overview_compact.png",
                "gui_mobile_overview_dark.png",
                "gui_mobile_360_overview_dark.png",
                "gui_mobile_pitch_dark.png",
                "gui_mobile_live_dark.png",
                "gui_mobile_focus_dark.png",
                "gui_mobile_settings_dark.png",
                "gui_mobile_overview_light.png",
            ];
            for req in EXPECTED_GUI_SHOTS {
                let _ = fs::remove_file(shot_ref.join(req));
            }
            let out = Command::new(bin_ref)
                .env("XDG_CONFIG_HOME", xdg_ref)
                .args([
                    "--self-test-gui",
                    "--dump-screenshots",
                    &shot_ref.to_string_lossy(),
                ])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!(
                    "--self-test-gui failed:\n{}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            for req in EXPECTED_GUI_SHOTS {
                let p = shot_ref.join(req);
                let data = fs::read(&p).map_err(|_| format!("Missing fresh screenshot {req}"))?;
                if data.len() < 1024 || &data[0..8] != b"\x89PNG\r\n\x1a\n" {
                    return Err(format!("Invalid PNG screenshot: {req}"));
                }
            }
            Ok(EXPECTED_GUI_SHOTS.len())
        });

        // Multi-format pure-Rust container parity (PATH=""!) + >95s MP3 duration/bitrate check
        let fmt_h = s.spawn(move || -> Result<bool, String> {
            if !has_ffmpeg {
                return Ok(false);
            }
            let specs: &[(&str, &[&str])] = &[
                ("fem.ogg", &["-c:a", "libvorbis", "-q:a", "4"]),
                ("fem.flac", &["-c:a", "flac"]),
                ("fem.mp3", &["-c:a", "libmp3lame", "-b:a", "128k"]),
                ("fem_aac.m4a", &["-c:a", "aac", "-b:a", "128k"]),
                ("fem_alac.m4a", &["-c:a", "alac"]),
                ("fem.mkv", &["-c:a", "libvorbis", "-q:a", "4"]),
                ("fem.aiff", &["-c:a", "pcm_s16be"]),
            ];
            std::thread::scope(|s2| -> Result<(), String> {
                let hs: Vec<_> = specs
                    .iter()
                    .map(|&(fname, args)| {
                        s2.spawn(move || -> Result<(), String> {
                            let dst = tmp_dir.join(fname);
                            let st = Command::new("ffmpeg")
                                .args(["-v", "error", "-y", "-i", &fem_ref.to_string_lossy()])
                                .args(args)
                                .arg(&dst)
                                .status()
                                .map_err(|e| e.to_string())?;
                            if !st.success() {
                                return Err(format!("ffmpeg encode {fname} failed"));
                            }
                            let out = Command::new(bin_ref)
                                .env("PATH", "")
                                .env("XDG_CONFIG_HOME", xdg_ref)
                                .args(["--json", &dst.to_string_lossy(), "--noise-gate", "1.00"])
                                .output()
                                .map_err(|e| e.to_string())?;
                            if !out.status.success() {
                                return Err(format!("PATH='' decode of {fname} failed"));
                            }
                            let v: serde_json::Value = serde_json::from_slice(&out.stdout)
                                .map_err(|e| e.to_string())?;
                            let fp = v["female_pct"].as_f64().unwrap_or(0.0);
                            let f0 = v["f0_median"].as_f64().unwrap_or(0.0);
                            if fp <= 70.0 || !(208.0..=232.0).contains(&f0) {
                                return Err(format!(
                                    "{fname} parity failed: female_pct={fp}, f0={f0}"
                                ));
                            }
                            Ok(())
                        })
                    })
                    .collect();

                // >95s MP3 with ID3v2 header verifying total_duration_s (~96s) & bit_rate (~128 kbps)
                let mp3_96s_h = s2.spawn(move || -> Result<(), String> {
                    let dst = tmp_dir.join("long_96s_id3.mp3");
                    let st = Command::new("ffmpeg")
                        .args([
                            "-v",
                            "error",
                            "-y",
                            "-stream_loop",
                            "31",
                            "-i",
                            &fem_ref.to_string_lossy(),
                            "-metadata",
                            "title=LongVoiceSample",
                            "-metadata",
                            "artist=N3K0CH1",
                            "-c:a",
                            "libmp3lame",
                            "-b:a",
                            "128k",
                        ])
                        .arg(&dst)
                        .status()
                        .map_err(|e| e.to_string())?;
                    if !st.success() {
                        return Err("ffmpeg 96s mp3 encode failed".into());
                    }
                    let out = Command::new(bin_ref)
                        .env("PATH", "")
                        .env("XDG_CONFIG_HOME", xdg_ref)
                        .args(["--json", &dst.to_string_lossy(), "--noise-gate", "1.00"])
                        .output()
                        .map_err(|e| e.to_string())?;
                    if !out.status.success() {
                        return Err("PATH='' decode of 96s mp3 failed".into());
                    }
                    let v: serde_json::Value =
                        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
                    let tdur = v["metadata"]["total_duration_s"].as_f64().unwrap_or(0.0);
                    let adur = v["metadata"]["analyzed_duration_s"].as_f64().unwrap_or(0.0);
                    let br = v["metadata"]["bit_rate"].as_u64().unwrap_or(0);
                    if tdur < 93.0 || adur > 90.2 || !(115_000..=142_000).contains(&br) {
                        return Err(format!(
                            "96s MP3 metadata drift: total_dur={tdur:.1}s analyzed={adur:.1}s bit_rate={br}"
                        ));
                    }
                    Ok(())
                });

                for h in hs {
                    h.join().map_err(|_| "codec parity panic")??;
                }
                mp3_96s_h.join().map_err(|_| "96s mp3 panic")??;
                Ok(())
            })?;
            Ok(true)
        });

        for h in lang_handles {
            h.join().map_err(|_| "lang thread panic")??;
        }
        json_f_h.join().map_err(|_| "json_f panic")??;
        json_m_h.join().map_err(|_| "json_m panic")??;
        let sc = gui_h.join().map_err(|_| "gui panic")??;
        let fv = fmt_h.join().map_err(|_| "fmt panic")??;
        Ok((sc, fv))
    })?;

    let glibc_label = if gpat > 0 {
        format!("GLIBC_{gmaj}.{gmin}.{gpat}")
    } else {
        format!("GLIBC_{gmaj}.{gmin}")
    };
    Ok(format!(
        "Linux ELF64 PASS ({:.2}s): {glibc_label} <= 2.28, 0 libasound/RPATH, 16 langs + {}formats + {shot_count} GUI shots",
        t0.elapsed().as_secs_f64(),
        if fmt_verified { "7+96s-MP3 " } else { "no-ffmpeg-override " },
    ))
}
