use super::*;
use crate::water::melting_temperature;

/// Definition: an ammonia mass fraction for the tests.
fn nh3(x: f64) -> Fraction {
    Fraction::new(x).expect("a fraction")
}

/// Definition: the base of a shell over pure water at no pressure, the
/// liquidus's constant term (legacy's `MELT_K`).
fn melt() -> Kelvin {
    liquidus(nh3(0.0))
}

/// Source: Europa's surface gravity, 1.31 m/s² (NASA NSSDCA Jovian
/// satellite fact sheet), as legacy's test took it.
const EUROPA_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(1.31);

/// Source: Ganymede's surface gravity, about 1.43 m/s² (NASA NSSDCA
/// Jovian satellite fact sheet), as legacy's test took it.
const GANYMEDE_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(1.43);

/// Source: Europa's mean surface temperature, about 100 K, as legacy's
/// test took it.
const EUROPA_SURFACE: Kelvin = Kelvin(100.0);

/// Definition: midpoints in μ at which the tidal pattern's mean is taken.
const MIDPOINTS: u32 = 10_000;

/// Calibration: the grain size of legacy's shell ice, 30 mm (Barr &
/// McKinnon 2007's 30 to 80 mm); `system` holds the generator's own.
const GRAIN: Metre = Metre(0.03);

/// The H₂O–NH₃ liquidus at low pressure runs from pure water's 273 K
/// down to the eutectic, 176.2 K at 32.6 % of ammonia
/// (Leliwa-Kopystyński et al. 2002).
#[test]
fn liquidus_runs_from_pure_water_to_the_eutectic() {
    assert_eq!(liquidus(nh3(0.0)), Kelvin(273.0));
    let eutectic = liquidus(NH3_EUTECTIC).0;
    assert!((eutectic - 176.0).abs() <= 3.0, "{eutectic}");
    let tenth = liquidus(nh3(0.10)).0;
    assert!((250.0..265.0).contains(&tenth), "{tenth}");
    let mut last = liquidus(nh3(0.0)).0;
    for i in 1..=326 {
        let t = liquidus(nh3(f64::from(i) / 1000.0)).0;
        assert!(t < last, "{i}: {t} after {last}");
        last = t;
    }
    // Richer than the eutectic, the liquid freezes no colder.
    assert_eq!(liquidus(nh3(0.5)), liquidus(NH3_EUTECTIC));
}

/// Source: liquidus points of the H₂O–NH₃ system measured by calorimetry
/// at 1 bar, ammonia mass fraction and temperature in K (Chua et al. 2023,
/// ACS Earth Space Chem. 7, 1971, doi:10.1021/acsearthspacechem.3c00091,
/// table 1). Their mass fractions are read off Croft, Lunine & Kargel
/// 1988's liquidus, so the check is not independent of that curve.
const CHUA_LIQUIDUS: [(f64, f64); 7] = [
    (0.052, 267.7),
    (0.082, 262.8),
    (0.084, 262.5),
    (0.100, 259.6),
    (0.143, 250.7),
    (0.2007, 235.2),
    (0.269, 207.4),
];

/// The liquidus stays within 1 K of Chua et al. 2023's measured points.
#[test]
fn the_liquidus_matches_chua_s_points() {
    for (x, measured) in CHUA_LIQUIDUS {
        let t = liquidus(nh3(x)).0;
        assert!((t - measured).abs() <= 1.0, "{x}: {t} against {measured}");
    }
}

/// The eutectic lies at 32.6 % of ammonia and 176.2 K (Leliwa-Kopystyński
/// et al. 2002, as Tjoa et al. 2020 print it): the liquidus is within
/// 0.5 K of it there.
#[test]
fn the_liquidus_reaches_the_eutectic_at_its_fraction() {
    assert_eq!(NH3_EUTECTIC.get(), 0.326);
    let t = liquidus(NH3_EUTECTIC).0;
    assert!((t - 176.2).abs() <= 0.5, "{t}");
}

/// A Ganymede's base under some 200 MPa at the eutectic would be about
/// 157 K, the melting point lowered by the eutectic's 97 K, but no
/// liquid is left under the eutectic.
#[test]
fn the_base_is_never_colder_than_the_eutectic() {
    let eutectic = liquidus(NH3_EUTECTIC);
    assert_eq!(base_temperature(Pascal(200e6), NH3_EUTECTIC), eutectic);
    for mpa in [0.0, 50.0, 100.0, 200.0, 300.0, 1000.0] {
        for x in [0.0, 0.05, 0.1, 0.2, 0.3, 0.33] {
            let base = base_temperature(Pascal(mpa * 1e6), nh3(x));
            assert!(base >= eutectic, "{mpa} MPa, {x}: {base:?}");
        }
    }
}

/// Above the eutectic, ammonia lowers the base under pressure as much as
/// at no pressure: the two lowerings add. Deeper than the ice III–ice
/// V–liquid triple point the ocean has ended, and the base is held there.
#[test]
fn ammonia_lowers_the_base_as_at_no_pressure() {
    for mpa in [0.0, 50.0, 100.0, 200.0, 300.0] {
        let p = Pascal(mpa * 1e6);
        for x in [0.0, 0.02, 0.05, 0.1] {
            let expected = melting_temperature(p).0 - (melt().0 - liquidus(nh3(x)).0);
            let base = base_temperature(p, nh3(x)).0;
            assert!((base - expected).abs() < 1e-12, "{mpa} MPa, {x}: {base}");
        }
    }
    assert_eq!(
        base_temperature(Pascal(1e9), nh3(0.0)),
        melting_temperature(crate::water::III_V_LIQUID_PRESSURE)
    );
}

/// A shell in a sphere is thinner than in a plane, as its base is smaller
/// than its surface; both agree for a thin one.
#[test]
fn a_spherical_shell_is_thinner_than_a_flat_one() {
    let plane = |surface: f64, flux: f64| ICE_CONDUCTIVITY_W_M * (melt().0 / surface).ln() / flux;
    let flat = plane(86.0, 0.0188);
    let round = conductive_shell(
        Metre(250e3),
        melt(),
        Kelvin(86.0),
        WattPerSquareMetre(0.0188),
    )
    .0;
    assert!((flat / 1e3 - 40.0).abs() < 1.5, "{flat}");
    assert!((round / 1e3 - 34.0).abs() < 1.5, "{round}");
    assert!(round < flat);
    let europa = conductive_shell(
        Metre(1561e3),
        melt(),
        Kelvin(100.0),
        WattPerSquareMetre(0.045),
    )
    .0;
    let flat = plane(100.0, 0.045);
    assert!((europa / flat - 1.0).abs() < 0.02, "{europa} {flat}");
    // No heat: the shell fills the sphere; no drop: no shell.
    let none = conductive_shell(Metre(250e3), melt(), Kelvin(86.0), WattPerSquareMetre(0.0));
    assert_eq!(none, Metre(250e3));
    let warm = conductive_shell(
        Metre(250e3),
        Kelvin(200.0),
        Kelvin(250.0),
        WattPerSquareMetre(0.01),
    );
    assert_eq!(warm, Metre(0.0));
}

/// Checks the law alone: 100 K at the surface and 45 mW/m², the test's
/// own flux (near the model's tide and rock heat), not a measured one.
/// Juno gives 29 +/- 10 km for 15 to 35 mW/m² (Levin et al. 2025).
#[test]
fn a_europa_conductive_shell_is_ten_to_twenty_kilometres() {
    let d = conductive_shell(
        Metre(1561e3),
        melt(),
        Kelvin(100.0),
        WattPerSquareMetre(0.045),
    )
    .0 / 1e3;
    assert!((10.0..20.0).contains(&d), "{d}");
    assert!((d - 15.0).abs() < 1.0, "{d}");
}

/// Europa's gravity, its surface and a base at the melting point: the
/// onset lies some 330 km down with 30 mm grains.
#[test]
fn a_five_kilometre_shell_does_not_convect() {
    let g = EUROPA_GRAVITY;
    let s = EUROPA_SURFACE;
    assert!(!convects(Metre(5e3), melt(), s, g, GRAIN));
    assert!(!convects(Metre(100e3), melt(), s, g, GRAIN));
    assert!(convects(Metre(400e3), melt(), s, g, GRAIN));
    // No shell, or no temperature drop across it, never convects.
    assert!(!convects(Metre(0.0), melt(), s, g, GRAIN));
    assert!(!convects(Metre(400e3), s, s, g, GRAIN));
}

/// The convective flux of a Ganymede's shell at the melting point is a
/// few mW/m², and falls as the base gets colder (stiffer ice).
#[test]
fn colder_ice_carries_less_heat() {
    let warm = convective_flux(melt(), GANYMEDE_GRAVITY, GRAIN).0;
    assert!((1e-3..5e-3).contains(&warm), "{warm}");
    assert!(convective_flux(Kelvin(250.0), GANYMEDE_GRAVITY, GRAIN).0 < warm);
    let eta = viscosity(melt(), GRAIN).0;
    assert!((1e17..1e18).contains(&eta), "{eta:e}");
    // The viscosity goes as the grain size squared.
    let fine = viscosity(melt(), Metre(1e-3)).0;
    assert!((eta / fine / 900.0 - 1.0).abs() < 1e-12, "{fine:e}");
}

/// The tides heat a thin shell over an ocean most at the poles (Beuthe
/// 2013): the pattern averages to 1 over the surface, peaks at the poles,
/// is least at the equator.
#[test]
fn the_tides_peak_at_the_poles() {
    let n = MIDPOINTS;
    let mean = (0..n)
        .map(|i| tidal_pattern((f64::from(i) + 0.5) / f64::from(n)))
        .sum::<f64>()
        / f64::from(n);
    assert!((mean - 1.0).abs() < 1e-6, "{mean}");
    assert!((tidal_pattern(1.0) - 1.92).abs() < 0.01);
    assert!((tidal_pattern(0.0) - 0.72).abs() < 0.01);
}

/// The shell's ice is ice Ih at its triple point, about 917 kg/m³
/// (legacy's value).
#[test]
fn shell_ice_is_ice_ih_at_its_triple_point() {
    let rho = ice_density().0;
    assert!((rho / 917.0 - 1.0).abs() < 1e-3, "{rho}");
}
