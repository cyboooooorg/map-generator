//! The precipitation of every cell at every season step: the system
//! engine's band rain spread over the cells by the distance to the sea
//! and by the relief, then scaled (continuously across the bands) so
//! each band keeps the engine's value
//! (`docs/science/precipitation.md`, "Mountains: a wet side and a dry
//! side"; the water cycle owns the band totals, the map only shares them
//! out).

use science::energy_balance::orography::{
    BASE_RADIUS, LEE_FACTOR, UPWIND_WINDOW, inland_decay, relief_weight, saturation_scale_height,
};
use science::radiation::column::moist_ascent;
use science::units::{Metre, Pascal};
use science::water::boiling_temperature;
use timeline::{SEASON_STEPS, ZONAL_BANDS};

use super::{Forcing, band_of, band_segment, band_value, local_rise, upwind};
use crate::grid::Grid;
use crate::stats::distance_to;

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
/// ([`band_value`] of the engine's `E + net`, at least 0), weighted by
/// the inland decay of its distance to the sea and by the relief weight
/// of its relief: the rise above its local base ([`local_rise`] within
/// [`BASE_RADIUS`]), the shadow and the crest of its upwind window
/// ([`upwind`], the shadow over the land since the sea only: the sea
/// resets the air), over a surface whose sea cells stand at 0, so a
/// trench casts no shadow. The lee's reach is read from the reach table
/// at the crest that casts the shadow, the top of the land run
/// (`h + h_r`). The weights are then scaled so that the area-weighted
/// mean of each band's cells is the engine's `P_b`, by a scale
/// continuous in `x`: linear between the band centres
/// ([`continuous_scale`]), so the rain does not step at the band edges.
/// Where the weights of a band vanish (no sea, an infinite decay), the
/// decay is dropped, then the band rain, then the relief, so the band
/// still keeps its rain. At a step where a band falls back so, or where
/// the continuous scale has no solution that stays positive, each band
/// takes one factor of its own instead (the scale then steps at the
/// edges).
///
/// # Panics
///
/// When `height` or `sea` does not hold one value per cell.
pub fn precipitation(
    forcing: &Forcing,
    grid: &Grid,
    radius: Metre,
    height: &[f32],
    sea: &[u8],
) -> Option<Rain> {
    let water = forcing.water.as_ref()?;
    let cells = grid.cell_count();
    assert_eq!(height.len(), cells, "one height per cell");
    assert_eq!(sea.len(), cells, "one flag per cell");
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    let decay: Vec<f64> = distance_to(grid, radius, &wet, None)
        .iter()
        .map(|&d| inland_decay(Metre(f64::from(d))))
        .collect();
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
    let xs: Vec<f64> = (0..cells).map(|k| grid.point(k)[2]).collect();
    let bands: Vec<usize> = xs.iter().map(|&x| band_of(x)).collect();
    let areas: Vec<f64> = (0..cells).map(|k| grid.area(k)).collect();
    let mut band_area = [0.0; ZONAL_BANDS];
    for k in 0..cells {
        band_area[bands[k]] += areas[k];
    }

    let mut flux = Vec::with_capacity(SEASON_STEPS * cells);
    let (mut local, mut relief, mut weights) =
        (vec![0.0; cells], vec![0.0; cells], vec![0.0; cells]);
    for step in 0..SEASON_STEPS {
        let engine: [f64; ZONAL_BANDS] = std::array::from_fn(|b| water.precipitation(b, step).0);
        // The sums of `area × Q` for the four weights, per band.
        let mut sums = [[0.0; 4]; ZONAL_BANDS];
        for k in 0..cells {
            local[k] = band_value(&engine, xs[k]).max(0.0);
            relief[k] = if wind.shadow[k] > 0.0 {
                let reach = table.reach(step, f64::from(wind.crest[k].max(0.0)), xs[k]);
                relief_weight(
                    Metre(f64::from(rise[k])),
                    Metre(f64::from(wind.shadow[k])),
                    Metre(reach),
                )
            } else {
                relief_weight(Metre(f64::from(rise[k])), Metre(0.0), Metre(f64::NAN))
            };
            let a = areas[k];
            let s = &mut sums[bands[k]];
            s[0] += a * local[k] * decay[k] * relief[k];
            s[1] += a * local[k] * relief[k];
            s[2] += a * relief[k];
            s[3] += a;
        }
        let weight: [usize; ZONAL_BANDS] =
            std::array::from_fn(|b| sums[b].iter().position(|&s| s > 0.0).unwrap_or(3));
        for k in 0..cells {
            weights[k] = match weight[bands[k]] {
                0 => local[k] * decay[k] * relief[k],
                1 => local[k] * relief[k],
                2 => relief[k],
                _ => 1.0,
            };
        }
        let target: [f64; ZONAL_BANDS] = std::array::from_fn(|b| engine[b] * band_area[b]);
        let nodes = weight
            .iter()
            .all(|&w| w == 0)
            .then(|| continuous_scale(&weights, &xs, &bands, &areas, &target))
            .flatten();
        match nodes {
            Some(nodes) => {
                flux.extend((0..cells).map(|k| (band_value(&nodes, xs[k]) * weights[k]) as f32))
            }
            None => {
                let factor: [f64; ZONAL_BANDS] = std::array::from_fn(|b| {
                    if band_area[b] > 0.0 {
                        target[b] / sums[b][weight[b]].max(f64::MIN_POSITIVE)
                    } else {
                        0.0
                    }
                });
                flux.extend((0..cells).map(|k| (factor[bands[k]] * weights[k]) as f32));
            }
        }
    }
    Some(Rain { cells, flux })
}

/// The node values `c_b` of the continuous scale `s(x)`, the
/// [`band_value`] of `c` (linear in `x = sin φ` between the band centres,
/// extrapolated poleward of the outermost ones), such that every band `b`
/// keeps `target[b]`: `Σ_{k∈b} a_k q_k s(x_k) = target[b]`, with `q` the
/// cells' weights, `xs` their `x`, `bands` their bands and `areas` their
/// areas. A cell reads the centres of its own band and of the one beyond
/// its nearer edge, so the system is tridiagonal: solved by the Thomas
/// algorithm, whose pivots stay positive since each row is diagonally
/// dominant (a cell puts at least half its weight on its own centre).
///
/// None when the system is singular (a pivot zero or not finite), or when
/// a node or the scale at a pole is negative or not finite: the caller
/// then falls back to one factor per band.
fn continuous_scale(
    q: &[f64],
    xs: &[f64],
    bands: &[usize],
    areas: &[f64],
    target: &[f64; ZONAL_BANDS],
) -> Option<[f64; ZONAL_BANDS]> {
    // Row `b`: the coefficients of `c_{b−1}`, `c_b`, `c_{b+1}`.
    let mut rows = [[0.0; 3]; ZONAL_BANDS];
    for k in 0..q.len() {
        let (i, u) = band_segment(xs[k]);
        let w = areas[k] * q[k];
        for (node, part) in [(i, 1.0 - u), (i + 1, u)] {
            // `node` is `b − 1`, `b` or `b + 1` by construction.
            let column = (node + 1).checked_sub(bands[k]).filter(|&c| c < 3)?;
            rows[bands[k]][column] += w * part;
        }
    }
    let (mut upper, mut rhs) = ([0.0; ZONAL_BANDS], [0.0; ZONAL_BANDS]);
    for b in 0..ZONAL_BANDS {
        let [lower, diagonal, up] = rows[b];
        let (previous_upper, previous_rhs) = if b > 0 {
            (upper[b - 1], rhs[b - 1])
        } else {
            (0.0, 0.0)
        };
        let pivot = diagonal - lower * previous_upper;
        if !(pivot.is_finite() && pivot != 0.0) {
            return None;
        }
        upper[b] = up / pivot;
        rhs[b] = (target[b] - lower * previous_rhs) / pivot;
    }
    let mut nodes = [0.0; ZONAL_BANDS];
    for b in (0..ZONAL_BANDS).rev() {
        let next = if b + 1 < ZONAL_BANDS {
            nodes[b + 1]
        } else {
            0.0
        };
        nodes[b] = rhs[b] - upper[b] * next;
    }
    let poles = [band_value(&nodes, -1.0), band_value(&nodes, 1.0)];
    nodes
        .iter()
        .chain(&poles)
        .all(|&c| c.is_finite() && c >= 0.0)
        .then_some(nodes)
}

#[cfg(test)]
#[path = "rain_tests.rs"]
mod tests;
