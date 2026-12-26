//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the lakes they hold on the map.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins";
//! `docs/science/rivers-and-lakes.md`, "Where a lake stands".

use science::constants::MILLIMETRES_PER_METRE;
use science::surface::runoff_mm;

use super::Drainage;
use super::hierarchy::{self, Cells, Held};
use crate::grid::Grid;

/// The factor from the runoff [`lakes`] passes through a cell (mm times
/// the unit sphere's area per year) to a discharge in m³ s⁻¹, on a body
/// of `radius` (m) whose year lasts `year_seconds`: the one scale of the
/// erosion's routing and of the `hydrology.discharge` field (#1363).
pub(crate) fn discharge_scale(radius: f64, year_seconds: f64) -> f64 {
    radius * radius / MILLIMETRES_PER_METRE / year_seconds
}

/// The lakes of each depression of `drainage` and the runoff passing
/// through each cell.
///
/// The runoff of each cell is Fu's ([`runoff_mm`]) of its annual
/// `precipitation_mm` and `pet_mm` times its area, carried down the
/// drainage ([`Drainage::accumulate`]), upstream depressions first. When
/// the pass has left a depression's floor, its sub-depressions fill from
/// the water that runs down to their pits over `height`, each under its
/// lake's steady balance, spilling into each other and merging when full
/// ([`hierarchy::fill`], Wiki study 88, #1313). A depression whose top
/// sub-depression is not full holds its water (`Some`: its closed and
/// open lakes, possibly none); one whose top is full overflows (`None`)
/// and what is left over its lake's net evaporation runs on to the
/// depressions below (Gauvain et al. 2026, Eq. 11; #1408). The runoff is
/// in mm times the grid's area unit per year; the floors of the
/// depressions that hold keep theirs.
///
/// # Panics
///
/// Panics when `height`, `precipitation_mm` or `pet_mm` does not hold one
/// value per cell.
pub fn lakes(
    grid: &Grid,
    drainage: &Drainage,
    height: &[f32],
    precipitation_mm: &[f32],
    pet_mm: &[f32],
) -> (Vec<Option<Held>>, Vec<f64>) {
    let n = grid.cell_count();
    assert_eq!(height.len(), n, "one height per cell");
    assert_eq!(precipitation_mm.len(), n, "one precipitation per cell");
    assert_eq!(pet_mm.len(), n, "one evaporation per cell");
    let runoff: Vec<[f64; 1]> = (0..n)
        .map(|k| {
            let (p, pet) = (f64::from(precipitation_mm[k]), f64::from(pet_mm[k]));
            [runoff_mm(p, pet) * grid.area(k)]
        })
        .collect();
    let cells = Cells {
        runoff: &runoff,
        precipitation_mm,
        pet_mm,
    };
    let mut lakes = vec![None; drainage.floors().len()];
    // The floors' places, shared by every floor: the floors are disjoint.
    let mut place = vec![u32::MAX; n];
    let through = drainage.accumulate(&runoff, |d, [total], water| {
        let (held, surplus) = hierarchy::fill(grid, drainage, height, &cells, d, water, &mut place);
        lakes[d] = held;
        // At most 1 but for rounding: a lake evaporates no less than Fu's
        // curve takes off its cells (AET <= PET).
        if surplus > 0.0 {
            (surplus / total).min(1.0)
        } else {
            0.0
        }
    });
    (lakes, through.into_iter().map(|[q]| q).collect())
}

/// The lakes on the map (Wiki studies 80 §§ 8.2 and 8.4, 88 § 5): the
/// cells a closed lake covers, its salt as its bed, and the cells an open
/// lake covers, standing at its spill level: a full sub-depression
/// spilling into its sibling, or the whole floor of a depression that
/// overflows.
pub fn lake_cells(
    grid: &Grid,
    drainage: &Drainage,
    lakes: &[Option<Held>],
) -> (Vec<bool>, Vec<bool>) {
    let n = grid.cell_count();
    let (mut closed, mut open) = (vec![false; n], vec![false; n]);
    for (floor, lake) in drainage.floors().iter().zip(lakes) {
        match lake {
            Some(held) => {
                held.closed.iter().for_each(|&k| closed[k] = true);
                held.open.iter().for_each(|&k| open[k] = true);
            }
            None => floor.iter().for_each(|&k| open[k] = true),
        }
    }
    (closed, open)
}

#[cfg(test)]
#[path = "basins_tests.rs"]
pub(super) mod tests;
