use super::*;
use crate::constants::SOLAR_IRRADIANCE;
use crate::units::Degree;
use std::f64::consts::FRAC_PI_2;

/// Source: Earth's obliquity at J2000, 23.439° (IAU 2006 precession,
/// Capitaine et al. 2003, ε₀ = 84 381.406″), rounded to 23.44° as in the
/// legacy test and the axial tilt page.
const EARTH_TILT: f64 = 23.44;

/// Source: the annual insolation of the axial tilt page (Nadeau &
/// McGehee 2021, doi:10.1016/j.jmaa.2021.125129, with 1361 W/m²), as
/// `(tilt °, equator W/m², pole W/m²)`; ported from `legacy-final`
/// `climate.rs` `annual_insolation_is_the_exact_mean_of_the_daily_one`.
const NADEAU_MCGEHEE: [(f64, f64, f64); 4] = [
    (0.0, 433.2, 0.0),
    (23.44, 415.5, 172.3),
    (45.0, 372.5, 306.3),
    (90.0, 275.8, 433.2),
];

/// Definition: tolerance on a value of [`NADEAU_MCGEHEE`], W/m² (its last
/// digit, rounded up as in the legacy test).
const WATT_TOLERANCE: f64 = 1.0;

/// Source: the tilts either side of 53.9°, where the poles overtake the
/// equator in the exact annual mean (legacy test; Nadeau & McGehee 2017,
/// doi:10.1016/j.icarus.2017.01.040, "about the same yearly insolation"
/// at 54°).
const CROSSOVER: (f64, f64) = (53.8, 54.0);

/// Source: the tilts the legacy test checks the global mean at.
const GLOBAL_MEAN_TILTS: [f64; 4] = [0.0, 23.44, 60.0, 90.0];

/// Definition: latitude rows of the legacy global-mean sum (midpoint
/// rule in latitude).
const GLOBAL_MEAN_ROWS: usize = 360;

/// Definition: tolerance of the legacy midpoint sum in latitude.
const GLOBAL_MEAN_TOLERANCE: f64 = 2e-3;

/// Definition: tolerance of the exact global mean, `moment(0, 0, 1)`.
const EXACT_MEAN_TOLERANCE: f64 = 1e-9;

/// Source: the North Pole's daily insolation at the June solstice of
/// Earth, 541 W/m² (1.59 of `S₀/4`; Nadeau & McGehee 2021 eq. 45–47,
/// legacy `daily_insolation` doc comment).
const SOLSTICE_POLE: f64 = 541.0;

/// Source: the tilts of Ward's check: none, Earth's, the tilt where
/// `P₂(cos ε)` vanishes (54.7°, `cos² ε = 1/3`) and a planet on its side.
const WARD_TILTS: [f64; 4] = [0.0, 23.44, 54.7, 90.0];

/// Source: the `P₂` coefficient of the annual insolation,
/// `s₂ = −(5/8) P₂(cos ε)`: Nadeau & McGehee 2021 (Theorem 1.1, eq. 39,
/// `A₂ = −5/8`), after Ward 1974 (J. Geophys. Res. 79, 3375); study 42
/// § 12, `planet-atmospheres.md`.
const WARD_FACTOR: f64 = -5.0 / 8.0;

/// Definition: tolerance on Ward's `s₂`.
const WARD_TOLERANCE: f64 = 1e-5;

/// Source: the first harmonic of the seasonal `P₁` insolation of Earth,
/// 0.796 of `S₀/4` (North, Cahalan & Coakley 1981, Rev. Geophys. 19, 91,
/// "S₁₁"; study 42 § 7, reproduced by the daily-mean formula).
const NCC81_P1: f64 = 0.796;

/// Definition: tolerance on [`NCC81_P1`] (its last digit, doubled).
const NCC81_TOLERANCE: f64 = 0.002;

/// Source: the eccentricities and step counts of study 42 § 8 (the table
/// of midpoint means): 12 steps up to e = 0.3, 48 at 0.5, 96 at 0.7.
const STEP_COUNTS: [(f64, usize); 4] = [(0.0, 12), (0.3, 12), (0.5, 48), (0.7, 96)];

/// Definition: an eccentricity past 0.95, where the cap binds.
const CAPPED_ECCENTRICITY: f64 = 0.97;

/// Definition: an eccentricity under the cap.
const HIGH_ECCENTRICITY: f64 = 0.9;

/// Definition: the two stars' circular fluxes of the step-mean check.
const TWO_STARS: [f64; 2] = [0.7, 0.3];

/// Definition: the eccentricities of the step-mean check.
const STEP_MEAN_ECCENTRICITIES: [f64; 3] = [0.5, 0.9, 0.97];

/// Definition: the perihelion longitude of the step-mean check, radians.
const STEP_MEAN_PERIHELION: f64 = 1.0;

/// Definition: relative tolerance of the exact step means.
const STEP_MEAN_TOLERANCE: f64 = 1e-12;

/// Definition: the eccentricity of the perihelion check.
const PERIHELION_ECCENTRICITY: f64 = 0.3;

/// Definition: the share of the obliquity the declination of the
/// perihelion step must reach when the perihelion is at the northern
/// summer solstice (the step's middle is within half a step of it).
const NEAR_SOLSTICE: f64 = 0.9;

/// Definition: tolerance of a closed form against its quadrature.
const QUADRATURE_TOLERANCE: f64 = 1e-12;

/// Definition: tolerance of Kepler's equation solved.
const KEPLER_CHECK: f64 = 1e-11;

/// `∫ f` from `a` to `b` by the 16-point Gauss–Legendre rule.
fn gauss(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let (centre, half) = (0.5 * (a + b), 0.5 * (b - a));
    GAUSS_NODES
        .iter()
        .zip(GAUSS_WEIGHTS)
        .map(|(node, weight)| weight * (f(centre - half * node) + f(centre + half * node)))
        .sum::<f64>()
        * half
}

/// W/m² for an insolation relative to `S₀/4`, with the Sun's 1361 W/m²
/// (Nadeau & McGehee's tables use the same).
fn watts(s: f64) -> f64 {
    s * SOLAR_IRRADIANCE.0 / 4.0
}

fn tilt(degrees: f64) -> Radian {
    Radian::from(Degree(degrees))
}

fn fraction(e: f64) -> Fraction {
    Fraction::new(e).expect("an eccentricity in 0 to 1")
}

#[test]
fn annual_insolation_is_the_exact_mean_of_the_daily_one() {
    let at = |latitude_deg: f64, degrees: f64| {
        let table = AnnualInsolation::new(tilt(degrees));
        watts(table.at(Radian::from(Degree(latitude_deg)).0.sin()))
    };
    for (degrees, equator, pole) in NADEAU_MCGEHEE {
        assert!(
            (at(0.0, degrees) - equator).abs() < WATT_TOLERANCE,
            "{degrees}: {}",
            at(0.0, degrees)
        );
        assert!(
            (at(90.0, degrees) - pole).abs() < WATT_TOLERANCE,
            "{degrees}: {}",
            at(90.0, degrees)
        );
    }
    // The poles overtake the equator at 53.9°, not at 54.7° as the
    // two-term series had it.
    let (below, above) = CROSSOVER;
    assert!(at(90.0, below) < at(0.0, below));
    assert!(at(90.0, above) > at(0.0, above));
    // The tilt moves the light, not its global mean.
    for degrees in GLOBAL_MEAN_TILTS {
        let table = AnnualInsolation::new(tilt(degrees));
        let (mut sum, mut weight) = (0.0, 0.0);
        for k in 0..GLOBAL_MEAN_ROWS {
            let latitude = ((k as f64 + 0.5) / GLOBAL_MEAN_ROWS as f64 - 0.5) * PI;
            sum += table.at(latitude.sin()) * latitude.cos();
            weight += latitude.cos();
        }
        assert!(
            (sum / weight - 1.0).abs() < GLOBAL_MEAN_TOLERANCE,
            "{degrees}: {}",
            sum / weight
        );
        let exact = table.moment(0, 0.0, 1.0);
        assert!(
            (exact - 1.0).abs() < EXACT_MEAN_TOLERANCE,
            "{degrees}: {exact}"
        );
    }
    // The pole at the June solstice: lit around the clock.
    let solstice = daily_insolation(
        Radian(FRAC_PI_2),
        declination(tilt(EARTH_TILT), Radian(FRAC_PI_2)),
    );
    assert!((watts(solstice) - SOLSTICE_POLE).abs() < WATT_TOLERANCE);
}

#[test]
fn the_annual_p2_moment_is_ward_s() {
    for degrees in WARD_TILTS {
        let table = AnnualInsolation::new(tilt(degrees));
        let s2 = 5.0 * table.moment(2, 0.0, 1.0);
        let ward = WARD_FACTOR * legendre(2, tilt(degrees).0.cos());
        assert!((s2 - ward).abs() < WARD_TOLERANCE, "{degrees}: {s2} {ward}");
    }
}

#[test]
fn moments_are_odd_or_even_and_add_up() {
    let table = AnnualInsolation::new(tilt(EARTH_TILT));
    for n in 0..MODES {
        let parity = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
        let north = table.moment(n, 0.0, 1.0);
        let south = table.moment(n, -1.0, 0.0);
        assert!((south - parity * north).abs() < QUADRATURE_TOLERANCE, "{n}");
        let split = table.moment(n, -0.3, 0.55) + table.moment(n, 0.55, 0.9);
        assert!((split - table.moment(n, -0.3, 0.9)).abs() < QUADRATURE_TOLERANCE);
    }
}

#[test]
fn earth_seasonal_p1_is_ncc81_s() {
    let seasons = Seasons::new(tilt(EARTH_TILT), fraction(0.0), Radian(0.0));
    let k_steps = seasons.steps();
    let (mut re, mut im) = (0.0, 0.0);
    for k in 0..k_steps {
        let delta = seasons.declination(k);
        let edge = delta.0.cos();
        let p1 = 1.5
            * integrate(
                |x| seasons.distance_factor(k) * x * daily_insolation(Radian(x.asin()), delta),
                -1.0,
                1.0,
                &[-edge, edge],
            );
        let phase = TAU * (k as f64 + 0.5) / k_steps as f64;
        re += p1 * phase.cos();
        im += p1 * phase.sin();
    }
    let amplitude = 2.0 / k_steps as f64 * re.hypot(im);
    assert!(
        (amplitude - NCC81_P1).abs() < NCC81_TOLERANCE,
        "{amplitude}"
    );
}

#[test]
fn step_count_follows_eccentricity() {
    let steps = |e: f64| Seasons::new(tilt(EARTH_TILT), fraction(e), Radian(0.0)).steps();
    for (e, expected) in STEP_COUNTS {
        assert_eq!(steps(e), expected, "{e}");
    }
    assert!(steps(HIGH_ECCENTRICITY) <= MAX_STEPS);
    assert_eq!(steps(CAPPED_ECCENTRICITY), MAX_STEPS);
}

#[test]
fn steps_mean_to_the_orbit_mean_over_two_stars() {
    for e in STEP_MEAN_ECCENTRICITIES {
        let seasons = Seasons::new(tilt(EARTH_TILT), fraction(e), Radian(STEP_MEAN_PERIHELION));
        let k_steps = seasons.steps();
        let mean: f64 = TWO_STARS
            .iter()
            .map(|flux| {
                (0..k_steps)
                    .map(|k| flux * seasons.distance_factor(k))
                    .sum::<f64>()
                    / k_steps as f64
            })
            .sum();
        let orbit = TWO_STARS.iter().sum::<f64>() / (1.0 - e * e).sqrt();
        assert!(
            (mean / orbit - 1.0).abs() < STEP_MEAN_TOLERANCE,
            "{e}: {mean} {orbit}"
        );
    }
}

#[test]
fn perihelion_convention() {
    let epsilon = tilt(EARTH_TILT);
    let brightest = |seasons: &Seasons| {
        (0..seasons.steps())
            .max_by(|&a, &b| {
                seasons
                    .distance_factor(a)
                    .total_cmp(&seasons.distance_factor(b))
            })
            .expect("steps")
    };
    // Perihelion at the northern summer solstice.
    let summer = Seasons::new(
        epsilon,
        fraction(PERIHELION_ECCENTRICITY),
        Radian(FRAC_PI_2),
    );
    let k = brightest(&summer);
    let highest = (0..summer.steps())
        .max_by(|&a, &b| summer.declination(a).0.total_cmp(&summer.declination(b).0))
        .expect("steps");
    assert_eq!(k, highest);
    assert!(summer.declination(k).0 > NEAR_SOLSTICE * epsilon.0);
    // Perihelion at the spring equinox, where step 0 starts: steps 0 and
    // K − 1 straddle it and get the same light.
    let spring = Seasons::new(epsilon, fraction(PERIHELION_ECCENTRICITY), Radian(0.0));
    let last = spring.steps() - 1;
    assert!(brightest(&spring) == 0 || brightest(&spring) == last);
    assert!(
        (spring.distance_factor(0) - spring.distance_factor(last)).abs() < QUADRATURE_TOLERANCE
    );
    // Step 0 starts at the equinox, so its declination is northern.
    assert!(spring.declination(0).0 > 0.0);
    assert!(spring.declination(last).0 < 0.0);
}

#[test]
fn kepler_round_trip() {
    for e in [0.0, 0.3, 0.9, 0.97] {
        for mean in [-3.0, -0.5, 0.0, 0.01, 1.0, 3.1, 7.0] {
            let big_e = eccentric_anomaly(Radian(mean), fraction(e)).0;
            assert!(
                (big_e - e * big_e.sin() - mean).abs() < KEPLER_CHECK,
                "{e} {mean}"
            );
            // The true anomaly winds with the eccentric one.
            let nu = true_anomaly(Radian(big_e), fraction(e)).0;
            assert!((nu - big_e).abs() < PI, "{e} {mean}");
            let r = 1.0 - e * big_e.cos();
            assert!((r * nu.cos() - (big_e.cos() - e)).abs() < KEPLER_CHECK);
        }
    }
}

#[test]
fn legendre_integral_is_the_quadrature_of_legendre() {
    for n in 0..=8 {
        let closed = legendre_integral(n, -0.4, 0.85);
        let numeric = integrate(|x| legendre(n, x), -0.4, 0.85, &[]);
        assert!((closed - numeric).abs() < QUADRATURE_TOLERANCE, "{n}");
    }
    assert!((legendre(2, 0.5) + 0.125).abs() < QUADRATURE_TOLERANCE);
    assert!((legendre(3, 0.5) + 0.4375).abs() < QUADRATURE_TOLERANCE);
}

#[test]
fn gauss_legendre_table_is_exact_to_degree_31() {
    // Abramowitz & Stegun Table 25.4: the weights sum to 2 and the rule
    // integrates x^30 over [-1, 1] exactly, 2/31.
    let sum: f64 = GAUSS_WEIGHTS.iter().sum::<f64>() * 2.0;
    assert!((sum - 2.0).abs() < QUADRATURE_TOLERANCE);
    let x30 = gauss(|x| x.powi(30) + x.powi(31), -1.0, 1.0);
    assert!((x30 - 2.0 / 31.0).abs() < QUADRATURE_TOLERANCE);
}

/// `(1 − x²) P′ₙ` is the identity's value: against `(1 − x²)` times a
/// centred difference of [`legendre`], and exactly 0 at the poles.
#[test]
fn legendre_slope_is_the_identity() {
    /// Definition: the step of the centred difference.
    const STEP: f64 = 1e-6;
    /// Definition: the centred difference's error at [`STEP`], bounded by
    /// its truncation `STEP² max|P‴ₙ| / 6` (2.1 × 10⁻¹⁰, `P‴₆(1)` = 1260)
    /// plus its rounding `ε max|Pₙ| / STEP` (2.2 × 10⁻¹⁰), with a margin.
    const DIFFERENCE_ERROR: f64 = 1e-8;
    for n in 0..=6 {
        for x in [-0.9, 0.0, 0.37, 0.95] {
            let difference = (legendre(n, x + STEP) - legendre(n, x - STEP)) / (2.0 * STEP);
            let expected = (1.0 - x * x) * difference;
            let slope = legendre_slope(n, x);
            assert!(
                (slope - expected).abs() <= DIFFERENCE_ERROR,
                "n = {n}, x = {x}: {slope} against {expected}"
            );
        }
        assert_eq!(legendre_slope(n, 1.0), 0.0, "n = {n}, x = 1");
        assert_eq!(legendre_slope(n, -1.0), 0.0, "n = {n}, x = -1");
    }
}
