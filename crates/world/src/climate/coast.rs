//! The air of the coasts: the anomaly of the sea's currents carried a
//! little way inland.

use science::energy_balance::coast::AIR_LENGTH;
use science::units::Metre;

use crate::grid::Grid;
use crate::stats::{cell_points, faded_from};

/// `currents` (the anomaly of the sea, K, 0 on land) with the anomaly of
/// the air over the land: that of the warm sea less that of the cold one,
/// each faded over [`AIR_LENGTH`] from the shore, so a land between a warm
/// and a cold sea goes from one to the other.
pub(crate) fn coastal_air(grid: &Grid, radius: Metre, sea: &[u8], currents: &[f32]) -> Vec<f32> {
    let points = cell_points(grid);
    let faded = |sign: f32| {
        let side = currents.iter().map(|&a| (sign * a).max(0.0));
        faded_from(grid, &points, radius, side, AIR_LENGTH)
    };
    let (warm, cold) = rayon::join(|| faded(1.0), || faded(-1.0));
    (0..currents.len())
        .map(|k| {
            if sea[k] == 1 {
                currents[k]
            } else {
                warm[k] - cold[k]
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "coast_tests.rs"]
mod tests;
