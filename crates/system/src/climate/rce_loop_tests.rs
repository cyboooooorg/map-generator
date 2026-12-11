//! Tier 1: the upper atmosphere's loop on Mars, the cheapest air of the
//! reference planets, and its oscillation rule.

use super::branches::{Bistable, Solved, solve};
use super::fixture::mars;
use super::rce_loop::{LoopEnd, oscillates, upper_loop, upper_loop_with};
use super::settle_tests::{MARS_SURFACE, MARS_WINDOW};
use science::units::{Bar, Fraction};
use timeline::ClimateState;

/// Definition: a snowball draw over any chance, 1: never frozen where a
/// temperate branch exists.
const WARM_DRAW: f64 = 1.0;

#[test]
fn opposite_moves_that_do_not_shrink_oscillate() {
    assert!(oscillates(1.0, -1.0));
    assert!(oscillates(1.0, -2.0));
    assert!(!oscillates(1.0, -0.5));
    assert!(!oscillates(1.0, 0.5));
    // Under the balance's tolerance, 0.01 K: noise of its root search.
    assert!(!oscillates(1e-6, -1e-6));
    assert!(!oscillates(1e-6, -2e-6));
}

#[test]
fn a_failed_loop_keeps_the_climate_it_started_from() {
    let inputs = mars();
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    // One pass moves the profile from the skin column by far more than
    // the equilibrium resolves: it cannot settle, so the loop ends capped
    // after moving the climate.
    let looped = upper_loop_with(&inputs, solved, 1).expect("a finite climate");
    assert_eq!(looped.end, LoopEnd::Capped, "{looped:?}");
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
