//! Tier 3: the climate solver against the outer edge of the habitable
//! zone, the convergence of its numerical constants (study 25, "Solver
//! constants", the rows marked tier 3), and the legacy climate tests that
//! solve a bistable Earth or sweep a body's light.
//!
//! Ported from `legacy-final:crates/mapgen/src/planet/climate.rs`
//! (`mod tests`), with the bounds unchanged except where the plan's
//! Decisions changed them. Every test here is `#[ignore = "heavy: …"]`;
//! `mise run test:heavy -- climate` runs them. A bound that fails is
//! reported with its numbers, never retuned.
//!
//! The convergence rows that run under 1 s are kept here on purpose
//! only when they run past about 3 s at opt-level 0 (tier 1's profile):
//! `collapse_tolerance_is_converged` (3.2 s), `scan_ratio_is_converged`
//! (5.8 s), `census_182_d` (13 s), `albedo_damping_is_converged` and
//! `a_planet_just_past_the_runaway_limit_runs_away_hot` (about 20 s);
//! the fixed points of Mars, a Triton-like body and Titan are checked
//! in tier 1 (`the_fixed_points_are_converged`).
//!
//! Covered elsewhere (tier 3, `branches_tests.rs` and `settled_tests.rs`):
//! Earth's snowball share against Hoffman et al. 2017
//! (`earth_snowballs_as_often_as_hoffman_dates`), and "same planet, same
//! answer" on a bistable body (`earth_twice_is_the_same_earth`).

use super::body::ClimateBody;
use super::branches::{Bistable, Solved, solve, solve_with};
use super::codes;
use super::fixture::{EARTH_OBLIQUITY, earth, mars, moved, rotation, titan};
use super::rce_loop::{LoopEnd, PassRecord, upper_loop_observed};
use super::settle::{Settle, albedo_for, frozen_at, frozen_start, pair_residuals};
use super::settle_tests::{TENTH, cold_methane_world, settled, triton_like};
use super::wet::{collapsed_climate, wet_balance, wet_climate};
use super::wet_tests::with_partial;
use super::wet_tests::{COLLAPSE_ORBIT, EARTH_SURFACE, TEST_ALBEDO, modern_air};
use super::{
    ALBEDO_DAMPING, ALBEDO_TOLERANCE_K, COLLAPSE_TOLERANCE, ClimateInputs, Numerics, SCAN_RATIO,
    THAW_STEPS, TOLERANCE,
};
use crate::planet::LABELS;
use crate::planet::chain_tests::SNOWBALL;
use crate::planet::interior_tests::{AU_492, CORE_492, MASS_492, WATER_492};
use crate::planet::settled_tests::{SMALL_MASS, nodes_of};
use crate::planet::testing::Drawn;
use crate::planet::testing::boiled;
use crate::planet::testing::classify;
use crate::planet::testing::codes as planet_codes;
use crate::planet::testing::{Ground, bare_air, bare_with, formed, surface_pass};
use crate::planet::testing::{Settled, settled_with};
use crate::planet::testing::{Spun, chain_with, state_of};
use crate::planet::tests::{
    EARTH, EARTH_WATER_FRACTION, MARS, ReferenceBody, TITAN, reference_trial, with_fluence,
    with_star,
};
use crate::planet::tests::{derived_from, trial, water_world_trial};
use crate::{Placement, Trial};
use science::balance::{
    EARTH_DRY_AIR, EARTH_MOIST_PLATEAU, EARTH_PLATEAU_OZONE, PLATEAU_SURFACES,
    SIMPSON_NAKAJIMA_W_M2, Solver, absorbed, moist_plateau, skin,
};
use science::constants::{PASCALS_PER_BAR, STANDARD_GRAVITY, STEFAN_BOLTZMANN};
use science::energy_balance::annual::Edge;
use science::escape::{WATER_PER_HYDROGEN, energy_limited_loss};
use science::habitable::{SURFACE_WATER_SHARE, maximum_greenhouse_flux, runaway_flux};
use science::outgassing::column_pressure;
use science::radiation::clouds::cloud_cover;
use science::radiation::column::{ColumnCache, Profile, outgoing_longwave};
use science::radiation::gases::{CO2_MOLAR_MASS, O2_MOLAR_MASS, PartialPressures, Weights};
use science::radiation::ozone::{EARTH_OZONE_COLUMN, ozone_column};
use science::radiation::upper::UpperProfile;
use science::surface::{
    Liquid, N2_ICE_EMISSIVITY, PHASE_BAND, Sea, methane_freezes, surface_vapour,
};
use science::units::{
    Bar, Day, Degree, EarthFlux, EarthMass, EarthRadius, Fraction, Kelvin, Kilogram, Metre, Pascal,
};
use science::volatiles::{NITROGEN_TRIPLE_TEMPERATURE, co2_saturation_pressure};
use science::water::{CRITICAL_POINT_TEMPERATURE, melting_temperature};
use timeline::{
    ClimateState, Code, Designation, Gas, LiquidKind, Material, NodeValue, PlanetClass, Provenance,
    Seed, SystemNumber, Trace,
};

/// Source: the Sun's nominal effective temperature, 5772 K (IAU 2015
/// Resolution B3).
const SUN: Kelvin = Kelvin(5772.0);

/// Definition: the cooler stars of the outer-edge test, 4500 K and
/// 3300 K (legacy `the_outer_edge_follows_the_star`), inside the fit of
/// Kopparapu et al. 2014 (2600 to 7200 K).
const COOL_STARS: [Kelvin; 2] = [Kelvin(4500.0), Kelvin(3300.0)];

/// Definition: the bounds of the outer-edge search, 1 and 3 AU (legacy
/// `outer_edge_au`): an Earth wet at the first and frozen at the second.
const EDGE_BRACKET_AU: (f64, f64) = (1.0, 3.0);

/// Definition: the share of its runaway orbit at which the outer-edge
/// search starts for a star whose limit lies past 1 AU, 1.001 (the least
/// step of `science::balance`'s bracket, `LEAST_STEP`).
const PAST_RUNAWAY: f64 = 1.001;

/// Definition: the bisection steps of the outer-edge search, 12 (legacy
/// `outer_edge_au`): `2 / 2¹²` = 0.0005 AU.
const EDGE_STEPS: usize = 12;

/// Definition: the largest move of the Sun's outer edge, AU, that
/// #593's lever 2 and a finer maximum greenhouse may make, 0.001: two
/// steps of [`EDGE_STEPS`] (study 25, "Solver constants" and #593's
/// acceptance condition).
const EDGE_MOVE_AU: f64 = 0.001;

/// Definition: a snowball draw over any chance, 1: the temperate branch
/// wherever there is one.
const WARM_DRAW: f64 = 1.0;

/// Definition: a snowball draw under any chance, 0: the frozen branch
/// wherever there is one.
const COLD_DRAW: f64 = 0.0;

/// Definition: the finer steps of the maximum greenhouse's search, 30
/// (study 25, "Solver constants": at 30 the outer edge moves under
/// 0.001 AU).
const FINER_GREENHOUSE_STEPS: usize = 30;

/// Definition: the finer ratio of the wet balance's scan, 1.01 (study 25,
/// "Solver constants": the same first balance as at [`SCAN_RATIO`]).
const FINER_SCAN_RATIO: f64 = 1.01;

/// Definition: the flux, against the runaway limit `S_rg`, at which the
/// scan ratio is compared, 0.9, 0.95 and 0.99 (study 25, "Solver
/// constants").
const SCAN_FRACTIONS: [f64; 3] = [0.9, 0.95, 0.99];

/// Definition: the finer plateau surfaces, every 10 K from 500 to 700 K
/// (study 25, "Solver constants").
const FINER_PLATEAU: (f64, f64, f64) = (500.0, 700.0, 10.0);

/// Definition: the most the moist plateau may move on finer surfaces,
/// 0.5 W/m² (study 25, "Solver constants").
const PLATEAU_MOVE: f64 = 0.5;

/// Definition: the finer collapse tolerance, 1e-5 (study 25, "Solver
/// constants").
const FINER_COLLAPSE: f64 = 1e-5;

/// Definition: the most the temperature may move at the finer collapse
/// tolerance, 0.01 K (study 25, "Solver constants").
const COLLAPSE_MOVE_K: f64 = 0.01;

/// Definition: the finer thaw bisection, 16 steps (study 25, "Solver
/// constants").
const FINER_THAW_STEPS: usize = 16;

/// Definition: the most Earth's thaw CO₂ may move, as a share of
/// itself, at the finer thaw bisection, 0.1 % (study 25, "Solver
/// constants").
const THAW_MOVE: f64 = 1e-3;

/// Definition: the lighter damping of the albedo's fixed point, 0.25
/// (study 25, "Solver constants").
const LIGHTER_DAMPING: f64 = 0.25;

/// Definition: the least light of the sweeps' three-kelvin span: a sweep
/// must start 3 K under its phase point and end 3 K over it (legacy
/// `settles_across`).
const SPAN_K: f64 = 3.0;

/// Definition: the climates a sweep takes, 200 (legacy
/// `the_fixed_point_converges_across_*`).
const SWEEP_COUNT: usize = 200;

/// Definition: the thin nitrogen air of the methane sweep, 0.1 bar
/// (legacy `thin_titan`): a gas down to nitrogen's triple point, so that
/// the sweep crosses the methane sea's freezing point alone.
const THIN_N2: Bar = Bar(0.1);

/// Definition: the nitrogen air of the nitrogen sweep, 0.5 bar (legacy
/// `nitrogen_world`), a Triton-like body: Titan without its methane.
const NITROGEN_WORLD_N2: Bar = Bar(0.5);

/// Definition: the light, against Titan's, over which the thin Titan's
/// surface spans the methane sea's freezing point ± 3 K. Legacy's
/// 0.7 to 1.3 reached 77.8 K on the rewrite's column, 1 K short of
/// 78.7 K; 1.5 reaches 79.7 K (measured, as legacy widened its nitrogen
/// sweep when its column changed, issue #523; 78.87 K on `main` before
/// N₂ condensed in the column and since, #741, which moved its cold end
/// from 61.77 to 61.49 K).
const METHANE_SWEEP: (f64, f64) = (0.7, 1.5);

/// Definition: the light, against Titan's, over which the nitrogen
/// world's surface spans nitrogen's triple point ± 3 K. Legacy's 0.7 to
/// 1.25 starts at 64.7 K on the rewrite's column, over the 60.1 K the
/// sweep must start under; 0.55 to 0.85 spans 57.9 to 67.5 K (measured
/// then; 58.58 to 74.13 K on `main` before N₂ condensed in the column,
/// 58.09 to 70.44 K since, #741).
const NITROGEN_SWEEP: (f64, f64) = (0.55, 0.85);

/// Definition: the most the nitrogen sweep's temperature may step
/// between two neighbours away from its triple point, 1 K (legacy's
/// number, `PHASE_BAND`'s width; the jump across the point is held by
/// [`PHASE_RATIO_TOLERANCE`] instead).
const NITROGEN_JUMP_K: f64 = 1.0;

/// Definition: the relative agreement, 1 %, of the ratio of the light two
/// adjacent climates absorb with the ratio of what they send to space,
/// `ε OLR(T)` of their own column, across the nitrogen triple point: each
/// is a fixed point of that balance, so the two ratios differ by the
/// balance's residuals only, far under 1 %. Measured: absorbed ×1.5520
/// against `ε OLR` ×1.5518, 0.01 % apart (×1.5614 both since N₂ condenses
/// in the column, #741; before the N₂ pairs of #703,
/// when the thin air was transparent, against `ε T⁴`: ×1.5556 against
/// ×1.5580).
const PHASE_RATIO_TOLERANCE: f64 = 0.01;

/// Definition: the climates that must fall in the methane sea's melting
/// band, 20 (legacy).
const BAND_CLIMATES: usize = 20;

/// Definition: the steps of the runaway edge sweep, as flux over `S_rg`:
/// 0.98, 0.99 and 1.0 on the temperate branch (wet), 1.001, 1.01 and
/// 1.02 on the steam branch (legacy
/// `the_runaway_edge_steps_only_by_the_branches_albedos`, issue #523).
const EDGE_SWEEP: ([f64; 3], [f64; 3]) = ([0.98, 0.99, 1.0], [1.001, 1.01, 1.02]);

/// Definition: the most the temperature, taken with the flux's own `S^¼`
/// out, may move between neighbours of a branch, and the most the step
/// at the limit may differ from the albedos' alone, 0.5 K (legacy).
const BRANCH_STEP_K: f64 = 0.5;

/// Definition: the least a runaway's albedo falls under the wet
/// branch's, 0.03 (legacy): the step is real.
const BRANCH_ALBEDO_STEP: f64 = 0.03;

/// Definition: the census case of #443 (legacy `census_182_d`): its
/// equilibrium temperature, K, at the settled albedo.
const CENSUS_EQUILIBRIUM: (f64, f64) = (110.0, 120.0);

/// Definition: the census case's nitrogen over its seas, bar of partial
/// pressure (legacy `census_182_d`, whose climate read its air as
/// partial pressures).
const CENSUS_N2: (f64, f64) = (4.0, 5.0);

/// Definition: the census case's methane over its seas, bar of partial
/// pressure (legacy `census_182_d`, as [`CENSUS_N2`]).
const CENSUS_CH4: (f64, f64) = (0.5, 5.0);

/// Definition: the census case's surface, under 150 K (legacy).
const CENSUS_SURFACE_K: f64 = 150.0;

/// Definition: the orbit of the thermostat's CO₂ test, 1.3 AU (legacy
/// `the_thermostat_never_exceeds_the_outgassed_co2`): inside the outer
/// edge.
const THERMOSTAT_ORBIT: f64 = 1.3;

/// Definition: the orbit past the outer edge, 2 AU (legacy).
const PAST_EDGE_ORBIT: f64 = 2.0;

/// Definition: the orbit of the scarce-CO₂ test, 1.6 AU (legacy).
const SCARCE_ORBIT: f64 = 1.6;

/// Definition: the share of its CO₂ the scarce Earth keeps, 1e-4
/// (legacy).
const SCARCE_SHARE: f64 = 1e-4;

/// Definition: the room the CO₂ of a frozen air has over what its ground
/// keeps, 0.1 % (legacy `1.001`).
const KEPT_ROOM: f64 = 1.001;

/// Source: Archean nitrogen, 2 to 3 bar (Goldblatt et al. 2009,
/// doi:10.1038/ngeo692; Charnay et al. 2013, doi:10.1016/j.epsl.2013.
/// 03.047), and the two water inventories of legacy's test, Earth's and
/// 1 % of the mass.
const ARCHEAN_N2: [f64; 2] = [2.0, 3.0];

/// Definition: the second water inventory of the nitrogen test, 1 % of
/// the mass (legacy).
const WET_WATER_FRACTION: f64 = 0.01;

/// Definition: a test tolerance, legacy's window on a thermostat-held
/// Earth under 2 to 3 bar of nitrogen, 282 to 294 K: the thermostat's
/// 288 K ± 6 K (legacy
/// `an_earth_with_two_or_three_bar_of_nitrogen_stays_temperate`). Not a
/// measured range.
const ARCHEAN_WINDOW: (f64, f64) = (282.0, 294.0);

/// Source: the Sun at 2.5 Ga gave 0.82 of today's light (Gough 1981,
/// doi:10.1007/BF00151270).
const FAINT_SUN: f64 = 0.82;

/// Source: the CO₂ of the late Archean test, 10 mbar (Charnay et al.
/// 2013, §5.2).
const ARCHEAN_CO2: f64 = 0.010;

/// Source: the late Archean air, 1 and 2 bar of nitrogen less the 10 mbar
/// of CO₂ (Charnay et al. 2013, §5.2: "from 1 to 2 bar of N₂").
const ARCHEAN_AIRS: [f64; 2] = [0.99, 1.99];

/// Definition: the bounds of the column's temperature search, 200 and
/// 400 K, and its 40 bisection steps (legacy).
const ARCHEAN_SEARCH: (f64, f64, usize) = (200.0, 400.0, 40);

/// Source: the warming from doubling the nitrogen in a 1-D column with
/// its clouds held fixed, 3 to 6 K: the 1-D range of 4 to 5 K (the
/// 4.4 K of the clear-sky 1-D model of Goldblatt et al. 2009,
/// doi:10.1038/ngeo692, as Charnay et al. 2013, §5.2, and
/// `docs/science/planet-atmospheres.md`, "Thick nitrogen", quote it)
/// widened by legacy's 1 K on either side. The +7 K of Charnay et al.
/// 2013's GCM, whose clouds follow the surface, lies outside it on
/// purpose: the test holds the cloud cover fixed.
const ARCHEAN_WARMING: (f64, f64) = (3.0, 6.0);

/// Definition: the orbits of the temperate Earth, as a share of its
/// outer edge, which stand in for legacy's 1.4, 1.5, 1.6, 1.8 and 2.5 AU
/// against the 1.535 AU edge (#523): 0.9, 0.98 inside, 1.02, 1.2 and 1.6
/// outside.
const EDGE_SHARES: [f64; 5] = [0.9, 0.98, 1.02, 1.2, 1.6];

/// Definition: the freezing of the temperate Earth, 273 K (legacy): the
/// least temperature of a wet orbit and the most of a frozen one.
const FREEZING_K: f64 = 273.0;

/// Definition: the room a colder orbit has over a nearer one, 0.05 K
/// (legacy: a numerical tolerance of the monotonic fall).
const FALL_ROOM_K: f64 = 0.05;

/// Definition: the CO₂ of the air before the climate in the build-up
/// test, a tenth of a bar (legacy `co2_builds_up_past_the_outgassed_
/// snapshot`).
const SNAPSHOT_CO2: Bar = Bar(0.1);

/// Definition: a carbon inventory under the thermostat's need, half a
/// bar (legacy).
const SMALL_INVENTORY: Bar = Bar(0.5);

/// Definition: where the build-up test's snowball stands, as a share of
/// the way between the orbits that bound it: 1.2 AU in legacy; here the
/// snowball's orbit is one with a thaw, found by the scan of
/// [`edge_scan`].
const HALF: f64 = 0.5;

/// Definition: the orbits of the dry acid air, from 0.8 AU in 61 steps
/// of 0.02 AU (legacy `a_dry_acid_air_settles_through_the_deck_onset`).
const ACID_ORBITS: (f64, f64, usize) = (0.8, 0.02, 60);

/// Definition: the dry acid air: 3 bar of nitrogen, 0.05 bar of CO₂ and
/// 0.02 bar of SO₂ (legacy), partial pressures as legacy's climate read
/// them; the climate takes their weights ([`PartialPressures::weights`]).
const ACID_AIR: PartialPressures = PartialPressures {
    n2: 3.0,
    co2: 0.05,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.02,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the band the deck's onset falls in, 263 to 330 K, and the
/// least orbits near it, 3 (legacy).
const ACID_BAND: (f64, f64, usize) = (263.0, 330.0, 3);

/// Definition: the largest gap between the equilibrium of the derived
/// albedo and of the settled one, 0.1 K (legacy).
const ACID_GAP_K: f64 = 0.1;

/// Definition: the runaway test's water, 1 % of Earth's mass (legacy
/// `a_planet_just_past_the_runaway_limit_runs_away_hot`).
const RUNAWAY_WATER: f64 = 0.01;

/// Definition: the XUV fluence of the runaway test, 0 J/m²: no escape,
/// as legacy's test keeps the water of its inventory in the air (the
/// chain's escape strips this body of all its water).
const NO_ESCAPE: f64 = 0.0;

/// Definition: the flux of the runaway test, 1.01 times its star's
/// runaway limit (legacy).
const RUNAWAY_OVER: f64 = 1.01;

/// Definition: the margin a runaway keeps over water's critical
/// temperature, 100 K (legacy).
const RUNAWAY_MARGIN_K: f64 = 100.0;

/// Definition: the relative agreement of the snowball's CO₂ with what
/// the thermostat reaches, 1 % (legacy).
const REACHED_AGREEMENT: f64 = 0.01;

/// Definition: the snowballs that test must see, 2 (legacy).
const SNOWBALLS_SEEN: usize = 2;

/// Definition: the room the CO₂ of a body frozen for good has over its
/// cap, 1.0001 (legacy).
const CAP_ROOM: f64 = 1.0001;

/// Definition: the margin an inside orbit keeps from its edge, AU, 0.02:
/// forty bisection steps of [`EDGE_STEPS`].
const EDGE_MARGIN_AU: f64 = 0.02;

/// Definition: the shares of the edge at which the snowball tests look
/// for the thaw, 0.65 to 0.977 (legacy's 1.0, 1.2, 1.4 and 1.5 AU over
/// its 1.535 AU edge); 1.0 AU stays its own.
const SNOWBALL_SHARES: [f64; 3] = [0.78, 0.91, 0.977];

/// The climate inputs of `body` rebuilt from its trial at `au` round a
/// star of `teff` (as legacy `reference.rs::derive_at`), not locked, at
/// Earth's obliquity.
fn inputs_at(body: &ReferenceBody, au: f64, teff: Kelvin) -> ClimateInputs {
    inputs_from(body, au, teff, None)
}

/// [`inputs_at`] with the XUV fluence of its star replaced by `fluence`,
/// J/m², when given (`with_fluence`).
fn inputs_from(body: &ReferenceBody, au: f64, teff: Kelvin, fluence: Option<f64>) -> ClimateInputs {
    let body = ReferenceBody { orbit: au, ..*body };
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, &body);
    let mut t = with_star(&mut trace, &t, teff);
    if let Some(fluence) = fluence {
        t = with_fluence(&mut trace, &t, fluence);
    }
    let bare = bare_with(&t, &d, &mut trace).unwrap();
    let spin = rotation(&mut trace, EARTH_OBLIQUITY, false);
    ClimateInputs::of(&bare, &spin, Bar(0.0))
        .unwrap()
        .expect("the body has a surface")
}

/// Earth's inputs at `au` round the Sun.
fn earth_at(au: f64) -> ClimateInputs {
    inputs_at(&EARTH, au, SUN)
}

/// `inputs` of a body lit by one star, its flux replaced by `flux` and
/// its equilibrium temperature scaled as `flux^¼` (a `Definition:`, the
/// trial's own scaling).
fn lit(inputs: &ClimateInputs, flux: f64) -> ClimateInputs {
    assert_eq!(inputs.sources.len(), 1);
    let mut lit = inputs.clone();
    let source = &mut lit.sources[0];
    let ratio = flux / source.flux.0;
    source.flux = EarthFlux(flux);
    source.equilibrium = Kelvin(source.equilibrium.0 * ratio.powf(0.25));
    lit
}

/// Whether the body `build` places at `au` round a star of `teff` keeps
/// liquid water on its temperate branch.
fn wet_at(
    build: &impl Fn(f64, Kelvin) -> ClimateInputs,
    teff: Kelvin,
    au: f64,
    numerics: &Numerics,
) -> bool {
    let solved = solve_with(&build(au, teff), WARM_DRAW, numerics).unwrap();
    solved.settle.liquid == Some(Liquid::Water)
}

/// The outer edge of Earth's habitable zone round a star of `teff`, AU:
/// the largest orbit at which it keeps liquid water, bisected in
/// [`EDGE_STEPS`] steps (legacy `outer_edge_au`).
fn outer_edge_au(teff: Kelvin, numerics: &Numerics) -> f64 {
    outer_edge_of(|au, teff| inputs_at(&EARTH, au, teff), teff, numerics)
}

/// The outer edge of the body `build` places at an orbit round a star of
/// `teff`, AU, as [`outer_edge_au`] finds Earth's.
fn outer_edge_of(
    build: impl Fn(f64, Kelvin) -> ClimateInputs,
    teff: Kelvin,
    numerics: &Numerics,
) -> f64 {
    // A star cooler than the Sun has its runaway limit under one Earth
    // flux (Kopparapu et al. 2014): Earth rebuilt at 1 AU round it is a
    // runaway with no water, so the search starts just past the orbit of
    // that limit, where the water is kept.
    let runaway_orbit = runaway_flux(teff).0.powf(-0.5) * PAST_RUNAWAY;
    let (mut wet, mut dry) = (EDGE_BRACKET_AU.0.max(runaway_orbit), EDGE_BRACKET_AU.1);
    assert!(
        wet_at(&build, teff, wet, numerics),
        "{teff:?}: frozen at {wet} AU"
    );
    assert!(
        !wet_at(&build, teff, dry, numerics),
        "{teff:?}: wet at {dry} AU"
    );
    for _ in 0..EDGE_STEPS {
        let mid = 0.5 * (wet + dry);
        if wet_at(&build, teff, mid, numerics) {
            wet = mid;
        } else {
            dry = mid;
        }
    }
    wet
}

/// The orbit-mean flux of an orbit, in units of Earth's.
fn flux_at(au: f64) -> f64 {
    1.0 / (au * au)
}

#[test]
#[ignore = "heavy: three bisections of the outer edge, 14 bistable-Earth climates each"]
fn the_outer_edge_against_kopparapu_2014() {
    // #595: the model's outer edge round the Sun, 4500 K and 3300 K
    // against the maximum greenhouse of Kopparapu et al. 2014 (their
    // Table 1 fit, `science::habitable::maximum_greenhouse_flux`). No
    // bound is frozen on the gap: it goes to the PR and #595.
    let mut last = (f64::INFINITY, f64::INFINITY);
    for teff in [SUN, COOL_STARS[0], COOL_STARS[1]] {
        let edge = outer_edge_au(teff, &Numerics::DEFAULT);
        let flux = flux_at(edge);
        let fit = maximum_greenhouse_flux(teff).0;
        println!(
            "{teff:?}: edge {edge:.4} AU, S {flux:.4} against {fit:.4} (S/S_fit - 1 = {:+.4})",
            flux / fit - 1.0
        );
        assert!(
            edge > EDGE_BRACKET_AU.0 && edge < EDGE_BRACKET_AU.1,
            "{edge}"
        );
        assert!(flux < last.0, "{teff:?}: {flux} after {}", last.0);
        assert!(fit < last.1, "{teff:?}: the fit {fit} after {}", last.1);
        last = (flux, fit);
    }
}

/// The outer edge of `inputs`, a body at 1 AU moved out ([`moved`]), AU:
/// the largest orbit at which it keeps liquid water on its temperate
/// branch ([`outer_edge_of`] round the Sun, whose runaway limit lies
/// inside [`EDGE_BRACKET_AU`]).
fn moved_edge_au(inputs: &ClimateInputs, numerics: &Numerics) -> f64 {
    outer_edge_of(|au, _| moved(inputs, au), SUN, numerics)
}

#[test]
#[ignore = "heavy: two bisections of a methane Earth's outer edge, and its climate at Titan's orbit twice"]
fn one_greenhouse_search_on_a_condensing_air() {
    // #593 lever 2: the maximum greenhouse searched once on the inventory
    // air, against legacy's search again on each condensed air the
    // thermostat is given (`greenhouse_once: false`), on Earth under
    // Titan's methane, a wet body with plates. A regulated surface sits
    // at `THERMOSTAT_K`, above the critical points of methane and
    // nitrogen, so the air it keeps condenses nothing: a condensed air
    // reaches the thermostat only on the way (the condensation's steps)
    // and where it fails, frozen far out. There the two searches differ;
    // the climate's gap is reported, and the edge held to #593's
    // acceptance condition.
    let like = ClimateInputs {
        air: Weights {
            ch4: titan().air.ch4,
            ..earth().air
        },
        ..earth()
    };
    let each = Numerics {
        greenhouse_once: false,
        ..Numerics::DEFAULT
    };
    let far = moved(&like, TITAN.orbit);
    let (kept, again) = (
        solve_with(&far, WARM_DRAW, &Numerics::DEFAULT).unwrap(),
        solve_with(&far, WARM_DRAW, &each).unwrap(),
    );
    let condensed = kept.settle.air;
    let on_inventory = ClimateBody::new(&far, Numerics::DEFAULT).greenhouse_co2(&condensed);
    let on_condensed = ClimateBody::new(&far, each).greenhouse_co2(&condensed);
    println!(
        "at {} AU: {:.6} K once, {:.6} K at each call (gap {:+.3e} K), CO2 {:.4e} and {:.4e} \
         bar, {:?} and {:?}; methane frost {:.4} bar; the maximum greenhouse {:.4} bar on the \
         inventory, {:.4} bar on the condensed air",
        TITAN.orbit,
        kept.settle.temperature.0,
        again.settle.temperature.0,
        kept.settle.temperature.0 - again.settle.temperature.0,
        kept.settle.air.co2,
        again.settle.air.co2,
        kept.state,
        again.state,
        kept.settle.condensate.ch4,
        on_inventory.0,
        on_condensed.0
    );
    assert!(kept.settle.converged && again.settle.converged);
    assert!(kept.settle.condensate.ch4 > 0.0, "{kept:?}");
    assert!(
        on_inventory != on_condensed,
        "the search at each call reads the inventory air: {on_inventory:?}"
    );
    let (edge, legacy) = (
        moved_edge_au(&like, &Numerics::DEFAULT),
        moved_edge_au(&like, &each),
    );
    println!(
        "outer edge {edge:.4} AU once, {legacy:.4} AU at each call (gap {:+.4} AU)",
        edge - legacy
    );
    assert!(
        (edge - legacy).abs() <= EDGE_MOVE_AU,
        "{edge} against {legacy}"
    );
}

/// The first balance of `inputs` under [`TEST_ALBEDO`] at 288 K's
/// emissivity, with `numerics`, in kelvin.
fn first_balance(inputs: &ClimateInputs, numerics: Numerics) -> Option<f64> {
    let air = modern_air(inputs);
    let mut body = ClimateBody::new(inputs, numerics);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let e = body.emissivity_at(EARTH_SURFACE, &air);
    wet_balance(&mut body, light, &air, e).map(|(_, t)| t.0)
}

#[test]
#[ignore = "heavy: wet balances at four orbits, twice"]
fn scan_ratio_is_converged() {
    let limit = runaway_flux(SUN).0;
    let mut bodies = vec![earth()];
    bodies.extend(SCAN_FRACTIONS.map(|f| lit(&earth(), f * limit)));
    let finer = Numerics {
        scan_ratio: FINER_SCAN_RATIO,
        ..Numerics::DEFAULT
    };
    for inputs in &bodies {
        let (a, b) = (
            first_balance(inputs, Numerics::DEFAULT),
            first_balance(inputs, finer),
        );
        match (a, b) {
            (None, None) => {}
            (Some(a), Some(b)) => assert!(
                (a - b).abs() < TOLERANCE.0,
                "flux {:?}: {a} against {b}",
                inputs.sources[0].flux
            ),
            _ => panic!("flux {:?}: {a:?} against {b:?}", inputs.sources[0].flux),
        }
    }
}

#[test]
#[ignore = "heavy: the moist plateau's column on twenty-one surfaces"]
fn plateau_surfaces_are_converged() {
    let (low, high, step) = FINER_PLATEAU;
    let surfaces: Vec<Kelvin> = (0..=((high - low) / step).round() as usize)
        .map(|i| Kelvin(low + step * i as f64))
        .collect();
    assert!(surfaces.len() > PLATEAU_SURFACES.len());
    let finer = moist_plateau(
        &EARTH_DRY_AIR,
        EARTH_PLATEAU_OZONE,
        Bar(f64::INFINITY),
        STANDARD_GRAVITY,
        Profile::PLATEAU,
        &surfaces,
        SIMPSON_NAKAJIMA_W_M2,
        &mut ColumnCache::default(),
    );
    let plateau = EARTH_MOIST_PLATEAU;
    println!("plateau {plateau:?}, on finer surfaces {finer:?}");
    assert!(
        (finer.0 - plateau.0).abs() < PLATEAU_MOVE,
        "{finer:?} {plateau:?}"
    );
}

#[test]
#[ignore = "heavy: two collapses of an Earth at 1.6 AU"]
fn collapse_tolerance_is_converged() {
    // The tolerance of the collapse (`COLLAPSE_TOLERANCE`): a finer one
    // moves the temperature under `COLLAPSE_MOVE_K`. The iteration cap
    // of the same collapse is held in tier 1
    // (`wet_tests::collapse_iterations_is_converged`).
    let inputs = moved(&earth(), COLLAPSE_ORBIT);
    let collapse = |tolerance: f64| {
        let mut body = ClimateBody::new(
            &inputs,
            Numerics {
                collapse_tolerance: tolerance,
                ..Numerics::DEFAULT
            },
        );
        let air = Weights {
            co2: inputs.carbon.0,
            ..inputs.air
        };
        let (_, (albedo, e)) = frozen_start(&mut body, inputs.carbon).unwrap();
        let light = body.starlight(albedo);
        collapsed_climate(&mut body, light, &air, e)
    };
    let (a, b) = (collapse(COLLAPSE_TOLERANCE), collapse(FINER_COLLAPSE));
    println!("collapse: {:?} against {:?}", a.temperature, b.temperature);
    assert!(
        (a.temperature.0 - b.temperature.0).abs() < COLLAPSE_MOVE_K,
        "{a:?} {b:?}"
    );
}

#[test]
#[ignore = "heavy: two bistable-Earth solves, at 13 and 16 thaw steps"]
fn thaw_steps_is_converged() {
    let inputs = earth();
    let thaw = |steps: usize| {
        solve_with(
            &inputs,
            WARM_DRAW,
            &Numerics {
                thaw_steps: steps,
                ..Numerics::DEFAULT
            },
        )
        .unwrap()
        .bistable
        .and_then(|b| b.thaw)
        .expect("Earth's CO₂ thaws it")
        .0
    };
    let (a, b) = (thaw(THAW_STEPS), thaw(FINER_THAW_STEPS));
    println!(
        "thaw CO2 {a:.7} bar at {THAW_STEPS} steps, {b:.7} at {FINER_THAW_STEPS} \
         ({:+.4} %)",
        100.0 * (a / b - 1.0)
    );
    assert!((a / b - 1.0).abs() < THAW_MOVE, "{a} against {b}");
}

#[test]
#[ignore = "heavy: the reference climates settled twice"]
fn albedo_damping_is_converged() {
    let lighter = Numerics {
        albedo_damping: LIGHTER_DAMPING,
        ..Numerics::DEFAULT
    };
    let bodies = [
        ("Earth", earth()),
        ("Mars", super::settle_tests::imposed_mars()),
        ("a Triton-like body", triton_like()),
        ("Titan", titan()),
    ];
    for (name, inputs) in &bodies {
        let (a, b) = (settled(inputs, Numerics::DEFAULT), settled(inputs, lighter));
        println!(
            "{name}: {:.3} K against {:.3} K",
            a.temperature.0, b.temperature.0
        );
        assert!(a.converged && b.converged, "{name}: {a:?} {b:?}");
        assert!(
            (a.temperature.0 - b.temperature.0).abs() <= ALBEDO_TOLERANCE_K.0,
            "{name}: {a:?} {b:?}"
        );
    }
}

#[test]
#[ignore = "heavy: two bisections of the Sun's outer edge"]
fn greenhouse_steps_is_converged() {
    let base = outer_edge_au(SUN, &Numerics::DEFAULT);
    let finer = outer_edge_au(
        SUN,
        &Numerics {
            greenhouse_steps: FINER_GREENHOUSE_STEPS,
            ..Numerics::DEFAULT
        },
    );
    println!("edge {base:.4} AU, {finer:.4} AU at {FINER_GREENHOUSE_STEPS} steps");
    assert!(
        (base - finer).abs() <= EDGE_MOVE_AU,
        "{base} against {finer}"
    );
}

/// Titan's body under `air`, its light scaled by each of `count` factors
/// from `low` to `high`: the flux and the settled climate.
fn sweep_of(inputs: &ClimateInputs, air: Weights, (low, high): (f64, f64)) -> Vec<(f64, Settle)> {
    let base = ClimateInputs {
        air,
        ..inputs.clone()
    };
    let flux = base.sources[0].flux.0;
    (0..SWEEP_COUNT)
        .map(|i| {
            let f = low + (high - low) * i as f64 / (SWEEP_COUNT - 1) as f64;
            let at = lit(&base, flux * f);
            (flux * f, settled(&at, Numerics::DEFAULT))
        })
        .collect()
}

/// A climate of a sweep: its flux and its settle.
type Point<'a> = (f64, &'a Settle);

/// Review Focus 5: across `threshold_k`, every climate of `sweep` settled
/// and its temperature rises with the flux, with no jump over
/// `most_jump_k` between neighbours (legacy `settles_across`), except a
/// jump `explained` says the phases alone account for. Returns how many
/// jumps it let through.
fn settles_across(
    sweep: &[(f64, Settle)],
    threshold_k: f64,
    most_jump_k: f64,
    explained: &dyn Fn(Point<'_>, Point<'_>) -> bool,
) -> usize {
    let (first, last) = (&sweep[0].1, &sweep[sweep.len() - 1].1);
    println!(
        "the sweep spans {:.2} to {:.2} K",
        first.temperature.0, last.temperature.0
    );
    assert!(
        first.temperature.0 <= threshold_k - SPAN_K && last.temperature.0 >= threshold_k + SPAN_K,
        "the sweep spans {:.2} to {:.2} K, not {threshold_k:.2} ± {SPAN_K} K",
        first.temperature.0,
        last.temperature.0
    );
    for (flux, c) in sweep {
        assert!(c.converged, "{flux:.6}: {c:?}");
    }
    let mut jumps = 0;
    for pair in sweep.windows(2) {
        let ((f0, a), (f1, b)) = (&pair[0], &pair[1]);
        let step = b.temperature.0 - a.temperature.0;
        if step >= most_jump_k && explained((*f0, a), (*f1, b)) {
            jumps += 1;
            continue;
        }
        assert!(
            step > -ALBEDO_TOLERANCE_K.0 && step < most_jump_k,
            "{f0:.6} -> {f1:.6}: {:.3} -> {:.3} K ({a:?} {b:?})",
            a.temperature.0,
            b.temperature.0
        );
    }
    jumps
}

#[test]
#[ignore = "heavy: 200 climates of a methane world across its sea's freezing point"]
fn the_fixed_point_converges_across_the_methane_freezing_point() {
    let reference = titan();
    let air = Weights {
        n2: THIN_N2.0,
        ..reference.air
    };
    let freezes = methane_freezes(THIN_N2).0;
    let sweep = sweep_of(&reference, air, METHANE_SWEEP);
    settles_across(&sweep, freezes, f64::INFINITY, &|_, _| false);
    let melting = sweep
        .iter()
        .filter(|(_, c)| (freezes - PHASE_BAND.0..freezes).contains(&c.temperature.0))
        .count();
    println!("{melting} climates in the melting band under {freezes:.2} K");
    assert!(melting >= BAND_CLIMATES, "{melting} climates in the band");
}

#[test]
#[ignore = "heavy: 200 climates of a nitrogen world across its triple point"]
fn the_fixed_point_converges_until_the_nitrogen_frost_melts() {
    // Every climate of the sweep converges, and away from the triple point
    // adjacent climates stay within NITROGEN_JUMP_K. Across it there is one
    // jump, from the frost to the liquid, and it is a bistability, as the
    // runaway edge's step is (#523): nitrogen frost (Bond albedo 0.752,
    // emissivity 0.80) and liquid nitrogen over the darker ground (albedo
    // 0.614, emissivity 1.00) are both stable fixed points over a range of
    // light (Charnay et al. 2014; study 38, `docs/science/nitrogen-phases.md`),
    // and the branch the fixed point reaches depends on its warm start.
    // The melting frost between them, inside `PHASE_BAND`, is the S curve's
    // unstable branch, not a fixed point the solver may store: the
    // bracket's Illinois steps stopped on it (59.31 -> 62.78 -> 64.50 K,
    // two jumps, on #703's branch at e59e6a92), and since 49fca727
    // `settle` keeps only a root that attracts. Measured since: one jump,
    // 59.361 K (frost) at flux 0.006252 against 64.503 K (liquid) at
    // 0.006269 (albedo 0.7524 to 0.6158, emissivity 0.8001 to 1.0000,
    // absorbed x1.5520 against ε OLR x1.5518); since N₂ condenses in the
    // column (#741), 59.470 K at 0.006565 against 63.526 K at 0.006581
    // (albedo 0.7525 to 0.6137, absorbed and ε OLR both x1.5614). So a
    // jump the sweep lets through must leave the frost, and the absorbed
    // flux must rise as what the body sends to space does, within
    // PHASE_RATIO_TOLERANCE.
    //
    // What it sends to space was ε σ T⁴ while the thin air was
    // transparent, the premise of a grey column. Since the N₂ pairs of
    // #703 the air absorbs at the roto-translational peak where a 60 K
    // surface emits most: the column sends out 2 % (frost) to 7 %
    // (liquid) less than σ T⁴ (0.9817 and 0.9278 of it at 59.25 and
    // 64.4 K since N₂ condenses in it, #741; 0.9432 and 0.8417 on the dry
    // adiabat before, study 38), so the check compares with the column's
    // own ε OLR(T) at each climate's flux, the balance each fixed point
    // solves, which tests the same physics without the grey premise (ε T⁴
    // is still printed).
    let reference = titan();
    let air = Weights {
        n2: NITROGEN_WORLD_N2.0,
        ch4: 0.0,
        ..reference.air
    };
    let base = ClimateInputs {
        air,
        ..reference.clone()
    };
    let sweep = sweep_of(&reference, air, NITROGEN_SWEEP);
    // What a climate of the sweep absorbs at its own flux, and what it
    // sends to space, ε OLR(T) of its column as the balance takes it.
    let cache = std::cell::RefCell::new(ColumnCache::default());
    let balance_of = |flux: f64, c: &Settle| {
        let at = lit(&base, flux);
        let mut body = ClimateBody::new(&at, Numerics::DEFAULT);
        let light = body.starlight(c.bond_albedo);
        let gases = c.air.partial_pressures();
        let took = absorbed(light, &gases, at.heat_flux).0;
        let sent = c.emissivity.get()
            * outgoing_longwave(
                &gases,
                at.longwave_ozone(),
                c.temperature,
                skin(light),
                at.gravity,
                Profile::CLIMATE,
                None,
                &mut cache.borrow_mut(),
            )
            .0;
        (took, sent)
    };
    let explained = |(f0, a): Point<'_>, (f1, b): Point<'_>| {
        // The frost branch: no liquid, and the surface radiates nearer N₂
        // ice's emissivity than the liquid's 1 (the melting frost's climbs
        // from one to the other across the melting band).
        let frost =
            |c: &Settle| c.liquid.is_none() && c.emissivity.get() < 0.5 * (N2_ICE_EMISSIVITY + 1.0);
        let phase = frost(a) != frost(b);
        let ((took_a, sent_a), (took_b, sent_b)) = (balance_of(f0, a), balance_of(f1, b));
        let (light, emitted) = (took_b / took_a, sent_b / sent_a);
        let grey = (b.emissivity.get() * b.temperature.0.powi(4))
            / (a.emissivity.get() * a.temperature.0.powi(4));
        println!(
            "jump {f0:.6} -> {f1:.6}: {:.3} -> {:.3} K, albedo {:.4} -> {:.4}, emissivity \
             {:.4} -> {:.4}, absorbed x{light:.4}, e OLR x{emitted:.4}, e T^4 x{grey:.4}",
            a.temperature.0,
            b.temperature.0,
            a.bond_albedo.get(),
            b.bond_albedo.get(),
            a.emissivity.get(),
            b.emissivity.get()
        );
        phase && (light / emitted - 1.0).abs() <= PHASE_RATIO_TOLERANCE
    };
    let jumps = settles_across(
        &sweep,
        NITROGEN_TRIPLE_TEMPERATURE.0,
        NITROGEN_JUMP_K,
        &explained,
    );
    assert!(jumps <= 1, "{jumps} explained jumps");
}

/// Definition: the light, against Titan's, over which the nitrogen
/// world's two branches are followed, 0.5 to 0.75: it spans both folds
/// of its S curve, which study 38 measured at 0.542 and 0.645 of Titan's
/// light on the dry adiabat and estimated at 0.591 and 0.704 with N₂
/// condensing in the column (#741, where the test finds 0.590 and 0.705;
/// `docs/science/nitrogen-phases.md`).
const HYSTERESIS_SWEEP: (f64, f64) = (0.5, 0.75);

/// The climates of the nitrogen world under each flux of `fluxes` in
/// turn, each started from the albedo and emissivity the one before
/// settled on (the first from `start`): a branch followed along the
/// light.
fn follow(base: &ClimateInputs, fluxes: &[f64], start: (Fraction, Fraction)) -> Vec<(f64, Settle)> {
    let mut start = start;
    fluxes
        .iter()
        .map(|&flux| {
            let at = lit(base, flux);
            let mut body = ClimateBody::new(&at, Numerics::DEFAULT);
            let c = super::settle::settle(&mut body, start);
            start = (c.bond_albedo, c.emissivity);
            (flux, c)
        })
        .collect()
}

#[test]
#[ignore = "heavy: 400 climates of a nitrogen world, its two branches followed up and down the light"]
fn a_nitrogen_world_keeps_its_frost_and_its_liquid_over_a_range_of_light() {
    // Study 38: the frost and the liquid are both stable over a range of
    // light, and the melting frost between them is the unstable branch of
    // an S curve. Followed up the light from its frost, the body stays
    // frozen to the frost branch's fold; followed down from its liquid, it
    // stays liquid to the liquid branch's fold. Every climate converges,
    // keeps the albedo and emissivity it derives, and attracts, and the
    // two branches overlap (Charnay et al. 2014: both states stable under
    // one light). Where the folds lie is the model's, not a fact: study
    // 38 measured them at 0.0070411 and 0.0059183 Earth fluxes on its S
    // curve, and this test found 0.0070506 and 0.0059258 when it was
    // written; with N₂ condensing in the column (#741) the study estimated
    // 0.007688 and 0.006449, and the test finds 0.0076953 and 0.0064470
    // (history only, not asserted).
    let reference = titan();
    let base = ClimateInputs {
        air: Weights {
            n2: NITROGEN_WORLD_N2.0,
            ch4: 0.0,
            ..reference.air
        },
        ..reference.clone()
    };
    let titan_flux = base.sources[0].flux.0;
    let (low, high) = HYSTERESIS_SWEEP;
    let up: Vec<f64> = (0..SWEEP_COUNT)
        .map(|i| titan_flux * (low + (high - low) * i as f64 / (SWEEP_COUNT - 1) as f64))
        .collect();
    let down: Vec<f64> = up.iter().rev().copied().collect();
    let step = up[1] - up[0];
    let start_at = |flux: f64| {
        let at = lit(&base, flux);
        let mut body = ClimateBody::new(&at, Numerics::DEFAULT);
        super::settle::warm_start(&mut body).unwrap()
    };
    // Frozen: N₂ frost on the ground and no liquid. Melted: liquid N₂,
    // or (warmer still) the whole N₂ in the air.
    let frozen = |c: &Settle| c.liquid.is_none() && c.condensate.n2 > 0.0;
    // The coldest light freezes the body even from its warm start, the
    // warmest melts it: each branch starts on itself.
    let frost_branch = follow(&base, &up, start_at(up[0]));
    let liquid_branch = follow(&base, &down, start_at(down[0]));
    assert!(frozen(&frost_branch[0].1), "{:?}", frost_branch[0]);
    assert!(!frozen(&liquid_branch[0].1), "{:?}", liquid_branch[0]);
    let tolerance = Numerics::DEFAULT.albedo_tolerance.0;
    for (flux, c) in frost_branch.iter().chain(&liquid_branch) {
        assert!(c.converged && !c.cycles, "{flux}: {c:?}");
        let at = lit(&base, *flux);
        let mut body = ClimateBody::new(&at, Numerics::DEFAULT);
        let (a, e) = (c.bond_albedo.get(), c.emissivity.get());
        let (albedo_off, emissivity_off) = pair_residuals(&mut body, a, e, c.temperature, &c.air);
        assert!(
            albedo_off.abs() < tolerance && emissivity_off.abs() < tolerance,
            "{flux}: the pair is not the derived one ({albedo_off}, {emissivity_off}) {c:?}"
        );
        // It attracts: disturbed by the solver's tolerance in radiative
        // equilibrium, colder or else warmer, the fixed point comes back
        // to it (an unstable root is left on both sides; a stable one
        // within a probe of its fold is left on one).
        let x = (body.starlight(c.bond_albedo).0 / STEFAN_BOLTZMANN).powf(0.25) / e.powf(0.25);
        let back = |target: f64| {
            let moved = albedo_for(a, x, target).clamp(0.0, 1.0);
            let again = super::settle::settle(
                &mut ClimateBody::new(&at, Numerics::DEFAULT),
                (Fraction::new(moved).unwrap(), c.emissivity),
            );
            (again.temperature.0 - c.temperature.0).abs() < tolerance
        };
        assert!(
            back(x - tolerance) || back(x + tolerance),
            "{flux}: unstable {c:?}"
        );
    }
    // The last frost going up, the last liquid going down.
    let top = frost_branch
        .iter()
        .take_while(|(_, c)| frozen(c))
        .last()
        .expect("a frost")
        .0;
    let bottom = liquid_branch
        .iter()
        .take_while(|(_, c)| !frozen(c))
        .last()
        .expect("a liquid")
        .0;
    println!("frost up to {top:.7}, liquid down to {bottom:.7}, step {step:.2e}");
    assert!(bottom < top, "no overlap: {bottom} {top}");
    assert!(
        top < up[SWEEP_COUNT - 1] && bottom > up[0],
        "a fold outside the sweep"
    );
}

#[test]
#[ignore = "heavy: seven settled Earths across the runaway limit"]
fn the_runaway_edge_steps_only_by_the_branches_albedos() {
    // Issue #523, ruling of the climate pass lot 3C-2: Earth's inventory
    // (its water kept, no escape) swept in steps of 1 % of flux across its
    // star's runaway limit `S_rg`, on the temperate branch below (wet) and
    // the steam branch above (its whole ocean in the air). The step at
    // `S_rg` is the bifurcation between the two branches, physics rather
    // than a defect: on each branch the equilibrium temperature is
    // continuous in the flux, and across `S_rg` it jumps by the change of
    // albedo between the branches, `T_eq ∝ (S (1 − A))^¼`, and by nothing
    // else.
    let limit = runaway_flux(SUN).0;
    let base = earth_at((EDGE_SWEEP.0[0] * limit).powf(-0.5));
    assert!(!base.runaway && base.sea.water().0 > 0.0, "{base:?}");
    // (flux over `S_rg`, equilibrium temperature, Bond albedo)
    let at = |f: f64| {
        let mut inputs = lit(&base, f * limit);
        if f > 1.0 {
            inputs.runaway = true;
            inputs.air.h2o = ClimateBody::new(&inputs, Numerics::DEFAULT)
                .water_column()
                .0;
        }
        let c = settled(&inputs, Numerics::DEFAULT);
        (f, c.equilibrium.0, c.bond_albedo.get())
    };
    let temperate: Vec<_> = EDGE_SWEEP.0.into_iter().map(at).collect();
    let steam: Vec<_> = EDGE_SWEEP.1.into_iter().map(at).collect();
    for branch in [&temperate, &steam] {
        for pair in branch.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (ta, tb) = (a.1 / a.0.powf(0.25), b.1 / b.0.powf(0.25));
            assert!(
                (tb - ta).abs() < BRANCH_STEP_K,
                "{:.3} -> {:.3} S_rg: {ta:.2} -> {tb:.2} K",
                a.0,
                b.0
            );
        }
    }
    let (wet, hot) = (temperate[2], steam[0]);
    let expected = wet.1 * (hot.0 / wet.0 * (1.0 - hot.2) / (1.0 - wet.2)).powf(0.25);
    println!(
        "edge: A {:.4} -> {:.4}, T_eq {:.2} -> {:.2} K (albedo alone {expected:.2} K)",
        wet.2, hot.2, wet.1, hot.1
    );
    assert!(
        (hot.1 - expected).abs() < BRANCH_STEP_K,
        "{:.2} K vs {expected:.2} K",
        hot.1
    );
    // The branches differ in albedo: the step is real, not zero.
    assert!(hot.2 < wet.2 - BRANCH_ALBEDO_STEP, "{wet:?} {hot:?}");
}

#[test]
#[ignore = "heavy: the census case of #443 on its measured inputs"]
fn census_182_d() {
    // The rewrite's seed 182 is not legacy's system (the draw and the
    // chain differ): the case stays on its census inputs, those of
    // `a_methane_greenhouse_cannot_warm_a_cold_world`, and held to
    // legacy's other bounds: T_eq about 114.5 K, 4.4 bar of N₂ and
    // 0.9 bar of methane over its seas.
    let c = settled(&cold_methane_world(), Numerics::DEFAULT);
    println!("{c:?}");
    assert!(
        (CENSUS_EQUILIBRIUM.0..CENSUS_EQUILIBRIUM.1).contains(&c.equilibrium.0),
        "{c:?}"
    );
    // Over its seas: the partial pressures, methane's being its sea's
    // vapour (#749; the census's air is weights).
    let over = c.air.partial_pressures();
    println!("over its seas: {over:?}");
    assert!((CENSUS_N2.0..CENSUS_N2.1).contains(&over.n2), "{over:?}");
    assert!((CENSUS_CH4.0..CENSUS_CH4.1).contains(&over.ch4), "{over:?}");
    assert!(c.equilibrium.0 < CENSUS_SURFACE_K && c.temperature.0 < CENSUS_SURFACE_K);
    assert_ne!(c.liquid, Some(Liquid::Water), "{c:?}");
}

/// The air of `c` in bar of CO₂ the ground keeps at its temperature
/// (legacy `co2_saturation_bar`).
fn kept_co2(c: &Settle) -> f64 {
    let others = Weights { co2: 0.0, ..c.air };
    Weights::weight_at(
        &others,
        CO2_MOLAR_MASS,
        Bar::from(co2_saturation_pressure(c.temperature)),
    )
    .0
}

#[test]
#[ignore = "heavy: Earth solved at 1.3, 2 and 1.6 AU, the last with a scarce CO₂"]
fn the_thermostat_never_exceeds_the_outgassed_co2() {
    // Inside the outer edge, before where the build-up of a cold planet's
    // CO₂ (issue #522) may take its air past what it outgassed: the
    // thermostat holds 288 K on a few bar of the outgassed.
    let inside = earth_at(THERMOSTAT_ORBIT);
    let c = solve(&inside, WARM_DRAW).unwrap().settle;
    assert!(c.air.co2 <= inside.air.co2, "{c:?} {:?}", inside.air);
    if !c.regulated {
        // Short of CO₂: all of it is in the air, and the water is liquid
        // only while the surface stays above its melting curve.
        assert_eq!(c.air.co2, inside.air.co2, "{c:?}");
        let melts = melting_temperature(Pascal(c.air.total() * PASCALS_PER_BAR)).0;
        assert_eq!(
            c.liquid == Some(Liquid::Water),
            c.temperature.0 >= melts,
            "{c:?}"
        );
    }
    // Past the outer edge no CO₂ is enough: the planet freezes, and its
    // air keeps only the CO₂ its frozen surface does not frost out (#522).
    let past = earth_at(PAST_EDGE_ORBIT);
    let c = solve(&past, WARM_DRAW).unwrap().settle;
    assert!(c.air.co2 <= past.air.co2, "{c:?}");
    assert!(c.air.co2 <= kept_co2(&c) * KEPT_ROOM, "{c:?}");
    assert!(!c.regulated, "{c:?}");
    assert_eq!(c.liquid, None, "{c:?}");
    // With a ten-thousandth of its CO₂ the thermostat runs out: it puts
    // all of it in the air, and the water freezes.
    let d = earth_at(SCARCE_ORBIT);
    let scarce = ClimateInputs {
        air: Weights {
            co2: d.air.co2 * SCARCE_SHARE,
            ..d.air
        },
        carbon: Bar(d.air.co2 * SCARCE_SHARE),
        ..d
    };
    let c = settled(&scarce, Numerics::DEFAULT);
    assert!(c.air.co2 <= scarce.air.co2, "{c:?}");
    assert!(!c.regulated, "{c:?}");
    assert_eq!(c.liquid, None, "{c:?}");
}

#[test]
#[ignore = "heavy: four temperate Earths under thick nitrogen, with two water inventories"]
fn an_earth_with_two_or_three_bar_of_nitrogen_stays_temperate() {
    // Archean Earth may have held 2 to 3 bar of N₂ (Goldblatt et al. 2009;
    // Charnay et al. 2013): the thermostat still holds it, with Earth's
    // water and with 1 % of its mass in water.
    for water_fraction in [EARTH_WATER_FRACTION, WET_WATER_FRACTION] {
        for n2 in ARCHEAN_N2 {
            let body = ReferenceBody {
                water_fraction,
                ..EARTH
            };
            let inputs = inputs_at(&body, 1.0, SUN);
            let thick = ClimateInputs {
                air: Weights { n2, ..inputs.air },
                ..inputs
            };
            let c = settled(&thick, Numerics::DEFAULT);
            assert!(c.regulated, "{n2} bar, {water_fraction}: {c:?}");
            assert!(
                (ARCHEAN_WINDOW.0..=ARCHEAN_WINDOW.1).contains(&c.temperature.0),
                "{n2} bar, {water_fraction}: {c:?}"
            );
            assert_eq!(c.liquid, Some(Liquid::Water), "{c:?}");
            assert!(c.air.co2 > 0.0, "{c:?}");
        }
    }
}

#[test]
#[ignore = "heavy: two bisections of a fixed-cloud column, 40 steps each"]
fn doubling_the_nitrogen_warms_a_late_archean_earth_by_a_few_kelvin() {
    // Charnay et al. 2013 (§5.2): the Sun at 2.5 Ga, 10 mbar of CO₂, the
    // air from 1 to 2 bar of N₂: +7 K in their GCM, +4 to 5 K in the 1-D
    // model of Goldblatt et al. 2009. Their CO₂ held fixed, no
    // thermostat, and Earth's albedo (0.3): this checks the column's
    // greenhouse, so the ice-albedo feedback is left out. Goldblatt's
    // clouds are in that albedo and do not change with the surface, so
    // the balance holds the cloud cover fixed, at that of the 1-bar air's
    // own climate: the clear sky with that share of cloudy sky,
    // `(1 − f₀) OLR_clear + f₀ OLR_cloudy`.
    let faint = lit(&earth(), FAINT_SUN * earth().sources[0].flux.0);
    // Their partial pressures, as weights (issue #749).
    let air = |n2: f64| {
        PartialPressures {
            n2,
            co2: ARCHEAN_CO2,
            ..PartialPressures::default()
        }
        .weights()
    };
    let mut body = ClimateBody::new(&faint, Numerics::DEFAULT);
    let light = body.starlight(Fraction::new(TEST_ALBEDO).unwrap());
    let water = body.water_column();
    let black = Fraction::new(1.0).unwrap();
    let free = wet_climate(&mut body, light, &air(ARCHEAN_AIRS[0]), black).1;
    let cover = |t: f64| cloud_cover(Kelvin(t), surface_vapour(Kelvin(t), water)).get();
    let fixed = cover(free.0);
    let (floor, ceiling, steps) = ARCHEAN_SEARCH;
    let mut cache = ColumnCache::default();
    let mut temperature = |n2: f64| {
        let gases = air(n2);
        let take = absorbed(light, &gases.partial_pressures(), faint.heat_flux).0;
        let skin = skin(light);
        let mut excess = |t: f64| {
            let wet = Weights {
                h2o: surface_vapour(Kelvin(t), water).0,
                ..gases
            }
            .partial_pressures();
            let mut at = |profile| {
                outgoing_longwave(
                    &wet,
                    faint.longwave_ozone(),
                    Kelvin(t),
                    skin,
                    faint.gravity,
                    profile,
                    None,
                    &mut cache,
                )
                .0
            };
            let (clear, all) = (at(Profile::CLEAR), at(Profile::CLIMATE));
            let f = cover(t);
            let olr = if f > 0.0 {
                clear + fixed / f * (all - clear)
            } else {
                clear
            };
            olr - take
        };
        let (mut low, mut high) = (floor, ceiling);
        assert!(excess(low) < 0.0 && excess(high) > 0.0);
        for _ in 0..steps {
            let mid = 0.5 * (low + high);
            if excess(mid) < 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        0.5 * (low + high)
    };
    let (t1, t2) = (temperature(ARCHEAN_AIRS[0]), temperature(ARCHEAN_AIRS[1]));
    println!(
        "late Archean: {t1:.1} K (cover {fixed:.3} of the {:.1} K climate), +{:.1} K with \
         twice the N₂",
        free.0,
        t2 - t1
    );
    // The 1-bar temperature is printed, not bounded: legacy's 270-290 K
    // window had no published source (Goldblatt et al. 2009 and Charnay
    // et al. 2013 give the warming, not the absolute value). The column
    // puts it about 3.5 K under legacy's 275.4 K because of the IAPWS
    // saturation curve (272.8 K with legacy's constant-L curve swapped in,
    // see the column issue).
    let warming = t2 - t1;
    assert!(
        (ARCHEAN_WARMING.0..=ARCHEAN_WARMING.1).contains(&warming),
        "{t1} -> {t2}"
    );
}

/// The Sun's outer edge for Earth, and the orbits of the temperate-Earth
/// tests measured from it.
fn edge_orbit(edge: f64, share: f64) -> f64 {
    edge * share
}

#[test]
#[ignore = "heavy: the Sun's outer edge, then six Earths around it"]
fn an_earth_track_planet_stays_temperate_to_the_maximum_greenhouse() {
    // The outer edge of the Sun's habitable zone: an Earth on its
    // temperate branch builds up its CO₂ and keeps liquid water to its
    // edge, and freezes beyond it. Colder the farther, with no step but
    // the edge. The orbits measured in the edge test replace legacy's
    // 1.5 AU: 1 AU, 0.9 and 0.98 of the edge inside, 1.02, 1.2 and 1.6
    // of it outside.
    let edge = outer_edge_au(SUN, &Numerics::DEFAULT);
    let mut orbits = vec![1.0];
    orbits.extend(EDGE_SHARES.map(|s| edge_orbit(edge, s)));
    let mut last = f64::INFINITY;
    for au in orbits {
        let solved = solve(&earth_at(au), WARM_DRAW).unwrap();
        let c = &solved.settle;
        println!(
            "{au:.3} AU: {:.1} K, CO₂ {:.3e} bar, {:?}, regulated {}",
            c.temperature.0, c.air.co2, c.liquid, c.regulated
        );
        if au <= edge - EDGE_MARGIN_AU {
            assert!(c.temperature.0 >= FREEZING_K, "{au} AU: {c:?}");
            assert_eq!(c.liquid, Some(Liquid::Water), "{au} AU: {c:?}");
        } else {
            assert!(c.temperature.0 < FREEZING_K, "{au} AU: {c:?}");
        }
        assert_ne!(solved.state, ClimateState::Snowball, "{au} AU");
        assert!(
            c.temperature.0 <= last + FALL_ROOM_K,
            "{au} AU: {c:?} after {last}"
        );
        last = c.temperature.0;
    }
}

/// The orbits at which the snowball tests look: 1 AU and
/// [`SNOWBALL_SHARES`] of the Sun's outer edge `edge`.
fn edge_scan(edge: f64) -> Vec<f64> {
    let mut orbits = vec![1.0];
    orbits.extend(SNOWBALL_SHARES.map(|s| edge_orbit(edge, s)));
    orbits
}

#[test]
#[ignore = "heavy: the Sun's outer edge, then Earth at 1.5 AU and at its snowball orbits"]
fn co2_builds_up_past_the_outgassed_snapshot() {
    // Inside the outer edge, an air that holds a tenth of a bar of CO₂
    // before the climate (what escape and the cold trap left of it):
    // weathering slows and volcanoes give it more, up to the thermostat,
    // within the carbon inventory and the maximum greenhouse, past which
    // CO₂ condensing aloft and its scattering cool more than they warm.
    let edge = outer_edge_au(SUN, &Numerics::DEFAULT);
    // Legacy's orbit, 1.5 AU against a 1.535 AU edge, held the thermostat
    // at 288 K; on the rewrite's column the carbonate thermostat runs
    // out of CO₂ short of the edge (at the edge less 0.02 AU the
    // maximum greenhouse leaves the surface at about 285.6 K, wet but not
    // regulated), so the orbit is the farthest of the scan round the
    // measured edge where it still regulates.
    let (au, snapshot, c) = edge_scan(edge)
        .into_iter()
        .chain([edge - EDGE_MARGIN_AU])
        .rev()
        .map(|au| {
            let near = earth_at(au);
            let snapshot = ClimateInputs {
                air: Weights {
                    co2: SNAPSHOT_CO2.0,
                    ..near.air
                },
                ..near
            };
            let c = settled(&snapshot, Numerics::DEFAULT);
            println!(
                "{au:.3} AU: {:.2} K, regulated {}",
                c.temperature.0, c.regulated
            );
            (au, snapshot, c)
        })
        .find(|(_, _, c)| c.regulated)
        .expect("an orbit whose thermostat holds");
    println!("{au:.3} AU of an edge at {edge:.3} AU");
    let cap = ClimateBody::new(&snapshot, Numerics::DEFAULT)
        .greenhouse_co2(&snapshot.air)
        .0;
    assert!(c.air.co2 > SNAPSHOT_CO2.0, "{c:?}");
    assert!(
        c.air.co2 <= snapshot.carbon.0,
        "{c:?} {:?}",
        snapshot.carbon
    );
    assert!(cap < snapshot.carbon.0, "{cap} {:?}", snapshot.carbon);
    assert!(c.air.co2 <= cap, "{c:?} {cap}");
    // A smaller inventory stops it short of the thermostat.
    let small = ClimateInputs {
        carbon: SMALL_INVENTORY,
        ..snapshot
    };
    let c = settled(&small, Numerics::DEFAULT);
    assert!(c.air.co2 <= SMALL_INVENTORY.0, "{c:?}");
    assert!(!c.regulated, "{c:?}");
    // A snowball builds its CO₂ up past what it froze with, the same
    // whatever draw made it one: the nearest orbit of the scan with a
    // frozen branch that a CO₂ thaws.
    let (orbit, warm) = edge_scan(edge)
        .into_iter()
        .map(|au| (au, solve(&earth_at(au), WARM_DRAW).unwrap()))
        .find(|(_, s)| s.bistable.is_some_and(|b| b.thaw.is_some()))
        .expect("an orbit with a snowball");
    let inputs = earth_at(orbit);
    let chance = warm.bistable.unwrap().chance.get();
    let frozen = solve(&inputs, HALF * chance).unwrap();
    let pinned = solve(&inputs, COLD_DRAW).unwrap();
    assert_eq!(frozen.settle, pinned.settle);
    assert_eq!(frozen.state, ClimateState::Snowball, "{frozen:?}");
    assert!(
        frozen.settle.air.co2 > warm.settle.air.co2,
        "{frozen:?} {warm:?}"
    );
    assert!(frozen.settle.air.co2 <= inputs.carbon.0, "{frozen:?}");
}

#[test]
#[ignore = "heavy: the Sun's outer edge, then the bistable Earths round it"]
fn a_frozen_state_no_co2_thaws_is_no_snowball() {
    // Drawn frozen where no CO₂ up to its maximum greenhouse thaws it, a
    // body stays frozen for good, so it is no snowball (whose card
    // promises a thaw). Where some CO₂ thaws it, a frozen draw is a
    // snowball. The orbits are those of the scan round the measured edge.
    let edge = outer_edge_au(SUN, &Numerics::DEFAULT);
    let mut orbits = edge_scan(edge);
    orbits.push(edge - EDGE_MARGIN_AU);
    let (mut no_thaw, mut thaws) = (None, None);
    for au in orbits {
        let solved = solve(&earth_at(au), COLD_DRAW).unwrap();
        let Some(b) = solved.bistable else { continue };
        println!(
            "{au:.3} AU: thaw {:?}, froze {:?}, {:?}, {:.1} K",
            b.thaw, b.froze, solved.state, solved.settle.temperature.0
        );
        match b.thaw {
            None => no_thaw = no_thaw.or(Some(solved)),
            Some(_) => thaws = thaws.or(Some(solved)),
        }
    }
    let frozen = no_thaw.expect("a bistable orbit no CO₂ thaws");
    assert!(frozen.settle.frozen_over, "{frozen:?}");
    assert_eq!(frozen.state, ClimateState::Frozen, "{frozen:?}");
    let snowball = thaws.expect("a bistable orbit a CO₂ thaws");
    assert_eq!(snowball.state, ClimateState::Snowball, "{snowball:?}");
}

#[test]
#[ignore = "heavy: sixty-one dry settles under a sulphuric deck"]
fn a_dry_acid_air_settles_through_the_deck_onset() {
    // A dry air rich in SO₂ makes a sulphuric deck once warm: its albedo
    // climbs from the bare ground's to the deck's as it warms, which must
    // leave a fixed point the albedo settles on (a step would swing
    // between a warm deckless and a cold decked climate).
    let mars = inputs_at(&MARS, 1.0, SUN);
    let dry = ClimateInputs {
        air: ACID_AIR.weights(),
        sea: Sea::of(science::units::Kilogram(0.0)),
        runaway: false,
        carbon: Bar(ACID_AIR.weights().co2),
        ..mars
    };
    let (start, step, count) = ACID_ORBITS;
    let mut near = 0;
    for i in 0..=count {
        let au = start + step * i as f64;
        let inputs = lit(&dry, flux_at(au));
        let c = settled(&inputs, Numerics::DEFAULT);
        if (ACID_BAND.0..=ACID_BAND.1).contains(&c.temperature.0) {
            near += 1;
        }
        let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
        let ice = body.ice(c.temperature, &c.air);
        let derived = body.derived_albedo(c.temperature, &c.air, ice);
        let mut t_eq = |a: Fraction| (body.starlight(a).0 / STEFAN_BOLTZMANN).powf(0.25);
        let gap = (t_eq(derived) - t_eq(c.bond_albedo)).abs();
        assert!(
            gap < ACID_GAP_K,
            "{au} AU: {c:?}, derived albedo {derived:?}"
        );
    }
    assert!(near >= ACID_BAND.2, "too few orbits near the onset: {near}");
}

#[test]
#[ignore = "heavy: the Sun's outer edge and Earth at four orbits"]
fn snowballs_are_rare_near_earth_and_common_near_the_edge() {
    // Earth spent about a hundredth of its history in snowball states
    // (Hoffman et al. 2017, doi:10.1126/sciadv.1600983): near, in 0.013 to
    // 0.016 (as `earth_snowballs_as_often_as_hoffman_dates`), far above it
    // near the edge, and no temperate state past the edge to be drawn
    // from: it freezes for good whatever the draw.
    let edge = outer_edge_au(SUN, &Numerics::DEFAULT);
    let chance = |au: f64| {
        solve(&earth_at(au), WARM_DRAW)
            .unwrap()
            .bistable
            .map(|b| b.chance.get())
    };
    let near = chance(1.0).expect("Earth at 1 AU is bistable");
    let far_orbit = edge_orbit(edge, SNOWBALL_SHARES[2]);
    let far = chance(far_orbit).expect("bistable near the edge");
    println!("chance at 1.0 AU {near:.4}, at {far_orbit:.3} AU {far:.4}; edge {edge:.3} AU");
    assert!((0.013..=0.016).contains(&near), "{near}");
    assert!(far > near, "{far} vs {near}");
    let beyond = solve(&earth_at(edge_orbit(edge, EDGE_SHARES[3])), WARM_DRAW).unwrap();
    assert_eq!(beyond.bistable, None);
    assert_eq!(beyond.state, ClimateState::Frozen, "{beyond:?}");
}

#[test]
#[ignore = "heavy: the Sun's outer edge, then up to four frozen branches"]
fn a_snowball_holds_the_co2_its_thermostat_reaches() {
    // Frozen, weathering stops and volcanoes build the CO₂ up to what
    // thaws the ice, or, where none within reach does, to the most its
    // column lets warm (the maximum greenhouse; issue #522).
    let edge = outer_edge_au(SUN, &Numerics::DEFAULT);
    let mut seen = 0;
    for au in edge_scan(edge) {
        let inputs = earth_at(au);
        let Solved {
            settle: c,
            state,
            bistable,
            ..
        } = solve(&inputs, COLD_DRAW).unwrap();
        let Some(b) = bistable else { continue };
        let cap = ClimateBody::new(&inputs, Numerics::DEFAULT)
            .greenhouse_co2(&inputs.air)
            .0;
        let reached = b.thaw.map_or(cap, |t| t.0.min(cap));
        println!(
            "{au:.3} AU: CO₂ {:.4} bar, thaw {:?}, cap {cap:.4}, {state:?}, {:.1} K",
            c.air.co2, b.thaw, c.temperature.0
        );
        assert!(c.frozen_over, "{au} AU: {c:?}");
        if state == ClimateState::Snowball {
            seen += 1;
            assert!(
                (c.air.co2 / reached - 1.0).abs() < REACHED_AGREEMENT,
                "{au} AU: {c:?}"
            );
        } else {
            // Frozen for good: what the cap leaves in the air over so
            // cold a surface, the rest frosted onto the ground.
            assert!(c.air.co2 <= cap * CAP_ROOM, "{au} AU: {c:?}");
            assert!(c.air.co2 <= kept_co2(&c) * KEPT_ROOM, "{au} AU: {c:?}");
        }
    }
    assert!(seen >= SNOWBALLS_SEEN, "too few snowballs: {seen}");
}

#[test]
#[ignore = "heavy: a wet Earth just past its runaway limit"]
fn a_planet_just_past_the_runaway_limit_runs_away_hot() {
    // An Earth with 1 % of its mass in water at 1.01 times its star's
    // runaway limit: its water runs away and its surface settles well
    // above water's critical point, not on it.
    let body = ReferenceBody {
        water_fraction: RUNAWAY_WATER,
        ..EARTH
    };
    let au = (RUNAWAY_OVER * runaway_flux(SUN).0).powf(-0.5);
    let inputs = inputs_from(&body, au, SUN, Some(NO_ESCAPE));
    assert!(inputs.runaway, "{inputs:?}");
    assert!(inputs.sea.water().0 > 0.0, "{inputs:?}");
    let solved = solve(&inputs, WARM_DRAW).unwrap();
    let t = solved.settle.temperature.0;
    println!("runaway at {au:.4} AU: {t:.1} K, {:?}", solved.state);
    assert_eq!(solved.state, ClimateState::Runaway, "{solved:?}");
    assert!(
        t > CRITICAL_POINT_TEMPERATURE.0 + RUNAWAY_MARGIN_K,
        "{solved:?}"
    );
}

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
        let (k, _) = crate::planet::testing::roche(&f.trial, radius, exposed.mass);
        let hydrogen = energy_limited_loss(radius, exposed.mass, fluence, k);
        let verdict = trace
            .leaf(Code::of("test.boils"), true, Provenance::Imposed)
            .unwrap();
        let steam = boiled(&f.trial, &exposed, f.surface, verdict, &mut trace).unwrap();
        let ground = surface_pass(&f, steam, None, &mut trace).unwrap();
        bare_air(&ground, true, &mut trace).unwrap();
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

const _: () = assert!(FINER_SCAN_RATIO < SCAN_RATIO);
const _: () = assert!(FINER_THAW_STEPS > THAW_STEPS);
const _: () = assert!(LIGHTER_DAMPING < ALBEDO_DAMPING);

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

/// Definition: the share of a methane Earth's outer edge at which the
/// collapse's step is held just inside it, 0.995 (#767; 1.321 AU of the
/// 1.3276 AU edge #749 measured). The test holds three orbits round the
/// Sun, placed at run time from the edge it bisects ([`moved_edge_au`]):
/// this one, the edge, and the first orbit past it where the climate
/// falls onto its frozen branch, ice-covered (its profile's ice global,
/// under its own `T_cov`; scanned by [`SCAN_AU`]), where a collapse
/// starts at the fold. History of the orbits pinned before #767, oldest first:
/// 1.42875, 1.4355 and 1.44 AU before #703; 1.25, 1.2534 and 1.264 AU
/// after #746; 1.265, 1.272 and 1.282 AU after #704 (the last where the
/// climate cycled); 1.321, 1.3276 and 1.333 AU after #749 (no orbit
/// cycles) (`docs/science/planet-atmospheres.md`, "A collapse from the
/// fold").
const INSIDE_EDGE: f64 = 0.995;

/// Definition: the step of the scans from a methane Earth's outer edge,
/// 0.001 AU, the step its orbits were probed by since #703 (#767).
const SCAN_AU: f64 = 0.001;

/// Definition: the most steps of a scan from the edge, 30 (0.03 AU, #767):
/// several times the distances measured on #749, the jump onto the
/// frozen branch 0.006 AU past the Sun's methane Earth's edge and the 3300 K one's
/// bistable band within 0.005 AU inside its edge. A scan that finds no
/// such orbit prints that the feature is absent rather than failing.
const SCAN_STEPS: usize = 30;

/// Definition: the star of the frozen climates where the collapse's step
/// is held round cool stars, 3300 K (`COOL_STARS`), where a methane Earth
/// near its outer edge is bistable since #704 and #749 and its frozen
/// branch collapses at every albedo step.
const COOL_STAR: Kelvin = COOL_STARS[1];

/// Definition: the frozen climates held round [`COOL_STAR`], 3 (#767):
/// scanning down from its methane Earth's edge by [`SCAN_AU`], the first
/// bistable orbits with a thaw (a frozen branch that some CO₂ it holds
/// thaws, the branch a thaw search runs on) whose icy start settles frozen at the geometric mean of
/// the CO₂ it froze with and the most its thaw search leaves frozen, a CO₂
/// the search passes through frozen. Pinned before #767: 1.3030, 1.3050
/// and 1.3060 AU with 31.39, 32.24 and 32.50 bar by weight since #749
/// (edge 1.3079 AU, bistable from 1.3030 to 1.3080 AU); 1.3298, 1.3581
/// and 1.3864 AU with 18.27, 27.96 and 39.31 bar before it (0.94, 0.96
/// and 0.98 of an edge at 1.4147 AU).
const COOL_FROZEN_COUNT: usize = 3;

/// Definition: the balance solver's tolerance on the plain-step reference
/// path of `collapse_step_is_converged`, 0.001 K (a tenth of
/// [`TOLERANCE`]), a numerical resolution of the reference, not of the
/// climate. Above a frozen collapse's root the gap of its CO₂ rises by
/// only about 0.07 of a bar per bar (the surface warms 1.6 K per bar, the
/// saturation it keeps 0.58 bar per K): the 0.01 K noise of the balance
/// spreads the root over about 0.08 bar. The default step brackets the
/// root from its steep side; the plain step comes down the shallow one
/// and stops inside the noise, where the seeded balance returns its seed.
/// Measured on #955's branch round the 3300 K star: 0.135 K off the
/// default step at 1.3137 AU and 10 K at 1.3097 AU (a first gap of
/// 0.0072 bar under its 0.0078 noise: no collapse at all); at 0.001 K,
/// 0.036 and 0.011 K, the default step moving under 0.002 K. Present on
/// main too: 0.081 K at main's root on the same inputs. Since #1023 the
/// collapse itself solves its balances at 0.001 K
/// (`COLLAPSE_BALANCE_TOLERANCE`), so the default numerics' root is as
/// fine as this reference's, and the test holds that constant at a tenth
/// of it.
const PLAIN_REFERENCE_TOLERANCE: Kelvin = Kelvin(0.001);

/// The plain-step reference of `collapse_step_is_converged`: no rising
/// cap, solved finer ([`PLAIN_REFERENCE_TOLERANCE`]).
fn plain_reference() -> Numerics {
    Numerics {
        collapse_step: 0.0,
        solver: Solver {
            tolerance: PLAIN_REFERENCE_TOLERANCE,
            ..Numerics::DEFAULT.solver
        },
        ..Numerics::DEFAULT
    }
}

/// Earth at `au` round a star of `teff` with Titan's methane in its air
/// (the methane Earth of #729 and #731).
fn methane_earth_at(au: f64, teff: Kelvin) -> ClimateInputs {
    let inputs = inputs_at(&EARTH, au, teff);
    ClimateInputs {
        air: Weights {
            ch4: titan().air.ch4,
            ..inputs.air
        },
        ..inputs
    }
}

#[test]
#[ignore = "heavy: a methane Earth's outer edge round the Sun and round a 3300 K star, the orbits placed from them, and their climates against three references"]
fn collapse_step_is_converged() {
    // The longest rising step of a collapse (`COLLAPSE_STEP`): at half of
    // it the climates around the edge, where collapses start at the fold,
    // keep their branch and move under `ALBEDO_TOLERANCE_K`. Each is converged
    // or cycles: a collapse stopped at `COLLAPSE_ITERATIONS` would leave
    // it neither, and its climate would depend on the step. The orbits are
    // placed at run time (#767): each climate PR's output shows where the
    // edge, the frozen jump and the bistable band moved.
    let like = ClimateInputs {
        air: Weights {
            ch4: titan().air.ch4,
            ..earth().air
        },
        ..earth()
    };
    let half = Numerics {
        collapse_step: super::COLLAPSE_STEP / 2.0,
        ..Numerics::DEFAULT
    };
    let edge = moved_edge_au(&like, &Numerics::DEFAULT);
    // The scan past the edge prints each orbit, so that a climate PR's
    // output shows a cycling orbit if one comes back.
    let mut past = None;
    for i in 1..=SCAN_STEPS {
        let au = edge + SCAN_AU * i as f64;
        let settled = solve_with(&moved(&like, au), WARM_DRAW, &Numerics::DEFAULT)
            .unwrap()
            .settle;
        let covered = settled
            .zonal
            .is_some_and(|z| matches!(z.extent.edge, Edge::Global));
        println!(
            "  {au:.4} AU: {:.4} K, cycles {}{}",
            settled.temperature.0,
            settled.cycles,
            if covered { ", ice-covered" } else { "" }
        );
        if covered {
            past = Some(au);
            break;
        }
    }
    match past {
        Some(au) => {
            println!("methane Earth round the Sun: edge {edge:.4} AU, ice-covered from {au:.4} AU")
        }
        None => println!(
            "methane Earth round the Sun: edge {edge:.4} AU, no ice-covered orbit \
             within {:.3} AU past it (feature absent)",
            SCAN_AU * SCAN_STEPS as f64
        ),
    }
    let orbits = [Some(INSIDE_EDGE * edge), Some(edge), past];
    for au in orbits.into_iter().flatten() {
        let far = moved(&like, au);
        let (a, b) = (
            solve_with(&far, WARM_DRAW, &Numerics::DEFAULT)
                .unwrap()
                .settle,
            solve_with(&far, WARM_DRAW, &half).unwrap().settle,
        );
        println!(
            "{au:.4} AU: {:.4} K against {:.4} K at half the step, CO2 {:.4} and {:.4} bar, \
             cycles {} and {}",
            a.temperature.0, b.temperature.0, a.air.co2, b.air.co2, a.cycles, b.cycles
        );
        assert!(a.converged || a.cycles, "{au} AU: {a:?}");
        assert!(b.converged || b.cycles, "{au} AU, half the step: {b:?}");
        assert_eq!(a.frozen_over, b.frozen_over, "{au} AU: {a:?} {b:?}");
        assert!(
            (a.temperature.0 - b.temperature.0).abs() < super::ALBEDO_TOLERANCE_K.0,
            "{au} AU: {a:?} {b:?}"
        );
    }
    // Round cool stars the frozen branch collapses at every albedo step.
    let teff = COOL_STAR;
    let cool_edge = outer_edge_of(methane_earth_at, teff, &Numerics::DEFAULT);
    println!(
        "methane Earth round a {} K star: edge {cool_edge:.4} AU",
        teff.0
    );
    let mut frozen = Vec::new();
    let mut skipped = 0;
    for i in 0..SCAN_STEPS {
        let au = cool_edge - SCAN_AU * i as f64;
        let inputs = methane_earth_at(au, teff);
        let solved = solve_with(&inputs, WARM_DRAW, &Numerics::DEFAULT).unwrap();
        let warm = solved.settle;
        let (froze, still_frozen) = match solved.bistable {
            Some(Bistable {
                froze,
                still_frozen,
                thaw: Some(_),
                ..
            }) => (froze, still_frozen),
            Some(_) => {
                println!(
                    "  {au:.4} AU: {:.4} K, cycles {}, bistable, never thaws",
                    warm.temperature.0, warm.cycles
                );
                continue;
            }
            None => {
                println!(
                    "  {au:.4} AU: {:.4} K, cycles {}, not bistable",
                    warm.temperature.0, warm.cycles
                );
                continue;
            }
        };
        let co2 = Bar((froze.0 * still_frozen.0).sqrt());
        let icy = frozen_at(&mut ClimateBody::new(&inputs, Numerics::DEFAULT), co2).unwrap();
        let settles = icy.converged && !icy.cycles && icy.frozen_over;
        // An icy start on the boundary between a collapsed and an intact
        // frozen climate, both stable, reaches one or the other by the
        // solver's path (#989: at 1.308653 AU the default step collapsed
        // to 254.62 K and 23.78 bar, the plain reference kept its 29.96
        // bar at 264.39 K, each a fixed point the other numerics return
        // to): the step's convergence is not measured there, so such an
        // orbit is skipped (the user's choice, 2026-12-06).
        let reference = frozen_at(&mut ClimateBody::new(&inputs, plain_reference()), co2).unwrap();
        let one_branch = (icy.air.co2 < co2.0) == (reference.air.co2 < co2.0);
        println!(
            "  {au:.4} AU: {:.4} K, cycles {}, bistable, icy start at {:.2} bar: {:.4} K, \
             cycles {}{}",
            warm.temperature.0,
            warm.cycles,
            co2.0,
            icy.temperature.0,
            icy.cycles,
            match (settles, one_branch) {
                (true, true) => ", held".to_owned(),
                (true, false) => format!(
                    ", held, but the plain reference {} ({:.4} K, {:.4} bar): on a basin boundary, skipped",
                    if reference.air.co2 < co2.0 {
                        "collapses"
                    } else {
                        "does not collapse"
                    },
                    reference.temperature.0,
                    reference.air.co2
                ),
                _ => String::new(),
            }
        );
        skipped += usize::from(settles && !one_branch);
        let settles = settles && one_branch;
        if settles {
            frozen.push((au, co2, icy, reference));
            if frozen.len() == COOL_FROZEN_COUNT {
                break;
            }
        }
    }
    // Skips alone must not leave the test with nothing checked.
    assert!(
        !frozen.is_empty() || skipped == 0,
        "every frozen climate that settles was skipped on a basin boundary ({skipped})"
    );
    if frozen.is_empty() {
        println!(
            "no frozen climate that settles within {:.3} AU inside the edge (feature absent)",
            SCAN_AU * SCAN_STEPS as f64
        );
    }
    for (au, co2, a, reference) in frozen {
        let inputs = methane_earth_at(au, teff);
        let frozen =
            |numerics: Numerics| frozen_at(&mut ClimateBody::new(&inputs, numerics), co2).unwrap();
        // Half the step holds the rising cap. The falling step goes to the
        // secant's zero, with no constant to halve: the plain step, which
        // finds every root, holds it, solved finer
        // ([`PLAIN_REFERENCE_TOLERANCE`]).
        // A tenth of the collapse's balance tolerance holds
        // `COLLAPSE_BALANCE_TOLERANCE` (#1023).
        let balance = Numerics {
            collapse_balance_tolerance: Kelvin(
                Numerics::DEFAULT.collapse_balance_tolerance.0 * TENTH,
            ),
            ..Numerics::DEFAULT
        };
        // The plain step's climate is the reference the scan solved.
        for (name, b) in [
            ("half the step", frozen(half)),
            ("the plain step", reference),
            ("a tenth of the balance tolerance", frozen(balance)),
        ] {
            println!(
                "{} K, {au:.4} AU, {:.4} bar: {:.4} K against {:.4} K at {name}, CO2 {:.4} and \
                 {:.4} bar, cycles {} and {}",
                teff.0,
                co2.0,
                a.temperature.0,
                b.temperature.0,
                a.air.co2,
                b.air.co2,
                a.cycles,
                b.cycles
            );
            let at = format!("{} K, {au} AU, {} bar", teff.0, co2.0);
            assert!(a.converged || a.cycles, "{at}: {a:?}");
            assert!(b.converged || b.cycles, "{at}, {name}: {b:?}");
            assert_eq!(a.frozen_over, b.frozen_over, "{at}, {name}: {a:?} {b:?}");
            // The thaw search stops at its first cycling call: a step
            // that flipped a climate between settling and cycling would
            // move the thaw.
            assert_eq!(a.cycles, b.cycles, "{at}, {name}: {a:?} {b:?}");
            assert!(
                (a.temperature.0 - b.temperature.0).abs() < super::ALBEDO_TOLERANCE_K.0,
                "{at}, {name}: {a:?} {b:?}"
            );
        }
    }
}

/// Definition: a life draw under any chance of life, 0 (legacy
/// `earth_has_oxygenic_life`).
const LIVING_DRAW: f64 = 0.0;

/// Source: Earth's dry air by volume, 78.08 % N₂, 20.95 % O₂ and 9340
/// ppm of argon (NASA Earth fact sheet), the values of the constant of
/// the same name in `science::radiation::gases`'s tests.
const EARTH_BY_VOLUME: [f64; 3] = [0.7808, 0.2095, 9340e-6];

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
    use crate::climate::fixture::EARTH_OBLIQUITY as OBLIQUITY;
    use crate::planet::settled_tests::{PREINDUSTRIAL_CO2, PREINDUSTRIAL_RANGE};
    use crate::planet::testing::climate_of;
    use crate::planet::testing::living;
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
    let p = super::weights(&second.atmosphere.partial)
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
    crate::planet::testing::Chained,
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

/// Definition: the CO₂ of #850's hot Earth, 52 bar, a test input
/// (plates off: no thermostat moves it).
const HOT_EARTH_CO2: Bar = Bar(52.0);

/// Definition: the points, 400, at which the census samples the excess
/// under the tropopause, evenly in `ln p` from the ground to the
/// tropopause.
const POCKET_SAMPLES: usize = 400;

/// The largest excess over the adiabat, K, of `upper` under its
/// tropopause ([`UpperProfile::excess_at`]) sampled evenly in `ln p`.
fn largest_pocket(upper: &UpperProfile) -> f64 {
    let (top, ground) = (upper.tropopause().0.0, upper.surface().0);
    (0..=POCKET_SAMPLES)
        .map(|i| {
            let p = ground * (top / ground).powf(i as f64 / POCKET_SAMPLES as f64);
            upper.excess_at(p)
        })
        .fold(0.0, f64::max)
}

/// The largest |ΔT|, K, of `new` against `old` on `new`'s levels above
/// its tropopause, `old` read at the same σ of its own ground.
fn largest_change(new: &UpperProfile, old: &UpperProfile) -> f64 {
    let (ground, old_ground) = (new.surface().0, old.surface().0);
    let top = new.tropopause().0.0;
    (0..=POCKET_SAMPLES)
        .map(|i| {
            let p = top * 1e-4_f64.powf(i as f64 / POCKET_SAMPLES as f64);
            (new.at(p) - old.at(p / ground * old_ground)).abs()
        })
        .fold(0.0, f64::max)
}

/// Earth with `o2` bar of O₂, its ozone as `ozone_column` makes it under
/// its star, which is set to `star` at the same flux.
fn earth_with_o2(o2: f64, star: Option<Kelvin>) -> ClimateInputs {
    let mut inputs = earth();
    inputs.air = with_partial(inputs.air, |w, v| w.o2 = v, O2_MOLAR_MASS, o2);
    let held = Bar(inputs.air.partial_pressures().o2);
    for light in &mut inputs.sources {
        if let Some(star) = star {
            light.effective_temperature = star;
        }
        light.ozone = ozone_column(held, light.effective_temperature);
    }
    inputs
}

#[test]
#[ignore = "heavy: upper-air census"]
fn the_upper_air_census() {
    let mut hot = earth();
    hot.plates = false;
    hot.air = with_partial(hot.air, |w, v| w.co2 = v, CO2_MOLAR_MASS, HOT_EARTH_CO2.0);
    let planets: [(&str, ClimateInputs); 6] = [
        ("Earth, no O2", earth()),
        ("Earth, 0.21 bar O2", earth_with_o2(EARTH_DRY_AIR.o2, None)),
        (
            "Earth, 0.21 bar O2, 3300 K star",
            earth_with_o2(EARTH_DRY_AIR.o2, Some(COOL_STARS[1])),
        ),
        ("Mars", mars()),
        ("Titan", titan()),
        ("#850: plates off, 52 bar CO2", hot),
    ];
    for (name, inputs) in planets {
        let ozone = inputs.longwave_ozone().0;
        println!(
            "== {name}: ozone {ozone:.1} DU (study: {:.0} DU for Earth)",
            EARTH_OZONE_COLUMN.0
        );
        let Ok(solved) = solve(&inputs, WARM_DRAW) else {
            println!("   no climate");
            continue;
        };
        let before = solved.settle;
        let co2_before = before.air.partial_pressures().co2;
        let mut last: Option<UpperProfile> = None;
        let mut observe = |r: PassRecord| {
            let (tp, tt) = r.upper.tropopause();
            let (cp, ct) = r.upper.cold_point();
            let change = last.as_ref().map(|old| largest_change(r.upper, old));
            println!(
                "   pass {} move {:+.2e} K steps {} CO2 {:.6e} bar albedo {:.4} tropopause {:.4} bar {:.1} K cold {:.4} bar {:.1} K max dT {}",
                r.pass,
                r.surface_move,
                r.steps,
                r.co2_bar,
                r.albedo,
                tp.0,
                tt.0,
                cp.0,
                ct.0,
                change.map_or("-".to_string(), |c| format!("{c:.2} K")),
            );
            last = Some(r.upper.clone());
        };
        let looped =
            upper_loop_observed(&inputs, solved, crate::climate::RCE_PASS_CAP, &mut observe);
        let after = &looped.solved.settle;
        println!(
            "   end {:?} passes {} surface {:.2} -> {:.2} K CO2 {co2_before:.6e} -> {:.6e} bar",
            looped.end,
            looped.passes,
            before.temperature.0,
            after.temperature.0,
            after.air.partial_pressures().co2,
        );
        if let Some(upper) = looped.upper.as_ref().or(last.as_ref()) {
            let ground = upper.surface().0;
            let (tp, tt) = upper.tropopause();
            let (cp, ct) = upper.cold_point();
            println!(
                "   ({}) tropopause {:.4} bar {:.1} K, cold point {:.5} bar {:.1} K, T(0.01 ps) {:.1} K, T(0.001 ps) {:.1} K, largest pocket {:.2} K",
                if looped.upper.is_some() {
                    "settled profile"
                } else {
                    "last pass's profile"
                },
                tp.0,
                tt.0,
                cp.0,
                ct.0,
                upper.at(0.01 * ground),
                upper.at(0.001 * ground),
                largest_pocket(upper),
            );
        }
        if name.starts_with("#850") {
            assert_ne!(looped.end, LoopEnd::Settled, "#850's case settled");
            assert_eq!(after.temperature, before.temperature);
        }
    }
}
