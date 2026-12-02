//! The map's orographic weights of the precipitation: the inland decay
//! from the sea and the relief's weight, a windward gain that grows with
//! the rise above the local base (the lowest height within
//! [`BASE_RADIUS`]) and a lee factor that falls with the shadow of the
//! relief upwind, over the saturation scale height at the crest.
//!
//! Study 44 of the Wiki (§ 5) and the reader's page
//! `docs/science/precipitation.md`, "What the map does" (items 3 and
//! 4) and "Calibrations". The weights only move the band's rain: the map
//! renormalises them so that each band keeps the engine's `P`.

use crate::constants::MOLAR_GAS_CONSTANT;
use crate::energy_balance::moisture::latent_heat;
use crate::radiation::column::moist_lapse_rate;
use crate::radiation::gases::{H2O_MOLAR_MASS, PartialPressures};
use crate::units::{Bar, Kelvin, Metre, MetrePerSecondSquared};

/// Calibration: the length over which rain fades inland, 600 km, the
/// mean of Makarieva & Gorshkov 2007's non-forested transects (a weak
/// source: five or six transects, no wind, no forest effect;
/// `docs/science/precipitation.md`, "How rain fades inland" and
/// "Calibrations").
pub const DECAY_LENGTH: Metre = Metre(600e3);

/// Calibration: the radius of the upwind search for the relief's shadow
/// and crest, the [`DECAY_LENGTH`] reused, as study 44 does, a use no source
/// makes (one number, two calibrations; `docs/science/precipitation.md`,
/// "Calibrations"). The search also stops at the first sea upwind, which
/// resets the shadow (Hergarten & Robl 2022, p. 2074), so the window
/// bounds a run over land only.
pub const UPWIND_WINDOW: Metre = DECAY_LENGTH;

/// Calibration: the radius of the local base the windward rise is
/// measured from, 40 km: Daly et al. 2002's effective terrain takes the
/// lowest height "within about 40 km", a radius PRISM calls "subjectively
/// chosen" and possibly "not transferable" (`docs/science/precipitation.md`,
/// "Calibrations").
pub const BASE_RADIUS: Metre = Metre(40e3);

/// Calibration: the windward gain of the precipitation per metre of rise,
/// relative to the rain at the base, 0.056 % per metre (Sauter 2020, on
/// Patagonia's western slopes), applied off the region where it was
/// measured, to every planet and temperature
/// (`docs/science/precipitation.md`, "Calibrations").
pub const WINDWARD_GRADIENT: f64 = 0.56e-3;

/// Calibration: the lee factor `k`, fitted on the Olympics' rain shadow
/// (Sequim's 0.4 m against Forks' 3.0 m a year, 0.133; Minder et al.
/// 2008), `exp(−2.43 km / (k H_m(T_c))) = 0.133` with the engine's
/// saturation scale height at the crest of saturated air lifted 2.43 km
/// from an illustrative 283 K at 1 atm (`docs/science/precipitation.md`,
/// "Calibrations", the fit of `k`).
pub const LEE_FACTOR: f64 = 0.570;

/// The saturation scale height `H_m`, m: the height over which the
/// saturated vapour density of air on the moist adiabat falls by `e`,
/// `1 / ((α − 1/T) Γ_m)` with `α = L / (R_v T²)` (Clausius–Clapeyron's
/// slope of `ln e_s`), `R_v = R / M_w`, `L` the latent heat over the
/// condensate stable at `temperature` ([`latent_heat`], sublimation's
/// below the triple point) and `Γ_m` the column's saturated adiabat
/// ([`moist_lapse_rate`]) of `air` at `temperature`, the total `pressure`
/// and `gravity`. Source: Roe 2005 and Smith 2020's upslope model
/// (`docs/science/precipitation.md`, "Mountains: a wet side and a dry
/// side"; study 44 § 5).
///
/// Where the result is not a positive finite length (no lapse, or a
/// vapour that does not fall with height), it is returned as an infinite
/// height: no shadow.
pub fn saturation_scale_height(
    air: &PartialPressures,
    temperature: Kelvin,
    pressure: Bar,
    gravity: MetrePerSecondSquared,
) -> Metre {
    let t = temperature.0;
    let gas_constant = MOLAR_GAS_CONSTANT / H2O_MOLAR_MASS;
    let alpha = latent_heat(temperature) / (gas_constant * t * t);
    let height = 1.0 / ((alpha - 1.0 / t) * moist_lapse_rate(air, temperature, pressure, gravity));
    if height.is_finite() && height > 0.0 {
        Metre(height)
    } else {
        Metre(f64::INFINITY)
    }
}

/// The inland decay of the rain at `distance` from the nearest sea,
/// `exp(−d / L)` with `L` the [`DECAY_LENGTH`]: 1 on the coast, 0 at an
/// infinite distance (no sea).
pub fn inland_decay(distance: Metre) -> f64 {
    (-distance.0 / DECAY_LENGTH.0).exp()
}

/// The relief's weight of a cell, `(1 + g h_w) exp(−h_r / reach)`: `rise`
/// (`h_w`) its height above the lowest cell within the [`BASE_RADIUS`]
/// of it (the local base, not upwind), `shadow` (`h_r`) the
/// height above it of the highest land upwind since the sea (within the
/// [`UPWIND_WINDOW`]), `g` the [`WINDWARD_GRADIENT`] and `reach` the
/// lee's reach, `k H_m(T_c)` ([`LEE_FACTOR`], [`saturation_scale_height`]
/// at that crest, `h + h_r`). A reach
/// that is not a positive finite length gives a lee factor of 1.
pub fn relief_weight(rise: Metre, shadow: Metre, reach: Metre) -> f64 {
    let windward = 1.0 + WINDWARD_GRADIENT * rise.0;
    if reach.0.is_finite() && reach.0 > 0.0 {
        windward * (-shadow.0 / reach.0).exp()
    } else {
        windward
    }
}

#[cfg(test)]
#[path = "orography_tests.rs"]
mod tests;
