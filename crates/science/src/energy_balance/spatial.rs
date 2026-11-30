//! The laws the map lays a planet's zonal temperatures out with: the
//! surface lapse rate that cools a cell with its height, and the coast
//! weight that damps the seasons near the sea.
//!
//! The lapse rate is a share γ of the dry adiabat, `Γ_s = γ(p_s) g / c_p`,
//! with `c_p` the heat capacity of the planet's own dry air read at its
//! global mean surface temperature (one lapse rate per planet); the coast
//! weight is `w(d) = 1 − e^(−d/L)` of the distance to the nearest sea.
//! Study 43 of the Wiki; reader's page `docs/science/surface-temperature.md`,
//! "What the map does" and "Calibrations"; the heat capacity is
//! `docs/science/gas-heat-capacity.md`'s.

use crate::radiation::gases::PartialPressures;
use crate::units::{Bar, Kelvin, Metre, MetrePerSecondSquared};

/// Calibration: the surface pressure, bar, at and below which γ is 0:
/// today's Mars (0.006 bar) shows "no significant effect" of the height
/// on its surface temperature (Forget et al. 2013), and Fan et al. 2023
/// find γ ≈ 0 for an infrared opacity τ ≤ 0.01; where between that and
/// Forget et al.'s 0.5 bar γ leaves 0 is not tabulated
/// (`docs/science/surface-temperature.md`, "Calibrations").
pub const LAPSE_FLOOR: Bar = Bar(0.01);

/// Source: Forget et al. 2013's surface lapse rate at 0.5 bar, −1.5 K/km
/// against their dry adiabat of −5.05 K/km, γ = 0.30 (their Figure 7;
/// `docs/science/surface-temperature.md`, "What the map does"), as
/// `(bar, γ)`.
pub const LAPSE_THIN: (Bar, f64) = (Bar(0.5), 0.30);

/// Source: Forget et al. 2013's surface lapse rate at and above 2 bar,
/// −2.5 K/km against their dry adiabat of −5.05 K/km, "half the
/// theoretical dry atmospheric lapse rate", γ = 0.50 (their Figure 7;
/// `docs/science/surface-temperature.md`, "What the map does"), as
/// `(bar, γ)`.
pub const LAPSE_THICK: (Bar, f64) = (Bar(2.0), 0.50);

/// Calibration: the coastal distance `L` of [`coast_weight`], 680 km
/// (560–850), fitted by least squares on the annual gains of twenty low
/// stations from 48 to 57 °N, Valentia to Irkutsk (NOAA NCEI, WMO normals
/// 1991–2020), against their great-circle distance to the nearest sea
/// (`docs/science/surface-temperature.md`, "Calibrations"; study 43, § 2).
pub const COAST_LENGTH: Metre = Metre(680e3);

/// The share γ of the dry adiabat the surface temperature falls by with
/// height, at the surface pressure `pressure`: 0 at or below
/// [`LAPSE_FLOOR`] (a body without air included, before any logarithm),
/// 0.30 at 0.5 bar ([`LAPSE_THIN`]), 0.50 at or above 2 bar
/// ([`LAPSE_THICK`]), linear in `ln p` between the points (a
/// calibration, the floor's). A NaN pressure counts as none.
pub fn lapse_share(pressure: Bar) -> f64 {
    let p = pressure.0;
    if p.is_nan() || p <= LAPSE_FLOOR.0 {
        return 0.0;
    }
    let (thin, thin_share) = (LAPSE_THIN.0.0, LAPSE_THIN.1);
    let (thick, thick_share) = (LAPSE_THICK.0.0, LAPSE_THICK.1);
    if p >= thick {
        return thick_share;
    }
    let between = |(p0, g0): (f64, f64), (p1, g1): (f64, f64)| {
        g0 + (g1 - g0) * (p / p0).ln() / (p1 / p0).ln()
    };
    if p <= thin {
        between((LAPSE_FLOOR.0, 0.0), (thin, thin_share))
    } else {
        between((thin, thin_share), (thick, thick_share))
    }
}

/// The dry adiabat `g / c_p`, K/m, of the air `air` under the gravity
/// `gravity`, with `c_p` its dry heat capacity at the planet's global mean
/// surface temperature `mean` ([`PartialPressures::dry_heat_capacity`]).
pub fn dry_adiabat(gravity: MetrePerSecondSquared, air: &PartialPressures, mean: Kelvin) -> f64 {
    gravity.0 / air.dry_heat_capacity(mean)
}

/// The surface lapse rate `Γ_s = γ(p_s) g / c_p`, K/m, positive as the
/// surface cools with height: [`lapse_share`] of the surface pressure
/// times [`dry_adiabat`]. Where γ is 0 it returns 0 before it reads the
/// heat capacity, so a body without air gets 0.
pub fn surface_lapse_rate(
    pressure: Bar,
    gravity: MetrePerSecondSquared,
    air: &PartialPressures,
    mean: Kelvin,
) -> f64 {
    let share = lapse_share(pressure);
    if share == 0.0 {
        return 0.0;
    }
    share * dry_adiabat(gravity, air, mean)
}

/// The weight `w(d) = 1 − e^(−d/L)` of a land cell's seasonal swing at
/// the distance `distance` from the nearest sea, with `L` the
/// [`COAST_LENGTH`]: 0 on the coast, 0.63 at `L`, 1 at an infinite
/// distance.
pub fn coast_weight(distance: Metre) -> f64 {
    1.0 - (-distance.0 / COAST_LENGTH.0).exp()
}

#[cfg(test)]
#[path = "spatial_tests.rs"]
mod tests;
