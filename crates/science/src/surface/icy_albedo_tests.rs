//! The icy albedo against the Bond albedos of the icy moons.

use super::*;

fn at(age: f64, rock: f64) -> f64 {
    icy_albedo(Gyr(age), Fraction::new(rock).unwrap()).get()
}

/// Observed: Callisto 0.11 and Ganymede 0.35 (Squyres & Veverka 1982,
/// abstract), Europa 0.64 +- 0.06 (arXiv:2604.14374), the calibration set.
/// The ages are the terrain's: a lid of 0.80 to 0.95 of 4.57 Gyr, an
/// episode 2.01 Gyr ago over 0.65 of Ganymede, Europa's young lid.
#[test]
fn the_law_gives_the_moons_it_is_set_on() {
    for lid in [3.66, 4.34] {
        let callisto = at(lid, 0.5);
        assert!((callisto - 0.11).abs() < 0.03, "{lid} Gyr: {callisto}");
        let ganymede = 0.65 * at(2.01, 0.5) + 0.35 * callisto;
        assert!((ganymede - 0.35).abs() < 0.05, "{lid} Gyr: {ganymede}");
    }
    let europa = at(0.064, 0.92);
    assert!((europa - 0.64).abs() < 0.06, "{europa}");
}

#[test]
fn an_ice_darkens_with_its_age_and_its_rock() {
    for pair in [0.0, 0.5, 2.0, 3.5, 4.5].windows(2) {
        assert!(at(pair[0], 0.5) > at(pair[1], 0.5), "{pair:?}");
    }
    for pair in [0.0, 0.2, 0.5, 0.9, 1.0].windows(2) {
        assert!(at(3.0, pair[0]) > at(3.0, pair[1]), "{pair:?}");
    }
}

#[test]
fn its_ends_are_clean_ice_and_regolith() {
    assert!((at(0.0, 0.0) - CLEAN_ICE_ALBEDO).abs() < 1e-12);
    // Without rock, nothing is left to darken it.
    assert!((at(4.5, 0.0) - CLEAN_ICE_ALBEDO).abs() < 1e-12);
    assert!((at(0.0, 1.0) - REGOLITH_ALBEDO).abs() < 1e-12);
}
