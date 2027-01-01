//! Unified Desktop + Android Studio Controller (`StudioController<H: PlatformHost>`):
//! - Single implementation of session takes, playback, live studio, coaching, exports, and hover state
//! - `DirtyFlags` granular UI synchronization (avoids rebuilding ~190 `SharedString`s on minor toggles)
//! - Deterministic `MotionEngine` + zero-`unsafe` `software_canvas` (Core, Pitch Ribbon, Observatory Sky)
//! - Granular `ChartCache` + `Weak::upgrade_in_event_loop` instant worker wakeups + `0 Hz` idle freeze.

mod actions;
mod bindings;
mod charts;
mod live;
mod playback;
mod state;
mod sync;
mod workers;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use slint::{ComponentHandle, SharedString, VecModel};
use vga_app::prefs::AppPrefs;
use vga_app::session::TakeRing;
use vga_app::LIVE_SR;
use vga_charts::{render_welcome_wave_scaled, LiveHistoryPoint};
use vga_core::{
    build_coaching, lang_idx, ui_str, AudioData, CoachItem, LiveSnapshot, VgaResult, U_SYS_DEF,
};

use crate::chart_cache::{ChartCache, CommonChartKey, WELCOME_DIMS};
use crate::host::{AnalysisOutcome, PlatformHost};
use crate::motion::{is_female_pct_in_goal, pitch_goal_band_for_mode, MotionEngine};
use crate::software_canvas::{
    render_observatory_sky_scaled, render_pitch_ribbon_scaled, render_vocal_core,
};
use crate::ui_model::{build_satellite_pills, rendered_to_slint_image, UiPlatformProfile};
use crate::{AppWindow, LayoutState, ModalState, ResultState, SegmentRow};

pub use bindings::bind_ui_callbacks;
pub use state::{DirtyFlags, HoverState, ResultTab, StudioMode};

#[cfg(test)]
pub(crate) use workers::{is_supported_native_header, probe_native_header, NativeHeaderProbe};

#[derive(Clone, Copy, PartialEq, Eq)]
struct SatelliteSig {
    result_gen: u64,
    has_result: bool,
    live_on: bool,
    voiced_count: usize,
    overall_f_bits: u64,
    cur_f0_bits: u64,
    f0_med_bits: u64,
    vtl_bits: u64,
    f1_bits: u64,
    f2_bits: u64,
    lang_idx: usize,
    hovered: Option<usize>,
    dark: bool,
}

pub struct StudioController<H: PlatformHost> {
    pub host: H,
    pub prefs: AppPrefs,
    pub mode: StudioMode,
    pub active_tab: ResultTab,
    pub analyzing: bool,
    pub reanalyze_pending: bool,
    pub pending_uri: Option<String>,
    pub surface_visible: bool,

    // Vocal Core v3 Optical Kinetic state
    pub motion: MotionEngine,
    pub focus_mode: bool,
    pub show_journey_sky: bool,
    pub baseline_take_idx: Option<usize>,
    pub hovered_pillar: Option<usize>,
    pub hovered_journey_take: Option<usize>,
    pub goal_streak_s: f64,
    pub breakthrough_active: bool,
    pub pending_breakthrough: Option<bool>,
    pub gpu_managed_canvases: bool,
    pub last_tick_at: Option<Instant>,
    last_satellite_sig: Option<SatelliteSig>,

    // Active result (`Arc<VgaResult>` — O(1) clone!) & playback PCM
    pub result: Option<Arc<VgaResult>>,
    pub result_gen: u64,
    pub proc_ms: f64,
    pub analysis_date: String,
    pub analysis_stamp: String,
    pub pcm_raw: Option<Arc<Vec<i16>>>,
    pub pcm_boost: Option<Arc<Vec<i16>>>,
    pub pcm_sr: u32,
    pub play_pos_s: f64,
    pub is_playing_flag: bool,
    pub last_play_seq: u64,
    pub last_live_seq: u64,
    pub live_active_flag: bool,
    pub live_os_denoised: bool,

    // Cached audio for instant lossless gate re-analysis
    pub cached_audio: Option<Arc<AudioData>>,
    pub cached_from_take_pcm: bool,
    pub cached_name: String,
    pub cached_path: String,

    // 5-Take Session Ring + Coaching + Active Live Drill
    pub take_ring: TakeRing,
    pub coach_items: Vec<CoachItem>,
    pub active_drill: Option<CoachItem>,

    // Persistent Details segment model
    pub segment_model: Option<Rc<VecModel<SegmentRow>>>,
    pub last_active_seg: Option<usize>,
    pub last_timeline_draw: Option<Instant>,

    // Granular HiDPI chart cache + viewport tracking (narrow, scale*100, quantized inner_w/16, inner_h/16)
    pub charts: ChartCache,
    pub(super) last_viewport: Option<(bool, u32, u32, u32)>,

    // Audio devices + Live Monitor state
    pub mic_dev_idx: usize,
    pub out_dev_idx: usize,
    pub live_snap: LiveSnapshot,
    pub live_hist: VecDeque<LiveHistoryPoint>,
    pub live_voiced_s: f64,
    pub live_last_elapsed_s: f64,
    pub display_rms: f64,
    pub display_peak: f64,

    // Animations, Hover, Toast, Clipboard Flash
    pub anim_phase: f64,
    pub anim_result_t: f64,
    pub hover: HoverState,
    pub toast_msg: String,
    pub toast_is_err: bool,
    pub toast_until: Option<Instant>,
    pub copied_until: Option<Instant>,

    // Dirty flags & diagnostics counters
    pub dirty: DirtyFlags,
    pub strings_sync_count: u64,

    // Background DSP, Live-DSP & Export workers + Multi-file Drag-and-Drop queue
    pub worker_rx: Option<mpsc::Receiver<AnalysisOutcome>>,
    pub export_rx: Option<mpsc::Receiver<Result<crate::host::ExportPayload, usize>>>,
    pub live_dsp_busy: Arc<AtomicBool>,
    pub live_dsp_rx: Option<mpsc::Receiver<(LiveSnapshot, f64, u64)>>,
    pub live_capture_gen: u64,
    pub drop_queue: VecDeque<PathBuf>,
    welcome_wave_accum_s: f32,
}

impl<H: PlatformHost> StudioController<H> {
    pub fn new(host: H, prefs: AppPrefs) -> Self {
        let motion = MotionEngine::new(
            prefs.dark,
            &prefs.accent_variant,
            prefs.high_contrast,
            &prefs.glow_intensity,
        );
        Self {
            host,
            prefs,
            mode: StudioMode::Welcome,
            active_tab: ResultTab::Overview,
            analyzing: false,
            reanalyze_pending: false,
            pending_uri: None,
            surface_visible: true,
            motion,
            focus_mode: false,
            show_journey_sky: true,
            baseline_take_idx: None,
            hovered_pillar: None,
            hovered_journey_take: None,
            goal_streak_s: 0.0,
            breakthrough_active: false,
            pending_breakthrough: None,
            gpu_managed_canvases: false,
            last_tick_at: None,
            last_satellite_sig: None,
            result: None,
            result_gen: 0,
            proc_ms: 0.0,
            analysis_date: String::new(),
            analysis_stamp: String::new(),
            pcm_raw: None,
            pcm_boost: None,
            pcm_sr: LIVE_SR,
            play_pos_s: 0.0,
            is_playing_flag: false,
            last_play_seq: 0,
            last_live_seq: 0,
            live_active_flag: false,
            live_os_denoised: false,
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
            last_viewport: None,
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
            copied_until: None,
            dirty: DirtyFlags::ALL,
            strings_sync_count: 0,
            worker_rx: None,
            export_rx: None,
            live_dsp_busy: Arc::new(AtomicBool::new(false)),
            live_dsp_rx: None,
            live_capture_gen: 0,
            drop_queue: VecDeque::with_capacity(5),
            welcome_wave_accum_s: 0.0,
        }
    }

    pub fn init_ui(&mut self, ui: &AppWindow) {
        crate::icons::init_icons(ui);
        let is_android = self.host.profile() == UiPlatformProfile::Android;
        let layout = ui.global::<LayoutState>();
        layout.set_is_android(is_android);
        layout.set_has_desktop_hw(self.host.has_desktop_hw());
        self.host.on_theme_changed(ui, self.prefs.dark);
        self.dirty = DirtyFlags::ALL;
        self.sync_to_ui(ui);
        if ui.window().size().width > 0 {
            self.last_viewport = Some(self.viewport_signature(ui));
        }
        if !self.prefs.identity_confirmed {
            ui.global::<ModalState>().set_show_onboarding(true);
        }
    }

    pub fn home_mode(&self) -> StudioMode {
        if self.result.is_some() {
            StudioMode::Result
        } else {
            StudioMode::Welcome
        }
    }

    /// Single invariant-enforcing mode transition used across Settings, Live, Result & Shortcuts:
    /// clears hovers, exits Focus Mode when leaving active studio/live modes, stops playback when
    /// leaving Result, closes transient popovers, scrolls to top, and marks prefs + charts dirty.
    pub fn transition_mode(&mut self, next: StudioMode, ui: &AppWindow) {
        self.clear_hovers();
        if next != StudioMode::Result {
            self.stop_playback_now();
        }
        if self.focus_mode && matches!(next, StudioMode::Welcome | StudioMode::Settings) {
            self.focus_mode = false;
            self.motion.set_focus_mode(false);
            if self.result.is_some() {
                self.dirty.insert(DirtyFlags::RESULT_MODELS);
            }
        }
        ui.global::<ModalState>().invoke_close_popovers();
        self.mode = next;
        ui.invoke_scroll_content_top();
        self.motion.wake();
        self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::CHARTS));
        if next == StudioMode::Live {
            self.dirty.insert(DirtyFlags::LIVE);
        }
        self.sync_to_ui(ui);
    }

    pub fn set_result_arc(&mut self, res: Arc<VgaResult>) {
        self.result = Some(res);
        self.result_gen = self.result_gen.wrapping_add(1);
    }

    pub fn goal_mode_code(&self) -> i32 {
        match self.prefs.identity.as_str() {
            "female" => 1,
            "male" => 2,
            "nonbinary" => 3,
            _ => 0,
        }
    }

    pub(super) fn studio_atmosphere(&self) -> vga_tokens::StudioAtmosphere {
        vga_tokens::StudioAtmosphere::from_key(&self.prefs.accent_variant)
    }

    pub fn is_capturing_effective(&self) -> bool {
        if self.host.profile() == UiPlatformProfile::Android {
            self.live_active_flag
        } else {
            self.host.is_capturing()
        }
    }

    pub fn is_playing_effective(&self) -> bool {
        if self.host.profile() == UiPlatformProfile::Android {
            self.is_playing_flag && self.host.is_playing()
        } else {
            self.host.is_playing()
        }
    }

    pub fn selected_mic_id(&self) -> Option<&str> {
        self.host.devices().selected_input_id(self.mic_dev_idx)
    }

    pub fn selected_out_id(&self) -> Option<&str> {
        self.host.devices().selected_output_id(self.out_dev_idx)
    }

    pub fn total_dur_s(&self) -> f64 {
        if let Some(ref raw) = self.pcm_raw {
            if !raw.is_empty() && self.pcm_sr > 0 {
                return raw.len() as f64 / self.pcm_sr as f64;
            }
        }
        self.result
            .as_ref()
            .map(|r| r.analyzed_duration_s)
            .unwrap_or(0.0)
    }

    pub fn sync_viewport_to_slint(&self, ui: &AppWindow) {
        let sz = ui.window().size();
        if sz.width > 0 && sz.height > 0 {
            let sf = ui.window().scale_factor();
            let raw_sf = if sf.is_finite() && sf > 0.0 {
                sf
            } else {
                self.host.default_chart_scale()
            };
            let layout = ui.global::<LayoutState>();
            let w = sz.width as f32 / raw_sf;
            let h = sz.height as f32 / raw_sf;
            if (layout.get_win_width() - w).abs() > 0.25 {
                layout.set_win_width(w);
            }
            if (layout.get_win_height() - h).abs() > 0.25 {
                layout.set_win_height(h);
            }
        }
    }

    pub fn chart_scale(&self, ui: &AppWindow) -> f32 {
        let sf = ui.window().scale_factor();
        let max_s = if self.host.profile() == UiPlatformProfile::Android {
            3.0
        } else {
            2.5
        };
        if sf.is_finite() && sf >= 1.0 {
            sf.clamp(1.0, max_s)
        } else {
            self.host.default_chart_scale()
        }
    }

    pub fn is_narrow_charts(&self, ui: &AppWindow) -> bool {
        self.sync_viewport_to_slint(ui);
        ui.global::<LayoutState>().get_narrow_charts()
    }

    fn viewport_signature(&self, ui: &AppWindow) -> (bool, u32, u32, u32) {
        let narrow = self.is_narrow_charts(ui);
        let scale_b = (self.chart_scale(ui) * 100.0).round() as u32;
        let layout = ui.global::<LayoutState>();
        let wb = ((layout.get_inner_width().max(0.0)) / 16.0).round() as u32;
        let hb = ((layout.get_win_height().max(0.0)) / 16.0).round() as u32;
        (narrow, scale_b, wb, hb)
    }

    pub(crate) fn viewport_changed(&self, ui: &AppWindow) -> bool {
        if ui.window().size().width == 0 {
            return false;
        }
        self.last_viewport != Some(self.viewport_signature(ui))
    }

    pub(super) fn common_chart_key(&self, ui: &AppWindow) -> (CommonChartKey, f32, bool) {
        let scale = self.chart_scale(ui);
        let narrow = self.is_narrow_charts(ui);
        let key = CommonChartKey {
            res_gen: self.result_gen,
            dark: self.prefs.dark,
            high_contrast: self.prefs.high_contrast,
            accent_idx: vga_tokens::StudioAtmosphere::from_key(&self.prefs.accent_variant).index(),
            li: lang_idx(&self.prefs.lang),
            scale_bits: (scale * 100.0).round() as u32,
        };
        (key, scale, narrow)
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_err: bool, dur_ms: u64) {
        self.toast_msg = msg.into();
        self.toast_is_err = is_err;
        self.toast_until = if self.toast_msg.is_empty() {
            None
        } else {
            Some(Instant::now() + Duration::from_millis(dur_ms))
        };
        if is_err && !self.toast_msg.is_empty() {
            self.motion.trigger_error_wash();
        }
        self.dirty.insert(DirtyFlags::TOAST);
    }

    pub fn clear_hovers(&mut self) {
        self.hover.scrubber_x = None;
        self.hover.radar = None;
        self.hover.radar_axis = None;
        self.hover.timeline = None;
        self.hover.timeline_scrubbing = false;
        self.hover.hist = None;
        self.hover.vowel = None;
        self.hover.vtl = None;
        self.hovered_pillar = None;
        self.hovered_journey_take = None;
        for st in &mut self.motion.scene.stars {
            st.hovered = false;
        }
    }

    pub fn clear_live_capture_state(&mut self) {
        let cap = self.host.capture_shared();
        cap.active.store(false, Ordering::Release);
        cap.reset();
        self.live_capture_gen = self.live_capture_gen.wrapping_add(1);
        self.live_dsp_rx = None;
        self.live_active_flag = false;
        self.live_os_denoised = false;
        self.live_hist.clear();
        self.live_snap = LiveSnapshot::default();
        self.live_voiced_s = 0.0;
        self.live_last_elapsed_s = 0.0;
        self.display_rms = 0.0;
        self.display_peak = 0.0;
        self.goal_streak_s = 0.0;
        if self.motion.scene.clip_alert {
            self.motion.trigger_clip_alert(false);
        }
        self.motion.scene.pitch_ribbon_samples.clear();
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

    pub fn stop_playback_now(&mut self) {
        self.host.stop_playback();
        self.is_playing_flag = false;
    }

    pub fn refresh_devices(&mut self) {
        let li = lang_idx(&self.prefs.lang);
        let prev_in = self.host.devices().input_ids.get(self.mic_dev_idx).cloned();
        let prev_out = self.host.devices().output_ids.get(self.out_dev_idx).cloned();
        let devs = self.host.refresh_devices(ui_str(li, U_SYS_DEF));
        self.mic_dev_idx = prev_in
            .filter(|s| !s.is_empty())
            .and_then(|id| devs.input_ids.iter().position(|x| x == &id))
            .unwrap_or(0);
        self.out_dev_idx = prev_out
            .filter(|s| !s.is_empty())
            .and_then(|id| devs.output_ids.iter().position(|x| x == &id))
            .unwrap_or(0);
        self.dirty.insert(DirtyFlags::PREFS);
    }

    /// Synchronize live acoustic, layout, and satellite inputs into `self.motion.scene`.
    pub fn sync_motion_inputs(&mut self, ui: &AppWindow) {
        self.motion.sync_theme(
            self.prefs.dark,
            &self.prefs.accent_variant,
            self.prefs.high_contrast,
            &self.prefs.glow_intensity,
        );
        let goal_mode = self.goal_mode_code();
        let live_on = self.is_capturing_effective();
        let playing = self.is_playing_effective();

        let (female_pct, f0_hz) = if live_on && self.live_snap.voiced_count > 0 {
            let f0 = if self.live_snap.cur_f0 > 0.0 {
                self.live_snap.cur_f0
            } else {
                self.live_snap.f0_median
            };
            (self.live_snap.overall_female_pct as f32, f0 as f32)
        } else if let Some(ref r) = self.result {
            (r.female_pct as f32, r.f0_median as f32)
        } else {
            (50.0, 0.0)
        };

        // Compute playback RMS envelope when playing back an analyzed audio clip
        let rms_norm = if live_on {
            (self.display_rms as f32 * 4.5).clamp(0.0, 1.0)
        } else if playing {
            if let Some(ref pcm) = self.pcm_raw {
                let idx = ((self.play_pos_s * self.pcm_sr as f64) as usize).min(pcm.len());
                let win = 512usize.min(pcm.len().saturating_sub(idx));
                if win > 0 {
                    let sum_sq: f64 = pcm[idx..idx + win]
                        .iter()
                        .map(|&s| {
                            let f = s as f64 / 32768.0;
                            f * f
                        })
                        .sum();
                    ((sum_sq / win as f64).sqrt() as f32 * 4.2).clamp(0.0, 1.0)
                } else {
                    0.25
                }
            } else {
                0.25
            }
        } else {
            0.0
        };

        let in_goal = (live_on || self.result.is_some())
            && is_female_pct_in_goal(female_pct, goal_mode);

        let sc = &mut self.motion.scene;
        sc.live_active = live_on;
        sc.playing = playing;
        sc.analyzing = self.analyzing;
        sc.has_result = self.result.is_some();
        sc.goal_mode = goal_mode;
        sc.female_pct = female_pct;
        sc.f0_hz = f0_hz;
        sc.rms_norm = rms_norm;
        sc.in_goal = in_goal;
        sc.goal_streak_s = self.goal_streak_s as f32;
        sc.pitch_goal_band = pitch_goal_band_for_mode(goal_mode);

        // Read live DPI-exact normalized centers exported by Slint!
        let ox = ui.get_orb_center_x();
        let oy = ui.get_orb_center_y();
        if ox.is_finite() && oy.is_finite() && ox > 0.01 && oy > 0.01 {
            sc.orb_center = [ox.clamp(0.02, 0.98), oy.clamp(0.02, 0.98)];
        }
        let jx = ui.get_rail_journey_x();
        let jy = ui.get_rail_journey_y();
        if jx.is_finite() && jy.is_finite() && jx > 0.005 && jy > 0.01 {
            sc.rail_journey = [jx.clamp(0.01, 0.98), jy.clamp(0.02, 0.98)];
        }
        sc.starmap_active = ui.get_starmap_visible();
        let asp = ui.get_starmap_aspect();
        if asp.is_finite() && asp >= 1.0 {
            sc.starmap_aspect = asp;
        }

        // Update 5 orbiting satellites & Focus legend pills only when signature changes
        let li = lang_idx(&self.prefs.lang);
        let hov = self.hovered_pillar.or(self.hover.radar_axis);
        let sat_sig = SatelliteSig {
            result_gen: self.result_gen,
            has_result: self.result.is_some(),
            live_on,
            voiced_count: if live_on { self.live_snap.voiced_count } else { 0 },
            overall_f_bits: if live_on { self.live_snap.overall_female_pct.to_bits() } else { 0 },
            cur_f0_bits: if live_on { self.live_snap.cur_f0.to_bits() } else { 0 },
            f0_med_bits: if live_on { self.live_snap.f0_median.to_bits() } else { 0 },
            vtl_bits: if live_on { self.live_snap.vtl_cm.to_bits() } else { 0 },
            f1_bits: if live_on { self.live_snap.f1.to_bits() } else { 0 },
            f2_bits: if live_on { self.live_snap.f2.to_bits() } else { 0 },
            lang_idx: li,
            hovered: hov,
            dark: self.prefs.dark,
        };
        if self.last_satellite_sig != Some(sat_sig) {
            let (pills_model, sats) = build_satellite_pills(
                self.result.as_deref(),
                &self.live_snap,
                live_on,
                &self.prefs.lang,
                hov,
                self.prefs.dark,
            );
            self.motion.scene.satellites = sats;
            let res_g = ui.global::<ResultState>();
            res_g.set_satellite_pills(pills_model);
            res_g.set_hovered_pillar_idx(hov.map(|i| i as i32).unwrap_or(-1));
            self.last_satellite_sig = Some(sat_sig);
        }

        // Keep `hovered_journey_idx` synced even across `clear_hovers()` / mode transitions
        // that do not rebuild `DirtyFlags::RESULT_MODELS`.
        let desired_journey_hov = self.hovered_journey_take.map(|i| i as i32).unwrap_or(-1);
        let res_g = ui.global::<ResultState>();
        if res_g.get_hovered_journey_idx() != desired_journey_hov {
            res_g.set_hovered_journey_idx(desired_journey_hov);
        }
    }

    /// Render the software-canvas Vocal Core, Mini Core, Pitch Ribbon & Observatory Sky into `ResultState`.
    /// Skipped automatically when Desktop's Layer 2 OpenGL FBO renderer owns those textures (`gpu_managed_canvases = true`).
    /// On 60fps animation ticks (`force_all = false`), hidden canvases are gated off to save CPU/battery.
    pub fn render_kinetic_canvases_to_ui(&mut self, ui: &AppWindow, force_all: bool) {
        if self.gpu_managed_canvases {
            return;
        }
        let scale = self.chart_scale(ui).clamp(1.0, 2.0);
        let res_g = ui.global::<ResultState>();
        let core_visible = force_all
            || self.focus_mode
            || self.mode == StudioMode::Welcome
            || self.mode == StudioMode::Live
            || (self.mode == StudioMode::Result
                && self.active_tab != ResultTab::Journey
                && (!self.prefs.compact_hero || ui.global::<LayoutState>().get_compact_layout()));
        if core_visible {
            let core_px = if self.focus_mode {
                (220.0 * scale).round() as u32
            } else if self.mode == StudioMode::Welcome {
                (164.0 * scale).round() as u32
            } else {
                (116.0 * scale).round() as u32
            };
            res_g.set_core_image(render_vocal_core(&self.motion.scene, core_px));
        }
        if force_all
            || self.analyzing
            || self.mode == StudioMode::Settings
            || ui.global::<LayoutState>().get_show_desktop_rail()
        {
            res_g.set_mini_core_image(render_vocal_core(&self.motion.scene, 72));
        }
        if force_all || self.focus_mode {
            let layout = ui.global::<LayoutState>();
            let mobile = layout.get_mobile_layout();
            let rib_scale = scale.min(2.0);
            let measured_w = ui.get_ribbon_logical_w();
            let logical_w = if measured_w >= 120.0 {
                measured_w.clamp(120.0, 760.0)
            } else {
                let pad_h = if mobile { 28.0 } else { 64.0 };
                (layout.get_inner_width() - pad_h).clamp(240.0, 760.0)
            };
            let logical_h = if mobile { 64.0 } else { 84.0 };
            let rw = (logical_w * rib_scale).round() as u32;
            let rh = (logical_h * rib_scale).round() as u32;
            res_g.set_pitch_ribbon_image(render_pitch_ribbon_scaled(
                &self.motion.scene,
                rw,
                rh,
                rib_scale,
            ));
        }
        if ui.get_starmap_visible() {
            let logical_w = ui.get_starmap_logical_w().max(240.0);
            let logical_h = ui.get_starmap_logical_h().max(120.0);
            let sw = (logical_w * scale.min(1.5)).round() as u32;
            let sh = (logical_h * scale.min(1.5)).round() as u32;
            res_g.set_journey_sky_image(render_observatory_sky_scaled(
                &self.motion.scene,
                sw,
                sh,
                logical_h,
            ));
        }
    }

    pub fn needs_20ms_timer(&self, ui: &AppWindow) -> bool {
        // Background worker channels and queued drops must always wake even while occluded!
        let ready_drop = !self.drop_queue.is_empty()
            && !self.analyzing
            && self.worker_rx.is_none()
            && !self.is_capturing_effective();
        if self.worker_rx.is_some()
            || self.export_rx.is_some()
            || self.live_dsp_rx.is_some()
            || ready_drop
        {
            return true;
        }
        if !self.surface_visible || self.host.is_window_occluded() {
            return false;
        }
        let modals = ui.global::<ModalState>();
        let welcome_anim = self.mode == StudioMode::Welcome
            && !self.focus_mode
            && !self.prefs.high_contrast
            && self.prefs.glow_intensity != "none"
            && !modals.get_show_help()
            && !modals.get_show_onboarding()
            && !modals.get_show_cmd_palette();
        let result_anim = (self.mode == StudioMode::Result && self.anim_result_t < 1.0)
            || self.is_playing_effective()
            || ui.global::<ResultState>().get_is_playing();
        let live_anim = (self.mode == StudioMode::Live || self.focus_mode)
            && (self.is_capturing_effective()
                || ui.get_live_active()
                || self.display_rms > 0.0005
                || self.display_peak > 0.0005);
        let ready_reanalyze = self.reanalyze_pending
            && !self.analyzing
            && !self.is_capturing_effective()
            && self.mode == StudioMode::Result;
        welcome_anim
            || result_anim
            || live_anim
            || self.motion.is_active()
            || self.pending_breakthrough.is_some()
            || self.analyzing
            || ready_reanalyze
            || self.toast_until.is_some()
            || self.copied_until.is_some()
            || !self.dirty.is_empty()
            || self.viewport_changed(ui)
    }

    pub fn tick_20ms(&mut self, ui: &AppWindow) {
        self.drain_host_events(ui);

        let now = Instant::now();
        let dt = self
            .last_tick_at
            .map(|prev| now.duration_since(prev).as_secs_f32().clamp(0.005, 0.05))
            .unwrap_or(0.02);
        self.last_tick_at = Some(now);

        if let Some(until) = self.toast_until {
            if now >= until {
                self.toast_until = None;
                self.toast_msg.clear();
                self.dirty.insert(DirtyFlags::TOAST);
            }
        }
        if let Some(until) = self.copied_until {
            if now >= until {
                self.copied_until = None;
                ui.set_copied_flash(false);
            }
        }
        if self.dirty.contains(DirtyFlags::TOAST) {
            ui.set_toast_msg(SharedString::from(self.toast_msg.as_str()));
            ui.set_toast_is_error(self.toast_is_err);
            self.dirty = DirtyFlags(self.dirty.0 & !DirtyFlags::TOAST.0);
        }

        // Record whether a breakthrough was already deferred from a previous tick so a newly
        // completed analysis in `poll_worker` waits 1 full Slint layout tick before launching!
        let had_pending_breakthrough = self.pending_breakthrough.is_some();
        self.poll_worker(ui);
        if !self.analyzing
            && self.worker_rx.is_none()
            && !self.is_capturing_effective()
            && !self.drop_queue.is_empty()
        {
            if let Some(next_path) = self.drop_queue.pop_front() {
                self.spawn_analyze_file(next_path, ui);
            }
        }
        self.poll_export_worker(ui);
        self.poll_live_dsp_worker(ui);

        if self.reanalyze_pending
            && !self.analyzing
            && !self.is_capturing_effective()
            && self.mode == StudioMode::Result
        {
            self.reanalyze_pending = false;
            self.spawn_reanalyze_with_gate(ui);
        }

        if !self.surface_visible || self.host.is_window_occluded() {
            return;
        }

        if !self.dirty.is_empty() {
            self.sync_to_ui(ui);
        }

        let modals = ui.global::<ModalState>();
        if self.mode == StudioMode::Welcome
            && !self.focus_mode
            && !self.prefs.high_contrast
            && self.prefs.glow_intensity != "none"
            && !modals.get_show_help()
            && !modals.get_show_onboarding()
            && !modals.get_show_cmd_palette()
        {
            self.anim_phase += (dt as f64) * 2.25;
            self.welcome_wave_accum_s += dt;
            if self.welcome_wave_accum_s >= 0.04 {
                self.welcome_wave_accum_s = 0.0;
                let scale = self.chart_scale(ui);
                let atmo = self.studio_atmosphere();
                let wave = vga_charts::palette::with_atmosphere(atmo, || {
                    vga_charts::palette::with_high_contrast(self.prefs.high_contrast, || {
                        render_welcome_wave_scaled(
                            WELCOME_DIMS.0,
                            WELCOME_DIMS.1,
                            scale,
                            self.prefs.dark,
                            self.anim_phase,
                        )
                    })
                });
                ui.set_welcome_wave_image(rendered_to_slint_image(wave));
            }
        }

        if self.mode == StudioMode::Result && self.anim_result_t < 1.0 {
            self.anim_result_t = (self.anim_result_t + 0.08).min(1.0);
            let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
            if let Some(ref res) = self.result {
                let target = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                let res_g = ui.global::<ResultState>();
                res_g.set_needle_pos((0.5 + (target - 0.5) * ease) as f32);
                res_g.set_pillar_anim_t(ease as f32);
            }
            if self.active_tab == ResultTab::Overview {
                self.render_radar_to_ui(ui);
            }
        }

        // Detect DPI scale-factor, rotation, or viewport resize changes and redraw active charts + canvases
        if ui.window().size().width > 0 {
            let vp = self.viewport_signature(ui);
            if self.last_viewport != Some(vp) {
                let prev = self.last_viewport;
                self.last_viewport = Some(vp);
                let chart_dims_changed =
                    prev.is_none_or(|(pn, ps, _, _)| pn != vp.0 || ps != vp.1);
                if chart_dims_changed {
                    match self.mode {
                        StudioMode::Welcome => {
                            let scale = self.chart_scale(ui);
                            let atmo = self.studio_atmosphere();
                            let wave = vga_charts::palette::with_atmosphere(atmo, || {
                                vga_charts::palette::with_high_contrast(
                                    self.prefs.high_contrast,
                                    || {
                                        render_welcome_wave_scaled(
                                            WELCOME_DIMS.0,
                                            WELCOME_DIMS.1,
                                            scale,
                                            self.prefs.dark,
                                            self.anim_phase,
                                        )
                                    },
                                )
                            });
                            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
                        }
                        StudioMode::Result if self.result.is_some() => {
                            self.render_scrubber_to_ui(ui);
                            match self.active_tab {
                                ResultTab::Overview => self.render_radar_to_ui(ui),
                                ResultTab::Pitch => {
                                    self.render_pitch_timeline_to_ui(ui);
                                    self.render_pitch_hist_to_ui(ui);
                                }
                                ResultTab::Resonance => {
                                    self.render_vowel_to_ui(ui);
                                    self.render_vtl_to_ui(ui);
                                }
                                ResultTab::Journey => {}
                                _ => {}
                            }
                        }
                        StudioMode::Live => self.sync_live_views(ui),
                        _ => {}
                    }
                }
                // Always refresh aspect-sensitive software canvases (Observatory Sky & Focus Pitch Ribbon)
                // even when idle (Android rotation / desktop resize in HC or Glow=None).
                self.sync_motion_inputs(ui);
                self.render_kinetic_canvases_to_ui(ui, false);
            }
        }

        // Playback progress + playhead updates (tracks active playback & unconditionally resets stale UI state)
        if self.is_playing_effective() {
            if let Some(pos) = self.host.playback_pos_sec() {
                self.play_pos_s = pos;
            }
            self.sync_playback_visuals(ui, false);
        } else if ui.global::<ResultState>().get_is_playing() {
            self.stop_playback_now();
            self.play_pos_s = 0.0;
            self.sync_playback_visuals(ui, true);
        }

        // Live 24-LED meter & clipping alert (works in both Live Studio and Focus Mirror!)
        if self.mode == StudioMode::Live || self.focus_mode {
            let cap = self.host.capture_shared();
            if self.is_capturing_effective() {
                self.display_rms = cap.smooth_rms();
                self.display_peak = cap.peak_lvl();
                if self.display_peak >= 0.98 {
                    self.motion.trigger_clip_alert(true);
                }
                self.sync_live_meter(ui);
            } else if ui.get_live_active() && !self.analyzing {
                self.host.stop_live_mic();
                self.clear_live_capture_state();
                self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
                if self.result.is_some() {
                    self.dirty.insert(DirtyFlags::RESULT_MODELS);
                }
                self.sync_to_ui(ui);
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

        // Step deterministic Optical Kinetic MotionEngine & update live canvases
        self.sync_motion_inputs(ui);
        if had_pending_breakthrough {
            if let Some(is_gold) = self.pending_breakthrough.take() {
                let origin = self.motion.scene.orb_center;
                let target = self.motion.scene.rail_journey;
                self.motion.trigger_breakthrough(origin, target, is_gold);
            }
        }
        if self.motion.step(dt) {
            crate::theme_sync::set_theme_alert_blend(ui, self.motion.scene.alert_blend);
            let res_g = ui.global::<ResultState>();
            res_g.set_clip_alert_active(self.motion.scene.clip_alert);
            self.render_kinetic_canvases_to_ui(ui, false);
        }
    }
}
