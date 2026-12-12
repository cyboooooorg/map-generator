//! Tier 3: the available energy A of the reference Earth's water cycle
//! against CERES EBAF-TOA Ed4.2.1, per band and season step (#935).
//!
//! The vegetation's water limit was fitted on Earth's A taken from CERES
//! (study 50, § 4.2): `AVAILABLE_SHARE` times the sunlight CERES sees
//! absorbed at the top of the atmosphere. This test puts the engine's A of
//! the reference Earth beside it. Poleward of the Hadley cell's edge the
//! engine's A is that share of its own absorbed sunlight, so the gap there
//! is the gap in absorbed sunlight; inside the cell the ocean's heat
//! transport is taken out of A as well (study 53).

use super::chain::{Spun, chain_with, seasonal_profile, state_of};
use super::settled_tests::PREINDUSTRIAL_RANGE;
use super::tests::{EARTH, reference_trial};
use super::{LABELS, uniform_draw};
use crate::Placement;
use crate::climate::fixture::EARTH_OBLIQUITY;
use science::energy_balance::moisture::AVAILABLE_SHARE;
use science::units::{Day, Degree};
use timeline::{
    Code, Designation, Provenance, SEASON_STEPS, Seed, SystemNumber, Trace, ZONAL_BANDS,
};

/// Source: CERES EBAF-TOA Ed4.2.1 (Loeb et al. 2018, J. Climate 31, 895,
/// doi:10.1175/JCLI-D-17-0208.1; data doi:10.5067/TERRA-AQUA-NOAA20/CERES/EBAF_L3B004.2.1),
/// the obs4MIPs copy CERES-EBAF-4-2-1 v20260220 (`rsdt`, `rsut`, CC BY
/// 4.0, NASA-LaRC), W m⁻²: the sunlight absorbed at the top of the
/// atmosphere, `rsdt − rsut`, as the 2001-2024 climatology per calendar
/// month, zonal mean, averaged over each of the engine's bands by overlap
/// in sin(latitude) (south first), then over each season step by its
/// overlap in days with the months: twelve equal steps of 365.2422 days
/// from the northern spring equinox, 20 March (study 50's appendix,
/// `ceres_steps.py`). The few polar-night values under 0 (to −0.1) are
/// set to 0. Global mean 241.6 W m⁻².
const CERES_ABSORBED: [[f64; SEASON_STEPS]; ZONAL_BANDS] = [
    [
        18.1, 2.0, 0.0, 0.0, 0.8, 12.1, 49.3, 109.2, 164.7, 173.9, 131.8, 62.0,
    ],
    [
        53.9, 15.6, 2.0, 1.4, 11.1, 36.5, 82.2, 141.4, 204.8, 226.7, 189.6, 114.7,
    ],
    [
        89.9, 39.8, 17.0, 15.4, 34.0, 73.4, 135.6, 207.7, 268.5, 279.1, 237.6, 159.4,
    ],
    [
        118.2, 63.9, 37.3, 35.6, 59.6, 108.2, 178.1, 248.3, 297.9, 301.6, 262.1, 188.2,
    ],
    [
        144.5, 87.7, 58.3, 56.6, 83.7, 135.8, 206.5, 273.3, 318.2, 321.7, 285.3, 214.3,
    ],
    [
        171.2, 112.0, 80.4, 78.8, 107.8, 161.6, 231.2, 294.2, 336.4, 342.2, 309.4, 241.0,
    ],
    [
        197.7, 136.8, 103.5, 101.8, 131.7, 185.7, 253.6, 312.9, 353.7, 361.8, 331.8, 266.6,
    ],
    [
        223.3, 161.8, 127.2, 125.1, 155.4, 208.5, 273.1, 329.1, 367.8, 376.4, 350.3, 290.3,
    ],
    [
        245.4, 185.5, 150.6, 148.4, 178.8, 230.4, 290.2, 341.4, 375.9, 383.0, 361.6, 308.5,
    ],
    [
        264.3, 207.9, 173.7, 171.8, 201.9, 251.1, 305.4, 350.0, 378.9, 384.2, 366.8, 321.1,
    ],
    [
        280.3, 228.2, 195.5, 193.5, 222.6, 268.9, 317.8, 355.1, 378.2, 382.4, 368.7, 330.4,
    ],
    [
        294.4, 246.9, 216.1, 213.8, 240.9, 283.9, 327.0, 357.2, 373.9, 376.7, 367.1, 337.2,
    ],
    [
        306.1, 263.9, 235.0, 232.0, 256.8, 296.1, 333.3, 356.5, 367.7, 368.8, 362.3, 341.0,
    ],
    [
        314.4, 279.3, 253.0, 249.4, 271.7, 306.4, 336.9, 352.7, 358.1, 357.5, 354.2, 340.8,
    ],
    [
        319.4, 290.7, 267.5, 264.2, 284.2, 313.6, 337.4, 347.4, 348.7, 347.3, 346.0, 338.6,
    ],
    [
        320.7, 297.9, 278.5, 276.2, 294.1, 318.7, 336.4, 341.1, 338.3, 336.8, 338.0, 335.0,
    ],
    [
        322.0, 304.7, 289.9, 288.1, 303.7, 324.1, 337.0, 337.2, 329.6, 328.3, 332.8, 333.1,
    ],
    [
        329.2, 314.4, 301.7, 299.0, 311.2, 327.5, 337.0, 333.3, 323.8, 323.4, 330.9, 336.3,
    ],
    [
        329.1, 316.3, 305.5, 303.9, 314.7, 327.6, 331.6, 322.7, 310.8, 310.0, 320.5, 331.6,
    ],
    [
        323.7, 308.6, 296.9, 296.3, 307.3, 317.2, 315.6, 302.1, 288.3, 291.0, 308.7, 325.6,
    ],
    [
        337.5, 322.3, 306.2, 299.3, 302.8, 308.0, 302.8, 288.2, 278.1, 286.8, 309.8, 333.5,
    ],
    [
        349.5, 342.8, 328.8, 319.0, 316.2, 315.6, 307.4, 291.7, 278.9, 283.7, 306.7, 336.4,
    ],
    [
        348.4, 351.4, 342.1, 333.1, 328.1, 322.8, 308.1, 285.4, 265.5, 266.9, 291.3, 326.8,
    ],
    [
        338.8, 350.8, 346.4, 337.6, 330.1, 320.3, 299.5, 270.1, 244.7, 244.2, 270.0, 310.0,
    ],
    [
        329.0, 348.8, 351.5, 344.4, 334.0, 319.0, 291.8, 255.7, 225.6, 223.5, 250.5, 294.3,
    ],
    [
        316.5, 343.0, 353.0, 351.1, 340.1, 318.5, 281.8, 238.6, 204.9, 201.7, 229.4, 276.7,
    ],
    [
        298.9, 332.0, 347.9, 351.4, 340.8, 312.3, 266.6, 217.1, 180.7, 176.7, 204.0, 254.0,
    ],
    [
        283.8, 324.5, 345.5, 352.1, 340.2, 305.3, 250.8, 195.2, 156.3, 151.8, 179.1, 232.3,
    ],
    [
        268.6, 315.9, 342.7, 350.8, 336.3, 295.1, 233.0, 173.0, 132.4, 127.7, 155.6, 211.8,
    ],
    [
        250.5, 302.3, 332.6, 341.0, 323.6, 278.1, 211.3, 149.0, 107.7, 102.8, 131.5, 189.9,
    ],
    [
        232.6, 288.2, 318.8, 325.8, 304.2, 255.7, 187.0, 123.5, 82.9, 78.3, 106.5, 167.2,
    ],
    [
        210.6, 274.4, 307.5, 310.8, 283.4, 231.1, 160.8, 97.2, 58.8, 55.0, 80.6, 139.2,
    ],
    [
        184.4, 255.6, 296.8, 299.1, 264.9, 205.5, 132.2, 71.5, 38.2, 36.0, 59.9, 114.2,
    ],
    [
        154.5, 231.1, 285.4, 292.9, 250.5, 180.1, 102.4, 46.5, 19.1, 17.5, 38.2, 88.4,
    ],
    [
        110.6, 186.8, 260.8, 279.2, 228.0, 147.6, 68.7, 21.2, 3.2, 2.2, 14.9, 53.4,
    ],
    [
        69.7, 139.9, 207.4, 237.2, 188.1, 99.2, 29.8, 4.0, 0.0, 0.0, 1.5, 20.2,
    ],
];

/// Source: Earth's longitude of perihelion, 102.947° (NASA Earth fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html), from
/// the Sun: the Sun seen from Earth stands 180° on, at 282.947° from the
/// northern spring equinox, the true longitude the engine's seasons take
/// (`science::energy_balance::insolation::Seasons`).
const EARTH_PERIHELION: Degree = Degree(282.947);

/// Definition: the snowball draw's seed of the living
/// reference Earth, as `the_reference_earth_lives_and_reaches_its_climate`
/// draws it: seed 1.
const SEED: u64 = 1;

/// Definition: the life draw of the living reference Earth, 0: life
/// under any chance of life.
const LIVING_DRAW: f64 = 0.0;

/// Calibration: the relative tolerance on the reference Earth's global
/// annual A against CERES's, 2 %: three times the gap measured when the
/// test was written (−0.65 %, #935), so that a change of the albedo or of
/// `AVAILABLE_SHARE` that moves Earth's global A shows. The bands are only
/// printed: their gaps, up to 45 W m⁻², are the engine's albedo profile
/// and its ocean term (`docs/science/surface-layers.md`, "Earth's A against
/// CERES").
const GLOBAL_GAP: f64 = 0.02;

/// Definition: a survey number for the placement, 10 000 (as
/// `chain_tests.rs`).
const SURVEY: u32 = 10_000;

#[test]
#[ignore = "heavy: the living reference Earth through the chain and its seasons"]
fn the_reference_earth_available_energy_against_ceres() {
    let mut trace = Trace::new();
    let (mut t, d) = reference_trial(&mut trace, &EARTH);
    t.orbit.perihelion_longitude = trace
        .leaf(
            Code::of("test.perihelion"),
            EARTH_PERIHELION,
            Provenance::Input,
        )
        .unwrap();
    let spin = timeline::Spin {
        rotation_period: trace
            .leaf(Code::of("test.rotation"), Day(1.0), Provenance::Input)
            .unwrap(),
        obliquity: trace
            .leaf(
                Code::of("test.obliquity"),
                EARTH_OBLIQUITY,
                Provenance::Input,
            )
            .unwrap(),

        state: trace
            .leaf(
                Code::of("test.spin-state"),
                timeline::SpinState::Free,
                Provenance::Input,
            )
            .unwrap(),
    };
    let snowball = (
        uniform_draw(Seed::new(SEED).derive(LABELS.snowball)),
        Provenance::Drawn,
    );
    let chained = chain_with(
        &t,
        &d,
        Spun::Placed(&spin),
        snowball,
        LIVING_DRAW,
        &mut trace,
    )
    .unwrap();
    let placement = Placement {
        designation: Designation::planet(SystemNumber::new(SURVEY).unwrap(), 1).unwrap(),
        seed: t.seed,
        spin,
        trial: t,
        chain: None,
    };
    let climate = chained.living.settled.climate.as_ref().unwrap();
    let ground = chained.living.settled.bare.surface.as_ref().unwrap();
    let profile = seasonal_profile(
        &placement,
        &placement.spin,
        climate.zonal.as_ref().expect("Earth rotates freely"),
        ground.water.ocean_share,
    )
    .expect("Earth's profile is in its domain");
    let state = state_of(&placement, chained, &mut trace).unwrap();
    let surface = state.surface.as_ref().expect("Earth has a surface");
    let t_s = surface.climate.surface_temperature.value().0;
    assert!(
        (PREINDUSTRIAL_RANGE.0.0..=PREINDUSTRIAL_RANGE.1.0).contains(&t_s),
        "{t_s} K"
    );
    let water = surface
        .zonal
        .as_ref()
        .and_then(|z| z.water.as_ref())
        .expect("Earth's water cycle runs")
        .value();
    let share = AVAILABLE_SHARE.get();
    let n = ZONAL_BANDS as f64;
    let steps = SEASON_STEPS as f64;
    let available = |b: usize, s: usize| water.available(b, s).0;
    let absorbed = |b: usize, s: usize| profile.absorbed[b][s].0;
    let year = |f: &dyn Fn(usize) -> f64| (0..SEASON_STEPS).map(f).sum::<f64>() / steps;
    println!(
        "reference Earth {t_s:.2} K, Hadley edge at {:.1} deg",
        water.hadley_edge().0.to_degrees()
    );
    println!("band  sin(lat)  | A: engine  CERES  gap | absorbed: engine  CERES  gap | ocean term");
    let mut gaps = (0.0, 0.0);
    for (b, row) in CERES_ABSORBED.iter().enumerate() {
        let centre = -1.0 + (b as f64 + 0.5) * 2.0 / n;
        let a = year(&|s| available(b, s));
        let c = year(&|s| row[s]);
        let q = year(&|s| absorbed(b, s));
        for (s, ceres) in row.iter().enumerate() {
            // The published A is the bounded one (#935, study 53).
            assert!(available(b, s) >= 0.0, "band {b}, step {s}");
            gaps.0 += (available(b, s) - share * ceres).powi(2);
            gaps.1 += (absorbed(b, s) - ceres).powi(2);
        }
        println!(
            "{b:>4}  {centre:>+7.3}  | {a:>8.1} {:>6.1} {:>+6.1} | {q:>14.1} {c:>6.1} {:>+6.1} | {:>+6.1}",
            share * c,
            a - share * c,
            q - c,
            a - share * q
        );
    }
    let global = |f: &dyn Fn(usize, usize) -> f64| {
        (0..ZONAL_BANDS).map(|b| year(&|s| f(b, s))).sum::<f64>() / n
    };
    let mean = |f: &dyn Fn(usize) -> f64| (0..ZONAL_BANDS).map(f).sum::<f64>() / n;
    (0..SEASON_STEPS).for_each(|s| {
        let ceres = mean(&|b| CERES_ABSORBED[b][s]);
        println!(
            "step {s:>2}: A {:.1} against {:.1}, absorbed {:.1} against {:.1}",
            mean(&|b| available(b, s)),
            share * ceres,
            mean(&|b| absorbed(b, s)),
            ceres
        );
    });
    let ceres = global(&|b, s| CERES_ABSORBED[b][s]);
    let (engine_a, engine_q) = (global(&available), global(&absorbed));
    let rms = |sum: f64| (sum / (n * steps)).sqrt();
    println!(
        "global annual A: {engine_a:.1} against {:.1} W m^-2, RMS gap over the band-steps {:.1}",
        share * ceres,
        rms(gaps.0)
    );
    println!(
        "global annual absorbed: {engine_q:.1} against {ceres:.1} W m^-2, RMS gap {:.1}",
        rms(gaps.1)
    );
    assert!(
        (engine_a / (share * ceres) - 1.0).abs() <= GLOBAL_GAP,
        "global A {engine_a} against {}",
        share * ceres
    );
}
