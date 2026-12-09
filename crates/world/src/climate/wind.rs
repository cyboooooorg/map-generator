//! The upwind window of a cell: the cells a parcel of air crosses along
//! the parallel before it reaches the cell, which the orographic rain
//! weight reads (`science::energy_balance::orography`): the lee's shadow,
//! over the land since the sea, and its crest. The windward rise is
//! measured from a local base instead ([`super::local_rise`]).
//!
//! The wind is zonal: easterlies inside the Hadley edge `Φ_w`
//! ([`timeline::ZonalWater::hadley_edge`]), westerlies poleward of it, so
//! upwind is east in the first case and west in the second; the two mix
//! over one zonal band round the edge ([`upwind`]). The window of
//! cell `k` is `k` and the samples met by stepping upwind along a parallel
//! while the arc stays within the window length.
//!
//! Each parallel is sampled once (a [`Ring`]): the parallels are spaced
//! by the [`sample_angle`] in latitude, each cell reads the one nearest
//! its latitude, and the highest height of the land run upwind is a
//! sliding maximum over the ring's samples, reset at every sea sample:
//! the sea recharges the air (Hergarten & Robl 2022, p. 2074). The crest
//! is the top of that run, so the lee's reach is read at the crest that
//! casts the shadow.

use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use rayon::prelude::*;
use science::units::{Metre, Radian};

use super::BAND_WIDTH;
use crate::grid::Grid;

/// What the air meets upwind of each cell, over its window: the shadow
/// and the crest.
#[derive(Clone, Debug, PartialEq)]
pub struct Upwind {
    /// The shadow `h_r`, m: the highest height above the cell's over
    /// the land the air crossed since the sea, the window's samples up to
    /// the first sea sample upwind; 0 on a sea cell. Round the Hadley
    /// edge, the two winds' shadows mixed ([`upwind`]).
    pub shadow: Vec<f32>,
    /// The top of the land run, `h + shadow`, m: the crest that casts
    /// the shadow, where the lee's reach is read (the cell's own height
    /// when nothing upwind on the land is higher). Round the Hadley edge,
    /// the two winds' crests mixed.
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
/// `|φ| < hadley_edge` and west elsewhere, the two mixed over one zonal
/// band of `x = sin φ` centred on the edge: there the crest is the
/// easterlies' crest plus the westerlies' share (0 to 1, linear in `x`)
/// of the difference, so a shadow does not step at the edge (#997). An
/// edge at the pole leaves no westerlies. The window of a cell is the
/// cell itself and the samples of the [`Ring`] nearest its latitude that
/// lie upwind of the sample nearest its longitude, as far as `window`
/// along the parallel (the whole parallel when it is shorter, every
/// sample but the cell's own: the cell stands for that one). The shadow
/// stops at the first sea sample of the window, or at the cell itself
/// when it is sea, and the crest is the top of that land run (mixed in
/// the band). A cell whose nearest row is a pole has a window of
/// itself. Each parallel is sampled once and swept with sliding maxima,
/// so the cost is a few samples per cell, whatever the window.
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
) -> Upwind {
    let n = grid.cell_count();
    assert_eq!(surface.len(), n, "one height per cell");
    assert_eq!(sea.len(), n, "one flag per cell");
    // The window in radians of arc along the parallel.
    let reach = window.0 / radius.0;
    let edge = hadley_edge.0.sin();
    let mut out = Upwind {
        shadow: vec![0.0; n],
        crest: vec![0.0; n],
    };
    // The cells by row: a counting sort on each cell's nearest row.
    let rows = row_count(grid);
    let row: Vec<u32> = (0..n)
        .into_par_iter()
        .map(|k| row_of(grid, grid.point(k)) as u32)
        .collect();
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

    // The rows run in parallel, each with its own buffers and reading only
    // the inputs; each gives its members' (shadow, crest) in member order,
    // written back row by row.
    let windows: Vec<Vec<(f32, f32)>> = (0..rows)
        .into_par_iter()
        .map(|r| {
            let members = &order[start[r]..start[r + 1]];
            if members.is_empty() {
                return Vec::new();
            }
            // The land runs, west (upwind the lower samples) and east (upwind
            // the higher ones, swept on the reversed ring).
            let (mut queue, mut west, mut east) = (VecDeque::new(), Vec::new(), Vec::new());
            let ring = Ring::new(grid, r);
            let w = ring.as_ref().map_or(0, |ring| ring.window(reach));
            let m = ring.as_ref().map_or(0, |ring| ring.cells.len());
            if let Some(ring) = &ring
                && w > 0
            {
                let heights: Vec<f32> = ring.cells.iter().map(|&c| surface[c]).collect();
                let wet: Vec<bool> = ring.cells.iter().map(|&c| sea[c]).collect();
                trailing_land_max(&heights, &wet, w, &mut queue, &mut west);
                let back: Vec<f32> = heights.iter().rev().copied().collect();
                let back_wet: Vec<bool> = wet.iter().rev().copied().collect();
                trailing_land_max(&back, &back_wet, w, &mut queue, &mut east);
            }
            members
                .iter()
                .map(|&k| {
                    let h = surface[k];
                    let (crest, far) = match &ring {
                        Some(ring) if w > 0 => {
                            let p = grid.point(k);
                            let j = ring.sample_of(p);
                            // The westerlies' share: 0 a half band equatorward
                            // of the edge, 1 a half band poleward, linear in x
                            // between (#997); none when the edge is the pole.
                            let westerly = if edge >= 1.0 {
                                0.0
                            } else {
                                ((p[2].abs() - edge) / BAND_WIDTH + 0.5).clamp(0.0, 1.0) as f32
                            };
                            // East: samples j + 1 ..= j + w (sample j is at
                            // m - 1 - j on the reversed ring); west: j - w ..= j - 1.
                            let top = |run: f32| if sea[k] { h } else { run.max(h) };
                            let from_east = top(east[(2 * m - 2 - j) % m]);
                            // Exactly `h` when both crests are the cell's own.
                            let crest =
                                from_east + westerly * (top(west[(j + m - 1) % m]) - from_east);
                            (crest, crest - h)
                        }
                        _ => (h, 0.0),
                    };
                    (far, crest)
                })
                .collect()
        })
        .collect();
    for (r, window) in windows.into_iter().enumerate() {
        for (&k, (far, crest)) in order[start[r]..start[r + 1]].iter().zip(window) {
            out.shadow[k] = far;
            out.crest[k] = crest;
        }
    }
    out
}

#[cfg(test)]
#[path = "wind_tests.rs"]
mod tests;
