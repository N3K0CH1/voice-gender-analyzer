//! Shared Slint UI, modular views/modals, `PlatformHost` contract, granular `ChartCache`,
//! pure-Rust `ShortcutRouter`, deterministic `MotionEngine`, zero-`unsafe` `software_canvas`,
//! and unified `StudioController<H>` for Desktop & Android.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice).

slint::include_modules!();

pub mod chart_cache;
pub mod controller;
pub mod host;
pub mod icons;
pub mod motion;
pub mod shortcuts;
pub mod software_canvas;
pub mod theme_sync;
pub mod ui_model;
mod ui_strings_gen;

#[cfg(test)]
mod tests;

pub use chart_cache::{ChartCache, CommonChartKey};
pub use controller::{
    bind_ui_callbacks, DirtyFlags, HoverState, ResultTab, StudioController, StudioMode,
};
pub use host::{
    AnalysisOk, AnalysisOutcome, ExportKind, ExportPayload, HostEvent, MockHost, PathDecoderFn,
    PlatformHost,
};
pub use icons::init_icons;
pub use motion::{
    compute_satellites_layout, glow_scale_from_str, goal_arc_span, is_female_pct_in_goal,
    observatory_goal_band_for_mode, pitch_goal_band_for_mode, semantic_acoustic_rgb, CoreSatellite,
    MotionEngine, ObservatoryStar,
    OverlayFxState, SatelliteProjection, Spring, SpringPreset, VisualSceneState,
};
pub use shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
pub use software_canvas::{
    render_observatory_sky, render_observatory_sky_scaled, render_pitch_ribbon,
    render_pitch_ribbon_scaled, render_vocal_core,
};
pub use theme_sync::{set_theme_alert_blend, set_theme_gpu_atmosphere, sync_resolved_theme};
pub use ui_model::{
    build_coaching_model, build_command_items, build_details_models, build_journey_models,
    build_lang_model, build_pillars_model, build_pitch_kpis, build_prompt_model, build_res_kpis,
    build_satellite_pills, build_takes_model, build_ui_strings, format_primary_pct,
    rendered_to_slint_image, studio_icon_image, CommandPaletteContext, UiPlatformProfile,
};
