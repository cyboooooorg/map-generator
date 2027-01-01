use super::*;
use crate::energy_balance::diffusion::EARTH_SIDEREAL_DAY;
use crate::energy_balance::moisture::EARTH_HADLEY_EDGE;

/// Source: IUGG, the mean radius of the Earth (R1), rounded.
const EARTH: Metre = Metre(6.371e6);

fn reach(degrees: f64, days: f64) -> f64 {
    let rotation = Second(EARTH_SIDEREAL_DAY.0 * days);
    wave_reach(Radian(f64::to_radians(degrees)), rotation, EARTH).0 / 1e3
}

#[test]
fn the_wave_crosses_a_continent_in_earths_subtropics() {
    // The formula by hand, Gill 1980's 60 m/s, at 25 degrees: beta 2.075e-11 /m/s, f 6.164e-5 /s, so
    // 60^2 * beta / f^2 = 19.7 m/s, times 3.5 days.
    assert!((reach(25.0, 1.0) - 5945.0).abs() < 15.0);
    // Shorter towards the pole, the same in both hemispheres.
    assert!(reach(45.0, 1.0) < reach(25.0, 1.0) / 2.0);
    assert_eq!(reach(-25.0, 1.0), reach(25.0, 1.0));
}

#[test]
fn a_slower_planet_sends_the_wave_further() {
    assert!((reach(25.0, 4.0) / reach(25.0, 1.0) - 4.0).abs() < 1e-9);
    assert_eq!(reach(25.0, f64::INFINITY), f64::INFINITY);
    assert_eq!(reach(0.0, 1.0), f64::INFINITY);
}

#[test]
fn the_rule_holds_in_the_subtropics() {
    assert_eq!(rising_rain(0.0), 1.0);
    assert!(rising_rain(1.0) > rising_rain(0.5) && rising_rain(-0.2) < 1.0);
    // By the fade's definition: 5 degrees round Earth's edge, 30, and round
    // half of it, 15.
    let share = |degrees: f64| subtropics(Radian(degrees.to_radians()), EARTH_HADLEY_EDGE);
    for (degrees, want) in [
        (0.0, 0.0),
        (9.9, 0.0),
        (15.0, 0.5),
        (20.1, 1.0),
        (24.9, 1.0),
        (30.0, 0.5),
        (35.1, 0.0),
    ] {
        assert!((share(degrees) - want).abs() < 1e-9, "{degrees}");
    }
}
