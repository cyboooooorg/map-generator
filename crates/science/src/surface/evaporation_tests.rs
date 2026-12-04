//! Tests of the potential evaporation against the engine's own law, `L E
//! = η A` (study 44 § 1), and its edge at the boiling point.

use super::*;
use crate::balance::EARTH_DRY_AIR;
use crate::constants::DAY;
use crate::water::boiling_temperature;

/// Definition: one standard atmosphere, Pa (CGPM 1954).
const ONE_ATM: Pascal = Pascal(101_325.0);

/// Definition: the temperature of study 44's checks of `η`, K.
const T_288: Kelvin = Kelvin(288.0);

/// Source: study 44 § 1's `η` at 288 K and 1 atm, 0.623 (derived, against
/// Siler, Roe, Armour & Feldl 2018's "η ≈ 0.63 at 288 K").
const ETA_288: f64 = 0.623;

/// Definition: the rounding of [`ETA_288`], half its last digit.
const ETA_ROUNDING: f64 = 0.0005;

/// Source: IAPWS (Wagner & Pruss 2002), the latent heat of vaporisation
/// of water at 15 °C, 2465.4 kJ/kg (rounded), J/kg.
const LATENT_288: f64 = 2.4654e6;

/// Definition: the share by which the engine's `L` (from the slope of
/// its saturation curve, the latent heat of the Clausius–Clapeyron form)
/// may stand from the tabulated value: 2 %.
const LATENT_SPREAD: f64 = 0.02;

/// Definition: an available energy for the checks, W m⁻².
const AVAILABLE: WattPerSquareMetre = WattPerSquareMetre(100.0);

/// Definition: the tolerance of an identity, relative.
const TIGHT: f64 = 1e-12;

/// Definition: a step around the boiling point, K.
const AROUND: f64 = 1e-6;

/// Definition: a pressure under water's triple point (611.657 Pa), Pa.
const THIN: Pascal = Pascal(600.0);

/// Definition: a surface warmer than the frost point at [`THIN`], K.
const WARM: Kelvin = Kelvin(300.0);

#[test]
fn potential_is_eta_a_over_l() {
    let day = DAY.0;
    let mm = potential_mm(T_288, ONE_ATM, &EARTH_DRY_AIR, AVAILABLE, day).expect("a PET");
    // By hand: 0.623 × 100 W m⁻² / 2.4654e6 J/kg × 86 400 s = 2.183 mm.
    let hand = ETA_288 * AVAILABLE.0 / LATENT_288 * day;
    let spread = (ETA_ROUNDING / ETA_288) + LATENT_SPREAD;
    assert!((mm / hand - 1.0).abs() <= spread, "{mm} mm against {hand}");
    let eta = evaporation_efficiency(T_288, ONE_ATM, &EARTH_DRY_AIR).expect("an η");
    let exact = eta * AVAILABLE.0 / latent_heat(T_288) * day;
    assert!((mm / exact - 1.0).abs() <= TIGHT);
    assert_eq!(
        potential_mm(T_288, ONE_ATM, &EARTH_DRY_AIR, WattPerSquareMetre(0.0), day),
        Some(0.0)
    );
}

#[test]
fn potential_holds_eta_at_the_boiling_edge() {
    let boiling = boiling_temperature(ONE_ATM).expect("a boiling point").0;
    let at =
        |t: f64| potential_mm(Kelvin(t), ONE_ATM, &EARTH_DRY_AIR, AVAILABLE, DAY.0).expect("a PET");
    let (below, above) = (at(boiling - AROUND), at(boiling + AROUND));
    assert!(
        (above / below - 1.0).abs() <= AROUND,
        "{below} then {above}"
    );
    let edge = evaporation_efficiency_at_boiling(ONE_ATM, &EARTH_DRY_AIR).expect("an edge");
    let hot = Kelvin(boiling + 1.0);
    let expected = edge * AVAILABLE.0 / latent_heat(hot) * DAY.0;
    assert!((at(hot.0) / expected - 1.0).abs() <= TIGHT);
    assert_eq!(
        potential_mm(WARM, THIN, &EARTH_DRY_AIR, AVAILABLE, DAY.0),
        None
    );
}
