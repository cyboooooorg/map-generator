//! The vegetation cover a climate allows: the water limit against the
//! aridity index and the cold limit against the summer warmth index.
//!
//! Reference: `docs/science/surface-layers.md`, "Plants against cold"
//! and "Plants against drought" (study
//! [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)).

use crate::koppen::MONTH_DAYS;
use crate::units::Day;

/// Calibration: fitted by us (study 50, section 4.2, no published law of
/// cover against AI): the aridity index at which half the dry ground is
/// vegetated, 0.135, the least-squares logistic fit of the medians of 26
/// log bins of AI over 359 881 cells: CGLS-LC100 v3.0.1 2019 (Copernicus
/// 100 m land cover) against WorldClim 2.1 10′, with AI = P over the
/// engine's PET ([`super::potential_mm`], capped by the bulk limit),
/// Earth's `A` taken from CERES EBAF-TOA Ed4.2.1
/// (doi:10.5067/TERRA-AQUA-NOAA20/CERES/EBAF_L3B004.2.1) absorbed
/// sunlight × 0.579; RMSE 0.039, R² 0.991 (refit on 2026-12-05). Not
/// refitted when `AVAILABLE_SHARE` became 0.578 (#1229): Earth's `A`
/// fell by 0.17 % and the CIPM air's `η` rose by under 0.15 %, so every
/// AI moves by under 0.32 %, inside half the last digit of 0.135
/// (0.37 %), and a common factor leaves the slope as it is.
pub const AI_HALF: f64 = 0.135;

/// Calibration: fitted by us (study 50, section 4.2): the steepness of
/// the logistic fit of the vegetated share against AI, 4.23 (see
/// [`AI_HALF`]).
pub const AI_SLOPE: f64 = 4.23;

/// The share of the ground the water allows to be covered at an aridity
/// index `ai` (precipitation over PET): `1 / (1 + (ai / 0.135)^-4.23)`,
/// 0 when `ai` is 0.
pub fn water_limit(ai: f64) -> f64 {
    if ai <= 0.0 {
        0.0
    } else {
        1.0 / (1.0 + (ai / AI_HALF).powf(-AI_SLOPE))
    }
}

/// Calibration: the CAVM subzone middles as `(SWI, cover)`, chosen by us.
/// Source of the bounds: Walker et al. 2005 (CAVM), Table 1, p. 270, for
/// the subzones: A under 6, B 6-9, C 9-12, D 12-20, E 20-35 °C month, and
/// their vascular cover "<5%", "5-25%", "5-50%", "50-80%", "80-100%".
/// The points are the middles of the subzones (3, 7.5, 10.5,
/// 16 and 27.5) with the middle of each cover range (0.025, 0.15, 0.275,
/// 0.65, 0.9), 0 at SWI 0 and 1 at 35, the top of E; searched and not
/// found: a published cover as a continuous function of SWI (see the page,
/// "Plants against cold").
pub const COLD_POINTS: [(f64, f64); 7] = [
    (0.0, 0.0),
    (3.0, 0.025),
    (7.5, 0.15),
    (10.5, 0.275),
    (16.0, 0.65),
    (27.5, 0.9),
    (35.0, 1.0),
];

/// The share of the ground the cold allows to be covered at a summer
/// warmth index `swi`: straight between the [`COLD_POINTS`], 0 below 0
/// and 1 beyond 35.
pub fn cold_limit(swi: f64) -> f64 {
    let [first, .., last] = COLD_POINTS;
    if swi <= first.0 {
        return first.1;
    }
    if swi >= last.0 {
        return last.1;
    }
    let i = COLD_POINTS.partition_point(|p| p.0 <= swi);
    let ((x0, y0), (x1, y1)) = (COLD_POINTS[i - 1], COLD_POINTS[i]);
    y0 + (y1 - y0) * (swi - x0) / (x1 - x0)
}

/// The summer warmth index of a year in `celsius` steps spanning
/// `window`: the sum of the temperatures above 0 °C, each step weighted
/// by its length in Earth months (`window` over the number of steps over
/// 30.4375 days).
pub fn summer_warmth(celsius: &[f64], window: Day) -> f64 {
    let step_months = window.0 / celsius.len() as f64 / MONTH_DAYS;
    celsius.iter().map(|&t| t.max(0.0)).sum::<f64>() * step_months
}

/// The cover the climate allows: the smaller of the two limits. (Named
/// apart from [`super::cover`], the cover of a body's surface.)
pub fn vegetation_cover(ai: f64, swi: f64) -> f64 {
    water_limit(ai).min(cold_limit(swi))
}

#[cfg(test)]
#[path = "vegetation_tests.rs"]
mod tests;
