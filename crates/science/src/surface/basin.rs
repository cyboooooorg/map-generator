//! The lake of a closed basin: the share of its area a steady lake covers
//! when the rain on the basin balances the evaporation from the lake.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! which derives the balance from Huybers, Rupper & Roe (2015). The law
//! knows no grid: the basin's cells are counted in `world`.

/// Calibration: the share of the rain on a basin that runs into its lake,
/// fitted by Huybers, Rupper & Roe (2015) on the Great Salt Lake ("For the
/// GSL an alpha of 0.13"); no other basin's value was found (study 50,
/// "Salt in closed basins").
pub const RUNOFF_SHARE: f64 = 0.13;

/// The lake's share of its closed basin's area, `alpha P / (E - (1 - alpha) P)`
/// from the steady balance `alpha P (A_B - A_L) + P A_L = E A_L`, at most 1.
///
/// `alpha` is the runoff share, `precipitation` and `evaporation` are in
/// the same unit. Returns `None` when `E <= P`: the basin fills and
/// overflows, it is not closed.
#[must_use]
pub fn lake_share(alpha: f64, precipitation: f64, evaporation: f64) -> Option<f64> {
    if evaporation <= precipitation {
        return None;
    }
    let share = alpha * precipitation / (evaporation - (1.0 - alpha) * precipitation);
    Some(share.min(1.0))
}

#[cfg(test)]
#[path = "basin_tests.rs"]
mod tests;
