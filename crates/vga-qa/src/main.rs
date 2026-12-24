//! Voice Gender & Acoustic Analyzer v2.1.2 — Pure-Rust Parallel QA & Release Binary Verifier
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Replaces slow sequential Bash/Python QA loops with native self-contained Rust ELF64,
//! PE32+, and ZIP parsers plus `std::thread::scope` parallel CLI, multi-format codec,
//! headless GUI self-test, Windows resource, and 3-APK Android verification.

use std::collections::{BTreeSet, HashSet};
use std::env;
use std::f64::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use vga_core::{encode_wav_pcm16_mem, VGA_APP_VERSION, VGA_LANG_CODES};

// =========================================================================
// Binary Format Helpers (Safe Native ELF64, PE32+, ZIP Parsers)
// =========================================================================

fn u16_le(b: &[u8], off: usize) -> Option<u16> {
    let end = off.checked_add(2)?;
    Some(u16::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

fn u32_le(b: &[u8], off: usize) -> Option<u32> {
    let end = off.checked_add(4)?;
    Some(u32::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

fn u64_le(b: &[u8], off: usize) -> Option<u64> {
    let end = off.checked_add(8)?;
    Some(u64::from_le_bytes(b.get(off..end)?.try_into().ok()?))
}

fn cstr_at(buf: &[u8], off: usize) -> String {
    if off >= buf.len() {
        return String::new();
    }
    let slice = &buf[off..];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).into_owned()
}

fn find_subslice(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn count_subslice(hay: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || needle.len() > hay.len() {
        return 0;
    }
    let mut count = 0usize;
    let mut pos = 0usize;
    while pos + needle.len() <= hay.len() {
        if let Some(rel) = find_subslice(&hay[pos..], needle) {
            count += 1;
            pos += rel + needle.len();
        } else {
            break;
        }
    }
    count
}

struct Elf64Info {
    needed: Vec<String>,
    has_rpath_or_runpath: bool,
    load_aligns: Vec<u64>,
    defined_dynsyms: HashSet<String>,
    undef_strong_dynsyms: Vec<String>,
    max_glibc: Option<(u32, u32)>,
}

fn parse_elf64(bytes: &[u8]) -> Result<Elf64Info, String> {
    if bytes.len() < 64 || &bytes[0..4] != b"\x7fELF" {
        return Err("Not an ELF file".into());
    }
    if bytes[4] != 2 || bytes[5] != 1 {
        return Err("Expected 64-bit little-endian ELF".into());
    }
    let e_phoff = u64_le(bytes, 32).ok_or("bad phoff")? as usize;
    let e_shoff = u64_le(bytes, 40).ok_or("bad shoff")? as usize;
    let e_phentsize = u16_le(bytes, 54).ok_or("bad phentsize")? as usize;
    let e_phnum = u16_le(bytes, 56).ok_or("bad phnum")? as usize;
    let e_shentsize = u16_le(bytes, 58).ok_or("bad shentsize")? as usize;
    let e_shnum = u16_le(bytes, 60).ok_or("bad shnum")? as usize;

    let mut load_aligns = Vec::new();
    for i in 0..e_phnum {
        let off = i
            .checked_mul(e_phentsize)
            .and_then(|d| e_phoff.checked_add(d))
            .ok_or("phdr offset overflow")?;
        let p_type = u32_le(bytes, off).ok_or("truncated phdr")?;
        if p_type == 1 {
            // PT_LOAD
            let p_align = u64_le(bytes, off.checked_add(48).ok_or("p_align overflow")?)
                .ok_or("truncated p_align")?;
            load_aligns.push(p_align);
        }
    }

    struct Shdr {
        sh_type: u32,
        sh_offset: usize,
        sh_size: usize,
        sh_link: usize,
        sh_entsize: usize,
    }
    let mut shdrs = Vec::with_capacity(e_shnum.min(4096));
    for i in 0..e_shnum {
        let off = i
            .checked_mul(e_shentsize)
            .and_then(|d| e_shoff.checked_add(d))
            .ok_or("shdr offset overflow")?;
        let sh_type = u32_le(bytes, off.checked_add(4).ok_or("shdr overflow")?).ok_or("truncated shdr")?;
        let sh_offset = u64_le(bytes, off.checked_add(24).ok_or("shdr overflow")?).ok_or("truncated sh_offset")? as usize;
        let sh_size = u64_le(bytes, off.checked_add(32).ok_or("shdr overflow")?).ok_or("truncated sh_size")? as usize;
        let sh_link = u32_le(bytes, off.checked_add(40).ok_or("shdr overflow")?).ok_or("truncated sh_link")? as usize;
        let sh_entsize = u64_le(bytes, off.checked_add(56).ok_or("shdr overflow")?).ok_or("truncated sh_entsize")? as usize;
        shdrs.push(Shdr {
            sh_type,
            sh_offset,
            sh_size,
            sh_link,
            sh_entsize,
        });
    }

    let sec_slice = |idx: usize| -> Option<&[u8]> {
        let s = shdrs.get(idx)?;
        bytes.get(s.sh_offset..s.sh_offset.checked_add(s.sh_size)?)
    };

    let mut needed = Vec::new();
    let mut has_rpath_or_runpath = false;
    let mut defined_dynsyms = HashSet::new();
    let mut undef_strong_dynsyms = Vec::new();
    let mut max_glibc: Option<(u32, u32)> = None;

    for s in &shdrs {
        let Some(end) = s.sh_offset.checked_add(s.sh_size) else {
            continue;
        };
        let Some(data) = bytes.get(s.sh_offset..end) else {
            continue;
        };
        match s.sh_type {
            6 => {
                // SHT_DYNAMIC
                let strtab = sec_slice(s.sh_link).unwrap_or(&[]);
                let mut pos = 0usize;
                while pos.checked_add(16).is_some_and(|e| e <= data.len()) {
                    let tag = u64_le(data, pos).unwrap_or(0);
                    let val = u64_le(data, pos + 8).unwrap_or(0);
                    pos += 16;
                    if tag == 0 {
                        break;
                    } else if tag == 1 {
                        needed.push(cstr_at(strtab, val as usize));
                    } else if tag == 15 || tag == 29 {
                        has_rpath_or_runpath = true;
                    }
                }
            }
            11 => {
                // SHT_DYNSYM
                let strtab = sec_slice(s.sh_link).unwrap_or(&[]);
                let esz = s.sh_entsize.max(24);
                let mut pos = 0usize;
                while pos.checked_add(24).is_some_and(|e| e <= data.len()) {
                    let st_name = u32_le(data, pos).unwrap_or(0) as usize;
                    let st_info = *data.get(pos + 4).unwrap_or(&0);
                    let st_bind = st_info >> 4;
                    let st_shndx = u16_le(data, pos + 6).unwrap_or(0);
                    if st_name != 0 {
                        let name = cstr_at(strtab, st_name);
                        if !name.is_empty() {
                            if st_shndx != 0 {
                                defined_dynsyms.insert(name);
                            } else if st_bind != 2 {
                                // SHN_UNDEF and not STB_WEAK
                                undef_strong_dynsyms.push(name);
                            }
                        }
                    }
                    let Some(next) = pos.checked_add(esz) else {
                        break;
                    };
                    pos = next;
                }
            }
            0x6FFF_FFFE => {
                // SHT_GNU_VERNEED
                let strtab = sec_slice(s.sh_link).unwrap_or(&[]);
                let mut off = 0usize;
                let mut guard = 0usize;
                while guard < 4096 && off.checked_add(16).is_some_and(|e| e <= data.len()) {
                    guard += 1;
                    let vn_cnt = u16_le(data, off + 2).unwrap_or(0) as usize;
                    let vn_aux = u32_le(data, off + 8).unwrap_or(0) as usize;
                    let vn_next = u32_le(data, off + 12).unwrap_or(0) as usize;
                    let Some(mut aoff) = off.checked_add(vn_aux) else {
                        break;
                    };
                    for _ in 0..vn_cnt.min(4096) {
                        if !aoff.checked_add(16).is_some_and(|e| e <= data.len()) {
                            break;
                        }
                        let vna_name = u32_le(data, aoff + 8).unwrap_or(0) as usize;
                        let vna_next = u32_le(data, aoff + 12).unwrap_or(0) as usize;
                        let ver = cstr_at(strtab, vna_name);
                        if let Some(rest) = ver.strip_prefix("GLIBC_") {
                            let mut parts = rest.split('.');
                            if let (Some(maj_s), Some(min_s)) = (parts.next(), parts.next()) {
                                if let (Ok(maj), Ok(min)) = (maj_s.parse::<u32>(), min_s.parse::<u32>()) {
                                    let cur = (maj, min);
                                    if max_glibc.is_none_or(|m| cur > m) {
                                        max_glibc = Some(cur);
                                    }
                                }
                            }
                        }
                        if vna_next == 0 {
                            break;
                        }
                        let Some(next_a) = aoff.checked_add(vna_next) else {
                            break;
                        };
                        aoff = next_a;
                    }
                    if vn_next == 0 {
                        break;
                    }
                    let Some(next_o) = off.checked_add(vn_next) else {
                        break;
                    };
                    off = next_o;
                }
            }
            _ => {}
        }
    }

    Ok(Elf64Info {
        needed,
        has_rpath_or_runpath,
        load_aligns,
        defined_dynsyms,
        undef_strong_dynsyms,
        max_glibc,
    })
}

fn pkg_version_parts() -> (u16, u16, u16) {
    let raw = env!("CARGO_PKG_VERSION");
    let mut it = raw
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse::<u16>().ok());
    (
        it.next().unwrap_or(2),
        it.next().unwrap_or(1),
        it.next().unwrap_or(0),
    )
}

// =========================================================================
// Synthetic Deterministic WAV Clip Generator (Pure Rust, ~10 ms)
// =========================================================================

fn make_synth_wav(path: &Path, f0: f64, fmts: [f64; 4], sib_hz: f64, tilt: f64, dur_s: f64) -> Result<(), String> {
    let sr = 44100u32;
    let n = (sr as f64 * dur_s) as usize;
    let bws = [90.0, 120.0, 170.0, 240.0];
    let p_wt = [1.00, 0.78, 0.58, 0.42];
    let mut b0 = [0.0f64; 4];
    let mut a1 = [0.0f64; 4];
    let mut a2 = [0.0f64; 4];
    for k in 0..4 {
        let r = (-PI * bws[k] / sr as f64).exp();
        let w = 2.0 * PI * fmts[k] / sr as f64;
        a1[k] = -2.0 * r * w.cos();
        a2[k] = r * r;
        b0[k] = (1.0 - r) * 2.0 * w.sin();
    }
    let sr_r = (-PI * 1200.0 / sr as f64).exp();
    let sr_w = 2.0 * PI * sib_hz / sr as f64;
    let (sb0, sa1, sa2) = (1.0 - sr_r, -2.0 * sr_r * sr_w.cos(), sr_r * sr_r);

    let max_h = ((11500.0 / f0) as usize).clamp(6, 48);
    let h_amps: Vec<(f64, f64, f64)> = (1..=max_h)
        .map(|h| (h as f64, (h as f64).powf(-tilt), ((h * h) as f64) * 0.17))
        .collect();
    let h_norm: f64 = h_amps.iter().map(|&(_, a, _)| a).sum();

    let mut y1 = [0.0f64; 4];
    let mut y2 = [0.0f64; 4];
    let (mut sy1, mut sy2, mut prev_w) = (0.0f64, 0.0f64, 0.0f64);
    let mut rng = 0x1234_5678u32;
    let mut phase = 0.0f64;
    let mut pcm = vec![0i16; n];

    for (i, slot) in pcm.iter_mut().enumerate() {
        let t = i as f64 / sr as f64;
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((rng >> 8) as f64 / 8_388_608.0) - 1.0;
        let cyc = t % 0.75;
        let val = if (0.44..0.57).contains(&cyc) {
            let hp_w = white - prev_w;
            prev_w = white;
            let s_out = sb0 * hp_w - sa1 * sy1 - sa2 * sy2;
            sy2 = sy1;
            sy1 = s_out;
            ((s_out * 2.4 + hp_w * 0.08) * 0.34).clamp(-0.95, 0.95)
        } else if cyc >= 0.57 {
            white * 0.0005
        } else {
            let inst_f0 = f0 * (1.0 + 0.02 * (2.0 * PI * 5.1 * t).sin());
            phase += inst_f0 / sr as f64;
            if phase >= 1.0 {
                phase -= 1.0;
            }
            let w0 = 2.0 * PI * phase;
            let mut exc = white * 0.008;
            for &(hf, amp_h, ph_h) in &h_amps {
                exc += amp_h * (w0 * hf + ph_h).sin();
            }
            exc /= h_norm;
            let mut sig = exc * 0.45;
            for k in 0..4 {
                let o = b0[k] * exc - a1[k] * y1[k] - a2[k] * y2[k];
                y2[k] = y1[k];
                y1[k] = o;
                sig += p_wt[k] * o;
            }
            (sig * 0.72).clamp(-0.95, 0.95)
        };
        *slot = (val * 32767.0) as i16;
    }

    let wav = encode_wav_pcm16_mem(&pcm, sr).ok_or("WAV encode failed")?;
    fs::write(path, wav).map_err(|e| format!("write {}: {e}", path.display()))
}

// =========================================================================
// Phase 2: Linux ELF64, GLIBC <= 2.28, Parallel 16-Lang CLI & GUI Self-Test
// =========================================================================

fn verify_linux(root: &Path, tmp_dir: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let bin = root.join("VoiceGenderAnalyzer-linux-x86_64");
    if !bin.is_file() {
        return Err(format!("Missing Linux binary: {}", bin.display()));
    }
    let elf_bytes = fs::read(&bin).map_err(|e| format!("read linux bin: {e}"))?;
    let elf = parse_elf64(&elf_bytes)?;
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
    for lib in &elf.needed {
        if !allowed.contains(lib.as_str()) {
            return Err(format!("Unexpected DT_NEEDED in Linux binary: {lib} (all: {:?})", elf.needed));
        }
    }
    let (gmaj, gmin) = elf.max_glibc.ok_or("Could not parse GLIBC version from .gnu.version_r")?;
    if (gmaj, gmin) > (2, 28) {
        return Err(format!("Linux binary requires GLIBC_{gmaj}.{gmin} > GLIBC_2.28!"));
    }

    // Version, Help & negative flag checks in parallel
    let ver_out = Command::new(&bin).arg("--version").output().map_err(|e| e.to_string())?;
    let ver_s = String::from_utf8_lossy(&ver_out.stdout);
    if !ver_out.status.success() || !ver_s.contains(VGA_APP_VERSION) || !ver_s.contains("N3K0CH1") {
        return Err(format!("Bad --version output: {ver_s}"));
    }
    let help_out = Command::new(&bin).arg("--help").output().map_err(|e| e.to_string())?;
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
        let h1 = s.spawn(|| make_synth_wav(&fem_wav, 220.0, [820.0, 2050.0, 2980.0, 4050.0], 7800.0, 1.35, 3.0));
        let h2 = s.spawn(|| make_synth_wav(&male_wav, 112.0, [520.0, 1380.0, 2420.0, 3350.0], 5400.0, 0.95, 3.0));
        h1.join().map_err(|_| "synth fem panic")??;
        h2.join().map_err(|_| "synth male panic")??;
        Ok(())
    })?;

    // Run 16-language CLI markdown + Female/Male JSON + GUI self-test + ffmpeg 7-format parity IN PARALLEL!
    let shot_dir = env::var("VGA_KEEP_SHOTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| tmp_dir.join("gui_shots"));
    fs::create_dir_all(&shot_dir).map_err(|e| e.to_string())?;

    let has_ffmpeg = Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let fem_ref: &Path = &fem_wav;
    let male_ref: &Path = &male_wav;
    let shot_ref: &Path = &shot_dir;

    let (shot_count, fmt_verified) = std::thread::scope(|s| -> Result<(usize, bool), String> {
        // 16 languages in parallel
        let lang_handles: Vec<_> = VGA_LANG_CODES
            .iter()
            .map(|&code| {
                s.spawn(move || -> Result<(), String> {
                    let out = Command::new(bin_ref)
                        .args(["--cli", &fem_ref.to_string_lossy(), "--lang", code, "--expl", "combined", "--identity", "female"])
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
                .args(["--json", &fem_ref.to_string_lossy(), "--arrays", "--lang", "de", "--expl", "combined", "--identity", "female"])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err("CLI --json female failed".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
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
                .args(["--json", &male_ref.to_string_lossy(), "--lang", "tr", "--expl", "expert", "--identity", "male"])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err("CLI --json male failed".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
            let mp = v["male_pct"].as_f64().unwrap_or(0.0);
            let f0 = v["f0_median"].as_f64().unwrap_or(0.0);
            if mp <= 72.0 || !(103.0..=121.0).contains(&f0) {
                return Err(format!("Unexpected male JSON: male_pct={mp}, f0={f0}"));
            }
            Ok(())
        });

        // Headless GUI self-test
        let gui_h = s.spawn(move || -> Result<usize, String> {
            let out = Command::new(bin_ref)
                .args(["--self-test-gui", "--dump-screenshots", &shot_ref.to_string_lossy()])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Err(format!(
                    "--self-test-gui failed:\n{}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            for req in [
                "gui_overview_dark.png",
                "gui_overview_light.png",
                "gui_mobile_overview_dark.png",
                "report_card_dark.png",
                "report_card_light.png",
            ] {
                let p = shot_ref.join(req);
                let data = fs::read(&p).map_err(|_| format!("Missing screenshot {req}"))?;
                if data.len() < 1024 || &data[0..8] != b"\x89PNG\r\n\x1a\n" {
                    return Err(format!("Invalid PNG screenshot: {req}"));
                }
            }
            let cnt = fs::read_dir(shot_ref)
                .map_err(|e| e.to_string())?
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("png"))
                .count();
            Ok(cnt)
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
                                .args(["--json", &dst.to_string_lossy()])
                                .output()
                                .map_err(|e| e.to_string())?;
                            if !out.status.success() {
                                return Err(format!("PATH='' decode of {fname} failed"));
                            }
                            let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
                            let fp = v["female_pct"].as_f64().unwrap_or(0.0);
                            let f0 = v["f0_median"].as_f64().unwrap_or(0.0);
                            if fp <= 70.0 || !(208.0..=232.0).contains(&f0) {
                                return Err(format!("{fname} parity failed: female_pct={fp}, f0={f0}"));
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
                            "-v", "error", "-y",
                            "-stream_loop", "31",
                            "-i", &fem_ref.to_string_lossy(),
                            "-metadata", "title=LongVoiceSample",
                            "-metadata", "artist=N3K0CH1",
                            "-c:a", "libmp3lame", "-b:a", "128k",
                        ])
                        .arg(&dst)
                        .status()
                        .map_err(|e| e.to_string())?;
                    if !st.success() {
                        return Err("ffmpeg 96s mp3 encode failed".into());
                    }
                    let out = Command::new(bin_ref)
                        .env("PATH", "")
                        .args(["--json", &dst.to_string_lossy()])
                        .output()
                        .map_err(|e| e.to_string())?;
                    if !out.status.success() {
                        return Err("PATH='' decode of 96s mp3 failed".into());
                    }
                    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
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

    Ok(format!(
        "Linux ELF64 PASS ({:.2}s): GLIBC_{gmaj}.{gmin} <= 2.28, 0 libasound/RPATH, 16 langs + {}formats + {shot_count} GUI shots",
        t0.elapsed().as_secs_f64(),
        if fmt_verified { "7+96s-MP3 " } else { "" },
    ))
}

// =========================================================================
// Phase 3: Windows x86_64 PE32+, Version 2.1.0.0, 4-Size RGBA ICO & Zero-MinGW
// =========================================================================

fn verify_windows(root: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let exe = root.join("VoiceGenderAnalyzer-windows-x86_64.exe");
    if !exe.is_file() {
        return Err(format!("Missing Windows binary: {}", exe.display()));
    }
    let data = fs::read(&exe).map_err(|e| format!("read win exe: {e}"))?;
    if data.len() < 256 || &data[0..2] != b"MZ" {
        return Err("Missing MZ header".into());
    }
    let pe_off = u32_le(&data, 0x3C).ok_or("bad pe_off")? as usize;
    if data.get(pe_off..pe_off + 4) != Some(b"PE\0\0") {
        return Err("Missing PE signature".into());
    }
    let machine = u16_le(&data, pe_off + 4).ok_or("bad machine")?;
    if machine != 0x8664 {
        return Err(format!("Expected AMD64 0x8664, got 0x{machine:04x}"));
    }
    let num_sections = u16_le(&data, pe_off + 6).ok_or("bad num_sections")? as usize;
    let opt_hdr_size = u16_le(&data, pe_off + 20).ok_or("bad opt_hdr_size")? as usize;
    let opt_off = pe_off + 24;
    let magic = u16_le(&data, opt_off).ok_or("bad opt magic")?;
    if magic != 0x020B {
        return Err(format!("Expected PE32+ 0x20B, got 0x{magic:04x}"));
    }
    let dll_chars = u16_le(&data, opt_off + 70).ok_or("bad dll_chars")?;
    if (dll_chars & 0x0140) != 0x0140 {
        return Err(format!("Expected DYNAMIC_BASE|NX_COMPAT, got 0x{dll_chars:04x}"));
    }

    // Parse Section Headers for RVA -> File Offset mapping
    let sec_off = opt_off + opt_hdr_size;
    struct PeSec {
        vaddr: u32,
        vsize: u32,
        raw_ptr: u32,
        raw_size: u32,
    }
    let mut secs = Vec::with_capacity(num_sections);
    for i in 0..num_sections {
        let o = sec_off + i * 40;
        let vsize = u32_le(&data, o + 8).ok_or("bad sec vsize")?;
        let vaddr = u32_le(&data, o + 12).ok_or("bad sec vaddr")?;
        let raw_size = u32_le(&data, o + 16).ok_or("bad sec raw_size")?;
        let raw_ptr = u32_le(&data, o + 20).ok_or("bad sec raw_ptr")?;
        secs.push(PeSec {
            vaddr,
            vsize,
            raw_ptr,
            raw_size,
        });
    }
    let rva_to_off = |rva: u32| -> Option<usize> {
        for s in &secs {
            if rva >= s.vaddr {
                let rel = rva - s.vaddr;
                if rel < s.raw_size && (s.vsize == 0 || rel < s.vsize.max(s.raw_size)) {
                    let off = s.raw_ptr.checked_add(rel)? as usize;
                    if off < data.len() {
                        return Some(off);
                    }
                }
            }
        }
        None
    };

    // Parse Import Directory (DataDirectory[1] at opt_off + 120)
    let imp_rva = u32_le(&data, opt_off + 120).ok_or("bad imp_rva")?;
    let mut imp_off = rva_to_off(imp_rva).ok_or("Import table RVA unmapped")?;
    let mut dlls = BTreeSet::new();
    loop {
        let name_rva = u32_le(&data, imp_off + 12).unwrap_or(0);
        let first_thunk = u32_le(&data, imp_off + 16).unwrap_or(0);
        if name_rva == 0 && first_thunk == 0 {
            break;
        }
        if let Some(noff) = rva_to_off(name_rva) {
            let dll = cstr_at(&data, noff);
            let dl = dll.to_ascii_lowercase();
            if dl.contains("libgcc") || dl.contains("libstdc++") || dl.contains("libwinpthread") || dl.contains("mingw") {
                return Err(format!("Forbidden MinGW runtime DLL import: {dll}"));
            }
            dlls.insert(dll);
        }
        imp_off += 20;
    }
    if !dlls.iter().any(|d| d.eq_ignore_ascii_case("dwmapi.dll")) {
        return Err("Expected dwmapi.dll import for Windows DWM dark titlebar sync".into());
    }

    // Verify VS_FIXEDFILEINFO & UTF-16LE version match CARGO_PKG_VERSION, PerMonitorV2 & 4-size PNG-in-ICO
    let (vmaj, vmin, vpat) = pkg_version_parts();
    let exp_ms = ((vmaj as u32) << 16) | (vmin as u32);
    let exp_ls = (vpat as u32) << 16;
    let ver_quad = format!("{vmaj}.{vmin}.{vpat}.0");
    let vs_sig = 0xFEEF_04BDu32.to_le_bytes();
    let vs_idx = find_subslice(&data, &vs_sig).ok_or("Missing VS_FIXEDFILEINFO")?;
    let fver_ms = u32_le(&data, vs_idx + 8).ok_or("bad file_ver_ms")?;
    let fver_ls = u32_le(&data, vs_idx + 12).ok_or("bad file_ver_ls")?;
    if fver_ms != exp_ms || fver_ls != exp_ls {
        return Err(format!("Unexpected PE version: 0x{fver_ms:08x} 0x{fver_ls:08x} (expected {ver_quad})"));
    }
    let utf16_ver: Vec<u8> = ver_quad.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    if find_subslice(&data, &utf16_ver).is_none() {
        return Err(format!("Missing UTF-16LE {ver_quad} string in PE resources"));
    }
    let utf16_copy: Vec<u8> = "Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0"
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    if find_subslice(&data, &utf16_copy).is_none() {
        return Err("Windows LegalCopyright UTF-16LE missing or mojibake!".into());
    }
    if find_subslice(&data, b"PerMonitorV2").is_none() {
        return Err("Missing PerMonitorV2 DPI manifest".into());
    }
    let png_count = count_subslice(&data, b"\x89PNG\r\n\x1a\n");
    if png_count < 4 {
        return Err(format!("Expected >=4 PNG-in-ICO frames (16/32/48/256), found {png_count}"));
    }

    Ok(format!(
        "Windows PE32+ PASS ({:.2}s): {ver_quad}, PerMonitorV2, {png_count} PNG icon frames, dwmapi.dll, 0 MinGW DLLs ({} OS DLLs)",
        t0.elapsed().as_secs_f64(),
        dlls.len()
    ))
}

// =========================================================================
// Phase 4: All 3 Android Slint APKs (arm64-v8a, x86_64, universal)
// =========================================================================

fn verify_one_apk(apk: &Path, expected_abis: &[&str], bt_dir: &Path, jdk_bin: &Path) -> Result<String, String> {
    if !apk.is_file() {
        return Err(format!("Missing Android APK: {}", apk.display()));
    }
    let raw = fs::read(apk).map_err(|e| format!("read {}: {e}", apk.display()))?;

    // 1. apksigner verify & aapt2 dump badging
    let apksigner = bt_dir.join("apksigner");
    let aapt2 = bt_dir.join("aapt2");
    let mut sig_verified = false;
    if apksigner.is_file() && aapt2.is_file() {
        let cur_path = env::var("PATH").unwrap_or_default();
        let new_path = format!("{}:{cur_path}", jdk_bin.display());
        let st = Command::new(&apksigner)
            .env("PATH", &new_path)
            .args(["verify", &apk.to_string_lossy()])
            .stdout(Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !st.success() {
            return Err(format!("apksigner verify FAILED for {}", apk.display()));
        }
        let badg = Command::new(&aapt2)
            .args(["dump", "badging", &apk.to_string_lossy()])
            .output()
            .map_err(|e| e.to_string())?;
        let bs = String::from_utf8_lossy(&badg.stdout);
        let (vmaj, vmin, vpat) = pkg_version_parts();
        let exp_code = format!("versionCode='{}'", (vmaj as u32) * 100 + (vmin as u32) * 10 + (vpat as u32));
        let exp_name = format!("versionName='{vmaj}.{vmin}.{vpat}'");
        if !bs.contains(&exp_code) || !bs.contains(&exp_name) {
            return Err(format!(
                "Unexpected APK versionCode/versionName in {} (expected {exp_code} {exp_name})",
                apk.display()
            ));
        }
        sig_verified = true;
    } else if env::var("VGA_QA_ALLOW_UNVERIFIED_SIG").as_deref() != Ok("1") {
        return Err(format!(
            "apksigner/aapt2 not found under {} — refusing to pass {} without signature/version verification (set VGA_QA_ALLOW_UNVERIFIED_SIG=1 to override)",
            bt_dir.display(),
            apk.display()
        ));
    }

    // 2. Native Rust ZIP Central Directory scan -> 16 KB alignment + ELF64 audit of libvga_native.so
    let search_start = raw.len().saturating_sub(66_000);
    let eocd = raw[search_start..]
        .windows(4)
        .rposition(|w| w == b"PK\x05\x06")
        .map(|i| search_start + i)
        .ok_or("Missing ZIP EOCD")?;
    let total_entries = u16_le(&raw, eocd + 10).ok_or("bad eocd entries")? as usize;
    let mut cd_pos = u32_le(&raw, eocd + 16).ok_or("bad cd offset")? as usize;

    let mut found_abis = BTreeSet::new();
    let mut saw_resources_arsc = false;
    let required_syms = [
        "ANativeActivity_onCreate",
        "android_main",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnUriSelected",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioBytes",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioPcm",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnAudioError",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnLivePcmChunk",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnLiveError",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnExportResult",
        "Java_com_n3k0ch1_vga_MainActivity_nativeOnLifecyclePause",
    ];
    let allowed_android_libs: HashSet<&str> = [
        "libandroid.so",
        "libdl.so",
        "liblog.so",
        "libEGL.so",
        "libGLESv2.so",
        "libm.so",
        "libc.so",
        "libc++_shared.so",
    ]
    .into_iter()
    .collect();

    for _ in 0..total_entries {
        if raw.get(cd_pos..cd_pos + 4) != Some(b"PK\x01\x02") {
            return Err("Corrupt ZIP central directory".into());
        }
        let method = u16_le(&raw, cd_pos + 10).ok_or("bad method")?;
        let uncomp_sz = u32_le(&raw, cd_pos + 24).ok_or("bad uncomp_sz")? as usize;
        let name_len = u16_le(&raw, cd_pos + 28).ok_or("bad name_len")? as usize;
        let extra_len = u16_le(&raw, cd_pos + 30).ok_or("bad extra_len")? as usize;
        let comment_len = u16_le(&raw, cd_pos + 32).ok_or("bad comment_len")? as usize;
        let lh_off = u32_le(&raw, cd_pos + 42).ok_or("bad lh_off")? as usize;
        let name = String::from_utf8_lossy(raw.get(cd_pos + 46..cd_pos + 46 + name_len).ok_or("bad name")?)
            .into_owned();
        cd_pos += 46 + name_len + extra_len + comment_len;

        if name == "resources.arsc" {
            saw_resources_arsc = true;
            if method != 0 {
                return Err("resources.arsc must be uncompressed (ZIP_STORED)".into());
            }
            let l_nlen = u16_le(&raw, lh_off.checked_add(26).ok_or("lh overflow")?).ok_or("bad lh nlen")? as usize;
            let l_elen = u16_le(&raw, lh_off.checked_add(28).ok_or("lh overflow")?).ok_or("bad lh elen")? as usize;
            let data_off = lh_off
                .checked_add(30)
                .and_then(|v| v.checked_add(l_nlen))
                .and_then(|v| v.checked_add(l_elen))
                .ok_or("data_off overflow")?;
            if !data_off.is_multiple_of(4) {
                return Err(format!("resources.arsc offset {data_off} is NOT 4-byte aligned!"));
            }
        } else if name.starts_with("lib/") && name.ends_with(".so") {
            if method != 0 {
                return Err(format!("{name} must be uncompressed (ZIP_STORED)"));
            }
            let l_nlen = u16_le(&raw, lh_off.checked_add(26).ok_or("lh overflow")?).ok_or("bad lh nlen")? as usize;
            let l_elen = u16_le(&raw, lh_off.checked_add(28).ok_or("lh overflow")?).ok_or("bad lh elen")? as usize;
            let data_off = lh_off
                .checked_add(30)
                .and_then(|v| v.checked_add(l_nlen))
                .and_then(|v| v.checked_add(l_elen))
                .ok_or("data_off overflow")?;
            if !data_off.is_multiple_of(16384) {
                return Err(format!("{name} offset {data_off} is NOT 16 KB aligned!"));
            }
            let end_off = data_off.checked_add(uncomp_sz).ok_or("so size overflow")?;
            let so_bytes = raw
                .get(data_off..end_off)
                .ok_or("shared library out of bounds")?;
            let elf = parse_elf64(so_bytes)?;
            if elf.load_aligns.is_empty() || elf.load_aligns.iter().any(|&a| a < 16384) {
                return Err(format!("{name} PT_LOAD alignment < 16384: {:?}", elf.load_aligns));
            }
            if name.ends_with("/libvga_native.so") {
                if find_subslice(so_bytes, VGA_APP_VERSION.as_bytes()).is_none() {
                    return Err(format!("{name} missing {VGA_APP_VERSION} string"));
                }
                for dep in &elf.needed {
                    if !allowed_android_libs.contains(dep.as_str()) {
                        return Err(format!("{name} unexpected DT_NEEDED: {dep}"));
                    }
                }
                for sym in required_syms {
                    if !elf.defined_dynsyms.contains(sym) {
                        return Err(format!("{name} missing required export: {sym}"));
                    }
                }
                let has_libcxx_shared = elf.needed.iter().any(|d| d == "libc++_shared.so");
                if !has_libcxx_shared {
                    for sym in &elf.undef_strong_dynsyms {
                        if sym.starts_with("_Z")
                            || sym.contains("__ndk")
                            || (sym.starts_with("__cxa_") && sym != "__cxa_atexit" && sym != "__cxa_finalize")
                        {
                            return Err(format!(
                                "{name} has unresolved C++/NDK symbol '{sym}' without libc++_shared.so (NDK/Skia ABI mismatch!)"
                            ));
                        }
                    }
                }
                let abi = name
                    .strip_prefix("lib/")
                    .and_then(|s| s.strip_suffix("/libvga_native.so"))
                    .filter(|abi| !abi.is_empty() && !abi.contains('/'))
                    .ok_or_else(|| format!("malformed native library entry path: {name}"))?;
                found_abis.insert(abi.to_string());
            }
        }
    }

    if !saw_resources_arsc {
        return Err(format!(
            "{} missing required resources.arsc entry",
            apk.file_name().unwrap_or_default().to_string_lossy()
        ));
    }

    let exp_set: BTreeSet<String> = expected_abis.iter().map(|s| (*s).to_string()).collect();
    if found_abis != exp_set {
        return Err(format!(
            "{} ABI mismatch: found {:?}, expected {:?}",
            apk.file_name().unwrap_or_default().to_string_lossy(),
            found_abis,
            exp_set
        ));
    }

    Ok(format!(
        "{} ({:.1} MB, ABIs={:?}, 16KB+{}+10 exports OK)",
        apk.file_name().unwrap_or_default().to_string_lossy(),
        raw.len() as f64 / (1024.0 * 1024.0),
        expected_abis,
        if sig_verified { "signed" } else { "sig-tool-absent" }
    ))
}

fn resolve_android_tools() -> (PathBuf, PathBuf) {
    let home = env::var("HOME").unwrap_or_default();
    let tc_root = env::var("VGA_ANDROID_TOOLCHAIN")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(&home).join(".local/vga-android-toolchain"));

    let sdk_candidates: Vec<PathBuf> = [
        Some(tc_root.join("sdk")),
        env::var("ANDROID_HOME").ok().map(PathBuf::from),
        env::var("ANDROID_SDK_ROOT").ok().map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .collect();

    let mut bt_dir = tc_root.join("sdk/build-tools/35.0.0");
    'outer: for sdk in &sdk_candidates {
        let exact = sdk.join("build-tools/35.0.0");
        if exact.join("apksigner").is_file() {
            bt_dir = exact;
            break;
        }
        let bt_root = sdk.join("build-tools");
        if let Ok(rd) = fs::read_dir(&bt_root) {
            let mut dirs: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.join("apksigner").is_file())
                .collect();
            dirs.sort();
            if let Some(best) = dirs.pop() {
                bt_dir = best;
                break 'outer;
            }
        }
    }

    let mut jdk_bin = tc_root.join("jdk-17/bin");
    if !jdk_bin.join("java").is_file() {
        if let Ok(jh) = env::var("JAVA_HOME") {
            let cand = PathBuf::from(jh).join("bin");
            if cand.join("java").is_file() {
                jdk_bin = cand;
            }
        }
    }

    (bt_dir, jdk_bin)
}

fn verify_android(root: &Path) -> Result<String, String> {
    let t0 = Instant::now();
    let (bt_dir, jdk_bin) = resolve_android_tools();

    let apks: &[(&str, &[&str])] = &[
        ("VoiceGenderAnalyzer-android-arm64-v8a.apk", &["arm64-v8a"]),
        ("VoiceGenderAnalyzer-android-x86_64.apk", &["x86_64"]),
        ("VoiceGenderAnalyzer-android-universal.apk", &["arm64-v8a", "x86_64"]),
    ];

    let msgs = std::thread::scope(|s| -> Result<Vec<String>, String> {
        let handles: Vec<_> = apks
            .iter()
            .map(|&(fname, abis)| {
                let p = root.join(fname);
                let bt = &bt_dir;
                let jdk = &jdk_bin;
                s.spawn(move || verify_one_apk(&p, abis, bt, jdk))
            })
            .collect();
        let mut out = Vec::with_capacity(handles.len());
        for h in handles {
            out.push(h.join().map_err(|_| "apk thread panic")??);
        }
        Ok(out)
    })?;

    Ok(format!(
        "Android 3-APK PASS ({:.2}s):\n  - {}",
        t0.elapsed().as_secs_f64(),
        msgs.join("\n  - ")
    ))
}

fn main() {
    let t_all = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut only: Option<String> = None;
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        if arg == "--only" {
            let Some(val) = it.next() else {
                eprintln!("QA FAILURE: --only requires a value (linux|windows|android)");
                std::process::exit(1);
            };
            only = Some(val);
        } else if let Some(val) = arg.strip_prefix("--only=") {
            only = Some(val.to_string());
        } else if root.is_none() {
            root = Some(PathBuf::from(arg));
        } else {
            eprintln!("QA FAILURE: unexpected argument: {arg}");
            std::process::exit(1);
        }
    }
    let root = root.unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let run_lin = matches!(only.as_deref(), None | Some("linux"));
    let run_win = matches!(only.as_deref(), None | Some("windows"));
    let run_and = matches!(only.as_deref(), None | Some("android"));
    if !run_lin && !run_win && !run_and {
        eprintln!(
            "QA FAILURE: unknown --only target {:?} (expected linux, windows, or android)",
            only.unwrap_or_default()
        );
        std::process::exit(1);
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = env::temp_dir().join(format!("vga_rust_qa_{}_{}", std::process::id(), stamp));
    if let Err(e) = fs::create_dir_all(&tmp_dir) {
        eprintln!("FAIL: could not create temp dir: {e}");
        std::process::exit(1);
    }

    let res = std::thread::scope(|s| -> Result<[Option<String>; 3], String> {
        let h_lin = run_lin.then(|| s.spawn(|| verify_linux(&root, &tmp_dir)));
        let h_win = run_win.then(|| s.spawn(|| verify_windows(&root)));
        let h_and = run_and.then(|| s.spawn(|| verify_android(&root)));
        let r_lin = match h_lin {
            Some(h) => Some(h.join().map_err(|_| "linux QA panic")??),
            None => None,
        };
        let r_win = match h_win {
            Some(h) => Some(h.join().map_err(|_| "windows QA panic")??),
            None => None,
        };
        let r_and = match h_and {
            Some(h) => Some(h.join().map_err(|_| "android QA panic")??),
            None => None,
        };
        Ok([r_lin, r_win, r_and])
    });

    let _ = fs::remove_dir_all(&tmp_dir);

    match res {
        Ok([lin, win, and]) => {
            if let Some(msg) = lin {
                println!("=== [Phase 2/4] {msg}");
            }
            if let Some(msg) = win {
                println!("=== [Phase 3/4] {msg}");
            }
            if let Some(msg) = and {
                println!("=== [Phase 4/4] {msg}");
            }
            println!(
                "=== ALL BINARY QA PHASES PASSED IN {:.2}s ({VGA_APP_VERSION}) ===",
                t_all.elapsed().as_secs_f64()
            );
        }
        Err(e) => {
            eprintln!("QA FAILURE: {e}");
            std::process::exit(1);
        }
    }
}
