//! The potential evaporation of a land cell: the water a wet surface
//! would give the air, from the climate engine's own evaporation law.
//!
//! Reference: `docs/science/surface-layers.md`, "Plants against drought"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! with the law of study 44 § 1 and its bulk limit (study 51 § 3;
//! `docs/science/precipitation.md`).

use crate::energy_balance::moisture::{
    evaporation_efficiency_at_edge, evaporation_limit_at_edge, evaporation_terms, latent_heat,
};
use crate::radiation::gases::PartialPressures;
use crate::units::{Kelvin, KilogramPerSquareMetreSecond, Pascal, WattPerSquareMetre};

/// What the PET holds past the edge `e_s = p_s`, where neither `η` nor
/// the bulk limit has a value: their edge values at one pressure and
/// air, computed once per world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// `η_e`, [`evaporation_efficiency_at_edge`].
    pub efficiency: f64,
    /// `E_e`, [`evaporation_limit_at_edge`].
    pub limit: KilogramPerSquareMetreSecond,
}

impl Edge {
    /// The edge values under `pressure` of the dry `air`; `None` for a
    /// pressure that is not finite or not above 0.
    pub fn at(pressure: Pascal, air: &PartialPressures) -> Option<Edge> {
        Some(Edge {
            efficiency: evaporation_efficiency_at_edge(pressure, air)?,
            limit: evaporation_limit_at_edge(pressure, air)?,
        })
    }
}

/// The potential evaporation of a step of `seconds`, mm (kg m⁻² of water):
/// `min(η(T, p_s) A / L(T), E_max(T)) × seconds`, the climate engine's
/// `L E = η A` (Siler, Roe, Armour & Feldl 2018; study 44 § 1) under the
/// bulk limit of the wind [`evaporation_limit`] (study 51 § 3), the same
/// `min` as the water cycle's, at the cell's temperature `t`, under
/// `pressure` of the dry `air`, with the energy `available` at the
/// surface (W m⁻², 0 or more). Past the edge `e_s = p_s`, where they have
/// no value, `η` and `E_max` hold their `edge` values.
///
/// [`evaporation_limit`]: crate::energy_balance::moisture::evaporation_limit
pub fn potential_mm(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
    available: WattPerSquareMetre,
    seconds: f64,
    edge: Edge,
) -> f64 {
    let (eta, limit, latent) = evaporation_terms(t, pressure, air)
        .unwrap_or_else(|| (edge.efficiency, edge.limit, latent_heat(t)));
    (eta * available.0 / latent).min(limit.0) * seconds
}

#[cfg(test)]
#[path = "evaporation_tests.rs"]
mod tests;
