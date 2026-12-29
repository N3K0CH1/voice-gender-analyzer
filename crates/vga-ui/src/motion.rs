//! Vocal Core v3 — Deterministic Rust Spring Physics, Acoustic Scene State & Transient Optical FX.
//! Zero `unsafe` code; shared identically across Desktop GPU renderer, Desktop/Android `tiny-skia`
//! software canvas, and headless self-test/QA verification.

#![forbid(unsafe_code)]

use vga_tokens::{
    StudioAtmosphere, BALANCED_DARK, BALANCED_LIGHT, FEMALE_DARK, FEMALE_LIGHT, GOLD_DARK,
    MALE_DARK, MALE_LIGHT, SPRING_BOUNCY, SPRING_HEAVY, SPRING_SMOOTH, SPRING_SNAPPY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpringPreset {
    Snappy,
    Bouncy,
    Smooth,
    Heavy,
}

impl SpringPreset {
    pub const fn params(self) -> (f32, f32, f32) {
        match self {
            Self::Snappy => SPRING_SNAPPY,
            Self::Bouncy => SPRING_BOUNCY,
            Self::Smooth => SPRING_SMOOTH,
            Self::Heavy => SPRING_HEAVY,
        }
    }
}

/// Second-order critically/under-damped spring with fixed <= 1/240s substeps for frame-rate stability.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Spring {
    pub const fn new(initial: f32, preset: SpringPreset) -> Self {
        let (stiffness, damping, mass) = preset.params();
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness,
            damping,
            mass,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    pub fn snap(&mut self, val: f32) {
        if val.is_finite() {
            self.value = val;
            self.target = val;
            self.velocity = 0.0;
        }
    }

    pub fn impulse(&mut self, dv: f32) {
        if dv.is_finite() {
            self.velocity += dv;
        }
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.0008 && self.velocity.abs() < 0.002
    }

    pub fn step(&mut self, dt: f32) -> f32 {
        if !self.value.is_finite() || !self.velocity.is_finite() || !self.target.is_finite() {
            let safe = if self.target.is_finite() { self.target } else { 0.0 };
            self.value = safe;
            self.target = safe;
            self.velocity = 0.0;
            return self.value;
        }
        if !dt.is_finite() {
            return self.value;
        }
        let clamped_dt = dt.clamp(0.0, 0.08);
        if clamped_dt <= 0.0 {
            return self.value;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return self.value;
        }
        let substeps = ((clamped_dt * 240.0).ceil() as u32).clamp(1, 20);
        let h = clamped_dt / substeps as f32;
        for _ in 0..substeps {
            let force =
                -self.stiffness * (self.value - self.target) - self.damping * self.velocity;
            let accel = force / self.mass;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if !self.value.is_finite() || !self.velocity.is_finite() || self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }
}

/// One of the 5 psychoacoustic pillars mapped 1:1 to an orbiting satellite around the Vocal Core.
#[derive(Debug, Clone)]
pub struct CoreSatellite {
    pub index: usize,
    pub rgb: [f32; 3],
    pub weight: f32,       // 0.38, 0.24, 0.14, 0.12, 0.12
    pub alignment: f32,    // 0.0..1.0 female likelihood (or 0.5 unmeasured)
    pub measured: bool,
    pub highlighted: bool, // true when matching Pillar Card / Radar axis / Legend pill is hovered
    pub phase_offset: f32,
}

/// One in-session voice take mapped as a jewel star inside the Voice Journey Observatory Sky.
#[derive(Debug, Clone)]
pub struct ObservatoryStar {
    pub index: usize,
    pub x: f32, // normalized 0.12..0.88 (chronological take progression)
    pub y: f32, // normalized 0.16..0.84 (pitch 80..300 Hz mapped top=high, bottom=low)
    pub size: f32, // 0.35..1.0 (voiced duration weight)
    pub rgb: [f32; 3],
    pub verdict_kind: i32, // 1=female, 2=male, 3=balanced (matches repo-wide verdict encoding)
    pub in_goal: bool,
    pub is_active: bool,
    pub is_baseline: bool,
    pub hovered: bool,
}

/// Short-lived (<= 1.2s) transient Layer 3 optical FX state.
#[derive(Debug, Clone, Copy)]
pub struct OverlayFxState {
    /// Dead-center Champagne Gold dual refraction shockwave + 32 pinpoint star sparks.
    pub shockwave_active: bool,
    pub shockwave_progress: f32, // 0..1
    pub shockwave_origin: [f32; 2],
    pub shockwave_is_gold: bool,

    /// 4-point star Supernova Comet arcing from Vocal Core onto the Voice Journey (`✦`) rail icon.
    pub supernova_active: bool,
    pub supernova_progress: f32, // 0..1
    pub supernova_from: [f32; 2],
    pub supernova_to: [f32; 2],
    pub supernova_rgb: [f32; 3],

    /// Magnetic audio-drop portal dust attraction (`0..1`).
    pub magnetic_drag: f32,
    pub cursor_norm: [f32; 2],
}

impl Default for OverlayFxState {
    fn default() -> Self {
        Self {
            shockwave_active: false,
            shockwave_progress: 0.0,
            shockwave_origin: [0.5, 0.42],
            shockwave_is_gold: true,
            supernova_active: false,
            supernova_progress: 0.0,
            supernova_from: [0.5, 0.42],
            supernova_to: [0.032, 0.42],
            supernova_rgb: GOLD_DARK,
            magnetic_drag: 0.0,
            cursor_norm: [0.5, 0.5],
        }
    }
}

/// Complete live visual scene snapshot shared between `StudioController`, `software_canvas`,
/// and Desktop's 3-layer OpenGL `vga-gpu` shader pipeline.
#[derive(Debug, Clone)]
pub struct VisualSceneState {
    pub time_secs: f32,
    pub dark_mode: bool,
    pub high_contrast: bool,
    pub accent_index: u32, // 0=Prism, 1=Aurora, 2=Velvet, 3=Mint, 4=Mono
    pub glow_scale: f32,   // 0.0=None, 0.45=Subtle, 1.0=Vivid, 1.5=Ultra
    pub focus_mode: bool,
    pub live_active: bool,
    pub playing: bool,
    pub analyzing: bool,
    pub has_result: bool,
    pub goal_mode: i32, // 0=none, 1=female, 2=male, 3=nonbinary

    /// Acoustic telemetry inputs
    pub female_pct: f32, // 0..100
    pub f0_hz: f32,
    pub rms_norm: f32, // 0..1
    pub in_goal: bool,
    pub goal_streak_s: f32,
    pub clip_alert: bool,

    /// Spring-smoothed continuous channels
    pub dark_blend: f32,      // 0.0 (Porcelain Light) .. 1.0 (Obsidian Dark)
    pub alert_blend: f32,     // 0.0 .. 1.0 smooth crimson clipping/error wash
    pub alert_agitation: f32, // 0.0 .. 1.0 kinetic Core shudder amplitude
    pub voice_energy: f32,    // 0.0 (idle) .. 1.35 (loud voiced surge)
    pub voice_mood: f32,      // 0.0 (100% Female) .. 0.5 (Balanced) .. 1.0 (100% Male)
    pub record_flare: f32,    // 0.0 .. 1.0 scarce Champagne Gold lock-in / breakthrough halo
    pub focus_blend: f32,     // 0.0 .. 1.0 Focus Mirror blend
    pub cursor_parallax: [f32; 2],

    /// Live DPI-exact normalized centers from Slint layout
    pub orb_center: [f32; 2],
    pub rail_journey: [f32; 2],
    pub starmap_active: bool,
    pub starmap_aspect: f32,

    pub satellites: Vec<CoreSatellite>,
    /// 96 recent pitch samples mapped to 0..1 (70..320 Hz); negative = unvoiced/silence.
    pub pitch_ribbon_samples: Vec<f32>,
    /// Shaded target pitch band `(low_norm, high_norm)` matching active Voice Goal.
    pub pitch_goal_band: [f32; 2],
    pub stars: Vec<ObservatoryStar>,
    pub overlay: OverlayFxState,
}

impl Default for VisualSceneState {
    fn default() -> Self {
        Self {
            time_secs: 0.0,
            dark_mode: true,
            high_contrast: false,
            accent_index: 0,
            glow_scale: 1.0,
            focus_mode: false,
            live_active: false,
            playing: false,
            analyzing: false,
            has_result: false,
            goal_mode: 0,
            female_pct: 50.0,
            f0_hz: 0.0,
            rms_norm: 0.0,
            in_goal: false,
            goal_streak_s: 0.0,
            clip_alert: false,
            dark_blend: 1.0,
            alert_blend: 0.0,
            alert_agitation: 0.0,
            voice_energy: 0.0,
            voice_mood: 0.5,
            record_flare: 0.0,
            focus_blend: 0.0,
            cursor_parallax: [0.0, 0.0],
            orb_center: [0.5, 0.35],
            rail_journey: [0.032, 0.42],
            starmap_active: false,
            starmap_aspect: 4.5,
            satellites: Vec::new(),
            pitch_ribbon_samples: Vec::new(),
            pitch_goal_band: [0.38, 0.72],
            stars: Vec::new(),
            overlay: OverlayFxState::default(),
        }
    }
}

/// Returns invariant semantic acoustic color for Female (kind=1), Male (kind=2), Balanced/Overlap (kind=3).
pub fn semantic_acoustic_rgb(female_pct: f32, dark: bool) -> [f32; 3] {
    let f = if dark { FEMALE_DARK } else { FEMALE_LIGHT };
    let b = if dark { BALANCED_DARK } else { BALANCED_LIGHT };
    let m = if dark { MALE_DARK } else { MALE_LIGHT };
    let t = (1.0 - (female_pct / 100.0).clamp(0.0, 1.0)).clamp(0.0, 1.0); // 0=Female, 0.5=Balanced, 1=Male
    if t <= 0.5 {
        let u = t * 2.0;
        [
            f[0] + (b[0] - f[0]) * u,
            f[1] + (b[1] - f[1]) * u,
            f[2] + (b[2] - f[2]) * u,
        ]
    } else {
        let u = (t - 0.5) * 2.0;
        [
            b[0] + (m[0] - b[0]) * u,
            b[1] + (m[1] - b[1]) * u,
            b[2] + (m[2] - b[2]) * u,
        ]
    }
}

/// Deterministic spring & kinetic FX engine with injectable `dt` and automatic `0 Hz` idle freeze (`3.0s`).
pub struct MotionEngine {
    pub scene: VisualSceneState,
    dark_spring: Spring,
    alert_spring: Spring,
    agitation_spring: Spring,
    energy_spring: Spring,
    mood_spring: Spring,
    flare_spring: Spring,
    focus_spring: Spring,
    drag_spring: Spring,
    px_spring: Spring,
    py_spring: Spring,
    idle_secs: f32,
    alert_hold_secs: f32,
    breakthrough_hold_secs: f32,
}

impl MotionEngine {
    pub fn new(dark: bool, accent_variant: &str, high_contrast: bool, glow_intensity: &str) -> Self {
        let dark_v = if dark { 1.0 } else { 0.0 };
        let scene = VisualSceneState {
            dark_mode: dark,
            dark_blend: dark_v,
            high_contrast,
            accent_index: StudioAtmosphere::from_key(accent_variant).index(),
            glow_scale: glow_scale_from_str(glow_intensity, high_contrast),
            ..Default::default()
        };
        Self {
            scene,
            dark_spring: Spring::new(dark_v, SpringPreset::Smooth),
            alert_spring: Spring::new(0.0, SpringPreset::Snappy),
            agitation_spring: Spring::new(0.0, SpringPreset::Bouncy),
            energy_spring: Spring::new(0.0, SpringPreset::Snappy),
            mood_spring: Spring::new(0.5, SpringPreset::Smooth),
            flare_spring: Spring::new(0.0, SpringPreset::Smooth),
            focus_spring: Spring::new(0.0, SpringPreset::Smooth),
            drag_spring: Spring::new(0.0, SpringPreset::Snappy),
            px_spring: Spring::new(0.0, SpringPreset::Heavy),
            py_spring: Spring::new(0.0, SpringPreset::Heavy),
            idle_secs: 3.0,
            alert_hold_secs: 0.0,
            breakthrough_hold_secs: 0.0,
        }
    }

    pub fn sync_theme(
        &mut self,
        dark: bool,
        accent_variant: &str,
        high_contrast: bool,
        glow_intensity: &str,
    ) {
        let changed = self.scene.dark_mode != dark
            || self.scene.high_contrast != high_contrast
            || self.scene.accent_index != StudioAtmosphere::from_key(accent_variant).index()
            || (self.scene.glow_scale - glow_scale_from_str(glow_intensity, high_contrast)).abs()
                > 0.001;
        self.scene.dark_mode = dark;
        self.scene.high_contrast = high_contrast;
        self.scene.accent_index = StudioAtmosphere::from_key(accent_variant).index();
        self.scene.glow_scale = glow_scale_from_str(glow_intensity, high_contrast);
        self.dark_spring.set_target(if dark { 1.0 } else { 0.0 });
        if high_contrast {
            self.dark_spring.snap(if dark { 1.0 } else { 0.0 });
            self.scene.dark_blend = self.dark_spring.value;
        }
        if changed {
            self.wake();
        }
    }

    pub fn wake(&mut self) {
        self.idle_secs = 0.0;
    }

    /// Clear all transient alert/clipping/breakthrough/drag FX and snap their springs to zero.
    pub fn reset_transient_state(&mut self) {
        self.alert_hold_secs = 0.0;
        self.breakthrough_hold_secs = 0.0;
        self.scene.clip_alert = false;
        self.alert_spring.snap(0.0);
        self.agitation_spring.snap(0.0);
        self.flare_spring.snap(0.0);
        self.drag_spring.snap(0.0);
        self.scene.alert_blend = 0.0;
        self.scene.alert_agitation = 0.0;
        self.scene.record_flare = 0.0;
        self.scene.overlay = OverlayFxState::default();
    }

    /// Snap all springs to their current targets and enter `0 Hz` idle freeze immediately.
    pub fn snap_settled(&mut self) {
        self.dark_spring.snap(self.dark_spring.target);
        self.alert_spring.snap(self.alert_spring.target);
        self.agitation_spring.snap(self.agitation_spring.target);
        self.energy_spring.snap(self.energy_spring.target);
        self.mood_spring.snap(self.mood_spring.target);
        self.flare_spring.snap(self.flare_spring.target);
        self.focus_spring.snap(self.focus_spring.target);
        self.drag_spring.snap(self.drag_spring.target);
        self.px_spring.snap(self.px_spring.target);
        self.py_spring.snap(self.py_spring.target);
        self.scene.dark_blend = self.dark_spring.value;
        self.scene.alert_blend = self.alert_spring.value;
        self.scene.alert_agitation = self.agitation_spring.value;
        self.scene.voice_energy = self.energy_spring.value;
        self.scene.voice_mood = self.mood_spring.value;
        self.scene.record_flare = self.flare_spring.value;
        self.scene.focus_blend = self.focus_spring.value;
        self.scene.overlay.magnetic_drag = self.drag_spring.value;
        self.scene.overlay.shockwave_active = false;
        self.scene.overlay.supernova_active = false;
        self.alert_hold_secs = 0.0;
        self.breakthrough_hold_secs = 0.0;
        self.idle_secs = 3.0;
    }

    pub fn set_cursor_norm(&mut self, nx: f32, ny: f32) {
        if !nx.is_finite() || !ny.is_finite() {
            return;
        }
        let cx = nx.clamp(0.0, 1.0);
        let cy = ny.clamp(0.0, 1.0);
        self.scene.overlay.cursor_norm = [cx, cy];
        self.px_spring.set_target((cx - 0.5) * 2.0);
        self.py_spring.set_target((cy - 0.5) * 2.0);
        if self.scene.live_active || self.scene.focus_mode || self.scene.starmap_active || self.drag_spring.target > 0.05 {
            self.wake();
        }
    }

    pub fn has_magnetic_drag(&self) -> bool {
        self.drag_spring.target > 0.01 || self.scene.overlay.magnetic_drag > 0.01
    }

    pub fn set_drop_hover(&mut self, active: bool) {
        self.drag_spring.set_target(if active { 1.0 } else { 0.0 });
        self.wake();
    }

    pub fn set_focus_mode(&mut self, active: bool) {
        self.scene.focus_mode = active;
        self.focus_spring.set_target(if active { 1.0 } else { 0.0 });
        self.wake();
    }

    /// Trigger crimson chrome wash for general non-clipping error toasts (leaves `clip_alert` false).
    pub fn trigger_error_wash(&mut self) {
        self.alert_hold_secs = 1.6;
        self.alert_spring.set_target(1.0);
        self.wake();
    }

    /// Trigger crimson clipping mood wash + kinetic Core shudder (impulse only on rising edge).
    pub fn trigger_clip_alert(&mut self, active: bool) {
        if active {
            let rising = !self.scene.clip_alert;
            self.scene.clip_alert = true;
            self.alert_hold_secs = 1.6;
            self.alert_spring.set_target(1.0);
            self.agitation_spring.set_target(1.0);
            if rising {
                self.agitation_spring.impulse(2.2);
            }
            self.wake();
        } else {
            self.alert_hold_secs = 0.0;
            self.scene.clip_alert = false;
            self.alert_spring.set_target(0.0);
            self.agitation_spring.set_target(0.0);
            self.wake();
        }
    }

    /// Trigger scarce Champagne Gold breakthrough shockwave + 4-point Supernova Comet to Journey (`✦`).
    pub fn trigger_breakthrough(&mut self, origin: [f32; 2], journey_target: [f32; 2], is_gold: bool) {
        if self.scene.high_contrast || self.scene.glow_scale <= 0.01 {
            return;
        }
        self.scene.overlay.shockwave_active = true;
        self.scene.overlay.shockwave_progress = 0.0;
        self.scene.overlay.shockwave_origin = origin;
        self.scene.overlay.shockwave_is_gold = is_gold;

        self.scene.overlay.supernova_active = true;
        self.scene.overlay.supernova_progress = 0.0;
        self.scene.overlay.supernova_from = origin;
        self.scene.overlay.supernova_to = journey_target;
        self.scene.overlay.supernova_rgb = if is_gold {
            GOLD_DARK
        } else {
            semantic_acoustic_rgb(self.scene.female_pct, self.scene.dark_mode)
        };

        if is_gold {
            self.breakthrough_hold_secs = 2.4;
            self.flare_spring.set_target(1.0);
            self.flare_spring.impulse(1.4);
        } else {
            self.breakthrough_hold_secs = 0.0;
        }
        self.wake();
    }

    /// Returns `true` when the engine has active motion/FX and should keep ticking at 50–60 Hz.
    /// Automatically settles to `0 Hz` after `3.0s` of calm idle for `< 0.5%` CPU usage!
    pub fn is_active(&self) -> bool {
        let fx_active = self.scene.overlay.shockwave_active
            || self.scene.overlay.supernova_active
            || self.drag_spring.target > 0.01
            || self.alert_hold_secs > 0.0
            || self.breakthrough_hold_secs > 0.0;
        let springs_moving = !self.dark_spring.is_settled()
            || !self.alert_spring.is_settled()
            || !self.agitation_spring.is_settled()
            || !self.energy_spring.is_settled()
            || !self.mood_spring.is_settled()
            || !self.flare_spring.is_settled()
            || !self.focus_spring.is_settled()
            || !self.drag_spring.is_settled();
        let ambient_allowed = !self.scene.high_contrast && self.scene.glow_scale > 0.01;
        let continuous = self.scene.live_active
            || self.scene.playing
            || self.scene.analyzing
            || (ambient_allowed && (self.scene.starmap_active || self.scene.focus_mode));
        fx_active || springs_moving || continuous || self.idle_secs < 3.0
    }

    /// Step physics and transient FX forward by `dt` seconds. Returns `true` if visuals changed.
    pub fn step(&mut self, dt: f32) -> bool {
        if !dt.is_finite() {
            return false;
        }
        let dt = dt.clamp(0.0, 0.08);
        if !self.is_active() {
            return false;
        }

        // Update timed holds (clipping wash decay, breakthrough gold halo decay)
        if self.alert_hold_secs > 0.0 {
            self.alert_hold_secs = (self.alert_hold_secs - dt).max(0.0);
            if self.alert_hold_secs <= 0.0 {
                self.scene.clip_alert = false;
                self.alert_spring.set_target(0.0);
                self.agitation_spring.set_target(0.0);
            }
        }
        if self.breakthrough_hold_secs > 0.0 {
            self.breakthrough_hold_secs = (self.breakthrough_hold_secs - dt).max(0.0);
        }

        // Compute spring targets from live acoustic state
        let energy_target = if self.scene.live_active {
            (0.18 + self.scene.rms_norm * 1.15).clamp(0.12, 1.35)
        } else if self.scene.playing {
            (0.24 + self.scene.rms_norm * 0.92).clamp(0.18, 1.15)
        } else if self.scene.analyzing {
            0.78
        } else if self.scene.has_result {
            0.14
        } else {
            0.06
        };
        self.energy_spring.set_target(energy_target);

        let mood_target = if self.scene.has_result || self.scene.live_active {
            (1.0 - (self.scene.female_pct / 100.0).clamp(0.0, 1.0)).clamp(0.0, 1.0)
        } else {
            0.5
        };
        self.mood_spring.set_target(mood_target);

        let flare_target = if self.breakthrough_hold_secs > 0.0
            || (self.scene.in_goal && self.scene.goal_streak_s >= 3.0)
        {
            1.0
        } else {
            0.0
        };
        self.flare_spring.set_target(flare_target);

        // Advance time & springs
        self.scene.time_secs += dt;
        self.scene.dark_blend = self.dark_spring.step(dt).clamp(0.0, 1.0);
        self.scene.alert_blend = self.alert_spring.step(dt).clamp(0.0, 1.0);
        self.scene.alert_agitation = self.agitation_spring.step(dt).clamp(0.0, 1.0);
        self.scene.voice_energy = self.energy_spring.step(dt).clamp(0.0, 1.4);
        self.scene.voice_mood = self.mood_spring.step(dt).clamp(0.0, 1.0);
        self.scene.record_flare = self.flare_spring.step(dt).clamp(0.0, 1.0);
        self.scene.focus_blend = self.focus_spring.step(dt).clamp(0.0, 1.0);
        self.scene.overlay.magnetic_drag = self.drag_spring.step(dt).clamp(0.0, 1.0);
        self.scene.cursor_parallax = [self.px_spring.step(dt), self.py_spring.step(dt)];

        // Advance Layer 3 transient FX (<= 1.2s)
        if self.scene.overlay.shockwave_active {
            self.scene.overlay.shockwave_progress += dt / 1.05;
            if self.scene.overlay.shockwave_progress >= 1.0 {
                self.scene.overlay.shockwave_active = false;
                self.scene.overlay.shockwave_progress = 0.0;
            }
        }
        if self.scene.overlay.supernova_active {
            self.scene.overlay.supernova_progress += dt / 0.85;
            if self.scene.overlay.supernova_progress >= 1.0 {
                self.scene.overlay.supernova_active = false;
                self.scene.overlay.supernova_progress = 0.0;
            }
        }

        // Track calm idle countdown for 0 Hz idle freeze
        let ambient_allowed = !self.scene.high_contrast && self.scene.glow_scale > 0.01;
        let actively_driven = self.scene.live_active
            || self.scene.playing
            || self.scene.analyzing
            || (ambient_allowed && (self.scene.starmap_active || self.scene.focus_mode))
            || self.scene.overlay.shockwave_active
            || self.scene.overlay.supernova_active
            || self.alert_hold_secs > 0.0
            || self.breakthrough_hold_secs > 0.0;
        if actively_driven {
            self.idle_secs = 0.0;
        } else {
            self.idle_secs += dt;
        }

        true
    }
}

pub fn glow_scale_from_str(glow_intensity: &str, high_contrast: bool) -> f32 {
    if high_contrast {
        return 0.0;
    }
    match glow_intensity {
        "none" => 0.0,
        "subtle" => 0.45,
        "ultra" => 1.50,
        _ => 1.0,
    }
}

/// Goal target pitch band normalized to `[0, 1]` on the `70..320 Hz` Focus Pitch Ribbon scale.
pub fn pitch_goal_band_for_mode(goal_mode: i32) -> [f32; 2] {
    let norm = |hz: f32| ((hz - 70.0) / 250.0).clamp(0.02, 0.98);
    match goal_mode {
        1 => [norm(175.0), norm(255.0)], // Female typical target band
        2 => [norm(95.0), norm(150.0)],  // Male typical target band
        3 => [norm(148.0), norm(188.0)], // Balanced / Non-binary overlap band
        _ => [norm(145.0), norm(215.0)],
    }
}

/// Goal target pitch band normalized to `[0, 1]` on the `80..300 Hz` Observatory Star Map scale
/// (matching `ObservatoryStar.y = 0.84 - ((f0 - 80)/220)*0.68`). Returns `[0.0, 0.0]` when no goal is set.
pub fn observatory_goal_band_for_mode(goal_mode: i32) -> [f32; 2] {
    let norm = |hz: f32| ((hz - 80.0) / 220.0).clamp(0.0, 1.0);
    match goal_mode {
        1 => [norm(175.0), norm(255.0)], // Female typical target band
        2 => [norm(95.0), norm(150.0)],  // Male typical target band
        3 => [norm(148.0), norm(188.0)], // Balanced / Non-binary overlap band
        _ => [0.0, 0.0],
    }
}

/// Returns `true` when `female_pct` lies within the selected Voice Goal's psychoacoustic zone.
pub fn is_female_pct_in_goal(female_pct: f32, goal_mode: i32) -> bool {
    match goal_mode {
        1 => female_pct >= 65.0,
        2 => female_pct <= 35.0,
        3 => (38.0..=62.0).contains(&female_pct),
        _ => false,
    }
}

/// Shared 3D orbital projection for the up-to-5 Psychoacoustic Pillar Satellites,
/// consumed by both `vga-gpu` shaders and `software_canvas` so CPU & GPU geometry cannot drift.
#[derive(Clone, Copy, Debug)]
pub struct SatelliteProjection {
    pub count: i32,
    pub pos_rad: [f32; 20],
    pub color_hi: [f32; 20],
    pub any_hover: f32,
}

pub fn compute_satellites_layout(scene: &VisualSceneState) -> SatelliteProjection {
    let mut pos_rad = [0.0f32; 20];
    let mut color_hi = [0.0f32; 20];
    let mut any_hover = 0.0f32;
    let count = scene.satellites.len().min(5);
    for (i, sat) in scene.satellites.iter().take(5).enumerate() {
        let speed_mult = 0.58 + scene.voice_energy.min(1.2) * 0.72 + (i as f32) * 0.14;
        let ang = scene.time_secs * speed_mult + sat.phase_offset;
        let orbit_rx = 0.62 + (i % 3) as f32 * 0.065;
        let orbit_ry = orbit_rx * 0.44;
        let tilt = (i as f32 - 2.0) * 0.36;
        let lx = ang.cos() * orbit_rx;
        let ly = ang.sin() * orbit_ry;
        let sx = lx * tilt.cos() - ly * tilt.sin();
        let sy = lx * tilt.sin() + ly * tilt.cos();
        let sz = ang.sin(); // -1 behind Core, +1 in front
        let sr = 0.038 + sat.weight.clamp(0.10, 0.40) * 0.085;
        pos_rad[i * 4] = sx;
        pos_rad[i * 4 + 1] = sy;
        pos_rad[i * 4 + 2] = sz;
        pos_rad[i * 4 + 3] = sr;

        color_hi[i * 4] = sat.rgb[0];
        color_hi[i * 4 + 1] = sat.rgb[1];
        color_hi[i * 4 + 2] = sat.rgb[2];
        color_hi[i * 4 + 3] = if sat.highlighted {
            1.0
        } else if sat.measured {
            0.5
        } else {
            0.0
        };
        if sat.highlighted {
            any_hover = 1.0;
        }
    }
    SatelliteProjection {
        count: count as i32,
        pos_rad,
        color_hi,
        any_hover,
    }
}

/// Shared Voice Goal bezel alignment arc span `[0.18..0.96]` for both `vga-gpu` and `software_canvas`.
pub fn goal_arc_span(scene: &VisualSceneState) -> f32 {
    if !scene.has_result && !scene.live_active {
        return 0.28 + 0.08 * (scene.time_secs * 0.6).sin().abs();
    }
    match scene.goal_mode {
        1 => (scene.female_pct / 100.0).clamp(0.18, 0.96),
        2 => ((100.0 - scene.female_pct) / 100.0).clamp(0.18, 0.96),
        3 => (1.0 - (scene.female_pct - 50.0).abs() / 50.0).clamp(0.18, 0.96),
        _ => (0.35 + (scene.female_pct - 50.0).abs() / 85.0).clamp(0.24, 0.92),
    }
}
