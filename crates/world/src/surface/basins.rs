//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the salt flat a dry one leaves on its floor.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins".

use science::surface::{RUNOFF_SHARE, lake_share};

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

/// The closed basins of a height map whose sea cells (`sea` non-zero) are
/// the only outlets: the depressions of [`Drainage::new`], each with the
/// area draining into it by the drainage's shares, every depression's
/// floor keeping what reaches it. Empty without sea.
///
/// # Panics
///
/// Panics when `height` or `sea` does not hold one value per cell.
pub fn basins(grid: &Grid, height: &[f32], sea: &[u8]) -> Vec<Basin> {
    let Some(drainage) = Drainage::new(grid, height, sea) else {
        return Vec::new();
    };
    let area: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
    catchments(&drainage, &area)
        .into_iter()
        .zip(drainage.floors())
        .map(|(a, floor)| Basin {
            floor: floor.clone(),
            area: a[0],
        })
        .collect()
}

/// The sums of `values` over each depression's catchment: what reaches
/// its floor by the drainage's shares, every floor keeping what reaches
/// it.
fn catchments<const D: usize>(drainage: &Drainage, values: &[[f64; D]]) -> Vec<[f64; D]> {
    let through = drainage.accumulate(values, |k| drainage.depression(k).is_some());
    drainage
        .floors()
        .iter()
        .map(|floor| {
            floor.iter().fold([0.0; D], |mut sum, &k| {
                for d in 0..D {
                    sum[d] += through[k][d];
                }
                sum
            })
        })
        .collect()
}

/// The lake of each depression of `drainage`, in the same unit as the
/// grid's areas: `Some` for a basin that holds its water, `None` for one
/// that overflows, because it is not drier than its rain (`lake_share`
/// of its catchment's means of the annual `precipitation_mm` and
/// `pet_mm`, weighted by [`Basin::area`]'s shares), or because the lake
/// would cover more than its floor and spill over its rim. Annual totals
/// in mm.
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
) -> Vec<Option<f64>> {
    let n = grid.cell_count();
    assert_eq!(precipitation_mm.len(), n, "one precipitation per cell");
    assert_eq!(pet_mm.len(), n, "one evaporation per cell");
    let values: Vec<[f64; 3]> = (0..n)
        .map(|k| {
            let a = grid.area(k);
            [
                a,
                a * f64::from(precipitation_mm[k]),
                a * f64::from(pet_mm[k]),
            ]
        })
        .collect();
    catchments(drainage, &values)
        .into_iter()
        .zip(drainage.floors())
        .map(|([total, p, pet], floor)| {
            let lake = lake_share(RUNOFF_SHARE, p / total, pet / total)? * total;
            (lake <= floor.iter().map(|&k| grid.area(k)).sum::<f64>()).then_some(lake)
        })
        .collect()
}

/// Which cells hold salt: in each depression that holds its water (its
/// entry of [`lakes`] is `Some`), the floor's lowest cells as long as
/// their area stays within the lake.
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
mod tests;
