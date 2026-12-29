//! Tier 3: the climate through the planet's chain, on reference bodies
//! and water worlds: the boil loop (a boil that escapes all its water, a
//! leftover that condenses again, a cool small planet that does not
//! boil), the steam worlds past the steam world line, the reference
//! Earth's life and second solve, a migrated water world, and the boil
//! and steam nodes the frozen state keeps.
//!
//! Moved from `climate::heavy_tests` (#1232): they run `settled_with`,
//! `living` or `chain_with`, so they are tests of the planet's chain,
//! not of the climate solver alone, which `climate`'s own tests cover.
//! Every test here is `#[ignore = "heavy: …"]`; `mise run test:heavy --
//! climate` runs them with the solver's. A bound that fails is reported
//! with its numbers, never retuned.

use super::LABELS;
use super::bare::{Ground, bare_air, formed, surface_pass};
use super::chain::{Spun, chain_with, state_of};
use super::chain_tests::SNOWBALL;
use super::classify::classify;
use super::codes as planet_codes;
use super::draws::Drawn;
use super::interior_tests::{AU_492, CORE_492, MASS_492, WATER_492};
use super::settled::{Settled, settled_with};
use super::settled_tests::{EARTH_AR_SHARE, EARTH_N2_SHARE, EARTH_O2_SHARE, SMALL_MASS, nodes_of};
use super::tests::{
    EARTH, derived_from, reference_trial, trial, water_world_trial, with_fluence, with_star,
};
use super::water::boiled;
use crate::climate::codes;
use crate::climate::fixture::{EARTH_OBLIQUITY, rotation};
use crate::{Placement, Trial};
use science::escape::{WATER_PER_HYDROGEN, energy_limited_loss};
use science::habitable::{SURFACE_WATER_SHARE, runaway_flux};
use science::outgassing::column_pressure;
use science::units::{Bar, Day, Degree, EarthMass, EarthRadius, Kelvin, Kilogram, Metre};
use timeline::{
    Code, Designation, Gas, LiquidKind, Material, NodeValue, PlanetClass, Provenance, Seed,
    SystemNumber, Trace,
};

/// Definition: the life draw the chain of [`frozen_state`] takes, 0.5
/// (as `chain_tests.rs`: any draw, the state is what is read).
const HALF: f64 = 0.5;

/// Source: an F0V star's effective temperature, 7220 K (Pecaut &
/// Mamajek 2013, ApJS 208, 9, doi:10.1088/0067-0049/208/1/9, Table 5;
/// legacy `classify.rs` `f0v_at`), past the 7200 K hot end of Kopparapu
/// et al. 2014's fit, which `runaway_flux` clamps to.
const F0V: Kelvin = Kelvin(7220.0);

/// Definition: the flux of the boil tests, S⊕, round an [`F0V`] star,
/// 1.2963: a test input just under its runaway limit
/// (`runaway_flux(F0V)`, 1.29636 S⊕), in the band where the model boils
/// under that limit. The escaping boil's planet there (3e-4 of water, a
/// hundredth of its N₂, [`HUNDREDTH_OF_N2`], [`BOILING_MASS`]) absorbs
/// 282.68 W/m² (Bond albedo 0.359) and boils, while its thermostat still
/// balances at 288 K on the climate's column (at Earth's mass it absorbed
/// 291.03 W/m², Bond albedo 0.340, against its saturated column's peak of
/// 289.94 W/m², until #705). The flux cannot rise (the runaway
/// limit caps it), so the band is held by the N₂; legacy's 1.28 S⊕ lies
/// under the model's boil
/// threshold (study 26, "The boil": the threshold sits about 15 % above
/// Kopparapu et al. 2014's for the Sun, #680). The band widens when #680
/// lowers the threshold.
const F0V_BOILING_FLUX: f64 = 1.2963;

/// Definition: the mass of the boil tests' planet, Earth masses, 0.5: a
/// test input that keeps both first runs in the boil band. Until #705
/// the planet had Earth's mass; the cloud albedo refitted with ozone over
/// the climate's own ground (`CLOUD_ALBEDO` 0.296 to 0.322, 0.321 since #851) raised its
/// Bond albedo from 0.340 to 0.3515 (it holds no O₂, so no ozone darkens
/// it), and it absorbed 286.02 W/m², under its saturated column's peak
/// (289.94 W/m² before #705): no boil, and no N₂ cut can bring the peak
/// under about 289.7 W/m². A lighter planet's lower gravity lowers the
/// peak. Measured by a probe at this flux, with [`HUNDREDTH_OF_N2`] and
/// 3e-4 of water (release build, 2026-11-26): 0.7 Earth masses absorbs
/// 284.08 W/m² (Bond albedo 0.356) and does not boil; 0.5 absorbs
/// 282.68 W/m² (0.359) and boils.
const BOILING_MASS: f64 = 0.5;

/// Definition: the water share of the boil that escapes all its water,
/// 3e-4 of the mass (legacy `a_boil_that_escapes_all_its_water_ends_dry`).
const ESCAPING_WATER: f64 = 3.0e-4;

/// Definition: the volatile scatter that cuts the N₂ to a hundredth, dex,
/// in the order CO₂, N₂, S, CH₄, NH₃: `log10(0.01) = -2` on N₂, a test
/// input that puts both boil tests' first runs in the boil band. Legacy
/// `recondensed()` cut it to a tenth (`N2_SHARE`, 0.1, so that the F
/// star's Rayleigh scattering does not keep the first run from boiling,
/// #522). The absorbed light hardly moves with the N₂ (291.0 W/m² at a
/// tenth and at a hundredth): the dry gas sets the saturated column's
/// peak instead, through the air's mean molar mass, which sets how much
/// vapour a column of given pressure holds. Earth's 0.0129 bar of argon
/// (#694, 40 g/mol) on a tenth of the N₂ raises that peak from 290.85 to
/// 292.31 W/m² (the same pressure of N₂ only to 291.12; with argon given
/// N₂'s molar mass, argon and N₂ match, and with N₂'s heat capacity the
/// argon still raises it by 1.46 W/m²), above the 290.88 W/m² the planet
/// absorbs: a tenth no longer boils. Measured on the merged branch
/// (stellar spectra of #655, argon of #694), the first runs' peak against
/// their absorbed light, W/m²:
///
/// | N₂ cut | escaping boil | recondensed boil |
/// | --- | --- | --- |
/// | a tenth (−1) | 292.31 against 290.88: no boil | 293.16 against 291.72: no boil |
/// | 10^−1.3 | 290.72 against 291.10: boils | 291.43 against 292.09: boils |
/// | 10^−1.6 | 290.15 against 291.08: boils | 290.68 against 292.13: boils |
/// | a hundredth (−2) | 289.94 against 291.03: boils | 290.32 against 292.12: boils |
///
/// The table was measured at Earth's mass, before #705 moved the tests to
/// [`BOILING_MASS`]. A hundredth gave margins of 1.1 and 1.8 W/m², near
/// the most the cut can give (the column's peak with no N₂ but its argon tends to about
/// 289.7 W/m²). With the rule's N₂ the escaping boil's planet has a Bond
/// albedo of 0.368 and absorbs 278.7 W/m² (measured before the argon,
/// which only raises the peak), far under the moist limit, and does not
/// boil.
const HUNDREDTH_OF_N2: [f64; 5] = [0.0, -2.0, 0.0, 0.0, 0.0];

/// Definition: the leftover the steam run hands its recondensed water,
/// 0.03 bar on the formed body (legacy `recondensed()`'s `left_bar`).
const LEFTOVER: Bar = Bar(0.03);

/// Definition: the XUV fluence of the recondensed boil, J/m², 1e14: a
/// test input about 73 times under the Sun's scaled to
/// [`F0V_BOILING_FLUX`] (7.3e15). The water is sized so that the steam
/// run's `9 H` (about 6.5e21 kg at this fluence) leaves [`LEFTOVER`]:
/// 7.9e-4 of the mass at [`BOILING_MASS`] (3.6e-4 at Earth's mass). The
/// planet's first run then lies in the boil band: Bond albedo 0.349,
/// 287.21 W/m² absorbed under [`HUNDREDTH_OF_N2`], and it boils; its
/// recondensed run (Bond albedo 0.3645, 280.30 W/m²) keeps too little
/// water to boil (at Earth's mass, until #705: 0.338 and 292.12 W/m²
/// against a peak of 290.32 W/m², then 0.353 and 285.4 W/m²). The fluence
/// was kept when #705 halved the mass. A larger fluence
/// sizes more water, with more ice volatiles and a higher albedo, and
/// takes the first run out of the band. It was 2e14 (7.2e-4 of water)
/// until two changes each took that planet out of the band, and each
/// found it boiling again at 1e14: the stellar spectra of #655 (they
/// raise this F star's planet's albedo by about 0.007, 0.324 to 0.330 at
/// 2e14, and its first run absorbed 295.3 W/m² and did not boil), and
/// the argon of #694 (Earth's 0.013 bar of argon on the case's tenth of
/// its N₂; checked by zeroing the argon). After the two met, 1e14 no
/// longer boiled at a tenth of the N₂ either: the cut to a hundredth
/// ([`HUNDREDTH_OF_N2`]) holds the band instead of a smaller fluence.
const RECONDENSED_FLUENCE: f64 = 1.0e14;

/// Definition: the obliquity of the boil tests' planets, 50°: a test
/// input that keeps their first runs ice-free. Since #1018 the ice of a
/// planet with little water is pure ice at the poles, no longer thinned
/// by its reach (the escaping boil keeps 7.6e19 kg of surface water, a
/// reach well under 1, measured), and at Earth's obliquity (and at 0°, the frozen state's)
/// their small polar caps raised the first runs' Bond albedo past the
/// boil band: 0.3745 for the escaping boil and 0.3846 for the recondensed
/// one, against about 0.365 at most to boil. At 50° the annual profile
/// is too flat for the line temperature at a 288 K mean (no ice, the
/// same albedos at 60°): 0.3447 and 0.3572, and both boil; at 40° their
/// caps remain (0.3734 and 0.3817). Measured in release, 2026-12-06.
const BOIL_OBLIQUITY: Degree = Degree(50.0);

/// Definition: the rounds of the recondensed boil's water sizing, 3
/// (legacy `recondensed()`): the body barely moves with its water.
const SIZING_ROUNDS: usize = 3;

/// Definition: the share of its formed water a recondensed boil keeps at
/// most, 1e-3 (legacy `a_boil_whose_leftover_recondenses_keeps_its_ocean`).
const RECONDENSED_SHARE: f64 = 1e-3;

/// Definition: the cool small planet's orbit, 1.5 AU, and its water,
/// 1e-3 of the mass (legacy `a_cool_small_planet_does_not_boil`).
const COOL_SMALL: (f64, f64) = (1.5, 1.0e-3);

/// A planet of [`BOILING_MASS`] and Earth's composition with a water
/// share `water` and a volatile `scatter`, at [`F0V_BOILING_FLUX`] round
/// an [`F0V`] star (its orbit `flux^-½` AU), not migrated.
fn f0v_earth(trace: &mut Trace, water: f64, scatter: Option<[f64; 5]>) -> (Trial, Drawn) {
    let au = F0V_BOILING_FLUX.powf(-0.5);
    let t = trial(trace, 1, BOILING_MASS, au, 0.0);
    let t = with_star(trace, &t, F0V);
    let drawn = Drawn::fixed(
        &t,
        trace,
        EARTH.core_mass_fraction,
        water,
        0.0,
        Some(false),
        0.0,
        None,
        scatter,
    );
    (t, drawn)
}

/// The planet `t` of composition `d`, settled at Earth's obliquity with
/// the snowball draw of seed 1.
fn settle(trace: &mut Trace, t: &Trial, d: &Drawn) -> Settled {
    settle_at(trace, t, d, EARTH_OBLIQUITY)
}

/// [`settle`] at `obliquity`.
fn settle_at(trace: &mut Trace, t: &Trial, d: &Drawn, obliquity: Degree) -> Settled {
    let rot = rotation(trace, obliquity, false);
    settled_with(t, d, &rot, Seed::new(1).derive(LABELS.snowball), trace).unwrap()
}

#[test]
#[ignore = "heavy: a full boil loop, the first and the steam runs, 127 s in release"]
fn a_boil_that_escapes_all_its_water_ends_dry() {
    assert!(F0V_BOILING_FLUX < runaway_flux(F0V).0);
    let mut trace = Trace::new();
    let (t, d) = f0v_earth(&mut trace, ESCAPING_WATER, Some(HUNDREDTH_OF_N2));
    let s = settle_at(&mut trace, &t, &d, BOIL_OBLIQUITY);
    let verdicts = nodes_of(&trace, codes::CLIMATE_BOILS);
    assert_eq!(verdicts[0].1, NodeValue::Flag(true), "{verdicts:?}");
    let water = &s.bare.surface.as_ref().unwrap().water;
    assert!(*water.runaway.value() && *water.boiled.value(), "{water:?}");
    assert_eq!(derived_from(&trace, water.boiled.node()), [verdicts[0].0]);
    let c = s.climate.as_ref().unwrap();
    assert_ne!(
        c.liquid.map(|l| *l.value()),
        Some(LiquidKind::Water),
        "{c:?}"
    );
    assert_eq!(water.inventory.value().0, 0.0, "{water:?}");
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    // A runaway with the air it has left: dry, and a greenhouse over 1 bar.
    assert_eq!(
        *classify(&t, &s, &mut trace).unwrap().value(),
        PlanetClass::RunawayGreenhouse
    );
}

/// The bulk water share, under [`RECONDENSED_FLUENCE`], whose steam run hands [`LEFTOVER`] to its
/// recondensed water: the surface water `9 H + L / k` (`L` the mass of
/// [`LEFTOVER`] on the formed body, `H` its energy-limited hydrogen loss,
/// `k` the cosmic shoreline's share of a first steam run) over
/// [`SURFACE_WATER_SHARE`] of the mass, in [`SIZING_ROUNDS`] rounds.
fn recondensing_water() -> f64 {
    let mut water = ESCAPING_WATER;
    for _ in 0..SIZING_ROUNDS {
        let mut trace = Trace::new();
        let (t, d) = f0v_earth(&mut trace, water, Some(HUNDREDTH_OF_N2));
        let t = with_fluence(&mut trace, &t, RECONDENSED_FLUENCE);
        let Ground::Formed(f) = formed(&t, &d, &mut trace).unwrap() else {
            panic!("an Earth has a surface");
        };
        let exposed = f.body.exposed();
        let fluence = *f.trial.sources.primary().xuv.fluence.value();
        let radius = Metre::from(*exposed.radius.value());
        let (k, _) = super::escape::roche(&f.trial, radius, exposed.mass).unwrap();
        let hydrogen = energy_limited_loss(radius, exposed.mass, fluence, k);
        let verdict = trace
            .leaf(Code::of("test.boils"), true, Provenance::Imposed)
            .unwrap();
        let steam = boiled(&f.trial, &exposed, f.surface, verdict, &mut trace).unwrap();
        let ground = surface_pass(&f, steam, None, &mut trace).unwrap();
        bare_air(&ground, &mut trace).unwrap();
        let kept = nodes_of(&trace, planet_codes::AIR_SHORELINE_KEPT);
        let NodeValue::Number { value: share, .. } = kept.last().unwrap().1 else {
            panic!("a share: {kept:?}");
        };
        let bulk = f.body.bulk();
        let per_kg = column_pressure(
            Kilogram(1.0),
            *bulk.surface_gravity.value(),
            Metre::from(*bulk.radius.value()),
        );
        let left = LEFTOVER.0 / per_kg.0;
        let surface = WATER_PER_HYDROGEN * hydrogen.0 + left / share;
        water = surface / (SURFACE_WATER_SHARE * Kilogram::from(EarthMass(BOILING_MASS)).0);
    }
    water
}

/// #1520: a drawn moon that loses its steam is damped again, from its drawn
/// eccentricity, on the body the steam left, so that its heat stays its
/// pair's; its second loss keeps that orbit, as it keeps the heat.
#[test]
fn a_moon_that_loses_its_steam_keeps_its_pairs_heat() {
    let mut trace = Trace::new();
    // Definition: three times the water of a boil that recondenses, enough
    // for some steam to outlast the first loss.
    let (t, d) = f0v_earth(
        &mut trace,
        3.0 * recondensing_water(),
        Some(HUNDREDTH_OF_N2),
    );
    let mut t = with_fluence(&mut trace, &t, RECONDENSED_FLUENCE);
    let flag = |trace: &mut Trace, code| {
        let flag = trace.leaf(Code::of(code), true, Provenance::Imposed);
        flag.unwrap()
    };
    t.chondritic = Some(flag(&mut trace, "test.chondritic"));
    let e = science::units::Fraction::new(0.01).unwrap();
    let e = trace.leaf(Code::of("test.eccentricity"), e, Provenance::Imposed);
    t.orbit.eccentricity = e.unwrap();
    // Definition: any heat above its own tide's 3e5 W; what is checked is
    // that it stays.
    let pair = trace.leaf(
        Code::of("test.pair"),
        science::units::Watt(1e7),
        Provenance::Imposed,
    );
    t.resonance = Some(pair.unwrap());
    let Ground::Formed(f) = formed(&t, &d, &mut trace).unwrap() else {
        panic!("an Earth has a surface");
    };
    let boils = flag(&mut trace, "test.boils");
    let steam = boiled(&f.trial, &f.body.exposed(), f.surface, boils, &mut trace).unwrap();
    let ground = surface_pass(&f, steam, None, &mut trace).unwrap();
    let (first, _) = &ground.after;
    assert!(first.mass.value().0 < t.mass.value().0);
    let left = first.orbit.eccentricity;
    assert_ne!(left.node(), f.trial.orbit.eccentricity.node());
    assert!(derived_from(&trace, left.node()).contains(&t.orbit.eccentricity.node()));
    let bare = bare_air(&ground, &mut trace).unwrap();
    assert!(bare.trial.mass.value().0 < first.mass.value().0);
    assert_eq!(bare.trial.orbit.eccentricity.node(), left.node());
    let ratio = bare.heat.tidal.value().0 / 1e7;
    assert!((ratio - 1.0).abs() < 1e-9, "{ratio}");
}

#[test]
#[ignore = "heavy: a full boil loop, three runs and the water sizing, 4.3 s in release"]
fn a_boil_whose_leftover_recondenses_keeps_its_ocean() {
    let mut trace = Trace::new();
    let (t, d) = f0v_earth(&mut trace, recondensing_water(), Some(HUNDREDTH_OF_N2));
    let t = with_fluence(&mut trace, &t, RECONDENSED_FLUENCE);
    let Ground::Formed(f) = formed(&t, &d, &mut trace.clone()).unwrap() else {
        panic!("an Earth has a surface");
    };
    let all = f.surface.value().0;
    let s = settle_at(&mut trace, &t, &d, BOIL_OBLIQUITY);
    let verdicts: Vec<_> = nodes_of(&trace, codes::CLIMATE_BOILS)
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    assert_eq!(verdicts, [NodeValue::Flag(true), NodeValue::Flag(false)]);
    let water = &s.bare.surface.as_ref().unwrap().water;
    assert!(
        *water.boiled.value() && !*water.runaway.value(),
        "{water:?}"
    );
    let kept = water.inventory.value().0;
    assert!(
        kept > 0.0 && kept < RECONDENSED_SHARE * all,
        "{kept} of {all}"
    );
    let c = s.climate.as_ref().unwrap();
    assert_eq!(
        c.liquid.map(|l| *l.value()),
        Some(LiquidKind::Water),
        "{c:?}"
    );
    assert!(derived_from(&trace, water.runaway.node()).contains(&water.inventory.node()));
    // No runaway kept: the ocean it keeps is no runaway greenhouse.
    assert_ne!(
        *classify(&t, &s, &mut trace).unwrap().value(),
        PlanetClass::RunawayGreenhouse
    );
}

#[test]
#[ignore = "heavy: a full boil loop, 6.3 s at opt-level 0, 0.3 s in release"]
fn a_cool_small_planet_does_not_boil() {
    let mut trace = Trace::new();
    let (au, w) = COOL_SMALL;
    let (t, d) = water_world_trial(&mut trace, SMALL_MASS, EARTH.core_mass_fraction, w, au);
    let Ground::Formed(f) = formed(&t, &d, &mut trace.clone()).unwrap() else {
        panic!("a small planet has a surface");
    };
    let s = settle(&mut trace, &t, &d);
    let water = &s.bare.surface.as_ref().unwrap().water;
    assert!(
        !*water.runaway.value() && !*water.boiled.value(),
        "{water:?}"
    );
    assert_eq!(*water.inventory.value(), *f.surface.value());
}

/// Source: an M9V star's effective temperature, 2400 K (Pecaut & Mamajek
/// 2013, ApJS 208, 9, doi:10.1088/0067-0049/208/1/9, Table 5), the star of
/// the #492 body; the cool end of Kopparapu et al. 2014's fit (2600 K),
/// which `runaway_flux` clamps to.
const M9V: Kelvin = Kelvin(2400.0);

/// Definition: the steam over which a column is a deep supercritical one,
/// 1e5 bar (legacy `the_492_super_earth_is_a_steam_world` and #438: the
/// census's empty band runs from 1e3 to 1e5 bar).
const DEEP_STEAM: Bar = Bar(1.0e5);

/// Source: a steam world's surface, over 1000 K, under every source's
/// post-runaway surface temperature: Barnes et al. 2013 (Astrobiology 13,
/// 225, arXiv:1203.5104, about 1400 K), Kasting 1988 (Icarus 74, 472,
/// about 1500 K) and Goldblatt et al. 2013 (Nature Geosci. 6, 661, about
/// 1600 K), as study 26 § 4 cites them (legacy
/// `the_492_super_earth_is_a_steam_world`'s bound: past the moist
/// plateau, not held at water's critical point).
const STEAM_WORLD_SURFACE: Kelvin = Kelvin(1000.0);

/// Definition: the thick steam runaway of #438 (legacy `climate.rs`
/// `a_thick_steam_runaway_settles_past_the_end_of_the_plateau`): 1 M⊕,
/// a core share of 0.325, 30 % water, at 0.7 AU of the Sun.
const THICK_STEAM: (f64, f64, f64, f64) = (1.0, 0.325, 0.3, 0.7);

/// Source: the surface of a thick steam runaway past the plateau, 1500 to
/// 2500 K: Kasting 1988 (*Icarus* 74, 472, doi:10.1016/0019-1035(88)90116-9;
/// over 1500 K for a full ocean), Goldblatt et al. 2013 (*Nat. Geosci.*
/// 6, 661, doi:10.1038/ngeo1892; a stable steam state from about
/// 1600 K), Boukrouche et al. 2021 § 4.3 (1835 K to 2451 K); study 26's
/// window.
const THICK_STEAM_WINDOW: (Kelvin, Kelvin) = (Kelvin(1500.0), Kelvin(2500.0));

/// Whether `settled` stands under a steam envelope: its last shell is
/// `Steam`.
fn under_steam(settled: &Settled) -> bool {
    settled
        .bare
        .body
        .layers()
        .last()
        .is_some_and(|s| *s.material.value() == Material::Steam)
}

#[test]
#[ignore = "heavy: a steam world settled, its pass on the envelope, 8.4 s at opt-level 0, 0.35 s in release"]
fn the_492_super_earth_is_a_steam_world() {
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, MASS_492, CORE_492, WATER_492, AU_492);
    let t = with_star(&mut trace, &t, M9V);
    assert!(t.sources.primary().flux.value().0 > runaway_flux(M9V).0);
    let s = settle(&mut trace, &t, &d);
    let hides = s.hides_surface.expect("a body with a surface is judged");
    assert!(*hides.value());
    assert_eq!(
        *classify(&t, &s, &mut trace).unwrap().value(),
        PlanetClass::SteamWorld
    );
    let c = s.climate.as_ref().unwrap();
    let h2o = *c.atmosphere.partial[&Gas::H2o].value();
    let temperature = *c.global.surface_temperature.value();
    assert!(h2o > DEEP_STEAM, "{h2o:?}");
    assert!(temperature > STEAM_WORLD_SURFACE, "{temperature:?}");
    assert!(under_steam(&s));
    // Printed, not asserted (D4): what the code gives today, for the
    // documentation to quote.
    println!(
        "#492: radius {:?}, surface temperature {temperature:?}",
        s.bare.body.bulk().radius.value()
    );
    // Over the dry core under the steam (Turbet et al. 2020 § 3.1); the
    // condensed twin is not a bound outside their grid (#684).
    let layers = s.bare.body.layers();
    let core = layers[layers.len() - 2];
    assert!(EarthRadius::from(*core.outer_radius.value()).0 < s.bare.body.bulk().radius.value().0);
    let code_of = |id| trace.node(id).unwrap().code.as_str().to_owned();
    let lost = nodes_of(&trace, planet_codes::WATER_STEAM_LOST);
    let (last, _) = lost.last().expect("a runaway loses steam");
    assert!(
        derived_from(&trace, *last)
            .into_iter()
            .any(|id| code_of(id) == planet_codes::RADIUS_STEAM)
    );
    let water = &s.bare.surface.as_ref().unwrap().water;
    assert!(
        derived_from(&trace, water.boiled.node())
            .into_iter()
            .any(|id| code_of(id) == codes::CLIMATE_BOILS)
    );
    let lines: Vec<_> = nodes_of(&trace, codes::CLIMATE_HIDES_SURFACE)
        .into_iter()
        .map(|(_, v)| v)
        .collect();
    assert_eq!(lines, [NodeValue::Flag(true), NodeValue::Flag(true)]);
}

#[test]
#[ignore = "heavy: a thick steam runaway settled, its pass on the envelope, 7.4 s at opt-level 0, 0.34 s in release"]
fn a_thick_steam_runaway_settles_past_the_end_of_the_plateau() {
    let mut trace = Trace::new();
    let (mass, core, water, au) = THICK_STEAM;
    let (t, d) = water_world_trial(&mut trace, mass, core, water, au);
    let s = settle(&mut trace, &t, &d);
    let w = &s.bare.surface.as_ref().unwrap().water;
    assert!(*w.runaway.value(), "{w:?}");
    let c = s.climate.as_ref().unwrap();
    let h2o = *c.atmosphere.partial[&Gas::H2o].value();
    let temperature = *c.global.surface_temperature.value();
    assert!(h2o > DEEP_STEAM, "{h2o:?}");
    let (low, high) = THICK_STEAM_WINDOW;
    assert!((low.0..=high.0).contains(&temperature.0), "{temperature:?}");
    assert!(c.liquid.is_none(), "{c:?}");
    assert!(*s.hides_surface.expect("judged").value());
    assert!(under_steam(&s));
}

/// Definition: a life draw under any chance of life, 0 (legacy
/// `earth_has_oxygenic_life`).
const LIVING_DRAW: f64 = 0.0;

/// Definition: Earth's dry air by volume, N₂, O₂ and argon, the
/// settled tests' measured shares (NASA Earth fact sheet).
const EARTH_BY_VOLUME: [f64; 3] = [EARTH_N2_SHARE, EARTH_O2_SHARE, EARTH_AR_SHARE];

/// Definition: the relative tolerance on the N₂ and O₂ of
/// [`EARTH_BY_VOLUME`], 1e-3: about twice the fact sheet's own gap to
/// the CIPM-2007 air that `science::life::O2_PER_N2` carries over (O₂
/// 0.209 390 against 0.2095, 5.2e-4; N₂'s is 6e-5), one bound for both.
const N2_O2_GAP: f64 = 1e-3;

/// Definition: the relative tolerance on the argon of
/// [`EARTH_BY_VOLUME`], 0.02: the chain's own argon excess by weight,
/// +1.9 % on the measured 0.0127 bar (`earth_weighs_its_argon`,
/// `docs/science/planet-atmospheres.md`, "Argon (study 29)"), rounded
/// up; the share by volume carries it.
const ARGON_GAP: f64 = 0.02;

#[test]
#[ignore = "heavy: the bistable Earth settled, then solved twice more on its oxygenated air, about 243 s at opt-level 0, 8.3 s in release"]
fn the_reference_earth_lives_and_reaches_its_climate() {
    use super::life::living;
    use super::settled::climate_of;
    use super::settled_tests::{PREINDUSTRIAL_CO2, PREINDUSTRIAL_RANGE};
    use crate::climate::fixture::EARTH_OBLIQUITY as OBLIQUITY;
    use crate::planet::uniform_draw;
    use science::life::O2_PER_N2;
    use timeline::Biosphere;

    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &EARTH);
    let rot = rotation(&mut trace, OBLIQUITY, false);
    let seed = Seed::new(1).derive(LABELS.snowball);
    let settled = settled_with(&t, &d, &rot, seed, &mut trace).unwrap();
    let snowball = (uniform_draw(seed), Provenance::Drawn);
    let life = living(settled, &t.age, LIVING_DRAW, &rot, snowball, &mut trace).unwrap();
    assert_eq!(*life.life.unwrap().value(), Biosphere::Modern);
    // The stop rule of the plan: the climate the class reads, solved
    // again on the oxygenated air, is Earth's preindustrial one.
    let second = life.settled.climate.as_ref().unwrap();
    let t2 = second.global.surface_temperature.value().0;
    println!(
        "second solve: {t2:.3} K, CO2 {:.4e} bar",
        second.atmosphere.partial[&Gas::Co2].value().0
    );
    assert!(
        (PREINDUSTRIAL_RANGE.0.0..=PREINDUSTRIAL_RANGE.1.0).contains(&t2),
        "{t2} K, {second:?}"
    );
    let mut bare = life.settled.bare.clone();
    let air = &mut bare.surface.as_mut().unwrap().atmosphere;
    let (n2, o2) = (
        air.partial[&Gas::N2].value().0,
        air.partial[&Gas::O2].value().0,
    );
    assert_eq!(o2, O2_PER_N2 * n2);
    // The methane a modern biosphere keeps around the Sun on this gravity.
    let stars: Vec<_> = t
        .sources
        .iter()
        .map(|s| (*s.effective_temperature.value(), *s.flux.value()))
        .collect();
    let gravity = *life.settled.bare.body.bulk().surface_gravity.value();
    assert_eq!(
        *air.partial[&Gas::Ch4].value(),
        science::life_gases::modern_methane(&stars, gravity)
    );
    // Read by volume, the settled air is Earth's dry air (#768).
    let p = crate::climate::weights(&second.atmosphere.partial)
        .unwrap()
        .partial_pressures();
    let dry = p.total() - p.h2o;
    let read = [p.n2 / dry, p.o2 / dry, p.ar / dry];
    let gaps = [N2_O2_GAP, N2_O2_GAP, ARGON_GAP];
    for ((share, measured), gap) in read.into_iter().zip(EARTH_BY_VOLUME).zip(gaps) {
        assert!(
            (share / measured - 1.0).abs() <= gap,
            "{share} against {measured}, {p:?}"
        );
    }

    // The oxygenated air with Earth's preindustrial CO₂, solved. The
    // carbonate thermostat rebuilds the CO₂ from the carbon inventory
    // (`ClimateInputs::carbon`), so the air's CO₂ is a starting point:
    // this is the second solve again, which the 280 ppm do not move.
    let co2 = trace
        .leaf(Code::of("test.co2"), PREINDUSTRIAL_CO2, Provenance::Input)
        .unwrap();
    air.partial.insert(Gas::Co2, co2);
    let (c, ..) = climate_of(&bare, &rot, snowball, &mut trace).unwrap();
    let preindustrial = c.global.surface_temperature.value().0;
    assert!(
        (PREINDUSTRIAL_RANGE.0.0..=PREINDUSTRIAL_RANGE.1.0).contains(&preindustrial),
        "{preindustrial} K, {c:?}"
    );
}

#[test]
#[ignore = "heavy: a wet Earth-mass water world settled, one bistable solve"]
fn a_migrated_water_world_in_the_habitable_zone_is_an_ocean_world() {
    // 1 M_E, 30 % water (some 1300 oceans), at 1 au, the volatiles of its
    // ice without their scatter: the ocean keeps most of them out of the
    // air (legacy `classify.rs` l.428).
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, 1.0, EARTH.core_mass_fraction, 0.3, 1.0);
    let s = settle(&mut trace, &t, &d);
    let c = s.climate.as_ref().unwrap();
    assert_eq!(
        c.liquid.map(|l| *l.value()),
        Some(LiquidKind::Water),
        "{c:?}"
    );
    assert_eq!(
        *classify(&t, &s, &mut trace).unwrap().value(),
        PlanetClass::OceanWorld
    );
}

/// Source: a K5V star's effective temperature, 4440 K, and its
/// luminosity, `10^-0.76` = 0.174 L_sun (Pecaut & Mamajek 2013, ApJS 208,
/// 9, doi:10.1088/0067-0049/208/1/9, Table 5, in the version of
/// Mamajek's "A Modern Mean Dwarf Stellar Color and Effective Temperature
/// Sequence").
const K5V: (Kelvin, f64) = (Kelvin(4440.0), 0.174);

/// Definition: the orbit of the K5V bodies, 0.4 au (legacy
/// `a_runaway_weighs_the_water_its_own_pass_kept`), near their cosmic
/// shoreline.
const K5V_ORBIT_AU: f64 = 0.4;

/// Definition: the K5V bodies' water, 10 % of the mass, and core share
/// 0.25 (legacy).
const K5V_WATER: (f64, f64) = (0.1, 0.25);

#[test]
#[ignore = "heavy: three runaway bodies settled with their pass on the envelope"]
fn a_runaway_weighs_the_water_its_own_pass_kept() {
    // A runaway's kept pass loses more of its steam to the cosmic
    // shoreline than the energy-limited escape it was handed: the class
    // is read on the pass that was kept, and a steam world's layers sum to
    // its whole mass (#513; legacy `classify.rs` l.704). The bodies are
    // those of the legacy test: 0.3 and 0.6 M_E with 10 % of water at
    // 0.4 au round a K5V star, and the #492 super-Earth.
    let (teff, luminosity) = K5V;
    let (water, core) = K5V_WATER;
    // The trial's flux is `au^-2` S_E: the K5V's flux at 0.4 au.
    let equivalent_au = K5V_ORBIT_AU / luminosity.sqrt();
    let mut bodies = Vec::new();
    for mass in [0.3, 0.6] {
        let mut trace = Trace::new();
        let (t, d) = water_world_trial(&mut trace, mass, core, water, equivalent_au);
        let t = with_star(&mut trace, &t, teff);
        bodies.push((trace, t, d));
    }
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, MASS_492, CORE_492, WATER_492, AU_492);
    let t = with_star(&mut trace, &t, M9V);
    bodies.push((trace, t, d));
    let mut hidden = false;
    for (mut trace, t, d) in bodies {
        let s = settle(&mut trace, &t, &d);
        let water = &s.bare.surface.as_ref().unwrap().water;
        assert!(*water.runaway.value(), "{water:?}");
        let class = *classify(&t, &s, &mut trace).unwrap().value();
        if *s.hides_surface.unwrap().value() {
            hidden = true;
            assert_eq!(class, PlanetClass::SteamWorld);
            let layers: f64 = s.bare.body.layers().iter().map(|l| l.mass.value().0).sum();
            let whole = s.bare.body.whole_mass().0.0;
            assert!(
                (layers - whole).abs() <= 1e-9 * whole,
                "{layers} vs {whole}"
            );
        } else {
            assert_ne!(class, PlanetClass::SteamWorld);
        }
    }
    assert!(hidden, "no steam world hides its surface");
}

/// Definition: a survey number for the placements of the tests below,
/// 10 000 (the first, as `chain_tests.rs`).
const SURVEY: u32 = 10_000;

/// Definition: the rotation period of the tests below, one Earth day.
const DAY: Day = Day(1.0);

/// The planet `t` of composition `d` at `obliquity` through the chain and
/// into its state, with the state frozen: the state and its graph.
fn frozen_state(
    trace: &mut Trace,
    t: Trial,
    d: &Drawn,
    obliquity: Degree,
) -> (
    super::chain::Chained,
    timeline::PlanetState,
    timeline::CauseGraph,
) {
    let spin = timeline::Spin {
        rotation_period: trace
            .leaf(Code::of("test.rotation"), DAY, Provenance::Input)
            .unwrap(),
        obliquity: trace
            .leaf(Code::of("test.obliquity"), obliquity, Provenance::Input)
            .unwrap(),

        state: trace
            .leaf(
                Code::of("test.spin-state"),
                timeline::SpinState::Free,
                Provenance::Input,
            )
            .unwrap(),
    };
    let chained = chain_with(&t, d, Spun::Placed(&spin), SNOWBALL, HALF, trace).unwrap();
    let placement = Placement {
        designation: Designation::planet(SystemNumber::new(SURVEY).unwrap(), 1).unwrap(),
        seed: t.seed,
        spin,
        trial: t,
        chain: None,
    };
    let mut state = state_of(&placement, chained.clone(), trace).unwrap();
    let graph = trace.freeze(&mut state).unwrap();
    (chained, state, graph)
}

#[test]
#[ignore = "heavy: a full boil loop and the water sizing, then the state frozen, about 5 s in release"]
fn a_recondensed_boil_shows_in_the_tree() {
    let mut trace = Trace::new();
    let (t, d) = f0v_earth(&mut trace, recondensing_water(), Some(HUNDREDTH_OF_N2));
    let t = with_fluence(&mut trace, &t, RECONDENSED_FLUENCE);
    let (chained, state, graph) = frozen_state(&mut trace, t, &d, BOIL_OBLIQUITY);
    let water = &chained.living.settled.bare.surface.as_ref().unwrap().water;
    assert!(
        *water.boiled.value() && !*water.runaway.value(),
        "{water:?}"
    );
    let surface = state.surface.as_ref().expect("an Earth has a surface");
    println!(
        "recondensed boil: inventory {:?}, surface temperature {:?}",
        water.inventory.value(),
        surface.climate.surface_temperature.value()
    );
    let code = |id: timeline::NodeId| graph.node(id).unwrap().code.as_str().to_owned();
    let parents = |id: timeline::NodeId| match &graph.node(id).unwrap().origin {
        timeline::Origin::Derived { from } => from.clone(),
        origin => panic!("{origin:?} is not derived"),
    };
    // The state keeps the settled water: its `boiled` node is the one of
    // the graph, derived from the true `planet.climate.boils` verdict.
    let boiled = surface.water.boiled.node();
    assert_eq!(code(boiled), planet_codes::WATER_BOILED);
    let boils: Vec<_> = parents(boiled)
        .into_iter()
        .filter(|&id| code(id) == codes::CLIMATE_BOILS)
        .collect();
    assert_eq!(boils.len(), 1, "boiled derives from one verdict");
    assert_eq!(
        graph.node(boils[0]).unwrap().value,
        NodeValue::Flag(true),
        "the verdict under `boiled`"
    );
    // The runaway is the steam run's: its parents are that run's
    // inventory and runaway nodes, not the first run's.
    let runaway = surface.water.runaway.node();
    assert_eq!(code(runaway), planet_codes::WATER_RUNAWAY);
    assert!(!*surface.water.runaway.value());
    let from: Vec<String> = parents(runaway).into_iter().map(code).collect();
    assert!(
        from.iter().any(|c| c == planet_codes::WATER_INVENTORY),
        "{from:?}"
    );
    assert!(
        from.iter().any(|c| c == planet_codes::WATER_RUNAWAY),
        "{from:?}"
    );
}

#[test]
#[ignore = "heavy: a steam world through the chain, then the state frozen, about 1 s in release"]
fn the_steam_pass_boiled_node_is_not_kept() {
    let mut trace = Trace::new();
    let (t, d) = water_world_trial(&mut trace, MASS_492, CORE_492, WATER_492, AU_492);
    let t = with_star(&mut trace, &t, M9V);
    let (_, state, graph) = frozen_state(&mut trace, t, &d, Degree(0.0));
    assert!(state.surface.is_some());
    let kept = graph
        .nodes
        .iter()
        .filter(|n| n.code.as_str() == planet_codes::WATER_BOILED)
        .count();
    assert_eq!(kept, 1, "one planet.water.boiled node in the frozen graph");
}
