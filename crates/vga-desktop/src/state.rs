//! Central Desktop Application State, 5-Take Session Ring, Async Analysis Worker,
//! Chart Hover/Render Synchronization, and Slint Property Updater.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use vga_charts::{
    render_live_charts, render_pitch_histogram, render_pitch_timeline, render_radar,
    render_report_card_png, render_vowel_space, render_vtl_ladder, render_waveform_scrubber,
    render_welcome_wave, LiveHistoryPoint,
};
use vga_core::{
    analyze_audio, build_beginner_summary, build_coaching, build_playable_pcm16_pair, clamp_f64,
    denoise_live_pcm_f32, desk_str, encode_wav_pcm16_mem, eval_live_buffer, fmt_c_template,
    fmt_mm_ss_tenths, format_json, format_markdown_ex, get_passage_body, get_passage_title,
    hz_to_note, lang_idx, prepare_audio_from_pcm, tr_conf, tr_verdict, ui_str, AudioData,
    CoachItem, FmtArg, LiveSnapshot, VgaResult, DS_GOAL_LBL, DS_GOAL_TOAST_FMT, DS_LIVE_PITCH,
    DS_LIVE_RES, DS_MODE_TOAST, DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB, DS_RESET_TOAST,
    DS_SIG_GOOD, DS_SIG_HOT, DS_SIG_LOW, DS_SIG_READY, DS_SIG_SILENT, DS_TAKE_BASELINE,
    DS_TAKE_CHIP_FMT, DS_TAKE_TOAST_FMT, DS_VS_TAKE_FMT, U_AUTOSTOP_FMT, U_ELAPSED_WORD,
    U_EXP_AUDIO_T, U_EXP_IMG_T, U_EXP_JSON_T, U_EXP_TXT_T, U_GOAL_F, U_GOAL_M, U_GOAL_NB,
    U_INPUT_WORD, U_LISTENING, U_LIVE_RECORD, U_LIVE_WAIT, U_NO_MIC, U_OPEN_COACHING, U_SHORT_REC,
    U_SYS_DEF, U_TOAST_NEED_AUDIO, U_TOAST_REANALYZING, U_TOAST_SAVED_AUD, U_TOAST_SAVED_IMG,
    U_TOAST_SAVED_JSON, U_TOAST_SAVED_TXT, U_TOAST_SAVE_ERR, U_VOICED_WORD, VGA_LANG_CODES,
    VGA_LANG_NAMES, VGA_MAX_SESSION_TAKES,
};

use crate::audio::{default_device_list, enumerate_devices, AudioDeviceList, AudioEngine, LIVE_SR};
use crate::cli::decode_path_with_fallback;
use crate::platform::{self, DesktopPrefs};
use crate::ui_model::{
    build_coaching_model, build_details_models, build_lang_model, build_observations,
    build_pillars_model, build_pitch_kpis, build_prompt_model, build_quality_warning,
    build_res_kpis, build_ui_strings, compact_filename, rendered_to_slint_image,
};
use crate::{AppWindow, SegmentRow, TakeItem, Theme};

pub struct PendingExport {
    pub title: String,
    pub default_name: String,
    pub filter_name: &'static str,
    pub ext: &'static str,
    pub bytes: Vec<u8>,
    pub ok_toast_key: usize,
}

fn snap_zero(v: f64, eps: f64) -> f64 {
    if !v.is_finite() || v.abs() <= eps {
        0.0
    } else {
        v
    }
}

pub struct AnalysisOk {
    pub res: VgaResult,
    pub audio: Option<AudioData>,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub proc_ms: f64,
    pub date_str: String,
    pub stamp_str: String,
    pub is_reanalysis: bool,
    pub cached_name: String,
    pub cached_path: String,
}

pub enum AnalysisOutcome {
    Ok(Box<AnalysisOk>),
    Err(String),
}

pub struct SessionTake {
    pub res: VgaResult,
    pub proc_ms: f64,
    pub analysis_date: String,
    pub analysis_stamp: String,
    pub cached_audio: Option<Arc<AudioData>>,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub sr: u32,
}

#[derive(Default)]
pub struct HoverState {
    pub radar: Option<(f32, f32)>,
    pub radar_axis: Option<usize>,
    pub timeline: Option<(f32, f32)>,
    pub timeline_plot_x: f32,
    pub timeline_plot_w: f32,
    pub timeline_tmax: f64,
    pub timeline_scrubbing: bool,
    pub hist: Option<(f32, f32)>,
    pub vowel: Option<(f32, f32)>,
    pub vtl: Option<(f32, f32)>,
}

pub struct DesktopState {
    pub prefs: DesktopPrefs,
    pub mode: i32,       // 0=welcome, 1=result, 2=live
    pub active_tab: i32, // 0..4
    pub analyzing: bool,
    pub reanalyze_pending: bool,

    // Active result & playback PCM
    pub result: Option<VgaResult>,
    pub proc_ms: f64,
    pub analysis_date: String,
    pub analysis_stamp: String,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub pcm_sr: u32,
    pub play_pos_s: f64,

    // Cached audio for instant lossless gate re-analysis
    pub cached_audio: Option<Arc<AudioData>>,
    pub cached_from_take_pcm: bool,
    pub cached_name: String,
    pub cached_path: String,

    // 5-Take Session Ring
    pub takes: Vec<SessionTake>,
    pub cur_take: Option<usize>,

    // Coaching + Active Live Practice Drill
    pub coach_items: Vec<CoachItem>,
    pub active_drill: Option<CoachItem>,

    // Persistent Details segment model (updated in-place without breaking clicks)
    pub segment_model: Option<Rc<VecModel<SegmentRow>>>,
    pub last_active_seg: Option<usize>,
    pub last_timeline_draw: Option<Instant>,

    // Audio & Live Studio State
    pub audio: AudioEngine,
    pub devices: AudioDeviceList,
    pub mic_dev_idx: usize,
    pub out_dev_idx: usize,
    pub live_snap: LiveSnapshot,
    pub live_hist: VecDeque<LiveHistoryPoint>,
    pub live_voiced_s: f64,
    pub live_last_elapsed_s: f64,
    pub display_rms: f64,
    pub display_peak: f64,

    // Animation, Hover, Toast, Clipboard Flash
    pub anim_phase: f64,
    pub anim_result_t: f64,
    pub hover: HoverState,
    pub toast_msg: String,
    pub toast_is_err: bool,
    pub toast_until: Option<Instant>,
    pub toast_dirty: bool,
    pub copied_until: Option<Instant>,

    // Background worker receiver
    pub worker_rx: Option<mpsc::Receiver<AnalysisOutcome>>,
}

impl DesktopState {
    fn from_prefs_and_devices(prefs: DesktopPrefs, devices: AudioDeviceList) -> Self {
        Self {
            prefs,
            mode: 0,
            active_tab: 0,
            analyzing: false,
            reanalyze_pending: false,
            result: None,
            proc_ms: 0.0,
            analysis_date: String::new(),
            analysis_stamp: String::new(),
            pcm_raw: None,
            pcm_boost: None,
            pcm_sr: LIVE_SR,
            play_pos_s: 0.0,
            cached_audio: None,
            cached_from_take_pcm: false,
            cached_name: String::new(),
            cached_path: String::new(),
            takes: Vec::new(),
            cur_take: None,
            coach_items: Vec::new(),
            active_drill: None,
            segment_model: None,
            last_active_seg: None,
            last_timeline_draw: None,
            audio: AudioEngine::new(),
            devices,
            mic_dev_idx: 0,
            out_dev_idx: 0,
            live_snap: LiveSnapshot::default(),
            live_hist: VecDeque::with_capacity(240),
            live_voiced_s: 0.0,
            live_last_elapsed_s: 0.0,
            display_rms: 0.0,
            display_peak: 0.0,
            anim_phase: 0.0,
            anim_result_t: 1.0,
            hover: HoverState::default(),
            toast_msg: String::new(),
            toast_is_err: false,
            toast_until: None,
            toast_dirty: false,
            copied_until: None,
            worker_rx: None,
        }
    }

    pub fn new(prefs: DesktopPrefs) -> Self {
        let li = lang_idx(&prefs.lang);
        let devices = enumerate_devices(ui_str(li, U_SYS_DEF));
        Self::from_prefs_and_devices(prefs, devices)
    }

    pub fn new_headless(prefs: DesktopPrefs) -> Self {
        let li = lang_idx(&prefs.lang);
        let devices = default_device_list(ui_str(li, U_SYS_DEF));
        Self::from_prefs_and_devices(prefs, devices)
    }

    pub fn clear_hovers(&mut self) {
        self.hover.radar = None;
        self.hover.radar_axis = None;
        self.hover.timeline = None;
        self.hover.timeline_scrubbing = false;
        self.hover.hist = None;
        self.hover.vowel = None;
        self.hover.vtl = None;
    }

    pub fn refresh_active_drill(&mut self) {
        let Some(ref cur_drill) = self.active_drill else {
            return;
        };
        if self.prefs.identity.is_empty() {
            self.active_drill = None;
            return;
        }
        let Some(ref res) = self.result else {
            self.active_drill = None;
            return;
        };
        let key = cur_drill.key.clone();
        let updated = build_coaching(res, &self.prefs.identity, &self.prefs.lang, 6);
        self.active_drill = updated.into_iter().find(|c| c.key == key);
    }

    pub fn selected_mic_name(&self) -> Option<&str> {
        if self.mic_dev_idx == 0 {
            None
        } else {
            self.devices.input_names.get(self.mic_dev_idx).map(|s| s.as_str())
        }
    }

    pub fn selected_out_name(&self) -> Option<&str> {
        if self.out_dev_idx == 0 {
            None
        } else {
            self.devices.output_names.get(self.out_dev_idx).map(|s| s.as_str())
        }
    }

    pub fn total_dur_s(&self) -> f64 {
        if let Some(ref raw) = self.pcm_raw {
            if !raw.is_empty() && self.pcm_sr > 0 {
                return raw.len() as f64 / self.pcm_sr as f64;
            }
        }
        self.result.as_ref().map(|r| r.analyzed_duration_s).unwrap_or(0.0)
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_err: bool, dur_ms: u64) {
        self.toast_msg = msg.into();
        self.toast_is_err = is_err;
        self.toast_until = if self.toast_msg.is_empty() {
            None
        } else {
            Some(Instant::now() + Duration::from_millis(dur_ms))
        };
        self.toast_dirty = true;
    }

    pub fn goal_mode_code(&self) -> i32 {
        match self.prefs.identity.as_str() {
            "female" => 1,
            "male" => 2,
            "nonbinary" => 3,
            _ => 0,
        }
    }

    pub fn refresh_devices(&mut self) {
        let li = lang_idx(&self.prefs.lang);
        let prev_in = self.devices.input_names.get(self.mic_dev_idx).cloned();
        let prev_out = self.devices.output_names.get(self.out_dev_idx).cloned();
        self.devices = enumerate_devices(ui_str(li, U_SYS_DEF));
        self.mic_dev_idx = prev_in
            .and_then(|n| self.devices.input_names.iter().position(|x| x == &n))
            .unwrap_or(0);
        self.out_dev_idx = prev_out
            .and_then(|n| self.devices.output_names.iter().position(|x| x == &n))
            .unwrap_or(0);
    }

    pub fn clear_live_capture_state(&mut self) {
        self.audio.capture.reset();
        self.live_hist.clear();
        self.live_snap = LiveSnapshot::default();
        self.live_voiced_s = 0.0;
        self.live_last_elapsed_s = 0.0;
        self.display_rms = 0.0;
        self.display_peak = 0.0;
    }

    pub fn spawn_analyze_file(&mut self, path: PathBuf, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        self.reanalyze_pending = false;
        self.audio.stop_playback();
        if self.audio.is_capturing() {
            self.audio.stop_capture();
            self.clear_live_capture_state();
        }
        self.analyzing = true;
        ui.set_is_analyzing(true);

        let gate = self.prefs.gate_multiplier();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let outcome = match decode_path_with_fallback(&path) {
                Err(e) => AnalysisOutcome::Err(e),
                Ok(audio) => {
                    let fname = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("audio")
                        .to_string();
                    let fpath = path.to_string_lossy().into_owned();
                    match analyze_audio(&audio, &fname, &fpath, gate) {
                        Err(e) => AnalysisOutcome::Err(e),
                        Ok(res) => {
                            let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                                Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                                _ => (None, None),
                            };
                            let (date_str, stamp_str) = platform::capture_local_datetime();
                            AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                res,
                                audio: Some(audio),
                                pcm_raw,
                                pcm_boost,
                                proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                                date_str,
                                stamp_str,
                                is_reanalysis: false,
                                cached_name: fname,
                                cached_path: fpath,
                            }))
                        }
                    }
                }
            };
            let _ = tx.send(outcome);
        });
    }

    pub fn spawn_analyze_live(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        self.reanalyze_pending = false;
        self.audio.stop_capture();
        let mut pcm = self.audio.capture.clone_all_pcm();
        let li = lang_idx(&self.prefs.lang);
        if pcm.len() < 11025 {
            self.set_toast(ui_str(li, U_SHORT_REC), true, 4000);
            self.sync_to_ui(ui);
            return;
        }

        self.analyzing = true;
        ui.set_is_analyzing(true);
        let gate = self.prefs.gate_multiplier();
        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let live_dn = denoise_live_pcm_f32(&mut pcm, LIVE_SR);
            let dur_s = pcm.len() as f64 / LIVE_SR as f64;
            let codec = if live_dn { "pcm_live_dn" } else { "pcm_s16le" };
            let outcome = match prepare_audio_from_pcm(&pcm, LIVE_SR, 1, LIVE_SR * 16, dur_s, "wav", codec) {
                Err(e) => AnalysisOutcome::Err(e),
                Ok(audio) => {
                    let (date_str, stamp_str) = platform::capture_local_datetime();
                    let fname = format!("live_recording_{stamp_str}.wav");
                    match analyze_audio(&audio, &fname, &fname, gate) {
                        Err(e) => AnalysisOutcome::Err(e),
                        Ok(mut res) => {
                            if live_dn {
                                res.noise_reduced = true;
                            }
                            let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                                Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                                _ => (None, None),
                            };
                            AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                res,
                                audio: Some(audio),
                                pcm_raw,
                                pcm_boost,
                                proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                                date_str,
                                stamp_str,
                                is_reanalysis: false,
                                cached_name: fname.clone(),
                                cached_path: fname,
                            }))
                        }
                    }
                }
            };
            let _ = tx.send(outcome);
        });
    }

    pub fn spawn_reanalyze_with_gate(&mut self, ui: &AppWindow) {
        if self.analyzing || self.audio.is_capturing() {
            self.reanalyze_pending = true;
            return;
        }
        self.audio.stop_playback();
        let prev_dn = self.result.as_ref().map(|r| r.noise_reduced).unwrap_or(false);
        let cached_name = self.cached_name.clone();
        let cached_path = self.cached_path.clone();
        let gate = self.prefs.gate_multiplier();

        let source_audio = if !self.cached_from_take_pcm {
            self.cached_audio.clone()
        } else {
            None
        };
        let fallback_pcm = if source_audio.is_none() {
            self.pcm_raw.clone()
        } else {
            None
        };
        let sr = self.pcm_sr;

        if source_audio.is_none() && fallback_pcm.as_ref().map(|p| p.len()).unwrap_or(0) < 11025 {
            return;
        }

        let li = lang_idx(&self.prefs.lang);
        self.set_toast(ui_str(li, U_TOAST_REANALYZING), false, 2000);
        self.analyzing = true;
        ui.set_is_analyzing(true);

        let (tx, rx) = mpsc::channel();
        self.worker_rx = Some(rx);

        std::thread::spawn(move || {
            let t0 = Instant::now();
            let prepared: Result<Arc<AudioData>, String> = if let Some(a) = source_audio {
                Ok(a)
            } else if let Some(raw) = fallback_pcm {
                let f32s: Vec<f32> = raw.iter().map(|&s| s as f32 / 32768.0).collect();
                let dur_s = f32s.len() as f64 / sr as f64;
                let codec = if prev_dn { "pcm_live_dn" } else { "pcm_s16le" };
                prepare_audio_from_pcm(&f32s, sr, 1, sr * 16, dur_s, "wav", codec).map(Arc::new)
            } else {
                Err("No cached audio available.".to_string())
            };

            let outcome = match prepared {
                Err(e) => AnalysisOutcome::Err(e),
                Ok(audio) => match analyze_audio(&audio, &cached_name, &cached_path, gate) {
                    Err(e) => AnalysisOutcome::Err(e),
                    Ok(mut res) => {
                        if prev_dn || audio.codec == "pcm_live_dn" {
                            res.noise_reduced = true;
                        }
                        let (date_str, stamp_str) = platform::capture_local_datetime();
                        AnalysisOutcome::Ok(Box::new(AnalysisOk {
                            res,
                            audio: None,
                            pcm_raw: None,
                            pcm_boost: None,
                            proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                            date_str,
                            stamp_str,
                            is_reanalysis: true,
                            cached_name,
                            cached_path,
                        }))
                    }
                },
            };
            let _ = tx.send(outcome);
        });
    }

    pub fn poll_worker(&mut self, ui: &AppWindow) -> bool {
        let Some(ref rx) = self.worker_rx else {
            return false;
        };
        let outcome = match rx.try_recv() {
            Ok(v) => v,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.worker_rx = None;
                self.analyzing = false;
                ui.set_is_analyzing(false);
                self.set_toast("Analysis worker terminated unexpectedly.", true, 5000);
                self.sync_to_ui(ui);
                return true;
            }
        };
        self.worker_rx = None;
        self.analyzing = false;
        ui.set_is_analyzing(false);

        match outcome {
            AnalysisOutcome::Ok(ok_box) => {
                let AnalysisOk {
                    res,
                    audio,
                    pcm_raw,
                    pcm_boost,
                    proc_ms,
                    date_str,
                    stamp_str,
                    is_reanalysis,
                    cached_name,
                    cached_path,
                } = *ok_box;
                if !is_reanalysis {
                    self.pcm_raw = pcm_raw;
                    self.pcm_boost = pcm_boost;
                    self.pcm_sr = LIVE_SR;
                    self.play_pos_s = 0.0;
                    self.cached_audio = audio.map(Arc::new);
                    self.cached_from_take_pcm = false;
                    self.cached_name = cached_name;
                    self.cached_path = cached_path;
                    self.active_drill = None;
                    self.analysis_date = date_str;
                    self.analysis_stamp = stamp_str;
                    // Release raw live capture buffer & clear previous live monitor history once committed
                    self.clear_live_capture_state();
                } else if self.analysis_date.is_empty() {
                    self.analysis_date = date_str;
                    self.analysis_stamp = stamp_str;
                }
                self.proc_ms = proc_ms;
                self.result = Some(res.clone());

                // Refresh active drill if reanalyzing
                if is_reanalysis {
                    if let Some(ref cur_drill) = self.active_drill {
                        let key = cur_drill.key.clone();
                        let updated = build_coaching(&res, &self.prefs.identity, &self.prefs.lang, 6);
                        self.active_drill = updated.into_iter().find(|c| c.key == key);
                    }
                }

                // Update 5-Take Session Ring
                if is_reanalysis {
                    if let Some(ci) = self.cur_take {
                        if let Some(tk) = self.takes.get_mut(ci) {
                            tk.res = res;
                            tk.proc_ms = proc_ms;
                        }
                    }
                } else {
                    if self.takes.len() >= VGA_MAX_SESSION_TAKES {
                        self.takes.remove(0);
                    }
                    self.takes.push(SessionTake {
                        res,
                        proc_ms,
                        analysis_date: self.analysis_date.clone(),
                        analysis_stamp: self.analysis_stamp.clone(),
                        cached_audio: self.cached_audio.clone(),
                        pcm_raw: self.pcm_raw.clone(),
                        pcm_boost: self.pcm_boost.clone(),
                        sr: self.pcm_sr,
                    });
                    self.cur_take = Some(self.takes.len() - 1);
                }

                self.clear_hovers();
                if !is_reanalysis {
                    self.mode = 1;
                    ui.invoke_scroll_content_top();
                }
                self.anim_result_t = if is_reanalysis { 1.0 } else { 0.0 };
                ui.set_show_export_menu(false);
                ui.set_show_lang_menu(false);
                ui.set_show_takes_menu(false);
                ui.set_show_prompt_menu(false);
            }
            AnalysisOutcome::Err(e) => {
                self.set_toast(e, true, 5000);
            }
        }
        self.sync_to_ui(ui);
        true
    }

    pub fn select_take(&mut self, idx: usize, ui: &AppWindow) {
        if self.mode != 1
            || self.audio.is_capturing()
            || idx >= self.takes.len()
            || self.analyzing
            || Some(idx) == self.cur_take
        {
            return;
        }
        self.audio.stop_playback();
        self.clear_hovers();
        let tk = &self.takes[idx];
        self.result = Some(tk.res.clone());
        self.proc_ms = tk.proc_ms;
        self.analysis_date = tk.analysis_date.clone();
        self.analysis_stamp = tk.analysis_stamp.clone();
        self.cached_audio = tk.cached_audio.clone();
        self.cached_from_take_pcm = self.cached_audio.is_none();
        self.pcm_raw = tk.pcm_raw.clone();
        self.pcm_boost = tk.pcm_boost.clone();
        self.pcm_sr = tk.sr;
        self.play_pos_s = 0.0;
        self.cur_take = Some(idx);
        self.cached_name = tk.res.filename.clone();
        self.cached_path = tk.res.filepath.clone();
        self.refresh_active_drill();

        let li = lang_idx(&self.prefs.lang);
        let msg = fmt_c_template(
            desk_str(li, DS_TAKE_TOAST_FMT),
            &[
                FmtArg::Int((idx + 1) as i64),
                FmtArg::Int(self.takes.len() as i64),
                FmtArg::Str(&compact_filename(&self.cached_name, 30)),
            ],
        );
        self.set_toast(msg, false, 2400);
        self.sync_to_ui(ui);
    }

    fn start_playback_at(&mut self, start_s: f64) {
        if let (Some(raw), Some(boost)) = (self.pcm_raw.clone(), self.pcm_boost.clone()) {
            let out_dev = self.selected_out_name().map(|s| s.to_string());
            if let Err(e) = self.audio.start_playback(
                out_dev.as_deref(),
                raw,
                boost,
                self.pcm_sr,
                start_s,
                self.prefs.auto_boost,
            ) {
                self.set_toast(e, true, 4000);
            }
        }
    }

    pub fn toggle_playback(&mut self, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        if self.audio.is_playing() {
            let cur = self.audio.playback_pos_sec().unwrap_or(self.play_pos_s);
            let tot = self.total_dur_s();
            self.audio.stop_playback();
            self.play_pos_s = if cur > 0.02 && cur < tot - 0.08 {
                cur
            } else {
                0.0
            };
        } else {
            let tot = self.total_dur_s();
            let start_s = if self.play_pos_s > 0.02 && self.play_pos_s < tot - 0.08 {
                self.play_pos_s
            } else {
                0.0
            };
            self.start_playback_at(start_s);
        }
        self.sync_playback_visuals(ui, true);
    }

    pub fn seek_to_sec(&mut self, target_sec: f64, is_drag: bool, ui: &AppWindow) {
        if self.analyzing {
            return;
        }
        let tot = self.total_dur_s();
        if tot <= 0.02 {
            return;
        }
        let cl_s = clamp_f64(target_sec, 0.0, (tot - 0.02).max(0.0));
        self.play_pos_s = cl_s;
        if self.audio.is_playing() {
            if !self.audio.seek_playback_sec(cl_s) && !is_drag {
                self.start_playback_at(cl_s);
            }
        } else if !is_drag {
            self.start_playback_at(cl_s);
        }
        self.sync_playback_visuals(ui, true);
    }

    pub fn start_live_recording(&mut self, ui: &AppWindow) {
        self.audio.stop_playback();
        self.clear_hovers();
        self.live_hist.clear();
        self.live_snap = LiveSnapshot::default();
        self.live_voiced_s = 0.0;
        self.live_last_elapsed_s = 0.0;
        self.display_rms = 0.0;
        self.display_peak = 0.0;
        let mic = self.selected_mic_name().map(|s| s.to_string());
        if let Err(e) = self.audio.start_capture(mic.as_deref()) {
            let li = lang_idx(&self.prefs.lang);
            self.set_toast(format!("{} ({e})", ui_str(li, U_NO_MIC)), true, 4500);
        }
        self.mode = 2;
        self.sync_to_ui(ui);
    }

    pub fn cancel_or_leave_live(&mut self, ui: &AppWindow) {
        if self.audio.is_capturing() {
            self.audio.stop_capture();
            self.clear_live_capture_state();
            self.sync_to_ui(ui);
            return;
        }
        self.clear_live_capture_state();
        self.clear_hovers();
        self.mode = if self.result.is_some() { 1 } else { 0 };
        self.sync_to_ui(ui);
    }

    pub fn tick_20ms(&mut self, ui: &AppWindow) {
        let now = Instant::now();
        let mut need_toast_sync = self.toast_dirty;
        self.toast_dirty = false;

        if let Some(until) = self.toast_until {
            if now >= until {
                self.toast_until = None;
                self.toast_msg.clear();
                need_toast_sync = true;
            }
        }
        if let Some(until) = self.copied_until {
            if now >= until {
                self.copied_until = None;
                ui.set_copied_flash(false);
            }
        }
        if need_toast_sync {
            ui.set_toast_msg(SharedString::from(self.toast_msg.as_str()));
            ui.set_toast_is_error(self.toast_is_err);
        }

        // Poll background analysis worker
        self.poll_worker(ui);

        // Trigger deferred gate reanalysis once current analysis finishes (only in Result mode)
        if self.reanalyze_pending && !self.analyzing && !self.audio.is_capturing() && self.mode == 1 {
            self.reanalyze_pending = false;
            self.spawn_reanalyze_with_gate(ui);
        }

        // Welcome wave smooth animation
        if self.mode == 0 && !ui.get_show_settings() && !ui.get_show_help() && !ui.get_show_onboarding() {
            self.anim_phase += 0.045;
            let wave = render_welcome_wave(680, 150, self.prefs.dark, self.anim_phase);
            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
        }

        // Result verdict needle reveal easing
        if self.mode == 1 && self.anim_result_t < 1.0 {
            self.anim_result_t = (self.anim_result_t + 0.08).min(1.0);
            if let Some(ref res) = self.result {
                let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
                let target = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                ui.set_needle_pos((0.5 + (target - 0.5) * ease) as f32);
            }
        }

        // Playback progress + playhead updates
        if self.mode == 1 && self.audio.is_playing() {
            if let Some(pos) = self.audio.playback_pos_sec() {
                self.play_pos_s = pos;
            }
            self.sync_playback_visuals(ui, false);
        } else if self.mode == 1 && ui.get_is_playing() {
            // Stream just ended naturally
            self.audio.stop_playback();
            self.play_pos_s = 0.0;
            self.sync_playback_visuals(ui, true);
        }

        // Live 24-LED meter smooth animation (20ms, lock-free atomics)
        if self.mode == 2 {
            if self.audio.is_capturing() {
                self.display_rms = self.audio.capture.smooth_rms();
                self.display_peak = self.audio.capture.peak_lvl();
                self.sync_live_meter(ui);
            } else if self.display_rms > 0.0005 || self.display_peak > 0.0005 {
                self.display_rms *= 0.80;
                self.display_peak *= 0.80;
                if self.display_rms < 0.0006 {
                    self.display_rms = 0.0;
                }
                if self.display_peak < 0.0006 {
                    self.display_peak = 0.0;
                }
                self.sync_live_meter(ui);
            }
        }
    }

    pub fn tick_100ms(&mut self, ui: &AppWindow) {
        if self.mode != 2 || !self.audio.is_capturing() {
            return;
        }
        let (tail_pcm, total_elapsed_s) = self.audio.capture.snapshot_tail_10s();
        let mut snap = eval_live_buffer(&tail_pcm, LIVE_SR, self.prefs.gate_multiplier());
        snap.elapsed_s = total_elapsed_s;
        if total_elapsed_s <= 10.0 {
            self.live_voiced_s = snap.voiced_s;
        } else {
            let dt = (total_elapsed_s - self.live_last_elapsed_s).clamp(0.0, 0.5);
            if snap.cur_f0 > 0.0 {
                self.live_voiced_s = (self.live_voiced_s + dt).min(total_elapsed_s);
            }
            snap.voiced_s = self.live_voiced_s;
        }
        self.live_last_elapsed_s = total_elapsed_s;
        if self.live_hist.len() >= 240 {
            self.live_hist.pop_front();
        }
        self.live_hist.push_back(LiveHistoryPoint {
            t: total_elapsed_s,
            f0: if snap.cur_f0 > 0.0 { snap.cur_f0 } else { -1.0 },
            rms: snap.level_rms,
            f_pct: if snap.voiced_count > 0 {
                snap.overall_female_pct
            } else {
                50.0
            },
            inst_pct: snap.cur_female_pct,
        });
        self.live_snap = snap;

        if (self.prefs.auto_stop_s > 0 && total_elapsed_s >= self.prefs.auto_stop_s as f64)
            || total_elapsed_s >= 90.0
        {
            self.spawn_analyze_live(ui);
        } else {
            self.sync_live_views(ui);
        }
    }

    pub fn build_export_wav(&self) -> Option<Vec<u8>> {
        let prefer_live = self.mode == 2 && self.audio.capture.len() >= 4410;
        if prefer_live || self.pcm_raw.is_none() {
            let live_pcm = self.audio.capture.clone_all_pcm();
            if live_pcm.len() < 4410 {
                return None;
            }
            let mut gain = 1.0f64;
            if self.prefs.auto_boost {
                let pk = live_pcm.iter().fold(0.0f64, |m, &v| m.max((v as f64).abs()));
                if pk > 1e-4 && pk < 0.89 {
                    gain = (0.89 / pk).min(10.0);
                }
            }
            let pcm16: Vec<i16> = live_pcm
                .iter()
                .map(|&v| (clamp_f64(v as f64 * gain, -1.0, 1.0) * 32767.0) as i16)
                .collect();
            return encode_wav_pcm16_mem(&pcm16, LIVE_SR);
        }
        let src = if self.prefs.auto_boost {
            self.pcm_boost.as_ref()?
        } else {
            self.pcm_raw.as_ref()?
        };
        encode_wav_pcm16_mem(src, self.pcm_sr)
    }

    pub fn prepare_export_wav(&mut self, ui: &AppWindow) -> Option<PendingExport> {
        let li = lang_idx(&self.prefs.lang);
        let Some(wav) = self.build_export_wav() else {
            self.set_toast(ui_str(li, U_TOAST_NEED_AUDIO), true, 3500);
            self.sync_to_ui(ui);
            return None;
        };
        let stamp = if self.analysis_stamp.is_empty() {
            platform::capture_local_datetime().1
        } else {
            self.analysis_stamp.clone()
        };
        Some(PendingExport {
            title: ui_str(li, U_EXP_AUDIO_T).to_string(),
            default_name: format!("voice_recording_{stamp}.wav"),
            filter_name: "WAV Audio",
            ext: "wav",
            bytes: wav,
            ok_toast_key: U_TOAST_SAVED_AUD,
        })
    }

    pub fn prepare_export_png(&mut self, ui: &AppWindow) -> Option<PendingExport> {
        let li = lang_idx(&self.prefs.lang);
        let res = self.result.as_ref()?;
        let Some(png) = render_report_card_png(
            res,
            &self.prefs.identity,
            &self.prefs.lang,
            &self.prefs.expl,
            &self.analysis_date,
            self.prefs.dark,
        ) else {
            self.set_toast(ui_str(li, U_TOAST_SAVE_ERR), true, 4000);
            self.sync_to_ui(ui);
            return None;
        };
        let stamp = if self.analysis_stamp.is_empty() {
            platform::capture_local_datetime().1
        } else {
            self.analysis_stamp.clone()
        };
        Some(PendingExport {
            title: ui_str(li, U_EXP_IMG_T).to_string(),
            default_name: format!("voice_report_{stamp}.png"),
            filter_name: "PNG Image",
            ext: "png",
            bytes: png,
            ok_toast_key: U_TOAST_SAVED_IMG,
        })
    }

    pub fn prepare_export_report(&self, is_json: bool) -> Option<PendingExport> {
        let li = lang_idx(&self.prefs.lang);
        let res = self.result.as_ref()?;
        let stamp = if self.analysis_stamp.is_empty() {
            platform::capture_local_datetime().1
        } else {
            self.analysis_stamp.clone()
        };
        if is_json {
            let body = format_json(
                res,
                &self.prefs.lang,
                &self.prefs.expl,
                &self.prefs.identity,
                self.proc_ms,
                true,
            );
            Some(PendingExport {
                title: ui_str(li, U_EXP_JSON_T).to_string(),
                default_name: format!("voice_report_{stamp}.json"),
                filter_name: "JSON Report",
                ext: "json",
                bytes: body.into_bytes(),
                ok_toast_key: U_TOAST_SAVED_JSON,
            })
        } else {
            let body = format_markdown_ex(
                res,
                &self.prefs.lang,
                &self.prefs.expl,
                &self.prefs.identity,
                self.proc_ms,
                &self.analysis_date,
            );
            Some(PendingExport {
                title: ui_str(li, U_EXP_TXT_T).to_string(),
                default_name: format!("voice_report_{stamp}.md"),
                filter_name: "Markdown Report",
                ext: "md",
                bytes: body.into_bytes(),
                ok_toast_key: U_TOAST_SAVED_TXT,
            })
        }
    }

    pub fn finish_export_write(&mut self, path: &Path, exp: PendingExport, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        if std::fs::write(path, &exp.bytes).is_ok() {
            self.set_toast(ui_str(li, exp.ok_toast_key), false, 3200);
        } else {
            self.set_toast(ui_str(li, U_TOAST_SAVE_ERR), true, 4000);
        }
        self.sync_to_ui(ui);
    }

    pub fn copy_report_to_clipboard(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let md = format_markdown_ex(
            res,
            &self.prefs.lang,
            &self.prefs.expl,
            &self.prefs.identity,
            self.proc_ms,
            &self.analysis_date,
        );
        if platform::copy_to_clipboard(&md) {
            self.copied_until = Some(Instant::now() + Duration::from_secs(2));
            ui.set_copied_flash(true);
        }
    }

    pub fn sync_playback_visuals(&mut self, ui: &AppWindow, force_timeline: bool) {
        let playing = self.audio.is_playing();
        let tot = self.total_dur_s();
        ui.set_is_playing(playing);
        ui.set_play_time_label(SharedString::from(format!(
            "{} / {}",
            fmt_mm_ss_tenths(self.play_pos_s),
            fmt_mm_ss_tenths(tot)
        )));

        if let Some(ref res) = self.result {
            let scrub = render_waveform_scrubber(
                res,
                640,
                34,
                self.prefs.dark,
                self.play_pos_s,
                tot,
                None,
            );
            ui.set_waveform_image(rendered_to_slint_image(scrub));

            if self.active_tab == 2 {
                let due = force_timeline
                    || self
                        .last_timeline_draw
                        .map(|t| t.elapsed() >= Duration::from_millis(66))
                        .unwrap_or(true);
                if due {
                    self.render_pitch_timeline_to_ui(ui);
                }
            } else if self.active_tab == 4 {
                let new_active = if playing {
                    res.segments
                        .iter()
                        .position(|sg| self.play_pos_s >= sg.t_start && self.play_pos_s < sg.t_end)
                } else {
                    None
                };
                if new_active != self.last_active_seg {
                    if let Some(ref vm) = self.segment_model {
                        if let Some(old_i) = self.last_active_seg {
                            if let Some(mut row) = vm.row_data(old_i) {
                                row.active = false;
                                vm.set_row_data(old_i, row);
                            }
                        }
                        if let Some(new_i) = new_active {
                            if let Some(mut row) = vm.row_data(new_i) {
                                row.active = true;
                                vm.set_row_data(new_i, row);
                            }
                        }
                    }
                    self.last_active_seg = new_active;
                }
            }
        }
    }

    pub fn render_radar_to_ui(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let (img, axis) = render_radar(
            res,
            &self.prefs.identity,
            &self.prefs.lang,
            self.prefs.dark,
            340,
            290,
            self.hover.radar,
        );
        self.hover.radar_axis = axis;
        ui.set_radar_image(rendered_to_slint_image(img));
    }

    pub fn render_pitch_timeline_to_ui(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let tot = self.total_dur_s();
        let (img, px, pw, tmax) = render_pitch_timeline(
            res,
            &self.prefs.lang,
            self.prefs.dark,
            1140,
            340,
            self.play_pos_s,
            tot,
            self.audio.is_playing(),
            self.hover.timeline,
        );
        self.hover.timeline_plot_x = px;
        self.hover.timeline_plot_w = pw;
        self.hover.timeline_tmax = tmax;
        self.last_timeline_draw = Some(Instant::now());
        ui.set_pitch_timeline_image(rendered_to_slint_image(img));
    }

    pub fn render_pitch_hist_to_ui(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let img = render_pitch_histogram(
            res,
            &self.prefs.lang,
            self.prefs.dark,
            1140,
            290,
            self.hover.hist,
        );
        ui.set_pitch_hist_image(rendered_to_slint_image(img));
    }

    pub fn render_vowel_to_ui(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let img = render_vowel_space(
            res,
            &self.prefs.lang,
            self.prefs.dark,
            560,
            420,
            self.hover.vowel,
        );
        ui.set_vowel_image(rendered_to_slint_image(img));
    }

    pub fn render_vtl_to_ui(&mut self, ui: &AppWindow) {
        let Some(ref res) = self.result else {
            return;
        };
        let img = render_vtl_ladder(
            res,
            &self.prefs.lang,
            self.prefs.dark,
            560,
            420,
            self.hover.vtl,
        );
        ui.set_vtl_image(rendered_to_slint_image(img));
    }

    fn sync_live_meter(&self, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let active = self.audio.is_capturing();
        let db = if self.display_rms > 1e-6 {
            20.0 * self.display_rms.log10()
        } else {
            -60.0
        };
        let pk_db = if self.display_peak > 1e-6 {
            20.0 * self.display_peak.log10()
        } else {
            -60.0
        };
        let lit = (((db + 54.0) / 54.0).clamp(0.0, 1.0) * 24.0).round() as i32;
        let peak = if pk_db > -52.0 {
            ((((pk_db + 54.0) / 54.0).clamp(0.0, 1.0) * 23.0).round() as i32).clamp(0, 23)
        } else {
            -1
        };

        let (st_txt, st_kind) = if !active {
            (desk_str(li, DS_SIG_READY).to_string(), 0)
        } else if pk_db >= -2.5 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_HOT), db), 3)
        } else if db >= -36.0 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_GOOD), db), 1)
        } else if db >= -50.0 {
            (format!("{} ({:.0} dB)", desk_str(li, DS_SIG_LOW), db), 2)
        } else {
            (desk_str(li, DS_SIG_SILENT).to_string(), 0)
        };

        ui.set_meter_lit_leds(lit);
        ui.set_meter_peak_led(peak);
        ui.set_meter_status_text(SharedString::from(st_txt));
        ui.set_meter_status_kind(st_kind);
    }

    fn sync_live_views(&self, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let active = self.audio.is_capturing();
        ui.set_live_active(active);

        let snap = &self.live_snap;
        if snap.voiced_count > 0 {
            ui.set_live_female_str(SharedString::from(format!("{:.1}%", snap.overall_female_pct)));
            ui.set_live_male_str(SharedString::from(format!("{:.1}%", snap.overall_male_pct)));
        } else {
            ui.set_live_female_str(SharedString::from("--"));
            ui.set_live_male_str(SharedString::from("--"));
        }

        let dev_lbl = self
            .devices
            .input_names
            .get(self.mic_dev_idx)
            .map(|s| s.as_str())
            .unwrap_or("System Default");
        let el_line = format!(
            "{} {}  ·  {} {:.1}s  ·  {} {}",
            ui_str(li, U_ELAPSED_WORD),
            fmt_mm_ss_tenths(snap.elapsed_s),
            ui_str(li, U_VOICED_WORD),
            snap.voiced_s,
            ui_str(li, U_INPUT_WORD),
            dev_lbl
        );
        ui.set_live_elapsed_line(SharedString::from(el_line));
        let status_line = if active && self.prefs.auto_stop_s > 0 {
            let rem = (self.prefs.auto_stop_s as f64 - snap.elapsed_s)
                .max(0.0)
                .ceil() as i64;
            fmt_c_template(ui_str(li, U_AUTOSTOP_FMT), &[FmtArg::Int(rem)])
        } else if active {
            ui_str(li, U_LISTENING).to_string()
        } else {
            ui_str(li, U_LIVE_WAIT).to_string()
        };
        ui.set_live_status_line(SharedString::from(status_line));

        // Live Pitch / Resonance / Goal pills
        let f0_show = if snap.cur_f0 > 0.0 {
            snap.cur_f0
        } else {
            snap.f0_median
        };
        if f0_show > 0.0 {
            let note = hz_to_note(f0_show);
            ui.set_live_pitch_pill(SharedString::from(format!(
                "{} {:.0} Hz ({note})",
                desk_str(li, DS_LIVE_PITCH),
                f0_show
            )));
        } else {
            ui.set_live_pitch_pill(SharedString::default());
        }
        if snap.vtl_cm > 0.0 {
            ui.set_live_res_pill(SharedString::from(format!(
                "{} {:.1} cm",
                desk_str(li, DS_LIVE_RES),
                snap.vtl_cm
            )));
        } else {
            ui.set_live_res_pill(SharedString::default());
        }

        let goal_pill = match self.prefs.identity.as_str() {
            "female" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
            "male" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
            "nonbinary" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
            _ => String::new(),
        };
        ui.set_live_goal_pill(SharedString::from(goal_pill));

        self.sync_live_meter(ui);

        let hist_vec: Vec<LiveHistoryPoint> = self.live_hist.iter().copied().collect();
        let img = render_live_charts(
            &hist_vec,
            snap,
            &self.prefs.identity,
            &self.prefs.lang,
            self.prefs.dark,
            1140,
            420,
        );
        ui.set_live_charts_image(rendered_to_slint_image(img));
    }

    /// Push all state into the Slint window properties (called on state transitions, pref edits, and analysis completion).
    pub fn sync_to_ui(&mut self, ui: &AppWindow) {
        let li = lang_idx(&self.prefs.lang);
        let theme = ui.global::<Theme>();
        theme.set_dark(self.prefs.dark);
        theme.set_scale(self.prefs.ui_scale_pct as f32 / 100.0);

        ui.set_s(build_ui_strings(&self.prefs.lang));
        ui.set_mode(self.mode);
        ui.set_active_tab(self.active_tab);
        ui.set_has_result(self.result.is_some());
        ui.set_is_analyzing(self.analyzing);
        ui.set_live_active(self.audio.is_capturing());

        ui.set_lang_code_upper(SharedString::from(VGA_LANG_CODES[li].to_ascii_uppercase()));
        ui.set_current_lang_name(SharedString::from(VGA_LANG_NAMES[li]));
        ui.set_langs(build_lang_model(&self.prefs.lang));
        ui.set_expl_mode(SharedString::from(self.prefs.expl.as_str()));
        ui.set_scale_pct(self.prefs.ui_scale_pct);
        ui.set_identity(SharedString::from(self.prefs.identity.as_str()));
        ui.set_identity_confirmed(self.prefs.identity_confirmed);
        ui.set_goal_mode(self.goal_mode_code());
        ui.set_auto_boost(self.prefs.auto_boost);
        ui.set_auto_stop_s(self.prefs.auto_stop_s);
        ui.set_gate_idx(self.prefs.gate_idx as i32);

        let mic_name = self
            .devices
            .input_names
            .get(self.mic_dev_idx)
            .map(|s| s.as_str())
            .unwrap_or("System Default");
        let out_name = self
            .devices
            .output_names
            .get(self.out_dev_idx)
            .map(|s| s.as_str())
            .unwrap_or("System Default");
        ui.set_mic_device_name(SharedString::from(mic_name));
        ui.set_out_device_name(SharedString::from(out_name));

        let goal_pill = match self.prefs.identity.as_str() {
            "female" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
            "male" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
            "nonbinary" => format!("{}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
            _ => String::new(),
        };
        ui.set_goal_pill_text(SharedString::from(goal_pill));

        ui.set_toast_msg(SharedString::from(self.toast_msg.as_str()));
        ui.set_toast_is_error(self.toast_is_err);
        self.toast_dirty = false;

        // Export capability flags
        let live_has = self.audio.capture.len() >= 4410;
        let live_exp = (self.mode == 2 && live_has) || (self.pcm_raw.is_none() && live_has);
        let can_aud = self.pcm_raw.is_some() || live_has;
        let can_rep = self.result.is_some() && !live_exp;
        ui.set_can_export(!self.analyzing && !self.audio.is_capturing() && (can_aud || can_rep));
        ui.set_can_export_audio(can_aud);
        ui.set_can_export_report(can_rep);
        let clip_lbl = if live_exp {
            ui_str(li, U_LIVE_RECORD).to_string()
        } else if let Some(ref res) = self.result {
            res.filename.clone()
        } else {
            ui_str(li, U_LIVE_RECORD).to_string()
        };
        ui.set_export_clip_name(SharedString::from(clip_lbl));

        // Welcome wave
        if self.mode == 0 {
            let wave = render_welcome_wave(680, 150, self.prefs.dark, self.anim_phase);
            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
        }

        // Prompt & Active Drill (Live Studio)
        ui.set_prompt_title(SharedString::from(get_passage_title(
            &self.prefs.lang,
            self.prefs.prompt_idx,
        )));
        ui.set_prompt_body(SharedString::from(get_passage_body(
            &self.prefs.lang,
            self.prefs.prompt_idx,
        )));
        ui.set_prompts(build_prompt_model(&self.prefs.lang, self.prefs.prompt_idx));
        if let Some(ref d) = self.active_drill {
            ui.set_has_active_drill(true);
            ui.set_drill_title(SharedString::from(d.exercise_title.as_str()));
            ui.set_drill_target(SharedString::from(d.current_vs_target.as_str()));
            ui.set_drill_body(SharedString::from(d.exercise_steps.as_str()));
        } else {
            ui.set_has_active_drill(false);
        }

        if self.mode == 2 {
            self.sync_live_views(ui);
        }

        // Result Mode views
        if let Some(res) = self.result.clone() {
            ui.set_female_pct_str(SharedString::from(format!("{:.1}%", res.female_pct)));
            ui.set_male_pct_str(SharedString::from(format!("{:.1}%", res.male_pct)));
            ui.set_verdict_text(SharedString::from(tr_verdict(
                res.scores.verdict_code,
                &self.prefs.lang,
            )));
            ui.set_verdict_kind(if res.female_pct >= 60.0 {
                1
            } else if res.male_pct >= 60.0 {
                2
            } else {
                3
            });
            ui.set_conf_text(SharedString::from(tr_conf(
                res.scores.conf_code,
                &self.prefs.lang,
            )));

            let note = hz_to_note(res.f0_median);
            let vtl_part = if res.vtl_cm > 0.0 {
                format!(" · VTL {:.1} cm", res.vtl_cm)
            } else {
                String::new()
            };
            ui.set_meta_subtitle(SharedString::from(format!(
                "{} · F0 {:.0} Hz ({note}){vtl_part} · {} {:.1}s · SNR {:.0} dB",
                compact_filename(&res.filename, 32),
                res.f0_median,
                ui_str(li, U_VOICED_WORD),
                res.voiced_duration_s,
                res.snr_db
            )));

            let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
            let target_pos = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
            ui.set_needle_pos((0.5 + (target_pos - 0.5) * ease) as f32);
            ui.set_has_audio(self.pcm_raw.is_some());

            // Multi-take biofeedback strip & popover model
            let n_takes = self.takes.len();
            let cur_i = self.cur_take.unwrap_or(0);
            ui.set_show_takes_strip(n_takes >= 2);
            ui.set_can_prev_take(n_takes >= 2 && cur_i > 0);
            ui.set_can_next_take(n_takes >= 2 && cur_i + 1 < n_takes);
            ui.set_take_chip_label(SharedString::from(fmt_c_template(
                desk_str(li, DS_TAKE_CHIP_FMT),
                &[
                    FmtArg::Int((cur_i + 1) as i64),
                    FmtArg::Int(n_takes as i64),
                ],
            )));

            if n_takes >= 2 && cur_i > 0 {
                let prev = &self.takes[cur_i - 1].res;
                ui.set_show_ghost(true);
                ui.set_ghost_pos(((100.0 - prev.female_pct) / 100.0).clamp(0.01, 0.99) as f32);
                ui.set_vs_take_label(SharedString::from(fmt_c_template(
                    desk_str(li, DS_VS_TAKE_FMT),
                    &[FmtArg::Int(cur_i as i64)],
                )));

                let (dp_lbl, dp_kind) = if self.prefs.identity == "male" {
                    let dm = snap_zero(res.male_pct - prev.male_pct, 0.05);
                    let k = if dm > 0.5 { 1 } else if dm < -0.5 { 2 } else { 0 };
                    (format!("Δ {:+.1}% M", dm), k)
                } else if self.prefs.identity == "nonbinary" {
                    let df = snap_zero(res.female_pct - prev.female_pct, 0.05);
                    let d_old = (prev.female_pct - 50.0).abs();
                    let d_new = (res.female_pct - 50.0).abs();
                    let k = if d_new < d_old - 0.5 {
                        1
                    } else if d_new > d_old + 0.5 {
                        2
                    } else {
                        0
                    };
                    (format!("Δ {:+.1}% F", df), k)
                } else if self.prefs.identity == "female" {
                    let df = snap_zero(res.female_pct - prev.female_pct, 0.05);
                    let k = if df > 0.5 { 1 } else if df < -0.5 { 2 } else { 0 };
                    (format!("Δ {:+.1}% F", df), k)
                } else {
                    let df = snap_zero(res.female_pct - prev.female_pct, 0.05);
                    (format!("Δ {:+.1}% F", df), 0)
                };
                ui.set_delta_pct_label(SharedString::from(dp_lbl));
                ui.set_delta_pct_kind(dp_kind);

                let df0 = snap_zero(res.f0_median - prev.f0_median, 0.5);
                ui.set_delta_f0_label(SharedString::from(format!("Δ F0 {:+.0} Hz", df0)));
                if res.vtl_cm > 0.0 && prev.vtl_cm > 0.0 {
                    let dvtl = snap_zero(res.vtl_cm - prev.vtl_cm, 0.05);
                    ui.set_delta_vtl_label(SharedString::from(format!("Δ VTL {:+.1} cm", dvtl)));
                } else {
                    ui.set_delta_vtl_label(SharedString::default());
                }
            } else {
                ui.set_show_ghost(false);
                ui.set_vs_take_label(SharedString::from(desk_str(li, DS_TAKE_BASELINE)));
                ui.set_delta_pct_label(SharedString::default());
                ui.set_delta_f0_label(SharedString::default());
                ui.set_delta_vtl_label(SharedString::default());
            }

            let goal_m = self.prefs.identity == "male";
            let take_models: Vec<TakeItem> = self
                .takes
                .iter()
                .enumerate()
                .map(|(i, tk)| {
                    let tr = &tk.res;
                    let vtl_s = if tr.vtl_cm > 0.0 {
                        format!(" · VTL {:.1} cm", tr.vtl_cm)
                    } else {
                        String::new()
                    };
                    let dlt_s = if i > 0 {
                        let pr = &self.takes[i - 1].res;
                        if self.prefs.identity == "nonbinary" {
                            format!(
                                "  (Δ {:+.1}% F)",
                                snap_zero(tr.female_pct - pr.female_pct, 0.05)
                            )
                        } else if goal_m {
                            format!("  (Δ {:+.1}%)", snap_zero(tr.male_pct - pr.male_pct, 0.05))
                        } else {
                            format!(
                                "  (Δ {:+.1}%)",
                                snap_zero(tr.female_pct - pr.female_pct, 0.05)
                            )
                        }
                    } else {
                        String::new()
                    };
                    let sub = if self.prefs.identity == "nonbinary" {
                        format!("{:.1}% F · F0 {:.0} Hz{vtl_s}{dlt_s}", tr.female_pct, tr.f0_median)
                    } else {
                        format!(
                            "{:.1}% {} · F0 {:.0} Hz{vtl_s}{dlt_s}",
                            if goal_m { tr.male_pct } else { tr.female_pct },
                            if goal_m { "M" } else { "F" },
                            tr.f0_median
                        )
                    };
                    TakeItem {
                        index: i as i32,
                        num_label: SharedString::from(format!("#{}", i + 1)),
                        filename: SharedString::from(compact_filename(&tr.filename, 36)),
                        subtitle: SharedString::from(sub),
                        selected: Some(i) == self.cur_take,
                    }
                })
                .collect();
            ui.set_takes(ModelRc::new(VecModel::from(take_models)));

            // Overview data
            ui.set_quality_warning(SharedString::from(build_quality_warning(
                &res,
                &self.prefs.lang,
            )));
            ui.set_summary_text(SharedString::from(build_beginner_summary(
                &res,
                &self.prefs.lang,
            )));
            let base_cta = ui_str(li, U_OPEN_COACHING)
                .trim_end_matches(['→', ' ']);
            let cta_suffix = match self.prefs.identity.as_str() {
                "female" => format!(" ({})", desk_str(li, DS_ONB_FEMALE)),
                "male" => format!(" ({})", desk_str(li, DS_ONB_MALE)),
                "nonbinary" => format!(" ({})", desk_str(li, DS_ONB_NB)),
                _ => String::new(),
            };
            ui.set_coaching_cta_label(SharedString::from(format!(
                "{base_cta}{cta_suffix} →"
            )));
            ui.set_pillars(build_pillars_model(
                &res,
                &self.prefs.lang,
                &self.prefs.expl,
                &self.prefs.identity,
            ));
            ui.set_observations_text(SharedString::from(build_observations(
                &res,
                &self.prefs.lang,
            )));

            // Coaching data
            let goal_h = match self.prefs.identity.as_str() {
                "female" => ui_str(li, U_GOAL_F),
                "male" => ui_str(li, U_GOAL_M),
                "nonbinary" => ui_str(li, U_GOAL_NB),
                _ => "",
            };
            ui.set_goal_heading(SharedString::from(goal_h));
            let (raw_c, model_c) = build_coaching_model(&res, &self.prefs.identity, &self.prefs.lang);
            self.coach_items = raw_c;
            ui.set_coach_items(model_c);

            // Pitch & Resonance KPIs
            ui.set_pitch_kpis(build_pitch_kpis(&res, &self.prefs.lang));
            ui.set_res_kpis(build_res_kpis(&res, &self.prefs.lang));

            // Details data
            ui.set_analyzed_date(SharedString::from(if self.analysis_date.is_empty() {
                "--"
            } else {
                self.analysis_date.as_str()
            }));
            let playing = self.audio.is_playing();
            let (qr, mr, seg_vm) = build_details_models(
                &res,
                &self.prefs.lang,
                self.proc_ms,
                self.play_pos_s,
                playing,
            );
            self.last_active_seg = if playing {
                res.segments
                    .iter()
                    .position(|sg| self.play_pos_s >= sg.t_start && self.play_pos_s < sg.t_end)
            } else {
                None
            };
            self.segment_model = Some(Rc::clone(&seg_vm));
            ui.set_quality_rows(qr);
            ui.set_metric_rows(mr);
            ui.set_segments(ModelRc::from(seg_vm));

            // Render active charts & waveform scrubber
            self.sync_playback_visuals(ui, true);
            self.render_radar_to_ui(ui);
            self.render_pitch_timeline_to_ui(ui);
            self.render_pitch_hist_to_ui(ui);
            self.render_vowel_to_ui(ui);
            self.render_vtl_to_ui(ui);
        }
    }

    pub fn notify_identity_changed(&mut self, id: &str) {
        let li = lang_idx(&self.prefs.lang);
        let lbl = match id {
            "female" => Some(desk_str(li, DS_ONB_FEMALE)),
            "male" => Some(desk_str(li, DS_ONB_MALE)),
            "nonbinary" => Some(desk_str(li, DS_ONB_NB)),
            _ => None,
        };
        if let Some(l) = lbl {
            self.set_toast(
                fmt_c_template(desk_str(li, DS_GOAL_TOAST_FMT), &[FmtArg::Str(l)]),
                false,
                2200,
            );
        }
    }

    pub fn notify_expl_changed(&mut self) {
        let li = lang_idx(&self.prefs.lang);
        let lbl = match self.prefs.expl.as_str() {
            "beginner" => ui_str(li, vga_core::U_EXPL_BEG),
            "expert" => ui_str(li, vga_core::U_EXPL_EXP),
            _ => ui_str(li, vga_core::U_EXPL_COMB),
        };
        self.set_toast(
            format!("{}: {lbl}", desk_str(li, DS_MODE_TOAST)),
            false,
            2200,
        );
    }

    pub fn reset_defaults(&mut self, ui: &AppWindow) {
        let prev_gate = self.prefs.gate_idx;
        let was_confirmed = self.prefs.identity_confirmed;
        self.prefs = DesktopPrefs {
            identity_confirmed: was_confirmed,
            ..DesktopPrefs::default()
        };
        self.mic_dev_idx = 0;
        self.out_dev_idx = 0;
        self.refresh_devices();
        self.refresh_active_drill();
        self.audio.set_boost_live(self.prefs.auto_boost);
        platform::save_prefs(&self.prefs);
        let li = lang_idx(&self.prefs.lang);
        self.set_toast(desk_str(li, DS_RESET_TOAST), false, 2600);
        if prev_gate != self.prefs.gate_idx && self.mode == 1 && self.result.is_some() {
            self.spawn_reanalyze_with_gate(ui);
        }
        self.sync_to_ui(ui);
    }
}
