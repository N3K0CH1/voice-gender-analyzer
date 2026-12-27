//! Zero-copy container decoder + strictly-offline, bounded, timeout-guarded `ffmpeg` fallback.

use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vga_core::{decode_owned_bytes, prepare_audio_from_pcm, AudioData};

/// Concrete container/audio demuxers permitted in the offline `ffmpeg` fallback
/// (explicitly excludes indirect playlist/concat demuxers such as `hls`, `concat`, `dash`, `tty`).
const FFMPEG_FORMAT_WHITELIST: &str = "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,ogg,mp3,flac,wav,aiff,aac,amr,asf,avi,mpeg,mpegts,caf,w64,opus,ape,wv,mpc,mpc8,tta,ac3,eac3,dts,adts,au,ircam,paf,rso,sbg,shn,voc";

/// On Windows, resolve `ffmpeg.exe` explicitly from absolute directories in `PATH` so
/// `CreateProcess` never loads a binary planted in the current working directory.
#[cfg(target_os = "windows")]
fn resolve_ffmpeg_program() -> Result<std::path::PathBuf, String> {
    let path_var = std::env::var_os("PATH")
        .ok_or_else(|| "ffmpeg fallback unavailable".to_string())?;
    for dir in std::env::split_paths(&path_var) {
        if !dir.is_absolute() {
            continue;
        }
        let cand = dir.join("ffmpeg.exe");
        if cand.is_file() {
            return Ok(cand);
        }
    }
    Err("ffmpeg fallback unavailable".to_string())
}

/// Optional strictly-offline, bounded, timeout-guarded `ffmpeg` fallback decoder for containers
/// Symphonia doesn't handle (e.g., Opus/WebM/WMA or >128 MB videos).
/// Enforces `-protocol_whitelist file`, `-format_whitelist`, and `file:` input prefix so crafted
/// paths or playlists can NEVER trigger network access, FD access, or secondary local-file reads.
pub fn decode_via_ffmpeg_fallback(path: &Path) -> Result<AudioData, String> {
    let resolved =
        fs::canonicalize(path).map_err(|_| "Could not resolve input audio path".to_string())?;
    let meta = fs::metadata(&resolved)
        .map_err(|_| "Could not inspect input audio path".to_string())?;
    if !meta.is_file() {
        return Err("Selected path is not a regular file".to_string());
    }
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

    #[cfg(target_os = "windows")]
    let mut cmd = Command::new(resolve_ffmpeg_program()?);
    #[cfg(not(target_os = "windows"))]
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-v",
        "error",
        "-nostdin",
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        FFMPEG_FORMAT_WHITELIST,
        "-i",
    ])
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

/// Decode an audio/video file from disk via pure-Rust `vga-core` decoders, falling back to
/// strictly-offline `ffmpeg` when the container isn't natively supported or exceeds 128 MB.
pub fn decode_path_with_fallback(path: &Path) -> Result<AudioData, String> {
    const MAX_INMEM_BYTES: u64 = 128 * 1024 * 1024;
    let meta = fs::metadata(path)
        .map_err(|_| format!("Could not open file: {}", path.display()))?;
    if !meta.is_file() {
        return Err(format!(
            "Selected path is not a regular file: {}",
            path.display()
        ));
    }
    if meta.len() > MAX_INMEM_BYTES {
        return decode_via_ffmpeg_fallback(path).map_err(|_| {
            "Audio file exceeds 128 MB in-memory limit and ffmpeg fallback failed.".to_string()
        });
    }
    let mut open_opts = fs::OpenOptions::new();
    open_opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NONBLOCK prevents blocking indefinitely if path is swapped to a FIFO between stat and open
        open_opts.custom_flags(libc::O_NONBLOCK);
    }
    let f = open_opts
        .open(path)
        .map_err(|_| format!("Could not open file: {}", path.display()))?;
    if !f.metadata().ok().is_some_and(|m| m.is_file()) {
        return Err(format!(
            "Selected path is not a regular file: {}",
            path.display()
        ));
    }
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(16 * 1024 * 1024));
    f.take(MAX_INMEM_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| format!("Could not read file: {}", path.display()))?;
    if (bytes.len() as u64) > MAX_INMEM_BYTES {
        drop(bytes);
        return decode_via_ffmpeg_fallback(path).map_err(|_| {
            "Audio file exceeds 128 MB in-memory limit and ffmpeg fallback failed.".to_string()
        });
    }
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("audio");
    match decode_owned_bytes(bytes, fname) {
        Ok(audio) => Ok(audio),
        Err(first_err) => {
            if first_err.is_unsupported_container() {
                if let Ok(audio) = decode_via_ffmpeg_fallback(path) {
                    return Ok(audio);
                }
            }
            Err(first_err.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_path_rejects_malformed_and_silent_without_ffmpeg() {
        let dir = std::env::temp_dir().join(format!("vga_media_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);

        // Hostile FLAC container must return MalformedContainer error directly
        let bad_flac = dir.join("hostile.flac");
        let mut bytes = Vec::from(&b"fLaC"[..]);
        bytes.extend_from_slice(&[0x06, 0xFF, 0xFF, 0xFF]);
        bytes.resize(40, 0);
        fs::write(&bad_flac, &bytes).unwrap();
        let err = decode_path_with_fallback(&bad_flac).unwrap_err();
        assert!(
            err.to_ascii_lowercase().contains("malformed")
                || err.to_ascii_lowercase().contains("corrupt"),
            "expected MalformedContainer rejection, got: {err}"
        );

        // Silent valid WAV must return SilentAudio directly
        let silent_wav = dir.join("silent.wav");
        let wav = vga_core::encode_wav_pcm16_mem(&vec![0i16; 16000], 16000).unwrap();
        fs::write(&silent_wav, &wav).unwrap();
        let err_s = decode_path_with_fallback(&silent_wav).unwrap_err();
        assert!(
            err_s.to_ascii_lowercase().contains("silent"),
            "expected SilentAudio rejection, got: {err_s}"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
