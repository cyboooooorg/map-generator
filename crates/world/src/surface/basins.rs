//! Closed basins: the depressions no path down leads out of to the sea,
//! their catchments, and the salt flat a dry one leaves on its floor.
//!
//! Reference: `docs/science/surface-layers.md`, "Salt in closed basins".

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use science::surface::{RUNOFF_SHARE, lake_share};

use crate::grid::Grid;
use crate::stats::Key;

/// A closed basin of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Basin {
    /// The catchment draining into the depression, by index.
    pub cells: Vec<usize>,
    /// The depression's cells (filled above their height), lowest first,
    /// ties by index.
    pub floor: Vec<usize>,
}

/// The closed basins of a height map whose sea cells (`sea` non-zero) are
/// the only outlets.
///
/// Priority-flood (Barnes, Lehman & Mulla 2014, "Priority-flood: An
/// optimal depression-filling and watershed-labeling algorithm for digital
/// elevation models", arXiv 1511.04463): every sea cell seeds a priority
/// queue at its height; the lowest cell is taken out (ties by index) and
/// each neighbour not yet reached gets the filled level
/// `W = max(h, W of the cell it was reached from)`. Land cells left with
/// `W > h` lie in a depression; each connected set of them is one. Each
/// other land cell follows steepest descent on the original height (the
/// largest drop, ties by index) and joins the basin of the depression its
/// path reaches; paths ending at the sea, or at a cell with no lower
/// neighbour outside a depression, join none. Empty without sea.
///
/// # Panics
///
/// Panics when `height` or `sea` does not hold one value per cell.
pub fn basins(grid: &Grid, height: &[f32], sea: &[u8]) -> Vec<Basin> {
    let n = grid.cell_count();
    assert_eq!(height.len(), n, "one height per cell");
    assert_eq!(sea.len(), n, "one sea flag per cell");
    if sea.iter().all(|&s| s == 0) {
        return Vec::new();
    }
    let mut level = vec![f32::INFINITY; n];
    let mut reached = vec![false; n];
    let mut queue = BinaryHeap::new();
    for k in (0..n).filter(|&k| sea[k] != 0) {
        level[k] = height[k];
        reached[k] = true;
        queue.push(Reverse((Key(f64::from(height[k])), k)));
    }
    while let Some(Reverse((_, k))) = queue.pop() {
        for j in grid.neighbours(k) {
            if !reached[j] {
                reached[j] = true;
                level[j] = height[j].max(level[k]);
                queue.push(Reverse((Key(f64::from(level[j])), j)));
            }
        }
    }

    // Depressions: connected land cells filled above their height.
    let low = |k: usize| sea[k] == 0 && level[k] > height[k];
    let mut depression: Vec<Option<usize>> = vec![None; n];
    let mut floors: Vec<Vec<usize>> = Vec::new();
    for start in 0..n {
        if !low(start) || depression[start].is_some() {
            continue;
        }
        let id = floors.len();
        depression[start] = Some(id);
        let mut stack = vec![start];
        let mut floor = Vec::new();
        while let Some(k) = stack.pop() {
            floor.push(k);
            for j in grid.neighbours(k) {
                if low(j) && depression[j].is_none() {
                    depression[j] = Some(id);
                    stack.push(j);
                }
            }
        }
        floor.sort_by(|&a, &b| height[a].total_cmp(&height[b]).then(a.cmp(&b)));
        floors.push(floor);
    }

    // Catchments: follow steepest descent until a depression, the sea or a
    // flat end; heights fall strictly along the path, so it ends.
    let steepest = |k: usize| {
        grid.neighbours(k)
            .filter(|&j| height[j] < height[k])
            .max_by(|&a, &b| {
                (height[k] - height[a])
                    .total_cmp(&(height[k] - height[b]))
                    .then(b.cmp(&a))
            })
    };
    let mut target: Vec<Option<Option<usize>>> = vec![None; n];
    let mut cells: Vec<Vec<usize>> = vec![Vec::new(); floors.len()];
    for start in 0..n {
        let mut path = Vec::new();
        let mut k = start;
        let end = loop {
            if let Some(t) = target[k] {
                break t;
            }
            path.push(k);
            if sea[k] != 0 {
                break None;
            }
            if depression[k].is_some() {
                break depression[k];
            }
            match steepest(k) {
                Some(j) => k = j,
                None => break None,
            }
        };
        for &p in &path {
            target[p] = Some(end);
        }
        if let Some(d) = end {
            cells[d].push(start);
        }
    }
    cells
        .into_iter()
        .zip(floors)
        .map(|(cells, floor)| Basin { cells, floor })
        .collect()
}

/// The lake of a basin that holds its water, in the same unit as the grid's
/// areas: `None` when the basin overflows, because it is not drier than its
/// rain (`lake_share` of the area means of the annual `precipitation_mm`
/// and `pet_mm`), or because the lake would cover more than its floor and
/// spill over its rim.
fn lake(grid: &Grid, basin: &Basin, precipitation_mm: &[f32], pet_mm: &[f32]) -> Option<f64> {
    let total: f64 = basin.cells.iter().map(|&k| grid.area(k)).sum();
    let mean = |v: &[f32]| {
        basin
            .cells
            .iter()
            .map(|&k| grid.area(k) * f64::from(v[k]))
            .sum::<f64>()
            / total
    };
    let lake = lake_share(RUNOFF_SHARE, mean(precipitation_mm), mean(pet_mm))? * total;
    (lake <= basin.floor.iter().map(|&k| grid.area(k)).sum::<f64>()).then_some(lake)
}

/// Which basins hold their water (one flag per basin of `basins`): those
/// drier than their rain whose lake fits their floor, so that the water
/// reaches no sea. The other basins overflow. Annual totals in mm.
///
/// # Panics
///
/// Panics when `precipitation_mm` or `pet_mm` does not hold one value per
/// cell.
pub fn closed(
    grid: &Grid,
    basins: &[Basin],
    precipitation_mm: &[f32],
    pet_mm: &[f32],
) -> Vec<bool> {
    let n = grid.cell_count();
    assert_eq!(precipitation_mm.len(), n, "one precipitation per cell");
    assert_eq!(pet_mm.len(), n, "one evaporation per cell");
    basins
        .iter()
        .map(|b| lake(grid, b, precipitation_mm, pet_mm).is_some())
        .collect()
}

/// Which cells hold salt: in each basin that holds its water ([`closed`]),
/// the floor's lowest cells as long as their area stays within the lake's
/// share of the basin's area.
///
/// # Panics
///
/// Panics when `precipitation_mm` or `pet_mm` does not hold one value per
/// cell.
pub fn salt(grid: &Grid, basins: &[Basin], precipitation_mm: &[f32], pet_mm: &[f32]) -> Vec<bool> {
    let n = grid.cell_count();
    assert_eq!(precipitation_mm.len(), n, "one precipitation per cell");
    assert_eq!(pet_mm.len(), n, "one evaporation per cell");
    let mut salt = vec![false; n];
    for basin in basins {
        let Some(lake) = lake(grid, basin, precipitation_mm, pet_mm) else {
            continue;
        };
        let mut covered = 0.0;
        for &k in &basin.floor {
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
