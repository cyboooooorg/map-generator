//! The local base of a cell: the lowest height around it, from which the
//! orographic rain weight measures the windward rise
//! (`science::energy_balance::orography`, Daly et al. 2002's effective
//! terrain).

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use rayon::prelude::*;

use science::units::Metre;

use crate::grid::Grid;

/// The height of every cell above the lowest height within `reach` of it
/// (the cell itself included), m: `h_k − min h_j` over the cells `j` whose
/// great-circle distance to `k` on a sphere of `radius` is at most
/// `reach`. A plateau much wider than `reach` has a rise of 0 in its
/// interior, whatever its height; only its slopes rise.
///
/// A cell whose square of `±s` columns and rows ([`square_span`]) lies
/// on its own face reads the cells of that square, every cell within
/// `reach` being in it, their centres read from a table of one face (the
/// six faces are turns of one another). Near a face's edge, the cells are
/// found by a walk over [`Grid::neighbours`] that does not go on past
/// `reach`. The cost is the cells times the square's cells.
///
/// # Panics
///
/// Panics when `surface` does not hold one height per cell.
pub fn local_rise(grid: &Grid, radius: Metre, surface: &[f32], reach: Metre) -> Vec<f32> {
    let n = grid.cell_count();
    assert_eq!(surface.len(), n, "one height per cell");
    let arc = (reach.0 / radius.0).min(PI);
    // The reach in the cosine of the arc: a cell is within it when its
    // dot product with the centre is at least this.
    let least_cos = arc.cos();
    let side = grid.n() as usize;
    let span = square_span(grid, arc);
    // Face 0's cells are the first `side²`.
    let face: Vec<[f64; 3]> = (0..side * side).map(|i| grid.point(i)).collect();
    // Cells run in parallel by chunks, each reading only the surface, and
    // the rises land in index order. A chunk's walks share one array of
    // flags, cleared after each walk from the list of the cells it marked;
    // about four chunks a thread bound the arrays alive at once to the
    // threads.
    let mut rise = vec![0.0_f32; n];
    let chunk = n.div_ceil(4 * rayon::current_num_threads()).max(1);
    rise.par_chunks_mut(chunk)
        .enumerate()
        .for_each(|(part, out)| {
            // Allocated at the chunk's first walk: most chunks hold none.
            let (mut seen, mut marked, mut stack) = (Vec::new(), Vec::new(), Vec::new());
            for (o, k) in out.iter_mut().zip(part * chunk..) {
                let i = k % (side * side);
                let (x, y) = (i % side, i / side);
                let mut low = surface[k];
                if x >= span && y >= span && x + span < side && y + span < side {
                    let p = face[i];
                    let first = k - i;
                    for row in y - span..=y + span {
                        for j in row * side + x - span..=row * side + x + span {
                            if dot(p, face[j]) >= least_cos {
                                low = low.min(surface[first + j]);
                            }
                        }
                    }
                    *o = surface[k] - low;
                    continue;
                }
                let p = grid.point(k);
                if seen.is_empty() {
                    seen = vec![false; n];
                }
                seen[k] = true;
                marked.push(k);
                stack.push(k);
                while let Some(c) = stack.pop() {
                    for j in grid.neighbours(c) {
                        if seen[j] {
                            continue;
                        }
                        seen[j] = true;
                        marked.push(j);
                        if dot(p, grid.point(j)) >= least_cos {
                            low = low.min(surface[j]);
                            stack.push(j);
                        }
                    }
                }
                for j in marked.drain(..) {
                    seen[j] = false;
                }
                *o = surface[k] - low;
            }
        });
    rise
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The fewest columns `s` such that, on a face, every cell more than `s`
/// columns (or rows) from a cell is farther than `arc` (rad) from it; the
/// face's side when no such `s` stays within the face.
///
/// A face's columns lie on great circles through one axis of the face's
/// plane, `π/2n` apart in azimuth about it (the grid is equi-angular);
/// rows likewise about the other axis. A point at latitude `β` about that
/// axis is at `asin(sin Δ cos β)` from the great circle `Δ` away in
/// azimuth, and every point of a face has `cos β >= 1/√2` (the farthest
/// from the face's equator about that axis is the middle of its edge, at
/// 45°). So a cell `d` columns away is at least `asin(sin(d π/2n) / √2)`
/// away.
fn square_span(grid: &Grid, arc: f64) -> usize {
    let side = grid.n() as usize;
    let step = FRAC_PI_2 / f64::from(grid.n());
    (0..side)
        .find(|&d| {
            let azimuth = d as f64 * step;
            (azimuth.sin() * FRAC_1_SQRT_2).asin() > arc
        })
        .map_or(side, |d| d.saturating_sub(1))
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
