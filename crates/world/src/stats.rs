//! Area-weighted statistics and distances over the grid.

use crate::grid::Grid;
use rayon::prelude::*;
use science::units::Metre;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The value below which `share` of the sphere's area lies: `share` 0 is
/// the minimum, 1 the maximum. Cells are weighted by their solid angle.
///
/// # Panics
///
/// Panics when `values` does not hold one value per cell.
pub fn area_quantile(grid: &Grid, values: &[f32], share: f64) -> f32 {
    assert_eq!(values.len(), grid.cell_count(), "one value per cell");
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| values[a].total_cmp(&values[b]));
    let total: f64 = (0..values.len()).map(|k| grid.area(k)).sum();
    let target = share.clamp(0.0, 1.0) * total;
    let mut below = 0.0;
    for &k in &order {
        below += grid.area(k);
        if below >= target {
            return values[k];
        }
    }
    values[*order.last().expect("a grid has cells")]
}

/// The value at which the largest connected set of cells at or under it
/// covers `share` of the sphere, through the grid's neighbours. The set
/// grows by jumps, where two of them meet: where no value gives `share`,
/// the one whose area is nearest, the higher of two as near (#773; Wiki
/// study 95).
///
/// The sets grow cell by cell in the order of the values (a union-find),
/// and are read only once every cell of a same value is in.
///
/// # Panics
///
/// Panics when `values` does not hold one value per cell.
pub fn connected_quantile(grid: &Grid, values: &[f32], share: f64) -> f32 {
    assert_eq!(values.len(), grid.cell_count(), "one value per cell");
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| values[a].total_cmp(&values[b]).then(a.cmp(&b)));
    let total: f64 = (0..values.len()).map(|k| grid.area(k)).sum();
    let target = share.clamp(0.0, 1.0) * total;
    // The parent of each cell in its set, itself at the root; a cell not
    // reached yet has none.
    let mut parent = vec![usize::MAX; values.len()];
    let mut area = vec![0.0; values.len()];
    let mut largest = 0.0_f64;
    // The last value that made the largest set grow, and its area.
    let mut under: Option<(f32, f64)> = None;
    for same in order.chunk_by(|&a, &b| values[a] == values[b]) {
        for &k in same {
            parent[k] = k;
            area[k] = grid.area(k);
            let mut root = k;
            for j in grid.neighbours(k) {
                if parent[j] == usize::MAX {
                    continue;
                }
                let other = set_root(&mut parent, j);
                if other != root {
                    let (big, small) = if area[other] > area[root] {
                        (other, root)
                    } else {
                        (root, other)
                    };
                    parent[small] = big;
                    area[big] += area[small];
                    root = big;
                }
            }
            largest = largest.max(area[root]);
        }
        let value = values[same[0]];
        if largest >= target {
            return match under {
                Some((low, reached)) if target - reached < largest - target => low,
                _ => value,
            };
        }
        if under.is_none_or(|(_, reached)| largest > reached) {
            under = Some((value, largest));
        }
    }
    values[*order.last().expect("a grid has cells")]
}

/// The root of cell `k`'s set, halving the path to it on the way.
fn set_root(parent: &mut [usize], mut k: usize) -> usize {
    while parent[k] != k {
        parent[k] = parent[parent[k]];
        k = parent[k];
    }
    k
}

/// The mean of `values` weighted by cell area.
///
/// # Panics
///
/// Panics when `values` does not hold one value per cell.
pub fn area_mean(grid: &Grid, values: &[f32]) -> f32 {
    assert_eq!(values.len(), grid.cell_count(), "one value per cell");
    let (sum, total) = values
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(s, t), (k, &v)| {
            let a = grid.area(k);
            (s + a * f64::from(v), t + a)
        });
    (sum / total) as f32
}

/// A distance as a totally ordered key for the priority queue.
#[derive(PartialEq)]
pub(crate) struct Key(pub(crate) f64);

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// The centre of every cell on the unit sphere, by cell index: the table
/// [`distance_to_from`] reads. One world's relief makes about 30 capped
/// searches that together visit each cell several times, so it maps the
/// cells once (two `tan`, a square root each) and shares the table (#1191).
#[must_use]
pub fn cell_points(grid: &Grid) -> Vec<[f64; 3]> {
    (0..grid.cell_count())
        .into_par_iter()
        .map(|k| grid.point(k))
        .collect()
}

/// Great-circle distance, in metres, from each cell to the nearest source
/// cell: a multi-source Dijkstra over the neighbours, each edge being the
/// arc between the two cell centres on a sphere of `radius`. Cells that no
/// source reaches (no source at all, or farther than `reach` when one is
/// given: the pass stops expanding there) are infinite. It maps the cells
/// first; a caller that makes many searches on one grid calls
/// [`distance_to_from`] with one [`cell_points`] table instead.
///
/// # Panics
///
/// Panics when `sources` does not hold one flag per cell.
pub fn distance_to(grid: &Grid, radius: Metre, sources: &[bool], reach: Option<Metre>) -> Vec<f32> {
    distance_to_from(grid, &cell_points(grid), radius, sources, reach)
}

/// [`distance_to`] on the cell centres `points` of `grid` ([`cell_points`]).
///
/// # Panics
///
/// Panics when `sources` or `points` does not hold one entry per cell.
pub fn distance_to_from(
    grid: &Grid,
    points: &[[f64; 3]],
    radius: Metre,
    sources: &[bool],
    reach: Option<Metre>,
) -> Vec<f32> {
    assert_eq!(sources.len(), grid.cell_count(), "one flag per cell");
    assert_eq!(points.len(), grid.cell_count(), "one point per cell");
    let reach = reach.map_or(f64::INFINITY, |r| r.0);
    let mut best = vec![f64::INFINITY; sources.len()];
    let mut queue = BinaryHeap::new();
    for (k, _) in sources.iter().enumerate().filter(|(_, s)| **s) {
        best[k] = 0.0;
        queue.push(Reverse((Key(0.0), k)));
    }
    while let Some(Reverse((Key(d), k))) = queue.pop() {
        if d > best[k] {
            continue;
        }
        let p = points[k];
        for j in grid.neighbours(k) {
            let q = points[j];
            let cos: f64 = p.iter().zip(q).map(|(a, b)| a * b).sum();
            let edge = radius.0 * cos.clamp(-1.0, 1.0).acos();
            if d + edge <= reach && d + edge < best[j] {
                best[j] = d + edge;
                queue.push(Reverse((Key(d + edge), j)));
            }
        }
    }
    best.into_iter().map(|d| d as f32).collect()
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
