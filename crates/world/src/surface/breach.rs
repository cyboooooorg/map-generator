//! The end of an overflowing lake: its basin fills with sediment and its
//! outlet wears down until no depression is left (García-Castellanos
//! 2006), at the least total change of height (Soille 2004a).
//!
//! Reference: `docs/science/erosion.md`, "In the app"; Wiki study 92.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::Drainage;
use super::drainage::{Around, total_order};

/// Each cell's back-link: the neighbour the priority-flood from the sea
/// reached it from, `u32::MAX` on the sea and where not reached. Followed
/// from a pit, the links lead down the flood's path to the sea (Soille,
/// Vogt & Colombo 2003; Lindsay 2016, "Algorithm description").
fn links(around: &Around, height: &[f32], sea: &[u8]) -> Vec<u32> {
    let n = height.len();
    let mut level = vec![f32::INFINITY; n];
    let mut from = vec![u32::MAX; n];
    let mut reached = vec![false; n];
    let mut queue = BinaryHeap::new();
    let key = |level: f32, k: usize| Reverse(u64::from(total_order(level)) << 32 | k as u64);
    for k in (0..n).filter(|&k| sea[k] != 0) {
        level[k] = height[k];
        reached[k] = true;
        queue.push(key(height[k], k));
    }
    while let Some(Reverse(entry)) = queue.pop() {
        let k = (entry & u64::from(u32::MAX)) as usize;
        for (j, _) in around.of(k) {
            if !reached[j] {
                reached[j] = true;
                from[j] = k as u32;
                level[j] = height[j].max(level[k]);
                queue.push(key(level[j], j));
            }
        }
    }
    from
}

/// One depression's floor heights, lowest first, with the prefix sums of
/// their areas and of area times height: the volume that filling it to a
/// level takes.
struct Floor {
    heights: Vec<f64>,
    areas: Vec<f64>,
    moments: Vec<f64>,
}

impl Floor {
    fn new(floor: &[usize], height: &[f64], area: &[f64]) -> Floor {
        let mut cells: Vec<(f64, f64)> = floor.iter().map(|&k| (height[k], area[k])).collect();
        cells.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut areas, mut moments) = (vec![0.0], vec![0.0]);
        let (mut area, mut moment) = (0.0, 0.0);
        for &(h, a) in &cells {
            area += a;
            moment += a * h;
            areas.push(area);
            moments.push(moment);
        }
        Floor {
            heights: cells.iter().map(|c| c.0).collect(),
            areas,
            moments,
        }
    }

    /// The volume (m³) that raising every floor cell under `level` to it
    /// takes.
    fn fill(&self, level: f64) -> f64 {
        let i = self.heights.partition_point(|&h| h < level);
        self.areas[i] * level - self.moments[i]
    }
}

/// The volume (m³) that lowering the outlet path `path` to `level` cuts,
/// and the area that cut spans: the path's cells above `level`, up to the
/// first cell off the floor already under it, where the water runs on.
fn cut(path: &[(usize, bool)], level: f64, height: &[f64], area: &[f64]) -> (f64, f64) {
    let (mut volume, mut span) = (0.0, 0.0);
    for &(k, on_floor) in path {
        if !on_floor && height[k] < level {
            break;
        }
        if height[k] > level {
            volume += (height[k] - level) * area[k];
            span += area[k];
        }
    }
    (volume, span)
}

/// The level, between the pit's height `low` and the spill level `spill`,
/// that ends the depression at the least total change of height: the
/// volume filled under it plus the volume cut above it along the outlet
/// path (Soille 2004a: "the cost ... is the sum of the absolute values of
/// the elevation differences"). Filling to the spill (no cut) and
/// cutting to the pit (no fill) are the two ends.
fn best_level(
    floor: &Floor,
    path: &[(usize, bool)],
    low: f64,
    spill: f64,
    height: &[f64],
    area: &[f64],
) -> f64 {
    let mut marks: Vec<f64> = path
        .iter()
        .map(|&(k, _)| height[k])
        .filter(|&h| h > low && h < spill)
        .collect();
    marks.push(low);
    marks.push(spill);
    marks.sort_by(f64::total_cmp);
    marks.dedup();
    let cost = |level: f64| floor.fill(level) + cut(path, level, height, area).0;
    let mut best = (cost(spill), spill);
    for pair in marks.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mut candidates = vec![a];
        // Between two path heights the cut falls at a fixed rate: the
        // optimum is where the fill's rate, the floor's area under the
        // level, reaches it, at a floor height.
        let rate = cut(path, 0.5 * (a + b), height, area).1;
        // `areas[i]` is the area under any level just above
        // `heights[i - 1]`: the first one to reach the cut's rate.
        let i = floor.areas.partition_point(|&s| s < rate);
        if let Some(&h) = i.checked_sub(1).and_then(|i| floor.heights.get(i))
            && h > a
            && h < b
        {
            candidates.push(h);
        }
        for level in candidates {
            let c = cost(level);
            if c < best.0 {
                best = (c, level);
            }
        }
    }
    best.1
}

/// Depression `d`'s outlet path from its pit `pit`, down the back-links
/// `from`: each cell with whether it is on `d`'s floor, up to the first
/// cell off the floor lower than the pit. Also the height of the cell the
/// path ends on, which the breach never lowers: the sea floor, or another
/// depression's floor, whose water balance decides it (a closed one keeps
/// its floor); minus infinity when neither is reached. No level goes
/// under it.
fn outlet(
    from: &[u32],
    drainage: &Drainage,
    sea: &[u8],
    height: &[f64],
    d: usize,
    pit: usize,
) -> (Vec<(usize, bool)>, f64) {
    let mut path = Vec::new();
    let mut k = pit;
    while from[k] != u32::MAX {
        let j = from[k] as usize;
        if sea[j] != 0 || drainage.depression(j).is_some_and(|e| e != d) {
            return (path, height[j]);
        }
        k = j;
        let on_floor = drainage.depression(k) == Some(d);
        path.push((k, on_floor));
        if !on_floor && height[k] < height[pit] {
            break;
        }
    }
    (path, f64::NEG_INFINITY)
}

/// Ends each depression of `drainage` that `overflowing` marks (an open
/// lake, whose water runs on): it fills to the level [`best_level`]
/// chooses, and the cells along its outlet path above that level are cut
/// down to it, a flat the drainage then resolves. A depression that holds
/// its lake keeps its floor: evaporation closes it (García-Castellanos
/// 2006). `single` is `height` in single precision, as `drainage` read
/// it. Returns whether a height changed.
///
/// # Panics
///
/// Panics when `overflowing` does not hold one flag per floor, or
/// `height`, `single`, `area` or `sea` one value per cell.
pub(super) fn breach(
    around: &Around,
    drainage: &Drainage,
    overflowing: &[bool],
    area: &[f64],
    single: &[f32],
    height: &mut [f64],
    sea: &[u8],
) -> bool {
    let floors = drainage.floors();
    assert_eq!(overflowing.len(), floors.len(), "one flag per floor");
    let level = drainage.level();
    let from = links(around, single, sea);
    let mut changed = false;
    for (d, floor) in floors.iter().enumerate().filter(|(d, _)| overflowing[*d]) {
        let pit = floor[0];
        let (low, spill) = (height[pit], f64::from(level[pit]));
        let (path, end) = outlet(&from, drainage, sea, height, d, pit);
        let low = low.max(end).min(spill);
        let shape = Floor::new(floor, height, area);
        let to = best_level(&shape, &path, low, spill, height, area);
        for &k in floor {
            if height[k] < to {
                height[k] = to;
                changed = true;
            }
        }
        for &(k, on_floor) in &path {
            if !on_floor && height[k] < to {
                break;
            }
            if height[k] > to {
                height[k] = to;
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
#[path = "breach_tests.rs"]
mod tests;
