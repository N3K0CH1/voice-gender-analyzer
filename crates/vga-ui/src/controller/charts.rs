//! Granular HiDPI chart rendering and interactive overlay compositing to Slint image properties.

use std::time::Instant;

use slint::ComponentHandle;
use vga_charts::{
    composite_pitch_histogram_overlay, composite_pitch_timeline_overlay, composite_radar_overlay,
    composite_vowel_space_overlay, composite_vtl_ladder_overlay,
    composite_waveform_scrubber_overlay,
};

use super::StudioController;
use crate::host::PlatformHost;
use crate::ui_model::rendered_to_slint_image;
use crate::{AppWindow, ResultState};

impl<H: PlatformHost> StudioController<H> {
    pub fn ensure_timeline_ready(&mut self, ui: &AppWindow) {
        let (common, _, narrow) = self.common_chart_key(ui);
        if !self.charts.has_timeline_for(common, narrow) && self.result.is_some() {
            self.render_pitch_timeline_to_ui(ui);
        }
    }

    pub fn render_scrubber_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, narrow) = self.common_chart_key(ui);
        let tot = self.total_dur_s();
        let playing = self.is_playing_effective();
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self.charts.scrubber(common, narrow, &res, scale, tot);
        let img = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_waveform_scrubber_overlay(
                    base,
                    &res,
                    self.play_pos_s,
                    playing,
                    self.hover.scrubber_x,
                )
            })
        });
        ui.global::<ResultState>()
            .set_waveform_image(rendered_to_slint_image(img));
    }

    pub fn render_radar_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, _) = self.common_chart_key(ui);
        let goal_mode = self.goal_mode_code();
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self.charts.radar(
            common,
            goal_mode,
            &res,
            &self.prefs.identity,
            &self.prefs.lang,
            scale,
        );
        let ease = (1.0 - (1.0 - self.anim_result_t).powi(3)) as f32;
        let (img, axis) = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_radar_overlay(base, &res, &self.prefs.lang, self.hover.radar, ease)
            })
        });
        self.hover.radar_axis = axis;
        ui.set_radar_image(rendered_to_slint_image(img));
    }

    pub fn render_pitch_timeline_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, narrow) = self.common_chart_key(ui);
        let tot = self.total_dur_s();
        let playing = self.is_playing_effective();
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self
            .charts
            .timeline(common, narrow, &res, &self.prefs.lang, scale, tot);
        self.hover.timeline_plot_x = base.px0;
        self.hover.timeline_plot_w = base.pw;
        self.hover.timeline_tmax = base.t_max;
        let img = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_pitch_timeline_overlay(
                    base,
                    &res,
                    &self.prefs.lang,
                    self.play_pos_s,
                    playing,
                    self.hover.timeline,
                )
            })
        });
        self.last_timeline_draw = Some(Instant::now());
        ui.set_pitch_timeline_image(rendered_to_slint_image(img));
    }

    pub fn render_pitch_hist_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, narrow) = self.common_chart_key(ui);
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self
            .charts
            .hist(common, narrow, &res, &self.prefs.lang, scale);
        let img = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_pitch_histogram_overlay(base, &self.prefs.lang, self.hover.hist)
            })
        });
        ui.set_pitch_hist_image(rendered_to_slint_image(img));
    }

    pub fn render_vowel_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, _) = self.common_chart_key(ui);
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self.charts.vowel(common, &res, &self.prefs.lang, scale);
        let img = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_vowel_space_overlay(base, &res, &self.prefs.lang, self.hover.vowel)
            })
        });
        ui.set_vowel_image(rendered_to_slint_image(img));
    }

    pub fn render_vtl_to_ui(&mut self, ui: &AppWindow) {
        let Some(res) = self.result.clone() else {
            return;
        };
        let (common, scale, _) = self.common_chart_key(ui);
        let hc = self.prefs.high_contrast;
        let atmo = self.studio_atmosphere();
        let base = self.charts.vtl(common, &res, &self.prefs.lang, scale);
        let img = vga_charts::palette::with_atmosphere(atmo, || {
            vga_charts::palette::with_high_contrast(hc, || {
                composite_vtl_ladder_overlay(base, &res, &self.prefs.lang, self.hover.vtl)
            })
        });
        ui.set_vtl_image(rendered_to_slint_image(img));
    }
}
