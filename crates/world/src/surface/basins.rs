//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the salt flat a dry one leaves on its floor.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins".

use science::surface::{lake_area, runoff_mm};

use super::Drainage;
use crate::grid::Grid;

/// A closed basin of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Basin {
    /// The depression's cells (filled above their height), lowest first,
    /// ties by index.
    pub floor: Vec<usize>,
    /// The catchment's area, in the unit of the grid's areas: each cell's
    /// area times the share of its water whose first depression is this
    /// one (its floor included).
    pub area: f64,
}

/// The depressions of a height map whose sea cells (`sea` non-zero) are
/// the only outlets ([`Drainage::new`]), each with the area draining into
/// it by the drainage's shares, every depression's floor keeping what
/// reaches it. Empty without sea.
///
/// # Panics
///
/// Panics when `height` or `sea` does not hold one value per cell.
pub fn basins(grid: &Grid, height: &[f32], sea: &[u8]) -> Vec<Basin> {
    let Some(drainage) = Drainage::new(grid, height, sea) else {
        return Vec::new();
    };
    let area: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
    let through = drainage.accumulate(&area, |_, _| true);
    drainage
        .floors()
        .iter()
        .map(|floor| Basin {
            floor: floor.clone(),
            area: floor.iter().map(|&k| through[k][0]).sum(),
        })
        .collect()
}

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

/// Which cells hold salt: in each depression that holds its water (its
/// entry of [`lakes`] is `Some`), the floor's lowest cells by height as
/// long as their area stays within the lake.
pub fn salt(grid: &Grid, floors: &[Vec<usize>], lakes: &[Option<f64>]) -> Vec<bool> {
    let mut salt = vec![false; grid.cell_count()];
    for (floor, &lake) in floors.iter().zip(lakes) {
        let Some(lake) = lake else {
            continue;
        };
        let mut covered = 0.0;
        for &k in floor {
            covered += grid.area(k);
            if covered > lake {
                break;
            }
            salt[k] = true;
        }
    }
    salt
}

#[cfg(test)]
#[path = "basins_tests.rs"]
pub(super) mod tests;
