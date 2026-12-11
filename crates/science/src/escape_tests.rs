use super::*;
use crate::constants::{EARTH_MASS, EARTH_MEAN_RADIUS, GRAVITATIONAL_CONSTANT};
use crate::giants::JUPITER_RADIUS;
use crate::units::{AstronomicalUnit, Kelvin, SolarMass};
use crate::xuv::EARTH_XUV_FLUENCE;

/// Source: Earth's escape velocity, 11.186 km/s, NASA NSSDCA Earth Fact
/// Sheet (D. R. Williams, last updated 15 November 2024),
/// <https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html>,
/// row "Escape velocity (km/s)".
const FACT_SHEET_ESCAPE_VELOCITY: MetrePerSecond = MetrePerSecond(11_186.0);

/// Definition: relative tolerance of a law checked against its own
/// formula evaluated by hand (round-off only).
const ROUND_OFF: f64 = 1e-12;

/// Definition: relative tolerance of the escape velocity against the fact
/// sheet, whose Earth radius (6371.000 km, volumetric) differs from
/// [`EARTH_MEAN_RADIUS`] by 8 m.
const FACT_SHEET_TOLERANCE: f64 = 0.005;

/// Definition: escape velocities, m/s, at which the shoreline is checked,
/// from an airless dwarf to a super-Earth.
const VELOCITIES: [f64; 4] = [2_000.0, 5_000.0, 11_186.0, 20_000.0];

fn relative(value: f64, expected: f64) -> f64 {
    (value / expected - 1.0).abs()
}

/// Definition: Roche-lobe factor of a planet far from its star, `K = 1`:
/// the energy-limited loss of Owen & Wu 2017 as they write it.
fn far() -> Fraction {
    Fraction::new(1.0).expect("one is a fraction")
}

#[test]
fn the_loss_is_owen_and_wus_energy_limit() {
    let loss = energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, EARTH_XUV_FLUENCE, far());
    // Owen & Wu 2017, eq. 19 integrated over the fluence, eta = 0.1.
    let by_hand = 0.1 * std::f64::consts::PI * EARTH_MEAN_RADIUS.0.powi(3) * EARTH_XUV_FLUENCE.0
        / (GRAVITATIONAL_CONSTANT * EARTH_MASS.0);
    assert!(
        relative(loss.0, by_hand) < ROUND_OFF,
        "{loss:?} against {by_hand}"
    );
}

#[test]
fn the_loss_scales_as_r_cubed_over_m() {
    let at = |r: Metre, m: Kilogram| energy_limited_loss(r, m, EARTH_XUV_FLUENCE, far()).0;
    let base = at(EARTH_MEAN_RADIUS, EARTH_MASS);
    let wider = at(EARTH_MEAN_RADIUS * 2.0, EARTH_MASS);
    let heavier = at(EARTH_MEAN_RADIUS, EARTH_MASS * 4.0);
    assert!(
        relative(wider, base * 8.0) < ROUND_OFF,
        "{wider} against {base}"
    );
    assert!(
        relative(heavier, base / 4.0) < ROUND_OFF,
        "{heavier} against {base}"
    );
}

/// Erkaev et al. 2007, eq. 13: the energy-limited rate is divided by
/// `K`, so a planet whose Roche lobe halves its binding energy loses
/// twice as much (Salz et al. 2016, eq. 2; Owen & Jackson 2012, eq. 1).
#[test]
fn the_roche_factor_divides_the_loss() {
    let half = Fraction::new(0.5).expect("a half is a fraction");
    let base = energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, EARTH_XUV_FLUENCE, far()).0;
    let close = energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, EARTH_XUV_FLUENCE, half).0;
    assert!(
        relative(close, base * 2.0) < ROUND_OFF,
        "{close} against {base}"
    );
}

/// Erkaev et al. 2007, eq. 11, `K = (ξ − 1)² (2ξ + 1) / (2ξ³)`, at
/// whole ratios where it is a fraction worked by hand: 5/16 at 2, 14/27
/// at 3, 81/128 at 4; and its expanded form `1 − 3/(2ξ) + 1/(2ξ³)`
/// (Salz et al. 2016, eq. 2) at 3.9, HD 209458 b's ratio in Erkaev's
/// Table 1.
#[test]
fn the_roche_factor_is_erkaevs_eq_11() {
    for (ratio, expected) in [
        (2.0, 5.0 / 16.0),
        (3.0, 14.0 / 27.0),
        (4.0, 81.0 / 128.0),
        (3.9, 1.0 - 3.0 / 7.8 + 1.0 / (2.0 * 3.9_f64.powi(3))),
    ] {
        let k = roche_factor(ratio).unwrap().get();
        assert!(
            relative(k, expected) < ROUND_OFF,
            "{ratio}: {k} against {expected}"
        );
    }
}

/// Far from its star the Roche lobe binds nothing more than the planet
/// alone: `K → 1` as `ξ → ∞` (eq. 11), `1 − 3/(2ξ)` to first order.
#[test]
fn far_out_the_roche_factor_is_one() {
    let k = roche_factor(1.0e4).unwrap().get();
    assert!(relative(k, 1.0 - 1.5e-4) < 1e-9, "{k}");
}

/// Erkaev et al. 2007, § 1: "at the Roche lobe and above it a planetary
/// atmosphere is not bound to its planet by gravitational forces and can
/// freely escape"; eq. 8's potential difference vanishes at `ξ = 1`. A
/// planet filling its lobe has no binding energy left: `K = 0`, and the
/// energy-limited loss is unbounded for any XUV light (the caller caps
/// it at what the planet holds); without XUV light it loses nothing.
#[test]
fn a_planet_filling_its_roche_lobe_is_unbound() {
    for ratio in [1.0, 0.7, 0.1] {
        let k = roche_factor(ratio).unwrap();
        assert_eq!(k.get(), 0.0, "{ratio}");
        let loss = energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, EARTH_XUV_FLUENCE, k);
        assert_eq!(loss.0, f64::INFINITY, "{ratio}");
        let dark = energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, JoulePerSquareMetre(0.0), k);
        assert_eq!(dark.0, 0.0, "{ratio}");
    }
}

/// Source: Erkaev et al. 2007 (A&A 472, 329, arXiv:astro-ph/0612729),
/// Table 1, OGLE-TR-111b: `M⋆ = 0.82 M☉`, `M_pl = 0.53 M_Jup`, `r_pl =
/// 1.00 r_Jup`, `d = 0.047 AU`, giving `r_Rl = 5.8 r_pl` and `K = 0.74`;
/// HD 209458b: 1.05 M☉, 0.69 M_Jup, 1.43 r_Jup, 0.045 AU, `r_Rl = 3.9
/// r_pl`. Each row: star, planet mass, radius, distance, ratio.
const TABLE_1: [(f64, f64, f64, f64, f64); 2] = [
    (0.82, 0.53, 1.00, 0.047, 5.8),
    (1.05, 0.69, 1.43, 0.045, 3.9),
];

/// Definition: half the last printed digit of Erkaev et al. 2007's Table
/// 1, whose ratios have one decimal and factors two.
const TABLE_1_RATIO_ROUNDING: f64 = 0.05;

/// Definition: half the last printed digit of the factors of Erkaev et
/// al. 2007's Table 1.
const TABLE_1_FACTOR_ROUNDING: f64 = 0.005;

/// Erkaev et al. 2007, eq. 5 and Table 1: `r_Rl ≈ d (M_pl / 3 M⋆)^(1/3)`
/// in planetary radii, and OGLE-TR-111b's `K = 0.74`. (The table's `K` of
/// HD 209458b, 0.47, is not eq. 11 at its own ratio 3.9, which gives
/// 0.62, as does the exact Roche potential of eq. 1: only the ratio is
/// checked there.)
#[test]
fn erkaevs_table_1_ratios_and_factor() {
    let jupiter = Kilogram(crate::constants::JUPITER_MASS_PARAMETER / GRAVITATIONAL_CONSTANT);
    for (star, planet, radius, distance, ratio) in TABLE_1 {
        let xi = roche_lobe_ratio(
            Metre::from(AstronomicalUnit(distance)),
            jupiter * planet,
            Kilogram::from(SolarMass(star)),
            JUPITER_RADIUS * radius,
        );
        assert!(
            (xi - ratio).abs() < TABLE_1_RATIO_ROUNDING,
            "{xi} against {ratio}"
        );
    }
    let (star, planet, radius, distance, _) = TABLE_1[0];
    let xi = roche_lobe_ratio(
        Metre::from(AstronomicalUnit(distance)),
        jupiter * planet,
        Kilogram::from(SolarMass(star)),
        JUPITER_RADIUS * radius,
    );
    let k = roche_factor(xi).unwrap().get();
    assert!((k - 0.74).abs() < TABLE_1_FACTOR_ROUNDING, "{k}");
}

#[test]
fn no_fluence_no_loss() {
    let none = JoulePerSquareMetre(0.0);
    assert_eq!(
        energy_limited_loss(EARTH_MEAN_RADIUS, EARTH_MASS, none, far()),
        Kilogram(0.0)
    );
    for v in VELOCITIES {
        for magnetised in [true, false] {
            assert_eq!(
                shoreline_kept(MetrePerSecond(v), none, magnetised)
                    .unwrap()
                    .get(),
                1.0,
                "{v} {magnetised}"
            );
        }
    }
}

#[test]
fn earths_escape_velocity_is_11_2_km_s() {
    let v = escape_velocity(EARTH_MASS, EARTH_MEAN_RADIUS);
    assert!(
        relative(v.0, FACT_SHEET_ESCAPE_VELOCITY.0) < FACT_SHEET_TOLERANCE,
        "{v:?}"
    );
}

#[test]
fn the_shoreline_passes_half_at_its_line() {
    let kept = shoreline_kept(SHORELINE_VELOCITY, EARTH_XUV_FLUENCE, true)
        .unwrap()
        .get();
    assert!(relative(kept, 0.5) < ROUND_OFF, "{kept}");
}

#[test]
fn a_missing_dynamo_doubles_the_fluence() {
    for v in VELOCITIES {
        for phi in [0.1, 1.0, 10.0, 1e3] {
            let fluence = EARTH_XUV_FLUENCE * phi;
            let bare = shoreline_kept(MetrePerSecond(v), fluence, false)
                .unwrap()
                .get();
            let doubled = shoreline_kept(MetrePerSecond(v), fluence * 2.0, true)
                .unwrap()
                .get();
            assert!(
                (bare - doubled).abs() <= ROUND_OFF * doubled.max(f64::MIN_POSITIVE),
                "{v} {phi}: {bare} against {doubled}"
            );
        }
    }
}

/// Source: Tang, Fortney & Murray-Clay 2024 (arXiv:2410.08577), Table 2,
/// the largest H/He mass fraction a planet keeps after the boil-off, read
/// on the paper's rendered page: `(core mass M⊕, flux F⊕, fraction)` for
/// every numeric cell. The per cent cells are divided by 100; the starred
/// cells (2 × 10⁻⁶, 6 × 10⁻⁶, 4 × 10⁻⁶) carry no per cent sign.
const TANG_TABLE_2: [(f64, f64, f64); 32] = [
    (1.5, 1.0, 1.18e-2),
    (2.4, 1.0, 3.38e-2),
    (3.6, 1.0, 8.62e-2),
    (1.5, 3.0, 0.49e-2),
    (2.4, 3.0, 1.79e-2),
    (3.6, 3.0, 4.93e-2),
    (5.5, 3.0, 14.64e-2),
    (1.5, 10.0, 0.14e-2),
    (2.4, 10.0, 0.77e-2),
    (3.6, 10.0, 2.56e-2),
    (5.5, 10.0, 8.85e-2),
    (1.5, 30.0, 0.02e-2),
    (2.4, 30.0, 0.25e-2),
    (3.6, 30.0, 1.17e-2),
    (5.5, 30.0, 4.44e-2),
    (8.5, 30.0, 16.75e-2),
    (1.5, 100.0, 2e-6),
    (2.4, 100.0, 0.03e-2),
    (3.6, 100.0, 0.30e-2),
    (5.5, 100.0, 1.67e-2),
    (8.5, 100.0, 7.21e-2),
    (13.0, 100.0, 23.49e-2),
    (2.4, 300.0, 6e-6),
    (3.6, 300.0, 0.04e-2),
    (5.5, 300.0, 0.53e-2),
    (8.5, 300.0, 3.14e-2),
    (13.0, 300.0, 11.13e-2),
    (3.6, 1000.0, 4e-6),
    (5.5, 1000.0, 0.04e-2),
    (8.5, 1000.0, 0.73e-2),
    (13.0, 1000.0, 4.04e-2),
    (20.0, 1000.0, 13.50e-2),
];

/// Source: Tang et al. 2024, Table 2, the cells marked "−", "zero or very
/// slight mass loss": `(core mass M⊕, flux F⊕)`.
const TANG_NO_LOSS: [(f64, f64); 14] = [
    (5.5, 1.0),
    (8.5, 1.0),
    (13.0, 1.0),
    (20.0, 1.0),
    (8.5, 3.0),
    (13.0, 3.0),
    (20.0, 3.0),
    (8.5, 10.0),
    (13.0, 10.0),
    (20.0, 10.0),
    (13.0, 30.0),
    (20.0, 30.0),
    (20.0, 100.0),
    (20.0, 300.0),
];

/// Source: Tang et al. 2024, Table 2, the cells marked "0", a planet that
/// keeps nothing: `(core mass M⊕, flux F⊕)`. With [`TANG_TABLE_2`] and
/// [`TANG_NO_LOSS`], the 49 cells of the grid.
const TANG_NOTHING_LEFT: [(f64, f64); 3] = [(1.5, 300.0), (1.5, 1000.0), (2.4, 1000.0)];

/// Source: Berger, Schlieder, Huber & Barclay 2023 (arXiv:2302.00009),
/// abstract: the radius valley moves with the insolation as `S^α`,
/// `α = 0.069 (+0.019/−0.023)`; the bounds of its 1σ interval.
const BERGER_ALPHA: (f64, f64) = (0.069 - 0.023, 0.069 + 0.019);

/// Source: Van Eylen et al. 2018 (MNRAS, doi:10.1093/mnras/sty1783),
/// conclusions: the valley at `log R = m log P + a`,
/// `m = −0.09 (+0.02/−0.04)`; the bounds of its interval.
const VAN_EYLEN_SLOPE: (f64, f64) = (-0.09 - 0.04, -0.09 + 0.02);

/// Source: Petigura et al. 2022 (AJ, doi:10.3847/1538-3881/ac51e3),
/// abstract: the valley's slope with period `m = −0.10 ± 0.03`; the
/// bounds of its interval.
const PETIGURA_SLOPE: (f64, f64) = (-0.10 - 0.03, -0.10 + 0.03);

/// Source: the radius of a rocky core, `R ∝ M^(1/4)`: Lopez & Fortney
/// 2014 (ApJ 792, 1), eq. 1, as `crate::envelope` reads it; Gupta &
/// Schlichting 2019 § 2.1, after Valencia et al. 2006.
const CORE_RADIUS_EXPONENT: f64 = 0.25;

/// Definition: round one star the flux falls as `a⁻²` and Kepler's third
/// law gives `a ∝ P^(2/3)`, so `F ∝ P^(−4/3)`.
const FLUX_PER_PERIOD: f64 = -4.0 / 3.0;

/// Definition: the fluxes over which study 30 measures the slope of the
/// stripping line, 30 and 1 000 F⊕, the rows of Tang et al.'s Table 2
/// where a core of 2 to 6 M⊕ is stripped (the study's chosen range).
const SLOPE_FLUXES: (f64, f64) = (30.0, 1000.0);

/// Source: HD 56414 b (Giacalone et al. 2022, ApJL,
/// doi:10.3847/2041-8213/ac80f4, Table 1 and § 5): radius 3.71 ±
/// 0.20 R⊕, at 0.229 au from an 8 500 K, 14.39 L☉ A star, 420 ± 140 Myr
/// old, its mass not measured but in 8 to 14 M⊕ (§ 5).
const HD_56414_B: Hd56414b = Hd56414b {
    radius: (3.71, 0.20),
    luminosity: 14.39,
    orbit: 0.229,
    age: 0.42,
    masses: (8.0, 14.0),
};

struct Hd56414b {
    radius: (f64, f64),
    luminosity: f64,
    orbit: f64,
    age: f64,
    masses: (f64, f64),
}

/// Definition: steps of the bisections below, each halving a bracket of
/// a factor 100 in mass (60 reach the f64 resolution).
const BISECTION_STEPS: u32 = 60;

/// Definition: the core masses the bisection of [`stripped_core`]
/// brackets, M⊕, around every stripping line from 1 to 1 000 F⊕.
const BISECTION_CORES: (f64, f64) = (0.1, 30.0);

/// Definition: the core masses of the monotony sweep, M⊕: from a third
/// of the grid's lightest core to twice its heaviest.
const SWEEP_CORES: (f64, f64) = (0.5, 40.0);

/// Definition: the fluxes of the monotony sweep, F⊕: from a tenth of the
/// grid's lowest flux to ten times its highest.
const SWEEP_FLUXES: (f64, f64) = (0.1, 1e4);

/// Definition: points `(core mass M⊕, flux F⊕)` off both axes of Tang et
/// al.'s grid, each lighter and more irradiated than the "0" cell at
/// 1.5 M⊕ and 1 000 F⊕ ([`TANG_NOTHING_LEFT`]), from just off the corner
/// to two decades past it.
const LIGHTER_AND_HOTTER_THAN_BARE: [(f64, f64); 3] = [(0.3, 3e3), (1.0, 1e4), (1.4, 1e5)];

/// Definition: samples per decade of the monotony sweep.
const SAMPLES_PER_DECADE: f64 = 20.0;

/// Definition: the range of ceilings the monotony check reads: from ten
/// times Tang et al.'s starred values (a planet already bare) to under
/// the 14.64 % cell next to the "−" cells, the range where a draw is
/// decided.
const DECIDED: (f64, f64) = (1e-5, 0.15);

fn ceiling(core: f64, flux: f64) -> f64 {
    boil_off_ceiling(EarthMass(core), EarthFlux(flux))
        .unwrap()
        .get()
}

/// The largest core the ceiling strips at `flux`: under it the ceiling
/// falls below [`MIN_ENVELOPE`].
fn stripped_core(flux: f64) -> f64 {
    let (mut low, mut high) = BISECTION_CORES;
    for _ in 0..BISECTION_STEPS {
        let mid = (low * high).sqrt();
        if ceiling(mid, flux) < MIN_ENVELOPE {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

#[test]
fn the_ceiling_reads_tangs_table_2_at_its_nodes() {
    for (core, flux, expected) in TANG_TABLE_2 {
        let read = ceiling(core, flux);
        assert!(
            relative(read, expected) < ROUND_OFF,
            "{core} M⊕, {flux} F⊕: {read} against {expected}"
        );
    }
}

#[test]
fn a_cell_without_loss_never_cuts_a_draw() {
    // The highest envelope drawn below 30 M⊕ is Lopez & Fortney's 20 %.
    let highest = crate::envelope::HIGHEST_TABULATED.get();
    for (core, flux) in TANG_NO_LOSS {
        let read = ceiling(core, flux);
        assert!(read >= highest, "{core} M⊕, {flux} F⊕: {read}");
    }
}

#[test]
fn a_cell_that_keeps_nothing_is_bare() {
    for (core, flux) in TANG_NOTHING_LEFT {
        let read = ceiling(core, flux);
        assert!(read < MIN_ENVELOPE, "{core} M⊕, {flux} F⊕: {read}");
    }
    // Tang et al.'s abstract: boil-off strips "a highly irradiated (F ≥
    // 100 F⊕) planet that has a low-mass core (M_c ≤ 4 M⊕)": the starred
    // cells.
    for (core, flux) in [(1.5, 100.0), (2.4, 300.0), (3.6, 1000.0)] {
        assert!(ceiling(core, flux) < MIN_ENVELOPE, "{core} {flux}");
    }
}

#[test]
fn the_ceiling_falls_with_flux_and_rises_with_core_mass() {
    // Tang et al. 2024 § 3.3: lighter and more irradiated cores keep less.
    let step = 10f64.powf(1.0 / SAMPLES_PER_DECADE);
    let decided = |a: f64, b: f64| a.min(b) >= DECIDED.0 && a.max(b) <= DECIDED.1;
    let mut core = SWEEP_CORES.0;
    while core <= SWEEP_CORES.1 {
        let mut flux = SWEEP_FLUXES.0;
        while flux <= SWEEP_FLUXES.1 {
            let here = ceiling(core, flux);
            let hotter = ceiling(core, flux * step);
            let heavier = ceiling(core * step, flux);
            if decided(here, hotter) {
                assert!(hotter <= here, "{core} M⊕, {flux} F⊕: {hotter} > {here}");
            }
            if decided(here, heavier) {
                assert!(heavier >= here, "{core} M⊕, {flux} F⊕: {heavier} < {here}");
            }
            flux *= step;
        }
        core *= step;
    }
}

#[test]
fn a_light_core_far_off_the_grid_stays_bare() {
    // The physics' direction, not a calibrated value: a planet lighter
    // and more irradiated than one that keeps nothing keeps nothing too
    // (Owen & Wu 2016, conclusion 5: mass loss is more severe for lower
    // core masses and stronger irradiation; Tang et al. 2024, § 3.3).
    // Every point is lighter than 1.5 M⊕ and hotter than 1 000 F⊕, where
    // Table 2 reads "0". The points lie off both axes, so the test also
    // guards the corner rule of the off-grid extension (calibration 1):
    // with the bilinear cross term, 0.3 M⊕ at 3 000 F⊕ would read 3.6 %.
    for (core, flux) in LIGHTER_AND_HOTTER_THAN_BARE {
        let read = ceiling(core, flux);
        assert!(read < MIN_ENVELOPE, "{core} M⊕, {flux} F⊕: {read}");
    }
}

#[test]
fn the_stripping_line_has_the_radius_valleys_slope() {
    let (low, high) = SLOPE_FLUXES;
    let (m_low, m_high) = (stripped_core(low), stripped_core(high));
    let alpha = CORE_RADIUS_EXPONENT * (m_high / m_low).ln() / (high / low).ln();
    assert!(
        alpha >= BERGER_ALPHA.0 && alpha <= BERGER_ALPHA.1,
        "R ∝ F^{alpha} against Berger et al.'s {BERGER_ALPHA:?}"
    );
    let in_period = FLUX_PER_PERIOD * alpha;
    for (paper, (lo, hi)) in [
        ("Van Eylen et al. 2018", VAN_EYLEN_SLOPE),
        ("Petigura et al. 2022", PETIGURA_SLOPE),
    ] {
        assert!(
            in_period >= lo && in_period <= hi,
            "R ∝ P^{in_period} against {paper}'s {lo} to {hi}"
        );
    }
}

#[test]
fn hd_56414_b_keeps_a_neptunes_envelope() {
    // The Neptune of an A star at 274 F⊕ exists: for some core in
    // Giacalone et al.'s range, the envelope the ceiling leaves reaches
    // its measured radius (Lopez & Fortney 2014's tables, the core
    // `M^(1/4)`), and no core in it is stripped.
    let p = &HD_56414_B;
    let flux = p.luminosity / (p.orbit * p.orbit);
    let (low, high) = p.masses;
    for core in [low, high] {
        assert!(ceiling(core, flux) >= MIN_ENVELOPE, "{core} M⊕");
    }
    let radius = |core: f64| {
        let kept = boil_off_ceiling(EarthMass(core), EarthFlux(flux)).unwrap();
        let total = EarthMass(core / (1.0 - kept.get()));
        let thickness = crate::envelope::envelope_thickness(
            total,
            kept,
            EarthFlux(flux),
            crate::units::Gyr(p.age),
        )
        .expect("inside the tables");
        core.powf(CORE_RADIUS_EXPONENT) + thickness.0
    };
    // The radius is continuous in the core: some core in the range
    // reaches the measured interval when the lightest core's radius is
    // not above its top and the heaviest's not below its foot. A ceiling
    // far too generous fails the first bound, one too strict the second.
    let (measured, sigma) = p.radius;
    let (smallest, largest) = (radius(low), radius(high));
    assert!(
        smallest <= measured + sigma,
        "{smallest} R⊕ at {low} M⊕ against {measured} ± {sigma}"
    );
    assert!(
        largest >= measured - sigma,
        "{largest} R⊕ at {high} M⊕ against {measured} ± {sigma}"
    );
}

/// Source: the lowest density of Vissapragada et al. 2022's planets on the
/// edge of the Neptune desert, which lose little mass, 0.172 g/cm³, as
/// Thorngren, Lee & Lopez 2023 (arXiv:2211.11770v2, § 4) quote it: "all
/// the planets they investigated have densities larger than the 0.1 g
/// cm−3 boundary, ranging from 0.172 to 0.717 g cm−3".
const STABLE_EDGE_DENSITY: f64 = 172.0;

/// Definition: the radius of the planets of [`planet_of`], 10⁷ m, about a
/// Neptune's.
const PLANET_RADIUS: Metre = Metre(1.0e7);

/// A planet of `density` kg/m³ and of radius [`PLANET_RADIUS`], its mass
/// `ρ 4/3 π r³`.
fn planet_of(density: f64) -> (Kilogram, Metre) {
    let radius = PLANET_RADIUS;
    let mass = Kilogram(density * 4.0 / 3.0 * std::f64::consts::PI * radius.0.powi(3));
    (mass, radius)
}

/// Definition: a flux inside Thorngren et al. 2023's orbits (0.03 to
/// 0.1 AU round the Sun: about 100 to 1 100 F⊕).
const SHORT_PERIOD_FLUX: EarthFlux = EarthFlux(500.0);

#[test]
fn a_planet_puffier_than_a_tenth_of_a_gram_per_cubic_centimetre_runs_away() {
    let (mass, radius) = planet_of(0.99 * RUNAWAY_DENSITY.0);
    assert!(runs_away(mass, radius, SHORT_PERIOD_FLUX));
    let (mass, radius) = planet_of(STABLE_EDGE_DENSITY);
    assert!(!runs_away(mass, radius, SHORT_PERIOD_FLUX));
}

#[test]
fn a_planet_beyond_the_papers_orbits_does_not_run_away() {
    let (mass, radius) = planet_of(0.1 * RUNAWAY_DENSITY.0);
    assert!(!runs_away(
        mass,
        radius,
        EarthFlux(0.99 * RUNAWAY_MIN_FLUX.0)
    ));
    assert!(runs_away(mass, radius, RUNAWAY_MIN_FLUX));
}

/// Source: HD 56414's mass, M☉, Giacalone et al. 2022 (ApJL 935, L10,
/// arXiv:2208.06396), Table 1.
const HD_56414_MASS: f64 = 1.89;

/// Source: HD 56414's effective temperature, K, Giacalone et al. 2022,
/// Table 1.
const HD_56414_TEFF: Kelvin = Kelvin(8_500.0);

/// Source: the envelope of HD 56414 b, a share of its mass, Giacalone et
/// al. 2022, § 5: "a core-to-envelope mass fraction of∼10%".
const HD_56414_B_ENVELOPE: f64 = 0.1;

/// Source: the share of that envelope HD 56414 b loses in 1 Gyr at least,
/// Giacalone et al. 2022, § 5: it "could lose an over a third of its
/// atmospheric mass over 1 Gyr".
const HD_56414_B_LOST: f64 = 1.0 / 3.0;

/// Definition: relative tolerance of a loss checked against the bound
/// [`BALMER_EFFICIENCY`] was fitted on: the efficiency is rounded to two
/// digits and the table's share at 8 500 K (0.2192, interpolated) differs
/// from the 0.220 of the fit.
const FIT_ROUNDING: f64 = 0.01;

#[test]
fn hd_56414_b_loses_a_third_of_its_envelope_in_a_gyr() {
    // Giacalone et al. 2022, § 5: at its present Balmer light, kept 1 Gyr.
    // This reproduces the datum `BALMER_EFFICIENCY` was fitted on (the
    // bound itself), not an independent check.
    let p = &HD_56414_B;
    let au = crate::constants::ASTRONOMICAL_UNIT.0 * p.orbit;
    let flux = p.luminosity * crate::constants::SOLAR_LUMINOSITY.0
        / (4.0 * std::f64::consts::PI * au * au);
    let share = crate::radiation::starlight::balmer_share(HD_56414_TEFF, crate::units::Dex(0.0));
    let gyr = crate::units::Second::from(crate::units::Year::from(crate::units::Gyr(1.0))).0;
    let fluence = JoulePerSquareMetre(share * flux * gyr);
    let mass = EARTH_MASS * p.masses.0;
    let radius = EARTH_MEAN_RADIUS * p.radius.0;
    let host = Kilogram::from(SolarMass(HD_56414_MASS));
    let k = roche_factor(roche_lobe_ratio(Metre(au), mass, host, radius)).unwrap();
    let loss = balmer_loss(radius, mass, fluence, k).0;
    let bound = HD_56414_B_LOST * HD_56414_B_ENVELOPE * mass.0;
    assert!(
        loss >= bound * (1.0 - FIT_ROUNDING),
        "{loss} kg against {bound} (share {share}, K {k:?})"
    );
}

/// Source: KELT-9 b, Wyttenbach et al. 2020 (A&A, arXiv:2004.13733),
/// Table 1: mass 2.44 M_J, radius 1.783 R_J, semi-major axis 0.0346 AU.
const KELT_9_B: (f64, f64, f64) = (2.44, 1.783, 0.0346);

/// Source: the Balmer-continuum flux of KELT-9 at 1 AU, W/m²: 2.9e7
/// erg s⁻¹ cm⁻², García Muñoz & Schneider 2019 (ApJL 884, L43,
/// arXiv:1910.00267), § 1.
const KELT_9_BALMER_AT_1_AU: f64 = 2.9e4;

/// Source: KELT-9 b's Roche-lobe filling factor, its radius over its
/// Roche lobe's, Zhang et al. 2026 (arXiv:2606.23899): 0.39.
const KELT_9_B_ROCHE_FILLING: f64 = 0.39;

/// Source: KELT-9 b's measured mass-loss rate, log10 of g/s: from the LTE
/// fit's lower bound, 10^(12.8 − 0.3), to the NLTE fit's 10^14.3,
/// Wyttenbach et al. 2020, abstract.
const KELT_9_B_RATE: (f64, f64) = (12.5, 14.3);

/// Definition: grams per kilogram, a unit conversion.
const GRAMS_PER_KILOGRAM: f64 = 1e3;

#[test]
fn kelt_9_b_loses_within_wyttenbachs_span() {
    // Guards an order of magnitude only: the span is 1.8 dex wide.
    let (mass_j, radius_j, orbit) = KELT_9_B;
    let mass = EARTH_MASS * (mass_j * crate::constants::EARTH_MASSES_PER_JUPITER_MASS);
    let radius = JUPITER_RADIUS * radius_j;
    // One second of the present Balmer flux at the planet.
    let fluence = JoulePerSquareMetre(KELT_9_BALMER_AT_1_AU / (orbit * orbit));
    let k = roche_factor(1.0 / KELT_9_B_ROCHE_FILLING).unwrap();
    let rate = (balmer_loss(radius, mass, fluence, k).0 * GRAMS_PER_KILOGRAM).log10();
    let (low, high) = KELT_9_B_RATE;
    assert!(rate >= low && rate <= high, "10^{rate} g/s, K {k:?}");
}

/// Definition: the inputs that are not finite, refused by every share law
/// of this module (#1185).
const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// A ratio that is not finite is refused (#1185; it used to panic). Within
/// the lobe `K = 0` stays (Erkaev et al. 2007, § 1, as
/// [`a_planet_filling_its_roche_lobe_is_unbound`]), below zero too.
#[test]
fn roche_factor_refuses_a_ratio_that_is_not_finite() {
    for x in NOT_FINITE {
        assert!(roche_factor(x).is_err(), "{x}");
    }
    assert_eq!(roche_factor(-1.0).unwrap().get(), 0.0);
}

/// A velocity or a fluence that is not finite is refused (#1185): a NaN
/// fluence used to keep all the air. No fluence keeps all the air
/// (`shoreline_kept`'s doc), below zero too.
#[test]
fn shoreline_kept_refuses_inputs_that_are_not_finite() {
    for x in NOT_FINITE {
        assert!(
            shoreline_kept(MetrePerSecond(x), EARTH_XUV_FLUENCE, true).is_err(),
            "{x}"
        );
        assert!(
            shoreline_kept(SHORELINE_VELOCITY, JoulePerSquareMetre(x), false).is_err(),
            "{x}"
        );
    }
    let kept = shoreline_kept(SHORELINE_VELOCITY, JoulePerSquareMetre(-1.0), true);
    assert_eq!(kept.unwrap().get(), 1.0);
}

/// A core mass or a flux that is not finite is refused (#1185): a NaN used
/// to read as a ceiling of one. A core of no mass keeps nothing, a planet
/// under no light everything (`boil_off_ceiling`'s doc, the limits of the
/// extension), below zero too.
#[test]
fn boil_off_ceiling_refuses_inputs_that_are_not_finite() {
    for x in NOT_FINITE {
        assert!(
            boil_off_ceiling(EarthMass(x), EarthFlux(1.0)).is_err(),
            "{x}"
        );
        assert!(
            boil_off_ceiling(EarthMass(1.0), EarthFlux(x)).is_err(),
            "{x}"
        );
    }
    let ceiling = |core, flux| {
        boil_off_ceiling(EarthMass(core), EarthFlux(flux))
            .unwrap()
            .get()
    };
    assert_eq!(ceiling(0.0, 1.0), 0.0);
    assert_eq!(ceiling(-1.0, 1.0), 0.0);
    assert_eq!(ceiling(1.0, 0.0), 1.0);
    assert_eq!(ceiling(1.0, -1.0), 1.0);
}
