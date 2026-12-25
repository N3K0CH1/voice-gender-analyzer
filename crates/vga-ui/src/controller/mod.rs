//! Unified Desktop + Android Studio Controller (`StudioController<H: PlatformHost>`):
//! - Single implementation of session takes, playback, live studio, coaching, exports, and hover state
//! - `DirtyFlags` granular UI synchronization (avoids rebuilding ~145 `SharedString`s on minor toggles)
//! - Granular `ChartCache` (`goal_mode` invalidates only radar; `narrow_charts` invalidates only responsive charts)
//! - `Weak::upgrade_in_event_loop` instant worker wakeups + `needs_20ms_timer` idle power-saving.

mod actions;
mod bindings;
mod charts;
mod live;
mod playback;
mod sync;
mod workers;

use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use slint::{ComponentHandle, SharedString, VecModel};
use vga_app::prefs::AppPrefs;
use vga_app::session::TakeRing;
use vga_app::LIVE_SR;
use vga_charts::{render_welcome_wave_scaled, LiveHistoryPoint};
use vga_core::{build_coaching, lang_idx, ui_str, AudioData, CoachItem, LiveSnapshot, VgaResult, U_SYS_DEF};

use crate::chart_cache::{ChartCache, CommonChartKey, WELCOME_DIMS};
use crate::host::{AnalysisOutcome, PlatformHost};
use crate::ui_model::{rendered_to_slint_image, UiPlatformProfile};
use crate::{AppWindow, LayoutState, ModalState, ResultState, SegmentRow};

pub use bindings::bind_ui_callbacks;

#[cfg(test)]
pub(crate) use workers::is_supported_native_header;

/// Bitflags tracking which subsets of Slint UI properties require synchronization.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyFlags(pub(super) u8);

impl DirtyFlags {
    pub const NONE: Self = Self(0);
    pub const STRINGS: Self = Self(1 << 0);
    pub const PREFS: Self = Self(1 << 1);
    pub const RESULT_MODELS: Self = Self(1 << 2);
    pub const CHARTS: Self = Self(1 << 3);
    pub const LIVE: Self = Self(1 << 4);
    pub const TOAST: Self = Self(1 << 5);
    pub const ALL: Self = Self(0b0011_1111);

    #[inline]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    #[inline]
    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }
    #[inline]
    pub fn clear(&mut self) {
        self.0 = 0;
    }
}

#[derive(Default)]
pub struct HoverState {
    pub scrubber_x: Option<f32>,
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

pub struct StudioController<H: PlatformHost> {
    pub host: H,
    pub prefs: AppPrefs,
    pub mode: i32,       // 0=welcome, 1=result, 2=live
    pub active_tab: i32, // 0..4
    pub analyzing: bool,
    pub reanalyze_pending: bool,
    pub pending_uri: Option<String>,
    pub surface_visible: bool,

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

    // Granular HiDPI chart cache + viewport tracking
    pub charts: ChartCache,
    pub(super) last_viewport: Option<(bool, u32)>,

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

    // Background DSP worker
    pub worker_rx: Option<mpsc::Receiver<AnalysisOutcome>>,
}

impl<H: PlatformHost> StudioController<H> {
    pub fn new(host: H, prefs: AppPrefs) -> Self {
        Self {
            host,
            prefs,
            mode: 0,
            active_tab: 0,
            analyzing: false,
            reanalyze_pending: false,
            pending_uri: None,
            surface_visible: true,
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
        }
    }

    /// Initialize platform flags on `LayoutState` and perform initial full sync.
    pub fn init_ui(&mut self, ui: &AppWindow) {
        let is_android = self.host.profile() == UiPlatformProfile::Android;
        let layout = ui.global::<LayoutState>();
        layout.set_is_android(is_android);
        layout.set_has_desktop_hw(self.host.has_desktop_hw());
        self.host.on_theme_changed(ui, self.prefs.dark);
        self.dirty = DirtyFlags::ALL;
        self.sync_to_ui(ui);
        if ui.window().size().width > 0 {
            let vp = (
                self.is_narrow_charts(ui),
                (self.chart_scale(ui) * 100.0).round() as u32,
            );
            self.last_viewport = Some(vp);
        }
        if !self.prefs.identity_confirmed {
            ui.global::<ModalState>().set_show_onboarding(true);
        }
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

    /// Synchronize physical window dimensions into `LayoutState` so `LayoutState.narrow-charts`
    /// is accurate even on the very first headless frame before a resize event fires.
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
            layout.set_win_width(sz.width as f32 / raw_sf);
            layout.set_win_height(sz.height as f32 / raw_sf);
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

    /// Single source of truth for chart narrow-layout bucketing read directly from `LayoutState`.
    pub fn is_narrow_charts(&self, ui: &AppWindow) -> bool {
        self.sync_viewport_to_slint(ui);
        ui.global::<LayoutState>().get_narrow_charts()
    }

    pub(crate) fn viewport_changed(&self, ui: &AppWindow) -> bool {
        if ui.window().size().width == 0 {
            return false;
        }
        let narrow = self.is_narrow_charts(ui);
        let scale_b = (self.chart_scale(ui) * 100.0).round() as u32;
        self.last_viewport != Some((narrow, scale_b))
    }

    pub(super) fn common_chart_key(&self, ui: &AppWindow) -> (CommonChartKey, f32, bool) {
        let scale = self.chart_scale(ui);
        let narrow = self.is_narrow_charts(ui);
        let key = CommonChartKey {
            res_gen: self.result_gen,
            dark: self.prefs.dark,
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
    }

    pub fn clear_live_capture_state(&mut self) {
        let cap = self.host.capture_shared();
        cap.active.store(false, Ordering::Release);
        cap.reset();
        self.live_active_flag = false;
        self.live_os_denoised = false;
        self.live_hist.clear();
        self.live_snap = LiveSnapshot::default();
        self.live_voiced_s = 0.0;
        self.live_last_elapsed_s = 0.0;
        self.display_rms = 0.0;
        self.display_peak = 0.0;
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

    /// Returns `true` when the 20ms animation/streaming timer actually has work to perform.
    /// When `false` (e.g., occluded window or idle on a static Result tab), hosts can skip work
    /// or pause the 50 Hz timer for ~0% idle CPU/battery usage.
    pub fn needs_20ms_timer(&self, ui: &AppWindow) -> bool {
        if !self.surface_visible || self.host.is_window_occluded() {
            return false;
        }
        let modals = ui.global::<ModalState>();
        let welcome_anim = self.mode == 0
            && !modals.get_show_settings()
            && !modals.get_show_help()
            && !modals.get_show_onboarding();
        let result_anim = self.mode == 1
            && (self.anim_result_t < 1.0
                || self.is_playing_effective()
                || ui.global::<ResultState>().get_is_playing());
        let live_anim = self.mode == 2
            && (self.is_capturing_effective()
                || ui.get_live_active()
                || self.display_rms > 0.0005
                || self.display_peak > 0.0005);
        welcome_anim
            || result_anim
            || live_anim
            || self.analyzing
            || self.reanalyze_pending
            || self.toast_until.is_some()
            || self.copied_until.is_some()
            || !self.dirty.is_empty()
            || self.viewport_changed(ui)
    }

    pub fn tick_20ms(&mut self, ui: &AppWindow) {
        self.drain_host_events(ui);

        let now = Instant::now();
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

        self.poll_worker(ui);

        if self.reanalyze_pending
            && !self.analyzing
            && !self.is_capturing_effective()
            && self.mode == 1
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
        if self.mode == 0
            && !modals.get_show_settings()
            && !modals.get_show_help()
            && !modals.get_show_onboarding()
        {
            self.anim_phase += 0.045;
            let scale = self.chart_scale(ui);
            let wave = render_welcome_wave_scaled(
                WELCOME_DIMS.0,
                WELCOME_DIMS.1,
                scale,
                self.prefs.dark,
                self.anim_phase,
            );
            ui.set_welcome_wave_image(rendered_to_slint_image(wave));
        }

        if self.mode == 1 && self.anim_result_t < 1.0 {
            self.anim_result_t = (self.anim_result_t + 0.08).min(1.0);
            let ease = 1.0 - (1.0 - self.anim_result_t).powi(3);
            if let Some(ref res) = self.result {
                let target = ((100.0 - res.female_pct) / 100.0).clamp(0.01, 0.99);
                let res_g = ui.global::<ResultState>();
                res_g.set_needle_pos((0.5 + (target - 0.5) * ease) as f32);
                res_g.set_pillar_anim_t(ease as f32);
            }
            if self.active_tab == 0 {
                self.render_radar_to_ui(ui);
            }
        }

        // Detect DPI scale-factor or narrow-viewport resize changes and redraw active charts
        if ui.window().size().width > 0 {
            let narrow = self.is_narrow_charts(ui);
            let scale_b = (self.chart_scale(ui) * 100.0).round() as u32;
            let vp = (narrow, scale_b);
            if self.last_viewport != Some(vp) {
                self.last_viewport = Some(vp);
                match self.mode {
                    0 => {
                        let scale = self.chart_scale(ui);
                        let wave = render_welcome_wave_scaled(
                            WELCOME_DIMS.0,
                            WELCOME_DIMS.1,
                            scale,
                            self.prefs.dark,
                            self.anim_phase,
                        );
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

        // Playback progress + playhead updates
        if self.mode == 1 && self.is_playing_effective() {
            if let Some(pos) = self.host.playback_pos_sec() {
                self.play_pos_s = pos;
            }
            self.sync_playback_visuals(ui, false);
        } else if self.mode == 1 && ui.global::<ResultState>().get_is_playing() {
            self.stop_playback_now();
            self.play_pos_s = 0.0;
            self.sync_playback_visuals(ui, true);
        }

        // Live 24-LED meter smooth animation (20ms, wait-free atomics)
        if self.mode == 2 {
            let cap = self.host.capture_shared();
            if self.is_capturing_effective() {
                self.display_rms = cap.smooth_rms();
                self.display_peak = cap.peak_lvl();
                self.sync_live_meter(ui);
            } else if ui.get_live_active() {
                self.host.stop_live_mic();
                self.live_active_flag = false;
                self.dirty.insert(DirtyFlags::PREFS.union(DirtyFlags::LIVE));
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
    }
}
