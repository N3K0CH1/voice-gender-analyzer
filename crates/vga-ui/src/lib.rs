//! Shared Slint UI, modular views/modals, `PlatformHost` contract, granular `ChartCache`,
//! pure-Rust `ShortcutRouter`, and unified `StudioController<H>` for Desktop & Android.
//! Copyright (C) 2026 N3K0CH1 — GNU GPL-3.0 (+ Section 7(b)/(c) Attribution Notice).

slint::include_modules!();

pub mod chart_cache;
pub mod controller;
pub mod host;
pub mod shortcuts;
pub mod ui_model;

#[cfg(test)]
mod tests;

pub use chart_cache::{ChartCache, CommonChartKey};
pub use controller::{bind_ui_callbacks, DirtyFlags, HoverState, StudioController};
pub use host::{
    AnalysisOk, AnalysisOutcome, ExportKind, ExportPayload, HostEvent, MockHost, PathDecoderFn,
    PlatformHost,
};
pub use shortcuts::{route_shortcut, ShortcutAction, ShortcutContext};
pub use ui_model::{
    build_coaching_model, build_details_models, build_lang_model, build_pillars_model,
    build_pitch_kpis, build_prompt_model, build_res_kpis, build_takes_model, build_ui_strings,
    rendered_to_slint_image, studio_icon_image, UiPlatformProfile,
};
