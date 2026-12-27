//! Granular HiDPI chart static-base cache:
//! - Changing `goal_mode` invalidates ONLY `radar` (never timeline, histogram, vowel, VTL, scrubber).
//! - Changing `narrow_charts` invalidates ONLY responsive charts (`scrubber`, `timeline`, `hist`),
//!   preserving `radar`, `vowel`, and `vtl`.
//! - Consistent logical dimensions across Desktop and Android (`560x420` Vowel/VTL, `340x290` Radar).

use vga_charts::{
    render_pitch_histogram_base, render_pitch_timeline_base, render_radar_base,
    render_vowel_space_base, render_vtl_ladder_base, render_waveform_scrubber_base,
    PitchHistogramBase, PitchTimelineBase, RadarBase, VowelSpaceBase, VtlLadderBase,
    WaveformScrubberBase,
};
use vga_core::VgaResult;

pub const WELCOME_DIMS: (u32, u32) = (680, 150);
pub const RADAR_DIMS: (u32, u32) = (340, 290);
pub const VOWEL_DIMS: (u32, u32) = (560, 420);
pub const VTL_DIMS: (u32, u32) = (560, 420);

pub fn timeline_dims(narrow: bool) -> (u32, u32) {
    if narrow { (420, 238) } else { (1140, 340) }
}

pub fn hist_dims(narrow: bool) -> (u32, u32) {
    if narrow { (420, 221) } else { (1140, 290) }
}

pub fn scrubber_dims(narrow: bool) -> (u32, u32) {
    if narrow { (240, 34) } else { (640, 34) }
}

pub fn live_dims(narrow: bool) -> (u32, u32) {
    if narrow { (420, 284) } else { (1140, 420) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonChartKey {
    pub res_gen: u64,
    pub dark: bool,
    pub high_contrast: bool,
    pub accent_idx: u32,
    pub li: usize,
    pub scale_bits: u32,
}

#[inline]
fn with_chart_theme<R>(common: CommonChartKey, f: impl FnOnce() -> R) -> R {
    let atmo = vga_tokens::StudioAtmosphere::from_index(common.accent_idx);
    vga_charts::palette::with_atmosphere(atmo, || {
        vga_charts::palette::with_high_contrast(common.high_contrast, f)
    })
}

#[derive(Default)]
pub struct ChartCache {
    scrubber: Option<((CommonChartKey, bool), WaveformScrubberBase)>,
    radar: Option<((CommonChartKey, i32), RadarBase)>,
    timeline: Option<((CommonChartKey, bool), PitchTimelineBase)>,
    hist: Option<((CommonChartKey, bool), PitchHistogramBase)>,
    vowel: Option<(CommonChartKey, VowelSpaceBase)>,
    vtl: Option<(CommonChartKey, VtlLadderBase)>,
    pub builds_count: u64,
}

impl ChartCache {
    pub fn clear(&mut self) {
        self.scrubber = None;
        self.radar = None;
        self.timeline = None;
        self.hist = None;
        self.vowel = None;
        self.vtl = None;
    }

    pub fn has_timeline_for(&self, common: CommonChartKey, narrow: bool) -> bool {
        self.timeline
            .as_ref()
            .is_some_and(|(k, _)| *k == (common, narrow))
    }

    pub fn scrubber(
        &mut self,
        common: CommonChartKey,
        narrow: bool,
        res: &VgaResult,
        scale: f32,
        total_dur_s: f64,
    ) -> &WaveformScrubberBase {
        let key = (common, narrow);
        if self.scrubber.as_ref().is_none_or(|(k, _)| *k != key) {
            let (sw, sh) = scrubber_dims(narrow);
            let base = with_chart_theme(common, || {
                render_waveform_scrubber_base(res, sw, sh, scale, common.dark, total_dur_s)
            });
            self.scrubber = Some((key, base));
            self.builds_count += 1;
        }
        &self.scrubber.as_ref().unwrap().1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn radar(
        &mut self,
        common: CommonChartKey,
        goal_mode: i32,
        res: &VgaResult,
        identity: &str,
        lang: &str,
        scale: f32,
    ) -> &RadarBase {
        let key = (common, goal_mode);
        if self.radar.as_ref().is_none_or(|(k, _)| *k != key) {
            let base = with_chart_theme(common, || {
                render_radar_base(
                    res,
                    identity,
                    lang,
                    common.dark,
                    RADAR_DIMS.0,
                    RADAR_DIMS.1,
                    scale,
                    false,
                )
            });
            self.radar = Some((key, base));
            self.builds_count += 1;
        }
        &self.radar.as_ref().unwrap().1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn timeline(
        &mut self,
        common: CommonChartKey,
        narrow: bool,
        res: &VgaResult,
        lang: &str,
        scale: f32,
        total_dur_s: f64,
    ) -> &PitchTimelineBase {
        let key = (common, narrow);
        if self.timeline.as_ref().is_none_or(|(k, _)| *k != key) {
            let (tw, th) = timeline_dims(narrow);
            let base = with_chart_theme(common, || {
                render_pitch_timeline_base(
                    res,
                    lang,
                    common.dark,
                    tw,
                    th,
                    scale,
                    total_dur_s,
                    false,
                )
            });
            self.timeline = Some((key, base));
            self.builds_count += 1;
        }
        &self.timeline.as_ref().unwrap().1
    }

    pub fn hist(
        &mut self,
        common: CommonChartKey,
        narrow: bool,
        res: &VgaResult,
        lang: &str,
        scale: f32,
    ) -> &PitchHistogramBase {
        let key = (common, narrow);
        if self.hist.as_ref().is_none_or(|(k, _)| *k != key) {
            let (hw, hh) = hist_dims(narrow);
            let base = with_chart_theme(common, || {
                render_pitch_histogram_base(res, lang, common.dark, hw, hh, scale, false)
            });
            self.hist = Some((key, base));
            self.builds_count += 1;
        }
        &self.hist.as_ref().unwrap().1
    }

    pub fn vowel(
        &mut self,
        common: CommonChartKey,
        res: &VgaResult,
        lang: &str,
        scale: f32,
    ) -> &VowelSpaceBase {
        if self.vowel.as_ref().is_none_or(|(k, _)| *k != common) {
            let base = with_chart_theme(common, || {
                render_vowel_space_base(
                    res,
                    lang,
                    common.dark,
                    VOWEL_DIMS.0,
                    VOWEL_DIMS.1,
                    scale,
                    false,
                )
            });
            self.vowel = Some((common, base));
            self.builds_count += 1;
        }
        &self.vowel.as_ref().unwrap().1
    }

    pub fn vtl(
        &mut self,
        common: CommonChartKey,
        res: &VgaResult,
        lang: &str,
        scale: f32,
    ) -> &VtlLadderBase {
        if self.vtl.as_ref().is_none_or(|(k, _)| *k != common) {
            let base = with_chart_theme(common, || {
                render_vtl_ladder_base(
                    res,
                    lang,
                    common.dark,
                    VTL_DIMS.0,
                    VTL_DIMS.1,
                    scale,
                    false,
                )
            });
            self.vtl = Some((common, base));
            self.builds_count += 1;
        }
        &self.vtl.as_ref().unwrap().1
    }
}
