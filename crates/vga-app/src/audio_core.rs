//! Platform-agnostic lock-free live capture ring (continuous fractional-phase 44.1 kHz resampler +
//! RMS/peak ballistics) and linearizable `AtomicU64` CAS playback state machine.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub const LIVE_SR: u32 = 44100;
pub const LIVE_MAX_SAMPLES: usize = 44100 * 90;
const LIVE_TAIL_SAMPLES: usize = 44100 * 10;

pub const PLAY_STATE_PLAYING: u64 = u64::MAX;
pub const PLAY_STATE_EOF: u64 = u64::MAX - 1;
pub const PLAY_STATE_STOPPED: u64 = u64::MAX - 2;

#[derive(Clone, Debug)]
pub struct AudioDeviceList {
    /// Human-readable device names displayed in UI (`[0]` is always localized "System Default").
    pub input_names: Vec<String>,
    /// Backend-specific device identifiers (`[0]` is empty string for system default).
    pub input_ids: Vec<String>,
    pub output_names: Vec<String>,
    pub output_ids: Vec<String>,
}

impl AudioDeviceList {
    pub fn default_only(sys_default_label: &str) -> Self {
        Self {
            input_names: vec![sys_default_label.to_string()],
            input_ids: vec![String::new()],
            output_names: vec![sys_default_label.to_string()],
            output_ids: vec![String::new()],
        }
    }

    pub fn selected_input_id(&self, idx: usize) -> Option<&str> {
        if idx == 0 {
            return None;
        }
        self.input_ids
            .get(idx)
            .filter(|s| !s.is_empty())
            .map(|s| s.as_str())
    }

    pub fn selected_output_id(&self, idx: usize) -> Option<&str> {
        if idx == 0 {
            return None;
        }
        self.output_ids
            .get(idx)
            .filter(|s| !s.is_empty())
            .map(|s| s.as_str())
    }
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

impl Default for LiveCaptureShared {
    fn default() -> Self {
        Self::new()
    }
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

    pub fn is_empty(&self) -> bool {
        self.len() == 0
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

    /// Push a block of mono `f32` samples at `in_sr` Hz; performs lock-free RMS/peak ballistics
    /// and continuous fractional-phase linear resampling to 44.1 kHz (max 90s).
    pub fn push_block(&self, mono: &[f32], in_sr: u32) {
        if mono.is_empty() || !self.active.load(Ordering::Relaxed) {
            return;
        }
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

        if let Ok(mut b) = self.buf.lock() {
            if b.pcm.len() >= LIVE_MAX_SAMPLES {
                return;
            }
            if in_sr == LIVE_SR || in_sr == 0 {
                let rem = LIVE_MAX_SAMPLES - b.pcm.len();
                let take = mono.len().min(rem);
                b.pcm.extend(
                    mono[..take]
                        .iter()
                        .map(|&v| if v.is_finite() { v } else { 0.0 }),
                );
                if take > 0 {
                    b.prev_sample = if mono[take - 1].is_finite() {
                        mono[take - 1]
                    } else {
                        0.0
                    };
                    b.has_prev = true;
                }
            } else {
                let step = in_sr as f64 / LIVE_SR as f64;
                let n_in = mono.len();
                let mut pos = b.phase;
                let prev = if b.has_prev {
                    b.prev_sample
                } else if mono[0].is_finite() {
                    mono[0]
                } else {
                    0.0
                };
                while pos < n_in as f64 && b.pcm.len() < LIVE_MAX_SAMPLES {
                    let s = if pos < 0.0 {
                        let frac = (pos + 1.0) as f32;
                        let s0 = if mono[0].is_finite() { mono[0] } else { 0.0 };
                        prev + (s0 - prev) * frac
                    } else {
                        let idx = pos as usize;
                        let frac = (pos - idx as f64) as f32;
                        let s0 = if mono[idx].is_finite() { mono[idx] } else { 0.0 };
                        let s1 = if idx + 1 < n_in {
                            if mono[idx + 1].is_finite() {
                                mono[idx + 1]
                            } else {
                                0.0
                            }
                        } else {
                            break;
                        };
                        s0 + (s1 - s0) * frac
                    };
                    b.pcm.push(if s.is_finite() { s } else { 0.0 });
                    pos += step;
                }
                b.phase = pos - (n_in as f64);
                b.prev_sample = if mono[n_in - 1].is_finite() {
                    mono[n_in - 1]
                } else {
                    0.0
                };
                b.has_prev = true;
            }
        }
    }
}

pub struct PlaybackShared {
    pub pcm_raw: Arc<Vec<i16>>,
    pub pcm_boost: Arc<Vec<i16>>,
    pub sr: u32,
    pub use_boost: AtomicBool,
    pub sample_pos: AtomicUsize,
    pub play_state: AtomicU64,
}

impl PlaybackShared {
    pub fn new(
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        sr: u32,
        start_idx: usize,
        use_boost: bool,
    ) -> Self {
        let clamped = start_idx.min(pcm_raw.len().saturating_sub(1));
        Self {
            pcm_raw,
            pcm_boost,
            sr,
            use_boost: AtomicBool::new(use_boost),
            sample_pos: AtomicUsize::new(clamped),
            play_state: AtomicU64::new(PLAY_STATE_PLAYING),
        }
    }

    pub fn stop(&self) {
        self.play_state.store(PLAY_STATE_STOPPED, Ordering::SeqCst);
    }

    pub fn set_boost_live(&self, use_boost: bool) {
        self.use_boost.store(use_boost, Ordering::Relaxed);
    }

    /// Atomically requests a seek into an active (or just-EOF) stream; returns `false` only if explicitly stopped.
    pub fn seek_sec(&self, sec: f64) -> bool {
        if self.pcm_raw.is_empty() || self.sr == 0 {
            return false;
        }
        let idx = ((sec.max(0.0) * self.sr as f64).round() as usize)
            .min(self.pcm_raw.len().saturating_sub(1)) as u64;
        if idx >= PLAY_STATE_STOPPED {
            return false;
        }
        let mut cur = self.play_state.load(Ordering::Acquire);
        loop {
            if cur == PLAY_STATE_STOPPED {
                return false;
            }
            match self.play_state.compare_exchange_weak(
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
        let s = self.play_state.load(Ordering::Acquire);
        s != PLAY_STATE_EOF && s != PLAY_STATE_STOPPED
    }

    pub fn is_stopped(&self) -> bool {
        self.play_state.load(Ordering::Acquire) == PLAY_STATE_STOPPED
    }

    pub fn is_eof(&self) -> bool {
        self.play_state.load(Ordering::Acquire) == PLAY_STATE_EOF
    }

    pub fn pos_sec(&self) -> Option<f64> {
        if self.sr == 0 {
            return None;
        }
        let st = self.play_state.load(Ordering::Acquire);
        let idx = if st < PLAY_STATE_STOPPED {
            st as usize
        } else {
            self.sample_pos.load(Ordering::Acquire)
        };
        Some(idx as f64 / self.sr as f64)
    }

    /// Pull the next interpolated playback sample on the audio thread.
    pub fn next_sample(&self, frac_pos: &mut f64, step: f64) -> f32 {
        let st = self.play_state.load(Ordering::Acquire);
        if st == PLAY_STATE_STOPPED || st == PLAY_STATE_EOF {
            return 0.0;
        }
        if st < PLAY_STATE_STOPPED {
            let req = st as usize;
            *frac_pos = req as f64;
            self.sample_pos.store(req, Ordering::Release);
            let _ = self.play_state.compare_exchange(
                st,
                PLAY_STATE_PLAYING,
                Ordering::SeqCst,
                Ordering::Acquire,
            );
        }
        let buf = if self.use_boost.load(Ordering::Relaxed) {
            &self.pcm_boost
        } else {
            &self.pcm_raw
        };
        let mut idx = *frac_pos as usize;
        if idx >= buf.len() {
            self.sample_pos.store(buf.len(), Ordering::Release);
            match self.play_state.compare_exchange(
                PLAY_STATE_PLAYING,
                PLAY_STATE_EOF,
                Ordering::SeqCst,
                Ordering::Acquire,
            ) {
                Ok(_) => return 0.0,
                Err(cur) if cur < PLAY_STATE_STOPPED && (cur as usize) < buf.len() => {
                    let req = cur as usize;
                    *frac_pos = req as f64;
                    self.sample_pos.store(req, Ordering::Release);
                    let _ = self.play_state.compare_exchange(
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
        self.sample_pos
            .store((*frac_pos as usize).min(buf.len()), Ordering::Release);
        s0 + (s1 - s0) * f
    }
}
