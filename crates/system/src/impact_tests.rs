//! Tier 1: the impact moon's draw and the spin it leaves.

use super::*;
use crate::ArchetypeId;
use crate::archetype;
use crate::planet::testing::{EARTH, reference_trial};
use science::constants::{ASTRONOMICAL_UNIT, EARTH_MASS, MARS_SIDEREAL_DAY, SOLAR_MASS};
use science::energy_balance::diffusion::EARTH_SIDEREAL_DAY;
use science::units::{Degree, Gyr};
use timeline::Origin;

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

/// The day (h) and the moon's axis (R⊕) the moon of `ratio` leaves the
/// Earth at 1 au after 4.5 Gyr, born with the spin uniform `u`.
fn earth_after(ratio: f64, u: f64) -> Outcome {
    let planet = earth();
    let outcome = evolve(
        ratio,
        planet.momentum(u, ratio),
        planet,
        age(),
        earth_reach(),
    );
    println!("q {ratio}, ω0 uniform {u}: {outcome:?}");
    outcome
}

/// Definition: the tolerance on the expected days and axes, 2 %.
fn close(value: f64, expected: f64) -> bool {
    (value / expected - 1.0).abs() <= 0.02
}

#[test]
fn an_earth_with_the_moon_keeps_a_day_of_13_to_20_hours() {
    for (u, expected) in [(0.0, 19.8), (1.0, 13.0)] {
        let outcome = earth_after(MOON_RATIO, u);
        let Outcome::Free { rate, axis } = outcome else {
            panic!("the Moon is kept, free: {outcome:?}");
        };
        let day = hours(rate);
        println!(
            "day {day:.2} h, moon at {:.1} R⊕",
            axis.0 / earth().radius.0
        );
        assert!(close(day, expected), "{day} h, expected {expected}");
    }
}

#[test]
fn a_light_moon_leaves_a_fast_spin() {
    for (u, expected) in [(0.0, 5.3), (1.0, 4.6)] {
        let outcome = earth_after(LIGHT_RATIO_FLOOR, u);
        let Outcome::Free { rate, .. } = outcome else {
            panic!("a light moon is kept, free: {outcome:?}");
        };
        let day = hours(rate);
        assert!(close(day, expected), "{day} h, expected {expected}");
    }
}

#[test]
fn heavy_moons_lock_their_planet() {
    // `(ratio, uniform, day in h, its tolerance, axis in R⊕)`: 2 %, but 3 %
    // on the brief's 19 h, a whole-hour figure the model gives as 19.5 h.
    for (ratio, u, day, tolerance, at) in [
        (0.06, 0.0, 52.0, 0.02, 11.0),
        (0.06, 1.0, 64.0, 0.02, 13.0),
        (0.15, 0.0, 19.0, 0.03, 6.0),
        (0.15, 1.0, 22.0, 0.02, 6.0),
    ] {
        let outcome = earth_after(ratio, u);
        let Outcome::Corotating { rate, axis } = outcome else {
            panic!("q {ratio}: a heavy moon locks the planet, never falls: {outcome:?}");
        };
        let planet = earth();
        assert_eq!(rate, planet.mean_motion(axis));
        let (hours, radii) = (hours(rate), axis.0 / planet.radius.0);
        println!("day {hours:.2} h, moon at {radii:.2} R⊕");
        assert!(
            (hours / day - 1.0).abs() <= tolerance,
            "q {ratio}: {hours} h, expected {day}"
        );
        // The expected axes are whole radii.
        assert!(
            (radii - at).abs() <= 0.5,
            "q {ratio}: {radii} R⊕, expected {at}"
        );
    }
}

#[test]
fn a_slow_planet_loses_its_moon() {
    let planet = earth();
    // Definition: a tenth of the Earth-Moon momentum, below the birth
    // orbit's mean motion (a test choice).
    let total = 0.1 * planet.momentum(0.0, MOON_RATIO);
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
    let total = planet.momentum(0.0, MOON_RATIO);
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

#[test]
fn a_moon_born_past_the_reach_escapes_at_once() {
    let planet = earth();
    // Definition: a reach of half the birth orbit, as round a planet very
    // close to a small star (a test choice).
    let reach = Metre(0.5 * planet.birth_axis().0);
    let total = planet.momentum(0.0, MOON_RATIO);
    let outcome = evolve(MOON_RATIO, total, planet, age(), reach);
    let moon = Kilogram(MOON_RATIO * planet.mass.0);
    let birth = planet.orbital(moon, planet.birth_axis());
    assert_eq!(
        outcome,
        Outcome::Escaped {
            rate: (total - birth) / planet.inertia
        }
    );
}

/// A primordial spin of 1 day at 23.4°.
fn primordial(trace: &mut Trace) -> RockySpin {
    RockySpin {
        rotation_period: trace
            .leaf(Code::of("test.period"), Day(1.0), Provenance::Input)
            .unwrap(),
        obliquity: trace
            .leaf(Code::of("test.obliquity"), Degree(23.4), Provenance::Input)
            .unwrap(),
    }
}

/// The spin and the impact moon of an Earth of `radius` at `au` with
/// `seed`, in `trace`, and its trial.
fn braked_in(
    trace: &mut Trace,
    seed: u64,
    au: f64,
    radius: f64,
) -> (Spin, Option<ImpactMoon>, Trial) {
    let (mut trial, _) = reference_trial(trace, &EARTH);
    trial.seed = Seed::new(seed);
    trial.orbit.semi_major_axis = trace
        .leaf(Code::of("test.a"), AstronomicalUnit(au), Provenance::Input)
        .unwrap();
    let primordial = primordial(trace);
    let body = Body {
        mass: &trial.mass,
        radius: EarthRadius(radius),
        moment_of_inertia: EARTH_MOMENT,
        density: EARTH_DENSITY,
        kind: TidalKind::Rocky,
        from: Vec::new(),
    };
    let (spin, moon) = braked_by_moon(primordial, &body, &trial, trace).unwrap();
    (spin, moon, trial)
}

/// [`braked_in`] in a trace of its own.
fn braked(seed: u64, au: f64, radius: f64) -> (Spin, Option<ImpactMoon>) {
    let (spin, moon, _) = braked_in(&mut Trace::new(), seed, au, radius);
    (spin, moon)
}

/// The code of the moon's spin state under the star's braking of `spin`.
fn moon_state<'t>(trace: &'t Trace, spin: &Spin) -> &'t str {
    let node = |id| trace.node(id).unwrap();
    let sources = |id| match &node(id).origin {
        Origin::Derived { from } => from.clone(),
        _ => Vec::new(),
    };
    let period = sources(spin.rotation_period.node())
        .into_iter()
        .find(|&id| node(id).code.as_str() == codes::PERIOD)
        .expect("the star brakes the moon's spin");
    node(sources(period)[0]).code.as_str()
}

#[test]
fn a_star_despun_planet_keeps_only_a_light_moon() {
    // Definition: an orbit where the star despins the moon-braked Earth
    // and the bound falls inside the drawn ratios (a test choice).
    let au = 0.47;
    let bound = max_moon_mass(
        SOLAR_MASS,
        EARTH_MASS,
        Metre::from(EarthRadius(1.0)),
        Metre::from(AstronomicalUnit(au)),
        ROCKY_K2_OVER_Q,
        Second::from(Year::from(Gyr(4.5673))),
    );
    let birth = AstronomicalUnit::from(earth().birth_axis());
    let (mut kept, mut dropped) = (0, 0);
    for seed in 0..400 {
        let Some(drawn) = draw(Seed::new(seed), EarthRadius(1.0)) else {
            continue;
        };
        let mut trace = Trace::new();
        let (spin, moon, _) = braked_in(&mut trace, seed, au, 1.0);
        if matches!(
            spin.state.value(),
            SpinState::Free | SpinState::Corotating { .. }
        ) {
            continue;
        }
        let heavy = drawn.ratio * EARTH_MASS.0 > bound.0;
        match moon {
            Some(moon) => {
                assert!(!heavy, "seed {seed}: a heavy moon kept");
                assert!((moon.mass.0 - drawn.ratio).abs() < 1e-12);
                assert!((moon.axis.0 / birth.0 - 1.0).abs() < 1e-12);
                kept += 1;
            }
            None => {
                let escaped = moon_state(&trace, &spin) == codes::ESCAPED;
                assert!(heavy || escaped, "seed {seed}: a light moon dropped");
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
fn a_corotating_planet_turns_with_its_moon() {
    // The first corotating seed at 1 au: the planet's period is the
    // placed moon's, bit for bit.
    let mut trace = Trace::new();
    let (spin, moon, trial) = (0..400)
        .map(|seed| braked_in(&mut trace, seed, 1.0, 1.0))
        .find(|(spin, ..)| *spin.state.value() == SpinState::Corotating { moon: 1 })
        .expect("a corotating seed in 400");
    let moon = moon.expect("a corotating planet keeps its moon");
    let host = SolarMass::from(Kilogram::from(*trial.mass.value()));
    let orbital = orbit::period(moon.axis, host);
    println!("{:?} d, moon {moon:?}", spin.rotation_period.value());
    assert_eq!(
        spin.rotation_period.value().0.to_bits(),
        orbital.0.to_bits()
    );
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
    let mut trace = Trace::new();
    let (spin, moon, _) = braked_in(&mut trace, 1, 1.0, 1.7);
    assert_eq!(moon, None);
    // The star's tides alone.
    let code = &trace.node(spin.state.node()).unwrap().code;
    assert_eq!(code.as_str(), "system.tide.spin-state");
}

#[test]
fn same_seed_same_moon() {
    let seed = (0..)
        .find(|&seed| draw(Seed::new(seed), EarthRadius(1.0)).is_some())
        .unwrap();
    let mut trace = Trace::new();
    let (first, first_moon, _) = braked_in(&mut trace, seed, 1.0, 1.0);
    // A free planet's spin is the star's braking of the moon's.
    assert_eq!(moon_state(&trace, &first), codes::SPIN_STATE);
    let (second, second_moon) = braked(seed, 1.0, 1.0);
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

/// The Moon's history run backward: with Earth's day now, a moon of the
/// Moon's mass was born when the Earth turned in about 5.0 h (the low end of
/// [`SPIN_OVER_CRITICAL`], today's angular momentum of the Earth and Moon),
/// and `evolve` gives that day back.
#[test]
fn the_asked_day_of_an_earth_with_the_moon_is_the_day_it_ends_with() {
    let planet = earth();
    let now = TAU / EARTH_SIDEREAL_DAY.0;
    let total = planet.momentum_now(now, MOON_RATIO, age()).unwrap();
    let moon = Kilogram(MOON_RATIO * planet.mass.0);
    let born = (total - planet.orbital(moon, planet.birth_axis())) / planet.inertia;
    println!("born in {:.2} h", hours(born));
    // Definition: 10 % on that spin, read off a range's end.
    assert!((hours(born) / 5.0 - 1.0).abs() < 0.1, "{} h", hours(born));
    let Outcome::Free { rate, .. } = evolve(MOON_RATIO, total, planet, age(), earth_reach()) else {
        panic!("the Moon is kept");
    };
    assert!((rate / now - 1.0).abs() < 1e-9);
}

/// The planet asked as `archetype` (#1533) at `au` from the Sun, with
/// Earth's structure for its mass and radius: its day and its moon.
fn asked(archetype: &'static str, seed: u64, au: f64) -> (Spin, Option<ImpactMoon>, Trace) {
    let mut trace = Trace::new();
    let (mut trial, _) = reference_trial(&mut trace, &EARTH);
    let id = ArchetypeId(Code::of(archetype));
    let placed = archetype::placement(&id).unwrap();
    trial.seed = Seed::new(seed);
    trial.mass = trace
        .leaf(Code::of("test.mass"), placed.mass.0, Provenance::Input)
        .unwrap();
    trial.archetype = Some(id);
    trial.orbit.semi_major_axis = trace
        .leaf(Code::of("test.a"), AstronomicalUnit(au), Provenance::Input)
        .unwrap();
    // The radius at Earth's density; the day does not read it.
    let radius = EarthRadius(placed.mass.0.0.cbrt());
    let primordial =
        spin::rocky(Some(placed), trial.seed, &trial.mass, radius, &mut trace).unwrap();
    let body = Body {
        mass: &trial.mass,
        radius,
        moment_of_inertia: EARTH_MOMENT,
        density: EARTH_DENSITY,
        kind: TidalKind::Rocky,
        from: Vec::new(),
    };
    let (spin, moon) = braked_by_moon(primordial, &body, &trial, &mut trace).unwrap();
    (spin, moon, trace)
}

#[test]
fn an_asked_planet_has_its_day_and_a_moon_that_can_have_left_it() {
    // Definition: Mars's mean distance, 1.52 au (a test choice).
    for (id, au, day) in [
        ("earth-like", 1.0, EARTH_SIDEREAL_DAY),
        ("mars-like", 1.52, MARS_SIDEREAL_DAY),
    ] {
        let radius = EarthRadius(
            archetype::placement(&ArchetypeId(Code::of(id)))
                .unwrap()
                .mass
                .0
                .0
                .cbrt(),
        );
        let (mut kept, mut dropped) = (Vec::new(), Vec::new());
        for seed in 0..400 {
            let (spin, moon, trace) = asked(id, seed, au);
            assert_eq!(*spin.state.value(), SpinState::Free);
            let published = Second::from(*spin.rotation_period.value());
            assert!((published.0 - day.0).abs() < 1e-6, "{id}: {published:?}");
            let node = trace.node(spin.rotation_period.node()).unwrap();
            assert!(matches!(node.origin, Origin::Leaf(Provenance::Input)));
            match (draw(Seed::new(seed), radius), moon) {
                (Some(drawn), Some(moon)) => {
                    // Still migrating outward: past the synchronous orbit.
                    let host = SolarMass::from(EARTH_MASS).0
                        * archetype::placement(&ArchetypeId(Code::of(id)))
                            .unwrap()
                            .mass
                            .0
                            .0;
                    assert!(orbit::period(moon.axis, SolarMass(host)).0 > 1.1);
                    kept.push(drawn.ratio);
                }
                (Some(drawn), None) => dropped.push(drawn.ratio),
                (None, moon) => assert_eq!(moon, None),
            }
        }
        // The kept ratios are one range holding the Moon's: a lighter moon
        // fell, a heavier one needs a birth spin past break-up.
        let low = kept.iter().copied().fold(f64::INFINITY, f64::min);
        let high = kept.iter().copied().fold(0.0, f64::max);
        println!(
            "{id}: {} kept on {low}..{high}, {} dropped",
            kept.len(),
            dropped.len()
        );
        assert!(low < MOON_RATIO && MOON_RATIO < high);
        assert!(dropped.iter().all(|&q| q < low || q > high));
        assert!(dropped.iter().any(|&q| q < low) && dropped.iter().any(|&q| q > high));
    }
}

#[test]
fn the_star_locks_an_asked_earth_close_in() {
    // Definition: 0.1 au from the Sun, where the star locks an Earth
    // however fast it was born: it turns once per orbit, or as its
    // resonance does, and a moon stays only under the star's bound.
    let bound = max_moon_mass(
        SOLAR_MASS,
        EARTH_MASS,
        Metre::from(EarthRadius(1.0)),
        Metre::from(AstronomicalUnit(0.1)),
        ROCKY_K2_OVER_Q,
        Second::from(Year::from(Gyr(4.5673))),
    );
    for seed in 0..40 {
        let (spin, moon, trace) = asked("earth-like", seed, 0.1);
        assert_ne!(*spin.state.value(), SpinState::Free);
        let node = trace.node(spin.rotation_period.node()).unwrap();
        assert_eq!(node.code.as_str(), "system.tide.rotation-period");
        assert!(moon.is_none_or(|moon| moon.mass.0 * EARTH_MASS.0 <= bound.0));
    }
}

#[test]
fn an_asked_earth_keeps_its_day_where_a_faster_birth_leaves_it() {
    // Between the orbit where the star despins an Earth born with today's
    // day and the one where it despins an Earth born at break-up, the asked
    // day holds: a planet born faster has it now. 0.55 au is a test choice.
    let mut trace = Trace::new();
    let (mut trial, _) = reference_trial(&mut trace, &EARTH);
    trial.orbit.semi_major_axis = trace
        .leaf(
            Code::of("test.a"),
            AstronomicalUnit(0.55),
            Provenance::Input,
        )
        .unwrap();
    let tide = spin::Braked {
        mass: &trial.mass,
        radius: EarthRadius(1.0),
        moment_of_inertia: Some(EARTH_MOMENT),
        kind: TidalKind::Rocky,
        from: Vec::new(),
    };
    let born_now = primordial(&mut trace);
    let left = spin::tidal(born_now, &tide, &trial, &mut trace).unwrap();
    assert_ne!(*left.state.value(), SpinState::Free);
    let (spin, ..) = asked("earth-like", 1, 0.55);
    assert_eq!(*spin.state.value(), SpinState::Free);
    assert!((spin.rotation_period.value().0 * DAY.0 - EARTH_SIDEREAL_DAY.0).abs() < 1e-6);
}

#[test]
fn an_asked_venus_turns_backwards_in_243_days_without_an_impact_moon() {
    // Venus's mean distance, 0.723 au (a test choice). No moon born outside
    // the Roche limit can migrate out from a planet that turns so slowly.
    let mut drawn = 0;
    for seed in 0..400 {
        let (spin, moon, _) = asked("venus-like", seed, 0.723);
        assert_eq!(*spin.state.value(), SpinState::Free);
        assert!((spin.rotation_period.value().0 * 24.0 - 5832.6).abs() < 1e-6);
        assert!(spin.obliquity.value().0 > 90.0);
        assert_eq!(moon, None, "seed {seed}");
        drawn += usize::from(draw(Seed::new(seed), EarthRadius(0.95)).is_some());
    }
    assert!(drawn > 100, "{drawn} impact moons drawn");
}

#[test]
fn an_asked_mercury_turns_three_times_in_two_orbits() {
    // The band's orbits round the Sun, and one far out, where the star's
    // tides would leave a drawn spin free.
    for au in [0.37, 0.41, 1.0] {
        for seed in 0..40 {
            let (spin, _, trace) = asked("mercury-like", seed, au);
            assert_eq!(
                *spin.state.value(),
                SpinState::Resonant { spin: 3, orbit: 2 }
            );
            let state = trace.node(spin.state.node()).unwrap();
            assert!(matches!(state.origin, Origin::Leaf(Provenance::Imposed)));
        }
    }
}

/// The spin the draw places on an asked `archetype` of `mass` and `radius`
/// at `au` from the Sun, and its trace.
fn placed_giant(archetype: &'static str, mass: f64, radius: f64, au: f64) -> (Spin, Trace) {
    let mut trace = Trace::new();
    let (mut trial, _) = reference_trial(&mut trace, &EARTH);
    let id = ArchetypeId(Code::of(archetype));
    let placed = archetype::placement(&id);
    trial.archetype = Some(id);
    trial.mass = trace
        .leaf(Code::of("test.mass"), EarthMass(mass), Provenance::Input)
        .unwrap();
    trial.orbit.semi_major_axis = trace
        .leaf(Code::of("test.a"), AstronomicalUnit(au), Provenance::Input)
        .unwrap();
    let class = timeline::PlanetClass::GasGiant;
    let radius = EarthRadius(radius);
    let spin = crate::draw::placed_spin(class, &trial, radius, placed, None, &mut trace).unwrap();
    (spin, trace)
}

#[test]
fn an_asked_giant_has_its_day_unless_the_star_despins_it() {
    // Definition: test choices. Saturn's mass and distance, at its radius
    // and at a young one of 1.2 Jupiter radii, whose fluid break-up is
    // slower than its day: no tide takes the day from it.
    for radius in [9.4, 13.4] {
        let (spin, trace) = placed_giant("saturn-like", 95.0, radius, 9.5);
        assert!((spin.rotation_period.value().0 * 24.0 - 10.5606).abs() < 1e-4);
        let node = trace.node(spin.rotation_period.node()).unwrap();
        assert!(matches!(node.origin, Origin::Leaf(Provenance::Input)));
    }
    // At 0.02 au the Sun despins a Jupiter however fast it was born.
    let (spin, trace) = placed_giant("jupiter-like", 317.8, 11.2, 0.02);
    assert!(spin.rotation_period.value().0 * 24.0 > 9.925);
    let node = trace.node(spin.rotation_period.node()).unwrap();
    assert_eq!(node.code.as_str(), "system.tide.rotation-period");
}
