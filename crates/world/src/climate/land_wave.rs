//! The wet east and the dry west of the continents on the map: the law of
//! [`science::energy_balance::land_wave`] along each parallel.

use std::f64::consts::TAU;

use rayon::prelude::*;
use science::energy_balance::land_wave::{HALF_WIDTH, rising_rain, subtropics, wave_reach};
use science::units::{Day, Metre, Radian, Second};

use super::currents::{COLUMNS, ROWS, STEP, latitude_of, read_table, table_row};
use crate::grid::Grid;

/// The warmth the wave leaves over each sample of a parallel, from whether
/// it is a continent (`heat`, 1 or 0) and the share `step` of the wave's reach
/// between two samples: it relaxes to `heat` westward over the reach, all
/// round. The samples run eastward.
fn warmth(heat: &[f64], step: f64) -> Vec<f64> {
    // A reach without end leaves the parallel's mean: the sums' limit.
    let step = step.max(f64::MIN_POSITIVE);
    let (keep, gain) = ((-step).exp(), -(-step).exp_m1());
    // The warmth that enters the last sample from the first, its east.
    let turn = -(-step * heat.len() as f64).exp_m1();
    let mut now = heat
        .iter()
        .enumerate()
        .map(|(j, q)| q * (-step * j as f64).exp())
        .sum::<f64>()
        * (gain / turn);
    let mut out = vec![0.0; heat.len()];
    for (t, q) in out.iter_mut().zip(heat).rev() {
        now = now * keep + q * gain;
        *t = now;
    }
    out
}

/// The table's rows within [`HALF_WIDTH`] of `row`.
fn around(row: usize) -> std::ops::RangeInclusive<usize> {
    let side = (HALF_WIDTH.0 / STEP).round() as usize;
    row.saturating_sub(side)..=(row + side).min(ROWS - 1)
}

/// The warmth of the wave on the currents' table, averaged along the
/// meridian over [`HALF_WIDTH`] on each side, by area.
fn warmth_table(grid: &Grid, radius: Metre, rotation: Day, continent: &[bool]) -> Vec<Vec<f64>> {
    let rows: Vec<Vec<f64>> = (0..ROWS)
        .into_par_iter()
        .map(|r| {
            let latitude = latitude_of(r);
            let (z, ring) = latitude.sin_cos();
            let heat: Vec<f64> = (0..COLUMNS)
                .map(|c| {
                    let (s, x) = (c as f64 * STEP).sin_cos();
                    f64::from(u8::from(continent[grid.index_of([ring * x, ring * s, z])]))
                })
                .collect();
            let arc = TAU / COLUMNS as f64 * ring * radius.0;
            let reach = wave_reach(Radian(latitude), Second::from(rotation), radius);
            warmth(&heat, arc / reach.0)
        })
        .collect();
    (0..ROWS)
        .into_par_iter()
        .map(|r| {
            let area: f64 = around(r).map(|i| latitude_of(i).cos()).sum();
            (0..COLUMNS)
                .map(|c| {
                    let sum = around(r).map(|i| rows[i][c] * latitude_of(i).cos());
                    sum.sum::<f64>() / area
                })
                .collect()
        })
        .collect()
}

/// The weight the wave gives the rain of every cell of a `continent`, 1 at
/// sea and on islands, too small to heat the air as a continent does. The
/// continents within [`HALF_WIDTH`] of each parallel have a mean weight of
/// 1, each cell counted by its area and the `rain` weight it has before
/// (the relief's comes after), before the rule fades out of the subtropics
/// ([`subtropics`]): it moves rain over the continents,
/// along the parallels.
/// West is the side the planet turns away from, whatever its tilt: the
/// map's north is the pole seen from which it turns eastward, the pole of
/// the winds' easterlies.
pub(super) fn land_wave(
    grid: &Grid,
    radius: Metre,
    rotation: Day,
    continent: &[bool],
    rain: &[f64],
    hadley_edge: Radian,
) -> Vec<f64> {
    let table = warmth_table(grid, radius, rotation, continent);
    let mut weight: Vec<f64> = (0..continent.len())
        .into_par_iter()
        .map(|k| {
            if !continent[k] {
                return 1.0;
            }
            let p = grid.point(k);
            rising_rain(1.0 - read_table(&table, p))
        })
        .collect();
    // The continents' rain by row, without and with the wave, in cell order.
    let mut sums = vec![[0.0; 2]; ROWS];
    for k in (0..continent.len()).filter(|&k| continent[k]) {
        let (r, v) = table_row(grid.point(k));
        let share = grid.area(k) * rain[k];
        for (row, part) in [(r, 1.0 - v), (r + 1, v)] {
            sums[row][0] += share * part;
            sums[row][1] += share * part * weight[k];
        }
    }
    let scale: Vec<f64> = (0..ROWS)
        .map(|r| {
            let [before, after] =
                around(r).fold([0.0; 2], |s, i| [s[0] + sums[i][0], s[1] + sums[i][1]]);
            // No rain to move (no continent near, or no sea at all): any scale.
            if after > 0.0 { before / after } else { 1.0 }
        })
        .collect();
    weight.par_iter_mut().enumerate().for_each(|(k, w)| {
        if continent[k] {
            let p = grid.point(k);
            let (r, v) = table_row(p);
            let latitude = Radian(p[2].abs().min(1.0).asin());
            let even = scale[r] * (1.0 - v) + scale[r + 1] * v;
            *w = (*w * even).powf(subtropics(latitude, hadley_edge));
        }
    });
    weight
}

#[cfg(test)]
#[path = "land_wave_tests.rs"]
mod tests;
