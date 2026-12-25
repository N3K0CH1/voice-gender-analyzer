//! Windows (WASAPI) and macOS (CoreAudio) Audio I/O Engine built on `cpal 0.15`,
//! driving the shared lock-free `LiveCaptureShared` & `PlaybackShared` cores.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};

use crate::audio_core::{AudioDeviceList, AudioEngineBackend, LiveCaptureShared, PlaybackShared};

pub fn enumerate_devices(sys_default_label: &str) -> AudioDeviceList {
    let host = cpal::default_host();
    let mut list = AudioDeviceList::default_only(sys_default_label);

    if let Ok(devs) = host.input_devices() {
        for d in devs.take(15) {
            if let Ok(name) = d.name() {
                if !name.is_empty() && !list.input_names.contains(&name) {
                    list.input_names.push(name.clone());
                    list.input_ids.push(name);
                }
            }
        }
    }
    if let Ok(devs) = host.output_devices() {
        for d in devs.take(15) {
            if let Ok(name) = d.name() {
                if !name.is_empty() && !list.output_names.contains(&name) {
                    list.output_names.push(name.clone());
                    list.output_ids.push(name);
                }
            }
        }
    }
    list
}

pub fn default_device_list(sys_default_label: &str) -> AudioDeviceList {
    AudioDeviceList::default_only(sys_default_label)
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

pub struct AudioEngine {
    capture_stream: Option<Stream>,
    capture_stop: Arc<AtomicBool>,
    pub capture: Arc<LiveCaptureShared>,
    play_stream: Option<Stream>,
    pub playback: Option<Arc<PlaybackShared>>,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.stop_capture();
        self.stop_playback();
    }
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            capture_stream: None,
            capture_stop: Arc::new(AtomicBool::new(true)),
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
        let in_sr = def_cfg.sample_rate().0.clamp(8000, 384_000);
        let fmt = def_cfg.sample_format();
        let config: StreamConfig = def_cfg.into();

        let stop_flag = Arc::new(AtomicBool::new(false));
        self.capture_stop = Arc::clone(&stop_flag);
        self.capture.active.store(true, Ordering::Release);
        let shared = Arc::clone(&self.capture);
        let shared_err = Arc::clone(&self.capture);
        let err_fn = move |err| {
            eprintln!("Audio input stream error: {err}");
            if !stop_flag.load(Ordering::Acquire) {
                shared_err.active.store(false, Ordering::Release);
            }
        };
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
            SampleFormat::U32 => device.build_input_stream(
                &config,
                move |data: &[u32], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f64 = ch
                            .iter()
                            .map(|&v| (v as f64 - 2_147_483_648.0) / 2_147_483_648.0)
                            .sum();
                        mono_scratch.push((sum / channels as f64) as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::I64 => device.build_input_stream(
                &config,
                move |data: &[i64], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f64 = ch.iter().map(|&v| v as f64 / 9_223_372_036_854_775_808.0).sum();
                        mono_scratch.push((sum / channels as f64) as f32);
                    }
                    shared.push_block(&mono_scratch, in_sr);
                },
                err_fn,
                None,
            ),
            SampleFormat::U64 => device.build_input_stream(
                &config,
                move |data: &[u64], _| {
                    mono_scratch.clear();
                    for ch in data.chunks_exact(channels) {
                        let sum: f64 = ch
                            .iter()
                            .map(|&v| {
                                (v as f64 - 9_223_372_036_854_775_808.0) / 9_223_372_036_854_775_808.0
                            })
                            .sum();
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
        self.capture_stop.store(true, Ordering::Release);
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

        let pb = Arc::new(PlaybackShared::new(
            pcm_raw, pcm_boost, src_sr, start_idx, use_boost,
        ));
        // Keep WASAPI/CoreAudio stream alive for 2 silent callback periods after EOF (~40 ms)
        // so the final hardware buffer finishes playing instead of getting cut off by `stop_playback`.
        pb.set_eof_drain_blocks(2);
        let shared = Arc::clone(&pb);
        let pb_err = Arc::clone(&pb);
        let step = src_sr as f64 / out_sr as f64;
        let mut frac_pos = start_idx as f64;
        let err_fn = move |err| {
            eprintln!("Audio output stream error: {err}");
            pb_err.stop();
        };

        let stream = match fmt {
            SampleFormat::F32 => device.build_output_stream(
                &config,
                move |data: &mut [f32], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0.0f32, |s| s);
                },
                err_fn,
                None,
            ),
            SampleFormat::F64 => device.build_output_stream(
                &config,
                move |data: &mut [f64], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0.0f64, |s| {
                        s as f64
                    });
                },
                err_fn,
                None,
            ),
            SampleFormat::I32 => device.build_output_stream(
                &config,
                move |data: &mut [i32], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0i32, |s| {
                        (s as f64 * 2_147_483_647.0).clamp(i32::MIN as f64, i32::MAX as f64) as i32
                    });
                },
                err_fn,
                None,
            ),
            SampleFormat::U32 => device.build_output_stream(
                &config,
                move |data: &mut [u32], _| {
                    shared.fill_interleaved_map(
                        data,
                        channels,
                        &mut frac_pos,
                        step,
                        2_147_483_648u32,
                        |s| {
                            ((s as f64 * 0.5 + 0.5) * u32::MAX as f64)
                                .clamp(0.0, u32::MAX as f64) as u32
                        },
                    );
                },
                err_fn,
                None,
            ),
            SampleFormat::I64 => device.build_output_stream(
                &config,
                move |data: &mut [i64], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0i64, |s| {
                        ((s.clamp(-1.0, 1.0) as f64) * 9_223_372_036_854_774_784.0) as i64
                    });
                },
                err_fn,
                None,
            ),
            SampleFormat::U64 => device.build_output_stream(
                &config,
                move |data: &mut [u64], _| {
                    shared.fill_interleaved_map(
                        data,
                        channels,
                        &mut frac_pos,
                        step,
                        1u64 << 63,
                        |s| {
                            (((s.clamp(-1.0, 1.0) as f64) * 0.5 + 0.5)
                                * 18_446_744_073_709_549_568.0) as u64
                        },
                    );
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => device.build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0i16, |s| {
                        (s * 32767.0).clamp(-32768.0, 32767.0) as i16
                    });
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => device.build_output_stream(
                &config,
                move |data: &mut [u16], _| {
                    shared.fill_interleaved_map(
                        data,
                        channels,
                        &mut frac_pos,
                        step,
                        32768u16,
                        |s| ((s * 0.5 + 0.5) * 65535.0).clamp(0.0, 65535.0) as u16,
                    );
                },
                err_fn,
                None,
            ),
            SampleFormat::I8 => device.build_output_stream(
                &config,
                move |data: &mut [i8], _| {
                    shared.fill_interleaved_map(data, channels, &mut frac_pos, step, 0i8, |s| {
                        (s * 127.0).clamp(-128.0, 127.0) as i8
                    });
                },
                err_fn,
                None,
            ),
            SampleFormat::U8 => device.build_output_stream(
                &config,
                move |data: &mut [u8], _| {
                    shared.fill_interleaved_map(
                        data,
                        channels,
                        &mut frac_pos,
                        step,
                        128u8,
                        |s| ((s * 0.5 + 0.5) * 255.0).clamp(0.0, 255.0) as u8,
                    );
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
            pb.stop();
        }
        self.play_stream = None;
        self.playback = None;
    }

    pub fn set_boost_live(&self, use_boost: bool) {
        if let Some(ref pb) = self.playback {
            pb.set_boost_live(use_boost);
        }
    }

    pub fn seek_playback_sec(&self, sec: f64) -> bool {
        self.playback
            .as_ref()
            .map(|p| p.seek_sec(sec))
            .unwrap_or(false)
    }

    pub fn is_playing(&self) -> bool {
        self.playback
            .as_ref()
            .map(|p| p.is_playing())
            .unwrap_or(false)
    }

    pub fn playback_pos_sec(&self) -> Option<f64> {
        self.playback.as_ref()?.pos_sec()
    }
}

impl AudioEngineBackend for AudioEngine {
    fn capture_shared(&self) -> Arc<LiveCaptureShared> {
        Arc::clone(&self.capture)
    }

    fn start_capture(&mut self, device_id: Option<&str>) -> Result<(), String> {
        AudioEngine::start_capture(self, device_id)
    }

    fn stop_capture(&mut self) {
        AudioEngine::stop_capture(self);
    }

    fn is_capturing(&self) -> bool {
        AudioEngine::is_capturing(self)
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
        AudioEngine::start_playback(
            self, device_id, pcm_raw, pcm_boost, src_sr, start_sec, use_boost,
        )
    }

    fn stop_playback(&mut self) {
        AudioEngine::stop_playback(self);
    }

    fn set_boost_live(&self, use_boost: bool) {
        AudioEngine::set_boost_live(self, use_boost);
    }

    fn seek_playback_sec(&self, sec: f64) -> bool {
        AudioEngine::seek_playback_sec(self, sec)
    }

    fn is_playing(&self) -> bool {
        AudioEngine::is_playing(self)
    }

    fn playback_pos_sec(&self) -> Option<f64> {
        AudioEngine::playback_pos_sec(self)
    }
}
