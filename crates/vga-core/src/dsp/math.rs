//! Core DSP math, complex arithmetic, sorting/median helpers, and shared VTL/local-score formulas.

use std::cmp::Ordering;

#[derive(Clone, Copy)]
pub(crate) struct Cplx {
    pub(crate) re: f64,
    pub(crate) im: f64,
}

impl Cplx {
    #[inline]
    pub(crate) fn sub(self, b: Self) -> Self {
        Self {
            re: self.re - b.re,
            im: self.im - b.im,
        }
    }
    #[inline]
    pub(crate) fn mul(self, b: Self) -> Self {
        Self {
            re: self.re * b.re - self.im * b.im,
            im: self.re * b.im + self.im * b.re,
        }
    }
    #[inline]
    pub(crate) fn div(self, b: Self) -> Self {
        let den = (b.re * b.re + b.im * b.im).max(1e-24);
        Self {
            re: (self.re * b.re + self.im * b.im) / den,
            im: (self.im * b.re - self.re * b.im) / den,
        }
    }
    #[inline]
    pub(crate) fn abs(self) -> f64 {
        (self.re * self.re + self.im * self.im).sqrt()
    }
}

#[inline]
pub fn clamp_f64(v: f64, lo: f64, hi: f64) -> f64 {
    if !v.is_finite() {
        return 0.5 * (lo + hi);
    }
    v.clamp(lo, hi)
}

#[inline]
pub fn sigmoid(z: f64) -> f64 {
    let zc = clamp_f64(z, -20.0, 20.0);
    1.0 / (1.0 + (-zc).exp())
}

#[inline]
pub(crate) fn cmp_f64_asc(a: &f64, b: &f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(b),
    }
}

pub(crate) fn sort_f64_asc(s: &mut [f64]) {
    s.sort_by(cmp_f64_asc);
}

pub fn percentile_sorted(s: &[f64], q: f64) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let idx = clamp_f64(q, 0.0, 1.0) * ((s.len() - 1) as f64);
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    if lo == hi {
        return s[lo];
    }
    let frac = idx - (lo as f64);
    s[lo] * (1.0 - frac) + s[hi] * frac
}

/// O(N) in-place median via `select_nth_unstable_by` (zero heap allocation).
pub fn median_in_place(vals: &mut [f64]) -> f64 {
    let n = vals.len();
    if n == 0 {
        return 0.0;
    }
    let mid = n / 2;
    let (_, &mut hi, _) = vals.select_nth_unstable_by(mid, cmp_f64_asc);
    if (n & 1) == 1 {
        hi
    } else {
        let lo = vals[..mid]
            .iter()
            .copied()
            .max_by(cmp_f64_asc)
            .unwrap_or(hi);
        0.5 * (lo + hi)
    }
}

pub fn median_copy(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut tmp = vals.to_vec();
    median_in_place(&mut tmp)
}

/// Estimate `(delta_f_hz, vtl_cm)` from 4 monotonically ordered formants (`F1 < F2 < F3 < F4`).
#[inline]
pub(crate) fn estimate_vtl_4f(f1: f64, f2: f64, f3: f64, f4: f64) -> Option<(f64, f64)> {
    if f1 > 0.0 && f2 > 0.0 && f3 > 0.0 && f4 > 0.0 && f1 < f2 && f2 < f3 && f3 < f4 {
        let df = (0.5 * f1 + 1.5 * f2 + 2.5 * f3 + 3.5 * f4) / 21.0;
        let vtl = 35000.0 / (2.0 * df);
        if (11.5..=21.0).contains(&vtl) {
            return Some((df, vtl));
        }
    }
    None
}

/// Fallback 3-formant `(delta_f_hz, vtl_cm)` estimate when `F4` is absent/bandwidth-limited.
#[inline]
pub(crate) fn estimate_vtl_3f(f1: f64, f2: f64, f3: f64) -> Option<(f64, f64)> {
    if f1 > 0.0 && f2 > 0.0 && f3 > 0.0 && f1 < f2 && f2 < f3 {
        let df = (0.5 * f1 + 1.5 * f2 + 2.5 * f3) / 8.75;
        let vtl = 35000.0 / (2.0 * df);
        if (11.5..=21.0).contains(&vtl) {
            return Some((df, vtl));
        }
    }
    None
}

/// Local instantaneous female-likelihood percentage from `(f0_hz, optional f3_hz > 0)`.
/// Shared between offline timeline segments and live monitor snapshot scoring.
#[inline]
pub(crate) fn local_female_pct_from_f0_f3(f0: f64, f3: f64) -> f64 {
    if !f0.is_finite() || f0 <= 0.0 {
        return -1.0;
    }
    let mut z = clamp_f64(12.0 * (f0 / 160.0).log2() / 1.5, -4.5, 4.5);
    if f3.is_finite() && f3 > 0.0 {
        z = 0.72 * z + 0.28 * clamp_f64((f3 - 2685.0) / 150.0, -3.0, 3.0);
    }
    (sigmoid(z) * 1000.0).round() / 10.0
}
