//! The upwind window of a cell: the cells a parcel of air crosses along
//! the parallel before it reaches the cell, which the orographic rain
//! weight reads (`science::energy_balance::orography`).
//!
//! The wind is zonal: easterlies inside the Hadley edge `Φ_w`
//! ([`timeline::ZonalWater::hadley_edge`]), westerlies poleward of it, so
//! upwind is east in the first case and west in the second. The window of
//! cell `k` is `k` and the cells met by stepping upwind while the summed
//! great-circle distance stays within the window length.

use science::units::{Metre, Radian};

use crate::grid::Grid;

/// What the air meets upwind of each cell, over its window.
#[derive(Clone, Debug, PartialEq)]
pub struct Upwind {
    /// The cell's height above the lowest height of its window, m.
    pub rise: Vec<f32>,
    /// The highest height of the window above the cell's, m.
    pub shadow: Vec<f32>,
    /// The highest height of the window, m.
    pub crest: Vec<f32>,
}

/// The east and the west step of every cell: the neighbour whose
/// direction is closest to east (to west), by the cosine of the angle
/// between `p_n − p_k` and the local east `ê_k = ẑ × p_k / |ẑ × p_k|`.
/// The largest projection would not do: a diagonal neighbour ties with
/// the east one on it and the walk would drift north or south. A pole
/// point (`|ẑ × p_k| < 1e-12`) steps to itself.
pub(crate) fn steps(grid: &Grid) -> (Vec<usize>, Vec<usize>) {
    let n = grid.cell_count();
    let mut east = Vec::with_capacity(n);
    let mut west = Vec::with_capacity(n);
    for k in 0..n {
        let p = grid.point(k);
        let norm = p[0].hypot(p[1]);
        if norm < 1e-12 {
            east.push(k);
            west.push(k);
            continue;
        }
        let e = [-p[1] / norm, p[0] / norm, 0.0];
        let mut best = [(f64::NEG_INFINITY, k); 2];
        for j in grid.neighbours(k).filter(|&j| j != k) {
            let q = grid.point(j);
            let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if len == 0.0 {
                continue;
            }
            let cos = (d[0] * e[0] + d[1] * e[1] + d[2] * e[2]) / len;
            if cos > best[0].0 {
                best[0] = (cos, j);
            }
            if -cos > best[1].0 {
                best[1] = (-cos, j);
            }
        }
        east.push(best[0].1);
        west.push(best[1].1);
    }
    (east, west)
}

/// The upwind window of every cell.
///
/// `surface` is the height with every sea cell at 0, one value per cell,
/// built by the caller. Upwind is east where `|φ| < hadley_edge` and west
/// elsewhere. The walk stops when the next step would take the summed arc
/// past `window`, when it reaches a pole point, and when it comes back to
/// the cell. The cost is the cells times the window in cells.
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
    let (east, west) = steps(grid);
    let points: Vec<[f64; 3]> = (0..n).map(|k| grid.point(k)).collect();
    let edge = hadley_edge.0.sin();
    let mut out = Upwind {
        rise: vec![0.0; n],
        shadow: vec![0.0; n],
        crest: vec![0.0; n],
    };
    for k in 0..n {
        let next = if points[k][2].abs() < edge {
            &east
        } else {
            &west
        };
        let h = surface[k];
        let (mut low, mut high) = (h, h);
        let (mut at, mut walked) = (k, 0.0);
        loop {
            let to = next[at];
            if to == at || to == k {
                break;
            }
            let cos: f64 = points[at].iter().zip(points[to]).map(|(a, b)| a * b).sum();
            walked += radius.0 * cos.clamp(-1.0, 1.0).acos();
            if walked > window.0 {
                break;
            }
            at = to;
            low = low.min(surface[at]);
            high = high.max(surface[at]);
        }
        out.rise[k] = h - low;
        out.shadow[k] = high - h;
        out.crest[k] = high;
    }
    out
}

#[cfg(test)]
#[path = "wind_tests.rs"]
mod tests;
