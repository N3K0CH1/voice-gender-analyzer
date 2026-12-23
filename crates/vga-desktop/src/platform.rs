//! Cross-platform Desktop helpers: secure INI preferences (symlink-safe & atomic),
//! native file dialogs (rfd), persistent clipboard ownership (arboard), local timestamps,
//! and strictly offline, bounded, timeout-guarded optional ffmpeg fallback decoder.

use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use chrono::Local;
use vga_core::{
    prepare_audio_from_pcm, AudioData, VGA_GATE_NOISY, VGA_GATE_NORMAL, VGA_GATE_QUIET,
    VGA_LANG_CODES,
};

use crate::cli::normalize_scale_pct;

#[derive(Clone, Debug)]
pub struct DesktopPrefs {
    pub lang: String,
    pub dark: bool,
    pub expl: String,
    pub identity: String,
    pub identity_confirmed: bool,
    pub gate_idx: usize,
    pub auto_stop_s: i32,
    pub auto_boost: bool,
    pub ui_scale_pct: i32,
    pub prompt_idx: usize,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            lang: "en".to_string(),
            dark: true,
            expl: "beginner".to_string(),
            identity: String::new(),
            identity_confirmed: false,
            gate_idx: 1,
            auto_stop_s: 0,
            auto_boost: true,
            ui_scale_pct: 100,
            prompt_idx: 0,
        }
    }
}

impl DesktopPrefs {
    pub fn gate_multiplier(&self) -> f64 {
        match self.gate_idx {
            0 => VGA_GATE_QUIET,
            2 => VGA_GATE_NOISY,
            _ => VGA_GATE_NORMAL,
        }
    }

    pub fn serialize_ini(&self) -> String {
        format!(
            "lang={}\ntheme={}\nexpl={}\nidentity={}\nidentity_confirmed={}\ngate_idx={}\nauto_stop={}\nauto_boost={}\nscale={}\n",
            self.lang,
            if self.dark { "dark" } else { "light" },
            self.expl,
            self.identity,
            if self.identity_confirmed { 1 } else { 0 },
            self.gate_idx,
            self.auto_stop_s,
            if self.auto_boost { 1 } else { 0 },
            self.ui_scale_pct,
        )
    }

    pub fn parse_ini(txt: &str) -> Self {
        let mut p = Self::default();
        let mut saw_idc = false;
        for raw_line in txt.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.len() >= 120
            {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            match k {
                "lang" => {
                    if VGA_LANG_CODES.contains(&v) {
                        p.lang = v.to_string();
                    }
                }
                "theme" => match v {
                    "light" => p.dark = false,
                    "dark" => p.dark = true,
                    _ => {}
                },
                "expl" => {
                    if matches!(v, "beginner" | "combined" | "expert") {
                        p.expl = v.to_string();
                    }
                }
                "identity" => {
                    if matches!(v, "female" | "male" | "nonbinary") {
                        p.identity = v.to_string();
                    }
                }
                "identity_confirmed" => {
                    saw_idc = true;
                    p.identity_confirmed = v.parse::<i32>().unwrap_or(0) != 0;
                }
                "gate_idx" | "gate" => {
                    if let Ok(gi) = v.parse::<usize>() {
                        if gi <= 2 {
                            p.gate_idx = gi;
                        }
                    }
                }
                "auto_stop" | "stop" => {
                    if let Ok(as_v) = v.parse::<i32>() {
                        if matches!(as_v, 0 | 10 | 15 | 30 | 60) {
                            p.auto_stop_s = as_v;
                        }
                    }
                }
                "auto_boost" | "boost" => {
                    p.auto_boost = v.parse::<i32>().unwrap_or(1) != 0;
                }
                "scale" => {
                    if let Ok(sc) = v.parse::<i32>() {
                        p.ui_scale_pct = normalize_scale_pct(sc);
                    }
                }
                _ => {}
            }
        }
        if !saw_idc && matches!(p.identity.as_str(), "female" | "male" | "nonbinary") {
            p.identity_confirmed = true;
        }
        p
    }
}

pub fn settings_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let p = PathBuf::from(&appdata);
            if !appdata.is_empty() && p.is_absolute() {
                return Some(p.join("VoiceGenderAnalyzer").join("settings.ini"));
            }
        }
        None
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if xdg.starts_with('/') {
                return Some(
                    PathBuf::from(xdg)
                        .join("voice-gender-analyzer")
                        .join("settings.ini"),
                );
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if home.starts_with('/') {
                return Some(
                    PathBuf::from(home)
                        .join(".config")
                        .join("voice-gender-analyzer")
                        .join("settings.ini"),
                );
            }
        }
        None
    }
}

pub fn load_prefs() -> DesktopPrefs {
    let Some(path) = settings_path() else {
        return DesktopPrefs::default();
    };
    // Refuse symlinks or non-regular files (FIFO / device DoS)
    let Ok(meta) = fs::symlink_metadata(&path) else {
        return DesktopPrefs::default();
    };
    if !meta.file_type().is_file() {
        return DesktopPrefs::default();
    }
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW);
    }
    let Ok(f) = opts.open(&path) else {
        return DesktopPrefs::default();
    };
    let mut s = String::new();
    if f.take(64 * 1024).read_to_string(&mut s).is_err() {
        return DesktopPrefs::default();
    }
    DesktopPrefs::parse_ini(&s)
}

pub fn save_prefs(prefs: &DesktopPrefs) {
    let Some(path) = settings_path() else {
        return;
    };
    let Some(dir) = path.parent() else {
        return;
    };
    if let Ok(dmeta) = fs::symlink_metadata(dir) {
        if dmeta.file_type().is_symlink() || !dmeta.file_type().is_dir() {
            return;
        }
    } else if fs::create_dir_all(dir).is_err() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(dmeta) = fs::symlink_metadata(dir) {
            if dmeta.file_type().is_dir() && !dmeta.file_type().is_symlink() {
                let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
            }
        }
    }
    // Reject overwriting through a pre-existing symlink at target path
    if let Ok(tmeta) = fs::symlink_metadata(&path) {
        if tmeta.file_type().is_symlink() || !tmeta.file_type().is_file() {
            return;
        }
    }

    let body = prefs.serialize_ini();
    let tmp_path = dir.join(format!("settings.ini.tmp.{}", std::process::id()));
    let _ = fs::remove_file(&tmp_path);

    let mut opts = fs::OpenOptions::new();
    opts.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    if let Ok(mut f) = opts.open(&tmp_path) {
        if f.write_all(body.as_bytes()).is_ok() && f.sync_all().is_ok() {
            drop(f);
            if fs::rename(&tmp_path, &path).is_err() {
                let _ = fs::remove_file(&tmp_path);
            }
        } else {
            drop(f);
            let _ = fs::remove_file(&tmp_path);
        }
    }
}

pub fn capture_local_datetime() -> (String, String) {
    let now = Local::now();
    (
        now.format("%Y-%m-%d %H:%M:%S").to_string(),
        now.format("%Y%m%d_%H%M%S").to_string(),
    )
}

pub fn open_audio_file_dialog(title: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter(
            "Audio & Media Files",
            &[
                "wav", "mp3", "flac", "ogg", "m4a", "aac", "opus", "webm", "mp4", "mkv", "aiff",
                "aif", "wma",
            ],
        )
        .add_filter("All Files", &["*"])
        .pick_file()
}

pub fn save_file_dialog(
    title: &str,
    default_name: &str,
    filter_name: &str,
    ext: &str,
) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(default_name)
        .add_filter(filter_name, &[ext])
        .save_file()
}

/// Persistent process-lifetime clipboard handle so X11/Wayland selection ownership
/// is not immediately cleared when `copy_to_clipboard` returns.
static CLIPBOARD: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();

pub fn copy_to_clipboard(text: &str) -> bool {
    let lock = CLIPBOARD.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        *guard = arboard::Clipboard::new().ok();
    }
    if let Some(ref mut cb) = *guard {
        if cb.set_text(text.to_string()).is_ok() {
            return true;
        }
        // Retry once with fresh Clipboard instance in case display connection reset
        *guard = arboard::Clipboard::new().ok();
        if let Some(ref mut cb2) = *guard {
            return cb2.set_text(text.to_string()).is_ok();
        }
    }
    false
}

/// Optional strictly-offline, bounded, timeout-guarded `ffmpeg` fallback decoder for containers
/// Symphonia doesn't handle (e.g., Opus/WebM/WMA or >128 MB videos).
/// Enforces `-protocol_whitelist file,pipe` so crafted playlists/containers can NEVER trigger network access.
pub fn decode_via_ffmpeg_fallback(path: &Path) -> Result<AudioData, String> {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut safe_input = OsString::new();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let raw_bytes = resolved.as_os_str().as_bytes();
        if resolved.is_relative()
            && (raw_bytes.starts_with(b"-") || raw_bytes.contains(&b':'))
        {
            safe_input.push("./");
        }
        safe_input.push(resolved.as_os_str());
    }
    #[cfg(not(unix))]
    {
        safe_input.push(resolved.as_os_str());
    }

    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-v", "error", "-nostdin", "-protocol_whitelist", "file,pipe", "-i"])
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

    // Hard cap stdout at 95s * 44100 * 4 bytes (~16.76 MiB)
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
    prepare_audio_from_pcm(&pcm, 44100, 1, 0, dur_s, &ext, "ffmpeg_pcm")
}
