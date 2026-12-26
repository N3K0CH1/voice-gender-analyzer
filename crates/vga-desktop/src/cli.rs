//! Desktop CLI argument parser and Markdown/JSON execution engine.

use std::io::Write;
use std::path::Path;
use std::time::Instant;

use vga_app::media_decode::decode_path_with_fallback;
use vga_app::prefs::{capture_local_datetime, normalize_scale_pct, AppPrefs};
use vga_core::{
    analyze_audio, format_json, format_markdown_ex, VGA_APP_VERSION, VGA_LANG_CODES,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CliArgs {
    pub cli_mode: bool,
    pub json_mode: bool,
    pub include_arrays: bool,
    pub self_test: bool,
    pub prefer_wl: bool,
    pub prefer_x11: bool,
    pub native_frame: bool,
    pub show_version: bool,
    pub show_license: bool,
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
--dump-screenshots <dir> Save rendered verification frames (with --self-test-gui)\n  \
--native-frame       Use OS native window frame instead of frameless optical bar\n"
    );
    if cfg!(target_os = "linux") {
        msg.push_str(
            "  --x11                Prefer X11/XWayland backend (default when DISPLAY is set)\n\
  --wayland            Prefer native Wayland backend (falls back to X11 if unavailable)\n",
        );
    }
    msg.push_str("  --license            Print GPL-3.0 & bundled SIL OFL 1.1 font notices\n");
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
            "--native-frame" => out.native_frame = true,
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
            "--license" => {
                out.show_license = true;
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
                let dir = raw_args[i].as_str();
                if dir.trim().is_empty() || dir.starts_with('-') {
                    return Err(
                        "Error: Invalid directory argument after --dump-screenshots.".into(),
                    );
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

pub fn run_cli_mode(args: &CliArgs, prefs: &AppPrefs) -> i32 {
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
    if let Err(e) = out.write_all(output.as_bytes()) {
        eprintln!("Error writing output: {e}");
        return 1;
    }
    if !output.ends_with('\n') {
        if let Err(e) = out.write_all(b"\n") {
            eprintln!("Error writing output: {e}");
            return 1;
        }
    }
    if let Err(e) = out.flush() {
        eprintln!("Error flushing output: {e}");
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::parse_cli_args;

    #[test]
    fn test_cli_arg_parsing_valid_and_errors() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let a = parse_cli_args(&v(&[
            "vga",
            "--json",
            "--arrays",
            "--lang",
            "in-ID",
            "--expl",
            "expert",
            "--identity",
            "nonbinary",
            "--scale",
            "148",
            "--noise-gate",
            "1.45",
            "--x11",
            "clip.wav",
        ]))
        .unwrap();
        assert!(a.json_mode && a.include_arrays && a.prefer_x11 && !a.prefer_wl);
        assert_eq!(a.lang.as_deref(), Some("id"));
        assert_eq!(a.expl.as_deref(), Some("expert"));
        assert_eq!(a.identity.as_deref(), Some("nonbinary"));
        assert_eq!(a.scale_pct, Some(150));
        assert_eq!(a.gate_idx, Some(2));
        assert_eq!(a.input_path.as_deref(), Some("clip.wav"));

        let wl = parse_cli_args(&v(&["vga", "--x11", "--wayland"])).unwrap();
        assert!(wl.prefer_wl && !wl.prefer_x11);

        let dd = parse_cli_args(&v(&["vga", "--", "-weird.wav"])).unwrap();
        assert_eq!(dd.input_path.as_deref(), Some("-weird.wav"));

        assert!(parse_cli_args(&v(&["vga", "--dump-screenshots", "/tmp"])).is_err());
        assert!(parse_cli_args(&v(&["vga", "--self-test-gui", "--dump-screenshots", ""])).is_err());
        assert!(parse_cli_args(&v(&["vga", "--self-test-gui", "--dump-screenshots", "--x11"])).is_err());
        assert!(parse_cli_args(&v(&["vga", "--lang", "zz"])).is_err());
        assert!(parse_cli_args(&v(&["vga", "--noise-gate", "9.0"])).is_err());
        assert!(parse_cli_args(&v(&["vga", "a.wav", "b.wav"])).is_err());
        assert!(parse_cli_args(&v(&["vga", "--bogus"])).is_err());
    }
}
