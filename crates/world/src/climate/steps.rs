//! The step temperatures: every cell at every season step, computed here
//! and only here (later stages read [`Steps`], never recompute a
//! temperature their own way).

use science::units::Metre;
use timeline::{SEASON_STEPS, ZONAL_BANDS};

use super::{Forcing, band_of, band_value};
use crate::grid::Grid;
use crate::stats::{area_mean, distance_to};

/// The temperature of every cell of a grid at each of the
/// [`SEASON_STEPS`] season steps, K. The layout is private: read it
/// through [`Steps::at`].
#[derive(Clone, Debug, PartialEq)]
pub struct Steps {
    cells: usize,
    /// Step-major: step `s`, cell `k` at `s × cells + k`.
    kelvin: Vec<f32>,
}

impl Steps {
    /// The temperature of `cell` at `step` (0 the first step from the
    /// northern spring equinox), K.
    ///
    /// # Panics
    ///
    /// When `step` or `cell` is out of range.
    pub fn at(&self, step: usize, cell: usize) -> f32 {
        assert!(
            step < SEASON_STEPS && cell < self.cells,
            "step or cell out of range"
        );
        self.kelvin[step * self.cells + cell]
    }

    /// The cells each step holds.
    pub fn cell_count(&self) -> usize {
        self.cells
    }

    /// These steps with the anomaly of the ocean currents, K, on the sea
    /// and on the coasts (`coastal_air`), added to each cell at every step
    /// (the law is yearly, study 110).
    pub(crate) fn with_currents(mut self, anomaly: &[f32]) -> Self {
        for step in self.kelvin.chunks_exact_mut(self.cells) {
            for (t, a) in step.iter_mut().zip(anomaly) {
                *t += a;
            }
        }
        self
    }

    /// Steps of `cells` cells whose cell `k` at step `s` is `kelvin(s, k)`.
    #[cfg(test)]
    pub(crate) fn from_fn(cells: usize, kelvin: impl Fn(usize, usize) -> f32) -> Self {
        let kelvin = (0..SEASON_STEPS)
            .flat_map(|s| (0..cells).map(move |k| (s, k)))
            .map(|(s, k)| kelvin(s, k))
            .collect();
        Steps { cells, kelvin }
    }
}

/// The great-circle distance of every cell of `grid` to the nearest sea
/// cell (mask 1) of `sea`, on a body of radius `radius`: infinite on a
/// world without sea. Computed once per world, then passed to [`steps`]
/// and [`precipitation`](super::precipitation).
///
/// # Panics
///
/// When `sea` does not hold one flag per cell.
pub fn sea_distance(grid: &Grid, radius: Metre, sea: &[u8]) -> Vec<f32> {
    assert_eq!(sea.len(), grid.cell_count(), "one flag per cell");
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    distance_to(grid, radius, &wet, None)
}

/// Calibration: the coastal distance `L` of [`coast_weight`], 680 km
/// (560–850), fitted by least squares on the annual gains of twenty low
/// stations from 48 to 57 °N, Valentia to Irkutsk (NOAA NCEI, WMO normals
/// 1991–2020), against their great-circle distance to the nearest sea
/// (`docs/science/surface-temperature.md`, "Calibrations"; study 43, § 2).
pub const COAST_LENGTH: Metre = Metre(680e3);

/// The weight `w(d) = 1 − e^(−d/L)` of a land cell's seasonal swing at
/// the distance `distance` from the nearest sea, with `L` the
/// [`COAST_LENGTH`]: 0 on the coast, 0.63 at `L`, 1 at an infinite
/// distance.
pub fn coast_weight(distance: Metre) -> f64 {
    1.0 - (-distance.0 / COAST_LENGTH.0).exp()
}

/// The factor `w(d) / ⟨w⟩` of each cell's seasonal swing: on a land cell
/// (mask 0), its `coast_weight` at its great-circle distance `d` to the
/// nearest sea cell (`distance`, from [`sea_distance`]) over the
/// area-weighted mean `⟨w⟩` of the weights of the land cells of its band,
/// so the factors average to 1 over each band's land; 0 on a sea cell,
/// which takes the sea row. A world
/// without sea has `d` infinite, every factor 1. No cap (study 43; the
/// W3a design, "How the temperature is built").
///
/// # Panics
///
/// When `sea` or `distance` does not hold one value per cell.
pub fn coast_factors(grid: &Grid, sea: &[u8], distance: &[f32]) -> Vec<f64> {
    assert_eq!(sea.len(), grid.cell_count(), "one flag per cell");
    assert_eq!(distance.len(), grid.cell_count(), "one distance per cell");
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    let bands: Vec<usize> = (0..grid.cell_count())
        .map(|k| band_of(grid.point(k)[2]))
        .collect();
    let weight: Vec<f64> = distance
        .iter()
        .map(|&d| coast_weight(Metre(f64::from(d))))
        .collect();
    let mut sums = [(0.0, 0.0); ZONAL_BANDS];
    for k in (0..grid.cell_count()).filter(|&k| !wet[k]) {
        let (w, area) = &mut sums[bands[k]];
        *w += grid.area(k) * weight[k];
        *area += grid.area(k);
    }
    (0..grid.cell_count())
        .map(|k| {
            if wet[k] {
                0.0
            } else {
                let (w, area) = sums[bands[k]];
                weight[k] / (w / area)
            }
        })
        .collect()
}

/// The temperature of every cell of `grid` at every season step, K, whose
/// cells stand at `height` metres above the datum, with the sea mask
/// `sea` (1 under the sea; the mask, not the sign of a height, picks the
/// row) and `distance`, the distance to the sea ([`sea_distance`]).
///
/// Per step and cell, `T_sea` and `T_land` are the sea and land rows at
/// the cell's `x` ([`band_value`]). A sea cell takes `T_sea`, not cooled
/// with depth. A land cell takes
/// `T_sea + (T_land − T_sea) · w/⟨w⟩` ([`coast_factors`]), then
/// `T −= Γ_s h`, which warms a cell below the datum of a dry world.
///
/// Under a sea of another liquid than water (`forcing.other_sea`) the
/// system solved the balance of a dry world, whose mean is at the mean
/// height: every cell, the sea's surface included, is then cooled from
/// the area mean of the surface, not from the sea level, which would cool
/// the whole body when the sea is small and deep below it (#773).
///
/// # Panics
///
/// When `height`, `sea` or `distance` does not hold one value per cell.
pub fn steps(
    forcing: &Forcing,
    grid: &Grid,
    height: &[f32],
    sea: &[u8],
    distance: &[f32],
) -> Steps {
    let cells = grid.cell_count();
    assert_eq!(height.len(), cells, "one height per cell");
    let factors = coast_factors(grid, sea, distance);
    let xs: Vec<f64> = (0..cells).map(|k| grid.point(k)[2]).collect();
    let datum = if forcing.other_sea {
        let surface: Vec<f32> = (0..cells)
            .map(|k| if sea[k] == 1 { 0.0 } else { height[k] })
            .collect();
        f64::from(area_mean(grid, &surface))
    } else {
        0.0
    };
    let profile = &forcing.profile;
    let mut kelvin = Vec::with_capacity(SEASON_STEPS * cells);
    for step in 0..SEASON_STEPS {
        let land: [f64; ZONAL_BANDS] = std::array::from_fn(|b| profile.land(b, step).0);
        let water: [f64; ZONAL_BANDS] = std::array::from_fn(|b| profile.sea(b, step).0);
        kelvin.extend((0..cells).map(|k| {
            let t_sea = band_value(&water, xs[k]);
            let t = if sea[k] == 1 {
                t_sea + forcing.lapse * datum
            } else {
                let t_land = band_value(&land, xs[k]);
                t_sea + (t_land - t_sea) * factors[k]
                    - forcing.lapse * (f64::from(height[k]) - datum)
            };
            t as f32
        }));
    }
    Steps { cells, kelvin }
}
