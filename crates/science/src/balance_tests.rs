//! Tests of the radiative balance, ported from `legacy-final`'s
//! `planet/climate.rs` tests (l.3339 `more_greenhouse_gas_is_warmer`,
//! l.3996 the runaway albedo, l.4032 and l.2739 the steam blend), with
//! the dark body of the plan's Review Focus 1 and the root finders.

use super::*;
use crate::constants::SOLAR_EFFECTIVE_TEMPERATURE;
use crate::orbit::EARTH_EQUILIBRIUM;
use crate::radiation::column::{CO2_PLATEAU_LEVELS_PER_DECADE, co2_saturates};
use crate::radiation::limb::{TITAN_INSOLATION, TITAN_RADIUS_KM, hazy_disc};
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::test_points::{
    EARTH_AIR, EARTH_MEASURED_AIR, EARTH_SURFACE_K, NO_OZONE, TITAN_EFFECTIVE_K, TITAN_GRAVITY,
    TITAN_SURFACE_AIR, TITAN_SURFACE_K,
};
use crate::units::Metre;

/// Definition: the settings the tests solve with, 0.01 K and 60 steps,
/// the values `system` solves its climates with (study 25, "Solver
/// constants"): `science` takes the solver as a parameter.
const SOLVER: Solver = Solver {
    tolerance: Kelvin(0.01),
    iterations: ITERATIONS,
};

/// Definition: the most steps of the tests' root searches, 60.
const ITERATIONS: usize = 60;

/// Definition: the thin air of the greenhouse test, bar: 1 of N₂ and
/// 1e-3 of CO₂ (legacy l.3341).
const THIN_AIR: [f64; 2] = [1.0, 1e-3];

/// Definition: the CO₂, bar, of the greenhouse test's thick air.
const THICK_CO2_BAR: f64 = 1.0;

/// Definition: the internal heat, W/m², that warms the airless body of
/// the greenhouse test (legacy l.3356).
const WARM_HEAT: WattPerSquareMetre = WattPerSquareMetre(100.0);

/// Definition: an airless body against its grey-body temperature, K, the
/// rounding of a fourth root.
const AIRLESS_TOLERANCE_K: f64 = 1e-9;

/// Definition: the starlight, W/m², of a body with almost no light
/// (Review Focus 1 of the plan).
const DARK_STARLIGHT: WattPerSquareMetre = WattPerSquareMetre(1e-9);

/// Definition: the internal heat, W/m², of the dark body (Review Focus 1
/// of the plan).
const DARK_HEAT: WattPerSquareMetre = WattPerSquareMetre(0.05);

/// Definition: the nitrogen, bar, of the dark body's air and of the
/// convergence test's.
const DARK_N2_BAR: f64 = 1.0;

/// Definition: the tolerance of the root finder's test.
const ROOT_TOLERANCE: f64 = 1e-12;

/// Definition: the bracket of the cube root of 2, (1, 2).
const CUBE_BRACKET: (f64, f64) = (1.0, 2.0);

/// Definition: the absorbed flux, W/m², whose black-body crossing
/// [`bracket_up`] brackets, and the temperature, K, it starts from.
const BRACKET_CASE: (f64, f64) = (240.0, 100.0);

/// Source: the effective temperatures, K, that bound Kopparapu et al.
/// 2014's fits ("2600 K ≤ Teff ≤ 7200 K"), the stars the runaway albedo
/// is checked at with the Sun's.
const FIT_ENDS_K: (f64, f64) = (2600.0, 7200.0);

/// Definition: the relative tolerance of the plateau absorbed at the
/// limit, the rounding of the products.
const BIND_TOLERANCE: f64 = 1e-9;

/// Definition: the stars of the runaway albedo's sweep, K, every 100 K
/// over the fit.
const SWEEP_STEP_K: f64 = 100.0;

/// Definition: the steams, bar, the blend's test rises through.
const STEAMS_BAR: [f64; 7] = [1e-9, 1e-3, 0.1, 1.0, 3.0, 10.0, 1e4];

/// Definition: the derived albedo the steam blend starts from, an
/// Earth-like 0.3 (a test input).
const DERIVED_ALBEDO: f64 = 0.3;

/// Definition: a trace of steam, bar (legacy l.4060: one kilogram's).
const TRACE_STEAM: Bar = Bar(1e-9);

/// Definition: how far the albedo under a trace of steam may be from the
/// derived one: the trace's share, 1e-9, rounded up.
const TRACE_TOLERANCE: f64 = 1e-8;

/// Source: the uncertainty, K, of Titan's surface temperature, +-0.25 K
/// (Fulchignoni et al. 2005, *Nature* 438, 785,
/// doi:10.1038/nature04314).
const TITAN_SURFACE_TOLERANCE_K: f64 = 0.25;

/// Calibration: how far under Titan's measured surface (less its
/// uncertainty) the column may settle, K, for the warming it does not
/// hold: 5.7. Its greenhouse is HITRAN's N₂–N₂, N₂–CH₄ and CH₄–CH₄ pairs
/// (study 36, `docs/science/longwave-absorbers.md`), which settled the
/// sourced column at 92.30 K, 1.35 K under the measured 93.65 K, with no
/// fitted constant; the user accepted that on 2026-11-25 (the bound was
/// then 1.4 K), retiring the grey stand-in fitted on Titan
/// (`CH4_OPACITY`, `CH4_SATURATION_BAR`). Since the column condenses N₂
/// where its air saturates (issue #741), its dry adiabat saturates from
/// about 0.65 bar up to the skin, and the column settles at 91.809 K,
/// 1.841 K under the measurement: the user kept the condensation and
/// refitted the bound by its rule on 2026-11-27 (study 39,
/// `docs/science/nitrogen-phases.md`, "Titan's column against Huygens").
/// Since #750 the column holds the haze's infrared absorption and its
/// ethane and acetylene and its nitrile ice (Wiki study 87), and
/// settles at 92.259 K, 1.391 K under the measurement (91.901 K before,
/// on main at 07ed7051): the bound was refitted by its rule, 1.391 K
/// rounded up to 1.4 K. That small gap rested on errors that
/// compensated, which issues #744 and #750 (Wiki study 91) removed: each
/// level under the column's cold trap now holds its parcel's methane (the
/// ground's 5.65 % up to its saturation near 1 bar, then what saturation
/// leaves, where it held the tropopause trap's mixing ratio, 2.03 %, 36 %
/// of it, before), the column follows methane's moist pseudo-adiabat
/// above its onset, and above the trap it kept the 0.1 bar rule's
/// mixing ratio. The column settled at
/// 88.133 K, 5.517 K under the measurement, and the bound was refitted
/// by its rule, 5.517 K rounded up to 5.6 K (the user's
/// decision of 2026-12-19). Issue #750 foresaw a bound near 4 K once
/// its troposphere was fixed. Since #1402 the column takes the light
/// Titan's haze intercepts beyond its solid disc (× 1.134, Wiki study 87
/// § 10) and settled at 88.654 K, 4.996 K under the measurement, a
/// bound of 5.0 K. Since #1451 it keeps above the trap what its parcel
/// holds there, 0.85 % where the rule gave 2.03 % (1.48 % measured,
/// Niemann et al. 2010), and settles at 86.756 K, 6.894 K under the
/// measurement: the bound is refitted by its rule, 6.894 K rounded up to
/// 6.9 K (the user's decision of 2026-12-26). The model's Titan did not
/// follow: under the upper air's equilibrium it was measured at 89.14 K
/// before and 89.21 K after. Since #720 its air holds Titan's hydrogen,
/// whose pairs with N₂ and methane warm the column to 87.976 K, 5.674 K
/// under the measurement: 5.7 K by the same rule. The model's Titan warms
/// as much, to 90.44 K. The 82 K
/// are taken as the solid disc's, `((1 − A) S / 4σ)^¼` for an albedo of
/// 0.31: an assumption, not read in McKay et al. 1991. What the column
/// still lacks: a radiative
/// upper troposphere (#750, its first cause), so that its tropopause and
/// methane's trap sit near 0.23 bar against 0.093 bar measured (HASI,
/// Fulchignoni et al. 2005), a change whose sign is not settled (a
/// warmer upper troposphere cools the ground, #750; a trap at 0.1 bar
/// moves the methane above it). The test holds the column no warmer
/// than the measurement, no colder than
/// 93.65 − 0.25 − 5.7 = 87.70 K, a margin of 0.276 K under the
/// column. The bound is the measured gap rounded up to the next 0.1 K,
/// and is re-fitted by the same rule (not only re-checked) when one of
/// those causes is fixed. What was searched and not found: a split of
/// Titan's greenhouse that gives each missing term in kelvin (study 36,
/// "What we do not know").
const TITAN_MISSING_WARMING_K: f64 = 5.7;

/// Definition: the tolerance of `steam_share(1 bar)` against `1 − e⁻¹`,
/// the rounding of an exponential.
const SHARE_TOLERANCE: f64 = 1e-12;

/// The starlight, W/m², a body of equilibrium temperature `t` absorbs.
fn starlight_of(t: Kelvin) -> WattPerSquareMetre {
    WattPerSquareMetre(STEFAN_BOLTZMANN * t.0.powi(4))
}

/// Earth's starlight, that of a body at [`EARTH_EQUILIBRIUM`].
fn earth_light() -> WattPerSquareMetre {
    starlight_of(EARTH_EQUILIBRIUM)
}

/// A black body's emissivity.
fn black() -> Fraction {
    Fraction::new(1.0).expect("one is a fraction")
}

/// [`surface_temperature`] on Earth's gravity with no heat, a black body,
/// the default solver and a fresh cache.
fn earth_surface(gases: &PartialPressures, heat: WattPerSquareMetre) -> f64 {
    surface_temperature(
        earth_light(),
        gases,
        NO_OZONE,
        heat,
        black(),
        STANDARD_GRAVITY,
        SOLVER,
        HOTTEST,
        Profile::CLIMATE,
        None,
        &mut ColumnCache::default(),
    )
    .expect("a column under its skin balances")
    .0
}

#[test]
fn more_greenhouse_gas_is_warmer() {
    let [n2, co2] = THIN_AIR;
    let thin = PartialPressures {
        n2,
        co2,
        ..PartialPressures::default()
    };
    let thick = PartialPressures {
        co2: THICK_CO2_BAR,
        ..thin
    };
    let none = WattPerSquareMetre(0.0);
    let (t_thin, t_thick) = (earth_surface(&thin, none), earth_surface(&thick, none));
    println!("thin air {t_thin:.2} K, thick {t_thick:.2} K");
    assert!(
        t_thin > EARTH_EQUILIBRIUM.0 && t_thick > t_thin,
        "{t_thin} {t_thick}"
    );
    let bare = earth_surface(&PartialPressures::default(), none);
    assert!(
        (bare - EARTH_EQUILIBRIUM.0).abs() < AIRLESS_TOLERANCE_K,
        "{bare}"
    );
    // Internal heat warms an airless surface.
    assert!(earth_surface(&PartialPressures::default(), WARM_HEAT) > bare);
}

#[test]
fn a_dark_body_is_warmed_by_its_heat_alone() {
    // Review Focus 1: almost no light, a little internal heat. Without air
    // and under nitrogen the surface sits at least where the heat alone
    // puts a black body.
    let floor = (DARK_HEAT.0 / STEFAN_BOLTZMANN).powf(0.25);
    let nitrogen = PartialPressures {
        n2: DARK_N2_BAR,
        ..PartialPressures::default()
    };
    for gases in [PartialPressures::default(), nitrogen] {
        let t = surface_temperature(
            DARK_STARLIGHT,
            &gases,
            NO_OZONE,
            DARK_HEAT,
            black(),
            STANDARD_GRAVITY,
            SOLVER,
            HOTTEST,
            Profile::CLIMATE,
            None,
            &mut ColumnCache::default(),
        )
        .expect("a column under its skin balances")
        .0;
        println!("{gases:?}: {t} K against {floor} K");
        assert!(t.is_finite() && t >= floor, "{gases:?}: {t} vs {floor}");
    }
}

#[test]
fn regula_falsi_over_keeps_the_maximum() {
    // Each ceiling, from under the bracket to over it, gives the same
    // `max(ceiling, root)` bits as the full search, in no more steps.
    let cube = |x: f64| x.powi(3) - 2.0;
    let (a, b) = CUBE_BRACKET;
    let ends = (Point { x: a, f: cube(a) }, Point { x: b, f: cube(b) });
    let full = regula_falsi(cube, ends.0, ends.1, ROOT_TOLERANCE, ITERATIONS);
    let mut stopped_early = false;
    for ceiling in [f64::NEG_INFINITY, f64::NAN, a, 1.2, 1.3, 1.5, b, 3.0] {
        let over = regula_falsi_over(cube, ends.0, ends.1, ROOT_TOLERANCE, ITERATIONS, ceiling);
        println!("ceiling {ceiling}: {over:?} against {full:?}");
        assert_eq!(
            ceiling.max(over.x).to_bits(),
            ceiling.max(full.x).to_bits(),
            "{ceiling}"
        );
        assert!(over.iterations <= full.iterations, "{ceiling}: {over:?}");
        stopped_early |= over.iterations < full.iterations;
    }
    assert!(stopped_early);
}

#[test]
fn regula_falsi_finds_a_crossing() {
    let cube = |x: f64| x.powi(3) - 2.0;
    let (a, b) = CUBE_BRACKET;
    let root = regula_falsi(
        cube,
        Point { x: a, f: cube(a) },
        Point { x: b, f: cube(b) },
        ROOT_TOLERANCE,
        ITERATIONS,
    );
    let expected = 2.0_f64.cbrt();
    println!("{root:?} against {expected}");
    assert!(root.iterations < ITERATIONS, "{root:?}");
    assert!((root.x - expected).abs() < ROOT_TOLERANCE, "{root:?}");
    assert!(cube(root.x) >= 0.0, "{root:?}");

    let (flux, start) = BRACKET_CASE;
    let excess = |t: f64| STEFAN_BOLTZMANN * t.powi(4) - flux;
    let crossing = (flux / STEFAN_BOLTZMANN).powf(0.25);
    let (low, high) = bracket_up(
        excess,
        flux,
        Point {
            x: start,
            f: excess(start),
        },
        HOTTEST,
    );
    println!("{low:?} {high:?} around {crossing} K");
    assert!(low.f < 0.0 && high.f >= 0.0, "{low:?} {high:?}");
    assert!(low.x < crossing && crossing <= high.x, "{low:?} {high:?}");
}

#[test]
fn iterations_is_converged() {
    // `ITERATIONS` is a cap: the reference solves stop by their tolerance
    // under it. Earth's air with its vapour, Titan's column at its
    // gravity, and nitrogen under a dark starlight.
    let earth = PartialPressures {
        h2o: surface_vapour(Kelvin(EARTH_SURFACE_K), Bar(f64::INFINITY)).0,
        ..EARTH_DRY_AIR
    };
    let dark = PartialPressures {
        n2: DARK_N2_BAR,
        ..PartialPressures::default()
    };
    let none = WattPerSquareMetre(0.0);
    for (name, light, gases, heat, gravity) in [
        ("Earth", earth_light(), earth, none, STANDARD_GRAVITY),
        (
            "Titan",
            starlight_of(Kelvin(TITAN_EFFECTIVE_K)),
            TITAN_SURFACE_AIR,
            none,
            TITAN_GRAVITY,
        ),
        ("dark", DARK_STARLIGHT, dark, DARK_HEAT, STANDARD_GRAVITY),
    ] {
        let root = surface_root(
            light,
            &gases,
            NO_OZONE,
            heat,
            black(),
            gravity,
            SOLVER,
            HOTTEST,
            Profile::CLIMATE,
            None,
            &mut ColumnCache::default(),
        )
        .expect("a column under its skin balances");
        println!("{name}: {:.3} K in {} steps", root.x, root.iterations);
        assert!(root.x.is_finite(), "{name}: {root:?}");
        assert!(root.iterations < ITERATIONS, "{name}: {root:?}");
    }
}

#[test]
fn titans_pairs_hold_its_column_just_under_its_measured_surface() {
    // Issue #646, study 36: the sourced column of `test_points` (1.467
    // bar, 5.65 % of methane, an effective temperature of 82 K, Titan's
    // gravity, no heat, a black surface) under the anti-greenhouse of its
    // stratosphere, warmed by its nitrogen, methane and hydrogen pairs, sits
    // at most `TITAN_MISSING_WARMING_K` under Titan's measured surface:
    // what it lacks (a radiative upper troposphere, #750) is in the bound,
    // which is re-fitted when it lands.
    // Its haze's disc takes more light than its solid one (#1402).
    let disc = hazy_disc(
        &TITAN_SURFACE_AIR,
        WattPerSquareMetre(TITAN_INSOLATION),
        Metre(TITAN_RADIUS_KM * 1e3),
        TITAN_GRAVITY,
    );
    let t = surface_temperature(
        WattPerSquareMetre(starlight_of(Kelvin(TITAN_EFFECTIVE_K)).0 * disc),
        &TITAN_SURFACE_AIR,
        NO_OZONE,
        WattPerSquareMetre(0.0),
        black(),
        TITAN_GRAVITY,
        SOLVER,
        HOTTEST,
        Profile::CLIMATE,
        None,
        &mut ColumnCache::default(),
    )
    .expect("a column under its skin balances")
    .0;
    println!("Titan's column: {t:.3} K against {TITAN_SURFACE_K} K");
    let coldest = TITAN_SURFACE_K - TITAN_SURFACE_TOLERANCE_K - TITAN_MISSING_WARMING_K;
    let warmest = TITAN_SURFACE_K + TITAN_SURFACE_TOLERANCE_K;
    assert!(
        (coldest..=warmest).contains(&t),
        "{t} K against {coldest} to {warmest} K"
    );
}

#[test]
fn no_ozone_floors_at_the_ozone_free_plateau() {
    // Zero, negative and NaN columns read as none: the floor is the
    // ozone-free plateau itself, with no solve of its own.
    for ozone in [0.0, -1.0, f64::NAN] {
        assert_eq!(floor_ozone(DobsonUnit(ozone)), None, "{ozone} DU");
    }
    assert_eq!(floor_ozone(EARTH_OZONE_COLUMN), Some(EARTH_OZONE_COLUMN));
}

#[test]
fn the_runaway_albedo_binds_the_plateau_at_the_limit() {
    let plateau = EARTH_MOIST_PLATEAU;
    let (cool, hot) = FIT_ENDS_K;
    for star in [cool, SOLAR_EFFECTIVE_TEMPERATURE.0, hot] {
        let albedo = runaway_albedo(Kelvin(star), plateau).get();
        let limit = WattPerSquareMetre::from(runaway_flux(Kelvin(star))).0;
        let taken = (1.0 - albedo) * limit / 4.0;
        println!("{star} K: A_rg {albedo:.4}, absorbs {taken:.3} W/m²");
        assert!(
            (taken / plateau.0 - 1.0).abs() < BIND_TOLERANCE,
            "{star} K: {taken} vs {}",
            plateau.0
        );
    }
    // A_rg stays inside its guard over the fit's range.
    let (least, greatest) = RUNAWAY_ALBEDO;
    let mut star = cool;
    while star <= hot {
        let albedo = runaway_albedo(Kelvin(star), plateau).get();
        assert!(albedo > least && albedo < greatest, "{star} K: {albedo}");
        star += SWEEP_STEP_K;
    }
}

#[test]
fn a_runaways_light_follows_its_steam_down_to_none() {
    assert_eq!(steam_share(Bar(0.0)).get(), 0.0);
    let one = steam_share(STEAM_ALBEDO_BAR).get();
    assert!(
        (one - (1.0 - (-1.0_f64).exp())).abs() < SHARE_TOLERANCE,
        "{one}"
    );
    let mut last = 0.0;
    for steam in STEAMS_BAR {
        let share = steam_share(Bar(steam)).get();
        assert!(share > last, "{steam} bar: {share} after {last}");
        last = share;
    }
    let moist = runaway_albedo(SOLAR_EFFECTIVE_TEMPERATURE, EARTH_MOIST_PLATEAU).get();
    let blend = DERIVED_ALBEDO + (moist - DERIVED_ALBEDO) * steam_share(TRACE_STEAM).get();
    assert!((blend - DERIVED_ALBEDO).abs() < TRACE_TOLERANCE, "{blend}");
}

/// Source: how much Earth's argon may warm it, 0.2 K: study 29's bound,
/// over its +0.07 to +0.11 K scaled from Goldblatt et al. 2009's doubled
/// N₂ (argon, 0.0127 bar, broadens less than N₂). An upper bound only:
/// that window is for a wet climate, and this dry column, without the
/// water's feedback, is far less sensitive (+0.003 K for the
/// argon, +1.72 K for doubled N₂; the wet Earth at 280 ppm gives +0.125 K
/// for its argon, `docs/science/planet-atmospheres.md`, "Argon").
const EARTH_ARGON_WARMING_K: f64 = 0.2;

/// Source: Earth's argon as a weight, 0.0127 bar (study 29, derived from
/// the NASA Earth fact sheet's 9340 ppm and Trenberth & Smith 2005).
const EARTH_ARGON_BAR: f64 = 0.0127;

#[test]
fn earths_argon_warms_its_column_little() {
    // Earth's dry air under Earth's light, with and without its argon:
    // the argon weighs, broadens as air and steepens the dry slope.
    let without = earth_surface(
        &PartialPressures {
            ar: 0.0,
            ..EARTH_DRY_AIR
        },
        WattPerSquareMetre(0.0),
    );
    let with = earth_surface(
        &PartialPressures {
            ar: EARTH_ARGON_BAR,
            ..EARTH_DRY_AIR
        },
        WattPerSquareMetre(0.0),
    );
    let warming = with - without;
    println!("Earth's dry column: {without:.3} K, with its argon {with:.3} K ({warming:+.3} K)");
    // An upper bound only (see `EARTH_ARGON_WARMING_K`).
    assert!(warming < EARTH_ARGON_WARMING_K, "{warming}");
}

/// Source: Earth's preindustrial CO₂, 280 ppm, 2.8e-4 bar (Myhre et al.
/// 1998, doi:10.1029/98GL01908), in [`EARTH_MEASURED_AIR`]: Earth's
/// measured air at 280 ppm, without its argon (the checks add it), bar.
const EARTH_MEASURED_AIR_NO_AR: PartialPressures = PartialPressures {
    co2: 2.8e-4,
    ..EARTH_MEASURED_AIR
};

/// Definition: the solver of the wet checks, [`SOLVER`] narrowed to
/// 1e-5 K, so that its width is far under the hundredths of a kelvin the
/// checks compare.
const FINE_SOLVER: Solver = Solver {
    tolerance: Kelvin(1e-5),
    ..SOLVER
};

/// The surface temperature, K, of a wet Earth under `dry` air: the
/// column's balance with its vapour following the surface
/// ([`surface_vapour`] with all the water it can hold), on Earth's
/// starlight ([`earth_light`]), a black surface and the standard gravity,
/// solved from the grey body up by [`bracket_up`] and [`regula_falsi`]
/// with [`FINE_SOLVER`], on a fresh cache. These are fixed inputs, not
/// the settled reference Earth of `system` (its albedo, emissivity and
/// clouds).
fn wet_earth(dry: &PartialPressures) -> f64 {
    let light = earth_light();
    let absorbed = absorbed(light, dry, WattPerSquareMetre(0.0), None).0;
    let sky = skin(light);
    let mut cache = ColumnCache::default();
    let mut excess = |t: f64| {
        let gases = PartialPressures {
            h2o: surface_vapour(Kelvin(t), Bar(f64::INFINITY)).0,
            ..*dry
        };
        outgoing_longwave(
            &gases,
            NO_OZONE,
            Kelvin(t),
            sky,
            STANDARD_GRAVITY,
            Profile::CLIMATE,
            None,
            &mut cache,
        )
        .0 - absorbed
    };
    let bare = (absorbed / STEFAN_BOLTZMANN).powf(0.25);
    let start = Point {
        x: bare,
        f: excess(bare),
    };
    let (low, high) = bracket_up(&mut excess, absorbed, start, HOTTEST);
    regula_falsi(
        excess,
        low,
        high,
        FINE_SOLVER.tolerance.0,
        FINE_SOLVER.iterations,
    )
    .x
}

/// The warming, K, of the wet Earth when its air gains `added`, with
/// argon's molar heat capacity `argon_cp` in the column.
fn warming(added: PartialPressures, argon_cp: f64) -> f64 {
    use crate::radiation::column::AR_HEAT_CAPACITY_OVERRIDE;
    AR_HEAT_CAPACITY_OVERRIDE.with(|c| c.set(Some(argon_cp)));
    let base = wet_earth(&EARTH_MEASURED_AIR_NO_AR);
    let more = wet_earth(&PartialPressures {
        n2: EARTH_MEASURED_AIR_NO_AR.n2 + added.n2,
        ar: EARTH_MEASURED_AIR_NO_AR.ar + added.ar,
        ..EARTH_MEASURED_AIR_NO_AR
    });
    AR_HEAT_CAPACITY_OVERRIDE.with(|c| c.set(None));
    more - base
}

/// On a wet Earth at 280 ppm (fixed inputs, see [`wet_earth`]), Earth's
/// 0.0127 bar of argon against as much N₂, with two checks that keep
/// apart what each part of the column does with the argon:
///
/// 1. With argon given N₂'s heat capacity, only the radiation tells the
///    two apart, and argon warms, at most as much as N₂:
///    `0 < ΔT(Ar) <= ΔT(N₂)`. Source: argon broadens CO₂'s and water's
///    lines at most as N₂ does (0.78 of N₂ for CO₂, Reichle 1969; about
///    0.37 of air for water, Claveau & Valentin 2009; study 29). The
///    column counts it as air (a departure), so equality is allowed.
/// 2. With argon's own heat capacity, it warms more than with N₂'s.
///    Definition: the dry adiabatic lapse is `g / c_p` per unit mass
///    (`R / c_p` in `d ln T / d ln p` per mole), and argon's `c_p` is
///    below N₂'s, 20.786 against 29.124 J/(mol·K) at 298.15 K, 520
///    against 1040 J/(kg·K) (Chase 1998, NIST-JANAF tables Ar-001 and
///    N-023): the steeper slope warms the surface under the same
///    emission. The override takes a constant, so argon "as N₂" holds
///    N₂'s 298.15 K value, within 0.1 % of N₂'s own from 100 to 300 K.
#[test]
fn argon_warms_as_air_broadens_and_its_slope_steepens() {
    let argon = PartialPressures {
        ar: EARTH_ARGON_BAR,
        ..PartialPressures::default()
    };
    let nitrogen = PartialPressures {
        n2: EARTH_ARGON_BAR,
        ..PartialPressures::default()
    };
    // N₂'s heat capacity at the tables' standard temperature (Chase 1998,
    // N-023), a constant as the override takes one.
    let n2_cp = crate::radiation::gases::heat_capacity::molar_heat_capacity(
        crate::radiation::gases::heat_capacity::HeatGas::N2,
        crate::radiation::gases::heat_capacity::STANDARD_TEMPERATURE.0,
    );
    let ar_cp = crate::radiation::gases::AR_HEAT_CAPACITY;
    let with_n2 = warming(nitrogen, ar_cp);
    let as_n2 = warming(argon, n2_cp);
    let own = warming(argon, ar_cp);
    println!(
        "wet Earth at 280 ppm, +{EARTH_ARGON_BAR} bar: N₂ {with_n2:+.4} K, \
         argon with N₂'s cp {as_n2:+.4} K, argon {own:+.4} K"
    );
    assert!(as_n2 > 0.0 && as_n2 <= with_n2, "{as_n2} against {with_n2}");
    assert!(own > as_n2, "{own} against {as_n2}");
}

#[test]
fn the_ceiling_is_the_hottest_star() {
    let sun = SOLAR_EFFECTIVE_TEMPERATURE;
    let cool = Kelvin(RED_DWARF_K);
    assert_eq!(second_law_ceiling([cool, sun]), sun);
    assert_eq!(second_law_ceiling([sun, cool]), sun);
    assert_eq!(second_law_ceiling([]), HOTTEST);
}

/// Definition: a red dwarf's effective temperature, K, a star cooler than
/// the Sun for [`the_ceiling_is_the_hottest_star`].
const RED_DWARF_K: f64 = 3000.0;

/// Definition: a runaway's steam and CO₂, bar, thick enough that its
/// column, under [`RUNAWAY_LIGHT_K`]'s light, balances above the Sun's
/// photosphere (study 41's seed 25 b, rounded: 404.5 bar of steam and
/// 229.1 of CO₂ on 8.30 m/s², at an equilibrium of 3107 K).
const RUNAWAY_AIR: PartialPressures = PartialPressures {
    n2: 0.0,
    co2: 230.0,
    h2o: 400.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the rounding of `(σT⁴/σ)^¼` back to `T`, a share, 1e-12.
const ROUNDING: f64 = 1e-12;

/// Definition: the equilibrium temperature, K, of [`RUNAWAY_AIR`]'s light.
const RUNAWAY_LIGHT_K: f64 = 3100.0;

#[test]
fn no_surface_is_hotter_than_its_star() {
    // The second law (`second_law_ceiling`): under the Sun the surface
    // stops at 5772 K whatever its column, and the search does not go
    // past it.
    let solve = |ceiling: Kelvin| {
        surface_root(
            starlight_of(Kelvin(RUNAWAY_LIGHT_K)),
            &RUNAWAY_AIR,
            NO_OZONE,
            WattPerSquareMetre(0.0),
            black(),
            STANDARD_GRAVITY,
            SOLVER,
            ceiling,
            Profile::CLIMATE,
            None,
            &mut ColumnCache::default(),
        )
        .expect("a column under its skin balances")
    };
    let free = solve(HOTTEST);
    let capped = solve(SOLAR_EFFECTIVE_TEMPERATURE);
    println!("free {:.1} K, under the Sun {:.1} K", free.x, capped.x);
    assert!(free.x > SOLAR_EFFECTIVE_TEMPERATURE.0, "{free:?}");
    assert_eq!(capped.x, SOLAR_EFFECTIVE_TEMPERATURE.0);
    // Under a ceiling below the light's own equilibrium temperature the
    // lower bound is kept: the grey body still radiates what the surface
    // absorbs, and the search does not go past it.
    let grey = solve(Kelvin(RED_DWARF_K));
    let bound = Kelvin(RED_DWARF_K).0.max(RUNAWAY_LIGHT_K);
    assert!(grey.x >= RUNAWAY_LIGHT_K * (1.0 - ROUNDING), "{grey:?}");
    assert!(
        grey.x <= bound * (1.0 + ROUNDING),
        "{grey:?} over {bound} K"
    );
}

/// Definition: the plateaus, W/m², the step of the moist plateau's fixed
/// point is read under in `the_plateau_step_rises_with_the_skin`: from
/// under the floor cases of #806 (61.7 W/m²) to above its hottest own
/// plateau (5985 W/m²), closer together below the floor, where a step
/// that fell would make the shortcut wrong.
const STEP_PLATEAUS: [f64; 9] = [
    50.0, 100.0, 150.0, 200.0, 250.0, 289.7, 500.0, 1500.0, 6000.0,
];

/// Definition: a steam runaway that keeps 10 bar of water in Earth's dry
/// air on Mars's gravity, 3.71 m/s² (NASA Mars Fact Sheet), whose own
/// plateau settles under Earth's.
fn steam_runaway() -> (PartialPressures, Bar, MetrePerSecondSquared) {
    (EARTH_DRY_AIR, Bar(10.0), MetrePerSecondSquared(3.71))
}

/// Definition: a runaway under a Venus-like dry air (90 bar of CO₂ and
/// 3 of N₂) that keeps 1 bar of water, on Earth's gravity, whose own
/// plateau settles under Earth's.
fn thick_runaway() -> (PartialPressures, Bar, MetrePerSecondSquared) {
    let dry = PartialPressures {
        n2: 3.0,
        co2: 90.0,
        o2: 0.0,
        ar: 0.0,
        ..EARTH_DRY_AIR
    };
    (dry, Bar(1.0), STANDARD_GRAVITY)
}

/// Definition: a runaway that keeps 0.1 bar of water in Earth's dry air
/// on Earth's gravity, whose thin steam lets its own plateau settle
/// above Earth's.
fn thin_runaway() -> (PartialPressures, Bar, MetrePerSecondSquared) {
    (EARTH_DRY_AIR, Bar(0.1), STANDARD_GRAVITY)
}

#[test]
fn the_plateau_step_rises_with_the_skin() {
    // `moist_plateau_above` stops after one step when it lands under
    // its floor: that is exact only if the step never falls as the
    // plateau, and so the skin, rises.
    step_rises_with_the_skin(NO_OZONE);
}

#[test]
fn the_plateau_step_rises_with_the_skin_under_ozone() {
    // Ozone is the one input the column places at the skin temperature
    // (its stratosphere).
    step_rises_with_the_skin(EARTH_OZONE_COLUMN);
}

/// Checks the step of the moist plateau's fixed point over
/// [`STEP_PLATEAUS`] on each test runaway under `ozone`.
fn step_rises_with_the_skin(ozone: DobsonUnit) {
    for (dry, water, gravity) in [steam_runaway(), thick_runaway(), thin_runaway()] {
        let mut cache = ColumnCache::default();
        let steps: Vec<f64> = STEP_PLATEAUS
            .iter()
            .map(|&p| {
                plateau_step(
                    &dry,
                    ozone,
                    water,
                    gravity,
                    Profile::SATURATED,
                    &PLATEAU_SURFACES,
                    WattPerSquareMetre(p),
                    &mut cache,
                )
                .0
            })
            .collect();
        assert!(
            steps.windows(2).all(|w| w[1] >= w[0]),
            "{dry:?} {water:?} {ozone:?}: {steps:?}"
        );
    }
}

/// A solve of the moist plateau, [`moist_plateau`] or
/// [`moist_plateau_above`].
type PlateauSolve = fn(
    &PartialPressures,
    DobsonUnit,
    Bar,
    MetrePerSecondSquared,
    Profile,
    &[Kelvin],
    WattPerSquareMetre,
    &mut ColumnCache,
) -> WattPerSquareMetre;

#[test]
fn a_floored_plateau_is_the_larger_of_its_solve_and_its_floor() {
    floored_plateau_is_the_larger(
        NO_OZONE,
        [
            (steam_runaway(), false),
            (thick_runaway(), false),
            (thin_runaway(), true),
        ],
    );
}

#[test]
fn a_floored_plateau_under_ozone_is_the_larger_of_its_solve_and_its_floor() {
    // The floor of an ozone-bearing runaway is Earth's under the same
    // ozone, lower than the ozone-free one. Only the runaways under the
    // floor, where the shortcut is taken: above it the path is the full
    // solve whatever the ozone.
    floored_plateau_is_the_larger(
        EARTH_OZONE_COLUMN,
        [(steam_runaway(), false), (thick_runaway(), false)],
    );
}

/// Checks [`moist_plateau_above`] against the larger of the full solve
/// and the floor, bit for bit, on each runaway of `cases` under `ozone`,
/// with whether its plateau settles above the floor; under the floor,
/// the first step lands there, so the shortcut is the path taken.
fn floored_plateau_is_the_larger<const N: usize>(
    ozone: DobsonUnit,
    cases: [((PartialPressures, Bar, MetrePerSecondSquared), bool); N],
) {
    for ((dry, water, gravity), above) in cases {
        let mut cache = ColumnCache::default();
        let floor = earth_moist_plateau_under(ozone, &mut cache);
        let first = plateau_step(
            &dry,
            ozone,
            water,
            gravity,
            Profile::SATURATED,
            &PLATEAU_SURFACES,
            floor,
            &mut cache,
        );
        assert_eq!(first.0 > floor.0, above, "{first:?} against {floor:?}");
        let solve = |f: PlateauSolve| {
            f(
                &dry,
                ozone,
                water,
                gravity,
                Profile::SATURATED,
                &PLATEAU_SURFACES,
                floor,
                &mut ColumnCache::default(),
            )
        };
        let full = solve(moist_plateau);
        assert_eq!(full.0 > floor.0, above, "{full:?} against {floor:?}");
        let floored = solve(moist_plateau_above);
        assert_eq!(floored.0.to_bits(), full.0.max(floor.0).to_bits());
    }
}

/// [`EARTH_MOIST_PLATEAU`] is the plateau [`moist_plateau`] solves on its
/// inputs, from [`SIMPSON_NAKAJIMA_W_M2`]: a change of the column, its
/// gases or those inputs fails here until the constant is re-measured
/// (nextest prints it with `--no-capture`). Within 1e-12 relative rather than to
/// the bit, so that a platform's libm an ulp apart does not fail it; on
/// macOS it is exact.
#[test]
fn the_earth_plateau_is_the_solved_plateau() {
    let solved = moist_plateau(
        &EARTH_DRY_AIR,
        EARTH_PLATEAU_OZONE,
        Bar(f64::INFINITY),
        STANDARD_GRAVITY,
        Profile::PLATEAU,
        &PLATEAU_SURFACES,
        SIMPSON_NAKAJIMA_W_M2,
        &mut ColumnCache::default(),
    );
    println!(
        "solved {:?} W/m², constant {:?}",
        solved.0, EARTH_MOIST_PLATEAU.0
    );
    assert!(
        (solved.0 / EARTH_MOIST_PLATEAU.0 - 1.0).abs() < 1e-12,
        "solved {:?} vs EARTH_MOIST_PLATEAU {:?}",
        solved.0,
        EARTH_MOIST_PLATEAU.0
    );
}

/// Source: the molar mass of the CIPM-2007 reference dry air, 28.965 46
/// g/mol (Picard et al. 2008, eq. 3 over Table 1), kg/mol.
const CIPM_DRY_AIR_MOLAR_MASS: f64 = 28.965_46e-3;

/// Source: what Table 1's eight minor gases add to that molar mass,
/// 0.000 537 g/mol (the sum of their `x_i M_i`), kg/mol: the most that
/// leaving them out can move it.
const CIPM_MINOR_GASES_MOLAR_MASS: f64 = 0.000_537e-3;

/// Definition: the most the column's abridged atomic weights (IUPAC 2021,
/// half a unit of their last digit: N₂ and O₂ ±0.001, Ar ±0.005, CO₂
/// ±0.0015 g/mol) can move the air's molar mass, its shares times those,
/// 0.001 038 g/mol (rounded up), kg/mol.
const ABRIDGED_WEIGHTS_MOLAR_MASS: f64 = 0.001_038e-3;

/// Earth's reference air is the CIPM-2007 air: its molar mass is the
/// formula's, but for the minor gases it leaves out and the abridged
/// atomic weights the column takes (Wiki study 77).
#[test]
fn earths_reference_air_weighs_as_the_cipm_air() {
    let m = EARTH_DRY_AIR.molar_mass();
    println!("Earth's reference air: {:.5} g/mol", m * 1e3);
    assert!(
        (m - CIPM_DRY_AIR_MOLAR_MASS).abs()
            <= CIPM_MINOR_GASES_MOLAR_MASS + ABRIDGED_WEIGHTS_MOLAR_MASS,
        "{m}"
    );
}

/// A plateau of none, or a negative one, holds the runaway albedo at the
/// top of its guard (#1247).
#[test]
fn the_runaway_albedo_holds_its_guard() {
    let (_, greatest) = RUNAWAY_ALBEDO;
    for plateau in [0.0, -1.0] {
        let albedo = runaway_albedo(SOLAR_EFFECTIVE_TEMPERATURE, WattPerSquareMetre(plateau));
        assert_eq!(albedo.get(), greatest, "{plateau} W/m²");
    }
}

/// A NaN plateau panics: the climate solver refuses it before (#1247).
#[test]
#[should_panic(expected = "a held albedo of a finite plateau")]
fn a_nan_plateau_panics_in_the_runaway_albedo() {
    runaway_albedo(SOLAR_EFFECTIVE_TEMPERATURE, WattPerSquareMetre(f64::NAN));
}

/// Source: Wiki study 81 § 1: the condensing-CO₂ air of its base case (a
/// methane Earth at 1.31365 au round a 3300 K star on its frozen branch,
/// 19.75 bar of CO₂), its surface partial pressures, bar, at the foot of
/// its CO₂ plateau (247.94 K), its SO₂ trace left out.
const CO2_PLATEAU_AIR: PartialPressures = PartialPressures {
    n2: 0.991_431_090_349_439_1,
    co2: 16.711_651_483_892_766,
    h2o: 0.000_476_871_834_163_582_6,
    ch4: 4.908_136_580_947_572,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.012_065_600_470_670_672,
};

/// Source: Wiki study 81 § 1: the light, W/m², its base case absorbs
/// under its 0.2555 albedo.
const CO2_PLATEAU_LIGHT: WattPerSquareMetre = WattPerSquareMetre(146.7863);

/// Source: Wiki study 81 § 1: the internal heat, W/m², of its base case
/// (the reference Earth's of the climate's fixtures).
const CO2_PLATEAU_HEAT: WattPerSquareMetre = WattPerSquareMetre(0.092_232_453_164_622_56);

/// Source: Wiki study 81 § 1: the gravity, m/s², of its base case.
const CO2_PLATEAU_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(9.87415);

/// Calibration: how far the balance's root on
/// [`CO2_PLATEAU_LEVELS_PER_DECADE`] may sit from the root on twice as
/// many levels, K, the latter linearised from the first (its outgoing
/// flux at the first root over the slope, `T − ΔF / (dF/dT)`, not solved
/// again): Wiki study 81 § 7's criterion, 0.1 K (its 13 cases within
/// 0.099 K of 160 levels, solved).
const CO2_PLATEAU_ROOT_K: f64 = 0.1;

/// Calibration: the least the climate's own grid
/// ([`Profile::CLIMATE`]) leaves the same root too cold, K, its root
/// linearised as [`CO2_PLATEAU_ROOT_K`]'s, so that the test reads a
/// plateau where the grid matters: study 81 § 3 (a) measured 0.68 to
/// 2.04 K over its 13 cases (1.51 K on this one, solved).
const CO2_PLATEAU_COARSE_K: f64 = 0.5;

/// Calibration: the step, K, of the finite difference that turns a change
/// of the outgoing flux at the root into a change of the root, a
/// numerical choice with no source: the slope of the flux is smooth over
/// a kelvin, and the shifts it converts are of that order (0.062 K to
/// the finer grid, 1.290 K to the climate's, measured 2026-12-18).
const CO2_PLATEAU_SLOPE_STEP_K: f64 = 1.0;

#[test]
fn the_co2_plateaus_grid_is_converged() {
    // Study 81's base case, its albedo held: the root of the balance on
    // the CO₂ plateau's grid against twice as many levels, and against
    // the climate's own grid, which leaves it too cold. Each other grid's
    // root is read from its outgoing flux at the plateau grid's root,
    // `T − ΔF / (dF/dT)`, rather than solved again: the balance absorbs
    // the same light on every grid, so a grid that sends out ΔF less at
    // the root balances ΔF / (dF/dT) warmer.
    let mut cache = ColumnCache::default();
    let plateau = surface_temperature(
        CO2_PLATEAU_LIGHT,
        &CO2_PLATEAU_AIR,
        NO_OZONE,
        CO2_PLATEAU_HEAT,
        black(),
        CO2_PLATEAU_GRAVITY,
        SOLVER,
        HOTTEST,
        Profile::CO2_PLATEAU,
        None,
        &mut cache,
    )
    .expect("a column under its skin balances")
    .0;
    let mut flux = |t: f64, profile: Profile| {
        outgoing_longwave(
            &CO2_PLATEAU_AIR,
            NO_OZONE,
            Kelvin(t),
            skin(CO2_PLATEAU_LIGHT),
            CO2_PLATEAU_GRAVITY,
            profile,
            None,
            &mut cache,
        )
        .0
    };
    let at_root = flux(plateau, Profile::CO2_PLATEAU);
    let slope = (flux(plateau + CO2_PLATEAU_SLOPE_STEP_K, Profile::CO2_PLATEAU) - at_root)
        / CO2_PLATEAU_SLOPE_STEP_K;
    let mut root = |profile: Profile| plateau + (at_root - flux(plateau, profile)) / slope;
    let fine = root(Profile::CO2_PLATEAU.on(2.0 * CO2_PLATEAU_LEVELS_PER_DECADE));
    let coarse = root(Profile::CLIMATE);
    println!(
        "CO₂ plateau's root: {plateau:.4} K, twice as fine {fine:.4} K, climate's grid {coarse:.4} K"
    );
    assert!(slope > 0.0, "{slope}");
    assert!(
        (plateau - fine).abs() < CO2_PLATEAU_ROOT_K,
        "{plateau} vs {fine}"
    );
    assert!(fine - coarse > CO2_PLATEAU_COARSE_K, "{coarse} vs {fine}");
}

/// Source: Wiki study 81 § 1: its base case's albedo, which its light is
/// taken back through to the light it would absorb under none.
const CO2_PLATEAU_ALBEDO: f64 = 0.2555;

/// Definition: the surfaces, K, over which Earth's air is shown not to
/// saturate its CO₂: from its grey body under no albedo (about 278 K) to
/// 200 K above it, every 10 K (the range of study 81 § 4).
const EARTH_SCAN_K: (f64, f64, f64) = (278.0, 478.0, 10.0);

#[test]
fn co2_saturates_in_a_thick_co2_air_and_not_in_earths() {
    // Study 81 § 4: the base case's CO₂ condenses in the climate's column
    // at its grey body under no albedo, the hottest the balance's lowest
    // end reaches; Earth's never does from there up.
    let light = WattPerSquareMetre(CO2_PLATEAU_LIGHT.0 / (1.0 - CO2_PLATEAU_ALBEDO));
    let held = absorbed(light, &CO2_PLATEAU_AIR, CO2_PLATEAU_HEAT, None);
    let grey = Kelvin((held.0 / STEFAN_BOLTZMANN).powf(0.25));
    assert!(co2_saturates(
        &CO2_PLATEAU_AIR,
        grey,
        skin(light),
        CO2_PLATEAU_GRAVITY,
        Profile::CLIMATE
    ));
    let (from, to, step) = EARTH_SCAN_K;
    let mut t = from;
    while t <= to {
        assert!(
            !co2_saturates(
                &EARTH_AIR,
                Kelvin(t),
                skin(earth_light()),
                STANDARD_GRAVITY,
                Profile::CLIMATE
            ),
            "{t} K"
        );
        t += step;
    }
    assert!(!co2_saturates(
        &PartialPressures::default(),
        grey,
        skin(light),
        CO2_PLATEAU_GRAVITY,
        Profile::CLIMATE
    ));
}

/// Definition: the hot stratosphere's levels, bar, from Earth's ground
/// up.
const HOT_ALOFT_BAR: [f64; 4] = [1.0, 0.1, 0.01, 1e-3];

/// Definition: the hot stratosphere's temperatures, K: Earth's 288 K
/// ground under a stratosphere at 1000 K, far hotter than any surface
/// Earth's light can hold.
const HOT_ALOFT_K: [f64; 4] = [288.0, 1000.0, 1000.0, 1000.0];

#[test]
fn a_column_hotter_aloft_than_its_ground_has_no_balance_at_the_bound() {
    // Under the skin the column radiates no more than its surface, so the
    // grey body bounds the balance from below. A stratosphere hotter than
    // the surface radiates more, so the excess at the bound is positive
    // and the bound is no balance (#850, Wiki study 82).
    let adiabat = vec![HOT_ALOFT_K[0]; HOT_ALOFT_BAR.len()];
    let upper = UpperProfile::new(HOT_ALOFT_BAR.to_vec(), HOT_ALOFT_K.to_vec(), adiabat)
        .expect("a valid profile");
    let solve = |upper: Option<&UpperProfile>| {
        surface_temperature(
            earth_light(),
            &EARTH_AIR,
            NO_OZONE,
            WattPerSquareMetre(0.0),
            black(),
            STANDARD_GRAVITY,
            SOLVER,
            HOTTEST,
            Profile::CLIMATE,
            upper,
            &mut ColumnCache::default(),
        )
    };
    let bare = EARTH_EQUILIBRIUM.0;
    match solve(Some(&upper)) {
        Err(Unbalanced { lowest }) => assert!((lowest.0 - bare).abs() < 1e-9 * bare, "{lowest:?}"),
        found => panic!("a balance under the hot stratosphere: {found:?}"),
    }
    let skin = solve(None).expect("a column under its skin balances");
    assert!(skin.0 > bare, "{skin:?}");
}

/// Definition: an air too thin to radiate, bar of N₂.
const TOO_THIN_BAR: f64 = 1e-20;

#[test]
fn a_column_too_thin_to_radiate_balances_at_its_grey_body_under_an_upper_profile() {
    // The column sends out what its surface does, so the excess at the
    // grey body is zero up to rounding (its sign is the rounding's) and
    // negative one tolerance under it: the grey body is the balance, as
    // the reference systems' nearly airless planets find it (#850).
    let air = PartialPressures {
        n2: TOO_THIN_BAR,
        ..PartialPressures::default()
    };
    let pressure: Vec<f64> = HOT_ALOFT_BAR.iter().map(|p| p * TOO_THIN_BAR).collect();
    let adiabat = vec![HOT_ALOFT_K[0]; pressure.len()];
    let upper =
        UpperProfile::new(pressure, HOT_ALOFT_K.to_vec(), adiabat).expect("a valid profile");
    let t = surface_temperature(
        earth_light(),
        &air,
        NO_OZONE,
        WattPerSquareMetre(0.0),
        black(),
        STANDARD_GRAVITY,
        SOLVER,
        HOTTEST,
        Profile::CLIMATE,
        Some(&upper),
        &mut ColumnCache::default(),
    )
    .expect("the grey body balances");
    let bare = EARTH_EQUILIBRIUM.0;
    assert!((t.0 - bare).abs() < 1e-9 * bare, "{t:?} against {bare} K");
}

#[test]
fn an_upper_profile_takes_no_stratospheric_share_off_the_light() {
    // Issue #1331, Wiki study 87 § 3: under an upper profile the
    // equilibrium already took the light the stratosphere's methane and
    // haze absorb, so all of it and the heat are absorbed; under the skin
    // the stratosphere's share of Titan's light is taken off.
    let adiabat = vec![HOT_ALOFT_K[0]; HOT_ALOFT_BAR.len()];
    let upper = UpperProfile::new(HOT_ALOFT_BAR.to_vec(), HOT_ALOFT_K.to_vec(), adiabat)
        .expect("a valid profile");
    let light = starlight_of(Kelvin(TITAN_EFFECTIVE_K));
    let heat = WattPerSquareMetre(1.0);
    let all = light.0 + heat.0;
    let profiled = absorbed(light, &TITAN_SURFACE_AIR, heat, Some(&upper));
    assert_eq!(profiled.0, all);
    let skin = absorbed(light, &TITAN_SURFACE_AIR, heat, None);
    assert!(skin.0 < all, "{skin:?}");
}
