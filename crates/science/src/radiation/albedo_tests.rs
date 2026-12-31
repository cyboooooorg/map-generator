//! Tests of the shortwave budget, ported from `legacy-final`'s
//! `planet/albedo.rs` over a given ground albedo (the surface cover and
//! its albedos come with the global climate), with the checks of Earth's
//! clear and cloudy sky against the satellites and the cache's.

use super::*;
use crate::classes::BASIN_OCEANS;
use crate::constants::{EARTH_MEAN_RADIUS, SOLAR_EFFECTIVE_TEMPERATURE, STANDARD_GRAVITY};
use crate::habitable::OCEAN_MASS;
use crate::radiation::clouds::cloud_cover;
use crate::radiation::column::{
    Levels, Profile, STEAM_MAX_BAR, levels, skin_profile, skin_temperature,
};
use crate::radiation::gases::{H2O_MOLAR_MASS, PartialPressures};
use crate::radiation::ozone::{EARTH_OZONE_COLUMN, ozone_column};
use crate::radiation::rayleigh::rayleigh_depth_550;
use crate::radiation::shortwave::{Air, Budget, HEMISPHERE_BEAMS, Paths};
use crate::radiation::starlight::{BANDS, SOLAR_METALLICITY, SPECTRA, measured_sun, star_bands};
use crate::radiation::test_points::{
    EARTH_AIR, EARTH_GROUND_ALBEDO, EARTH_INCOMING_W_M2, EARTH_SURFACE_K, TITAN_EFFECTIVE_K,
    TITAN_GRAVITY, TITAN_SURFACE_AIR, TITAN_SURFACE_K, VENUS_GRAVITY, VENUS_PRESSURE_BAR,
    VENUS_SURFACE_K, earth_ice,
};
use crate::surface::{Ice, RELATIVE_HUMIDITY, Sea, cover, ground_albedo};
use crate::units::{Bar, Degree, Dex, DobsonUnit, Radian};
use crate::water::vapour_saturation_bar;
use std::sync::LazyLock;

/// Calibration: how far Earth's clear-sky albedo under the table's Sun may
/// lie from its value under the measured Sun (TSIS-1 HSRS, Coddington et
/// al. 2021, doi:10.1029/2020GL091709, version 2 since issue #877,
/// `data/tsis-sun.tsv`), 0.003: the PHOENIX Sun's 0.0023, measured by
/// study 35, rounded up; decided by the user on 2026-11-25. Since the
/// table's ultraviolet was corrected (#877) the gap is 0.0002. Searched and not found: a model library's error
/// against the measured Sun on a planet's albedo (study 35, Wiki
/// `35-stellar-spectra-audit`).
const TSIS_CLEAR_SKY_TOLERANCE: f64 = 0.003;

/// Definition: the coolest and hottest stars of Kopparapu et al. 2013's
/// comparison, K (§4.1: 2600 to 7200 K), between which the albedo falls
/// from F to M hosts.
const KOPPARAPU_K: (f64, f64) = (2600.0, 7200.0);

/// Calibration: how far Earth's clear-sky albedo under a row of the table
/// of spectra may lie from its value under that row rebuilt from its two
/// neighbours, 0.001: a tenth of what the black body moved Earth's
/// cloudy albedo by (0.0104, study 35). Study 35 measured 0.0036 at most
/// over gaps of 600 K (at 2600 K), 0.0001 at 3300 K; the table's steps
/// are 100 to 1000 K.
const INTERPOLATED_ALBEDO: f64 = 0.001;

/// Definition: how much more a row rebuilt over two steps of the table
/// errs than the table between two rows, 4: a linear interpolation errs
/// as the square of its step, and the rebuilt row spans two.
const TWO_STEPS: f64 = 4.0;

/// Definition: the hottest PHOENIX row of the table, K
/// (`crates/science/data/SPECTRA.md`); ATLAS9 rows lie above it.
const PHOENIX_TOP_K: f64 = 12_000.0;

/// Source: the columns of Kim & Ramanathan 2008's sensitivity to the
/// precipitable water, 3.0 +- 0.3 cm (doi:10.1029/2007JD008434, Table 2).
const SENSITIVITY_WATER_CM: [f64; 2] = [2.7, 3.3];

/// Source: what 0.6 cm more water takes from the light reflected at the
/// top, W/m²: Kim & Ramanathan 2008, Table 2, 0.2 for +-0.3 cm.
const MORE_WATER_REFLECTED_W_M2: f64 = 0.4;

/// Calibration: the tolerance of [`MORE_WATER_REFLECTED_W_M2`], W/m², approved
/// by the user on 2026-11-23: the table's rounding to a tenth on each
/// side.
const MORE_WATER_REFLECTED_TOLERANCE_W_M2: f64 = 0.2;

/// Source: Earth's Bond albedo, 0.293 (CERES, Stephens et al. 2015,
/// doi:10.1002/2014RG000449; Kato et al. 2018 give 0.2915).
const EARTH_BOND_ALBEDO: f64 = 0.293;

/// Calibration: how far Earth's Bond albedo may stray from
/// [`EARTH_BOND_ALBEDO`], half the gap between Stephens et al.'s 0.293 and
/// Kato et al.'s 0.2915: the cloud albedo is fitted on it to three digits.
const EARTH_BOND_TOLERANCE: f64 = 0.0015;

/// Source: Earth's mean obliquity at J2000, 23.439 281 degrees (IAU 2006,
/// Capitaine, Wallace & Chapront 2003, doi:10.1051/0004-6361:20031539),
/// as the cover's tests take it.
const EARTH_OBLIQUITY_DEGREES: f64 = 23.439_281;

/// Calibration: the window of the clear-sky light Earth's ozone takes,
/// W/m² of 340.25, 10 to 14, decided by the user with study 34's outline
/// (2026-11-25). The upper end is Kiehl & Trenberth 1997's (Table 4,
/// *Bull. Am. Meteorol. Soc.* 78, 197, doi:10.1175/1520-0477(1997)078<0197:EAGMEB>2.0.CO;2):
/// 14 W/m² of 342 for ozone under clear skies, 13.9 at 340.25. The lower
/// end is study 34's probe, 10.84 W/m² under the measured Sun with
/// Serdyuchenko et al.'s cross-sections, rounded down: not a source.
/// Searched and not found: a global-mean line-by-line value of ozone's
/// shortwave absorption with current cross-sections and a measured Sun
/// (Kim & Ramanathan 2008 give none apart; Hogan & Matricardi 2020 give
/// the well-mixed gases only). See `docs/science/ozone.md`, "In the app".
const OZONE_CLEAR_SKY_W_M2: (f64, f64) = (10.0, 14.0);

/// Definition: the M dwarf of Kopparapu et al. 2013's comparison, K (their
/// coolest star, 2600 K, is redder still; 3300 K is the legacy test's).
const M_DWARF_K: f64 = 3300.0;

/// Definition: the surface of the thick CO₂ test air, K (the legacy's).
const THICK_CO2_SURFACE_K: f64 = 320.0;

/// Definition: the CO₂ of the thick-air test, bar: a trace, 8 bar and
/// Venus's order (the legacy's).
const THICK_CO2_BAR: [f64; 3] = [1e-3, 8.0, 90.0];

/// Definition: the surface of the legacy's cold thick air of the M-star
/// test, K (1 bar of N₂ and 1 of CO₂ at the freezing point).
const COLD_SURFACE_K: f64 = 273.0;

/// Calibration: how much brighter Titan's air is than Earth's over the
/// same ground, the legacy test's 0.05 (a margin of the comparison, not a
/// measure).
const TITAN_BRIGHTER_BY: f64 = 0.05;

/// Definition: a pressure just below zero, bar, as a caller's rounding
/// leaves.
const NEGATIVE_TRACE_BAR: f64 = -1e-12;

/// Definition: the tolerance of the exact checks.
const EXACT: f64 = 1e-12;

/// Definition: the grounds of the bound checks and the no-air check.
const GROUNDS: [f64; 4] = [0.0, 0.122, 0.6, 1.0];

/// Definition: more airs than a [`ShortwaveCache`] remembers.
const MANY_AIRS: usize = 40;

/// Definition: the finer column of the convergence test: levels per decade
/// and top share of the surface pressure (the legacy's).
const FINE_LEVELS_PER_DECADE: f64 = 16.0;

/// Definition: the top of the finer column, as a share of the surface
/// pressure (the legacy's).
const FINE_TOP_SHARE: f64 = 1e-3;

/// Calibration: the shortwave grid's tolerance on Earth's Bond albedo, the
/// legacy's (see `SHORTWAVE_LEVELS_PER_DECADE`).
const CONVERGED_ALBEDO: f64 = 1e-3;

/// Calibration: the shortwave grid's tolerance on Earth's absorption,
/// W/m², the legacy's.
const CONVERGED_W_M2: f64 = 1.0;

/// Definition: kilograms of water per m² in a centimetre of precipitable
/// water (1 kg/m² is 1 mm).
const KG_M2_PER_CM: f64 = 10.0;

/// Definition: how close the bisection must bring the column's water to
/// its target, cm (a thirtieth of Kim & Ramanathan's +-0.3).
const WATER_TOLERANCE_CM: f64 = 0.01;

/// Definition: steps of the bisections, which halve the interval each time.
const BISECTIONS: usize = 60;

fn share(x: f64) -> Fraction {
    Fraction::new(x).expect("a test share")
}

fn under(ground: f64, clouds: f64, deck: f64) -> Underneath {
    Underneath {
        ground: share(ground),
        clouds: share(clouds),
        deck: share(deck),
    }
}

/// Earth's air at [`EARTH_SURFACE_K`] at a surface relative humidity
/// `humidity` of the IAPWS saturation.
fn earth_air_at(humidity: f64) -> PartialPressures {
    PartialPressures {
        h2o: humidity * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    }
}

/// Earth's air at [`RELATIVE_HUMIDITY`], the path the climate takes.
fn earth_air() -> PartialPressures {
    earth_air_at(RELATIVE_HUMIDITY)
}

/// Earth's cloud cover from the law the climate calls.
fn earth_clouds() -> Fraction {
    cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(earth_air().h2o))
}

/// The budget of `gases` over a surface at `surface_k` on an Earth-gravity
/// body under the Sun, with a fresh cache.
fn earth_budget(gases: &PartialPressures, surface_k: f64, below: Underneath) -> ShortwaveBudget {
    shortwave_budget(
        gases,
        ozone_of(gases, SOLAR_EFFECTIVE_TEMPERATURE),
        Kelvin(surface_k),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        below,
        &mut ShortwaveCache::default(),
    )
}

/// The ozone column of `gases` under a star at `star`, the law the climate
/// calls ([`ozone_column`]): Earth's 300 DU for an air with O₂ under the
/// Sun.
fn ozone_of(gases: &PartialPressures, star: Kelvin) -> DobsonUnit {
    ozone_column(Bar(gases.o2), star)
}

/// Earth's clear sky over its ground.
fn clear() -> Underneath {
    under(EARTH_GROUND_ALBEDO, 0.0, 0.0)
}

/// Precipitable water of a column, cm: the water's mass per area, each
/// span's `ln p` times the logarithmic mean of its levels' water mass per
/// `ln p` (the mean the shortwave's pieces take).
fn precipitable_cm(column: &Levels) -> f64 {
    let mass = |i: usize| {
        let level = &column.levels[i];
        level.mass_per_ln_p(level.gases.h2o, H2O_MOLAR_MASS)
    };
    let kg_m2: f64 = column
        .spans
        .iter()
        .enumerate()
        .map(|(i, span)| {
            let (a, b) = (mass(i), mass(i + 1));
            let mean = if a <= 0.0 || b <= 0.0 || (a - b).abs() <= EXACT * a {
                0.5 * (a + b)
            } else {
                (b - a) / (b / a).ln()
            };
            span * mean
        })
        .sum();
    kg_m2 / KG_M2_PER_CM
}

/// Earth's shortwave column at [`EARTH_SURFACE_K`] holding `water_cm` of
/// precipitable water at one relative humidity throughout: the saturated
/// column (3.165 cm) with every level's vapour times one factor, found by bisection
/// (the diagnostic study's column, which tests the optics at equal water;
/// the humidity profile was settled by Wiki study 33, issue #654, and a
/// test on the RFMIP field is to replace this column, issue #715).
/// Returns the surface air and the column.
fn earth_column_holding(water_cm: f64) -> (PartialPressures, Levels) {
    let saturated = earth_air_at(1.0);
    let scaled = |factor: f64| {
        let mut column = levels(
            &saturated,
            EARTH_SURFACE_K,
            STANDARD_GRAVITY.0,
            ozone_of(&saturated, SOLAR_EFFECTIVE_TEMPERATURE),
            Profile::SHORTWAVE,
        )
        .expect("Earth has air");
        for level in &mut column.levels {
            level.gases.h2o *= factor;
        }
        column
    };
    // Above 3.165 cm (Kim & Ramanathan's 3.3) the factor passes 1: a
    // column a few per cent over saturation, as the study took it.
    let (mut low, mut high) = (0.0, 2.0);
    assert!(precipitable_cm(&scaled(high)) > water_cm);
    for _ in 0..BISECTIONS {
        let mid = 0.5 * (low + high);
        if precipitable_cm(&scaled(mid)) < water_cm {
            low = mid;
        } else {
            high = mid;
        }
    }
    let factor = 0.5 * (low + high);
    let column = scaled(factor);
    let held = precipitable_cm(&column);
    assert!(
        (held - water_cm).abs() < WATER_TOLERANCE_CM,
        "{held} cm for {water_cm}"
    );
    let air = PartialPressures {
        h2o: saturated.h2o * factor,
        ..saturated
    };
    (air, column)
}

/// The clear sky of Earth over its ground under the table's Sun, through
/// the column of [`earth_column_holding`] `water_cm`.
fn earth_clear_sky_holding(water_cm: f64) -> Budget {
    let (air, column) = earth_column_holding(water_cm);
    clear_sky_through(
        &air,
        Some(&column),
        &star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands,
    )
}

/// The clear sky over Earth's ground of `air` in `column` (with its
/// ozone) under `light` (a Sun's).
fn clear_sky_through(
    air: &PartialPressures,
    column: Option<&Levels>,
    light: &[(f64, f64)],
) -> Budget {
    let through = Air {
        haze: 0.0,
        rayleigh_550: rayleigh_depth_550(air, STANDARD_GRAVITY.0),
        column,
    };
    Paths::through(&through, light).budget(EARTH_GROUND_ALBEDO, 0.0)
}

#[test]
fn dry_air_absorbs_nothing_and_reflects_more() {
    // The total the air absorbs has no test of its own until the column
    // holds O₂'s bands too (#653, #715): the line-by-line reference holds
    // them. Its responses to CO₂ and water are tested on RFMIP's field
    // (`rfmip_tests.rs`), ozone's share below. Without vapour, CO₂ or O₂
    // (hence ozone) the air absorbs nothing, and reflects more.
    let wet = earth_budget(&earth_air(), EARTH_SURFACE_K, clear());
    let dry = PartialPressures {
        h2o: 0.0,
        co2: 0.0,
        o2: 0.0,
        ..earth_air()
    };
    let none = earth_budget(&dry, EARTH_SURFACE_K, clear());
    assert!(none.absorbed_by_air.get() < 1e-6, "{none:?}");
    assert!(
        none.bond_albedo.get() > wet.bond_albedo.get(),
        "{none:?} {wet:?}"
    );
}

#[test]
fn more_water_reflects_less_as_kim_and_ramanathan_say() {
    // Only the light reflected at the top: what the air absorbs as its
    // water grows is tested against LBLRTM on RFMIP's field
    // (`rfmip_tests::moister_air_absorbs_as_line_by_line`).
    let [less, more] = SENSITIVITY_WATER_CM.map(earth_clear_sky_holding);
    let reflected = (less.albedo - more.albedo) * EARTH_INCOMING_W_M2;
    println!(
        "from {} to {} cm: reflected −{reflected:.3} W/m²",
        SENSITIVITY_WATER_CM[0], SENSITIVITY_WATER_CM[1]
    );
    assert!(
        (reflected - MORE_WATER_REFLECTED_W_M2).abs() <= MORE_WATER_REFLECTED_TOLERANCE_W_M2,
        "{reflected} W/m²"
    );
}

/// Earth's ground as the climate covers it at 288 K: one ocean of water
/// on a body of Earth's mean radius, no frost, under the ice its annual
/// energy balance gives at Earth's obliquity ([`earth_ice`], from
/// `Annual::extent`; [`cover`], [`ground_albedo`]; its ice weighted by
/// sunlight).
pub(crate) fn earth_cover_ground() -> Fraction {
    let air = earth_air();
    let t = Kelvin(EARTH_SURFACE_K);
    let covered = cover(
        t,
        Sea::of(OCEAN_MASS, BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &crate::radiation::gases::Weights::default(),
        Ice::Extent(earth_ice(t, Radian::from(Degree(EARTH_OBLIQUITY_DEGREES)))),
    );
    ground_albedo(
        &covered,
        Bar(air.total()),
        crate::surface::ICE_ALBEDO,
        crate::radiation::veils::methane_haze(&air),
    )
}

/// Earth's all-sky Bond albedo over the ground the climate gives it stays
/// at CERES's 0.293. `CLOUD_ALBEDO` was fitted on 0.293 over that ground
/// (issue #705), so this checks that calibration and is a net if the
/// physics moves, not an independent check; the measured Sun's clear
/// sky, ozone's absorption, the water's reflection and RFMIP's
/// line-by-line responses are the independent ones.
#[test]
fn earth_keeps_its_bond_albedo() {
    let clouds = earth_clouds();
    let ground = earth_cover_ground();
    let a = earth_budget(
        &earth_air(),
        EARTH_SURFACE_K,
        Underneath {
            ground,
            clouds,
            deck: share(0.0),
        },
    )
    .bond_albedo
    .get();
    println!(
        "Earth's Bond albedo at 288 K: {a:.5} under {:.4} of cloud over a ground of {:.4}",
        clouds.get(),
        ground.get()
    );
    assert!((a - EARTH_BOND_ALBEDO).abs() <= EARTH_BOND_TOLERANCE, "{a}");
}

/// Earth's ozone takes 10 to 14 W/m² of the measured Sun's light under
/// clear skies ([`OZONE_CLEAR_SKY_W_M2`]): its clear sky with its 300 DU
/// against the same sky without. The light absorbed, as the heating takes
/// it: lit by the sunlit hemisphere's beams ([`Paths::budget`], the
/// weighted totals of [`Paths::fluxes`] at their cosines).
#[test]
fn earths_ozone_takes_its_share_of_the_measured_sun() {
    let air = earth_air();
    let sun = measured_sun();
    let absorbed = |ozone: DobsonUnit| {
        let column = levels(
            &air,
            EARTH_SURFACE_K,
            STANDARD_GRAVITY.0,
            ozone,
            Profile::SHORTWAVE,
        );
        let through = Air {
            haze: 0.0,
            rayleigh_550: rayleigh_depth_550(&air, STANDARD_GRAVITY.0),
            column: column.as_ref(),
        };
        Paths::through(&through, &sun)
            .budget(EARTH_GROUND_ALBEDO, 0.0)
            .air
            * EARTH_INCOMING_W_M2
    };
    let ozone = ozone_of(&air, SOLAR_EFFECTIVE_TEMPERATURE);
    assert_eq!(ozone, EARTH_OZONE_COLUMN);
    let share = absorbed(ozone) - absorbed(DobsonUnit(0.0));
    println!("Earth's ozone takes {share:.2} W/m² of the measured Sun under clear skies");
    assert!(
        (OZONE_CLEAR_SKY_W_M2.0..=OZONE_CLEAR_SKY_W_M2.1).contains(&share),
        "{share} W/m²"
    );
}

/// An M dwarf's light is redder: more of it falls in the near infrared,
/// where CO₂ and water absorb, and less is scattered, so that the same air
/// lowers the albedo of a planet round an M dwarf more than round a G
/// star (Kopparapu et al. 2013, §4.1).
#[test]
fn an_m_stars_albedo_drops_more_than_a_g_stars() {
    let thick = PartialPressures {
        n2: 1.0,
        co2: 1.0,
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(COLD_SURFACE_K),
        ..PartialPressures::default()
    };
    for (air, t) in [(earth_air(), EARTH_SURFACE_K), (thick, COLD_SURFACE_K)] {
        let clouds = cloud_cover(Kelvin(t), Bar(air.h2o)).get();
        let drop = |star_k: f64| {
            let light = star_bands(star_k, SOLAR_METALLICITY);
            let column = levels(
                &air,
                t,
                STANDARD_GRAVITY.0,
                ozone_of(&air, Kelvin(star_k)),
                Profile::SHORTWAVE,
            );
            let budget = |column: Option<&Levels>| -> Budget {
                let through = Air {
                    haze: 0.0,
                    rayleigh_550: rayleigh_depth_550(&air, STANDARD_GRAVITY.0),
                    column,
                };
                Paths::through(&through, &light.bands)
                    .budget(EARTH_GROUND_ALBEDO, clouds * CLOUD_ALBEDO)
            };
            let scattered = budget(None);
            let absorbed = budget(column.as_ref());
            (scattered.albedo - absorbed.albedo, absorbed)
        };
        let (g, g_budget) = drop(SOLAR_EFFECTIVE_TEMPERATURE.0);
        let (m, m_budget) = drop(M_DWARF_K);
        println!("{air:?}: drop G {g:.4} ({g_budget:?}), M {m:.4} ({m_budget:?})");
        assert!(m > g && g > 0.0, "{m} vs {g}");
        assert!(m_budget.air > g_budget.air);
    }
}

/// Rayleigh scattering grows with the column, and saturates.
#[test]
fn thick_co2_scatters_more_light() {
    let [thin, eight, ninety] = THICK_CO2_BAR.map(|co2| {
        let air = PartialPressures {
            n2: 1.0,
            co2,
            ..PartialPressures::default()
        };
        earth_budget(
            &air,
            THICK_CO2_SURFACE_K,
            under(EARTH_GROUND_ALBEDO, 0.0, 0.0),
        )
        .bond_albedo
        .get()
    });
    println!("albedo under 1e-3, 8, 90 bar of CO2: {thin:.3} {eight:.3} {ninety:.3}");
    assert!(thin < eight && eight < ninety, "{thin} {eight} {ninety}");
    assert!(ninety < 1.0);
}

/// A low-gravity moon with a thick air and a methane haze (Titan) is
/// brighter over the same ground than Earth's clear sky: its column is
/// heavier and its haze reflects.
#[test]
fn titans_air_is_brighter_than_earths() {
    let mut cache = ShortwaveCache::default();
    let titan = shortwave_budget(
        &TITAN_SURFACE_AIR,
        ozone_of(&TITAN_SURFACE_AIR, SOLAR_EFFECTIVE_TEMPERATURE),
        Kelvin(TITAN_SURFACE_K),
        TITAN_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        clear(),
        &mut cache,
    )
    .bond_albedo
    .get();
    let earth = earth_budget(&earth_air(), EARTH_SURFACE_K, clear())
        .bond_albedo
        .get();
    println!("Titan {titan:.4}, Earth {earth:.4} over the same ground");
    assert!(titan > earth + TITAN_BRIGHTER_BY, "{titan} {earth}");
}

/// Review Focus 2: with no air, the ground's albedo comes back, and a
/// cloud layer over it adds as a non-absorbing layer does; an ozone
/// column given with no air lies on nothing and counts for nothing.
#[test]
fn no_air_returns_the_ground() {
    for p in [0.0, NEGATIVE_TRACE_BAR] {
        let none = PartialPressures {
            n2: p,
            co2: p,
            h2o: p,
            ch4: p,
            nh3: p,
            so2: p,
            o2: p,
            ar: p,
        };
        for g in GROUNDS {
            let bare = earth_budget(&none, EARTH_SURFACE_K, under(g, 0.0, 0.0));
            assert!(
                (bare.bond_albedo.get() - g).abs() < EXACT,
                "{p} {g}: {bare:?}"
            );
            assert!(bare.absorbed_by_air.get() < EXACT, "{p} {g}: {bare:?}");
            let with_ozone = shortwave_budget(
                &none,
                EARTH_OZONE_COLUMN,
                Kelvin(EARTH_SURFACE_K),
                STANDARD_GRAVITY,
                SOLAR_EFFECTIVE_TEMPERATURE,
                Dex(SOLAR_METALLICITY),
                under(g, 0.0, 0.0),
                &mut ShortwaveCache::default(),
            );
            assert_eq!(with_ozone, bare, "{p} {g}");
            let cloudy = earth_budget(&none, EARTH_SURFACE_K, under(g, 0.5, 0.0));
            let c = 0.5 * CLOUD_ALBEDO;
            let adding = c + (1.0 - c) * (1.0 - c) * g / (1.0 - c * g);
            assert!(
                (cloudy.bond_albedo.get() - adding).abs() < EXACT,
                "{p} {g}: {cloudy:?} vs {adding}"
            );
            assert!(cloudy.absorbed_by_air.get() < EXACT, "{p} {g}: {cloudy:?}");
        }
    }
}

/// Review Focus 4: a whole deck reflects its albedo and nothing reaches
/// the air or the ground below it.
#[test]
fn a_full_deck_hides_everything() {
    for g in GROUNDS {
        for clouds in [0.0, 1.0] {
            let b = earth_budget(&earth_air(), EARTH_SURFACE_K, under(g, clouds, 1.0));
            assert_eq!(b.bond_albedo.get(), DECK_ALBEDO, "{g} {clouds}");
            assert_eq!(b.absorbed_by_air.get(), 0.0, "{g} {clouds}");
        }
    }
}

/// Review Focus 5: whatever the ground, the clouds, the deck and the air,
/// the light is shared between space, the air and the ground.
#[test]
fn the_budget_stays_in_bounds() {
    let venus = PartialPressures {
        co2: VENUS_PRESSURE_BAR,
        h2o: STEAM_MAX_BAR,
        ..PartialPressures::default()
    };
    let mut cache = ShortwaveCache::default();
    let airs = [
        (earth_air(), EARTH_SURFACE_K, STANDARD_GRAVITY),
        (venus, VENUS_SURFACE_K, VENUS_GRAVITY),
    ];
    for (air, t, gravity) in airs {
        for g in [0.0, 1.0] {
            for clouds in [0.0, 1.0] {
                for deck in [0.0, 0.5, 1.0] {
                    let b = shortwave_budget(
                        &air,
                        ozone_of(&air, SOLAR_EFFECTIVE_TEMPERATURE),
                        Kelvin(t),
                        gravity,
                        SOLAR_EFFECTIVE_TEMPERATURE,
                        Dex(SOLAR_METALLICITY),
                        under(g, clouds, deck),
                        &mut cache,
                    );
                    let (a, absorbed) = (b.bond_albedo.get(), b.absorbed_by_air.get());
                    assert!(a >= 0.0, "{t} {g} {clouds} {deck}: {b:?}");
                    assert!(
                        (0.0..=1.0 - a).contains(&absorbed),
                        "{t} {g} {clouds} {deck}: {b:?}"
                    );
                }
            }
        }
    }
}

/// Review Focus 3: a cached budget is bit for bit the fresh one, and an
/// air the cache has forgotten is solved again to the same bits.
#[test]
fn a_cached_budget_is_the_fresh_one() {
    let below = Underneath {
        clouds: earth_clouds(),
        ..clear()
    };
    let budget = |air: &PartialPressures, t: f64, cache: &mut ShortwaveCache| {
        shortwave_budget(
            air,
            ozone_of(air, SOLAR_EFFECTIVE_TEMPERATURE),
            Kelvin(t),
            STANDARD_GRAVITY,
            SOLAR_EFFECTIVE_TEMPERATURE,
            Dex(SOLAR_METALLICITY),
            below,
            cache,
        )
    };
    let bits = |b: ShortwaveBudget| {
        (
            b.bond_albedo.get().to_bits(),
            b.absorbed_by_air.get().to_bits(),
        )
    };
    let air = earth_air();
    let mut cache = ShortwaveCache::default();
    let first = bits(budget(&air, EARTH_SURFACE_K, &mut cache));
    assert_eq!(bits(budget(&air, EARTH_SURFACE_K, &mut cache)), first);
    assert_eq!(
        bits(budget(
            &air,
            EARTH_SURFACE_K,
            &mut ShortwaveCache::default()
        )),
        first
    );
    for i in 0..MANY_AIRS {
        let t = EARTH_SURFACE_K + 1.0 + i as f64;
        budget(&air, t, &mut cache);
    }
    assert!(format!("{cache:?}").contains("remembered: 32"), "{cache:?}");
    assert_eq!(bits(budget(&air, EARTH_SURFACE_K, &mut cache)), first);
}

/// The column's coarse grid gives the near-infrared absorption of a fine
/// one (the legacy test that holds `SHORTWAVE_LEVELS_PER_DECADE`).
#[test]
fn the_shortwave_column_is_converged() {
    let air = earth_air();
    let clouds = earth_clouds().get();
    let light = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY);
    let budget = |profile: Profile| {
        let column = levels(
            &air,
            EARTH_SURFACE_K,
            STANDARD_GRAVITY.0,
            ozone_of(&air, SOLAR_EFFECTIVE_TEMPERATURE),
            profile,
        );
        let through = Air {
            haze: 0.0,
            rayleigh_550: rayleigh_depth_550(&air, STANDARD_GRAVITY.0),
            column: column.as_ref(),
        };
        Paths::through(&through, &light.bands).budget(EARTH_GROUND_ALBEDO, clouds * CLOUD_ALBEDO)
    };
    let coarse = budget(Profile::SHORTWAVE);
    let fine = budget(
        Profile::SHORTWAVE
            .on(FINE_LEVELS_PER_DECADE)
            .up_to(FINE_TOP_SHARE),
    );
    println!("coarse {coarse:?}, fine {fine:?}");
    assert!((coarse.albedo - fine.albedo).abs() < CONVERGED_ALBEDO);
    assert!((coarse.air - fine.air).abs() * EARTH_INCOMING_W_M2 < CONVERGED_W_M2);
}

/// Review Focus 1: a star of 0 K or of no temperature lights the body as
/// the Sun does.
#[test]
fn an_unknown_star_is_the_sun() {
    let below = Underneath {
        clouds: earth_clouds(),
        ..clear()
    };
    let budget = |star: f64| {
        shortwave_budget(
            &earth_air(),
            ozone_of(&earth_air(), Kelvin(star)),
            Kelvin(EARTH_SURFACE_K),
            STANDARD_GRAVITY,
            Kelvin(star),
            Dex(SOLAR_METALLICITY),
            below,
            &mut ShortwaveCache::default(),
        )
    };
    let sun = budget(SOLAR_EFFECTIVE_TEMPERATURE.0);
    for star in [0.0, f64::NAN] {
        assert_eq!(budget(star), sun, "{star}");
    }
}

/// A gravity that is not finite or not positive is no air: the budget is
/// that of a body without air over the same ground, clouds and deck, never
/// the NaN that turned into an albedo of 0 and an absorption of 1.
#[test]
fn a_weightless_air_is_no_air() {
    let below = under(0.3, 0.4, 0.2);
    let airless = earth_budget(&PartialPressures::default(), EARTH_SURFACE_K, below);
    for g in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let b = shortwave_budget(
            &earth_air(),
            ozone_of(&earth_air(), SOLAR_EFFECTIVE_TEMPERATURE),
            Kelvin(EARTH_SURFACE_K),
            MetrePerSecondSquared(g),
            SOLAR_EFFECTIVE_TEMPERATURE,
            Dex(SOLAR_METALLICITY),
            below,
            &mut ShortwaveCache::default(),
        );
        assert!(
            (b.bond_albedo.get() - airless.bond_albedo.get()).abs() < 1e-12
                && (b.absorbed_by_air.get() - airless.absorbed_by_air.get()).abs() < 1e-12,
            "gravity {g}: {b:?} against {airless:?}"
        );
    }
}

/// An ozone column that is not finite (infinite, NaN) or negative counts
/// as none: the budget is that of the same air without ozone, never the
/// NaN an infinite depth would give.
#[test]
fn an_ozone_column_out_of_range_is_none() {
    let budget = |ozone: f64| {
        shortwave_budget(
            &earth_air(),
            DobsonUnit(ozone),
            Kelvin(EARTH_SURFACE_K),
            STANDARD_GRAVITY,
            SOLAR_EFFECTIVE_TEMPERATURE,
            Dex(SOLAR_METALLICITY),
            clear(),
            &mut ShortwaveCache::default(),
        )
    };
    let none = budget(0.0);
    for ozone in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, -1.0] {
        assert_eq!(budget(ozone), none, "{ozone}");
    }
}

/// A star whose temperature is infinite is the Sun, as a NaN or a
/// temperature that is not positive is.
#[test]
fn an_infinite_star_is_the_sun() {
    let sun = earth_budget(&earth_air(), EARTH_SURFACE_K, clear());
    let infinite = shortwave_budget(
        &earth_air(),
        ozone_of(&earth_air(), Kelvin(f64::INFINITY)),
        Kelvin(EARTH_SURFACE_K),
        STANDARD_GRAVITY,
        Kelvin(f64::INFINITY),
        Dex(SOLAR_METALLICITY),
        clear(),
        &mut ShortwaveCache::default(),
    );
    assert_eq!(sun, infinite);
    assert_eq!(
        star_bands(f64::INFINITY, SOLAR_METALLICITY),
        star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY)
    );
}

/// Earth's clear sky over its ground at 77 % humidity under `light`.
fn earth_clear_sky_under(light: &[(f64, f64)]) -> Budget {
    let air = earth_air();
    let column = levels(
        &air,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        ozone_of(&air, SOLAR_EFFECTIVE_TEMPERATURE),
        Profile::SHORTWAVE,
    );
    clear_sky_through(&air, column.as_ref(), light)
}

#[test]
fn the_tables_sun_lights_earth_as_the_measured_sun() {
    let light = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY);
    let a = earth_clear_sky_under(&light.bands).albedo;
    let measured = earth_clear_sky_under(&measured_sun()).albedo;
    println!("Earth's clear sky under the table's Sun: {a:.4} (TSIS-1 {measured:.4})");
    assert!((a - measured).abs() <= TSIS_CLEAR_SKY_TOLERANCE, "{a}");
}

#[test]
fn the_albedo_falls_from_f_to_m_hosts() {
    // Kopparapu et al. 2013, §4.1: at equal flux, the albedo of an
    // Earth-like planet is higher round an F star and lower round an M
    // star. Every row of the table between their coolest and hottest stars.
    let s = &*SPECTRA;
    let solar = s
        .metallicities
        .iter()
        .position(|m| *m == SOLAR_METALLICITY)
        .expect("a solar row");
    let albedos: Vec<(f64, f64)> = s
        .temperatures
        .iter()
        .filter(|t| (KOPPARAPU_K.0..=KOPPARAPU_K.1).contains(*t))
        .map(|t| {
            (
                *t,
                earth_clear_sky_under(&star_bands(*t, s.metallicities[solar]).bands).albedo,
            )
        })
        .collect();
    for pair in albedos.windows(2) {
        assert!(pair[0].1 < pair[1].1, "{pair:?}");
    }
}

#[test]
fn a_row_rebuilt_from_its_neighbours_lights_earth_alike() {
    // Every interior row, at every metallicity, interpolated linearly from
    // the rows on either side in temperature, and every interior
    // metallicity from the metallicities on either side: over two steps,
    // it errs [`TWO_STEPS`] times what the table errs between two rows.
    // The rebuilt rows cross PHOENIX's log g switches (3900 to 4000 K,
    // 6300 to 6400 K) and the seam between PHOENIX and ATLAS9 (12 000 to
    // 13 000 K).
    let s = &*SPECTRA;
    let t = &s.temperatures;
    let m = &s.metallicities;
    // The clear sky's albedo is linear in the light's shares: each band's
    // albedo is solved once, and a row's albedo is their mean weighted by
    // its shares (checked on the table's Sun below).
    let sun = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let per_band: Vec<f64> = (0..sun.len())
        .map(|i| {
            let one: Vec<(f64, f64)> = sun
                .iter()
                .enumerate()
                .map(|(j, b)| (b.0, if j == i { 1.0 } else { 0.0 }))
                .collect();
            earth_clear_sky_under(&one).albedo
        })
        .collect();
    let albedo = |shares: &[f64]| -> f64 {
        let total: f64 = shares.iter().sum();
        shares
            .iter()
            .zip(&per_band)
            .map(|(x, a)| x * a)
            .sum::<f64>()
            / total
    };
    let sun_shares: Vec<f64> = sun.iter().map(|b| b.1).collect();
    let whole = earth_clear_sky_under(&sun).albedo;
    assert!((albedo(&sun_shares) - whole).abs() < 1e-12, "{whole}");
    let mix = |a: &[f64; BANDS], b: &[f64; BANDS], f: f64| -> Vec<f64> {
        a.iter()
            .zip(b)
            .map(|(a, b)| (1.0 - f) * a + f * b)
            .collect()
    };
    let direct: Vec<Vec<f64>> = s
        .shares
        .iter()
        .map(|row| row.iter().map(|x| albedo(x)).collect())
        .collect();
    let mut worst = (0.0, 0.0, 0.0);
    let mut phoenix = (0.0, 0.0, 0.0);
    for (mi, rows) in s.shares.iter().enumerate() {
        for i in 1..t.len() - 1 {
            let f = (t[i] - t[i - 1]) / (t[i + 1] - t[i - 1]);
            let gap = (direct[mi][i] - albedo(&mix(&rows[i - 1], &rows[i + 1], f))).abs();
            if t[i + 1] <= PHOENIX_TOP_K && gap > phoenix.2 {
                phoenix = (m[mi], t[i], gap);
            }
            if gap > worst.2 {
                worst = (m[mi], t[i], gap);
            }
        }
    }
    let in_temperature = worst;
    let mut in_metallicity = 0.0_f64;
    for mi in 1..m.len() - 1 {
        let f = (m[mi] - m[mi - 1]) / (m[mi + 1] - m[mi - 1]);
        for i in 0..t.len() {
            let rebuilt = mix(&s.shares[mi - 1][i], &s.shares[mi + 1][i], f);
            let gap = (direct[mi][i] - albedo(&rebuilt)).abs();
            in_metallicity = in_metallicity.max(gap);
            if gap > worst.2 {
                worst = (m[mi], t[i], gap);
            }
        }
    }
    println!(
        "worst rebuilt row: {} dex, {} K, {:.5}; in temperature {in_temperature:?}, within \
         PHOENIX {phoenix:?}; in metallicity {in_metallicity:.5}",
        worst.0, worst.1, worst.2
    );
    assert!(worst.2 <= TWO_STEPS * INTERPOLATED_ALBEDO, "{worst:?}");
}

/// Definition: the stratosphere's temperatures, K, the upper-light tests
/// hold Earth's column to: Earth's own (the layer the ozone table's
/// reference temperature is taken at, 223 K) and 10 K warmer, one row of
/// the cross-section table above.
const SKIN_K: [f64; 2] = [223.0, 233.0];

/// Earth's air, ozone and sun over a stratosphere at `skin_k`, as
/// [`upper_shortwave`] takes them, under `below`.
fn earth_upper_light(skin_k: f64, below: Underneath) -> UpperLight {
    earth_upper_light_lit(skin_k, below, &HEMISPHERE_BEAMS)
}

/// [`earth_upper_light`] with the layers shaped by `beams`.
fn earth_upper_light_lit(skin_k: f64, below: Underneath, beams: &[(f64, f64)]) -> UpperLight {
    let air = earth_air();
    let upper = skin_profile(
        &air,
        Kelvin(EARTH_SURFACE_K),
        Kelvin(skin_k),
        STANDARD_GRAVITY,
        Profile::CLEAR,
    )
    .expect("Earth's column reaches the skin");
    upper_shortwave_lit(
        beams,
        &air,
        ozone_of(&air, SOLAR_EFFECTIVE_TEMPERATURE),
        Kelvin(EARTH_SURFACE_K),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        below,
        &upper,
    )
}

/// Earth's clear-sky upper light at each of [`SKIN_K`], solved once.
static EARTH_LIGHT: LazyLock<[UpperLight; 2]> =
    LazyLock::new(|| SKIN_K.map(|skin| earth_upper_light(skin, clear())));

/// Definition: the reference light of the heating's shape, 24 beams at
/// the midpoints of `[0, 1]` in `μ`, each weighted `2 μ / 24`: the sunlit
/// hemisphere's mean of Wiki study 46 § 10 and study 54 § 3, within 0.11 %
/// of 96 beams (study 56 § 1).
const REFERENCE_BEAMS: usize = 24;

/// Definition: how far the heating's shape may lie from the reference's
/// at each of [`SHAPE_LEVELS_BAR`], a share: the criterion the user set
/// for the rule (Wiki study 56 § 3, 2026-12-05).
const SHAPE_TOLERANCE: f64 = 0.02;

/// Definition: the levels the shape is held at, bar: 1, 10 and 100 hPa
/// (Wiki study 56 § 3).
const SHAPE_LEVELS_BAR: [f64; 3] = [1e-3, 1e-2, 1e-1];

/// The heating per unit of pressure of the layer holding `p` bar.
fn heating_at(light: &UpperLight, p: f64) -> f64 {
    let i = light
        .pressure_bar
        .windows(2)
        .position(|w| w[0] >= p && w[1] < p)
        .expect("the column reaches the level");
    light.absorbed[i] / (light.pressure_bar[i] - light.pressure_bar[i + 1])
}

/// The four beams shape Earth's heating as the sunlit hemisphere's 24 do,
/// under a clear sky and under Earth's cloud cover (issue #954).
#[test]
fn the_hemispheres_beams_shape_the_heating() {
    let n = REFERENCE_BEAMS as f64;
    let reference: Vec<(f64, f64)> = (0..REFERENCE_BEAMS)
        .map(|k| {
            let mu = (k as f64 + 0.5) / n;
            (mu, 2.0 * mu / n)
        })
        .collect();
    let air = earth_air();
    let cloudy = under(
        EARTH_GROUND_ALBEDO,
        cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(air.h2o)).get(),
        0.0,
    );
    for below in [clear(), cloudy] {
        let rule = earth_upper_light(SKIN_K[0], below);
        let fine = earth_upper_light_lit(SKIN_K[0], below, &reference);
        for p in SHAPE_LEVELS_BAR {
            let share = heating_at(&rule, p) / heating_at(&fine, p) - 1.0;
            assert!(share.abs() <= SHAPE_TOLERANCE, "{p} bar: {share:+.4}");
        }
    }
}

#[test]
fn the_upper_light_closes_on_its_budget() {
    let light = &EARTH_LIGHT[0];
    assert_eq!(light.absorbed.len() + 1, light.pressure_bar.len());
    assert!(light.absorbed.iter().all(|a| *a >= -1e-12), "{light:?}");
    let sum: f64 = light.absorbed.iter().sum();
    let air = light.budget.absorbed_by_air.get();
    assert!((sum - air).abs() < 1e-9, "{sum} against {air}");
    assert!(air > 0.0 && light.budget.bond_albedo.get() > 0.0);
}

/// Source: Titan's Bond albedo, 0.265 ± 0.03 (Li et al. 2011, *Geophys.
/// Res. Lett.* 38, L23201, doi:10.1029/2011GL050053, read in the NASA
/// NTRS preprint 20110023012: "average value of Bond albedo is 0.265
/// with an average uncertainty of Bond albedo of 0.03").
const TITAN_BOND_ALBEDO: (f64, f64) = (0.265, 0.03);

/// Source: the share of the sunlight Titan absorbs, in all, below 150 km,
/// below 80 km and at the surface: 0.80, 0.60, 0.40 and 0.11 (Tomasko et
/// al. 2008c, *Planet. Space Sci.* 56, 648, abstract via HAL
/// hal-03785599, a diurnal mean at 10°S; McKay, Pollack & Courtin 1989, *Icarus* 80, 23,
/// p. 34, give 10.3 % at the surface globally without clouds, 9.9 % with).
const TITAN_ABSORBED: [f64; 4] = [0.80, 0.60, 0.40, 0.11];

/// Definition: the pressures, bar, of 150 and 80 km in Titan's profile
/// (`haze::HASI_KM_HPA`, `ln p` linear between 140 and 160 km).
const TITAN_150_80_KM_BAR: (f64, f64) = (2.500e-3, 0.01779);

/// Calibration: how far, as a share of the sunlight, the column's
/// absorption by height may lie from [`TITAN_ABSORBED`], 0.1, fitted on
/// the measured gaps: Tomasko et al.'s is a diurnal mean at the Huygens
/// site, the column's a global one over the climate's grid; the haze laid
/// by height gave 0.76, 0.52, 0.35 and 0.12, its largest gap 0.08 below
/// 150 km (Wiki study 87 § 4). The surface's share has no tighter
/// sourced bound: McKay et al.'s 10.3 % (9.9 % with clouds) is a model's,
/// with no uncertainty, so it shares the 0.1. The first share, the air's
/// and the ground's, is one minus the upper column's albedo, which the
/// Bond albedo checks against Li et al. too (on the climate's column):
/// Tomasko et al.'s 0.80 is a local albedo of 0.20, the 0.1 covers both.
const TITAN_ABSORBED_TOLERANCE: f64 = 0.1;

/// Titan's haze laid by height (#750): its Bond albedo is Li et al.'s,
/// and the light it absorbs by height Tomasko et al.'s, its absorption
/// summed into the layers.
#[test]
fn titans_haze_takes_its_light_by_height() {
    let star = SOLAR_EFFECTIVE_TEMPERATURE;
    let ozone = ozone_of(&TITAN_SURFACE_AIR, star);
    let budget = shortwave_budget(
        &TITAN_SURFACE_AIR,
        ozone,
        Kelvin(TITAN_SURFACE_K),
        TITAN_GRAVITY,
        star,
        Dex(SOLAR_METALLICITY),
        clear(),
        &mut ShortwaveCache::default(),
    );
    let (albedo, spread) = TITAN_BOND_ALBEDO;
    let bond = budget.bond_albedo.get();
    assert!((bond - albedo).abs() < spread, "{bond}");
    let upper = skin_profile(
        &TITAN_SURFACE_AIR,
        Kelvin(TITAN_SURFACE_K),
        skin_temperature(Kelvin(TITAN_EFFECTIVE_K)),
        TITAN_GRAVITY,
        Profile::CLEAR,
    )
    .expect("Titan's column reaches the skin");
    let light = upper_shortwave(
        &TITAN_SURFACE_AIR,
        ozone,
        Kelvin(TITAN_SURFACE_K),
        TITAN_GRAVITY,
        star,
        Dex(SOLAR_METALLICITY),
        clear(),
        &upper,
    );
    let air = light.budget.absorbed_by_air.get();
    let ground = 1.0 - light.budget.bond_albedo.get() - air;
    // The light absorbed under `p_bar`: the ground's and the layers'
    // under it, a layer cut by it shared in `ln p`.
    let below = |p_bar: f64| -> f64 {
        let mut sum = ground;
        for (i, a) in light.absorbed.iter().enumerate() {
            let (base, top) = (light.pressure_bar[i], light.pressure_bar[i + 1]);
            if top >= p_bar {
                sum += a;
            } else if base > p_bar {
                sum += a * (base / p_bar).ln() / (base / top.max(f64::MIN_POSITIVE)).ln();
            }
        }
        sum
    };
    let (at_150, at_80) = TITAN_150_80_KM_BAR;
    let model = [air + ground, below(at_150), below(at_80), ground];
    for (model, source) in model.iter().zip(TITAN_ABSORBED) {
        assert!(
            (model - source).abs() < TITAN_ABSORBED_TOLERANCE,
            "{model:?} against {TITAN_ABSORBED:?}"
        );
    }
    let sum: f64 = light.absorbed.iter().sum();
    assert!((sum - air).abs() < 1e-9, "{sum} against {air}");
}

#[test]
fn a_warmer_stratosphere_takes_more_huggins_light() {
    let [cool, warm] = [&EARTH_LIGHT[0], &EARTH_LIGHT[1]].map(|l| l.budget.absorbed_by_air.get());
    // Serdyuchenko et al. 2014 (doi:10.5194/amt-7-625-2014): the Huggins
    // band's cross-section rises with temperature.
    assert!(warm > cool, "{warm} against {cool}");
}

#[test]
fn a_whole_deck_takes_no_light_in_the_air() {
    let light = earth_upper_light(SKIN_K[0], under(EARTH_GROUND_ALBEDO, 0.0, 1.0));
    assert!(light.absorbed.is_empty() && light.pressure_bar.is_empty());
    assert_eq!(light.budget.bond_albedo.get(), DECK_ALBEDO);
    assert_eq!(light.budget.absorbed_by_air.get(), 0.0);
}

#[test]
fn an_airless_body_has_no_upper_light() {
    let upper = skin_profile(
        &earth_air(),
        Kelvin(EARTH_SURFACE_K),
        Kelvin(SKIN_K[0]),
        STANDARD_GRAVITY,
        Profile::CLEAR,
    )
    .expect("Earth's column reaches the skin");
    let light = upper_shortwave(
        &PartialPressures::default(),
        DobsonUnit(0.0),
        Kelvin(EARTH_SURFACE_K),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        clear(),
        &upper,
    );
    assert!(light.absorbed.is_empty() && light.pressure_bar.is_empty());
    let plain = earth_budget(&PartialPressures::default(), EARTH_SURFACE_K, clear());
    assert_eq!(light.budget, plain);
    assert_eq!(light.budget.absorbed_by_air.get(), 0.0);
}
