//! The class: each rule of the table on a synthetic view, the Solar
//! System's bodies that settle cheaply, and the giants on their trial.
//! Ported from `legacy-final:crates/mapgen/src/planet/classify.rs`
//! (`mod tests`) and re-sourced; what is not ported is listed in the
//! report of the task. The classes that need a bistable solve are tier 3
//! (`climate::heavy_tests`, `climate_chain_tests`), as are the two water worlds here over 5 s.

use super::classify::{
    BodyKind, ClassView, DENSE_AIR_BAR, ICE_CRUST_MIN_LAYER, ICY_MIN_WATER, SurfaceView, class,
    classify, ice_crust,
};
use super::codes;
use super::draws::{Drawn, LABELS};
use super::settled::{Settled, settled_with};
use super::tests::{
    CALLISTO, EARTH, EARTH_CORE_MASS_FRACTION, EARTH_WATER_FRACTION, GANYMEDE_RADIUS, HOT_ORBIT_AU,
    ReferenceBody, WATER_WORLD_FRACTION, jupiter_at, neptune_at, reference_trial, trial,
    water_world_trial,
};
use crate::Trial;
use crate::climate::fixture::{EARTH_OBLIQUITY, rotation};
use science::classes::{HOT_GIANT_MAX_PERIOD, SUPER_EARTH_MIN_RADIUS};
use science::constants::{ASTRONOMICAL_UNIT, ZERO_CELSIUS};
use science::habitable::{LIQUID_WATER_DENSITY, OCEAN_MASS, global_equivalent_layer};
use science::units::{
    AstronomicalUnit, Bar, Day, Degree, EarthMass, EarthRadius, Kelvin, Kilogram, Metre, SolarMass,
};
use science::volatiles::methane_triple_pressure;
use timeline::{Code, LiquidKind, NodeValue, PlanetClass, Provenance, Seed, TectonicRegime, Trace};

/// Definition: the least mass of an ice giant, 10 Earth masses
/// (`envelope::MINI_NEPTUNE_MAX_MASS`), written out for the boundary tests.
const TEN: f64 = 10.0;

/// Definition: a mass a hair under [`TEN`], 9.99 Earth masses.
const JUST_UNDER_TEN: f64 = 9.99;

/// Definition: a period past any hot giant's, 100 days.
const LONG_PERIOD: Day = Day(100.0);

/// Definition: a radius a hair under the super-Earth line, 1.2499 Earth
/// radii.
const JUST_UNDER_SUPER_EARTH: f64 = 1.2499;

/// Definition: the Earth oceans that make a global equivalent layer of
/// `layer` metres on a body of `radius` (`global_equivalent_layer`
/// inverted).
fn oceans_for(layer: f64, radius: EarthRadius) -> f64 {
    let r = Metre::from(radius).0;
    layer * LIQUID_WATER_DENSITY.0 * 4.0 * std::f64::consts::PI * r * r / OCEAN_MASS.0
}

/// Definition: a surface that matches no rule of the table: dry, no
/// runaway, thin air, a bulk without ice, plates, a small radius. Each
/// test changes the fields of its row.
fn plain() -> SurfaceView {
    SurfaceView {
        hides_surface: false,
        liquid: None,
        runaway: false,
        air: Bar(0.0),
        oceans: 0.0,
        capacity: 3.7,
        water_fraction: 0.0,
        regime: TectonicRegime::Plates,
        radius: EarthRadius(1.0),
        // Cold, so that an ice crust reads only the water.
        temperature: Kelvin(150.0),
    }
}

/// A rocky view on `surface`, a day's orbit away from nothing: a period
/// no rule of a rocky body reads.
fn rocky(surface: SurfaceView) -> ClassView {
    ClassView {
        kind: BodyKind::Rocky,
        mass: EarthMass(1.0),
        period: LONG_PERIOD,
        surface: Some(surface),
    }
}

/// An enveloped view of `kind`, `mass` Earth masses, with `period`.
fn enveloped(kind: BodyKind, mass: f64, period: Day) -> ClassView {
    ClassView {
        kind,
        mass: EarthMass(mass),
        period,
        surface: None,
    }
}

#[test]
fn each_rule_of_the_table() {
    use PlanetClass::*;
    let hot = HOT_GIANT_MAX_PERIOD;
    let later = Day(hot.0 + 1.0);
    // Giants: a hot Jupiter at the line, a gas giant one day more.
    assert_eq!(class(&enveloped(BodyKind::Giant, 318.0, hot)), HotJupiter);
    assert_eq!(class(&enveloped(BodyKind::Giant, 318.0, later)), GasGiant);
    // Ice giants, by the bulk's mass: exactly 10 is one, 9.99 is not,
    // whatever its period.
    assert_eq!(
        class(&enveloped(BodyKind::MiniNeptune, TEN, hot)),
        HotNeptune
    );
    assert_eq!(
        class(&enveloped(BodyKind::MiniNeptune, TEN, later)),
        IceGiant
    );
    assert_eq!(
        class(&enveloped(BodyKind::MiniNeptune, JUST_UNDER_TEN, hot)),
        MiniNeptune
    );
    assert_eq!(
        class(&enveloped(BodyKind::MiniNeptune, JUST_UNDER_TEN, later)),
        MiniNeptune
    );
    // The steam world beats lava and a runaway over 1 bar.
    let steam = SurfaceView {
        hides_surface: true,
        liquid: Some(LiquidKind::Lava),
        runaway: true,
        air: Bar(1.0e5),
        ..plain()
    };
    assert_eq!(class(&rocky(steam)), SteamWorld);
    // Lava beats a runaway.
    let lava = SurfaceView {
        hides_surface: false,
        ..steam
    };
    assert_eq!(class(&rocky(lava)), LavaWorld);
    // A runaway needs more than 1 bar: exactly 1 bar is a bare rock.
    let runaway = SurfaceView {
        liquid: None,
        air: Bar(DENSE_AIR_BAR.0 + 1.0),
        ..lava
    };
    assert_eq!(class(&rocky(runaway)), RunawayGreenhouse);
    let thin = SurfaceView {
        air: DENSE_AIR_BAR,
        ..runaway
    };
    assert_eq!(class(&rocky(thin)), Rocky);
    // Hydrocarbons over methane's triple point, not at it.
    let seas = SurfaceView {
        liquid: Some(LiquidKind::Hydrocarbons),
        air: Bar(methane_triple_pressure().0 * 2.0),
        ..plain()
    };
    assert_eq!(class(&rocky(seas)), HydrocarbonWorld);
    let thin_seas = SurfaceView {
        air: methane_triple_pressure(),
        ..seas
    };
    assert_eq!(class(&rocky(thin_seas)), Rocky);
    // An ocean world: water over the basins' capacity, not at it; the
    // heat-pipe regime does not change it.
    let ocean = SurfaceView {
        liquid: Some(LiquidKind::Water),
        oceans: 3.7 + 1.0,
        regime: TectonicRegime::HeatPipe,
        ..plain()
    };
    assert_eq!(class(&rocky(ocean)), OceanWorld);
    let full = SurfaceView {
        oceans: ocean.capacity,
        ..ocean
    };
    assert_eq!(class(&rocky(full)), VolcanicWorld);
    // A heat-pipe ice world stays an ice world; with no ice it is a
    // volcanic one.
    let icy = SurfaceView {
        water_fraction: ICY_MIN_WATER,
        oceans: oceans_for(ICE_CRUST_MIN_LAYER.0 * 1.001, EarthRadius(1.0)),
        regime: TectonicRegime::HeatPipe,
        ..plain()
    };
    assert_eq!(class(&rocky(icy)), IceWorld);
    let dry = SurfaceView {
        water_fraction: 0.0,
        ..icy
    };
    assert_eq!(class(&rocky(dry)), VolcanicWorld);
    // The radius line: at it a super-Earth, a hair under rocky.
    let big = SurfaceView {
        radius: SUPER_EARTH_MIN_RADIUS,
        ..plain()
    };
    assert_eq!(class(&rocky(big)), SuperEarth);
    let small = SurfaceView {
        radius: EarthRadius(JUST_UNDER_SUPER_EARTH),
        ..plain()
    };
    assert_eq!(class(&rocky(small)), Rocky);
    // An icy body with just under the surface water that makes an ice
    // crust has lost its ice to its star (#452), or keeps too thin a
    // layer for its craters to be ice's (#1006).
    let lost = SurfaceView {
        water_fraction: ICY_MIN_WATER,
        oceans: oceans_for(ICE_CRUST_MIN_LAYER.0 * 0.999, EarthRadius(1.0)),
        ..plain()
    };
    assert_eq!(class(&rocky(lost)), Rocky);
}

#[test]
fn half_an_ocean_on_an_earth_is_too_thin_for_an_ice_crust() {
    // 0.5 Earth ocean on an Earth-size body is a 1.37 km global layer,
    // under the 3 km a crust needs to crater as ice (#1006); the old
    // 0.01-ocean line made it an ice world.
    let radius = EarthRadius(1.0);
    let layer = global_equivalent_layer(Kilogram(0.5 * OCEAN_MASS.0), radius.into()).0;
    assert!((layer / 1_369.0 - 1.0).abs() < 1e-3, "{layer}");
    let thin = SurfaceView {
        water_fraction: ICY_MIN_WATER,
        oceans: 0.5,
        ..plain()
    };
    assert!(!ice_crust(
        thin.water_fraction,
        thin.oceans,
        thin.radius,
        thin.liquid,
        thin.temperature
    ));
    assert_eq!(class(&rocky(thin)), PlanetClass::Rocky);
}

#[test]
fn a_ganymede_with_a_fifth_of_an_ocean_is_an_ice_world() {
    // 0.2 Earth ocean over Ganymede's radius is a 3.2 km layer (the
    // study's 16 km per ocean on Ganymede, #1006): an ice crust.
    let layer = global_equivalent_layer(Kilogram(0.2 * OCEAN_MASS.0), GANYMEDE_RADIUS.into()).0;
    assert!(layer > ICE_CRUST_MIN_LAYER.0, "{layer}");
    let ganymede = SurfaceView {
        water_fraction: ICY_MIN_WATER,
        oceans: 0.2,
        regime: TectonicRegime::Stagnant,
        radius: GANYMEDE_RADIUS,
        ..plain()
    };
    assert!(ice_crust(
        ganymede.water_fraction,
        ganymede.oceans,
        ganymede.radius,
        ganymede.liquid,
        ganymede.temperature
    ));
    assert_eq!(class(&rocky(ganymede)), PlanetClass::IceWorld);
    // The same water on a bulk under 5 % ices is no ice world.
    let rocky_bulk = SurfaceView {
        water_fraction: ICY_MIN_WATER * 0.99,
        ..ganymede
    };
    assert_eq!(class(&rocky(rocky_bulk)), PlanetClass::Rocky);
}

#[test]
fn a_steam_world_stays_a_steam_world_whatever_its_water() {
    // Seed 44's fifth planet (#1006): 532 oceans, 59 % water, 3413 K
    // under its steam. The steam rule comes before the ice world's.
    let steam = SurfaceView {
        hides_surface: true,
        runaway: true,
        air: Bar(2.6e5),
        oceans: 532.0,
        water_fraction: 0.59,
        regime: TectonicRegime::Stagnant,
        radius: EarthRadius(0.935),
        temperature: Kelvin(3_413.0),
        ..plain()
    };
    let crust = |view: &SurfaceView| {
        ice_crust(
            view.water_fraction,
            view.oceans,
            view.radius,
            view.liquid,
            view.temperature,
        )
    };
    // Its hot column is no crust (the old lid, blind to the temperature,
    // gave it one); cold, the same water would be, and the steam rule
    // still wins; at water's melting point it no longer is.
    assert!(!crust(&steam));
    let cold = SurfaceView {
        temperature: Kelvin(100.0),
        ..steam
    };
    assert!(crust(&cold));
    assert_eq!(class(&rocky(cold)), PlanetClass::SteamWorld);
    let melting = SurfaceView {
        temperature: Kelvin(ZERO_CELSIUS),
        ..steam
    };
    assert!(!crust(&melting));
    assert_eq!(class(&rocky(steam)), PlanetClass::SteamWorld);
}

#[test]
fn a_crust_of_water_is_no_ice_world_when_warm_or_liquid() {
    // #1015: the class reads the ice lid's test, so they cannot diverge.
    // A Ganymede's crust water, cold and dry, is an ice world.
    let icy = SurfaceView {
        water_fraction: ICY_MIN_WATER,
        oceans: 0.2,
        regime: TectonicRegime::Stagnant,
        radius: GANYMEDE_RADIUS,
        ..plain()
    };
    assert_eq!(class(&rocky(icy)), PlanetClass::IceWorld);
    // At water's melting point, without liquid, its water is no crust.
    let warm = SurfaceView {
        temperature: Kelvin(ZERO_CELSIUS),
        ..icy
    };
    assert_eq!(class(&rocky(warm)), PlanetClass::Rocky);
    // Under liquid water held in its basins, it is no crust either.
    let wet = SurfaceView {
        liquid: Some(LiquidKind::Water),
        temperature: Kelvin(260.0),
        ..icy
    };
    assert_eq!(class(&rocky(wet)), PlanetClass::Rocky);
}

/// The class of the trial `t` of composition `d`, settled with a
/// rotation at `obliquity`.
fn class_of(trace: &mut Trace, t: &Trial, d: &Drawn, obliquity: Degree) -> (PlanetClass, Settled) {
    let rot = rotation(trace, obliquity, false);
    let snowball = Seed::new(1).derive(LABELS.snowball);
    let settled = settled_with(t, d, &rot, snowball, trace).unwrap();
    let class = classify(t, &settled, trace).unwrap();
    (*class.value(), settled)
}

/// The class of the reference `body`.
fn reference_class(body: &ReferenceBody, obliquity: Degree) -> (PlanetClass, Settled, Trace) {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, body);
    let (class, settled) = class_of(&mut trace, &t, &d, obliquity);
    (class, settled, trace)
}

/// Definition: an obliquity for a body whose ice caps the class does not
/// read, 0 degrees.
const NO_OBLIQUITY: Degree = Degree(0.0);

/// Callisto's reference body, moved to Ganymede's orbit round Jupiter
/// (published: 1.0704e9 m, 9.5479e-4 solar masses), in a Laplace chain
/// or not.
fn ganymede_like(laplace: bool) -> (Settled, Trace) {
    let (_, mut settled, mut trace) = reference_class(&CALLISTO, EARTH_OBLIQUITY);
    let trial = &mut settled.bare.trial;
    trial.host_mass = trace
        .leaf(
            Code::of("test.host"),
            SolarMass(9.5479e-4),
            Provenance::Input,
        )
        .unwrap();
    trial.orbit.semi_major_axis = trace
        .leaf(
            Code::of("test.a"),
            AstronomicalUnit(1.0704e9 / ASTRONOMICAL_UNIT.0),
            Provenance::Input,
        )
        .unwrap();
    trial.laplace = laplace.then(|| {
        trace
            .leaf(Code::of("test.laplace"), true, Provenance::Input)
            .unwrap()
    });
    (settled, trace)
}

#[test]
fn an_icy_moon_of_a_chain_has_two_units() {
    let (settled, mut trace) = ganymede_like(true);
    let climate = settled.climate.as_ref().unwrap();
    let terrain = crate::terrain::terrain(&settled.bare, climate, &mut trace).unwrap();
    let [episode, lid] = &terrain.units[..] else {
        panic!("{terrain:?}");
    };
    assert_eq!(*episode.renewal.value(), timeline::Renewal::TidalEpisode);
    assert_eq!(*lid.renewal.value(), timeline::Renewal::IceLid);
    assert!(episode.share.value().get() > 0.5);
    assert_eq!(episode.share.value().get() + lid.share.value().get(), 1.0);
    assert!(episode.age.value().0 < lid.age.value().0);
    // Out of a chain, the same moon keeps one unit.
    let (settled, mut trace) = ganymede_like(false);
    let climate = settled.climate.as_ref().unwrap();
    let terrain = crate::terrain::terrain(&settled.bare, climate, &mut trace).unwrap();
    assert_eq!(terrain.units.len(), 1);
}

#[test]
fn rocky_moon_in_a_chain_has_one_unit() {
    let (_, mut settled, mut trace) = reference_class(&EARTH, EARTH_OBLIQUITY);
    settled.bare.trial.laplace = Some(
        trace
            .leaf(Code::of("test.laplace"), true, Provenance::Input)
            .unwrap(),
    );
    let climate = settled.climate.as_ref().unwrap();
    let terrain = crate::terrain::terrain(&settled.bare, climate, &mut trace).unwrap();
    assert_eq!(terrain.units.len(), 1);
}

#[test]
fn the_solar_system_classifies_as_itself() {
    use PlanetClass::*;
    // Venus, Mercury, Mars and Titan are classified in the tests that
    // settle them (`settled_tests.rs`), which adds no solve (#793).
    // Photolysis leaves Callisto no methane, so no seas of it.
    let (callisto, settled, mut trace) = reference_class(&CALLISTO, EARTH_OBLIQUITY);
    assert_eq!(callisto, IceWorld);
    let climate = settled.climate.as_ref().unwrap();
    assert!(climate.liquid.is_none(), "{climate:?}");
    // Its ice lid, on a few mW/m2 of radiogenic heat, keeps an old
    // surface, saturated with craters, about 4 Ga (Zahnle et al. 2003);
    // the legacy's `callisto_has_one_old_unit` bound.
    let terrain = crate::terrain::terrain(&settled.bare, climate, &mut trace).unwrap();
    let unit = &terrain.units[0];
    assert_eq!(*unit.renewal.value(), timeline::Renewal::IceLid);
    assert!(unit.age.value().0 >= 3.0, "{terrain:?}");
    assert_eq!(
        climate.atmosphere.partial[&timeline::Gas::Ch4].value().0,
        0.0
    );
    // At water's melting point the same Callisto is neither an ice world
    // nor an ice lid: the class and the terrain read the same climate
    // (#1015).
    let mut warm = settled.clone();
    let melting = trace
        .leaf(
            Code::of("test.melting"),
            Kelvin(ZERO_CELSIUS),
            Provenance::Input,
        )
        .unwrap();
    warm.climate.as_mut().unwrap().global.surface_temperature = melting;
    let class = classify(&warm.bare.trial, &warm, &mut trace).unwrap();
    assert_ne!(*class.value(), IceWorld);
    let climate = warm.climate.as_ref().unwrap();
    let terrain = crate::terrain::terrain(&warm.bare, climate, &mut trace).unwrap();
    assert_ne!(*terrain.units[0].renewal.value(), timeline::Renewal::IceLid);
    // The ice crust, not the silicate regime, renews an ice world's
    // surface (#560): Callisto over mantle plates keeps its ice lid, at
    // the same drawn age, while the warm one, without an ice crust, takes
    // the plates' age.
    let plates = trace
        .leaf(
            Code::of("test.plates"),
            TectonicRegime::Plates,
            Provenance::Input,
        )
        .unwrap();
    let mut mobile = settled.clone();
    mobile.bare.surface.as_mut().unwrap().regime = plates;
    let terrain =
        crate::terrain::terrain(&mobile.bare, mobile.climate.as_ref().unwrap(), &mut trace)
            .unwrap();
    assert_eq!(*terrain.units[0].renewal.value(), timeline::Renewal::IceLid);
    assert_eq!(terrain.units[0].age.value(), unit.age.value());
    let episodic = trace
        .leaf(
            Code::of("test.episodic"),
            TectonicRegime::Episodic,
            Provenance::Input,
        )
        .unwrap();
    mobile.bare.surface.as_mut().unwrap().regime = episodic;
    let terrain =
        crate::terrain::terrain(&mobile.bare, mobile.climate.as_ref().unwrap(), &mut trace)
            .unwrap();
    assert_eq!(*terrain.units[0].renewal.value(), timeline::Renewal::IceLid);
    warm.bare.surface.as_mut().unwrap().regime = plates;
    let terrain =
        crate::terrain::terrain(&warm.bare, warm.climate.as_ref().unwrap(), &mut trace).unwrap();
    assert_eq!(*terrain.units[0].renewal.value(), timeline::Renewal::Plates);
    // The giants, on their trial.
    let mut trace = Trace::new();
    let (t, d) = jupiter_at(&mut trace, 5.2);
    assert_eq!(class_of(&mut trace, &t, &d, NO_OBLIQUITY).0, GasGiant);
    let (t, d) = neptune_at(&mut trace, 30.0);
    assert_eq!(class_of(&mut trace, &t, &d, NO_OBLIQUITY).0, IceGiant);
}

#[test]
fn the_class_records_the_nodes_its_rules_read() {
    let mut trace = Trace::new();
    let (t, d) = neptune_at(&mut trace, 30.0);
    let (class, _) = class_of(&mut trace, &t, &d, NO_OBLIQUITY);
    assert_eq!(class, PlanetClass::IceGiant);
    let nodes = super::settled_tests::nodes_of(&trace, codes::CLASS);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].1, NodeValue::Code(Code::of("ice-giant")));
    let from = super::tests::derived_from(&trace, nodes[0].0);
    assert_eq!(from, [t.mass.node(), t.orbit.period.node()]);
}

#[test]
fn a_close_gas_giant_is_a_hot_jupiter() {
    let mut trace = Trace::new();
    let (t, d) = jupiter_at(&mut trace, 0.05);
    assert!(t.orbit.period.value().0 <= HOT_GIANT_MAX_PERIOD.0);
    assert_eq!(
        class_of(&mut trace, &t, &d, NO_OBLIQUITY).0,
        PlanetClass::HotJupiter
    );
    let (t, d) = jupiter_at(&mut trace, 0.2);
    assert!(t.orbit.period.value().0 > HOT_GIANT_MAX_PERIOD.0);
    assert_eq!(
        class_of(&mut trace, &t, &d, NO_OBLIQUITY).0,
        PlanetClass::GasGiant
    );
}

#[test]
fn a_close_ice_giant_is_a_hot_neptune() {
    use super::enveloped::Body;
    let mut trace = Trace::new();
    // 0.08 au: a period of 8.3 days in the test's Kepler law.
    let (t, d) = neptune_at(&mut trace, 0.08);
    assert!(t.orbit.period.value().0 <= HOT_GIANT_MAX_PERIOD.0);
    let (class, settled) = class_of(&mut trace, &t, &d, NO_OBLIQUITY);
    assert!(matches!(settled.bare.body, Body::MiniNeptune { .. }));
    assert_eq!(class, PlanetClass::HotNeptune);
    let (t, d) = neptune_at(&mut trace, 30.0);
    assert_eq!(
        class_of(&mut trace, &t, &d, NO_OBLIQUITY).0,
        PlanetClass::IceGiant
    );
}

/// Definition: a water world drawn above the ice giants' line, 12 Earth
/// masses, with a tenth of it in gas (inside the ice giants' envelope
/// draw, 0.09 to 0.20 of the mass).
const BEYOND_LAW_GIANT: (f64, f64) = (12.0, 0.1);

#[test]
fn a_giant_whose_water_is_beyond_the_laws_stays_a_giant() {
    use super::enveloped::Body;
    // Task 6b: the 10 M_E line splits the envelope draw's regimes, which
    // read the trial's mass; the class reads the same mass, not the
    // condensed bulk (here (1 - 0.5) 0.9 12 + 1.2 = 6.6 M_E).
    let (mass, envelope) = BEYOND_LAW_GIANT;
    let mut trace = Trace::new();
    let t = trial(&mut trace, 1, mass, HOT_ORBIT_AU, 0.0);
    let d = Drawn::fixed(
        &t,
        &mut trace,
        EARTH_CORE_MASS_FRACTION,
        WATER_WORLD_FRACTION,
        0.0,
        Some(true),
        envelope,
        None,
        None,
    );
    let (class, settled) = class_of(&mut trace, &t, &d, NO_OBLIQUITY);
    let Body::MiniNeptune { bulk, .. } = &settled.bare.body else {
        panic!("{:?}", settled.bare.body);
    };
    assert!(bulk.mass.value().0 < TEN, "{:?}", bulk.mass);
    assert!(t.orbit.period.value().0 > HOT_GIANT_MAX_PERIOD.0);
    assert_eq!(class, PlanetClass::IceGiant);
    let nodes = super::settled_tests::nodes_of(&trace, codes::CLASS);
    let from = super::tests::derived_from(&trace, nodes[0].0);
    assert_eq!(from, [t.mass.node(), t.orbit.period.node()]);
}

/// A planet of `mass` Earth masses with `envelope` of it in gas, Earth's
/// core and a `water` share, at `au`.
fn with_envelope(
    trace: &mut Trace,
    mass: f64,
    envelope: f64,
    water: f64,
    au: f64,
) -> (Trial, Drawn) {
    let t = trial(trace, 1, mass, au, 0.0);
    let d = Drawn::fixed(
        &t,
        trace,
        EARTH_CORE_MASS_FRACTION,
        water,
        0.0,
        None,
        envelope,
        None,
        None,
    );
    (t, d)
}

#[test]
fn an_enveloped_planet_is_a_mini_neptune() {
    let mut trace = Trace::new();
    let (t, d) = with_envelope(&mut trace, 5.0, 0.02, EARTH_WATER_FRACTION, 0.5);
    let (class, settled) = class_of(&mut trace, &t, &d, NO_OBLIQUITY);
    assert_eq!(class, PlanetClass::MiniNeptune);
    assert!(settled.climate.is_none());
    // With no envelope, and a dry surface out of the runaway, it is a
    // rock, by its radius.
    let (t, d) = with_envelope(&mut trace, 5.0, 0.0, 0.0, 1.5);
    let (class, settled) = class_of(&mut trace, &t, &d, NO_OBLIQUITY);
    let radius = settled.bare.body.bulk().radius.value().0;
    // The radius of a 5 M_E rock is well over the line.
    assert!(radius >= SUPER_EARTH_MIN_RADIUS.0, "{radius}");
    assert_eq!(class, PlanetClass::SuperEarth);
}

#[test]
#[ignore = "heavy: a water world settled, 7.6 s at opt-level 0"]
fn a_planet_that_lost_its_water_is_not_an_ice_world() {
    // The case of #452 (0.22 M_E, 37 % water, hot): at 0.6 au it keeps
    // under 0.01 ocean and gives no runaway class, so only its bulk made
    // it an ice world.
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, 0.22, EARTH_CORE_MASS_FRACTION, 0.37, 0.6);
    let (class, settled) = class_of(&mut trace, &t, &d, EARTH_OBLIQUITY);
    let water = &settled.bare.surface.as_ref().unwrap().water;
    let radius = *settled.bare.body.bulk().radius.value();
    let layer = global_equivalent_layer(*water.inventory.value(), radius.into());
    assert!(layer.0 < ICE_CRUST_MIN_LAYER.0, "{layer:?}");
    assert_ne!(class, PlanetClass::IceWorld);
}

#[test]
#[ignore = "heavy: a water world settled, 6.3 s at opt-level 0"]
fn a_cold_icy_planet_stays_an_ice_world() {
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, 0.5, EARTH_CORE_MASS_FRACTION, 0.3, 4.0);
    assert_eq!(
        class_of(&mut trace, &t, &d, EARTH_OBLIQUITY).0,
        PlanetClass::IceWorld
    );
}
