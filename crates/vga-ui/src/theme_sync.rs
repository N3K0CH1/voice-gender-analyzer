//! Pushes `vga_tokens::ResolvedTheme` into flat Slint `Theme` properties whenever any theme
//! input (`dark`, `high_contrast`, `accent_variant`, `gpu_atmosphere_active`, `glow_intensity`,
//! or `alert_blend`) changes. Eliminates 113 nested ternary binding trees from Slint codegen.

use slint::{Color, ComponentHandle};
use vga_tokens::{ResolvedTheme, StudioAtmosphere};

use crate::{AppWindow, Theme};

#[inline]
fn col(rgba: [u8; 4]) -> Color {
    Color::from_argb_u8(rgba[3], rgba[0], rgba[1], rgba[2])
}

/// Reads the current input properties on `Theme` (`dark`, `high_contrast`, `accent_variant`,
/// `gpu_atmosphere_active`, `glow_intensity`, `alert_blend`), computes `ResolvedTheme` once in
/// Rust, and updates all flat Slint palette properties.
pub fn sync_resolved_theme(ui: &AppWindow) {
    let t = ui.global::<Theme>();
    let dark = t.get_dark();
    let hc = t.get_high_contrast();
    let atmo_s = t.get_accent_variant();
    let atmo = StudioAtmosphere::from_key(atmo_s.as_str());
    let gpu = t.get_gpu_atmosphere_active();
    let glow = t.get_glow_intensity();
    let alert = t.get_alert_blend();

    let r = ResolvedTheme::resolve(dark, hc, atmo, gpu, glow.as_str(), alert);
    apply_resolved_theme(&t, &r);
}

/// Updates `Theme.alert_blend` and refreshes the resolved palette if the blend changed meaningfully.
pub fn set_theme_alert_blend(ui: &AppWindow, alert_blend: f32) {
    let t = ui.global::<Theme>();
    let clamped = alert_blend.clamp(0.0, 1.0);
    if (t.get_alert_blend() - clamped).abs() >= 0.0005 {
        t.set_alert_blend(clamped);
        sync_resolved_theme(ui);
    }
}

/// Updates `Theme.gpu_atmosphere_active` and refreshes the resolved surface alphas.
pub fn set_theme_gpu_atmosphere(ui: &AppWindow, active: bool) {
    let t = ui.global::<Theme>();
    if t.get_gpu_atmosphere_active() != active {
        t.set_gpu_atmosphere_active(active);
        sync_resolved_theme(ui);
    }
}

fn apply_resolved_theme(t: &Theme<'_>, r: &ResolvedTheme) {
    t.set_glow_strength(r.glow_strength);
    t.set_motion_enabled(r.motion_enabled);
    t.set_halo_strength(r.halo_strength);

    t.set_accent_a(col(r.accent_a));
    t.set_accent_b(col(r.accent_b));
    t.set_accent_c(col(r.accent_c));

    t.set_female(col(r.female));
    t.set_female_bg(col(r.female_bg));
    t.set_female_btn(col(r.female_btn));
    t.set_male(col(r.male));
    t.set_male_bg(col(r.male_bg));
    t.set_male_btn(col(r.male_btn));
    t.set_purple_txt(col(r.purple_txt));
    t.set_purple_bg(col(r.purple_bg));
    t.set_overlap(col(r.overlap));
    t.set_overlap_bg(col(r.overlap_bg));
    t.set_green(col(r.green));
    t.set_green_bg(col(r.green_bg));
    t.set_green_btn(col(r.green_btn));
    t.set_mint(col(r.mint));
    t.set_coral(col(r.coral));
    t.set_coral_bg(col(r.coral_bg));
    t.set_coral_btn(col(r.coral_btn));
    t.set_amber(col(r.amber));
    t.set_gold(col(r.gold));
    t.set_gold_hi(col(r.gold_hi));
    t.set_gold_bg(col(r.gold_bg));

    t.set_bg_base(col(r.bg_base));
    t.set_bg_elevated(col(r.bg_elevated));
    t.set_chrome_bg(col(r.chrome_bg));
    t.set_glass_bg(col(r.glass_bg));
    t.set_card_bg(col(r.card_bg));
    t.set_card_solid(col(r.card_solid));
    t.set_card_hover(col(r.card_hover));
    t.set_card_selected(col(r.card_selected));
    t.set_inset_bg(col(r.inset_bg));
    t.set_input_bg(col(r.input_bg));
    t.set_pill_bg(col(r.pill_bg));
    t.set_pill_hover(col(r.pill_hover));
    t.set_dropdown_bg(col(r.dropdown_bg));
    t.set_scrim_bg(col(r.scrim_bg));
    t.set_track_bg(col(r.track_bg));
    t.set_segment_bg(col(r.segment_bg));
    t.set_floating_pill_bg(col(r.floating_pill_bg));

    t.set_card_border(col(r.card_border));
    t.set_border_chrome(col(r.border_chrome));
    t.set_border_strong(col(r.border_strong));
    t.set_specular_top(col(r.specular_top));
    t.set_divider(col(r.divider));

    t.set_text(col(r.text));
    t.set_text_secondary(col(r.text_secondary));
    t.set_muted(col(r.muted));
    t.set_primary_hov(col(r.primary_hov));
    t.set_nb_btn(col(r.nb_btn));
    t.set_nb_btn_hov(col(r.nb_btn_hov));
    t.set_warn_txt(col(r.warn_txt));
    t.set_sum_bg(col(r.sum_bg));
    t.set_sum_border(col(r.sum_border));
    t.set_needle(col(r.needle));
    t.set_chart_bg(col(r.chart_bg));
    t.set_badge_ring(col(r.badge_ring));
    t.set_badge_ink(col(r.badge_ink));

    t.set_sheen_hi(col(r.sheen_hi));
    t.set_base_grad_0(col(r.base_grad_0));
    t.set_base_grad_1(col(r.base_grad_1));
    t.set_base_grad_2(col(r.base_grad_2));
    t.set_btn_glass_0(col(r.btn_glass_0));
    t.set_btn_glass_1(col(r.btn_glass_1));
    t.set_btn_glass_hov_0(col(r.btn_glass_hov_0));
    t.set_btn_glass_hov_1(col(r.btn_glass_hov_1));
    t.set_btn_glass_prs_0(col(r.btn_glass_prs_0));
    t.set_btn_glass_prs_1(col(r.btn_glass_prs_1));
    t.set_cta_start(col(r.cta_start));
    t.set_cta_mid(col(r.cta_mid));
    t.set_cta_end(col(r.cta_end));
    t.set_cta_hov_start(col(r.cta_hov_start));
    t.set_cta_hov_mid(col(r.cta_hov_mid));
    t.set_cta_hov_end(col(r.cta_hov_end));
    t.set_cta_prs_start(col(r.cta_prs_start));
    t.set_cta_prs_mid(col(r.cta_prs_mid));
    t.set_cta_prs_end(col(r.cta_prs_end));
    t.set_aurora_a(col(r.aurora_a));
    t.set_aurora_b(col(r.aurora_b));
    t.set_aurora_c(col(r.aurora_c));

    t.set_card_shadow_color(col(r.card_shadow_color));
    t.set_surface_shadow_color(col(r.surface_shadow_color));
    t.set_shadow_deep(col(r.shadow_deep));
    t.set_glow_accent(col(r.glow_accent));
    t.set_glow_cyan(col(r.glow_cyan));

    t.set_rim_glass_top(col(r.rim_glass_top));
    t.set_rim_glass_bot(col(r.rim_glass_bot));
    t.set_rim_glass_hov_top(col(r.rim_glass_hov_top));
    t.set_rim_glass_hov_bot(col(r.rim_glass_hov_bot));
    t.set_rim_cta_top(col(r.rim_cta_top));
    t.set_rim_cta_bot(col(r.rim_cta_bot));
    t.set_rim_recessed_top(col(r.rim_recessed_top));
    t.set_rim_recessed_bot(col(r.rim_recessed_bot));
    t.set_keycap_rim_top(col(r.keycap_rim_top));
    t.set_keycap_rim_bot(col(r.keycap_rim_bot));
    t.set_card_grad_0(col(r.card_grad_0));
    t.set_card_grad_1(col(r.card_grad_1));
    t.set_card_hov_0(col(r.card_hov_0));
    t.set_card_hov_1(col(r.card_hov_1));
    t.set_card_sel_0(col(r.card_sel_0));
    t.set_card_sel_1(col(r.card_sel_1));
    t.set_inset_grad_0(col(r.inset_grad_0));
    t.set_inset_grad_1(col(r.inset_grad_1));
    t.set_glass_grad_0(col(r.glass_grad_0));
    t.set_glass_grad_1(col(r.glass_grad_1));
    t.set_chrome_grad_0(col(r.chrome_grad_0));
    t.set_chrome_grad_1(col(r.chrome_grad_1));
    t.set_dropdown_grad_0(col(r.dropdown_grad_0));
    t.set_dropdown_grad_1(col(r.dropdown_grad_1));
    t.set_pill_grad_0(col(r.pill_grad_0));
    t.set_pill_grad_1(col(r.pill_grad_1));
    t.set_keycap_grad_0(col(r.keycap_grad_0));
    t.set_keycap_grad_1(col(r.keycap_grad_1));
    t.set_thumb_grad_0(col(r.thumb_grad_0));
    t.set_thumb_grad_1(col(r.thumb_grad_1));
}
