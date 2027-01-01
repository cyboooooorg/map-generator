//! The warm and cold sides of the oceans on the map: the anomaly of
//! [`science::energy_balance::gyre`] on every sea cell, from its place
//! between the two continents that close its parallel.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use rayon::prelude::*;
use science::energy_balance::gyre::{REACH, anomaly};
use science::units::{Metre, Radian};
use science::water::TRIPLE_POINT_TEMPERATURE;
use timeline::{SEASON_STEPS, ZONAL_BANDS};

use super::wind::{Ring, sample_angle};
use super::{Forcing, band_value};
use crate::grid::Grid;
use crate::stats::connected_sets;

/// Calibration: the least area of a land that bounds an ocean, 3 million
/// km², chosen for the fit of the law (study 110, § 2): Earth's
/// continents, without its islands. The same on a planet of any size.
const CONTINENT_AREA: f64 = 3e12;

/// Calibration: the least width of an ocean, 2000 km, chosen for the fit
/// of the law (study 110, § 2). The same on a planet of any size.
const OCEAN_WIDTH: Metre = Metre(2e6);

/// Definition: the rows of the table the law is computed on, one every
/// half degree from the south pole (row 0) to the north pole. The law is
/// smooth: the cells read the table linearly, which costs far less than
/// the law on each cell.
pub(super) const ROWS: usize = 361;

/// Definition: the columns of the table, one every half degree from
/// longitude 0.
pub(super) const COLUMNS: usize = 720;

/// Definition: the angle between two rows or columns of the table, half a
/// degree.
pub(super) const STEP: f64 = PI / (ROWS - 1) as f64;

/// The latitude of the table's row `row`, rad.
pub(super) fn latitude_of(row: usize) -> f64 {
    row as f64 * STEP - FRAC_PI_2
}

/// The sea between two continents along a parallel: `count` samples of
/// its ring from `first`, islands included.
struct Ocean {
    first: usize,
    count: usize,
    /// Whether it opens, poleward, on the westerlies: without them the
    /// winds turn no gyre in it.
    gyre: bool,
}

/// One parallel: its ring's samples (none at a pole) and its oceans.
struct Row {
    ring: Option<Ring>,
    /// Whether no continent crosses it.
    open: bool,
    /// Whether it is an open sea that reaches the westerlies.
    open_gyre: bool,
    oceans: Vec<Ocean>,
}

/// The land cells of `grid` in a connected land of at least
/// [`CONTINENT_AREA`].
pub(super) fn continents(grid: &Grid, radius: Metre, sea: &[u8]) -> Vec<bool> {
    let least = CONTINENT_AREA / (radius.0 * radius.0);
    let mut continent = vec![false; sea.len()];
    for land in connected_sets(grid, |k| sea[k] != 1) {
        if land.iter().map(|&k| grid.area(k)).sum::<f64>() >= least {
            for k in land {
                continent[k] = true;
            }
        }
    }
    continent
}

/// The table's row `row` and its oceans, their `gyre` not known yet.
fn read_row(grid: &Grid, radius: Metre, continent: &[bool], row: usize) -> Row {
    let nearest = (row as f64 * STEP / sample_angle(grid)).round() as usize;
    let Some(ring) = Ring::new(grid, nearest) else {
        return Row {
            ring: None,
            open: true,
            open_gyre: false,
            oceans: Vec::new(),
        };
    };
    let m = ring.cells.len();
    let walls: Vec<usize> = (0..m).filter(|&j| continent[ring.cells[j]]).collect();
    let oceans = (0..walls.len())
        .map(|i| {
            let next = if i + 1 < walls.len() {
                walls[i + 1]
            } else {
                walls[0] + m
            };
            Ocean {
                first: walls[i] + 1,
                count: next - walls[i] - 1,
                gyre: false,
            }
        })
        .filter(|o| o.count as f64 * ring.arc * radius.0 >= OCEAN_WIDTH.0)
        .collect();
    Row {
        open: walls.is_empty(),
        open_gyre: false,
        ring: Some(ring),
        oceans,
    }
}

/// Whether `ocean`, on a ring of longitude step `step`, meets along the
/// meridians a sea of `poleward` that reaches the westerlies.
fn opens_on(ocean: &Ocean, step: f64, poleward: &Row) -> bool {
    let Some(ring) = &poleward.ring else {
        return poleward.open_gyre;
    };
    let (a, b) = (
        ocean.first as f64 * step,
        (ocean.first + ocean.count) as f64 * step,
    );
    poleward.open_gyre
        || poleward.oceans.iter().filter(|o| o.gyre).any(|o| {
            let (c, d) = (
                o.first as f64 * ring.step,
                (o.first + o.count) as f64 * ring.step,
            );
            [-TAU, 0.0, TAU]
                .iter()
                .any(|shift| a < d + shift && c + shift < b)
        })
}

/// The table's rows with their oceans, each marked by whether a gyre
/// turns in it: whether it opens, poleward, on the westerlies.
fn read_rows(grid: &Grid, radius: Metre, continent: &[bool], edge: Radian) -> Vec<Row> {
    let mut rows: Vec<Row> = (0..ROWS)
        .into_par_iter()
        .map(|r| read_row(grid, radius, continent, r))
        .collect();
    // From each pole to the equator: whether the poleward row reaches the
    // westerlies is known.
    let last = ROWS - 1;
    let westerlies = |r: usize| edge.0 < FRAC_PI_2 && latitude_of(r).abs() >= edge.0;
    for pole in [0, last] {
        rows[pole].open_gyre = westerlies(pole);
    }
    for i in 1..=last / 2 {
        for (r, poleward) in [(i, i - 1), (last - i, last - i + 1)] {
            let past = westerlies(r);
            let step = rows[r].ring.as_ref().map_or(0.0, |ring| ring.step);
            for o in 0..rows[r].oceans.len() {
                rows[r].oceans[o].gyre =
                    past || opens_on(&rows[r].oceans[o], step, &rows[poleward]);
            }
            let next = &rows[poleward];
            let reaches = past || next.open_gyre || next.oceans.iter().any(|o| o.gyre);
            rows[r].open_gyre = rows[r].open && reaches;
        }
    }
    rows
}

/// The law on the table, K; NaN on a continent, where it has no value.
fn law(forcing: &Forcing, continent: &[bool], rows: &[Row], edge: Radian) -> Vec<Vec<f64>> {
    let year: [f64; ZONAL_BANDS] = std::array::from_fn(|b| {
        (0..SEASON_STEPS)
            .map(|s| forcing.profile.sea(b, s).0)
            .sum::<f64>()
            / SEASON_STEPS as f64
    });
    let at = |latitude: f64| band_value(&year, latitude.sin()).max(TRIPLE_POINT_TEMPERATURE.0);
    (0..ROWS)
        .into_par_iter()
        .map(|r| {
            let latitude = latitude_of(r);
            let slope = at(latitude + REACH.0) - at(latitude - REACH.0);
            // Definition: the centred difference over twice the reach.
            let gradient = slope * latitude.signum() / (2.0 * REACH.0);
            let Some(ring) = &rows[r].ring else {
                return vec![0.0; COLUMNS];
            };
            let m = ring.cells.len();
            (0..COLUMNS)
                .map(|c| {
                    let j = (c as f64 * STEP / ring.step).round() as usize % m;
                    if continent[ring.cells[j]] {
                        return f64::NAN;
                    }
                    rows[r]
                        .oceans
                        .iter()
                        .filter(|o| o.gyre)
                        .find_map(|o| {
                            let from = (j + m - o.first % m) % m;
                            (from < o.count).then(|| (from as f64 + 0.5) / o.count as f64)
                        })
                        .map_or(0.0, |across| {
                            anomaly(gradient, Radian(latitude.abs()), edge, across)
                        })
                })
                .collect()
        })
        .collect()
}

/// `law` averaged along the meridian over [`REACH`] on each side, as far
/// as the first continent.
fn smooth(law: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let side = (REACH.0 / STEP).round() as usize;
    (0..ROWS)
        .into_par_iter()
        .map(|r| {
            let (south, north) = (&law[r.saturating_sub(side)..r], &law[r + 1..]);
            (0..COLUMNS)
                .map(|c| {
                    if law[r][c].is_nan() {
                        return f64::NAN;
                    }
                    let sea = |row: &&Vec<f64>| !row[c].is_nan();
                    let south = south.iter().rev().take_while(sea);
                    let north = north.iter().take(side).take_while(sea);
                    let window = south.chain(north).chain([&law[r]]);
                    mean(window.map(|row| (row[c], 1.0)))
                })
                .collect()
        })
        .collect()
}

/// The anomaly of every cell, K: 0 on land, on a world without a water
/// cycle, under another liquid than water, and where the law gives none
/// on the cell's parallel nor on those averaged with it. The law gives
/// none on a parallel no continent crosses, nor in a sea too narrow or
/// closed short of the westerlies; there are no westerlies when the
/// Hadley cell reaches the pole.
///
/// The law of each parallel is averaged along the meridian over [`REACH`]
/// on each side, as far as the first continent: the tip of a continent
/// would otherwise cut the sea along a parallel, and a sea would otherwise
/// take the anomaly of the ocean across an isthmus.
///
/// `dT/dφ` is that of the sea's yearly mean, held at the freezing point
/// where it is colder: the water under the ice has no gradient, though the
/// anomaly of the open sea fades up to twice [`REACH`] past the ice's edge.
pub(crate) fn currents(forcing: &Forcing, grid: &Grid, radius: Metre, sea: &[u8]) -> Vec<f32> {
    let cells = grid.cell_count();
    let Some(water) = forcing.water.as_ref().filter(|_| !forcing.other_sea) else {
        return vec![0.0; cells];
    };
    let edge = water.hadley_edge();
    let continent = continents(grid, radius, sea);
    let rows = read_rows(grid, radius, &continent, edge);
    let table = smooth(&law(forcing, &continent, &rows, edge));
    (0..cells)
        .into_par_iter()
        .map(|k| {
            if sea[k] != 1 {
                return 0.0;
            }
            let value = read_table(&table, grid.point(k));
            if value.is_nan() { 0.0 } else { value as f32 }
        })
        .collect()
}

/// The row of the table at or south of the unit vector `p`, short of the
/// last, and how far `p` is towards the next one, 0 to 1.
pub(super) fn table_row(p: [f64; 3]) -> (usize, f64) {
    let y = (p[2].clamp(-1.0, 1.0).asin() + FRAC_PI_2) / STEP;
    let r = (y as usize).min(ROWS - 2);
    (r, y - r as f64)
}

/// The table's value at the unit vector `p`, linear between its rows and
/// columns, without the NaN values.
pub(super) fn read_table(table: &[Vec<f64>], p: [f64; 3]) -> f64 {
    let (r, v) = table_row(p);
    let x = p[1].atan2(p[0]).rem_euclid(TAU) / STEP;
    let c = x as usize;
    let u = x - c as f64;
    let (west, east) = (c % COLUMNS, (c + 1) % COLUMNS);
    mean(
        [
            (table[r][west], (1.0 - u) * (1.0 - v)),
            (table[r][east], u * (1.0 - v)),
            (table[r + 1][west], (1.0 - u) * v),
            (table[r + 1][east], u * v),
        ]
        .into_iter(),
    )
}

/// The mean of `(value, weight)` pairs without the NaN values; NaN when
/// no weight is left.
fn mean(values: impl Iterator<Item = (f64, f64)>) -> f64 {
    let (sum, weight) = values
        .filter(|(value, _)| !value.is_nan())
        .fold((0.0, 0.0), |(s, w), (value, weight)| {
            (s + value * weight, w + weight)
        });
    sum / weight
}

#[cfg(test)]
#[path = "currents_tests.rs"]
mod tests;
