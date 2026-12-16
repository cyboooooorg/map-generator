//! The terrain draw's ranges (#982): the draw places an age linearly in
//! its range, and a liquid cycle's range slides from a dry lid's to
//! Titan's as the air thickens.

use super::*;

#[test]
fn a_draw_spans_its_range() {
    assert_eq!(within([0.2, 1.0], 0.0), 0.2);
    assert_eq!(within([0.2, 1.0], 1.0), 1.0);
    assert_eq!(at(EPISODIC_SURFACE_AGE, 0.5).0, 0.55);
}

#[test]
fn a_liquid_cycle_starts_where_a_dry_lid_ends() {
    assert_eq!(cycle_share(0.0), STAGNANT_AGE_SHARE);
    assert_eq!(cycle_share(1.0), LIQUID_CYCLE_AGE_SHARE);
    let [low, high] = cycle_share(0.5);
    assert!(low < STAGNANT_AGE_SHARE[0] && low > LIQUID_CYCLE_AGE_SHARE[0]);
    assert!(high > STAGNANT_AGE_SHARE[1] && high < LIQUID_CYCLE_AGE_SHARE[1]);
}

#[test]
fn a_young_planet_bounds_its_regime_age() {
    let drawn = at(EPISODIC_SURFACE_AGE, 1.0);
    assert_eq!(no_older(drawn, Gyr(0.5)), Gyr(0.5));
    assert_eq!(no_older(drawn, Gyr(4.5)), drawn);
}

// Published values (NASA fact sheets): Jupiter, Ganymede, Europa.
const JUPITER: Kilogram = Kilogram(1.8982e27);
const GANYMEDE_R: Metre = Metre(2.6341e6);
const GANYMEDE_A: Metre = Metre(1.0704e9);
const EUROPA_R: Metre = Metre(1.5608e6);
const EUROPA_A: Metre = Metre(6.709e8);

#[test]
fn ganymede_episode_renews_its_light_terrain() {
    let (age, share) = tidal_episode(JUPITER, GANYMEDE_R, GANYMEDE_A, Gyr(4.57), Gyr(4.4))
        .unwrap()
        .unwrap();
    assert!((age.0 - 2.0108).abs() < 1e-3);
    // The tide at e = 0.07, about 0.30 W/m2, is far above F1/2.
    assert!((share.get() - 0.65).abs() < 1e-3);
}

#[test]
fn young_lid_keeps_one_unit() {
    // Europa's lid (under 0.1 Ga) is younger than any episode.
    let europa = tidal_episode(JUPITER, EUROPA_R, EUROPA_A, Gyr(4.57), Gyr(0.09));
    assert_eq!(europa.unwrap(), None);
}

#[test]
fn a_faint_episode_is_no_unit() {
    // A 100 km moon at 100 Jupiter radii: under TIDAL_EPISODE_MIN_SHARE.
    let faint = tidal_episode(JUPITER, Metre(1.0e5), Metre(7.1492e9), Gyr(4.57), Gyr(4.4));
    assert_eq!(faint.unwrap(), None);
}
