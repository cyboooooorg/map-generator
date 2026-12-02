//! The per-cell reductions of the season steps: the temperature's
//! statistics and summer half ([`seasons`]), the year's rain
//! ([`wetness`]) and the rain of each half-year ([`halves`]). Each is one
//! pass over the steps; the fields and the Köppen class read them, so no
//! value is computed twice.

use science::constants::{DAY, JULIAN_YEAR_DAYS, ZERO_CELSIUS};
use science::koppen::{Cell, MONTH_DAYS, WARM_STEP, classify, warm_days};
use science::units::Day;
use timeline::SEASON_STEPS;

use super::fields::TEMPERATURE_RANGE;
use super::{ClimateError, Rain, Steps};

/// The temperature statistics of each cell over the season steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Seasons {
    /// The mean over the steps, K.
    pub mean: Vec<f32>,
    /// The warmest step, K.
    pub warmest: Vec<f32>,
    /// The coldest step, K.
    pub coldest: Vec<f32>,
    /// The summer half: 0 for steps 0 to 5, 1 for steps 6 to 11; the
    /// second half when both are equally warm.
    pub summer: Vec<u8>,
    /// The time above [`WARM_STEP`], days.
    pub warm_days: Vec<f32>,
}

/// The year's rain of each cell, kg m⁻² s⁻¹, unclamped.
#[derive(Clone, Debug, PartialEq)]
pub struct Wetness {
    /// The mean over the steps.
    pub mean: Vec<f32>,
    /// The wettest step.
    pub wettest: Vec<f32>,
    /// The driest step.
    pub driest: Vec<f32>,
}

/// The rain of each cell's summer and winter half, kg m⁻² s⁻¹, unclamped.
#[derive(Clone, Debug, PartialEq)]
pub struct Halves {
    /// The mean over the summer half's steps.
    pub summer_mean: Vec<f32>,
    /// The driest step of the summer half.
    pub summer_driest: Vec<f32>,
    /// The wettest step of the summer half.
    pub summer_wettest: Vec<f32>,
    /// The driest step of the winter half.
    pub winter_driest: Vec<f32>,
    /// The wettest step of the winter half.
    pub winter_wettest: Vec<f32>,
}

fn in_range(kelvin: f32) -> bool {
    // NaN fails both comparisons.
    kelvin >= TEMPERATURE_RANGE.0 && kelvin <= TEMPERATURE_RANGE.1
}

/// The temperature statistics of `steps`: the mean, the warmest and the
/// coldest step, the summer half and the warm time on an orbit of
/// `year`.
///
/// # Errors
///
/// [`ClimateError::TemperatureOutOfRange`] on the first cell with a step
/// temperature outside [`TEMPERATURE_RANGE`] or not a number.
pub fn seasons(steps: &Steps, year: Day) -> Result<Seasons, ClimateError> {
    let cells = steps.cell_count();
    let half = SEASON_STEPS / 2;
    let warm_above = ZERO_CELSIUS + WARM_STEP;
    let mut out = Seasons {
        mean: Vec::with_capacity(cells),
        warmest: Vec::with_capacity(cells),
        coldest: Vec::with_capacity(cells),
        summer: Vec::with_capacity(cells),
        warm_days: Vec::with_capacity(cells),
    };
    for cell in 0..cells {
        let (mut halves, mut hot, mut cold, mut warm) = ([0.0_f64; 2], f32::MIN, f32::MAX, 0);
        for step in 0..SEASON_STEPS {
            let kelvin = steps.at(step, cell);
            if !in_range(kelvin) {
                return Err(ClimateError::TemperatureOutOfRange { cell, kelvin });
            }
            halves[step / half] += f64::from(kelvin);
            hot = hot.max(kelvin);
            cold = cold.min(kelvin);
            warm += usize::from(f64::from(kelvin) > warm_above);
        }
        out.mean
            .push(((halves[0] + halves[1]) / SEASON_STEPS as f64) as f32);
        out.warmest.push(hot);
        out.coldest.push(cold);
        out.summer.push(u8::from(halves[1] >= halves[0]));
        out.warm_days.push(warm_days(warm, year) as f32);
    }
    Ok(out)
}

/// The year's rain of `rain`: the mean, the wettest and the driest step.
pub fn wetness(rain: &Rain) -> Wetness {
    let cells = rain.cell_count();
    let mut out = Wetness {
        mean: Vec::with_capacity(cells),
        wettest: Vec::with_capacity(cells),
        driest: Vec::with_capacity(cells),
    };
    for cell in 0..cells {
        let (mut sum, mut wet, mut dry) = (0.0_f64, f32::MIN, f32::MAX);
        for step in 0..SEASON_STEPS {
            let flux = rain.at(step, cell);
            sum += f64::from(flux);
            wet = wet.max(flux);
            dry = dry.min(flux);
        }
        out.mean.push((sum / SEASON_STEPS as f64) as f32);
        out.wettest.push(wet);
        out.driest.push(dry);
    }
    out
}

/// The rain of each cell's summer and winter half: `summer` is the
/// half-year [`Seasons::summer`] gives each cell.
///
/// # Panics
///
/// When `summer` does not hold one value per cell of `rain`.
pub fn halves(rain: &Rain, summer: &[u8]) -> Halves {
    let cells = rain.cell_count();
    assert_eq!(summer.len(), cells, "one summer half per cell");
    let half = SEASON_STEPS / 2;
    let mut out = Halves {
        summer_mean: Vec::with_capacity(cells),
        summer_driest: Vec::with_capacity(cells),
        summer_wettest: Vec::with_capacity(cells),
        winter_driest: Vec::with_capacity(cells),
        winter_wettest: Vec::with_capacity(cells),
    };
    for (cell, &summer) in summer.iter().enumerate() {
        let first = usize::from(summer) * half;
        // (sum, wettest, driest) of the summer half and of the winter one.
        let reduce = |from: usize| {
            (from..from + half).fold((0.0_f64, f32::MIN, f32::MAX), |(sum, wet, dry), step| {
                let flux = rain.at(step, cell);
                (sum + f64::from(flux), wet.max(flux), dry.min(flux))
            })
        };
        let (sum, wet, dry) = reduce(first);
        let (_, winter_wet, winter_dry) = reduce(half - first);
        out.summer_mean.push((sum / half as f64) as f32);
        out.summer_driest.push(dry);
        out.summer_wettest.push(wet);
        out.winter_driest.push(winter_dry);
        out.winter_wettest.push(winter_wet);
    }
    out
}

/// The Köppen-Geiger code of each land cell, 0 on sea (`sea` is 1): the
/// reductions converted to °C and mm, then [`classify`].
pub(super) fn classes(
    seasons: &Seasons,
    wetness: &Wetness,
    halves: &Halves,
    sea: &[u8],
) -> Vec<u8> {
    // A flux, kg m⁻² s⁻¹, is mm per second; over a day and a year or an
    // Earth month.
    let per_day = DAY.0;
    for len in [
        seasons.mean.len(),
        wetness.mean.len(),
        halves.summer_mean.len(),
    ] {
        assert_eq!(len, sea.len(), "one value per cell");
    }
    let month = |flux: f32| f64::from(flux) * per_day * MONTH_DAYS;
    let year = |flux: f32| f64::from(flux) * per_day * JULIAN_YEAR_DAYS;
    (0..sea.len())
        .map(|k| {
            if sea[k] == 1 {
                return 0;
            }
            classify(&Cell {
                mat: f64::from(seasons.mean[k]) - ZERO_CELSIUS,
                hot: f64::from(seasons.warmest[k]) - ZERO_CELSIUS,
                cold: f64::from(seasons.coldest[k]) - ZERO_CELSIUS,
                map: year(wetness.mean[k]),
                // The summer half is half a year: its total is half the yearly rate of its mean.
                summer: year(halves.summer_mean[k]) / 2.0,
                dry: month(wetness.driest[k]),
                summer_dry: month(halves.summer_driest[k]),
                summer_wet: month(halves.summer_wettest[k]),
                winter_dry: month(halves.winter_driest[k]),
                winter_wet: month(halves.winter_wettest[k]),
                warm_days: f64::from(seasons.warm_days[k]),
            })
            .code()
        })
        .collect()
}

#[cfg(test)]
#[path = "seasons_tests.rs"]
mod tests;
