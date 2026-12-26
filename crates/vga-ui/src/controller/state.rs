//! Typed navigation enums (`StudioMode`, `ResultTab`), granular `DirtyFlags`, and chart `HoverState`.
//! Replaces raw magic `i32` mode/tab integers throughout `StudioController`.

/// Top-level studio view mode (mapped cleanly to/from Slint `int` at the UI boundary).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum StudioMode {
    #[default]
    Welcome = 0,
    Result = 1,
    Live = 2,
    Settings = 3,
}

impl StudioMode {
    #[inline]
    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    #[inline]
    pub const fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Result,
            2 => Self::Live,
            3 => Self::Settings,
            _ => Self::Welcome,
        }
    }
}

/// Active Result analysis tab (mapped cleanly to/from Slint `int` at the UI boundary).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ResultTab {
    #[default]
    Overview = 0,
    Coaching = 1,
    Pitch = 2,
    Resonance = 3,
    Details = 4,
    Journey = 5,
}

impl ResultTab {
    #[inline]
    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    #[inline]
    pub const fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Coaching,
            2 => Self::Pitch,
            3 => Self::Resonance,
            4 => Self::Details,
            5 => Self::Journey,
            _ => Self::Overview,
        }
    }
}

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

impl HoverState {
    pub fn has_any_chart_hover(&self) -> bool {
        self.scrubber_x.is_some()
            || self.radar.is_some()
            || self.timeline.is_some()
            || self.hist.is_some()
            || self.vowel.is_some()
            || self.vtl.is_some()
    }
}
