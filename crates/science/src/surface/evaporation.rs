//! The potential evaporation of a land cell: the water a wet surface
//! would give the air, from the climate engine's own evaporation law.
//!
//! Reference: `docs/science/surface-layers.md`, "Plants against drought"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! with the law of study 44 § 1 (`docs/science/precipitation.md`).

use crate::energy_balance::moisture::{evaporation_efficiency, latent_heat};
use crate::radiation::gases::PartialPressures;
use crate::units::{Kelvin, Pascal, WattPerSquareMetre};

/// The potential evaporation of a step of `seconds`, mm (kg m⁻² of water):
/// `η(T, p_s) A / L(T) × seconds`, the climate engine's `L E = η A`
/// (Siler, Roe, Armour & Feldl 2018; study 44 § 1) at the cell's
/// temperature `t`, under `pressure` of the dry `air`, with the energy
/// `available` at the surface (W m⁻², 0 or more). Past the edge `e_s =
/// p_s`, where `η` has no value, `η` holds `edge`, its edge value
/// [`evaporation_efficiency_at_edge`](crate::energy_balance::moisture::evaporation_efficiency_at_edge)
/// at the same pressure and air, computed once per world by the caller.
pub fn potential_mm(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
    available: WattPerSquareMetre,
    seconds: f64,
    edge: f64,
) -> f64 {
    let eta = evaporation_efficiency(t, pressure, air).unwrap_or(edge);
    eta * available.0 / latent_heat(t) * seconds
}

#[cfg(test)]
#[path = "evaporation_tests.rs"]
mod tests;
