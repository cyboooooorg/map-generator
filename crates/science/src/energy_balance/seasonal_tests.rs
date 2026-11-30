use super::*;
use crate::balance::EARTH_DRY_AIR;
use crate::constants::{DAY, JULIAN_YEAR_DAYS, STANDARD_GRAVITY};
use crate::energy_balance::diffusion::{D_E, EARTH_AIR};
use crate::radiation::gases::CO2_MOLAR_MASS;
use crate::radiation::test_points::{EARTH_B, EARTH_CO_ALBEDOS, EARTH_Q};
use crate::units::{Degree, WattPerSquareMetre};

/// Source: Earth's obliquity at J2000, 23.439° (IAU 2006 precession,
/// Capitaine et al. 2003), rounded to 23.44° as in the insolation tests.
const EARTH_TILT: f64 = 23.44;

/// Source: Earth's global-mean surface temperature of the fit, K (study
/// 42, § 4).
const EARTH_MEAN: f64 = 288.0;

/// Source: the land shares of NCC81's two hemispheres, 0.40 north and
/// 0.20 south (North, Cahalan & Coakley 1981, § 3; study 42, § 7).
const LAND_SHARES: (f64, f64) = (0.40, 0.20);

/// Source: the observed northern seasonal `P₁` mode, 15.5 °C lagging the
/// sun by 32 days (NCC81 Table I, `−13.2 cos 2πt − 8.1 sin 2πt`,
/// derived), on which [`NU`] is fitted; the lag the model then gives,
/// 38.1 days, is study 42's derived check (§ 7, ice-covered sea as land),
/// with the plan's tolerances, as `(K, ±, days, ±)`.
const NORTHERN_MODE: (f64, f64, f64, f64) = (15.5, 0.3, 38.1, 1.5);

/// Source: the southern hemisphere's seasonal `P₁` mode at `f_L = 0.20`,
/// 8.7 °C, study 42's derived check at the refitted ν (§ 7; NCC81: "about
/// 8 °C"), with the plan's tolerance.
const SOUTHERN_MODE: (f64, f64) = (8.7, 0.4);

/// Source: NCC81's sea capacity, "about 4.7 B years (C_W) over the ocean
/// mixed layer (75 m)" with their `B = 2.09 W m⁻² K⁻¹` (p. 100–101), and
/// the 0.04 % by which TEOS-10's constants reproduce it (study 42, § 7;
/// `docs/science/energy-balance-climate.md`, "The seasons"), as
/// `(B years, B, relative tolerance)`.
const NCC81_SEA: (f64, f64, f64) = (4.7, 2.09, 1e-3);

/// Source: Earth's sea column with its air, 3.20 × 10⁸ J m⁻² K⁻¹ (study
/// 42, § 7, derived), to its last digit.
const STUDY_SEA: (f64, f64) = (3.20e8, 0.005e8);

/// Source: Vladilo et al. 2013's air column of Earth, "C_atm = 10.1 ×
/// 10⁶ J m⁻² K⁻¹" (eq. A1), with a tolerance of 2 % for the model's own
/// Earth air (0.99 bar of N₂, O₂ and CO₂).
const VLADILO_AIR: (f64, f64) = (10.1e6, 0.02);

/// Source: a tilt past 53.9° (derived: the pole's annual light passes the
/// equator's; Nadeau & McGehee 2017 print about 54°), where the ice forms
/// as a belt (Rose, Cronin & Bitz 2017, *ApJ* 846, 28, § 2).
const BELT_TILT: f64 = 75.0;

/// Definition: an eccentric orbit of the land-and-sea test, 48 steps.
/// The belt case of that test sits halfway along its branch, so that its
/// sea takes land's capacity under a belt.
const ECCENTRIC: f64 = 0.5;

/// Definition: the eccentricity of the global-swing test, 12 steps.
const SWING_ECCENTRICITY: f64 = 0.3;

/// Definition: a longitude of perihelion of the tests, rad, away from a
/// step boundary.
const PERIHELION: f64 = 1.0;

/// Definition: the land and sea annual means agree to rounding, K.
const EQUAL_MEANS: f64 = 1e-9;

/// Definition: a sea share of the land-and-sea tests, Earth's 0.71
/// rounded.
const OCEAN: f64 = 0.7;

fn fraction(x: f64) -> Fraction {
    Fraction::new(x).expect("a fraction")
}

fn earth_year() -> Second {
    Second(JULIAN_YEAR_DAYS * DAY.0)
}

fn earth_annual(e: f64) -> Annual {
    Annual {
        q: WattPerSquareMetre(EARTH_Q / (1.0 - e * e).sqrt()),
        b: WattPerSquareMetreKelvin(EARTH_B),
        d: D_E,
        free: fraction(EARTH_CO_ALBEDOS.0),
        ice: fraction(EARTH_CO_ALBEDOS.1),
    }
}

/// A planet with Earth's law inputs at `tilt` degrees and eccentricity
/// `e`, its edge at the mean `mean`.
struct Case {
    annual: Annual,
    ins: AnnualInsolation,
    extent: IceExtent,
    seasons: Seasons,
    columns: Columns,
    mean: Kelvin,
}

impl Case {
    fn earth(tilt: f64, e: f64, perihelion: f64) -> Self {
        Self::at(tilt, e, perihelion, |_, _| Kelvin(EARTH_MEAN))
    }

    /// As [`Case::earth`], at the mean `mean` picks from the balance.
    fn at(
        tilt: f64,
        e: f64,
        perihelion: f64,
        mean: impl Fn(&Annual, &AnnualInsolation) -> Kelvin,
    ) -> Self {
        let annual = earth_annual(e);
        let obliquity = Radian::from(Degree(tilt));
        let ins = AnnualInsolation::new(obliquity);
        let mean = mean(&annual, &ins);
        let extent = annual.extent(mean, &ins);
        Self {
            annual,
            ins,
            extent,
            seasons: Seasons::new(obliquity, fraction(e), Radian(perihelion)),
            columns: Columns::of(&EARTH_AIR, STANDARD_GRAVITY, mean),
            mean,
        }
    }

    fn solution(&self, ocean: f64) -> Solution {
        solve(
            &self.annual,
            &self.ins,
            &self.extent,
            &self.seasons,
            &[EARTH_Q],
            fraction(ocean),
            self.columns,
            self.mean,
            earth_year(),
        )
    }

    fn profile(&self, ocean: f64) -> Profile {
        seasonal(
            &self.annual,
            &self.ins,
            &self.extent,
            &self.seasons,
            &[EARTH_Q],
            fraction(ocean),
            self.columns,
            self.mean,
            earth_year(),
        )
    }
}

/// The zonal-mean `P₁` mode's first harmonic at land share `land`: its
/// amplitude, K, and its lag behind the forcing's, days.
fn p1_mode(land: f64) -> (f64, f64) {
    let case = Case::earth(EARTH_TILT, 0.0, 0.0);
    let solution = case.solution(1.0 - land);
    let first = &solution.harmonics[1];
    let zonal = Complex {
        re: land * first.land[1].re + (1.0 - land) * first.sea[1].re,
        im: land * first.land[1].im + (1.0 - land) * first.sea[1].im,
    };
    let mut lag = first.forcing[1].arg() - zonal.arg();
    if lag < 0.0 {
        lag += TAU;
    }
    (2.0 * zonal.abs(), lag / TAU * JULIAN_YEAR_DAYS)
}

fn step_means(rows: &[[Kelvin; SEASON_STEPS]]) -> Vec<f64> {
    rows.iter()
        .map(|row| row.iter().map(|t| t.0).sum::<f64>() / SEASON_STEPS as f64)
        .collect()
}

/// Source: CO₂'s 200 K row, 32.359 J mol⁻¹ K⁻¹ (Chase 1998, NIST-JANAF
/// table C-095, as `docs/science/gas-heat-capacity.md` prints it), and
/// the temperature of that row, K.
const CO2_AT_200_K: (f64, f64) = (200.0, 32.359);

/// The air's column `c_p p / g` reads its heat capacity at the
/// temperature its caller passes (study 45, § 4): a bar of CO₂ at 200 K
/// holds CO₂'s 200 K row over its molar mass.
#[test]
fn air_column_reads_cp_at_t() {
    let co2 = PartialPressures {
        co2: 1.0,
        ..PartialPressures::default()
    };
    let (t, molar) = CO2_AT_200_K;
    let air = Columns::of(&co2, STANDARD_GRAVITY, Kelvin(t)).land.0 - C_SOLID.0;
    let expected = molar / CO2_MOLAR_MASS * PASCALS_PER_BAR / STANDARD_GRAVITY.0;
    assert!(
        (air / expected - 1.0).abs() < 1e-12,
        "{air} against {expected}"
    );
}

#[test]
fn the_sea_column_is_ncc81_s() {
    let (years, b, tolerance) = NCC81_SEA;
    let ncc81 = years * b * JULIAN_YEAR_DAYS * DAY.0;
    let layer = SEAWATER_REFERENCE_DENSITY.0 * SEAWATER_HEAT_CAPACITY * MIXED_LAYER_DEPTH.0;
    assert!(
        (layer / ncc81 - 1.0).abs() < tolerance,
        "{layer:.4e} against NCC81's {ncc81:.4e}"
    );
    let columns = Columns::of(&EARTH_AIR, STANDARD_GRAVITY, Kelvin(EARTH_MEAN));
    let air = columns.land.0 - C_SOLID.0;
    let (vladilo, relative) = VLADILO_AIR;
    assert!(
        (air / vladilo - 1.0).abs() < relative,
        "air {air:.4e} against Vladilo's {vladilo:.3e}"
    );
    assert!(
        (columns.sea.0 - STUDY_SEA.0).abs() < STUDY_SEA.1,
        "sea {:.4e}",
        columns.sea.0
    );
    assert_eq!(EARTH_AIR, EARTH_DRY_AIR);
}

#[test]
fn ncc81_northern_mode() {
    let (amplitude, lag) = p1_mode(LAND_SHARES.0);
    let (expected, tolerance, days, days_tolerance) = NORTHERN_MODE;
    assert!(
        (amplitude - expected).abs() <= tolerance,
        "amplitude {amplitude:.3} K"
    );
    assert!((lag - days).abs() <= days_tolerance, "lag {lag:.2} days");
}

#[test]
fn ncc81_southern_mode() {
    let (amplitude, _) = p1_mode(LAND_SHARES.1);
    let (expected, tolerance) = SOUTHERN_MODE;
    assert!(
        (amplitude - expected).abs() <= tolerance,
        "amplitude {amplitude:.3} K"
    );
}

#[test]
fn land_and_sea_annual_means_are_equal() {
    for case in [
        Case::earth(EARTH_TILT, 0.0, 0.0),
        Case::earth(EARTH_TILT, ECCENTRIC, PERIHELION),
        Case::at(BELT_TILT, 0.0, 0.0, |annual, ins| {
            let branch = annual.branch(ins);
            Kelvin(0.5 * (branch.covered.1.0 + branch.free.1.0))
        }),
    ] {
        let profile = case.profile(OCEAN);
        assert_eq!(profile.land.len(), ZONAL_BANDS);
        assert_ne!(case.extent.edge, Edge::None, "the test needs ice");
        let (land, sea) = (step_means(&profile.land), step_means(&profile.sea));
        for (l, s) in land.iter().zip(&sea) {
            assert!((l - s).abs() <= EQUAL_MEANS, "{l} against {s}");
        }
    }
}

#[test]
fn the_annual_part_is_the_fixed_point_s() {
    let case = Case::earth(EARTH_TILT, 0.0, 0.0);
    let profile = case.profile(OCEAN);
    let s = match case.extent.edge {
        Edge::Cap(s) => fraction(s),
        other => panic!("Earth has caps, not {other:?}"),
    };
    let h = 2.0 / ZONAL_BANDS as f64;
    for (b, mean) in step_means(&profile.land).iter().enumerate() {
        let low = -1.0 + b as f64 * h;
        let shape = integrate(|x| case.annual.shape(s, x, &case.ins).0, low, low + h, &[]) / h;
        let expected = EARTH_MEAN + shape;
        assert!(
            (mean - expected).abs() <= EQUAL_MEANS,
            "band {b}: {mean} against {expected}"
        );
    }
}

/// The swing of `row` over the season steps, K.
fn swing(row: &[Kelvin; SEASON_STEPS]) -> f64 {
    let (low, high) = row
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| {
            (l.min(t.0), h.max(t.0))
        });
    high - low
}

/// A planet of land only and a planet of sea only. The column a planet
/// lacks has no share to weigh, so it follows the one it has: the two
/// rows are equal. The physical limit that is known is the ordering of
/// the swings: under the same light, land's small capacity swings more
/// than the sea's mixed layer, band by band (NCC81, § 3: the northern
/// hemisphere, with twice the land share, swings about twice as much; the
/// tests above hold its 15.5 °C against the south's 8.7 °C). No closed form of either limit
/// is checked: the ice gives the sea land's capacity under it and couples
/// the modes, so one column's response is not a single mode's.
#[test]
fn missing_columns_are_limits() {
    let case = Case::earth(EARTH_TILT, 0.0, 0.0);
    let land_only = case.profile(0.0);
    let sea_only = case.profile(1.0);
    for profile in [&land_only, &sea_only] {
        for (land, sea) in profile.land.iter().zip(&profile.sea) {
            for (l, s) in land.iter().zip(sea) {
                assert!(l.0.is_finite() && s.0.is_finite());
                assert!((l.0 - s.0).abs() <= EQUAL_MEANS, "{l:?} against {s:?}");
            }
        }
    }
    for (b, (land, sea)) in land_only.land.iter().zip(&sea_only.sea).enumerate() {
        assert!(
            swing(land) > swing(sea),
            "band {b}: {land:?} against {sea:?}"
        );
    }
}

/// An airless body: no transport and the ground's capacity alone. Its
/// limit is local radiative balance, band by band, in the annual mean;
/// the seasons follow it through `C_SOLID`'s response of a few days
/// (`C / B`), not exactly, so only the annual mean is held to it.
#[test]
fn airless_body() {
    let mut case = Case::earth(EARTH_TILT, 0.0, 0.0);
    case.annual.d = WattPerSquareMetreKelvin(0.0);
    let vacuum = PartialPressures {
        n2: 0.0,
        o2: 0.0,
        co2: 0.0,
        ..EARTH_AIR
    };
    case.columns = Columns::of(&vacuum, STANDARD_GRAVITY, case.mean);
    assert_eq!(case.columns.land, C_SOLID);
    let profile = case.profile(0.0);
    assert!(
        profile
            .land
            .iter()
            .chain(&profile.sea)
            .flatten()
            .all(|t| t.0.is_finite())
    );
    // With no transport, each band's annual mean is its own radiative
    // balance: the mean plus the local balance `Q Hₙ / B` of each mode
    // (`Annual::shape` at `D = 0`), averaged over the band.
    let s = match case.extent.edge {
        Edge::Cap(s) => fraction(s),
        other => panic!("Earth has caps, not {other:?}"),
    };
    let h = 2.0 / ZONAL_BANDS as f64;
    for (b, mean) in step_means(&profile.land).iter().enumerate() {
        let low = -1.0 + b as f64 * h;
        let local = integrate(|x| case.annual.shape(s, x, &case.ins).0, low, low + h, &[]) / h;
        let expected = EARTH_MEAN + local;
        assert!(
            (mean - expected).abs() <= EQUAL_MEANS,
            "band {b}: {mean} against {expected}"
        );
    }
}

#[test]
fn eccentric_global_swing() {
    let case = Case::earth(0.0, SWING_ECCENTRICITY, PERIHELION);
    let profile = case.profile(0.0);
    let per = case.seasons.steps() / SEASON_STEPS;
    let closest = (0..SEASON_STEPS)
        .max_by(|&a, &b| {
            let light = |i: usize| {
                (i * per..(i + 1) * per)
                    .map(|k| case.seasons.distance_factor(k))
                    .sum::<f64>()
            };
            light(a).total_cmp(&light(b))
        })
        .expect("steps");
    for row in &profile.land {
        let warmest = (0..SEASON_STEPS)
            .max_by(|&a, &b| row[a].0.total_cmp(&row[b].0))
            .expect("steps");
        let distance = (warmest + SEASON_STEPS - closest) % SEASON_STEPS;
        assert!(
            distance <= 1 || distance == SEASON_STEPS - 1,
            "warmest at {warmest}, perihelion at {closest}"
        );
    }
}
