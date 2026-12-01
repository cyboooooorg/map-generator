//! Tests of the upper atmosphere's radiative-convective equilibrium
//! ([`solve_rce`]) on Earth's column (Wiki study 46 §§ 2, 4 and 9): its
//! balance, its convective floor, its stratopause against the U.S.
//! Standard Atmosphere, the heat its cloud screen sends down, its
//! warm start, its failures.

use std::sync::OnceLock;

use super::*;
use crate::constants::{SOLAR_EFFECTIVE_TEMPERATURE, STANDARD_GRAVITY};
use crate::orbit::EARTH_EQUILIBRIUM;
use crate::radiation::albedo::{Underneath, upper_shortwave};
use crate::radiation::clouds::cloud_cover;
use crate::radiation::column::{CLOUD_TOP_SHARE, skin_profile, skin_temperature};
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::starlight::SOLAR_METALLICITY;
use crate::radiation::test_points::{
    EARTH_GROUND_ALBEDO, EARTH_Q, EARTH_SURFACE_K, earth_upper_air,
};
use crate::units::{Bar, Dex, Fraction};

/// Source: the U.S. Standard Atmosphere's temperature at 1 hPa, 270.6 K
/// (AFGL `afglus`, Anderson et al. 1986, AFGL-TR-86-0110, as Wiki study
/// 46 § 4 reads it).
const STANDARD_1_HPA_K: f64 = 270.6;

/// Definition: 1 hPa, in bar.
const ONE_HPA_BAR: f64 = 1e-3;

/// Calibration: how far, K, Earth's equilibrium may lie from
/// [`STANDARD_1_HPA_K`], 5 K: Wiki study 46 § 4 measured 270.65 K under a
/// clear sky and § 9 273.4 K with the cloud (the probe lit by the beam,
/// the code by diffuse light, +3.6 % of the heating above 0.22 bar); 5 K
/// is the study's own departure from the standard atmosphere in the lower
/// stratosphere, the least it found there.
const STRATOPAUSE_WINDOW_K: f64 = 5.0;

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
    equilibrium: Equilibrium,
    iterations: usize,
    profile: UpperProfile,
}

static EARTH: OnceLock<Earth> = OnceLock::new();

/// The heating of Earth's air under the Sun, on the skin column (the
/// first pass of the loop): [`upper_shortwave`]'s shares times
/// [`EARTH_Q`], over Earth's ground under the cover the climate's law
/// gives.
fn earth_heating(gases: &PartialPressures, skin: Kelvin) -> Heating {
    let upper = skin_profile(
        gases,
        Kelvin(EARTH_SURFACE_K),
        skin,
        STANDARD_GRAVITY,
        Profile::CLIMATE,
    )
    .expect("Earth's column reaches the skin");
    let below = Underneath {
        ground: Fraction::new(EARTH_GROUND_ALBEDO).expect("a share"),
        clouds: cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(gases.h2o)),
        deck: Fraction::new(0.0).expect("a share"),
    };
    let light = upper_shortwave(
        gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        below,
        &upper,
    );
    Heating {
        absorbed_w_m2: light.absorbed.iter().map(|a| a * EARTH_Q).collect(),
        pressure_bar: light.pressure_bar,
    }
}

fn earth() -> &'static Earth {
    EARTH.get_or_init(|| {
        let gases = earth_upper_air(EARTH_SURFACE_K);
        let skin = skin_temperature(EARTH_EQUILIBRIUM);
        let heating = earth_heating(&gases, skin);
        let mut equilibrium = Equilibrium::start(
            &gases,
            EARTH_OZONE_COLUMN,
            Kelvin(EARTH_SURFACE_K),
            skin,
            STANDARD_GRAVITY,
            &heating,
            None,
            Profile::CLIMATE,
        )
        .expect("Earth has air");
        let iterations = equilibrium
            .run(MAX_ITERATIONS)
            .expect("Earth's equilibrium converges");
        let profile = equilibrium.profile();
        println!(
            "Earth: {iterations} iterations; {:.2} K at 0.1 bar, {:.2} K at 0.01 bar, {:.2} K at \
             1 hPa (top level {:.3e} bar); tropopause {:?}, cold point {:?}",
            profile.at(0.1),
            profile.at(0.01),
            profile.at(ONE_HPA_BAR),
            equilibrium.pressure_bar.last().copied().unwrap_or(0.0),
            profile.tropopause(),
            profile.cold_point(),
        );
        Earth {
            gases,
            skin,
            heating,
            equilibrium,
            iterations,
            profile,
        }
    })
}

/// [`solve_rce_with`] on Earth's air, heating and climate column.
fn solve_earth(
    previous: Option<&UpperProfile>,
    max_iterations: usize,
) -> Result<(UpperProfile, usize), RceFailure> {
    let earth = earth();
    solve_rce_with(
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

#[test]
fn the_converged_profile_balances_its_heating() {
    let earth = earth();
    let rce = &earth.equilibrium;
    let fluxes = rce.fluxes();
    let n = rce.pressure_bar.len() - 1;
    let net = |i: usize| fluxes.up[i] - fluxes.down[i];
    let (tropopause, _) = earth.profile.tropopause();
    let tolerance = TOLERANCE_SHARE * fluxes.outgoing;
    let mut checked = 0;
    for i in (1..=n).filter(|&i| rce.pressure_bar[i] <= tropopause.0) {
        // Radiative equilibrium: each level's half-layers gain from the
        // infrared what the star heats them by.
        let infrared = if i < n {
            0.5 * (net(i - 1) - net(i + 1))
        } else {
            0.5 * (net(n - 1) - net(n)) + net(n) - fluxes.outgoing
        };
        let gain = infrared + rce.heat_w_m2[i];
        assert!(
            gain.abs() < tolerance,
            "level {i} at {} bar: {gain} W/m² against {tolerance}",
            rce.pressure_bar[i]
        );
        checked += 1;
    }
    assert!(checked > 0, "no level above the tropopause");
    let heated: f64 = rce.heat_w_m2.iter().sum();
    assert!(heated > 0.0, "the Sun heats the air: {heated}");
}

#[test]
fn no_level_is_colder_than_the_adiabat() {
    let earth = earth();
    let (_, adiabat) = column_temperatures(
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
    for (p, a) in rce.pressure_bar.iter().zip(&adiabat) {
        if *p <= tropopause.0 {
            let t = earth.profile.at(*p);
            assert!(t >= a - 1e-9, "{p} bar: {t} K under {a} K");
        }
    }
}

#[test]
fn earths_stratopause_is_the_standard_atmospheres() {
    let t = earth().profile.at(ONE_HPA_BAR);
    assert!(
        (t - STANDARD_1_HPA_K).abs() <= STRATOPAUSE_WINDOW_K,
        "{t} K at 1 hPa against {STANDARD_1_HPA_K} K"
    );
}

/// The cloud screen sends heat down to the air under it: at Earth's
/// converged temperatures and the same heating, every layer under the
/// screen gains more from the infrared with the screen
/// ([`Profile::CLIMATE`]) than under a clear sky ([`Profile::CLEAR`]), the
/// screen the only difference (Manabe & Wetherald 1967, Table 1, their
/// clouds black in the infrared; Wiki study 46 § 9).
///
/// The stable pocket the study's probe found under the screen is not
/// asserted: on the mean Earth the screen's shade on the sunlight
/// outweighs its back-radiation, +7.6 to 9.7 W/m² of infrared against
/// −1.4 to −1.8 W/m² of sunlight per layer under it, so the air there
/// stays on its adiabat (study 46 § 9, corrected 2026-12-01).
#[test]
fn the_cloud_screen_sends_heat_down_to_the_air_under_it() {
    let earth = earth();
    let cloudy = &earth.equilibrium;
    let mut clear = Equilibrium::start(
        &earth.gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        earth.skin,
        STANDARD_GRAVITY,
        &earth.heating,
        None,
        Profile::CLEAR,
    )
    .expect("Earth has air");
    assert_eq!(clear.pressure_bar, cloudy.pressure_bar);
    for (i, &t) in cloudy.temperature_k.iter().enumerate() {
        clear.set_temperature(i, t);
    }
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
    let (_, again) =
        solve_earth(Some(&earth.profile), MAX_ITERATIONS).expect("Earth's warm start converges");
    println!("from the skin {}, warm {again}", earth.iterations);
    assert!(
        again < earth.iterations,
        "{again} against {}",
        earth.iterations
    );
}

#[test]
fn a_capped_solve_says_it_did_not_converge() {
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let skin = skin_temperature(EARTH_EQUILIBRIUM);
    let heating = earth_heating(&gases, skin);
    let solved = solve_rce_with(
        &gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        skin,
        STANDARD_GRAVITY,
        &heating,
        None,
        Profile::CLIMATE,
        TOO_FEW_ITERATIONS,
    );
    assert!(
        matches!(
            solved,
            Err(RceFailure::NotConverged { iterations: TOO_FEW_ITERATIONS, residual_w_m2 })
                if residual_w_m2 > 0.0
        ),
        "{solved:?}"
    );
}

#[test]
fn no_air_no_profile() {
    let solved = solve_rce(
        &PartialPressures::default(),
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        skin_temperature(EARTH_EQUILIBRIUM),
        STANDARD_GRAVITY,
        &Heating::default(),
        None,
    );
    assert_eq!(solved, Err(RceFailure::NoAir));
}
