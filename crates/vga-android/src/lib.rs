//! Voice Gender & Acoustic Analyzer v2.1.0 — Rust + Slint Android Studio (`libvga_native.so`)
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice)
//!
//! Runs the exact shared mobile-adaptive Slint UI (`../vga-desktop/ui/app.slint`), `vga-core` DSP,
//! `vga-charts` HiDPI Skia/Parley charts & 1400x1540 PNG Report Card renderer, and `vga-app`
//! session/take-ring/prefs logic directly on Android via Skia OpenGL + `android-activity 0.6`.

pub mod bridge;
mod ui_model;

slint::include_modules!();

#[cfg(target_os = "android")]
mod android_app {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::rc::Rc;
    use std::sync::atomic::Ordering;
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    use slint::android::android_activity::{MainEvent, PollEvent};
    use slint::android::AndroidApp;
    use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
    use vga_app::prefs::{capture_local_datetime, DesktopPrefs};
    use vga_app::session::{
        build_export_wav_bytes, build_observations, build_quality_warning, can_reanalyze_with_gate,
        compact_filename, compute_take_deltas, cycle_goal, snap_zero, SessionTake, TakeRing,
    };
    use vga_app::LIVE_SR;
    use vga_charts::{
        composite_pitch_histogram_overlay, composite_pitch_timeline_overlay,
        composite_radar_overlay, composite_vowel_space_overlay, composite_vtl_ladder_overlay,
        composite_waveform_scrubber_overlay, render_live_charts_scaled,
        render_pitch_histogram_base, render_pitch_timeline_base, render_radar_base,
        render_report_card_png, render_vowel_space_base, render_vtl_ladder_base,
        render_waveform_scrubber_base, render_welcome_wave_scaled, LiveHistoryPoint,
        PitchHistogramBase, PitchTimelineBase, RadarBase, VowelSpaceBase, VtlLadderBase,
        WaveformScrubberBase,
    };
    use vga_core::{
        analyze_audio, build_beginner_summary, build_coaching, build_playable_pcm16_pair,
        clamp_f64, decode_owned_bytes, denoise_live_pcm_f32, desk_str, eval_live_buffer,
        fmt_c_template, fmt_mm_ss_tenths, format_json, format_markdown_ex, get_passage_body,
        get_passage_title, hz_to_note, lang_idx, prepare_audio_from_pcm, tr_conf, tr_verdict,
        ui_str, AudioData, CoachItem, FmtArg, LiveSnapshot, VgaResult, DS_GOAL_LBL,
        DS_GOAL_TOAST_FMT, DS_LIVE_PITCH, DS_LIVE_RES, DS_MODE_TOAST, DS_ONB_FEMALE, DS_ONB_MALE,
        DS_ONB_NB, DS_RESET_TOAST, DS_SIG_GOOD, DS_SIG_HOT, DS_SIG_LOW, DS_SIG_READY,
        DS_SIG_SILENT, DS_TAKE_CHIP_FMT, DS_TAKE_TOAST_FMT, U_AUTOSTOP_FMT, U_ELAPSED_WORD,
        U_GOAL_F, U_GOAL_M, U_GOAL_NB, U_LISTENING, U_LIVE_RECORD, U_LIVE_WAIT, U_OPEN_COACHING,
        U_SHORT_REC, U_TOAST_NEED_AUDIO, U_TOAST_REANALYZING, U_TOAST_SAVED_AUD, U_TOAST_SAVED_IMG,
        U_TOAST_SAVED_JSON, U_TOAST_SAVED_TXT, U_TOAST_SAVE_ERR, U_VOICED_WORD, VGA_LANG_CODES,
        VGA_LANG_NAMES,
    };

    use crate::bridge::{drain_events, live_capture_shared, AndroidEvent, AndroidHost};
    use crate::ui_model::{
        build_coaching_model, build_details_models, build_lang_model, build_pillars_model,
        build_pitch_kpis, build_prompt_model, build_res_kpis, build_ui_strings,
        rendered_to_slint_image, studio_icon_image,
    };
    use crate::{AppWindow, SegmentRow, TakeItem, Theme};

    enum AnalysisOutcome {
        Ok(Box<AnalysisOk>),
        FallbackMediaCodec(String),
        Err(String),
    }

    struct AnalysisOk {
        res: Arc<VgaResult>,
        audio: Option<AudioData>,
        pcm_raw: Option<Arc<Vec<i16>>>,
        pcm_boost: Option<Arc<Vec<i16>>>,
        proc_ms: f64,
        date_str: String,
        stamp_str: String,
        is_reanalysis: bool,
        cached_name: String,
        cached_path: String,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    struct ChartCacheKey {
        res_gen: u64,
        dark: bool,
        li: usize,
        goal_mode: i32,
        scale_bits: u32,
        narrow: bool,
    }

    #[derive(Default)]
    struct ChartCache {
        key: Option<ChartCacheKey>,
        scrubber: Option<WaveformScrubberBase>,
        radar: Option<RadarBase>,
        timeline: Option<PitchTimelineBase>,
        hist: Option<PitchHistogramBase>,
        vowel: Option<VowelSpaceBase>,
        vtl: Option<VtlLadderBase>,
    }

    impl ChartCache {
        fn invalidate_if_needed(&mut self, next: ChartCacheKey) {
            if self.key != Some(next) {
                self.key = Some(next);
                self.scrubber = None;
                self.radar = None;
                self.timeline = None;
                self.hist = None;
                self.vowel = None;
                self.vtl = None;
            }
        }
    }

    struct AndroidState {
        host: Arc<AndroidHost>,
        prefs: DesktopPrefs,
        mode: i32,
        active_tab: i32,
        analyzing: bool,
        reanalyze_pending: bool,
        pending_uri: Option<String>,

        result: Option<Arc<VgaResult>>,
        result_gen: u64,
        proc_ms: f64,
        analysis_date: String,
        analysis_stamp: String,
        pcm_raw: Option<Arc<Vec<i16>>>,
        pcm_boost: Option<Arc<Vec<i16>>>,
        pcm_sr: u32,
        play_pos_s: f64,
        is_playing: bool,
        last_play_seq: u64,
        last_live_seq: u64,

        cached_audio: Option<Arc<AudioData>>,
        cached_from_take_pcm: bool,
        cached_name: String,
        cached_path: String,
        take_ring: TakeRing,
        coach_items: Vec<CoachItem>,
        active_drill: Option<CoachItem>,
        segment_model: Option<Rc<VecModel<SegmentRow>>>,
        last_active_seg: Option<usize>,
        last_timeline_draw: Option<Instant>,
        charts: ChartCache,

        live_active: bool,
        live_snap: LiveSnapshot,
        live_hist: VecDeque<LiveHistoryPoint>,
        live_voiced_s: f64,
        live_last_elapsed_s: f64,
        display_rms: f64,
        display_peak: f64,

        timeline_plot_x: f32,
        timeline_plot_w: f32,
        timeline_tmax: f64,
        timeline_scrubbing: bool,
        radar_axis: Option<usize>,
        hover_scrubber_x: Option<f32>,
        hover_radar: Option<(f32, f32)>,
        hover_timeline: Option<(f32, f32)>,
        hover_hist: Option<(f32, f32)>,
        hover_vowel: Option<(f32, f32)>,
        hover_vtl: Option<(f32, f32)>,
        last_viewport: Option<(bool, u32)>,

        anim_phase: f64,
        anim_result_t: f64,
        surface_visible: bool,
        toast_msg: String,
        toast_is_err: bool,
        toast_until: Option<Instant>,
        toast_dirty: bool,
        copied_until: Option<Instant>,
        worker_rx: Option<mpsc::Receiver<AnalysisOutcome>>,
    }

    impl AndroidState {
        fn new(host: Arc<AndroidHost>, prefs: DesktopPrefs) -> Self {
            Self {
                host,
                prefs,
                mode: 0,
                active_tab: 0,
                analyzing: false,
                reanalyze_pending: false,
                pending_uri: None,
                result: None,
                result_gen: 0,
                proc_ms: 0.0,
                analysis_date: String::new(),
                analysis_stamp: String::new(),
                pcm_raw: None,
                pcm_boost: None,
                pcm_sr: LIVE_SR,
                play_pos_s: 0.0,
                is_playing: false,
                last_play_seq: 0,
                last_live_seq: 0,
                cached_audio: None,
                cached_from_take_pcm: false,
                cached_name: String::new(),
                cached_path: String::new(),
                take_ring: TakeRing::default(),
                coach_items: Vec::new(),
                active_drill: None,
                segment_model: None,
                last_active_seg: None,
                last_timeline_draw: None,
                charts: ChartCache::default(),
                live_active: false,
                live_snap: LiveSnapshot::default(),
                live_hist: VecDeque::with_capacity(240),
                live_voiced_s: 0.0,
                live_last_elapsed_s: 0.0,
                display_rms: 0.0,
                display_peak: 0.0,
                timeline_plot_x: 58.0,
                timeline_plot_w: 440.0,
                timeline_tmax: 3.0,
                timeline_scrubbing: false,
                radar_axis: None,
                hover_scrubber_x: None,
                hover_radar: None,
                hover_timeline: None,
                hover_hist: None,
                hover_vowel: None,
                hover_vtl: None,
                last_viewport: None,
                anim_phase: 0.0,
                anim_result_t: 1.0,
                surface_visible: false,
                toast_msg: String::new(),
                toast_is_err: false,
                toast_until: None,
                toast_dirty: false,
                copied_until: None,
                worker_rx: None,
            }
        }

        fn save_prefs(&self) {
            self.host.save_prefs_ini(&self.prefs.serialize_ini());
        }

        fn set_result_arc(&mut self, res: Arc<VgaResult>) {
            self.result = Some(res);
            self.result_gen = self.result_gen.wrapping_add(1);
        }

        fn chart_scale(&self, ui: &AppWindow) -> f32 {
            let sf = ui.window().scale_factor();
            if sf.is_finite() && sf >= 1.0 {
                sf.clamp(1.0, 3.0)
            } else {
                2.0
            }
        }

        fn is_narrow(&self, ui: &AppWindow) -> bool {
            let sf = ui.window().scale_factor();
            let raw_sf = if sf.is_finite() && sf > 0.0 { sf } else { 2.0 };
            let log_w = ui.window().size().width as f32 / raw_sf;
            log_w <= 0.0 || log_w < 680.0
        }

        fn ensure_timeline_ready(&mut self, ui: &AppWindow) {
            let _ = self.ensure_chart_cache(ui);
            if self.charts.timeline.is_none() && self.result.is_some() {
                self.render_pitch_timeline_to_ui(ui);
            }
        }

        fn timeline_dims(&self, ui: &AppWindow) -> (u32, u32) {
            if self.is_narrow(ui) { (540, 270) } else { (1140, 340) }
        }

        fn hist_dims(&self, ui: &AppWindow) -> (u32, u32) {
            if self.is_narrow(ui) { (540, 230) } else { (1140, 290) }
        }

        fn scrubber_dims(&self, ui: &AppWindow) -> (u32, u32) {
            if self.is_narrow(ui) { (320, 34) } else { (640, 34) }
        }

        fn ensure_chart_cache(&mut self, ui: &AppWindow) -> f32 {
            let scale = self.chart_scale(ui);
            let key = ChartCacheKey {
                res_gen: self.result_gen,
                dark: self.prefs.dark,
                li: lang_idx(&self.prefs.lang),
                goal_mode: self.goal_mode_code(),
                scale_bits: (scale * 100.0).round() as u32,
                narrow: self.is_narrow(ui),
            };
            self.charts.invalidate_if_needed(key);
            scale
        }

        fn goal_mode_code(&self) -> i32 {
            match self.prefs.identity.as_str() {
                "female" => 1,
                "male" => 2,
                "nonbinary" => 3,
                _ => 0,
            }
        }

        fn total_dur_s(&self) -> f64 {
            if let Some(ref raw) = self.pcm_raw {
                if !raw.is_empty() && self.pcm_sr > 0 {
                    return raw.len() as f64 / self.pcm_sr as f64;
                }
            }
            self.result.as_ref().map(|r| r.analyzed_duration_s).unwrap_or(0.0)
        }

        fn set_toast(&mut self, msg: impl Into<String>, is_err: bool, dur_ms: u64) {
            self.toast_msg = msg.into();
            self.toast_is_err = is_err;
            self.toast_until = if self.toast_msg.is_empty() {
                None
            } else {
                Some(Instant::now() + Duration::from_millis(dur_ms))
            };
            self.toast_dirty = true;
        }

        fn clear_hovers(&mut self) {
            self.hover_scrubber_x = None;
            self.hover_radar = None;
            self.radar_axis = None;
            self.hover_timeline = None;
            self.timeline_scrubbing = false;
            self.hover_hist = None;
            self.hover_vowel = None;
            self.hover_vtl = None;
        }

        fn clear_live_capture(&mut self) {
            let cap = live_capture_shared();
            cap.active.store(false, Ordering::Release);
            cap.reset();
            self.live_active = false;
            self.live_hist.clear();
            self.live_snap = LiveSnapshot::default();
            self.live_voiced_s = 0.0;
            self.live_last_elapsed_s = 0.0;
            self.display_rms = 0.0;
            self.display_peak = 0.0;
        }

        fn refresh_active_drill(&mut self) {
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

        fn spawn_analyze_bytes(&mut self, filename: String, uri_str: String, bytes: Vec<u8>, ui: &AppWindow) {
            if self.worker_rx.is_some() {
                return;
            }
            self.stop_playback_now();
            if self.live_active {
                self.host.stop_live_mic();
                self.clear_live_capture();
            }
            self.analyzing = true;
            ui.set_is_analyzing(true);
            let gate = self.prefs.gate_multiplier();
            let (tx, rx) = mpsc::channel();
            self.worker_rx = Some(rx);

            std::thread::spawn(move || {
                let t0 = Instant::now();
                let outcome = match decode_owned_bytes(bytes, &filename) {
                    Err(e) if e.is_unsupported_container() && !uri_str.is_empty() => {
                        AnalysisOutcome::FallbackMediaCodec(uri_str)
                    }
                    Err(e) => AnalysisOutcome::Err(e.to_string()),
                    Ok(audio) => match analyze_audio(&audio, &filename, &filename, gate) {
                        Err(e) => AnalysisOutcome::Err(e.to_string()),
                        Ok(res) => {
                            let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                                Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                                _ => (None, None),
                            };
                            let (date_str, stamp_str) = capture_local_datetime();
                            AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                res: Arc::new(res),
                                audio: Some(audio),
                                pcm_raw,
                                pcm_boost,
                                proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                                date_str,
                                stamp_str,
                                is_reanalysis: false,
                                cached_name: filename.clone(),
                                cached_path: filename,
                            }))
                        }
                    },
                };
                let _ = tx.send(outcome);
            });
        }

        #[allow(clippy::too_many_arguments)]
        fn spawn_analyze_pcm(
            &mut self,
            filename: String,
            pcm: Vec<f32>,
            sr: u32,
            ch: u32,
            bit_rate: u32,
            total_dur_s: f64,
            fmt_name: String,
            codec_name: String,
            ui: &AppWindow,
        ) {
            if self.worker_rx.is_some() {
                return;
            }
            self.stop_playback_now();
            if self.live_active {
                self.host.stop_live_mic();
                self.clear_live_capture();
            }
            self.analyzing = true;
            ui.set_is_analyzing(true);
            let gate = self.prefs.gate_multiplier();
            let (tx, rx) = mpsc::channel();
            self.worker_rx = Some(rx);

            std::thread::spawn(move || {
                let t0 = Instant::now();
                let dur = if total_dur_s > 0.0 {
                    total_dur_s
                } else {
                    pcm.len() as f64 / sr.max(1) as f64
                };
                let outcome = match prepare_audio_from_pcm(
                    &pcm, sr, ch, bit_rate, dur, &fmt_name, &codec_name,
                ) {
                    Err(e) => AnalysisOutcome::Err(e.to_string()),
                    Ok(audio) => match analyze_audio(&audio, &filename, &filename, gate) {
                        Err(e) => AnalysisOutcome::Err(e.to_string()),
                        Ok(res) => {
                            let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                                Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                                _ => (None, None),
                            };
                            let (date_str, stamp_str) = capture_local_datetime();
                            AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                res: Arc::new(res),
                                audio: Some(audio),
                                pcm_raw,
                                pcm_boost,
                                proc_ms: t0.elapsed().as_secs_f64() * 1000.0,
                                date_str,
                                stamp_str,
                                is_reanalysis: false,
                                cached_name: filename.clone(),
                                cached_path: filename,
                            }))
                        }
                    },
                };
                let _ = tx.send(outcome);
            });
        }

        fn spawn_analyze_live(&mut self, ui: &AppWindow) {
            if self.analyzing {
                return;
            }
            self.host.stop_live_mic();
            let cap = live_capture_shared();
            cap.active.store(false, Ordering::Release);
            self.live_active = false;
            let mut pcm = cap.clone_all_pcm();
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
                let outcome = match prepare_audio_from_pcm(
                    &pcm, LIVE_SR, 1, LIVE_SR * 16, dur_s, "wav", codec,
                ) {
                    Err(e) => AnalysisOutcome::Err(e.to_string()),
                    Ok(audio) => {
                        let (date_str, stamp_str) = capture_local_datetime();
                        let fname = format!("live_recording_{stamp_str}.wav");
                        match analyze_audio(&audio, &fname, &fname, gate) {
                            Err(e) => AnalysisOutcome::Err(e.to_string()),
                            Ok(mut res) => {
                                if live_dn {
                                    res.noise_reduced = true;
                                }
                                let (pcm_raw, pcm_boost) = match build_playable_pcm16_pair(&audio, 90) {
                                    Some((r, b)) if !r.is_empty() => (Some(Arc::new(r)), Some(Arc::new(b))),
                                    _ => (None, None),
                                };
                                AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                    res: Arc::new(res),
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

        fn spawn_reanalyze_with_gate(&mut self, ui: &AppWindow) {
            if self.analyzing || self.live_active {
                self.reanalyze_pending = true;
                return;
            }
            if !can_reanalyze_with_gate(
                self.cached_audio.as_deref(),
                self.cached_from_take_pcm,
                self.pcm_raw.as_deref().map(|v| v.as_slice()),
            ) {
                return;
            }
            self.stop_playback_now();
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
                    prepare_audio_from_pcm(&f32s, sr, 1, sr * 16, dur_s, "wav", codec)
                        .map(Arc::new)
                        .map_err(String::from)
                } else {
                    Err("No cached audio available.".to_string())
                };
                let outcome = match prepared {
                    Err(e) => AnalysisOutcome::Err(e),
                    Ok(audio) => match analyze_audio(&audio, &cached_name, &cached_path, gate) {
                        Err(e) => AnalysisOutcome::Err(e.to_string()),
                        Ok(mut res) => {
                            if prev_dn || audio.codec == "pcm_live_dn" {
                                res.noise_reduced = true;
                            }
                            let (date_str, stamp_str) = capture_local_datetime();
                            AnalysisOutcome::Ok(Box::new(AnalysisOk {
                                res: Arc::new(res),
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

        fn stop_playback_now(&mut self) {
            if self.is_playing || self.host.is_playback_active() {
                self.host.stop_playback();
                self.is_playing = false;
            }
        }

        fn active_pcm_slice(&self) -> Option<&[i16]> {
            if self.prefs.auto_boost {
                self.pcm_boost.as_deref().map(|v| v.as_slice())
            } else {
                self.pcm_raw.as_deref().map(|v| v.as_slice())
            }
        }

        fn toggle_playback(&mut self, ui: &AppWindow) {
            if self.analyzing {
                return;
            }
            if self.is_playing && self.host.is_playback_active() {
                let cur = self.host.playback_pos_sec();
                let tot = self.total_dur_s();
                self.stop_playback_now();
                self.play_pos_s = if cur > 0.02 && cur < tot - 0.08 { cur } else { 0.0 };
            } else {
                self.is_playing = false;
                if let Some(pcm) = self.active_pcm_slice() {
                    let tot = self.total_dur_s();
                    let start_s = if self.play_pos_s > 0.02 && self.play_pos_s < tot - 0.08 {
                        self.play_pos_s
                    } else {
                        0.0
                    };
                    if let Some(seq) = self.host.start_playback(pcm, self.pcm_sr, start_s) {
                        self.last_play_seq = seq;
                        self.is_playing = true;
                    }
                }
            }
            self.sync_playback_visuals(ui, true);
        }

        fn seek_to_sec(&mut self, target_sec: f64, is_drag: bool, ui: &AppWindow) {
            if self.analyzing || self.pcm_raw.is_none() {
                return;
            }
            let tot = self.total_dur_s();
            if tot <= 0.02 {
                return;
            }
            let cl_s = clamp_f64(target_sec, 0.0, (tot - 0.02).max(0.0));
            self.play_pos_s = cl_s;
            if self.is_playing && self.host.is_playback_active() {
                self.host.seek_playback(cl_s);
            } else {
                self.is_playing = false;
                if !is_drag {
                    if let Some(pcm) = self.active_pcm_slice() {
                        if let Some(seq) = self.host.start_playback(pcm, self.pcm_sr, cl_s) {
                            self.last_play_seq = seq;
                            self.is_playing = true;
                        }
                    }
                }
            }
            self.sync_playback_visuals(ui, true);
        }

        fn start_live(&mut self, ui: &AppWindow) {
            self.stop_playback_now();
            self.clear_hovers();
            self.clear_live_capture();
            let cap = live_capture_shared();
            cap.active.store(true, Ordering::Release);
            self.live_active = true;
            self.mode = 2;
            match self.host.start_live_mic(0) {
                Some(seq) => {
                    self.last_live_seq = seq;
                }
                None => {
                    self.clear_live_capture();
                }
            }
            self.sync_to_ui(ui);
        }

        fn cancel_or_leave_live(&mut self, ui: &AppWindow) {
            if self.live_active {
                self.host.stop_live_mic();
                self.clear_live_capture();
                self.sync_to_ui(ui);
                return;
            }
            self.clear_live_capture();
            self.clear_hovers();
            self.mode = if self.result.is_some() { 1 } else { 0 };
            self.sync_to_ui(ui);
        }

        fn select_take(&mut self, idx: usize, ui: &AppWindow) {
            if self.mode != 1
                || self.live_active
                || idx >= self.take_ring.len()
                || self.analyzing
                || Some(idx) == self.take_ring.current
            {
                return;
            }
            self.stop_playback_now();
            self.clear_hovers();
            let Some(tk) = self.take_ring.get(idx).cloned() else {
                return;
            };
            self.set_result_arc(Arc::clone(&tk.res));
            self.proc_ms = tk.proc_ms;
            self.analysis_date = tk.analysis_date;
            self.analysis_stamp = tk.analysis_stamp;
            self.cached_audio = tk.cached_audio;
            self.cached_from_take_pcm = self.cached_audio.is_none();
            self.pcm_raw = tk.pcm_raw;
            self.pcm_boost = tk.pcm_boost;
            self.pcm_sr = tk.sr;
            self.play_pos_s = 0.0;
            self.take_ring.current = Some(idx);
            self.cached_name = tk.res.filename.clone();
            self.cached_path = tk.res.filepath.clone();
            self.refresh_active_drill();

            let li = lang_idx(&self.prefs.lang);
            let msg = fmt_c_template(
                desk_str(li, DS_TAKE_TOAST_FMT),
                &[
                    FmtArg::Int((idx + 1) as i64),
                    FmtArg::Int(self.take_ring.len() as i64),
                    FmtArg::Str(&compact_filename(&self.cached_name, 30)),
                ],
            );
            self.set_toast(msg, false, 2400);
            self.sync_to_ui(ui);
        }

        fn export_file(&mut self, kind: u8, ui: &AppWindow) {
            let li = lang_idx(&self.prefs.lang);
            let stamp = if self.analysis_stamp.is_empty() {
                capture_local_datetime().1
            } else {
                self.analysis_stamp.clone()
            };
            let err_msg = ui_str(li, U_TOAST_SAVE_ERR).to_string();
            let share_mode = ui.get_export_share_mode();
            let share_title = vga_core::ext_str(li, vga_core::X_AND_SHARE);
            let dispatch = |host: &AndroidHost, data: &[u8], fname: &str, mime: &str, ok_msg: &str| {
                if share_mode {
                    host.share_export(data, fname, mime, share_title, &err_msg);
                } else {
                    host.save_export(data, fname, mime, ok_msg, &err_msg);
                }
            };
            match kind {
                0 => {
                    let cap = live_capture_shared();
                    let prefer_live = self.mode == 2 && cap.len() >= 4410;
                    let live_pcm = if prefer_live || self.pcm_raw.is_none() {
                        cap.clone_all_pcm()
                    } else {
                        Vec::new()
                    };
                    if let Some(wav) = build_export_wav_bytes(
                        prefer_live,
                        &live_pcm,
                        self.pcm_raw.as_deref().map(|v| v.as_slice()),
                        self.pcm_boost.as_deref().map(|v| v.as_slice()),
                        self.pcm_sr,
                        self.prefs.auto_boost,
                    ) {
                        dispatch(
                            &self.host,
                            &wav,
                            &format!("voice_recording_{stamp}.wav"),
                            "audio/wav",
                            ui_str(li, U_TOAST_SAVED_AUD),
                        );
                    } else {
                        self.set_toast(ui_str(li, U_TOAST_NEED_AUDIO), true, 3200);
                    }
                }
                1 => {
                    if let Some(ref res) = self.result {
                        if let Some(png) = render_report_card_png(
                            res,
                            &self.prefs.identity,
                            &self.prefs.lang,
                            &self.prefs.expl,
                            &self.analysis_date,
                            self.prefs.dark,
                        ) {
                            dispatch(
                                &self.host,
                                &png,
                                &format!("voice_report_{stamp}.png"),
                                "image/png",
                                ui_str(li, U_TOAST_SAVED_IMG),
                            );
                        } else {
                            self.set_toast(err_msg, true, 3500);
                        }
                    }
                }
                2 => {
                    if let Some(ref res) = self.result {
                        let md = format_markdown_ex(
                            res,
                            &self.prefs.lang,
                            &self.prefs.expl,
                            &self.prefs.identity,
                            self.proc_ms,
                            &self.analysis_date,
                        );
                        dispatch(
                            &self.host,
                            md.as_bytes(),
                            &format!("voice_report_{stamp}.md"),
                            "text/markdown",
                            ui_str(li, U_TOAST_SAVED_TXT),
                        );
                    }
                }
                _ => {
                    if let Some(ref res) = self.result {
                        let js = format_json(
                            res,
                            &self.prefs.lang,
                            &self.prefs.expl,
                            &self.prefs.identity,
                            self.proc_ms,
                            true,
                        );
                        dispatch(
                            &self.host,
                            js.as_bytes(),
                            &format!("voice_report_{stamp}.json"),
                            "application/json",
                            ui_str(li, U_TOAST_SAVED_JSON),
                        );
                    }
                }
            }
            self.sync_to_ui(ui);
        }

        fn render_scrubber_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let (sw, sh) = self.scrubber_dims(ui);
            let tot = self.total_dur_s();
            let base = self.charts.scrubber.get_or_insert_with(|| {
                render_waveform_scrubber_base(&res, sw, sh, scale, self.prefs.dark, tot)
            });
            let img = composite_waveform_scrubber_overlay(
                base,
                &res,
                self.play_pos_s,
                self.is_playing,
                self.hover_scrubber_x,
            );
            ui.set_waveform_image(rendered_to_slint_image(img));
        }

        fn render_radar_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let base = self.charts.radar.get_or_insert_with(|| {
                render_radar_base(
                    &res,
                    &self.prefs.identity,
                    &self.prefs.lang,
                    self.prefs.dark,
                    340,
                    290,
                    scale,
                    false,
                )
            });
            let ease = (1.0 - (1.0 - self.anim_result_t).powi(3)) as f32;
            let (img, axis) =
                composite_radar_overlay(base, &res, &self.prefs.lang, self.hover_radar, ease);
            self.radar_axis = axis;
            ui.set_radar_image(rendered_to_slint_image(img));
        }

        fn render_pitch_timeline_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let (tw, th) = self.timeline_dims(ui);
            let tot = self.total_dur_s();
            let base = self.charts.timeline.get_or_insert_with(|| {
                render_pitch_timeline_base(
                    &res,
                    &self.prefs.lang,
                    self.prefs.dark,
                    tw,
                    th,
                    scale,
                    tot,
                    false,
                )
            });
            self.timeline_plot_x = base.px0;
            self.timeline_plot_w = base.pw;
            self.timeline_tmax = base.t_max;
            let img = composite_pitch_timeline_overlay(
                base,
                &res,
                &self.prefs.lang,
                self.play_pos_s,
                self.is_playing,
                self.hover_timeline,
            );
            self.last_timeline_draw = Some(Instant::now());
            ui.set_pitch_timeline_image(rendered_to_slint_image(img));
        }

        fn render_pitch_hist_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let (hw, hh) = self.hist_dims(ui);
            let base = self.charts.hist.get_or_insert_with(|| {
                render_pitch_histogram_base(
                    &res,
                    &self.prefs.lang,
                    self.prefs.dark,
                    hw,
                    hh,
                    scale,
                    false,
                )
            });
            let img = composite_pitch_histogram_overlay(base, &self.prefs.lang, self.hover_hist);
            ui.set_pitch_hist_image(rendered_to_slint_image(img));
        }

        fn render_vowel_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let base = self.charts.vowel.get_or_insert_with(|| {
                render_vowel_space_base(&res, &self.prefs.lang, self.prefs.dark, 520, 390, scale, false)
            });
            let img = composite_vowel_space_overlay(base, &res, &self.prefs.lang, self.hover_vowel);
            ui.set_vowel_image(rendered_to_slint_image(img));
        }

        fn render_vtl_to_ui(&mut self, ui: &AppWindow) {
            let Some(res) = self.result.clone() else { return };
            let scale = self.ensure_chart_cache(ui);
            let base = self.charts.vtl.get_or_insert_with(|| {
                render_vtl_ladder_base(&res, &self.prefs.lang, self.prefs.dark, 520, 390, scale, false)
            });
            let img = composite_vtl_ladder_overlay(base, &res, &self.prefs.lang, self.hover_vtl);
            ui.set_vtl_image(rendered_to_slint_image(img));
        }

        fn sync_playback_visuals(&mut self, ui: &AppWindow, force_timeline: bool) {
            let tot = self.total_dur_s();
            ui.set_is_playing(self.is_playing);
            ui.set_play_time_label(SharedString::from(format!(
                "{} / {}",
                fmt_mm_ss_tenths(self.play_pos_s),
                fmt_mm_ss_tenths(tot)
            )));

            if let Some(res) = self.result.clone() {
                self.render_scrubber_to_ui(ui);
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
                    let highlight_active = self.is_playing || self.play_pos_s > 0.001;
                    let new_active = if highlight_active {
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

        fn sync_live_meter(&self, ui: &AppWindow) {
            let li = lang_idx(&self.prefs.lang);
            let db = if self.display_rms > 1e-6 { 20.0 * self.display_rms.log10() } else { -60.0 };
            let pk_db = if self.display_peak > 1e-6 { 20.0 * self.display_peak.log10() } else { -60.0 };
            let lit = (((db + 54.0) / 54.0).clamp(0.0, 1.0) * 24.0).round() as i32;
            let peak = if pk_db > -52.0 {
                ((((pk_db + 54.0) / 54.0).clamp(0.0, 1.0) * 23.0).round() as i32).clamp(0, 23)
            } else {
                -1
            };
            let (st_txt, st_kind) = if !self.live_active {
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
            ui.set_live_active(self.live_active);
            let snap = &self.live_snap;
            if snap.voiced_count > 0 {
                ui.set_live_female_str(SharedString::from(format!("{:.1}%", snap.overall_female_pct)));
                ui.set_live_male_str(SharedString::from(format!("{:.1}%", snap.overall_male_pct)));
            } else {
                ui.set_live_female_str(SharedString::from("--"));
                ui.set_live_male_str(SharedString::from("--"));
            }
            ui.set_live_elapsed_line(SharedString::from(format!(
                "{} {}  ·  {} {:.1}s",
                ui_str(li, U_ELAPSED_WORD),
                fmt_mm_ss_tenths(snap.elapsed_s),
                ui_str(li, U_VOICED_WORD),
                snap.voiced_s,
            )));
            let status_line = if self.live_active && self.prefs.auto_stop_s > 0 {
                let rem = (self.prefs.auto_stop_s as f64 - snap.elapsed_s).max(0.0).ceil() as i64;
                fmt_c_template(ui_str(li, U_AUTOSTOP_FMT), &[FmtArg::Int(rem)])
            } else if self.live_active {
                ui_str(li, U_LISTENING).to_string()
            } else {
                ui_str(li, U_LIVE_WAIT).to_string()
            };
            ui.set_live_status_line(SharedString::from(status_line));

            let pitch_lbl = desk_str(li, DS_LIVE_PITCH).trim_end_matches(':');
            let res_lbl = desk_str(li, DS_LIVE_RES).trim_end_matches(':');
            let f0_show = if snap.cur_f0 > 0.0 { snap.cur_f0 } else { snap.f0_median };
            if f0_show > 0.0 {
                let note = hz_to_note(f0_show);
                ui.set_live_pitch_pill(SharedString::from(format!("{pitch_lbl}: {:.0} Hz ({note})", f0_show)));
            } else {
                ui.set_live_pitch_pill(SharedString::from(format!("{pitch_lbl}: --")));
            }
            if snap.vtl_cm > 0.0 {
                ui.set_live_res_pill(SharedString::from(format!("{res_lbl}: {:.1} cm", snap.vtl_cm)));
            } else {
                ui.set_live_res_pill(SharedString::from(format!("{res_lbl}: --")));
            }
            let goal_pill = match self.prefs.identity.as_str() {
                "female" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_FEMALE)),
                "male" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_MALE)),
                "nonbinary" => format!("● {}: {}", desk_str(li, DS_GOAL_LBL), desk_str(li, DS_ONB_NB)),
                _ => format!("● {}: --", desk_str(li, DS_GOAL_LBL)),
            };
            ui.set_live_goal_pill(SharedString::from(goal_pill));
            self.sync_live_meter(ui);

            let scale = self.chart_scale(ui);
            let (lw, lh) = if self.is_narrow(ui) { (540, 360) } else { (1140, 420) };
            let hist_vec: Vec<LiveHistoryPoint> = self.live_hist.iter().copied().collect();
            let img = render_live_charts_scaled(
                &hist_vec,
                snap,
                &self.prefs.identity,
                &self.prefs.lang,
                self.prefs.dark,
                lw,
                lh,
                scale,
                false,
            );
            ui.set_live_charts_image(rendered_to_slint_image(img));
        }

        fn sync_to_ui(&mut self, ui: &AppWindow) {
            let li = lang_idx(&self.prefs.lang);
            let theme = ui.global::<Theme>();
            theme.set_dark(self.prefs.dark);
            theme.set_scale(1.0);

            ui.set_is_android(true);
            ui.set_s(build_ui_strings(&self.prefs.lang));
            ui.set_mode(self.mode);
            ui.set_active_tab(self.active_tab);
            ui.set_has_result(self.result.is_some());
            ui.set_is_analyzing(self.analyzing);
            ui.set_live_active(self.live_active);
            ui.set_lang_code_upper(SharedString::from(VGA_LANG_CODES[li].to_ascii_uppercase()));
            ui.set_current_lang_name(SharedString::from(VGA_LANG_NAMES[li]));
            ui.set_langs(build_lang_model(&self.prefs.lang));
            ui.set_expl_mode(SharedString::from(self.prefs.expl.as_str()));
            ui.set_identity(SharedString::from(self.prefs.identity.as_str()));
            ui.set_identity_confirmed(self.prefs.identity_confirmed);
            ui.set_goal_mode(self.goal_mode_code());
            ui.set_auto_boost(self.prefs.auto_boost);
            ui.set_auto_stop_s(self.prefs.auto_stop_s);
            ui.set_gate_idx(self.prefs.gate_idx as i32);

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

            let cap = live_capture_shared();
            let live_has = cap.len() >= 4410;
            let live_exp = (self.mode == 2 && live_has) || (self.pcm_raw.is_none() && live_has);
            let can_aud = self.pcm_raw.is_some() || live_has;
            let can_rep = self.result.is_some() && !live_exp;
            ui.set_can_export(!self.analyzing && !self.live_active && (can_aud || can_rep));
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

            if self.mode == 0 {
                let scale = self.chart_scale(ui);
                let wave = render_welcome_wave_scaled(560, 120, scale, self.prefs.dark, self.anim_phase);
                ui.set_welcome_wave_image(rendered_to_slint_image(wave));
            }

            ui.set_prompt_title(SharedString::from(get_passage_title(&self.prefs.lang, self.prefs.prompt_idx)));
            ui.set_prompt_body(SharedString::from(get_passage_body(&self.prefs.lang, self.prefs.prompt_idx)));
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

            if let Some(res) = self.result.clone() {
                ui.set_female_pct_str(SharedString::from(format!("{:.1}%", res.female_pct)));
                ui.set_male_pct_str(SharedString::from(format!("{:.1}%", res.male_pct)));
                ui.set_verdict_text(SharedString::from(tr_verdict(res.scores.verdict_code, &self.prefs.lang)));
                ui.set_verdict_kind(if res.female_pct >= 60.0 { 1 } else if res.male_pct >= 60.0 { 2 } else { 3 });
                ui.set_conf_text(SharedString::from(tr_conf(res.scores.conf_code, &self.prefs.lang)));
                let note = hz_to_note(res.f0_median);
                let vtl_part = if res.vtl_cm > 0.0 { format!(" · VTL {:.1} cm", res.vtl_cm) } else { String::new() };
                ui.set_meta_subtitle(SharedString::from(format!(
                    "{} · F0 {:.0} Hz ({note}){vtl_part} · {} {:.1}s",
                    compact_filename(&res.filename, 26),
                    res.f0_median,
                    ui_str(li, U_VOICED_WORD),
                    res.voiced_duration_s,
                )));
                let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
                let target_pos = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                ui.set_needle_pos((0.5 + (target_pos - 0.5) * ease) as f32);
                ui.set_pillar_anim_t(ease as f32);
                ui.set_has_audio(self.pcm_raw.is_some());

                let n_takes = self.take_ring.len();
                let cur_i = self.take_ring.current.unwrap_or(0);
                ui.set_show_takes_strip(n_takes >= 2);
                ui.set_can_prev_take(n_takes >= 2 && cur_i > 0);
                ui.set_can_next_take(n_takes >= 2 && cur_i + 1 < n_takes);
                ui.set_take_chip_label(SharedString::from(fmt_c_template(
                    desk_str(li, DS_TAKE_CHIP_FMT),
                    &[FmtArg::Int((cur_i + 1) as i64), FmtArg::Int(n_takes as i64)],
                )));

                let prev_res = if n_takes >= 2 && cur_i > 0 {
                    self.take_ring.get(cur_i - 1).map(|t| t.res.as_ref())
                } else {
                    None
                };
                let deltas = compute_take_deltas(&res, prev_res, cur_i, &self.prefs.identity, &self.prefs.lang);
                ui.set_show_ghost(deltas.show_ghost);
                ui.set_ghost_pos(deltas.ghost_pos);
                ui.set_vs_take_label(SharedString::from(deltas.vs_label));
                ui.set_delta_pct_label(SharedString::from(deltas.delta_pct_label));
                ui.set_delta_pct_kind(deltas.delta_pct_kind);
                ui.set_delta_f0_label(SharedString::from(deltas.delta_f0_label));
                ui.set_delta_f0_kind(deltas.delta_f0_kind);
                ui.set_delta_vtl_label(SharedString::from(deltas.delta_vtl_label));
                ui.set_delta_vtl_kind(deltas.delta_vtl_kind);

                let goal_m = self.prefs.identity == "male";
                let take_models: Vec<TakeItem> = self
                    .take_ring
                    .takes
                    .iter()
                    .enumerate()
                    .map(|(i, tk)| {
                        let tr = &tk.res;
                        let dlt_s = if i > 0 {
                            let pr = &self.take_ring.takes[i - 1].res;
                            let d = if goal_m { tr.male_pct - pr.male_pct } else { tr.female_pct - pr.female_pct };
                            format!(" (Δ {:+.1}%)", snap_zero(d, 0.05))
                        } else {
                            String::new()
                        };
                        TakeItem {
                            index: i as i32,
                            num_label: SharedString::from(format!("#{}", i + 1)),
                            filename: SharedString::from(compact_filename(&tr.filename, 30)),
                            subtitle: SharedString::from(format!(
                                "{:.1}% {} · F0 {:.0} Hz{dlt_s}",
                                if goal_m { tr.male_pct } else { tr.female_pct },
                                if goal_m { "M" } else { "F" },
                                tr.f0_median
                            )),
                            selected: Some(i) == self.take_ring.current,
                        }
                    })
                    .collect();
                ui.set_takes(ModelRc::new(VecModel::from(take_models)));

                ui.set_quality_warning(SharedString::from(build_quality_warning(&res, &self.prefs.lang)));
                ui.set_summary_text(SharedString::from(build_beginner_summary(&res, &self.prefs.lang)));
                let base_cta = ui_str(li, U_OPEN_COACHING).trim_end_matches(['→', ' ']);
                let cta_suffix = match self.prefs.identity.as_str() {
                    "female" => format!(" ({})", desk_str(li, DS_ONB_FEMALE)),
                    "male" => format!(" ({})", desk_str(li, DS_ONB_MALE)),
                    "nonbinary" => format!(" ({})", desk_str(li, DS_ONB_NB)),
                    _ => String::new(),
                };
                ui.set_coaching_cta_label(SharedString::from(format!("{base_cta}{cta_suffix} →")));
                ui.set_pillars(build_pillars_model(&res, &self.prefs.lang, &self.prefs.expl, &self.prefs.identity));
                ui.set_observations_text(SharedString::from(build_observations(&res, &self.prefs.lang)));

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

                ui.set_pitch_kpis(build_pitch_kpis(&res, &self.prefs.lang));
                ui.set_res_kpis(build_res_kpis(&res, &self.prefs.lang));
                ui.set_analyzed_date(SharedString::from(if self.analysis_date.is_empty() {
                    "--"
                } else {
                    self.analysis_date.as_str()
                }));
                let highlight_active = self.is_playing || self.play_pos_s > 0.001;
                let (qr, mr, seg_vm) = build_details_models(
                    &res,
                    &self.prefs.lang,
                    self.proc_ms,
                    self.play_pos_s,
                    highlight_active,
                );
                self.last_active_seg = if highlight_active {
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

                self.sync_playback_visuals(ui, true);
                if self.mode == 1 {
                    match self.active_tab {
                        0 => self.render_radar_to_ui(ui),
                        2 => {
                            self.render_pitch_timeline_to_ui(ui);
                            self.render_pitch_hist_to_ui(ui);
                        }
                        3 => {
                            self.render_vowel_to_ui(ui);
                            self.render_vtl_to_ui(ui);
                        }
                        _ => {}
                    }
                }
            }
        }

        fn start_uri_load(&mut self, uri_str: String, ui: &AppWindow) {
            if uri_str.is_empty() {
                return;
            }
            self.stop_playback_now();
            if self.live_active {
                self.host.stop_live_mic();
                self.clear_live_capture();
            }
            ui.set_is_playing(false);
            ui.set_live_active(false);
            ui.set_show_export_menu(false);
            ui.set_show_lang_menu(false);
            ui.set_show_takes_menu(false);
            ui.set_show_prompt_menu(false);
            ui.set_show_settings(false);
            ui.set_show_help(false);
            self.analyzing = true;
            ui.set_is_analyzing(true);
            if !self.host.load_uri_async(&uri_str, false) {
                self.analyzing = false;
                ui.set_is_analyzing(false);
                self.set_toast("Could not start audio loader.", true, 4500);
                self.sync_to_ui(ui);
            }
        }

        fn tick_20ms(&mut self, ui: &AppWindow) {
            let now = Instant::now();
            let mut need_toast = self.toast_dirty;
            self.toast_dirty = false;
            if let Some(until) = self.toast_until {
                if now >= until {
                    self.toast_until = None;
                    self.toast_msg.clear();
                    need_toast = true;
                }
            }
            if let Some(until) = self.copied_until {
                if now >= until {
                    self.copied_until = None;
                    ui.set_copied_flash(false);
                }
            }
            if need_toast {
                ui.set_toast_msg(SharedString::from(self.toast_msg.as_str()));
                ui.set_toast_is_error(self.toast_is_err);
            }

            // Drain events delivered from Android Java OS threads
            for ev in drain_events() {
                match ev {
                    AndroidEvent::UriSelected(uri_str) => {
                        if uri_str.is_empty() {
                            continue;
                        }
                        if self.analyzing || self.worker_rx.is_some() {
                            // Latest-wins queue so intents arriving mid-analysis are never dropped
                            self.pending_uri = Some(uri_str);
                            continue;
                        }
                        self.start_uri_load(uri_str, ui);
                    }
                    AndroidEvent::AudioBytes { filename, uri_str, bytes } => {
                        self.spawn_analyze_bytes(filename, uri_str, bytes, ui);
                    }
                    AndroidEvent::AudioPcm {
                        filename,
                        pcm,
                        sr,
                        ch,
                        bit_rate,
                        total_dur_s,
                        fmt_name,
                        codec_name,
                        ..
                    } => {
                        self.spawn_analyze_pcm(
                            filename, pcm, sr, ch, bit_rate, total_dur_s, fmt_name, codec_name, ui,
                        );
                    }
                    AndroidEvent::AudioError(msg) => {
                        let idle = self.worker_rx.is_none();
                        if idle {
                            self.analyzing = false;
                            ui.set_is_analyzing(false);
                        }
                        self.set_toast(msg, true, 4500);
                        if idle {
                            self.sync_to_ui(ui);
                        }
                    }
                    AndroidEvent::LiveError(msg) => {
                        if self.host.is_live_mic_active() {
                            self.host.stop_live_mic();
                        }
                        self.clear_live_capture();
                        self.set_toast(msg, true, 4500);
                        self.sync_to_ui(ui);
                    }
                    AndroidEvent::ExportResult { ok, msg } => {
                        self.set_toast(msg, !ok, 3200);
                    }
                    AndroidEvent::LifecyclePause(pause_seq) => {
                        let stop_play = pause_seq >= self.last_play_seq;
                        let stop_live = pause_seq >= self.last_live_seq;
                        let mut was_playing = false;
                        if stop_play {
                            was_playing = self.is_playing;
                            self.is_playing = false;
                            if self.host.is_playback_active() {
                                self.host.stop_playback();
                            }
                        }
                        if stop_live && (self.live_active || self.host.is_live_mic_active()) {
                            self.host.stop_live_mic();
                            self.clear_live_capture();
                            self.sync_to_ui(ui);
                        } else if was_playing {
                            self.play_pos_s = self.host.playback_pos_sec().clamp(0.0, self.total_dur_s());
                            self.sync_playback_visuals(ui, true);
                        }
                    }
                }
            }

            // Poll background DSP worker
            let outcome_opt = if let Some(ref rx) = self.worker_rx {
                match rx.try_recv() {
                    Ok(v) => Some(Ok(v)),
                    Err(mpsc::TryRecvError::Empty) => None,
                    Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                }
            } else {
                None
            };
            if let Some(ev) = outcome_opt {
                self.worker_rx = None;
                self.analyzing = false;
                ui.set_is_analyzing(false);
                match ev {
                    Ok(AnalysisOutcome::FallbackMediaCodec(uri_str)) => {
                        self.analyzing = true;
                        ui.set_is_analyzing(true);
                        if !self.host.load_uri_async(&uri_str, true) {
                            self.analyzing = false;
                            ui.set_is_analyzing(false);
                            self.set_toast("Could not start Android MediaCodec decoder.", true, 4500);
                            self.sync_to_ui(ui);
                        }
                    }
                    Ok(AnalysisOutcome::Ok(ok_box)) => {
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
                            self.clear_live_capture();
                        } else if self.analysis_date.is_empty() {
                            self.analysis_date = date_str;
                            self.analysis_stamp = stamp_str;
                        }
                        self.proc_ms = proc_ms;
                        self.set_result_arc(Arc::clone(&res));
                        if is_reanalysis {
                            self.refresh_active_drill();
                            self.take_ring.update_current_result(res, proc_ms);
                        } else {
                            self.take_ring.push_take(SessionTake {
                                res,
                                proc_ms,
                                analysis_date: self.analysis_date.clone(),
                                analysis_stamp: self.analysis_stamp.clone(),
                                cached_audio: self.cached_audio.clone(),
                                pcm_raw: self.pcm_raw.clone(),
                                pcm_boost: self.pcm_boost.clone(),
                                sr: self.pcm_sr,
                            });
                            self.mode = 1;
                            ui.set_show_export_menu(false);
                            ui.set_show_lang_menu(false);
                            ui.set_show_takes_menu(false);
                            ui.set_show_prompt_menu(false);
                            ui.invoke_scroll_content_top();
                        }
                        self.clear_hovers();
                        self.anim_result_t = if is_reanalysis { 1.0 } else { 0.0 };
                        self.sync_to_ui(ui);
                    }
                    Ok(AnalysisOutcome::Err(e)) => {
                        self.set_toast(e, true, 5000);
                        self.sync_to_ui(ui);
                    }
                    Err(()) => {
                        self.set_toast("Analysis worker interrupted.", true, 4000);
                        self.sync_to_ui(ui);
                    }
                }
            }

            if !self.analyzing && self.worker_rx.is_none() {
                if let Some(next_uri) = self.pending_uri.take() {
                    self.reanalyze_pending = false;
                    self.start_uri_load(next_uri, ui);
                }
            }

            if self.reanalyze_pending && !self.analyzing && !self.live_active && self.mode == 1 {
                self.reanalyze_pending = false;
                self.spawn_reanalyze_with_gate(ui);
            }

            if self.surface_visible
                && self.mode == 0
                && !ui.get_show_settings()
                && !ui.get_show_help()
                && !ui.get_show_onboarding()
            {
                self.anim_phase += 0.045;
                let scale = self.chart_scale(ui);
                let wave = render_welcome_wave_scaled(560, 120, scale, self.prefs.dark, self.anim_phase);
                ui.set_welcome_wave_image(rendered_to_slint_image(wave));
            }

            if self.surface_visible && self.mode == 1 && self.anim_result_t < 1.0 {
                self.anim_result_t = (self.anim_result_t + 0.08).min(1.0);
                let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
                if let Some(ref res) = self.result {
                    let target = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                    ui.set_needle_pos((0.5 + (target - 0.5) * ease) as f32);
                    ui.set_pillar_anim_t(ease as f32);
                }
                if self.active_tab == 0 {
                    self.render_radar_to_ui(ui);
                }
            }

            // Detect orientation / foldable / split-screen viewport or DPI scale changes and redraw charts
            if ui.window().size().width > 0 {
                let vp = (self.is_narrow(ui), (self.chart_scale(ui) * 100.0).round() as u32);
                if self.last_viewport != Some(vp) {
                    self.last_viewport = Some(vp);
                    self.charts.key = None;
                    match self.mode {
                        0 => {
                            let scale = self.chart_scale(ui);
                            let wave = render_welcome_wave_scaled(560, 120, scale, self.prefs.dark, self.anim_phase);
                            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
                        }
                        1 if self.result.is_some() => {
                            self.render_scrubber_to_ui(ui);
                            match self.active_tab {
                                0 => self.render_radar_to_ui(ui),
                                2 => {
                                    self.render_pitch_timeline_to_ui(ui);
                                    self.render_pitch_hist_to_ui(ui);
                                }
                                3 => {
                                    self.render_vowel_to_ui(ui);
                                    self.render_vtl_to_ui(ui);
                                }
                                _ => {}
                            }
                        }
                        2 => self.sync_live_views(ui),
                        _ => {}
                    }
                }
            }

            if self.mode == 1 && self.is_playing {
                if self.host.is_playback_active() {
                    self.play_pos_s = self.host.playback_pos_sec();
                    self.sync_playback_visuals(ui, false);
                } else {
                    self.is_playing = false;
                    self.play_pos_s = self.host.playback_pos_sec();
                    self.sync_playback_visuals(ui, true);
                }
            }

            if self.mode == 2 {
                let cap = live_capture_shared();
                if self.live_active {
                    self.display_rms = cap.smooth_rms();
                    self.display_peak = cap.peak_lvl();
                    self.sync_live_meter(ui);
                } else if self.display_rms > 0.0005 || self.display_peak > 0.0005 {
                    self.display_rms *= 0.80;
                    self.display_peak *= 0.80;
                    if self.display_rms < 0.0006 { self.display_rms = 0.0; }
                    if self.display_peak < 0.0006 { self.display_peak = 0.0; }
                    self.sync_live_meter(ui);
                }
            }
        }

        fn tick_100ms(&mut self, ui: &AppWindow) {
            if self.mode != 2 || !self.live_active {
                return;
            }
            let cap = live_capture_shared();
            let (tail_pcm, total_elapsed_s) = cap.snapshot_tail_10s();
            if tail_pcm.len() < 1024 {
                return;
            }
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
                f_pct: if snap.voiced_count > 0 { snap.overall_female_pct } else { 50.0 },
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
    }

    fn log_android(prio: i32, msg: &str) {
        unsafe extern "C" {
            fn __android_log_write(
                prio: std::ffi::c_int,
                tag: *const std::ffi::c_char,
                text: *const std::ffi::c_char,
            ) -> std::ffi::c_int;
        }
        let sanitized = msg.replace('\0', " ");
        if let Ok(c_msg) = std::ffi::CString::new(sanitized) {
            unsafe {
                __android_log_write(prio, c"VGA".as_ptr(), c_msg.as_ptr());
            }
        }
    }

    fn install_android_panic_hook() {
        static HOOK_ONCE: std::sync::Once = std::sync::Once::new();
        HOOK_ONCE.call_once(|| {
            std::panic::set_hook(Box::new(|info| {
                log_android(6, &format!("PANIC: {info}"));
            }));
        });
    }

    #[unsafe(no_mangle)]
    pub fn android_main(app: AndroidApp) {
        install_android_panic_hook();
        let Some(host) = AndroidHost::new(&app).map(Arc::new) else {
            log_android(6, "AndroidHost::new failed; aborting android_main");
            return;
        };
        // Clear any stale process-global queues/buffers left over from a prior Activity instance
        let _ = drain_events();
        let cap_init = live_capture_shared();
        cap_init.active.store(false, Ordering::Release);
        cap_init.reset();

        let app_resumed = Rc::new(Cell::new(true));
        let has_window = Rc::new(Cell::new(false));
        let lifecycle_hook: Rc<RefCell<Option<Box<dyn Fn(bool)>>>> = Rc::new(RefCell::new(None));
        {
            let resumed_c = Rc::clone(&app_resumed);
            let window_c = Rc::clone(&has_window);
            let hook_c = Rc::clone(&lifecycle_hook);
            if let Err(e) = slint::android::init_with_event_listener(app, move |ev| {
                let changed = match ev {
                    PollEvent::Main(MainEvent::Resume { .. }) => {
                        resumed_c.set(true);
                        true
                    }
                    PollEvent::Main(MainEvent::Pause | MainEvent::Stop) => {
                        resumed_c.set(false);
                        true
                    }
                    PollEvent::Main(MainEvent::InitWindow { .. }) => {
                        window_c.set(true);
                        true
                    }
                    PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                        window_c.set(false);
                        true
                    }
                    _ => false,
                };
                if changed {
                    let vis = resumed_c.get() && window_c.get();
                    if let Ok(guard) = hook_c.try_borrow() {
                        if let Some(ref f) = *guard {
                            f(vis);
                        }
                    }
                }
            }) {
                log_android(6, &format!("slint::android::init_with_event_listener failed: {e}"));
                return;
            }
        }
        let ui = match AppWindow::new() {
            Ok(w) => w,
            Err(e) => {
                log_android(6, &format!("AppWindow::new failed: {e}"));
                return;
            }
        };
        ui.set_app_icon(studio_icon_image(96));
        ui.set_is_android(true);

        let ini = host.load_prefs_ini();
        let prefs = DesktopPrefs::parse_ini(&ini);
        let state = Rc::new(RefCell::new(AndroidState::new(Arc::clone(&host), prefs)));

        {
            let mut st = state.borrow_mut();
            st.sync_to_ui(&ui);
            if !st.prefs.identity_confirmed {
                ui.set_show_onboarding(true);
            }
            let pending_uri = st.host.take_pending_intent_uri();
            if !pending_uri.is_empty() {
                st.start_uri_load(pending_uri, &ui);
            }
        }

        // Wire all AppWindow callbacks
        {
            let st_rc = Rc::clone(&state);
            ui.on_on_open_audio(move || {
                let mut st = st_rc.borrow_mut();
                if st.analyzing {
                    return;
                }
                if st.live_active {
                    let li = lang_idx(&st.prefs.lang);
                    st.set_toast(ui_str(li, U_LISTENING), true, 2600);
                    return;
                }
                st.host.open_audio_picker();
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_go_live(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                if st.analyzing { return; }
                st.stop_playback_now();
                st.clear_hovers();
                st.mode = 2;
                ui.invoke_scroll_content_top();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_select_tab(move |t| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                if st.result.is_none() || st.analyzing { return; }
                if st.live_active {
                    let li = lang_idx(&st.prefs.lang);
                    st.set_toast(ui_str(li, U_LISTENING), true, 2600);
                    return;
                }
                if st.mode == 2 {
                    st.clear_live_capture();
                }
                st.clear_hovers();
                st.mode = 1;
                st.active_tab = t.clamp(0, 4);
                ui.invoke_scroll_content_top();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_theme(move |dark| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.prefs.dark = dark;
                st.save_prefs();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_lang(move |idx| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let i = idx as usize;
                if i >= VGA_LANG_CODES.len() { return; }
                let mut st = st_rc.borrow_mut();
                st.prefs.lang = VGA_LANG_CODES[i].to_string();
                st.refresh_active_drill();
                st.save_prefs();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_expl(move |mode| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.prefs.expl = mode.to_string();
                st.save_prefs();
                let li = lang_idx(&st.prefs.lang);
                let lbl = match st.prefs.expl.as_str() {
                    "beginner" => ui_str(li, vga_core::U_EXPL_BEG),
                    "expert" => ui_str(li, vga_core::U_EXPL_EXP),
                    _ => ui_str(li, vga_core::U_EXPL_COMB),
                };
                st.set_toast(format!("{}: {lbl}", desk_str(li, DS_MODE_TOAST)), false, 2000);
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_identity(move |id| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let id_s = id.to_string();
                st.prefs.identity = id_s.clone();
                if !id_s.is_empty() { st.prefs.identity_confirmed = true; }
                st.refresh_active_drill();
                st.save_prefs();
                let li = lang_idx(&st.prefs.lang);
                let lbl = match id_s.as_str() {
                    "female" => Some(desk_str(li, DS_ONB_FEMALE)),
                    "male" => Some(desk_str(li, DS_ONB_MALE)),
                    "nonbinary" => Some(desk_str(li, DS_ONB_NB)),
                    _ => None,
                };
                if let Some(l) = lbl {
                    st.set_toast(fmt_c_template(desk_str(li, DS_GOAL_TOAST_FMT), &[FmtArg::Str(l)]), false, 2000);
                }
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_cycle_goal(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let next = {
                    let st = st_rc.borrow();
                    cycle_goal(&st.prefs.identity)
                };
                ui.invoke_on_set_identity(SharedString::from(next));
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_pick_onboarding(move |id| {
                let Some(ui) = ui_weak.upgrade() else { return };
                ui.set_show_onboarding(false);
                let mut st = st_rc.borrow_mut();
                let id_s = id.to_string();
                st.prefs.identity = id_s;
                st.prefs.identity_confirmed = true;
                st.refresh_active_drill();
                st.save_prefs();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_toggle_boost(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.prefs.auto_boost = !st.prefs.auto_boost;
                if st.is_playing {
                    if let Some(pcm) = st.active_pcm_slice() {
                        st.host.update_playback_pcm(pcm);
                    }
                }
                st.save_prefs();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_autostop(move |sec| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.prefs.auto_stop_s = sec;
                st.save_prefs();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_set_gate(move |g| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let gi = g.clamp(0, 2) as usize;
                if st.prefs.gate_idx != gi {
                    st.prefs.gate_idx = gi;
                    st.save_prefs();
                    st.sync_to_ui(&ui);
                    if st.mode == 1 && st.result.is_some() {
                        st.spawn_reanalyze_with_gate(&ui);
                    }
                }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_reset_defaults(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let prev_gate = st.prefs.gate_idx;
                st.prefs = st.prefs.reset_defaults_preserving_lang_and_goal();
                st.save_prefs();
                st.refresh_active_drill();
                let li = lang_idx(&st.prefs.lang);
                st.set_toast(desk_str(li, DS_RESET_TOAST), false, 2600);
                if prev_gate != st.prefs.gate_idx && st.mode == 1 && st.result.is_some() {
                    st.spawn_reanalyze_with_gate(&ui);
                }
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_play_toggle(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                st_rc.borrow_mut().toggle_playback(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_seek_transport(move |u, is_drag| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let tot = st.total_dur_s();
                st.seek_to_sec(clamp_f64(u as f64, 0.0, 1.0) * tot, is_drag, &ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_prev_take(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                if let Some(cur) = st.take_ring.current {
                    if cur > 0 { st.select_take(cur - 1, &ui); }
                }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_next_take(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                if let Some(cur) = st.take_ring.current {
                    if cur + 1 < st.take_ring.len() { st.select_take(cur + 1, &ui); }
                }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_select_take(move |i| {
                let Some(ui) = ui_weak.upgrade() else { return };
                st_rc.borrow_mut().select_take(i as usize, &ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_export_wav(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().export_file(0, &ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_export_png(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().export_file(1, &ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_export_md(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().export_file(2, &ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_export_json(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().export_file(3, &ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_copy_report(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                if let Some(ref res) = st.result {
                    let md = format_markdown_ex(
                        res,
                        &st.prefs.lang,
                        &st.prefs.expl,
                        &st.prefs.identity,
                        st.proc_ms,
                        &st.analysis_date,
                    );
                    if st.host.copy_to_clipboard(&md) {
                        st.copied_until = Some(Instant::now() + Duration::from_secs(2));
                        ui.set_copied_flash(true);
                    }
                }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_practice_drill(move |idx| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.stop_playback_now();
                if let Some(drill) = st.coach_items.get(idx as usize).cloned() {
                    st.prefs.prompt_idx = drill.suggested_prompt_idx.clamp(0, 3) as usize;
                    st.active_drill = Some(drill);
                }
                st.mode = 2;
                ui.invoke_scroll_content_top();
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_dismiss_drill(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.active_drill = None;
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_select_prompt(move |idx| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.prefs.prompt_idx = (idx as usize).min(3);
                st.sync_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_start_live(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().start_live(&ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_stop_live(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().spawn_analyze_live(&ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_cancel_live(move || {
                if let Some(ui) = ui_weak.upgrade() { st_rc.borrow_mut().cancel_or_leave_live(&ui); }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_dismiss_toast(move || {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.toast_msg.clear();
                st.toast_until = None;
                ui.set_toast_msg(SharedString::default());
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_scrubber_hover(move |u, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let (sw, _) = st.scrubber_dims(&ui);
                st.hover_scrubber_x = if inside && u >= 0.0 {
                    Some(u.clamp(0.0, 1.0) * sw as f32)
                } else {
                    None
                };
                st.render_scrubber_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_radar_hover(move |nx, ny, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.hover_radar = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * 340.0, ny * 290.0))
                } else {
                    None
                };
                st.render_radar_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_radar_click(move |nx, ny| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.hover_radar = Some((nx * 340.0, ny * 290.0));
                st.render_radar_to_ui(&ui);
                if let Some(axis) = st.radar_axis {
                    let target_tab = match axis { 0 => 2, 1 | 2 => 3, _ => 4 };
                    st.clear_hovers();
                    st.active_tab = target_tab;
                    ui.invoke_scroll_content_top();
                    st.sync_to_ui(&ui);
                } else {
                    st.hover_radar = None;
                    st.render_radar_to_ui(&ui);
                }
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_timeline_hover(move |nx, ny, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let (tw, th) = st.timeline_dims(&ui);
                if inside && nx >= 0.0 && ny >= 0.0 {
                    st.hover_timeline = Some((nx * tw as f32, ny * th as f32));
                } else {
                    st.hover_timeline = None;
                    if nx < 0.0 && ny < 0.0 {
                        st.timeline_scrubbing = false;
                    }
                }
                st.render_pitch_timeline_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_timeline_seek(move |nx, ny, is_drag| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.ensure_timeline_ready(&ui);
                let (tw, th) = st.timeline_dims(&ui);
                let px = nx * tw as f32;
                let py = ny * th as f32;
                let px0 = st.timeline_plot_x;
                let pw = st.timeline_plot_w.max(1.0);
                let in_plot = px >= px0 - 6.0 && px <= px0 + pw + 6.0 && (24.0..=(th as f32 - 22.0)).contains(&py);
                if is_drag {
                    if !st.timeline_scrubbing {
                        if !in_plot { return; }
                        st.timeline_scrubbing = true;
                    }
                } else {
                    let was = st.timeline_scrubbing;
                    st.timeline_scrubbing = false;
                    if !was && !in_plot { return; }
                }
                let u = ((px - px0) / pw).clamp(0.0, 1.0) as f64;
                let tmax = st.timeline_tmax.max(0.1);
                st.seek_to_sec(u * tmax, is_drag, &ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_hist_hover(move |nx, ny, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let (hw, hh) = st.hist_dims(&ui);
                st.hover_hist = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * hw as f32, ny * hh as f32))
                } else {
                    None
                };
                st.render_pitch_hist_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_vowel_hover(move |nx, ny, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.hover_vowel = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * 520.0, ny * 390.0))
                } else {
                    None
                };
                st.render_vowel_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_vtl_hover(move |nx, ny, inside| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                st.hover_vtl = if inside && nx >= 0.0 && ny >= 0.0 {
                    Some((nx * 520.0, ny * 390.0))
                } else {
                    None
                };
                st.render_vtl_to_ui(&ui);
            });
        }
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            ui.on_on_seek_segment(move |idx| {
                let Some(ui) = ui_weak.upgrade() else { return };
                let mut st = st_rc.borrow_mut();
                let ts = st.result.as_ref().and_then(|r| r.segments.get(idx as usize)).map(|sg| sg.t_start);
                if let Some(t) = ts {
                    st.seek_to_sec(t, false, &ui);
                }
            });
        }
        {
            let ui_weak = ui.as_weak();
            ui.on_on_key_shortcut(move |key, _ctrl| {
                let Some(ui) = ui_weak.upgrade() else { return };
                if ui.get_is_analyzing() {
                    return;
                }
                if key == "escape" {
                    if ui.get_show_onboarding_lang_menu() {
                        ui.set_show_onboarding_lang_menu(false);
                    } else if ui.get_show_onboarding() {
                        if ui.get_identity_confirmed() { ui.set_show_onboarding(false); }
                    } else if ui.get_show_export_menu() {
                        ui.set_show_export_menu(false);
                    } else if ui.get_show_lang_menu() {
                        ui.set_show_lang_menu(false);
                    } else if ui.get_show_takes_menu() {
                        ui.set_show_takes_menu(false);
                    } else if ui.get_show_prompt_menu() {
                        ui.set_show_prompt_menu(false);
                    } else if ui.get_show_settings() {
                        ui.set_show_settings(false);
                    } else if ui.get_show_help() {
                        ui.set_show_help(false);
                    } else if !ui.get_toast_msg().is_empty() {
                        ui.invoke_on_dismiss_toast();
                    } else if ui.get_mode() == 2 {
                        ui.invoke_on_cancel_live();
                    }
                }
            });
        }

        let timer_20 = Rc::new(Timer::default());
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            timer_20.start(TimerMode::Repeated, Duration::from_millis(20), move || {
                if let Some(ui) = ui_weak.upgrade() {
                    st_rc.borrow_mut().tick_20ms(&ui);
                }
            });
        }

        let timer_100 = Rc::new(Timer::default());
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            timer_100.start(TimerMode::Repeated, Duration::from_millis(100), move || {
                if let Some(ui) = ui_weak.upgrade() {
                    st_rc.borrow_mut().tick_100ms(&ui);
                }
            });
        }

        // Pause periodic timers when backgrounded or surface-destroyed to prevent 50 FPS
        // background welcome-wave rasterization / battery drain, and resume immediately on foreground.
        {
            let st_rc = Rc::clone(&state);
            let ui_weak = ui.as_weak();
            let t20 = Rc::clone(&timer_20);
            let t100 = Rc::clone(&timer_100);
            *lifecycle_hook.borrow_mut() = Some(Box::new(move |vis: bool| {
                if let Ok(mut st) = st_rc.try_borrow_mut() {
                    st.surface_visible = vis;
                    if let Some(ui) = ui_weak.upgrade() {
                        // Drain queued lifecycle/picker events before pausing or right upon resuming
                        st.tick_20ms(&ui);
                    }
                }
                if vis {
                    if !t20.running() {
                        t20.restart();
                    }
                    if !t100.running() {
                        t100.restart();
                    }
                } else {
                    t20.stop();
                    t100.stop();
                }
            }));
        }

        if let Err(e) = ui.run() {
            log_android(6, &format!("AppWindow::run returned error: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::bridge::{drain_events, live_capture_shared, push_event, AndroidEvent};
    use std::sync::atomic::Ordering;

    #[test]
    fn test_android_event_queue_and_live_ring() {
        let _ = drain_events();
        push_event(AndroidEvent::UriSelected("content://media/audio/42".to_string()));
        push_event(AndroidEvent::ExportResult {
            ok: true,
            msg: "saved".to_string(),
        });
        push_event(AndroidEvent::LifecyclePause(1));
        let evs = drain_events();
        assert_eq!(evs.len(), 3);
        assert!(matches!(evs[0], AndroidEvent::UriSelected(_)));
        assert!(matches!(evs[1], AndroidEvent::ExportResult { ok: true, .. }));
        assert!(matches!(evs[2], AndroidEvent::LifecyclePause(1)));

        let cap = live_capture_shared();
        cap.reset();
        cap.active.store(true, Ordering::SeqCst);
        cap.push_block(&[0.2f32; 512], 44100);
        assert_eq!(cap.len(), 512);
        cap.active.store(false, Ordering::SeqCst);
        cap.reset();
    }
}
