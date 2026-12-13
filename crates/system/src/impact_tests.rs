//! Tier 1: the impact moon's draw and the spin it leaves.

use super::*;
use crate::planet::testing::{EARTH, reference_trial};
use science::constants::{ASTRONOMICAL_UNIT, EARTH_MASS, SOLAR_MASS};
use science::units::{Degree, Gyr};

/// Source: Earth's moment of inertia factor, 0.3307 (Williams 1994, as
/// `science::structure`'s tests quote it).
const EARTH_MOMENT: f64 = 0.3307;

/// Source: Earth's mean density, 5514 kg/m³ (NASA NSSDCA Earth fact sheet).
const EARTH_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(5514.0);

/// Source: the Moon's mass over the Earth's, 0.0123 (NASA NSSDCA).
const MOON_RATIO: f64 = 0.0123;

/// Definition: the age the expected days were computed at, 4.5 Gyr.
fn age() -> Second {
    Second::from(Year::from(Gyr(4.5)))
}

fn earth() -> Planet {
    let radius = Metre::from(EarthRadius(1.0));
    Planet {
        mass: EARTH_MASS,
        radius,
        inertia: EARTH_MOMENT * EARTH_MASS.0 * radius.0 * radius.0,
        density: EARTH_DENSITY,
    }
}

/// The reach of the Earth at 1 au round the Sun.
fn earth_reach() -> Metre {
    Metre(
        PROGRADE_STABLE_HILL_FRACTION
            * hill_radius(ASTRONOMICAL_UNIT, 0.0167, EARTH_MASS, SOLAR_MASS).0,
    )
}

fn hours(rate: f64) -> f64 {
    TAU / rate / 3600.0
}

#[test]
fn an_earth_with_the_moon_keeps_a_day_of_13_to_20_hours() {
    let planet = earth();
    for (u, expected) in [(0.0, 19.7), (1.0, 13.2)] {
        let outcome = evolve(MOON_RATIO, planet.momentum(u), planet, age(), earth_reach());
        let Outcome::Free { rate, axis } = outcome else {
            panic!("the Moon is kept, free: {outcome:?}");
        };
        let day = hours(rate);
        println!(
            "L × {:.1}: day {day:.2} h, moon at {:.1} R⊕",
            1.0 + 0.1 * u,
            axis.0 / planet.radius.0
        );
        assert!(
            (day - expected).abs() <= 0.3,
            "{day} h, expected {expected}"
        );
    }
}

#[test]
fn a_heavy_moon_locks_its_planet() {
    let planet = earth();
    let outcome = evolve(0.03, planet.momentum(0.0), planet, age(), earth_reach());
    let Outcome::Corotating { rate, axis } = outcome else {
        panic!("a heavy moon locks the planet: {outcome:?}");
    };
    println!(
        "q 0.03: day {:.2} h, moon at {:.1} R⊕",
        hours(rate),
        axis.0 / planet.radius.0
    );
    assert_eq!(rate, planet.mean_motion(axis));
}

#[test]
fn a_slow_planet_loses_its_moon() {
    let planet = earth();
    // Definition: a tenth of the Earth-Moon momentum, below the birth
    // orbit's mean motion (a test choice).
    let total = 0.1 * planet.momentum(0.0);
    let outcome = evolve(MOON_RATIO, total, planet, age(), earth_reach());
    println!("L × 0.1: {outcome:?}");
    assert_eq!(
        outcome,
        Outcome::Fell {
            rate: total / planet.inertia
        }
    );
}

#[test]
fn a_moon_past_the_reach_escapes() {
    let planet = earth();
    // Definition: a reach of twice the birth orbit, far inside where the
    // Moon migrates (a test choice).
    let reach = Metre(2.0 * planet.birth_axis().0);
    let total = planet.momentum(0.0);
    let outcome = evolve(MOON_RATIO, total, planet, age(), reach);
    println!("reach 2 a0: {outcome:?}");
    let moon = Kilogram(MOON_RATIO * planet.mass.0);
    assert_eq!(
        outcome,
        Outcome::Escaped {
            rate: (total - planet.orbital(moon, reach)) / planet.inertia
        }
    );
}

/// A Free spin of 1 day at the trial's obliquity, the star's tides' spin.
fn spins(trace: &mut Trace, state: SpinState) -> (Spin, RockySpin) {
    let obliquity = trace
        .leaf(Code::of("test.obliquity"), Degree(23.4), Provenance::Input)
        .unwrap();
    let rotation_period = trace
        .leaf(Code::of("test.period"), Day(1.0), Provenance::Input)
        .unwrap();
    let state = trace
        .leaf(Code::of("test.state"), state, Provenance::Input)
        .unwrap();
    (
        Spin {
            rotation_period,
            obliquity,
            state,
        },
        RockySpin {
            rotation_period,
            obliquity,
        },
    )
}

/// The impact moon of the Earth at `au` with `seed`, and the spin.
fn braked(seed: u64, au: f64, radius: f64, state: SpinState) -> (Spin, Option<ImpactMoon>, Spin) {
    let mut trace = Trace::new();
    let (mut trial, _) = reference_trial(&mut trace, &EARTH);
    trial.seed = Seed::new(seed);
    trial.orbit.semi_major_axis = trace
        .leaf(Code::of("test.a"), AstronomicalUnit(au), Provenance::Input)
        .unwrap();
    let (star_braked, primordial) = spins(&mut trace, state);
    let body = Body {
        mass: &trial.mass,
        radius: EarthRadius(radius),
        moment_of_inertia: EARTH_MOMENT,
        density: EARTH_DENSITY,
        from: Vec::new(),
    };
    let (spin, moon) =
        braked_by_moon(star_braked.clone(), &primordial, &body, &trial, &mut trace).unwrap();
    (spin, moon, star_braked)
}

#[test]
fn a_star_despun_planet_keeps_only_a_light_moon() {
    let synchronous = SpinState::Synchronous {
        substellar_longitude: Degree(0.0),
    };
    // Definition: an orbit where the bound falls inside the drawn ratios
    // (a test choice).
    let au = 0.55;
    let bound = max_moon_mass(
        SOLAR_MASS,
        EARTH_MASS,
        Metre::from(EarthRadius(1.0)),
        Metre::from(AstronomicalUnit(au)),
        ROCKY_K2_OVER_Q,
        Second::from(Year::from(Gyr(4.5673))),
    );
    let (mut kept, mut dropped) = (0, 0);
    for seed in 0..400 {
        let Some(drawn) = draw(Seed::new(seed), EarthRadius(1.0)) else {
            continue;
        };
        let (spin, moon, star_braked) = braked(seed, au, 1.0, synchronous);
        assert_eq!(spin, star_braked, "seed {seed}: the star's spin stays");
        let heavy = drawn.ratio * EARTH_MASS.0 > bound.0;
        match moon {
            Some(moon) => {
                assert!(!heavy, "seed {seed}: a heavy moon kept");
                assert!((moon.mass.0 - drawn.ratio).abs() < 1e-12);
                kept += 1;
            }
            None => {
                assert!(heavy, "seed {seed}: a light moon dropped");
                dropped += 1;
            }
        }
    }
    println!(
        "bound {:.4} M⊕: {kept} kept, {dropped} dropped",
        bound.0 / EARTH_MASS.0
    );
    assert!(kept > 0 && dropped > 0);
}

#[test]
fn planets_above_1_6_earth_radii_draw_no_impact_moon() {
    let drawn = |radius| {
        (0..2_000)
            .filter(|&seed| draw(Seed::new(seed), EarthRadius(radius)).is_some())
            .count()
    };
    let (earth, wide) = (drawn(1.0), drawn(1.6));
    println!("moons of 2000: {earth} at 1 R⊕, {wide} at 1.6 R⊕");
    assert_eq!(wide, 0);
    assert!((earth as f64 / 2_000.0 - IMPACT_MOON_ODDS).abs() < 0.04);
    let (spin, moon, star_braked) = braked(1, 1.0, 1.7, SpinState::Free);
    assert_eq!((spin, moon), (star_braked, None));
}

#[test]
fn same_seed_same_moon() {
    let seed = (0..)
        .find(|&seed| draw(Seed::new(seed), EarthRadius(1.0)).is_some())
        .unwrap();
    let (first, first_moon, _) = braked(seed, 1.0, 1.0, SpinState::Free);
    let (second, second_moon, _) = braked(seed, 1.0, 1.0, SpinState::Free);
    println!(
        "seed {seed}: {:?}, {:?}, {first_moon:?}",
        first.state.value(),
        first.rotation_period.value()
    );
    assert_eq!(first_moon, second_moon);
    assert_eq!(first.state.value(), second.state.value());
    assert_eq!(
        first.rotation_period.value().0.to_bits(),
        second.rotation_period.value().0.to_bits()
    );
}
