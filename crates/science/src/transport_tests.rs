//! Tests of the gas transport properties against reference tables:
//! Lemmon & Jacobsen (2004) for nitrogen and air, Fenghour et al. (1998)
//! for carbon dioxide, Svehla (1962) for the Chapman-Enskog values the
//! law reproduces; and the definitions of the dry air and Blanc's law.

use super::*;
use crate::constants::MOLAR_GAS_CONSTANT;
use crate::radiation::gases::PartialPressures;
use crate::units::{Bar, Kelvin, Pascal};

/// Definition: the temperature of the reference tables, 300 K.
const ROOM: Kelvin = Kelvin(300.0);

/// Definition: a cold temperature of Svehla's (1962) Table III, 200 K.
const COLD: Kelvin = Kelvin(200.0);

/// Source: Lemmon & Jacobsen (2004), Int. J. Thermophys. 25, 21, § 5:
/// "the uncertainties of calculated values from the transport equations
/// are generally within 2 % for nitrogen and argon" (their dilute gas is
/// within 0.5 % for nitrogen, 1 % for air). The plan's tolerance for the
/// viscosities at 300 K: the law's Lennard-Jones parameters are fitted
/// (Svehla 1962), so it is not exact.
const REFERENCE_TOLERANCE: f64 = 0.02;

/// Source: Lemmon & Jacobsen (2004), Table V (journal p. 28), nitrogen
/// at 300 K and zero density: 17.8771 µPa s, in Pa s.
const NITROGEN_300K: f64 = 17.8771e-6;

/// Source: Lemmon & Jacobsen (2004), Table V (journal p. 28), air at
/// 300 K and zero density: 18.5230 µPa s, in Pa s.
const AIR_300K: f64 = 18.5230e-6;

/// Source: the composition of Lemmon et al.'s (2000, J. Phys. Chem. Ref.
/// Data 29, 331) standard dry air, whose equation of state Lemmon &
/// Jacobsen (2004) use for air: mole fractions 0.7812 N₂, 0.2096 O₂,
/// 0.0092 Ar (as the plan gives them; the 2000 paper was not read).
const LEMMON_AIR: [f64; 3] = [0.7812, 0.2096, 0.0092];

/// Source: Fenghour, Wakeham & Vesovic (1998), J. Phys. Chem. Ref. Data
/// 27, 31, Appendix IV (journal p. 44), "Values ... for checking computer
/// code": carbon dioxide at 300 K and 0.1 MPa (1.773 kg m⁻³), 15.02
/// µPa s, in Pa s. The paper tabulates no zero-density value; at 0.1 MPa
/// the gas is dilute (their dilute-gas uncertainty is 0.3 %, abstract).
const CARBON_DIOXIDE_300K: f64 = 15.02e-6;

/// Source: Svehla (1962), NASA TR R-132, Table III, η × 10⁶ in poise
/// (×1e-7 to Pa s): N₂ (printed p. 90, PDF p. 92) 131.3 at 200 K and
/// 177.7 at 300 K; CO₂ (printed p. 58, PDF p. 60) 102.8 at 200 K and
/// 152.0 at 300 K. Computed by Svehla with the tabulated collision
/// integrals and the σ, ε/k of his Table I(a).
const SVEHLA_TABLE_III: [(Gas, Kelvin, f64); 4] = [
    (Gas::N2, COLD, 13.13e-6),
    (Gas::N2, ROOM, 17.77e-6),
    (Gas::Co2, COLD, 10.28e-6),
    (Gas::Co2, ROOM, 15.20e-6),
];

/// Source: Poling, Prausnitz & O'Connell (2001), § 9-4, Eq. 9-4.3:
/// Neufeld et al.'s fit of the collision integral deviates by 0.064 % on
/// average from the tabulated values Svehla used; the plan's tolerance
/// against his Table III, 1 %, leaves room for his molar masses (N₂ 28.02
/// against 28.014 g/mol) and his rounding.
const TABLE_TOLERANCE: f64 = 0.01;

/// Source: Hellmann (2019), Fluid Phase Equilib. 485, 251, Table 4
/// (preprint p. 11), `10⁴ × ρ_m D` in mol m⁻¹ s⁻¹ of H₂O in CO₂ in the
/// dilute gas limit, column `x1 → 0` (vapour dilute in CO₂), rows 250 K,
/// 273.15 K and 298.15 K: 5.472, 6.066, 6.712. Burgess (2024) fits these
/// values (his ref. 27).
const HELLMANN_H2O_CO2: [(Kelvin, f64); 3] = [
    (Kelvin(250.0), 5.472e-4),
    (Kelvin(273.15), 6.066e-4),
    (Kelvin(298.15), 6.712e-4),
];

/// Source: Burgess (2024), NIST TN 2279, Table 1a, row H₂O in N₂: D_ref
/// = 0.254 cm² s⁻¹ at T_ref = 298 K and 101.325 kPa, in m² s⁻¹ (the only
/// value of the pair the note prints; from Hellmann 2019, J. Chem. Eng.
/// Data 64, 5959, his ref. 25).
const BURGESS_H2O_N2_298K: (Kelvin, f64) = (Kelvin(298.0), 0.254e-4);

/// Source: Burgess (2024), NIST TN 2279, Table 1a, column U of the rows
/// H₂O in N₂ and H₂O in CO₂: an expanded uncertainty of "2-3%", taken at
/// its top (Hellmann's own Table 4 footnote: 2 % from 300 to 700 K, 3 %
/// otherwise).
const DIFFUSIVITY_TOLERANCE: f64 = 0.03;

/// Definition: the tolerance of an identity of floating-point sums.
const TIGHT: f64 = 1e-12;

/// Definition: 0.01 bar of water vapour, added to an air.
const VAPOUR: Bar = Bar(0.01);

fn within(value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value / expected - 1.0).abs() < tolerance,
        "{value:e} against {expected:e}"
    );
}

/// An air of one bar of `gas` alone.
fn pure(gas: Gas) -> PartialPressures {
    let mut air = PartialPressures::default();
    *match gas {
        Gas::N2 => &mut air.n2,
        Gas::Co2 => &mut air.co2,
        Gas::Ch4 => &mut air.ch4,
        Gas::Nh3 => &mut air.nh3,
        Gas::So2 => &mut air.so2,
        Gas::O2 => &mut air.o2,
        Gas::Ar => &mut air.ar,
        Gas::H2o => &mut air.h2o,
    } = 1.0;
    air
}

fn earth_air() -> PartialPressures {
    PartialPressures {
        n2: LEMMON_AIR[0],
        o2: LEMMON_AIR[1],
        ar: LEMMON_AIR[2],
        ..PartialPressures::default()
    }
}

#[test]
fn nitrogen_viscosity_matches_lemmon_jacobsen() {
    within(viscosity(Gas::N2, ROOM), NITROGEN_300K, REFERENCE_TOLERANCE);
}

#[test]
fn carbon_dioxide_viscosity_matches_fenghour() {
    within(
        viscosity(Gas::Co2, ROOM),
        CARBON_DIOXIDE_300K,
        REFERENCE_TOLERANCE,
    );
}

#[test]
fn svehla_table_iii_is_reproduced() {
    for (gas, t, expected) in SVEHLA_TABLE_III {
        within(viscosity(gas, t), expected, TABLE_TOLERANCE);
    }
}

#[test]
fn air_viscosity_matches_lemmon_jacobsen() {
    let air = air_viscosity(&earth_air(), ROOM).unwrap();
    within(air, AIR_300K, REFERENCE_TOLERANCE);
}

#[test]
fn water_vapour_is_left_out_of_the_air() {
    let dry = earth_air();
    let wet = PartialPressures {
        h2o: VAPOUR.0,
        ..dry
    };
    let p = Pascal::from(Bar(dry.total()));
    assert_eq!(air_viscosity(&wet, ROOM), air_viscosity(&dry, ROOM));
    assert_eq!(
        vapour_diffusivity(&wet, ROOM, p),
        vapour_diffusivity(&dry, ROOM, p)
    );
}

#[test]
fn diffusivity_scales_as_inverse_pressure() {
    let p = Pascal::from(Bar(earth_air().total()));
    let one = vapour_diffusivity(&earth_air(), ROOM, p).unwrap();
    let two = vapour_diffusivity(&earth_air(), ROOM, p * 2.0).unwrap();
    within(one / two, 2.0, TIGHT);
}

#[test]
fn blanc_of_one_gas_is_that_gas() {
    let p = Pascal::from(Bar(earth_air().total()));
    for gas in DRY {
        within(
            vapour_diffusivity(&pure(gas), ROOM, p).unwrap(),
            binary_diffusivity(gas, ROOM, p),
            TIGHT,
        );
    }
    // O₂ and Ar take N₂'s diffusivity: Blanc's mean of equal values is
    // that value.
    within(
        vapour_diffusivity(&earth_air(), ROOM, p).unwrap(),
        binary_diffusivity(Gas::N2, ROOM, p),
        TIGHT,
    );
}

#[test]
fn air_of_nothing_has_no_properties() {
    let p = Pascal::from(Bar(1.0));
    let steam = PartialPressures {
        h2o: VAPOUR.0,
        ..PartialPressures::default()
    };
    for air in [PartialPressures::default(), steam] {
        assert_eq!(air_viscosity(&air, ROOM), None);
        assert_eq!(vapour_diffusivity(&air, ROOM, p), None);
    }
}

#[test]
fn vapour_diffusivity_matches_its_sources() {
    let p = STANDARD_ATMOSPHERE;
    // Hellmann tabulates ρ_m D; an ideal dilute gas has ρ_m = p / (R T).
    for (t, rho_d) in HELLMANN_H2O_CO2 {
        let expected = rho_d * MOLAR_GAS_CONSTANT * t.0 / p.0;
        within(
            vapour_diffusivity(&pure(Gas::Co2), t, p).unwrap(),
            expected,
            DIFFUSIVITY_TOLERANCE,
        );
    }
    let (t, expected) = BURGESS_H2O_N2_298K;
    within(
        vapour_diffusivity(&pure(Gas::N2), t, p).unwrap(),
        expected,
        DIFFUSIVITY_TOLERANCE,
    );
}

/// Definition: a unit gravity, m/s², so that a weight in Pa is a column
/// in kg/m².
const UNIT_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(1.0);

#[test]
fn a_ground_under_less_than_one_collision_lies_above_the_exobase() {
    // Gronoff et al. (2020, § 2.1.1.1): the exobase lies under a column of
    // 1 / Q molecules. Q = π (3.798 Å)² for N₂ (Svehla 1962, Table I), so
    // 2.207e18 molecules per square metre.
    let column = |molecules: f64| Weights {
        n2: molecules / AVOGADRO * N2_MOLAR_MASS / PASCALS_PER_BAR,
        ..Weights::default()
    };
    assert!(collisionless(&column(2.2e18), UNIT_GRAVITY));
    assert!(!collisionless(&column(2.21e18), UNIT_GRAVITY));
    // Twice the gravity holds the same weight with half the molecules.
    let twice = MetrePerSecondSquared(2.0);
    assert!(collisionless(&column(4.4e18), twice));
    assert!(!collisionless(&column(4.42e18), twice));
    assert!(collisionless(&Weights::default(), UNIT_GRAVITY));
}
