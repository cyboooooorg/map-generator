//! Young lava rock: which candidate cells the young flows cover.
//!
//! Reference: `docs/science/surface-layers.md` and the W4b design,
//! "Material, in this order", item 4.

use std::cmp::Ordering;

use science::units::{Fraction, Metre};

use crate::grid::Grid;
use crate::stats::distance_to;

/// The cells of young lava rock among `candidates`: the rounded `share` of
/// them, taken in order of cone height (descending) for the cells on a
/// cone (`cones > 0`), then of distance to the nearest cone (ascending, on
/// the cells off every cone), then, with no cone at all, of height
/// (descending); ties by index.
///
/// Calibration: the order is a calibration, no source gives where young
/// flows lie: flows start at a vent and cover the ground nearest to it,
/// and a body with no cone gets the highest ground first. What was
/// searched and not found is in `docs/science/surface-layers.md`.
///
/// Calibration: the count is `round(share x candidates)`, ties away from
/// zero: the planet's share of the surface applied to the land, as if the
/// young unit spread evenly between land and sea (see the page,
/// "Calibrations").
///
/// # Panics
///
/// Panics when a slice does not hold one value per cell.
pub fn rock(
    grid: &Grid,
    radius: Metre,
    cones: &[f32],
    height: &[f32],
    candidates: &[bool],
    share: Fraction,
) -> Vec<bool> {
    let n = grid.cell_count();
    assert_eq!(cones.len(), n, "one cone height per cell");
    assert_eq!(height.len(), n, "one height per cell");
    assert_eq!(candidates.len(), n, "one candidate flag per cell");
    let count = candidates.iter().filter(|&&c| c).count();
    let take = (share.get() * count as f64).round() as usize;
    if take == 0 {
        return vec![false; n];
    }
    let on_cone: Vec<bool> = cones.iter().map(|&c| c > 0.0).collect();
    let dist = distance_to(grid, radius, &on_cone, None);
    let mut order: Vec<usize> = (0..n).filter(|&k| candidates[k]).collect();
    order.sort_by(|&a, &b| {
        match (on_cone[a], on_cone[b]) {
            (true, true) => cones[b].total_cmp(&cones[a]),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => dist[a]
                .total_cmp(&dist[b])
                .then(height[b].total_cmp(&height[a])),
        }
        .then(a.cmp(&b))
    });
    let mut out = vec![false; n];
    for &k in order.iter().take(take) {
        out[k] = true;
    }
    out
}

#[cfg(test)]
#[path = "rock_tests.rs"]
mod tests;
