//! What a sea colder or warmer than its latitude does to the rain and to
//! the air beside it.
//!
//! Study 113 of the Wiki and the reader's page
//! `docs/science/ocean-currents.md`.

use std::f64::consts::PI;

use crate::units::{Metre, Radian};

/// Calibration: the rain lost beside a cold sea, `ln` of its factor per
/// kelvin the sea is colder than its latitude, 0.70, fitted by least
/// squares with [`RAIN_LENGTH`] on the yearly rain of CRU CL 2.0
/// (1961–1990) within 400 km of the coasts and the sea of the World Ocean
/// Atlas 2023, from 8° to 45°, but the North Indian: 0.61 of the variance
/// explained, 0.57 on an ocean left out of the fit
/// (`docs/science/ocean-currents.md`, "Calibrations"; study 113, § 4).
/// Fitted with the dry side of the continents
/// ([`land_wave`](crate::energy_balance::land_wave)) on the measured sea it
/// falls to 0.2–0.4; 0.70 is kept because the map's sea is less cold than
/// the measured one: it puts the coasts' rain right (study 123, § 8;
/// checked again in study 130).
pub const RAIN_LOSS: f64 = 0.70;

/// Calibration: the length over which the cold of the sea fades inland
/// for the rain, 300 km (the fit of [`RAIN_LOSS`]; 200 to 400 km by the
/// ocean left out).
pub const RAIN_LENGTH: Metre = Metre(300e3);

/// Calibration: half the span of latitude, 5°, over which the loss of rain
/// fades around the Hadley cell's edge, chosen among 0, 2.5, 5, 7.5 and
/// 10° for the fit of [`RAIN_LOSS`] (study 113, § 4).
pub const EDGE_FADE: Radian = Radian(5.0 * PI / 180.0);

/// Calibration: the length over which the air of the coast takes the sea's
/// anomaly, 50 km, chosen among 50, 100, 200, 680 and 1500 km on the
/// temperatures of CRU CL 2.0 from 8° to 30° (study 113, § 5).
pub const AIR_LENGTH: Metre = Metre(50e3);

/// The share of a rule of the subtropics that holds at the absolute
/// latitude `latitude`: 1 inside the Hadley cell, falling linearly to 0
/// between [`EDGE_FADE`] before its edge and as much past it.
pub fn inside_hadley(latitude: Radian, hadley_edge: Radian) -> f64 {
    ((hadley_edge.0 + EDGE_FADE.0 - latitude.0) / (2.0 * EDGE_FADE.0)).clamp(0.0, 1.0)
}

/// The factor of the rain beside a sea `cold` kelvins colder than its
/// latitude (0 or more, faded over [`RAIN_LENGTH`] from the coast), at the
/// absolute latitude `latitude`: `exp(−s · cold)` with `s` the
/// [`RAIN_LOSS`] inside the Hadley cell, fading round its edge
/// ([`inside_hadley`]).
pub fn cold_sea_rain(cold: f64, latitude: Radian, hadley_edge: Radian) -> f64 {
    (-RAIN_LOSS * cold * inside_hadley(latitude, hadley_edge)).exp()
}

#[cfg(test)]
#[path = "coast_tests.rs"]
mod tests;
