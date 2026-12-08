//! Tier 1: the primordial envelope draw, by mass regime.

use super::envelope::{EnvelopeDraw, envelope_fraction};
use science::constants::EARTH_MASSES_PER_JUPITER_MASS;
use science::envelope::{HIGHEST_TABULATED, envelope_thickness};
use science::giants::{GAS_GIANT_MIN_MASS, core_bounds};
use science::units::{EarthFlux, EarthMass, Gyr};
use timeline::Seed;

/// The seeds each mass is drawn with.
const SEEDS: u64 = 500;

fn draws(mass: f64) -> Vec<EnvelopeDraw> {
    (0..SEEDS)
        .map(|s| envelope_fraction(Seed::new(s), EarthMass(mass), None).unwrap())
        .collect()
}

fn assert_within(mass: f64, low: f64, high: f64) {
    for d in draws(mass) {
        assert!(
            d.fraction >= low * (1.0 - 1e-9) && d.fraction <= high * (1.0 + 1e-9),
            "{mass} M_E: {} outside [{low}, {high}]",
            d.fraction
        );
    }
}

// Expected bounds: Lammer et al. 2014 Tables 1 to 3 (arXiv:1401.2765), read
// in `draw-bounds.md` section 4a, capped at 0.20 (the Lopez & Fortney 2014
// tables' edge); Lopez & Fortney 2014 and Helled et al. 2011 for the
// regimes above (sections 4b, 4c).
#[test]
fn envelope_bounds_by_mass() {
    assert_within(0.05, 0.0, 0.0);
    assert_within(0.1, 4.4e-8, 1.0e-4);
    assert_within(1.0, 8.1e-6, 0.025);
    assert_within(3.0, 2.0e-4, 0.20);
    assert_within(5.0, 8.7e-4, 0.20);
    assert_within(7.0, 8.7e-4, 0.20);
    assert_within(10.0, 0.09, 0.20);
    assert_within(15.0, 0.09, 0.20);
    assert_within(19.9, 0.09, 0.20);
    assert_within(29.9, 0.09, 0.20);
}

/// Source: Owen & Wu 2017 (ApJ 847, 29) section 3.3, `X_min = 0.01`, the
/// smallest initial envelope of their log-flat draw: the floor an asked mini-Neptune's
/// draw keeps (issue #1100).
const ASKED_FLOOR: f64 = 0.01;

fn fraction(seed: u64, mass: f64, floor: Option<f64>) -> f64 {
    envelope_fraction(Seed::new(seed), EarthMass(mass), floor)
        .unwrap()
        .fraction
}

// Issue #1100: a floor raises the low end of both log-uniform regimes
// (Lammer's grid at 3 M_E, the mini-Neptunes from 5) and keeps their high
// end, 0.20; for one seed the floored draw is never below the free one.
// Above a regime's high end it is clamped to it (Lammer et al. 2014's
// 0.025 at 1 M_E); outside those regimes it changes nothing.
#[test]
fn a_floor_raises_the_low_end_of_the_draw() {
    for mass in [3.0, 5.0, 7.0, 9.9] {
        for s in 0..SEEDS {
            let (floored, free) = (
                fraction(s, mass, Some(ASKED_FLOOR)),
                fraction(s, mass, None),
            );
            assert!(
                (ASKED_FLOOR * (1.0 - 1e-9)..=0.20 * (1.0 + 1e-9)).contains(&floored),
                "{mass} M_E: {floored}"
            );
            assert!(floored >= free, "{mass} M_E, seed {s}: {floored} < {free}");
        }
    }
    for s in 0..SEEDS {
        let clamped = fraction(s, 1.0, Some(0.5));
        assert!((clamped - 0.025).abs() < 1e-9, "{clamped}");
        for mass in [0.05, 15.0, 318.0] {
            assert_eq!(
                fraction(s, mass, Some(0.5)),
                fraction(s, mass, None),
                "{mass} M_E"
            );
        }
    }
}

#[test]
fn between_the_grid_masses_the_bounds_stay_between_the_neighbours() {
    // 0.2 M_E lies between the 0.1 and 0.5 nodes: its bounds lie between
    // theirs (log-linear interpolation, monotone nodes).
    assert_within(0.2, 4.4e-8, 5.9e-3);
    assert_within(2.5, 6.1e-5, 0.20);
}

#[test]
fn a_gas_giant_core_stays_in_the_tables() {
    // Thorngren et al. 2016 (arXiv:1511.07854), Sect. V.1 p. 9: the
    // one-sigma scatter around the fit is the factor 10^sigma = 1.82; the
    // draw spans two sigma either side, 1.82^2.
    let band = 1.82_f64.powi(2);
    for mass in [30.0, 50.0, 318.0, 3_000.0] {
        let (low, high) = core_bounds(EarthMass(mass)).unwrap();
        // Thorngren et al. 2016, Mz = 57.9 (M / M_J)^0.61 M_E.
        let fit = 57.9 * (mass / EARTH_MASSES_PER_JUPITER_MASS).powf(0.61);
        for d in draws(mass) {
            let z = d.heavy_mass.unwrap().0;
            assert!(
                z >= low.0 * (1.0 - 1e-9) && z <= high.0 * (1.0 + 1e-9),
                "{mass}: {z}"
            );
            assert!(z >= fit / band * (1.0 - 1e-9) && z <= fit * band * (1.0 + 1e-9));
            let envelope = 1.0 - z / mass;
            assert!((d.fraction - envelope).abs() < 1e-12);
            assert!(d.fraction > 0.0 && d.fraction < 1.0);
        }
    }
}

#[test]
fn only_a_gas_giant_has_a_heavy_mass() {
    for mass in [0.05, 1.0, 7.0, 15.0, 19.9, 25.0, 29.9] {
        assert!(draws(mass).iter().all(|d| d.heavy_mass.is_none()));
    }
    assert!(draws(30.0).iter().all(|d| d.heavy_mass.is_some()));
}

#[test]
fn the_fraction_is_monotone_in_its_uniform() {
    // One uniform per call in every regime: the draws of two masses are
    // monotone in it, within a regime and across regimes.
    // The fraction is a monotone function of the single uniform within a
    // regime: seeds ordered by the 5 to 10 M_E draw are ordered the same
    // way at another mass of that regime.
    let mut pairs: Vec<(f64, f64)> = (0..SEEDS)
        .map(|s| {
            let a = envelope_fraction(Seed::new(s), EarthMass(6.0), None)
                .unwrap()
                .fraction;
            let b = envelope_fraction(Seed::new(s), EarthMass(9.0), None)
                .unwrap()
                .fraction;
            (a, b)
        })
        .collect();
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    assert!(pairs.windows(2).all(|w| w[0].1 <= w[1].1));
    // The same holds across regimes: the uniform behind the 15 M_E draw
    // (uniform 0.09 to 0.20) orders the 7 M_E draw the same way.
    let mut across: Vec<(f64, f64)> = (0..SEEDS)
        .map(|s| {
            let a = envelope_fraction(Seed::new(s), EarthMass(7.0), None)
                .unwrap()
                .fraction;
            let b = envelope_fraction(Seed::new(s), EarthMass(15.0), None)
                .unwrap()
                .fraction;
            (a, b)
        })
        .collect();
    across.sort_by(|x, y| x.0.total_cmp(&y.0));
    assert!(across.windows(2).all(|w| w[0].1 <= w[1].1));
}

#[test]
fn the_draw_follows_its_seed() {
    let a = envelope_fraction(Seed::new(1), EarthMass(318.0), None).unwrap();
    let b = envelope_fraction(Seed::new(2), EarthMass(318.0), None).unwrap();
    assert_ne!(a, b);
}

#[test]
fn above_the_highest_core_the_heavy_mass_is_that_core() {
    // At 6 000 M_E (18.9 M_J, inside Thorngren et al. 2016's 20 M_J), the
    // fit's low end, 57.9 (6000 / 317.83)^0.61 / 1.82^2 = 104.9 M_E, lies
    // above the tables' highest core, 100 M_E (Fortney et al. 2007): the
    // heavy-element mass is that core, and the draw never fails.
    let (_, high) = core_bounds(EarthMass(6_000.0)).unwrap();
    assert_eq!(high.0, 100.0);
    for d in draws(6_000.0) {
        assert_eq!(d.heavy_mass, Some(high));
        assert!((d.fraction - (1.0 - 100.0 / 6_000.0)).abs() < 1e-12);
    }
}

/// Every ice giant the draw makes, up to the gas giants' edge, is one the
/// envelope law reads: the law's range is its own (study 65), so moving
/// the edge past it fails here instead of extrapolating unchecked.
#[test]
fn the_ice_giants_stay_inside_the_envelope_law() {
    let read = envelope_thickness(
        GAS_GIANT_MIN_MASS,
        HIGHEST_TABULATED,
        EarthFlux(1.0),
        Gyr(5.0),
    );
    assert!(read.is_ok(), "{read:?}");
}
