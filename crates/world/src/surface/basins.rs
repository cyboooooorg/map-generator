//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the lakes they hold on the map.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins".

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use science::constants::MILLIMETRES_PER_METRE;
use science::surface::{lake_area, runoff_mm};

use super::Drainage;
use crate::grid::Grid;

/// The factor from the runoff [`lakes`] passes through a cell (mm times
/// the unit sphere's area per year) to a discharge in m³ s⁻¹, on a body
/// of `radius` (m) whose year lasts `year_seconds`: the one scale of the
/// erosion's routing and of the `hydrology.discharge` field (#1363).
pub(crate) fn discharge_scale(radius: f64, year_seconds: f64) -> f64 {
    radius * radius / MILLIMETRES_PER_METRE / year_seconds
}

/// The lake of each depression of `drainage` and the runoff passing
/// through each cell.
///
/// The runoff of each cell is Fu's ([`runoff_mm`]) of its annual
/// `precipitation_mm` and `pet_mm` times its area, carried down the
/// drainage ([`Drainage::accumulate`]), upstream depressions first. When
/// the pass has left a depression's floor, its lake floods from the
/// floor's lowest cell, the lowest neighbour on the floor first (Barnes,
/// Callaghan & Wickert 2021, ESurf 9, 105, § 3.3). A cell joins while
/// the steady lake ([`lake_area`]) of the water reaching the floor less
/// the runoff of the lake's own cells, with the lake cells' area means of
/// the precipitation and the evaporation, still covers the cells flooded
/// so far, or while the evaporation is no more than the precipitation
/// over them (the lake must still grow): the lake's rain enters its
/// balance once, as rain (Huybers, Rupper & Roe 2015, whose inflow is the
/// runoff of the basin outside the lake). A depression whose flood stops
/// before its whole floor holds its water (`Some`: the lake's cells, in
/// flood order, possibly none); one whose flood covers it all overflows
/// (`None`) and its water runs on to the depressions below. The runoff
/// is in mm times the grid's area unit per year; the floors of the
/// depressions that hold keep theirs.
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
) -> (Vec<Option<Vec<usize>>>, Vec<f64>) {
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
    // The flood's tables, shared by every floor: the floors are disjoint.
    let (mut rank, mut queued) = (vec![0; n], vec![false; n]);
    let through = drainage.accumulate(&runoff, |d, [inflow]| {
        // The water left for the lake, its area, and its area-weighted
        // precipitation and evaporation.
        let (mut supply, mut area, mut rain, mut evaporation) = (inflow, 0.0, 0.0, 0.0);
        let cells = flood(grid, drainage, d, &mut rank, &mut queued, |k| {
            let a = grid.area(k);
            let next = (
                supply - runoff[k][0],
                area + a,
                rain + a * f64::from(precipitation_mm[k]),
                evaporation + a * f64::from(pet_mm[k]),
            );
            let fits = lake_area(next.0, next.2 / next.1, next.3 / next.1)
                .is_none_or(|lake| lake >= next.1);
            if fits {
                (supply, area, rain, evaporation) = next;
            }
            fits
        });
        let holds = cells.len() < drainage.floors()[d].len();
        lakes[d] = holds.then_some(cells);
        holds
    });
    (lakes, through.into_iter().map(|[q]| q).collect())
}

/// The cells of depression `d`'s floor a flood from its lowest cell takes
/// while `accept` takes each next one: the lowest neighbour on the floor
/// of the cells already flooded first (height, then index), as Barnes,
/// Callaghan & Wickert 2021 § 3.3, stopping at the first cell refused.
/// `rank` and `queued` hold one entry per cell of the grid; the flood
/// writes only those of `d`'s floor, so one pair serves every floor once.
fn flood(
    grid: &Grid,
    drainage: &Drainage,
    d: usize,
    rank: &mut [usize],
    queued: &mut [bool],
    mut accept: impl FnMut(usize) -> bool,
) -> Vec<usize> {
    let floor = &drainage.floors()[d];
    // A cell's place on its floor, lowest first: the flood's priority.
    for (r, &k) in floor.iter().enumerate() {
        rank[k] = r;
    }
    queued[floor[0]] = true;
    let mut queue = BinaryHeap::from([Reverse(0)]);
    let mut cells = Vec::new();
    while let Some(Reverse(r)) = queue.pop() {
        let k = floor[r];
        if !accept(k) {
            break;
        }
        cells.push(k);
        for j in grid.neighbours(k) {
            if drainage.depression(j) == Some(d) && !queued[j] {
                queued[j] = true;
                queue.push(Reverse(rank[j]));
            }
        }
    }
    cells
}

/// The lakes on the map (Wiki study 80 §§ 8.2 and 8.4): the cells a
/// closed lake covers, its salt as its bed (the cells [`lakes`] gives
/// it), and the cells an overflowing depression covers, standing at its
/// spill level (its whole floor).
pub fn lake_cells(
    grid: &Grid,
    drainage: &Drainage,
    lakes: &[Option<Vec<usize>>],
) -> (Vec<bool>, Vec<bool>) {
    let n = grid.cell_count();
    let (mut closed, mut open) = (vec![false; n], vec![false; n]);
    for (floor, lake) in drainage.floors().iter().zip(lakes) {
        match lake {
            Some(cells) => cells.iter().for_each(|&k| closed[k] = true),
            None => floor.iter().for_each(|&k| open[k] = true),
        }
    }
    (closed, open)
}
#[cfg(test)]
#[path = "basins_tests.rs"]
pub(super) mod tests;
