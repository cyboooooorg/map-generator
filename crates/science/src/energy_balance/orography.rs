//! The map's orographic weights of the precipitation: the inland decay
//! from the sea and the relief's weight, a windward gain that grows with
//! the rise above the local base (the lowest height within
//! [`BASE_RADIUS`]) and a lee factor in two parts, over the saturation
//! scale height at the crest: a far shadow, the vapour the crossing
//! removed (Smith 2020's drying ratio), and a near shadow that fades
//! over the hydrometeors' drift ([`NEAR_LEE_LENGTH`]).
//!
//! Study 44 of the Wiki (§ 5 and § 12) and the reader's page
//! `docs/science/precipitation.md`, "What the map does" (items 3 and
//! 4), "How a shadow fades downwind" and "Calibrations". The weights only move the band's rain: the map
//! renormalises them so that each band keeps the engine's `P`.

use crate::constants::MOLAR_GAS_CONSTANT;
use crate::energy_balance::moisture::latent_heat;
use crate::radiation::column::moist_lapse_rate;
use crate::radiation::gases::{H2O_MOLAR_MASS, PartialPressures};
use crate::units::{Bar, Kelvin, Metre, MetrePerSecond, MetrePerSecondSquared, Second};

/// Calibration: the length over which rain fades inland, 600 km, the
/// mean of Makarieva & Gorshkov 2007's non-forested transects (a weak
/// source: five or six transects, no wind, no forest effect;
/// `docs/science/precipitation.md`, "How rain fades inland" and
/// "Calibrations").
pub const DECAY_LENGTH: Metre = Metre(600e3);

/// Calibration: the radius of the upwind search for the relief's shadow
/// and crest, the [`DECAY_LENGTH`] reused, as study 44 does, a use no source
/// makes (one number, two calibrations; `docs/science/precipitation.md`,
/// "Calibrations").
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

/// Source: the cloud time delays of Smith & Barstad 2004's Olympics
/// example, "each 1000 seconds" (the conversion delay `τ_c` and the
/// fallout delay `τ_f`; the AMS conference version, p. 3, the journal
/// paper not reached), inside the 200 to 2000 s Hergarten & Robl 2022
/// quote from it (p. 2068) and Barstad & Smith 2005's 0 to 1000 s
/// (`docs/science/precipitation.md`, "How a shadow fades downwind").
pub const CLOUD_DELAY: Second = Second(1000.0);

/// Calibration: the wind that carries the hydrometeors over the lee,
/// 15 m s⁻¹, the speed of Smith & Barstad 2004's Olympics example, taken
/// for every planet and band: the engine has no band wind speed
/// (`docs/science/precipitation.md`, "Calibrations").
pub const DRIFT_WIND: MetrePerSecond = MetrePerSecond(15.0);

/// Definition: the near shadow's length `L_n = U (τ_c + τ_f)`, the drift
/// of the hydrometeors over the two [`CLOUD_DELAY`]s at the
/// [`DRIFT_WIND`], 30 km (`docs/science/precipitation.md`, "How a
/// shadow fades downwind"). Roe & Baker 2006's lee rain, "negligible for
/// x_s ≳ 20 km", is of the same order.
pub const NEAR_LEE_LENGTH: Metre = Metre(DRIFT_WIND.0 * 2.0 * CLOUD_DELAY.0);

/// Calibration: the lee factor `k` of the near shadow, fitted on the
/// Olympics' rain shadow (Sequim's 0.4 m against Forks' 3.0 m a year,
/// 0.133; Minder et al. 2008) with Sequim 58 km behind the 2.43 km crest
/// (Minder et al. 2008's Figure 1a):
/// `exp(−h / H_m) · exp(−h e^{−58/30} (1/k − 1) / H_m) = 0.133`, with the
/// engine's saturation scale height at the crest of saturated air lifted
/// 2.43 km from an illustrative 283 K at 1 atm
/// (`docs/science/precipitation.md`, "Calibrations", the fit of `k`).
pub const LEE_FACTOR: f64 = 0.161;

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

/// The relief's weight of a cell, `(1 + g h_w)` times the lee factor
///
/// `exp(−h_far / H_m) · exp(−h_near (1/k − 1) / H_m)`
///
/// `rise` (`h_w`) is its height above the lowest cell within the
/// [`BASE_RADIUS`] of it (the local base, not upwind), `g` the
/// [`WINDWARD_GRADIENT`], `k` the [`LEE_FACTOR`] and `scale` the
/// saturation scale height at the crest `H_m(T_c)`
/// ([`saturation_scale_height`]). `far` (`h_far`) is the height of the
/// highest ground upwind above the cell, over the land the air crossed
/// since the sea: the vapour the crossing removed, Smith 2020's drying
/// ratio `1 − e^{−h/H}`. `near` (`h_near`) is the near shadow, the
/// highest of `(h_j − h) e^{−d_j / L_n}` upwind ([`NEAR_LEE_LENGTH`]):
/// the lee's descent and drift, which fade with the distance `d_j`. Just
/// behind a crest both are the crest's height `h_r` and the factor is
/// `exp(−h_r / (k H_m))`. A scale height that is not a positive finite
/// length gives a lee factor of 1.
pub fn relief_weight(rise: Metre, near: Metre, far: Metre, scale: Metre) -> f64 {
    let windward = 1.0 + WINDWARD_GRADIENT * rise.0;
    if scale.0.is_finite() && scale.0 > 0.0 {
        windward * (-(far.0 + near.0 * (1.0 / LEE_FACTOR - 1.0)) / scale.0).exp()
    } else {
        windward
    }
}

#[cfg(test)]
#[path = "orography_tests.rs"]
mod tests;
