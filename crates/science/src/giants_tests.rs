use super::*;
use crate::units::Metre;

/// Source: Jupiter's equatorial radius at 1 bar, 71 492 km (NASA Jupiter
/// Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/, read 2026-11-21;
/// study `giants-and-envelopes.md` §1.6).
const JUPITER_RADIUS_KM: f64 = 71_492.0;

/// Source: Saturn's equatorial radius at 1 bar, 60 268 km (NASA Saturn
/// Fact Sheet, read 2026-11-21; study §1.6).
const SATURN_RADIUS_KM: f64 = 60_268.0;

/// Source: Jupiter's mass in Earth masses, 318 (1898e24 kg over
/// 5.97e24 kg, NASA fact sheets; study §1.6).
const JUPITER_MASS: EarthMass = EarthMass(318.0);

/// Source: Saturn's mass in Earth masses, 95.1 (568e24 kg over 5.97e24 kg,
/// NASA fact sheets; study §1.6).
const SATURN_MASS: EarthMass = EarthMass(95.1);

/// Source: Jupiter and Saturn orbit near 9.5 au, the coldest distance of
/// Fortney et al. 2007 Tables 2 to 4 (study §1.6).
const OUTER_DISTANCE_AU: f64 = 9.5;

/// Source: age of the solar system as Fortney et al. 2007 Table 4 takes
/// it, 4.5 Gyr.
const TABLE_4_AGE: Gyr = Gyr(4.5);

/// Source: one Jupiter mass in the tables, 317.89 M⊕ (the `Me` column of
/// the `.dat` row with `Mj` 1.000; study §1.2).
const ONE_JUPITER_MASS: EarthMass = EarthMass(317.89);

/// Source: the hottest-but-one distance of Fortney et al. 2007 Table 4,
/// 0.045 au.
const HOT_DISTANCE_AU: f64 = 0.045;

/// Source: Fortney, Marley & Barnes 2007, ApJ 659, 1661, Table 4 ("Giant
/// Planet Radii at 4.5 Gyr"), row 0.045 AU, core 0, column 1.0 M_J
/// (318 M⊕): 1.107 R_J. Read on 2026-11-21 in the ar5iv rendering of
/// arXiv:astro-ph/0612671.
const TABLE_4_HOT_JUPITER_RJ: f64 = 1.107;

/// Source: Fortney et al. 2007 Table 1, first "50/50" (ice-rock) row:
/// 2.48, 3.23 and 4.03 R⊕ at 10, 31.6 and 100 M⊕ (read 2026-11-21 in the
/// ar5iv rendering of arXiv:astro-ph/0612671).
const TABLE_1_ICE_ROCK: [(f64, f64); 3] = [(10.0, 2.48), (31.6, 3.23), (100.0, 4.03)];

/// Source: Fortney et al. 2007, the text after Eq. 7: the fit reproduces
/// Table 1 to 2.5 % on average.
const EQ_7_ACCURACY: f64 = 0.025;

/// Definition: a test tolerance of 3 %, the study's own choice (§1.6: the
/// model must reproduce Jupiter "to within a few percent"; §5.3 says the
/// tolerances are its own, not from a source); the table gives 0.999 R_J
/// for Jupiter with a 10 M⊕ core.
const JUPITER_TOLERANCE: f64 = 0.03;

/// Definition: the 1 % tolerance the brief asks of a printed cell, the
/// interpolation between the 3.16 and 10 Gyr blocks standing in for the
/// paper's 4.5 Gyr run.
const TABLE_TOLERANCE: f64 = 0.01;

/// Source: the tabulated heavy-element cores of Fortney et al. 2007,
/// 0, 10 and 25 M⊕.
const CORES: [EarthMass; 3] = [EarthMass(0.0), EarthMass(10.0), EarthMass(25.0)];

/// Definition: a mass every tabulated core of 25 M⊕ or more exceeds.
const LIGHT_GIANT: EarthMass = EarthMass(20.0);

/// Definition: a mass of the coreless 0.02 au file absent at 1 Myr (its
/// rows start at 46.42 M⊕) and present at 3.2 Myr (from 35.94 M⊕).
const YOUNG_MISSING_MASS: EarthMass = EarthMass(40.0);

/// Source: the first two ages of the `.dat` files, 1 Myr and 3.2 Myr
/// (`t (Gyr) = 0.0010`, `0.0032`; study §1.2).
const YOUNGEST_AGES: [Gyr; 2] = [Gyr(0.0010), Gyr(0.0032)];

/// Source: the closest distance of the tables, 0.02 au.
const CLOSEST_AU: f64 = 0.02;

/// Source: the largest mass of the tables, 3 593.81 M⊕ (the last `Me` of
/// every block but the coreless 0.02 au one; study §1.2).
const TOP_MASS: EarthMass = EarthMass(3593.81);

/// Definition: about 13 Jupiter masses (13 x 317.89 M⊕, rounded), the top
/// of the giants the system engine draws.
const HEAVIEST_GIANT: EarthMass = EarthMass(4130.0);

/// Definition: a mass below the first row (12.92 M⊕) of every cored
/// block and of the 0.02 au coreless block after 0.1 Gyr.
const BELOW_EVERY_CORE: EarthMass = EarthMass(11.0);

/// The flux, in Earth fluxes, of the Sun at `au`.
fn flux_at(au: f64) -> EarthFlux {
    EarthFlux(1.0 / (au * au))
}

fn km(radius: EarthRadius) -> f64 {
    Metre::from(radius).0 / 1e3
}

#[test]
fn jupiter_at_9_5_au_and_4_5_gyr() {
    let giant = giant(
        JUPITER_MASS,
        CORES[1],
        TABLE_4_AGE,
        flux_at(OUTER_DISTANCE_AU),
    )
    .unwrap();
    let error = km(giant.radius) / JUPITER_RADIUS_KM - 1.0;
    assert!(error.abs() < JUPITER_TOLERANCE, "Jupiter off by {error}");
    assert_eq!(giant.age_used, TABLE_4_AGE);
    assert!(giant.luminosity.0 > 0.0);
}

#[test]
fn saturn_needs_a_core_between_10_and_25() {
    let at = |core| {
        km(
            giant(SATURN_MASS, core, TABLE_4_AGE, flux_at(OUTER_DISTANCE_AU))
                .unwrap()
                .radius,
        )
    };
    assert!(at(CORES[1]) > SATURN_RADIUS_KM, "core 10: {}", at(CORES[1]));
    assert!(at(CORES[2]) < SATURN_RADIUS_KM, "core 25: {}", at(CORES[2]));
}

#[test]
fn a_hot_jupiter_matches_table_4() {
    let giant = giant(
        ONE_JUPITER_MASS,
        CORES[0],
        TABLE_4_AGE,
        flux_at(HOT_DISTANCE_AU),
    )
    .unwrap();
    let rj = Metre::from(giant.radius).0 / JUPITER_RADIUS.0;
    let error = rj / TABLE_4_HOT_JUPITER_RJ - 1.0;
    assert!(error.abs() < TABLE_TOLERANCE, "{rj} R_J against Table 4");
}

#[test]
fn the_ice_rock_core_matches_table_1() {
    for (mass, radius) in TABLE_1_ICE_ROCK {
        let fit = ice_rock_core_radius(EarthMass(mass)).0;
        let error = fit / radius - 1.0;
        assert!(error.abs() < EQ_7_ACCURACY, "{mass} M⊕: {fit} R⊕");
    }
}

#[test]
fn a_core_beyond_the_rows_is_refused() {
    let refused = giant(LIGHT_GIANT, CORES[2], TABLE_4_AGE, flux_at(1.0));
    assert_eq!(
        refused.unwrap_err(),
        GiantError::OutOfTable {
            mass: LIGHT_GIANT,
            core: CORES[2]
        }
    );
    assert_eq!(core_bounds(LIGHT_GIANT), Some((CORES[0], CORES[1])));
    assert_eq!(core_bounds(BELOW_EVERY_CORE), None);
}

#[test]
fn a_missing_young_cell_falls_back_to_an_older_age() {
    let giant = giant(
        YOUNG_MISSING_MASS,
        CORES[0],
        YOUNGEST_AGES[0],
        flux_at(CLOSEST_AU),
    )
    .unwrap();
    assert_eq!(giant.age_used, YOUNGEST_AGES[1]);
    assert!(giant.radius.0.is_finite() && giant.radius.0 > 0.0);
}

#[test]
fn every_value_is_finite_across_the_grid() {
    for mass in [GAS_GIANT_MIN_MASS.0, 50.0, 318.0, 3000.0, 4130.0] {
        let (low, high) = core_bounds(EarthMass(mass)).unwrap();
        for core in [low, high] {
            for age in [0.001, 0.05, 4.5, 20.0] {
                for au in [0.01, 0.03, 0.3, 5.0, 30.0] {
                    let g = giant(EarthMass(mass), core, Gyr(age), flux_at(au)).unwrap();
                    assert!(g.radius.0.is_finite() && g.radius.0 > 0.0);
                    assert!(g.luminosity.0.is_finite() && g.luminosity.0 > 0.0);
                }
            }
        }
    }
}

#[test]
fn a_mass_above_the_table_reads_the_top_row() {
    let core = CORES[1];
    let flux = flux_at(OUTER_DISTANCE_AU);
    let heavy = giant(HEAVIEST_GIANT, core, TABLE_4_AGE, flux).unwrap();
    let top = giant(TOP_MASS, core, TABLE_4_AGE, flux).unwrap();
    assert_eq!(heavy.mass_used, TOP_MASS);
    assert_eq!(heavy.radius, top.radius);
    assert_eq!(heavy.luminosity, top.luminosity);
    assert_eq!(top.mass_used, TOP_MASS);
    assert_eq!(core_bounds(HEAVIEST_GIANT), core_bounds(TOP_MASS));
    assert!(core_bounds(HEAVIEST_GIANT).is_some());
}

#[test]
fn heavy_mass_fit_follows_thorngren() {
    assert_eq!(
        heavy_mass_fit(EarthMass(EARTH_MASSES_PER_JUPITER_MASS)).0,
        HEAVY_MASS_AT_ONE_JUPITER
    );
    // Ten Jupiter masses: 57.9 × 10^0.61 ≈ 236.6 M⊕.
    let ten = heavy_mass_fit(EarthMass(10.0 * EARTH_MASSES_PER_JUPITER_MASS)).0;
    assert!((ten - 57.9 * 10f64.powf(0.61)).abs() < 1e-9, "{ten}");
}

/// Definition: the giants refused on main 790eddeb as
/// `science.giant.out-of-table` (issue #1166, Wiki study 73 § 1), each as
/// `(mass M⊕, core M⊕, age Gyr, flux F⊕)` at the failing read, captured
/// with a print in `giant`: seed 74 `--archetype hot-jupiter=1` on the
/// branch of #701 (case 1), plain seeds 557, 2738, 916 and 1177, seed 28
/// `lava-world` and `mercury-like`, seed 46 `mercury-like`; the last is
/// the issue's own 110 M⊕ with 85 M⊕, at a test age and flux of 4.57 Gyr
/// and 10 000 F⊕. Their heavy fraction is 0.45 to 0.77, inside Baraffe et
/// al. 2008's grid.
const METAL_RICH_GIANTS: [(f64, f64, f64, f64); 9] = [
    (
        117.663_008_349_761_88,
        52.842_837_747_806_92,
        0.116_376_966_430_392_82,
        64_320.648_178_960_87,
    ),
    (
        76.459_530_669_351_79,
        51.731_362_413_704_47,
        2.099_329_831_290_703_4,
        10_432.066_322_153_9,
    ),
    (
        120.140_040_020_775_7,
        76.498_513_908_189_82,
        4.458_798_733_057_327,
        12_891.342_224_058_235,
    ),
    (
        58.515_721_518_794_72,
        35.601_304_242_775_98,
        10.0,
        64.758_884_576_163_47,
    ),
    (
        57.923_693_107_464_61,
        34.388_564_060_807_52,
        10.0,
        543.464_166_509_186,
    ),
    (
        124.186_466_402_936_53,
        81.650_970_769_680_57,
        8.816_992_368_450_133,
        8_785.775_799_327_776,
    ),
    (
        117.465_675_693_920_39,
        81.650_970_769_680_57,
        4.57,
        10_832.396_751_117_056,
    ),
    (
        110.434_402_405_309_16,
        79.746_663_142_004_99,
        4.57,
        11_215.011_798_488_362,
    ),
    (110.0, 85.0, 4.57, 10_000.0),
];

/// Definition: the giants refused on main 790eddeb that stay refused, their
/// heavy fraction above Baraffe et al. 2008's top Z of 0.9: plain seed
/// 2208 (56.1 in 56.7 M⊕, Z 0.989, study 73's case 4) and seed 46
/// `lava-world` (87.7 in 96.9 M⊕, Z 0.905), as in [`METAL_RICH_GIANTS`].
const BEYOND_Z_0_9: [(f64, f64, f64, f64); 2] = [
    (
        56.716_255_710_538_29,
        56.093_261_702_788_84,
        6.492_073_268_872_627,
        20_667.281_904_801_31,
    ),
    (
        96.909_061_500_436_44,
        87.680_006_020_738_06,
        6.469_254_896_101_714,
        24_188.252_738_883_864,
    ),
];

/// Source: Baraffe et al. 2008's irradiated isochrones
/// (`PLANET08_iso.irrad`, read 2026-12-09, sha256 in
/// `crates/science/data/GIANTS.md`; Wiki study 73 § 2.1): a planet of
/// 100 M⊕ with Z = 0.5, at 1 Gyr under a Sun at 0.045 au, 0.787 R_J.
const BARAFFE_100_ME_Z_0_5_1_GYR_RJ: f64 = 0.787;

/// Source: the planet of [`BARAFFE_100_ME_Z_0_5_1_GYR_RJ`], 100 M⊕ with
/// a heavy fraction of 0.5 (a 50 M⊕ core in Fortney et al. 2007).
const OVERLAP_PLANET: (EarthMass, f64) = (EarthMass(100.0), 0.5);

/// Definition: how close the tracks read at 1 Gyr must come to the printed
/// isochrone, 0.5 %: both are printed to 0.001 R_J, and the track is read
/// linearly in log age between its rows.
const ISOCHRONE_TOLERANCE: f64 = 0.005;

/// Source: Wiki study 73 § 7, case 2: the overlap of Fortney et al. 2007 and
/// Baraffe et al. 2008 at that planet, within 2 %.
const OVERLAP_TOLERANCE: f64 = 0.02;

/// Source: Wiki study 73 § 3 and § 7, case 3: the radius jumps by at most
/// 2.3 % at Fortney's floors, at 0.045 au and 1 Gyr; tested at 2.5 %.
const FLOOR_JUMP_TOLERANCE: f64 = 0.025;

/// Source: the lightest rows of Fortney et al. 2007's 100 and 50 M⊕ core
/// blocks, 129.15 and 59.95 M⊕ (`giants-fortney2007.tsv`).
const CORE_FLOORS: [EarthMass; 2] = [EarthMass(129.15), EarthMass(59.95)];

/// Definition: the cores tested at each floor of [`CORE_FLOORS`]: 52.84,
/// 76.5 and 85 M⊕ at the first (study 73 § 3), 35 M⊕ at the second.
const FLOOR_CORES: [&[f64]; 2] = [&[52.84, 76.5, 85.0], &[35.0]];

/// Definition: a relative step under a floor, small enough that Fortney's
/// own rows barely move across it.
const UNDER_FLOOR: f64 = 1e-6;

/// Source: Baraffe et al. 2008's top heavy-element fraction, Z = 0.9
/// (`FILES_DESCRIPTION` of their grid).
const BARAFFE_TOP_Z: f64 = 0.9;

/// Definition: cores from under to above the largest Fortney et al. 2007
/// reads at 110 M⊕ (50 M⊕), up to a heavy fraction of 0.9.
const RISING_CORES: [f64; 7] = [40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 99.0];

/// Source: an age at which both Fortney et al. 2007 and Baraffe et al. 2008
/// (Tables 4 and 5) print radii, 1 Gyr (study 73 § 3).
const ONE_GYR: Gyr = Gyr(1.0);

#[test]
fn a_metal_rich_giant_left_by_the_escape_is_read() {
    for (mass, core, age, flux) in METAL_RICH_GIANTS {
        for (age, flux) in [
            (Gyr(age), EarthFlux(flux)),
            (ONE_GYR, flux_at(HOT_DISTANCE_AU)),
        ] {
            let read = giant(EarthMass(mass), EarthMass(core), age, flux)
                .unwrap_or_else(|e| panic!("{mass} M⊕, core {core}: {e}"));
            assert!(read.radius.0.is_finite() && read.radius.0 > 0.0);
            assert!(read.luminosity.0.is_finite() && read.luminosity.0 > 0.0);
            // A metal-rich giant stays above its bare core (Eq. 7).
            assert!(read.radius.0 > ice_rock_core_radius(EarthMass(core)).0);
            // Only the radius moves: the rest is Fortney's giant at the cap.
            let cap = core_bounds(EarthMass(mass)).unwrap().1;
            let at_cap = giant(EarthMass(mass), cap, age, flux).unwrap();
            assert!(read.radius.0 < at_cap.radius.0);
            assert_eq!(
                (read.luminosity, read.age_used, read.mass_used),
                (at_cap.luminosity, at_cap.age_used, at_cap.mass_used)
            );
        }
    }
}

#[test]
fn a_giant_above_z_0_9_stays_refused() {
    for (mass, core, age, flux) in BEYOND_Z_0_9 {
        assert!(core / mass > BARAFFE_TOP_Z);
        let (mass, core) = (EarthMass(mass), EarthMass(core));
        assert_eq!(
            giant(mass, core, Gyr(age), EarthFlux(flux)).unwrap_err(),
            GiantError::OutOfTable { mass, core }
        );
    }
}

#[test]
fn the_radius_is_continuous_at_fortneys_floors() {
    let flux = flux_at(HOT_DISTANCE_AU);
    for (floor, cores) in CORE_FLOORS.into_iter().zip(FLOOR_CORES) {
        for &core in cores {
            let core = EarthMass(core);
            let on = giant(floor, core, ONE_GYR, flux).unwrap();
            let under = EarthMass(floor.0 * (1.0 - UNDER_FLOOR));
            let under = giant(under, core, ONE_GYR, flux).unwrap();
            let jump = under.radius.0 / on.radius.0 - 1.0;
            assert!(
                jump.abs() < FLOOR_JUMP_TOLERANCE,
                "{floor:?}, {core:?}: {jump}"
            );
        }
    }
}

#[test]
fn a_heavier_core_gives_a_smaller_giant() {
    let mass = EarthMass(METAL_RICH_GIANTS[8].0);
    for (age, au) in [
        (ONE_GYR, HOT_DISTANCE_AU),
        (TABLE_4_AGE, CLOSEST_AU),
        (TABLE_4_AGE, 1.0),
    ] {
        let radii: Vec<f64> = RISING_CORES
            .map(|core| {
                giant(mass, EarthMass(core), age, flux_at(au))
                    .unwrap()
                    .radius
                    .0
            })
            .to_vec();
        assert!(
            radii.windows(2).all(|w| w[1] < w[0]),
            "{age:?}, {au} au: {radii:?}"
        );
    }
}

#[test]
fn fortney_and_baraffe_overlap_at_z_0_5() {
    let (mass, z) = OVERLAP_PLANET;
    let track = BARAFFE.radius_rj(mass, z, ONE_GYR).unwrap();
    let off = track / BARAFFE_100_ME_Z_0_5_1_GYR_RJ - 1.0;
    assert!(off.abs() < ISOCHRONE_TOLERANCE, "track {track} R_J");
    let core = EarthMass(z * mass.0);
    let fortney = giant(mass, core, ONE_GYR, flux_at(HOT_DISTANCE_AU)).unwrap();
    let rj = Metre::from(fortney.radius).0 / JUPITER_RADIUS.0;
    let off = rj / BARAFFE_100_ME_Z_0_5_1_GYR_RJ - 1.0;
    assert!(off.abs() < OVERLAP_TOLERANCE, "Fortney {rj} R_J");
}

/// Definition: the radius, in R_J, the join gave the 120.1 M⊕ giant with a
/// 76.5 M⊕ core of [`METAL_RICH_GIANTS`] (plain seed 2738) at its own age
/// and flux when it was written (#1166), pinned so that a change in the Z,
/// mass or age reading shows.
const PINNED_SEED_2738_RJ: f64 = 0.7185;

/// Source: Wiki study 73 § 3: the ratio gives 0.704 R_J for a core of
/// 85 M⊕ at the 129.15 M⊕ floor, at 0.045 au and 1 Gyr.
const STUDY_FLOOR_85_ME_RJ: f64 = 0.704;

/// Definition: the tolerance of the pinned radii, 0.001 R_J, the
/// precision the study and Baraffe et al. print.
const PIN_TOLERANCE_RJ: f64 = 1e-3;

#[test]
fn metal_rich_radii_are_pinned() {
    let rj = |g: Giant| Metre::from(g.radius).0 / JUPITER_RADIUS.0;
    let (mass, core, age, flux) = METAL_RICH_GIANTS[2];
    let own = rj(giant(EarthMass(mass), EarthMass(core), Gyr(age), EarthFlux(flux)).unwrap());
    assert!(
        (own - PINNED_SEED_2738_RJ).abs() < PIN_TOLERANCE_RJ,
        "{own} R_J"
    );
    let under = EarthMass(CORE_FLOORS[0].0 * (1.0 - UNDER_FLOOR));
    let core = EarthMass(FLOOR_CORES[0][2]);
    let floor = rj(giant(under, core, ONE_GYR, flux_at(HOT_DISTANCE_AU)).unwrap());
    assert!(
        (floor - STUDY_FLOOR_85_ME_RJ).abs() < PIN_TOLERANCE_RJ,
        "{floor} R_J"
    );
}

#[test]
fn helium_rain_gives_saturn_its_measured_heat() {
    // Source: Guillot & Gautier 2014 (arXiv:1405.3752), Table 2: Saturn's
    // internal flux, 2.01 ± 0.14 W/m²; its mean radius 58 232 km and mass
    // 95.16 M⊕ (NASA Saturn Fact Sheet). The paper's helium diagram was
    // chosen on Saturn: this checks its transfer to these tables.
    let area = 4.0 * std::f64::consts::PI * 58_232e3_f64.powi(2);
    let flux = flux_at(OUTER_DISTANCE_AU);
    let wet = giant(SATURN_MASS, CORES[1], TABLE_4_AGE, flux).unwrap();
    let dry = fortney(SATURN_MASS, CORES[1], TABLE_4_AGE, flux).unwrap();
    assert!((wet.luminosity.0 / area - 2.01).abs() < 0.14);
    assert!(dry.luminosity.0 / area < 1.0);
    assert_eq!(wet.radius, dry.radius);
}

/// Definition: a distance, au, where the star's light counts for nothing.
const FAR_FROM_A_STAR: f64 = 1e6;

#[test]
fn helium_rain_starts_at_the_published_ages() {
    // Source: Fortney & Hubbard 2004, abstract and § 3.1 and 3.2: isolated,
    // 0.7 Gyr at 0.15 M_J and 3.25 at 1; 3.5 (5.4) at 1 M_J at 10 (5) au.
    for (jupiters, au, onset, margin) in [
        (0.1501, FAR_FROM_A_STAR, 0.7, 0.01),
        (1.0, FAR_FROM_A_STAR, 3.25, 0.01),
        (1.0, 10.0, 3.5, 0.1),
        (1.0, 5.0, 5.4, 0.2),
    ] {
        let mass = EarthMass(jupiters * EARTH_MASSES_PER_JUPITER_MASS);
        let flux = flux_at(au);
        let rains = |age: f64| {
            giant(mass, CORES[1], Gyr(age), flux).unwrap().luminosity
                != fortney(mass, CORES[1], Gyr(age), flux).unwrap().luminosity
        };
        assert!(!rains(onset - margin), "{jupiters} M_J before {onset} Gyr");
        assert!(rains(onset + margin), "{jupiters} M_J after {onset} Gyr");
    }
}

#[test]
fn helium_rain_slows_the_cooling_by_the_published_factor() {
    // Source: Fortney & Hubbard 2004, § 3.1: an isolated Jupiter cools 4.5
    // times slower from 3.25 Gyr on. At 5 Gyr it is under the largest excess.
    let mass = EarthMass(EARTH_MASSES_PER_JUPITER_MASS);
    let flux = flux_at(FAR_FROM_A_STAR);
    let slowed = Gyr(3.25 + (5.0 - 3.25) / 4.5);
    let wet = giant(mass, CORES[1], Gyr(5.0), flux).unwrap().luminosity;
    let dry = fortney(mass, CORES[1], slowed, flux).unwrap().luminosity;
    // The star's delay at that distance leaves 0.03 %.
    assert!((wet.0 / dry.0 - 1.0).abs() < 1e-3);
}

#[test]
fn helium_rain_stays_within_the_published_excess() {
    // Source: Fortney & Hubbard 2004, § 3.1: at most 2.25 times the model
    // without rain up to 0.3 M_J, near 1.7 above; no metallic hydrogen
    // under 0.15 M_J; § 3.2: none under 0.7 M_J at 5 au, no effect within
    // a few au.
    for (jupiters, au, most) in [
        (0.14, 9.5, 1.0),
        (0.2, 9.5, 2.25),
        (0.3, 9.5, 2.25),
        (1.0, 9.5, 1.7),
        (2.0, 9.5, 1.7),
        (0.5, 5.0, 1.0),
        (0.2, 2.0, 1.0),
        (1.0, 3.0, 1.0),
        (1.0, 1.0, 1.0),
        (1.0, 0.05, 1.0),
    ] {
        for age in [0.5, 2.0, 4.5, 8.0, 10.0, 13.0] {
            let mass = EarthMass(jupiters * EARTH_MASSES_PER_JUPITER_MASS);
            let wet = giant(mass, CORES[1], Gyr(age), flux_at(au)).unwrap();
            let dry = fortney(mass, CORES[1], Gyr(age), flux_at(au)).unwrap();
            let factor = wet.luminosity.0 / dry.luminosity.0;
            assert!(
                (1.0..=most * (1.0 + 1e-12)).contains(&factor),
                "{jupiters} M_J at {au} au and {age} Gyr: {factor}"
            );
        }
    }
}
