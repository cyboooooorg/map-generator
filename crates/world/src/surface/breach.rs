//! The end of an overflowing lake: its outlet wears down to its pit, or
//! to the base level when the pit is under it (García-Castellanos 2006).
//! The breach only cuts: the sediment that fills a floor is the erosion's
//! steps'.
//!
//! Reference: `docs/science/erosion.md`, "In the app"; Wiki studies 92
//! and 104.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::Drainage;
use super::drainage::{Around, total_order};
use super::erosion::base;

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

/// Depression `d`'s outlet path from its pit `pit`, down the back-links
/// `from`, up to the first cell off the floor lower than the pit, and the
/// level it is cut to: the pit's height, or that of the cell the path ends
/// on when higher, its base level ([`base`]): the sea's surface, or the
/// floor of a depression that holds its lake.
/// The path runs through the depressions that overflow: they end too.
fn outlet(
    from: &[u32],
    drainage: &Drainage,
    overflowing: &[bool],
    sea: &[u8],
    height: &[f64],
    d: usize,
    pit: usize,
) -> (Vec<usize>, f64) {
    let mut path = Vec::new();
    let mut k = pit;
    while from[k] != u32::MAX {
        k = from[k] as usize;
        let floor = drainage.depression(k);
        if sea[k] != 0 || floor.is_some_and(|e| !overflowing[e]) {
            return (path, height[pit].max(base(height, sea, k)));
        }
        path.push(k);
        if floor != Some(d) && height[k] < height[pit] {
            break;
        }
    }
    (path, height[pit])
}

/// Cuts the outlet of each depression of `drainage` that `overflowing`
/// marks (an open lake, whose water runs on): the cells along its outlet
/// path above the level [`outlet`] gives are lowered to it, a flat the
/// drainage then resolves. No cell is raised: a floor under its base level
/// stays a depression, for the sediment to fill (#1468). A depression that
/// holds its lake keeps its rim: evaporation closes it (García-Castellanos
/// 2006). `single` is `height` in single precision, as `drainage` read
/// it. Returns whether a height changed.
///
/// # Panics
///
/// Panics when `overflowing` does not hold one flag per floor, or
/// `height`, `single` or `sea` one value per cell.
pub(super) fn breach(
    around: &Around,
    drainage: &Drainage,
    overflowing: &[bool],
    single: &[f32],
    height: &mut [f64],
    sea: &[u8],
) -> bool {
    let floors = drainage.floors();
    assert_eq!(overflowing.len(), floors.len(), "one flag per floor");
    let from = links(around, single, sea);
    let mut changed = false;
    for (d, floor) in floors.iter().enumerate().filter(|(d, _)| overflowing[*d]) {
        let (path, level) = outlet(&from, drainage, overflowing, sea, height, d, floor[0]);
        for k in path {
            if height[k] > level {
                height[k] = level;
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
#[path = "breach_tests.rs"]
mod tests;
