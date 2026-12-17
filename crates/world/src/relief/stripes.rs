//! The fractures a body's geysers vent through ([`super::geysers`]), cut
//! into its relief: troughs flanked by two ridges, as Enceladus's tiger
//! stripes (Porco et al. 2006, doi:10.1126/science.1123013).
//!
//! Ported from the tag `legacy-final` (`stripes.rs`). Left out: the
//! albedo shift (the world has no albedo field, #560) and the detail
//! tiles.
use super::geysers::{FractureFrame, Geysers, MAX_MEANDER_KM, meander_km, unit_at};
use crate::grid::Grid;
use science::constants::METRES_PER_KILOMETRE;
use std::f64::consts::{FRAC_PI_2, PI};

/// Source: Width of a stripe's trough, km, and of each of its two ridges: the
/// tiger stripes are troughs about 2 km wide and 500 m deep flanked by
/// ridges about 100 m high (Porco et al. 2006,
/// doi:10.1126/science.1123013).
const TROUGH_WIDTH_KM: f64 = 2.0;
/// Source: Depth of the trough, km.
const TROUGH_DEPTH_KM: f64 = 0.5;
/// Source: Height of each ridge, km.
const RIDGE_HEIGHT_KM: f64 = 0.1;
/// Calibration: Share of the trough's (or a ridge's) width at its full depth (or
/// height); its walls fall off as a cosine over the rest. Look constant:
/// a floor about as wide as a cell when the width is floored at
/// [`MIN_WIDTH_PIXELS`], so that a cell next to the fracture's line
/// still sees most of the depth.
const FLAT_SHARE: f64 = 0.7;
/// Calibration: Share of a fracture's length over which the stripe tapers to nothing
/// at each end. Look constant: no measured profile; it only keeps the
/// ends from looking cut off.
const END_TAPER: f64 = 0.1;
/// Definition: Narrowest the trough is drawn, in cells of the grid: averaged over its
/// cell, a trough narrower than a cell would only shade it faintly. Its
/// depths are scaled down to keep the area of its cross-section.
const MIN_WIDTH_PIXELS: f64 = 1.5;
/// Definition: Side of the grid of samples a cell's stripe value is averaged over:
/// the mean over its footprint, not the value at its centre, so that a
/// stripe crossing the rows at a slant draws a smooth band instead of a
/// staircase. Look constant.
const SUPERSAMPLE: usize = 4;

/// Height, km, of the ground of a stripe `across_km` from its fracture's
/// line (either side) and at `along` its length from its centre (−0.5 and
/// 0.5 at its ends): a trough 500 m deep and 2 km wide between two
/// ridges 100 m high and 2 km wide, tapering to nothing over the last
/// tenth of the length at each end.
#[cfg(test)]
fn stripe_profile_km(across_km: f64, along: f64) -> f64 {
    profile_km(across_km, along, TROUGH_WIDTH_KM)
}

/// `stripe_profile_km` with the trough and ridges `width_km` wide, their
/// depths scaled to keep the area of the cross-section.
fn profile_km(across_km: f64, along: f64, width_km: f64) -> f64 {
    let scale = TROUGH_WIDTH_KM / width_km;
    let a = across_km.abs() / width_km;
    let shape = -TROUGH_DEPTH_KM * bump(a) + RIDGE_HEIGHT_KM * bump(a - 1.0);
    shape * scale * taper(along)
}

/// A bump one unit wide centred on 0: 1 over its flat share, falling as a
/// cosine to 0 at ±0.5.
fn bump(t: f64) -> f64 {
    let flat = FLAT_SHARE / 2.0;
    let t = t.abs();
    if t <= flat {
        1.0
    } else if t >= 0.5 {
        0.0
    } else {
        0.5 * (1.0 + (PI * (t - flat) / (0.5 - flat)).cos())
    }
}

/// 1 along most of a fracture, falling smoothly to 0 over the last
/// [`END_TAPER`] of its length at each end.
fn taper(along: f64) -> f64 {
    let t = ((0.5 - along.abs()) / END_TAPER).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cuts the stripes of `geysers` into `height` (metres) on `grid`, a body
/// of `radius_km`: `stripe_profile_km` near each fracture's meandering
/// line, averaged over each cell, its widths floored at
/// [`MIN_WIDTH_PIXELS`] cells and its depths scaled to keep the area of
/// the cross-section. Only the cells of the polar cap the fractures lie
/// in are visited.
pub(super) fn cut_stripes(grid: &Grid, geysers: &Geysers, radius_km: f64, height: &mut [f32]) {
    let n = grid.n() as usize;
    let cell_km = radius_km * FRAC_PI_2 / f64::from(grid.n());
    let width = TROUGH_WIDTH_KM.max(MIN_WIDTH_PIXELS * cell_km);
    // Calibration: a stripe's ridges end 1.5 widths from its line.
    let reach_km = 1.5 * width + MAX_MEANDER_KM;
    // Definition: the poles are at 90 degrees of latitude.
    let pole = unit_at(if geysers.south { -90.0 } else { 90.0 }, 0.0);
    let frames: Vec<(usize, f64, FractureFrame)> = geysers
        .fractures
        .iter()
        .enumerate()
        .filter_map(|(i, f)| Some((i, f64::from(f.length_km), f.frame(radius_km)?)))
        .collect();
    // The farthest point of a fracture from the pole is one of its ends.
    let ends_rad = geysers
        .fractures
        .iter()
        .flat_map(|f| {
            let (a, b) = f.ends(radius_km);
            [a, b]
        })
        .map(|e| angle(pole, e))
        .fold(0.0, f64::max);
    let pixel_km = cell_km * std::f64::consts::SQRT_2;
    let cap_rad = ends_rad + (reach_km + pixel_km) / radius_km;
    let step = |k: usize| (k as f64 + 0.5) / SUPERSAMPLE as f64 - 0.5;
    for (k, h) in height.iter_mut().enumerate() {
        let (face, x, y) = (k / (n * n), (k % n) as f64, (k / n % n) as f64);
        let centre = grid.point_at(face, x, y);
        if angle(pole, centre) > cap_rad {
            continue;
        }
        let near: Vec<_> = frames
            .iter()
            .filter(|(_, _, f)| f.offset_within_km(centre, reach_km + pixel_km).is_some())
            .collect();
        if near.is_empty() {
            continue;
        }
        let mut relief_km = 0.0;
        for j in 0..SUPERSAMPLE {
            for i in 0..SUPERSAMPLE {
                let v = grid.point_at(face, x + step(i), y + step(j));
                for (index, length_km, frame) in &near {
                    let Some((across, along)) = frame.offset_within_km(v, reach_km) else {
                        continue;
                    };
                    let across = across - meander_km(*index, along, *length_km);
                    relief_km += profile_km(across, along, width);
                }
            }
        }
        let samples = (SUPERSAMPLE * SUPERSAMPLE) as f64;
        *h += (relief_km / samples * METRES_PER_KILOMETRE) as f32;
    }
}

/// Angle, radians, between two unit vectors.
fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
        .clamp(-1.0, 1.0)
        .acos()
}

#[cfg(test)]
#[path = "stripes_tests.rs"]
mod tests;
