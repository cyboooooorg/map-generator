//! The warm and the cold side of an ocean: the anomaly the wind-driven
//! gyres lay on the sea's temperature along a parallel.
//!
//! Study 110 of the Wiki and the reader's page
//! `docs/science/ocean-currents.md`.

use std::f64::consts::PI;

use crate::energy_balance::moisture::EARTH_HADLEY_EDGE;
use crate::units::Radian;

/// Calibration: twice the meridional displacement of the water on an
/// ocean's coasts, 16.6° of latitude, fitted by least squares with
/// [`FLIP_RATIO`] on the yearly sea surface temperatures of the World Ocean
/// Atlas 2023 (1/4°, 1991–2020), on Earth's oceans but the North Indian,
/// over 2000 km wide, from 5° to 70°, the law averaged over [`REACH`]:
/// 0.45 of the variance explained
/// (`docs/science/ocean-currents.md`, "Calibrations"; study 110, § 5).
pub const DISPLACEMENT: Radian = Radian(16.6 * PI / 180.0);

/// Calibration: the latitude where the two sides change sign, over the
/// Hadley cell's edge: 40° on Earth (the fit of [`DISPLACEMENT`]) over
/// the edge's 30°. That it follows the edge on other planets is assumed,
/// no source was found (study 110, § 7).
pub const FLIP_RATIO: f64 = 40.0 * PI / 180.0 / EARTH_HADLEY_EDGE.0;

/// Calibration: half the span of latitude, 5°, the law's gradient is
/// measured over and its anomaly averaged over, in the fit and on the map,
/// chosen among 0, 2.5, 5 and 7.5° for its smooth map at no loss of fit
/// (study 110, § 5, "Averaged over latitude"). The average joins the parallels where an ocean's
/// width jumps, as at the tip of a continent.
pub const REACH: Radian = Radian(5.0 * PI / 180.0);

/// The anomaly of the sea's temperature, K, at the absolute latitude
/// `latitude` and the share `across` of the ocean's width from its west
/// coast (0) to its east coast (1): `D · dT/dφ · sin(π φ/φ₀) · (a − ½)`,
/// with `D` the [`DISPLACEMENT`], `gradient` the sea's `dT/dφ` towards
/// the pole, K/rad, and `φ₀` = [`FLIP_RATIO`] times `hadley_edge`; 0 from
/// `2 φ₀` to the pole. Its mean across the ocean is 0.
pub fn anomaly(gradient: f64, latitude: Radian, hadley_edge: Radian, across: f64) -> f64 {
    let phase = latitude.0 / (FLIP_RATIO * hadley_edge.0);
    if phase >= 2.0 {
        return 0.0;
    }
    DISPLACEMENT.0 * gradient * (PI * phase).sin() * (across - 0.5)
}

#[cfg(test)]
#[path = "gyre_tests.rs"]
mod tests;
