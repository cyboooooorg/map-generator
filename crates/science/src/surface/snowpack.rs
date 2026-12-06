//! The monthly snowpack of Bartolini et al. (2011): snow falls in the cold
//! share of a step, the warm share melts it, and the pack carries over from
//! step to step.
//!
//! Reference: `docs/science/surface-layers.md`, "Snow on a monthly climate"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)),
//! which quotes the paper's Eq. 2-8 (Bartolini, Allamano, Laio & Claps
//! 2011, Hydrol. Earth Syst. Sci. 15, 1661).
//!
//! Within a step the daily temperature is logistic, of mean the step's
//! temperature and scale `s = sqrt(3) sigma / pi` (Eq. 2-3). The cold share
//! `1 / (1 + e^(mu / s))` (Eq. 4) takes the precipitation as snow; the
//! potential melt is `c E[(T+)^2]` per day (Eq. 6-7: the mean of T^2 over
//! the days above 0 °C times their share), and the melt is at most the pack
//! (Eq. 8).
//!
//! The pack also sublimates: each step carries its expected sublimation over
//! its days below 0 °C (`super::sublimation`, Schorghofer 2020; study 50
//! § 2.5), and the step's loss is the melt plus the sublimation, at most
//! the pack. Without it, any snowfall below 0 °C would make ice.

use crate::units::Day;

/// Source: Bartolini et al. (2011), Sect. 4.2, the regional calibration
/// over 39 basins, "c = 0.22 mm/°C² day" (the page, "Snow on a monthly
/// climate"; chosen over the reference case's 0.7 by the user, 2026-12-03).
pub const MELT_RATE: f64 = 0.22;

/// Source: Bartolini et al. (2011), Sect. 3.1 and 4.2, the standard
/// deviation of the daily temperature within a month, "σ = 3 °C".
pub const SIGMA: f64 = 3.0;

/// Definition: the scale of a logistic of standard deviation 1,
/// `sqrt(3) / pi` (Bartolini et al. 2011, Eq. 3).
const LOGISTIC_SCALE: f64 = 1.732_050_807_568_877_2 / std::f64::consts::PI;

/// Definition: the terms of the dilogarithm series at `w <= 1/2`; the
/// k-th is below `2^-k / k^2`, so 60 leave less than 1e-21.
const DILOG_TERMS: u32 = 60;

/// One season step: its mean temperature, its precipitation, its
/// sublimation and its length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnowStep {
    /// The step's mean temperature, °C.
    pub celsius: f64,
    /// The precipitation over the step, mm.
    pub precipitation_mm: f64,
    /// The expected sublimation over the step's days below 0 °C, mm
    /// (`super::Sublimation::step_mm`); unbounded where the ice boils.
    pub sublimation_mm: f64,
    /// The step's length.
    pub days: Day,
}

/// The snow cover of a year, from the second of two passes over its steps.
#[derive(Clone, Debug, PartialEq)]
pub struct SnowYear {
    /// The days the ground is under snow, over the year's window.
    pub snow_days: f64,
    /// Whether the year's net balance is positive: the pack grows from year
    /// to year and never melts out.
    pub perennial: bool,
    /// The pack (mm of water) at the end of each step.
    pub pack_end: Vec<f64>,
}

/// The scale of the logistic of the step's daily temperatures, °C:
/// `sqrt(3) sigma / pi` (Bartolini et al. 2011, Eq. 3).
pub(crate) fn scale() -> f64 {
    LOGISTIC_SCALE * SIGMA
}

/// The share of a step's days below 0 °C at a mean of `celsius`,
/// `1 / (1 + e^(mu / s))` (Bartolini et al. 2011, Eq. 4): the share of its
/// precipitation that falls as snow.
pub fn snow_share(celsius: f64) -> f64 {
    1.0 / (1.0 + (celsius / scale()).exp())
}

/// The potential melt over a step of `days` at a mean of `celsius`, mm:
/// `c E[(T+)^2] days` (Bartolini et al. 2011, Eq. 6-7, at a daily rate).
pub fn melt_potential_mm(celsius: f64, days: Day) -> f64 {
    MELT_RATE * warm_square(celsius) * days.0
}

/// `E[T^2 1(T > 0)]` of the logistic of mean `mu` and standard deviation
/// [`SIGMA`], °C^2.
///
/// At `mu <= 0`, with `a = -mu / s`, the expectation is
/// `-2 s^2 Li2(-e^-a)`; Landen's identity turns it into
/// `2 s^2 (Li2(w) + ln^2(1 + e^-a) / 2)` with `w = 1 / (1 + e^a) <= 1/2`,
/// where the series of `Li2` converges fast. At `mu > 0` the cold side is
/// taken from the whole: `mu^2 + sigma^2 - E[T^2 1(T > 0)]` at `-mu`.
fn warm_square(mu: f64) -> f64 {
    if mu > 0.0 {
        return mu * mu + SIGMA * SIGMA - warm_square(-mu);
    }
    let s = scale();
    let a = -mu / s;
    let w = 1.0 / (1.0 + a.exp());
    let l = (-a).exp().ln_1p();
    2.0 * s * s * (dilog(w) + l * l / 2.0)
}

/// The dilogarithm `Li2(w) = sum w^k / k^2`, for `0 <= w <= 1/2`.
fn dilog(w: f64) -> f64 {
    let mut power = 1.0;
    (1..=DILOG_TERMS)
        .map(|k| {
            power *= w;
            power / f64::from(k * k)
        })
        .sum()
}

/// The snow year of `steps` over a year of `window` days.
///
/// Each step adds its snowfall, then loses `min(pack, loss)`, the loss
/// being the potential melt plus the step's sublimation. The steps run
/// twice from an empty pack and the second pass is kept. A step is under
/// snow for its whole length when the pack outlasts it; when the pack goes,
/// for the share `min(1, (pack at start + snowfall) / loss)`: the snow
/// there is, over the loss that takes it (0 when the loss is unbounded).
/// The days are the shares times `window / steps`. A pack that ends the
/// second pass larger than it started is perennial, under snow the whole
/// window.
pub fn snow_year(steps: &[SnowStep], window: Day) -> SnowYear {
    let mut pack = 0.0;
    let mut pack_end = Vec::with_capacity(steps.len());
    let mut shares = 0.0;
    let mut start_of_year = 0.0;
    for pass in 0..2 {
        start_of_year = pack;
        shares = 0.0;
        for step in steps {
            let start = pack;
            let snowfall = step.precipitation_mm * snow_share(step.celsius);
            let loss = melt_potential_mm(step.celsius, step.days) + step.sublimation_mm;
            pack += snowfall;
            pack -= pack.min(loss);
            shares += if pack > 0.0 {
                1.0
            } else if start + snowfall > 0.0 {
                ((start + snowfall) / loss).min(1.0)
            } else {
                0.0
            };
            if pass == 1 {
                pack_end.push(pack);
            }
        }
    }
    let perennial = pack > start_of_year;
    let snow_days = if perennial {
        window.0
    } else {
        shares * window.0 / steps.len() as f64
    };
    SnowYear {
        snow_days,
        perennial,
        pack_end,
    }
}

#[cfg(test)]
#[path = "snowpack_tests.rs"]
mod tests;
