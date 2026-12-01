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
