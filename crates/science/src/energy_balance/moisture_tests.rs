use super::*;
use crate::balance::EARTH_DRY_AIR;
use crate::constants::{DAY, STANDARD_ATMOSPHERE, STANDARD_GRAVITY};
use crate::energy_balance::annual::{AnnualIce, IceExtent};
use crate::energy_balance::diffusion::{D_E, EARTH_AIR, EARTH_SIDEREAL_DAY};
use crate::energy_balance::earth_tests::{
    EARTH_MEAN, EARTH_TILT, OCEAN, earth_annual, earth_year, fraction,
};
use crate::energy_balance::insolation::{
    AnnualInsolation, MODES, Seasons, integrate, legendre, legendre_integral, legendre_slope,
};
use crate::energy_balance::seasonal::{Columns, ZONAL_BANDS, ZONAL_EDGES, seasonal};
use crate::radiation::test_points::{EARTH_CO_ALBEDOS, EARTH_Q};
use crate::units::{Degree, Year};
use crate::water::{boiling_temperature, frost_temperature};

/// Definition: one bar of surface pressure, Pa.
const ONE_BAR: f64 = 1e5;

/// Definition: one standard atmosphere, Pa (CGPM 1954).
const ONE_ATM: f64 = 101_325.0;

/// Definition: millimetres of water a day per kg m⁻² s⁻¹ (1 kg m⁻² is
/// 1 mm of water; a day of 86 400 s).
const MM_PER_DAY: f64 = DAY.0;

/// Source: study 44 § 1's checks of `η` at 288 K (derived, against Siler,
/// Roe, Armour & Feldl 2018's "η ≈ 0.63 at 288 K"), as `(K, Pa, η)`:
/// 0.626 at 1000 hPa, 0.623 at 1013.25 hPa, and the table's 0.771 at
/// 0.5 bar.
const SILER_ETA: [(f64, f64, f64); 3] = [
    (288.0, ONE_BAR, 0.626),
    (288.0, ONE_ATM, 0.623),
    (288.0, 0.5 * ONE_BAR, 0.771),
];

/// Source: study 44 § 1's table, `η` = 0.455 and 0.143 at 288 K and 2 and
/// 10 bar (derived), as `(K, Pa, η)`: printed, not asserted (see
/// [`eta_matches_siler`]).
const SILER_ETA_DENSE: [(f64, f64, f64); 2] = [
    (288.0, 2.0 * ONE_BAR, 0.455),
    (288.0, 10.0 * ONE_BAR, 0.143),
];

/// Definition: the rounding of study 44's printed `η`, half its last
/// digit.
const ETA_ROUNDING: f64 = 0.0005;

/// Source: study 44 § 1's slope of `η` at a fixed `A` at 1 atm, `d ln η /
/// dT` (derived), as `(K, K⁻¹)`: 2.9 % K⁻¹ at 280 K, 2.1 % K⁻¹ at 288 K.
const ETA_SLOPES: [(f64, f64); 2] = [(280.0, 0.029), (288.0, 0.021)];

/// Definition: the rounding of the printed slopes, half their last digit,
/// K⁻¹.
const SLOPE_ROUNDING: f64 = 0.0005;

/// Source: the 1.4 to 3.4 % K⁻¹ of climate models near Earth (O'Gorman et
/// al. 2012, through study 44 § 1), K⁻¹.
const OGORMAN_SLOPES: (f64, f64) = (0.014, 0.034);

/// Definition: the half-step of the centred derivative, K.
const SLOPE_STEP: f64 = 0.01;

/// Definition: a surface past water's boiling point at 1 bar (373 K), K.
const PAST_BOILING: f64 = 400.0;

/// A row of study 44 § 3's table: the inputs and `(Φ_w °, σ_x, clamped,
/// capped)`.
struct HadleyCase {
    name: &'static str,
    pressure: f64,
    obliquity: f64,
    rotation: f64,
    year: f64,
    latitude: f64,
    sigma: f64,
    clamped: [bool; 4],
    capped: bool,
}

/// Definition: Earth's Julian year, days.
const EARTH_YEAR_DAYS: f64 = crate::constants::JULIAN_YEAR_DAYS;

/// Source: study 44 § 3's checks (derived, `precip_check.py` § 5): Earth,
/// Earth at a quarter, a sixteenth and twice its rotation, at 10 bar, and
/// the round Mars-like (0.006 bar, a 1.03 d rotation, 25°, a 687 d year)
/// and Venus-like (92 bar, 243 d, 3°, 225 d) inputs. Pressures in bar,
/// obliquities in degrees, rotations as a multiple of Earth's sidereal day
/// (or days, for the two planets: a negative entry), years in days.
fn hadley_cases() -> Vec<HadleyCase> {
    let earth_obliquity = Degree::from(EARTH_OBLIQUITY).0;
    let p_e = Bar::from(STANDARD_ATMOSPHERE).0;
    let none = [false; 4];
    vec![
        HadleyCase {
            name: "Earth",
            pressure: p_e,
            obliquity: earth_obliquity,
            rotation: 1.0,
            year: EARTH_YEAR_DAYS,
            latitude: 30.0,
            sigma: 0.300,
            clamped: none,
            capped: false,
        },
        HadleyCase {
            name: "Earth, Ω/4",
            pressure: p_e,
            obliquity: earth_obliquity,
            rotation: 4.0,
            year: EARTH_YEAR_DAYS,
            latitude: 55.2,
            sigma: 0.493,
            clamped: none,
            capped: false,
        },
        HadleyCase {
            name: "Earth, Ω/16",
            pressure: p_e,
            obliquity: earth_obliquity,
            rotation: 16.0,
            year: EARTH_YEAR_DAYS,
            latitude: 90.0,
            sigma: 0.600,
            clamped: none,
            capped: true,
        },
        HadleyCase {
            name: "Earth, 2Ω",
            pressure: p_e,
            obliquity: earth_obliquity,
            rotation: 0.5,
            year: EARTH_YEAR_DAYS,
            latitude: 30.0,
            sigma: 0.300,
            clamped: [false, false, true, false],
            capped: false,
        },
        HadleyCase {
            name: "Earth, 10 bar",
            pressure: 10.0,
            obliquity: earth_obliquity,
            rotation: 1.0,
            year: EARTH_YEAR_DAYS,
            latitude: 22.3,
            sigma: 0.227,
            clamped: none,
            capped: false,
        },
        HadleyCase {
            name: "Mars-like",
            pressure: 0.006,
            obliquity: 25.0,
            rotation: -1.03,
            year: 687.0,
            latitude: 36.5,
            sigma: 0.357,
            clamped: [true, false, false, false],
            capped: false,
        },
        HadleyCase {
            name: "Venus-like",
            pressure: 92.0,
            obliquity: 3.0,
            rotation: -243.0,
            year: 225.0,
            latitude: 54.4,
            sigma: 0.488,
            clamped: [true, true, true, false],
            capped: false,
        },
    ]
}

/// Definition: Earth's inputs give the anchor to rounding, rad.
const ANCHOR_ROUNDING: f64 = 1e-12;

/// Definition: the rounding of the table's latitudes, degrees.
const LATITUDE_ROUNDING: f64 = 0.05;

/// Definition: the rounding of the table's `σ_x`.
const SIGMA_ROUNDING: f64 = 0.0005;

/// Source: NCC81's observed annual zonal modes, `T₂ = −28.0`, `T₄ =
/// −3.5 °C` around 288 K (North, Cahalan & Coakley 1981; study 42 § 2),
/// the profile of study 44 § 2's Earth check, by Legendre mode.
const EARTH_MODES: [f64; 5] = [288.0, 0.0, -28.0, 0.0, -3.5];

/// Source: the annual ice edge of study 44's Earth check, `x_s = 0.893`
/// (study 42 § 4).
const EARTH_ICE_EDGE: f64 = 0.893;

/// Source: Earth's global annual absorbed sunlight of study 44 § 1,
/// 239.6 W m⁻² (derived), with the rounding of its last digit.
const EARTH_ABSORBED: (f64, f64) = (239.6, 0.05);

/// Source: study 44 § 1's `A_E`, 122.1 W m⁻², the global annual mean of
/// the available energy on Earth's profile.
const STUDY_AVAILABLE: f64 = 122.1;

/// Source: the latitudes of the bands of the table of study 44 § 2's
/// Earth check, degrees.
const EARTH_ROWS: [f64; 9] = [1.6, 8.0, 17.8, 21.2, 28.2, 39.7, 48.6, 66.4, 76.5];

/// Source: study 44 § 2's Earth check, `(E, E − P, P)` in mm a day at
/// [`EARTH_ROWS`] (derived, `precip_check.py` § 7).
const EARTH_TABLE: [(f64, f64, f64); 9] = [
    (4.13, -2.01, 6.14),
    (4.06, -0.12, 4.18),
    (3.78, 1.81, 1.97),
    (3.63, 1.64, 1.98),
    (3.25, 0.87, 2.38),
    (2.48, -0.22, 2.71),
    (1.84, -0.79, 2.63),
    (0.63, -1.16, 1.80),
    (0.38, -0.85, 1.22),
];

/// Source: Earth's global latent heat flux, 80.0 W m⁻² (Trenberth,
/// Fasullo & Kiehl 2009), the global mean of study 44's Earth check:
/// printed beside the law's.
const EARTH_LATENT: f64 = 80.0;

/// Source: NCC81's annual insolation, `S(x) = 1 + S₂ P₂(x)` with `S₂ =
/// −0.477` (North, Cahalan & Coakley 1981; study 42 § 4), the sunlight of
/// study 44's Earth check.
const NCC81_S2: f64 = -0.477;

/// Definition: this module's window for study 44 § 2's subtropical
/// minimum of `P`, "near 18–21°" (Source: the study), widened to the
/// band centres around it, 17.8° and 21.2° (bands of `2/36` in `x`),
/// degrees: the window holds those two centres and no other.
const SUBTROPICAL_MINIMUM: (f64, f64) = (17.0, 22.0);

/// Definition: this module's window for study 44 § 2's storm-track
/// maximum of `P`, "near 40°" (Source: the study), widened to hold the
/// band centre at 39.7° and not its neighbours at 35.7° and 44.0°,
/// degrees.
const STORM_TRACK_MAXIMUM: (f64, f64) = (37.0, 43.0);

/// Definition: the windows searched for the subtropical minimum and the
/// storm-track maximum of `P`, band-centre latitudes, degrees: the
/// tropics and subtropics short of the storm track, and the mid-latitudes.
const SUBTROPICS: (f64, f64) = (0.0, 35.0);

/// Definition: see [`SUBTROPICS`].
const MID_LATITUDES: (f64, f64) = (30.0, 60.0);

/// Definition: the temperature of study 44's conversion of a latent flux
/// to mm a day, `L(288 K)` (§ 1: 80 W m⁻² is 2.80 mm a day), K.
const STUDY_CONVERSION: f64 = 288.0;

/// Source: the edges where `E − P` changes sign in study 44 § 2's Earth
/// check, 9.6° and 37.7° north: the edges `x = 3/18` and `11/18`, as edge
/// indices from the south pole.
const EARTH_SIGN_EDGES: [usize; 2] = [21, 29];

/// Definition: conservation holds to rounding, relative to `⟨E⟩`.
const CONSERVED: f64 = 1e-12;

/// Definition: an energy-flux equator on the equator, to rounding.
const ON_EQUATOR: f64 = 1e-9;

/// Definition: a surface share of the light low enough for the cap to
/// bind on Earth (it binds under 0.235, study 44 § 1).
const DIM_SURFACE: f64 = 0.1;

/// Definition: the cap holds to rounding, relative.
const CAP_ROUNDING: f64 = 1e-9;

/// Definition: a planet warmest at its south pole, `T̄ = 288 − 20 x`.
const SOUTH_WARM_MODES: [f64; 2] = [288.0, -20.0];

/// Definition: a snowball's profile, `T̄ = 240 − 20 P₂`.
const SNOWBALL_MODES: [f64; 3] = [240.0, 0.0, -20.0];

/// Source: study 44's Hadley edge on Earth, 30°.
const EARTH_HADLEY: f64 = 30.0;

/// Definition: the rounding of Trenberth, Fasullo & Kiehl 2009's printed
/// value, half its last digit, W m⁻²: their text gives it to one decimal,
/// "the global value assigned is 80.0 W m⁻² (2.76 mm/day)" (author
/// manuscript p. 18–19, quoted by study 44 § 1), the value
/// [`AVAILABLE_SHARE`] is fitted to ([`EARTH_LATENT`]); their Fig. 1
/// rounds it to 80.
const LATENT_ROUNDING: f64 = 0.05;

fn degrees(value: f64) -> Radian {
    Radian::from(Degree(value))
}

/// The band whose centre is at `latitude`, degrees.
fn band_at(latitude: f64) -> usize {
    let x = degrees(latitude).0.sin();
    ((x + 1.0) / BAND - 0.5).round() as usize
}

/// `T̄` of Legendre `modes` at `x`.
fn mean_at(modes: &[f64], x: f64) -> f64 {
    modes
        .iter()
        .enumerate()
        .map(|(n, c)| c * legendre(n, x))
        .sum()
}

/// The annual absorbed sunlight of study 44's Earth check: `Q S(x) a(x)`
/// with NCC81's two-mode `S` ([`NCC81_S2`]), the co-albedo stepping at
/// `x_s = 0.893`, per band.
fn earth_absorbed() -> Vec<f64> {
    let s = |x: f64| 1.0 + NCC81_S2 * legendre(2, x);
    let breaks = [-EARTH_ICE_EDGE, EARTH_ICE_EDGE];
    let a = |x: f64| {
        if x.abs() > EARTH_ICE_EDGE {
            EARTH_CO_ALBEDOS.1
        } else {
            EARTH_CO_ALBEDOS.0
        }
    };
    (0..ZONAL_BANDS)
        .map(|b| {
            let low = -1.0 + b as f64 * BAND;
            integrate(|x| EARTH_Q * s(x) * a(x), low, low + BAND, &breaks) / BAND
        })
        .collect()
}

/// A hand-built profile, every step the same, land = sea = the band mean
/// of `T̄ = Σ modes Pₙ`, its edges and transport (`D_E`) analytic, and the
/// absorbed sunlight `absorbed`.
fn profile_of(modes: &[f64], absorbed: &[f64]) -> Profile {
    assert!(modes.len() <= MODES);
    let bands: Vec<[Kelvin; SEASON_STEPS]> = (0..ZONAL_BANDS)
        .map(|b| {
            let low = -1.0 + b as f64 * BAND;
            let t: f64 = modes
                .iter()
                .enumerate()
                .map(|(n, c)| c * legendre_integral(n, low, low + BAND) / BAND)
                .sum();
            [Kelvin(t); SEASON_STEPS]
        })
        .collect();
    let edges: Vec<f64> = (0..ZONAL_EDGES).map(|e| -1.0 + e as f64 * BAND).collect();
    Profile {
        land: bands.clone(),
        sea: bands,
        edge_mean: edges
            .iter()
            .map(|&x| [Kelvin(mean_at(modes, x)); SEASON_STEPS])
            .collect(),
        edge_flux: edges
            .iter()
            .map(|&x| {
                let slope: f64 = modes
                    .iter()
                    .enumerate()
                    .map(|(n, c)| c * legendre_slope(n, x))
                    .sum();
                [WattPerSquareMetre(-D_E.0 * slope); SEASON_STEPS]
            })
            .collect(),
        modes: [std::array::from_fn(|n| modes.get(n).copied().unwrap_or(0.0)); SEASON_STEPS],
        absorbed: absorbed
            .iter()
            .map(|&a| [WattPerSquareMetre(a); SEASON_STEPS])
            .collect(),
    }
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = values.fold((0.0, 0usize), |(s, n), v| (s + v, n + 1));
    sum / n as f64
}

/// Definition: no ocean transport, the model of study 44.
const NO_OCEAN: [WattPerSquareMetre; ZONAL_EDGES] = [WattPerSquareMetre(0.0); ZONAL_EDGES];

/// The inputs of study 44's Earth check on `profile`, 1 atm of Earth's
/// dry air, `Φ_w = 30°`, the whole light at the surface, no ocean
/// transport.
fn inputs(profile: &Profile, available_share: f64) -> WaterInputs<'_> {
    WaterInputs {
        profile,
        ocean: fraction(OCEAN),
        air: &EARTH_DRY_AIR,
        pressure: Pascal(ONE_ATM),
        available_share: fraction(available_share),
        surface_light: fraction(1.0),
        insolation: WattPerSquareMetre(EARTH_Q),
        hadley: degrees(EARTH_HADLEY),
        ocean_transport: &NO_OCEAN,
        transfer_velocity: f64::INFINITY,
    }
}

/// The band-mean `T̄` of `profile` at band `b` and step `s`.
fn band_mean(profile: &Profile, b: usize, s: usize) -> f64 {
    (1.0 - OCEAN) * profile.land[b][s].0 + OCEAN * profile.sea[b][s].0
}

/// The global annual `L⟨E⟩` of `water` on `profile`, W m⁻².
fn global_latent(profile: &Profile, water: &Water) -> f64 {
    mean((0..ZONAL_BANDS).flat_map(|b| {
        (0..SEASON_STEPS)
            .map(move |s| latent_heat(Kelvin(band_mean(profile, b, s))) * water.evaporation[b][s].0)
    }))
}

/// Earth's seasonal profile of the energy balance's tests: Earth's law
/// inputs, a circular orbit at 23.44°, the edge at 288 K, the sea at 0.7.
fn earth_profile() -> Profile {
    let annual = earth_annual(0.0);
    let obliquity = degrees(EARTH_TILT);
    let ins = AnnualInsolation::new(obliquity);
    let mean = Kelvin(EARTH_MEAN);
    seasonal(
        &annual,
        &ins,
        &AnnualIce {
            sheets: earth_extent(),
            line: earth_extent().edge,
        },
        &Seasons::new(obliquity, fraction(0.0), Radian(0.0)),
        &[EARTH_Q],
        fraction(OCEAN),
        Columns::of(&EARTH_AIR, STANDARD_GRAVITY, mean),
        mean,
        earth_year(),
    )
}

/// The annual ice of [`earth_profile`]: Earth's law inputs, the edge at
/// 288 K.
fn earth_extent() -> IceExtent {
    earth_annual(0.0).extent(
        Kelvin(EARTH_MEAN),
        &AnnualInsolation::new(degrees(EARTH_TILT)),
    )
}

/// Asserts the step-by-step conservation of `water`: the area mean of
/// `net` is zero to [`CONSERVED`] of `⟨E⟩`, and `E + net ≥ 0`.
fn assert_conserves(water: &Water) {
    for s in 0..SEASON_STEPS {
        let net = mean((0..ZONAL_BANDS).map(|b| water.net[b][s].0));
        let e = mean((0..ZONAL_BANDS).map(|b| water.evaporation[b][s].0));
        assert!(
            net.abs() <= CONSERVED * e,
            "step {s}: ⟨P − E⟩ {net} against ⟨E⟩ {e}"
        );
        for b in 0..ZONAL_BANDS {
            let p = water.evaporation[b][s].0 + water.net[b][s].0;
            assert!(p >= 0.0, "band {b} step {s}: P = {p}");
        }
    }
}

fn assert_finite(water: &Water) {
    for b in 0..ZONAL_BANDS {
        for s in 0..SEASON_STEPS {
            let values = [
                water.evaporation[b][s].0,
                water.net[b][s].0,
                water.efficiency[b][s],
                water.available[b][s].0,
            ];
            assert!(
                values.iter().all(|v| v.is_finite()),
                "band {b} step {s}: {values:?}"
            );
        }
    }
    assert!(water.flux_equator.iter().all(|x| x.is_finite()));
}

fn assert_eta((t, p, expected): (f64, f64, f64)) {
    let eta = evaporation_efficiency(Kelvin(t), Pascal(p), &EARTH_DRY_AIR).expect("an η");
    assert!(
        (eta - expected).abs() <= ETA_ROUNDING,
        "η({t} K, {p} Pa) = {eta}, study 44 {expected}"
    );
}

/// `η` reproduces study 44's checks of Siler et al.'s Penman share. The
/// 2 and 10 bar rows are printed beside the study's values, not asserted:
/// the study's script read air with argon (`M` = 28.97 g mol⁻¹, `c_p` ≈
/// 1004 J kg⁻¹ K⁻¹, giving 0.45512 and 0.14283), the engine reads
/// `EARTH_DRY_AIR` (0.45445 and 0.14250), half a unit of the last digit
/// apart: a convention of the study's air, not of the law.
#[test]
fn eta_matches_siler() {
    SILER_ETA.into_iter().for_each(assert_eta);
    for (t, p, study) in SILER_ETA_DENSE {
        let eta = evaporation_efficiency(Kelvin(t), Pascal(p), &EARTH_DRY_AIR).expect("an η");
        println!("η({t} K, {p} Pa) = {eta:.5}, study 44 (air with argon) {study}");
    }
}

/// `η`'s slope at 1 atm is study 44's, inside O'Gorman et al.'s range.
#[test]
fn eta_slope_inside_ogorman() {
    let eta =
        |t: f64| evaporation_efficiency(Kelvin(t), Pascal(ONE_ATM), &EARTH_DRY_AIR).expect("an η");
    for (t, expected) in ETA_SLOPES {
        let slope = (eta(t + SLOPE_STEP).ln() - eta(t - SLOPE_STEP).ln()) / (2.0 * SLOPE_STEP);
        assert!(
            (slope - expected).abs() <= SLOPE_ROUNDING,
            "d ln η/dT at {t} K = {slope}, study 44 {expected}"
        );
        assert!(slope > OGORMAN_SLOPES.0 && slope < OGORMAN_SLOPES.1);
    }
}

/// No Penman share where water cannot stay liquid at the surface.
#[test]
fn no_eta_past_boiling() {
    assert_eq!(
        evaporation_efficiency(Kelvin(PAST_BOILING), Pascal(ONE_BAR), &EARTH_DRY_AIR),
        None
    );
}

/// Source: water's normal boiling point, 373.124 K at 101 325 Pa (IAPWS
/// SR1-86(1992), Table 1 of the saturation line), K.
const NORMAL_BOILING: f64 = 373.124;

/// Source: the slope of water's saturation curve at its normal boiling
/// point, `dp/dT` = 3.6166 kPa K⁻¹ (IAPWS-95 saturation tables, Wagner &
/// Pruss 2002), Pa K⁻¹.
const BOILING_SLOPE: f64 = 3616.6;

/// Source: `c_p` of the model's Earth dry air at the normal boiling
/// point, 1016.9 J kg⁻¹ K⁻¹: its gases' molar heat capacities (NIST
/// Shomate fits, `docs/science/gas-heat-capacity.md`) weighted by their
/// mole fractions, over the mean molar mass, at 373.124 K.
const BOILING_CP: f64 = 1016.9;

/// Definition: the gap allowed between the engine's `η_e` at 1 atm and
/// the hand value from the IAPWS figures above, 1e-3: the engine reads
/// `α`, `L` and `T_b` off its own IAPWS curve (`L` in its ideal-vapour
/// Clausius–Clapeyron form, as the hand value), so the two differ by the
/// rounding of the printed figures (about 1e-6 on `η`); 1e-3 also covers
/// the gap between the model's `c_p` and measured air's (about 1010 J
/// kg⁻¹ K⁻¹ at 100 °C, under 1e-4 on `η`).
const EDGE_HAND: f64 = 1e-3;

/// Definition: 100 bar of surface pressure, Pa.
const HUNDRED_BAR: f64 = 1e7;

/// Definition: a surface pressure under water's triple point, on the
/// frost branch of the edge, Pa.
const FROST_PRESSURE: f64 = 300.0;

/// Definition: a step below the edge temperature small enough to read
/// the limit, K.
const JUST_BELOW: f64 = 1e-6;

/// Definition: the gap allowed between `η` just below `T_e` and `η_e`,
/// past the change of `η` over [`JUST_BELOW`].
const CONTINUITY: f64 = 1e-6;

/// The Penman share at the edge `e_s = p_s` matches its closed form at
/// the normal boiling point (`q* = 1`: `η_e = 1/(1 + c_p/(α L))`, `α =
/// (dp/dT)/p`, `L = α R_v T_b²`, Clausius–Clapeyron), is the limit of `η`
/// from below on the boiling and the frost branch, is under 1, and has
/// no value for a pressure that is not finite.
#[test]
fn eta_at_the_edge_is_the_limit_of_eta() {
    let alpha = BOILING_SLOPE / ONE_ATM;
    let latent = alpha * MOLAR_GAS_CONSTANT / H2O_MOLAR_MASS * NORMAL_BOILING * NORMAL_BOILING;
    let hand = 1.0 / (1.0 + BOILING_CP / (alpha * latent));
    let at_one_atm =
        evaporation_efficiency_at_edge(Pascal(ONE_ATM), &EARTH_DRY_AIR).expect("an edge");
    assert!(
        (at_one_atm - hand).abs() <= EDGE_HAND,
        "η_e(1 atm) = {at_one_atm} against {hand}"
    );
    let boiling = |p: f64| boiling_temperature(Pascal(p)).expect("a boiling point").0;
    let frost = |p: f64| frost_temperature(Pascal(p)).expect("a frost point").0;
    for (p, t_e) in [
        (ONE_ATM, boiling(ONE_ATM)),
        (HUNDRED_BAR, boiling(HUNDRED_BAR)),
        (FROST_PRESSURE, frost(FROST_PRESSURE)),
    ] {
        let edge = evaporation_efficiency_at_edge(Pascal(p), &EARTH_DRY_AIR).expect("an edge");
        assert!(edge < 1.0, "η_e({p} Pa) = {edge}");
        let below = evaporation_efficiency(Kelvin(t_e - JUST_BELOW), Pascal(p), &EARTH_DRY_AIR)
            .expect("an η below the edge");
        assert!(
            (below - edge).abs() <= CONTINUITY,
            "{below} against {edge} at {p} Pa"
        );
    }
    assert_eq!(
        evaporation_efficiency_at_edge(Pascal(f64::NAN), &EARTH_DRY_AIR),
        None
    );
}

/// The factor a pressure-clamped latitude takes from clamping in bar
/// rather than in units of `p_E` (study 44's table): the clamped ratio
/// is `1 bar / 1 atm` times the table's, so the latitude is
/// `(1 bar / 1 atm)^−0.13` times it. Definition: a unit conversion.
fn bar_clamp_shift() -> f64 {
    (Pascal::from(Bar(1.0)).0 / EARTH_SURFACE_PRESSURE.0).powf(PRESSURE_EXPONENT)
}

/// Checks `case` against the law; a pressure-clamped row is carried back
/// to the table's clamp in units of `p_E` ([`bar_clamp_shift`]).
fn assert_hadley(case: &HadleyCase) {
    let rotation = if case.rotation > 0.0 {
        Second(case.rotation * EARTH_SIDEREAL_DAY.0)
    } else {
        Second(-case.rotation * DAY.0)
    };
    let edge = hadley_edge(
        Bar(case.pressure),
        degrees(case.obliquity),
        rotation,
        Second(case.year * DAY.0),
    );
    let shift = if case.clamped[0] {
        bar_clamp_shift()
    } else {
        1.0
    };
    let table = Radian(edge.latitude.0 / shift);
    let latitude = Degree::from(table).0;
    let sigma = WIDTH_PER_SINE * table.0.sin();
    assert!(
        (latitude - case.latitude).abs() <= LATITUDE_ROUNDING,
        "{}: Φ_w {latitude}°, study 44 {}°",
        case.name,
        case.latitude
    );
    assert!(
        (sigma - case.sigma).abs() <= SIGMA_ROUNDING,
        "{}: σ_x {sigma}, study 44 {}",
        case.name,
        case.sigma
    );
    assert_eq!(edge.capped, case.capped, "{}", case.name);
    if !case.capped {
        assert_eq!(edge.clamped, case.clamped, "{}", case.name);
    }
}

/// The width law reproduces study 44 § 3's table (its pressure-clamped
/// rows carried to the clamp in bar).
#[test]
fn hadley_edge_cases() {
    hadley_cases().iter().for_each(assert_hadley);
    // Earth's own values give the anchor exactly.
    let earth = hadley_edge(
        Bar::from(STANDARD_ATMOSPHERE),
        EARTH_OBLIQUITY,
        EARTH_SIDEREAL_DAY,
        Second::from(Year(1.0)),
    );
    assert!((earth.latitude.0 - EARTH_HADLEY_EDGE.0).abs() < ANCHOR_ROUNDING);
}

/// Study 44 § 2's Earth check, on its own inputs (NCC81's observed
/// profile and two-mode sunlight, 1 atm, `σ_x` 0.3, `A_E` 122.1 W m⁻²):
/// the structural statements, which do not depend on the discretisation
/// of the study's script. Its table is printed, not asserted: the script
/// is lost. With `E` converted to mm a day at one `L(288 K)`, as the
/// study did, the law's rows match it within 0.017 mm a day, except
/// `E − P` and `P` at 66.4° (−1.218 and 1.841) and `P` at 76.5° (1.240):
/// below the triple point `h` takes `L_v`, where the study's lost script
/// likely took sublimation's (within 0.014 of the table then). The engine
/// keeps the mass flux at the local `L`: sublimation over ice, 1.149
/// times `L(288 K)` at 66.4° and 76.5°, so `E` is 13 % lower there from
/// that alone, 14 and 15 % below the table with the rows' own gap.
#[test]
fn earth_check_table() {
    let absorbed = earth_absorbed();
    let global = mean(absorbed.iter().copied());
    assert!(
        (global - EARTH_ABSORBED.0).abs() <= EARTH_ABSORBED.1,
        "absorbed {global} W m⁻², study 44 {}",
        EARTH_ABSORBED.0
    );
    let profile = profile_of(&EARTH_MODES, &absorbed);
    let water = water_cycle(&inputs(&profile, STUDY_AVAILABLE / global)).expect("a water cycle");
    let e = |b: usize| water.evaporation[b][0].0;
    let p = |b: usize| e(b) + water.net[b][0].0;

    let study_l = latent_heat(Kelvin(STUDY_CONVERSION));
    for (latitude, row) in EARTH_ROWS.into_iter().zip(EARTH_TABLE) {
        let b = band_at(latitude);
        let l = latent_heat(Kelvin(band_mean(&profile, b, 0))) / study_l * MM_PER_DAY;
        println!(
            "{latitude}°: E {:.3}, E − P {:.3}, P {:.3} mm a day at L(288 K); study 44 {row:?}",
            l * e(b),
            -l * water.net[b][0].0,
            l * p(b)
        );
    }

    // L⟨E⟩ is printed, not asserted: `A_E` = 122.1 W m⁻² was fitted to
    // 80.0 W m⁻² under the study's air (with argon, `η` 0.2 % higher),
    // which gives 80.015; on `EARTH_DRY_AIR` the same `A_E` gives 79.945,
    // 0.005 under the one-decimal rounding. The engine's own fit on its
    // air is `available_share_gives_earth_80`.
    let latent = global_latent(&profile, &water);
    println!(
        "L⟨E⟩ {latent:.3} W m⁻²; study 44 (air with argon) {}",
        EARTH_LATENT
    );
    assert_conserves(&water);
    // E − P changes sign at the edges of study 44, in each hemisphere.
    let e_minus_p: Vec<f64> = (0..ZONAL_BANDS).map(|b| -water.net[b][0].0).collect();
    let north: Vec<usize> = (ZONAL_BANDS / 2 + 1..ZONAL_BANDS)
        .filter(|&b| e_minus_p[b - 1].signum() != e_minus_p[b].signum())
        .collect();
    assert_eq!(north, EARTH_SIGN_EDGES);
    let south: Vec<usize> = (1..ZONAL_BANDS / 2)
        .filter(|&b| e_minus_p[b - 1].signum() != e_minus_p[b].signum())
        .map(|b| ZONAL_BANDS - b)
        .rev()
        .collect();
    assert_eq!(south, EARTH_SIGN_EDGES);
    // The subtropical minimum and the storm-track maximum of P.
    let latitude = |b: usize| Degree::from(Radian((-1.0 + (b as f64 + 0.5) * BAND).asin())).0;
    let within = |(low, high): (f64, f64)| {
        (ZONAL_BANDS / 2..ZONAL_BANDS).filter(move |&b| latitude(b) >= low && latitude(b) <= high)
    };
    let driest = within(SUBTROPICS)
        .min_by(|&a, &b| p(a).total_cmp(&p(b)))
        .expect("a subtropical band");
    let wettest = within(MID_LATITUDES)
        .max_by(|&a, &b| p(a).total_cmp(&p(b)))
        .expect("a mid-latitude band");
    let inside = |b: usize, (low, high): (f64, f64)| latitude(b) >= low && latitude(b) <= high;
    assert!(
        inside(driest, SUBTROPICAL_MINIMUM),
        "subtropical minimum at {}°",
        latitude(driest)
    );
    assert!(
        inside(wettest, STORM_TRACK_MAXIMUM),
        "storm-track maximum at {}°",
        latitude(wettest)
    );
    assert_eq!(water.clamped, 0);
    assert!((0..ZONAL_BANDS).all(|b| p(b) > 0.0));
    assert!(water.flux_equator.iter().all(|x| x.abs() < ON_EQUATOR));
}

/// A dim surface caps the evaporation at `surface_light × insolation`
/// before the clamp; the transport is untouched.
#[test]
fn cap_scales_evaporation() {
    let profile = earth_profile();
    let bright = water_cycle(&inputs(&profile, AVAILABLE_SHARE.get())).expect("a water cycle");
    let dim_inputs = WaterInputs {
        surface_light: fraction(DIM_SURFACE),
        ..inputs(&profile, AVAILABLE_SHARE.get())
    };
    let dim = water_cycle(&dim_inputs).expect("a water cycle");
    assert!(dim.capped && !bright.capped);
    assert_eq!(dim.net, bright.net);
    // Where the clamp did not raise it, every E is scaled by one ratio,
    // the one that brings the uncapped L⟨E⟩ to the cap.
    let ratio = (DIM_SURFACE * EARTH_Q) / global_latent(&profile, &bright);
    for b in 0..ZONAL_BANDS {
        for s in 0..SEASON_STEPS {
            let (e, raised) = (dim.evaporation[b][s].0, -dim.net[b][s].0);
            let scaled = ratio * bright.evaporation[b][s].0;
            if scaled + dim.net[b][s].0 >= 0.0 {
                assert!(
                    (e - scaled).abs() <= CAP_ROUNDING * scaled,
                    "band {b} step {s}: {e} against {scaled}"
                );
            } else {
                assert_eq!(e, raised, "band {b} step {s}: clamped");
            }
        }
    }
    assert_conserves(&dim);
}

/// Definition: `h_T` read at the boiling point agrees with `1.06 h` just
/// below it, relative: the boiling point found to 1e-9 K by both
/// bisections, `dh/dT` about 0.06 `h` per kelvin there, with a margin.
const BOILING_TOP_ROUNDING: f64 = 1e-6;

/// Definition: a step below the boiling point where `h` is read, K.
const BELOW_BOILING: f64 = 1e-9;

/// Earth's profile warmed by one offset, so that at 1 atm the boiling
/// point lies between the means of bands 16 and 17 (and 19 and 18): the
/// two equatorial bands, the equator's edge and `x₀ = 0` are past it.
/// Returns the modes, the boiling point and the hot bands.
fn boiling_equator() -> ([f64; MODES], f64, [usize; 2]) {
    let boiling = boiling_temperature(Pascal(ONE_ATM))
        .expect("water boils at 1 atm")
        .0;
    let base = profile_of(&EARTH_MODES, &earth_absorbed());
    let hot = [ZONAL_BANDS / 2 - 1, ZONAL_BANDS / 2];
    let between = 0.5 * (base.land[hot[0] - 1][0].0 + base.land[hot[0]][0].0);
    let mut modes = [0.0; MODES];
    modes[..EARTH_MODES.len()].copy_from_slice(&EARTH_MODES);
    modes[0] += boiling - between;
    (modes, boiling, hot)
}

/// A band past boiling evaporates nothing and carries no water, and the
/// step still balances (Review Focus 1). The profile is hot throughout
/// (modes, edges and bands alike) with `T̄(x₀)` past boiling, so `h_T` is
/// read at the boiling point of `p_s`: `1.06 h` just below it.
#[test]
fn boiling_band_evaporates_nothing() {
    let (modes, boiling, hot) = boiling_equator();
    let profile = profile_of(&modes, &earth_absorbed());
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let step = transport(&inputs, 0);
    let t0 = mean_at(&modes, step.x0);
    assert!(t0 > boiling, "T̄(x₀) {t0} K, boiling {boiling} K");
    assert!(Saturation::at(Kelvin(t0), inputs.pressure, inputs.air).is_none());
    let below = Kelvin(boiling - BELOW_BOILING);
    let expected = HADLEY_TOP
        * Saturation::at(below, inputs.pressure, inputs.air)
            .expect("liquid below boiling")
            .energy(below);
    assert!(
        (step.top - expected).abs() <= BOILING_TOP_ROUNDING * expected,
        "h_T {} against {expected}",
        step.top
    );
    assert!(step.edges[ZONAL_BANDS / 2].is_none());
    for (e, edge) in step.edges.iter().enumerate() {
        let Some(edge) = edge else { continue };
        assert!(step.top - edge.h > 0.0, "edge {e}");
    }
    let water = water_cycle(&inputs).expect("a water cycle");
    assert_finite(&water);
    for b in hot {
        assert!(band_mean(&profile, b, 0) > boiling, "band {b}");
        for s in 0..SEASON_STEPS {
            assert_eq!(water.evaporation[b][s].0, 0.0);
            assert_eq!(water.efficiency[b][s], 0.0);
        }
    }
    assert!(
        (0..ZONAL_BANDS)
            .filter(|b| !hot.contains(b))
            .all(|b| water.evaporation[b][0].0 > 0.0)
    );
    assert_conserves(&water);
}

/// With the flux northward everywhere, the energy-flux equator is the
/// south pole and the Hadley branch's stability stays positive (Review
/// Focus 2).
#[test]
fn polar_flux_equator_keeps_positive_stability() {
    let profile = profile_of(&SOUTH_WARM_MODES, &earth_absorbed());
    assert!((1..ZONAL_EDGES - 1).all(|e| profile.edge_flux[e][0].0 > 0.0));
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let water = water_cycle(&inputs).expect("a water cycle");
    assert!(water.flux_equator.iter().all(|&x| x == -1.0));
    let step = transport(&inputs, 0);
    for (e, edge) in step.edges.iter().enumerate() {
        let edge = edge.as_ref().expect("no edge boils");
        assert!(
            step.top - edge.h > 0.0,
            "edge {e}: h_T {} h {}",
            step.top,
            edge.h
        );
    }
    assert_finite(&water);
    assert_conserves(&water);
}

/// A snowball runs on the ice curve: finite, positive evaporation and no
/// negative rain (Review Focus 3).
#[test]
fn snowball_runs_on_the_ice_curve() {
    let profile = profile_of(&SNOWBALL_MODES, &earth_absorbed());
    let water = water_cycle(&inputs(&profile, AVAILABLE_SHARE.get())).expect("a water cycle");
    assert_finite(&water);
    for b in 0..ZONAL_BANDS {
        assert!(water.evaporation[b][0].0 > 0.0, "band {b}");
    }
    assert_conserves(&water);
}

/// Study 44's inputs on `profile` with Earth's `F_O` (`ocean`).
fn with_ocean<'a>(profile: &'a Profile, ocean: &'a [WattPerSquareMetre]) -> WaterInputs<'a> {
    WaterInputs {
        ocean_transport: ocean,
        transfer_velocity: TRANSFER_VELOCITY,
        ..inputs(profile, AVAILABLE_SHARE.get())
    }
}

/// [`AVAILABLE_SHARE`] gives Earth's 80 W m⁻² of latent heat in the model
/// that runs, with Earth's ocean transport, where the study's own share
/// (122.1 / 239.6, 0.510) does not (81.6, without it); on that seasonal
/// profile every step's `P − E` integrates to zero and no rain is
/// negative.
#[test]
fn available_share_gives_earth_80() {
    let profile = earth_profile();
    let ocean = earth_ocean(&profile, earth_extent().edge);
    let water = water_cycle(&with_ocean(&profile, &ocean)).expect("a water cycle");
    let latent = global_latent(&profile, &water);
    assert!(
        (latent - EARTH_LATENT).abs() <= LATENT_ROUNDING,
        "L⟨E⟩ {latent} W m⁻²"
    );
    let study =
        water_cycle(&inputs(&profile, STUDY_AVAILABLE / EARTH_ABSORBED.0)).expect("a water cycle");
    let study_latent = global_latent(&profile, &study);
    assert!(
        (study_latent - EARTH_LATENT).abs() > LATENT_ROUNDING,
        "the study's share gives L⟨E⟩ {study_latent} W m⁻²"
    );
    // The page states the bound never acts on Earth ("Where it enters").
    assert_eq!(water.bounded, 0);
    println!("L⟨E⟩ {latent:.3} W m⁻², limited {}", water.limited);
    // The limit binds on Earth (study 51 § 6.2).
    assert!(water.limited > 0);
    assert_conserves(&water);
    assert_finite(&water);
}

/// An infinite transfer velocity is a model without the limit: the Penman
/// share, bit for bit, and no band-step is limited.
#[test]
fn an_infinite_velocity_leaves_the_penman_share() {
    let profile = earth_profile();
    let ocean = earth_ocean(&profile, earth_extent().edge);
    let water = water_cycle(&WaterInputs {
        transfer_velocity: f64::INFINITY,
        ..with_ocean(&profile, &ocean)
    })
    .expect("a water cycle");
    assert_eq!(water.limited, 0);
    assert_finite(&water);
    for b in 0..ZONAL_BANDS {
        for s in 0..SEASON_STEPS {
            let t = Kelvin(band_mean(&profile, b, s));
            let penman = water.efficiency[b][s] * water.available[b][s].0 / latent_heat(t);
            assert_eq!(water.evaporation[b][s].0, penman, "band {b} step {s}");
        }
    }
}

/// Definition: the band of 1.6° N, the equator's.
const EQUATOR_BAND: usize = 18;

/// Definition: the band of 17.8° N, the subtropics'.
const SUBTROPICS_BAND: usize = 23;

/// With Earth's ocean transport, the evaporation has its equatorial
/// minimum: the annual mean `L E` of the equator's band is below the
/// subtropics'.
///
/// Source: ICOADS's minimum (Freeman et al. 2017), its ratio of the two
/// bands' latent heat flux, 0.77 < 1 (Wiki study 51 § 6.1); the census
/// (`climate_census.rs`) prints the ratio and the shape's RMS against
/// ICOADS's table.
#[test]
fn the_equatorial_evaporation_minimum() {
    let profile = earth_profile();
    let ocean = earth_ocean(&profile, earth_extent().edge);
    let water = water_cycle(&with_ocean(&profile, &ocean)).expect("a water cycle");
    let band =
        |b: usize| {
            mean((0..SEASON_STEPS).map(|s| {
                latent_heat(Kelvin(band_mean(&profile, b, s))) * water.evaporation[b][s].0
            }))
        };
    let (equator, subtropics) = (band(EQUATOR_BAND), band(SUBTROPICS_BAND));
    assert!(equator < subtropics, "{equator} against {subtropics}");
}

/// Definition: the spec's design property ("The law"), `F_O` stays inside
/// `F`, so `P − E` does not see the ocean's share.
#[test]
fn the_ocean_leaves_p_minus_e() {
    let profile = earth_profile();
    let ocean = earth_ocean(&profile, earth_extent().edge);
    let without = water_cycle(&inputs(&profile, AVAILABLE_SHARE.get())).expect("a water cycle");
    let with = water_cycle(&with_ocean(&profile, &ocean)).expect("a water cycle");
    assert_eq!(with.net, without.net);
}

/// Definition: a constructed step of the ocean transport, W m⁻², whose
/// divergence (18 000 W m⁻²) passes any band's absorbed sunlight.
const OCEAN_STEP: f64 = 1000.0;

/// Definition: the edge of the step, the north edge of band 18.
const STEP_EDGE: usize = 19;

/// Where the ocean's divergence passes the available share of the
/// absorbed sunlight, `A` is bounded at 0 and counted (Review Focus 1).
#[test]
fn available_is_bounded_at_zero() {
    let profile = earth_profile();
    let mut ocean = NO_OCEAN;
    for f in &mut ocean[STEP_EDGE..] {
        *f = WattPerSquareMetre(OCEAN_STEP);
    }
    let water = water_cycle(&with_ocean(&profile, &ocean)).expect("a water cycle");
    for s in 0..SEASON_STEPS {
        assert_eq!(water.available[STEP_EDGE - 1][s].0, 0.0, "step {s}");
    }
    assert!(water.bounded >= SEASON_STEPS, "{}", water.bounded);
    assert!(water.available.iter().flatten().all(|a| a.0 >= 0.0));
}

/// A slice of `ocean_transport` per band, not per edge, is a programming
/// error (Review Focus 5).
#[test]
#[should_panic(expected = "an ocean transport per band edge")]
fn a_short_ocean_transport_panics() {
    let profile = earth_profile();
    let short = [WattPerSquareMetre(0.0); ZONAL_BANDS];
    let _ = water_cycle(&with_ocean(&profile, &short));
}

/// Definition: a thin air, 0.05 bar, where water boils near 306 K, Pa.
const THIN_AIR: f64 = 5e3;

/// Definition: a planet above that boiling point everywhere, `T̄ = 320`.
const ABOVE_BOILING_MODES: [f64; 1] = [320.0];

/// Where no band in any step can hold water (`e_s ≥ p_s` everywhere),
/// there is no water cycle.
#[test]
fn no_band_can_evaporate_gives_no_cycle() {
    let profile = profile_of(&ABOVE_BOILING_MODES, &earth_absorbed());
    let thin = WaterInputs {
        pressure: Pascal(THIN_AIR),
        ..inputs(&profile, AVAILABLE_SHARE.get())
    };
    assert_eq!(water_cycle(&thin), None);
}

/// Definition: a planet with a weak interior maximum of `T̄` near the
/// equator and its north pole hottest, `T̄ = 290 + 35 P₁ + 20 P₃ + 15 P₄`
/// (295.7 K near `x = 0.05`, 360 K at the north pole).
const WARM_NORTH_POLE_MODES: [f64; 5] = [290.0, 35.0, 0.0, 20.0, 15.0];

/// Definition: a mirrored profile agrees with the original to rounding,
/// relative.
const MIRROR_ROUNDING: f64 = 1e-12;

/// `profile` mirrored about the equator (`x → −x`): the bands and the
/// edges in reverse order, the northward flux reversed, the odd modes
/// negated.
fn mirrored(profile: &Profile) -> Profile {
    let reverse = |rows: &[[Kelvin; SEASON_STEPS]]| rows.iter().rev().copied().collect();
    Profile {
        land: reverse(&profile.land),
        sea: reverse(&profile.sea),
        edge_mean: reverse(&profile.edge_mean),
        edge_flux: profile
            .edge_flux
            .iter()
            .rev()
            .map(|row| row.map(|f| WattPerSquareMetre(-f.0)))
            .collect(),
        // `Pₙ(−x) = (−1)ⁿ Pₙ(x)`.
        modes: profile
            .modes
            .map(|step| std::array::from_fn(|n| if n % 2 == 1 { -step[n] } else { step[n] })),
        absorbed: profile.absorbed.iter().rev().copied().collect(),
    }
}

/// A north pole warmer than an interior maximum of `T̄` is the energy-flux
/// equator, the global argmax of `T̄` (study 44 § 4): the Hadley branch's
/// stability stays positive at every edge.
#[test]
fn a_warm_north_pole_wins_over_an_interior_maximum() {
    let profile = profile_of(&WARM_NORTH_POLE_MODES, &earth_absorbed());
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let water = water_cycle(&inputs).expect("a water cycle");
    assert!(
        water.flux_equator.iter().all(|&x| x == 1.0),
        "x₀ {:?}",
        water.flux_equator
    );
    let step = transport(&inputs, 0);
    for (e, edge) in step.edges.iter().enumerate() {
        let edge = edge.as_ref().expect("no edge boils");
        assert!(
            step.top - edge.h > 0.0,
            "edge {e}: h_T {} h {}",
            step.top,
            edge.h
        );
    }
    assert_finite(&water);
}

/// The energy-flux equator, and so `P − E`, is the same in both
/// hemispheres: a mirrored profile gives the mirrored `x₀` and `net`,
/// with `x₀` at a pole ([`WARM_NORTH_POLE_MODES`]) and at a root of `F`
/// found by bisection ([`BACKWARD_HADLEY_MODES`]).
#[test]
fn the_flux_equator_is_mirror_symmetric() {
    for modes in [&WARM_NORTH_POLE_MODES[..], &BACKWARD_HADLEY_MODES[..]] {
        let profile = profile_of(modes, &earth_absorbed());
        let mirror = mirrored(&profile);
        let water = water_cycle(&inputs(&profile, AVAILABLE_SHARE.get())).expect("a water cycle");
        let image = water_cycle(&inputs(&mirror, AVAILABLE_SHARE.get())).expect("a water cycle");
        for s in 0..SEASON_STEPS {
            assert_eq!(image.flux_equator[s], -water.flux_equator[s], "step {s}");
        }
        let scale = water
            .net
            .iter()
            .flatten()
            .fold(0.0_f64, |m, n| m.max(n.0.abs()));
        for b in 0..ZONAL_BANDS {
            for s in 0..SEASON_STEPS {
                let (net, mirrored) = (water.net[b][s].0, image.net[ZONAL_BANDS - 1 - b][s].0);
                assert!(
                    (net - mirrored).abs() <= MIRROR_ROUNDING * scale,
                    "band {b} step {s}: {net} against {mirrored}"
                );
            }
        }
    }
}

/// Definition: mapgen1's counterexample of the review of PR #858, one
/// step's `T̄ = Σ aₙ Pₙ(x)`, K, warmest at `x ≈ −0.9457`, between the
/// south pole and the first inner edge: read at the pole, `T̄` fell below
/// the edge's and the Hadley branch ran backwards (`g_ms` −1.8 %).
const BACKWARD_HADLEY_MODES: [f64; 7] = [353.30, -9.29, -5.55, -11.93, 9.41, 2.08, -9.49];

/// The energy-flux equator is the warmest point of `T̄` (study 44 § 4):
/// `T̄(x₀)` is at least `T̄` at every band centre and edge, and the Hadley
/// branch's gross moist stability `h_T − h` is positive at every edge,
/// with the maximum inside the polar band.
#[test]
fn the_hadley_top_is_the_warmest_point() {
    let profile = profile_of(&BACKWARD_HADLEY_MODES, &earth_absorbed());
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let step = transport(&inputs, 0);
    assert!(-1.0 < step.x0 && step.x0 < -1.0 + BAND, "x₀ {}", step.x0);
    let warmest = mean_at(&BACKWARD_HADLEY_MODES, step.x0);
    for p in 0..2 * ZONAL_BANDS + 1 {
        let x = -1.0 + p as f64 * BAND / 2.0;
        let t = mean_at(&BACKWARD_HADLEY_MODES, x);
        assert!(
            warmest >= t,
            "x₀ {}: T̄ {warmest} below {t} at x {x}",
            step.x0
        );
    }
    for (e, edge) in step.edges.iter().enumerate() {
        let Some(edge) = edge else { continue };
        assert!(
            step.top - edge.h > 0.0,
            "edge {e}: h_T {} h {}",
            step.top,
            edge.h
        );
    }
    let water = water_cycle(&inputs).expect("a water cycle");
    assert_finite(&water);
    assert_conserves(&water);
}

/// Definition: the critical points of [`hidden_maximum_modes`]'s `T̄`,
/// `x`: a maximum and a minimum strictly inside band 18 (`[0, 1/18]`), and
/// a lower maximum in band 19.
const HIDDEN_CRITICAL: [f64; 3] = [0.002, 0.053, 0.06];

/// Definition: the scale of [`hidden_maximum_modes`]'s `T̄′`, K, and its
/// value at the south pole, K: `T̄` from about 280 to 300 K.
const HIDDEN_SCALE: (f64, f64) = (60.0, 280.0);

/// Definition: a root found to rounding: `T̄′`'s rounding at the maximum
/// (about 1e-13 K) over its slope there (about 0.2 K), with a margin.
const ROOT_ROUNDING: f64 = 1e-9;

/// Definition: the two forms of one `T̄` agree to rounding, K (terms of
/// about 300 K, `f64` resolution 6e-14 K, with a margin).
const MONOMIAL_ROUNDING: f64 = 1e-9;

/// The product of monomial polynomials (coefficients, lowest first).
fn poly_mul(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut c = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    c
}

/// The Legendre modes of a monomial polynomial of degree at most 6, by
/// back-substitution on the monomial coefficients of `Pₙ` (Bonnet's
/// recurrence), checked against [`legendre`].
fn modes_of_monomial(c: &[f64]) -> [f64; MODES] {
    let mut p = [[0.0; MODES]; MODES];
    p[0][0] = 1.0;
    p[1][1] = 1.0;
    for k in 1..MODES - 1 {
        for j in 0..MODES {
            let shifted = if j > 0 { p[k][j - 1] } else { 0.0 };
            p[k + 1][j] = ((2 * k + 1) as f64 * shifted - k as f64 * p[k - 1][j]) / (k + 1) as f64;
        }
    }
    let mut modes = [0.0; MODES];
    for n in (0..MODES).rev() {
        let above: f64 = (n + 1..MODES).map(|m| modes[m] * p[m][n]).sum();
        modes[n] = (c.get(n).copied().unwrap_or(0.0) - above) / p[n][n];
    }
    for x in [-0.9, -0.3, 0.0, 0.4, 1.0] {
        let monomial: f64 = c.iter().rev().fold(0.0, |acc, a| acc * x + a);
        assert!(
            (mean_at(&modes, x) - monomial).abs() <= MONOMIAL_ROUNDING,
            "x {x}"
        );
    }
    modes
}

/// `T̄` with `T̄′ = K (x − r₁)(x − r₂)(r₃ − x)(1 + x²)`, the `rᵢ`
/// [`HIDDEN_CRITICAL`]: rising to a maximum at `r₁`, a minimum at `r₂`,
/// both inside band 18 (`T̄′ > 0`, so `F < 0`, at both its edges), then a
/// lower maximum at `r₃` in band 19 and falling to the north pole.
fn hidden_maximum_modes() -> [f64; MODES] {
    let [r1, r2, r3] = HIDDEN_CRITICAL;
    let (k, south) = HIDDEN_SCALE;
    let slope = [
        [-r1, 1.0].as_slice(),
        &[-r2, 1.0],
        &[r3, -1.0],
        &[1.0, 0.0, 1.0],
    ]
    .iter()
    .fold(vec![k], |acc, factor| poly_mul(&acc, factor));
    let mut t: Vec<f64> = std::iter::once(0.0)
        .chain(slope.iter().enumerate().map(|(i, c)| c / (i + 1) as f64))
        .collect();
    let at_south: f64 = t.iter().rev().fold(0.0, |acc, a| -acc + a);
    t[0] = south - at_south;
    modes_of_monomial(&t)
}

/// A maximum of `T̄` hidden inside one band, with `F` of one sign at both
/// its edges, is still found when it is the global one: `x₀` is at it,
/// every edge's `g_ms` is positive and the cycle runs.
#[test]
fn a_maximum_inside_one_band_is_found() {
    let modes = hidden_maximum_modes();
    let [r1, _, r3] = HIDDEN_CRITICAL;
    assert!(mean_at(&modes, r1) > mean_at(&modes, r3));
    let profile = profile_of(&modes, &earth_absorbed());
    assert!(profile.edge_flux[18][0].0 < 0.0 && profile.edge_flux[19][0].0 < 0.0);
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let step = transport(&inputs, 0);
    assert!((step.x0 - r1).abs() <= ROOT_ROUNDING, "x₀ {}", step.x0);
    for (e, edge) in step.edges.iter().enumerate() {
        let Some(edge) = edge else { continue };
        assert!(step.top - edge.h > 0.0, "edge {e}");
    }
    let water = water_cycle(&inputs).expect("a water cycle");
    assert!(
        water
            .flux_equator
            .iter()
            .all(|&x| (x - r1).abs() <= ROOT_ROUNDING)
    );
}

/// Definition: surface pressures at and past the ends of Guendelman &
/// Kaspi 2019's tested range, bar.
const RANGE_ENDS: [(f64, bool); 4] = [(0.49, true), (0.5, false), (30.0, false), (30.5, true)];

/// The width law's pressure is clamped to Guendelman & Kaspi's tested
/// range in bar, 0.5 to 30 (their units), and normalised by Earth's own
/// 1 atm: 0.5 bar is inside, and a pressure below it gives the latitude
/// of 0.5 bar.
#[test]
fn the_pressure_clamp_is_in_bar() {
    let edge = |p: f64| {
        hadley_edge(
            Bar(p),
            EARTH_OBLIQUITY,
            EARTH_SIDEREAL_DAY,
            Second::from(Year(1.0)),
        )
    };
    for (p, clamped) in RANGE_ENDS {
        assert_eq!(edge(p).clamped[0], clamped, "{p} bar");
    }
    let half = Pascal::from(Bar(0.5)).0 / EARTH_SURFACE_PRESSURE.0;
    let expected = EARTH_HADLEY_EDGE.0 * half.powf(PRESSURE_EXPONENT);
    assert!((edge(0.5).latitude.0 - expected).abs() < ANCHOR_ROUNDING);
    assert_eq!(edge(0.006).latitude, edge(0.5).latitude);
}

/// Source: Held 2001, *J. Atmos. Sci.* 58, p. 946, "the atmosphere
/// transports 3/13 ≈ 23%" at y = 1/3 with γ = 1.
const HELD_THIRD: (f64, f64, f64) = (1.0 / 3.0, 1.0, 3.0 / 13.0);

/// Definition: the floating-point tolerance of a closed form, 1e-12.
const EXACT: f64 = 1e-12;

/// Source: Held 2001, p. 946: the ocean carries 77 % at 10°, so it
/// dominates equatorward of it, degrees.
const HELD_OCEAN_DOMINANT: f64 = 10.0;

/// Source: Trenberth & Caron 2001, *J. Climate* 14, p. 3433: the ocean
/// dominates from 0 to 17° N, degrees.
const TRENBERTH_CARON_CROSSOVER: f64 = 17.0;

/// Definition: a constructed polar cap's edge inside Earth's Hadley cell,
/// degrees.
const CAP_INSIDE_CELL: f64 = 20.0;

/// Definition: a constructed equatorial belt's edge inside Earth's Hadley
/// cell, degrees.
const BELT_INSIDE_CELL: f64 = 10.0;

/// Earth's `F_O` with the annual `ice` and Earth's Hadley edge.
fn earth_ocean(profile: &Profile, ice: IceEdge) -> Vec<WattPerSquareMetre> {
    let inputs = inputs(profile, AVAILABLE_SHARE.get());
    ocean_transport(
        profile,
        inputs.ocean,
        ice,
        inputs.pressure,
        inputs.air,
        inputs.hadley,
    )
}

/// The annual mean of `values`.
fn annual_mean(values: &[f64; SEASON_STEPS]) -> f64 {
    mean(values.iter().copied())
}

/// `|φ|` of band edge `e`, radians.
fn edge_latitude(e: usize) -> f64 {
    edge_x(e).asin().abs()
}

/// Held's share `f_A` at `y` = 1/3 (2001, Eq. 12).
#[test]
fn held_share_at_a_third() {
    let (y, gamma, share) = HELD_THIRD;
    assert!((atmosphere_share(y, gamma) - share).abs() < EXACT);
    // Definition: Eq. 12's ends.
    assert_eq!(atmosphere_share(0.0, 1.0), 0.0);
    assert!((atmosphere_share(1.0, 1.0) - 1.0).abs() < EXACT);
}

/// `F_O` stops at the Hadley edge and under the ice, of either shape
/// (Review Focus 2).
#[test]
fn ocean_transport_stops() {
    let profile = earth_profile();
    let hadley = degrees(EARTH_HADLEY).0;
    let earth = earth_ocean(&profile, earth_extent().edge);
    for (e, f) in earth.iter().enumerate() {
        if edge_latitude(e) >= hadley {
            assert_eq!(f.0, 0.0, "edge {e} past the cell");
        }
    }
    assert!(
        earth_ocean(&profile, IceEdge::Global)
            .iter()
            .all(|f| f.0 == 0.0)
    );
    let cap = degrees(CAP_INSIDE_CELL).0.sin();
    let capped = earth_ocean(&profile, IceEdge::Cap(cap));
    for (e, f) in capped.iter().enumerate() {
        if edge_x(e).abs() >= cap {
            assert_eq!(f.0, 0.0, "edge {e} under the cap");
        }
    }
    assert!(
        (0..ZONAL_EDGES).any(|e| edge_x(e).abs() < cap && capped[e].0 != 0.0),
        "no transport equatorward of the cap"
    );
    let belt = degrees(BELT_INSIDE_CELL).0.sin();
    let belted = earth_ocean(&profile, IceEdge::Belt(belt));
    for (e, f) in belted.iter().enumerate() {
        if edge_x(e).abs() <= belt {
            assert_eq!(f.0, 0.0, "edge {e} under the belt");
        }
    }
    assert!(
        (0..ZONAL_EDGES)
            .any(|e| edge_x(e).abs() > belt && edge_latitude(e) < hadley && belted[e].0 != 0.0),
        "no transport between the belt and the cell's edge"
    );
}

/// The ocean carries most of the Hadley transport near the equator (Held
/// 2001), up to near 17° (Trenberth & Caron 2001), southward in the south
/// (Review Focus 4).
#[test]
fn the_ocean_dominates_near_the_equator() {
    let profile = earth_profile();
    let ocean = earth_ocean(&profile, earth_extent().edge);
    let flux: Vec<f64> = profile
        .edge_flux
        .iter()
        .map(|f| annual_mean(&f.map(|v| v.0)))
        .collect();
    for e in 0..ZONAL_EDGES {
        if ocean[e].0 != 0.0 {
            assert_eq!(ocean[e].0.signum(), flux[e].signum(), "edge {e}");
        }
        let latitude = edge_latitude(e).to_degrees();
        if latitude > 0.0 && latitude < HELD_OCEAN_DOMINANT {
            // Definition: dominant is more than half.
            assert!(ocean[e].0 / flux[e] > 0.5, "edge {e} at {latitude:.1}°");
        }
    }
    let equator = ZONAL_BANDS / 2;
    let share = |e: usize| ocean[e].0 / flux[e];
    let below = (equator + 1..ZONAL_EDGES)
        .find(|&e| share(e) <= 0.5)
        .expect("a crossover in the north");
    let (a, b) = (
        edge_latitude(below - 1).to_degrees(),
        edge_latitude(below).to_degrees(),
    );
    let crossover = a + (share(below - 1) - 0.5) / (share(below - 1) - share(below)) * (b - a);
    let spacing = (BAND / degrees(TRENBERTH_CARON_CROSSOVER).0.cos()).to_degrees();
    assert!(
        (crossover - TRENBERTH_CARON_CROSSOVER).abs() <= spacing,
        "crossover {crossover}°"
    );
}

/// An edge past boiling carries no ocean transport either, and nothing
/// is NaN (Review Focus 3).
#[test]
fn ocean_transport_past_boiling() {
    let profile = profile_of(&boiling_equator().0, &earth_absorbed());
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let ocean = earth_ocean(&profile, IceEdge::None);
    assert!(ocean.iter().all(|f| f.0.is_finite()));
    let boiling: Vec<usize> = (0..ZONAL_EDGES)
        .filter(|&e| {
            let t = annual_mean(&profile.edge_mean[e].map(|k| k.0));
            Saturation::at(Kelvin(t), inputs.pressure, inputs.air).is_none()
        })
        .collect();
    assert!(!boiling.is_empty(), "no edge past boiling");
    for e in boiling {
        assert_eq!(ocean[e].0, 0.0, "edge {e}");
    }
}

/// A cell as wide as the law allows: every value finite, nothing at the
/// poles (Review Focus 1).
#[test]
fn ocean_transport_on_a_wide_cell() {
    let profile = earth_profile();
    let inputs = inputs(&profile, AVAILABLE_SHARE.get());
    let ocean = ocean_transport(
        &profile,
        inputs.ocean,
        IceEdge::None,
        inputs.pressure,
        inputs.air,
        HADLEY_CAP,
    );
    assert!(ocean.iter().all(|f| f.0.is_finite()));
    assert_eq!(ocean[0].0, 0.0);
    assert_eq!(ocean[ZONAL_EDGES - 1].0, 0.0);
}

/// Source: ice Ih at its normal melting point, 916.72 kg m⁻³, as
/// `eos.rs` cites it (that constant is private to `eos`).
const ICE_DENSITY: f64 = 916.72;

/// Source: Allison & McEwen 2000, *Planet. Space Sci.* 48, 215–235, the
/// mean solar day of Mars, 88 775.244 s.
const SOL: f64 = 88_775.244;

/// Source: Wentz et al. 2007 (*Science* 317, 233), the mean ocean wind,
/// m s⁻¹.
const OCEAN_WIND: f64 = 8.0;

/// Surface air density `p M_dry / (R T)` of the dry `air`, kg m⁻³.
fn air_density(t: f64, p: f64, air: &PartialPressures) -> f64 {
    let dry = PartialPressures { h2o: 0.0, ..*air };
    p * dry.molar_mass() / (MOLAR_GAS_CONSTANT * t)
}

/// The bulk limit at the edge `e_s = p_s` is its closed form `ρ_a V (1 −
/// RH)` at the edge temperature (both humidities reach `q* = 1`), the
/// limit of [`evaporation_limit`] from below on the boiling and the frost
/// branch, and has no value for a pressure that is not finite.
#[test]
fn the_limit_at_the_edge_is_its_limit_from_below() {
    let boiling = boiling_temperature(Pascal(ONE_ATM))
        .expect("a boiling point")
        .0;
    let frost = frost_temperature(Pascal(FROST_PRESSURE))
        .expect("a frost point")
        .0;
    for (p, t_e) in [(ONE_ATM, boiling), (FROST_PRESSURE, frost)] {
        let edge = evaporation_limit_at_edge(Pascal(p), &EARTH_DRY_AIR)
            .expect("an edge")
            .0;
        let hand = air_density(t_e, p, &EARTH_DRY_AIR)
            * TRANSFER_VELOCITY
            * (1.0 - MOIST_RELATIVE_HUMIDITY);
        assert!(
            ((edge - hand) / hand).abs() < 1e-12,
            "{edge} against {hand}"
        );
        let below = evaporation_limit(Kelvin(t_e - JUST_BELOW), Pascal(p), &EARTH_DRY_AIR)
            .expect("a limit below the edge")
            .0;
        assert!(
            ((below - edge) / edge).abs() <= CONTINUITY,
            "{below} against {edge} at {p} Pa"
        );
    }
    assert_eq!(
        evaporation_limit_at_edge(Pascal(f64::NAN), &EARTH_DRY_AIR),
        None
    );
}

/// Source: Large & Yeager 2004, Eqs. 6a–b: `V = C_E U` at the mean wind.
#[test]
fn transfer_velocity_is_large_and_yeager() {
    let u = OCEAN_WIND;
    let c_d = (2.7 / u + 0.142 + u / 13.09) * 1e-3;
    let c_e = 34.6 * c_d.sqrt() * 1e-3;
    assert!((c_e * u - TRANSFER_VELOCITY).abs() < 5e-7);
}

/// Definition: the expected value is the bulk formula with `T_s = T_a`, a
/// check of the algebra.
#[test]
fn the_limit_without_delta_t() {
    let (t, p) = (288.0, ONE_ATM);
    let q = Saturation::at(Kelvin(t), Pascal(p), &EARTH_DRY_AIR)
        .expect("q")
        .q;
    let got = bulk_limit(Kelvin(t), Pascal(p), &EARTH_DRY_AIR, TRANSFER_VELOCITY, 0.0)
        .expect("a limit")
        .0;
    let want =
        air_density(t, p, &EARTH_DRY_AIR) * TRANSFER_VELOCITY * (1.0 - MOIST_RELATIVE_HUMIDITY) * q;
    assert!(((got - want) / want).abs() < 1e-12, "{got} vs {want}");
}

/// Definition: the expected value at `T̄ + 0.1` is the law's own limit
/// `q*_s = 1` (study 51 § 7.5); the test is about continuity.
#[test]
fn the_limit_continues_past_boiling_at_the_surface() {
    let p = ONE_ATM;
    let dt = SURFACE_AIR_DIFFERENCE.0;
    let e_s = |t: f64| vapour_saturation_bar_over(t, Condensate::at(t)) * PASCALS_PER_BAR;
    let (mut lo, mut hi) = (370.0, 374.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if e_s(mid + dt) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let tb = lo;
    let limit = |t: f64| evaporation_limit(Kelvin(t), Pascal(p), &EARTH_DRY_AIR);
    let q = Saturation::at(Kelvin(tb + 0.1), Pascal(p), &EARTH_DRY_AIR)
        .expect("q")
        .q;
    let want = air_density(tb + 0.1, p, &EARTH_DRY_AIR)
        * TRANSFER_VELOCITY
        * (1.0 - MOIST_RELATIVE_HUMIDITY * q);
    let got = limit(tb + 0.1).expect("a limit").0;
    assert!(((got - want) / want).abs() < 1e-12, "{got} vs {want}");
    let (a, b) = (
        limit(tb - 1e-6).expect("below").0,
        limit(tb + 1e-6).expect("above").0,
    );
    assert!(((a - b) / a).abs() < 1e-5, "{a} vs {b}");
}

/// Naar et al. 2026 p. 16: "the 10 milimeters of ice are sublimated after
/// 162 sols"; Dundas & Byrne 2010: 6.9 mm for the same duration, that is
/// 43–62 µm of ice a sol (page, "On Mars"). The limit falls about 20×
/// below that range because of the departures `ΔT` and `RH` (Earth's
/// values on Mars, page Departures); a fix of those may rightly move this
/// test. It prints what it does not assert.
#[test]
fn mars_sublimation_is_bounded() {
    let air = PartialPressures {
        co2: 0.006,
        ..PartialPressures::default()
    };
    let (t, p, a) = (Kelvin(210.0), Pascal(600.0), 55.0);
    let micrometres = |flux: f64| flux * SOL / ICE_DENSITY * 1e6;
    let eta = evaporation_efficiency(t, p, &air).expect("η");
    let latent = Saturation::at(t, p, &air).expect("L").latent;
    let penman = micrometres(eta * a / latent);
    let limit = micrometres(evaporation_limit(t, p, &air).expect("a limit").0);
    println!("Penman {penman:.1}, limit {limit:.2} µm of ice a sol");
    println!(
        "in water: {:.1} and {:.2} µm",
        penman * ICE_DENSITY / 1000.0,
        limit * ICE_DENSITY / 1000.0
    );
    assert!(penman > 62.0, "{penman}");
    assert!(limit < 43.0, "{limit}");
}

#[test]
fn evaporation_terms_are_the_separate_laws() {
    // The expected values are the old path, one `Saturation::at` per law:
    // an identity, no source needed.
    let p = Pascal(ONE_ATM);
    for t in [Kelvin(288.0), Kelvin(250.0)] {
        let old = (|| {
            Some((
                evaporation_efficiency(t, p, &EARTH_DRY_AIR)?,
                evaporation_limit(t, p, &EARTH_DRY_AIR)?,
                latent_heat(t),
            ))
        })();
        assert!(old.is_some(), "{t:?}");
        assert_eq!(evaporation_terms(t, p, &EARTH_DRY_AIR), old, "{t:?}");
        let s = Saturation::at(t, p, &EARTH_DRY_AIR).expect("saturation");
        let molar = |c| vapour_latent_j_mol_over(t.0, c) / H2O_MOLAR_MASS;
        assert_eq!(s.latent, molar(Condensate::at(t.0)), "{t:?}");
        assert_eq!(s.vaporisation, molar(Condensate::Liquid), "{t:?}");
    }
    for (t, p) in [(Kelvin(PAST_BOILING), p), (Kelvin(288.0), Pascal(f64::NAN))] {
        assert_eq!(evaporation_terms(t, p, &EARTH_DRY_AIR), None, "{t:?} {p:?}");
    }
}
