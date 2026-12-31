//! The precipitation of every cell at every season step: the system
//! engine's band rain spread over the cells by the distance to the sea
//! and by the relief, then scaled (continuously across the bands) so
//! each band keeps the engine's value
//! (`docs/science/precipitation.md`, "Mountains: a wet side and a dry
//! side"; the water cycle owns the band totals, the map only shares them
//! out).

use rayon::prelude::*;
use science::energy_balance::coast::{RAIN_LENGTH, cold_sea_rain};
use science::energy_balance::orography::{
    LEE_FACTOR, inland_decay, relief_weight, saturation_scale_height,
};
use science::radiation::column::moist_ascent;
use science::units::{Metre, Pascal, Radian};
use science::water::boiling_temperature;
use timeline::{SEASON_STEPS, ZONAL_BANDS};

use super::currents::continents;
use super::land_wave::land_wave;
use super::{Forcing, band_of, band_segment, band_value, local_rise, upwind};
use crate::grid::Grid;
use crate::stats::{cell_points, faded_from};

/// Calibration: the radius of the upwind search for the relief's shadow
/// and crest, 600 km, the inland decay's length of study 44, a use no
/// source makes; kept when that length was refitted (#1582), inside
/// Hergarten & Robl 2022's transport lengths, 119 to 1191 km (p. 2068;
/// `docs/science/precipitation.md`, "Calibrations"). The search also
/// stops at the first sea upwind, which resets the shadow (Hergarten &
/// Robl 2022, p. 2074), so the window bounds a run over land only.
pub const UPWIND_WINDOW: Metre = Metre(600e3);

/// Calibration: the radius of the local base the windward rise is
/// measured from, 40 km: Daly et al. 2002's effective terrain takes the
/// lowest height "within about 40 km", a radius PRISM calls "subjectively
/// chosen" and possibly "not transferable" (`docs/science/precipitation.md`,
/// "Calibrations").
pub const BASE_RADIUS: Metre = Metre(40e3);

/// Definition: the height between two rows of the reach table, 100 m
/// (the table's numerical resolution; the reach is linear between rows).
const REACH_STEP: f64 = 100.0;

/// The precipitation of every cell of a grid at each of the
/// [`SEASON_STEPS`] season steps, kg m⁻² s⁻¹. The layout is private: read
/// it through [`Rain::at`].
#[derive(Clone, Debug, PartialEq)]
pub struct Rain {
    cells: usize,
    /// Step-major: step `s`, cell `k` at `s × cells + k`.
    flux: Vec<f32>,
}

impl Rain {
    /// The precipitation of `cell` at `step` (0 the first step from the
    /// northern spring equinox), kg m⁻² s⁻¹.
    ///
    /// # Panics
    ///
    /// When `step` or `cell` is out of range.
    pub fn at(&self, step: usize, cell: usize) -> f32 {
        assert!(
            step < SEASON_STEPS && cell < self.cells,
            "step or cell out of range"
        );
        self.flux[step * self.cells + cell]
    }

    /// The cells each step holds.
    pub fn cell_count(&self) -> usize {
        self.cells
    }

    /// A rain of `cells` cells whose cell `k` at step `s` is `flux(s, k)`.
    #[cfg(test)]
    pub(crate) fn from_fn(cells: usize, flux: impl Fn(usize, usize) -> f32) -> Self {
        let flux = (0..SEASON_STEPS)
            .flat_map(|s| (0..cells).map(move |k| (s, k)))
            .map(|(s, k)| flux(s, k))
            .collect();
        Rain { cells, flux }
    }
}

/// The lee's reach `LEE_FACTOR · H_m` by step, height and band: `H_m` of
/// the moist adiabat that rises from the sea row's temperature and the
/// surface pressure, read every [`REACH_STEP`].
struct ReachTable {
    levels: usize,
    /// Step `s`, level `j` at `s × levels + j`; one reach per band.
    rows: Vec<[f64; ZONAL_BANDS]>,
}

impl ReachTable {
    /// The table up to the height `top`, m.
    fn new(forcing: &Forcing, top: f64) -> ReachTable {
        // One level above `top`, so a height just under it has a neighbour.
        let levels = (top / REACH_STEP).ceil() as usize + 2;
        let air = forcing.air.partial_pressures();
        let boiling = boiling_temperature(Pascal::from(forcing.pressure));
        let mut rows = vec![[f64::INFINITY; ZONAL_BANDS]; SEASON_STEPS * levels];
        for step in 0..SEASON_STEPS {
            #[allow(clippy::needless_range_loop)] // `band` also reads the profile
            for band in 0..ZONAL_BANDS {
                let sea = forcing.profile.sea(band, step);
                // A boiling sea has no saturated column: no shadow.
                if boiling.is_some_and(|b| sea.0 >= b.0) {
                    continue;
                }
                let (mut t, mut p) = (sea, forcing.pressure);
                for j in 0..levels {
                    let h = saturation_scale_height(&air, t, p, forcing.gravity);
                    rows[step * levels + j][band] = LEE_FACTOR * h.0;
                    (t, p) = moist_ascent(&air, t, p, forcing.gravity, Metre(REACH_STEP));
                }
            }
        }
        ReachTable { levels, rows }
    }

    /// The reach at the height `z` (m, 0 or more) and `x = sin φ` at
    /// `step`: linear in `z` between rows, then [`band_value`] between
    /// band centres. Not finite where a row it reads is not.
    fn reach(&self, step: usize, z: f64, x: f64) -> f64 {
        let at = (z / REACH_STEP).max(0.0);
        let j = (at.floor() as usize).min(self.levels - 2);
        let (lower, upper) = (
            band_value(&self.rows[step * self.levels + j], x),
            band_value(&self.rows[step * self.levels + j + 1], x),
        );
        lower + (upper - lower) * (at - j as f64)
    }
}

/// The precipitation of every cell of `grid` at every season step,
/// kg m⁻² s⁻¹, on a body of radius `radius` whose cells stand at `height`
/// metres above the datum, with the sea mask `sea` (1 under the sea).
/// None when the forcing carries no water cycle.
///
/// Per step, a cell takes the band rain `P̃` at its `x = sin φ`
/// (`band_value` of the engine's `E + net`, at least 0), weighted by
/// the inland decay of its distance to the sea, by the loss of rain on
/// and beside a sea colder than its latitude (`currents`, the anomaly of
/// [`currents`](super::currents); `cold_sea_rain`), on a continent by
/// the side ([`land_wave`]) and by the relief weight
/// of its relief: the rise above its local base (`local_rise` within
/// `BASE_RADIUS`), the shadow and the crest of its upwind window
/// (`upwind`, the shadow over the land since the sea only: the sea
/// resets the air), over a surface whose sea cells stand at 0, so a
/// trench casts no shadow. The lee's reach is read from the reach table
/// at the crest that casts the shadow, the top of the land run
/// (`h + h_r`). The weights are then scaled so that the area-weighted
/// mean of each band's cells is the engine's `P_b`, by a scale
/// continuous in `x` over each run of consecutive bands that have rain
/// and their full weight: linear between the band centres, constant
/// beyond the run's outermost ones (`continuous_scale`), so the rain
/// does not step at the edges inside a run. Where the weights of a band
/// vanish (no sea, an infinite decay), the decay and the loss are dropped, then the
/// band rain, then the relief, so the band still keeps its rain. Such a
/// band, a band without rain, and a band whose node would come out
/// negative (peeled off its run, the rest re-solved) take one factor of
/// their own instead (the scale then steps at their edges).
///
/// # Panics
///
/// When `height`, `sea`, `distance` (the distance to the sea,
/// `sea_distance`) or `currents` does not hold one value per cell.
pub(crate) fn precipitation(
    forcing: &Forcing,
    grid: &Grid,
    radius: Metre,
    height: &[f32],
    sea: &[u8],
    distance: &[f32],
    currents: &[f32],
) -> Option<Rain> {
    let water = forcing.water.as_ref()?;
    let cells = grid.cell_count();
    assert_eq!(height.len(), cells, "one height per cell");
    assert_eq!(sea.len(), cells, "one flag per cell");
    assert_eq!(distance.len(), cells, "one distance per cell");
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    assert_eq!(currents.len(), cells, "one anomaly per cell");
    let xs: Vec<f64> = (0..cells).map(|k| grid.point(k)[2]).collect();
    let cold = faded_from(
        grid,
        &cell_points(grid),
        radius,
        currents.iter().map(|&anomaly| (-anomaly).max(0.0)),
        RAIN_LENGTH,
    );
    let mut decay: Vec<f64> = (0..cells)
        .map(|k| {
            let latitude = Radian(xs[k].abs().min(1.0).asin());
            inland_decay(Metre(f64::from(distance[k])))
                * cold_sea_rain(f64::from(cold[k]), latitude, water.hadley_edge())
        })
        .collect();
    let continent = continents(grid, radius, sea);
    let edge = water.hadley_edge();
    let wave = land_wave(grid, radius, forcing.rotation, &continent, &decay, edge);
    for (d, w) in decay.iter_mut().zip(&wave) {
        *d *= w;
    }
    let surface: Vec<f32> = (0..cells)
        .map(|k| if wet[k] { 0.0 } else { height[k] })
        .collect();
    let wind = upwind(
        grid,
        radius,
        &surface,
        &wet,
        water.hadley_edge(),
        UPWIND_WINDOW,
    );
    let rise = local_rise(grid, radius, &surface, BASE_RADIUS);
    let top = wind.crest.iter().fold(0.0_f32, |a, &c| a.max(c));
    let table = ReachTable::new(forcing, f64::from(top));
    let bands: Vec<usize> = xs.iter().map(|&x| band_of(x)).collect();
    let areas: Vec<f64> = (0..cells).map(|k| grid.area(k)).collect();
    let mut band_area = [0.0; ZONAL_BANDS];
    for k in 0..cells {
        band_area[bands[k]] += areas[k];
    }

    // The cells of a step run in parallel, each value reading only the
    // inputs; the per-band sums are added serially in cell order, and the
    // steps run one after the other in reused buffers: the same bytes at
    // any thread count, the memory of one step.
    let mut flux = vec![0.0_f32; SEASON_STEPS * cells];
    let (mut local, mut relief, mut weights) = (Vec::new(), Vec::new(), Vec::new());
    for (step, out) in flux.chunks_mut(cells).enumerate() {
        let engine: [f64; ZONAL_BANDS] = std::array::from_fn(|b| water.precipitation(b, step).0);
        xs.par_iter()
            .map(|&x| band_value(&engine, x).max(0.0))
            .collect_into_vec(&mut local);
        (0..cells)
            .into_par_iter()
            .map(|k| {
                if wind.shadow[k] > 0.0 {
                    let reach = table.reach(step, f64::from(wind.crest[k].max(0.0)), xs[k]);
                    relief_weight(
                        Metre(f64::from(rise[k])),
                        Metre(f64::from(wind.shadow[k])),
                        Metre(reach),
                    )
                } else {
                    relief_weight(Metre(f64::from(rise[k])), Metre(0.0), Metre(f64::NAN))
                }
            })
            .collect_into_vec(&mut relief);
        // The sums of `area × Q` for the four weights, per band.
        let mut sums = [[0.0; 4]; ZONAL_BANDS];
        for k in 0..cells {
            let a = areas[k];
            let s = &mut sums[bands[k]];
            s[0] += a * local[k] * decay[k] * relief[k];
            s[1] += a * local[k] * relief[k];
            s[2] += a * relief[k];
            s[3] += a;
        }
        let weight: [usize; ZONAL_BANDS] =
            std::array::from_fn(|b| sums[b].iter().position(|&s| s > 0.0).unwrap_or(3));
        (0..cells)
            .into_par_iter()
            .map(|k| match weight[bands[k]] {
                0 => local[k] * decay[k] * relief[k],
                1 => local[k] * relief[k],
                2 => relief[k],
                _ => 1.0,
            })
            .collect_into_vec(&mut weights);
        let target: [f64; ZONAL_BANDS] = std::array::from_fn(|b| engine[b] * band_area[b]);
        let solvable: [bool; ZONAL_BANDS] =
            std::array::from_fn(|b| weight[b] == 0 && engine[b] > 0.0);
        let scale = continuous_scale(&weights, &xs, &bands, &areas, &target, &solvable);
        let factor: [f64; ZONAL_BANDS] = std::array::from_fn(|b| {
            if band_area[b] > 0.0 {
                target[b] / sums[b][weight[b]].max(f64::MIN_POSITIVE)
            } else {
                0.0
            }
        });
        out.par_iter_mut().enumerate().for_each(|(k, q)| {
            let c = scale.at(bands[k], xs[k]).unwrap_or(factor[bands[k]]);
            *q = (c * weights[k]) as f32;
        });
    }
    Some(Rain { cells, flux })
}

/// The continuous scale of one step: the node values at the band
/// centres, and the run of bands each band belongs to (None for a band
/// that keeps a factor of its own).
#[derive(Debug)]
struct Scale {
    nodes: [f64; ZONAL_BANDS],
    run: [Option<(usize, usize)>; ZONAL_BANDS],
}

impl Scale {
    /// The scale at `x = sin φ` of a cell of `band`, or None when the
    /// band keeps a factor of its own.
    fn at(&self, band: usize, x: f64) -> Option<f64> {
        let (lo, hi) = self.run[band]?;
        Some(
            run_segment(x, lo, hi)
                .iter()
                .map(|&(node, part)| part * self.nodes[node])
                .sum(),
        )
    }
}

/// The two nodes a cell at `x = sin φ` reads in the run of bands
/// `lo..=hi`, with their parts: linear between the run's band centres
/// (as [`band_value`] reads them), and constant at the outermost node
/// beyond the run's outermost centres, the poles included (no
/// extrapolation, so non-negative nodes give a non-negative scale).
fn run_segment(x: f64, lo: usize, hi: usize) -> [(usize, f64); 2] {
    if lo == hi {
        return [(lo, 1.0), (lo, 0.0)];
    }
    let (i, u) = band_segment(x);
    let t = (i as f64 + u).clamp(lo as f64, hi as f64);
    let i = (t.floor() as usize).min(hi - 1);
    let u = t - i as f64;
    [(i, 1.0 - u), (i + 1, u)]
}

/// The maximal runs `(lo, hi)` of consecutive bands where `solvable`.
fn runs(solvable: &[bool; ZONAL_BANDS]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut b = 0;
    while b < ZONAL_BANDS {
        if solvable[b] {
            let lo = b;
            while b + 1 < ZONAL_BANDS && solvable[b + 1] {
                b += 1;
            }
            runs.push((lo, b));
        }
        b += 1;
    }
    runs
}

/// The continuous scale `s(x)` of one step, on each maximal run of
/// consecutive `solvable` bands (the caller's: on the full weight, with
/// some rain): linear in `x = sin φ` between the run's band centres,
/// constant beyond its outermost ones ([`run_segment`]), with node values
/// `c_b` such that every band of the run keeps `target[b]`:
/// `Σ_{k∈b} a_k q_k s(x_k) = target[b]`, with `q` the cells' weights,
/// `xs` their `x`, `bands` their bands and `areas` their areas. A cell
/// reads the centres of its own band and of the one beyond its nearer
/// edge, so each run's system is tridiagonal: solved by the Thomas
/// algorithm, whose pivots stay positive since each row is diagonally
/// dominant (a cell puts at least half its weight on its own centre).
///
/// A band outside the runs keeps a factor of its own. When a run's
/// system is singular (a pivot zero or not finite) or a node comes out
/// negative or not finite, only that band is peeled off ([`solve`] names
/// it): it keeps a factor of its own, as a dry band does, and the
/// sub-runs on each side are solved again, with the same end rule, until
/// every node is valid (each failing pass peels a band of 36, so 37
/// passes at most: 36 peels and a final pass).
fn continuous_scale(
    q: &[f64],
    xs: &[f64],
    bands: &[usize],
    areas: &[f64],
    target: &[f64; ZONAL_BANDS],
    solvable: &[bool; ZONAL_BANDS],
) -> Scale {
    let mut solvable = *solvable;
    // Each pass peels at least one band, or ends: 37 passes at most (36
    // peels and a final pass with no run left to fail).
    for _ in 0..=ZONAL_BANDS {
        let all = runs(&solvable);
        let mut run = [None; ZONAL_BANDS];
        for &(lo, hi) in &all {
            run[lo..=hi].fill(Some((lo, hi)));
        }
        // Row `b`: the coefficients of `c_{b−1}`, `c_b`, `c_{b+1}`.
        let mut rows = [[0.0; 3]; ZONAL_BANDS];
        for k in 0..q.len() {
            let b = bands[k];
            let Some((lo, hi)) = run[b] else { continue };
            let w = areas[k] * q[k];
            for (node, part) in run_segment(xs[k], lo, hi) {
                // `node` is `b − 1`, `b` or `b + 1` by construction.
                let column = node + 1 - b;
                rows[b][column] += w * part;
            }
        }
        let mut nodes = [0.0; ZONAL_BANDS];
        let mut peeled = false;
        for (lo, hi) in all {
            if let Err(bad) = solve(&rows[lo..=hi], &target[lo..=hi], &mut nodes[lo..=hi]) {
                solvable[lo + bad] = false;
                peeled = true;
            }
        }
        if !peeled {
            return Scale { nodes, run };
        }
    }
    unreachable!("each pass peels a band of 36")
}

/// Solves the tridiagonal system `rows` (each the coefficients of the
/// previous, own and next unknown) for `rhs` by the Thomas algorithm,
/// into `nodes`. On failure, the index of the band to peel: the first
/// whose pivot is zero or not finite, else the first node not finite,
/// else the most negative node.
fn solve(rows: &[[f64; 3]], rhs: &[f64], nodes: &mut [f64]) -> Result<(), usize> {
    let n = rows.len();
    let (mut upper, mut right) = (vec![0.0; n], vec![0.0; n]);
    for b in 0..n {
        let [lower, diagonal, up] = rows[b];
        let (previous_upper, previous_right) = if b > 0 {
            (upper[b - 1], right[b - 1])
        } else {
            (0.0, 0.0)
        };
        let pivot = diagonal - lower * previous_upper;
        if !(pivot.is_finite() && pivot != 0.0) {
            return Err(b);
        }
        upper[b] = up / pivot;
        right[b] = (rhs[b] - lower * previous_right) / pivot;
    }
    for b in (0..n).rev() {
        let next = if b + 1 < n { nodes[b + 1] } else { 0.0 };
        nodes[b] = right[b] - upper[b] * next;
    }
    if let Some(b) = nodes.iter().position(|c| !c.is_finite()) {
        return Err(b);
    }
    let (lowest, &value) = nodes
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .expect("a run holds a band");
    if value < 0.0 { Err(lowest) } else { Ok(()) }
}

#[cfg(test)]
#[path = "rain_tests.rs"]
mod tests;
