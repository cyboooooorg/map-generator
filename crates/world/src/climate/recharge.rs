//! The moisture the seas give the air over every cell: the equation of
//! [`DECAY_LENGTH`] (`docs/science/precipitation.md`, "How rain fades
//! inland"; Wiki study 130).

use rayon::prelude::*;
use science::energy_balance::orography::DECAY_LENGTH;
use science::units::Metre;

use crate::grid::Grid;

/// Definition: the cells of the grid the equation is solved on, per
/// [`DECAY_LENGTH`]. The moisture is smooth at that length, so the finer
/// cells of the map read it linearly, which costs far less than the
/// equation on each of them.
const CELLS_PER_LENGTH: f64 = 16.0;

/// Definition: the change of a cell in a sweep, over its value, under which
/// the solution is settled.
const TOLERANCE: f64 = 1e-6;

/// Definition: the most sweeps, a guard: Earth takes about 300.
const MAX_SWEEPS: usize = 10_000;

/// The moisture of the air over every cell of `grid`, on a body of radius
/// `radius` with the sea mask `sea` (1 under the sea): 1 over a sea without
/// shores, 0 everywhere without a sea. It is the solution `m` of
/// `L² ∇²m = m − S`, `S` the sea and `L` the [`DECAY_LENGTH`]: the air is
/// mixed in all directions, dries over the land and recharges over the sea
/// along the same length, so that a narrow sea wets it little.
pub(super) fn moisture(grid: &Grid, radius: Metre, sea: &[u8]) -> Vec<f64> {
    let cell = Metre(DECAY_LENGTH.0 / CELLS_PER_LENGTH);
    let coarse = Grid::new(Grid::for_radius(radius, cell).n().min(grid.n()));
    // The share of sea of each coarse cell, by the area of the cells in it.
    let mut shares = vec![(0.0, 0.0); coarse.cell_count()];
    for (k, &wet) in sea.iter().enumerate() {
        let (sum, area) = &mut shares[coarse.index_of(grid.point(k))];
        *sum += grid.area(k) * f64::from(u8::from(wet == 1));
        *area += grid.area(k);
    }
    let source: Vec<f64> = shares.iter().map(|(sum, area)| sum / area).collect();
    let solved = solve(&coarse, DECAY_LENGTH.0 / radius.0, &source);
    (0..sea.len())
        .map(|k| read(&coarse, &solved, grid.point(k)))
        .collect()
}

/// The links of cell `k` with the cells around it: each one's cell and its
/// weight in the integral of `∇²` over `k`. Near the corners of the cube the
/// cells are rhombi, so the flux also follows their short diagonal: the
/// only split of the metric between the sides and one diagonal that keeps
/// every weight positive, hence `m` between 0 and 1. The rhombi lean the
/// other way past a face's edge, so a link across it shares the diagonals
/// evenly.
fn links(grid: &Grid, k: usize) -> Vec<(usize, f64)> {
    /// Definition: the step of the metric's numerical derivatives, in cells.
    const H: f64 = 1e-3;
    /// Definition: how far past a face's edge its next cell is read, in
    /// cells: the grid lines of two faces meet on the edge and bend there.
    const PAST: f64 = 1e-3;
    let (face, x, y) = grid.locate(grid.point(k));
    let (x, y) = (x.round(), y.round());
    let last = f64::from(grid.n()) - 1.0;
    let held = |c: f64| c.clamp(-0.5 - PAST, last + 0.5 + PAST);
    let mut links = Vec::new();
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -1.0)] {
        for side in [1.0, -1.0] {
            let (u, v) = (x + side * dx, y + side * dy);
            let past = [u, v].map(|c| !(0.0..=last).contains(&c));
            // No cell lies past the corner of a face.
            if past == [true, true] {
                continue;
            }
            // The metric halfway: the steps of one column and of one row.
            let (a, b) = ((x + u) / 2.0, (y + v) / 2.0);
            let step = |p: [f64; 3], q: [f64; 3]| [0, 1, 2].map(|i| (p[i] - q[i]) / (2.0 * H));
            let column = step(grid.point_at(face, a + H, b), grid.point_at(face, a - H, b));
            let row = step(grid.point_at(face, a, b + H), grid.point_at(face, a, b - H));
            let dot = |p: [f64; 3], q: [f64; 3]| (0..3).map(|i| p[i] * q[i]).sum::<f64>();
            let (e, f, g) = (dot(column, column), dot(column, row), dot(row, row));
            let weight = if dy == 0.0 {
                g - f.abs()
            } else if dx == 0.0 {
                e - f.abs()
            } else if past != [false, false] {
                f.abs() / 2.0
            } else {
                (-f * dy).max(0.0)
            } / (e * g - f * f).sqrt();
            if weight > 0.0 {
                links.push((grid.index_of(grid.point_at(face, held(u), held(v))), weight));
            }
        }
    }
    links
}

/// The solution `m` of `l² ∇²m = m − source` on the unit sphere, by finite
/// volumes ([`links`]) and successive over-relaxation.
fn solve(grid: &Grid, l: f64, source: &[f64]) -> Vec<f64> {
    let mut m = source.to_vec();
    if source.iter().all(|&s| s <= 0.0) {
        return m;
    }
    let links: Vec<Vec<(usize, f64)>> = (0..source.len())
        .into_par_iter()
        .map(|k| {
            let scale = l * l / grid.area(k);
            let links = links(grid, k).into_iter();
            links.map(|(j, weight)| (j, scale * weight)).collect()
        })
        .collect();
    // Definition: Young's best over-relaxation, from the spectral radius of
    // the plain iteration (the largest row sum bounds it).
    let radius = links
        .iter()
        .map(|link| link.iter().map(|(_, c)| c).sum::<f64>())
        .map(|sum| sum / (1.0 + sum))
        .fold(0.0, f64::max);
    let relaxation = 2.0 / (1.0 + (1.0 - radius * radius).sqrt());
    let mut settled = false;
    for _ in 0..MAX_SWEEPS {
        settled = true;
        for k in 0..m.len() {
            let (sum, weight) = links[k]
                .iter()
                .fold((source[k], 1.0), |(s, w), &(j, c)| (s + c * m[j], w + c));
            let change = relaxation * (sum / weight - m[k]);
            m[k] += change;
            settled &= change.abs() <= TOLERANCE * m[k].abs();
        }
        if settled {
            break;
        }
    }
    debug_assert!(settled, "the moisture did not settle");
    m
}

/// The value at the unit vector `p` of `field`, linear between the centres
/// of the cells of `grid`.
fn read(grid: &Grid, field: &[f64], p: [f64; 3]) -> f64 {
    let (face, x, y) = grid.locate(p);
    let (u, v) = (x - x.floor(), y - y.floor());
    let at =
        |dx: i64, dy: i64| field[grid.cell(face, x.floor() as i64 + dx, y.floor() as i64 + dy)];
    (1.0 - v) * ((1.0 - u) * at(0, 0) + u * at(1, 0)) + v * ((1.0 - u) * at(0, 1) + u * at(1, 1))
}

#[cfg(test)]
#[path = "recharge_tests.rs"]
mod tests;
