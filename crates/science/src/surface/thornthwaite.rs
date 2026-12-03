//! Thornthwaite's potential evapotranspiration (PET), the water the air
//! could take from a well-watered surface, with the hot-month adjustment
//! of Willmott et al. (1985).
//!
//! Reference: `docs/science/surface-layers.md`, "Plants against drought"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)).
//! The originals were not read: the formulas are those the page cites
//! (Aschonitis et al. 2022) and the fit of study 50 used.

use crate::units::{Day, Fraction, Radian};

/// Source: Thornthwaite (1948), the heat index of a step, `(T / 5)^1.514`,
/// as `docs/science/surface-layers.md`, "Plants against drought", cites it.
pub const HEAT_EXPONENT: f64 = 1.514;

/// Source: Thornthwaite (1948), the heat index divides the temperature
/// by 5 °C; `docs/science/surface-layers.md`, "Plants against drought".
const HEAT_STEP: f64 = 5.0;

/// Source: Thornthwaite (1948), the cubic coefficient of the exponent `a`,
/// 6.75e-7, as the fit of study 50 used it.
pub const EXPONENT_CUBIC: f64 = 6.75e-7;

/// Source: Thornthwaite (1948), the square coefficient of the exponent
/// `a`, -7.71e-5, as the fit of study 50 used it.
pub const EXPONENT_SQUARE: f64 = -7.71e-5;

/// Source: Thornthwaite (1948), the linear coefficient of the exponent
/// `a`, 1.792e-2, as the fit of study 50 used it.
pub const EXPONENT_LINEAR: f64 = 1.792e-2;

/// Source: Thornthwaite (1948), the constant of the exponent `a`,
/// 0.49239, as the fit of study 50 used it.
pub const EXPONENT_CONSTANT: f64 = 0.49239;

/// Source: Thornthwaite (1948), PET of a 30-day month of 12 hours,
/// `16 (10 T / J)^a` mm.
pub const PET_SCALE: f64 = 16.0;

/// Source: Thornthwaite (1948), the factor 10 of `(10 T / J)`.
const PET_TEMPERATURE_FACTOR: f64 = 10.0;

/// Source: Willmott et al. (1985) as given by Aschonitis et al. 2022:
/// above 26.5 °C the monthly PET follows a polynomial of T.
pub const HOT_BRANCH: f64 = 26.5;

/// Source: Willmott et al. (1985) as given by Aschonitis et al. 2022, the
/// constant of the hot branch, -415.85. Some copies print 32.25 for the
/// linear coefficient; the fit of study 50 used 32.24, so the page does.
pub const HOT_CONSTANT: f64 = -415.85;

/// Source: Willmott et al. (1985) as given by Aschonitis et al. 2022, the
/// linear coefficient of the hot branch, 32.24 (see [`HOT_CONSTANT`]).
pub const HOT_LINEAR: f64 = 32.24;

/// Source: Willmott et al. (1985) as given by Aschonitis et al. 2022, the
/// square coefficient of the hot branch, -0.43.
pub const HOT_SQUARE: f64 = -0.43;

/// Definition: the month of Thornthwaite's formula, 30 days.
pub const MONTH_DAYS_30: f64 = 30.0;

/// Definition: the day of Thornthwaite's formula, 12 hours of daylight,
/// which is twice the daylight fraction of 0.5.
pub const DAY_HOURS_12: f64 = 2.0;

/// Definition: the half-turn, the hour angle of a day that lasts
/// the whole turn is pi, so the daylight fraction is its sunset hour
/// angle over pi.
const HALF_TURN: f64 = std::f64::consts::PI;

/// The heat index `J`, the sum of `(T / 5)^1.514` over the steps of the
/// year warmer than 0 °C.
pub fn heat_index(celsius: &[f64]) -> f64 {
    celsius
        .iter()
        .filter(|&&t| t > 0.0)
        .map(|&t| (t / HEAT_STEP).powf(HEAT_EXPONENT))
        .sum()
}

/// The exponent `a` of the formula, a cubic of the heat index.
pub fn exponent(j: f64) -> f64 {
    ((EXPONENT_CUBIC * j + EXPONENT_SQUARE) * j + EXPONENT_LINEAR) * j + EXPONENT_CONSTANT
}

/// The share of the day the sun is up, from the latitude and the Sun's
/// declination: the sunset hour angle `acos(-tan(lat) tan(dec))` over pi,
/// clamped to polar night (0) and polar day (1).
pub fn daylight(latitude: Radian, declination: Radian) -> Fraction {
    let omega = (-latitude.0.tan() * declination.0.tan())
        .clamp(-1.0, 1.0)
        .acos();
    Fraction::new((omega / HALF_TURN).clamp(0.0, 1.0)).expect("a clamped share is a fraction")
}

/// The potential evapotranspiration of a step of `days`, in mm, at the
/// mean temperature `celsius` and the heat index `j`: 0 at or below
/// freezing, Thornthwaite's formula up to [`HOT_BRANCH`] and Willmott's
/// polynomial above, scaled by the daylight and the length of the step.
pub fn pet_mm(celsius: f64, j: f64, daylight: Fraction, days: Day) -> f64 {
    let base = if celsius <= 0.0 {
        return 0.0;
    } else if celsius < HOT_BRANCH {
        PET_SCALE * (PET_TEMPERATURE_FACTOR * celsius / j).powf(exponent(j))
    } else {
        HOT_CONSTANT + celsius * (HOT_LINEAR + celsius * HOT_SQUARE)
    };
    base * (DAY_HOURS_12 * daylight.get()) * (days.0 / MONTH_DAYS_30)
}

#[cfg(test)]
#[path = "thornthwaite_tests.rs"]
mod tests;
