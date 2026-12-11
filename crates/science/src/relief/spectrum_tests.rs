use super::*;
use crate::constants::{MARS_SURFACE_GRAVITY, STANDARD_GRAVITY};
use crate::units::{Metre, MetrePerSecondSquared};

#[test]
fn persistence_follows_the_hurst_exponent() {
    assert!((persistence(0.5) - 0.5_f64.sqrt()).abs() < 1e-12);
    assert!((persistence(1.0) - 0.5).abs() < 1e-12);
}

#[test]
fn octaves_reach_two_cells() {
    // From Earth's radius: floor(log2(6371 km / 30 km)) + 1 = 7 + 1.
    assert_eq!(octaves(Metre(6_371e3), Metre(15e3)), Ok(8));
    assert_eq!(octaves(Metre(1e3), Metre(15e3)), Ok(1));
}

#[test]
fn analogues_keep_their_measured_hurst() {
    assert_eq!(hurst(Analogue::Earth), 0.479);
    assert_eq!(hurst(Analogue::Mars), 0.53);
}

#[test]
fn amplitudes_are_the_measured_haar_fluctuations_at_100_km() {
    assert_eq!(REFERENCE_WAVELENGTH, Metre(100e3));
    // ETOPO 2022, the study's land and sea-floor windows at 100 km.
    assert_eq!(amplitude(Analogue::Earth, Province::Thick), Metre(131.0));
    assert_eq!(amplitude(Analogue::Earth, Province::Thin), Metre(246.0));
    // MOLA, whole surface.
    assert_eq!(amplitude(Analogue::Mars, Province::Thick), Metre(233.0));
    assert_eq!(amplitude(Analogue::Mars, Province::Thin), Metre(233.0));
}

#[test]
fn gravity_is_counted_once_on_an_analogue_height() {
    // NASA Mars Fact Sheet, mean surface gravity: 3.73 m/s².
    assert_eq!(analogue_gravity(Analogue::Mars), MARS_SURFACE_GRAVITY);
    assert_eq!(MARS_SURFACE_GRAVITY, MetrePerSecondSquared(3.73));
    assert_eq!(analogue_gravity(Analogue::Earth), STANDARD_GRAVITY);
    for analogue in [Analogue::Earth, Analogue::Mars] {
        let own = analogue_relief_scale(analogue_gravity(analogue), analogue);
        assert!((own - 1.0).abs() < 1e-12, "{analogue:?}: {own}");
    }
    // Earth-measured heights are scaled once, by the relief scale.
    let g = MetrePerSecondSquared(2.0 * STANDARD_GRAVITY.0);
    assert_eq!(analogue_relief_scale(g, Analogue::Earth), relief_scale(g));
    // A Mars-measured height on an Earth-gravity body: 1 / 2.49 (Mars sits
    // at the cap).
    let earth_on_mars = analogue_relief_scale(STANDARD_GRAVITY, Analogue::Mars);
    assert!((earth_on_mars - 1.0 / MAX_RELIEF_SCALE).abs() < 1e-12);
}

/// Ported from `legacy-final:crates/mapgen/src/generation.rs:3491`.
#[test]
fn relief_stands_as_one_over_gravity_up_to_a_cap() {
    assert_eq!(relief_scale(STANDARD_GRAVITY), 1.0);
    assert_eq!(relief_scale(MARS_SURFACE_GRAVITY), MAX_RELIEF_SCALE);
    assert_eq!(MAX_RELIEF_SCALE, 2.49);
    assert!((relief_scale(MetrePerSecondSquared(19.6133)) - 0.5).abs() < 1e-12);
}

#[test]
fn octaves_refuse_a_cell_or_a_wavelength_that_is_not_positive() {
    // A cell of 0 used to overflow `u32::MAX + 1` (#1185).
    for (longest, cell) in [
        (6_371e3, 0.0),
        (6_371e3, -15e3),
        (6_371e3, f64::NAN),
        (6_371e3, f64::INFINITY),
        (f64::NAN, 15e3),
        (f64::INFINITY, 15e3),
        (0.0, 15e3),
        (-1e3, 15e3),
    ] {
        assert!(
            octaves(Metre(longest), Metre(cell)).is_err(),
            "{longest}, {cell}"
        );
    }
}
