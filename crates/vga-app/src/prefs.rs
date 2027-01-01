//! Secure cross-platform INI preferences (symlink/FIFO-safe & atomic) and local timestamps.

#[cfg(feature = "desktop")]
use std::fs;
#[cfg(feature = "desktop")]
use std::io::{Read, Write};
#[cfg(feature = "desktop")]
use std::path::{Path, PathBuf};

use chrono::Local;
use vga_core::{VGA_GATE_NOISY, VGA_GATE_NORMAL, VGA_GATE_QUIET, VGA_LANG_CODES};

pub const SCALE_PRESETS: [i32; 5] = [100, 115, 125, 150, 175];

pub fn normalize_scale_pct(v: i32) -> i32 {
    let mut best = 100;
    let mut best_d = u32::MAX;
    for p in SCALE_PRESETS {
        let d = v.abs_diff(p);
        if d < best_d {
            best_d = d;
            best = p;
        }
    }
    best
}

pub fn step_scale(cur: i32, dir: i32) -> i32 {
    if dir == 0 {
        return 100;
    }
    let norm = normalize_scale_pct(cur);
    let idx = SCALE_PRESETS.iter().position(|&p| p == norm).unwrap_or(0) as i32;
    let next = (idx + dir).clamp(0, (SCALE_PRESETS.len() - 1) as i32) as usize;
    SCALE_PRESETS[next]
}

/// Cross-platform studio preferences persisted via INI (desktop file or Android SharedPreferences).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPrefs {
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
    /// Android microphone capture mode: `0` = Voice Filter (OS voice recognition + noise suppressor),
    /// `1` = Raw / Studio (`UNPROCESSED`, zero OS filtering). Ignored on Desktop.
    pub android_mic_mode: u8,
    /// Studio Atmosphere accent key: `prism` | `aurora` | `velvet` | `mint` | `mono`.
    pub accent_variant: String,
    /// WCAG AAA High Contrast mode (opaque surfaces, zero translucency/blur, geometric stamps).
    pub high_contrast: bool,
    /// Ambient glow & motion intensity: `none` | `subtle` | `vivid` | `ultra`.
    pub glow_intensity: String,
    /// Compact card/row spacing density.
    pub compact_density: bool,
    /// Collapsible compact Vocal Core Horizon bar (`H` toggle).
    pub compact_hero: bool,
    /// Toggleable right-hand Acoustic Inspector Drawer on Desktop.
    pub inspector_open: bool,
}

/// Backward-compatible alias during migration to `AppPrefs`.
pub type DesktopPrefs = AppPrefs;

impl Default for AppPrefs {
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
            android_mic_mode: 0,
            accent_variant: "prism".to_string(),
            high_contrast: false,
            glow_intensity: "vivid".to_string(),
            compact_density: false,
            compact_hero: false,
            inspector_open: false,
        }
    }
}

impl AppPrefs {
    pub fn gate_multiplier(&self) -> f64 {
        match self.gate_idx {
            0 => VGA_GATE_QUIET,
            2 => VGA_GATE_NOISY,
            _ => VGA_GATE_NORMAL,
        }
    }

    /// Reset visual/recording settings back to studio defaults while preserving
    /// the user's chosen Language and Voice Coaching Goal (1:1 v1.5.4 parity).
    pub fn reset_defaults_preserving_lang_and_goal(&self) -> Self {
        Self {
            lang: self.lang.clone(),
            identity: self.identity.clone(),
            identity_confirmed: self.identity_confirmed,
            ..Self::default()
        }
    }

    pub fn serialize_ini(&self) -> String {
        let lang = if VGA_LANG_CODES.contains(&self.lang.as_str()) {
            self.lang.as_str()
        } else {
            "en"
        };
        let expl = if matches!(self.expl.as_str(), "beginner" | "combined" | "expert") {
            self.expl.as_str()
        } else {
            "beginner"
        };
        let identity = if matches!(self.identity.as_str(), "female" | "male" | "nonbinary") {
            self.identity.as_str()
        } else {
            ""
        };
        let accent = match self.accent_variant.trim().to_ascii_lowercase().as_str() {
            "aurora" => "aurora",
            "velvet" | "ember" => "velvet",
            "mint" => "mint",
            "mono" | "monochrome" => "mono",
            _ => "prism",
        };
        let glow = match self.glow_intensity.trim().to_ascii_lowercase().as_str() {
            "none" => "none",
            "subtle" => "subtle",
            "ultra" => "ultra",
            _ => "vivid",
        };
        let auto_stop = if matches!(self.auto_stop_s, 0 | 10 | 15 | 30 | 60) {
            self.auto_stop_s
        } else {
            0
        };
        format!(
            "lang={lang}\ntheme={}\nexpl={expl}\nidentity={identity}\nidentity_confirmed={}\ngate_idx={}\nauto_stop={auto_stop}\nauto_boost={}\nscale={}\nprompt_idx={}\nmic_mode={}\naccent={accent}\nhigh_contrast={}\nglow={glow}\ncompact_density={}\ncompact_hero={}\ninspector={}\n",
            if self.dark { "dark" } else { "light" },
            if self.identity_confirmed { 1 } else { 0 },
            self.gate_idx.min(2),
            if self.auto_boost { 1 } else { 0 },
            normalize_scale_pct(self.ui_scale_pct),
            self.prompt_idx.min(3),
            self.android_mic_mode.min(1),
            if self.high_contrast { 1 } else { 0 },
            if self.compact_density { 1 } else { 0 },
            if self.compact_hero { 1 } else { 0 },
            if self.inspector_open { 1 } else { 0 },
        )
    }

    pub fn parse_ini(txt: &str) -> Self {
        fn parse_bool_ini(v: &str, default: bool) -> bool {
            if let Ok(n) = v.parse::<i32>() {
                return n != 0;
            }
            match v.to_ascii_lowercase().as_str() {
                "true" | "yes" | "on" => true,
                "false" | "no" | "off" => false,
                _ => default,
            }
        }
        let txt = txt.strip_prefix('\u{FEFF}').unwrap_or(txt);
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
                    p.identity_confirmed = parse_bool_ini(v, false);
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
                    p.auto_boost = parse_bool_ini(v, true);
                }
                "scale" => {
                    if let Ok(sc) = v.parse::<i32>() {
                        p.ui_scale_pct = normalize_scale_pct(sc);
                    }
                }
                "prompt_idx" => {
                    if let Ok(pi) = v.parse::<usize>() {
                        if pi <= 3 {
                            p.prompt_idx = pi;
                        }
                    }
                }
                "mic_mode" => {
                    if let Ok(mm) = v.parse::<u8>() {
                        if mm <= 1 {
                            p.android_mic_mode = mm;
                        }
                    }
                }
                "accent" | "atmosphere" => match v.to_ascii_lowercase().as_str() {
                    "prism" => p.accent_variant = "prism".to_string(),
                    "aurora" => p.accent_variant = "aurora".to_string(),
                    "velvet" | "ember" => p.accent_variant = "velvet".to_string(),
                    "mint" => p.accent_variant = "mint".to_string(),
                    "mono" | "monochrome" => p.accent_variant = "mono".to_string(),
                    _ => {}
                },
                "high_contrast" => {
                    p.high_contrast = parse_bool_ini(v, false);
                }
                "glow" | "glow_intensity" => {
                    let gl = v.to_ascii_lowercase();
                    if matches!(gl.as_str(), "none" | "subtle" | "vivid" | "ultra") {
                        p.glow_intensity = gl;
                    }
                }
                "compact_density" => {
                    p.compact_density = parse_bool_ini(v, false);
                }
                "compact_hero" => {
                    p.compact_hero = parse_bool_ini(v, false);
                }
                "inspector" | "inspector_open" => {
                    p.inspector_open = parse_bool_ini(v, false);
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

#[cfg(feature = "desktop")]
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

#[cfg(feature = "desktop")]
pub fn load_prefs_from_path(path: &Path) -> AppPrefs {
    // Refuse symlinks or non-regular files (FIFO / device DoS)
    let Ok(meta) = fs::symlink_metadata(path) else {
        return AppPrefs::default();
    };
    if !meta.file_type().is_file() {
        return AppPrefs::default();
    }
    let mut opts = fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NONBLOCK prevents blocking indefinitely if path is swapped to a FIFO between lstat and open
        opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let Ok(f) = opts.open(path) else {
        return AppPrefs::default();
    };
    if !f.metadata().ok().is_some_and(|m| m.file_type().is_file()) {
        return AppPrefs::default();
    }
    let mut s = String::new();
    if f.take(64 * 1024).read_to_string(&mut s).is_err() {
        return AppPrefs::default();
    }
    AppPrefs::parse_ini(&s)
}

#[cfg(feature = "desktop")]
pub fn load_prefs() -> AppPrefs {
    match settings_path() {
        Some(path) => load_prefs_from_path(&path),
        None => AppPrefs::default(),
    }
}

#[cfg(feature = "desktop")]
pub fn save_prefs_to_path(path: &Path, prefs: &AppPrefs) -> bool {
    let Some(dir) = path.parent() else {
        return false;
    };
    let mut created_dir = false;
    if let Ok(dmeta) = fs::symlink_metadata(dir) {
        if dmeta.file_type().is_symlink() || !dmeta.file_type().is_dir() {
            return false;
        }
    } else if fs::create_dir_all(dir).is_err() {
        return false;
    } else {
        created_dir = true;
    }
    #[cfg(unix)]
    if created_dir {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(dmeta) = fs::symlink_metadata(dir) {
            if dmeta.file_type().is_dir() && !dmeta.file_type().is_symlink() {
                let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
            }
        }
    }
    #[cfg(not(unix))]
    let _ = created_dir;
    // Reject overwriting through a pre-existing symlink at target path
    if let Ok(tmeta) = fs::symlink_metadata(path) {
        if tmeta.file_type().is_symlink() || !tmeta.file_type().is_file() {
            return false;
        }
    }

    use std::sync::atomic::{AtomicU64, Ordering};
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    let body = prefs.serialize_ini();
    for _ in 0..8 {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_path = dir.join(format!("settings.ini.tmp.{}.{seq}", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        match opts.open(&tmp_path) {
            Ok(mut f) => {
                if f.write_all(body.as_bytes()).is_ok() && f.sync_all().is_ok() {
                    drop(f);
                    if fs::rename(&tmp_path, path).is_ok() {
                        return true;
                    }
                    let _ = fs::remove_file(&tmp_path);
                } else {
                    drop(f);
                    let _ = fs::remove_file(&tmp_path);
                }
                return false;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return false,
        }
    }
    false
}

#[cfg(feature = "desktop")]
pub fn save_prefs(prefs: &AppPrefs) {
    if let Some(path) = settings_path() {
        let _ = save_prefs_to_path(&path, prefs);
    }
}

pub fn capture_local_datetime() -> (String, String) {
    let now = Local::now();
    (
        now.format("%Y-%m-%d %H:%M:%S").to_string(),
        now.format("%Y%m%d_%H%M%S").to_string(),
    )
}
