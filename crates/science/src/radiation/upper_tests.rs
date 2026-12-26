//! Tests of the upper profile ([`UpperProfile`]): its tropopause, the
//! base of its topmost radiative run (rule C, Wiki study 46 § 9), and the
//! excess it keeps under it.

use super::*;

/// Definition: the constructed profile's levels, bar, from the ground
/// up: convective to 0.8 bar, a radiative pocket from 0.8 to 0.7,
/// convective again to 0.25, radiative above.
const PRESSURES_BAR: [f64; 12] = [1.0, 0.9, 0.8, 0.75, 0.7, 0.6, 0.5, 0.4, 0.3, 0.25, 0.2, 0.1];

/// Definition: the constructed adiabat's temperature, K, at 1 bar.
const GROUND_K: f64 = 288.0;

/// Definition: the constructed adiabat's fall, K per bar of pressure
/// lost (a straight line in `p`, enough for the profile's shape).
const FALL_K_PER_BAR: f64 = 100.0;

/// Definition: the pocket's excess over the adiabat, K.
const POCKET_K: f64 = 2.0;

/// Definition: the stratosphere's temperature, K, isothermal above the
/// tropopause (warmer than the adiabat at 0.25 bar, 213 K).
const STRATOSPHERE_K: f64 = 215.0;

/// Definition: the pocket's bounds, bar.
const POCKET_BAR: (f64, f64) = (0.7, 0.8);

/// Definition: the tropopause of the constructed profile, bar.
const TROPOPAUSE_BAR: f64 = 0.25;

/// Definition: a pressure inside the pocket, bar.
const IN_POCKET_BAR: f64 = 0.75;

/// Definition: a pressure in the convective layer between the pocket and
/// the tropopause, bar.
const BETWEEN_BAR: f64 = 0.5;

#[test]
fn the_tropopause_is_the_base_of_the_top_radiative_run() {
    let adiabat: Vec<f64> = PRESSURES_BAR
        .iter()
        .map(|p| GROUND_K - FALL_K_PER_BAR * (1.0 - p))
        .collect();
    let temperature: Vec<f64> = PRESSURES_BAR
        .iter()
        .zip(&adiabat)
        .map(|(&p, &a)| {
            if p <= TROPOPAUSE_BAR {
                STRATOSPHERE_K
            } else if (POCKET_BAR.0..=POCKET_BAR.1).contains(&p) {
                a + POCKET_K
            } else {
                a
            }
        })
        .collect();
    let upper =
        UpperProfile::new(PRESSURES_BAR.to_vec(), temperature, adiabat).expect("a valid profile");
    let (p, t) = upper.tropopause();
    assert_eq!((p.0, t.0), (TROPOPAUSE_BAR, STRATOSPHERE_K));
    assert!(
        (upper.excess_at(IN_POCKET_BAR) - POCKET_K).abs() < 1e-12,
        "{}",
        upper.excess_at(IN_POCKET_BAR)
    );
    assert_eq!(upper.excess_at(BETWEEN_BAR), 0.0);
    // The isothermal stratosphere's cold point is its lowest level.
    assert_eq!(
        upper.cold_point(),
        (Bar(TROPOPAUSE_BAR), Kelvin(STRATOSPHERE_K))
    );
    assert_eq!(upper.at(IN_POCKET_BAR), STRATOSPHERE_K);
}

/// Definition: a column's levels, bar, from the ground up: convective to
/// the tropopause at 0.25 bar, a stratosphere of four levels above.
const COOLING_AGAIN_BAR: [f64; 6] = [1.0, 0.5, 0.25, 0.2, 0.1, 0.05];

/// Definition: the stratosphere's temperatures, K, from the tropopause
/// (0.25 bar) up: cooling to a minimum at 0.2 bar, then warming, and
/// cooling again at the top level below that minimum (as an equilibrium's
/// top level, which holds all the air above it, does).
const COOLING_AGAIN_K: [f64; 4] = [215.0, 214.0, 220.0, 205.0];

/// Definition: the stratosphere's first minimum: its pressure, bar, and
/// temperature, K.
const FIRST_MINIMUM: (f64, f64) = (0.2, 214.0);

#[test]
fn the_cold_point_is_the_first_minimum_above_the_tropopause() {
    // The probe's cold point (Wiki study 46 § 5): walking up from the
    // tropopause while the air keeps cooling, not the coldest level.
    let adiabat: Vec<f64> = COOLING_AGAIN_BAR
        .iter()
        .map(|p| GROUND_K - FALL_K_PER_BAR * (1.0 - p))
        .collect();
    let below = COOLING_AGAIN_BAR.len() - COOLING_AGAIN_K.len();
    let temperature: Vec<f64> = adiabat[..below]
        .iter()
        .chain(&COOLING_AGAIN_K)
        .copied()
        .collect();
    let upper = UpperProfile::new(COOLING_AGAIN_BAR.to_vec(), temperature, adiabat)
        .expect("a valid profile");
    assert_eq!(
        upper.tropopause(),
        (Bar(TROPOPAUSE_BAR), Kelvin(COOLING_AGAIN_K[0]))
    );
    assert_eq!(
        upper.cold_point(),
        (Bar(FIRST_MINIMUM.0), Kelvin(FIRST_MINIMUM.1))
    );
}

/// Definition: two radiative columns on the same σ grid over grounds of
/// 1 and 2 bar (every level warmer than the 100 K adiabat): the σ grid.
const RELAX_SIGMA: [f64; 3] = [1.0, 0.5, 0.1];

/// Definition: the new column's temperatures, K.
const RELAX_NEW_K: [f64; 3] = [300.0, 250.0, 210.0];

/// Definition: the previous column's temperatures, K.
const RELAX_OLD_K: [f64; 3] = [290.0, 240.0, 230.0];

fn radiative(ground_bar: f64, temperature: &[f64]) -> UpperProfile {
    UpperProfile::new(
        RELAX_SIGMA.iter().map(|s| s * ground_bar).collect(),
        temperature.to_vec(),
        vec![100.0; 3],
    )
    .unwrap()
}

#[test]
fn relaxing_by_one_keeps_the_new_profile() {
    let new = radiative(2.0, &RELAX_NEW_K);
    let old = radiative(1.0, &RELAX_OLD_K);
    assert_eq!(new.relaxed(&old, 1.0), new);
}

#[test]
fn relaxing_by_zero_keeps_the_old_temperatures() {
    let new = radiative(2.0, &RELAX_NEW_K);
    let old = radiative(1.0, &RELAX_OLD_K);
    let relaxed = new.relaxed(&old, 0.0);
    for (s, t) in RELAX_SIGMA.iter().zip(RELAX_OLD_K) {
        assert_eq!(relaxed.at(s * 2.0), t);
    }
}

#[test]
fn the_moves_are_read_at_the_same_sigma() {
    let new = radiative(2.0, &RELAX_NEW_K);
    let old = radiative(1.0, &RELAX_OLD_K);
    // |300 − 290|, |250 − 240|, |210 − 230| at σ = 1, 0.5, 0.1, over
    // grounds 1 bar apart.
    assert_eq!(new.moves(&old), vec![10.0, 10.0, 20.0]);
    assert_eq!(new.moves(&new), vec![0.0; 3]);
}

/// Definition: the temperature, K, at 0.3 bar of the column whose
/// tropopause moved down a level to it (warmer than the adiabat there,
/// 218 K).
const MOVED_TROPOPAUSE_K: f64 = 220.0;

/// Definition: the level, bar, where the two columns' tropopauses differ.
const MOVED_TROPOPAUSE_BAR: f64 = 0.3;

/// Definition: two columns on [`PRESSURES_BAR`] over the same 1 bar
/// ground, on the adiabat up to their tropopause and at
/// [`STRATOSPHERE_K`] above it: one with its tropopause at
/// [`TROPOPAUSE_BAR`], the other a level lower, at
/// [`MOVED_TROPOPAUSE_BAR`] and [`MOVED_TROPOPAUSE_K`].
fn tropopauses_a_level_apart() -> (UpperProfile, UpperProfile) {
    let adiabat: Vec<f64> = PRESSURES_BAR
        .iter()
        .map(|p| GROUND_K - FALL_K_PER_BAR * (1.0 - p))
        .collect();
    let column = |moved: bool| {
        let temperature = PRESSURES_BAR
            .iter()
            .zip(&adiabat)
            .map(|(&p, &a)| match p {
                _ if p <= TROPOPAUSE_BAR => STRATOSPHERE_K,
                _ if moved && p == MOVED_TROPOPAUSE_BAR => MOVED_TROPOPAUSE_K,
                _ => a,
            })
            .collect();
        UpperProfile::new(PRESSURES_BAR.to_vec(), temperature, adiabat.clone()).unwrap()
    };
    (column(false), column(true))
}

#[test]
fn a_level_that_changes_side_of_the_tropopause_moves() {
    let (high, low) = tropopauses_a_level_apart();
    assert_eq!(high.tropopause().0, Bar(TROPOPAUSE_BAR));
    assert_eq!(low.tropopause().0, Bar(MOVED_TROPOPAUSE_BAR));
    // The level at 0.3 bar is the only one that differs: either way its
    // move is its own temperature in the two columns, 220 K against the
    // adiabat's 218 K, not the other column's tropopause (#1496).
    let level = PRESSURES_BAR
        .iter()
        .position(|&p| p == MOVED_TROPOPAUSE_BAR)
        .unwrap();
    let adiabat = GROUND_K - FALL_K_PER_BAR * (1.0 - MOVED_TROPOPAUSE_BAR);
    let moved = MOVED_TROPOPAUSE_K - adiabat;
    let mut expected = vec![0.0; PRESSURES_BAR.len()];
    expected[level] = moved;
    assert_eq!(low.moves(&high), expected);
    assert_eq!(high.moves(&low), expected);
    // Relaxed halfway toward the other column, the level takes half of
    // that move: above the tropopause as a temperature, under it as an
    // excess over the adiabat.
    let relaxed = low.relaxed(&high, 0.5);
    assert_eq!(
        relaxed.tropopause(),
        (Bar(MOVED_TROPOPAUSE_BAR), Kelvin(adiabat + 0.5 * moved))
    );
    let relaxed = high.relaxed(&low, 0.5);
    assert_eq!(relaxed.tropopause(), high.tropopause());
    assert_eq!(relaxed.excess_at(MOVED_TROPOPAUSE_BAR), 0.5 * moved);
}

/// Definition: the `σ` halfway in `ln p` between the last level under the
/// tropopause of [`a_crossed_level_is_read_between_the_previous_levels`]'s
/// previous profile, 0.5, and that tropopause, 0.1.
const HALFWAY_SIGMA: f64 = 0.223_606_797_749_979;

#[test]
fn a_crossed_level_is_read_between_the_previous_levels() {
    let column = |ground: f64, sigma: [f64; 3], temperature: [f64; 3], adiabat: [f64; 3]| {
        let pressure = sigma.iter().map(|s| s * ground).collect();
        UpperProfile::new(pressure, temperature.to_vec(), adiabat.to_vec()).unwrap()
    };
    let previous = column(
        1.0,
        [1.0, 0.5, 0.1],
        [300.0, 250.0, 200.0],
        [300.0, 250.0, 150.0],
    );
    let sigma = [1.0, HALFWAY_SIGMA, 0.1];
    let new = column(2.0, sigma, [300.0, 240.0, 200.0], [300.0, 200.0, 150.0]);
    assert_eq!(new.tropopause().0, Bar(2.0 * HALFWAY_SIGMA));
    // Over another ground, halfway between the previous 250 and 200 K.
    let read = new.relaxed(&previous, 0.0).tropopause().1.0;
    assert!((read - 225.0).abs() < 1e-9, "{read} K");
    let moved = new.moves(&previous)[1];
    assert!((moved - 15.0).abs() < 1e-9, "{moved} K");
}
