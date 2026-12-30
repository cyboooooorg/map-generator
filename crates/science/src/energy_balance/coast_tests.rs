use super::*;
use crate::energy_balance::moisture::EARTH_HADLEY_EDGE;

fn rain(cold: f64, degrees: f64) -> f64 {
    cold_sea_rain(cold, Radian(degrees.to_radians()), EARTH_HADLEY_EDGE)
}

#[test]
fn the_cold_seas_of_earth_make_coastal_deserts() {
    // CRU CL 2.0 at 0-50 km (study 113, section 3): 0.04 of the rain of
    // their latitude beside a sea 4.9 K (Atacama) and 6.7 K (Namib) too
    // cold. The law dries the Atacama as measured, the Namib too much
    // (docs/science/ocean-currents.md, "Where it departs from reality").
    let atacama = rain(4.9, 23.0);
    assert!((atacama - 0.04).abs() < 0.01, "{atacama}");
    assert!(rain(6.7, 23.0) < 0.04);
    assert_eq!(rain(0.0, 25.0), 1.0);
}

#[test]
fn the_loss_fades_across_the_hadley_edge() {
    // By the law's definition, with Earth's edge at 30 degrees: whole at 25,
    // half the exponent at 30, none at 35.
    let full = rain(2.0, 24.9);
    assert_eq!(full, rain(2.0, 10.0));
    assert!((rain(2.0, 30.0) - full.sqrt()).abs() < 1e-12);
    assert_eq!(rain(2.0, 35.1), 1.0);
}
