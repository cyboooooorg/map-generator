//! The local base of a cell: the lowest height around it, from which the
//! orographic rain weight measures the windward rise
//! (`science::energy_balance::orography`, Daly et al. 2002's effective
//! terrain).

use science::units::Metre;

use crate::grid::Grid;

/// The height of every cell above the lowest height within `reach` of it
/// (the cell itself included), m: `h_k − min h_j` over the cells `j` whose
/// great-circle distance to `k` on a sphere of `radius` is at most
/// `reach`. A plateau much wider than `reach` has a rise of 0 in its
/// interior, whatever its height; only its slopes rise.
///
/// The cells are found by a walk over [`Grid::neighbours`] that does not
/// go on past `reach`, so the cost is the cells times the cells of a disc
/// of radius `reach`.
///
/// # Panics
///
/// Panics when `surface` does not hold one height per cell.
pub fn local_rise(grid: &Grid, radius: Metre, surface: &[f32], reach: Metre) -> Vec<f32> {
    let n = grid.cell_count();
    assert_eq!(surface.len(), n, "one height per cell");
    // The reach in the cosine of the arc: a cell is within it when its
    // dot product with the centre is at least this.
    let least_cos = (reach.0 / radius.0).min(std::f64::consts::PI).cos();
    let (mut seen, mut stack) = (vec![0_usize; n], Vec::new());
    (0..n)
        .map(|k| {
            let p = grid.point(k);
            let mut low = surface[k];
            seen[k] = k + 1;
            stack.push(k);
            while let Some(c) = stack.pop() {
                for j in grid.neighbours(c) {
                    if seen[j] == k + 1 {
                        continue;
                    }
                    seen[j] = k + 1;
                    let q = grid.point(j);
                    let cos: f64 = p.iter().zip(q).map(|(a, b)| a * b).sum();
                    if cos >= least_cos {
                        low = low.min(surface[j]);
                        stack.push(j);
                    }
                }
            }
            surface[k] - low
        })
        .collect()
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
