//! The chain step `settled`: the climate of the reference bodies against
//! their measured values, and the causes it records.
//!
//! Tier 1 holds the cheap bodies (Venus, Mercury, Mars, Titan on its
//! measured air, a Triton-like body) and the checks that read no
//! bistable solve. The bistable Earth takes about a minute at opt-level 0
//! (the snowball branches), so its tests are tier 3; so are the thin
//! steam Venus's (about 7 s each, a wet Venus's climate).

use super::air_tests::TITAN_N2_TOLERANCE;
use super::bare::{Ground, bare_with, formed};
use super::classify::classify;
use super::codes;
use super::draws::{Drawn, LABELS, draw};
use super::enveloped::Body;
use super::settled::{Entry, Settled, after_boil, run, settled, settled_with, steam_world};
use super::tests::{
    EARTH, MARS, MERCURY, ReferenceBody, TITAN, VENUS, WET_VENUS, ancestry, derived_from,
    reference_trial, with_fluence,
};
use super::water::water;
use crate::Trial;
use crate::climate::Rotation;
use crate::climate::branches::{Bistable, Solved, solve};
use crate::climate::codes as climate_codes;
use crate::climate::fixture::{EARTH_OBLIQUITY, MARS_OBLIQUITY, TITAN_OBLIQUITY, rotation};
use crate::climate::rce_loop::{LoopEnd, Looped};
use crate::climate::record::{Climate, record, record_hides_surface, sea_share};
use crate::climate::{ClimateInputs, Light, Numerics};
use crate::terrain::terrain;
use science::classes::BASIN_OCEANS;
use science::constants::STEFAN_BOLTZMANN;
use science::habitable::OCEAN_MASS;
use science::radiation::gases::{PartialPressures, Weights};
use science::radiation::ozone::ozone_column;
use science::steam::STEAM_WORLD_MIN_BAR;
use science::surface::{Sea, condense, ocean_fraction, titan_like_air};
use science::units::{
    Bar, Degree, DobsonUnit, EarthFlux, Fraction, Kelvin, Kilogram, WattPerSquareMetre,
};
use std::collections::BTreeSet;
use timeline::{
    ClimateState, Code, Gas, LiquidKind, Material, NodeId, NodeValue, Origin, PlanetClass,
    Provenance, Renewal, Seed, Trace,
};

/// Definition: the seed of the tests, whose snowball draw
/// ([`LABELS`]`.snowball`) a body that is not bistable never reads.
const SEED: u64 = 1;

/// Definition: a body with no ice caps (Mercury, Venus), whose obliquity
/// weights only the light on ice caps: 0 degrees.
const NO_ICE_OBLIQUITY: Degree = Degree(0.0);

/// Source: Venus's Bond albedo, 0.76 (NASA Venus fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html).
const VENUS_BOND: f64 = 0.76;

/// Definition: a test tolerance, the test's own window on
/// [`VENUS_BOND`], 0.05; not a measured uncertainty.
const VENUS_BOND_WINDOW: f64 = 0.05;

/// Source: Mercury's Bond albedo, 0.088 (NASA Mercury fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/mercuryfact.html).
const MERCURY_BOND: f64 = 0.088;

/// Definition: a test tolerance, the test's own window on
/// [`MERCURY_BOND`], 0.04; not a measured uncertainty.
const MERCURY_BOND_WINDOW: f64 = 0.04;

/// Definition: how far an airless body sits from its equilibrium
/// temperature under its own albedo, 1 K (legacy
/// `an_airless_body_sits_at_its_equilibrium_temperature`).
const AIRLESS_WINDOW: Kelvin = Kelvin(1.0);

/// Definition: a test tolerance, the test's own window on the agreement
/// of two ways of reading the same light, a relative 1e-9 (legacy
/// `the_solar_system_has_its_albedos`).
const SAME_LIGHT: f64 = 1e-9;

/// Source: Titan's surface pressure, 1.467 bar (1467 hPa; Fulchignoni et
/// al. 2005, *Nature* 438, 785, doi:10.1038/nature04314).
const TITAN_PRESSURE: f64 = 1.467;

/// Source: Titan's surface temperature, 93.65 ± 0.25 K (Fulchignoni et
/// al. 2005, *Nature* 438, 785), the centre of the validation window.
const TITAN_SURFACE: Kelvin = Kelvin(94.0);

/// Definition: the window on [`TITAN_SURFACE`], 8 K (a validation now
/// that #646 targets the column).
const TITAN_WINDOW: Kelvin = Kelvin(8.0);

/// Definition: the relative slack on a cap the fixed point reaches
/// within its tolerance, 1e-6.
const CAP_SLACK: f64 = 1e-6;

/// Definition: an icy body of 0.0036 Earth masses at 30 au, a Triton-like
/// test input (its methane survives, its air is thin): the body the
/// reducing-air fallback is tested on. Its composition is [`TITAN`]'s,
/// a test choice.
const TRITON_LIKE: ReferenceBody = ReferenceBody {
    mass: 0.0036,
    orbit: 30.0,
    eccentricity: 0.0,
    ..TITAN
};

/// Definition: the CO₂ a hand-built frozen branch froze with, 0.01 bar
/// (a test input).
const FROZE: Bar = Bar(0.01);

/// Definition: the CO₂ a hand-built frozen branch is still frozen with,
/// 0.02 bar, above [`FROZE`] (a test input).
const STILL_FROZEN: Bar = Bar(0.02);

/// Definition: a snowball draw of the middle, 0.5, which a hand-built
/// chance of 1 always falls under.
const DRAW: f64 = 0.5;

/// [`DRAW`], drawn.
const SNOWBALL: (f64, Provenance) = (DRAW, Provenance::Drawn);

/// Source: Earth's Bond albedo, 0.306 (NASA Earth fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
const EARTH_BOND: f64 = 0.306;

/// Definition: a test tolerance, the test's own window on
/// [`EARTH_BOND`], 0.03; not a measured uncertainty.
const EARTH_BOND_WINDOW: f64 = 0.03;

/// Source: Earth's surface temperature, 288 K (NASA Earth fact sheet).
const EARTH_SURFACE: Kelvin = Kelvin(288.0);

/// Definition: a test tolerance, the test's own window on
/// [`EARTH_SURFACE`], 6 K; not a measured uncertainty.
const EARTH_WINDOW: Kelvin = Kelvin(6.0);

/// Definition: the CO₂ under which the thermostat keeps an Earth whose
/// air is not a runaway's, 0.01 bar of partial pressure (legacy
/// `the_solar_system_has_its_climates`, whose climate read its air as
/// partial pressures).
const EARTH_CO2_BOUND: f64 = 0.01;

/// Source: Earth's cloud cover, 0.68 ± 0.03 (Stubenrauch et al. 2013,
/// *Bull. Am. Meteorol. Soc.* 94, 1031, doi:10.1175/BAMS-D-12-00117.1;
/// ISCCP and MODIS, as `science::radiation::clouds`).
const EARTH_CLOUDS: f64 = 0.68;

/// Definition: a test tolerance, the test's own window on
/// [`EARTH_CLOUDS`], 0.03; not a measured uncertainty.
const EARTH_CLOUDS_WINDOW: f64 = 0.03;

/// Source: Earth's preindustrial CO₂, 280 ppm, 2.8e-4 bar (Myhre et al.
/// 1998, doi:10.1029/98GL01908).
pub(super) const PREINDUSTRIAL_CO2: Bar = Bar(2.8e-4);

/// Source: Earth's surface pressure, 1.014 bar (NASA Earth fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html; as
/// `docs/science/atmospheres.md`).
const EARTH_PRESSURE: f64 = 1.014;

/// Source: the share of N₂ in Earth's dry air by volume, 78.08 % (NASA
/// Earth fact sheet, as `docs/science/radiative-transfer.md`, "Dry air of
/// 78.08 % N₂, 20.95 % O₂, 9340 ppm Ar").
pub(super) const EARTH_N2_SHARE: f64 = 0.7808;

/// Source: the share of O₂ in Earth's dry air by volume, 20.95 % (NASA
/// Earth fact sheet, as [`EARTH_N2_SHARE`]).
pub(super) const EARTH_O2_SHARE: f64 = 0.2095;

/// Source: the share of argon in Earth's dry air by volume, 9340 ppm
/// (NASA Earth fact sheet, as [`EARTH_N2_SHARE`]).
pub(super) const EARTH_AR_SHARE: f64 = 9340e-6;

/// Earth's measured air as an imposed test input, without its CO₂ (the
/// test sets it): [`EARTH_N2_SHARE`], [`EARTH_O2_SHARE`] and
/// [`EARTH_AR_SHARE`] of [`EARTH_PRESSURE`], partial pressures; the
/// climate reads their weights ([`PartialPressures::weights`], #749).
/// `balance::EARTH_DRY_AIR` is the CIPM-2007 air at the weight of Earth's
/// dry air (#1229), not this air.
const EARTH_MEASURED_AIR: PartialPressures = PartialPressures {
    n2: EARTH_PRESSURE * EARTH_N2_SHARE,
    co2: 0.0,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: EARTH_PRESSURE * EARTH_O2_SHARE,
    ar: EARTH_PRESSURE * EARTH_AR_SHARE,
};

/// Definition: a test tolerance, legacy's window on Earth's
/// preindustrial surface, 286 K to 290 K: the thermostat's 288 K ± 2 K
/// (legacy `earth_holds_its_preindustrial_co2`). Not a measured range:
/// Myhre et al. 1998 (doi:10.1029/98GL01908) give the 280 ppm of CO₂,
/// not this window, and no published preindustrial global mean surface
/// temperature with its uncertainty was found to replace it.
pub(super) const PREINDUSTRIAL_RANGE: (Kelvin, Kelvin) = (Kelvin(286.0), Kelvin(290.0));

/// Definition: the bracket of the search for the CO₂ that gives a
/// temperature, 1e-6 to 1e-2 bar, and its 30 bisection steps (legacy).
const CO2_BRACKET: (f64, f64) = (1e-6, 1e-2);

/// Definition: the bisection steps of that search, 30 (legacy).
const CO2_STEPS: usize = 30;

/// Source: the share of Earth's history spent frozen, Hoffman et al.
/// 2017 (f⊕ = 0.014), 0.013 to 0.016 (`climate::snowball`).
const EARTH_CHANCE: (f64, f64) = (0.013, 0.016);

/// The seed of the snowball draw of the tests.
fn snowball() -> Seed {
    Seed::new(SEED).derive(LABELS.snowball)
}

/// The climate of the reference `body` at `obliquity`, not locked.
fn settled_of(body: &ReferenceBody, obliquity: Degree) -> (Settled, Rotation, Trace) {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, body);
    let rot = rotation(&mut trace, obliquity, false);
    let settled = settled_with(&t, &d, &rot, snowball(), &mut trace).unwrap();
    (settled, rot, trace)
}

/// Asserts that `settled` is of the class `expected`. The class reads
/// what the settle already computed, so it adds no solve (#793).
fn assert_class(settled: &Settled, trace: &mut Trace, expected: PlanetClass) {
    let class = classify(&settled.bare.trial, settled, trace).unwrap();
    assert_eq!(*class.value(), expected);
}

/// The climate of `settled`.
fn climate(settled: &Settled) -> &Climate {
    settled.climate.as_ref().expect("a body with a surface")
}

/// The temperature of `settled`.
fn temperature(settled: &Settled) -> f64 {
    climate(settled).global.surface_temperature.value().0
}

/// The Bond albedo of `settled`.
fn albedo(settled: &Settled) -> f64 {
    climate(settled).global.bond_albedo.value().get()
}

/// The weights of the air `climate` leaves, as it records them.
fn air_of(climate: &Climate) -> Weights {
    let p = |gas: Gas| climate.atmosphere.partial[&gas].value().0;
    Weights {
        n2: p(Gas::N2),
        co2: p(Gas::Co2),
        h2o: p(Gas::H2o),
        ch4: p(Gas::Ch4),
        nh3: p(Gas::Nh3),
        so2: p(Gas::So2),
        o2: p(Gas::O2),
        ar: p(Gas::Ar),
    }
}

/// Every node of `trace` recorded under `code`, in order.
pub(super) fn nodes_of(trace: &Trace, code: &str) -> Vec<(NodeId, NodeValue)> {
    (0..trace.len())
        .map(|i| serde_json::from_value::<NodeId>(i.into()).unwrap())
        .filter_map(|id| {
            let node = trace.node(id).unwrap();
            (node.code.as_str() == code).then(|| (id, node.value.clone()))
        })
        .collect()
}

/// The codes of every node `node` derives from, itself included.
fn causes(trace: &Trace, node: NodeId) -> BTreeSet<String> {
    ancestry(trace, node)
        .into_iter()
        .map(|id| trace.node(id).unwrap().code.as_str().to_owned())
        .collect()
}

#[test]
fn settled_draws_then_settles_from_its_snowball_seed() {
    let mut trace = Trace::new();
    let (t, _) = reference_trial(&mut trace, &MERCURY);
    let rot = rotation(&mut trace, NO_ICE_OBLIQUITY, false);
    let seed = Seed::new(SEED);
    let mut copy = trace.clone();
    let whole = settled(&t, seed, &rot, &mut trace).unwrap();
    let drawn = draw(seed, &t, &mut copy).unwrap();
    let parts = settled_with(&t, &drawn, &rot, seed.derive(LABELS.snowball), &mut copy).unwrap();
    assert_eq!(whole, parts);
}

// The model's own Venus (544.621 K with engine 8, #828, 579.282 K before;
// its tier-3 output, printed by this test in release) is not a source: it is the code's output, so it stays
// a tier-3 number for the documentation and is not pinned in tier 2
// (plan 2d-4, D4).
#[test]
#[ignore = "heavy: prints Venus's surface temperature, a settled Venus, under 1 s in release"]
fn venus_prints_its_temperature() {
    // Printed, not asserted (D4): the code's output is no source.
    let (venus, ..) = settled_of(&VENUS, NO_ICE_OBLIQUITY);
    println!(
        "Venus: surface temperature {:?}",
        climate(&venus).global.surface_temperature.value()
    );
}

#[test]
fn venus_is_bright_and_has_no_liquid() {
    let (venus, _, mut trace) = settled_of(&VENUS, NO_ICE_OBLIQUITY);
    let c = climate(&venus);
    assert!(c.liquid.is_none(), "{c:?}");
    // Venus ran away by the insolation limit, not by boiling.
    assert_class(&venus, &mut trace, PlanetClass::RunawayGreenhouse);
    let water = &venus.bare.surface.as_ref().unwrap().water;
    assert!(
        *water.runaway.value() && !*water.boiled.value(),
        "{water:?}"
    );
    assert!(
        (albedo(&venus) - VENUS_BOND).abs() <= VENUS_BOND_WINDOW,
        "{c:?}"
    );
}

#[test]
fn the_equilibrium_is_the_starlight_under_the_albedo() {
    let (venus, ..) = settled_of(&VENUS, NO_ICE_OBLIQUITY);
    let c = climate(&venus);
    let flux: f64 = venus
        .bare
        .trial
        .sources
        .iter()
        .map(|s| s.flux.value().0)
        .sum();
    let top = WattPerSquareMetre::from(EarthFlux(flux));
    let starlight = top.0 / 4.0 * (1.0 - albedo(&venus));
    let emitted = STEFAN_BOLTZMANN * c.global.equilibrium.value().0.powi(4);
    assert!(
        (emitted - starlight).abs() <= SAME_LIGHT * starlight,
        "{emitted} against {starlight}"
    );
}

#[test]
fn mercury_sits_at_its_equilibrium_temperature() {
    let (mercury, _, mut trace) = settled_of(&MERCURY, NO_ICE_OBLIQUITY);
    assert_class(&mercury, &mut trace, PlanetClass::Rocky);
    let c = climate(&mercury);
    let equilibrium = c.global.equilibrium.value().0;
    assert!(
        (temperature(&mercury) - equilibrium).abs() < AIRLESS_WINDOW.0,
        "{c:?}"
    );
    assert!(c.liquid.is_none(), "{c:?}");
    assert!(!c.regulated.value(), "{c:?}");
    assert_eq!(*c.global.state.value(), ClimateState::Temperate);
    assert!(
        (albedo(&mercury) - MERCURY_BOND).abs() <= MERCURY_BOND_WINDOW,
        "{c:?}"
    );
    // A dry stagnant lid keeps its surface since its formation: Mercury's
    // oldest terrains are 4.0 to 4.1 Ga (Marchi et al. 2013), the legacy's
    // `mars_and_mercury_stay_old` bound.
    let terrain = terrain(&mercury.bare, c, &mut trace).unwrap();
    let unit = &terrain.units[0];
    assert_eq!(*unit.renewal.value(), Renewal::Formation);
    assert!(unit.age.value().0 >= 3.0, "{terrain:?}");
    // Its age is drawn within the stagnant lid's share of the planet's
    // (#982), and the draw is a cause of it.
    let share = unit.age.value().0 / mercury.bare.trial.age.value().0;
    let [low, high] = super::STAGNANT_AGE_SHARE;
    assert!((low..=high).contains(&share), "{share}");
    assert_eq!(
        nodes_of(&trace, crate::terrain::codes::TERRAIN_DRAW).len(),
        1
    );
}

#[test]
fn titan_has_its_seas() {
    // Titan on the air its chain makes (#679): no measured air
    // substituted.
    let (titan, rot, mut trace) = settled_of(&TITAN, TITAN_OBLIQUITY);
    assert_class(&titan, &mut trace, PlanetClass::HydrocarbonWorld);
    let c = climate(&titan);
    let air = air_of(c);
    let t = c.global.surface_temperature.value().0;
    assert!(
        (t - TITAN_SURFACE.0).abs() <= TITAN_WINDOW.0,
        "{t} K, {c:?}"
    );
    // The surface pressure of the chain's air, within the tolerance of
    // the nitrogen test (`TITAN_N2_TOLERANCE`) of the measured 1.467 bar.
    let pressure = c.atmosphere.surface_pressure.value().0;
    println!("Titan: {pressure} bar, {t} K");
    assert!(
        (pressure / TITAN_PRESSURE - 1.0).abs() < TITAN_N2_TOLERANCE,
        "{pressure} bar against {TITAN_PRESSURE}, {c:?}"
    );
    assert_eq!(c.liquid.map(|l| *l.value()), Some(LiquidKind::Hydrocarbons));
    assert!(c.condensate.contains_key(&Gas::Ch4), "{c:?}");
    // Its methane cycle renews its surface: Titan's crater retention age
    // is 0.2 to 1 Ga (Neish & Lorenz 2012).
    let terrain = terrain(&titan.bare, c, &mut trace).unwrap();
    let unit = &terrain.units[0];
    assert_eq!(*unit.renewal.value(), Renewal::LiquidCycle);
    assert!((0.2..=1.0).contains(&unit.age.value().0), "{terrain:?}");
    // Under thick air its share is drawn within Titan's whole range
    // (#982): the age is the retention age times the share.
    let [low, high] = crate::terrain::LIQUID_CYCLE_AGE_SHARE;
    let share = unit.age.value().0 / science::surface_age::LIQUID_CYCLE_RETENTION.0;
    assert!((low..=high).contains(&share), "{share}");
    // The air keeps at most what condense lets it keep at that
    // temperature, the inventory being the air the chain made.
    let inventory = ClimateInputs::of(&titan.bare, &rot, Bar(0.0))
        .unwrap()
        .unwrap()
        .air;
    let cap = condense(&inventory, Kelvin(t)).air.ch4;
    assert!(air.ch4 <= cap * (1.0 + CAP_SLACK), "{} over {cap}", air.ch4);
    assert_eq!(*c.global.state.value(), ClimateState::Temperate);
    // Frozen over but not bistable: no snowball branch to record.
    assert!(c.snowball.is_none(), "{c:?}");
    // Its air is a Titan's, kept as the chain made it, without its CO₂,
    // once (the Triton-like body's air is not: see
    // `a_triton_like_air_is_made_again_with_its_co2`).
    let surface = titan.bare.surface.as_ref().unwrap();
    assert!(*surface.reducing.value());
    assert_eq!(surface.outgassed_co2.value().0, 0.0);
    assert!(titan_like_air(&air));
    let like = nodes_of(&trace, climate_codes::CLIMATE_TITAN_LIKE);
    assert_eq!(like.len(), 1);
    assert_eq!(like[0].1, NodeValue::Flag(true));
    assert_eq!(
        nodes_of(&trace, climate_codes::CLIMATE_SURFACE_TEMPERATURE).len(),
        1
    );
    // The sea carries its causes: the temperature, the pressure and the
    // methane on the ground.
    let sea = c.liquid.unwrap().node();
    let from = derived_from(&trace, sea);
    for node in [
        c.global.surface_temperature.node(),
        c.atmosphere.surface_pressure.node(),
        c.condensate[&Gas::Ch4].node(),
    ] {
        assert!(from.contains(&node), "{node:?} missing from {from:?}");
    }
}

#[test]
fn the_climate_records_its_causes() {
    for (name, body, obliquity) in [
        ("Mercury", MERCURY, NO_ICE_OBLIQUITY),
        ("Mars", MARS, MARS_OBLIQUITY),
    ] {
        let (settled, rot, mut trace) = settled_of(&body, obliquity);
        assert_class(&settled, &mut trace, PlanetClass::Rocky);
        let c = climate(&settled);
        let surface = settled.bare.surface.as_ref().unwrap();
        if name == "Mars" {
            assert_eq!(*c.global.state.value(), ClimateState::Temperate, "{c:?}");
        }
        // Each code is there, with a value: the snowball nodes, the
        // condensates, the liquid and the Titan test only where their
        // condition holds, which a body that is not bistable, dry and not
        // reducing does not meet.
        assert!(c.snowball.is_none(), "{name}");
        assert!(c.liquid.is_none() && c.condensate.is_empty(), "{name}");
        for (code, id) in [
            (
                climate_codes::CLIMATE_SURFACE_TEMPERATURE,
                c.global.surface_temperature.node(),
            ),
            (
                climate_codes::CLIMATE_EQUILIBRIUM,
                c.global.equilibrium.node(),
            ),
            (
                climate_codes::CLIMATE_BOND_ALBEDO,
                c.global.bond_albedo.node(),
            ),
            (climate_codes::CLIMATE_STATE, c.global.state.node()),
            (climate_codes::CLIMATE_EMISSIVITY, c.emissivity.node()),
            (climate_codes::CLIMATE_REGULATED, c.regulated.node()),
            (climate_codes::CLIMATE_CONVERGED, c.converged.node()),
            (climate_codes::CLIMATE_CYCLES, c.cycles.node()),
            (climate_codes::CLIMATE_FROZEN_OVER, c.frozen_over.node()),
            (
                climate_codes::CLIMATE_AIR_PRESSURE,
                c.atmosphere.surface_pressure.node(),
            ),
        ] {
            assert_eq!(trace.node(id).unwrap().code.as_str(), code, "{name}");
        }
        for (gas, code) in climate_codes::CLIMATE_AIR_GASES {
            assert_eq!(
                trace
                    .node(c.atmosphere.partial[&gas].node())
                    .unwrap()
                    .code
                    .as_str(),
                code,
                "{name}"
            );
        }
        for absent in [
            climate_codes::CLIMATE_FROZE_CO2,
            climate_codes::CLIMATE_THAWS,
            climate_codes::CLIMATE_THAW_CO2,
            climate_codes::CLIMATE_SNOWBALL_CHANCE,
            climate_codes::CLIMATE_SNOWBALL_DRAW,
            climate_codes::CLIMATE_TITAN_LIKE,
            climate_codes::CLIMATE_CONDENSATE_N2,
            climate_codes::CLIMATE_CONDENSATE_CH4,
            climate_codes::SURFACE_LIQUID,
            climate_codes::CLIMATE_OZONE_COLUMN,
        ] {
            assert!(nodes_of(&trace, absent).is_empty(), "{name}: {absent}");
        }

        // The temperature follows every source's flux, temperature and
        // equilibrium temperature (the warm start), and what the body is
        // made of.
        let from = ancestry(&trace, c.global.surface_temperature.node());
        let direct = derived_from(&trace, c.global.surface_temperature.node());
        for s in settled.bare.trial.sources.iter() {
            assert!(from.contains(&s.flux.node()), "{name}");
            assert!(from.contains(&s.effective_temperature.node()), "{name}");
            assert!(direct.contains(&s.equilibrium.node()), "{name}");
        }
        for node in [
            surface.water.inventory.node(),
            surface.regime.node(),
            surface.volcanism.node(),
            surface.outgassed_co2.node(),
            settled.bare.heat.radiogenic.node(),
            rot.obliquity.node(),
            rot.locked.node(),
            c.global.state.node(),
        ] {
            assert!(from.contains(&node), "{name}: {node:?}");
        }
        // The albedo, the emissivity and the flags follow the temperature;
        // the equilibrium follows the albedo and the fluxes.
        for node in [
            c.global.bond_albedo.node(),
            c.emissivity.node(),
            c.regulated.node(),
            c.converged.node(),
        ] {
            assert!(
                ancestry(&trace, node).contains(&c.global.surface_temperature.node()),
                "{name}"
            );
        }
        let from = derived_from(&trace, c.global.equilibrium.node());
        assert!(from.contains(&c.global.bond_albedo.node()), "{name}");
        for s in settled.bare.trial.sources.iter() {
            assert!(from.contains(&s.flux.node()), "{name}");
        }
        // The CO₂ of the air follows what was outgassed and frozen, and
        // the vapour the water.
        let co2 = causes(&trace, c.atmosphere.partial[&Gas::Co2].node());
        assert!(co2.contains(codes::AIR_OUTGASSED_CO2), "{name}");
        assert!(co2.contains(codes::AIR_FROZEN_CO2), "{name}");
        let h2o = derived_from(&trace, c.atmosphere.partial[&Gas::H2o].node());
        assert!(h2o.contains(&surface.water.inventory.node()), "{name}");
        // The pressure is the sum of the partials.
        let pressure = derived_from(&trace, c.atmosphere.surface_pressure.node());
        for p in c.atmosphere.partial.values() {
            assert!(pressure.contains(&p.node()), "{name}");
        }
        // The graph the climate leaves is a valid one.
        let mut global = c.global.clone();
        trace.freeze(&mut global).unwrap().validate().unwrap();
    }
}

/// An air with O₂ records the ozone column each star's light crosses,
/// the column the solve took, from the O₂ and the star's temperature; the
/// Bond albedo derives from it. Mars's bare air given Earth's O₂, an input
/// of the test (`settled` alone gives the reference bodies none: life adds it).
#[test]
fn an_oxygen_air_records_its_ozone() {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &MARS);
    let rot = rotation(&mut trace, MARS_OBLIQUITY, false);
    let mut bare = bare_with(&t, &d, &mut trace).unwrap();
    let o2 = trace
        .leaf(
            Code::of("test.o2"),
            Bar(EARTH_PRESSURE * EARTH_O2_SHARE),
            Provenance::Input,
        )
        .unwrap();
    let surface = bare.surface.as_mut().unwrap();
    surface.atmosphere.partial.insert(Gas::O2, o2);
    let inputs = ClimateInputs::of(&bare, &rot, Bar(0.0)).unwrap().unwrap();
    let solved = solve(&inputs, DRAW).unwrap();
    let looped = Looped {
        solved,
        upper: None,
        passes: 0,
        end: LoopEnd::Skipped,
    };
    let c = record(&looped, &inputs, &bare, &rot, SNOWBALL, &mut trace).unwrap();
    let ozone = nodes_of(&trace, climate_codes::CLIMATE_OZONE_COLUMN);
    assert_eq!(ozone.len(), bare.trial.sources.len());
    let star = bare
        .trial
        .sources
        .iter()
        .next()
        .unwrap()
        .effective_temperature;
    let expected = ozone_column(*o2.value(), *star.value());
    assert!(expected.0 > 0.0);
    assert_eq!(
        ozone[0].1,
        NodeValue::Number {
            value: expected.0,
            unit: DobsonUnit::SYMBOL.into()
        }
    );
    assert_eq!(inputs.sources[0].ozone, expected);
    let from = derived_from(&trace, ozone[0].0);
    for node in [o2.node(), star.node()] {
        assert!(from.contains(&node), "{node:?} missing from {from:?}");
    }
    let albedo = derived_from(&trace, c.global.bond_albedo.node());
    assert!(albedo.contains(&ozone[0].0), "{albedo:?}");
}

#[test]
fn an_unreachable_thaw_records_no_infinity() {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &MARS);
    let rot = rotation(&mut trace, MARS_OBLIQUITY, false);
    let bare = bare_with(&t, &d, &mut trace).unwrap();
    let inputs = ClimateInputs::of(&bare, &rot, Bar(0.0)).unwrap().unwrap();
    // A bistable body, frozen over, which no CO₂ it can hold thaws: the
    // `Frozen` state of its frozen branch.
    let solved = Solved {
        state: ClimateState::Frozen,
        bistable: Some(Bistable {
            froze: FROZE,
            still_frozen: STILL_FROZEN,
            thaw: None,
            chance: Fraction::new(1.0).unwrap(),
        }),
        ..solve(&inputs, DRAW).unwrap()
    };
    let looped = Looped {
        solved,
        upper: None,
        passes: 0,
        end: LoopEnd::Skipped,
    };
    let c = record(&looped, &inputs, &bare, &rot, SNOWBALL, &mut trace).unwrap();
    let nodes = c.snowball.as_ref().expect("a bistable body");
    assert_eq!(*nodes.froze.value(), FROZE);
    assert!(!nodes.thaws.value());
    assert!(nodes.thaw.is_none());
    assert_eq!(nodes.chance.value().get(), 1.0);
    assert_eq!(*c.global.state.value(), ClimateState::Frozen);
    assert!(nodes_of(&trace, climate_codes::CLIMATE_THAW_CO2).is_empty());
    // The chance derives from the flag, the CO₂ it froze with and the
    // volcanism; the draw is a drawn leaf; the state reads both.
    let from = derived_from(&trace, nodes.chance.node());
    let volcanism = bare.surface.as_ref().unwrap().volcanism.node();
    for node in [nodes.thaws.node(), nodes.froze.node(), volcanism] {
        assert!(from.contains(&node), "{node:?} missing from {from:?}");
    }
    assert_eq!(
        trace.node(nodes.draw.node()).unwrap().origin,
        Origin::Leaf(Provenance::Drawn)
    );
    let from = derived_from(&trace, c.global.state.node());
    assert!(from.contains(&nodes.chance.node()) && from.contains(&nodes.draw.node()));
    let mut global = c.global.clone();
    trace.freeze(&mut global).unwrap().validate().unwrap();
}

#[test]
fn a_triton_like_air_is_made_again_with_its_co2() {
    // A Triton-like body: its methane survives, but its thin air is not
    // a Titan's, so the air is made again with its CO₂ and settled again;
    // the first pass stays in the trace.
    let (triton, _, trace) = settled_of(&TRITON_LIKE, TITAN_OBLIQUITY);
    let surface = triton.bare.surface.as_ref().unwrap();
    assert!(!surface.reducing.value());
    assert!(surface.outgassed_co2.value().0 > 0.0);
    let reducing: Vec<_> = nodes_of(&trace, codes::AIR_REDUCING)
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    assert_eq!(reducing, [NodeValue::Flag(true), NodeValue::Flag(false)]);
    let outgassed: Vec<_> = nodes_of(&trace, codes::AIR_OUTGASSED_CO2)
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    assert_eq!(outgassed.len(), 2);
    assert!(matches!(outgassed[0], NodeValue::Number { value, .. } if value == 0.0));
    assert!(matches!(outgassed[1], NodeValue::Number { value, .. } if value > 0.0));
    let like = nodes_of(&trace, climate_codes::CLIMATE_TITAN_LIKE);
    assert_eq!(like.len(), 1);
    assert_eq!(like[0].1, NodeValue::Flag(false));
    assert_eq!(
        nodes_of(&trace, climate_codes::CLIMATE_SURFACE_TEMPERATURE).len(),
        2
    );
    assert!(!titan_like_air(&air_of(climate(&triton))));
}

/// The temperature of the wet climate of `inputs` under `air`, at the
/// Bond `albedo` and the settled emissivity of `c`.
fn wet_temperature(inputs: &ClimateInputs, albedo: Fraction, c: &Climate, air: &Weights) -> f64 {
    use crate::climate::body::ClimateBody;
    use crate::climate::wet::wet_climate;
    let mut body = ClimateBody::new(inputs, Numerics::DEFAULT);
    let starlight = body.starlight(albedo);
    wet_climate(&mut body, starlight, air, *c.emissivity.value())
        .1
        .0
}

#[test]
#[ignore = "heavy: a bistable Earth settles in about a minute at opt-level 0 (the snowball branches), and the CO₂ bounds solve a wet climate sixty times"]
fn earth_has_its_climate() {
    use crate::climate::body::ClimateBody;
    use crate::climate::carbon::thermostat;
    let (earth, rot, _) = settled_of(&EARTH, EARTH_OBLIQUITY);
    let c = climate(&earth);
    let t = temperature(&earth);
    assert!(
        (t - EARTH_SURFACE.0).abs() <= EARTH_WINDOW.0,
        "{t} K, {c:?}"
    );
    assert_eq!(
        c.liquid.map(|l| *l.value()),
        Some(LiquidKind::Water),
        "{c:?}"
    );
    assert!(*c.regulated.value(), "{c:?}");
    assert_eq!(*c.global.state.value(), ClimateState::Temperate, "{c:?}");
    // The bound is on the CO₂'s partial pressure, the greenhouse the
    // column reads; the climate records its weight (#749).
    let weight = c.atmosphere.partial[&Gas::Co2].value().0;
    let co2 = air_of(c).partial_pressures().co2;
    println!("reference Earth: {t} K, thermostat CO₂ {weight} bar by weight, {co2} bar");
    assert!(co2 < EARTH_CO2_BOUND, "{co2} bar");
    assert!(
        (albedo(&earth) - EARTH_BOND).abs() <= EARTH_BOND_WINDOW,
        "{c:?}"
    );

    // The cloud cover the climate settles under.
    let inputs = ClimateInputs::of(&earth.bare, &rot, Bar(0.0))
        .unwrap()
        .unwrap();
    let air = air_of(c);
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let ice = body.ice(Kelvin(t), &air);
    let clouds = body.underneath(Kelvin(t), &air, ice).clouds.get();
    assert!(
        (clouds - EARTH_CLOUDS).abs() <= EARTH_CLOUDS_WINDOW,
        "{clouds}"
    );

    // Earth's measured air (Refs #659: `life` gives the reference Earth its
    // oxygen and solves its climate again on it, so that the reference
    // Earth reaches this air). 280 ppm under that air's albedo
    // gives 286 to 290 K, and the thermostat's CO₂ lies between the CO₂s
    // that give 286 and 290 K, all on that one air. Its O₂ holds the ozone
    // the reference air, without O₂, lacks (`ozone_column`, #705): its
    // Bond albedo is the climate's at the reference Earth's temperature,
    // with that ozone, its own dry gases and the reference Earth's
    // vapour and CO₂.
    // `co2` is a partial pressure, as the 280 ppm are; the air the
    // climate reads is its weights.
    let measured = |co2: f64| {
        PartialPressures {
            co2,
            ..EARTH_MEASURED_AIR
        }
        .weights()
    };
    let inputs = ClimateInputs {
        sources: inputs
            .sources
            .iter()
            .map(|light| Light {
                ozone: ozone_column(Bar(EARTH_MEASURED_AIR.o2), light.effective_temperature),
                ..*light
            })
            .collect(),
        ..inputs
    };
    let measured_air = Weights {
        h2o: air.h2o,
        co2: air.co2,
        ..measured(0.0)
    };
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let ice = body.ice(Kelvin(t), &measured_air);
    let albedo = body.derived_albedo(Kelvin(t), &measured_air, ice);
    println!(
        "measured air: Bond albedo {} (the reference Earth's {})",
        albedo.get(),
        c.global.bond_albedo.value().get()
    );
    let preindustrial = wet_temperature(&inputs, albedo, c, &measured(PREINDUSTRIAL_CO2.0));
    println!("measured air at 280 ppm: {preindustrial} K");
    assert!(
        (PREINDUSTRIAL_RANGE.0.0..=PREINDUSTRIAL_RANGE.1.0).contains(&preindustrial),
        "{preindustrial} K"
    );
    let co2_for = |target: f64| {
        let (mut low, mut high) = (CO2_BRACKET.0.ln(), CO2_BRACKET.1.ln());
        for _ in 0..CO2_STEPS {
            let mid = 0.5 * (low + high);
            if wet_temperature(&inputs, albedo, c, &measured(mid.exp())) < target {
                low = mid;
            } else {
                high = mid;
            }
        }
        (0.5 * (low + high)).exp()
    };
    let (cold, warm) = (
        co2_for(PREINDUSTRIAL_RANGE.0.0),
        co2_for(PREINDUSTRIAL_RANGE.1.0),
    );
    let on_measured_air = ClimateInputs {
        air: Weights {
            co2: inputs.air.co2,
            ..measured(0.0)
        },
        ..inputs.clone()
    };
    let mut body = ClimateBody::new(&on_measured_air, Numerics::DEFAULT);
    let starlight = body.starlight(albedo);
    let (kept, held, regulated) = thermostat(
        &mut body,
        starlight,
        &on_measured_air.air,
        *c.emissivity.value(),
    );
    assert!(regulated, "{held:?}");
    // Its CO₂'s partial pressure, as the bounds are.
    let kept = kept.partial_pressures().co2;
    assert!(
        (cold..=warm).contains(&kept),
        "{kept} outside {cold}..{warm}"
    );

    // Earth is bistable, with a share of its history frozen as dated.
    let snowball = c.snowball.as_ref().expect("Earth is bistable");
    let chance = snowball.chance.value().get();
    assert!(
        (EARTH_CHANCE.0..=EARTH_CHANCE.1).contains(&chance),
        "{chance}"
    );
}

#[test]
#[ignore = "heavy: two bistable-Earth solves, about two minutes at opt-level 0"]
fn earth_twice_is_the_same_earth() {
    // The rule "same planet, same answer": settling Earth twice from one
    // seed, on a clone of the trace and on the trace, gives the same
    // values and the same nodes.
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &EARTH);
    let rot = rotation(&mut trace, EARTH_OBLIQUITY, false);
    let mut copy = trace.clone();
    let first = settled_with(&t, &d, &rot, snowball(), &mut trace).unwrap();
    let second = settled_with(&t, &d, &rot, snowball(), &mut copy).unwrap();
    assert_eq!(first, second);
    assert_eq!(trace.len(), copy.len());
    assert!(first.climate.as_ref().unwrap().snowball.is_some());
}

#[test]
fn the_steam_world_line_records_its_causes() {
    let mut trace = Trace::new();
    let runaway = trace
        .leaf(Code::of("test.runaway"), true, Provenance::Input)
        .unwrap();
    // Source: the steam line is 10 times water's critical pressure,
    // 220.64 bar, so 300 bar is past it; 700 K is past the critical
    // 647.096 K (IAPWS 2007).
    let h2o = trace
        .leaf(Code::of("test.h2o"), Bar(300.0), Provenance::Input)
        .unwrap();
    let temperature = trace
        .leaf(
            Code::of("test.temperature"),
            Kelvin(700.0),
            Provenance::Input,
        )
        .unwrap();

    let hides = record_hides_surface(runaway, Some(h2o), temperature, &mut trace).unwrap();
    assert!(*hides.value());
    assert_eq!(
        trace.node(hides.node()).unwrap().code.as_str(),
        climate_codes::CLIMATE_HIDES_SURFACE
    );
    let mut from = derived_from(&trace, hides.node());
    from.sort();
    let mut expected = vec![runaway.node(), h2o.node(), temperature.node()];
    expected.sort();
    assert_eq!(from, expected);

    // No H₂O node: 0 bar, which hides nothing, from the other two.
    let bare = record_hides_surface(runaway, None, temperature, &mut trace).unwrap();
    assert!(!*bare.value());
    let mut from = derived_from(&trace, bare.node());
    from.sort();
    let mut expected = vec![runaway.node(), temperature.node()];
    expected.sort();
    assert_eq!(from, expected);
}

/// The one `planet.climate.boils` node of `trace`, false, and the settled
/// water's `boiled`, false and derived from it alone.
fn assert_one_false_verdict(settled: &Settled, trace: &Trace, name: &str) {
    let verdicts = nodes_of(trace, climate_codes::CLIMATE_BOILS);
    assert_eq!(verdicts.len(), 1, "{name}: {verdicts:?}");
    assert_eq!(verdicts[0].1, NodeValue::Flag(false), "{name}");
    let water = &settled.bare.surface.as_ref().unwrap().water;
    assert!(!*water.boiled.value(), "{name}");
    assert_eq!(
        trace.node(water.boiled.node()).unwrap().code.as_str(),
        codes::WATER_BOILED,
        "{name}"
    );
    assert_eq!(
        derived_from(trace, water.boiled.node()),
        [verdicts[0].0],
        "{name}"
    );
}

#[test]
fn a_runaway_by_light_does_not_boil() {
    // A wet Venus runs away under its light (Kopparapu et al. 2014): its
    // water is steam already, so the verdict is false and the light's
    // runaway stands.
    let (venus, _, trace) = settled_of(&WET_VENUS, NO_ICE_OBLIQUITY);
    assert_one_false_verdict(&venus, &trace, "wet Venus");
    let water = &venus.bare.surface.as_ref().unwrap().water;
    assert!(*water.runaway.value());
    let runaway = nodes_of(&trace, codes::WATER_RUNAWAY);
    assert_eq!(runaway.len(), 1, "{runaway:?}");
    assert_eq!(water.runaway.node(), runaway[0].0);
}

#[test]
fn a_dry_body_does_not_boil() {
    // Mercury has no water to boil: one run, one verdict, false.
    let (mercury, _, trace) = settled_of(&MERCURY, NO_ICE_OBLIQUITY);
    assert_one_false_verdict(&mercury, &trace, "Mercury");
    assert_eq!(
        nodes_of(&trace, climate_codes::CLIMATE_SURFACE_TEMPERATURE).len(),
        1
    );
}

#[test]
fn a_dry_steam_run_is_not_condensed() {
    // A steam run that kept no water has nothing to condense again: it
    // stands as it is, and no second run is judged.
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &WET_VENUS);
    let rot = rotation(&mut trace, NO_ICE_OBLIQUITY, false);
    let Ground::Formed(f) = formed(&t, &d, &mut trace).unwrap() else {
        panic!("a wet Venus has a surface");
    };
    let w = water(&f.trial, &f.body.exposed(), f.surface, &mut trace).unwrap();
    let mut steam = run(&f, w, &rot, SNOWBALL, &mut trace).unwrap();
    // Its air is not reducing: the air with its CO2 held back stands.
    assert!(steam.hold_back);
    let dry = trace
        .leaf(Code::of("test.dry"), Kilogram(0.0), Provenance::Imposed)
        .unwrap();
    steam.bare.surface.as_mut().unwrap().water.inventory = dry;
    let before = trace.len();
    let kept = after_boil(&f, steam.clone(), &rot, SNOWBALL, &mut trace).unwrap();
    assert_eq!(kept, steam);
    assert_eq!(trace.len(), before);
    assert!(nodes_of(&trace, climate_codes::CLIMATE_BOILS).is_empty());
}

/// Definition: the cool small planet, 0.2 M⊕ (legacy
/// `a_cool_small_planet_does_not_boil`).
pub(super) const SMALL_MASS: f64 = 0.2;

/// Definition: the XUV fluence of the thin-steam Venus, 1e14 J/m², a test
/// input about a hundred times under the Sun's at Venus (1.08e16): its
/// escape leaves about 180 bar of its 220 bar of steam, under the steam
/// world line ([`STEAM_WORLD_MIN_BAR`]) and over none.
const THIN_STEAM_FLUENCE: f64 = 1.0e14;

/// Definition: the H₂O of a hand-made climate past the steam world line,
/// 300 bar, over [`STEAM_WORLD_MIN_BAR`] (220.64 bar; a test input).
const PAST_LINE_H2O: Bar = Bar(300.0);

/// Definition: the temperature of a hand-made climate past the steam
/// world line, 700 K, over water's critical 647.096 K (IAPWS 2007; a test
/// input).
const PAST_LINE_T: Kelvin = Kelvin(700.0);

/// The wet Venus under [`THIN_STEAM_FLUENCE`], formed, and the rotation
/// it is settled under.
fn thin_steam_venus(trace: &mut Trace) -> (Trial, Drawn, Rotation) {
    let (t, d) = reference_trial(trace, &WET_VENUS);
    let t = with_fluence(trace, &t, THIN_STEAM_FLUENCE);
    let rot = rotation(trace, NO_ICE_OBLIQUITY, false);
    (t, d, rot)
}

/// Whether `body` has a `Steam` shell.
fn has_steam(body: &Body) -> bool {
    body.layers()
        .iter()
        .any(|s| *s.material.value() == Material::Steam)
}

#[test]
#[ignore = "heavy: a wet Venus settled, 7.1 s at opt-level 0, 0.3 s in release"]
fn thin_steam_over_rock_stays_a_runaway() {
    // Legacy `thin_steam_over_rock_stays_a_runaway_greenhouse`: a runaway
    // whose steam weighs less than water's critical pressure keeps a
    // visible surface (Pierrehumbert 2023 § 1): no envelope.
    let mut trace = Trace::new();
    let (t, d, rot) = thin_steam_venus(&mut trace);
    let s = settled_with(&t, &d, &rot, snowball(), &mut trace).unwrap();
    let surface = s.bare.surface.as_ref().unwrap();
    let h2o = *surface.atmosphere.partial[&Gas::H2o].value();
    assert!(h2o.0 > 0.0 && h2o < STEAM_WORLD_MIN_BAR, "{h2o:?}");
    assert!(*surface.water.runaway.value());
    let hides = s.hides_surface.expect("a body with a surface is judged");
    assert!(!*hides.value());
    assert_eq!(
        trace.node(hides.node()).unwrap().code.as_str(),
        climate_codes::CLIMATE_HIDES_SURFACE
    );
    // The body of its run: no steam envelope was built.
    assert!(!has_steam(&s.bare.body));
    assert!(nodes_of(&trace, codes::RADIUS_STEAM).is_empty());
}

#[test]
#[ignore = "heavy: a wet Venus run and its pass on the envelope, 7.1 s at opt-level 0, 0.3 s in release"]
fn a_steam_world_that_loses_its_steam_keeps_its_rock() {
    // Past the line on the kept climate, the loss on the inflated body
    // leaves steam under the line: the line read again says no, and no
    // envelope is built (study 26, the user's decision on SF-2).
    let mut trace = Trace::new();
    let (t, d, rot) = thin_steam_venus(&mut trace);
    let Ground::Formed(f) = formed(&t, &d, &mut trace).unwrap() else {
        panic!("a wet Venus has a surface");
    };
    let light = water(&f.trial, &f.body.exposed(), f.surface, &mut trace).unwrap();
    let mut kept = run(&f, light, &rot, SNOWBALL, &mut trace).unwrap();
    let h2o = trace
        .leaf(Code::of("test.h2o"), PAST_LINE_H2O, Provenance::Input)
        .unwrap();
    let temperature = trace
        .leaf(Code::of("test.temperature"), PAST_LINE_T, Provenance::Input)
        .unwrap();
    kept.climate.atmosphere.partial.insert(Gas::H2o, h2o);
    kept.climate.global.surface_temperature = temperature;
    let s = steam_world(&f, kept, Entry::Light, &mut trace).unwrap();
    let lines = nodes_of(&trace, climate_codes::CLIMATE_HIDES_SURFACE);
    assert_eq!(
        lines.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>(),
        [NodeValue::Flag(true), NodeValue::Flag(false)]
    );
    let hides = s.hides_surface.expect("judged");
    assert_eq!(hides.node(), lines[1].0);
    let h2o = *s.bare.surface.as_ref().unwrap().atmosphere.partial[&Gas::H2o].value();
    assert!(h2o < STEAM_WORLD_MIN_BAR, "{h2o:?}");
    assert!(!has_steam(&s.bare.body));
}

/// Definition: a water inventory of 0.7 Earth oceans, a test value
/// (the recorder reads only the inventory and the liquid kind).
const TEST_WATER: Kilogram = Kilogram(0.7 * OCEAN_MASS.0);

/// The radius and gravity nodes a sea share cites for its basins.
fn basin_nodes(trace: &mut Trace) -> [NodeId; 2] {
    ["test.radius", "test.gravity"].map(|code| {
        trace
            .leaf(Code::of(code), Kilogram(1.0), Provenance::Input)
            .unwrap()
            .node()
    })
}

#[test]
fn a_wet_surface_records_its_sea_share() {
    let mut trace = Trace::new();
    let leaf = |trace: &mut Trace, code: &'static str, kg: Kilogram| {
        trace.leaf(Code::of(code), kg, Provenance::Input).unwrap()
    };
    let flag = |trace: &mut Trace, code: &'static str| {
        trace
            .leaf(Code::of(code), false, Provenance::Input)
            .unwrap()
    };
    let water = timeline::Water {
        inventory: leaf(&mut trace, "test.inventory", TEST_WATER),
        runaway: flag(&mut trace, "test.runaway"),
        boiled: flag(&mut trace, "test.boiled"),
        ocean_share: None,
        can_be_liquid: None,
    };
    let liquid = trace
        .record(
            Code::of(climate_codes::SURFACE_LIQUID),
            LiquidKind::Water,
            &[water.inventory.node()],
        )
        .unwrap();
    let basins = basin_nodes(&mut trace);
    let sea = Sea::of(TEST_WATER, BASIN_OCEANS);
    let share = sea_share(&water, sea, Some(&liquid), None, basins, &mut trace)
        .unwrap()
        .expect("water is the liquid");
    assert_eq!(
        share.value().get(),
        ocean_fraction(TEST_WATER.0 / OCEAN_MASS.0, BASIN_OCEANS).get()
    );
    let mut from = derived_from(&trace, share.node());
    from.sort();
    let mut expected = vec![water.inventory.node(), liquid.node()];
    expected.extend(basins);
    expected.sort();
    assert_eq!(from, expected);
    assert_eq!(
        trace.node(share.node()).unwrap().code.as_str(),
        climate_codes::SURFACE_OCEAN_SHARE
    );

    // A sea of another liquid has no sea share.
    let methane = trace
        .record(
            Code::of(climate_codes::SURFACE_LIQUID),
            LiquidKind::Hydrocarbons,
            &[water.inventory.node()],
        )
        .unwrap();
    assert!(
        sea_share(&water, sea, Some(&methane), None, basins, &mut trace)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_frozen_sea_keeps_its_ocean_share() {
    let mut trace = Trace::new();
    let leaf = |trace: &mut Trace, code: &'static str, kg: Kilogram| {
        trace.leaf(Code::of(code), kg, Provenance::Input).unwrap()
    };
    let flag = |trace: &mut Trace, code: &'static str| {
        trace
            .leaf(Code::of(code), false, Provenance::Input)
            .unwrap()
    };
    let water = timeline::Water {
        inventory: leaf(&mut trace, "test.inventory", TEST_WATER),
        runaway: flag(&mut trace, "test.runaway"),
        boiled: flag(&mut trace, "test.boiled"),
        ocean_share: None,
        can_be_liquid: None,
    };
    let frozen = trace
        .leaf(Code::of("test.frozen-over"), true, Provenance::Input)
        .unwrap();
    let basins = basin_nodes(&mut trace);
    let sea = Sea::of(TEST_WATER, BASIN_OCEANS);
    let share = sea_share(&water, sea, None, Some(&frozen), basins, &mut trace)
        .unwrap()
        .expect("a frozen water sea has a share");
    assert_eq!(
        share.value().get(),
        ocean_fraction(TEST_WATER.0 / OCEAN_MASS.0, BASIN_OCEANS).get()
    );
    let mut from = derived_from(&trace, share.node());
    from.sort();
    let mut expected = vec![water.inventory.node(), water.runaway.node(), frozen.node()];
    expected.extend(basins);
    expected.sort();
    assert_eq!(from, expected);
    assert_eq!(
        trace.node(share.node()).unwrap().code.as_str(),
        climate_codes::SURFACE_OCEAN_SHARE
    );
    // Another liquid is no frozen water sea, whatever `frozen` says.
    let methane = trace
        .record(
            Code::of(climate_codes::SURFACE_LIQUID),
            LiquidKind::Hydrocarbons,
            &[water.inventory.node()],
        )
        .unwrap();
    assert!(
        sea_share(
            &water,
            sea,
            Some(&methane),
            Some(&frozen),
            basins,
            &mut trace
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn a_surface_without_liquid_has_no_sea_share() {
    let (mut venus, _, mut trace) = settled_of(&VENUS, NO_ICE_OBLIQUITY);
    assert!(climate(&venus).liquid.is_none());
    let water = venus.bare.surface.take().unwrap().water;
    let basins = basin_nodes(&mut trace);
    assert!(
        sea_share(
            &water,
            Sea::of(*water.inventory.value(), BASIN_OCEANS),
            None,
            None,
            basins,
            &mut trace
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn a_surface_within_the_published_profiles_is_marked_so() {
    // Venus's surface lies under Turbet et al. 2020's hottest steam
    // profile, 4300 K (`science::steam::PUBLISHED_SURFACE_TOP`): its
    // node says so, from the surface temperature alone.
    let (venus, _, trace) = settled_of(&VENUS, NO_ICE_OBLIQUITY);
    let c = climate(&venus);
    assert!(!*c.past_published.value(), "{c:?}");
    assert_eq!(
        trace.node(c.past_published.node()).unwrap().code.as_str(),
        climate_codes::CLIMATE_PAST_PUBLISHED_PROFILES
    );
    assert_eq!(
        derived_from(&trace, c.past_published.node()),
        vec![c.global.surface_temperature.node()]
    );
}
