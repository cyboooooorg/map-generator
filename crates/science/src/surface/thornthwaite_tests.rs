//! Tests of Thornthwaite's PET: the formula's branches and the daylight.

use super::*;
use crate::units::Degree;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-9;

/// Definition: a heat index of a mild year, 40, to feed the formula.
const J: f64 = 40.0;

/// Definition: a warm month below the hot branch, 15 degrees Celsius.
const T: f64 = 15.0;

/// Source: Earth's obliquity, 23.44 degrees (IAU 2006).
const OBLIQUITY: f64 = 23.44;

/// Definition: a polar latitude, 80 degrees.
const POLAR_LATITUDE: f64 = 80.0;

fn half() -> Fraction {
    Fraction::new(0.5).unwrap()
}

#[test]
fn pet_is_zero_at_or_below_freezing() {
    assert_eq!(pet_mm(0.0, J, half(), Day(30.0)), 0.0);
    assert_eq!(pet_mm(-5.0, J, half(), Day(30.0)), 0.0);
}

#[test]
fn pet_scales_with_day_and_month_length() {
    let one = pet_mm(T, J, half(), Day(30.0));
    assert!((one - 16.0 * (10.0 * T / J).powf(exponent(J))).abs() < TIGHT);
    assert!((pet_mm(T, J, half(), Day(60.0)) - 2.0 * one).abs() < TIGHT);
}

#[test]
fn the_hot_branch_starts_at_26_5() {
    // Willmott et al. (1985) as the page gives it: -415.85 + 32.24 T - 0.43 T^2.
    let expected = -415.85 + 32.24 * 27.0 - 0.43 * 27.0 * 27.0;
    assert!((pet_mm(27.0, J, half(), Day(30.0)) - expected).abs() < TIGHT);
}

#[test]
fn daylight_is_half_at_the_equinox() {
    for lat in [-60.0, 0.0, 45.0] {
        let d = daylight(Radian::from(Degree(lat)), Radian(0.0));
        assert!((d.get() - 0.5).abs() < TIGHT);
    }
}

#[test]
fn polar_night_and_day() {
    let lat = Radian::from(Degree(POLAR_LATITUDE));
    let dec = Radian::from(Degree(OBLIQUITY));
    assert_eq!(daylight(lat, dec).get(), 1.0);
    assert_eq!(daylight(lat, Radian(-dec.0)).get(), 0.0);
}

#[test]
fn the_heat_index_counts_only_warm_steps() {
    assert_eq!(heat_index(&[-3.0, 0.0]), 0.0);
    assert!((heat_index(&[5.0, -9.0]) - 1.0).abs() < TIGHT);
}
