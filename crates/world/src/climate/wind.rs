//! The upwind window of a cell: the cells a parcel of air crosses along
//! the parallel before it reaches the cell, which the orographic rain
//! weight reads (`science::energy_balance::orography`): the lee's far and
//! near shadows and the crest. The windward rise is measured from a local
//! base instead ([`super::local_rise`]).
//!
//! The wind is zonal: easterlies inside the Hadley edge `Φ_w`
//! ([`timeline::ZonalWater::hadley_edge`]), westerlies poleward of it, so
//! upwind is east in the first case and west in the second. The window of
//! cell `k` is `k` and the samples met by stepping upwind along a parallel
//! while the arc stays within the window length.
//!
//! Each parallel is sampled once (a [`Ring`]): the parallels are spaced
//! by the [`sample_angle`] in latitude, each cell reads the one nearest
//! its latitude, and the window's highest height is a sliding maximum
//! over the ring's samples. The far shadow's maximum is reset at every
//! sea sample (the sea recharges the air); the near shadow is the
//! highest height faded with its distance, read sample by sample from
//! the cell until no sample left can beat it.

use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use science::units::{Metre, Radian};

use crate::grid::Grid;

/// What the air meets upwind of each cell, over its window: the far and
/// near shadows and the crest.
#[derive(Clone, Debug, PartialEq)]
pub struct Upwind {
    /// The far shadow `h_far`, m: the highest height above the cell's
    /// over the land the air crossed since the sea, the window's samples
    /// up to the first sea sample upwind; 0 on a sea cell.
    pub far: Vec<f32>,
    /// The near shadow `h_near`, m: the highest `(h_j − h) e^{−d_j / L_n}`
    /// over the window's samples `j`, `d_j` their arc from the cell's
    /// sample along the parallel, and 0 when none is higher than the cell.
    pub near: Vec<f32>,
    /// The highest height of the window, sea or not, m.
    pub crest: Vec<f32>,
}

/// One cell's angular size on the sphere, rad: `π/2` over the `n` cells
/// of a cube face edge.
///
/// Definition: the angle a face's edge (`π/2` at the sphere's centre)
/// subtends, shared among its `n` cells. Cells nearer a face's corner are
/// smaller, so this is the largest size.
pub(crate) fn cell_angle(grid: &Grid) -> f64 {
    FRAC_PI_2 / f64::from(grid.n())
}

/// The angle between two samples of a window, rad: half of
/// [`cell_angle`].
///
/// Definition: half the largest cell's angular size, so that the smaller
/// cells near a face's corners are not skipped and a one-cell crest is
/// always met.
pub(crate) fn sample_angle(grid: &Grid) -> f64 {
    cell_angle(grid) / 2.0
}

/// The parallels sampled, from the south pole (row 0) to the north pole
/// (the last row), one [`sample_angle`] apart in latitude.
pub(super) fn row_count(grid: &Grid) -> usize {
    (PI / sample_angle(grid)).round() as usize + 1
}

/// The latitude of parallel `row`, rad.
pub(super) fn row_latitude(grid: &Grid, row: usize) -> f64 {
    row as f64 * sample_angle(grid) - FRAC_PI_2
}

/// The parallel nearest the unit vector `p`: its latitude is within half
/// a [`sample_angle`] of `p`'s.
pub(super) fn row_of(grid: &Grid, p: [f64; 3]) -> usize {
    let lat = p[2].clamp(-1.0, 1.0).asin();
    let row = ((lat + FRAC_PI_2) / sample_angle(grid)).round() as usize;
    row.min(row_count(grid) - 1)
}

/// One parallel, sampled once all around at equal steps of longitude.
pub(super) struct Ring {
    /// The cell under each sample, sample `j` being at longitude
    /// `j × step`.
    pub(super) cells: Vec<usize>,
    /// The longitude between two samples, rad.
    pub(super) step: f64,
    /// The arc between two samples along the parallel, rad: at most a
    /// [`sample_angle`].
    pub(super) arc: f64,
}

impl Ring {
    /// Parallel `row`, sampled at the fewest equal steps whose arc is at
    /// most a [`sample_angle`]; none at a pole, which has no parallel.
    pub(super) fn new(grid: &Grid, row: usize) -> Option<Ring> {
        let lat = row_latitude(grid, row);
        let (z, ring) = lat.sin_cos();
        // Definition: a parallel of radius below 1e-12 (unit sphere) is a
        // pole, where east and west are undefined.
        if ring < 1e-12 {
            return None;
        }
        let count = (TAU * ring / sample_angle(grid)).ceil();
        let step = TAU / count;
        let cells = (0..count as usize)
            .map(|j| {
                let (s, c) = (j as f64 * step).sin_cos();
                grid.index_of([ring * c, ring * s, z])
            })
            .collect();
        Some(Ring {
            cells,
            step,
            arc: ring * step,
        })
    }

    /// The sample nearest the longitude of the unit vector `p`.
    pub(super) fn sample_of(&self, p: [f64; 3]) -> usize {
        let lon = p[1].atan2(p[0]).rem_euclid(TAU);
        (lon / self.step).round() as usize % self.cells.len()
    }

    /// The samples of a window of arc `reach` (rad) past one sample: those
    /// whose arc from it is at most `reach`, short of a full turn.
    pub(super) fn window(&self, reach: f64) -> usize {
        ((reach / self.arc).floor() as usize).min(self.cells.len() - 1)
    }
}

/// `high[t]`, the highest of `heights` over the `w` samples ending at `t`
/// (`t − w + 1 ..= t`, round the ring), for `1 <= w < heights.len()`:
/// a sliding maximum with a monotonic queue, in time linear in the ring.
fn trailing_max(
    heights: &[f32],
    w: usize,
    queue: &mut VecDeque<(usize, f32)>,
    high: &mut Vec<f32>,
) {
    let m = heights.len();
    high.clear();
    high.resize(m, 0.0);
    queue.clear();
    // Position u holds sample (u + m - (w - 1)) % m, so that u = w - 1 is
    // sample 0.
    for u in 0..m + w - 1 {
        let h = heights[(u + m - (w - 1)) % m];
        while queue.back().is_some_and(|&(_, b)| b <= h) {
            queue.pop_back();
        }
        queue.push_back((u, h));
        while queue.front().is_some_and(|&(v, _)| v + w <= u) {
            queue.pop_front();
        }
        if u >= w - 1 {
            high[u - (w - 1)] = queue.front().map_or(h, |&(_, b)| b);
        }
    }
}

/// `run[t]`, the highest of `heights` over the land samples that end at
/// `t` (`t − w + 1 ..= t` round the ring, cut after the last sample of
/// `sea` before or at `t`), for `1 <= w < heights.len()`, and `−∞` where
/// sample `t` is sea: a sliding maximum whose queue the sea empties.
fn trailing_land_max(
    heights: &[f32],
    sea: &[bool],
    w: usize,
    queue: &mut VecDeque<(usize, f32)>,
    run: &mut Vec<f32>,
) {
    let m = heights.len();
    run.clear();
    run.resize(m, f32::NEG_INFINITY);
    queue.clear();
    for u in 0..m + w - 1 {
        let i = (u + m - (w - 1)) % m;
        if sea[i] {
            queue.clear();
        } else {
            let h = heights[i];
            while queue.back().is_some_and(|&(_, b)| b <= h) {
                queue.pop_back();
            }
            queue.push_back((u, h));
        }
        while queue.front().is_some_and(|&(v, _)| v + w <= u) {
            queue.pop_front();
        }
        if u >= w - 1 {
            run[u - (w - 1)] = queue.front().map_or(f32::NEG_INFINITY, |&(_, b)| b);
        }
    }
}

/// The upwind window of every cell.
///
/// `surface` is the height with every sea cell at 0 and `sea` the sea
/// flags, one value per cell, built by the caller. Upwind is east where
/// `|φ| < hadley_edge` and west elsewhere. The window of a cell is the
/// cell itself and the samples of the [`Ring`] nearest its latitude that
/// lie upwind of the sample nearest its longitude, as far as `window`
/// along the parallel (the whole parallel when it is shorter). The far
/// shadow stops at the first sea sample of the window, or at the cell
/// itself when it is sea; the near shadow fades over `near_length`
/// (`L_n`). A cell whose nearest row is a pole has a window of itself.
/// Each parallel is sampled once and swept with sliding maxima; the near
/// shadow reads the samples from the cell until the ring's highest
/// height, faded, can no longer beat the best one found, so its cost is
/// a few `L_n` of samples per cell under a relief, whatever the window.
///
/// # Panics
///
/// Panics when `surface` or `sea` does not hold one value per cell.
pub fn upwind(
    grid: &Grid,
    radius: Metre,
    surface: &[f32],
    sea: &[bool],
    hadley_edge: Radian,
    window: Metre,
    near_length: Metre,
) -> Upwind {
    let n = grid.cell_count();
    assert_eq!(surface.len(), n, "one height per cell");
    assert_eq!(sea.len(), n, "one flag per cell");
    // The window in radians of arc along the parallel.
    let reach = window.0 / radius.0;
    let edge = hadley_edge.0.sin();
    let mut out = Upwind {
        far: vec![0.0; n],
        near: vec![0.0; n],
        crest: vec![0.0; n],
    };
    // The cells by row: a counting sort on each cell's nearest row.
    let rows = row_count(grid);
    let row: Vec<u32> = (0..n).map(|k| row_of(grid, grid.point(k)) as u32).collect();
    let mut start = vec![0_usize; rows + 1];
    for &r in &row {
        start[r as usize + 1] += 1;
    }
    for r in 0..rows {
        start[r + 1] += start[r];
    }
    let mut order = vec![0_usize; n];
    let mut next = start.clone();
    for (k, &r) in row.iter().enumerate() {
        order[next[r as usize]] = k;
        next[r as usize] += 1;
    }

    let (mut heights, mut wet, mut high, mut queue) =
        (Vec::new(), Vec::new(), Vec::new(), VecDeque::new());
    // The land runs, west (upwind the lower samples) and east (upwind the
    // higher ones, swept on the reversed ring), and the near fading.
    let (mut west, mut east, mut back, mut back_wet, mut fade) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for r in 0..rows {
        let members = &order[start[r]..start[r + 1]];
        if members.is_empty() {
            continue;
        }
        let ring = Ring::new(grid, r);
        let w = ring.as_ref().map_or(0, |ring| ring.window(reach));
        let m = ring.as_ref().map_or(0, |ring| ring.cells.len());
        let mut top_of_ring = f32::NEG_INFINITY;
        if let Some(ring) = &ring {
            heights.clear();
            heights.extend(ring.cells.iter().map(|&c| surface[c]));
            wet.clear();
            wet.extend(ring.cells.iter().map(|&c| sea[c]));
            top_of_ring = heights.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
            if w > 0 {
                trailing_max(&heights, w, &mut queue, &mut high);
                trailing_land_max(&heights, &wet, w, &mut queue, &mut west);
                back.clear();
                back.extend(heights.iter().rev());
                back_wet.clear();
                back_wet.extend(wet.iter().rev());
                trailing_land_max(&back, &back_wet, w, &mut queue, &mut east);
            }
            fade.clear();
            fade.extend((0..=w).map(|i| (-(i as f64) * ring.arc * radius.0 / near_length.0).exp()));
        }
        for &k in members {
            let h = surface[k];
            let (crest, far, near) = match &ring {
                Some(ring) if w > 0 => {
                    let p = grid.point(k);
                    let j = ring.sample_of(p);
                    let eastward = p[2].abs() < edge;
                    // East: samples j + 1 ..= j + w; west: j - w ..= j - 1.
                    let crest = h.max(high[if eastward { j + w } else { j + m - 1 } % m]);
                    let run = if eastward {
                        // Sample j is at m - 1 - j on the reversed ring.
                        east[(2 * m - 2 - j) % m]
                    } else {
                        west[(j + m - 1) % m]
                    };
                    let far = if sea[k] { 0.0 } else { run.max(h) - h };
                    // The near shadow: the samples from the cell, until the
                    // ring's highest height, faded, cannot beat the best.
                    let (mut best, bound) = (0.0_f64, f64::from(top_of_ring - h));
                    for (i, &f) in fade.iter().enumerate().skip(1) {
                        if bound * f <= best {
                            break;
                        }
                        let at = if eastward { j + i } else { j + m * i - i } % m;
                        best = best.max(f64::from(heights[at] - h) * f);
                    }
                    (crest, far, best as f32)
                }
                _ => (h, 0.0, 0.0),
            };
            out.far[k] = far;
            out.near[k] = near;
            out.crest[k] = crest;
        }
    }
    out
}

#[cfg(test)]
#[path = "wind_tests.rs"]
mod tests;
