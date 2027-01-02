//! What the warmth of the land does to the rain of its two sides: the air
//! rises over the east of a continent and sinks over its west.
//!
//! The heated land sends a damped long planetary wave westward (Gill
//! 1980). Study 123 of the Wiki and "The dry west of the continents" in
//! `docs/science/precipitation.md`.

use std::f64::consts::{PI, TAU};

use crate::constants::DAY;
use crate::energy_balance::coast::inside_hadley;
use crate::units::{Metre, Radian, Second};

/// Source: Gill 1980, p. 449: the speed, m/s, without rotation, of the
/// long wave that heating strongest at 5 km sends through the troposphere
/// is "about 60m s⁻¹". Earth's stratification, kept on every planet: no
/// law was sought for another air.
pub const WAVE_SPEED: f64 = 60.0;

/// Calibration: the time that damps the wave, 3.5 days, inside the
/// published range: "approximately two days" in Gill 1980, "from O(1) to
/// O(10) days" for the atmosphere (Shamir et al. 2023, § 1). Chosen with
/// [`RAIN_GAIN`] on the measured rain, which 3 to 4 days fit best; a reach
/// of 5900 km at 25° on Earth. Taken as it is on every planet, as the
/// [`WAVE_SPEED`] (`docs/science/precipitation.md`, "Calibrations"; study 123,
/// § 8).
pub const WAVE_DAMPING: Second = Second(3.5 * DAY.0);

/// Calibration: `ln` of the rain's factor for a full rising of the air, 3,
/// fitted by least squares on the yearly rain of CRU CL 2.0 from 15° to
/// 35° of latitude, the rule faded as on the map: 0.29 of the variance
/// inside bands of 5° explained, 0.06 without the wave; 3.5 fits as well.
/// Kept with the recharge of the air over the sea: 0.35, 0.12 without the
/// wave (study 130)
/// (`docs/science/precipitation.md`, "Calibrations"; study 123, § 8).
pub const RAIN_GAIN: f64 = 3.0;

/// Calibration: half the span of latitude, 5°, the wave's warmth is
/// averaged over. The wave is wide: Gill 1980 (p. 449) takes as its scale
/// the equatorial Rossby radius, "about 10° of latitude". The measured rain
/// hardly tells spans of 0, 1, 2.5, 5, 7.5 and 10° apart (0.26 to 0.28 of
/// the variance explained; study 123, § 8).
pub const HALF_WIDTH: Radian = Radian(5.0 * PI / 180.0);

/// The distance over which the wave's warmth fades westward along the
/// parallel at `latitude`: `c² β τ / f²`, with `c` the [`WAVE_SPEED`], `τ`
/// the [`WAVE_DAMPING`], `β = 2Ω cos φ / R` and `f = 2Ω sin φ`, on a
/// planet of radius `radius` whose sidereal rotation takes `rotation`.
/// Infinite on the equator and without rotation.
pub fn wave_reach(latitude: Radian, rotation: Second, radius: Metre) -> Metre {
    let (sin, cos) = latitude.0.sin_cos();
    let spin = 2.0 * TAU / rotation.0;
    Metre(WAVE_SPEED * WAVE_SPEED * WAVE_DAMPING.0 * cos / (spin * radius.0 * sin * sin))
}

/// Calibration: the latitude, over the Hadley cell's edge, under which
/// the rule stops, half: 15° on Earth. The measured rain gains nothing from
/// the wave from 0 to 15°, and without this stop it is further from the
/// measures there (−0.32 of the variance explained, −0.25 with it, −0.22
/// without the wave; study 123, § 8). With the recharge of the air over the
/// sea the wave changes nothing there (0.27, study 130).
pub const EQUATORWARD_STOP: f64 = 0.5;

/// The factor of a continent's rain where the air rises by `rise`, the
/// land's heating, 1, less the warmth the wave brings from the east, 0 to
/// 1: `exp(s · rise)`, `s` the [`RAIN_GAIN`].
pub fn rising_rain(rise: f64) -> f64 {
    (RAIN_GAIN * rise).exp()
}

/// The share of the rule that holds at the absolute latitude `latitude`: 1
/// in the subtropics, from [`EQUATORWARD_STOP`] of the Hadley cell's edge
/// to the edge, fading round both as the loss beside a cold sea does
/// ([`inside_hadley`]). It is the power [`rising_rain`] is raised to.
pub fn subtropics(latitude: Radian, hadley_edge: Radian) -> f64 {
    let tropics = Radian(EQUATORWARD_STOP * hadley_edge.0);
    inside_hadley(latitude, hadley_edge) - inside_hadley(latitude, tropics)
}

#[cfg(test)]
#[path = "land_wave_tests.rs"]
mod tests;
