//! Cross-platform Audio I/O Engine built on `cpal` (ALSA/PipeWire on Linux, WASAPI on Windows, CoreAudio on macOS).
//! 100% safe Rust (ZERO unsafe FFI):
//! - Device enumeration (`System Default` + detected physical input/output devices)
//! - Real-time live microphone capture with continuous fractional-phase resampling to 44.1 kHz mono f32 (max 90s)
//! - Lock-free `AtomicU64` RMS & peak-hold signal level meter matching v1.5.4 ballistics
//! - Zero-allocation audio callback scratch buffer + trailing 10s snapshot for `eval_live_buffer`
//! - Low-latency PCM16 playback with race-free `pending_seek` atomic swap & instant raw<->boost toggle
//! - Full sample format support (`F32`, `F64`, `I32`, `I16`, `U16`, `I8`, `U8`)

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};

pub const LIVE_SR: u32 = 44100;
pub const LIVE_MAX_SAMPLES: usize = 44100 * 90;
const LIVE_TAIL_SAMPLES: usize = 44100 * 10;

#[derive(Clone, Debug)]
pub struct AudioDeviceList {
    pub input_names: Vec<String>,
    pub output_names: Vec<String>,
}

pub fn enumerate_devices(sys_default_label: &str) -> AudioDeviceList {
    let host = cpal::default_host();
    let mut input_names = vec![sys_default_label.to_string()];
    let mut output_names = vec![sys_default_label.to_string()];

    if let Ok(devs) = host.input_devices() {
        for d in devs.take(15) {
            if let Ok(name) = d.name() {
                if !name.is_empty() && !input_names.contains(&name) {
                    input_names.push(name);
                }
            }
        }
    }
    if let Ok(devs) = host.output_devices() {
        for d in devs.take(15) {
            if let Ok(name) = d.name() {
                if !name.is_empty() && !output_names.contains(&name) {
                    output_names.push(name);
                }
            }
        }
    }
    AudioDeviceList {
        input_names,
        output_names,
    }
}

pub fn default_device_list(sys_default_label: &str) -> AudioDeviceList {
    AudioDeviceList {
        input_names: vec![sys_default_label.to_string()],
        output_names: vec![sys_default_label.to_string()],
    }
}

fn pick_input_device(name_opt: Option<&str>) -> Option<Device> {
    let host = cpal::default_host();
    if let Some(target) = name_opt {
        if let Ok(devs) = host.input_devices() {
            for d in devs {
                if d.name().ok().as_deref() == Some(target) {
                    return Some(d);
                }
            }
        }
    }
    host.default_input_device()
}

fn pick_output_device(name_opt: Option<&str>) -> Option<Device> {
    let host = cpal::default_host();
    if let Some(target) = name_opt {
        if let Ok(devs) = host.output_devices() {
            for d in devs {
                if d.name().ok().as_deref() == Some(target) {
                    return Some(d);
                }
            }
        }
    }
    host.default_output_device()
}

struct CaptureBuffer {
    pcm: Vec<f32>,
    phase: f64,
    prev_sample: f32,
    has_prev: bool,
}

pub struct LiveCaptureShared {
    buf: Mutex<CaptureBuffer>,
    smooth_rms_bits: AtomicU64,
    peak_lvl_bits: AtomicU64,
    pub active: AtomicBool,
}

impl LiveCaptureShared {
    pub fn new() -> Self {
        Self {
            buf: Mutex::new(CaptureBuffer {
                pcm: Vec::with_capacity(44100 * 16),
                phase: 0.0,
                prev_sample: 0.0,
                has_prev: false,
            }),
            smooth_rms_bits: AtomicU64::new(0.0f64.to_bits()),
            peak_lvl_bits: AtomicU64::new(0.0f64.to_bits()),
            active: AtomicBool::new(false),
        }
    }

    pub fn reset(&self) {
        if let Ok(mut b) = self.buf.lock() {
            b.pcm.clear();
            b.phase = 0.0;
            b.prev_sample = 0.0;
            b.has_prev = false;
        }
        self.smooth_rms_bits
            .store(0.0f64.to_bits(), Ordering::Relaxed);
        self.peak_lvl_bits
            .store(0.0f64.to_bits(), Ordering::Relaxed);
    }

    pub fn smooth_rms(&self) -> f64 {
        f64::from_bits(self.smooth_rms_bits.load(Ordering::Relaxed))
    }

    pub fn peak_lvl(&self) -> f64 {
        f64::from_bits(self.peak_lvl_bits.load(Ordering::Relaxed))
    }

    pub fn len(&self) -> usize {
        self.buf.lock().map(|b| b.pcm.len()).unwrap_or(0)
    }

    pub fn clone_all_pcm(&self) -> Vec<f32> {
        self.buf.lock().map(|b| b.pcm.clone()).unwrap_or_default()
    }

    /// Snapshot only the trailing <= 10s of captured PCM (plus total elapsed duration),
    /// avoiding 16 MB/tick cloning during 90s live sessions.
    pub fn snapshot_tail_10s(&self) -> (Vec<f32>, f64) {
        let Ok(b) = self.buf.lock() else {
            return (Vec::new(), 0.0);
        };
        let total_len = b.pcm.len();
        let elapsed_s = total_len as f64 / LIVE_SR as f64;
        let start = total_len.saturating_sub(LIVE_TAIL_SAMPLES);
        (b.pcm[start..].to_vec(), elapsed_s)
    }

    fn push_block(&self, mono: &[f32], in_sr: u32) {
        if mono.is_empty() || !self.active.load(Ordering::Relaxed) {
            return;
        }
        // Lock-free block RMS & peak metering
        let mut e = 0.0f64;
        let mut pk = 0.0f64;
        for &s in mono {
            let v = if s.is_finite() { s as f64 } else { 0.0 };
            e += v * v;
            let a = v.abs();
            if a > pk {
                pk = a;
            }
        }
        let rms = (e / mono.len() as f64).sqrt();
        let prev_rms = f64::from_bits(self.smooth_rms_bits.load(Ordering::Relaxed));
        let alpha = if rms > prev_rms { 0.45 } else { 0.18 };
        let next_rms = prev_rms + alpha * (rms - prev_rms);
        self.smooth_rms_bits
            .store(next_rms.to_bits(), Ordering::Relaxed);
        let prev_pk = f64::from_bits(self.peak_lvl_bits.load(Ordering::Relaxed));
        let next_pk = (prev_pk * 0.94).max(pk);
        self.peak_lvl_bits
            .store(next_pk.to_bits(), Ordering::Relaxed);

        // Continuous fractional-phase linear resampler to 44.1 kHz (zero drift & zero block-boundary clicks)
        if let Ok(mut b) = self.buf.lock() {
            if b.pcm.len() >= LIVE_MAX_SAMPLES {
                return;
            }
            if in_sr == LIVE_SR || in_sr == 0 {
                let rem = LIVE_MAX_SAMPLES - b.pcm.len();
                let take = mono.len().min(rem);
                b.pcm.extend_from_slice(&mono[..take]);
                if take > 0 {
                    b.prev_sample = mono[take - 1];
                    b.has_prev = true;
                }
            } else {
                let step = in_sr as f64 / LIVE_SR as f64;
                let n_in = mono.len();
                let mut pos = b.phase;
                let prev = if b.has_prev { b.prev_sample } else { mono[0] };
                while pos < n_in as f64 && b.pcm.len() < LIVE_MAX_SAMPLES {
                    let s = if pos < 0.0 {
                        let frac = (pos + 1.0) as f32;
                        prev + (mono[0] - prev) * frac
                    } else {
                        let idx = pos as usize;
                        let frac = (pos - idx as f64) as f32;
                        let s0 = mono[idx];
                        let s1 = if idx + 1 < n_in {
                            mono[idx + 1]
                        } else {
                            // Need next block's sample for interpolation; break and carry negative phase
                            break;
                        };
                        s0 + (s1 - s0) * frac
                    };
                    b.pcm.push(if s.is_finite() { s } else { 0.0 });
                    pos += step;
                }
                b.phase = pos - (n_in as f64);
                b.prev_sample = mono[n_in - 1];
                b.has_prev = true;
            }
        }
    }
}

const PLAY_STATE_PLAYING: u64 = u64::MAX;
const PLAY_STATE_EOF: u64 = u64::MAX - 1;
const PLAY_STATE_STOPPED: u64 = u64::MAX - 2;

pub struct PlaybackShared {
    pub pcm_raw: Arc<Vec<i16>>,
    pub pcm_boost: Arc<Vec<i16>>,
    pub sr: u32,
    pub use_boost: AtomicBool,
    /// Written exclusively by audio callback; read by UI thread for playhead position.
    pub sample_pos: AtomicUsize,
    /// Single linearizable playback/seek state:
    /// - `PLAY_STATE_PLAYING` (`u64::MAX`): actively playing
    /// - `PLAY_STATE_EOF` (`u64::MAX - 1`): reached natural EOF
    /// - `PLAY_STATE_STOPPED` (`u64::MAX - 2`): explicitly stopped by `stop_playback()`
    /// - any value `< PLAY_STATE_STOPPED`: pending seek sample index (and implies playing)
    pub play_state: AtomicU64,
}

pub struct AudioEngine {
    capture_stream: Option<Stream>,
    pub capture: Arc<LiveCaptureShared>,
    play_stream: Option<Stream>,
    pub playback: Option<Arc<PlaybackShared>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            capture_stream: None,
            capture: Arc::new(LiveCaptureShared::new()),
            play_stream: None,
            playback: None,
        }
    }

    pub fn start_capture(&mut self, device_name: Option<&str>) -> Result<(), String> {
        self.stop_capture();
        self.capture.reset();

        let device = pick_input_device(device_name)
            .ok_or_else(|| "No microphone input device detected.".to_string())?;
        let def_cfg = device
            .default_input_config()
            .map_err(|e| format!("Microphone config error: {e}"))?;
        let channels = def_cfg.channels().max(1) as usize;
        let in_sr = def_cfg.sample_rate().0;
        let fmt = def_cfg.sample_format();
        let config: StreamConfig = def_cfg.into();

        self.capture.active.store(true, Ordering::Release);
        let shared = Arc::clone(&self.capture);
        let err_fn = |err| {
            eprintln!("Audio input stream error: {err}");
        };

        // Pre-allocate reusable scratch buffer inside callback (zero per-callback allocations)
        let mut mono_scratch: Vec<f32> = Vec::with_capacity(4096);

        let stream = match fmt {
            SampleFormat::F32 => device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f32 = ch.iter().copied().sum();
                        mono_scratch.push(sum / channels as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::F64 => device.build_input_stream(
                &config,
                move |data: &[f64], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f64 = ch.iter().copied().sum();
                        mono_scratch.push((sum / channels as f64) as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::I32 => device.build_input_stream(
                &config,
                move |data: &[i32], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f64 = ch.iter().map(|&v| v as f64 / 2_147_483_648.0).sum();
                        mono_scratch.push((sum / channels as f64) as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f32 = ch.iter().map(|&v| v as f32 / 32768.0).sum();
                        mono_scratch.push(sum / channels as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f32 = ch
                            .iter()
                            .map(|&v| (v as f32 - 32768.0) / 32768.0)
                            .sum();
                        mono_scratch.push(sum / channels as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::I8 => device.build_input_stream(
                &config,
                move |data: &[i8], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f32 = ch.iter().map(|&v| v as f32 / 128.0).sum();
                        mono_scratch.push(sum / channels as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::U8 => device.build_input_stream(
                &config,
                move |data: &[u8], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f32 = ch.iter().map(|&v| (v as f32 - 128.0) / 128.0).sum();
                        mono_scratch.push(sum / channels as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            _ => {
                self.capture.active.store(false, Ordering::Release);
                return Err("Unsupported microphone sample format.".to_string());
            }
        }
        .map_err(|e| {
            self.capture.active.store(false, Ordering::Release);
            format!("Could not open microphone stream: {e}")
        })?;

        stream.play().map_err(|e| {
            self.capture.active.store(false, Ordering::Release);
            format!("Could not start microphone capture: {e}")
        })?;
        self.capture_stream = Some(stream);
        Ok(())
    }

    pub fn stop_capture(&mut self) {
        self.capture.active.store(false, Ordering::Release);
        self.capture_stream = None;
    }

    pub fn is_capturing(&self) -> bool {
        self.capture.active.load(Ordering::Acquire) && self.capture_stream.is_some()
    }

    pub fn start_playback(
        &mut self,
        device_name: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        src_sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<(), String> {
        self.stop_playback();
        if pcm_raw.is_empty() || src_sr == 0 {
            return Err("No audio loaded for playback.".to_string());
        }

        let device = pick_output_device(device_name)
            .ok_or_else(|| "No audio output device detected.".to_string())?;
        let def_cfg = device
            .default_output_config()
            .map_err(|e| format!("Output config error: {e}"))?;
        let channels = def_cfg.channels().max(1) as usize;
        let out_sr = def_cfg.sample_rate().0.max(8000);
        let fmt = def_cfg.sample_format();
        let config: StreamConfig = def_cfg.into();

        let start_idx = ((start_sec.max(0.0) * src_sr as f64).round() as usize)
            .min(pcm_raw.len().saturating_sub(1));

        let pb = Arc::new(PlaybackShared {
            pcm_raw,
            pcm_boost,
            sr: src_sr,
            use_boost: AtomicBool::new(use_boost),
            sample_pos: AtomicUsize::new(start_idx),
            play_state: AtomicU64::new(PLAY_STATE_PLAYING),
        });
        let shared = Arc::clone(&pb);
        let step = src_sr as f64 / out_sr as f64;
        let mut frac_pos = start_idx as f64;
        let err_fn = |err| {
            eprintln!("Audio output stream error: {err}");
        };

        let next_sample = move |shared: &PlaybackShared, frac_pos: &mut f64| -> f32 {
            let st = shared.play_state.load(Ordering::Acquire);
            if st == PLAY_STATE_STOPPED || st == PLAY_STATE_EOF {
                return 0.0;
            }
            if st < PLAY_STATE_STOPPED {
                // Publish sample_pos BEFORE clearing the pending seek so UI never observes a stale pre-seek position
                let req = st as usize;
                *frac_pos = req as f64;
                shared.sample_pos.store(req, Ordering::Release);
                let _ = shared.play_state.compare_exchange(
                    st,
                    PLAY_STATE_PLAYING,
                    Ordering::SeqCst,
                    Ordering::Acquire,
                );
            }
            let buf = if shared.use_boost.load(Ordering::Relaxed) {
                &shared.pcm_boost
            } else {
                &shared.pcm_raw
            };
            let mut idx = *frac_pos as usize;
            if idx >= buf.len() {
                shared.sample_pos.store(buf.len(), Ordering::Release);
                // Atomically transition PLAYING -> EOF; fails if a seek or stop arrived concurrently
                match shared.play_state.compare_exchange(
                    PLAY_STATE_PLAYING,
                    PLAY_STATE_EOF,
                    Ordering::SeqCst,
                    Ordering::Acquire,
                ) {
                    Ok(_) => return 0.0,
                    Err(cur) if cur < PLAY_STATE_STOPPED && (cur as usize) < buf.len() => {
                        let req = cur as usize;
                        *frac_pos = req as f64;
                        shared.sample_pos.store(req, Ordering::Release);
                        let _ = shared.play_state.compare_exchange(
                            cur,
                            PLAY_STATE_PLAYING,
                            Ordering::SeqCst,
                            Ordering::Acquire,
                        );
                        idx = req;
                    }
                    Err(_) => return 0.0,
                }
            }
            let f = (*frac_pos - idx as f64) as f32;
            let s0 = buf[idx] as f32 / 32768.0;
            let s1 = buf[(idx + 1).min(buf.len() - 1)] as f32 / 32768.0;
            *frac_pos += step;
            shared
                .sample_pos
                .store((*frac_pos as usize).min(buf.len()), Ordering::Release);
            s0 + (s1 - s0) * f
        };

        let stream = match fmt {
            SampleFormat::F32 => device.build_output_stream(
                &config,
                move |data: &mut [f32], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = next_sample(&shared, &mut frac_pos);
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::F64 => device.build_output_stream(
                &config,
                move |data: &mut [f64], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = next_sample(&shared, &mut frac_pos) as f64;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::I32 => device.build_output_stream(
                &config,
                move |data: &mut [i32], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = (next_sample(&shared, &mut frac_pos) as f64 * 2_147_483_647.0)
                            .clamp(i32::MIN as f64, i32::MAX as f64)
                            as i32;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => device.build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = (next_sample(&shared, &mut frac_pos) * 32767.0)
                            .clamp(-32768.0, 32767.0) as i16;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => device.build_output_stream(
                &config,
                move |data: &mut [u16], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = ((next_sample(&shared, &mut frac_pos) * 0.5 + 0.5) * 65535.0)
                            .clamp(0.0, 65535.0) as u16;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::I8 => device.build_output_stream(
                &config,
                move |data: &mut [i8], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = (next_sample(&shared, &mut frac_pos) * 127.0)
                            .clamp(-128.0, 127.0) as i8;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::U8 => device.build_output_stream(
                &config,
                move |data: &mut [u8], _| {
                    for frame in data.chunks_exact_mut(channels) {
                        let s = ((next_sample(&shared, &mut frac_pos) * 0.5 + 0.5) * 255.0)
                            .clamp(0.0, 255.0) as u8;
                        for ch in frame.iter_mut() {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            ),
            _ => return Err("Unsupported audio output sample format.".to_string()),
        }
        .map_err(|e| format!("Could not open audio output stream: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("Could not start playback: {e}"))?;
        self.play_stream = Some(stream);
        self.playback = Some(pb);
        Ok(())
    }

    pub fn stop_playback(&mut self) {
        if let Some(ref pb) = self.playback {
            pb.play_state.store(PLAY_STATE_STOPPED, Ordering::SeqCst);
        }
        self.play_stream = None;
        self.playback = None;
    }

    pub fn set_boost_live(&self, use_boost: bool) {
        if let Some(ref pb) = self.playback {
            pb.use_boost.store(use_boost, Ordering::Relaxed);
        }
    }

    /// Atomically requests a seek into an active (or just-EOF) stream; returns `false` only if explicitly stopped.
    pub fn seek_playback_sec(&self, sec: f64) -> bool {
        let Some(ref pb) = self.playback else {
            return false;
        };
        let idx = ((sec.max(0.0) * pb.sr as f64).round() as usize)
            .min(pb.pcm_raw.len().saturating_sub(1)) as u64;
        if idx >= PLAY_STATE_STOPPED {
            return false;
        }
        let mut cur = pb.play_state.load(Ordering::Acquire);
        loop {
            if cur == PLAY_STATE_STOPPED {
                return false;
            }
            match pb.play_state.compare_exchange_weak(
                cur,
                idx,
                Ordering::SeqCst,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(next) => cur = next,
            }
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playback
            .as_ref()
            .map(|p| {
                let s = p.play_state.load(Ordering::Acquire);
                s != PLAY_STATE_EOF && s != PLAY_STATE_STOPPED
            })
            .unwrap_or(false)
    }

    pub fn playback_pos_sec(&self) -> Option<f64> {
        let pb = self.playback.as_ref()?;
        if pb.sr == 0 {
            return None;
        }
        let st = pb.play_state.load(Ordering::Acquire);
        let idx = if st < PLAY_STATE_STOPPED {
            st as usize
        } else {
            pb.sample_pos.load(Ordering::Acquire)
        };
        Some(idx as f64 / pb.sr as f64)
    }
}
