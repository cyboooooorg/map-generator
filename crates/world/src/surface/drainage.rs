//! Where the water of the land runs: the depressions filled to their
//! spill level, the flats resolved towards their outlets, each cell's
//! water split between its lower neighbours, and the sums carried down
//! in a fixed order.
//!
//! Reference: `docs/science/rivers-and-lakes.md`, "Routing: many
//! directions, weighted by slope", "Pits and flats" and "In the app".

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use rayon::prelude::*;

use crate::grid::Grid;
use crate::stats::{Key, cell_points};

/// Source: the exponent of Freeman's (1991) multiple-flow-direction
/// partition, `f_j = S_j^p / Σ S^p` over the lower neighbours, 1.1, which
/// Freeman chose to minimise the grid's directional bias on an outward
/// cone (read at second hand: Prescott et al. 2025, ESurf 13, 239, eq. 6
/// and p. 240; RichDEM's "Flow Metrics"; Qin et al. 2007, IJGIS 21, 443,
/// p. 448).
pub const FREEMAN_EXPONENT: f64 = 1.1;

/// Source: the weight of the gradient towards lower terrain on a flat
/// against the one away from higher terrain, twice (Barnes, Lehman &
/// Mulla 2014a, Computers & Geosciences 62, 128, Fig. 3 caption: "By
/// giving the gradient towards lower terrain twice the weight as the
/// gradient away from higher terrain, all ambiguities are eliminated and
/// convergent flow patterns produced").
const TOWARDS_LOWER_WEIGHT: f64 = 2.0;

/// The drainage of a height map whose sea cells are the only outlets.
#[derive(Clone, Debug)]
pub struct Drainage<'a> {
    /// Each cell's neighbours and the angles to them.
    around: Cow<'a, Around>,
    sea: &'a [u8],
    /// The filled level of each cell.
    level: Vec<f32>,
    /// The flat gradient: 0 off the flats, above 0 on them, falling
    /// towards their outlets.
    mask: Vec<f32>,
    /// Every cell, upstream first: filled level descending, ties by the
    /// flat gradient descending, then index.
    order: Vec<u32>,
    depressions: Depressions,
    /// Each cell's [`Drainage::shares`], computed once and laid out in
    /// `order`: the cell at place `i` has `routes[offsets[i]..offsets[i +
    /// 1]]` (the passes that carry water down read them many times, in
    /// that order, #635, #1359).
    offsets: Vec<u32>,
    routes: Vec<(u32, f64)>,
    /// The places in `order` where [`Drainage::accumulate`] has work: a
    /// cell off the floors with a route, or a floor's last cell. The
    /// others add nothing (#1359).
    busy: Vec<u32>,
    /// Each cell's place in `order`.
    rank: Vec<u32>,
    /// The depression whose floor's last cell in `order` is at each
    /// place, `u32::MAX` elsewhere.
    last: Vec<u32>,
    /// Each floor's cells in `order`, and each floor cell's place among
    /// them (`u32::MAX` off the floors).
    by_rank: Vec<Vec<u32>>,
    slot: Vec<u32>,
}

/// The filled level of each cell of a height map whose sea cells (`sea`
/// non-zero) are the only outlets.
///
/// Priority-flood (Barnes, Lehman & Mulla 2014b, "Priority-flood: An
/// optimal depression-filling and watershed-labeling algorithm for
/// digital elevation models", arXiv 1511.04463): every sea cell seeds a
/// priority queue at its height; the lowest cell is taken out (ties by
/// index) and each neighbour not yet reached gets the filled level
/// `W = max(h, W of the cell it was reached from)`. No epsilon: the flats
/// it leaves are resolved by the flat gradient. Infinite everywhere
/// without sea.
pub(crate) fn fill(around: &Around, height: &[f32], sea: &[u8]) -> Vec<f32> {
    let n = height.len();
    let mut level = vec![f32::INFINITY; n];
    let mut reached = vec![false; n];
    let mut queue = BinaryHeap::new();
    // The heap's key: the level's bits in their total order, then the
    // cell, one integer (the same order as the level, ties by index).
    let key = |level: f32, k: usize| Reverse(u64::from(total_order(level)) << 32 | k as u64);
    for k in (0..n).filter(|&k| sea[k] != 0) {
        level[k] = height[k];
        reached[k] = true;
        queue.push(key(height[k], k));
    }
    // A cell at or under the level it is reached from goes to a plain
    // queue, taken before the heap: its level is that of the cell it was
    // reached from, at most the heap's lowest (Barnes, Lehman & Mulla
    // 2014b, the improved Priority-Flood). The filled levels are the
    // same as by the heap alone, fewer cells passing through it.
    let mut pit = VecDeque::new();
    loop {
        let k = match pit.pop_front() {
            Some(k) => k,
            None => match queue.pop() {
                Some(Reverse(entry)) => (entry & u64::from(u32::MAX)) as usize,
                None => break,
            },
        };
        for (j, _) in around.of(k) {
            if !reached[j] {
                reached[j] = true;
                if height[j] <= level[k] {
                    level[j] = level[k];
                    pit.push_back(j);
                } else {
                    level[j] = height[j];
                    queue.push(key(level[j], j));
                }
            }
        }
    }
    level
}

/// The depressions of a height map, without the routing of its water: what
/// the breach reads, at a fraction of a [`Drainage`]'s cost (#1582).
#[derive(Clone, Debug)]
pub(super) struct Depressions {
    /// The depression each cell's floor belongs to, if any.
    depression: Vec<Option<u32>>,
    floors: Vec<Vec<usize>>,
}

impl Depressions {
    /// The depressions of `height` with the sea cells of `sea` (non-zero)
    /// as its outlets, as [`Drainage::with`] finds them.
    pub(super) fn of(around: &Around, height: &[f32], sea: &[u8]) -> Depressions {
        Depressions::under(around, height, sea, &fill(around, height, sea))
    }

    /// The depressions under the filled `level` ([`fill`]): the connected
    /// land cells filled above their height.
    fn under(around: &Around, height: &[f32], sea: &[u8], level: &[f32]) -> Depressions {
        let n = height.len();
        let low = |k: usize| sea[k] == 0 && level[k] > height[k];
        let mut depression: Vec<Option<u32>> = vec![None; n];
        let mut floors: Vec<Vec<usize>> = Vec::new();
        for start in 0..n {
            if !low(start) || depression[start].is_some() {
                continue;
            }
            let id = floors.len() as u32;
            depression[start] = Some(id);
            let mut stack = vec![start];
            let mut floor = Vec::new();
            while let Some(k) = stack.pop() {
                floor.push(k);
                for (j, _) in around.of(k) {
                    if low(j) && depression[j].is_none() {
                        depression[j] = Some(id);
                        stack.push(j);
                    }
                }
            }
            floor.sort_by(|&a, &b| height[a].total_cmp(&height[b]).then(a.cmp(&b)));
            floors.push(floor);
        }
        Depressions { depression, floors }
    }

    /// The floors, each lowest first, ties by index.
    pub(super) fn floors(&self) -> &[Vec<usize>] {
        &self.floors
    }

    /// The depression whose floor holds cell `k`, if any.
    pub(super) fn at(&self, k: usize) -> Option<usize> {
        self.depression[k].map(|d| d as usize)
    }
}

/// The bits of `x` as an integer in [`f32::total_cmp`]'s order.
pub(super) fn total_order(x: f32) -> u32 {
    let bits = x.to_bits();
    if bits >> 31 == 1 {
        !bits
    } else {
        bits | 1 << 31
    }
}

/// The distinct neighbours of `k`, without `k` (a cube corner repeats one).
fn around(grid: &Grid, k: usize) -> impl Iterator<Item = usize> {
    let mut seen = [usize::MAX; 8];
    let mut count = 0;
    for j in grid.neighbours(k) {
        if j != k && !seen[..count].contains(&j) {
            seen[count] = j;
            count += 1;
        }
    }
    seen.into_iter().take(count)
}

/// Each cell's distinct neighbours ([`around`], in its order) and the
/// angle to each ([`angle`]), computed once for a grid: the drainage of
/// each erosion step reads the same (#1359).
#[derive(Clone, Debug)]
pub struct Around(Vec<Neighbours>);

/// A cell's first `count` neighbours and the angle to each.
#[derive(Clone, Copy, Debug)]
struct Neighbours {
    count: u8,
    cells: [u32; 8],
    angles: [f64; 8],
}

impl Around {
    /// The neighbours of every cell of `grid`.
    pub fn new(grid: &Grid) -> Around {
        let points = cell_points(grid);
        let cells = (0..grid.cell_count())
            .into_par_iter()
            .map(|k| {
                let mut out = Neighbours {
                    count: 0,
                    cells: [0; 8],
                    angles: [0.0; 8],
                };
                for (slot, j) in around(grid, k).enumerate() {
                    out.cells[slot] = j as u32;
                    out.angles[slot] = angle(&points, k, j);
                    out.count += 1;
                }
                out
            })
            .collect();
        Around(cells)
    }

    /// The neighbours of cell `k` with the angle to each.
    pub(super) fn of(&self, k: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        let Neighbours {
            count,
            cells,
            angles,
        } = &self.0[k];
        let count = usize::from(*count);
        cells[..count]
            .iter()
            .zip(&angles[..count])
            .map(|(&j, &a)| (j as usize, a))
    }
}

/// The shortest distance (radians, along neighbour steps between centres)
/// over the `flat` cells from the edge `start` gives each flat cell (its
/// distance to the edge's nearest cell, infinite when it is not on the
/// edge); infinite where not reached.
fn distances(around: &Around, flat: &[bool], start: impl Fn(usize) -> f64) -> Vec<f64> {
    let mut distance = vec![f64::INFINITY; flat.len()];
    let mut queue = BinaryHeap::new();
    for k in (0..flat.len()).filter(|&k| flat[k]) {
        distance[k] = start(k);
        if distance[k].is_finite() {
            queue.push(Reverse((Key(distance[k]), k)));
        }
    }
    while let Some(Reverse((Key(d), k))) = queue.pop() {
        if d > distance[k] {
            continue;
        }
        for (j, a) in around.of(k).filter(|&(j, _)| flat[j]) {
            let next = d + a;
            if next < distance[j] {
                distance[j] = next;
                queue.push(Reverse((Key(next), j)));
            }
        }
    }
    distance
}

/// The angle between the centres `points` of cells `a` and `b`, radians.
fn angle(points: &[[f64; 3]], a: usize, b: usize) -> f64 {
    let (p, q) = (points[a], points[b]);
    let cross = [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ];
    let sin = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    sin.atan2(p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
}

impl<'a> Drainage<'a> {
    /// The drainage of `height` with the sea cells of `sea` (non-zero) as
    /// its outlets; `None` without sea.
    ///
    /// - Fill: [`fill`]'s priority-flood. A depression is a connected set
    ///   of land cells filled above their height; its floor is those
    ///   cells, lowest first, ties by index.
    /// - Flats: a land cell with no neighbour below its filled level is
    ///   flat. Barnes, Lehman & Mulla 2014a ("An efficient assignment of
    ///   drainage direction over flat surfaces in raster digital
    ///   elevation models"): a distance `t` across the flat from its
    ///   lower edge (the cells off it at its level, its outlets), and one
    ///   `a` from its higher edge (the cells above it), inverted within
    ///   each flat against its largest `A`; the gradient is
    ///   `2 t + (A - a)` (no `A - a` on a flat with no higher edge).
    ///   Barnes counts both in hops of a breadth-first search; here they
    ///   are great-circle steps between centres (a shortest-path search),
    ///   because hop counts leave the diagonals of a flat with one lower
    ///   neighbour each, the straight lines of #408. Heights are left as
    ///   they are.
    ///
    /// # Panics
    ///
    /// Panics when `height` or `sea` does not hold one value per cell.
    pub fn new(grid: &Grid, height: &[f32], sea: &'a [u8]) -> Option<Drainage<'a>> {
        if sea.iter().all(|&s| s == 0) {
            return None;
        }
        Drainage::build(Cow::Owned(Around::new(grid)), height, sea)
    }

    /// [`Drainage::new`] on the neighbours `around` of its grid, computed
    /// once for several drainages.
    ///
    /// # Panics
    ///
    /// As [`Drainage::new`].
    pub(crate) fn with(around: &'a Around, height: &[f32], sea: &'a [u8]) -> Option<Drainage<'a>> {
        Drainage::build(Cow::Borrowed(around), height, sea)
    }

    fn build(around: Cow<'a, Around>, height: &[f32], sea: &'a [u8]) -> Option<Drainage<'a>> {
        let n = around.0.len();
        assert_eq!(height.len(), n, "one height per cell");
        assert_eq!(sea.len(), n, "one sea flag per cell");
        if sea.iter().all(|&s| s == 0) {
            return None;
        }
        let level = fill(&around, height, sea);
        let depressions = Depressions::under(&around, height, sea, &level);

        // Flats. Two neighbouring flat cells share their level, so the
        // searches stay on one flat by walking flat cells only.
        let flat: Vec<bool> = (0..n)
            .map(|k| sea[k] == 0 && around.of(k).all(|(j, _)| level[j] >= level[k]))
            .collect();
        // A flat's lower edge: the cells off it at its level (its
        // outlets); its higher edge: the cells above it.
        let nearest = |k: usize, edge: &dyn Fn(usize) -> bool| {
            around
                .of(k)
                .filter(|&(j, _)| edge(j))
                .map(|(_, a)| a)
                .fold(f64::INFINITY, f64::min)
        };
        let towards = distances(&around, &flat, |k| {
            nearest(k, &|j| !flat[j] && level[j] == level[k])
        });
        let away = distances(&around, &flat, |k| nearest(k, &|j| level[j] > level[k]));
        let mut mask = vec![0.0_f32; n];
        let mut seen = vec![false; n];
        for start in (0..n).filter(|&k| flat[k]) {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let mut piece = vec![start];
            let mut i = 0;
            while i < piece.len() {
                for (j, _) in around.of(piece[i]) {
                    if flat[j] && !seen[j] {
                        seen[j] = true;
                        piece.push(j);
                    }
                }
                i += 1;
            }
            let top = piece
                .iter()
                .map(|&k| away[k])
                .filter(|a| a.is_finite())
                .fold(0.0, f64::max);
            for &k in &piece {
                let from_higher = if away[k].is_finite() {
                    top - away[k]
                } else {
                    0.0
                };
                mask[k] = (TOWARDS_LOWER_WEIGHT * towards[k] + from_higher) as f32;
            }
        }

        // One integer per cell, in the order's order: the filled level
        // descending, the flat gradient descending, then the index (the
        // keys are distinct, #1359).
        let mut keys: Vec<u128> = (0..n)
            .map(|k| {
                u128::from(!total_order(level[k])) << 96
                    | u128::from(!total_order(mask[k])) << 64
                    | k as u128
            })
            .collect();
        keys.sort_unstable();
        let order: Vec<u32> = keys.into_iter().map(|key| key as u32).collect();
        let mut drainage = Drainage {
            around,
            sea,
            level,
            mask,
            order,
            depressions,
            offsets: Vec::with_capacity(n + 1),
            routes: Vec::new(),
            busy: Vec::new(),
            rank: Vec::new(),
            last: Vec::new(),
            by_rank: Vec::new(),
            slot: Vec::new(),
        };
        let mut rank = vec![0_u32; n];
        for (i, &k) in drainage.order.iter().enumerate() {
            rank[k as usize] = i as u32;
        }
        let mut last = vec![u32::MAX; n];
        for (d, floor) in drainage.floors().iter().enumerate() {
            let r = floor
                .iter()
                .map(|&k| rank[k])
                .max()
                .expect("a floor has cells");
            last[r as usize] = d as u32;
        }
        let mut slot = vec![u32::MAX; n];
        let by_rank = drainage
            .floors()
            .iter()
            .map(|floor| {
                let mut cells: Vec<u32> = floor.iter().map(|&k| k as u32).collect();
                cells.sort_unstable_by_key(|&k| rank[k as usize]);
                for (i, &k) in cells.iter().enumerate() {
                    slot[k as usize] = i as u32;
                }
                cells
            })
            .collect();
        (drainage.rank, drainage.last) = (rank, last);
        (drainage.by_rank, drainage.slot) = (by_rank, slot);
        let (mut offsets, mut routes, mut buffer) = (vec![0_u32], Vec::new(), Vec::new());
        let mut busy = Vec::new();
        for (i, &k) in drainage.order.iter().enumerate() {
            let k = k as usize;
            drainage.compute_shares(k, &mut buffer);
            routes.extend(buffer.iter().map(|&(j, s)| (j as u32, s)));
            offsets.push(routes.len() as u32);
            let routed = drainage.depression(k).is_none() && !buffer.is_empty();
            if routed || drainage.last[i] != u32::MAX {
                busy.push(i as u32);
            }
        }
        (drainage.offsets, drainage.routes, drainage.busy) = (offsets, routes, busy);
        Some(drainage)
    }

    /// The [`Drainage::shares`] of the cell at place `i` in the order, as
    /// computed once.
    fn route(&self, i: usize) -> &[(u32, f64)] {
        &self.routes[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }

    /// Every cell, upstream first: filled level descending, ties by the
    /// flat gradient descending, then index.
    pub(super) fn order(&self) -> &[u32] {
        &self.order
    }

    /// The filled level of each cell.
    pub fn level(&self) -> &[f32] {
        &self.level
    }

    /// The depressions' floors, each lowest first, ties by index.
    pub fn floors(&self) -> &[Vec<usize>] {
        self.depressions.floors()
    }

    /// The depression whose floor holds cell `k`, if any.
    pub fn depression(&self, k: usize) -> Option<usize> {
        self.depressions.at(k)
    }

    /// The depressions alone.
    pub(super) fn into_depressions(self) -> Depressions {
        self.depressions
    }

    /// The share of cell `k`'s water each neighbour receives, into `out`
    /// (cleared first; empty on the sea): Freeman's partition,
    /// `S_j^p / Σ S^p` with `p` [`FREEMAN_EXPONENT`], over the neighbours
    /// below `k`'s filled level, `S_j` the drop over the great-circle angle
    /// between the centres; on a flat, over the neighbours at its level
    /// with a lower flat gradient, `S_j` the gradient's drop over the same
    /// angle. No contour-length factor.
    pub fn shares(&self, k: usize, out: &mut Vec<(usize, f64)>) {
        out.clear();
        let i = self.rank[k] as usize;
        out.extend(self.route(i).iter().map(|&(j, s)| (j as usize, s)));
    }

    fn compute_shares(&self, k: usize, out: &mut Vec<(usize, f64)>) {
        out.clear();
        if self.sea[k] != 0 {
            return;
        }
        let (level, mask) = (self.level[k], self.mask[k]);
        self.partition(k, out, |j| {
            if mask > 0.0 {
                (self.level[j] == level && self.mask[j] < mask)
                    .then(|| f64::from(mask) - f64::from(self.mask[j]))
            } else {
                (self.level[j] < level).then(|| f64::from(level - self.level[j]))
            }
        });
    }

    /// The share of cell `k`'s water each neighbour below it on `surface`
    /// receives, into `out` (cleared first; empty when none is below):
    /// Freeman's partition of [`Drainage::shares`] on another surface, the
    /// heights of a depression's floor, down which its water runs to its
    /// pits (Wiki study 88 § 7, #1313).
    pub(super) fn descent(&self, k: usize, surface: &[f32], out: &mut Vec<(usize, f64)>) {
        out.clear();
        let here = surface[k];
        self.partition(k, out, |j| {
            (surface[j] < here).then(|| f64::from(here - surface[j]))
        });
    }

    /// Freeman's partition over the neighbours `drop` gives a drop for:
    /// `S_j^p / Σ S^p`, `S_j` the drop over the great-circle angle.
    fn partition(
        &self,
        k: usize,
        out: &mut Vec<(usize, f64)>,
        drop: impl Fn(usize) -> Option<f64>,
    ) {
        for (j, a) in self.around.of(k) {
            if let Some(drop) = drop(j) {
                out.push((j, (drop / a).powf(FREEMAN_EXPONENT)));
            }
        }
        let total: f64 = out.iter().map(|s| s.1).sum();
        for s in out.iter_mut() {
            s.1 /= total;
        }
    }

    /// What passes through each cell: its own `source` plus what its
    /// upstream neighbours send it by their [`Drainage::shares`], carried
    /// down in the fixed order (upstream first), so the sums are the same
    /// bytes on every run.
    ///
    /// A depression's floor keeps what reaches it until the pass leaves
    /// its last cell, when no more can reach it; `passes` then gets the
    /// depression, the sum of what its floor received (its own source
    /// included) and what has passed through every cell so far, whose
    /// floor cells hold what each received, and returns the share of it
    /// the floor passes on, from 0 to 1. A floor that passes none keeps
    /// it all; one that passes a share overflows and sends that share of
    /// each of its cells' values on by their shares, so the depressions
    /// below receive the overflow of those above before their turn.
    ///
    /// # Panics
    ///
    /// Panics when `source` does not hold one value per cell, or, in a
    /// debug build, when `passes` returns a share outside 0 to 1.
    pub fn accumulate<const D: usize>(
        &self,
        source: &[[f64; D]],
        mut passes: impl FnMut(usize, [f64; D], &[[f64; D]]) -> f64,
    ) -> Vec<[f64; D]> {
        let n = self.order.len();
        assert_eq!(source.len(), n, "one source per cell");
        let (rank, last) = (&self.rank, &self.last);
        // Each depression's choice: undecided, holds, overflows.
        let mut kept: Vec<Option<bool>> = vec![None; self.floors().len()];
        let mut through = source.to_vec();
        for &i in &self.busy {
            let i = i as usize;
            let k = self.order[i] as usize;
            if self.depression(k).is_none() {
                let v = through[k];
                for &(j, s) in self.route(i) {
                    let j = j as usize;
                    for d in 0..D {
                        through[j][d] += v[d] * s;
                    }
                }
            }
            let Some(d) = (last[i] != u32::MAX).then_some(last[i] as usize) else {
                continue;
            };
            let floor = &self.floors()[d];
            let total = floor.iter().fold([0.0; D], |mut sum, &f| {
                for x in 0..D {
                    sum[x] += through[f][x];
                }
                sum
            });
            let share = passes(d, total, &through);
            debug_assert!((0.0..=1.0).contains(&share), "a share from 0 to 1");
            kept[d] = Some(share == 0.0);
            if share == 0.0 {
                continue;
            }
            // Overflow: the floor's water goes on by the shares. The pass
            // has already left the cells ranked up to `i`, so what reaches
            // them is carried on here, in rank order; the later cells
            // pass it with their own. Water reaching a floor that holds
            // stays there.
            // shortcut: a floor already decided (a second pit of the
            // same flat, ranked between this floor's cells) treats what
            // reaches it later by its first decision: a holding floor
            // keeps it without resizing its lake, a floor that passed a
            // share passes it whole. Measured on the
            // oracle's 26 worlds with lakes (seeds 1-16, world engine 22,
            // #1302), again after #635 and with the hollows' lakes (#1313,
            // world engine 27, the earth-like reference world at 60 and
            // 15 km, erosion steps included): no water ever reached a
            // floor after its decision. Re-decide such a floor (it can
            // only flip to overflow) if a change of the routing or the
            // flats makes them appear.
            // The floor's cells come in rank order from `by_rank`, their
            // values taken now; the rare other cells reached go through
            // `extra`. Whichever is lower in rank is carried on first.
            let cells = &self.by_rank[d];
            let mut value: Vec<[f64; D]> = cells
                .iter()
                .map(|&f| through[f as usize].map(|x| x * share))
                .collect();
            let mut extra: BTreeMap<u32, [f64; D]> = BTreeMap::new();
            let mut next = 0;
            loop {
                let floor_first = match (cells.get(next), extra.first_key_value()) {
                    (Some(&f), Some((&r, _))) => rank[f as usize] < r,
                    (Some(_), None) => true,
                    (None, Some(_)) => false,
                    (None, None) => break,
                };
                let (r, v) = if floor_first {
                    next += 1;
                    (rank[cells[next - 1] as usize], value[next - 1])
                } else {
                    extra.pop_first().expect("a cell to carry")
                };
                for &(j, s) in self.route(r as usize) {
                    let j = j as usize;
                    let add = v.map(|x| x * s);
                    for x in 0..D {
                        through[j][x] += add[x];
                    }
                    let passes = self.depression(j).is_none_or(|e| kept[e] == Some(false));
                    if rank[j] as usize <= i && passes {
                        let waiting =
                            self.depression(j) == Some(d) && self.slot[j] as usize >= next;
                        let carry = if waiting {
                            &mut value[self.slot[j] as usize]
                        } else {
                            extra.entry(rank[j]).or_insert([0.0; D])
                        };
                        for x in 0..D {
                            carry[x] += add[x];
                        }
                    }
                }
            }
        }
        through
    }

    /// The share of each cell's water that ends in a cell `end` gives a
    /// value for (the value is that cell's own: 1 where all its water ends
    /// there, 0 where none does), the others passing theirs on by their
    /// [`Drainage::shares`]. The sea ends everything at 0.
    pub fn ending(&self, end: impl Fn(usize) -> Option<f64>) -> Vec<f64> {
        let mut share = vec![0.0; self.order.len()];
        for (i, &k) in self.order.iter().enumerate().rev() {
            let k = k as usize;
            share[k] = match end(k) {
                Some(v) => v,
                None => self
                    .route(i)
                    .iter()
                    .map(|&(j, s)| s * share[j as usize])
                    .sum(),
            };
        }
        share
    }
}

#[cfg(test)]
#[path = "drainage_tests.rs"]
mod tests;
