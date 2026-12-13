//! The lake of a closed basin: the area a steady lake covers when the
//! water flowing into it and the rain on it balance the evaporation from
//! it.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! which takes the balance from Huybers, Rupper & Roe (2015). The law
//! knows no grid: the inflow is routed in `world`.

/// The area of a closed basin's steady lake, `A_L = Q / (E - P)`, from
/// the balance `Q + P A_L = E A_L` of Huybers, Rupper & Roe (2015),
/// with `Q` the inflow routed to the lake from the basin outside it, in
/// place of their runoff share of the rain on the rest of the basin, and
/// `P` and `E` those of the lake's surface.
///
/// `inflow` is a volume per time (a depth times an area), `precipitation`
/// and `evaporation` are depths per time in the same units; the area is
/// in the inflow's area unit. Returns `None` when `E <= P`: the basin
/// fills and overflows, it is not closed.
#[must_use]
pub fn lake_area(inflow: f64, precipitation: f64, evaporation: f64) -> Option<f64> {
    (evaporation > precipitation).then(|| inflow / (evaporation - precipitation))
}

#[cfg(test)]
#[path = "basin_tests.rs"]
mod tests;
