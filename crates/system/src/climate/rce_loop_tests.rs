//! Tier 1: the upper atmosphere's loop on Mars, the cheapest air of the
//! reference planets, and on a Titan its ground used to escape.

use super::TOLERANCE;
use super::branches::{Bistable, Solved, solve};
use super::carbon::THERMOSTAT_K;
use super::fixture::{earth, lit, mars, titan};
use super::rce_loop::{LoopEnd, upper_loop, upper_loop_with};
use super::settle_tests::{MARS_SURFACE, MARS_WINDOW};
use science::radiation::gases::Weights;
use science::units::{Bar, Fraction};
use timeline::ClimateState;

/// Definition: a snowball draw over any chance, 1: never frozen where a
/// temperate branch exists.
const WARM_DRAW: f64 = 1.0;

#[test]
fn a_capped_loop_keeps_the_climate_it_started_from() {
    let inputs = mars();
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    // The first pass moves the profile from the skin column by far more
    // than the equilibrium resolves, so it cannot settle.
    let looped = upper_loop_with(&inputs, solved, 1).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Capped, "{looped:?}");
    assert_eq!(looped.passes, 1);
    assert_eq!(looped.solved, solved);
    assert_eq!(looped.upper, None);
}

/// A pass of the loop whose profile's annual balance is not finite (a
/// NaN rotation period, so a NaN diffusion) fails the loop with the
/// solver's error rather than a failed pass that keeps the climate it
/// started from (#1247).
#[test]
fn a_loop_pass_not_finite_is_an_error() {
    let inputs = mars();
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    let mut spun = inputs.clone();
    spun.rotation_period = science::units::Second(f64::NAN);
    let error = upper_loop(&spun, solved).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("system.climate.out-of-range: quantity=annual-balance"),
        "{error}"
    );
}

#[test]
fn mars_settles_under_its_upper_air() {
    let inputs = mars();
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    // Given a state its climate does not have (Mars keeps no water to run
    // away), the loop derives the state again on the climate it settles.
    let wrong = Solved {
        state: ClimateState::Runaway,
        ..solved
    };
    let looped = upper_loop(&inputs, wrong).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Settled, "{looped:?}");
    assert!(looped.upper.is_some());
    assert_eq!(looped.solved.state, solved.state);
    let t = looped.solved.settle.temperature.0;
    assert!((t - MARS_SURFACE.0).abs() <= MARS_WINDOW.0, "{t} K");
}

/// Definition: the least of the lights tried, as multiples of Titan's own,
/// at which its loop failed while a balance under the last pass's profile
/// set its ground (#720).
const WARMER_TITAN_LIGHT: f64 = 1.19;

/// Tier 1's one loop on a Titan;
/// `a_warmer_titan_settles_under_its_upper_air` (tier 3) tries the lights
/// around it.
#[test]
fn a_titan_its_ground_used_to_escape_settles() {
    let titan = titan();
    let inputs = lit(&titan, WARMER_TITAN_LIGHT * titan.sources[0].flux.0);
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    let looped = upper_loop(&inputs, solved).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Settled, "{looped:?}");
}

/// Definition: the levels a decade of pressure the test below reads, the
/// climate column's.
const READ_LEVELS_PER_DECADE: f64 = 20.0;

/// Definition: how many of them it reads from the ground up, to 0.2 bar on
/// Titan: under its cold point, 0.13 bar, where the temperature still falls.
const READ_LEVELS: u32 = 18;

/// Titan's upper troposphere cools evenly with height (#1505, Wiki study
/// 107 § 3): over the ground's convective block, no level's fall in
/// temperature is under half the one below it. The solve used to stop on a
/// profile falling by 2.9 K and 0.3 K in turn, its ground 1.3 K too cold.
#[test]
fn titans_upper_troposphere_cools_evenly() {
    let looped =
        upper_loop(&titan(), solve(&titan(), WARM_DRAW).unwrap()).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Settled, "{looped:?}");
    let upper = looped.upper.expect("an upper air");
    let surface = upper.surface().0;
    // The excess over the adiabat is 0 in the block: `at` reads the levels
    // over it.
    let t: Vec<f64> = (0..READ_LEVELS)
        .map(|i| surface * 10f64.powf(-f64::from(i) / READ_LEVELS_PER_DECADE))
        .filter(|&p| upper.reaches_tropopause(p, surface))
        .map(|p| upper.at(p))
        .collect();
    let falls: Vec<f64> = t.windows(2).map(|w| w[0] - w[1]).collect();
    println!(
        "{:?}, falls {falls:.2?} K",
        looped.solved.settle.temperature
    );
    assert!(falls.len() > 1, "{falls:?}");
    for pair in falls.windows(2) {
        assert!(pair[1] > 0.5 * pair[0], "{falls:?}");
    }
}

/// Definition: a light, a tenth of Earth's, that leaves a planet without
/// CO₂ far under the thermostat's target.
const DIM_FLUX: f64 = 0.1;

/// A planet with plates and water whose air holds no CO₂ (its ice stores
/// it) has none to regulate: too cold for the thermostat, it settles.
#[test]
fn a_cold_thermostat_without_co2_settles() {
    let mut inputs = lit(&earth(), DIM_FLUX);
    inputs.carbon = Bar(0.0);
    inputs.air.co2 = 0.0;
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    assert!(!solved.settle.regulated);
    let looped = upper_loop(&inputs, solved).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Settled, "{looped:?}");
    assert!(looped.solved.settle.temperature < THERMOSTAT_K);
}

/// Earth's thermostat holds its equilibrium's surface at its target,
/// whichever way the climate it starts from says its thermostat went: a
/// start past a bound of its CO₂ (none left, or some handed over to its
/// collapse) regulates again once the surface crosses the target.
#[test]
#[ignore = "heavy: Earth's loop from each bound of its thermostat"]
fn earths_thermostat_regulates_from_either_bound() {
    let inputs = earth();
    let regulated = solve(&inputs, WARM_DRAW).unwrap();
    assert!(regulated.settle.regulated);
    for co2 in [0.0, regulated.settle.air.co2] {
        let mut past = regulated;
        past.settle.regulated = false;
        past.settle.air.co2 = co2;
        let looped = upper_loop(&inputs, past).expect("a finite climate");
        assert_eq!(looped.end, LoopEnd::Settled, "{looped:?}");
        let settle = &looped.solved.settle;
        assert!(settle.regulated && settle.air.co2 > 0.0, "{settle:?}");
        let off = (settle.temperature.0 - THERMOSTAT_K.0).abs();
        assert!(off < TOLERANCE.0, "{off} K");
    }
}

/// Definition: a weight, bar, a hundredth or less of the collisions of an
/// air at its exobase (`science::transport::collisionless`).
const EXOSPHERE_BAR: f64 = 1e-14;

#[test]
fn a_ground_above_its_exobase_has_no_loop() {
    let inputs = mars();
    let mut solved = solve(&inputs, WARM_DRAW).unwrap();
    solved.settle.air = Weights {
        co2: EXOSPHERE_BAR,
        ..Weights::default()
    };
    let looped = upper_loop(&inputs, solved).expect("a finite climate");
    assert_eq!((looped.end, looped.passes), (LoopEnd::Skipped, 0));
    assert_eq!(looped.solved, solved);
    assert_eq!(looped.upper, None);
}

/// Definition: a frozen branch's CO₂, bar: froze with, still frozen,
/// thawed.
const BRANCH_CO2: [f64; 3] = [1e-3, 2e-3, 3e-3];

#[test]
fn the_frozen_branch_holds_its_co2_whatever_its_state() {
    let [froze, still_frozen, thaw] = BRANCH_CO2.map(Bar);
    // The frozen branch's climate that thawed is Temperate, and still
    // holds the branch's CO₂; the warm one holds none, whatever its state.
    let frozen = Solved {
        state: ClimateState::Temperate,
        bistable: Some(Bistable {
            froze,
            still_frozen,
            thaw: Some(thaw),
            chance: Fraction::new(1.0).unwrap(),
        }),
        frozen: true,
        ..solve(&mars(), WARM_DRAW).unwrap()
    };
    assert_eq!(frozen.frozen_co2(), Some(still_frozen));
    let warm = Solved {
        state: ClimateState::Snowball,
        frozen: false,
        ..frozen
    };
    assert_eq!(warm.frozen_co2(), None);
}
