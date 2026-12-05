//! Tests of the monthly snowpack against Bartolini et al. (2011) and the
//! checks of `docs/science/surface-layers.md`, "Snow on a monthly climate".

use super::*;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-9;

/// Definition: a Julian year, 365.25 days, the window of an Earth year.
const YEAR: f64 = 365.25;

/// Definition: a twelfth of a Julian year, 30.44 days to two decimals.
const STEP: f64 = 30.44;

/// Definition: a step length of 30 days, the month of the page's check.
const MONTH: f64 = 30.0;

/// Definition: the cold step of the seasonal cycle, -5 degrees Celsius.
const WINTER: f64 = -5.0;

/// Definition: the warm step of the seasonal cycle, +10 degrees Celsius.
const SUMMER: f64 = 10.0;

/// Definition: the precipitation of each step of the seasonal cycle, 60 mm.
const SEASON_MM: f64 = 60.0;

fn year(celsius: f64, precipitation_mm: f64) -> Vec<SnowStep> {
    vec![
        SnowStep {
            celsius,
            precipitation_mm,
            sublimation_mm: 0.0,
            days: Day(STEP),
        };
        12
    ]
}

/// Definition: a cold, dry step of a thin air, −60 °C.
const THIN_AIR_COLD: f64 = -60.0;

/// Definition: a trace of snow, 0.1 mm a step.
const TRACE_MM: f64 = 0.1;

/// Definition: a step's sublimation ten times its trace snowfall, 1 mm.
const SUBLIMATION_MM: f64 = 1.0;

fn sublimating(sublimation_mm: f64) -> Vec<SnowStep> {
    year(THIN_AIR_COLD, TRACE_MM)
        .into_iter()
        .map(|step| SnowStep {
            sublimation_mm,
            ..step
        })
        .collect()
}

fn seasons() -> Vec<SnowStep> {
    (0..12)
        .map(|k| SnowStep {
            celsius: if k < 6 { WINTER } else { SUMMER },
            precipitation_mm: SEASON_MM,
            sublimation_mm: 0.0,
            days: Day(STEP),
        })
        .collect()
}

#[test]
fn no_snow_without_precipitation() {
    let y = snow_year(&year(-20.0, 0.0), Day(YEAR));
    assert_eq!(y.snow_days, 0.0);
    assert!(!y.perennial);
}

#[test]
fn a_warm_year_has_no_snow() {
    // At 25 °C the logistic tail still snows 3e-5 mm a step, which the
    // first warm day melts: under a second of snow cover a year.
    let y = snow_year(&year(25.0, 100.0), Day(YEAR));
    assert!(y.snow_days < 1e-5, "{}", y.snow_days);
    assert!(!y.perennial);
}

#[test]
fn a_cold_wet_year_is_perennial() {
    let y = snow_year(&year(-15.0, 50.0), Day(YEAR));
    assert!(y.perennial);
    assert_eq!(y.snow_days, YEAR);
    assert_eq!(y.pack_end.len(), 12);
}

#[test]
fn a_winter_pack_melts_in_spring() {
    let y = snow_year(&seasons(), Day(YEAR));
    assert!(!y.perennial);
    assert!(
        y.snow_days > 6.0 * STEP && y.snow_days < 9.0 * STEP,
        "{}",
        y.snow_days
    );
    assert_eq!(*y.pack_end.last().unwrap(), 0.0);
}

#[test]
fn a_long_year_counts_its_whole_window() {
    let one = snow_year(&seasons(), Day(YEAR)).snow_days;
    let two = snow_year(&seasons(), Day(2.0 * YEAR)).snow_days;
    assert!((two - 2.0 * one).abs() < TIGHT);
    let decade = snow_year(&year(-15.0, 50.0), Day(10.0 * YEAR));
    assert_eq!(decade.snow_days, 10.0 * YEAR);
}

#[test]
fn melt_follows_bartolini() {
    // At mu = 0 the logistic is symmetric: half the days are below 0 °C
    // and E[T^2 | T > 0] = sigma^2, so the potential is 0.22 x 9 x 0.5 x 30.
    assert!((snow_share(0.0) - 0.5).abs() < TIGHT);
    assert!((melt_potential_mm(0.0, Day(MONTH)) - 29.7).abs() < TIGHT * 29.7);
    // Eq. 4 of Bartolini et al. (2011): at mu = -3 °C, 1 / (1 + e^(-3/s))
    // is about 0.860.
    assert!((snow_share(-3.0) - 0.860).abs() < 1e-3);
}

#[test]
fn the_page_checks_the_warm_branch() {
    // The page: at mu = 5 °C, sigma = 3 °C, c = 0.7 and 30 days the
    // potential is about 708 mm (numerical integral of Eq. 2). With
    // c = 0.22 that is 708 x 0.22 / 0.7.
    let expected = 708.0 * MELT_RATE / 0.7;
    let got = melt_potential_mm(5.0, Day(MONTH));
    assert!((got - expected).abs() < 0.5 * MELT_RATE / 0.7, "{got}");
}

#[test]
fn the_positive_moment_is_whole_at_zero() {
    // Exact: the unconditional E[T^2 1(T > 0)] at mu = 0 is sigma^2 / 2,
    // and both branches meet there.
    assert!((warm_square(0.0) - SIGMA * SIGMA / 2.0).abs() < TIGHT);
    assert!((warm_square(1e-12) - warm_square(-1e-12)).abs() < TIGHT);
}

#[test]
fn a_step_that_melts_out_counts_the_snow_over_the_melt() {
    // One step, no carry-over: the snow there is the snowfall, the melt
    // that takes it is the potential, so the share is their ratio.
    let step = SnowStep {
        celsius: 2.0,
        precipitation_mm: 100.0,
        sublimation_mm: 0.0,
        days: Day(MONTH),
    };
    let snowfall = 100.0 * snow_share(2.0);
    let potential = melt_potential_mm(2.0, Day(MONTH));
    assert!(snowfall < potential);
    let y = snow_year(&[step], Day(MONTH));
    assert!((y.snow_days - MONTH * snowfall / potential).abs() < TIGHT);
}

#[test]
fn sublimation_beyond_snowfall_leaves_no_ice() {
    // Without sublimation the trace is perennial: nothing melts at −60 °C.
    assert!(snow_year(&year(THIN_AIR_COLD, TRACE_MM), Day(YEAR)).perennial);
    let y = snow_year(&sublimating(SUBLIMATION_MM), Day(YEAR));
    assert!(!y.perennial);
    assert!(y.snow_days < YEAR, "{}", y.snow_days);
}

#[test]
fn unbounded_sublimation_empties_the_pack() {
    let y = snow_year(&sublimating(f64::INFINITY), Day(YEAR));
    assert!(!y.perennial);
    assert_eq!(y.snow_days, 0.0);
    assert!(y.pack_end.iter().all(|&p| p == 0.0));
}
