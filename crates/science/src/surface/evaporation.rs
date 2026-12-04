//! The potential evaporation of a land cell: the water a wet surface
//! would give the air, from the climate engine's own evaporation law.
//!
//! Reference: `docs/science/surface-layers.md`, "Plants against drought"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! with the law of study 44 § 1 (`docs/science/precipitation.md`).

use crate::energy_balance::moisture::{
    evaporation_efficiency, evaporation_efficiency_at_boiling, latent_heat,
};
use crate::radiation::gases::PartialPressures;
use crate::units::{Kelvin, Pascal, WattPerSquareMetre};

/// The potential evaporation of a step of `seconds`, mm (kg m⁻² of water):
/// `η(T, p_s) A / L(T) × seconds`, the climate engine's `L E = η A`
/// (Siler, Roe, Armour & Feldl 2018; study 44 § 1) at the cell's
/// temperature `t`, under `pressure` of the dry `air`, with the energy
/// `available` at the surface (W m⁻², 0 or more). At and above the
/// boiling point, where `η` has no value, `η` holds its edge value
/// [`evaporation_efficiency_at_boiling`]. `None` where neither exists:
/// `e_s ≥ p_s` under the triple-point pressure (no boiling edge).
pub fn potential_mm(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
    available: WattPerSquareMetre,
    seconds: f64,
) -> Option<f64> {
    let eta = evaporation_efficiency(t, pressure, air)
        .or_else(|| evaporation_efficiency_at_boiling(pressure, air))?;
    Some(eta * available.0 / latent_heat(t) * seconds)
}

#[cfg(test)]
#[path = "evaporation_tests.rs"]
mod tests;
