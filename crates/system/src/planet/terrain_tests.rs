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

/// Definition: a Ganymede-size test body, 2634 km (the radius the #1006
/// study's layer table takes for Ganymede), in Earth equatorial radii
/// (6378.1 km).
const GANYMEDE_RADIUS: EarthRadius = EarthRadius(2_634.0 / 6_378.1);

#[test]
fn a_steam_world_keeps_no_ice_lid() {
    // Seed 44's fifth planet (#1006): 532 oceans, 59 % water, no liquid,
    // 3413 K under its steam. The old rule, blind to the temperature,
    // gave it an ice lid.
    let steam = ice_lid(0.59, 532.0, EarthRadius(0.935), None, Kelvin(3_413.0));
    assert!(!steam);
    // Cold, the same water would be a crust.
    assert!(ice_lid(
        0.59,
        532.0,
        EarthRadius(0.935),
        None,
        Kelvin(100.0)
    ));
    // At water's melting point it no longer is.
    assert!(!ice_lid(
        0.59,
        532.0,
        EarthRadius(0.935),
        None,
        Kelvin(ZERO_CELSIUS)
    ));
}

#[test]
fn half_an_ocean_on_an_earth_is_no_ice_lid() {
    // 0.5 Earth ocean on an Earth-size body is a 1.37 km global layer,
    // under the 3 km of an ice crust (#1006); the old 0.01-ocean line gave
    // it an ice lid.
    assert!(!ice_lid(
        ICY_MIN_WATER,
        0.5,
        EarthRadius(1.0),
        None,
        Kelvin(100.0)
    ));
}

#[test]
fn a_cold_ganymede_with_a_fifth_of_an_ocean_has_an_ice_lid() {
    // 0.2 Earth ocean over Ganymede's radius is a 3.2 km layer.
    assert!(ice_lid(
        ICY_MIN_WATER,
        0.2,
        GANYMEDE_RADIUS,
        None,
        Kelvin(110.0)
    ));
    // A liquid water surface is no ice lid, whatever its water.
    assert!(!ice_lid(
        ICY_MIN_WATER,
        0.2,
        GANYMEDE_RADIUS,
        Some(LiquidKind::Water),
        Kelvin(260.0)
    ));
}
