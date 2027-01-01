//! Platform-agnostic wait-free SPSC live capture ring (continuous fractional-phase 44.1 kHz
//! resampler + RMS/peak ballistics), block-level `AtomicU64` CAS playback state machine,
//! and the `AudioEngineBackend` trait + `MockAudioEngine` for deterministic host testing.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub const LIVE_SR: u32 = 44100;
pub const LIVE_MAX_SAMPLES: usize = 44100 * 90;
const LIVE_TAIL_SAMPLES: usize = 44100 * 10;

/// Power-of-two wait-free SPSC staging ring capacity (~2.97 s at 44.1 kHz = 512 KB).
/// Real-time audio callbacks write exclusively into this atomic ring without ever touching a Mutex.
const SPSC_CAP: usize = 1 << 17;
const SPSC_MASK: usize = SPSC_CAP - 1;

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

/// Shared audio capture/playback backend contract implemented by `audio_linux::AudioEngine`,
/// `audio_cpal::AudioEngine`, and `MockAudioEngine`.
pub trait AudioEngineBackend {
    fn capture_shared(&self) -> Arc<LiveCaptureShared>;
    fn start_capture(&mut self, device_id: Option<&str>) -> Result<(), String>;
    fn stop_capture(&mut self);
    fn is_capturing(&self) -> bool;
    fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        src_sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<(), String>;
    fn stop_playback(&mut self);
    fn set_boost_live(&self, use_boost: bool);
    fn seek_playback_sec(&self, sec: f64) -> bool;
    fn is_playing(&self) -> bool;
    fn playback_pos_sec(&self) -> Option<f64>;
}

/// Lock-free producer-to-consumer live capture ring backed by a 90s consumer history buffer.
/// `push_block` is strictly wait-free (zero Mutex locks, zero heap allocations, zero `unsafe`).
pub struct LiveCaptureShared {
    /// Wait-free SPSC ring storing resampled 44.1 kHz `f32::to_bits()` samples.
    spsc_buf: Box<[AtomicU32]>,
    spsc_write: AtomicUsize,
    spsc_read: AtomicUsize,
    /// Producer-only resampler state (reset while capture is stopped).
    resampler_phase_bits: AtomicU64,
    prev_sample_bits: AtomicU32,
    has_prev: AtomicBool,
    dropped_samples: AtomicUsize,
    /// Consumer-only 90s PCM history drained from the SPSC ring on UI/export reads.
    pcm_history: Mutex<Vec<f32>>,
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
        let mut slots = Vec::with_capacity(SPSC_CAP);
        slots.resize_with(SPSC_CAP, || AtomicU32::new(0));
        Self {
            spsc_buf: slots.into_boxed_slice(),
            spsc_write: AtomicUsize::new(0),
            spsc_read: AtomicUsize::new(0),
            resampler_phase_bits: AtomicU64::new(0.0f64.to_bits()),
            prev_sample_bits: AtomicU32::new(0.0f32.to_bits()),
            has_prev: AtomicBool::new(false),
            dropped_samples: AtomicUsize::new(0),
            pcm_history: Mutex::new(Vec::with_capacity(44100 * 16)),
            smooth_rms_bits: AtomicU64::new(0.0f64.to_bits()),
            peak_lvl_bits: AtomicU64::new(0.0f64.to_bits()),
            active: AtomicBool::new(false),
        }
    }

    /// Drain any pending samples from the wait-free SPSC staging ring into `pcm`.
    ///
    /// Live capture is intentionally hard-capped at `LIVE_MAX_SAMPLES` (90 s, matching
    /// `VGA_MAX_ANALYZE_SECONDS` and the 90 s auto-stop in `StudioController`). Once full,
    /// advancing `spsc_read` by `avail` discards samples past 90 s so the wait-free producer
    /// ring never stalls while `snapshot_tail_10s()` reports `90.0 s` and triggers auto-stop.
    fn drain_into_locked(&self, pcm: &mut Vec<f32>) {
        let mut r = self.spsc_read.load(Ordering::Relaxed);
        let w = self.spsc_write.load(Ordering::Acquire);
        let avail = w.wrapping_sub(r);
        if avail == 0 {
            return;
        }
        let rem_cap = LIVE_MAX_SAMPLES.saturating_sub(pcm.len());
        let copy_n = avail.min(rem_cap);
        pcm.reserve(copy_n);
        for i in 0..copy_n {
            let bits = self.spsc_buf[r.wrapping_add(i) & SPSC_MASK].load(Ordering::Relaxed);
            let s = f32::from_bits(bits);
            pcm.push(if s.is_finite() { s } else { 0.0 });
        }
        r = r.wrapping_add(avail);
        self.spsc_read.store(r, Ordering::Release);
    }

    pub fn reset(&self) {
        if let Ok(mut pcm) = self.pcm_history.lock() {
            let w = self.spsc_write.load(Ordering::Acquire);
            self.spsc_read.store(w, Ordering::Release);
            pcm.clear();
        }
        self.resampler_phase_bits
            .store(0.0f64.to_bits(), Ordering::Relaxed);
        self.prev_sample_bits
            .store(0.0f32.to_bits(), Ordering::Relaxed);
        self.has_prev.store(false, Ordering::Relaxed);
        self.dropped_samples.store(0, Ordering::Relaxed);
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

    pub fn dropped_samples(&self) -> usize {
        self.dropped_samples.load(Ordering::Relaxed)
    }

    pub fn len(&self) -> usize {
        let Ok(mut pcm) = self.pcm_history.lock() else {
            return 0;
        };
        self.drain_into_locked(&mut pcm);
        pcm.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clone_all_pcm(&self) -> Vec<f32> {
        let Ok(mut pcm) = self.pcm_history.lock() else {
            return Vec::new();
        };
        self.drain_into_locked(&mut pcm);
        pcm.clone()
    }

    /// Snapshot only the trailing <= 10s of captured PCM (plus total elapsed duration),
    /// draining the wait-free SPSC staging ring first and avoiding 16 MB/tick full clones.
    pub fn snapshot_tail_10s(&self) -> (Vec<f32>, f64) {
        let Ok(mut pcm) = self.pcm_history.lock() else {
            return (Vec::new(), 0.0);
        };
        self.drain_into_locked(&mut pcm);
        let total_len = pcm.len();
        let elapsed_s = total_len as f64 / LIVE_SR as f64;
        let start = total_len.saturating_sub(LIVE_TAIL_SAMPLES);
        (pcm[start..].to_vec(), elapsed_s)
    }

    /// Push a block of mono `f32` samples at `in_sr` Hz from a real-time audio callback thread.
    /// Wait-free (zero Mutex locks, zero allocations): computes RMS/peak ballistics and
    /// continuous fractional-phase linear resampling to 44.1 kHz directly into the SPSC ring.
    pub fn push_block(&self, mono: &[f32], in_sr: u32) {
        if mono.is_empty() || !self.active.load(Ordering::Acquire) {
            return;
        }
        let mut e = 0.0f64;
        let mut pk = 0.0f64;
        for &s in mono {
            let v = if s.is_finite() {
                (s as f64).clamp(-1e6, 1e6)
            } else {
                0.0
            };
            e += v * v;
            let a = v.abs();
            if a > pk {
                pk = a;
            }
        }
        let rms = (e / mono.len() as f64).sqrt();
        let prev_rms_raw = f64::from_bits(self.smooth_rms_bits.load(Ordering::Relaxed));
        let prev_rms = if prev_rms_raw.is_finite() {
            prev_rms_raw
        } else {
            0.0
        };
        let alpha = if rms > prev_rms { 0.45 } else { 0.18 };
        let next_rms = prev_rms + alpha * (rms - prev_rms);
        self.smooth_rms_bits.store(
            if next_rms.is_finite() { next_rms } else { 0.0 }.to_bits(),
            Ordering::Relaxed,
        );
        let prev_pk_raw = f64::from_bits(self.peak_lvl_bits.load(Ordering::Relaxed));
        let prev_pk = if prev_pk_raw.is_finite() {
            prev_pk_raw
        } else {
            0.0
        };
        let next_pk = (prev_pk * 0.94).max(pk);
        self.peak_lvl_bits.store(
            if next_pk.is_finite() { next_pk } else { 0.0 }.to_bits(),
            Ordering::Relaxed,
        );

        let mut w = self.spsc_write.load(Ordering::Relaxed);
        let r = self.spsc_read.load(Ordering::Acquire);
        let mut free = SPSC_CAP.saturating_sub(w.wrapping_sub(r));
        let mut dropped = 0usize;

        if in_sr == LIVE_SR || in_sr == 0 {
            let take = mono.len().min(free);
            dropped = mono.len() - take;
            for &v in &mono[..take] {
                let s = if v.is_finite() { v } else { 0.0 };
                self.spsc_buf[w & SPSC_MASK].store(s.to_bits(), Ordering::Relaxed);
                w = w.wrapping_add(1);
            }
            if let Some(&last) = mono.last() {
                let lv = if last.is_finite() { last } else { 0.0 };
                self.prev_sample_bits.store(lv.to_bits(), Ordering::Relaxed);
                self.has_prev.store(true, Ordering::Relaxed);
            }
        } else {
            let clamped_sr = in_sr.clamp(8000, 384_000);
            let step = clamped_sr as f64 / LIVE_SR as f64;
            let n_in = mono.len();
            let mut pos = f64::from_bits(self.resampler_phase_bits.load(Ordering::Relaxed));
            let prev = if self.has_prev.load(Ordering::Relaxed) {
                f32::from_bits(self.prev_sample_bits.load(Ordering::Relaxed))
            } else if mono[0].is_finite() {
                mono[0]
            } else {
                0.0
            };
            while pos < n_in as f64 {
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
                if free > 0 {
                    let sv = if s.is_finite() { s } else { 0.0 };
                    self.spsc_buf[w & SPSC_MASK].store(sv.to_bits(), Ordering::Relaxed);
                    w = w.wrapping_add(1);
                    free -= 1;
                } else {
                    dropped += 1;
                }
                pos += step;
            }
            self.resampler_phase_bits
                .store((pos - n_in as f64).to_bits(), Ordering::Relaxed);
            let last = if mono[n_in - 1].is_finite() {
                mono[n_in - 1]
            } else {
                0.0
            };
            self.prev_sample_bits
                .store(last.to_bits(), Ordering::Relaxed);
            self.has_prev.store(true, Ordering::Relaxed);
        }

        self.spsc_write.store(w, Ordering::Release);
        if dropped > 0 {
            self.dropped_samples.fetch_add(dropped, Ordering::Relaxed);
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
    eof_drain_init: AtomicU8,
    eof_drain_remaining: AtomicU8,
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
            eof_drain_init: AtomicU8::new(0),
            eof_drain_remaining: AtomicU8::new(0),
        }
    }

    /// Configure how many silent callback periods to keep `is_playing() == true` after EOF
    /// so callback-driven backends (WASAPI/CoreAudio) finish playing their final hardware buffer.
    pub fn set_eof_drain_blocks(&self, blocks: u8) {
        self.eof_drain_init.store(blocks, Ordering::Release);
        self.eof_drain_remaining.store(blocks, Ordering::Release);
    }

    pub fn stop(&self) {
        self.eof_drain_remaining.store(0, Ordering::Release);
        self.play_state.store(PLAY_STATE_STOPPED, Ordering::SeqCst);
    }

    pub fn set_boost_live(&self, use_boost: bool) {
        self.use_boost.store(use_boost, Ordering::Relaxed);
    }

    /// Atomically requests a seek into an active (or just-EOF) stream; returns `false` only if
    /// explicitly stopped.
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
        if s == PLAY_STATE_STOPPED {
            false
        } else if s == PLAY_STATE_EOF {
            self.eof_drain_remaining.load(Ordering::Acquire) > 0
        } else {
            true
        }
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

    /// Prepare a block render on the audio thread: checks `play_state`, applies any pending seek,
    /// and returns the active PCM slice if playback should proceed.
    fn begin_block(&self, frac_pos: &mut f64) -> Option<&[i16]> {
        let st = self.play_state.load(Ordering::Acquire);
        if st == PLAY_STATE_STOPPED || st == PLAY_STATE_EOF {
            return None;
        }
        if st < PLAY_STATE_STOPPED {
            let req = st as usize;
            *frac_pos = req as f64;
            self.sample_pos.store(req, Ordering::Release);
            if let Err(cur) = self.play_state.compare_exchange(
                st,
                PLAY_STATE_PLAYING,
                Ordering::SeqCst,
                Ordering::Acquire,
            ) {
                if cur == PLAY_STATE_STOPPED {
                    return None;
                }
            }
        }
        let buf = if self.use_boost.load(Ordering::Relaxed) && !self.pcm_boost.is_empty() {
            self.pcm_boost.as_slice()
        } else {
            self.pcm_raw.as_slice()
        };
        if buf.is_empty() {
            self.play_state.store(PLAY_STATE_EOF, Ordering::SeqCst);
            return None;
        }
        Some(buf)
    }

    /// Handle reaching the end of `buf`, preserving any racing seek request cleanly.
    /// Returns `Some(new_idx)` if a racing seek re-armed playback mid-block, or `None` on EOF.
    fn handle_eof(&self, buf_len: usize, frac_pos: &mut f64) -> Option<usize> {
        self.sample_pos.store(buf_len, Ordering::Release);
        // Arm drain blocks on the audio thread immediately before transitioning to PLAY_STATE_EOF
        // so the audio thread is the sole writer of `eof_drain_remaining` during playback/EOF.
        self.eof_drain_remaining
            .store(self.eof_drain_init.load(Ordering::Acquire), Ordering::Release);
        match self.play_state.compare_exchange(
            PLAY_STATE_PLAYING,
            PLAY_STATE_EOF,
            Ordering::SeqCst,
            Ordering::Acquire,
        ) {
            Ok(_) => None,
            Err(cur) if cur < PLAY_STATE_STOPPED && (cur as usize) < buf_len => {
                let req = cur as usize;
                *frac_pos = req as f64;
                self.sample_pos.store(req, Ordering::Release);
                let _ = self.play_state.compare_exchange(
                    cur,
                    PLAY_STATE_PLAYING,
                    Ordering::SeqCst,
                    Ordering::Acquire,
                );
                Some(req)
            }
            Err(_) => None,
        }
    }

    /// Fill an interleaved multi-channel output buffer with ONE atomic `sample_pos` update per
    /// block instead of one per sample.
    pub fn fill_interleaved_map<T: Copy, F: Fn(f32) -> T>(
        &self,
        out: &mut [T],
        channels: usize,
        frac_pos: &mut f64,
        step: f64,
        silence: T,
        map: F,
    ) {
        let ch = channels.max(1);
        let Some(buf) = self.begin_block(frac_pos) else {
            out.fill(silence);
            if self.is_eof() {
                let mut rem = self.eof_drain_remaining.load(Ordering::Acquire);
                while rem > 0 {
                    match self.eof_drain_remaining.compare_exchange_weak(
                        rem,
                        rem - 1,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    ) {
                        Ok(_) => break,
                        Err(next) => rem = next,
                    }
                }
            }
            return;
        };
        let n = buf.len();
        let last = n - 1;
        let mut fp = *frac_pos;
        let mut eof_hit = false;

        for frame in out.chunks_exact_mut(ch) {
            if eof_hit {
                frame.fill(silence);
                continue;
            }
            let mut idx = fp as usize;
            if idx >= n {
                if let Some(seek_idx) = self.handle_eof(n, &mut fp) {
                    idx = seek_idx;
                } else {
                    eof_hit = true;
                    frame.fill(silence);
                    continue;
                }
            }
            let f = (fp - idx as f64) as f32;
            let s0 = buf[idx] as f32 / 32768.0;
            let s1 = buf[(idx + 1).min(last)] as f32 / 32768.0;
            let v = map(s0 + (s1 - s0) * f);
            frame.fill(v);
            fp += step;
        }

        *frac_pos = fp;
        if !eof_hit {
            self.sample_pos
                .store((fp as usize).min(n), Ordering::Release);
        }
    }

    /// Fill a mono `f32` playback block (single atomic `sample_pos` update per block).
    pub fn fill_f32_block(&self, out: &mut [f32], frac_pos: &mut f64, step: f64) {
        self.fill_interleaved_map(out, 1, frac_pos, step, 0.0f32, |s| s);
    }

    /// Fill a mono `i16` playback block (single atomic `sample_pos` update per block).
    pub fn fill_i16_block(&self, out: &mut [i16], frac_pos: &mut f64, step: f64) {
        self.fill_interleaved_map(out, 1, frac_pos, step, 0i16, |s| {
            (s * 32767.0).clamp(-32768.0, 32767.0) as i16
        });
    }

    /// Pull a single interpolated playback sample (thin wrapper over `fill_f32_block`).
    pub fn next_sample(&self, frac_pos: &mut f64, step: f64) -> f32 {
        let mut one = [0.0f32; 1];
        self.fill_f32_block(&mut one, frac_pos, step);
        one[0]
    }
}

/// Deterministic in-memory `AudioEngineBackend` for headless controller & unit tests.
pub struct MockAudioEngine {
    pub capture: Arc<LiveCaptureShared>,
    pub playback: Option<Arc<PlaybackShared>>,
    pub last_capture_device: Option<String>,
    pub last_playback_device: Option<String>,
    pub fail_next_capture: Option<String>,
    pub fail_next_playback: Option<String>,
    pub capture_starts: usize,
    pub playback_starts: usize,
    pub playback_stops: usize,
}

impl Default for MockAudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl MockAudioEngine {
    pub fn new() -> Self {
        Self {
            capture: Arc::new(LiveCaptureShared::new()),
            playback: None,
            last_capture_device: None,
            last_playback_device: None,
            fail_next_capture: None,
            fail_next_playback: None,
            capture_starts: 0,
            playback_starts: 0,
            playback_stops: 0,
        }
    }
}

impl AudioEngineBackend for MockAudioEngine {
    fn capture_shared(&self) -> Arc<LiveCaptureShared> {
        Arc::clone(&self.capture)
    }

    fn start_capture(&mut self, device_id: Option<&str>) -> Result<(), String> {
        self.stop_capture();
        if let Some(err) = self.fail_next_capture.take() {
            return Err(err);
        }
        self.capture.reset();
        self.capture.active.store(true, Ordering::Release);
        self.last_capture_device = device_id.map(str::to_string);
        self.capture_starts += 1;
        Ok(())
    }

    fn stop_capture(&mut self) {
        self.capture.active.store(false, Ordering::Release);
    }

    fn is_capturing(&self) -> bool {
        self.capture.active.load(Ordering::Acquire)
    }

    fn start_playback(
        &mut self,
        device_id: Option<&str>,
        pcm_raw: Arc<Vec<i16>>,
        pcm_boost: Arc<Vec<i16>>,
        src_sr: u32,
        start_sec: f64,
        use_boost: bool,
    ) -> Result<(), String> {
        self.stop_playback();
        if let Some(err) = self.fail_next_playback.take() {
            return Err(err);
        }
        if pcm_raw.is_empty() || src_sr == 0 {
            return Err("No audio loaded for playback.".to_string());
        }
        let start_idx = ((start_sec.max(0.0) * src_sr as f64).round() as usize)
            .min(pcm_raw.len().saturating_sub(1));
        self.playback = Some(Arc::new(PlaybackShared::new(
            pcm_raw, pcm_boost, src_sr, start_idx, use_boost,
        )));
        self.last_playback_device = device_id.map(str::to_string);
        self.playback_starts += 1;
        Ok(())
    }

    fn stop_playback(&mut self) {
        if let Some(ref pb) = self.playback {
            pb.stop();
            self.playback_stops += 1;
        }
        self.playback = None;
    }

    fn set_boost_live(&self, use_boost: bool) {
        if let Some(ref pb) = self.playback {
            pb.set_boost_live(use_boost);
        }
    }

    fn seek_playback_sec(&self, sec: f64) -> bool {
        self.playback.as_ref().is_some_and(|p| p.seek_sec(sec))
    }

    fn is_playing(&self) -> bool {
        self.playback.as_ref().is_some_and(|p| p.is_playing())
    }

    fn playback_pos_sec(&self) -> Option<f64> {
        self.playback.as_ref()?.pos_sec()
    }
}
