//! Tier 1: the ice shell and the ocean of a frozen water layer, ported
//! from `legacy-final:crates/mapgen/src/planet/ice_shell.rs` (its tests).
//! Legacy built its moons by hand, a rock core under a water layer of
//! uniform densities; here the interior builder makes them (an iron core,
//! a rock mantle, the water on its melting curve), of the same masses and
//! water shares.

use std::f64::consts::PI;

use super::ice_shell::{
    GRAIN_SIZE_M, OCEAN_DENSITY, TidalHeating, can_vent, cut_water, frozen_shell, ice_shell,
    pressure_at, water_layer,
};
use super::interior::{Interior, rocky};
use super::tests::{EARTH, leaf, reference_trial, water_world_trial};
use science::eos::water;
use science::ice::{NH3_EUTECTIC, convective_flux, ice_density, liquidus};
use science::units::{Degree, Fraction, Kelvin, Metre, Pascal, Watt};
use science::water::{V_VI_LIQUID_PRESSURE, V_VI_LIQUID_TEMPERATURE};
use timeline::{Heat, IceShell, Layer, LayerPhase, Material, MatterState, Trace};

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

/// Definition: an Earth-mass water world, 30 % of it water, at 0.8 au:
/// its equilibrium lies on the isotherm (the test checks it), so its
/// outer water shell is liquid down to ice VI, far below the ocean's
/// floor.
const WARM_WORLD: (f64, f64) = (1.0, 0.3);

/// Definition: the warm water world's distance, 0.8 au.
const WARM_AU: f64 = 0.8;

/// Definition: no ammonia.
const NONE: Fraction = Fraction::new(0.0).unwrap();

/// Definition: ice of 1 mm grains, about 7 × 10¹⁴ Pa s at its melting point.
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

/// The overburden `ρ g h`, Pa, of `interior`'s ice at `shell`'s poles.
fn polar_overburden(interior: &Interior, shell: &IceShell) -> f64 {
    ice_density().0 * interior.bulk.surface_gravity.value().0 * shell.polar_thickness.0
}

/// The Enceladus of [`the_tides_thin_the_shell_at_the_poles`] cracks
/// through round its poles, within the 30° bound.
#[test]
fn a_tidally_thinned_thin_shell_vents() {
    let mut trace = Trace::new();
    let enceladus = moon(&mut trace, ENCELADUS, SATURN_AU);
    let tidal = heat(&mut trace, 12.5e9, 1.0);
    let shell = ice_shell(&enceladus, &tidal, Kelvin(86.0), NONE).unwrap();
    let overburden = polar_overburden(&enceladus, &shell);
    assert!(overburden < 2.6e6, "{overburden} {shell:?}");
    let cap = shell.vent_cap.expect("vents");
    assert!(0.0 < cap.0 && cap.0 <= 30.0, "{shell:?}");
}

/// No tides, no vent: a shell thin enough to crack at the poles, but not
/// thinned there, does not vent.
#[test]
fn no_tides_no_vent() {
    let mut trace = Trace::new();
    let enceladus = moon(&mut trace, ENCELADUS, SATURN_AU);
    let even = heat(&mut trace, 1e12, 0.0);
    let shell = ice_shell(&enceladus, &even, Kelvin(86.0), NONE).unwrap();
    let overburden = polar_overburden(&enceladus, &shell);
    assert!(overburden < 2.6e6, "{overburden} {shell:?}");
    assert_eq!(shell.vent_cap, None, "{shell:?}");
}

/// A shell under 45 mW/m², some 15 km thick, thinner than Europa's, does
/// not crack through.
#[test]
fn a_thick_shell_does_not_vent() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let tidal = heat(&mut trace, 0.045 * area(&europa), 1.0);
    let shell = ice_shell(&europa, &tidal, Kelvin(100.0), NONE).unwrap();
    assert_eq!(shell.vent_cap, None, "{shell:?}");
}

/// Review Focus 3: a shell that cracks at every colatitude vents over
/// the 30° bound, no more.
#[test]
fn a_shell_thin_everywhere_vents_over_thirty_degrees() {
    let mut trace = Trace::new();
    let enceladus = moon(&mut trace, ENCELADUS, SATURN_AU);
    let tidal = heat(&mut trace, 1e12, 1.0);
    let shell = ice_shell(&enceladus, &tidal, Kelvin(86.0), NONE).unwrap();
    assert_eq!(shell.vent_cap, Some(Degree(30.0)), "{shell:?}");
}

/// A convecting shell is not thinned at the poles, and a shell frozen
/// through has no ocean to vent: neither vents.
#[test]
fn a_convecting_shell_or_no_ocean_does_not_vent() {
    let mut trace = Trace::new();
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let supply = heat(&mut trace, 3e-3 * area(&ganymede), 1.0);
    let wet = frozen_shell(&ganymede, &supply, Kelvin(85.0), nh3(0.003), FINE).unwrap();
    assert!(wet.convecting && wet.ocean.0 > 0.0, "{wet:?}");
    assert_eq!(wet.vent_cap, None, "{wet:?}");
    let none = heat(&mut trace, 0.0, 0.0);
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let frozen = ice_shell(&europa, &none, Kelvin(100.0), NONE).unwrap();
    assert_eq!(frozen.ocean.0, 0.0, "{frozen:?}");
    assert_eq!(frozen.vent_cap, None, "{frozen:?}");
}

/// The guards of the vent test, one at a time (a hand-made shell: the
/// solver's own convecting or frozen-through shells are far too thick to
/// crack anyway).
#[test]
fn each_guard_stops_a_vent() {
    assert!(can_vent(false, 1e3, 1.0, true));
    assert!(!can_vent(true, 1e3, 1.0, true), "convecting");
    assert!(!can_vent(false, 0.0, 1.0, true), "no ocean");
    assert!(!can_vent(false, 1e3, 0.0, true), "no tides");
    assert!(!can_vent(false, 1e3, 1.0, false), "does not crack");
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

/// A surface above the melting point of the base at the ocean's ammonia
/// (about 190.1 K for these inputs) leaves no shell: the base is no
/// warmer than the surface, so no ice holds (#537).
#[test]
fn a_base_no_warmer_than_the_surface_leaves_no_shell() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let supply = heat(&mut trace, 0.02 * area(&europa), 0.0);
    assert_eq!(ice_shell(&europa, &supply, Kelvin(200.0), nh3(0.326)), None);
    let thin = ice_shell(&europa, &supply, Kelvin(190.0), nh3(0.326)).unwrap();
    assert!(thin.thickness.0 > 1.0, "{thin:?}");
    let cold = ice_shell(&europa, &supply, Kelvin(150.0), nh3(0.326)).unwrap();
    assert!(cold.thickness.0 > 1.0, "{cold:?}");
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
fn ocean_density_is_water_near_zero_celsius() {
    let eos = water(V_VI_LIQUID_TEMPERATURE).unwrap();
    let rho = eos.density(Pascal(1e5)).unwrap().0;
    assert!((rho / OCEAN_DENSITY.0 - 1.0).abs() < 1e-3, "{rho}");
}

/// The published layers of `interior`, as `state_of` maps its shells.
fn layers(interior: &Interior) -> Vec<Layer> {
    interior.shells.iter().map(Layer::from).collect()
}

/// Whether `layer` is water or ice.
fn is_water(layer: &Layer) -> bool {
    matches!(layer.material.value(), Material::Water | Material::Ice)
}

/// The mass of the water and ice layers of `layers`, kg.
fn water_mass(layers: &[Layer]) -> f64 {
    layers
        .iter()
        .filter(|l| is_water(l))
        .map(|l| l.mass.value().0)
        .sum()
}

/// The outer radius of the last layer under the water, m.
fn water_floor(layers: &[Layer]) -> f64 {
    layers
        .iter()
        .take_while(|l| !is_water(l))
        .last()
        .map_or(0.0, |l| l.outer_radius.value().0)
}

/// `layers` cut under `shell`, recorded as a test leaf.
fn cut(trace: &mut Trace, interior: &Interior, shell: IceShell) -> Vec<Layer> {
    let shell = leaf(trace, "test.ice-shell", shell);
    cut_water(layers(interior), &shell, interior, trace).unwrap()
}

/// Every layer of `layers` is thicker than none, innermost first.
fn ordered(layers: &[Layer]) -> bool {
    layers
        .windows(2)
        .all(|w| w[0].outer_radius.value().0 < w[1].outer_radius.value().0)
        && layers[0].outer_radius.value().0 > 0.0
}

/// A shell of `thickness` m over the ocean the water layer of `interior`
/// leaves under it, conducting.
fn hand_made(interior: &Interior, thickness: f64) -> IceShell {
    let layer = water_layer(interior, NONE).unwrap();
    let floor = layer
        .ocean_floor(thickness)
        .unwrap_or(layer.radius - layer.inner);
    IceShell {
        thickness: Metre(thickness),
        polar_thickness: Metre(thickness),
        lid: Metre(thickness),
        ocean: Metre((floor - thickness).max(0.0)),
        convecting: false,
        base_temperature: Kelvin(250.0),
        vent_cap: None,
    }
}

/// The phases of the layers of `layers` from the top down, with their
/// material.
fn phases(layers: &[Layer]) -> Vec<(Material, Option<LayerPhase>)> {
    layers
        .iter()
        .rev()
        .map(|l| (*l.material.value(), l.phase.map(|p| *p.value())))
        .collect()
}

/// C-IS2 (Review Focus 5): cutting the water layers keeps their mass and
/// the outer radius to round-off, and leaves the rock under them as it
/// was.
#[test]
fn the_cut_keeps_mass_and_radius() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let none = heat(&mut trace, 0.0, 0.0);
    let warm = heat(&mut trace, 0.045 * area(&europa), 0.9);
    let cases = [
        (
            &europa,
            ice_shell(&europa, &warm, Kelvin(100.0), NONE).unwrap(),
        ),
        (
            &europa,
            ice_shell(&europa, &none, Kelvin(100.0), NONE).unwrap(),
        ),
        (&ganymede, hand_made(&ganymede, 200e3)),
        (
            &ganymede,
            ice_shell(&ganymede, &none, Kelvin(85.0), NONE).unwrap(),
        ),
    ];
    for (interior, shell) in cases {
        let before = layers(interior);
        let after = cut(&mut trace, interior, shell.clone());
        let (m0, m1) = (water_mass(&before), water_mass(&after));
        assert!((m1 / m0 - 1.0).abs() < 1e-12, "{m0} {m1} {shell:?}");
        let top = |l: &[Layer]| l.last().unwrap().outer_radius.value().0;
        assert_eq!(top(&after), top(&before), "{shell:?}");
        let rock = before.iter().take_while(|l| !is_water(l)).count();
        assert_eq!(after[..rock], before[..rock], "{shell:?}");
        assert!(ordered(&after), "{shell:?}");
    }
}

/// Review Focus 2: a shell thicker than the water layer stops at its
/// floor; the cut never reaches into the rock.
#[test]
fn the_cut_stays_inside_the_water() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let before = layers(&europa);
    let shell = IceShell {
        ocean: Metre(0.0),
        ..hand_made(&europa, 2.0 * layer_m(&europa))
    };
    let after = cut(&mut trace, &europa, shell);
    let floor = water_floor(&before);
    assert_eq!(water_floor(&after), floor);
    let rock = before.iter().take_while(|l| !is_water(l)).count();
    assert_eq!(after[..rock], before[..rock]);
    assert!(after[rock..].iter().all(is_water));
    assert!(ordered(&after));
    assert!((water_mass(&after) / water_mass(&before) - 1.0).abs() < 1e-12);
}

/// Review Focus 1: a water layer frozen through publishes no liquid
/// water and no layer of zero or negative thickness.
#[test]
fn a_frozen_ocean_cuts_no_liquid_layer() {
    let mut trace = Trace::new();
    let none = heat(&mut trace, 0.0, 0.0);
    for (body, surface) in [(EUROPA, 100.0), (GANYMEDE, 85.0)] {
        let interior = moon(&mut trace, body, JUPITER_AU);
        let shell = ice_shell(&interior, &none, Kelvin(surface), NONE).unwrap();
        assert_eq!(shell.ocean.0, 0.0);
        let after = cut(&mut trace, &interior, shell);
        assert!(ordered(&after));
        assert!(
            after
                .iter()
                .filter(|l| is_water(l))
                .all(|l| *l.state.value() != MatterState::Liquid
                    && l.phase.map(|p| *p.value()) != Some(LayerPhase::LiquidWater)),
            "{:?}",
            phases(&after)
        );
    }
}

/// C-IS2: an ocean is one liquid water layer, between the shell's ice
/// (Ih, then III where its pressure passes 208.566 MPa) and the
/// equation of state's ices.
#[test]
fn an_ocean_is_one_liquid_layer() {
    let mut trace = Trace::new();
    let europa = moon(&mut trace, EUROPA, JUPITER_AU);
    let warm = heat(&mut trace, 0.045 * area(&europa), 0.9);
    let shell = ice_shell(&europa, &warm, Kelvin(100.0), NONE).unwrap();
    assert!(shell.ocean.0 > 0.0, "{shell:?}");
    let after = cut(&mut trace, &europa, shell.clone());
    let top = after.last().unwrap().outer_radius.value().0;
    let water: Vec<_> = after.iter().rev().take_while(|l| is_water(l)).collect();
    // A thin shell, all of it ice Ih, over the ocean to the rock.
    assert_eq!(
        phases(&after)[..2],
        [
            (Material::Ice, Some(LayerPhase::IceIh)),
            (Material::Water, Some(LayerPhase::LiquidWater)),
        ]
    );
    assert_eq!(water.len(), 2, "{:?}", phases(&after));
    assert_eq!(*water[1].state.value(), MatterState::Liquid);
    let base = water[1].outer_radius.value().0;
    assert!((top - base - shell.thickness.0).abs() < 1e-6, "{shell:?}");
    let ocean = base - water_floor(&after);
    assert!((ocean - shell.ocean.0).abs() < 1e-6, "{ocean} {shell:?}");

    // A Ganymede under 200 km: ice Ih, ice III, the ocean, then the
    // high-pressure ices of the equation of state.
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let shell = hand_made(&ganymede, 200e3);
    assert!(shell.ocean.0 > 0.0, "{shell:?}");
    let after = cut(&mut trace, &ganymede, shell);
    let phases = phases(&after);
    assert_eq!(
        phases[..3],
        [
            (Material::Ice, Some(LayerPhase::IceIh)),
            (Material::Ice, Some(LayerPhase::IceIii)),
            (Material::Water, Some(LayerPhase::LiquidWater)),
        ]
    );
    let liquid = phases
        .iter()
        .filter(|(_, p)| *p == Some(LayerPhase::LiquidWater))
        .count();
    assert_eq!(liquid, 1, "{phases:?}");
    assert!(
        matches!(
            phases[3],
            (Material::Ice, Some(LayerPhase::IceV | LayerPhase::IceVi))
        ),
        "{phases:?}"
    );
}

/// #537 review: a water world on the isotherm under a frozen surface.
/// Below the cut ocean, the equation of state's liquid is relabelled the
/// high-pressure ice of its pressure: one liquid layer under an ocean,
/// none when the water freezes through, mass and radius unchanged.
#[test]
fn no_liquid_is_left_under_the_ocean_floor() {
    let mut trace = Trace::new();
    let world = moon(&mut trace, WARM_WORLD, WARM_AU);
    let before = layers(&world);
    assert_eq!(
        phases(&before)[0],
        (Material::Water, Some(LayerPhase::LiquidWater)),
        "{:?}",
        phases(&before)
    );
    let none = heat(&mut trace, 0.0, 0.0);
    let warm = heat(&mut trace, 0.1 * area(&world), 0.0);
    for supply in [&none, &warm] {
        let shell = ice_shell(&world, supply, Kelvin(250.0), NONE).unwrap();
        let after = cut(&mut trace, &world, shell.clone());
        let phases = phases(&after);
        let liquid = phases
            .iter()
            .filter(|(_, p)| *p == Some(LayerPhase::LiquidWater))
            .count();
        assert_eq!(
            liquid,
            usize::from(shell.ocean.0 > 0.0),
            "{shell:?} {phases:?}"
        );
        // The liquid under the floor, between 350.1 and 632.4 MPa at its
        // middle, is ice V.
        assert!(
            phases.contains(&(Material::Ice, Some(LayerPhase::IceV))),
            "{phases:?}"
        );
        assert!(ordered(&after), "{shell:?}");
        let (m0, m1) = (water_mass(&before), water_mass(&after));
        assert!((m1 / m0 - 1.0).abs() < 1e-12, "{m0} {m1} {shell:?}");
        let top = |l: &[Layer]| l.last().unwrap().outer_radius.value().0;
        assert_eq!(top(&after), top(&before), "{shell:?}");
    }
}

/// #1377: the liquid left under the ocean's floor is cut where the
/// pressure crosses the liquid's triple point with ice VI: ice V above,
/// ice VI below, not one ice of the middle's pressure.
#[test]
fn a_relabelled_piece_splits_at_ice_vi() {
    let mut trace = Trace::new();
    let world = moon(&mut trace, WARM_WORLD, WARM_AU);
    let before = layers(&world);
    let liquid = before
        .iter()
        .position(|l| l.phase.map(|p| *p.value()) == Some(LayerPhase::LiquidWater))
        .unwrap();
    let inner = liquid
        .checked_sub(1)
        .map_or(0.0, |i| before[i].outer_radius.value().0);
    assert!(
        pressure_at(&world, inner).0 > 1.01 * V_VI_LIQUID_PRESSURE.0,
        "the isotherm's liquid must reach ice VI"
    );
    let warm = heat(&mut trace, 0.1 * area(&world), 0.0);
    let shell = ice_shell(&world, &warm, Kelvin(250.0), NONE).unwrap();
    assert!(shell.ocean.0 > 0.0, "{shell:?}");
    let after = cut(&mut trace, &world, shell.clone());
    let mut below: Vec<_> = after
        .iter()
        .rev()
        .skip_while(|l| l.phase.map(|p| *p.value()) != Some(LayerPhase::LiquidWater))
        .skip(1)
        .collect();
    below.dedup_by_key(|l| l.phase.map(|p| *p.value()));
    let seen: Vec<_> = below.iter().map(|l| l.phase.map(|p| *p.value())).collect();
    assert_eq!(
        seen[..2],
        [Some(LayerPhase::IceV), Some(LayerPhase::IceVi)],
        "{seen:?}"
    );
    // The ice VI layer's outer radius is where the pressure is the triple
    // point's.
    let rb = below[1].outer_radius.value().0;
    assert!(
        (pressure_at(&world, rb).0 / V_VI_LIQUID_PRESSURE.0 - 1.0).abs() < 1e-9,
        "{rb} {seen:?}"
    );
    assert!(ordered(&after), "{shell:?}");
    let (m0, m1) = (water_mass(&before), water_mass(&after));
    assert!((m1 / m0 - 1.0).abs() < 1e-12, "{m0} {m1} {shell:?}");
    let top = |l: &[Layer]| l.last().unwrap().outer_radius.value().0;
    assert_eq!(top(&after), top(&before), "{shell:?}");
}

/// #537 review: a shell that would conduct below the ocean's floor stops
/// at it, whatever the branch, and leaves no ocean (a departure from
/// legacy, which capped only a convecting shell).
#[test]
fn a_conducting_shell_stops_at_the_ocean_floor() {
    let mut trace = Trace::new();
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let faint = heat(&mut trace, 1e-4 * area(&ganymede), 0.0);
    // Grains of 1 m: a viscosity no shell of the layer convects through.
    let shell = frozen_shell(&ganymede, &faint, Kelvin(85.0), NONE, Metre(1.0)).unwrap();
    assert!(!shell.convecting, "{shell:?}");
    let layer = water_layer(&ganymede, NONE).unwrap();
    let floor = layer.ocean_floor(layer.radius - layer.inner).unwrap();
    assert!(
        shell.thickness.0 <= floor * (1.0 + 1e-9),
        "{shell:?} {floor}"
    );
    assert_eq!(shell.ocean.0, 0.0, "{shell:?}");
    assert!(sane(&shell), "{shell:?}");
}

/// #537 review: the cut's ice III stops where the pressure reaches ice
/// V's, even under a shell said to be thicker: below it the equation of
/// state's ices stay.
#[test]
fn the_cut_ice_stops_at_ice_v() {
    let mut trace = Trace::new();
    let ganymede = moon(&mut trace, GANYMEDE, JUPITER_AU);
    let before = layers(&ganymede);
    let shell = hand_made(&ganymede, 600e3);
    assert_eq!(shell.ocean.0, 0.0, "{shell:?}");
    let after = cut(&mut trace, &ganymede, shell);
    let down: Vec<&Layer> = after.iter().rev().collect();
    let phases = phases(&after);
    assert_eq!(
        phases[..2],
        [
            (Material::Ice, Some(LayerPhase::IceIh)),
            (Material::Ice, Some(LayerPhase::IceIii)),
        ]
    );
    assert!(
        matches!(phases[2].1, Some(LayerPhase::IceV | LayerPhase::IceVi)),
        "{phases:?}"
    );
    let layer = water_layer(&ganymede, NONE).unwrap();
    let floor = layer.ocean_floor(600e3).unwrap();
    let depth = layer.radius - down[2].outer_radius.value().0;
    assert!((depth - floor).abs() < 1.0, "{depth} {floor}");
    assert!(ordered(&after));
    assert!((water_mass(&after) / water_mass(&before) - 1.0).abs() < 1e-12);
}
