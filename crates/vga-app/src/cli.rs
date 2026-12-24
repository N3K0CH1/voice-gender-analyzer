//! CLI argument parser, zero-copy container decoder + strictly-offline bounded `ffmpeg` fallback,
//! and Markdown/JSON CLI execution engine.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vga_core::{
    analyze_audio, decode_owned_bytes, format_json, format_markdown_ex, prepare_audio_from_pcm,
    AudioData, VGA_APP_VERSION, VGA_LANG_CODES,
};

use crate::prefs::{capture_local_datetime, normalize_scale_pct, DesktopPrefs};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CliArgs {
    pub cli_mode: bool,
    pub json_mode: bool,
    pub include_arrays: bool,
    pub self_test: bool,
    pub prefer_wl: bool,
    pub prefer_x11: bool,
    pub show_version: bool,
    pub show_help: bool,
    pub lang: Option<String>,
    pub expl: Option<String>,
    pub identity: Option<String>,
    pub scale_pct: Option<i32>,
    pub gate: Option<f64>,
    pub gate_idx: Option<usize>,
    pub input_path: Option<String>,
    pub dump_dir: Option<String>,
}

pub fn print_cli_usage(prog: &str) {
    let p = if prog.is_empty() {
        "VoiceGenderAnalyzer"
    } else {
        prog
    };
    let edition = if cfg!(target_os = "windows") {
        "Windows Rust + Slint Studio"
    } else if cfg!(target_os = "macos") {
        "macOS Rust + Slint Studio"
    } else {
        "Linux Rust + Slint Studio"
    };
    let mut msg = format!(
        "Voice Gender & Acoustic Analyzer {VGA_APP_VERSION} (Author: N3K0CH1) - {edition}\n\
Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0\n\n\
Usage:\n  \
{p} [audio_file]                  Launch native Rust + Slint desktop GUI\n  \
{p} --cli <audio_file> [options]  Run CLI analysis and print Markdown\n  \
{p} --json <audio_file> [options] Run CLI analysis and print JSON\n\n\
Options:\n  \
--lang <code>        en, de, es, fr, it, pt, nl, pl, ru, ja, zh, ko, tr, uk, sv, id\n  \
--expl <mode>        beginner (default), combined, expert\n  \
--scale <pct>        100, 115, 125, 150, 175\n  \
--identity <id>      female, male, nonbinary\n  \
--noise-gate <mult>  0.70 (quiet), 1.00 (normal), 1.45 (noisy)\n  \
--arrays             Include full timeline/pitch/vowel arrays in --json\n  \
--self-test-gui      Verify native GUI & chart rendering headless & exit\n  \
--dump-screenshots <dir> Save rendered verification frames (with --self-test-gui)\n"
    );
    if cfg!(target_os = "linux") {
        msg.push_str(
            "  --x11                Prefer X11/XWayland backend (default when DISPLAY is set)\n\
  --wayland            Prefer native Wayland backend (falls back to X11 if unavailable)\n",
        );
    }
    msg.push_str("  --version, --help    Show version / help\n");
    let _ = std::io::stdout().write_all(msg.as_bytes());
}

pub fn parse_cli_args(raw_args: &[String]) -> Result<CliArgs, String> {
    let mut out = CliArgs::default();
    let mut after_ddash = false;
    let mut i = 1usize;

    while i < raw_args.len() {
        let a = raw_args[i].as_str();
        if a.is_empty() {
            i += 1;
            continue;
        }
        if after_ddash {
            if out.input_path.is_some() {
                return Err("Error: Multiple input files specified.".into());
            }
            out.input_path = Some(a.to_string());
            i += 1;
            continue;
        }
        match a {
            "--" => {
                after_ddash = true;
            }
            "--cli" => out.cli_mode = true,
            "--json" => out.json_mode = true,
            "--arrays" => out.include_arrays = true,
            "--self-test-gui" => out.self_test = true,
            "--wayland" => {
                out.prefer_wl = true;
                out.prefer_x11 = false;
            }
            "--x11" => {
                out.prefer_x11 = true;
                out.prefer_wl = false;
            }
            "--version" | "-v" => {
                out.show_version = true;
                return Ok(out);
            }
            "--help" | "-h" => {
                out.show_help = true;
                return Ok(out);
            }
            "--dump-screenshots" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err("Error: Missing directory argument after --dump-screenshots.".into());
                }
                out.dump_dir = Some(raw_args[i].clone());
            }
            "--lang" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err("Error: Missing language code after --lang.".into());
                }
                let lv = raw_args[i].as_str();
                let mut matched: Option<&'static str> = None;
                let lb = lv.as_bytes();
                if lb.len() >= 2 && (lb.len() == 2 || lb[2] == b'-' || lb[2] == b'_') {
                    let prefix = [lb[0].to_ascii_lowercase(), lb[1].to_ascii_lowercase()];
                    if prefix == *b"in" {
                        matched = Some("id");
                    } else if prefix == *b"ua" {
                        matched = Some("uk");
                    } else {
                        for &code in &VGA_LANG_CODES {
                            if code.as_bytes() == prefix {
                                matched = Some(code);
                                break;
                            }
                        }
                    }
                }
                match matched {
                    Some(code) => out.lang = Some(code.to_string()),
                    None => {
                        return Err(
                            "Error: Invalid --lang value (see --help for supported codes).".into(),
                        );
                    }
                }
            }
            "--expl" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err(
                        "Error: Missing mode after --expl (expected beginner, combined, or expert)."
                            .into(),
                    );
                }
                let ev = raw_args[i].as_str();
                if matches!(ev, "beginner" | "combined" | "expert") {
                    out.expl = Some(ev.to_string());
                } else {
                    return Err(
                        "Error: Invalid --expl value (expected beginner, combined, or expert)."
                            .into(),
                    );
                }
            }
            "--scale" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err("Error: Missing percentage after --scale.".into());
                }
                let sv = raw_args[i].as_str();
                let parsed: Option<i32> = if sv.chars().all(|c| c.is_ascii_digit()) && !sv.is_empty()
                {
                    sv.parse::<i32>().ok()
                } else {
                    None
                };
                match parsed {
                    Some(sp) if (50..=300).contains(&sp) => {
                        out.scale_pct = Some(normalize_scale_pct(sp));
                    }
                    _ => {
                        return Err(
                            "Error: Invalid --scale value (expected 100, 115, 125, 150, or 175)."
                                .into(),
                        );
                    }
                }
            }
            "--identity" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err(
                        "Error: Missing value after --identity (expected female, male, or nonbinary)."
                            .into(),
                    );
                }
                let iv = raw_args[i].as_str();
                if matches!(iv, "female" | "male" | "nonbinary") {
                    out.identity = Some(iv.to_string());
                } else {
                    return Err(
                        "Error: Invalid --identity value (expected female, male, or nonbinary)."
                            .into(),
                    );
                }
            }
            "--noise-gate" => {
                i += 1;
                if i >= raw_args.len() {
                    return Err("Error: Missing numeric multiplier after --noise-gate.".into());
                }
                let gv_s = raw_args[i].as_str();
                let gv = gv_s.parse::<f64>().unwrap_or(f64::NAN);
                if !gv.is_finite() || !(0.50..=2.00).contains(&gv) {
                    return Err(
                        "Error: Invalid --noise-gate value (expected 0.50 to 2.00).".into(),
                    );
                }
                out.gate = Some(gv);
                out.gate_idx = Some(if gv < 0.85 {
                    0
                } else if gv > 1.22 {
                    2
                } else {
                    1
                });
            }
            other if other.starts_with('-') && other.len() > 1 => {
                let trunc: String = other.chars().take(96).collect();
                return Err(format!("Error: Unknown option '{trunc}' (see --help)."));
            }
            other => {
                if out.input_path.is_some() {
                    return Err("Error: Multiple input files specified.".into());
                }
                out.input_path = Some(other.to_string());
            }
        }
        i += 1;
    }

    if out.dump_dir.is_some() && !out.self_test {
        return Err("Error: --dump-screenshots requires --self-test-gui.".into());
    }
    Ok(out)
}

/// Optional strictly-offline, bounded, timeout-guarded `ffmpeg` fallback decoder for containers
/// Symphonia doesn't handle (e.g., Opus/WebM/WMA or >128 MB videos).
/// Enforces `-protocol_whitelist file` and `file:` input prefix so crafted paths/playlists can NEVER trigger network or FD access.
pub fn decode_via_ffmpeg_fallback(path: &Path) -> Result<AudioData, String> {
    let resolved =
        fs::canonicalize(path).map_err(|_| "Could not resolve input audio path".to_string())?;
    let mut safe_input = OsString::from("file:");
    #[cfg(target_os = "windows")]
    {
        // Strip Windows verbatim `\\?\` prefix which breaks FFmpeg's URL/protocol parser
        let s = resolved.to_string_lossy();
        if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
            safe_input.push(r"\\");
            safe_input.push(unc);
        } else if let Some(stripped) = s.strip_prefix(r"\\?\") {
            safe_input.push(stripped);
        } else {
            safe_input.push(resolved.as_os_str());
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        safe_input.push(resolved.as_os_str());
    }

    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-v", "error", "-nostdin", "-protocol_whitelist", "file", "-i"])
        .arg(&safe_input)
        .args([
            "-vn", "-sn", "-dn", "-ac", "1", "-ar", "44100", "-f", "f32le", "-t", "95", "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|_| "ffmpeg fallback unavailable".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "ffmpeg stdout unavailable".to_string())?;

    const MAX_STDOUT_BYTES: u64 = 44100 * 95 * 4;
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::with_capacity(44100 * 4 * 4);
        let _ = stdout.take(MAX_STDOUT_BYTES).read_to_end(&mut buf);
        buf
    });

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }

    let raw_bytes = reader.join().unwrap_or_default();
    if timed_out || raw_bytes.len() < 4096 {
        return Err("ffmpeg could not decode audio stream".to_string());
    }

    let n = raw_bytes.len() / 4;
    let mut pcm = Vec::with_capacity(n);
    for chunk in raw_bytes.as_chunks::<4>().0 {
        let v = f32::from_le_bytes(*chunk);
        pcm.push(if v.is_finite() { v } else { 0.0 });
    }
    let dur_s = pcm.len() as f64 / 44100.0;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("media")
        .to_ascii_lowercase();
    prepare_audio_from_pcm(&pcm, 44100, 1, 0, dur_s, &ext, "ffmpeg_pcm").map_err(String::from)
}

pub fn decode_path_with_fallback(path: &Path) -> Result<AudioData, String> {
    const MAX_INMEM_BYTES: u64 = 128 * 1024 * 1024;
    let meta = fs::metadata(path)
        .map_err(|_| format!("Could not open file: {}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("Selected path is not a regular file: {}", path.display()));
    }
    if meta.len() > MAX_INMEM_BYTES {
        return decode_via_ffmpeg_fallback(path)
            .map_err(|_| "Audio file exceeds 128 MB in-memory limit and ffmpeg fallback failed.".to_string());
    }
    let f = fs::File::open(path)
        .map_err(|_| format!("Could not open file: {}", path.display()))?;
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(16 * 1024 * 1024));
    f.take(MAX_INMEM_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| format!("Could not read file: {}", path.display()))?;
    if (bytes.len() as u64) > MAX_INMEM_BYTES {
        return decode_via_ffmpeg_fallback(path)
            .map_err(|_| "Audio file exceeds 128 MB in-memory limit and ffmpeg fallback failed.".to_string());
    }
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("audio");
    match decode_owned_bytes(bytes, fname) {
        Ok(audio) => Ok(audio),
        Err(first_err) => {
            if let Ok(audio) = decode_via_ffmpeg_fallback(path) {
                Ok(audio)
            } else {
                Err(first_err.to_string())
            }
        }
    }
}

pub fn run_cli_mode(args: &CliArgs, prefs: &DesktopPrefs) -> i32 {
    let Some(ref path_str) = args.input_path else {
        eprintln!("Error: Please provide an audio file path.");
        return 1;
    };
    if path_str.is_empty() {
        eprintln!("Error: Please provide an audio file path.");
        return 1;
    }

    let lang = args.lang.as_deref().unwrap_or(&prefs.lang);
    let expl = args.expl.as_deref().unwrap_or(&prefs.expl);
    let identity = args.identity.as_deref().unwrap_or(&prefs.identity);
    let gate = args.gate.unwrap_or_else(|| prefs.gate_multiplier());

    let t0 = Instant::now();
    let path = Path::new(path_str);
    let audio = match decode_path_with_fallback(path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error: {e}");
            return 1;
        }
    };

    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(path_str);
    let res = match analyze_audio(&audio, fname, path_str, gate) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: {e}");
            return 1;
        }
    };
    let proc_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let (date_str, _) = capture_local_datetime();

    let output = if args.json_mode {
        format_json(&res, lang, expl, identity, proc_ms, args.include_arrays)
    } else {
        format_markdown_ex(&res, lang, expl, identity, proc_ms, &date_str)
    };
    let mut out = std::io::stdout();
    let _ = out.write_all(output.as_bytes());
    if !output.ends_with('\n') {
        let _ = out.write_all(b"\n");
    }
    0
}
