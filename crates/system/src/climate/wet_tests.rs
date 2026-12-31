//! Tier 1: the body's albedo, the wet balance and the collapse of a CO₂
//! the surface cannot keep.

use super::ClimateInputs;
use super::body::ClimateBody;
use super::carbon::{THERMOSTAT_K, thermostat};
use super::fixture::{earth, moved, titan};
use super::settle::frozen_start;
use super::wet::{Kept, boils, collapse_search, collapsed_climate, first_balance, wet_balance};
use super::{COLLAPSE_ITERATIONS, COLLAPSE_STEP, COLLAPSE_TOLERANCE, Light, Numerics, TOLERANCE};
use science::balance::{EARTH_DRY_AIR, EARTH_MOIST_PLATEAU, absorbed, skin};
use science::classes::BASIN_OCEANS;
use science::constants::STANDARD_GRAVITY;
use science::habitable::{OCEAN_MASS, runaway_flux};
use science::radiation::albedo::{ShortwaveCache, shortwave_budget};
use science::radiation::column::{Profile, outgoing_longwave};
use science::radiation::gases::{CH4_MOLAR_MASS, CO2_MOLAR_MASS, O2_MOLAR_MASS, Weights};
use science::radiation::ozone::{EARTH_OZONE_COLUMN, ozone_column};
use science::surface::{FALLOUT_ALBEDO, ICE_ALBEDO, Ice, Sea, surface_vapour};
use science::units::{Bar, EarthFlux, Fraction, Kelvin, Kilogram};
use science::volatiles::co2_saturation_pressure;

/// Definition: the Bond albedo the tests take the light under, 0.3, a
/// test input (Earth's is 0.306, NASA Earth fact sheet).
pub(super) const TEST_ALBEDO: f64 = 0.3;

/// Source: Earth's average surface temperature, 288 K (NASA Earth fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
pub(super) const EARTH_SURFACE: Kelvin = Kelvin(288.0);

/// Source: Titan's surface temperature at the Huygens site, 93.65 K
/// (HASI, Fulchignoni et al. 2005).
const HUYGENS_SURFACE: Kelvin = Kelvin(93.65);

/// Source: the Sun's nominal effective temperature, 5772 K (IAU 2015
/// Resolution B3).
const SUN: Kelvin = Kelvin(5772.0);

/// Definition: a red dwarf's effective temperature, 3300 K, a test input
/// whose shortwave budget differs from the Sun's.
const RED_DWARF: Kelvin = Kelvin(3300.0);

/// Definition: the flux of the two stars, 0.7 and 0.3 S⊕, a test input
/// summing to Earth's.
const TWO_FLUXES: [f64; 2] = [0.7, 0.3];

/// Definition: the tolerance of an identity of sums, 1e-12, a few
/// roundings of the weights.
const IDENTITY: f64 = 1e-12;

/// Definition: 11 bar of N₂, the thickest air of legacy's test of issue
/// #441 (`climate.rs` l.4180), a test input.
const THICK_N2: Bar = Bar(11.0);

/// Definition: the orbits, au, at which the probe is checked, 1, 0.95 and
/// 0.9 au: a temperate Earth, one near the runaway limit and one past it
/// under [`TEST_ALBEDO`] (test inputs).
const PROBE_ORBITS: [f64; 3] = [1.0, 0.95, 0.9];

/// Definition: 2 au, an orbit past the outer edge where no CO₂ thaws an
/// Earth (legacy `the_thermostat_never_exceeds_the_outgassed_co2`,
/// `climate.rs` l.3209), a test input.
const FAR_ORBIT: f64 = 2.0;

/// Definition: 10 bar of CO₂, a test input, far more than a surface at
/// [`FAR_ORBIT`] keeps.
const THICK_CO2: Bar = Bar(10.0);

/// Definition: 1.6 au, study 25's collapsing Earth (`docs/science/
/// planet-atmospheres.md`: its frozen branch "165 K at 1.6 AU, its CO₂
/// frosted out"), a test input.
pub(super) const COLLAPSE_ORBIT: f64 = 1.6;

/// Definition: 0.05 bar of methane's partial pressure, a test input
/// (its weight in the air, [`Weights::weight_at`]): in Earth's air, some
/// 6 mbar of it above the 0.1 bar tropopause, against the 1.3 mbar at
/// which its stratosphere takes half its most (`CH4_NEAR_IR_HALF_BAR`),
/// so that the vapour's dilution still moves its share of the light.
const WARM_METHANE: Bar = Bar(0.05);

/// Definition: 0.72 au, a test input: Earth's air with [`WARM_METHANE`]
/// there keeps a warm, wet balance (some 303 K and 32 mbar of vapour)
/// under [`TEST_ALBEDO`], just short of its runaway (at 0.7 au: its haze's
/// disc takes some 2 % more light, #1402).
const WARM_METHANE_ORBIT: f64 = 0.72;

/// `air` holding the weight of `molar_mass` (kg/mol) whose partial
/// pressure is `partial` over its other dry gases ([`Weights::weight_at`]),
/// set by `set`.
pub(super) fn with_partial(
    air: Weights,
    set: fn(&mut Weights, f64),
    molar_mass: f64,
    partial: f64,
) -> Weights {
    let mut others = air;
    set(&mut others, 0.0);
    let mut held = air;
    set(
        &mut held,
        Weights::weight_at(&others, molar_mass, Bar(partial)).0,
    );
    held
}

/// Earth's bare air (weights) with today's CO₂, a partial pressure of
/// 400 ppm of Earth's dry air ([`EARTH_DRY_AIR`]), for the balances of a temperate
/// Earth.
pub(super) fn modern_air(inputs: &super::ClimateInputs) -> Weights {
    with_partial(
        inputs.air,
        |w, v| w.co2 = v,
        CO2_MOLAR_MASS,
        EARTH_DRY_AIR.co2,
    )
}

/// #1550: the climate hands its air's haze to the ground: Titan's ice lies
/// under its fallout, Earth's is clean.
#[test]
fn titans_ice_lies_under_its_haze() {
    let ground = |inputs: &ClimateInputs, t: Kelvin| {
        let mut body = ClimateBody::new(inputs, Numerics::DEFAULT);
        body.underneath(t, &inputs.air, Ice::Pure).ground.get()
    };
    let titan = ground(&titan(), HUYGENS_SURFACE);
    assert!((titan - FALLOUT_ALBEDO).abs() < 1e-3, "{titan}");
    assert_eq!(ground(&earth(), EARTH_SURFACE), ICE_ALBEDO.get());
}

/// #1565: the ice under an old fallout is as dark without a haze in the
/// air: Titan's, its methane gone.
#[test]
fn an_old_fallout_darkens_the_ice_without_a_haze() {
    let ground = |fallout: bool| {
        let titan = titan();
        assert!(titan.fallout);
        let air = Weights {
            ch4: 0.0,
            ..titan.air
        };
        let inputs = ClimateInputs {
            air,
            fallout,
            ..titan
        };
        let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
        body.underneath(HUYGENS_SURFACE, &air, Ice::Pure)
            .ground
            .get()
    };
    assert!((ground(true) - FALLOUT_ALBEDO).abs() < 1e-12);
    assert!((ground(false) - ICE_ALBEDO.get()).abs() < 1e-12);
    assert!(!earth().fallout);
}

#[test]
fn the_albedo_is_the_flux_weighted_budgets() {
    // Earth's air with its O₂, so that each star's light crosses the
    // ozone that star's ultraviolet makes of it.
    let mut inputs = earth();
    inputs.air = with_partial(inputs.air, |w, v| w.o2 = v, O2_MOLAR_MASS, EARTH_DRY_AIR.o2);
    let base = inputs.sources[0];
    let o2 = Bar(inputs.air.partial_pressures().o2);
    inputs.sources = vec![
        Light {
            flux: EarthFlux(TWO_FLUXES[0]),
            effective_temperature: SUN,
            ozone: ozone_column(o2, SUN),
            ..base
        },
        Light {
            flux: EarthFlux(TWO_FLUXES[1]),
            effective_temperature: RED_DWARF,
            ozone: ozone_column(o2, RED_DWARF),
            ..base
        },
    ];
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let water = body.water_column();
    let air = Weights {
        h2o: surface_vapour(EARTH_SURFACE, water).0,
        ..inputs.air
    };
    let ice = body.ice(EARTH_SURFACE, &air);
    let derived = body.derived_albedo(EARTH_SURFACE, &air, ice).get();
    let under = body.underneath(EARTH_SURFACE, &air, ice);
    let mut cache = ShortwaveCache::default();
    let gases = air.partial_pressures();
    let mut budget = |star: Kelvin| {
        shortwave_budget(
            &gases,
            ozone_column(Bar(air.o2), star),
            EARTH_SURFACE,
            inputs.gravity,
            star,
            base.metallicity,
            under,
            &mut cache,
        )
        .bond_albedo
        .get()
    };
    let (sun, red) = (budget(SUN), budget(RED_DWARF));
    assert_ne!(sun, red, "the two stars must be told apart");
    let expected = TWO_FLUXES[0] * sun + TWO_FLUXES[1] * red;
    assert!(
        (derived - expected).abs() < IDENTITY,
        "{derived} against {expected} ({sun}, {red})"
    );
}

#[test]
fn a_thick_nitrogen_earth_keeps_a_balance() {
    // Issue #441: the moist limit does not depend on the nitrogen, so even
    // 11 bar keep a balance at 1 au.
    let inputs = earth();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let air = Weights {
        n2: THICK_N2.0,
        ..modern_air(&inputs)
    };
    let e = body.emissivity_at(EARTH_SURFACE, &air);
    let balance = wet_balance(&mut body, light, &air, e);
    assert!(balance.is_some(), "{THICK_N2:?} of N₂ runs away");
}

#[test]
fn a_wet_methane_balance_is_its_own_airs() {
    // #681: a warm, wet Earth under methane, whose stratosphere takes a
    // share of the light that the vapour dilutes. The balance's
    // definition: on the air it returns, its vapour held, the column sends
    // out at least what that air's surface absorbs at the temperature it
    // returns, and less one solver tolerance below.
    let inputs = moved(&earth(), WARM_METHANE_ORBIT);
    let start = with_partial(
        modern_air(&inputs),
        |w, v| w.ch4 = v,
        CH4_MOLAR_MASS,
        WARM_METHANE.0,
    );
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let e = body.emissivity_at(EARTH_SURFACE, &start);
    let (air, t) = wet_balance(&mut body, light, &start, e).expect("a balance");
    println!("{t:?}, {} bar of vapour", air.h2o);
    // What the balance takes: its haze's disc's light (#1402).
    let light = body.intercepted(light, &air);
    let air = air.partial_pressures();
    let mut excess = |x: f64| {
        e.get()
            * outgoing_longwave(
                &air,
                inputs.longwave_ozone(),
                Kelvin(x),
                skin(light),
                inputs.gravity,
                Profile::CLIMATE,
                None,
                &mut body.columns,
            )
            .0
            - absorbed(light, &air, inputs.heat_flux).0
    };
    let (at, below) = (excess(t.0), excess(t.0 - TOLERANCE.0));
    assert!(
        at >= 0.0 && below < 0.0,
        "{t:?} under {air:?}: {at} and {below} W/m²"
    );
}

/// Earth at [`PROBE_ORBITS`], whose probe takes the whole column, and
/// Titan, whose probe its first bins answer (#1437).
#[test]
fn the_probe_changes_no_balance() {
    let earth = earth();
    let earths = PROBE_ORBITS.map(|au| {
        let inputs = moved(&earth, au);
        let air = modern_air(&inputs);
        (format!("Earth at {au} au"), inputs, air)
    });
    let titan = titan();
    let titan_air = titan.air;
    let cases = earths
        .into_iter()
        .chain([("Titan".to_owned(), titan, titan_air)]);
    for (body, inputs, air) in cases {
        let solve = |numerics: Numerics| {
            let mut climate = ClimateBody::new(&inputs, numerics);
            let light = climate.starlight(Fraction::new(TEST_ALBEDO).unwrap());
            let e = climate.emissivity_at(EARTH_SURFACE, &air);
            wet_balance(&mut climate, light, &air, e)
        };
        let with = solve(Numerics::DEFAULT);
        let without = solve(Numerics {
            probe: None,
            ..Numerics::DEFAULT
        });
        match (with, without) {
            (None, None) => {}
            (Some((a, t)), Some((b, u))) => {
                assert!((t.0 - u.0).abs() < IDENTITY, "{body}: {t:?} against {u:?}");
                assert!(
                    (a.h2o - b.h2o).abs() < IDENTITY,
                    "{body}: {a:?} against {b:?}"
                );
            }
            (a, b) => panic!("{body}: {a:?} with the probe, {b:?} without"),
        }
    }
}

/// The CO₂ weight `air`'s surface at `t` keeps: the one whose partial
/// pressure is CO₂'s saturation over the air's other gases.
fn co2_kept(air: &Weights, t: Kelvin) -> f64 {
    let others = Weights { co2: 0.0, ..*air };
    Weights::weight_at(
        &others,
        CO2_MOLAR_MASS,
        Bar::from(co2_saturation_pressure(t)),
    )
    .0
}

#[test]
fn a_collapse_keeps_what_the_surface_holds() {
    let inputs = moved(&earth(), FAR_ORBIT);
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let air = Weights {
        co2: THICK_CO2.0,
        ..inputs.air
    };
    let e = body.emissivity_at(EARTH_SURFACE, &air);
    let c = collapsed_climate(&mut body, light, &air, e);
    let kept = co2_kept(&c.air, c.temperature);
    assert!(c.iterations > 0, "nothing collapsed: {c:?}");
    assert!(
        c.air.co2 <= kept * (1.0 + COLLAPSE_TOLERANCE),
        "{c:?} keeps {kept} bar"
    );
}

#[test]
fn collapse_iterations_is_converged() {
    // The frozen branch's start: a body covered in ice, all its carbon in
    // the air. This holds the iteration cap (`COLLAPSE_ITERATIONS`); the
    // tolerance is held in tier 3 (`collapse_tolerance_is_converged`).
    let inputs = moved(&earth(), COLLAPSE_ORBIT);
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = Weights {
        co2: inputs.carbon.0,
        ..inputs.air
    };
    let (_, (albedo, e)) = frozen_start(&mut body, inputs.carbon).unwrap();
    let light = body.starlight(albedo);
    let c = collapsed_climate(&mut body, light, &air, e);
    let kept = co2_kept(&c.air, c.temperature);
    assert!(c.iterations > 0, "nothing collapsed: {c:?}");
    assert!(c.held && c.iterations < COLLAPSE_ITERATIONS, "{c:?}");
    assert!(c.air.co2 <= kept * (1.0 + COLLAPSE_TOLERANCE), "{c:?}");
}

/// Source: Earth's Bond albedo, 0.306 (NASA Earth fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
const EARTH_BOND: f64 = 0.306;

/// Definition: the water of the trace test, 1e-4 bar of vapour, a test
/// input far under what a wet balance needs to hold the moist limit
/// (Kasting 1988 section 3a; Boukrouche et al. 2021 Fig. 9).
const TRACE_WATER: Bar = Bar(1e-4);

/// Definition: the tolerance of the column of the trace test, 1e-9 bar,
/// the roundings of the inverse of `column_pressure`.
const TRACE_TOLERANCE: f64 = 1e-9;

/// Source: Venus's semi-major axis, 0.723 au (NASA Venus fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html): where a wet
/// Earth runs away (Kasting 1988, Icarus 74, 472, section 3a and Fig. 7:
/// the saturated column's outgoing radiation levels out near 310 W/m²,
/// far under what a wet Venus absorbs).
const VENUS_ORBIT: f64 = 0.723;

/// The verdict on `inputs` of Earth's air, Bond albedo and a surface
/// radiating as a black body.
fn boils_earth(inputs: &ClimateInputs) -> bool {
    boils(
        inputs,
        &EARTH_DRY_AIR.weights(),
        Fraction::new(EARTH_BOND).unwrap(),
        Fraction::new(1.0).unwrap(),
    )
}

/// `inputs` of Earth keeping its present ocean, not run away.
fn with_ocean(mut inputs: ClimateInputs) -> ClimateInputs {
    inputs.sea = Sea::of(OCEAN_MASS, BASIN_OCEANS);
    inputs.runaway = false;
    inputs
}

#[test]
fn earth_keeps_its_ocean_at_one_au() {
    // An observation: Earth's oceans have not boiled. The verdict reads
    // the column held at its skin, whatever profile the climate settled
    // under (#1326, Wiki study 83, decision 7).
    assert!(!boils_earth(&with_ocean(earth())));
}

#[test]
fn a_wet_venus_boils() {
    let inputs = with_ocean(moved(&earth(), VENUS_ORBIT));
    // Past Kopparapu et al. 2014's limit for the Sun (1.107 S⊕).
    let flux: f64 = inputs.sources.iter().map(|s| s.flux.0).sum();
    let limit = runaway_flux(inputs.sources[0].effective_temperature).0;
    assert!(flux > limit, "{flux} S⊕ against the limit {limit} S⊕");
    assert!(boils_earth(&inputs));
}

#[test]
fn a_runaway_does_not_boil_again() {
    let mut inputs = with_ocean(moved(&earth(), VENUS_ORBIT));
    inputs.runaway = true;
    assert!(!boils_earth(&inputs));
}

#[test]
fn a_runaways_ozone_lowers_its_plateau() {
    // Goldblatt et al. 2013 (Nature Geosci. 6, 661, p. 6 of the accepted
    // manuscript): the radiation limit "depends on the minimum absorption
    // cross section in the 10 µm water vapour window; any additional
    // opacity here would raise the τλ = 1 surface to a higher altitude
    // that radiates at a lower temperature". Ozone's 9.6 µm band lies in
    // that window: a runaway of Earth's air and gravity holding Earth's
    // ozone has a plateau under Earth's ozone-free one, the floor it took
    // instead before #761.
    let mut inputs = with_ocean(moved(&earth(), VENUS_ORBIT));
    inputs.runaway = true;
    inputs.air = EARTH_DRY_AIR.weights();
    inputs.gravity = STANDARD_GRAVITY;
    for light in &mut inputs.sources {
        light.ozone = EARTH_OZONE_COLUMN;
    }
    let plateau = ClimateBody::new(&inputs, Numerics::DEFAULT).plateau().0;
    let anchor = EARTH_MOIST_PLATEAU.0;
    assert!(plateau < anchor, "{plateau} against the anchor {anchor}");
}

#[test]
fn a_regulated_climate_with_a_wet_balance_does_not_boil() {
    // Earth at 1 AU under its carbonate thermostat: the verdict reads the
    // air the thermostat left, and a wet balance exists under it. Being
    // regulated is not what keeps it from boiling: a regulated climate
    // whose saturated column cannot send out what it absorbs boils
    // (`planet::climate_chain_tests::a_boil_that_escapes_all_its_water_ends_dry`).
    let inputs = with_ocean(earth());
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let bond = Fraction::new(EARTH_BOND).unwrap();
    let black = Fraction::new(1.0).unwrap();
    let light = body.starlight(bond);
    let (air, _, regulated) = thermostat(&mut body, light, &inputs.air, black, THERMOSTAT_K);
    assert!(regulated, "{air:?}");
    assert!(!boils(&inputs, &air, bond, black));
}

#[test]
fn a_trace_of_water_does_not_boil() {
    // Kasting 1988 section 3a: too little vapour cannot hold the
    // outgoing radiation at the moist limit.
    let mut inputs = with_ocean(moved(&earth(), VENUS_ORBIT));
    let area = 4.0 * std::f64::consts::PI * inputs.radius.0 * inputs.radius.0;
    inputs.sea = Sea::of(
        Kilogram(TRACE_WATER.0 * 1e5 * area / inputs.gravity.0),
        BASIN_OCEANS,
    );
    let column = ClimateBody::new(&inputs, Numerics::DEFAULT)
        .water_column()
        .0;
    assert!((column - TRACE_WATER.0).abs() < TRACE_TOLERANCE, "{column}");
    assert!(!boils_earth(&inputs));
}

#[test]
fn two_half_suns_boil_as_one() {
    // The verdict reads the sum of the fluxes (`ClimateBody::starlight`)
    // under an albedo that is an input: this guards that sum.
    let split = |au: f64| {
        let mut inputs = with_ocean(moved(&earth(), au));
        let half = Light {
            flux: EarthFlux(inputs.sources[0].flux.0 / 2.0),
            ..inputs.sources[0]
        };
        inputs.sources = vec![half, half];
        inputs
    };
    assert!(boils_earth(&split(VENUS_ORBIT)));
    assert!(!boils_earth(&split(1.0)));
}

/// A synthetic collapse in the shape measured in #731, CO₂ in bar: from
/// the fold at 17.065 bar, `g(c) = c − φ(c)` rises from 0.0045 bar by a
/// factor e every 0.3 bar, until the climate falls to its cold balance
/// at 0.6 bar. Each `dip` (depth, middle, half-width, bar) takes from it.
fn synthetic_gap(c: f64, dips: &[(f64, f64, f64)]) -> f64 {
    let rise = (c - 0.6).min(0.0045 * (3.3 * (FOLD - c)).exp());
    dips.iter().fold(rise, |g, &(depth, middle, half)| {
        g - depth * (-((c - middle) / half).powi(2)).exp()
    })
}

/// Definition: the fold the synthetic collapse starts from, bar.
const FOLD: f64 = 17.065;

/// Definition: the synthetic collapse's noise, 0.005 bar at the fold, as
/// measured there (#731).
const SYNTHETIC_NOISE: f64 = 0.005;

/// The collapse of the synthetic gap from the fold, plain (`widest` 0)
/// or not: its CO₂ and its evaluations.
fn synthetic_collapse(dips: &[(f64, f64, f64)], widest: f64) -> (f64, usize) {
    let (c, (), n, _) = collapse_search(
        FOLD,
        |c| Kept {
            kept: c - synthetic_gap(c, dips),
            noise: SYNTHETIC_NOISE * c / FOLD,
            state: (),
        },
        COLLAPSE_TOLERANCE,
        COLLAPSE_ITERATIONS * 10,
        widest,
    );
    (c, n)
}

#[test]
fn a_collapse_from_the_fold_reaches_the_cold_balance_in_fewer_steps() {
    let (plain, plain_steps) = synthetic_collapse(&[], 0.0);
    let (fast, fast_steps) = synthetic_collapse(&[], COLLAPSE_STEP);
    assert!((plain - 0.6).abs() < 1e-3, "{plain}");
    assert!((fast - 0.6).abs() < 1e-3, "{fast}");
    assert!(
        fast_steps * 3 < plain_steps,
        "{fast_steps} against {plain_steps}"
    );
}

#[test]
fn a_collapse_stops_at_a_warm_balance_wider_than_its_step() {
    // A warm balance from 16.515 down to 15.110 bar, wider than a rising
    // step there (`COLLAPSE_STEP` of the CO₂, 0.83 bar), and away from the
    // fold: the plain iteration stops at its upper root, and so must the
    // search.
    let dips = [(4.0, 15.4, 0.5)];
    let negative = (0..4000)
        .map(|i| FOLD - 0.001 * f64::from(i))
        .filter(|&c| synthetic_gap(c, &dips) < 0.0)
        .count();
    assert!(
        0.001 * negative as f64 > COLLAPSE_STEP * 16.515,
        "the balance is {negative} thousandths of a bar wide"
    );
    let (plain, plain_steps) = synthetic_collapse(&dips, 0.0);
    let (fast, fast_steps) = synthetic_collapse(&dips, COLLAPSE_STEP);
    assert!((plain - 16.525).abs() < 0.01, "{plain}");
    assert!((fast - plain).abs() < 0.01, "{fast} against {plain}");
    // At most within its noise below the root, where it holds.
    assert!(
        synthetic_gap(fast, &dips) >= -SYNTHETIC_NOISE,
        "{fast} below the root"
    );
    assert!(
        fast_steps * 3 < plain_steps,
        "{fast_steps} against {plain_steps}"
    );
}

#[test]
fn a_collapse_steps_over_a_warm_balance_narrower_than_its_step() {
    // A warm balance between 16.53 and 16.67 bar, narrower than a rising
    // step (0.83 bar there): the plain iteration stops at its upper root,
    // the search steps over it to the cold balance. This is the limit the
    // user accepted on 2026-11-27 for the faster collapse (#731).
    let dips = [(0.15, 16.6, 0.05)];
    let (plain, _) = synthetic_collapse(&dips, 0.0);
    let (fast, _) = synthetic_collapse(&dips, COLLAPSE_STEP);
    assert!((plain - 16.67).abs() < 0.01, "{plain}");
    assert!((fast - 0.6).abs() < 1e-3, "{fast}");
}

#[test]
fn a_falling_gap_closes_on_its_root_by_the_secant() {
    // A collapse in the shape traced round a 3300 K star (#731): from
    // 45.9 bar, `g` rises from 0.026 bar to 2.9 bar near 24 bar, then
    // falls to its root at 2.2 bar. Once `g` falls, the secant's zero is
    // not capped by `COLLAPSE_STEP`: 21 evaluations, against 49 with the
    // capped secant and 62 plain (simulated).
    let gap = |c: f64| 0.00605 * (c - 2.2) * (46.0 - c);
    let (c, (), n, held) = collapse_search(
        45.9,
        |c| Kept {
            kept: c - gap(c),
            noise: 0.0016 + 0.0097 * c / 45.9,
            state: (),
        },
        COLLAPSE_TOLERANCE,
        COLLAPSE_ITERATIONS,
        COLLAPSE_STEP,
    );
    assert!(held, "{c} after {n}");
    assert!((c - 2.2).abs() < 0.01, "{c}");
    assert!(n <= 25, "{n} evaluations");
}

/// The hump traced round a 3300 K star (#731), as in
/// `a_falling_gap_closes_on_its_root_by_the_secant`, less a dip (`depth` above
/// the hump at `middle`, `half` wide, bar): a warm balance, a pocket, on
/// the falling side. With `φ` growing with the CO₂ (`g' < 1`), the plain
/// step finds the pocket's upper root.
fn pocket_gap(c: f64, (extra, middle, half): (f64, f64, f64)) -> f64 {
    let hump = |c: f64| 0.00605 * (c - 2.2) * (46.0 - c);
    hump(c) - (hump(middle) + extra) * (-((c - middle) / half).powi(2)).exp()
}

#[test]
fn a_collapse_does_not_stop_on_a_pockets_unstable_root() {
    // Three pockets, each deeper than twice the noise, that a long step
    // crosses down to its lower, unstable root (where `g` falls with the
    // CO₂): within the noise above it at 4.6 and 16.5 bar, within the
    // tolerance below it at 34.0 bar. The search must not stop there, but
    // at the pocket's upper root, where the plain step stops (#755). The
    // roots are those of `pocket_gap`, found by a 0.0005-bar scan.
    let noise = |c: f64| 0.0016 + 0.0097 * c / 45.9;
    for (pocket, warm, unstable) in [
        ((0.1, 4.4, 0.8), 4.620, 3.879),
        ((0.05, 16.2, 3.2), 16.497, 15.501),
        ((0.2, 33.2, 2.4), 34.034, 32.635),
    ] {
        let collapse = |widest: f64| {
            collapse_search(
                45.9,
                |c| Kept {
                    kept: c - pocket_gap(c, pocket),
                    noise: noise(c),
                    state: (),
                },
                COLLAPSE_TOLERANCE,
                COLLAPSE_ITERATIONS * 10,
                widest,
            )
        };
        let (plain, (), _, _) = collapse(0.0);
        let (fast, (), n, held) = collapse(COLLAPSE_STEP);
        assert!((plain - warm).abs() < 0.01, "{pocket:?}: plain {plain}");
        assert!(
            (fast - unstable).abs() > 0.1,
            "{pocket:?}: {fast} on the unstable root"
        );
        assert!(
            held && (fast - warm).abs() < 0.05,
            "{pocket:?}: {fast} after {n}, not at {warm}"
        );
    }
}

#[test]
fn a_collapse_steps_over_a_zero_within_its_noise() {
    // A dip of 0.007 bar at 17.03 bar takes `g` 0.002 bar under zero,
    // within the noise: the plain iteration stops there (legacy's
    // lottery); the search steps on to the cold balance.
    let dips = [(0.007, 17.03, 0.004)];
    let (plain, _) = synthetic_collapse(&dips, 0.0);
    let (fast, _) = synthetic_collapse(&dips, COLLAPSE_STEP);
    assert!(plain > 17.0, "{plain}");
    assert!((fast - 0.6).abs() < 1e-3, "{fast}");
}

#[test]
fn a_collapse_whose_air_already_holds_does_not_step() {
    let (c, n) = {
        let (c, (), n, _) = collapse_search(
            1.0,
            |c| Kept {
                kept: 2.0 * c,
                noise: 0.0,
                state: (),
            },
            COLLAPSE_TOLERANCE,
            COLLAPSE_ITERATIONS,
            COLLAPSE_STEP,
        );
        (c, n)
    };
    assert_eq!((c, n), (1.0, 0));
}

#[test]
fn a_collapse_stopped_at_its_cap_says_it_did_not_settle() {
    // The synthetic crawl from the fold takes more than five steps to its
    // cold balance, plain or not: stopped at five, neither has settled.
    for widest in [0.0, COLLAPSE_STEP] {
        let (_, (), n, held) = collapse_search(
            FOLD,
            |c| Kept {
                kept: c - synthetic_gap(c, &[]),
                noise: SYNTHETIC_NOISE * c / FOLD,
                state: (),
            },
            COLLAPSE_TOLERANCE,
            5,
            widest,
        );
        assert!(n == 5 && !held, "widest {widest}: {n} steps, held {held}");
    }
    let (_, (), _, held) = collapse_search(
        FOLD,
        |c| Kept {
            kept: c - synthetic_gap(c, &[]),
            noise: SYNTHETIC_NOISE * c / FOLD,
            state: (),
        },
        COLLAPSE_TOLERANCE,
        COLLAPSE_ITERATIONS,
        COLLAPSE_STEP,
    );
    assert!(held);
}

#[test]
fn a_collapse_does_not_crawl_onto_a_zero_within_its_noise() {
    // A dip that brings `g` to zero within the noise: the secant would
    // close in on it by ever shorter steps; the steps stay at least the
    // noise.
    let dips = [(0.0047, 17.06, 0.003)];
    let (fast, steps) = synthetic_collapse(&dips, COLLAPSE_STEP);
    assert!((fast - 0.6).abs() < 1e-3, "{fast}");
    let (_, plain_cold) = synthetic_collapse(&[], 0.0);
    assert!(steps * 2 < plain_cold, "{steps} against {plain_cold}");
}

#[test]
fn a_collapse_stops_where_its_gap_jumps_across_a_root() {
    // A solve with a 0.01 K tolerance makes `g` piecewise smooth, with
    // jumps up to its noise: here +4e-4 above the root at 2 bar and
    // −6e-4 below it, no point within the tolerance above. The search
    // stops within the noise of the root, well under its cap.
    let jump = |c: f64| 0.1 * (c - 2.0) + if c > 2.0 { 4e-4 } else { -6e-4 };
    let collapse = |start: f64, widest: f64| {
        collapse_search(
            start,
            |c| Kept {
                kept: c - jump(c),
                noise: 6.6e-4,
                state: (),
            },
            COLLAPSE_TOLERANCE,
            COLLAPSE_ITERATIONS,
            widest,
        )
    };
    for start in [2.5, 4.0, 10.0] {
        let (c, (), n, held) = collapse(start, COLLAPSE_STEP);
        let (_, (), plain, _) = collapse(start, 0.0);
        assert!((c - 2.0).abs() < 0.01, "from {start}: {c}");
        assert!(
            held && n <= plain && n < COLLAPSE_ITERATIONS,
            "from {start}: {n} steps against {plain}"
        );
    }
}

#[test]
fn a_noisy_rising_gap_keeps_its_steps_under_the_cap() {
    // A gap that rises slowly from 17 down to 8 bar (0.002 bar a bar),
    // then falls to its root at 2 bar, with a jitter of 0.003 bar, under
    // its noise of 0.005 bar: a solve to 0.01 K jumps by about that much.
    // A jitter that makes `g` dip must not pass for a falling gap: while
    // the gap rises, a step stays the plain one or at most `COLLAPSE_STEP`
    // of the CO₂ (#731 review).
    let gap = |c: f64| {
        let smooth = if c > 8.0 {
            0.02 + 0.002 * (17.0 - c)
        } else {
            0.038 * (c - 2.0) / 6.0
        };
        smooth + 0.003 * (c * 997.0).sin()
    };
    let mut evaluated = Vec::new();
    let (_, (), _, held) = collapse_search(
        17.0,
        |c| {
            evaluated.push((c, gap(c)));
            Kept {
                kept: c - gap(c),
                noise: 0.005,
                state: (),
            }
        },
        COLLAPSE_TOLERANCE,
        COLLAPSE_ITERATIONS,
        COLLAPSE_STEP,
    );
    assert!(held);
    for pair in evaluated.windows(2) {
        let ((c, g), (next, _)) = (pair[0], pair[1]);
        if c > 8.5 && next < c {
            let allowed = g.max(COLLAPSE_STEP * c);
            assert!(
                c - next <= allowed * (1.0 + 1e-9),
                "a step of {:.3} bar from {c:.3} bar, over the {allowed:.3} allowed",
                c - next
            );
        }
    }
}

/// Definition: the three roots, K, of the synthetic excess of
/// [`two_balances`]: a balance at 100 K, the excess falling back below
/// zero at 110 K, and a second balance at 120 K, each gap wider than a
/// scan step (3 K there), so the scan from [`TWO_BALANCES_BARE`] finds
/// the first.
const TWO_BALANCES: [f64; 3] = [100.0, 110.0, 120.0];

/// Definition: the grey body the synthetic scan starts from, 80 K, below
/// the first balance of [`TWO_BALANCES`].
const TWO_BALANCES_BARE: f64 = 80.0;

/// Definition: the light the synthetic surface absorbs, 100 W/m², which
/// only scales the scan's steps.
const TWO_BALANCES_ABSORBED: f64 = 100.0;

/// A synthetic excess, W/m², with two balances ([`TWO_BALANCES`]):
/// `1e-3 (t − 100)(t − 110)(t − 120)`, below zero under 100 K and
/// between 110 and 120 K.
fn two_balances(t: f64) -> f64 {
    let [a, b, c] = TWO_BALANCES;
    1e-3 * (t - a) * (t - b) * (t - c)
}

/// The first balance of [`two_balances`] from `seed` (#793).
fn first_of_two(seed: Option<f64>) -> f64 {
    first_balance(
        two_balances,
        TWO_BALANCES_ABSORBED,
        TWO_BALANCES_BARE,
        &Numerics::DEFAULT,
        seed,
    )
    .unwrap()
}

/// A balance seeded with the last one finds the scan's balance, the
/// first above the grey body, not the second one, wherever the seed lies
/// near it; a seed with no bracket within a scan step below it falls back
/// to the scan, bit for bit (#793).
#[test]
fn a_seeded_balance_finds_the_scans_first_balance() {
    let scan = first_of_two(None);
    assert!((scan - TWO_BALANCES[0]).abs() < TOLERANCE.0, "{scan}");
    assert!(two_balances(scan) >= 0.0, "{scan}");
    // The seed itself: the same bits, a balance solved again is the same.
    assert_eq!(first_of_two(Some(scan)).to_bits(), scan.to_bits());
    // Near it, below (back to the scan) and above (within one scan step).
    for seed in [99.0, 99.99, 100.004, 100.3, 101.5, 102.5] {
        let t = first_of_two(Some(seed));
        assert!(
            (t - scan).abs() < TOLERANCE.0,
            "seed {seed}: {t} against {scan}"
        );
        assert!(two_balances(t) >= 0.0, "seed {seed}: {t}");
    }
    // More than a scan step above the first balance, inside its warm
    // range: no bracket near the seed, the scan from the grey body.
    for seed in [105.0, 109.0] {
        assert_eq!(
            first_of_two(Some(seed)).to_bits(),
            scan.to_bits(),
            "seed {seed}"
        );
    }
    // Between the two balances, where the excess is below zero: a climb
    // from the seed would reach the second balance, 120 K; the search
    // goes back to the scan from the grey body.
    for seed in [111.0, 115.0, 119.5] {
        assert_eq!(
            first_of_two(Some(seed)).to_bits(),
            scan.to_bits(),
            "seed {seed}"
        );
    }
    // Under the grey body: ignored.
    assert_eq!(first_of_two(Some(70.0)).to_bits(), scan.to_bits());
}
