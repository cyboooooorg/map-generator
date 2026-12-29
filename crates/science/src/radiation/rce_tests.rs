//! Tests of the upper atmosphere's radiative-convective equilibrium on
//! Earth's column held at 288 K (Wiki study 46 §§ 2, 4 and 9, study 54),
//! solved by the held solve of the free surface's search
//! ([`solve_held`], Wiki study 83): its balance, its convective floor,
//! its stratopause and lower stratosphere against RFMIP's global mean,
//! the heat its cloud screen sends down, its warm start, its failures.

use std::sync::OnceLock;

use super::*;
use crate::constants::STANDARD_GRAVITY;
use crate::orbit::EARTH_EQUILIBRIUM;
use crate::radiation::column::{CLOUD_TOP_SHARE, SweepWork, skin_temperature};
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::rce_free::{Settled, solve_held};
use crate::radiation::test_points::{EARTH_SURFACE_K, earth_heating, earth_upper_air};

/// Earth's loop let settle: each pass starts from the last one's profile
/// and radiates its water, until one takes no step. Solved once for the
/// tests that read it, with the iterations of each pass.
static SETTLED: OnceLock<(UpperProfile, Vec<usize>)> = OnceLock::new();

fn settled() -> &'static (UpperProfile, Vec<usize>) {
    SETTLED.get_or_init(|| {
        let mut profile = earth().profile.clone();
        let mut passes = Vec::new();
        loop {
            let (solved, next) =
                solve_earth(Some(&profile), MAX_ITERATIONS).expect("Earth's warm start converges");
            let iterations = solved.iterations;
            passes.push(iterations);
            if iterations == 0 {
                return (profile, passes);
            }
            assert!(passes.len() < SETTLING_PASSES, "unsettled: {passes:?}");
            profile = next;
        }
    })
}

/// Source: the global-mean temperature at 1 hPa of RFMIP's 100
/// present-day sites, 262.18 K (Pincus et al. 2016, GMD 9, 3447; each
/// site interpolated linearly in ln p, then weighted by its
/// `profile_weight`, as Wiki study 46 § 10 reads it). The U.S. Standard
/// Atmosphere's 270.6 K is a 45° N profile, not a global mean.
const RFMIP_GLOBAL_1_HPA_K: f64 = 262.18;

/// Definition: 1 hPa, in bar.
const ONE_HPA_BAR: f64 = 1e-3;

/// Calibration: how far, K, Earth's equilibrium may lie from
/// [`RFMIP_GLOBAL_1_HPA_K`], 5 K: the user's choice of 2026-12-01, on the
/// scale of Wiki study 46 § 4's departure from the standard atmosphere in
/// the lower stratosphere (5 to 10 K), kept when the target moved to
/// RFMIP (2026-12-02). Earth's settled loop gives 263.76 K since #989
/// (PIFM under the hemisphere's beams, Wiki study 59), 1.58 K over the
/// target (its first pass, 262.04 K; 262.86 K before #989, 262.17 K
/// before #955; 262.58 K under
/// diffuse light, Wiki study 56 § 3; 264.47 K before #878, on the U.S.
/// Standard's 45° N ozone, Wiki study 55 § 3); two open errors remain:
/// methane's water #879 (+0.7 K) warms the column, and LBLRTM's net
/// −0.72 K/day on ERA-Interim's temperatures (about −3 K) lies in the
/// target (study 46 § 10). The shortwave deficit § 10 also counted, #880,
/// was the RFMIP field's (Wiki study 52). The lower stratosphere is
/// held to RFMIP's mean too ([`LOWER_STRATOSPHERE_WINDOW_K`]).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const STRATOPAUSE_WINDOW_K: f64 = 5.0;

/// Source: the global-mean temperature at 0.1 bar of RFMIP's 100
/// present-day sites, 205.59 K (Pincus et al. 2016, GMD 9, 3447; read the
/// same way as [`RFMIP_GLOBAL_1_HPA_K`], each site interpolated linearly in
/// ln p and weighted by its `profile_weight`, from
/// `crates/science/data/rfmip-longwave.tsv`; Wiki study 54 § 1). The
/// U.S. Standard Atmosphere's 216.7 K is a 45° N profile, 11.1 K warmer.
const RFMIP_GLOBAL_0_1_BAR_K: f64 = 205.59;

/// Definition: 0.1 bar, the lower stratosphere's level of the test.
const LOWER_STRATOSPHERE_BAR: f64 = 0.1;

/// Calibration: how far, K, Earth's equilibrium may lie from
/// [`RFMIP_GLOBAL_0_1_BAR_K`], 3.5 K (2026-12-04, Wiki study 54 § 3): it
/// holds Earth on both loops with the largest change an open issue was
/// measured to bring, RFMIP's ozone shape of #878, now in the code (Wiki
/// study 55 § 3). On this test's loop (heating fixed on the skin
/// column): 205.99 K settled since #989 (0.40 K over; 205.33 K before
/// #989, 203.86 K before #955, 203.29 K under diffuse light, 205.52 K
/// before #878). On `system`'s loop (heating recomputed each pass): the
/// upper air census's Earth gives 206.52 K since #989 (205.84 K before;
/// 203.15 K on #878's probe). The 45° N reference's 11.1 K falls
/// outside. At 0.01 bar the column is 0.9 K under RFMIP's 228.49 K on
/// this test's loop (2.1 K before #989), a departure documented and not
/// asserted (studies 54 to 56 and 59).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const LOWER_STRATOSPHERE_WINDOW_K: f64 = 3.5;

/// Calibration: the most outer passes the balance test lets Earth's loop
/// take to settle, each radiating the water of the last one's profile, a
/// margin over what was measured: after #878 (2026-12-04) Earth settles
/// in four (6 iterations from the skin, then 4, 1 and 0; 7 from the skin
/// before).
const SETTLING_PASSES: usize = 6;

/// Definition: an iteration cap too small for any equilibrium to
/// converge, for the failure test.
const TOO_FEW_ITERATIONS: usize = 2;

/// Earth at 288 K (Earth's air with its argon, 300 DU, a 255 K body's
/// skin), its heating, and its equilibrium on the climate's cloudy
/// column, solved once for the tests that read it.
struct Earth {
    gases: PartialPressures,
    skin: Kelvin,
    heating: Heating,
    equilibrium: Settled,
    profile: UpperProfile,
}

static EARTH: OnceLock<Earth> = OnceLock::new();

fn earth() -> &'static Earth {
    EARTH.get_or_init(|| {
        let gases = earth_upper_air(EARTH_SURFACE_K);
        let skin = skin_temperature(EARTH_EQUILIBRIUM);
        let heating = earth_heating(&gases, skin);
        let (equilibrium, profile) = solve_held(
            &gases,
            EARTH_OZONE_COLUMN,
            Kelvin(EARTH_SURFACE_K),
            skin,
            STANDARD_GRAVITY,
            &heating,
            None,
            Profile::CLIMATE,
            MAX_ITERATIONS,
        )
        .expect("Earth's equilibrium converges");
        let iterations = equilibrium.iterations;
        println!(
            "Earth: {iterations} iterations; {:.2} K at 0.1 bar, {:.2} K at 0.01 bar, {:.2} K at \
             1 hPa; tropopause {:?}, cold point {:?}",
            profile.at(0.1),
            profile.at(0.01),
            profile.at(ONE_HPA_BAR),
            profile.tropopause(),
            profile.cold_point(),
        );
        Earth {
            gases,
            skin,
            heating,
            equilibrium,
            profile,
        }
    })
}

/// [`solve_held`] on Earth's air, heating and climate column.
fn solve_earth(
    previous: Option<&UpperProfile>,
    max_iterations: usize,
) -> Result<(Settled, UpperProfile), RceFailure> {
    let earth = earth();
    solve_held(
        &earth.gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        earth.skin,
        STANDARD_GRAVITY,
        &earth.heating,
        previous,
        Profile::CLIMATE,
        max_iterations,
    )
}

/// The converged profile balances its heating on a column built afresh
/// from it, as the balance radiates it (its temperatures and its water,
/// study 46 § 5), not on the solver's own state: every level from the
/// tropopause up gains from the infrared what the star heats it by. The
/// solve radiates its start's water, so Earth's loop is first let settle:
/// each pass starts from the last one's profile until one takes no step.
#[test]
fn the_converged_profile_balances_its_heating() {
    let earth = earth();
    let (profile, passes) = settled();
    println!("settled after {passes:?} iterations");
    let (sweep, pressure_bar, temperature_k) = column_sweep(
        &earth.gases,
        EARTH_OZONE_COLUMN,
        EARTH_SURFACE_K,
        earth.skin.0,
        STANDARD_GRAVITY.0,
        Profile::CLIMATE,
        Some(profile),
    )
    .expect("Earth has air");
    let (_, adiabat) = column_temperatures(
        &earth.gases,
        EARTH_SURFACE_K,
        0.0,
        STANDARD_GRAVITY.0,
        Profile::CLIMATE,
    )
    .expect("Earth's adiabat");
    let mut sweep = sweep;
    for (i, (&t, &a)) in temperature_k.iter().zip(&adiabat).enumerate() {
        if t < a {
            sweep.set_temperature(i, a);
        }
    }
    let mut fluxes = LevelFluxes::default();
    sweep.fluxes(&mut SweepWork::new(), &mut fluxes);
    let heat_w_m2 = per_level(&on_layers(&earth.heating, &pressure_bar));
    let n = pressure_bar.len() - 1;
    let tolerance = TOLERANCE_SHARE * fluxes.outgoing;
    let surface_bar = pressure_bar[0];
    let mut checked = 0;
    for i in (1..=n).filter(|&i| profile.reaches_tropopause(pressure_bar[i], surface_bar)) {
        // Radiative equilibrium: each level's half-layers gain from the
        // infrared what the star heats them by.
        let above = if i < n {
            fluxes.middle[i]
        } else {
            fluxes.outgoing
        };
        let gain = fluxes.middle[i - 1] - above + heat_w_m2[i];
        assert!(
            gain.abs() < tolerance,
            "level {i} at {} bar: {gain} W/m² against {tolerance}",
            pressure_bar[i]
        );
        checked += 1;
    }
    assert!(checked > 0, "no level above the tropopause");
    let heated: f64 = heat_w_m2.iter().sum();
    assert!(heated > 0.0, "the Sun heats the air: {heated}");
}

#[test]
fn no_level_is_colder_than_the_adiabat() {
    let earth = earth();
    let (pressure_bar, adiabat) = column_temperatures(
        &earth.gases,
        EARTH_SURFACE_K,
        0.0,
        STANDARD_GRAVITY.0,
        Profile::CLIMATE,
    )
    .expect("Earth's adiabat");
    let rce = &earth.equilibrium;
    assert_eq!(adiabat.len(), rce.temperature_k.len());
    for (i, (t, a)) in rce.temperature_k.iter().zip(&adiabat).enumerate() {
        assert!(t >= a, "level {i}: {t} K under the adiabat's {a} K");
    }
    let (tropopause, _) = earth.profile.tropopause();
    for (p, a) in pressure_bar.iter().zip(&adiabat) {
        if *p <= tropopause.0 {
            let t = earth.profile.at(*p);
            assert!(t >= a - 1e-9, "{p} bar: {t} K under {a} K");
        }
    }
}

#[test]
fn earths_stratopause_is_rfmips_global_mean() {
    let t = settled().0.at(ONE_HPA_BAR);
    assert!(
        (t - RFMIP_GLOBAL_1_HPA_K).abs() <= STRATOPAUSE_WINDOW_K,
        "{t} K at 1 hPa against {RFMIP_GLOBAL_1_HPA_K} K"
    );
}

/// Earth's lower stratosphere is RFMIP's global mean at 0.1 bar, not the
/// U.S. Standard Atmosphere's 45° N profile (Wiki study 54 § 1).
#[test]
fn earths_lower_stratosphere_is_rfmips_global_mean() {
    let t = settled().0.at(LOWER_STRATOSPHERE_BAR);
    assert!(
        (t - RFMIP_GLOBAL_0_1_BAR_K).abs() <= LOWER_STRATOSPHERE_WINDOW_K,
        "{t} K at 0.1 bar against {RFMIP_GLOBAL_0_1_BAR_K} K"
    );
}

/// Definition: how far the alternating test moves each level, K, 1: well
/// over the solve's tolerance, well under a step's cap.
const ALTERNATION_K: f64 = 1.0;

/// A profile whose temperatures alternate from one level to the next is
/// out of balance, and its gains bring it back (#1505, Wiki study 107
/// § 3): against the profile it was made from, each level it warms gains
/// less and each one it cools gains more. A gain that averages its two
/// layers cancels the alternation: Titan then settled 1.2 K too cold, on
/// steps of 2.9 K and 0.3 K in turn.
#[test]
fn an_alternating_profile_is_out_of_balance() {
    let earth = earth();
    let mut column = Equilibrium::start(
        &earth.gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        earth.skin,
        STANDARD_GRAVITY,
        &earth.heating,
        Some(&earth.profile),
        Profile::CLIMATE,
    )
    .expect("Earth has air");
    let mut gain = Vec::new();
    gains(&column.fluxes(), &column.heat_w_m2, &mut gain);
    let level = gain.clone();
    let shift = |i: usize| {
        if i.is_multiple_of(2) {
            ALTERNATION_K
        } else {
            -ALTERNATION_K
        }
    };
    for i in 1..level.len() {
        let t = column.temperature_k[i] + shift(i);
        column.set_temperature(i, t);
    }
    gains(&column.fluxes(), &column.heat_w_m2, &mut gain);
    for i in 1..level.len() {
        let change = gain[i] - level[i];
        println!(
            "level {i} at {:.5} bar, {:+} K: {change:+.5} W/m²",
            column.pressure_bar[i],
            shift(i)
        );
        assert!(
            change * shift(i) < 0.0,
            "level {i} moved by {:+} K gains {change:+} W/m²",
            shift(i)
        );
    }
}

/// The cloud screen sends heat down to the air under it: at Earth's
/// converged temperatures and the same heating, every layer under the
/// screen gains more from the infrared with the screen
/// ([`Profile::CLIMATE`]) than under a clear sky ([`Profile::CLEAR`]), the
/// screen the only difference (Manabe & Wetherald 1967, Table 1, their
/// clouds black in the infrared; Wiki study 46 § 9).
///
/// The stable pocket the study's probe found under the screen is not
/// asserted: the screen adds 7.6 to 9.7 W/m² of infrared to each level
/// under it against a clear sky, but with its shade (1.3 to 1.8 W/m² less
/// sunlight per layer, 21 %) those levels stay net losers on the adiabat
/// (0.34 W/m² short at 0.816 bar after #877, 0.39 before), so the mean
/// Earth has no pocket (study 46 § 9, corrected 2026-12-01).
#[test]
fn the_cloud_screen_sends_heat_down_to_the_air_under_it() {
    let earth = earth();
    // Each sky's column at Earth's converged temperatures.
    let at_equilibrium = |sky: Profile| {
        let mut column = Equilibrium::start(
            &earth.gases,
            EARTH_OZONE_COLUMN,
            Kelvin(EARTH_SURFACE_K),
            earth.skin,
            STANDARD_GRAVITY,
            &earth.heating,
            None,
            sky,
        )
        .expect("Earth has air");
        for (i, &t) in earth.equilibrium.temperature_k.iter().enumerate() {
            column.set_temperature(i, t);
        }
        column
    };
    let (cloudy, clear) = (
        at_equilibrium(Profile::CLIMATE),
        at_equilibrium(Profile::CLEAR),
    );
    assert_eq!(clear.pressure_bar, cloudy.pressure_bar);
    let (with_screen, without) = (cloudy.fluxes(), clear.fluxes());
    // The infrared convergence of layer `j`, W/m².
    let gain = |f: &LevelFluxes, j: usize| (f.up[j] - f.down[j]) - (f.up[j + 1] - f.down[j + 1]);
    let screen_bar = CLOUD_TOP_SHARE * cloudy.pressure_bar[0];
    let under: Vec<usize> = (0..cloudy.pressure_bar.len() - 1)
        .filter(|&j| cloudy.pressure_bar[j + 1] > screen_bar)
        .collect();
    assert!(!under.is_empty(), "no layer under the screen");
    for j in under {
        let (screened, open) = (gain(&with_screen, j), gain(&without, j));
        println!(
            "layer {j} from {:.4} bar: {screened:.3} W/m² with the screen, {open:.3} without",
            cloudy.pressure_bar[j]
        );
        assert!(screened > open, "layer {j}: {screened} against {open}");
    }
}

#[test]
fn a_warm_start_takes_fewer_iterations() {
    let earth = earth();
    let again = solve_earth(Some(&earth.profile), MAX_ITERATIONS)
        .expect("Earth's warm start converges")
        .0
        .iterations;
    let cold = earth.equilibrium.iterations;
    println!("from the skin {cold}, warm {again}");
    assert!(again < cold, "{again} against {cold}");
}

#[test]
fn a_capped_solve_says_it_did_not_converge() {
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let skin = skin_temperature(EARTH_EQUILIBRIUM);
    let heating = earth_heating(&gases, skin);
    let solved = solve_held(
        &gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        skin,
        STANDARD_GRAVITY,
        &heating,
        None,
        Profile::CLIMATE,
        TOO_FEW_ITERATIONS,
    )
    .err();
    assert!(
        matches!(
            solved,
            Some(RceFailure::NotConverged { iterations: TOO_FEW_ITERATIONS, residual_w_m2 })
                if residual_w_m2 > 0.0
        ),
        "{solved:?}"
    );
}

/// A heating that is not a number never comes back as an equilibrium:
/// the levels it reaches cannot be balanced, so the solve runs to its
/// cap and says so.
#[test]
fn a_heating_that_is_not_a_number_does_not_converge() {
    let earth = earth();
    let mut heating = earth.heating.clone();
    let middle = heating.absorbed_w_m2.len() / 2;
    heating.absorbed_w_m2[middle] = f64::NAN;
    let solved = solve_held(
        &earth.gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        earth.skin,
        STANDARD_GRAVITY,
        &heating,
        None,
        Profile::CLIMATE,
        TOO_FEW_ITERATIONS,
    )
    .err();
    assert!(
        matches!(solved, Some(RceFailure::NotConverged { .. })),
        "{solved:?}"
    );
}

/// Definition: a surface pressure of pure nitrogen, bar, at which the
/// column's last step in ln p rounds to exactly zero, so that its top two
/// levels share a pressure (found by a scan of the grid's arithmetic).
const FLAT_TOP_N2_BAR: f64 = 0.562_341_325_190_349_5;

/// A column whose top two levels share a pressure has no profile: the
/// solve says so instead of panicking.
#[test]
fn a_column_with_a_flat_top_has_no_profile() {
    let gases = PartialPressures {
        n2: FLAT_TOP_N2_BAR,
        ..PartialPressures::default()
    };
    let solved = solve_held(
        &gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        skin_temperature(EARTH_EQUILIBRIUM),
        STANDARD_GRAVITY,
        &Heating::default(),
        None,
        Profile::CLIMATE,
        MAX_ITERATIONS,
    )
    .err();
    assert_eq!(solved, Some(RceFailure::LevelsNotFalling));
}

#[test]
fn no_air_no_profile() {
    let solved = solve_held(
        &PartialPressures::default(),
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        skin_temperature(EARTH_EQUILIBRIUM),
        STANDARD_GRAVITY,
        &Heating::default(),
        None,
        Profile::CLIMATE,
        MAX_ITERATIONS,
    )
    .err();
    assert_eq!(solved, Some(RceFailure::NoAir));
}

/// Definition: a tolerance, W/m², for the resolution's test.
const RESOLVED_TOLERANCE_W_M2: f64 = 0.02;

/// Definition: a Λ diagonal well above the floor, W/m²/K, and one under it.
const RESOLVED_LAMBDA_W_M2_K: [f64; 2] = [4.0, 1e-12];

#[test]
fn a_level_resolves_the_tolerance_over_its_floored_lambda() {
    let eps = resolved(RESOLVED_TOLERANCE_W_M2, &RESOLVED_LAMBDA_W_M2_K);
    assert_eq!(eps[0], RESOLVED_TOLERANCE_W_M2 / RESOLVED_LAMBDA_W_M2_K[0]);
    assert_eq!(eps[1], RESOLVED_TOLERANCE_W_M2 / LAMBDA_FLOOR_W_M2_K);
}
