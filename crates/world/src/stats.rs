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
/// With `held` (1 on the cells of a sea already laid), the set followed is
/// the one that holds the largest area of those cells, not the largest of
/// all: a sea stays in its basin when a rival one outgrows it (#1468).
///
/// The sets grow cell by cell in the order of the values (a union-find),
/// and are read only once every cell of a same value is in.
///
/// # Panics
///
/// Panics when `values`, or `held`, does not hold one value per cell.
pub fn connected_quantile(grid: &Grid, values: &[f32], share: f64, held: Option<&[u8]>) -> f32 {
    assert_eq!(values.len(), grid.cell_count(), "one value per cell");
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| values[a].total_cmp(&values[b]).then(a.cmp(&b)));
    let total: f64 = (0..values.len()).map(|k| grid.area(k)).sum();
    let target = share.clamp(0.0, 1.0) * total;
    let mut sets = Sets::new(held_areas(grid, held));
    let mut first = order[0];
    // The value under which the first set covered the most, and its area.
    let mut under: Option<(f32, f64)> = None;
    for same in order.chunk_by(|&a, &b| values[a] == values[b]) {
        for &k in same {
            let root = sets.add(grid, values, k);
            // The first set may have been absorbed since.
            first = set_root(&mut sets.parent, first);
            if sets.held[root] > sets.held[first] {
                first = root;
            }
        }
        if sets.held[first] == 0.0 {
            continue;
        }
        let (value, area) = (values[same[0]], sets.area[first]);
        if area >= target {
            return match under {
                Some((low, reached)) if target - reached < area - target => low,
                _ => value,
            };
        }
        if under.is_none_or(|(_, reached)| area > reached) {
            under = Some((value, area));
        }
    }
    values[*order.last().expect("a grid has cells")]
}

/// The level at which the largest connected set of cells under it holds
/// a liquid that would stand `depth` deep over the whole sphere (in the
/// unit of `values`): option D of Wiki study 95 (#773). Between two cells'
/// values the set keeps its cells and its volume grows with the level;
/// where a sill drowns the volume jumps up, and where a broad shallow set
/// overtakes a deep one it falls, so no level may hold what is asked: the
/// nearest volume is taken, at the sill or just under the value that ends
/// the fullest set before it. Above the highest cell the level rises
/// without a bound.
///
/// # Panics
///
/// Panics when `values` does not hold one value per cell.
pub fn connected_fill(grid: &Grid, values: &[f32], depth: f64) -> f32 {
    assert_eq!(values.len(), grid.cell_count(), "one value per cell");
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| values[a].total_cmp(&values[b]).then(a.cmp(&b)));
    let target = depth * (0..values.len()).map(|k| grid.area(k)).sum::<f64>();
    let mut sets = Sets::new(held_areas(grid, None));
    let mut largest = order[0];
    // The largest volume held so far, and its level.
    let mut under = (0.0, values[order[0]]);
    let mut groups = order.chunk_by(|&a, &b| values[a] == values[b]).peekable();
    while let Some(same) = groups.next() {
        for &k in same {
            let root = sets.add(grid, values, k);
            // A set that absorbs the largest is larger still.
            if sets.area[root] > sets.area[largest] {
                largest = root;
            }
        }
        let value = values[same[0]];
        let (area, sum) = (sets.area[largest], sets.sum[largest]);
        let volume = |level: f32| f64::from(level) * area - sum;
        if volume(value) >= target {
            return if target - under.0 < volume(value) - target {
                under.1
            } else {
                value
            };
        }
        let level = ((target + sum) / area) as f32;
        let Some(next) = groups.peek().map(|same| values[same[0]]) else {
            return level;
        };
        if level < next {
            return level;
        }
        if volume(next) > under.0 {
            under = (volume(next), next.next_down());
        }
    }
    unreachable!("the last group returns")
}

/// The connected sets of the cells `inside` holds for, through the grid's
/// neighbours, in the order of their lowest cell, which comes first.
pub(crate) fn connected_sets(
    grid: &Grid,
    inside: impl Fn(usize) -> bool,
) -> impl Iterator<Item = Vec<usize>> {
    let mut seen = vec![false; grid.cell_count()];
    (0..grid.cell_count()).filter_map(move |start| {
        if seen[start] || !inside(start) {
            return None;
        }
        seen[start] = true;
        let mut set = vec![start];
        let mut next = 0;
        while next < set.len() {
            for k in grid.neighbours(set[next]) {
                if !seen[k] && inside(k) {
                    seen[k] = true;
                    set.push(k);
                }
            }
            next += 1;
        }
        Some(set)
    })
}

/// The area each cell counts for when sets are ranked: its own on the
/// cells of `held` (every cell without one), 0 elsewhere.
///
/// # Panics
///
/// Panics when `held` does not hold one value per cell.
pub fn held_areas(grid: &Grid, held: Option<&[u8]>) -> Vec<f64> {
    assert!(
        held.is_none_or(|held| held.len() == grid.cell_count()),
        "one value per cell"
    );
    (0..grid.cell_count())
        .map(|k| match held {
            Some(held) if held[k] == 0 => 0.0,
            _ => grid.area(k),
        })
        .collect()
}

/// The connected sets of the cells added so far, grown cell by cell (a
/// union-find).
struct Sets {
    /// The parent of each cell in its set, itself at the root; a cell not
    /// added yet has none (`usize::MAX`).
    parent: Vec<usize>,
    /// At a root, its set's area.
    area: Vec<f64>,
    /// At a root, the area its set is ranked by ([`held_areas`]).
    held: Vec<f64>,
    /// At a root, the sum of area times value over its set.
    sum: Vec<f64>,
}

impl Sets {
    fn new(held: Vec<f64>) -> Sets {
        let cells = held.len();
        Sets {
            parent: vec![usize::MAX; cells],
            area: vec![0.0; cells],
            held,
            sum: vec![0.0; cells],
        }
    }

    /// Adds cell `k`, joins the sets of its neighbours, and gives the
    /// root of its set.
    fn add(&mut self, grid: &Grid, values: &[f32], k: usize) -> usize {
        self.parent[k] = k;
        self.area[k] = grid.area(k);
        self.sum[k] = grid.area(k) * f64::from(values[k]);
        let mut root = k;
        for j in grid.neighbours(k) {
            if self.parent[j] == usize::MAX {
                continue;
            }
            let other = set_root(&mut self.parent, j);
            if other != root {
                let (big, small) = if self.area[other] > self.area[root] {
                    (other, root)
                } else {
                    (root, other)
                };
                self.parent[small] = big;
                self.area[big] += self.area[small];
                self.held[big] += self.held[small];
                self.sum[big] += self.sum[small];
                root = big;
            }
        }
        root
    }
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
    let start = |&s: &bool| if s { 0.0 } else { f64::INFINITY };
    shortest(
        grid,
        points,
        radius,
        sources.iter().map(start).collect(),
        reach,
    )
}

/// The field that fades from the cells of `values` (0 or more) over the
/// length `length`: on each cell, the largest over the cells `s` of
/// `values[s] · e^(−d/length)`, `d` the great-circle distance to `s`. It
/// is continuous, also between two coasts, where the value of the nearest
/// cell would jump. It is the search of [`distance_to`] with each cell
/// starting at `−length · ln(value)`.
pub fn faded_from(
    grid: &Grid,
    points: &[[f64; 3]],
    radius: Metre,
    values: impl Iterator<Item = f32>,
    length: Metre,
) -> Vec<f32> {
    let start = values.map(|v| -length.0 * f64::from(v).ln()).collect();
    shortest(grid, points, radius, start, None)
        .into_iter()
        .map(|d| (-f64::from(d) / length.0).exp() as f32)
        .collect()
}

/// The least of `best[s]` plus the distance to `s`, over the cells `s`:
/// the search of [`distance_to_from`] and [`faded_from`].
fn shortest(
    grid: &Grid,
    points: &[[f64; 3]],
    radius: Metre,
    mut best: Vec<f64>,
    reach: Option<Metre>,
) -> Vec<f32> {
    let reach = reach.map_or(f64::INFINITY, |r| r.0);
    let mut queue = BinaryHeap::new();
    for (k, &d) in best.iter().enumerate().filter(|(_, d)| d.is_finite()) {
        queue.push(Reverse((Key(d), k)));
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
