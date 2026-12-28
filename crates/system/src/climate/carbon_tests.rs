//! Tier 1: the carbonate thermostat and the maximum greenhouse.

use super::body::ClimateBody;
use super::carbon::{Probe, THERMOSTAT_K, maximum_greenhouse, root_within, thermostat};
use super::fixture::{earth, titan};
use super::{ClimateInputs, GREENHOUSE_DECADES, Numerics, THERMOSTAT_TOLERANCE, TOLERANCE};
use science::radiation::gases::Weights;
use science::units::{Bar, Fraction, Kelvin, WattPerSquareMetre};

/// Definition: the Bond albedo the tests take the light under, 0.3, a
/// test input (Earth's is 0.306, NASA Earth fact sheet).
const TEST_ALBEDO: f64 = 0.3;

/// Source: Earth's average surface temperature, 288 K (NASA Earth fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
const EARTH_SURFACE: Kelvin = Kelvin(288.0);

/// Definition: the window around Earth's 288 K the thermostat holds it
/// in, 0.05 K, five times the solver's tolerance ([`TOLERANCE`]).
const HELD: Kelvin = Kelvin(0.05);

/// Definition: the finer thermostat tolerance, a tenth of
/// [`THERMOSTAT_TOLERANCE`] (study 25, "Solver constants").
const FINER_THERMOSTAT: f64 = THERMOSTAT_TOLERANCE / 10.0;

/// Definition: how far the finer thermostat may move the temperature,
/// 0.01 K, the solver's tolerance (study 25, "Solver constants").
const THERMOSTAT_MOVE: Kelvin = Kelvin(0.01);

/// Definition: a wider search, one decade more than
/// [`GREENHOUSE_DECADES`].
const WIDER_DECADES: f64 = GREENHOUSE_DECADES + 1.0;

/// Definition: how far the wider search may move the maximum, 1 % of the
/// CO₂. The golden section's resolution is 0.2 % (0.618¹⁸ of five
/// decades), but the gain is flat at its top and the pick wanders more:
/// on the reference Earth, searches of 4 to 5 decades in steps of 0.1
/// return 8.069 to 8.102 bar, 0.4 % apart, on `main` (81844560) as after
/// #679, where a change of 7e-6 bar in Earth's N₂ moved the five-decade
/// pick from 8.077 to 8.094 bar. A maximum outside the range would move
/// it by decades. The noisy search is issue #689.
const GREENHOUSE_MOVE: f64 = 1e-2;

/// Earth at 1 au under [`TEST_ALBEDO`]: its body, the light and the
/// emissivity of its surface at 288 K.
fn earth_under_test_albedo(
    inputs: &super::ClimateInputs,
    numerics: Numerics,
) -> (ClimateBody<'_>, WattPerSquareMetre, Fraction) {
    let mut body = ClimateBody::new(inputs, numerics);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let e = body.emissivity_at(EARTH_SURFACE, &inputs.air);
    (body, light, e)
}

#[test]
fn the_thermostat_holds_earth_at_288_k() {
    let inputs = earth();
    let (mut body, light, e) = earth_under_test_albedo(&inputs, Numerics::DEFAULT);
    let (air, t, regulated) = thermostat(&mut body, light, &inputs.air, e, THERMOSTAT_K);
    assert!(regulated, "{air:?} at {t:?}");
    assert!((t.0 - EARTH_SURFACE.0).abs() < HELD.0, "{t:?}");
    let most = body.greenhouse_co2(&inputs.air);
    assert!(air.co2 <= most.0, "{air:?} over {most:?}");
    assert!(
        most.0 <= inputs.carbon.0,
        "{most:?} over {:?}",
        inputs.carbon
    );
}

#[test]
fn the_thermostat_holds_a_methane_earth_at_its_target() {
    // #681: Earth under Titan's methane, whose stratosphere sends back
    // more of the light on the regulated air (4.19 bar of CO₂ here, 3.94
    // bar in the full solve at 1 AU) than on the air before the
    // thermostat (52 bar), which dilutes it. The thermostat's
    // definition: a regulated surface sits at `THERMOSTAT_K`, within the
    // surface solver's tolerance and what the thermostat's own moves it
    // by.
    let inputs = ClimateInputs {
        air: Weights {
            ch4: titan().air.ch4,
            ..earth().air
        },
        ..earth()
    };
    let (mut body, light, e) = earth_under_test_albedo(&inputs, Numerics::DEFAULT);
    let (air, t, regulated) = thermostat(&mut body, light, &inputs.air, e, THERMOSTAT_K);
    assert!(regulated, "{air:?} at {t:?}");
    assert!(
        (t.0 - THERMOSTAT_K.0).abs() <= TOLERANCE.0 + THERMOSTAT_MOVE.0,
        "{t:?} under {air:?}"
    );
}

/// Definition: a target off [`THERMOSTAT_K`], 283 K, as the upper
/// atmosphere's loop retargets the thermostat (`rce_loop`).
const OTHER_TARGET: Kelvin = Kelvin(283.0);

#[test]
fn the_thermostat_holds_its_surface_at_another_target() {
    // The thermostat's definition, at any target: a regulated surface
    // sits there, within the surface solver's tolerance and what the
    // thermostat's own moves it by, with less CO₂ than at 288 K.
    let inputs = earth();
    let (mut body, light, e) = earth_under_test_albedo(&inputs, Numerics::DEFAULT);
    let (air, t, regulated) = thermostat(&mut body, light, &inputs.air, e, OTHER_TARGET);
    assert!(regulated, "{air:?} at {t:?}");
    assert!(
        (t.0 - OTHER_TARGET.0).abs() <= TOLERANCE.0 + THERMOSTAT_MOVE.0,
        "{t:?} under {air:?}"
    );
    let (warm, _, _) = thermostat(&mut body, light, &inputs.air, e, THERMOSTAT_K);
    assert!(air.co2 < warm.co2, "{air:?} against {warm:?}");
}

#[test]
fn the_thermostat_tolerance_is_converged() {
    let inputs = earth();
    let (mut body, light, e) = earth_under_test_albedo(&inputs, Numerics::DEFAULT);
    let (_, t, _) = thermostat(&mut body, light, &inputs.air, e, THERMOSTAT_K);
    // The maximum greenhouse does not read the thermostat's tolerance:
    // the finer solve keeps the one found.
    let finer = Numerics {
        thermostat_tolerance: FINER_THERMOSTAT,
        ..Numerics::DEFAULT
    };
    let (mut fine, light, e) = earth_under_test_albedo(&inputs, finer);
    fine.greenhouse = body.greenhouse;
    let (_, u, _) = thermostat(&mut fine, light, &inputs.air, e, THERMOSTAT_K);
    assert!((t.0 - u.0).abs() < THERMOSTAT_MOVE.0, "{t:?} against {u:?}");
}

#[test]
fn the_maximum_greenhouse_lies_inside_its_range() {
    let inputs = earth();
    let most = inputs.carbon.0.max(inputs.air.co2);
    let search = |numerics: Numerics| {
        let mut body = ClimateBody::new(&inputs, numerics);
        maximum_greenhouse(&mut body, &inputs.air)
    };
    let co2 = search(Numerics::DEFAULT);
    let wider = search(Numerics {
        greenhouse_decades: WIDER_DECADES,
        ..Numerics::DEFAULT
    });
    let floor = most * 10f64.powf(-GREENHOUSE_DECADES);
    assert!(
        co2.0 > floor && co2.0 < most,
        "{co2:?} in {floor} to {most}"
    );
    assert!(
        (wider.0 / co2.0 - 1.0).abs() < GREENHOUSE_MOVE,
        "{co2:?} against {wider:?}"
    );
    let _: Bar = co2;
}

/// A probe of `f` at `x` that meets the stop within `stop` of its root.
fn probe(f: impl Fn(f64) -> f64, stop: f64) -> impl FnMut(f64) -> Result<Probe<f64>, ()> {
    move |x| {
        let v = f(x);
        Ok(Probe {
            x,
            f: v,
            done: v.abs() < stop,
            state: x,
        })
    }
}

#[test]
fn a_first_point_that_meets_the_stop_is_the_only_one() {
    let mut seconds = 0;
    let (found, evaluations) = root_within(
        probe(|x| x - 1.0, 0.01),
        1.005,
        |_| {
            seconds += 1;
            0.0
        },
        (-10.0, 10.0),
        50,
    )
    .expect("no failure");
    assert_eq!((found.x, evaluations, seconds), (1.005, 1, 0));
}

#[test]
fn points_on_one_side_extend_by_the_secant_then_close_in() {
    // tanh(x − 2): a rising function whose root is 2. Both first points
    // lie under it; the secant extends past it, Illinois closes in.
    let (found, evaluations) = root_within(
        probe(|x| (x - 2.0).tanh(), 1e-6),
        -1.0,
        |_| 0.0,
        (-10.0, 10.0),
        50,
    )
    .expect("no failure");
    assert!(found.done, "the search met its stop");
    assert!((found.x - 2.0).abs() < 1e-6, "root {}", found.x);
    assert!(evaluations < 50, "{evaluations} evaluations");
}

#[test]
fn a_root_past_a_bound_ends_at_the_bound() {
    // x − 20 on [−10, 10]: no root within the range.
    let (found, _) = root_within(probe(|x| x - 20.0, 1e-6), 0.0, |_| 1.0, (-10.0, 10.0), 50)
        .expect("no failure");
    assert!(!found.done);
    assert_eq!(found.x, 10.0);
}

#[test]
fn a_second_point_outside_the_range_is_clamped() {
    let mut seen = Vec::new();
    let (found, _) = root_within(
        |x| {
            seen.push(x);
            probe(|x| x - 9.0, 1e-6)(x)
        },
        0.0,
        |_| 100.0,
        (-10.0, 10.0),
        50,
    )
    .expect("no failure");
    assert_eq!(seen[1], 10.0);
    assert!(found.done && (found.x - 9.0).abs() < 1e-6);
}

#[test]
fn a_search_stops_at_its_cap() {
    let (_, evaluations) = root_within(
        probe(|x| (x - 2.0).tanh(), 0.0),
        -1.0,
        |_| 0.0,
        (-10.0, 10.0),
        3,
    )
    .expect("no failure");
    assert_eq!(evaluations, 3);
}

#[test]
fn a_failed_evaluation_ends_the_search() {
    let mut calls = 0;
    let result = root_within(
        |x: f64| -> Result<Probe<f64>, &str> {
            calls += 1;
            if calls == 2 {
                Err("failed")
            } else {
                probe(|x| x - 1.0, 1e-6)(x).map_err(|()| "")
            }
        },
        0.0,
        |_| 5.0,
        (-10.0, 10.0),
        50,
    );
    assert_eq!(result.map(|(p, _)| p.x), Err("failed"));
    assert_eq!(calls, 2);
}
