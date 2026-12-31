use super::*;
use crate::energy_balance::diffusion::EARTH_SIDEREAL_DAY;
use crate::energy_balance::moisture::EARTH_HADLEY_EDGE;

const EARTH: Metre = Metre(6.371e6);

fn reach(degrees: f64, days: f64) -> f64 {
    let rotation = Second(EARTH_SIDEREAL_DAY.0 * days);
    wave_reach(Radian(f64::to_radians(degrees)), rotation, EARTH).0 / 1e3
}

#[test]
fn the_wave_crosses_a_continent_in_earths_subtropics() {
    // By hand at 25 degrees: beta 2.075e-11 /m/s, f 6.164e-5 /s, so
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
fn the_rain_follows_the_rising_air_inside_the_hadley_cell() {
    let rain =
        |rise, degrees: f64| rising_rain(rise, Radian(degrees.to_radians()), EARTH_HADLEY_EDGE);
    assert_eq!(rain(0.0, 20.0), 1.0);
    assert!(rain(1.0, 20.0) > rain(0.5, 20.0));
    assert!(rain(-0.2, 20.0) < 1.0);
    // The fade's definition, Earth's edge at 30 degrees.
    assert!((rain(1.0, 30.0) - rain(1.0, 20.0).sqrt()).abs() < 1e-9);
    assert_eq!(rain(1.0, 35.1), 1.0);
}
