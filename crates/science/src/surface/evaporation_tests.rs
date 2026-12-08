//! Tests of the potential evaporation against the engine's own law, `L E
//! = η A` (study 44 § 1), and its edge where `e_s = p_s`.

use super::*;
use crate::balance::EARTH_DRY_AIR;
use crate::constants::DAY;
use crate::energy_balance::moisture::{evaporation_efficiency, evaporation_limit};
use crate::water::{boiling_temperature, frost_temperature};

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

/// Definition: a step around the edge temperature, K.
const AROUND: f64 = 1e-6;

/// Definition: a pressure under water's triple point (611.657 Pa), Pa.
const THIN: Pascal = Pascal(600.0);

/// Definition: the coldest and warmest temperatures of the check that
/// the PET does not fall as the cell warms, K: 0 °C and 150 °C at 1 atm,
/// across the triple point and the boiling point.
const WARMING: (f64, f64) = (273.15, 423.15);

/// Definition: the step of that check, K.
const WARMING_STEP: f64 = 0.5;

/// Definition: a temperature under the frost point of [`THIN`] (272.9 K),
/// where the bulk limit is below `η A / L`, K.
const CAPPED: Kelvin = Kelvin(250.0);

/// The edge values at `pressure` of Earth's dry air.
fn edge(pressure: Pascal) -> Edge {
    Edge::at(pressure, &EARTH_DRY_AIR).expect("an edge")
}

#[test]
fn potential_is_eta_a_over_l() {
    let day = DAY.0;
    let mm = potential_mm(
        T_288,
        ONE_ATM,
        &EARTH_DRY_AIR,
        AVAILABLE,
        day,
        edge(ONE_ATM),
    );
    // By hand: 0.623 × 100 W m⁻² / 2.4654e6 J/kg × 86 400 s = 2.183 mm.
    let hand = ETA_288 * AVAILABLE.0 / LATENT_288 * day;
    let spread = (ETA_ROUNDING / ETA_288) + LATENT_SPREAD;
    assert!((mm / hand - 1.0).abs() <= spread, "{mm} mm against {hand}");
    let eta = evaporation_efficiency(T_288, ONE_ATM, &EARTH_DRY_AIR).expect("an η");
    let exact = eta * AVAILABLE.0 / latent_heat(T_288) * day;
    assert!((mm / exact - 1.0).abs() <= TIGHT);
    assert_eq!(
        potential_mm(
            T_288,
            ONE_ATM,
            &EARTH_DRY_AIR,
            WattPerSquareMetre(0.0),
            day,
            edge(ONE_ATM)
        ),
        0.0
    );
}

/// Past the edge `e_s = p_s`, the PET holds `η` and the bulk limit at
/// their edge values and is continuous across it: at the boiling point
/// at 1 atm, at the frost point under the triple-point pressure (a thin
/// air over a frozen sea, where the limit binds); under the edge the
/// limit caps the PET where it is below `η A / L`.
#[test]
fn potential_holds_eta_past_the_edge() {
    let boiling = boiling_temperature(ONE_ATM).expect("a boiling point");
    let frost = frost_temperature(THIN).expect("a frost point");
    for (pressure, t_e) in [(ONE_ATM, boiling.0), (THIN, frost.0)] {
        let edge = edge(pressure);
        let at = |t: f64| potential_mm(Kelvin(t), pressure, &EARTH_DRY_AIR, AVAILABLE, DAY.0, edge);
        let (below, above) = (at(t_e - AROUND), at(t_e + AROUND));
        assert!(
            (above / below - 1.0).abs() <= AROUND,
            "{below} then {above} at {} Pa",
            pressure.0
        );
        let hot = Kelvin(t_e + 1.0);
        let expected = (edge.efficiency * AVAILABLE.0 / latent_heat(hot)).min(edge.limit.0) * DAY.0;
        assert!((at(hot.0) / expected - 1.0).abs() <= TIGHT);
    }
    // Under the edge, where the bulk limit is below `η A / L` (a thin air
    // under its frost point), the PET is the limit, as the water cycle's
    // `E` is.
    let limit = evaporation_limit(CAPPED, THIN, &EARTH_DRY_AIR)
        .expect("a limit")
        .0;
    let eta = evaporation_efficiency(CAPPED, THIN, &EARTH_DRY_AIR).expect("an η");
    assert!(
        limit < eta * AVAILABLE.0 / latent_heat(CAPPED),
        "the limit binds"
    );
    let mm = potential_mm(CAPPED, THIN, &EARTH_DRY_AIR, AVAILABLE, DAY.0, edge(THIN));
    assert!((mm / (limit * DAY.0) - 1.0).abs() <= TIGHT, "{mm} mm");
}

/// The PET does not fall as the cell warms at a fixed `A` (the fault of
/// Thornthwaite's hot branch, `docs/science/surface-layers.md`, "Why
/// not Thornthwaite"):
/// `η` grows with `T`, then holds; `L` falls.
#[test]
fn potential_does_not_fall_with_warmth() {
    let edge = edge(ONE_ATM);
    let mut previous = 0.0;
    let mut t = WARMING.0;
    while t <= WARMING.1 {
        let mm = potential_mm(Kelvin(t), ONE_ATM, &EARTH_DRY_AIR, AVAILABLE, DAY.0, edge);
        assert!(mm >= previous, "{mm} mm at {t} K after {previous}");
        previous = mm;
        t += WARMING_STEP;
    }
}
