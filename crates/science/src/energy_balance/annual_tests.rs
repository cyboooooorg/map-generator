use super::*;
use crate::energy_balance::diffusion::{
    D_E, DIFFUSION_REFERENCE_TEMPERATURE, EARTH_AIR, EARTH_SIDEREAL_DAY, diffusion,
};
use crate::radiation::gases::PartialPressures;
use crate::radiation::gases::heat_capacity::{HeatGas, molar_heat_capacity};
use crate::radiation::test_points::{EARTH_B, EARTH_CO_ALBEDOS, EARTH_Q};
use crate::units::{Degree, Radian, Second};

/// Source: Earth's obliquity at J2000, 23.439° (IAU 2006 precession,
/// Capitaine et al. 2003), rounded to 23.44° as in the insolation tests.
const EARTH_TILT: f64 = 23.44;

/// Source: Earth's global-mean surface temperature of the fit, K (study
/// 42, § 4; the solver's Earth).
const EARTH_MEAN: f64 = 288.0;

/// Source: the observed second Legendre mode of Earth's annual-mean
/// surface temperature, −28.0 °C (North, Cahalan & Coakley 1981, p. 96).
const OBSERVED_T2: f64 = -28.0;

/// Source: the self-consistent fit of `D_E` with modes 2 to 6 and the
/// exact insolation, 0.4937 W m⁻² K⁻¹ (study 42, § 4, Wiki 86e8844,
/// derived), and the tolerance the plan of #796 gives it.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_D_E: (f64, f64) = (0.4937, 0.001);

/// Definition: how close [`D_E`] stands to its fit, the rounding of a
/// constant to three decimals.
const D_E_ROUNDING: f64 = 5e-4;

/// Source: `T₄` at Earth's edge with modes 2 to 6, −3.0 °C (study 42,
/// § 4, derived; NCC81 p. 97 observe −3.5 °C), with the plan's tolerance.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_T4: (f64, f64) = (-3.0, 0.15);

/// Source: Earth's annual equator-to-pole contrast with modes 2 to 6,
/// 44.5 K (42.0 K with two modes), "a check it was not fitted on" (study
/// 42, § 4, Wiki 86e8844, derived; `docs/science/
/// energy-balance-climate.md`, "Calibrations"), with the `T₄` it comes
/// with, −3.0 °C, as `(K, T₄ °C)`.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_CONTRAST: (f64, f64) = (44.5, -3.0);

/// Definition: the tolerance on [`STUDY_CONTRAST`], K: the rounding of
/// the printed values to one decimal (0.05 K).
const PRINTED_ROUNDING: f64 = 0.05;

/// Source: Earth's edge at 288 K with modes 2 to 6, `x_s = 0.893`
/// (study 42, § 5, derived), with the plan's tolerance.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_EDGE: (f64, f64) = (0.893, 0.003);

/// Source: the lower turning point of Earth's branch with modes 2 to 6,
/// 255.70 K at `x_s = 0.192` (study 42, § 5, Wiki 86e8844, derived), as
/// `(K, tolerance, x_s, tolerance)` with the plan's tolerances.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_COVERED: (f64, f64, f64, f64) = (255.70, 0.05, 0.192, 0.005);

/// Source: the upper turning point, 292.71 K at `x_s = 0.991` (study 42,
/// § 5, Wiki 86e8844, derived), as [`STUDY_COVERED`].
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_FREE: (f64, f64, f64, f64) = (292.71, 0.05, 0.991, 0.003);

/// Definition: a mean between the lower turning point (255.70 K) and
/// `T₀(0) = 260.6 K` (study 42, § 5 table), where two edges solve it.
const TWO_ROOTS_MEAN: f64 = 258.0;

/// Definition: the step of the finite difference of `T₀(x_s)` in the
/// branch test.
const SLOPE_STEP: f64 = 1e-4;

/// Definition: a margin past either turning point, K.
const PAST_BRANCH: f64 = 0.5;

/// Definition: the tilts of the branch test, 0° to 90° in steps of 5°.
const TILT_STEP: usize = 5;

/// Definition: the edges of the fine scan of the branch test.
const FINE_GRID: usize = 512;

/// Definition: how far [`Annual::branch`]'s turning points may stand
/// from the fine scan's, K.
const TURNING_TOLERANCE: f64 = 0.01;

/// Source: a tilt past 53.9° (derived: the pole's annual light passes the
/// equator's; Nadeau & McGehee 2017 print about 54°), where the ice forms
/// as a belt (Rose, Cronin & Bitz 2017, *ApJ* 846, 28, § 2).
const BELT_TILT: f64 = 75.0;

/// Source: Rose, Cronin & Bitz 2017's heat-transport efficiency of
/// present-day Earth, `δ = D/B ≈ 0.31` (eq. 11c, p. 6, after North 1975b).
const ROSE_DELTA: f64 = 0.31;

/// Source: the minimum radiative forcing for an ice-free planet at
/// `δ = 0.31`, from Rose et al. 2017's eq. 21: "an ice-free climate is
/// possible for q ≥ 1.2 for β = 23.5° … for β = 90°, the condition is
/// q ≥ 1.06" (p. 7), as `(tilt °, q_free)`.
const ROSE_Q_FREE: [(f64, f64); 2] = [(23.5, 1.2), (90.0, 1.06)];

/// Definition: the plan's tolerance on [`ROSE_Q_FREE`].
const ROSE_TOLERANCE: f64 = 0.02;

/// Source: the coexistence band of a 90° tilt at Earth's law inputs, the
/// ice-free state's lowest mean and the belt branch's maximum, 276.37 to
/// 279.24 K (study 42, § 10, Wiki 86e8844, derived), with the plan's
/// tolerance: a departure, the branch rule keeps the belt in it.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_POLAR_BAND: (f64, f64, f64) = (276.37, 279.24, 0.05);

/// Definition: a tilt of 90°.
const SIDEWAYS: f64 = 90.0;

/// Source: Mars's surface pressure, about 6 mbar, of CO₂ (study 42, § 9).
const MARS_CO2_BAR: f64 = 0.006;

/// Source: Mars's sidereal rotation, 350.891 982 26° per day (Archinal
/// et al. 2018, IAU WGCCRE 2015 report, *Celest. Mech. Dyn. Astr.* 130,
/// 22), 88 642.66 s; the NASA Mars Fact Sheet rounds it to 24.6229 h.
const MARS_SIDEREAL_DAY: f64 = 88_642.66;

/// Source: Mars's diffusion against Earth's, `D ≈ 0.0023 D_E` (study 42,
/// § 9, derived from Williams & Kasting 1997's eq. 9), with the plan's
/// 10 %.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const STUDY_MARS: (f64, f64) = (0.0023, 0.1);

/// Source: the specific heat of CO₂ the study takes, about 0.84 J g⁻¹
/// K⁻¹, and its molar mass, 44 g/mol (study 42, § 9), with a tolerance
/// of their last digit.
const MARS_CP_AND_M: (f64, f64, f64) = (840.0, 44.0e-3, 0.01);

/// Definition: the edge of the airless test, inside Earth's branch.
const AIRLESS_EDGE: f64 = 0.9;

/// Definition: a relative tolerance at rounding.
const EXACT: f64 = 1e-12;

fn tilt(degrees: f64) -> AnnualInsolation {
    AnnualInsolation::new(Radian::from(Degree(degrees)))
}

fn earth_with(d: f64) -> Annual {
    Annual {
        q: WattPerSquareMetre(EARTH_Q),
        b: WattPerSquareMetreKelvin(EARTH_B),
        d: WattPerSquareMetreKelvin(d),
        free: Fraction::new(EARTH_CO_ALBEDOS.0).expect("a co-albedo"),
        ice: Fraction::new(EARTH_CO_ALBEDOS.1).expect("a co-albedo"),
        reach: Fraction::new(1.0).expect("a share"),
    }
}

fn fraction(x: f64) -> Fraction {
    Fraction::new(x).expect("a share")
}

fn cap_edge(extent: IceExtent) -> f64 {
    match extent.edge {
        Edge::Cap(x) => x,
        other => panic!("expected a cap, got {other:?}"),
    }
}

/// The `D` at which `T₂` is the observed −28.0 K at Earth's 288 K mean,
/// with the edge where that `D` puts it, by bisection.
fn fit_d(ins: &AnnualInsolation) -> f64 {
    let t2 = |d: f64| {
        let earth = earth_with(d);
        let edge = cap_edge(earth.extent(Kelvin(EARTH_MEAN), ins));
        earth.mode(2, fraction(edge), ins).0
    };
    let (mut low, mut high) = (0.4, 0.6);
    assert!(t2(low) < OBSERVED_T2 && t2(high) > OBSERVED_T2);
    for _ in 0..50 {
        let middle = 0.5 * (low + high);
        if t2(middle) < OBSERVED_T2 {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

#[test]
fn d_e_is_fitted_on_ncc81_t2() {
    let d = fit_d(&tilt(EARTH_TILT));
    println!("fitted D = {d:.5}");
    assert!((d - STUDY_D_E.0).abs() < STUDY_D_E.1, "fit {d}");
    assert!(
        (D_E.0 - d).abs() < D_E_ROUNDING,
        "D_E {} against {d}",
        D_E.0
    );
}

#[test]
fn earth_t4_is_a_check() {
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let edge = cap_edge(earth.extent(Kelvin(EARTH_MEAN), &ins));
    let t4 = earth.mode(4, fraction(edge), &ins).0;
    println!("T4 = {t4:.3} at {edge:.4}");
    assert!((t4 - STUDY_T4.0).abs() < STUDY_T4.1, "T4 {t4}");
}

#[test]
fn earth_annual_contrast_is_a_check() {
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let edge = fraction(cap_edge(earth.extent(Kelvin(EARTH_MEAN), &ins)));
    let contrast = earth.shape(edge, 0.0, &ins).0 - earth.shape(edge, 1.0, &ins).0;
    let t4 = earth.mode(4, edge, &ins).0;
    println!("contrast {contrast:.3} K, T4 {t4:.3} C");
    assert!(
        (contrast - STUDY_CONTRAST.0).abs() <= PRINTED_ROUNDING,
        "contrast {contrast}"
    );
    assert!((t4 - STUDY_CONTRAST.1).abs() <= PRINTED_ROUNDING, "T4 {t4}");
}

#[test]
fn earth_edge_and_turning_points() {
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let extent = earth.extent(Kelvin(EARTH_MEAN), &ins);
    let edge = cap_edge(extent);
    let branch = earth.branch(&ins);
    println!(
        "edge {edge:.4}, share {:.4}, covered {:?}, free {:?}",
        extent.share.get(),
        branch.covered,
        branch.free
    );
    assert_eq!(branch.orientation, Orientation::Cap);
    assert!((edge - STUDY_EDGE.0).abs() < STUDY_EDGE.1, "edge {edge}");
    assert!((extent.share.get() - (1.0 - edge)).abs() < EXACT);
    let (covered_x, covered_t) = (branch.covered.0.get(), branch.covered.1.0);
    assert!((covered_t - STUDY_COVERED.0).abs() < STUDY_COVERED.1);
    assert!((covered_x - STUDY_COVERED.2).abs() < STUDY_COVERED.3);
    let (free_x, free_t) = (branch.free.0.get(), branch.free.1.0);
    assert!((free_t - STUDY_FREE.0).abs() < STUDY_FREE.1);
    assert!((free_x - STUDY_FREE.2).abs() < STUDY_FREE.3);
}

#[test]
fn the_branch_rule_picks_the_stable_root() {
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let at_zero = earth.mean_at(fraction(0.0), &ins).0;
    assert!(TWO_ROOTS_MEAN > STUDY_COVERED.0 && TWO_ROOTS_MEAN < at_zero);
    // The other root, on the unstable branch, exists below the minimum.
    let edge = cap_edge(earth.extent(Kelvin(TWO_ROOTS_MEAN), &ins));
    assert!(edge > STUDY_COVERED.2, "edge {edge}");
    let mean = |x: f64| earth.mean_at(fraction(x), &ins).0;
    assert!((mean(edge) - TWO_ROOTS_MEAN).abs() < 1e-6);
    let slope = (mean(edge + SLOPE_STEP) - mean(edge - SLOPE_STEP)) / (2.0 * SLOPE_STEP);
    assert!(slope > 0.0, "slope {slope}");
    let unstable = (0..FINE_GRID)
        .map(|j| j as f64 / FINE_GRID as f64 * STUDY_COVERED.2)
        .any(|x| mean(x) <= TWO_ROOTS_MEAN);
    assert!(unstable, "no second root under the minimum");
}

#[test]
fn outside_the_branch() {
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let white = earth.extent(Kelvin(STUDY_COVERED.0 - PAST_BRANCH), &ins);
    assert_eq!(white.edge, Edge::Global);
    assert_eq!(white.share.get(), 1.0);
    assert_eq!(white.sunlit.get(), 1.0);
    let bare = earth.extent(Kelvin(STUDY_FREE.0 + PAST_BRANCH), &ins);
    assert_eq!(bare.edge, Edge::None);
    assert_eq!(bare.share.get(), 0.0);
    assert_eq!(bare.sunlit.get(), 0.0);
}

#[test]
fn one_stable_branch_at_every_tilt() {
    for degrees in (0..=90).step_by(TILT_STEP) {
        let ins = tilt(degrees as f64);
        let earth = earth_with(D_E.0);
        let branch = earth.branch(&ins);
        let means: Vec<f64> = (0..=FINE_GRID)
            .map(|j| earth.mean_at(fraction(j as f64 / FINE_GRID as f64), &ins).0)
            .collect();
        let low = (0..=FINE_GRID)
            .min_by(|a, b| means[*a].total_cmp(&means[*b]))
            .expect("a grid");
        let high = (0..=FINE_GRID)
            .max_by(|a, b| means[*a].total_cmp(&means[*b]))
            .expect("a grid");
        println!(
            "{degrees:>2}° {:?}: covered {:.4} at {:.3} K, free {:.4} at {:.3} K",
            branch.orientation,
            branch.covered.0.get(),
            branch.covered.1.0,
            branch.free.0.get(),
            branch.free.1.0
        );
        // The ice retreats poleward for caps, equatorward for a belt.
        match branch.orientation {
            Orientation::Cap => assert!(low < high, "{degrees}°: {low} {high}"),
            Orientation::Belt => assert!(high < low, "{degrees}°: {low} {high}"),
        }
        let (from, to) = (low.min(high), low.max(high));
        let segment = &means[from..=to];
        let rising = segment.windows(2).all(|w| w[1] >= w[0]);
        let falling = segment.windows(2).all(|w| w[1] <= w[0]);
        assert!(rising || falling, "{degrees}°: not one monotone segment");
        assert!(branch.covered.1.0 <= means[low] + TURNING_TOLERANCE);
        assert!((branch.covered.1.0 - means[low]).abs() < TURNING_TOLERANCE);
        assert!((branch.free.1.0 - means[high]).abs() < TURNING_TOLERANCE);
    }
}

#[test]
fn belts_past_54_7() {
    let ins = tilt(BELT_TILT);
    let earth = earth_with(D_E.0);
    let branch = earth.branch(&ins);
    assert_eq!(branch.orientation, Orientation::Belt);
    let middle = 0.5 * (branch.covered.1.0 + branch.free.1.0);
    let extent = earth.extent(Kelvin(middle), &ins);
    let Edge::Belt(edge) = extent.edge else {
        panic!("expected a belt, got {:?}", extent.edge);
    };
    assert!((extent.share.get() - edge).abs() < EXACT);
    // The ice is at the equator: its edge is the coldest line.
    let profile = |x: f64| middle + earth.shape(fraction(edge), x, &ins).0;
    assert!((profile(edge) - ICE_LINE_TEMPERATURE.0).abs() < 1e-6);
    assert!(profile(0.0) < ICE_LINE_TEMPERATURE.0);
    assert!(profile(1.0) > ICE_LINE_TEMPERATURE.0);
}

#[test]
fn rose_2017_ice_free_thresholds() {
    for (degrees, expected) in ROSE_Q_FREE {
        let ins = tilt(degrees);
        let model = earth_with(ROSE_DELTA * EARTH_B);
        // Eq. 21 is the existence of the ice-free state: its coldest line,
        // the edge with no ice, at the ice-line temperature.
        let warmest = model.mean_at(fraction(no_ice(&model, &ins)), &ins).0;
        // Rose et al.'s q = a₀ Q / (A + B T_f), with A + B T₀ = a₀ Q on an
        // ice-free planet (NCC81 eq. 31): q depends only on T₀ − T_ice.
        let absorbed = EARTH_Q * EARTH_CO_ALBEDOS.0;
        let q = absorbed / (absorbed - EARTH_B * (warmest - ICE_LINE_TEMPERATURE.0));
        println!("{degrees}°: q_free = {q:.4} (Rose {expected})");
        assert!((q - expected).abs() < ROSE_TOLERANCE, "{degrees}°: {q}");
    }
}

/// The edge with no ice: the pole for caps, the equator for a belt.
fn no_ice(model: &Annual, ins: &AnnualInsolation) -> f64 {
    match model.orientation(ins) {
        Orientation::Cap => 1.0,
        Orientation::Belt => 0.0,
    }
}

#[test]
fn the_coexistence_band_keeps_the_ice() {
    let ins = tilt(SIDEWAYS);
    let earth = earth_with(D_E.0);
    let (low, high, tolerance) = STUDY_POLAR_BAND;
    let bare = earth.mean_at(fraction(no_ice(&earth, &ins)), &ins).0;
    let branch = earth.branch(&ins);
    println!("90° band {bare:.3} to {:.3} K", branch.free.1.0);
    assert!((bare - low).abs() < tolerance, "{bare}");
    assert!((branch.free.1.0 - high).abs() < tolerance);
    let inside = earth.extent(Kelvin(0.5 * (low + high)), &ins);
    assert!(matches!(inside.edge, Edge::Belt(_)), "{:?}", inside.edge);
}

#[test]
fn mars_diffusion() {
    let co2 = PartialPressures {
        co2: MARS_CO2_BAR,
        ..PartialPressures::default()
    };
    let (cp, m, tolerance) = MARS_CP_AND_M;
    // The study's c_p, 0.84 J/g/K, is CO₂'s near 298 K: its ratio is
    // read there, where the reference air is.
    let at = DIFFUSION_REFERENCE_TEMPERATURE;
    assert!((co2.dry_heat_capacity(at) / cp - 1.0).abs() < tolerance);
    assert!((co2.molar_mass() / m - 1.0).abs() < tolerance);
    let ratio = diffusion(&co2, Second(MARS_SIDEREAL_DAY), at).0 / D_E.0;
    println!("Mars D / D_E = {ratio:.6}");
    assert!((ratio / STUDY_MARS.0 - 1.0).abs() < STUDY_MARS.1, "{ratio}");
}

/// Definition check of the [`D_E`] calibration, not a source: Earth's
/// air under Earth's sidereal day, its heat capacity read at
/// [`DIFFUSION_REFERENCE_TEMPERATURE`] on both sides of Williams &
/// Kasting's ratio, gets [`D_E`] exactly; no air gets none.
#[test]
fn earth_keeps_d_e_at_the_reference() {
    let at = DIFFUSION_REFERENCE_TEMPERATURE;
    let d = diffusion(&EARTH_AIR, EARTH_SIDEREAL_DAY, at).0;
    assert!((d - D_E.0).abs() < EXACT, "{d}");
    assert_eq!(
        diffusion(&PartialPressures::default(), EARTH_SIDEREAL_DAY, at).0,
        0.0
    );
}

/// Source: CO₂'s 298.15 K row, 37.129 J mol⁻¹ K⁻¹ (Chase 1998, NIST-JANAF
/// table C-095, as `docs/science/gas-heat-capacity.md` prints it).
const CO2_AT_STANDARD: f64 = 37.129;

/// Source: Venus's mean surface temperature, 737 K (NASA Venus Fact
/// Sheet), where a CO₂ air's diffusion is read against the reference.
const VENUS_SURFACE_K: f64 = 737.0;

/// The diffusion follows the air's heat capacity at the temperature its
/// caller passes, Earth's held at the reference (study 45, § 4): a CO₂
/// air at 737 K against itself at 298.15 K is the ratio of CO₂'s heat
/// capacities there.
#[test]
fn diffusion_scales_with_cp_at_t() {
    let co2 = PartialPressures {
        co2: 1.0,
        ..PartialPressures::default()
    };
    let hot = diffusion(&co2, EARTH_SIDEREAL_DAY, Kelvin(VENUS_SURFACE_K)).0;
    let standard = diffusion(&co2, EARTH_SIDEREAL_DAY, DIFFUSION_REFERENCE_TEMPERATURE).0;
    let expected = molar_heat_capacity(HeatGas::Co2, VENUS_SURFACE_K) / CO2_AT_STANDARD;
    assert!(
        (hot / standard / expected - 1.0).abs() < EXACT,
        "{hot} {standard}"
    );
}

#[test]
fn airless_is_local_balance() {
    let ins = tilt(EARTH_TILT);
    let airless = earth_with(0.0);
    for n in SHAPE_MODES {
        let forcing = (2 * n + 1) as f64
            * (EARTH_CO_ALBEDOS.0 * ins.moment(n, 0.0, AIRLESS_EDGE)
                + EARTH_CO_ALBEDOS.1 * ins.moment(n, AIRLESS_EDGE, 1.0));
        let expected = EARTH_Q * forcing / EARTH_B;
        let mode = airless.mode(n, fraction(AIRLESS_EDGE), &ins).0;
        assert!((mode - expected).abs() < EXACT * expected.abs(), "{n}");
    }
}

#[test]
#[should_panic(expected = "an even mode of the shape")]
fn an_odd_mode_is_refused() {
    // The forcing is taken over one hemisphere, which holds for the
    // modes symmetric about the equator only.
    let ins = tilt(EARTH_TILT);
    earth_with(0.0).mode(3, fraction(AIRLESS_EDGE), &ins);
}

/// Definition: a water reach of the tests, 2 % of the sphere, about a
/// Mars-like's 2.1 % (study 60 of the Wiki).
const SMALL_REACH: f64 = 0.02;

/// Earth's balance of the tests whose water reaches `reach` of the sphere.
fn earth_reaching(reach: f64) -> Annual {
    Annual {
        reach: fraction(reach),
        ..earth_with(D_E.0)
    }
}

/// The profile's ice line `line` of `annual` at `mean`, checked against
/// the profile under its sheets (edge `s`): past its warmer end for a
/// global line, before its colder end for none, at the line temperature
/// otherwise.
fn assert_line(annual: &Annual, mean: Kelvin, s: f64, line: Edge, ins: &AnnualInsolation) {
    let profile = |x: f64| mean.0 + annual.shape(fraction(s), x, ins).0;
    let (cold, warm) = match annual.orientation(ins) {
        Orientation::Cap => (1.0, 0.0),
        Orientation::Belt => (0.0, 1.0),
    };
    let t = ICE_LINE_TEMPERATURE.0;
    match line {
        Edge::Global => assert!(profile(warm) < t, "{line:?}"),
        Edge::None => assert!(profile(cold) > t, "{line:?}"),
        Edge::Cap(x) | Edge::Belt(x) => {
            assert!((profile(x) - t).abs() < 1e-6, "{line:?}: {}", profile(x));
        }
    }
}

#[test]
fn the_ice_lies_at_the_coldest_end_as_far_as_the_water_reaches() {
    for (degrees, orientation) in [
        (EARTH_TILT, Orientation::Cap),
        (BELT_TILT, Orientation::Belt),
    ] {
        let ins = tilt(degrees);
        let small = earth_reaching(SMALL_REACH);
        assert_eq!(small.orientation(&ins), orientation);
        // A mean under the snowball threshold of a planet with water enough.
        let mean = Kelvin(earth_with(D_E.0).branch(&ins).covered.1.0 - PAST_BRANCH);
        let ice = small.ice(mean, &ins);
        let (edge, s, sunlit) = match orientation {
            Orientation::Cap => (
                Edge::Cap(1.0 - SMALL_REACH),
                1.0 - SMALL_REACH,
                ins.moment(0, 1.0 - SMALL_REACH, 1.0),
            ),
            Orientation::Belt => (
                Edge::Belt(SMALL_REACH),
                SMALL_REACH,
                ins.moment(0, 0.0, SMALL_REACH),
            ),
        };
        assert_eq!(ice.sheets.edge, edge);
        assert!((ice.sheets.share.get() - SMALL_REACH).abs() < EXACT);
        assert!((ice.sheets.sunlit.get() - sunlit).abs() < EXACT);
        assert_line(&small, mean, s, ice.line, &ins);
    }
}

#[test]
fn water_enough_leaves_the_ice_where_it_was() {
    // A reach of 1 changes no bit. Earth's cap is about a tenth of the
    // sphere: a reach of a half moves the branch's coldest end (its
    // snowball side) but not its cap, to the bisection's rounding.
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0);
    let extent = earth.extent(Kelvin(EARTH_MEAN), &ins);
    let all = earth_reaching(1.0).ice(Kelvin(EARTH_MEAN), &ins);
    assert_eq!(all.sheets, extent);
    assert_eq!(all.line, extent.edge);
    let half = earth_reaching(0.5).ice(Kelvin(EARTH_MEAN), &ins);
    assert_eq!(half.line, half.sheets.edge);
    assert!(
        (half.sheets.share.get() - extent.share.get()).abs() < EXACT,
        "{half:?}"
    );
}

#[test]
fn a_capped_cap_keeps_its_line_on_the_profile() {
    // Earth's balance with a fifth of its cap's water: the sheets shrink
    // to the pole, the line sits where the profile under them crosses.
    let ins = tilt(EARTH_TILT);
    let reach = earth_with(D_E.0)
        .extent(Kelvin(EARTH_MEAN), &ins)
        .share
        .get()
        / 5.0;
    let small = earth_reaching(reach);
    let ice = small.ice(Kelvin(EARTH_MEAN), &ins);
    assert_eq!(ice.sheets.edge, Edge::Cap(1.0 - reach));
    assert!(
        matches!(ice.line, Edge::Cap(x) if x < 1.0 - reach),
        "{ice:?}"
    );
    assert_line(&small, Kelvin(EARTH_MEAN), 1.0 - reach, ice.line, &ins);
}

#[test]
fn little_water_has_no_snowball_branch() {
    // The co-albedo steps at the sheets: past the reach the line moves
    // with no more feedback, so no unstable branch is left: the mean
    // rises as the line retreats from the equator to the branch's top,
    // and the stable branch reaches a global line. With water enough,
    // Earth's branch stops at its turning point, a fifth of the way.
    let ins = tilt(EARTH_TILT);
    let earth = earth_with(D_E.0).branch(&ins);
    assert!(earth.covered.0.get() > 0.0, "{earth:?}");
    let small = earth_reaching(SMALL_REACH);
    let branch = small.branch(&ins);
    assert_eq!(branch.covered.0.get(), 0.0, "{branch:?}");
    let top = (branch.free.0.get() * FINE_GRID as f64) as usize;
    let means: Vec<f64> = (0..=top)
        .map(|j| small.mean_at(fraction(j as f64 / FINE_GRID as f64), &ins).0)
        .collect();
    assert!(means.windows(2).all(|w| w[1] >= w[0]), "{means:?}");
}

#[test]
fn no_water_no_sheets() {
    let ins = tilt(EARTH_TILT);
    let dry = earth_reaching(0.0);
    let mean = Kelvin(STUDY_COVERED.0 - PAST_BRANCH);
    let ice = dry.ice(mean, &ins);
    assert_eq!(ice.sheets.edge, Edge::None);
    assert_eq!(
        (ice.sheets.share.get(), ice.sheets.sunlit.get()),
        (0.0, 0.0)
    );
    assert_line(&dry, mean, 1.0, ice.line, &ins);
}
