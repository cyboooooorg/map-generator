use super::*;
use crate::constants::{
    ASTRONOMICAL_UNIT, DAY, EARTH_MASS, EARTH_MEAN_RADIUS, JUPITER_MASS_PARAMETER, SOLAR_MASS,
};
use crate::giants::JUPITER_RADIUS;
use crate::heat::{ENVELOPED_K2_OVER_Q, ICY_K2_OVER_Q, ROCKY_K2_OVER_Q};
use crate::units::{Degree, Gyr, Year};

/// Definition: relative tolerance of a law checked against its own
/// formula rearranged by hand (round-off only).
const ROUND_OFF: f64 = 1e-12;

/// Source: moment of inertia factors `C / (M R²)` of the NASA NSSDCA fact
/// sheets (row "Moment of inertia (I/MR²)", read in study E1 Q1):
/// Mercury 0.35, Venus 0.337, Earth 0.3308, Moon 0.394.
const MERCURY_ALPHA: f64 = 0.35;
/// Source: as [`MERCURY_ALPHA`], Venus.
const VENUS_ALPHA: f64 = 0.337;
/// Source: as [`MERCURY_ALPHA`], Earth.
const EARTH_ALPHA: f64 = 0.3308;
/// Source: as [`MERCURY_ALPHA`], the Moon.
const MOON_ALPHA: f64 = 0.394;

/// Definition: the moment of inertia factor of a homogeneous sphere, 2/5,
/// an upper bound taken for Io and Titan (study E1 Q7).
const HOMOGENEOUS_ALPHA: f64 = 0.4;

/// Source: NASA NSSDCA fact sheets, mass (kg) and volumetric mean radius
/// (m) and semi-major axis (m): Mercury, eccentricity 0.2056.
const MERCURY: (f64, f64, f64, f64) = (0.330_10e24, 2.4397e6, 57.909e9, 0.2056);
/// Source: as [`MERCURY`], Venus (eccentricity 0.0068).
const VENUS: (f64, f64, f64, f64) = (4.8673e24, 6.0518e6, 108.21e9, 0.0068);
/// Source: as [`MERCURY`], Earth's semi-major axis and eccentricity.
const EARTH_ORBIT: (f64, f64) = (149.598e9, 0.0167);
/// Source: as [`MERCURY`], the Moon (mass, radius, semi-major axis,
/// eccentricity 0.0549).
const MOON: (f64, f64, f64, f64) = (0.073_46e24, 1.7374e6, 384.4e6, 0.0549);
/// Source: NASA NSSDCA Saturn fact sheet, mass, kg.
const SATURN_MASS: f64 = 568.32e24;

/// Source: JPL Solar System Dynamics, planetary satellite physical
/// parameters (GM, km³ s⁻², mean radius, km) and mean elements
/// (semi-major axis, km): Io.
const IO: (f64, f64, f64) = (5_959.915_47, 1_821.49, 421_800.0);
/// Source: as [`IO`], Titan.
const TITAN: (f64, f64, f64) = (8_978.137_1, 2_574.76, 1_221_900.0);

/// Source: Ribas et al. 2016 (A&A 596, A111) Table 1: Proxima's mass
/// 0.123 M☉, b's minimum mass 1.27 M⊕ and semi-major axis 0.0485 au;
/// its radius `R = M^0.274` (M⊕, R⊕), Barnes 2017 eq 20.
const PROXIMA: (f64, f64, f64, f64) = (0.123, 1.27, 0.0485, 0.274);

/// Source: Agol et al. 2021 (PSJ 2, 1; arXiv:2010.01074v2) Table 7,
/// p21: TRAPPIST-1's mass, 0.0898 ± 0.0023 M☉ (after Mann et al. 2019).
const TRAPPIST_STAR: f64 = 0.0898;
/// Source: Agol et al. 2021 Table 6, p21 ("Planetary parameters from
/// combining the transit-timing and photodynamic analysis"), central
/// values for b to h: radius (R⊕), mass (M⊕), semi-major axis (1e-2 au).
/// Read in the preprint's text.
const TRAPPIST: [(f64, f64, f64); 7] = [
    (1.116, 1.374, 1.154),
    (1.097, 1.308, 1.580),
    (0.788, 0.388, 2.227),
    (0.920, 0.692, 2.925),
    (1.045, 1.039, 3.849),
    (1.129, 1.321, 4.683),
    (0.755, 0.326, 6.189),
];

/// Source: the Solar System's age, 4.6 Gyr (NASA NSSDCA Sun fact sheet).
const SOLAR_SYSTEM_AGE: Gyr = Gyr(4.6);

/// Definition: 1 Gyr, a lower bound on the age of every exoplanet system
/// checked here (Proxima 4.85 Gyr, Ribas et al. 2016; TRAPPIST-1 7.6 Gyr,
/// Burgasser & Mamajek 2017).
const ONE_GYR: Gyr = Gyr(1.0);

/// Definition: the despinning times are checked from the fastest spin a
/// body is drawn, its break-up rate `sqrt(GM / R³)`, so each is an upper
/// bound (study E1 Q7).
fn break_up(mass: f64, radius: f64) -> Second {
    Second(TAU / (GRAVITATIONAL_CONSTANT * mass / radius.powi(3)).sqrt())
}

fn seconds(age: Gyr) -> Second {
    Second::from(Year::from(age))
}

fn rocky(host: f64, mass: f64, radius: f64, alpha: f64, a: f64, e: f64) -> Tide {
    Tide {
        host: Kilogram(host),
        mass: Kilogram(mass),
        radius: Metre(radius),
        moment_of_inertia: alpha,
        k2_over_q: ROCKY_K2_OVER_Q,
        semi_major_axis: Metre(a),
        eccentricity: e,
        obliquity: Radian(0.0),
    }
}

fn despun(tide: &Tide, age: Gyr) -> bool {
    spin_down(tide, break_up(tide.mass.0, tide.radius.0), seconds(age)) == SpinDown::Despun
}

#[test]
fn the_circular_rate_is_barnes_reduced_form() {
    // Barnes 2017 at e = 0, ψ = 0, Ω > n: dΩ/dt = −(3/2) G (k2/Q) M⋆² R³
    // / (r_g² M a⁶), with n² a³ = G (M + M⋆) (derived, study E1b §5).
    let tide = rocky(
        SOLAR_MASS.0,
        EARTH_MASS.0,
        EARTH_MEAN_RADIUS.0,
        EARTH_ALPHA,
        EARTH_ORBIT.0,
        0.0,
    );
    let expected = -1.5
        * GRAVITATIONAL_CONSTANT
        * ROCKY_K2_OVER_Q
        * SOLAR_MASS.0.powi(2)
        * EARTH_MEAN_RADIUS.0.powi(3)
        / (EARTH_ALPHA * EARTH_MASS.0 * EARTH_ORBIT.0.powi(6));
    let rate = tide.spin_rate(3.0 * tide.mean_motion());
    assert!(
        (rate / expected - 1.0).abs() < ROUND_OFF,
        "{rate} {expected}"
    );
}

#[test]
fn the_rate_is_constant_between_sign_flips_and_the_obliquity_brakes_below_2n() {
    // Barnes 2017 eq 1–2 and 5: above 2n the bracket is 4 + 30 e², the
    // obliquity term cancelling; between 1.5n and 2n it loses 4 sin²ψ.
    let mut tide = rocky(
        SOLAR_MASS.0,
        EARTH_MASS.0,
        EARTH_MEAN_RADIUS.0,
        EARTH_ALPHA,
        EARTH_ORBIT.0,
        0.1,
    );
    tide.obliquity = Radian::from(Degree(30.0));
    let n = tide.mean_motion();
    let (fast, faster) = (tide.spin_rate(2.5 * n), tide.spin_rate(40.0 * n));
    assert!((fast / faster - 1.0).abs() < ROUND_OFF);
    let slow = tide.spin_rate(1.75 * n);
    // Definition: e² at e = 0.1 and sin²ψ at ψ = 30°.
    let (e2, sin2) = (0.01, 0.25);
    let expected = (4.0 + 30.0 * e2 - 4.0 * sin2) / (4.0 + 30.0 * e2);
    assert!(
        (slow / fast - expected).abs() < ROUND_OFF,
        "{}",
        slow / fast
    );
}

#[test]
fn bodies_known_to_be_synchronous_or_resonant_are_despun_within_their_age() {
    // Mercury (3:2, NSSDCA), the Moon by the Earth at today's distance,
    // Io and Titan (synchronous, JPL SSD), from break-up.
    let mercury = rocky(
        SOLAR_MASS.0,
        MERCURY.0,
        MERCURY.1,
        MERCURY_ALPHA,
        MERCURY.2,
        MERCURY.3,
    );
    assert!(despun(&mercury, SOLAR_SYSTEM_AGE));
    let moon = rocky(EARTH_MASS.0, MOON.0, MOON.1, MOON_ALPHA, MOON.2, MOON.3);
    assert!(despun(&moon, SOLAR_SYSTEM_AGE));
    let jupiter = JUPITER_MASS_PARAMETER / GRAVITATIONAL_CONSTANT;
    let io = rocky(
        jupiter,
        IO.0 * 1e9 / GRAVITATIONAL_CONSTANT,
        IO.1 * 1e3,
        HOMOGENEOUS_ALPHA,
        IO.2 * 1e3,
        0.0,
    );
    assert!(despun(&io, SOLAR_SYSTEM_AGE));
    let mut titan = rocky(
        SATURN_MASS,
        TITAN.0 * 1e9 / GRAVITATIONAL_CONSTANT,
        TITAN.1 * 1e3,
        HOMOGENEOUS_ALPHA,
        TITAN.2 * 1e3,
        0.0,
    );
    titan.k2_over_q = ICY_K2_OVER_Q;
    assert!(despun(&titan, SOLAR_SYSTEM_AGE));
}

#[test]
fn close_in_planets_of_red_dwarfs_and_lava_worlds_despin() {
    // Proxima b (Ribas et al. 2016 §4.6: "most likely" synchronous or
    // 3:2) and TRAPPIST-1 b to h (thought synchronous, Agol et al. 2021),
    // within a lower bound of their ages; rocky planets on 1 to 3 day
    // orbits round a Sun-like star (#1048), within a million years.
    let earth = |mass: f64, radius: f64, host: f64, a: f64| {
        rocky(
            host * SOLAR_MASS.0,
            mass * EARTH_MASS.0,
            radius * EARTH_MEAN_RADIUS.0,
            EARTH_ALPHA,
            a * ASTRONOMICAL_UNIT.0,
            0.0,
        )
    };
    let proxima = earth(PROXIMA.1, PROXIMA.1.powf(PROXIMA.3), PROXIMA.0, PROXIMA.2);
    assert!(despun(&proxima, ONE_GYR));
    for (radius, mass, a) in TRAPPIST {
        // Definition: the table's semi-major axes are in 1e-2 au.
        assert!(despun(
            &earth(mass, radius, TRAPPIST_STAR, a / 100.0),
            ONE_GYR
        ));
    }
    for days in [1.0, 2.0, 3.0] {
        let period = days * DAY.0;
        let a = (GRAVITATIONAL_CONSTANT * SOLAR_MASS.0 * period * period / (TAU * TAU)).cbrt();
        let tide = earth(1.0, 1.0, 1.0, a / ASTRONOMICAL_UNIT.0);
        // Definition: a million years, in Gyr.
        assert!(despun(&tide, Gyr(1e-3)), "{days} d");
    }
}

#[test]
fn a_hot_jupiter_despins_quickly() {
    // Guillot et al. 1996 (ApJ 459, L35, eq 1): about 2e6 yr at 51 Peg b
    // (0.05 au); a Jupiter at 0.05 au round the Sun from its fastest
    // giant spin (0.40 of break-up), within 10 Myr.
    let mass = JUPITER_MASS_PARAMETER / GRAVITATIONAL_CONSTANT;
    let tide = Tide {
        host: SOLAR_MASS,
        mass: Kilogram(mass),
        radius: JUPITER_RADIUS,
        moment_of_inertia: JUPITER_MOMENT_OF_INERTIA,
        k2_over_q: ENVELOPED_K2_OVER_Q,
        // Definition: 0.05 au, 51 Peg b's distance in Guillot et al.
        semi_major_axis: Metre(0.05 * ASTRONOMICAL_UNIT.0),
        eccentricity: 0.0,
        obliquity: Radian(0.0),
    };
    // Definition: 0.40, the giants' fastest drawn fraction of break-up.
    let initial = Second(break_up(mass, tide.radius.0).0 / 0.40);
    assert_eq!(
        spin_down(&tide, initial, seconds(Gyr(1e-2))),
        SpinDown::Despun
    );
}

#[test]
fn the_sun_barely_slows_the_earth_and_never_despins_venus() {
    // Earth keeps its spin within 1 % over 4.6 Gyr from break-up (0.33 %,
    // derived, study E1 Q7 with Barnes's factor); Venus is not
    // synchronous (NSSDCA: a 243-day retrograde day against a 225-day
    // year).
    let earth = rocky(
        SOLAR_MASS.0,
        EARTH_MASS.0,
        EARTH_MEAN_RADIUS.0,
        EARTH_ALPHA,
        EARTH_ORBIT.0,
        EARTH_ORBIT.1,
    );
    let initial = break_up(EARTH_MASS.0, EARTH_MEAN_RADIUS.0);
    let SpinDown::Spinning(period) = spin_down(&earth, initial, seconds(SOLAR_SYSTEM_AGE)) else {
        panic!("the Earth despun");
    };
    // Definition: 1 %, the slowing allowed.
    assert!(
        period.0 / initial.0 - 1.0 < 0.01,
        "{}",
        period.0 / initial.0
    );
    let venus = rocky(
        SOLAR_MASS.0,
        VENUS.0,
        VENUS.1,
        VENUS_ALPHA,
        VENUS.2,
        VENUS.3,
    );
    assert!(!despun(&venus, SOLAR_SYSTEM_AGE));
}

#[test]
fn barnes_earth_synchronises_from_a_three_day_start_in_about_four_and_a_half_gyr() {
    // Barnes 2017 abstract: "Earth … synchronized after 4.5 Gyr if its
    // initial rotation period was 3 days", with his fiducial k2 0.3 and
    // Q 12 (p12–13). Study E1 found 6.6 Gyr with this law (a factor 1.47).
    let mut earth = rocky(
        SOLAR_MASS.0,
        EARTH_MASS.0,
        EARTH_MEAN_RADIUS.0,
        EARTH_ALPHA,
        EARTH_ORBIT.0,
        0.0,
    );
    // Source: Barnes 2017 p12–13, k2 = 0.3 and Q = 12.
    earth.k2_over_q = 0.3 / 12.0;
    let initial = Second(3.0 * DAY.0);
    let years = |gyr: f64| seconds(Gyr(gyr));
    // Definition: a factor 1.5 either side of Barnes's 4.5 Gyr.
    let (early, late) = (4.5 / 1.5, 4.5 * 1.5);
    assert!(matches!(
        spin_down(&earth, initial, years(early)),
        SpinDown::Spinning(_)
    ));
    assert_eq!(spin_down(&earth, initial, years(late)), SpinDown::Despun);
}

#[test]
fn a_body_born_slow_is_despun_and_a_polar_spin_on_a_circle_keeps_its_rate_below_2n() {
    let mut tide = rocky(
        SOLAR_MASS.0,
        EARTH_MASS.0,
        EARTH_MEAN_RADIUS.0,
        EARTH_ALPHA,
        EARTH_ORBIT.0,
        0.0,
    );
    let n = tide.mean_motion();
    assert_eq!(
        spin_down(&tide, Second(TAU / n), seconds(ONE_GYR)),
        SpinDown::Despun
    );
    // ψ = 90°, e = 0: the bracket is 0 between 1.5n and 2n.
    tide.obliquity = Radian::from(Degree(90.0));
    let initial = Second(TAU / (1.75 * n));
    let SpinDown::Spinning(period) = spin_down(&tide, initial, seconds(ONE_GYR)) else {
        panic!("despun");
    };
    assert!((period.0 / initial.0 - 1.0).abs() < 1e-9);
}

#[test]
fn the_pseudo_synchronous_ratio_is_one_plus_six_e_squared_at_small_e() {
    // Leconte et al. 2010 p5: ω_eq = (1 + 6 e²) n to second order.
    assert_eq!(pseudo_synchronous_ratio(0.0), 1.0);
    for e in [0.01, 0.03, 0.05] {
        let ratio = pseudo_synchronous_ratio(e);
        // Definition: the fourth-order remainder stays below e⁴.
        assert!(
            (ratio - (1.0 + 6.0 * e * e)).abs() < e.powi(4),
            "{e}: {ratio}"
        );
    }
}

#[test]
fn the_roche_break_up_fraction_is_the_root_of_eight_over_twenty_seven() {
    assert!((ROCHE_BREAK_UP_FRACTION - (8.0_f64 / 27.0).sqrt()).abs() < 1e-16);
    // The equatorial radius at break-up is 1.5 times the polar one: the
    // pole's potential GM/R_p equals the equator's GM/R_e + ½ Ω² R_e².
    let (gm, polar) = (1.0, 1.0);
    let omega = ROCHE_BREAK_UP_FRACTION;
    let equator = (gm / (omega * omega)).cbrt();
    assert!((equator / polar - 1.5).abs() < ROUND_OFF);
    let pole = gm / polar;
    let at_equator = gm / equator + 0.5 * omega * omega * equator * equator;
    assert!((pole - at_equator).abs() < ROUND_OFF);
}

/// Barnes & O'Brien 2002's case of HD 209458b (§ 4): `M_* = 1.1 M☉`,
/// `M_p = 0.69 M_J`, `a_p = 0.0468 au`, `R_p = 1.35 R_J`, `Q_p = 1e5` with
/// `k2_p = 0.5`, `T = 5 Gyr`: eq 8 gives about 7.1e-7 Earth masses
/// (7.136e-7 evaluated by hand; tolerance: the rounding of that value).
#[test]
fn hd_209458_b_keeps_only_a_tiny_moon() {
    let jupiter = Kilogram(JUPITER_MASS_PARAMETER / GRAVITATIONAL_CONSTANT);
    let bound = max_moon_mass(
        Kilogram(1.1 * SOLAR_MASS.0),
        Kilogram(0.69 * jupiter.0),
        Metre(1.35 * JUPITER_RADIUS.0),
        Metre(0.0468 * ASTRONOMICAL_UNIT.0),
        0.5 / 1e5,
        Second::from(Year::from(Gyr(5.0))),
    );
    let earths = bound.0 / EARTH_MASS.0;
    assert!((earths / 7.136e-7 - 1.0).abs() < 1e-3, "{earths}");
}

#[test]
fn the_moon_reaches_57_earth_radii() {
    let (m, r) = (5.972e24, 6.371e6);
    let a = migrated_axis(
        Metre(3.772 * r),
        6e-3,
        Kilogram(0.0123 * m),
        Kilogram(m),
        Metre(r),
        Second(4.5 * 3.156e16),
    );
    assert!((a.0 / r - 56.8).abs() < 0.2, "{}", a.0 / r);
}

#[test]
fn a_heavy_moon_corotates() {
    let (m, r) = (5.972e24, 6.371e6);
    let (moon, inertia) = (Kilogram(0.03 * m), 0.3307 * m * r * r);
    let a = corotation_axis(3.5e34, inertia, moon, Kilogram(m)).expect("a root");
    let gm = GRAVITATIONAL_CONSTANT * m;
    let spin = (3.5e34 - moon.0 * (gm * a.0).sqrt()) / inertia;
    let n = (gm / a.0.powi(3)).sqrt();
    assert!((spin / n - 1.0).abs() < 1e-9, "{}", spin / n - 1.0);
}

/// Source: JPL satellite physical parameters and mean elements (ssd.jpl.nasa.gov):
/// Enceladus 1.08e20 kg, a = 2.3802e8 m, P = 1.370 d.
fn enceladus() -> Orbiter {
    Orbiter {
        mass: Kilogram(1.08e20),
        semi_major_axis: Metre(2.3802e8),
        period: Second(1.370 * DAY.0),
    }
}

/// Source: as [`enceladus`], Dione 1.095e21 kg (JPL planetary satellite
/// physical parameters; Saturn 5.683e26 kg, NASA Saturn fact sheet), a = 3.774e8 m, P = 2.737 d.
fn dione() -> Orbiter {
    Orbiter {
        mass: Kilogram(1.095e21),
        semi_major_axis: Metre(3.774e8),
        period: Second(2.737 * DAY.0),
    }
}

/// Source: as [`enceladus`], Io 8.93e22 kg, a = 4.217e8 m, P = 1.769 d.
fn io() -> Orbiter {
    Orbiter {
        mass: Kilogram(8.93e22),
        semi_major_axis: Metre(4.217e8),
        period: Second(1.769 * DAY.0),
    }
}

/// Source: NASA NSSDCA fact sheets: Saturn 5.683e26 kg, equatorial
/// radius 6.0268e7 m.
const SATURN: (Kilogram, Metre) = (Kilogram(5.683e26), Metre(6.0268e7));
/// Source: as [`SATURN`], Jupiter 1.898e27 kg, 7.149e7 m.
const JUPITER: (Kilogram, Metre) = (Kilogram(1.898e27), Metre(7.149e7));

/// Source: Saturn's k2/Q on Enceladus, (2.3 +/- 0.7)e-4 (Lainey et al. 2012,
/// arXiv:1204.0895).
const SATURN_K2_OVER_Q: f64 = 2.3e-4;

/// Source: age of the Solar System, 4.57 Gyr (Connelly et al. 2012).
fn age() -> Second {
    Second::from(Year::from(Gyr(4.57)))
}

#[test]
fn enceladus_and_dione_heat_as_observed() {
    // Source: the band is Park et al. 2024's 18 GW low end, as quoted by
    // Miles et al. 2025 (Sci. Adv., PMC12594170), to Miles et al. 2025's
    // 54 GW bound on the total loss.
    let heat = pair_heat(SATURN.1, SATURN_K2_OVER_Q, enceladus(), dione());
    assert!((18e9..54e9).contains(&heat.0), "{heat:?}");
}

#[test]
fn locking_gives_saturn_and_jupiter_their_measured_dissipation() {
    // Calibration: the bands are legacy's acceptance bands around the
    // measured values, Saturn (2.3 +/- 0.7)e-4 (Lainey et al. 2012,
    // arXiv:1204.0895) and Jupiter (1.102 +/- 0.203)e-5 (Lainey et al. 2009).
    let saturn = locked_k2_over_q(SATURN.0, SATURN.1, enceladus(), age());
    assert!((1.5e-4..3.5e-4).contains(&saturn), "Saturn {saturn}");
    let jupiter = locked_k2_over_q(JUPITER.0, JUPITER.1, io(), age());
    assert!((0.6e-5..1.6e-5).contains(&jupiter), "Jupiter {jupiter}");
}

#[test]
fn a_heavier_outer_moon_takes_more_heat() {
    let heavy = Orbiter {
        mass: Kilogram(1e23),
        ..dione()
    };
    let heat = pair_heat(SATURN.1, SATURN_K2_OVER_Q, enceladus(), heavy).0;
    let real = pair_heat(SATURN.1, SATURN_K2_OVER_Q, enceladus(), dione()).0;
    let n0 = enceladus().mean_motion();
    let free = torque(SATURN.1, SATURN_K2_OVER_Q, &enceladus()) * (n0 - heavy.mean_motion());
    assert!(heat > real && heat < free, "{real} < {heat} < {free}");
}

#[test]
fn the_tide_that_rounds_an_orbit_is_the_tide_that_heats() {
    // At constant angular momentum an eccentric orbit holds e² G M m / (2a)
    // more than the round one, and e² falls twice as fast as e.
    let (host, io) = (JUPITER.0, io());
    /// Definition: any radius; the identity holds for all.
    const RADIUS: Metre = Metre(1.8e6);
    let (radius, k2_over_q) = (RADIUS, crate::heat::ROCKY_K2_OVER_Q);
    let time = circularisation_time(host, io.mass, radius, io.semi_major_axis, k2_over_q);
    let power = crate::heat::tidal(host, radius, io.semi_major_axis, 1.0, k2_over_q);
    let energy = GRAVITATIONAL_CONSTANT * host.0 * io.mass.0 / io.semi_major_axis.0;
    assert!((power.0 * time.0 / energy - 1.0).abs() < 1e-12);
}

#[test]
fn an_eccentricity_decays_to_the_forced_one_and_no_further() {
    let left = |forced, age| damped_eccentricity(0.01, forced, Second(1.0), Second(age));
    assert_eq!(left(0.0, 0.0), 0.01);
    assert!((left(0.0, 1.0) / (0.01 / std::f64::consts::E) - 1.0).abs() < 1e-12);
    assert_eq!(left(0.0, 1e6), 0.0);
    assert!(left(0.004, 1.0) > 0.004);
    assert_eq!(left(0.004, 1e6), 0.004);
    // A resonance holds a rounder orbit up.
    assert_eq!(left(0.02, 0.0), 0.02);
}
