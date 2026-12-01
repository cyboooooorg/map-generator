//! The upwind window of a cell: the cells a parcel of air crosses along
//! the parallel before it reaches the cell, which the orographic rain
//! weight reads (`science::energy_balance::orography`): the lee shadow
//! and the crest. The windward rise is measured from a local base
//! instead ([`super::local_rise`]).
//!
//! The wind is zonal: easterlies inside the Hadley edge `Φ_w`
//! ([`timeline::ZonalWater::hadley_edge`]), westerlies poleward of it, so
//! upwind is east in the first case and west in the second. The window of
//! cell `k` is `k` and the cells met by stepping upwind while the arc
//! along the parallel stays within the window length.

use std::f64::consts::{FRAC_PI_2, TAU};

use science::units::{Metre, Radian};

use crate::grid::Grid;

/// What the air meets upwind of each cell, over its window: the shadow
/// and the crest.
#[derive(Clone, Debug, PartialEq)]
pub struct Upwind {
    /// The highest height of the window above the cell's, m.
    pub shadow: Vec<f32>,
    /// The highest height of the window, m.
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

/// The cells of the window of cell `k`, `k` first, each once: the cells
/// at `(φ_k, λ_k ± j Δλ)` for `j = 1, 2, …`, `Δλ` being the
/// [`sample_angle`] over `cos φ_k` (so the arc between two samples is
/// that angle), east when `eastward` and west otherwise. The walk stops when
/// the arc along the parallel passes `window`, or after a full turn. A
/// pole point has no parallel: its window is itself.
fn window_cells(
    grid: &Grid,
    p: [f64; 3],
    k: usize,
    eastward: bool,
    // The window, in radians of arc along the parallel.
    reach: f64,
    seen: &mut [usize],
    cells: &mut Vec<usize>,
) {
    cells.clear();
    cells.push(k);
    seen[k] = k + 1;
    let ring = p[0].hypot(p[1]);
    // Definition: a parallel of radius below 1e-12 (unit sphere) is a
    // pole, where east and west are undefined.
    if ring < 1e-12 {
        return;
    }
    let dlon = sample_angle(grid) / ring;
    let sign = if eastward { 1.0 } else { -1.0 };
    let (sin_lon, cos_lon) = (p[1] / ring, p[0] / ring);
    let (mut j, mut arc) = (1.0, 0.0);
    loop {
        arc += sample_angle(grid);
        if arc > reach || j * dlon >= TAU {
            break;
        }
        let (s, c) = (sign * j * dlon).sin_cos();
        let (x, y) = (cos_lon * c - sin_lon * s, sin_lon * c + cos_lon * s);
        let at = grid.index_of([ring * x, ring * y, p[2]]);
        if seen[at] != k + 1 {
            seen[at] = k + 1;
            cells.push(at);
        }
        j += 1.0;
    }
}

/// The upwind window of every cell.
///
/// `surface` is the height with every sea cell at 0, one value per cell,
/// built by the caller. Upwind is east where `|φ| < hadley_edge` and west
/// elsewhere. The window follows the cell's own parallel (see
/// [`window_cells`]), as far as `window` along it. The cost is the cells
/// times the window in cells.
///
/// # Panics
///
/// Panics when `surface` does not hold one height per cell.
pub fn upwind(
    grid: &Grid,
    radius: Metre,
    surface: &[f32],
    hadley_edge: Radian,
    window: Metre,
) -> Upwind {
    let n = grid.cell_count();
    assert_eq!(surface.len(), n, "one height per cell");
    // The window in radians of arc along the parallel.
    let reach = window.0 / radius.0;
    let edge = hadley_edge.0.sin();
    let mut out = Upwind {
        shadow: vec![0.0; n],
        crest: vec![0.0; n],
    };
    let (mut seen, mut cells) = (vec![0; n], Vec::new());
    for k in 0..n {
        let p = grid.point(k);
        window_cells(grid, p, k, p[2].abs() < edge, reach, &mut seen, &mut cells);
        let h = surface[k];
        let high = cells.iter().fold(h, |high, &c| high.max(surface[c]));
        out.shadow[k] = high - h;
        out.crest[k] = high;
    }
    out
}

#[cfg(test)]
#[path = "wind_tests.rs"]
mod tests;
