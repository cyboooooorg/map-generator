//! Tests of Fu's runoff against the limits of Budyko's framework, as
//! stated in `docs/science/rivers-and-lakes.md`, "Runoff" (Moussa &
//! Lhomme 2016, Table 1; Greve et al. 2016): evaporation never exceeds
//! the rain nor the demand, tends to the demand where the air is wet
//! (`φ → 0`) and to the rain where it is dry (`φ → ∞`).

use super::*;

/// Definition: a precipitation of 1000 mm.
const RAIN: f64 = 1000.0;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-9;

/// The evaporation ratio `E/P` of an aridity index `φ`, from the runoff.
fn ratio(phi: f64) -> f64 {
    1.0 - runoff_mm(RAIN, phi * RAIN) / RAIN
}

#[test]
fn evaporation_stays_under_the_rain_and_the_demand() {
    for phi in [1e-6, 0.01, 0.1, 0.5, 1.0, 2.0, 5.0, 30.0, 1e3, 1e9] {
        let e = ratio(phi);
        assert!((0.0..=1.0).contains(&e), "E/P {e} at {phi}");
        assert!(e <= phi * (1.0 + TIGHT), "E/P {e} above φ {phi}");
    }
}

#[test]
fn wet_air_evaporates_its_demand() {
    // E/P → φ as φ → 0.
    for phi in [1e-3, 1e-4, 1e-5] {
        assert!((ratio(phi) / phi - 1.0).abs() < 1e-2, "{phi}");
    }
}

#[test]
fn dry_air_evaporates_all_the_rain() {
    // E/P → 1 as φ → ∞, and without cancellation at huge φ.
    for phi in [1e2, 1e4, 1e8, 1e30] {
        let q = runoff_mm(RAIN, phi * RAIN);
        assert!(q >= 0.0 && q / RAIN < 1e-2, "{phi}: {q}");
    }
}

#[test]
fn fu_matches_its_formula() {
    // Moussa & Lhomme 2016, Table 1: E/P = 1 + φ - (1 + φ^ω)^(1/ω).
    for phi in [0.3_f64, 1.0, 3.0] {
        let expected = 1.0 + phi - (1.0 + phi.powf(FU_OMEGA)).powf(1.0 / FU_OMEGA);
        assert!((ratio(phi) - expected).abs() < TIGHT, "{phi}");
    }
}

#[test]
fn no_rain_no_runoff_no_demand_all_runoff() {
    assert_eq!(runoff_mm(0.0, 500.0), 0.0);
    assert_eq!(runoff_mm(RAIN, 0.0), RAIN);
}
