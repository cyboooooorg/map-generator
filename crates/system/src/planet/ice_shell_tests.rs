//! Tier 1: the ice shell and the ocean of a frozen water layer, ported
//! from `legacy-final:crates/mapgen/src/planet/ice_shell.rs` (its tests).
//! Legacy built its moons by hand, a rock core under a water layer of
//! uniform densities; here the interior builder makes them (an iron core,
//! a rock mantle, the water on its melting curve), of the same masses and
//! water shares.

use std::f64::consts::PI;

use super::ice_shell::{
    GRAIN_SIZE_M, OCEAN_DENSITY, TidalHeating, frozen_shell, ice_shell, water_layer,
};
use super::interior::{Interior, rocky};
use super::tests::{EARTH, leaf, reference_trial, water_world_trial};
use science::eos::water;
use science::ice::{NH3_EUTECTIC, convective_flux, liquidus};
use science::units::{Fraction, Kelvin, Metre, Pascal, Watt};
use science::water::V_VI_LIQUID_TEMPERATURE;
use timeline::{Heat, IceShell, Trace};

/// Definition: the core's share of the refractory mass of the moons, a
/// test choice (legacy's hand-built moons had none apart from their rock).
const CORE: f64 = 0.2;

/// Definition: Jupiter's distance, 5.2 au, for the Galilean moons.
const JUPITER_AU: f64 = 5.2;

/// Definition: Saturn's distance, 9.5 au, for Titan and Enceladus.
const SATURN_AU: f64 = 9.5;

/// Source: Ganymede, 0.0248 M_E, 45 % water (legacy `ganymede()`:
/// 0.01364 M_E of rock under 0.01116 M_E of water).
const GANYMEDE: (f64, f64) = (0.0248, 0.45);

/// Source: Europa, 0.008 M_E, 8 % water (legacy: 0.00736 M_E of rock
/// under 0.00064 M_E of water, a 120 km layer).
const EUROPA: (f64, f64) = (0.008, 0.08);

/// Source: Titan, 0.0211 M_E, 16.1 % water (legacy: 0.0177 M_E of rock
/// under 0.0034 M_E of water, a 230 km layer).
const TITAN: (f64, f64) = (0.0211, 0.0034 / 0.0211);

/// Source: Enceladus, 1.7e-5 M_E, 49.4 % water (legacy: 8.6e-6 M_E of
/// rock under 8.4e-6 M_E of water).
const ENCELADUS: (f64, f64) = (1.7e-5, 8.4e-6 / 1.7e-5);

/// Definition: no ammonia.
const NONE: Fraction = Fraction::new(0.0).unwrap();

/// Definition: ice of 1 mm grains, about 10¹⁴ Pa s at its melting point.
const FINE: Metre = Metre(1e-3);

/// A moon of `(mass, water share)` at `au`, built by the interior
/// builder.
fn moon(trace: &mut Trace, (mass, water): (f64, f64), au: f64) -> Interior {
    let (t, d) = water_world_trial(trace, mass, CORE, water, au);
    rocky(&t.mass, &d, &t, trace).unwrap()
}

/// Internal heat of `total` watts, `tidal_share` of it tidal.
fn heat(trace: &mut Trace, total: f64, tidal_share: f64) -> Heat {
    Heat {
        radiogenic: leaf(trace, "test.radiogenic", Watt(total * (1.0 - tidal_share))),
        tidal: leaf(trace, "test.tidal", Watt(total * tidal_share)),
        secular: leaf(trace, "test.secular", Watt(0.0)),
    }
}

/// The surface area of `interior`, m².
fn area(interior: &Interior) -> f64 {
    let r = water_layer(interior, NONE).unwrap().radius;
    4.0 * PI * r * r
}

/// The thickness of `interior`'s water layer, m.
fn layer_m(interior: &Interior) -> f64 {
    let layer = water_layer(interior, NONE).unwrap();
    layer.radius - layer.inner
}

fn nh3(x: f64) -> Fraction {
    Fraction::new(x).unwrap()
}

/// Every length of `shell` is finite and not negative.
fn sane(shell: &IceShell) -> bool {
    [
        shell.thickness,
        shell.polar_thickness,
        shell.lid,
        shell.ocean,
    ]
    .iter()
    .all(|m| m.0.is_finite() && m.0 >= 0.0)
        && shell.base_temperature.0.is_finite()
}

#[test]
fn high_pressure_ice_floors_a_deep_ocean() {
    // A Ganymede: some 900 km of water. Under a 100 km shell 350.1 MPa
    // lies some 250 km down, far above the layer's floor.
    let mut trace = Trace::new();
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let layer = water_layer(&ganymede, NONE).unwrap();
    assert!(layer.radius - layer.inner > 600e3, "{layer:?}");
    let floor = layer.ocean_floor(100e3).expect("reached");
    assert!((200e3..300e3).contains(&floor), "{floor}");
    // A thicker shell, lighter than water, pushes the floor down.
    let deeper = layer.ocean_floor(200e3).unwrap();
    assert!(deeper > floor, "{deeper} {floor}");
    // A Europa's layer of some 120 km never reaches it.
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let layer = water_layer(&europa, NONE).unwrap();
    assert!(layer.radius - layer.inner < 200e3, "{layer:?}");
    assert_eq!(layer.ocean_floor(16e3), None);
}

#[test]
fn a_frozen_ocean_is_zero_not_negative() {
    // A Ganymede under 3 mW/m² keeps an ocean under a conductive shell
    // of 30 mm grains; with 1 mm grains its shell convects, carries out
    // more than that, and without ammonia its whole ocean freezes.
    let mut trace = Trace::new();
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let supply = heat(&mut trace, 3e-3 * area(&ganymede), 0.0);
    let surface = Kelvin(85.0);
    let coarse = frozen_shell(&ganymede, &supply, surface, NONE, GRAIN_SIZE_M).unwrap();
    assert!(!coarse.convecting && coarse.ocean.0 > 0.0, "{coarse:?}");
    let shell = frozen_shell(&ganymede, &supply, surface, NONE, FINE).unwrap();
    assert!(shell.convecting, "{shell:?}");
    assert_eq!(shell.ocean.0, 0.0, "{shell:?}");
    assert!(sane(&shell) && shell.thickness.0 > coarse.thickness.0);
    assert!(
        shell.lid.0 > 0.0 && shell.lid.0 < shell.thickness.0,
        "{shell:?}"
    );
    assert_eq!(shell.polar_thickness, shell.thickness);
    // With 0.3 % of ammonia in its ice, it freezes only until the
    // ammonia left in a smaller ocean makes the ice at its base too
    // stiff to carry out more than comes in.
    let wet = frozen_shell(&ganymede, &supply, surface, nh3(0.003), FINE).unwrap();
    assert!(wet.convecting, "{wet:?}");
    assert!(wet.ocean.0 > 0.0, "{wet:?}");
    let gravity = *ganymede.bulk.surface_gravity.value();
    let carried = convective_flux(wet.base_temperature, gravity, FINE).0;
    assert!((carried / 3e-3 - 1.0).abs() < 0.1, "{carried}");
}

/// Ammonia concentrated in a shrinking ocean lowers its liquidus and
/// thins the shell: a body whose shell would fill its water layer keeps
/// a thin, cold, ammonia-rich ocean.
#[test]
fn ammonia_keeps_a_thin_ocean_under_a_thick_shell() {
    // A Titan: its water layer of some 230 km over its rock, 2.2 mW/m².
    let mut trace = Trace::new();
    let titan = moon(&mut trace, TITAN, SATURN_AU);
    let supply = heat(&mut trace, 2.2e-3 * area(&titan), 0.0);
    let surface = Kelvin(93.0);
    let dry = ice_shell(&titan, &supply, surface, NONE).unwrap();
    assert_eq!(dry.ocean.0, 0.0, "{dry:?}");
    let wet = ice_shell(&titan, &supply, surface, nh3(0.005)).unwrap();
    assert!(
        wet.ocean.0 > 0.0 && wet.thickness.0 < dry.thickness.0,
        "{wet:?}"
    );
    assert!(
        wet.base_temperature.0 < 260.0 && wet.base_temperature >= liquidus(NH3_EUTECTIC),
        "{wet:?}"
    );
    assert!(!wet.convecting, "{wet:?}");
}

/// The tides thin a shell over an ocean at the poles by heating it most
/// there (Beuthe 2013; the pattern itself is tested in `science::ice`).
#[test]
fn the_tides_thin_the_shell_at_the_poles() {
    // An Enceladus heated by its tides alone: thinner at the poles,
    // thicker on average than a shell under even heating.
    let mut trace = Trace::new();
    let enceladus = moon(&mut trace, ENCELADUS, SATURN_AU);
    let surface = Kelvin(86.0);
    let even = heat(&mut trace, 12.5e9, 0.0);
    let even = ice_shell(&enceladus, &even, surface, NONE).unwrap();
    let tidal = heat(&mut trace, 12.5e9, 1.0);
    let tidal = ice_shell(&enceladus, &tidal, surface, NONE).unwrap();
    assert!(tidal.ocean.0 > 0.0, "{tidal:?}");
    assert!((even.polar_thickness.0 / even.thickness.0 - 1.0).abs() < 1e-9);
    assert!(
        tidal.polar_thickness.0 < 0.6 * tidal.thickness.0,
        "{tidal:?}"
    );
    assert!(tidal.thickness.0 > even.thickness.0, "{tidal:?} {even:?}");
    assert!(!tidal.convecting && tidal.lid == tidal.thickness);
}

/// An Enceladus keeps an unconsolidated core, its centre under some tens
/// of MPa; a Europa's centre, at several GPa, has none.
#[test]
fn only_a_small_moon_keeps_an_unconsolidated_core() {
    let mut trace = Trace::new();
    let enceladus = moon(&mut trace, ENCELADUS, SATURN_AU);
    let p = enceladus.central_pressure.value().0;
    assert!((20e6..100e6).contains(&p), "{p}");
    assert_eq!(TidalHeating::of(&enceladus), TidalHeating::CorePlumes);
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    assert!(*europa.central_pressure.value() > Pascal(2e9));
    assert_eq!(TidalHeating::of(&europa), TidalHeating::Shell);
    // Both patterns spread all of the heat: their factors average 1.
    for heating in [TidalHeating::Shell, TidalHeating::CorePlumes] {
        let (pattern, pole) = heating.pattern();
        let shares: f64 = pattern.iter().map(|(a, _)| a).sum();
        let mean: f64 = pattern.iter().map(|(a, w)| a * w).sum();
        assert!((shares - 1.0).abs() < 1e-9 && (mean - 1.0).abs() < 1e-3);
        assert!(pole > 1.5, "{heating:?}: {pole}");
    }
}

#[test]
fn more_heat_or_a_warmer_surface_thins_the_shell() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let area = area(&europa);
    let low = heat(&mut trace, 0.02 * area, 0.0);
    let high = heat(&mut trace, 0.04 * area, 0.0);
    let base = ice_shell(&europa, &low, Kelvin(100.0), NONE).unwrap();
    let hotter = ice_shell(&europa, &high, Kelvin(100.0), NONE).unwrap();
    let warmer = ice_shell(&europa, &low, Kelvin(150.0), NONE).unwrap();
    assert!(base.ocean.0 > 0.0, "{base:?}");
    assert!(hotter.thickness < base.thickness, "{hotter:?} {base:?}");
    assert!(warmer.thickness < base.thickness, "{warmer:?} {base:?}");
}

/// No heat: the shell fills the water layer, or stops on the
/// high-pressure ice, with no ocean; never infinite or NaN.
#[test]
fn no_heat_freezes_the_whole_layer() {
    let mut trace = Trace::new();
    let none = heat(&mut trace, 0.0, 0.0);
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let shell = ice_shell(&europa, &none, Kelvin(100.0), NONE).unwrap();
    assert!(sane(&shell), "{shell:?}");
    assert_eq!(shell.ocean.0, 0.0, "{shell:?}");
    assert!(
        (shell.thickness.0 / layer_m(&europa) - 1.0).abs() < 1e-12,
        "{shell:?}"
    );
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let shell = ice_shell(&ganymede, &none, Kelvin(85.0), NONE).unwrap();
    assert!(sane(&shell), "{shell:?}");
    assert_eq!(shell.ocean.0, 0.0, "{shell:?}");
    let floor = water_layer(&ganymede, NONE)
        .unwrap()
        .ocean_floor(shell.thickness.0)
        .unwrap();
    assert!((shell.thickness.0 / floor - 1.0).abs() < 1e-9, "{shell:?}");
}

/// A body without a condensed water layer (its water in the mantle) has
/// no shell.
#[test]
fn a_dry_body_has_no_shell() {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &EARTH);
    let dry = rocky(&t.mass, &d, &t, &mut trace).unwrap();
    let supply = heat(&mut trace, 1e9, 0.0);
    assert_eq!(ice_shell(&dry, &supply, Kelvin(100.0), NONE), None);
}

/// [`OCEAN_DENSITY`] is liquid water near its freezing point by the
/// repository's own law, within 0.1 %: the isotherm at its lowest
/// temperature, near no pressure.
#[test]
fn the_ocean_is_liquid_water_near_freezing() {
    let eos = water(V_VI_LIQUID_TEMPERATURE).unwrap();
    let rho = eos.density(Pascal(1e5)).unwrap().0;
    assert!((rho / OCEAN_DENSITY.0 - 1.0).abs() < 1e-3, "{rho}");
}
