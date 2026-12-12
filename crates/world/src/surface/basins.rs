//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the lakes they hold on the map.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins".

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use science::surface::{lake_area, runoff_mm};

use super::Drainage;
use crate::grid::Grid;

/// The lake of each depression of `drainage` and the runoff passing
/// through each cell.
///
/// The runoff of each cell is Fu's ([`runoff_mm`]) of its annual
/// `precipitation_mm` and `pet_mm` times its area, carried down the
/// drainage ([`Drainage::accumulate`]), upstream depressions first. A
/// depression holds its water (`Some` lake, in the grid's area unit)
/// when the steady lake of what reaches its floor ([`lake_area`], with
/// the floor's area means of the precipitation and the evaporation)
/// fits on its floor; otherwise (`None`: no drier than its rain, or a
/// lake that would rise over its rim) it overflows and its water runs
/// on to the depressions below. The runoff is in mm times the grid's
/// area unit per year; the floors of the depressions that hold keep
/// theirs.
///
/// # Panics
///
/// Panics when `precipitation_mm` or `pet_mm` does not hold one value per
/// cell.
pub fn lakes(
    grid: &Grid,
    drainage: &Drainage,
    precipitation_mm: &[f32],
    pet_mm: &[f32],
) -> (Vec<Option<f64>>, Vec<f64>) {
    let n = grid.cell_count();
    assert_eq!(precipitation_mm.len(), n, "one precipitation per cell");
    assert_eq!(pet_mm.len(), n, "one evaporation per cell");
    let runoff: Vec<[f64; 1]> = (0..n)
        .map(|k| {
            let (p, pet) = (f64::from(precipitation_mm[k]), f64::from(pet_mm[k]));
            [runoff_mm(p, pet) * grid.area(k)]
        })
        .collect();
    let mut lakes = vec![None; drainage.floors().len()];
    let through = drainage.accumulate(&runoff, |d, [inflow]| {
        let floor = &drainage.floors()[d];
        let area: f64 = floor.iter().map(|&k| grid.area(k)).sum();
        let mean = |v: &[f32]| {
            floor
                .iter()
                .map(|&k| grid.area(k) * f64::from(v[k]))
                .sum::<f64>()
                / area
        };
        lakes[d] =
            lake_area(inflow, mean(precipitation_mm), mean(pet_mm)).filter(|&lake| lake <= area);
        lakes[d].is_some()
    });
    (lakes, through.into_iter().map(|[q]| q).collect())
}

/// The lakes on the map: which cells a closed lake covers (its salt is
/// its bed), and which an overflowing one does (Wiki study 80 § 8.2).
///
/// - A depression that holds its water (its entry of [`lakes`] is
///   `Some`) floods from its floor's lowest cell, the lowest neighbour on
///   its floor first (Barnes, Callaghan & Wickert 2021, ESurf 9, 105,
///   § 3.3), as long as the area flooded stays within the lake.
/// - One that overflows (`None`) stands at its spill level: its whole
///   floor is lake.
pub fn lake_cells(
    grid: &Grid,
    drainage: &Drainage,
    lakes: &[Option<f64>],
) -> (Vec<bool>, Vec<bool>) {
    let n = grid.cell_count();
    let (mut closed, mut open) = (vec![false; n], vec![false; n]);
    // A cell's place on its floor, lowest first (height, then index): the
    // flood's priority. The floors are disjoint, so one table serves all.
    let mut rank = vec![0; n];
    let mut queued = vec![false; n];
    for (d, (floor, &lake)) in drainage.floors().iter().zip(lakes).enumerate() {
        let Some(lake) = lake else {
            floor.iter().for_each(|&k| open[k] = true);
            continue;
        };
        for (r, &k) in floor.iter().enumerate() {
            rank[k] = r;
        }
        let mut queue = BinaryHeap::from([Reverse(0)]);
        queued[floor[0]] = true;
        let mut covered = 0.0;
        while let Some(Reverse(r)) = queue.pop() {
            let k = floor[r];
            covered += grid.area(k);
            if covered > lake {
                break;
            }
            closed[k] = true;
            for j in grid.neighbours(k) {
                if drainage.depression(j) == Some(d) && !queued[j] {
                    queued[j] = true;
                    queue.push(Reverse(rank[j]));
                }
            }
        }
    }
    (closed, open)
}
#[cfg(test)]
#[path = "basins_tests.rs"]
pub(super) mod tests;
