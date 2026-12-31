//! Tier 1: the air of a planet, its outgassing, the cosmic shoreline, the
//! SO2 wash-out, the methane photolysis, the CO2 an ice stores, the cold
//! trap and the photochemistry, ported from
//! `legacy-final:crates/mapgen/src/planet/atmosphere.rs` (its planet
//! tests, l.1358-1825) on the reference bodies of `planet/tests.rs`, with
//! the targets of studies 21 and 23.

use super::air::{Air, air, histories, lyman_sources, released};
use super::codes;
use super::core::{CoreRecord, core};
use super::draws::Drawn;
use super::enveloped::{Body, Exposed};
use super::interior::Water as Held;
use super::regime::regime;
use super::tests::{
    CALLISTO, EARTH, EARTH_CORE_MASS_FRACTION, HOT_ORBIT_AU, MARS, MERCURY, ReferenceBody, TITAN,
    VENUS, WATER_WORLD_FRACTION, ancestry, cites_combined, derive_surface, derived_from,
    larger_exposed, reference_trial, trial, with_fluence,
};
use crate::Trial;
use crate::archetype::{ArchetypeId, TITAN_STOCK_FACTOR};
use crate::sources::{light, sources};
use crate::star::star;
use science::constants::{PASCALS_PER_BAR, TITAN_METHANE_SEEN, TITAN_N2};
use science::escape::{WATER_PER_HYDROGEN, energy_limited_loss, escape_velocity, shoreline_kept};
use science::outgassing::column_pressure;
use science::photochemistry::{
    CH4_MOLECULE_MASS, CH4_PER_LYMAN_ALPHA_PHOTON, LYMAN_ALPHA_PHOTON_ENERGY, methane_destroyed,
};
use science::radiation::gases::{AR_MOLAR_MASS, PartialPressures, Weights};
use science::units::{
    AstronomicalUnit, Bar, Dex, EarthFlux, EarthMass, Fraction, Gyr, Kilogram, Metre, Pascal,
    SolarMass,
};
use science::volatiles::{ICE_CH4, ICE_CO2, ROCK_CO2};
use timeline::{
    Atmosphere, BodyPath, Code, Gas, NodeId, Provenance, Seed, StellarSources, TargetOutcome,
    TectonicRegime, Trace, Traced, Water,
};

/// Definition: the surface pressure below which a world is airless, no
/// sky and no clouds, 1e-4 bar: legacy's `AIRLESS_BAR`
/// (`legacy-final:crates/mapgen/src/atmosphere.rs` l.25), the class
/// threshold of the climate (#659).
const AIRLESS_BAR: f64 = 1e-4;

/// Source: Venus's surface pressure, 92 bar, about 96.5 % CO2 and 3.5 %
/// N2 (3.2 bar) (NASA Venus fact sheet): legacy's test bands around them,
/// a total of 60 to 120 bar, CO2 above 90 % and 1 to 6 bar of N2.
const VENUS_TOTAL: (f64, f64) = (60.0, 120.0);
/// Source: see [`VENUS_TOTAL`].
const VENUS_CO2_SHARE: f64 = 0.9;
/// Source: see [`VENUS_TOTAL`].
const VENUS_N2: (f64, f64) = (1.0, 6.0);

/// Source: Earth's N2 as a weight, 0.746 bar: dry air of 5.1352e18 kg
/// (Trenberth & Smith 2005, J. Climate 18, 864, abstract), 78.08 % of it
/// by volume at a mean molecular weight of 28.97 (NASA Earth fact sheet),
/// on Earth's surface at 9.80665 m/s^2 (study 23 of the Wiki; the 0.78
/// bar often quoted is the volume share of a bar, not a weight).
const EARTH_N2: f64 = 0.746;

/// Definition: the test's own tolerance round [`EARTH_N2`], 10 %, no
/// source: the chain is fitted on it
/// (`science::outgassing::NITROGEN_RECYCLED_UNDER_PLATES`, 0.7458 bar),
/// and the band lets an input of the reference Earth move without
/// pinning the fit to its digits.
const EARTH_N2_TOLERANCE: f64 = 0.1;

/// Source: an abiotic Earth keeps no CH4 or NH3, and Callisto no CH4:
/// legacy's test bound, 1e-3 bar (`legacy-final` `atmosphere.rs`,
/// `earth_has_no_abiotic_methane_or_ammonia` and
/// `ganymede_and_callisto_lose_their_methane_to_photolysis`), Earth's
/// 1.9 ppm of CH4 being life's.
const NO_METHANE_OR_AMMONIA: f64 = 1e-3;

/// Source: Titan's CH4, about 5 % of its 1.47 bar at the surface
/// (Niemann et al. 2005, Nature 438, 779, Huygens GCMS): legacy's test
/// bound, 0.01 bar (`legacy-final` `atmosphere.rs`,
/// `titan_keeps_its_methane`).
const TITAN_METHANE_MIN: f64 = 0.01;

/// Definition: a tolerance round [`TITAN_N2`], 10 %, as
/// [`EARTH_N2_TOLERANCE`]: not a fit, a test choice round a value the
/// chain is fitted on (`science::outgassing::AMMONIA_DECOMPOSED`), so
/// that an input of the reference Titan can move without pinning the fit
/// to its digits.
pub(super) const TITAN_N2_TOLERANCE: f64 = 0.1;

/// Definition: legacy's own test band on Titan's surface pressure, 0.5
/// to 5 bar round its 1.467 bar (`legacy-final` `atmosphere.rs`,
/// `titan_keeps_a_thick_nitrogen_atmosphere`), a test choice that legacy
/// read after the climate, not a published range. Read here on the bare
/// air's N2 and photolysed CH4, which hold more than the air after the
/// climate (its seas' methane not yet condensed), so the upper bound
/// holds a fortiori after it.
const TITAN_TOTAL: (f64, f64) = (0.5, 5.0);

/// Source: Earth's SO2 is a trace, well below a ppm of its bar (NASA
/// Earth fact sheet lists none): legacy's test bound, 1e-6 bar.
const EARTH_SO2_MAX: f64 = 1e-6;

/// Definition: a tolerance round [`TITAN_METHANE_SEEN`], 10 %, as
/// [`TITAN_N2_TOLERANCE`]: a test choice round a value the chain is
/// fitted on (`science::photochemistry::METHANE_PULSE_SHARE`).
const TITAN_METHANE_TOLERANCE: f64 = 0.1;

/// Source: Venus's SO2, about 150 ppm of 92 bar (Bertaux et al. 2007,
/// Marcq et al. 2018): legacy's test band, 0.008 to 0.02 bar.
const VENUS_SO2: (f64, f64) = (0.008, 0.02);

/// Source: Mars's SO2 upper limit, about 0.3 ppb (Encrenaz et al. 2011):
/// legacy's test bound, 1e-6 bar.
const MARS_SO2_MAX: f64 = 1e-6;

/// Source: Mars's surface pressure, about 6 mbar (NASA Mars fact sheet):
/// legacy's test band, 2 to 50 mbar.
const MARS_TOTAL: (f64, f64) = (0.002, 0.05);

/// Source: Earth's ocean on its sea floor changes nothing: legacy's test
/// bound on the share released under it.
const EARTH_RELEASED_MIN: f64 = 0.999_99;

/// Source: an Earth of 30 % water lets about a thousandth of its
/// outgassing through, the few bar of CO2 before the thermostat that Kite
/// & Ford 2018 find on waterworlds (`science::outgassing`, study 21,
/// part 5): legacy's test band.
const DEEP_RELEASED: (f64, f64) = (5e-4, 2e-3);

/// Definition: the water fraction of legacy's deep-ocean Earth, 30 %.
const DEEP_WATER_FRACTION: f64 = 0.3;

/// Source: Earth's oceans, 1.4e21 kg (Charette & Smith 2010, the
/// [`EARTH`] fixture's 1.37e21 kg rounded as in legacy's test).
const EARTH_OCEANS_KG: f64 = 1.4e21;

/// Definition: a relative tolerance on a value computed two ways.
const ROUNDING: f64 = 1e-12;

/// Source: Earth's argon as a weight, 0.0127 bar: 9340 ppm of the dry
/// air by volume (NASA Earth fact sheet) is 1.288 % of its 5.1352e18 kg
/// (Trenberth & Smith 2005) at 39.95 against 28.97 g/mol, on Earth's
/// surface (study 29 of the Wiki, derived).
const EARTH_AR: f64 = 0.0127;

/// Definition: study 29's tolerance round [`EARTH_AR`], 10 %: the share
/// degassed is fitted on Earth's air (Marty 2012's mass balance), so the
/// test checks the chain, as [`EARTH_N2_TOLERANCE`] does.
const EARTH_AR_TOLERANCE: f64 = 0.1;

/// Source: Venus's Ar-40, (1.61 ± 0.54)e16 kg (Kaula 1999, Icarus 139,
/// 32, as Warren & Kite 2023, PNAS 120, e2209751120, quote it), 4.03e17
/// mol, and study 29's tolerance, a factor 2 (Kaula's ±34 % and the
/// spread of the potassium). Not an independent check of the episodic
/// lid's share: putting the episodic lid with the stagnant one rests on
/// Venus's Ar-40 (`argon_degassed_share`).
const VENUS_AR_MOL: (f64, f64) = (4.03e17, 2.0);

/// Source: Titan's Ar-40, 3.39 ± 0.12e-5 of its air (Niemann et al. 2010,
/// J. Geophys. Res. 115, E12006, eq. 10) over its 9.04e18 kg at 27.34
/// g/mol, 1.121e16 mol (study 29, derived), and study 29's tolerance, a
/// factor 3 (its rock's potassium is the chondritic 870 ug/g since #1354,
/// which puts the model at 1.7 times the measured argon; its ocean and
/// shoreline are the model's).
const TITAN_AR_MOL: (f64, f64) = (1.121e16, 3.0);

/// Source: Mars's Ar-40, 1.93 % of its 2.5e16 kg of air at 43.49 g/mol
/// (Mahaffy et al. 2013, Science 341, 263, abstract; NASA Mars fact
/// sheet), 1.11e16 mol (study 29, derived). The chain keeps about 0.02 of
/// it: the shoreline takes the same share of the argon as of the early
/// air, a departure (#699).
const MARS_AR_MOL: f64 = 1.11e16;

/// Definition: a relative tolerance on a mass solved back from a ratio
/// of two pressures, 1e-9: the subtraction loses a few digits.
const SOLVED: f64 = 1e-9;

/// A planet up to its core, as the chain derives it before the air.
struct Planet {
    trace: Trace,
    trial: Trial,
    drawn: Drawn,
    body: Body,
    surface: Traced<Kilogram>,
    water: Water,
    regime: Traced<TectonicRegime>,
    core: CoreRecord,
}

impl Planet {
    /// The atmosphere and the water of [`Self::made`].
    fn air(&mut self) -> (Atmosphere, Water) {
        let a = self.made();
        (a.atmosphere, a.water)
    }

    /// The air of the planet, recorded in its trace.
    fn made(&mut self) -> Air {
        air(
            &self.trial,
            &self.drawn,
            &self.body,
            &self.body.exposed(),
            self.surface,
            &self.water,
            &self.regime,
            &self.core,
            &mut self.trace,
        )
        .unwrap()
    }
}

/// `t` of composition `drawn` up to its core, on its formed body: the
/// reference bodies that run away hold no water, so lose no steam; a
/// planet that does is read here before the chain rebuilds it.
fn up_to_core(mut trace: Trace, t: Trial, drawn: Drawn) -> Planet {
    let (body, h, w, surface) = derive_surface(&mut trace, &t, &drawn);
    let r = regime(&t, &body, &h, &w, &mut trace).unwrap();
    let Body::Rocky(rocky) = &body else {
        panic!("a planet with a surface is rocky")
    };
    let k = core(&t, rocky, &r, &mut trace).unwrap();
    Planet {
        trace,
        trial: t,
        drawn,
        body,
        surface,
        water: w,
        regime: r,
        core: k,
    }
}

/// The reference `body` up to its core.
fn planet(body: &ReferenceBody) -> Planet {
    let mut trace = Trace::new();
    let (t, drawn) = reference_trial(&mut trace, body);
    up_to_core(trace, t, drawn)
}

/// Definition: a Callisto that formed inside its ice line, at 10 au: a dry
/// body, its water in its mantle, as cold as Callisto.
const FAR_ICE_LINE: AstronomicalUnit = AstronomicalUnit(10.0);

/// The dry Callisto of [`FAR_ICE_LINE`], up to its core.
fn dry_callisto() -> Planet {
    let mut trace = Trace::new();
    let mut t = trial(&mut trace, 1, CALLISTO.mass, CALLISTO.orbit, 0.0);
    t.ice_line = trace
        .leaf(Code::of("test.ice-line"), FAR_ICE_LINE, Provenance::Input)
        .unwrap();
    let drawn = Drawn::fixed(
        &t,
        &mut trace,
        CALLISTO.core_mass_fraction,
        0.0,
        0.0,
        Some(false),
        0.0,
        None,
        None,
    );
    let p = up_to_core(trace, t, drawn);
    assert!(matches!(&p.body, Body::Rocky(rocky) if rocky.water == Held::InMantle));
    p
}

/// The partial pressure of `gas`, bar.
fn partial(a: &Atmosphere, gas: Gas) -> f64 {
    a.partial[&gas].value().0
}

/// The partial pressures of the air `a`, whose gases are weights
/// (`Weights::partial_pressures`, issue #749): what a measured share by
/// volume is compared with.
fn moles(a: &Atmosphere) -> PartialPressures {
    let w = |gas: Gas| a.partial.get(&gas).map_or(0.0, |p| p.value().0);
    Weights {
        n2: w(Gas::N2),
        co2: w(Gas::Co2),
        h2o: w(Gas::H2o),
        ch4: w(Gas::Ch4),
        nh3: w(Gas::Nh3),
        so2: w(Gas::So2),
        o2: w(Gas::O2),
        ar: w(Gas::Ar),
    }
    .partial_pressures()
}

/// The surface pressure, bar.
fn total(a: &Atmosphere) -> f64 {
    a.surface_pressure.value().0
}

/// The number a node of `trace` holds.
fn number(trace: &Trace, node: timeline::NodeId) -> f64 {
    match &trace.node(node).unwrap().value {
        timeline::NodeValue::Number { value, .. } => *value,
        value => panic!("{value:?} is not a number"),
    }
}

/// The node of code `code` that `node` is or derives from; the latest
/// recorded when there are several.
fn ancestor(trace: &Trace, node: NodeId, code: &'static str) -> NodeId {
    ancestry(trace, node)
        .into_iter()
        .rev()
        .find(|&n| trace.node(n).unwrap().code == Code::of(code))
        .unwrap_or_else(|| panic!("{node:?} does not derive from {code}"))
}

/// The codes of the outgassed and kept partial pressures of `gas`.
fn codes_of(gas: Gas) -> (&'static str, &'static str) {
    let (_, outgassed, kept, _) = codes::AIR_GASES
        .into_iter()
        .find(|(g, ..)| *g == gas)
        .unwrap();
    (outgassed, kept)
}

/// The outgassed partial pressure of `gas` the final `partial` derives
/// from, bar.
fn outgassed(p: &Planet, gas: Gas, partial: &Traced<Bar>) -> f64 {
    number(
        &p.trace,
        ancestor(&p.trace, partial.node(), codes_of(gas).0),
    )
}

/// The partial pressure of `gas` the shoreline kept, which the final
/// `partial` derives from.
fn kept(p: &Planet, gas: Gas, partial: &Traced<Bar>) -> NodeId {
    ancestor(&p.trace, partial.node(), codes_of(gas).1)
}

#[test]
fn venus_has_ninety_bars_of_co2() {
    let a = planet(&VENUS).air().0;
    let t = total(&a);
    assert!((VENUS_TOTAL.0..=VENUS_TOTAL.1).contains(&t), "{a:?}");
    // The fact sheet's shares are by volume: the air's partial pressures.
    let p = moles(&a);
    assert!(p.co2 / t > VENUS_CO2_SHARE, "{p:?}");
    assert!((VENUS_N2.0..=VENUS_N2.1).contains(&p.n2), "{p:?}");
}

#[test]
fn earth_has_a_bar_of_nitrogen() {
    let a = planet(&EARTH).air().0;
    let n2 = partial(&a, Gas::N2);
    assert!((n2 / EARTH_N2 - 1.0).abs() < EARTH_N2_TOLERANCE, "{a:?}");
}

#[test]
fn earths_air_keeps_no_sulphur_dioxide() {
    let a = planet(&EARTH).air().0;
    assert!(partial(&a, Gas::So2) < EARTH_SO2_MAX, "{a:?}");
}

#[test]
fn venus_keeps_its_sulphur_dioxide() {
    let a = planet(&VENUS).air().0;
    // 150 ppm of 92 bar by volume: the SO2's partial pressure.
    let so2 = moles(&a).so2;
    assert!((VENUS_SO2.0..=VENUS_SO2.1).contains(&so2), "{a:?}");
}

#[test]
fn mars_keeps_little_sulphur_dioxide() {
    let a = planet(&MARS).air().0;
    assert!(partial(&a, Gas::So2) < MARS_SO2_MAX, "{a:?}");
}

#[test]
fn mars_keeps_a_trace() {
    let a = planet(&MARS).air().0;
    let t = total(&a);
    assert!((MARS_TOTAL.0..=MARS_TOTAL.1).contains(&t), "{a:?}");
}

#[test]
fn mercury_is_airless() {
    let a = planet(&MERCURY).air().0;
    assert!(total(&a) < AIRLESS_BAR, "{a:?}");
}

#[test]
fn a_dynamo_shields_the_air() {
    let mut mars = planet(&MARS);
    let shielded = |dynamo: bool, p: &mut Planet| {
        p.core.dynamo = p
            .trace
            .leaf(Code::of("test.dynamo"), dynamo, Provenance::Input)
            .unwrap();
        p.air().0
    };
    let bare = shielded(false, &mut mars);
    let kept = shielded(true, &mut mars);
    let co2 = &kept.partial[&Gas::Co2];
    let out = outgassed(&mars, Gas::Co2, co2);
    let (a, b) = (total(&bare), total(&kept));
    assert!(out > 0.0);
    assert!(b > a && a > 0.0, "{a} {b}");
    assert!(co2.value().0 <= out);
}

#[test]
fn a_deep_ocean_holds_back_what_the_mantle_outgasses() {
    let earth = planet(&EARTH);
    let share = released(&earth.body, &earth.water).get();
    assert!(share > EARTH_RELEASED_MIN, "{share}");
    // An Earth of 30 % water, a water world, lets about a thousandth
    // through.
    let mut trace = Trace::new();
    let (t, _) = reference_trial(&mut trace, &EARTH);
    let drawn = Drawn::fixed(
        &t,
        &mut trace,
        EARTH_CORE_MASS_FRACTION,
        DEEP_WATER_FRACTION,
        0.0,
        Some(true),
        0.0,
        None,
        None,
    );
    let deep = up_to_core(trace, t, drawn);
    let share = released(&deep.body, &deep.water).get();
    assert!(
        (DEEP_RELEASED.0..=DEEP_RELEASED.1).contains(&share),
        "{share}"
    );
}

#[test]
fn a_runaway_keeps_its_water_as_vapour() {
    let mut earth = planet(&EARTH);
    let steam = |runaway: bool, kept: f64, p: &mut Planet| {
        p.water = Water {
            inventory: p
                .trace
                .leaf(Code::of("test.water"), Kilogram(kept), Provenance::Input)
                .unwrap(),
            runaway: p
                .trace
                .leaf(Code::of("test.runaway"), runaway, Provenance::Input)
                .unwrap(),
            ..p.water
        };
        p.air()
    };
    let (a, w) = steam(true, EARTH_OCEANS_KG, &mut earth);
    let vapour = &a.partial[&Gas::H2o];
    assert!(vapour.value().0 > 1.0, "{a:?}");
    // The water left is the vapour the shoreline kept, back in kilograms:
    // the oceans times the shoreline's share, derived from them.
    let from = derived_from(&earth.trace, w.inventory.node());
    assert_eq!(
        earth.trace.node(w.inventory.node()).unwrap().code,
        Code::of(codes::WATER_INVENTORY)
    );
    assert_eq!(from[0], earth.water.inventory.node());
    let shoreline = derived_from(&earth.trace, vapour.node())[1];
    assert_eq!(from[1], shoreline);
    let share = vapour.value().0 / outgassed(&earth, Gas::H2o, vapour);
    let kept = w.inventory.value().0;
    assert!((kept / (EARTH_OCEANS_KG * share) - 1.0).abs() < ROUNDING);
    assert!(kept <= EARTH_OCEANS_KG);
    assert_eq!(w.runaway, earth.water.runaway);

    let (a, _) = steam(true, 0.0, &mut earth);
    assert_eq!(partial(&a, Gas::H2o), 0.0);
    // Out of a runaway the water is in the oceans, and stays as it was.
    let (a, w) = steam(false, EARTH_OCEANS_KG, &mut earth);
    assert_eq!(partial(&a, Gas::H2o), 0.0);
    assert_eq!(w, earth.water);
}

#[test]
fn no_xuv_keeps_the_whole_air() {
    let mut mars = planet(&MARS);
    mars.trial = with_fluence(&mut mars.trace, &mars.trial, 0.0);
    let a = mars.air().0;
    for (gas, p) in &a.partial {
        let out = outgassed(&mars, *gas, p);
        let kept = number(&mars.trace, kept(&mars, *gas, p));
        assert!(out.is_finite() && kept.is_finite(), "{gas:?}");
        if *gas != Gas::So2 {
            assert_eq!(kept, out, "{gas:?}");
        }
    }
    assert!(partial(&a, Gas::Co2) > 0.0);
    assert!(total(&a).is_finite());
}

#[test]
fn each_partial_cites_its_outgassing_and_the_shoreline() {
    let mut venus = planet(&VENUS);
    let a = venus.air().0;
    let trace = &venus.trace;
    let code = |id| trace.node(id).unwrap().code.clone();
    let co2 = kept(&venus, Gas::Co2, &a.partial[&Gas::Co2]);
    let shoreline = derived_from(trace, co2)[1];
    assert_eq!(code(shoreline), Code::of(codes::AIR_SHORELINE_KEPT));
    // The shoreline's share derives from the bulk mass and radius, the
    // XUV fluence and the dynamo (ledger ruling 1: no escape velocity
    // node).
    let bulk = venus.body.bulk();
    let from = derived_from(trace, shoreline);
    assert_eq!(
        [from[0], from[1], from[3]],
        [
            bulk.mass.node(),
            bulk.radius.node(),
            venus.core.dynamo.node()
        ]
    );
    assert!(cites_combined(
        trace,
        &from[2..3],
        codes::XUV_FLUENCE,
        venus.trial.sources.primary().xuv.fluence.node(),
    ));
    assert_eq!(a.partial.len(), codes::AIR_GASES.len());
    for (gas, p) in &a.partial {
        let (outgassed, _) = codes_of(*gas);
        let kept = kept(&venus, *gas, p);
        let from = derived_from(trace, kept);
        assert_eq!(code(from[0]), Code::of(outgassed), "{gas:?}");
        assert_eq!(from[1], shoreline, "{gas:?}");
        if *gas == Gas::So2 {
            assert_eq!(from.len(), 3);
            assert_eq!(code(from[2]), Code::of(codes::AIR_SO2_KEPT));
        } else {
            assert_eq!(from.len(), 2, "{gas:?}");
        }
    }
    // The outgassing derives from the regime, and from the surface water
    // whose volatiles its ice term carries.
    let co2 = derived_from(trace, co2)[0];
    assert!(derived_from(trace, co2).contains(&venus.regime.node()));
    assert!(derived_from(trace, co2).contains(&venus.surface.node()));
    // The pressure is the sum of the partials, from them.
    let partials: Vec<_> = a.partial.values().map(Traced::node).collect();
    assert_eq!(derived_from(trace, a.surface_pressure.node()), partials);
    let sum: f64 = a.partial.values().map(|p| p.value().0).sum();
    assert_eq!(total(&a), sum);
}

// Review M1: a hot water world, its water beyond the laws and recorded
// apart from its condensed bulk, holds its steam and its air with its
// whole mass, the bulk mass plus that water, at the condensed radius.
#[test]
fn a_hot_water_world_holds_its_air_with_its_whole_mass() {
    let mut trace = Trace::new();
    let t = trial(&mut trace, 1, 1.0, HOT_ORBIT_AU, 0.0);
    let drawn = Drawn::fixed(
        &t,
        &mut trace,
        EARTH_CORE_MASS_FRACTION,
        WATER_WORLD_FRACTION,
        0.0,
        Some(true),
        0.0,
        None,
        None,
    );
    let mut p = up_to_core(trace, t, drawn);
    let Body::Rocky(rocky) = &p.body else {
        panic!("a planet with a surface is rocky")
    };
    let Held::BeyondLaw { mass: beyond, .. } = rocky.water else {
        panic!("{:?}", rocky.water)
    };
    let bulk = p.body.bulk().clone();
    let whole = Kilogram(Kilogram::from(*bulk.mass.value()).0 + beyond.value().0);
    let radius = Metre::from(*bulk.radius.value());
    let fluence = *p.trial.sources.primary().xuv.fluence.value();
    let xuv = p.trial.sources.primary().xuv.fluence.node();

    // The steam lost: 9 kg of water per kg of hydrogen lost at the whole
    // mass, capped by the bulk water.
    assert!(*p.water.runaway.value());
    let lost = *derived_from(&p.trace, p.water.inventory.node())
        .last()
        .unwrap();
    assert_eq!(
        p.trace.node(lost).unwrap().code,
        Code::of(codes::WATER_STEAM_LOST)
    );
    let water = WATER_WORLD_FRACTION * Kilogram::from(*p.trial.mass.value()).0;
    // Erkaev et al. 2007, eqs. 5 and 11, worked from the trial.
    let xi = Metre::from(*p.trial.orbit.semi_major_axis.value()).0
        * (whole.0 / (3.0 * Kilogram::from(*p.trial.sources.primary().mass.value()).0)).cbrt()
        / radius.0;
    let k = Fraction::new((xi - 1.0).powi(2) * (2.0 * xi + 1.0) / (2.0 * xi.powi(3))).unwrap();
    let steam = (WATER_PER_HYDROGEN * energy_limited_loss(radius, whole, fluence, k).0).min(water);
    let value = number(&p.trace, lost);
    assert!((value / steam - 1.0).abs() < ROUNDING, "{value} {steam}");
    let from = derived_from(&p.trace, lost);
    assert!(from.contains(&bulk.mass.node()) && from.contains(&beyond.node()));

    // The shoreline: the escape velocity of the whole mass.
    let a = p.air().0;
    let shoreline = ancestor(
        &p.trace,
        a.partial[&Gas::Co2].node(),
        codes::AIR_SHORELINE_KEPT,
    );
    let share = shoreline_kept(
        escape_velocity(whole, radius),
        fluence,
        *p.core.dynamo.value(),
    )
    .unwrap()
    .get();
    let value = number(&p.trace, shoreline);
    assert!((value / share - 1.0).abs() < ROUNDING, "{value} {share}");
    // The fluence of all the stars, one node citing each star's (#1183).
    let all = ancestor(&p.trace, shoreline, codes::XUV_FLUENCE);
    assert_eq!(derived_from(&p.trace, all), vec![xuv]);
    assert_eq!(
        derived_from(&p.trace, shoreline),
        vec![
            bulk.mass.node(),
            beyond.node(),
            bulk.radius.node(),
            all,
            p.core.dynamo.node(),
        ]
    );
}

/// The share of its air a moon of Mars's mass at 1 au keeps round a planet
/// of `host`, with a dynamo or not, and the node of that share cites the
/// planet's mass.
fn moon_kept(host: EarthMass, dynamo: bool) -> f64 {
    let mut p = planet(&MARS);
    let mass = p.trace.leaf(
        Code::of("test.host-mass"),
        SolarMass::from(Kilogram::from(host)),
        Provenance::Input,
    );
    p.trial.host_mass = mass.unwrap();
    p.trial.orbit.host = BodyPath::Planet { rank: 0 };
    let flag = p
        .trace
        .leaf(Code::of("test.dynamo"), dynamo, Provenance::Input);
    p.core.dynamo = flag.unwrap();
    let a = p.air().0;
    let code = codes::AIR_SHORELINE_KEPT;
    let kept = ancestor(&p.trace, a.partial[&Gas::N2].node(), code);
    assert!(derived_from(&p.trace, kept).contains(&p.trial.host_mass.node()));
    number(&p.trace, kept)
}

/// #559: the plasma takes its weight from the gases, each in proportion to
/// its own, then from the frozen CO2, and a runaway's vapour goes with
/// them.
#[test]
fn the_plasma_takes_the_gases_then_the_frost() {
    let spare = |lost: f64| {
        let mut p = planet(&MARS);
        let mut leaf = |value: f64| {
            let code = Code::of("test.weight");
            p.trace.leaf(code, Bar(value), Provenance::Input).unwrap()
        };
        let mut partial = [(Gas::N2, leaf(3.0)), (Gas::Co2, leaf(1.0))].into();
        let (lost, mut stock, mut frost) = (leaf(lost), leaf(5.0), leaf(2.0));
        let mut water = p.water.clone();
        let steam = p
            .trace
            .leaf(Code::of("test.runaway"), true, Provenance::Input);
        water.runaway = steam.unwrap();
        let ocean = Code::of("test.ocean");
        let ocean = p.trace.leaf(ocean, Kilogram(8.0), Provenance::Input);
        water.inventory = ocean.unwrap();
        let co2 = (&mut stock, &mut frost);
        super::air::spared(lost, &mut partial, co2, &mut water, &mut p.trace).unwrap();
        let left = |gas| partial[&gas].value().0;
        assert!(derived_from(&p.trace, partial[&Gas::N2].node()).contains(&lost.node()));
        [
            left(Gas::N2),
            left(Gas::Co2),
            stock.value().0,
            frost.value().0,
            water.inventory.value().0,
        ]
    };
    assert_eq!(spare(0.0), [3.0, 1.0, 5.0, 2.0, 8.0]);
    assert_eq!(spare(1.0), [2.25, 0.75, 4.75, 2.0, 6.0]);
    assert_eq!(spare(5.0), [0.0, 0.0, 3.0, 1.0, 0.0]);
    assert_eq!(spare(60.0), [0.0, 0.0, 0.0, 0.0, 0.0]);
}

/// #559: a moon loses air to the plasma of a planet of 10 Earth masses or
/// more, no other body does, and the loss reads the photochemistry's gases.
#[test]
fn only_a_giants_moon_loses_air_to_a_plasma() {
    let from = |host: f64, moon: bool| {
        let mut p = planet(&MARS);
        let mass = SolarMass::from(Kilogram::from(EarthMass(host)));
        let mass = p
            .trace
            .leaf(Code::of("test.host-mass"), mass, Provenance::Input);
        p.trial.host_mass = mass.unwrap();
        let radius = Code::of("test.host-radius");
        let radius = p
            .trace
            .leaf(radius, science::units::EarthRadius(4.0), Provenance::Input);
        p.trial.host_radius = moon.then_some(radius.unwrap());
        let air = p.air().0;
        let n2 = p.trace.node(air.partial[&Gas::N2].node()).unwrap().clone();
        let timeline::Origin::Derived { from } = n2.origin else {
            panic!("a derived N2");
        };
        let code = |n: &NodeId| p.trace.node(*n).unwrap().code.as_str().to_owned();
        (
            n2.code.as_str().to_owned(),
            from.iter().map(code).collect::<Vec<_>>(),
        )
    };
    let (code, causes) = from(10.1, true);
    assert_eq!(code, codes::AIR_SPARED_N2);
    for cause in [codes::AIR_PLASMA_LOSS, codes::AIR_PHOTOCHEMISTRY_N2] {
        assert!(causes.iter().any(|c| c == cause), "{causes:?}");
    }
    assert_eq!(from(9.9, true).0, codes::AIR_PHOTOCHEMISTRY_N2);
    assert_eq!(from(10.1, false).0, codes::AIR_PHOTOCHEMISTRY_N2);
}

/// #658: a moon's own dynamo shields its air round a small planet, not
/// round a giant; a moon without a dynamo keeps the same air round both.
#[test]
fn a_giants_moon_is_not_shielded_by_its_dynamo() {
    let (small, giant) = (EarthMass(9.9), EarthMass(10.1));
    let bare = moon_kept(small, false);
    assert!(moon_kept(small, true) > 2.0 * bare, "{bare}");
    assert_eq!(moon_kept(giant, true), bare);
    assert_eq!(moon_kept(giant, false), bare);
}

#[test]
fn the_ice_is_the_water_at_the_surface() {
    // A dry Earth's ice term carries the volatiles of its ocean, the
    // surface share of its bulk water, not of the water in its mantle
    // (legacy fed it the ocean): its N2 is the rock's and the ocean's.
    let mut earth = planet(&EARTH);
    assert_eq!(
        earth.trace.node(earth.surface.node()).unwrap().code,
        Code::of(codes::WATER_SURFACE)
    );
    let a = earth.air().0;
    let n2 = ancestor(
        &earth.trace,
        a.partial[&Gas::N2].node(),
        codes::AIR_OUTGASSED_N2,
    );
    assert!(derived_from(&earth.trace, n2).contains(&earth.surface.node()));
    // Its magnitude: CO2 and CH4 share every factor but their mass (both
    // recycled alike under plates, no scatter), CH4 coming from the ice
    // alone, so their ratio gives the ice back:
    // `CO2 / CH4 = (ROCK_CO2 r + ICE_CO2 i) / (ICE_CH4 i)`.
    let co2 = outgassed(&earth, Gas::Co2, &a.partial[&Gas::Co2]);
    let ch4 = outgassed(&earth, Gas::Ch4, &a.partial[&Gas::Ch4]);
    let w = earth.drawn.water_fraction.value().get();
    let refractory = (1.0 - w) * Kilogram::from(*earth.trial.mass.value()).0;
    let ice = ROCK_CO2 * refractory / (ICE_CH4 * co2 / ch4 - ICE_CO2);
    let surface = earth.surface.value().0;
    assert!((ice / surface - 1.0).abs() < SOLVED, "{ice} {surface}");
}

#[test]
fn earth_has_no_abiotic_methane_or_ammonia() {
    let a = planet(&EARTH).air().0;
    let (ch4, nh3) = (partial(&a, Gas::Ch4), partial(&a, Gas::Nh3));
    assert!(ch4 < NO_METHANE_OR_AMMONIA, "{a:?}");
    assert!(nh3 < NO_METHANE_OR_AMMONIA, "{a:?}");
}

#[test]
fn titan_keeps_its_methane() {
    // The young pulse outruns the photolysis of its window (study 89
    // § 10): the stock the photolysis leaves is the methane seen in
    // Titan's air and seas, which the pulse is fitted on.
    let mut titan = planet(&TITAN);
    let a = titan.air().0;
    let ch4 = &a.partial[&Gas::Ch4];
    assert!(ch4.value().0 > TITAN_METHANE_MIN, "{a:?}");
    let photolysed = ancestor(&titan.trace, ch4.node(), codes::AIR_PHOTOLYSED_CH4);
    let left = number(&titan.trace, photolysed);
    assert!(
        (left / TITAN_METHANE_SEEN.0 - 1.0).abs() < TITAN_METHANE_TOLERANCE,
        "{left} against {}",
        TITAN_METHANE_SEEN.0
    );
}

/// Definition: the age of a Titan younger than the reference one, Gyr.
const YOUNG_TITAN: Gyr = Gyr(0.3);

/// Definition: the age of the reference Titan, 4.567 Gyr, the one
/// `METHANE_PULSE_SHARE` is fitted at.
const REFERENCE_TITAN_AGE: Gyr = Gyr(4.567);

/// The reference Titan up to its core, at [`YOUNG_TITAN`].
fn young_titan() -> Planet {
    let mut trace = Trace::new();
    let (mut t, drawn) = reference_trial(&mut trace, &TITAN);
    t.age = trace
        .leaf(Code::of("test.young-age"), YOUNG_TITAN, Provenance::Input)
        .unwrap();
    up_to_core(trace, t, drawn)
}

/// The outgassed CH4 of `air`, bar, which cites the age of `p` once.
fn methane_citing_the_age(p: &Planet, air: &Atmosphere) -> f64 {
    let ch4 = ancestor(
        &p.trace,
        air.partial[&Gas::Ch4].node(),
        codes::AIR_OUTGASSED_CH4,
    );
    let ages = derived_from(&p.trace, ch4)
        .into_iter()
        .filter(|n| *n == p.trial.age.node());
    assert_eq!(ages.count(), 1);
    number(&p.trace, ch4)
}

/// #1555: a young Titan has released its methane at the old one's mean
/// rate, and all of its other gases; an asked one still outgasses what
/// leaves Titan's stock, past that share of its whole inventory.
#[test]
fn a_young_titan_has_released_part_of_its_methane() {
    let released = |mut p: Planet| {
        let a = p.air().0;
        let per_ammonia = |bar: f64| bar / outgassed(&p, Gas::Nh3, &a.partial[&Gas::Nh3]);
        [
            per_ammonia(methane_citing_the_age(&p, &a)),
            per_ammonia(outgassed(&p, Gas::N2, &a.partial[&Gas::N2])),
            per_ammonia(outgassed(&p, Gas::So2, &a.partial[&Gas::So2])),
        ]
    };
    let (young, old) = (released(young_titan()), released(planet(&TITAN)));
    let share = YOUNG_TITAN.0 / REFERENCE_TITAN_AGE.0;
    for (i, expected) in [share, 1.0, 1.0].into_iter().enumerate() {
        let ratio = young[i] / old[i];
        assert!((ratio / expected - 1.0).abs() < ROUNDING, "{i}: {ratio}");
    }
    let mut asked = young_titan();
    asked.trial.archetype = Some(ArchetypeId(Code::of("titan-like")));
    let air = asked.made();
    assert_eq!(*air.methane_target.unwrap().value(), TargetOutcome::Reached);
    let ch4 = methane_citing_the_age(&asked, &air.atmosphere);
    let inventory = methane_inventory(&asked);
    assert!(ch4 > share * inventory, "{ch4} {inventory}");
}

/// #1565: the fallout is that of the methane destroyed, neither the kept
/// nor the left: Titan's covers its ground, and the same Titan whose star
/// sends it no light destroys none and stays clean.
#[test]
fn only_destroyed_methane_leaves_a_fallout() {
    let mut titan = planet(&TITAN);
    assert!(*titan.made().fallout.value());
    let mut dark = planet(&TITAN);
    let mut source = dark.trial.sources.primary().clone();
    source.flux = dark
        .trace
        .leaf(Code::of("test.dark"), EarthFlux(0.0), Provenance::Input)
        .unwrap();
    dark.trial.sources = StellarSources::new(vec![source]).unwrap();
    let air = dark.made();
    assert!(partial(&air.atmosphere, Gas::Ch4) > TITAN_METHANE_MIN);
    assert!(!*air.fallout.value());
}

#[test]
fn titan_holds_its_nitrogen() {
    // Titan's N2 comes from its NH3, the share its interior decomposes,
    // not from N2 ice: its ice formed too warm to trap any (study 28).
    let mut titan = planet(&TITAN);
    let a = titan.air().0;
    let n2 = partial(&a, Gas::N2);
    assert!((n2 / TITAN_N2.0 - 1.0).abs() < TITAN_N2_TOLERANCE, "{a:?}");
    // The bare air, its N2 and the methane the photolysis left (over
    // `TITAN_METHANE_SEEN`, `titan_keeps_its_methane`), before the
    // climate condenses the seas.
    let ch4 = &a.partial[&Gas::Ch4];
    let photolysed = number(
        &titan.trace,
        ancestor(&titan.trace, ch4.node(), codes::AIR_PHOTOLYSED_CH4),
    );
    let bare = n2 + photolysed;
    assert!((TITAN_TOTAL.0..=TITAN_TOTAL.1).contains(&bare), "{a:?}");
    // The outgassed N2 cites the gate, which reads the disc's
    // temperature at the orbit and the host's luminosity.
    let gate = ancestor(
        &titan.trace,
        a.partial[&Gas::N2].node(),
        codes::VOLATILE_ICE_TRAPS_N2,
    );
    assert_eq!(
        titan.trace.node(gate).unwrap().value,
        timeline::NodeValue::Flag(false)
    );
    let disc = derived_from(&titan.trace, gate);
    let disc_from = derived_from(&titan.trace, disc[0]);
    assert!(disc_from.contains(&titan.trial.orbit.semi_major_axis.node()));
    assert!(disc_from.contains(&titan.trial.sources.primary().luminosity.node()));
}

#[test]
fn callisto_loses_its_methane() {
    // Its outgassing cannot keep up with the Sun's ultraviolet at 5.2 au,
    // which destroys methane over three times faster than at Titan.
    let mut callisto = planet(&CALLISTO);
    let a = callisto.air().0;
    let ch4 = &a.partial[&Gas::Ch4];
    assert!(ch4.value().0 < NO_METHANE_OR_AMMONIA, "{a:?}");
    assert!(outgassed(&callisto, Gas::Ch4, ch4) > 0.0, "{a:?}");
}

/// #1328: the ice of a cold icy body stores its CO2, with the methane of
/// a Titan or without, like Callisto: none comes out, so none freezes.
#[test]
fn a_cold_icy_body_outgasses_no_co2() {
    for body in [&CALLISTO, &TITAN] {
        let mut p = planet(body);
        let air = p.made();
        assert_eq!(air.outgassed_co2.value().0, 0.0);
        assert_eq!(air.frozen_co2.value().0, 0.0);
        assert_eq!(partial(&air.atmosphere, Gas::Co2), 0.0);
        let out = air.outgassed_co2.node();
        // The 0 cites the store, which reads the equilibrium temperature
        // and the water layer.
        let stored = ancestor(&p.trace, out, codes::AIR_CO2_STORED);
        assert_eq!(derived_from(&p.trace, out), vec![stored]);
        let Body::Rocky(rocky) = &p.body else {
            panic!("a planet with a surface is rocky")
        };
        let Held::Layer { mass, .. } = rocky.water else {
            panic!("{:?}", rocky.water)
        };
        assert_eq!(
            derived_from(&p.trace, stored),
            vec![p.trial.received.equilibrium.node(), mass.node()]
        );
    }
}

/// Definition: an orbit just inside the line where the ice stores the CO2,
/// 2.8 au, beyond the trial's ice line (2.7 au): 152 K.
const WARM_ICE_ORBIT: f64 = 2.8;

/// #1328: a body too warm for its ice to store the CO2, and a cold one
/// without ice, dry or of a water layer of no mass, outgas theirs.
#[test]
fn a_warm_icy_body_and_a_cold_dry_one_outgas_their_co2() {
    let warm = planet(&ReferenceBody {
        orbit: WARM_ICE_ORBIT,
        ..CALLISTO
    });
    let iceless = planet(&ReferenceBody {
        water_fraction: 0.0,
        ..CALLISTO
    });
    for (name, mut p) in [
        ("warm", warm),
        ("dry", dry_callisto()),
        ("iceless", iceless),
    ] {
        let co2 = p.made().outgassed_co2;
        assert!(co2.value().0 > 0.0, "{name}: {co2:?}");
    }
}

#[test]
fn venus_and_mars_keep_their_co2() {
    // Venus is above CO2's triple point, so no cap; Mars is below it,
    // but its CO2 stays under the frost pressure. Their totals are
    // `venus_has_ninety_bars_of_co2`'s and `mars_keeps_a_trace`'s.
    let venus = planet(&VENUS).made();
    let mars = planet(&MARS).made();
    for air in [&venus, &mars] {
        assert!(air.outgassed_co2.value().0 > 0.0, "{air:?}");
        assert_eq!(air.frozen_co2.value().0, 0.0, "{air:?}");
    }
}

#[test]
fn each_partial_reads_in_chain_order() {
    let mut titan = planet(&TITAN);
    let air = titan.made();
    let trace = &titan.trace;
    let code = |id| trace.node(id).unwrap().code.clone();
    // Every final partial derives from the one the shoreline kept.
    for (gas, p) in &air.atmosphere.partial {
        kept(&titan, *gas, p);
    }
    let partial = |gas| air.atmosphere.partial[&gas].node();
    // CH4: kept, photolysed, then the photochemistry.
    let ch4 = partial(Gas::Ch4);
    assert_eq!(code(ch4), Code::of(codes::AIR_PHOTOCHEMISTRY_CH4));
    let photolysed = derived_from(trace, ch4)[0];
    assert_eq!(code(photolysed), Code::of(codes::AIR_PHOTOLYSED_CH4));
    assert_eq!(
        code(derived_from(trace, photolysed)[0]),
        Code::of(codes::AIR_KEPT_CH4)
    );
    // CO2: kept, then trapped.
    let co2 = partial(Gas::Co2);
    assert_eq!(code(co2), Code::of(codes::AIR_TRAPPED_CO2));
    let kept_co2 = derived_from(trace, co2)[0];
    assert_eq!(code(kept_co2), Code::of(codes::AIR_KEPT_CO2));
    // NH3: kept, trapped, then the photochemistry, whose N2 it feeds.
    let nh3 = partial(Gas::Nh3);
    assert_eq!(code(nh3), Code::of(codes::AIR_PHOTOCHEMISTRY_NH3));
    let trapped_nh3 = derived_from(trace, nh3)[0];
    assert_eq!(code(trapped_nh3), Code::of(codes::AIR_TRAPPED_NH3));
    assert_eq!(
        code(derived_from(trace, trapped_nh3)[0]),
        Code::of(codes::AIR_KEPT_NH3)
    );
    let n2 = partial(Gas::N2);
    assert_eq!(code(n2), Code::of(codes::AIR_PHOTOCHEMISTRY_N2));
    let from = derived_from(trace, n2);
    assert_eq!(code(from[0]), Code::of(codes::AIR_KEPT_N2));
    assert_eq!(from[1], trapped_nh3);
    // The others stay as the shoreline and the wash-out kept them.
    for (gas, code_of) in [
        (Gas::H2o, codes::AIR_KEPT_H2O),
        (Gas::So2, codes::AIR_KEPT_SO2),
        (Gas::O2, codes::AIR_KEPT_O2),
        (Gas::Ar, codes::AIR_KEPT_AR),
    ] {
        assert_eq!(code(partial(gas)), Code::of(code_of), "{gas:?}");
    }
    // The frozen CO2 is the photolysed (kept) CO2 less the trapped CO2.
    assert_eq!(
        derived_from(trace, air.frozen_co2.node()),
        vec![kept_co2, co2]
    );
    let frozen = number(trace, kept_co2) - number(trace, co2);
    assert_eq!(air.frozen_co2.value().0, frozen);
}

/// A Titan up to its core, lit as the system lights a planet: the sources
/// of a star of `mass` and `metallicity` (the trial's own when `None`)
/// `orbit` au away, and that star's age and metallicity on the trial, as
/// `draw::place` builds them. Its composition is drawn at Titan's own
/// orbit, beyond the ice line, however close a dim star holds it.
fn lit_titan(mass: SolarMass, metallicity: Option<Dex>, orbit: f64) -> Planet {
    let mut trace = Trace::new();
    let (_, drawn) = reference_trial(&mut trace, &TITAN);
    let t = trial(&mut trace, 1, TITAN.mass, orbit, TITAN.eccentricity);
    let sun = star(
        Some(mass),
        crate::star::CLASSES,
        Some(metallicity.unwrap_or(*t.metallicity.value())),
        Some(*t.age.value()),
        Seed::new(1),
        &mut trace,
    )
    .unwrap();
    let lit = sources(
        &sun,
        &light(&sun).unwrap(),
        &t.orbit.semi_major_axis,
        &t.orbit.eccentricity,
        &mut trace,
    )
    .unwrap();
    let lit_sources = lit;
    let t = Trial {
        received: crate::planet::Received::of(&lit_sources, &mut trace).unwrap(),
        sources: lit_sources,
        age: sun.age,
        metallicity: sun.state.metallicity,
        ..t
    };
    up_to_core(trace, t, drawn)
}

/// The whole CH4 of the birth inventory of `p`, drawn without scatter, as
/// a weight, bar: its ice's.
fn methane_inventory(p: &Planet) -> f64 {
    let bulk = p.body.bulk();
    column_pressure(
        *p.surface.value() * ICE_CH4,
        *bulk.surface_gravity.value(),
        Metre::from(*bulk.radius.value()),
    )
    .0
}

/// Definition: the metallicity of a metal-rich star, +0.43 dex, the one
/// seed 3 of #1372 draws, whose asked Titan lost all its methane.
const METAL_RICH: Dex = Dex(0.43);

/// Definition: the distance from that star, au, where its light is the
/// 0.01113 of Earth's that seed 3's host draws.
const METAL_RICH_ORBIT: f64 = 7.62;

/// #1372: round a metal-rich star, whose ultraviolet is stronger for its
/// light, a Titan at the rule's methane keeps none, and an asked one, whose
/// outgassing alone is scaled, keeps the stock it aims at.
#[test]
fn an_asked_titan_keeps_its_methane_round_a_metal_rich_star() {
    let mut free = lit_titan(SolarMass(1.0), Some(METAL_RICH), METAL_RICH_ORBIT);
    let mut titan = lit_titan(SolarMass(1.0), Some(METAL_RICH), METAL_RICH_ORBIT);
    titan.trial.archetype = Some(ArchetypeId(Code::of("titan-like")));
    let (free_air, air) = (free.made(), titan.made());
    let photolysed = |p: &Planet, air: &Air| {
        let ch4 = air.atmosphere.partial[&Gas::Ch4].node();
        ancestor(&p.trace, ch4, codes::AIR_PHOTOLYSED_CH4)
    };
    assert_eq!(number(&free.trace, photolysed(&free, &free_air)), 0.0);
    assert_eq!(free_air.methane_target, None);
    let stock = photolysed(&titan, &air);
    let left = number(&titan.trace, stock);
    let aim = TITAN_METHANE_SEEN.0 * TITAN_STOCK_FACTOR;
    assert!((left / aim - 1.0).abs() < SOLVED, "{left} against {aim}");
    // The outcome derives from the goal and the stock, the outgassed CH4
    // from the goal, the shoreline and the star's light, under its whole
    // inventory, and the kept CH4 is still the outgassed one times the
    // shoreline's share.
    let trace = &titan.trace;
    let outcome = air.methane_target.unwrap();
    assert_eq!(*outcome.value(), TargetOutcome::Reached);
    let goal = ancestor(trace, outcome.node(), codes::ARCHETYPE_GOAL_METHANE);
    assert_eq!(derived_from(trace, outcome.node()), vec![goal, stock]);
    let ch4 = &air.atmosphere.partial[&Gas::Ch4];
    let from = derived_from(trace, kept(&titan, Gas::Ch4, ch4));
    let shoreline = from[1];
    let outgassed_from = derived_from(trace, from[0]);
    let source = titan.trial.sources.primary();
    for node in [
        goal,
        shoreline,
        titan.trial.metallicity.node(),
        titan.trial.age.node(),
        source.flux.node(),
        source.mass.node(),
    ] {
        assert!(outgassed_from.contains(&node), "{node:?}");
    }
    assert!(number(trace, from[0]) < methane_inventory(&titan));
    let kept = number(trace, kept(&titan, Gas::Ch4, ch4));
    assert_eq!(kept, number(trace, from[0]) * number(trace, shoreline));
    // No other gas's outgassing moves.
    for gas in [Gas::N2, Gas::Nh3, Gas::So2, Gas::Ar] {
        assert_eq!(
            outgassed(&titan, gas, &air.atmosphere.partial[&gas]),
            outgassed(&free, gas, &free_air.atmosphere.partial[&gas]),
            "{gas:?}"
        );
    }
}

/// Definition: the mass of a dim star, half the Sun's, whose ultraviolet
/// is stronger for its light than the Sun's.
const DIM_STAR: SolarMass = SolarMass(0.5);

/// #1372: round a dim star that gives it the Sun's light at Titan, an
/// asked Titan outgasses its whole birth inventory of CH4, no more, and
/// records that its target is out of reach.
#[test]
fn an_asked_titan_outgasses_at_most_its_inventory() {
    let flux = |p: &Planet| p.trial.sources.primary().flux.value().0;
    let sun = lit_titan(SolarMass(1.0), None, TITAN.orbit);
    let far = lit_titan(DIM_STAR, None, TITAN.orbit);
    // Definition: the flux falls as the square of the distance.
    let orbit = TITAN.orbit * (flux(&far) / flux(&sun)).sqrt();
    let mut titan = lit_titan(DIM_STAR, None, orbit);
    assert!((flux(&titan) / flux(&sun) - 1.0).abs() < SOLVED);
    titan.trial.archetype = Some(ArchetypeId(Code::of("titan-like")));
    let air = titan.made();
    let ch4 = outgassed(&titan, Gas::Ch4, &air.atmosphere.partial[&Gas::Ch4]);
    let inventory = methane_inventory(&titan);
    assert!((ch4 / inventory - 1.0).abs() < SOLVED, "{ch4} {inventory}");
    let outcome = air.methane_target.unwrap();
    assert_eq!(*outcome.value(), TargetOutcome::Unreachable);
}

/// #1372: a target no inventory can scale is recorded, never silent: a
/// Titan that formed without water, so without ice, outgasses no CH4.
#[test]
fn an_asked_titan_without_methane_misses_its_target() {
    let mut titan = planet(&ReferenceBody {
        water_fraction: 0.0,
        ..TITAN
    });
    titan.trial.archetype = Some(ArchetypeId(Code::of("titan-like")));
    let air = titan.made();
    let ch4 = &air.atmosphere.partial[&Gas::Ch4];
    assert_eq!(outgassed(&titan, Gas::Ch4, ch4), 0.0);
    let outcome = air.methane_target.unwrap();
    assert_eq!(*outcome.value(), TargetOutcome::Unreachable);
}

// One code path: the photolysis reads the light the timeline carries. On
// a Titan lit as the system lights a planet ([`lit_titan`]), its node
// cites the stars' inputs, and the whole destruction it computes from
// them is the yield times the Lyman α fluence the timeline's sources
// hold.
#[test]
fn the_photolysis_reads_the_timelines_lyman_alpha() {
    let mut titan = lit_titan(SolarMass(1.0), None, TITAN.orbit);
    let a = titan.air().0;
    let photolysed = ancestor(
        &titan.trace,
        a.partial[&Gas::Ch4].node(),
        codes::AIR_PHOTOLYSED_CH4,
    );
    let from = derived_from(&titan.trace, photolysed);
    let gravity = titan.body.bulk().surface_gravity;
    let source = titan.trial.sources.primary();
    for node in [
        gravity.node(),
        source.flux.node(),
        source.mass.node(),
        titan.trial.metallicity.node(),
        titan.trial.age.node(),
    ] {
        assert!(from.contains(&node), "{node:?}");
    }
    let histories = histories(&titan.trial).unwrap();
    let lyman = lyman_sources(&titan.trial, &histories);
    let g = *gravity.value();
    let destroyed = methane_destroyed(g, &lyman, Gyr(0.0), *titan.trial.age.value()).0;
    let fluence = *titan.trial.sources.primary().lyman_alpha.fluence.value();
    let expected = CH4_PER_LYMAN_ALPHA_PHOTON * fluence.0 / LYMAN_ALPHA_PHOTON_ENERGY
        * CH4_MOLECULE_MASS.0
        * g.0
        / 4.0
        / PASCALS_PER_BAR;
    assert!(
        (destroyed / expected - 1.0).abs() < ROUNDING,
        "{destroyed} {expected}"
    );
}

#[test]
fn the_shoreline_reads_the_exposed_body() {
    let mut p = planet(&VENUS);
    let exposed = p.body.exposed();
    let larger = larger_exposed(&mut p.trace, &exposed);
    let radius = larger.radius;
    let mut share = |exposed: &Exposed| {
        let made = air(
            &p.trial,
            &p.drawn,
            &p.body,
            exposed,
            p.surface,
            &p.water,
            &p.regime,
            &p.core,
            &mut p.trace,
        )
        .unwrap();
        let co2 = kept(&p, Gas::Co2, &made.atmosphere.partial[&Gas::Co2]);
        let node = derived_from(&p.trace, co2)[1];
        assert_eq!(
            p.trace.node(node).unwrap().code,
            Code::of(codes::AIR_SHORELINE_KEPT)
        );
        (node, number(&p.trace, node))
    };
    let (_, small) = share(&exposed);
    let (node, big) = share(&larger);
    assert!(derived_from(&p.trace, node).contains(&radius.node()));
    // The ancestry and the direction only: the kept share can saturate,
    // so a larger radius may keep the same share, never more.
    assert!(big <= small, "{big} > {small}");
}

/// The moles of argon in the air `a` of the planet `p`: its partial
/// pressure, a weight, over the bulk surface at the bulk gravity,
/// `P 4 pi R^2 / (g M_Ar)` (the inverse of `column_pressure`).
fn argon_moles(p: &Planet, a: &Atmosphere) -> f64 {
    let bulk = p.body.bulk();
    let radius = Metre::from(*bulk.radius.value()).0;
    let pascals = Pascal::from(Bar(partial(a, Gas::Ar))).0;
    pascals * 4.0 * std::f64::consts::PI * radius * radius
        / (bulk.surface_gravity.value().0 * AR_MOLAR_MASS)
}

#[test]
fn earth_weighs_its_argon() {
    let a = planet(&EARTH).air().0;
    let ar = partial(&a, Gas::Ar);
    println!("Earth's argon: {ar:.5} bar");
    assert!((ar / EARTH_AR - 1.0).abs() < EARTH_AR_TOLERANCE, "{a:?}");
}

#[test]
fn venus_titan_and_mars_hold_their_argon() {
    for (name, body, (measured, factor)) in [
        ("Venus", &VENUS, VENUS_AR_MOL),
        ("Titan", &TITAN, TITAN_AR_MOL),
    ] {
        let mut p = planet(body);
        let a = p.air().0;
        let n = argon_moles(&p, &a);
        println!(
            "{name}: {n:.3e} mol of Ar-40, {:.2} of the measured",
            n / measured
        );
        assert!(n > measured / factor && n < measured * factor, "{n:e}");
    }
    let mut mars = planet(&MARS);
    let a = mars.air().0;
    let n = argon_moles(&mars, &a);
    println!(
        "Mars: {n:.3e} mol of Ar-40, {:.3} of the measured",
        n / MARS_AR_MOL
    );
    // Under the measured only: the chain keeps about 0.019 of it, the
    // departure #699. A band around 0.019 would pin the code's output,
    // which only tier 2 may do, and tier 2 cannot reach these reference
    // bodies before the chain is in the draw (#659).
    assert!(n > 0.0 && n < MARS_AR_MOL, "{n:e}");
}

#[test]
fn argon_comes_from_the_mantle_the_heat_reads() {
    let mut earth = planet(&EARTH);
    let a = earth.air().0;
    let ar = &a.partial[&Gas::Ar];
    let out = ancestor(&earth.trace, ar.node(), codes::AIR_OUTGASSED_AR);
    let from = derived_from(&earth.trace, out);
    let Body::Rocky(interior) = &earth.body else {
        panic!("a planet with a surface is rocky")
    };
    for node in [
        interior.mantle_mass.node(),
        earth.trial.age.node(),
        earth.regime.node(),
        earth.water.inventory.node(),
    ] {
        assert!(from.contains(&node), "{node:?}");
    }
    // Potassium stays at Earth's: the abundance scales U and Th only
    // (study 76).
    assert!(!from.contains(&earth.drawn.radiogenic_abundance.node()));
    // A stagnant lid degasses 0.2 / 0.95 of what plates do; nothing else
    // of the argon reads the regime.
    let plates = number(&earth.trace, out);
    earth.regime = earth
        .trace
        .leaf(
            Code::of("test.regime"),
            TectonicRegime::Stagnant,
            Provenance::Input,
        )
        .unwrap();
    let a = earth.air().0;
    let lid = outgassed(&earth, Gas::Ar, &a.partial[&Gas::Ar]);
    let ratio = science::outgassing::LID_SHARE / science::outgassing::MOBILE_SHARE;
    assert!(
        (lid / plates / ratio - 1.0).abs() < ROUNDING,
        "{lid} {plates}"
    );
}

/// The cold trap holds a cold body's CO2 at its frost pressure: on a dry
/// Callisto (an icy one outgasses none, #1328), under CO2's triple point,
/// the trapped CO2's partial pressure in the air as it stands is the frost
/// pressure at its equilibrium temperature
/// (`science::surface::cold_trapped`, #749), and the rest is frozen out.
#[test]
fn the_cold_trap_holds_a_dry_callistos_co2_at_its_frost_pressure() {
    let mut callisto = dry_callisto();
    let air = callisto.made();
    let a = air.atmosphere;
    let co2 = &a.partial[&Gas::Co2];
    let kept = number(&callisto.trace, kept(&callisto, Gas::Co2, co2));
    let frozen = air.frozen_co2.value().0;
    assert!(frozen > 0.0, "{frozen}");
    assert_eq!(frozen, kept - co2.value().0);
    let t = *callisto.trial.sources.primary().equilibrium.value();
    let frost = science::volatiles::co2_frost_pressure(t)
        .expect("under CO2's triple point")
        .0
        / PASCALS_PER_BAR;
    let p = moles(&a).co2;
    assert!(
        (p / frost - 1.0).abs() < AFTER_THE_TRAP,
        "{p:e} against {frost:e}"
    );
}

/// Definition: how far the trapped CO2's partial pressure may move once
/// the photochemistry, after the trap, turns the trapped NH3 into N2 and
/// sets the methane, 1e-6 of it: on Callisto it moves by 5e-7.
const AFTER_THE_TRAP: f64 = 1e-6;

/// Every gas the air draws ([`codes::AIR_GASES`]) converts to a weight
/// field (`climate::weights`, `Weights::from_codes`), so that a gas added
/// to the air fails here before a world refuses it (#1193).
#[test]
fn every_gas_of_the_air_has_a_weight() {
    let mut trace = Trace::new();
    let mut partial = std::collections::BTreeMap::new();
    let mut sum = 0.0;
    for (n, (gas, code, ..)) in codes::AIR_GASES.into_iter().enumerate() {
        // Distinct powers of two: the total is exact only if each lands.
        let weight = f64::from(1u32 << n);
        sum += weight;
        let leaf = trace.leaf(Code::of(code), Bar(weight), Provenance::Input);
        partial.insert(gas, leaf.unwrap());
    }
    let air = crate::climate::weights(&partial).expect("every gas has a field");
    assert_eq!(air.total(), sum);
}
