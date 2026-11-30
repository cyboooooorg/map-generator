use super::*;
use crate::constants::STANDARD_GRAVITY;
use crate::radiation::gases::Weights;

/// Source: the precision of an exact interpolation, the γ table's points
/// and the 1 bar check (`docs/science/surface-temperature.md`, "What the map does").
const EXACT: f64 = 1e-12;

/// Source: the γ table's points (`docs/science/surface-temperature.md`,
/// "What the map does", after Forget et al. 2013), and the derived check at
/// 1 bar, as `(bar, γ)`.
const SHARES: [(f64, f64); 7] = [
    (0.0, 0.0),
    (0.001, 0.0),
    (0.01, 0.0),
    (0.5, 0.30),
    (1.0, 0.40),
    (2.0, 0.50),
    (90.0, 0.50),
];

/// Source: study 37's reference Earth's dry air by weight, bar: 0.746 of
/// N₂, 0.228 of O₂ and 0.01294 of argon, with the `Modern` methane law's
/// 3.6782e-7 bar (`docs/science/surface-temperature.md`, "What the map does"; the same air as `STUDY_37_AIR` in the gases' tests).
const STUDY_37_AIR: Weights = Weights {
    n2: 0.746,
    co2: 0.0,
    h2o: 0.0,
    ch4: 3.6782e-7,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.228,
    ar: 0.012_94,
};

/// Source: Earth's global-mean surface temperature, K, at which the page
/// reads the reference air's heat capacity
/// (`docs/science/surface-temperature.md`, "What the map does").
const EARTH_MEAN: Kelvin = Kelvin(288.0);

/// Source: the reference Earth air's heat capacity at 288 K, 1004.4 J
/// kg⁻¹ K⁻¹ (`docs/science/surface-temperature.md`, "What the map does",
/// derived), to its last digit.
const EARTH_CP: (f64, f64) = (1004.4, 0.1);

/// Source: the reference Earth's `g / c_p`, 9.76 K/km, and its `Γ_s` at
/// 1 bar and 288 K, 3.91 K/km (`docs/science/surface-temperature.md`,
/// "What the map does", derived), to their last digit, as `(dry, Γ_s, ±)`.
const EARTH_LAPSE: (f64, f64, f64) = (9.76, 3.91, 0.005);

/// Source: Mars's mean surface gravity, 3.73 m s⁻² (NASA Mars Fact Sheet;
/// `docs/science/gas-heat-capacity.md`).
const MARS_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(3.73);

/// Source: Mars's mean surface temperature at which Forget et al. 2013's
/// 735.9 J kg⁻¹ K⁻¹ is CO₂'s, 200 K (`docs/science/gas-heat-capacity.md`).
const MARS_MEAN: Kelvin = Kelvin(200.0);

/// Source: today's Mars's surface pressure, 0.006 bar (Forget et al.
/// 2013; `docs/science/surface-temperature.md`, "Mars, and what the
/// pressure does").
const MARS_PRESSURE: Bar = Bar(0.006);

/// Source: Mars's dry adiabat with CO₂'s heat capacity at 200 K, 5.07
/// K/km (`docs/science/gas-heat-capacity.md`, derived; Forget et al. 2013:
/// 5.05), to its last digit.
const MARS_DRY: (f64, f64) = (5.07, 0.005);

/// Source: the coast weights at 50, 680 and 1360 km, 0.07, 0.63 and 0.86
/// (`docs/science/surface-temperature.md`, "What the map does",
/// derived), to their last digit, as `(km, w)`.
const WEIGHTS: [(f64, f64); 3] = [(50.0, 0.07), (680.0, 0.63), (1360.0, 0.86)];

/// Definition: the half-unit of the last digit [`WEIGHTS`] print.
const WEIGHT_DIGIT: f64 = 0.005;

/// Source: the surface pressure of the page's Earth check, 1 bar
/// (`docs/science/surface-temperature.md`, "What the map does").
const EARTH_PRESSURE: Bar = Bar(1.0);

/// Definition: metres in a kilometre.
const KILOMETRE: f64 = 1e3;

#[test]
fn lapse_share_at_its_points() {
    for (bar, expected) in SHARES {
        let share = lapse_share(Bar(bar));
        assert!((share - expected).abs() <= EXACT, "γ({bar} bar) = {share}");
    }
}

#[test]
fn earth_surface_lapse_rate() {
    let air = STUDY_37_AIR.partial_pressures();
    let cp = air.dry_heat_capacity(EARTH_MEAN);
    assert!((cp - EARTH_CP.0).abs() <= EARTH_CP.1, "c_p = {cp}");
    let (dry, surface, within) = EARTH_LAPSE;
    let adiabat = dry_adiabat(STANDARD_GRAVITY, &air, EARTH_MEAN) * KILOMETRE;
    assert!((adiabat - dry).abs() <= within, "g/c_p = {adiabat} K/km");
    let rate = surface_lapse_rate(EARTH_PRESSURE, STANDARD_GRAVITY, &air, EARTH_MEAN) * KILOMETRE;
    assert!((rate - surface).abs() <= within, "Γ_s = {rate} K/km");
}

#[test]
fn mars_dry_adiabat() {
    // Pure CO₂: its weight is its pressure, and the conversion gives it back.
    let air = Weights {
        co2: MARS_PRESSURE.0,
        ..Weights::default()
    }
    .partial_pressures();
    let adiabat = dry_adiabat(MARS_GRAVITY, &air, MARS_MEAN) * KILOMETRE;
    assert!(
        (adiabat - MARS_DRY.0).abs() <= MARS_DRY.1,
        "g/c_p = {adiabat} K/km"
    );
    assert_eq!(
        surface_lapse_rate(MARS_PRESSURE, MARS_GRAVITY, &air, MARS_MEAN),
        0.0
    );
}

#[test]
fn airless_has_no_lapse() {
    let rate = surface_lapse_rate(
        Bar(0.0),
        MARS_GRAVITY,
        &PartialPressures::default(),
        MARS_MEAN,
    );
    assert!(rate.is_finite());
    assert_eq!(rate, 0.0);
}

#[test]
fn coast_weight_at_its_distances() {
    for (km, expected) in WEIGHTS {
        let w = coast_weight(Metre(km * KILOMETRE));
        assert!((w - expected).abs() <= WEIGHT_DIGIT, "w({km} km) = {w}");
    }
    assert_eq!(coast_weight(Metre(f64::INFINITY)), 1.0);
}
