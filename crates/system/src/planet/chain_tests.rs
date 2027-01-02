//! Tier 1: the chain behind `Chain` and `model`, on cheap trials: the
//! same trial gives the same answer on both paths, an eccentric placement
//! is modelled on its own orbit, a giant has no surface, an asked
//! obliquity and an asked composition reach both paths, the state holds
//! what the chain recorded. Tier 3: every state is finite on extreme
//! inputs, an asked earth-like has a surface at 1 au.

use super::bare::{Ground, formed};
use super::chain::{
    Chained, Spun, can_be_liquid, chain_with, seasonal_fluxes, state_of, water_runs,
};
use super::draws::{Drawn, draw};
use super::enveloped::Body;
use super::ice_shell::frozen;
use super::interior::Water;
use super::settled_tests::nodes_of;
use super::tests::{HOT_ORBIT_AU, VENUS, jupiter_at, neptune_at, reference_trial, trial};
use super::{Chain, KeptChain, class_of, class_read, classified, group_of, model};
use crate::Classify;
use crate::archetype::{self, ArchetypeId};
use crate::climate::fixture::rotation;
use crate::draw::same_group;
use crate::sources::{light, sources};
use crate::spin;
use crate::star::star;
use crate::{Formation, Placement, SystemError, Trial, TrialOutcome};
use science::classes::basin_capacity_oceans;
use science::constants::{MARS_SURFACE_PRESSURE, TITAN_SURFACE_PRESSURE};
use science::habitable::OCEAN_MASS;
use science::heat::TidalKind;
use science::surface::{icy_albedo, ocean_fraction};
use science::units::{
    AstronomicalUnit, Bar, Day, Degree, Dex, EarthMass, EarthRadius, Fraction, Gyr, Metre,
    SolarMass,
};
use timeline::{
    Biosphere, ClimateState, Code, ContractError, Designation, Layer, Orbit, Origin, PlanetClass,
    PlanetState, Provenance, Renewal, Seed, Spin, SpinState, SystemNumber, TargetOutcome, Trace,
};

/// Definition: the seed of the hot rocky trial, chosen once.
const HOT_SEED: u64 = 11;

/// Definition: the seed of the cold rocky trial, chosen once.
const COLD_SEED: u64 = 16;

/// Definition: the seed of the giant trial, chosen once.
const GIANT_SEED: u64 = 13;

/// Definition: the orbit of the cold rocky trial, 5 au (beyond the ice
/// line of the trial's Sun-like source, 2.7 au).
const COLD_AU: f64 = 5.0;

/// Definition: the mass of the hot rocky trial, 1 Earth mass.
const ROCKY_MASS: f64 = 1.0;

/// Definition: the mass of the cold rocky trial, 0.3 Earth masses (an
/// ice world that settles in about a second at opt-level 0).
const COLD_MASS: f64 = 0.3;

/// Definition: the giant trial, 318 Earth masses at 5.2 au (Jupiter's).
const GIANT: (f64, f64) = (318.0, 5.2);

/// Definition: the eccentricity of the eccentric placement, 0.3.
const ECCENTRICITY: f64 = 0.3;

/// Definition: Neptune's distance, 30 au, for `neptune_at`.
const NEPTUNE_AU: f64 = 30.0;

/// Definition: any snowball and life draw for the tests that pass them,
/// 0.5 (the planets they run on are not bistable and have no water).
const HALF: f64 = 0.5;

/// [`HALF`] as a drawn snowball draw.
pub(crate) const SNOWBALL: (f64, Provenance) = (HALF, Provenance::Drawn);

/// Definition: the first survey number, 10 000, for the tests'
/// designations.
const SYSTEM: u32 = 10_000;

/// The placement of `trial` as the draw builds it from the outcome of its
/// class (`draw_with`): the spin drawn from the trial seed with the
/// outcome's class and radius, and the trial's archetype.
fn placed(trial: &Trial, outcome: &TrialOutcome, trace: &mut Trace) -> Placement {
    placed_with(trial, outcome, None, trace)
}

/// [`placed`], carrying `chain` (adopted) as the draw does: the spin
/// reuses the chain's obliquity node.
fn placed_with(
    trial: &Trial,
    outcome: &TrialOutcome,
    chain: Option<KeptChain>,
    trace: &mut Trace,
) -> Placement {
    let archetype = trial.archetype.as_ref().and_then(archetype::placement);
    let spin = crate::draw::placed_spin(
        outcome.class,
        trial,
        outcome.radius,
        archetype,
        chain.as_ref(),
        trace,
    )
    .unwrap();
    Placement {
        designation: Designation::planet(SystemNumber::new(SYSTEM).unwrap(), 0).unwrap(),
        seed: trial.seed.derive("body"),
        spin,
        trial: trial.clone(),
        chain,
    }
}

/// The class, radius and density of `state`, with the `formation` the
/// state does not publish.
fn outcome_of(state: &PlanetState, formation: Formation) -> TrialOutcome {
    TrialOutcome {
        class: *state.class.value(),
        radius: *state.bulk.radius.value(),
        mean_density: *state.bulk.mean_density.value(),
        formation,
    }
}

/// A trial fixture at a distance, au.
type Fixture = fn(&mut Trace, f64) -> (Trial, Drawn);

/// K1, same trial, same answer: `class_read` on the circular trial of
/// `mass` at `au` from `seed`, then `model` on the placement the draw
/// would build from it, give the same class, radius and density, and, for
/// a planet with a surface (`rocky`), the same obliquity bit for bit, the
/// model's climate reading the placement's node itself; a giant reads
/// none.
fn the_same_trial_gives_the_same_answer(seed: u64, mass: f64, au: f64, rocky: bool) {
    let mut trace = Trace::new();
    let t = trial(&mut trace, seed, mass, au, 0.0);
    let read = class_read(&t, &trace).unwrap();
    let placement = placed(&t, &read.outcome, &mut trace);
    let state = model(&placement, &mut trace).unwrap();
    // Equal, not close: the same draws on the same trial. The formation
    // is not in the published state, so it is the read's own here.
    assert_eq!(outcome_of(&state, read.outcome.formation), read.outcome);
    assert_eq!(state.surface.is_some(), rocky, "{:?}", read.outcome);
    if rocky {
        let obliquity = read.obliquity.expect("a surface");
        assert_eq!(
            obliquity.0.to_bits(),
            placement.spin.obliquity.value().0.to_bits()
        );
        let surface = state.surface.as_ref().unwrap();
        let temperature = surface.climate.surface_temperature.node();
        let reads = super::tests::ancestry(&trace, temperature);
        assert!(reads.contains(&placement.spin.obliquity.node()));
    } else {
        assert!(spin::is_giant(read.outcome.class), "{:?}", read.outcome);
        assert_eq!(read.obliquity, None);
    }
}

#[test]
fn the_same_hot_trial_gives_the_same_answer() {
    the_same_trial_gives_the_same_answer(HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU, true);
}

#[test]
fn the_same_cold_trial_gives_the_same_answer() {
    the_same_trial_gives_the_same_answer(COLD_SEED, COLD_MASS, COLD_AU, true);
}

#[test]
fn the_same_giant_trial_gives_the_same_answer() {
    the_same_trial_gives_the_same_answer(GIANT_SEED, GIANT.0, GIANT.1, false);
}

/// A trial of `mass` at `au` and eccentricity `e` around a drawn Sun, its
/// sources at that eccentricity (`draw/place.rs`, `sources`), its period
/// the circular one's (Kepler, not read here).
fn sun_trial(trace: &mut Trace, seed: u64, mass: f64, au: f64, e: f64) -> Trial {
    let sun = star(
        Some(SolarMass(1.0)),
        crate::star::CLASSES,
        Some(Dex(0.0)),
        Some(Gyr(4.5673)),
        Seed::new(seed),
        trace,
    )
    .unwrap();
    let light = light(&sun).unwrap();
    let input = |trace: &mut Trace, code: &'static str, value| {
        trace
            .leaf(Code::of(code), value, Provenance::Input)
            .unwrap()
    };
    let a = input(trace, "test.a", AstronomicalUnit(au));
    let e = trace
        .leaf(
            Code::of("test.e"),
            Fraction::new(e).unwrap(),
            Provenance::Input,
        )
        .unwrap();
    let sources = sources(&sun, &light, &a, &e, trace).unwrap();
    let lit_sources = sources;
    let lit_sources_mass = lit_sources.primary().mass;
    Trial {
        seed: Seed::new(seed),
        mass: trace
            .leaf(Code::of("test.mass"), EarthMass(mass), Provenance::Input)
            .unwrap(),
        orbit: Orbit {
            semi_major_axis: a,
            eccentricity: e,
            period: trace
                .leaf(
                    Code::of("test.period"),
                    Day(365.25 * au.powf(1.5)),
                    Provenance::Input,
                )
                .unwrap(),
            perihelion_longitude: trace
                .leaf(
                    Code::of("test.varpi"),
                    science::units::Degree(0.0),
                    Provenance::Input,
                )
                .unwrap(),
            inclination: trace
                .leaf(
                    Code::of("test.inclination"),
                    science::units::Degree(0.0),
                    Provenance::Input,
                )
                .unwrap(),
            host: timeline::BodyPath::Star,
        },
        received: crate::planet::Received::of(&lit_sources, trace).unwrap(),
        sources: lit_sources,
        age: sun.age,
        metallicity: sun.state.metallicity,
        ice_line: trace
            .leaf(
                Code::of("test.ice-line"),
                AstronomicalUnit(2.7),
                Provenance::Input,
            )
            .unwrap(),
        archetype: None,
        host_mass: lit_sources_mass,
        heliocentric: None,
        host_radius: None,
        laplace: None,
        chondritic: None,
        resonance: None,
        locked: false,
    }
}

#[test]
fn an_eccentric_placement_is_modelled_on_its_own_orbit() {
    let mut trace = Trace::new();
    let circular = sun_trial(&mut trace, COLD_SEED, COLD_MASS, COLD_AU, 0.0);
    let eccentric = sun_trial(&mut trace, COLD_SEED, COLD_MASS, COLD_AU, ECCENTRICITY);
    let outcome = class_of(&circular, &trace).unwrap();
    let placement = placed(&eccentric, &outcome, &mut trace);
    let state = model(&placement, &mut trace).unwrap();
    state.validate().unwrap();
    assert!(state.surface.is_some(), "{:?}", state.class.value());
    assert_eq!(state.orbit, eccentric.orbit);
    assert_eq!(
        state.orbit.eccentricity.value().get(),
        ECCENTRICITY,
        "the eccentric orbit"
    );
    let flux = |t: &Trial| t.sources.primary().flux.value().0;
    assert_eq!(state.sources, eccentric.sources);
    assert!(
        state.sources.primary().flux.value().0 > flux(&circular),
        "the mean flux of an eccentric orbit is higher"
    );
}

#[test]
fn a_giant_is_modelled_without_a_surface() {
    let giants: [Fixture; 2] = [jupiter_at, |trace, _| neptune_at(trace, NEPTUNE_AU)];
    for at in giants {
        let mut trace = Trace::new();
        let (t, drawn) = at(&mut trace, GIANT.1);
        let chained = chain_with(&t, &drawn, Spun::Trial, SNOWBALL, HALF, &mut trace).unwrap();
        assert_eq!(chained.rotation, None, "no spin call without a surface");
        let class = *chained.class.value();
        let radius = *chained.living.settled.bare.body.bulk().radius.value();
        let shells: Vec<_> = chained
            .living
            .settled
            .bare
            .body
            .layers()
            .iter()
            .map(|shell| {
                (
                    [
                        shell.outer_radius.node(),
                        shell.mass.node(),
                        shell.material.node(),
                        shell.state.node(),
                    ],
                    shell.phase.map(|phase| phase.node()),
                )
            })
            .collect();
        let outcome = TrialOutcome {
            class,
            radius,
            mean_density: *chained.living.settled.bare.body.bulk().mean_density.value(),
            formation: chained.living.settled.bare.formation,
        };
        let placement = placed(&t, &outcome, &mut trace);
        let state = state_of(&placement, chained, &mut trace).unwrap();
        assert!(state.surface.is_none(), "{class:?}");
        state.validate().unwrap();
        let layers: Vec<_> = state
            .interior
            .layers
            .iter()
            .map(|layer| {
                assert_eq!(layer.transport, None);
                (
                    [
                        layer.outer_radius.node(),
                        layer.mass.node(),
                        layer.material.node(),
                        layer.state.node(),
                    ],
                    layer.phase.map(|phase| phase.node()),
                )
            })
            .collect();
        assert_eq!(layers, shells, "the body's own nodes");
        assert!(state.interior.samples.value().0.is_empty());
        assert_eq!(
            trace.node(state.interior.samples.node()).unwrap().origin,
            Origin::Leaf(Provenance::Imposed)
        );
    }
}

/// Definition: the earth-like trial, 1 Earth mass at 1 au (the
/// archetype's mass and its one Earth flux round the trial's Sun-like
/// source).
const EARTH_LIKE: (f64, f64) = (1.0, 1.0);

/// The earth-like trial of `mass` Earth masses at `au`, and the same trial
/// unasked.
fn earth_like_at(trace: &mut Trace, mass: f64, au: f64) -> (Trial, Trial) {
    let free = trial(trace, HOT_SEED, mass, au, 0.0);
    let t = Trial {
        archetype: Some(ArchetypeId(Code::of("earth-like"))),
        ..free.clone()
    };
    (t, free)
}

/// Asserts that `drawn` holds the composition earth-like imposes, as
/// input leaves.
fn assert_asked(trace: &Trace, drawn: &Drawn) {
    let asked = archetype::composition(&ArchetypeId(Code::of("earth-like")))
        .expect("earth-like asks a composition");
    for (leaf, value) in [
        (drawn.core_mass_fraction, asked.core_mass_fraction),
        (drawn.water_fraction, asked.water_fraction.map(|w| w.0)),
        (drawn.envelope_fraction, asked.envelope_fraction),
    ] {
        assert_eq!(Some(leaf.value().get()), value, "{leaf:?}");
        assert_eq!(
            trace.node(leaf.node()).unwrap().origin,
            Origin::Leaf(Provenance::Input),
            "{leaf:?}"
        );
    }
    let migrated = drawn.migrated.expect("inside the ice line");
    assert!(!*migrated.value());
    assert_eq!(
        trace.node(migrated.node()).unwrap().origin,
        Origin::Leaf(Provenance::Input)
    );
}

/// `class_of`'s path and `model`'s on the asked trial `t`: the same
/// composition, so a surface on both (a body without an envelope has
/// one, by the class's table) and the same class.
fn assert_both_paths(trace: &mut Trace, t: &Trial) {
    let read = class_read(t, trace).unwrap();
    assert!(read.obliquity.is_some(), "{read:?}");
    let placement = placed(t, &read.outcome, trace);
    let state = model(&placement, trace).unwrap();
    assert!(state.surface.is_some(), "{:?}", state.class);
    assert_eq!(state.envelope_fraction.value().get(), 0.0);
    assert_eq!(
        trace.node(state.envelope_fraction.node()).unwrap().origin,
        Origin::Leaf(Provenance::Input)
    );
    assert_eq!(*state.class.value(), read.outcome.class);
}

#[test]
fn an_asked_composition_reaches_the_draw() {
    // At 1 M_E and 1 au: the draws give way to the archetype's inputs,
    // and the ground keeps a surface.
    let (mass, au) = EARTH_LIKE;
    let mut trace = Trace::new();
    let (t, free) = earth_like_at(&mut trace, mass, au);
    // Unasked, the envelope is drawn: Lammer's grid at 1 M_E starts
    // above 0.
    let unasked = draw(free.seed, &free, &mut trace).unwrap();
    assert!(unasked.envelope_fraction.value().get() > 0.0);
    let drawn = draw(t.seed, &t, &mut trace).unwrap();
    assert_asked(&trace, &drawn);
    assert!(matches!(
        formed(&t, &drawn, &mut trace).unwrap(),
        Ground::Formed(_)
    ));
}

#[test]
fn an_asked_moon_draws_its_water_in_its_range() {
    // Europa's ice share is a range (#1095): drawn in it from the asked
    // seed, while its pinned U and Th stay an input.
    let mut trace = Trace::new();
    let t = sun_trial(&mut trace, COLD_SEED, 0.008, 5.2, 0.0);
    let moon = Trial {
        archetype: Some(ArchetypeId(Code::of("europa-like"))),
        heliocentric: Some(t.orbit.clone()),
        host_radius: None,
        laplace: None,
        chondritic: None,
        resonance: None,
        locked: false,
        ..t
    };
    let drawn = draw(moon.seed, &moon, &mut trace).unwrap();
    let origin = |node| trace.node(node).unwrap().origin.clone();
    let water = drawn.water_fraction.value().get();
    assert!((0.06..=0.10).contains(&water), "{water}");
    assert_eq!(
        origin(drawn.water_fraction.node()),
        Origin::Leaf(Provenance::Drawn)
    );
    assert_eq!(drawn.radiogenic_abundance.value().0, 0.0);
    assert_eq!(
        origin(drawn.radiogenic_abundance.node()),
        Origin::Leaf(Provenance::Input)
    );
}

#[test]
#[ignore = "heavy: a bistable Earth solved on both paths, 160 s at opt-level 0"]
fn an_asked_earth_like_has_a_surface_at_one_au() {
    let (mass, au) = EARTH_LIKE;
    let mut trace = Trace::new();
    let (t, _) = earth_like_at(&mut trace, mass, au);
    assert_both_paths(&mut trace, &t);
}

#[test]
fn the_planet_state_holds_the_chain() {
    let mut trace = Trace::new();
    let (t, drawn) = reference_trial(&mut trace, &VENUS);
    let rot = rotation(&mut trace, science::units::Degree(0.0), false);
    let spin = timeline::Spin {
        rotation_period: trace
            .leaf(Code::of("test.rotation"), Day(243.0), Provenance::Input)
            .unwrap(),
        obliquity: rot.obliquity,

        state: trace
            .leaf(
                Code::of("test.spin-state"),
                timeline::SpinState::Free,
                Provenance::Input,
            )
            .unwrap(),
    };
    let chained: Chained =
        chain_with(&t, &drawn, Spun::Placed(&spin), SNOWBALL, HALF, &mut trace).unwrap();
    let settled_water = chained
        .living
        .settled
        .bare
        .surface
        .as_ref()
        .unwrap()
        .water
        .clone();
    let climate = chained.living.settled.climate.clone().unwrap();
    let placement = Placement {
        designation: Designation::planet(SystemNumber::new(SYSTEM).unwrap(), 1).unwrap(),
        seed: t.seed,
        spin,
        trial: t,
        chain: None,
    };
    let mut state = state_of(&placement, chained, &mut trace).unwrap();
    state.validate().unwrap();
    assert_eq!(*state.class.value(), PlanetClass::RunawayGreenhouse);
    assert!(state.targets.is_empty());
    let surface = state.surface.as_ref().expect("Venus has a surface");
    assert_eq!(surface.water, settled_water);
    assert_eq!(surface.liquid, None);
    assert_eq!(*surface.life.value(), Biosphere::Lifeless);
    // Venus is episodic (plates' mass, its water run away): one unit
    // drawn within Venus's 0.3 to 0.8 Ga (`science::surface_age`, #982).
    let [unit] = surface.terrain.units.as_slice() else {
        panic!("{:?}", surface.terrain);
    };
    assert_eq!(*unit.renewal.value(), Renewal::Episodic);
    assert!((0.3..=0.8).contains(&unit.age.value().0), "{:?}", unit.age);
    assert_eq!(unit.share.value().get(), 1.0);
    assert_eq!(surface.atmosphere.as_ref(), Some(&climate.atmosphere));
    assert_eq!(surface.climate, climate.global);
    trace.freeze(&mut state).unwrap();
}

/// The path of the first number of `value` that is not finite. serde_json
/// writes a non-finite `f64` as `null`, so a `null` counts as one, except
/// for the fields that are an `Option` of the contract. Ported from
/// `legacy-final:crates/mapgen/src/planet/classify.rs` (`not_finite`,
/// `first_bad`, l.1171-1190), without legacy's sign test: the rewrite's
/// states hold signed values (a metallicity, a perihelion longitude).
fn first_bad(value: &serde_json::Value, path: &str, key: &str) -> Option<String> {
    /// Definition: the `Option` fields of `PlanetState` and its parts
    /// (`ocean_share` and `zonal` since engine 6: a dry body has no sea,
    /// a tidally locked rotator or a profile out of its domain no zonal
    /// climate, #1145).
    /// `phase` since engine 13: a layer without an equation of state
    /// (steam, an envelope, a giant's core) has none.
    /// `wind_profile` since engine 127: only an enveloped planet that is no
    /// gas giant has one. `storms` since engine 131: only a gas giant has them.
    const OPTIONAL: [&str; 10] = [
        "surface",
        "atmosphere",
        "liquid",
        "transport",
        "phase",
        "fusion_share",
        "ocean_share",
        "zonal",
        "wind_profile",
        "storms",
    ];
    match value {
        serde_json::Value::Number(n) => {
            let x = n.as_f64().unwrap();
            (!x.is_finite()).then(|| format!("{path}: {x}"))
        }
        serde_json::Value::Null if !OPTIONAL.contains(&key) => Some(format!("{path}: null")),
        serde_json::Value::Array(a) => a
            .iter()
            .enumerate()
            .find_map(|(i, v)| first_bad(v, &format!("{path}/{i}"), key)),
        serde_json::Value::Object(o) => o
            .iter()
            .find_map(|(k, v)| first_bad(v, &format!("{path}/{k}"), k)),
        _ => None,
    }
}

#[test]
fn a_layer_without_a_phase_is_not_a_bad_value() {
    let state = serde_json::json!({"interior": {"layers": [{"phase": null}]}});
    assert_eq!(first_bad(&state, "", ""), None);
}

/// Definition: the plate-less frozen water body of the extreme trials
/// (#796): 0.01 Earth masses under a thousandth of Earth's flux at
/// 0.5 Gyr, which keeps about ten Earth oceans frozen at about 38 K.
const PLATELESS_ICE: (f64, f64, f64) = (0.01, 1e-3, 0.5);

#[test]
#[ignore = "heavy: one extreme trial through the chain and the model, 0.3 s in release; tier 1 is at its budget"]
fn a_plateless_frozen_sea_keeps_its_ocean_share() {
    // A body without plates is labelled temperate however cold it is
    // (`branches::solve_with`); its water, frozen over, is still a sea
    // (#794): the share counts it, whatever the label.
    let (mass, flux, age) = PLATELESS_ICE;
    let mut trace = Trace::new();
    let mut t = trial(&mut trace, HOT_SEED, mass, flux.sqrt().recip(), 0.0);
    t.age = trace
        .leaf(Code::of("test.age"), Gyr(age), Provenance::Input)
        .unwrap();
    let outcome = class_of(&t, &trace).unwrap();
    let placement = placed(&t, &outcome, &mut trace);
    let state = model(&placement, &mut trace).unwrap();
    let surface = state.surface.as_ref().expect("a surface");
    let water = &surface.water;
    assert!(!*water.runaway.value() && water.inventory.value().0 > 0.0);
    assert!(surface.liquid.is_none(), "{:?}", surface.liquid);
    assert_eq!(*surface.climate.state.value(), ClimateState::Temperate);
    let share = water.ocean_share.expect("a frozen sea has a share");
    assert_eq!(
        share.value().get(),
        ocean_fraction(
            water.inventory.value().0 / OCEAN_MASS.0,
            basin_capacity_oceans(
                *state.bulk.radius.value(),
                *state.bulk.surface_gravity.value()
            )
        )
        .get()
    );
}

#[test]
fn the_finiteness_check_sees_null() {
    let json = serde_json::json!({"surface": null, "a": [1.0, {"b": null}]});
    assert_eq!(first_bad(&json, "", ""), Some("/a/1/b: null".to_owned()));
    let fine = serde_json::json!({"surface": null, "a": [1.0, -2.0]});
    assert_eq!(first_bad(&fine, "", ""), None);
}

/// Definition: the extreme masses of legacy's test, Earth masses, and a
/// mass just below `GAS_GIANT_MIN_MASS` (30 M⊕, #1108).
const EXTREME_MASSES: [f64; 3] = [0.01, 20.0, 29.9];

/// Definition: the extreme fluxes of legacy's test, Earth fluxes.
const EXTREME_FLUXES: [f64; 2] = [1e-3, 1e4];

/// Definition: the extreme ages of legacy's test, Gyr.
const EXTREME_AGES: [f64; 2] = [0.5, 13.0];

#[test]
#[ignore = "heavy: the whole chain on twelve extreme trials (Review Focus 4)"]
fn every_planet_state_is_finite_on_extreme_inputs() {
    for mass in EXTREME_MASSES {
        for flux in EXTREME_FLUXES {
            for age in EXTREME_AGES {
                let what = format!("{mass} M_E, {flux} S_E, {age} Gyr");
                let mut trace = Trace::new();
                let mut t = trial(&mut trace, HOT_SEED, mass, flux.sqrt().recip(), 0.0);
                t.age = trace
                    .leaf(Code::of("test.age"), Gyr(age), Provenance::Input)
                    .unwrap();
                let outcome = match class_of(&t, &trace) {
                    Ok(outcome) => outcome,
                    Err(SystemError::Planet(error)) => {
                        println!("{what}: {error}");
                        continue;
                    }
                    Err(error) => panic!("{what}: {error}"),
                };
                let placement = placed(&t, &outcome, &mut trace);
                let state = model(&placement, &mut trace).unwrap_or_else(|e| panic!("{what}: {e}"));
                let json = serde_json::to_value(&state).unwrap();
                assert_eq!(first_bad(&json, "", ""), None, "{what}");
                println!("{what}: {:?}", state.class.value());
            }
        }
    }
}

/// The JSON of `state` with every node id removed: its values alone.
fn values_of(state: &PlanetState) -> serde_json::Value {
    fn strip(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(map) => {
                map.remove("node");
                map.values_mut().for_each(strip);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut value = serde_json::to_value(state).unwrap();
    strip(&mut value);
    value
}

/// The nodes `state` holds and their sources, as `(code, value,
/// provenance)` text, sorted: the graph without its ids.
fn graph_of(trace: &Trace, state: &PlanetState) -> Vec<String> {
    let mut state = state.clone();
    let graph = trace.freeze(&mut state).unwrap();
    let mut nodes: Vec<String> = graph
        .nodes
        .iter()
        .map(|node| {
            let origin = match &node.origin {
                Origin::Derived { from } => {
                    let mut sources: Vec<String> = from
                        .iter()
                        .map(|&id| {
                            let source = graph.node(id).unwrap();
                            format!("{:?} {:?}", source.code, source.value)
                        })
                        .collect();
                    sources.sort();
                    format!("derived from {sources:?}")
                }
                leaf => format!("{leaf:?}"),
            };
            format!("{:?} {:?} {origin}", node.code, node.value)
        })
        .collect();
    nodes.sort();
    nodes
}

/// The chain run once by `classified` and adopted, then reused by
/// `model`, gives the state the chain run by `model` itself gives: the
/// same values bit for bit, and the same causes up to their ids.
fn model_reuses_an_adopted_chain_on(seed: u64, mass: f64, au: f64) {
    let mut trace_a = Trace::new();
    let t = trial(&mut trace_a, seed, mass, au, 0.0);
    let classified = classified(&t, &trace_a).unwrap();
    let mut chain = classified
        .chain
        .expect("the planet chain carries its chain");
    chain.adopt_into(&mut trace_a).unwrap();
    let placement = placed_with(&t, &classified.outcome, Some(chain), &mut trace_a);
    let reused = model(&placement, &mut trace_a).unwrap();

    let mut trace_b = Trace::new();
    let t = trial(&mut trace_b, seed, mass, au, 0.0);
    let read = class_read(&t, &trace_b).unwrap();
    let placement = placed(&t, &read.outcome, &mut trace_b);
    let run = model(&placement, &mut trace_b).unwrap();

    assert_eq!(values_of(&reused), values_of(&run));
    assert_eq!(graph_of(&trace_a, &reused), graph_of(&trace_b, &run));
}

#[test]
#[ignore = "heavy: the hot trial solved on both paths, 16 s in CI at opt-level 0; the cold trial keeps the reuse in tier 1"]
fn model_reuses_an_adopted_chain_hot() {
    model_reuses_an_adopted_chain_on(HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU);
}

#[test]
fn model_reuses_an_adopted_chain_cold() {
    model_reuses_an_adopted_chain_on(COLD_SEED, COLD_MASS, COLD_AU);
}

#[test]
fn model_refuses_a_chain_never_adopted() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU, 0.0);
    let classified = classified(&t, &trace).unwrap();
    let placement = placed_with(&t, &classified.outcome, None, &mut trace);
    let placement = Placement {
        chain: classified.chain,
        ..placement
    };
    assert!(matches!(
        model(&placement, &mut trace),
        Err(SystemError::ChainNeverAdopted)
    ));
}

#[test]
fn adopting_twice_is_refused() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU, 0.0);
    let mut chain = classified(&t, &trace).unwrap().chain.unwrap();
    chain.adopt_into(&mut trace).unwrap();
    let len = trace.len();
    assert!(matches!(
        chain.adopt_into(&mut trace),
        Err(SystemError::ChainAdoptedTwice)
    ));
    assert_eq!(trace.len(), len);
}

/// A chain whose adoption was refused (the trace grew since its scratch
/// copy) is not adopted: its node ids belong to no trace, so the model
/// refuses it, and so does a second adoption.
#[test]
fn a_refused_adoption_leaves_the_chain_unadopted() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU, 0.0);
    let classified = classified(&t, &trace).unwrap();
    let placement = placed_with(&t, &classified.outcome, None, &mut trace);
    let mut chain = classified.chain.unwrap();
    let len = trace.len();
    assert!(matches!(
        chain.adopt_into(&mut trace),
        Err(SystemError::Contract(ContractError::NotAPrefix { .. }))
    ));
    assert_eq!(trace.len(), len);
    assert!(matches!(
        chain.adopt_into(&mut trace),
        Err(SystemError::ChainNeverAdopted)
    ));
    let placement = Placement {
        chain: Some(chain),
        ..placement
    };
    assert!(matches!(
        model(&placement, &mut trace),
        Err(SystemError::ChainNeverAdopted)
    ));
}

/// `planet::Chain` is the two steps, `group_of` then `classified` with
/// its chain; `class_read` and `class_of` are `classified` without it.
#[test]
fn class_read_is_classified_without_its_chain() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, HOT_SEED, ROCKY_MASS, HOT_ORBIT_AU, 0.0);
    assert_eq!(
        Chain.group(&t, &trace).unwrap(),
        group_of(&t, &trace).unwrap()
    );
    let read = class_read(&t, &trace).unwrap();
    let classified = Chain.classify(&t, &trace).unwrap();
    let chain = classified.chain.unwrap();
    assert_eq!(read.outcome, classified.outcome);
    assert_eq!(
        read.obliquity.map(|o| o.0.to_bits()),
        chain.spin().map(|s| s.obliquity.value().0.to_bits())
    );
    assert_eq!(class_of(&t, &trace).unwrap(), read.outcome);
}

/// `group_of` reads, before any climate, what the draw needs of a trial:
/// the group of the class the full chain gives, and the same radius and
/// density (a planet that is not a steam world keeps its formed body); a
/// planet that kept an envelope gets its class itself.
#[test]
fn group_of_agrees_with_class_of_on_the_group_and_bulk() {
    let trials = [
        (GIANT_SEED, 300.0, 0.05),
        (GIANT_SEED, 300.0, 5.0),
        (GIANT_SEED, 8.0, 1.0),
        (COLD_SEED, COLD_MASS, COLD_AU),
    ];
    for (seed, mass, au) in trials {
        let mut trace = Trace::new();
        let t = trial(&mut trace, seed, mass, au, 0.0);
        let group = group_of(&t, &trace).unwrap();
        let full = class_of(&t, &trace).unwrap();
        let name = format!("{mass} M⊕ at {au} au: {group:?} / {full:?}");
        assert_ne!(full.class, PlanetClass::SteamWorld, "{name}");
        assert!(same_group(group.class, full.class), "{name}");
        assert_eq!(group.radius.0.to_bits(), full.radius.0.to_bits(), "{name}");
        assert_eq!(
            group.mean_density.0.to_bits(),
            full.mean_density.0.to_bits(),
            "{name}"
        );
        if group.class != PlanetClass::Rocky {
            assert_eq!(group.class, full.class, "{name}");
        }
    }
}

#[test]
fn group_of_leaves_the_trace_as_it_was() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, COLD_SEED, ROCKY_MASS, 1.0, 0.0);
    let len = trace.len();
    group_of(&t, &trace).unwrap();
    assert_eq!(trace.len(), len);
}

#[test]
fn the_contract_has_the_solve_s_bands_and_steps() {
    use science::energy_balance::seasonal::{SEASON_STEPS, ZONAL_BANDS};
    assert_eq!(timeline::ZONAL_BANDS, ZONAL_BANDS);
    assert_eq!(timeline::SEASON_STEPS, SEASON_STEPS);
}

/// #1011: liquid water can stand at the surface only at or above
/// water's triple-point pressure, 611.657 Pa (IAPWS R10-06(2009),
/// Table 1), and the flag's cause is the pressure.
#[test]
fn liquid_water_stands_only_from_the_triple_point() {
    for (pascal, liquid) in [(611.5, false), (611.8, true), (101_325.0, true)] {
        let mut trace = Trace::new();
        let pressure = trace
            .leaf(
                Code::of("test.pressure"),
                Bar(pascal / 1e5),
                Provenance::Input,
            )
            .unwrap();
        let flag = can_be_liquid(pressure, &mut trace).unwrap();
        assert_eq!(*flag.value(), liquid, "{pascal} Pa");
        let node = trace.node(flag.node()).expect("the flag's node");
        assert_eq!(node.code.as_str(), "planet.water.can-be-liquid");
        assert_eq!(
            node.origin,
            Origin::Derived {
                from: vec![pressure.node()]
            }
        );
    }
}

/// Review Focus 4: the water cycle runs only over a water sea, liquid or
/// frozen, under an air.
#[test]
fn the_water_cycle_runs_only_over_a_water_sea() {
    let share = |x: f64| Some(Fraction::new(x).expect("a fraction"));
    assert!(!water_runs(Bar(0.0), share(0.7)));
    assert!(!water_runs(Bar(1.0), None));
    assert!(!water_runs(Bar(1.0), share(0.0)));
    assert!(water_runs(Bar(1.0), share(0.7)));
    assert!(water_runs(Bar(1.0), share(1e-6)));
}

/// Source: Mars's semi-major axis, 1.524 au (NASA Mars Fact Sheet).
const MARS_AU: f64 = 1.524;

/// Definition: a mars-like of 0.15 Earth masses, chosen once: heavier
/// than Mars, so that the starting factors, fitted on Mars's mass, miss
/// 6.36 mbar by more than 1 % and the search runs again (the test checks
/// that a factor was scaled).
const HEAVY_MARS_MASS: f64 = 0.15;

#[test]
fn an_asked_mars_like_lands_on_mars_pressure() {
    // Study 74: the search scales CO2 and N2 together until the present
    // pressure is Mars's 6.36 mbar within 1 %; the scaled factors are
    // derived from the goal, and the target's outcome is published.
    let (mass, au) = (HEAVY_MARS_MASS, MARS_AU);
    let mut trace = Trace::new();
    let t = Trial {
        archetype: Some(ArchetypeId(Code::of("mars-like"))),
        ..sun_trial(&mut trace, COLD_SEED, mass, au, 0.0)
    };
    let chained = super::chain::chain(&t, Spun::Trial, &mut trace).unwrap();
    let air = &chained.living.settled.climate.as_ref().unwrap().atmosphere;
    let ratio = air.surface_pressure.value().0 / MARS_SURFACE_PRESSURE.0;
    assert!((ratio - 1.0).abs() <= 0.01, "{ratio}");
    let [outcome] = chained.targets.as_slice() else {
        panic!("one target: {:?}", chained.targets);
    };
    assert_eq!(*outcome.value(), TargetOutcome::Reached);
    let Origin::Derived { from } = trace.node(outcome.node()).unwrap().origin.clone() else {
        panic!("an outcome is derived");
    };
    assert_eq!(from[1], air.surface_pressure.node());
    let goal = from[0];
    let scatter = chained.living.settled.bare.drawn.volatiles;
    for leaf in [scatter.co2, scatter.n2] {
        let origin = &trace.node(leaf.node()).unwrap().origin;
        assert_eq!(*origin, Origin::Derived { from: vec![goal] }, "{leaf:?}");
    }
}

#[test]
fn the_search_step_solves_a_power_of_the_scale() {
    // Constructed responses (definitions): a linear air lands after one
    // proportional step, a power of the scale after one secant step; an
    // air that does not grow with the factors gives no scale. A step past
    // the most scale stops there, and one already there gives no scale.
    use super::chain::next_scale;
    let (goal, free) = (2.0, f64::INFINITY);
    let k = next_scale(&[(1.0, 8.0)], goal, free).unwrap();
    assert!((k - 0.25).abs() < 1e-12, "{k}");
    let p = |k: f64| 8.0 * k.powf(0.5);
    let k = next_scale(&[(1.0, p(1.0)), (0.25, p(0.25))], goal, free).unwrap();
    assert!((p(k) - goal).abs() < 1e-12, "{k}");
    assert_eq!(next_scale(&[(1.0, 8.0), (0.25, 8.0)], goal, free), None);
    assert_eq!(next_scale(&[(1.0, 0.5)], goal, 1.5), Some(1.5));
    assert_eq!(next_scale(&[(1.0, 0.5), (1.5, 0.75)], goal, 1.5), None);
}

/// Definition: the semi-major axis of a one-day orbit round the trial's
/// 1 M☉ source, au: `(1 / 365.25)^(2/3)`, the fixture's Kepler period.
const ONE_DAY_AU: f64 = 0.019_573;

/// The spin `spin::tidal` gives a rocky body of Earth's moment of inertia
/// born with a one-hour day, at `au` and `ecc` on trial seed `seed`.
fn tided(seed: u64, au: f64, ecc: f64, kind: TidalKind) -> (Spin, Trial, Trace) {
    let mut trace = Trace::new();
    let t = trial(&mut trace, seed, 1.0, au, ecc);
    let primordial = spin::RockySpin {
        rotation_period: trace
            .leaf(
                Code::of("test.rotation"),
                Day(1.0 / 24.0),
                Provenance::Input,
            )
            .unwrap(),
        obliquity: trace
            .leaf(Code::of("test.obliquity"), Degree(0.0), Provenance::Input)
            .unwrap(),
    };
    let body = spin::Braked {
        mass: &t.mass,
        radius: science::units::EarthRadius(1.0),
        // Source: Earth's C/MR², 0.3308 (NSSDCA Earth fact sheet).
        moment_of_inertia: (kind != TidalKind::Enveloped).then_some(0.3308),
        kind,
        from: Vec::new(),
    };
    let spin = spin::tidal(primordial, &body, &t, &mut trace).unwrap();
    (spin, t, trace)
}

#[test]
fn a_despun_rocky_body_draws_its_end_state_by_the_capture_ramps() {
    // Study E1b §4 at e = 0.15: 1:1 0.281, 3:2 0.610, 2:1 0.109.
    const SAMPLES: u64 = 2_000;
    let mut counts = [0usize; 3];
    for seed in 0..SAMPLES {
        let (spin, t, trace) = tided(seed, ONE_DAY_AU, 0.15, TidalKind::Rocky);
        assert_eq!(spin.validate(&t.orbit), Ok(()));
        let index = match *spin.state.value() {
            SpinState::Synchronous {
                substellar_longitude,
            } => {
                assert_eq!(substellar_longitude, Degree(0.0));
                0
            }
            SpinState::Resonant { spin: 3, orbit: 2 } => 1,
            SpinState::Resonant { spin: 2, orbit: 1 } => 2,
            other => panic!("{other:?}"),
        };
        counts[index] += 1;
        let Origin::Derived { from } = &trace.node(spin.state.node()).unwrap().origin else {
            panic!("the state is derived");
        };
        let draw = trace.node(*from.last().unwrap()).unwrap();
        assert_eq!(draw.code.as_str(), "system.tide.capture-draw");
        assert!(matches!(draw.origin, Origin::Leaf(Provenance::Drawn)));
    }
    for (count, share) in counts.iter().zip([0.281, 0.610, 0.109]) {
        let got = *count as f64 / SAMPLES as f64;
        // Definition: sampling tolerance over 2000 draws, about 3 standard
        // errors.
        assert!((got - share).abs() < 0.035, "{counts:?}");
    }
}

#[test]
fn a_circular_close_rocky_body_is_synchronous_and_a_far_one_free() {
    let (close, t, _) = tided(1, ONE_DAY_AU, 0.0, TidalKind::Rocky);
    assert!(matches!(close.state.value(), SpinState::Synchronous { .. }));
    assert_eq!(close.rotation_period.value(), t.orbit.period.value());
    let (far, _, _) = tided(1, 1.0, 0.0, TidalKind::Rocky);
    assert_eq!(*far.state.value(), SpinState::Free);
    // The Sun slows a fast Earth at 1 au by under 1 % (study E1 Q7).
    let slowed = far.rotation_period.value().0 * 24.0;
    assert!((1.0..1.01).contains(&slowed), "{slowed}");
}

#[test]
fn a_despun_enveloped_body_turns_pseudo_synchronously() {
    let (spin, t, _) = tided(1, ONE_DAY_AU, 0.1, TidalKind::Enveloped);
    assert_eq!(*spin.state.value(), SpinState::Free);
    let ratio = t.orbit.period.value().0 / spin.rotation_period.value().0;
    assert_eq!(ratio, science::tides::pseudo_synchronous_ratio(0.1));
    assert!(ratio > 1.0);
}

#[test]
fn a_rocky_planet_on_a_one_day_orbit_is_published_synchronous_without_a_zonal_climate() {
    // #1048: the star's tides lock it, so the climate reads it locked
    // (`planet.spin.locked`) and publishes no zonal profile.
    let mut trace = Trace::new();
    let t = trial(&mut trace, 3, 1.0, ONE_DAY_AU, 0.0);
    let read = class_read(&t, &trace).unwrap();
    let placement = placed(&t, &read.outcome, &mut trace);
    let state = model(&placement, &mut trace).unwrap();
    assert!(
        matches!(state.spin.state.value(), SpinState::Synchronous { .. }),
        "{:?}",
        state.spin.state.value()
    );
    assert_eq!(state.spin.rotation_period.value(), t.orbit.period.value());
    let surface = state.surface.as_ref().expect("a surface");
    assert!(surface.zonal.is_none());
}

/// Definition: the semi-major axes the crossing tests sweep, au, a
/// geometric grid from 0.01 to 1 au.
fn swept_axes() -> impl Iterator<Item = f64> {
    (0..120).map(|k| 0.01 * 100f64.powf(f64::from(k) / 119.0))
}

#[test]
fn a_rocky_body_past_2n_is_drawn_into_2_1_there_and_never_left_free_above_e_0_34() {
    // At e = 0.4 the 2:1 chance is 1 (Makarov 2012 §3.2): crossing 2n,
    // the body is held in 2:1, whether it reaches 1.5n within the age or
    // not; it is never published free between 1.5n and 2n.
    let mut between = 0;
    for au in swept_axes() {
        let (spin, t, _) = tided(7, au, 0.4, TidalKind::Rocky);
        let orbital = t.orbit.period.value().0;
        let rate = orbital / spin.rotation_period.value().0;
        match *spin.state.value() {
            SpinState::Resonant { spin: 2, orbit: 1 } => between += 1,
            SpinState::Free => assert!(rate > 2.0, "{au} au: free at {rate} n"),
            other => panic!("{au} au: {other:?}"),
        }
    }
    assert!(between > 0, "no body crossed 2n");
}

#[test]
fn an_enveloped_body_never_turns_slower_than_its_pseudo_synchronous_rate() {
    // At e = 0.4, ω_eq ≈ 2.1n lies above the 1.5n where the integration
    // stops (Leconte et al. 2010 eq 12): the published spin is never
    // slower, and some bodies sit exactly at it.
    let pseudo = science::tides::pseudo_synchronous_ratio(0.4);
    let mut at_rate = 0;
    for au in swept_axes() {
        let (spin, t, _) = tided(7, au, 0.4, TidalKind::Enveloped);
        let rate = t.orbit.period.value().0 / spin.rotation_period.value().0;
        assert!(rate >= pseudo * (1.0 - 1e-12), "{au} au: {rate} n");
        at_rate += usize::from((rate / pseudo - 1.0).abs() < 1e-12);
    }
    assert!(at_rate > 0);
}

/// An Earth mass at 1 au, round the Sun, whose chain keeps an impact
/// moon: the first of the seeds to draw one (the odds are one half), with
/// its chain.
fn with_impact_moon(trace: &mut Trace) -> (Trial, Chained) {
    let t = sun_trial(trace, IMPACT_MOON_SEED, 1.0, 1.0, 0.0);
    let chained = super::chain::chain(&t, Spun::Trial, trace).unwrap();
    assert!(
        chained.impact_moon.is_some(),
        "seed {IMPACT_MOON_SEED} draws an impact moon"
    );
    (t, chained)
}

/// Definition: the first seed of `sun_trial` at 1 au with an impact moon
/// (free), found by a release scan of seeds 1 to 199 at system engine 74.
const IMPACT_MOON_SEED: u64 = 1;

/// Definition: the first seed of that scan whose planet corotates with its
/// impact moon.
const COROTATING_SEED: u64 = 18;

#[test]
#[ignore = "heavy: two or more whole chains at 1 au, about 6 s each at opt-level 0"]
fn the_carried_and_rerun_chains_draw_the_same_impact_moon() {
    // `model` reruns the chain with the placement's obliquity when none is
    // carried: the moon is the same, drawn from the trial seed and the
    // formed radius alone.
    let mut trace = Trace::new();
    let (t, carried) = with_impact_moon(&mut trace);
    let obliquity = carried.spin.as_ref().unwrap().obliquity;
    let rerun = super::chain::chain(&t, Spun::Obliquity(&obliquity), &mut trace).unwrap();
    let values = |c: &Chained| c.impact_moon.map(|moon| (moon.mass, moon.axis));
    assert_eq!(values(&rerun), values(&carried));
}

#[test]
#[ignore = "heavy: two or more whole chains at 1 au, about 6 s each at opt-level 0"]
fn a_moon_draws_no_impact_moon() {
    let mut trace = Trace::new();
    let (t, _) = with_impact_moon(&mut trace);
    let moon = Trial {
        heliocentric: Some(t.orbit.clone()),
        host_radius: None,
        laplace: None,
        chondritic: None,
        resonance: None,
        locked: false,
        ..t
    };
    let chained = super::chain::chain(&moon, Spun::Trial, &mut trace).unwrap();
    assert_eq!(chained.impact_moon, None);
}

#[test]
#[ignore = "heavy: two or more whole chains at 1 au, about 6 s each at opt-level 0"]
fn a_rocky_planet_with_an_impact_moon_places_it() {
    // The first seed with an impact moon is placed; the first corotating
    // planet turns once per orbit of that moon, bit for bit, Kepler's
    // period with the planet's mass as the host.
    let (mut placed_one, mut corotating) = (false, false);
    for seed in [IMPACT_MOON_SEED, COROTATING_SEED] {
        let mut trace = Trace::new();
        let t = sun_trial(&mut trace, seed, 1.0, 1.0, 0.0);
        let chained = super::chain::chain(&t, Spun::Trial, &mut trace).unwrap();
        let Some(impact) = chained.impact_moon else {
            continue;
        };
        if !placed_one {
            let outcome = class_of(&t, &trace).unwrap();
            let planet = placed(&t, &outcome, &mut trace);
            let (state, kept) = super::model_with_moon(&planet, &mut trace).unwrap();
            let kept = kept.expect("the model keeps the moon");
            assert_eq!((kept.mass, kept.axis), (impact.mass, impact.axis));
            let (moons, _) = crate::moons::of_rocky(
                (SystemNumber::new(SYSTEM).unwrap(), Seed::new(1)),
                0,
                &planet,
                &state,
                Some(impact),
                t.age,
                &mut trace,
            )
            .unwrap();
            // A rocky planet's moons keep Earth's rock (#1354).
            assert!(moons.iter().all(|moon| moon.trial.chondritic.is_none()));
            // Numbered closest first: a captured moon may sit inside it.
            let (k, moon) = moons
                .iter()
                .enumerate()
                .find(|(_, moon)| moon.trial.mass.value().0 == impact.mass.0)
                .expect("the impact moon is placed");
            let number = u32::try_from(k).unwrap() + 1;
            let expected =
                Designation::moon(SystemNumber::new(SYSTEM).unwrap(), 0, number).unwrap();
            assert_eq!(moon.designation, expected);
            assert_eq!(
                moon.trial.orbit.host,
                timeline::BodyPath::Planet { rank: 0 }
            );
            assert_eq!(*moon.trial.orbit.semi_major_axis.value(), impact.axis);
            assert_eq!(moon.trial.mass.value().0, impact.mass.0);
            placed_one = true;
        }
        let spin = chained.spin.unwrap();
        if matches!(spin.state.value(), SpinState::Corotating { moon: 1 }) {
            let host = SolarMass::from(science::units::Kilogram::from(
                *chained.living.settled.bare.body.bulk().mass.value(),
            ));
            let orbital = science::orbit::period(impact.axis, host);
            assert_eq!(
                spin.rotation_period.value().0.to_bits(),
                orbital.0.to_bits()
            );
            corotating = true;
        }
    }
    assert!(placed_one, "seed {IMPACT_MOON_SEED} draws an impact moon");
    assert!(
        corotating,
        "seed {COROTATING_SEED} leaves a corotating planet"
    );
}

/// Source: Jupiter's mass in solar masses, its GM over the Sun's
/// (`science::constants`).
const JUPITER_SOLAR_MASSES: f64 =
    science::constants::JUPITER_MASS_PARAMETER / science::constants::SOLAR_MASS_PARAMETER;

/// Source: Saturn's mass, 95.16 Earth masses (NASA Saturn fact sheet,
/// 5.6834e26 kg), in solar masses.
const SATURN_SOLAR_MASSES: f64 =
    95.16 * science::constants::EARTH_MASS_PARAMETER / science::constants::SOLAR_MASS_PARAMETER;

/// An asked moon: its archetype, its mass (M_E), its planet's distance
/// (au) and mass (M☉), its orbit round it (km, eccentricity), whether
/// it is in a Laplace chain and whether it formed beyond its planet's
/// ice line (Io and Europa did not). Sources: the archetypes' own
/// (`archetype.rs`, `MOONS`: the NASA satellite fact sheets and JPL mean
/// orbital elements); Saturn's distance, 9.5 au, as `ice_shell_tests`.
struct AskedMoon {
    name: &'static str,
    mass: f64,
    host: (f64, f64),
    orbit: (f64, f64),
    laplace: bool,
    icy: bool,
    /// The outer partner's mass (M_E) of its 2:1 pair, if any.
    partner: Option<f64>,
}

const EUROPA_LIKE: AskedMoon = AskedMoon {
    name: "europa-like",
    mass: 0.0080,
    host: (GIANT.1, JUPITER_SOLAR_MASSES),
    orbit: (671_100.0, 0.009),
    laplace: true,
    icy: false,
    partner: None,
};

const GANYMEDE_LIKE: AskedMoon = AskedMoon {
    name: "ganymede-like",
    mass: 0.0248,
    host: (GIANT.1, JUPITER_SOLAR_MASSES),
    orbit: (1_070_400.0, 0.0013),
    laplace: true,
    icy: true,
    partner: None,
};

const CALLISTO_LIKE: AskedMoon = AskedMoon {
    name: "callisto-like",
    mass: 0.0180,
    host: (GIANT.1, JUPITER_SOLAR_MASSES),
    orbit: (1_882_700.0, 0.0074),
    laplace: false,
    icy: true,
    partner: None,
};

const IO_LIKE: AskedMoon = AskedMoon {
    name: "io-like",
    mass: 0.0150,
    host: (GIANT.1, JUPITER_SOLAR_MASSES),
    orbit: (421_800.0, 0.0041),
    laplace: true,
    icy: false,
    partner: Some(8.04e-3),
};

const TITAN_LIKE: AskedMoon = AskedMoon {
    name: "titan-like",
    mass: 0.0225,
    host: (9.5, SATURN_SOLAR_MASSES),
    orbit: (1_221_870.0, 0.0288),
    laplace: false,
    icy: true,
    partner: None,
};

/// Source: NASA Saturnian satellite fact sheet; the partner is Dione,
/// 1.095e21 kg / 5.972e24 kg = 1.834e-4 M_E (JPL planetary satellite
/// physical parameters; Saturn 5.683e26 kg, NASA Saturn fact sheet).
const ENCELADUS_LIKE: AskedMoon = AskedMoon {
    name: "enceladus-like",
    mass: 1.8e-5,
    host: (9.5, SATURN_SOLAR_MASSES),
    orbit: (238_042.0, 0.0047),
    laplace: false,
    icy: true,
    partner: Some(1.834e-4),
};

/// Source: NASA Saturn fact sheet, the equatorial radius 60 268 km.
const SATURN_RADIUS_KM: f64 = 60_268.0;
/// Source: NASA Jupiter fact sheet, the equatorial radius 71 492 km.
const JUPITER_RADIUS_KM: f64 = 71_492.0;

/// The published state of the asked `moon` round its planet, lit by the
/// trial's Sun at its planet's distance, from [`COLD_SEED`].
fn asked_moon_state(moon: &AskedMoon) -> PlanetState {
    let mut trace = Trace::new();
    let (placement, chained) = asked_moon_chain(moon, &mut trace);
    let state = state_of(&placement, chained, &mut trace).unwrap();
    state.validate().unwrap();
    state
}

/// The placement and the chain of the asked `moon`, as
/// [`asked_moon_state`] publishes them.
fn asked_moon_chain(moon: &AskedMoon, trace: &mut Trace) -> (Placement, Chained) {
    let (au, host) = moon.host;
    let t = sun_trial(trace, COLD_SEED, moon.mass, au, 0.0);
    let (km, e) = moon.orbit;
    let axis = AstronomicalUnit(km * 1e3 / science::constants::ASTRONOMICAL_UNIT.0);
    let host_mass = trace
        .leaf(
            Code::of("test.host-mass"),
            SolarMass(host),
            Provenance::Input,
        )
        .unwrap();
    let orbit = Orbit {
        semi_major_axis: trace
            .leaf(Code::of("test.moon-a"), axis, Provenance::Input)
            .unwrap(),
        eccentricity: trace
            .leaf(
                Code::of("test.moon-e"),
                Fraction::new(e).unwrap(),
                Provenance::Input,
            )
            .unwrap(),
        period: trace
            .leaf(
                Code::of("test.moon-period"),
                science::orbit::period(axis, SolarMass(host)),
                Provenance::Input,
            )
            .unwrap(),
        host: timeline::BodyPath::Planet { rank: 0 },
        ..t.orbit.clone()
    };
    let laplace = moon.laplace.then(|| {
        trace
            .leaf(Code::of("test.laplace"), true, Provenance::Input)
            .unwrap()
    });
    // Every asked moon is a giant's: chondritic rock (#1354).
    let chondritic = Some(
        trace
            .leaf(Code::of("test.chondritic"), true, Provenance::Input)
            .unwrap(),
    );
    // Definition: the planet's ice line, at its centre for an icy moon
    // (as `moons.rs` sets a captured moon's), beyond the moon's orbit for
    // the others.
    let line = if moon.icy { 0.0 } else { 2.0 * axis.0 };
    let ice_line = trace
        .leaf(
            Code::of("test.ice-line"),
            AstronomicalUnit(line),
            Provenance::Input,
        )
        .unwrap();
    let radius_km = if host == SATURN_SOLAR_MASSES {
        SATURN_RADIUS_KM
    } else {
        JUPITER_RADIUS_KM
    };
    let radius = trace
        .leaf(
            Code::of("test.giant-radius"),
            EarthRadius::from(Metre(radius_km * 1e3)),
            Provenance::Input,
        )
        .unwrap();
    // The outer partner sits in 2:1, at 2^(2/3) of the moon's axis.
    let resonance = moon.partner.map(|partner| {
        fn leaf<T: timeline::NodeValueOf>(
            trace: &mut Trace,
            code: &'static str,
            value: T,
        ) -> timeline::Traced<T> {
            trace
                .leaf(Code::of(code), value, Provenance::Input)
                .unwrap()
        }
        let inner_mass = leaf(trace, "test.inner-mass", EarthMass(moon.mass));
        let outer_mass = leaf(trace, "test.outer-mass", EarthMass(partner));
        let outer_axis = leaf(
            trace,
            "test.outer-axis",
            AstronomicalUnit(axis.0 * 2f64.powf(2.0 / 3.0)),
        );
        let k2 = crate::resonance::host_k2_over_q(
            &host_mass,
            &radius,
            (&inner_mass, &orbit.semi_major_axis),
            // Io and Enceladus, the moons with a partner here, are the inner
            // members of their chains: they lock their host (#1395).
            false,
            &t.age,
            trace,
        )
        .unwrap();
        crate::resonance::pair_heat(
            &host_mass,
            &radius,
            &k2,
            (&inner_mass, &orbit.semi_major_axis),
            (&outer_mass, &outer_axis),
            trace,
        )
        .unwrap()
    });
    let trial = Trial {
        archetype: Some(ArchetypeId(Code::of(moon.name))),
        heliocentric: Some(t.orbit.clone()),
        orbit,
        host_mass,
        host_radius: Some(radius),
        laplace,
        chondritic,
        resonance,
        ice_line,
        ..t
    };
    let chained = super::chain::chain(&trial, Spun::Trial, trace).unwrap();
    let outcome = TrialOutcome {
        class: *chained.class.value(),
        radius: *chained.living.settled.bare.body.bulk().radius.value(),
        mean_density: *chained.living.settled.bare.body.bulk().mean_density.value(),
        formation: chained.living.settled.bare.formation,
    };
    (placed(&trial, &outcome, trace), chained)
}

/// The ice shell `state` publishes, if any.
fn shell_of(state: &PlanetState) -> Option<timeline::IceShell> {
    state
        .surface
        .as_ref()
        .and_then(|s| s.ice_shell.as_ref())
        .map(|s| s.value().clone())
}

/// The shell of the asked `moon`, which must have one.
fn asked_shell(moon: &AskedMoon) -> timeline::IceShell {
    shell_of(&asked_moon_state(moon)).unwrap_or_else(|| panic!("{}: no shell", moon.name))
}

/// #1371's acceptance targets: an Enceladus has an ocean under a shell
/// thinner at the pole (mean 18 to 33 km, pole under 11 km, #536, #560).
#[test]
fn an_asked_enceladus_has_an_ocean_under_a_thinner_pole() {
    let shell = asked_shell(&ENCELADUS_LIKE);
    assert!(shell.ocean.0 > 0.0, "{shell:?}");
    assert!(shell.polar_thickness.0 < shell.thickness.0, "{shell:?}");
    // Source: Cadek et al. 2016, 18 to 22 km; Park et al. 2024, 27 to 33
    // km, as quoted by Miles et al. 2025 (Sci. Adv. 11, PMC12594170).
    assert!((18e3..33e3).contains(&shell.thickness.0), "{shell:?}");
    // Source: Beuthe, Rivoldini & Trinh 2016 (Geophys. Res. Lett. 43,
    // doi:10.1002/2016GL070650), south polar crust 7 ± 4 km; Cadek et al.
    // 2016 give under 5 km.
    assert!(shell.polar_thickness.0 < 11e3, "{shell:?}");
}

#[test]
fn an_asked_enceladus_vents() {
    assert!(asked_shell(&ENCELADUS_LIKE).vent_cap.is_some());
}

#[test]
fn an_asked_enceladus_is_heated_by_its_resonance() {
    let tidal = asked_moon_state(&ENCELADUS_LIKE).heat.tidal;
    // Source: Park et al. 2024's 18 GW low end, as quoted by Miles et al.
    // 2025 (Sci. Adv. 11, PMC12594170), to their 54 GW bound on the loss.
    assert!((18e9..54e9).contains(&tidal.value().0), "{tidal:?}");
}

/// Review Focus 3: a moon whose own tide exceeds its pair's heat keeps
/// its own tide (an Io's 22.4 TW as measured in the model against the pair's 18.8 TW).
#[test]
fn a_moon_keeps_its_own_tide_above_the_pair_heat() {
    let alone = AskedMoon {
        partner: None,
        ..IO_LIKE
    };
    assert_eq!(
        asked_moon_state(&IO_LIKE).heat.tidal.value(),
        asked_moon_state(&alone).heat.tidal.value()
    );
}

/// Review Focus 3: only a body whose water is a condensed layer under a
/// frozen surface publishes a shell. A Venus (dry, hot), an Io (dry),
/// a Jupiter (no surface) and a surface of liquid water have none; a
/// Europa has one.
#[test]
fn only_a_frozen_water_body_has_a_shell() {
    let mut trace = Trace::new();
    let (t, drawn) = reference_trial(&mut trace, &VENUS);
    let chained = chain_with(&t, &drawn, Spun::Trial, SNOWBALL, HALF, &mut trace).unwrap();
    let outcome = TrialOutcome {
        class: *chained.class.value(),
        radius: *chained.living.settled.bare.body.bulk().radius.value(),
        mean_density: *chained.living.settled.bare.body.bulk().mean_density.value(),
        formation: chained.living.settled.bare.formation,
    };
    let placement = placed(&t, &outcome, &mut trace);
    let venus = state_of(&placement, chained, &mut trace).unwrap();
    assert!(venus.surface.is_some());
    assert_eq!(shell_of(&venus), None);
    let (t, drawn) = jupiter_at(&mut trace, GIANT.1);
    let chained = chain_with(&t, &drawn, Spun::Trial, SNOWBALL, HALF, &mut trace).unwrap();
    assert!(chained.living.settled.bare.surface.is_none());
    let io = asked_moon_state(&IO_LIKE);
    assert!(io.surface.is_some());
    assert_eq!(shell_of(&io), None);
    // An earth-like's chain is tier 3: its liquid water, read as
    // `classify::ice_crust` reads it, is not a frozen surface.
    assert!(!frozen(
        science::units::Kelvin(288.0),
        Some(timeline::LiquidKind::Water)
    ));
    assert!(!frozen(science::units::Kelvin(273.15), None));
    assert!(frozen(
        science::units::Kelvin(94.0),
        Some(timeline::LiquidKind::Hydrocarbons)
    ));
    assert!(asked_shell(&EUROPA_LIKE).ocean.0 > 0.0);
}

/// Review Focus 3 through `state_of`: a Europa's condensed water layer
/// under a surface at 0 °C, or under liquid water, publishes no shell,
/// and its layers as the interior builds them.
#[test]
fn a_thawed_water_layer_has_no_shell_and_keeps_its_layers() {
    let mut trace = Trace::new();
    let (placement, chained) = asked_moon_chain(&EUROPA_LIKE, &mut trace);
    let Body::Rocky(interior) = &chained.living.settled.bare.body else {
        panic!("a Europa is rocky");
    };
    assert!(matches!(interior.water, Water::Layer { .. }));
    let expected: Vec<Layer> = chained
        .living
        .settled
        .bare
        .body
        .layers()
        .into_iter()
        .map(Layer::from)
        .collect();
    let zero = trace
        .leaf(
            Code::of("test.surface"),
            science::units::Kelvin(science::constants::ZERO_CELSIUS),
            Provenance::Input,
        )
        .unwrap();
    let wet = trace
        .leaf(
            Code::of("test.liquid"),
            timeline::LiquidKind::Water,
            Provenance::Input,
        )
        .unwrap();
    for thaw in ["0 °C", "liquid water"] {
        let mut c = chained.clone();
        let climate = c.living.settled.climate.as_mut().unwrap();
        if thaw == "0 °C" {
            climate.global.surface_temperature = zero;
        } else {
            climate.liquid = Some(wet);
        }
        let state = state_of(&placement, c, &mut trace).unwrap();
        assert!(state.surface.is_some(), "{thaw}");
        assert_eq!(shell_of(&state), None, "{thaw}");
        assert_eq!(state.interior.layers, expected, "{thaw}");
    }
}

/// Titan: an iron-free hydrated core of 2591 kg/m3 under its water
/// (Petricca et al. 2025, study 89) lands on its moment of inertia, C/MR²
/// 0.3414 (Iess et al. 2010), and its radius, 2574.7 km (NASA Saturnian
/// satellite fact sheet), each within 2 %. It holds an ocean under its
/// ice, from its tidal Love number (Iess et al. 2012,
/// doi:10.1126/science.1219631), and a shell under #534's acceptance
/// bound of 230 km, looser than every published shell (40 to 170 km,
/// study 89; legacy's band, 50 to 200 km of ice). One test for both: each
/// chain settles Titan's column again (#1437). In tier 3: beside a heavy
/// run that settle passed tier 1's cap of 10 s (#1461).
#[test]
#[ignore = "heavy: settles Titan's column, past tier 1's cap beside a heavy run (#1461)"]
fn an_asked_titan_has_a_hydrated_core_and_an_ocean() {
    let mut trace = Trace::new();
    let (placement, chained) = asked_moon_chain(&TITAN_LIKE, &mut trace);
    let Body::Rocky(interior) = &chained.living.settled.bare.body else {
        panic!("a Titan is rocky");
    };
    let moment = interior.structure.moment_of_inertia;
    let radius = interior.structure.radius.0;
    assert!((moment / 0.3414 - 1.0).abs() < 0.02, "C/MR² {moment}");
    assert!((radius / 2574.7e3 - 1.0).abs() < 0.02, "radius {radius} m");
    // #1441: its NH3 is solved for its pressure, so derived from the goal.
    let [_, outcome] = chained.targets.as_slice() else {
        panic!("its methane's, then its pressure's: {:?}", chained.targets);
    };
    let Origin::Derived { from } = trace.node(outcome.node()).unwrap().origin.clone() else {
        panic!("an outcome is derived");
    };
    let nh3 = chained.living.settled.bare.drawn.volatiles.nh3;
    assert_eq!(
        trace.node(nh3.node()).unwrap().origin,
        Origin::Derived {
            from: vec![from[0]]
        }
    );
    let state = state_of(&placement, chained, &mut trace).unwrap();
    state.validate().unwrap();
    // Its methane stock (#1372) and its surface pressure (#1441) are
    // published as reached.
    let targets: Vec<_> = state.targets.iter().map(|t| *t.value()).collect();
    assert_eq!(targets, [TargetOutcome::Reached, TargetOutcome::Reached]);
    let air = state.surface.as_ref().and_then(|s| s.atmosphere.as_ref());
    let ratio = air.expect("an air").surface_pressure.value().0 / TITAN_SURFACE_PRESSURE.0;
    assert!((ratio - 1.0).abs() <= 0.01, "{ratio}");
    let layers = &state.interior.layers;
    assert!(
        layers
            .iter()
            .all(|l| *l.material.value() != timeline::Material::Iron)
    );
    let core = layers[0].phase.as_ref().map(|p| *p.value());
    assert_eq!(core, Some(timeline::LayerPhase::HydratedSilicate));
    let shell = shell_of(&state).expect("an ice shell");
    assert!(shell.thickness.0 > 0.0 && shell.ocean.0 > 0.0, "{shell:?}");
    assert!(shell.thickness.0 < 230e3, "{shell:?}");
}

/// Europa: an ice shell over a liquid ocean.
#[test]
fn an_asked_europa_has_an_ocean() {
    let s = asked_shell(&EUROPA_LIKE);
    assert!(s.thickness.0 > 0.0 && s.ocean.0 > 0.0, "{s:?}");
    assert!(s.vent_cap.is_none(), "{s:?}");
}

/// Ganymede: an ocean under about 150 km of ice, over high-pressure ice
/// (Saur et al. 2015, doi:10.1002/2014JA020778); legacy's band, 80 to
/// 250 km (`ganymede_shell_and_ocean`).
#[test]
fn an_asked_ganymede_has_an_ocean_under_80_to_250_km() {
    let s = asked_shell(&GANYMEDE_LIKE);
    assert!((80e3..250e3).contains(&s.thickness.0), "{s:?}");
    assert!(s.ocean.0 > 0.0, "{s:?}");
}

/// Callisto: 10 to 120 km of ice over an ocean (Cascioli et al. 2026,
/// doi:10.1029/2025GL120812, second-hand; Wiki study 126, #1407), whose
/// ocean is about 300 km deep: seeds 1 to 8 give 84 to 92 km over 189 to
/// 201 km, so only its presence is asked. Before its hydrated core, the
/// bounds were a shell over 100 km and an ocean of 120 to 180 km, Kuskov &
/// Kronrod 2006's for a Callisto of 48 to 55 % of water. The user chose the
/// new bounds (2027-01-01).
#[test]
fn an_asked_callisto_has_an_ocean_under_its_shell() {
    let s = asked_shell(&CALLISTO_LIKE);
    assert!(s.ocean.0 > 0.0, "{s:?}");
    assert!((10e3..=120e3).contains(&s.thickness.0), "{s:?}");
}

/// #559: Jupiter's plasma leaves its asked moons the vapour of their ice
/// at most. Observed: exospheres of 1e-12 bar (Ganymede, O2) and 7.5e-12
/// bar (Callisto, CO2), `docs/science/planet-atmospheres.md`. Definition:
/// under 1e-9 bar, an exosphere. Titan's air is held by
/// `an_asked_titan_has_a_hydrated_core_and_an_ocean`.
#[test]
fn the_asked_moons_of_jupiter_are_airless() {
    for moon in [&IO_LIKE, &EUROPA_LIKE, &GANYMEDE_LIKE, &CALLISTO_LIKE] {
        let state = asked_moon_state(moon);
        let air = state.surface.unwrap().atmosphere;
        let bar = air.map_or(0.0, |air| air.surface_pressure.value().0);
        assert!(bar < 1e-9, "{}: {bar} bar", moon.name);
    }
}

/// #977: a moon is struck on its planet's orbit, focused by its planet's
/// mass at its own distance: the asked Io's impacts are the law's there.
#[test]
fn an_asked_moons_impacts_are_focused_by_its_planet() {
    use science::escape::escape_velocity;
    use science::units::Kilogram;

    let mut trace = Trace::new();
    let (placement, chained) = asked_moon_chain(&IO_LIKE, &mut trace);
    let state = state_of(&placement, chained, &mut trace).unwrap();
    let ((au, host), (km, _)) = (IO_LIKE.host, IO_LIKE.orbit);
    let law = science::impacts::rates(
        *state.sources.primary().mass.value(),
        AstronomicalUnit(au),
        *state.bulk.surface_gravity.value(),
        Metre::from(*state.bulk.radius.value()),
        escape_velocity(Kilogram::from(SolarMass(host)), Metre(km * 1e3)),
    );
    let impacts = state.surface.unwrap().impacts;
    let (flux, scale) = (impacts.flux.value().0, impacts.crater_scale.value().0);
    // Definition: the axis goes through au and back.
    assert!((flux / law.flux.0 - 1.0).abs() < 1e-9, "{flux}");
    assert!((scale / law.crater_scale.0 - 1.0).abs() < 1e-9, "{scale}");
    // Definition: 4.2 by the law, 0.5 without its planet's focusing.
    assert!((3.5..5.0).contains(&flux), "{flux}");
    let trial = &placement.trial;
    for node in [impacts.flux.node(), impacts.crater_scale.node()] {
        let Origin::Derived { from } = &trace.node(node).unwrap().origin else {
            panic!("the impacts are not derived");
        };
        for cause in [trial.host_mass.node(), trial.orbit.semi_major_axis.node()] {
            assert!(from.contains(&cause), "{from:?}");
        }
    }
}

/// #560: the ice of an airless crust takes the albedo of its terrain's
/// age: an old Callisto is dark, a young Europa bright, a Ganymede of two
/// terrains between them. The terrain reads the draw that albedo read,
/// recorded once; a dry Io has no such ice.
#[test]
fn an_airless_ice_darkens_with_its_terrain() {
    let albedo = |moon: &AskedMoon, units: usize| {
        let mut trace = Trace::new();
        let (placement, chained) = asked_moon_chain(moon, &mut trace);
        let ground = chained.living.settled.bare.surface.clone().unwrap();
        let state = state_of(&placement, chained, &mut trace).unwrap();
        let terrain = &state.surface.as_ref().unwrap().terrain.units;
        assert_eq!(terrain.len(), units, "{}: {terrain:?}", moon.name);
        let draws = nodes_of(&trace, crate::terrain::codes::TERRAIN_DRAW).len();
        assert_eq!(draws, 1, "{}", moon.name);
        let ice = ground.ice?;
        let rock = 1.0 - state.composition.water_fraction.value().get();
        let rock = Fraction::new(rock).unwrap();
        let mixed: f64 = terrain
            .iter()
            .map(|u| u.share.value().get() * icy_albedo(*u.age.value(), rock).get())
            .sum();
        assert!((ice.albedo.value().get() - mixed).abs() < 1e-12, "{mixed}");
        let bond = state.surface.as_ref().unwrap().climate.bond_albedo;
        // The climate and its zonal light name that albedo among their causes.
        let light = nodes_of(&trace, crate::climate::codes::ZONAL_WATER_SURFACE_LIGHT);
        assert_eq!(light.len(), 1, "{}", moon.name);
        for node in light.iter().map(|(id, _)| *id).chain([bond.node()]) {
            let Origin::Derived { from } = &trace.node(node).unwrap().origin else {
                panic!("{}: a climate is derived", moon.name);
            };
            assert!(from.contains(&ice.albedo.node()), "{}", moon.name);
        }
        Some(bond.value().get())
    };
    let callisto = albedo(&CALLISTO_LIKE, 1).unwrap();
    let ganymede = albedo(&GANYMEDE_LIKE, 2).unwrap();
    let europa = albedo(&EUROPA_LIKE, 1).unwrap();
    assert!(
        callisto < ganymede && ganymede < europa,
        "{callisto} {ganymede} {europa}"
    );
    assert_eq!(albedo(&IO_LIKE, 1), None);
}

/// #1354: a chondritic moon's radiogenic heat is counted per kilogram of
/// rock and iron, so it does not move with the core fraction; Earth's
/// silicate part is counted per kilogram of mantle, which does.
#[test]
fn a_chondritic_moons_radiogenic_heat_ignores_its_core() {
    use super::tests::{CALLISTO, ReferenceBody, derive};
    let radiogenic = |core_mass_fraction, chondritic| {
        let body = ReferenceBody {
            core_mass_fraction,
            chondritic,
            ..CALLISTO
        };
        let mut trace = Trace::new();
        let (t, drawn) = reference_trial(&mut trace, &body);
        derive(&mut trace, &t, &drawn).1.radiogenic.value().0
    };
    let (small, large) = (radiogenic(0.1, true), radiogenic(0.6, true));
    assert!((small / large - 1.0).abs() < 1e-12, "{small} {large}");
    assert!(radiogenic(0.1, false) > 1.5 * radiogenic(0.6, false));
}

#[test]
fn the_seasons_take_the_light_of_the_hazy_disc() {
    // #1402: over a circular orbit the seasons' fluxes are the annual
    // balance's insolation, the haze's disc included.
    let mut trace = Trace::new();
    let (t, _) = reference_trial(&mut trace, &super::tests::TITAN);
    let circular = Fraction::new(0.0).unwrap();
    let of = |disc: f64| -> f64 { seasonal_fluxes(&t.sources, circular, disc).iter().sum() };
    let flux: f64 = t.sources.iter().map(|s| s.flux.value().0).sum();
    // Definition: the solar irradiance over 4, W/m².
    let insolation = science::constants::SOLAR_IRRADIANCE.0 / 4.0 * flux;
    assert!((of(1.0) / insolation - 1.0).abs() < 1e-12);
    assert!((of(1.13) / of(1.0) - 1.13).abs() < 1e-12);
}

/// #1407, Wiki study 126: a giant's drawn icy moon keeps an iron-free
/// hydrated core of Titan's density, unless a resonance heats it; a moon
/// too small to close its rock's pores keeps one even there. A moon inside
/// the ice line, a planet and an asked moon are not concerned. #1657: every
/// other moon of a giant has Ganymede's iron share, asked or drawn; only the
/// planet draws its own.
#[test]
fn a_giants_moon_has_a_hydrated_core_or_ganymedes_iron() {
    let mut trace = Trace::new();
    // Each case: the mass, the distance to the star, whether it is a
    // giant's moon, whether a resonance heats it, its archetype; then
    // whether its core is hydrated.
    let (titan, enceladus) = (TITAN_LIKE.mass, ENCELADUS_LIKE.mass);
    for (mass, au, moon, resonant, asked, hydrated) in [
        (titan, COLD_AU, true, false, None, true),
        (titan, COLD_AU, true, true, None, false),
        (enceladus, COLD_AU, true, true, None, true),
        (titan, HOT_ORBIT_AU, true, false, None, false),
        (titan, COLD_AU, false, false, None, false),
        (titan, COLD_AU, true, false, Some("ganymede-like"), false),
        (titan, COLD_AU, true, false, Some("io-like"), false),
    ] {
        let t = sun_trial(&mut trace, COLD_SEED, mass, au, 0.0);
        let mut mark = |set: bool, code| {
            set.then(|| trace.leaf(Code::of(code), true, Provenance::Input).unwrap())
        };
        let trial = Trial {
            chondritic: mark(moon, "test.chondritic"),
            locked: resonant,
            heliocentric: moon.then(|| t.orbit.clone()),
            archetype: asked.map(|name| ArchetypeId(Code::of(name))),
            ..t
        };
        let drawn = draw(trial.seed, &trial, &mut trace).unwrap();
        let density = drawn.rock_density.map(|d| *d.value());
        let case = format!("{mass} {au} {moon} {resonant} {asked:?}");
        let expected = hydrated.then_some(science::constants::TITAN_CORE_DENSITY);
        assert_eq!(density, expected, "{case}");
        let iron = drawn.core_mass_fraction;
        let origin = &trace.node(iron.node()).unwrap().origin;
        if moon {
            let share = if hydrated {
                0.0
            } else {
                science::constants::GANYMEDE_CORE_MASS_FRACTION
            };
            assert_eq!(iron.value().get(), share, "{case}");
            assert_eq!(origin, &Origin::Leaf(Provenance::Imposed), "{case}");
        } else {
            assert_eq!(origin, &Origin::Leaf(Provenance::Drawn), "{case}");
        }
    }
    // A rocky planet's moon, without the chondritic mark, draws its iron.
    let t = sun_trial(&mut trace, COLD_SEED, titan, HOT_ORBIT_AU, 0.0);
    let trial = Trial {
        heliocentric: Some(t.orbit.clone()),
        ..t
    };
    let drawn = draw(trial.seed, &trial, &mut trace).unwrap();
    assert_eq!(
        trace.node(drawn.core_mass_fraction.node()).unwrap().origin,
        Origin::Leaf(Provenance::Drawn)
    );
}
