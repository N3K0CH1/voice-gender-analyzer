//! Desktop OS Integration:
//! - Non-blocking asynchronous file open/save dialogs (lightweight `zenity`/`kdialog`/`yad`/`qarma` on Linux
//!   avoiding tokio/zbus/ashpd bloat & UI freezes; native `rfd` on Windows/macOS)
//! - Persistent clipboard ownership (`arboard` + `wl-copy`/`xclip`/`xsel` Linux fallback)
//! - Windows selective `AttachConsole` + `CONOUT$` fallback (only for CLI/help/version/self-test flags)
//! - Windows DWM Immersive Dark Titlebar synchronization (`DwmSetWindowAttribute`)

use std::path::PathBuf;
use std::sync::{mpsc, Mutex, OnceLock};

pub enum DialogOutcome {
    Picked(PathBuf),
    Cancelled,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Unavailable,
}

#[cfg(target_os = "linux")]
fn parse_dialog_stdout_path(stdout: &[u8]) -> Option<PathBuf> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let mut end = stdout.len();
    while end > 0 && matches!(stdout[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    if end == 0 {
        return None;
    }
    Some(PathBuf::from(OsStr::from_bytes(&stdout[..end])))
}

fn sanitize_filename_component(default_name: &str) -> String {
    let mut s = String::with_capacity(default_name.len().min(128));
    for ch in default_name.chars() {
        if ch.is_control()
            || matches!(
                ch,
                '\u{200E}'
                    | '\u{200F}'
                    | '\u{061C}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
            )
        {
            continue;
        }
        if matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            s.push('_');
        } else {
            s.push(ch);
        }
    }
    while s.contains("..") {
        s = s.replace("..", "_");
    }
    let trimmed = s.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if trimmed.is_empty() {
        "voice_export".to_string()
    } else {
        trimmed.chars().take(128).collect()
    }
}

#[cfg(target_os = "linux")]
fn safe_linux_default_name(default_name: &str) -> String {
    let clean = sanitize_filename_component(default_name);
    if clean.starts_with('-') {
        format!("./{clean}")
    } else {
        clean
    }
}

#[cfg(target_os = "linux")]
fn safe_kdialog_default_name(default_name: &str) -> String {
    let clean = sanitize_filename_component(default_name);
    format!("./{clean}")
}

#[cfg(target_os = "linux")]
fn linux_pick_open_file(title: &str) -> DialogOutcome {
    use std::process::{Command, Stdio};

    let filter = "Audio & Media Files | *.wav *.mp3 *.flac *.ogg *.m4a *.aac *.opus *.webm *.mp4 *.mkv *.aiff *.aif *.wma";
    let kfilter = "Audio & Media Files (*.wav *.mp3 *.flac *.ogg *.m4a *.aac *.opus *.webm *.mp4 *.mkv *.aiff *.aif *.wma);;All Files (*)";
    let title_arg = format!("--title={title}");
    let filter_arg = format!("--file-filter={filter}");

    // 1. zenity (GNOME / GTK / XFCE / Cinnamon)
    if let Ok(out) = Command::new("zenity")
        .args([
            "--file-selection",
            &title_arg,
            &filter_arg,
            "--file-filter=All Files | *",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                return DialogOutcome::Picked(p);
            }
            return DialogOutcome::Cancelled;
        }
        if out.status.code() == Some(1) {
            return DialogOutcome::Cancelled;
        }
    }

    // 2. kdialog (KDE Plasma)
    if let Ok(out) = Command::new("kdialog")
        .args([&title_arg, "--getopenfilename", "--", ".", kfilter])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                return DialogOutcome::Picked(p);
            }
            return DialogOutcome::Cancelled;
        }
        if out.status.code() == Some(1) {
            return DialogOutcome::Cancelled;
        }
    }

    // 3. yad / qarma fallbacks (`yad` uses `--file`, whereas `qarma` uses `--file-selection`)
    for tool in ["yad", "qarma"] {
        let sel_flag = if tool == "yad" { "--file" } else { "--file-selection" };
        if let Ok(out) = Command::new(tool)
            .args([sel_flag, &title_arg])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            if out.status.success() {
                if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                    return DialogOutcome::Picked(p);
                }
                return DialogOutcome::Cancelled;
            }
            if out.status.code() == Some(1) || (tool == "yad" && out.status.code() == Some(252)) {
                return DialogOutcome::Cancelled;
            }
        }
    }

    DialogOutcome::Unavailable
}

#[cfg(target_os = "linux")]
fn linux_pick_save_file(title: &str, default_name: &str, filter_name: &str, ext: &str) -> DialogOutcome {
    use std::process::{Command, Stdio};

    let safe_name = safe_linux_default_name(default_name);
    let title_arg = format!("--title={title}");
    let fname_arg = format!("--filename={safe_name}");
    let zfilter_arg = format!("--file-filter={filter_name} | *.{ext}");
    let kfilter = format!("{filter_name} (*.{ext})");

    if let Ok(out) = Command::new("zenity")
        .args([
            "--file-selection",
            "--save",
            "--confirm-overwrite",
            &title_arg,
            &fname_arg,
            &zfilter_arg,
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                return DialogOutcome::Picked(ensure_ext(p, ext));
            }
            return DialogOutcome::Cancelled;
        }
        if out.status.code() == Some(1) {
            return DialogOutcome::Cancelled;
        }
    }

    let kdialog_name = safe_kdialog_default_name(default_name);
    if let Ok(out) = Command::new("kdialog")
        .args([&title_arg, "--getsavefilename", "--", &kdialog_name, &kfilter])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                return DialogOutcome::Picked(ensure_ext(p, ext));
            }
            return DialogOutcome::Cancelled;
        }
        if out.status.code() == Some(1) {
            return DialogOutcome::Cancelled;
        }
    }

    for tool in ["yad", "qarma"] {
        let sel_flag = if tool == "yad" { "--file" } else { "--file-selection" };
        if let Ok(out) = Command::new(tool)
            .args([
                sel_flag,
                "--save",
                "--confirm-overwrite",
                &title_arg,
                &fname_arg,
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            if out.status.success() {
                if let Some(p) = parse_dialog_stdout_path(&out.stdout) {
                    return DialogOutcome::Picked(ensure_ext(p, ext));
                }
                return DialogOutcome::Cancelled;
            }
            if out.status.code() == Some(1) || (tool == "yad" && out.status.code() == Some(252)) {
                return DialogOutcome::Cancelled;
            }
        }
    }

    DialogOutcome::Unavailable
}

fn path_exists_or_symlink(path: &std::path::Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn ensure_ext(mut p: PathBuf, ext: &str) -> PathBuf {
    if !ext.is_empty() && p.extension().is_none() {
        p.set_extension(ext);
        if path_exists_or_symlink(&p) {
            return disambiguate_existing_path(p);
        }
    }
    p
}

fn disambiguate_existing_path(path: PathBuf) -> PathBuf {
    if !path_exists_or_symlink(&path) {
        return path;
    }
    let parent = path.parent().map(PathBuf::from).unwrap_or_default();
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("voice_export")
        .to_string();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_string);
    for idx in 1u32..=9999 {
        let candidate_name = match ext {
            Some(ref e) if !e.is_empty() => format!("{stem}_{idx}.{e}"),
            _ => format!("{stem}_{idx}"),
        };
        let cand = parent.join(candidate_name);
        if !path_exists_or_symlink(&cand) {
            return cand;
        }
    }
    path
}

/// Write an exported file safely:
/// - Rejects pre-existing symlinks, directories, FIFOs, and non-regular files via `symlink_metadata`
///   (while allowing Windows OneDrive Files On-Demand cloud placeholders).
/// - Uses a fixed-length sibling temp file (`create_new(true)` + `O_NOFOLLOW` on Unix) followed by
///   atomic `fs::rename` so partial writes never corrupt destinations and symlinks/FIFOs are never opened.
/// - When `create_new_disambiguate` is `true` (fallback save without a dialog), atomically uses
///   `create_new(true)` and retries suffixed names on `AlreadyExists` (zero TOCTOU overwrites!).
pub fn write_export_file(
    path: &std::path::Path,
    bytes: &[u8],
    create_new_disambiguate: bool,
) -> std::io::Result<PathBuf> {
    use std::fs::OpenOptions;
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;

    if create_new_disambiguate {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("voice_analysis");
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        for idx in 0..1000u32 {
            let candidate = if idx == 0 {
                path.to_path_buf()
            } else if ext.is_empty() {
                parent.join(format!("{stem}_{idx}"))
            } else {
                parent.join(format!("{stem}_{idx}.{ext}"))
            };
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            opts.custom_flags(libc::O_NOFOLLOW);
            match opts.open(&candidate) {
                Ok(mut f) => {
                    if let Err(e) = f.write_all(bytes).and_then(|()| f.flush()) {
                        drop(f);
                        let _ = std::fs::remove_file(&candidate);
                        return Err(e);
                    }
                    return Ok(candidate);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate unique fallback export path",
        ));
    }

    if let Ok(meta) = std::fs::symlink_metadata(path) {
        let ft = meta.file_type();
        #[cfg(windows)]
        let bad = ft.is_symlink() || ft.is_dir();
        #[cfg(not(windows))]
        let bad = ft.is_symlink() || !ft.is_file();
        if bad {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "refusing to overwrite symlink, directory, or special file",
            ));
        }
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let pid = std::process::id();
    let mut tmp_path = None;
    for attempt in 0..64u32 {
        // Fixed-length <= 28-char temp name so long target filenames never exceed NTFS/ext4 255-char limit
        let cand = parent.join(format!(".vga_exp_{pid}_{attempt}.tmp"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.custom_flags(libc::O_NOFOLLOW);
        match opts.open(&cand) {
            Ok(mut f) => {
                if let Err(e) = f.write_all(bytes).and_then(|()| f.flush()) {
                    drop(f);
                    let _ = std::fs::remove_file(&cand);
                    return Err(e);
                }
                tmp_path = Some(cand);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    let tmp = tmp_path.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not create temporary export file",
        )
    })?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(path.to_path_buf())
}

/// Non-overwriting fallback save destination when no desktop file dialog is available.
pub fn fallback_save_path(default_name: &str) -> PathBuf {
    let clean = sanitize_filename_component(default_name);
    let base_dir = std::env::var_os("XDG_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .filter(|d| d.is_dir())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join("Downloads"))
                .filter(|d| d.is_dir())
        })
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from).filter(|d| d.is_dir()))
        .unwrap_or_else(|| PathBuf::from("."));
    disambiguate_existing_path(base_dir.join(clean))
}

pub fn spawn_open_audio_dialog(title: String) -> mpsc::Receiver<DialogOutcome> {
    let (tx, rx) = mpsc::channel();
    #[cfg(target_os = "linux")]
    {
        std::thread::spawn(move || {
            let _ = tx.send(linux_pick_open_file(&title));
        });
    }
    #[cfg(target_os = "macos")]
    {
        let res = rfd::FileDialog::new()
            .set_title(&title)
            .add_filter(
                "Audio & Media Files",
                &[
                    "wav", "mp3", "flac", "ogg", "m4a", "aac", "opus", "webm", "mp4", "mkv",
                    "aiff", "aif", "wma",
                ],
            )
            .add_filter("All Files", &["*"])
            .pick_file();
        let _ = tx.send(match res {
            Some(p) => DialogOutcome::Picked(p),
            None => DialogOutcome::Cancelled,
        });
    }
    #[cfg(all(not(target_os = "linux"), not(target_os = "macos")))]
    {
        std::thread::spawn(move || {
            let res = rfd::FileDialog::new()
                .set_title(&title)
                .add_filter(
                    "Audio & Media Files",
                    &[
                        "wav", "mp3", "flac", "ogg", "m4a", "aac", "opus", "webm", "mp4", "mkv",
                        "aiff", "aif", "wma",
                    ],
                )
                .add_filter("All Files", &["*"])
                .pick_file();
            let _ = tx.send(match res {
                Some(p) => DialogOutcome::Picked(p),
                None => DialogOutcome::Cancelled,
            });
        });
    }
    rx
}

pub fn spawn_save_file_dialog(
    title: String,
    default_name: String,
    filter_name: &'static str,
    ext: &'static str,
) -> mpsc::Receiver<DialogOutcome> {
    let (tx, rx) = mpsc::channel();
    #[cfg(target_os = "linux")]
    {
        std::thread::spawn(move || {
            let _ = tx.send(linux_pick_save_file(&title, &default_name, filter_name, ext));
        });
    }
    #[cfg(target_os = "macos")]
    {
        let res = rfd::FileDialog::new()
            .set_title(&title)
            .set_file_name(&default_name)
            .add_filter(filter_name, &[ext])
            .save_file();
        let _ = tx.send(match res {
            Some(p) => DialogOutcome::Picked(ensure_ext(p, ext)),
            None => DialogOutcome::Cancelled,
        });
    }
    #[cfg(all(not(target_os = "linux"), not(target_os = "macos")))]
    {
        std::thread::spawn(move || {
            let res = rfd::FileDialog::new()
                .set_title(&title)
                .set_file_name(&default_name)
                .add_filter(filter_name, &[ext])
                .save_file();
            let _ = tx.send(match res {
                Some(p) => DialogOutcome::Picked(ensure_ext(p, ext)),
                None => DialogOutcome::Cancelled,
            });
        });
    }
    rx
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
        *guard = arboard::Clipboard::new().ok();
        if let Some(ref mut cb2) = *guard {
            if cb2.set_text(text.to_string()).is_ok() {
                return true;
            }
        }
    }
    drop(guard);

    // Linux fallback for GNOME Wayland / minimal sessions where arboard cannot grab selection.
    // Offload subprocess I/O onto a background thread so Slint's UI thread never stalls or deadlocks.
    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};

        fn find_in_path(bin: &str) -> bool {
            let Some(path_var) = std::env::var_os("PATH") else {
                return false;
            };
            for dir in std::env::split_paths(&path_var) {
                let cand = dir.join(bin);
                if let Ok(meta) = std::fs::metadata(&cand) {
                    if meta.is_file() && (meta.permissions().mode() & 0o111) != 0 {
                        return true;
                    }
                }
            }
            false
        }

        let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        let has_x11 = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty());
        let mut candidates: Vec<(&'static str, &'static [&'static str])> = Vec::with_capacity(3);
        if has_wayland && find_in_path("wl-copy") {
            candidates.push(("wl-copy", &[]));
        }
        if has_x11 {
            if find_in_path("xclip") {
                candidates.push(("xclip", &["-selection", "clipboard"]));
            }
            if find_in_path("xsel") {
                candidates.push(("xsel", &["--clipboard", "--input"]));
            }
        }
        if !candidates.is_empty() {
            // Bounded single serialized clipboard worker thread with latest-wins mailbox
            // (bursty repeated clicks always deliver the newest text and never fail or spawn extra threads).
            type ClipJob = (Vec<(&'static str, &'static [&'static str])>, Vec<u8>);
            struct ClipMailbox {
                slot: std::sync::Mutex<Option<ClipJob>>,
                cv: std::sync::Condvar,
            }
            static CLIP_MAILBOX: OnceLock<std::sync::Arc<ClipMailbox>> = OnceLock::new();
            let mb = CLIP_MAILBOX.get_or_init(|| {
                let mb = std::sync::Arc::new(ClipMailbox {
                    slot: std::sync::Mutex::new(None),
                    cv: std::sync::Condvar::new(),
                });
                let worker_mb = std::sync::Arc::clone(&mb);
                let _ = std::thread::Builder::new()
                    .name("vga-clip-fallback".into())
                    .spawn(move || loop {
                        let job = {
                            let mut guard = worker_mb
                                .slot
                                .lock()
                                .unwrap_or_else(|e| e.into_inner());
                            loop {
                                if let Some(j) = guard.take() {
                                    break j;
                                }
                                guard = worker_mb
                                    .cv
                                    .wait(guard)
                                    .unwrap_or_else(|e| e.into_inner());
                            }
                        };
                        let (cands, owned) = job;
                        for (bin, args) in cands {
                            if let Ok(mut child) = Command::new(bin)
                                .args(args)
                                .stdin(Stdio::piped())
                                .stdout(Stdio::null())
                                .stderr(Stdio::null())
                                .spawn()
                            {
                                if let Some(mut stdin) = child.stdin.take() {
                                    let _ = stdin.write_all(&owned);
                                }
                                let deadline = Instant::now() + Duration::from_millis(1500);
                                let mut ok = false;
                                loop {
                                    match child.try_wait() {
                                        Ok(Some(st)) => {
                                            ok = st.success();
                                            break;
                                        }
                                        Ok(None) => {
                                            if Instant::now() >= deadline {
                                                let _ = child.kill();
                                                let _ = child.wait();
                                                break;
                                            }
                                            std::thread::sleep(Duration::from_millis(15));
                                        }
                                        Err(_) => {
                                            let _ = child.kill();
                                            let _ = child.wait();
                                            break;
                                        }
                                    }
                                }
                                if ok {
                                    break;
                                }
                            }
                        }
                    });
                mb
            });
            let mut guard = mb.slot.lock().unwrap_or_else(|e| e.into_inner());
            *guard = Some((candidates, text.as_bytes().to_vec()));
            mb.cv.notify_one();
            return true;
        }
    }
    false
}

/// Windows-only selective console attachment: attaches ONLY when CLI/help/version/self-test
/// flags or CLI parse errors occur (never hijacks parent console on normal GUI launch) with `CONOUT$` fallback.
#[cfg(target_os = "windows")]
pub fn attach_parent_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
        fn GetStdHandle(n_std_handle: u32) -> isize;
        fn SetStdHandle(n_std_handle: u32, h_handle: isize) -> i32;
        fn CloseHandle(h_object: isize) -> i32;
        fn CreateFileA(
            lp_file_name: *const u8,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *mut core::ffi::c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: isize,
        ) -> isize;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    const STD_ERROR_HANDLE: u32 = (-12i32) as u32;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE_VALUE: isize = -1;

    unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
            for std_id in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                let h = GetStdHandle(std_id);
                if h == 0 || h == INVALID_HANDLE_VALUE {
                    let con = CreateFileA(
                        c"CONOUT$".as_ptr().cast(),
                        GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        core::ptr::null_mut(),
                        OPEN_EXISTING,
                        0,
                        0,
                    );
                    if con != 0
                        && con != INVALID_HANDLE_VALUE
                        && SetStdHandle(std_id, con) == 0
                    {
                        let _ = CloseHandle(con);
                    }
                }
            }
        }
    }
}

/// Synchronize Windows 10/11 DWM Immersive Dark Mode titlebar with Studio Dark/Light theme.
/// Returns `true` when the native Win32 HWND existed and was updated, or `false` if called before `ui.run()`.
#[cfg(target_os = "windows")]
pub fn sync_windows_dark_titlebar(window: &slint::Window, dark: bool) -> bool {
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use slint::winit_030::winit::window::Theme as WinitTheme;
    use slint::winit_030::WinitWindowAccessor;

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            dw_attribute: u32,
            pv_attribute: *const core::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    let mut applied = false;
    let _ = window.with_winit_window(|winit_win| {
        winit_win.set_theme(Some(if dark {
            WinitTheme::Dark
        } else {
            WinitTheme::Light
        }));
        if let Ok(wh) = winit_win.window_handle() {
            if let RawWindowHandle::Win32(h) = wh.as_raw() {
                let hwnd = h.hwnd.get();
                let val: i32 = if dark { 1 } else { 0 };
                unsafe {
                    // DWMWA_USE_IMMERSIVE_DARK_MODE = 20 (Win11 / Win10 20H1+), fallback 19 (Win10 1903)
                    let hr = DwmSetWindowAttribute(
                        hwnd,
                        20,
                        (&val as *const i32).cast(),
                        std::mem::size_of::<i32>() as u32,
                    );
                    if hr != 0 {
                        let _ = DwmSetWindowAttribute(
                            hwnd,
                            19,
                            (&val as *const i32).cast(),
                            std::mem::size_of::<i32>() as u32,
                        );
                    }
                    // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2 (Windows 11 rounded corners;
                    // harmlessly ignored on Windows 10 where attribute 33 returns E_INVALIDARG).
                    let round_pref: i32 = 2;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        33,
                        (&round_pref as *const i32).cast(),
                        std::mem::size_of::<i32>() as u32,
                    );
                }
                applied = true;
            }
        }
    });
    applied
}

#[cfg(not(target_os = "windows"))]
pub fn sync_windows_dark_titlebar(_window: &slint::Window, _dark: bool) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ensure_ext_appends_only_when_missing() {
        assert_eq!(
            ensure_ext(PathBuf::from("/tmp/voice_report"), "md"),
            PathBuf::from("/tmp/voice_report.md")
        );
        assert_eq!(
            ensure_ext(PathBuf::from("/tmp/voice_report.json"), "md"),
            PathBuf::from("/tmp/voice_report.json")
        );
        assert_eq!(
            ensure_ext(PathBuf::from("/tmp/raw"), ""),
            PathBuf::from("/tmp/raw")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_linux_dialog_stdout_and_safe_default_name() {
        assert_eq!(
            parse_dialog_stdout_path(b"/home/user/my clip.wav\r\n"),
            Some(PathBuf::from("/home/user/my clip.wav"))
        );
        assert_eq!(parse_dialog_stdout_path(b"\n\r"), None);
        assert_eq!(parse_dialog_stdout_path(b""), None);
        assert_eq!(safe_linux_default_name("-evil.wav"), "./-evil.wav");
        assert_eq!(safe_linux_default_name("clip.wav"), "clip.wav");
        let sanitized = safe_linux_default_name("../../http:evil.wav");
        assert!(!sanitized.contains('/') && !sanitized.contains("..") && !sanitized.contains(':'));
        assert!(sanitized.ends_with("http_evil.wav"));
        assert_eq!(safe_kdialog_default_name("clip.wav"), "./clip.wav");
    }

    #[test]
    fn test_write_export_file_disambiguates_and_blocks_symlinks() {
        let dir = std::env::temp_dir().join(format!("vga_export_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let p1 = dir.join("report.md");
        let w1 = write_export_file(&p1, b"first", true).unwrap();
        assert_eq!(w1, p1);
        let w2 = write_export_file(&p1, b"second", true).unwrap();
        assert_eq!(w2, dir.join("report_1.md"));
        assert_eq!(std::fs::read(&p1).unwrap(), b"first");
        assert_eq!(std::fs::read(&w2).unwrap(), b"second");

        #[cfg(unix)]
        {
            let target = dir.join("secret.txt");
            let link = dir.join("export_link.md");
            std::fs::write(&target, b"keep-me").unwrap();
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert!(write_export_file(&link, b"overwrite", false).is_err());
            assert_eq!(std::fs::read(&target).unwrap(), b"keep-me");
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
