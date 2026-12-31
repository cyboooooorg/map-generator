//! The wet east and the dry west of the continents on the map: the law of
//! [`science::energy_balance::land_wave`] along each parallel.

use rayon::prelude::*;
use science::energy_balance::land_wave::{rising_rain, wave_reach};
use science::units::{Day, Metre, Radian, Second};

use super::wind::{Ring, row_count, row_latitude, row_of};
use crate::grid::Grid;

/// The rising of the air over each sample of a ring, from whether it is
/// land (`heat`, 1 or 0) and the share `step` of the wave's reach between
/// two samples: `Q − T`, `T` relaxing to `Q` westward over the reach, all
/// round the ring. The samples run eastward.
fn rising(heat: &[f64], step: f64) -> Vec<f64> {
    // A reach without end leaves the ring's mean: the limit of the sums.
    let step = step.max(f64::MIN_POSITIVE);
    let (keep, gain) = ((-step).exp(), -(-step).exp_m1());
    // The warmth that enters the last sample from the first, its east.
    let turn = -(-step * heat.len() as f64).exp_m1();
    let mut warmth = heat
        .iter()
        .enumerate()
        .map(|(j, q)| q * (-step * j as f64).exp())
        .sum::<f64>()
        * (gain / turn);
    let mut rise = vec![0.0; heat.len()];
    for (r, q) in rise.iter_mut().zip(heat).rev() {
        warmth = warmth * keep + q * gain;
        *r = q - warmth;
    }
    rise
}

/// The weight the wave gives the rain of every cell, 1 at sea. The mean
/// weight of each parallel's land is 1, each cell counted by the `rain`
/// it has without the wave: the rule moves rain along the parallel, over
/// the land only. West is the side the planet turns away
/// from, whatever its tilt: the map's north is the pole it turns round
/// eastward, as for the winds ([`super::upwind`]).
pub(super) fn land_wave(
    grid: &Grid,
    radius: Metre,
    rotation: Day,
    wet: &[bool],
    rain: &[f64],
    hadley_edge: Radian,
) -> Vec<f64> {
    let rows: Vec<Option<(Ring, Vec<f64>)>> = (0..row_count(grid))
        .into_par_iter()
        .map(|row| {
            let ring = Ring::new(grid, row)?;
            let latitude = Radian(row_latitude(grid, row).abs());
            let heat: Vec<f64> = ring
                .cells
                .iter()
                .map(|&k| f64::from(u8::from(!wet[k])))
                .collect();
            let on_land = |w: &[f64]| -> f64 {
                let cells = ring.cells.iter().zip(&heat);
                w.iter()
                    .zip(cells)
                    .map(|(w, (&k, q))| w * q * rain[k])
                    .sum()
            };
            let land = on_land(&vec![1.0; heat.len()]);
            if land == 0.0 {
                return None;
            }
            let reach = wave_reach(latitude, Second::from(rotation), radius);
            let mut weight = rising(&heat, ring.arc * radius.0 / reach.0);
            for w in &mut weight {
                *w = rising_rain(*w, latitude, hadley_edge);
            }
            let mean = on_land(&weight) / land;
            for w in &mut weight {
                *w /= mean;
            }
            Some((ring, weight))
        })
        .collect();
    (0..wet.len())
        .into_par_iter()
        .map(|k| {
            let p = grid.point(k);
            match &rows[row_of(grid, p)] {
                Some((ring, weight)) if !wet[k] => weight[ring.sample_of(p)],
                _ => 1.0,
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "land_wave_tests.rs"]
mod tests;
