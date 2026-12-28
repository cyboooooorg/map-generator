//! Tests of the longwave column, ported from `legacy-final`'s
//! `planet/column.rs` with their tolerances, with the helpers they read
//! on the moist plateau of `crate::balance` (legacy `planet/climate.rs`'s
//! `plateau_w_m2` and `plateau_skin_k`), and the cache and edge-case tests
//! of the port.

use super::*;
use crate::balance::{self, EARTH_MOIST_PLATEAU, PLATEAU_SURFACES, SIMPSON_NAKAJIMA_W_M2};
use crate::constants::{MARS_SURFACE_GRAVITY, STANDARD_GRAVITY, STEFAN_BOLTZMANN};
use crate::radiation::gases::heat_capacity::STANDARD_TEMPERATURE;
use crate::radiation::gases::{H2O_MOLAR_MASS, Weights};
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::test_points::{
    EARTH_AIR, EARTH_MEASURED_AIR, EARTH_PRESSURE_BAR, EARTH_SURFACE_K, NO_OZONE, PER_MILLION,
    PREINDUSTRIAL_PPM, TITAN_EFFECTIVE_K, TITAN_GRAVITY, TITAN_SURFACE_AIR, TITAN_SURFACE_K,
    VENUS_GRAVITY, earth_upper_air,
};
use crate::surface::surface_vapour;
use crate::units::Bar;

/// Definition: Earth's surface gravity of the test columns, the standard
/// acceleration of gravity (the legacy took 9.81 m/s²).
pub(super) const EARTH: MetrePerSecondSquared = STANDARD_GRAVITY;

/// Definition: Mars's surface gravity of the test columns, the sourced
/// `MARS_SURFACE_GRAVITY`, 3.73 m/s² (the legacy took 3.71).
const MARS: MetrePerSecondSquared = MARS_SURFACE_GRAVITY;

/// Definition: Venus's gravity of the test columns, the shared sourced
/// value.
const VENUS: MetrePerSecondSquared = VENUS_GRAVITY;

/// Definition: Titan's gravity of the test columns, the shared sourced
/// value.
const TITAN: MetrePerSecondSquared = TITAN_GRAVITY;

/// Calibration: how far the column's moist plateau may stray from
/// [`SIMPSON_NAKAJIMA_W_M2`], W/m², 5 %, the legacy's band: it covers the
/// 280-283 of the three line-by-line models; the width itself is a choice
/// (audit, Wiki study 19).
const PLATEAU_TOLERANCE_W_M2: f64 = 14.0;

/// Calibration: how far the plateau may move with the CO₂ and the
/// nitrogen, a share, 3 %: the legacy's bound on the claim that the moist
/// plateau is water's alone. Goldblatt et al. 2013 (*Nature Geosci.* 6,
/// 661, accepted manuscript p. 6) give numbers for other gases: 1 % of
/// CO₂ lowers the limit by 2 W/m², 1 % of NH₃ by 6, 8 W/m² for both. They
/// do not set this bound: theirs is a 1 % share of a steam column, not
/// the test's partial pressures (400 ppm to 1 % of a bar of CO₂, one to
/// three Earth's N₂, under a 380 K saturated surface).
const PLATEAU_GASES_SHARE: f64 = 0.03;

/// Calibration: how flat the moist column must stay over
/// [`PLATEAU_SURFACES`] around the plateau, a share, 1 %: the legacy's
/// bound; Boukrouche et al. 2021 (§III.1) find it flat from 300 to 1050 K
/// under 10 bar of steam, without a number for the flatness.
const RUNAWAY_FLAT_SHARE: f64 = 0.01;

/// Calibration: how far the maximum of the moist column may stand above
/// the plateau, a share, 6 %: the code's own bound (a regression net;
/// the 350-400 K maximum the legacy attributed to Goldblatt et al. 2013
/// is not in the text the audit read, Wiki study 19).
const RUNAWAY_PEAK_SHARE: f64 = 0.06;

/// Definition: the surfaces, K, over which the runaway test looks for the
/// moist column's maximum: 340 to 500 K every 20 K.
const PEAK_SURFACES_K: [f64; 9] = [
    340.0, 360.0, 380.0, 400.0, 420.0, 440.0, 460.0, 480.0, 500.0,
];

/// Calibration: how far the plateau may move on a grid twice as fine,
/// W/m², the legacy's convergence bound on
/// [`PLATEAU_LEVELS_PER_DECADE`].
const GRID_TOLERANCE_W_M2: f64 = 0.5;

/// Definition: a moist surface, K, past the moist column's maximum, where
/// the plateau test varies the gases (the legacy's 380 K).
const MOIST_SURFACE_K: f64 = 380.0;

/// Definition: the CO₂, bar, and the nitrogen, bar, the plateau test
/// varies: 400 ppm to 1 %, one to three Earth's nitrogen.
const PLATEAU_CO2_BAR: [f64; 3] = [4e-4, 1e-3, 1e-2];

/// Definition: the nitrogen, bar, of [`PLATEAU_CO2_BAR`]'s test.
const PLATEAU_N2_BAR: [f64; 3] = [0.78, 1.56, 2.34];

/// Source: Mars's surface air, bar: 6.36 mbar at mean radius, 95.1 % of
/// CO₂, 2.59 % of N₂ and 0.16 % of O₂ (NASA Mars Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html, read for study
/// 25: CO₂ 6.05 mbar, N₂ 0.165 mbar, O₂ 0.010 mbar, derived), and 1.93 %
/// of argon-40 (Mahaffy et al. 2013, Science 341, 263, abstract, as
/// study 29 reads it: 0.123 mbar).
const MARS_SURFACE_AIR: PartialPressures = PartialPressures {
    n2: 6.36e-3 * 0.0259,
    co2: 6.36e-3 * 0.951,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 6.36e-3 * 0.0016,
    ar: 6.36e-3 * 0.0193,
};

/// Source: Mars's mean surface temperature, K, "Average temperature:
/// ~214 K" (NASA Mars Fact Sheet, read for study 25).
const MARS_SURFACE_K: f64 = 214.0;

/// Source: Mars's black-body temperature, K, 209.8 (NASA Mars Fact Sheet,
/// "Black-body temperature"), the effective temperature its skin is taken
/// from.
const MARS_EFFECTIVE_K: f64 = 209.8;

/// Definition: the relative tolerance of a column under the climate's sky
/// against the clear one when no water clouds form, the sums' rounding.
const CLOUDLESS_TOLERANCE: f64 = 1e-9;

/// Definition: the steam, bar, of the steam plateau test (the legacy's 10
/// bar, the column Boukrouche et al. 2021, §III.1, find flat up to about
/// 1050 K).
const THIN_STEAM_BAR: f64 = 10.0;

/// Definition: a surface, K, on the plateau of 10 bar of steam, under the
/// 1050 K where Boukrouche et al. 2021 (§III.1) see it end (the legacy's
/// 680 K).
const THIN_STEAM_SURFACE_K: f64 = 680.0;

/// Calibration: how far the steam column may stray from
/// [`SIMPSON_NAKAJIMA_W_M2`] on its plateau, a share, 10 %: the legacy's
/// bound; Boukrouche et al. 2021 (§III.1) find the radiation flat without
/// a number for the flatness, and the three line-by-line plateaus span
/// 280 to 283 W/m² (Wiki study 19).
const THIN_STEAM_SHARE: f64 = 0.1;

/// Definition: a Titan-like column of the test cases, near the Huygens
/// surface (93.65 K, 1467 hPa, Fulchignoni et al. 2005, Nature 438, 785,
/// doi:10.1038/nature04314): surface temperature (K), N₂ and CH₄ (bar),
/// and the 82 K equilibrium temperature its skin is taken from (McKay,
/// Pollack & Courtin 1991, Science 253, 1118).
const TITAN_COLUMN: [f64; 4] = [93.7, 1.45, 0.07, 82.0];

/// Definition: a Venus-like column of the test cases (the legacy's):
/// surface temperature (K), CO₂, N₂ and H₂O (bar), and the equilibrium
/// temperature (K) its skin is taken from.
const VENUS_COLUMN: [f64; 5] = [737.0, 92.0, 3.2, 3e-3, 230.0];

/// Definition: a Mars-like column of the test cases (the legacy's):
/// surface temperature (K), CO₂ (bar) and the equilibrium temperature (K)
/// its skin is taken from.
const MARS_COLUMN: [f64; 3] = [210.0, 6e-3, 200.0];

/// Definition: a steam runaway of the test cases (the legacy's): H₂O and
/// CO₂ (bar) over Earth's air, and its surface and skin temperatures (K).
const STEAM_COLUMN: [f64; 4] = [70.0, 6.0, 1500.0, 250.0];

/// Definition: Earth-like cases of the reference test (the legacy's):
/// surface and skin temperatures, K, of a moist Earth, of a cold one,
/// and of a 0.3 bar CO₂ air.
const EARTH_CASES_K: [(f64, f64); 3] = [(288.0, 200.0), (250.0, 180.0), (288.0, 190.0)];

/// Definition: the CO₂, bar, of the reference test's thick-CO₂ Earth.
const THICK_CO2_BAR: f64 = 0.3;

/// Definition: moist surfaces, K, of the reference test on the plateau's
/// skin: near the maximum and on the plateau.
const PLATEAU_CASES_K: [f64; 2] = [380.0, 600.0];

/// Calibration: relative tolerance of the single-precision sum against
/// the double-precision one, and its absolute floor, W/m²: the legacy's
/// bound, about the precision of `f32` sums over a column.
const FAST_TOLERANCE: (f64, f64) = (1e-5, 1e-6);

/// Definition: relative tolerance of nitrogen alone against a black body,
/// the sums' rounding.
const TRANSPARENT_TOLERANCE: f64 = 1e-9;

/// Definition: absolute tolerance, W/m², of an airless surface against
/// `σT⁴`.
const AIRLESS_TOLERANCE_W_M2: f64 = 1e-6;

/// Definition: an airless or frozen surface of the tests, K.
const BARE_SURFACE_K: f64 = 250.0;

/// Definition: the coldest surface the column clamps to, K (Review
/// Focus 1-2 of the plan).
const COLDEST_SURFACE_K: f64 = 1.0;

/// Definition: a surface far above water's critical point, K, for the
/// steam case of the edge tests.
const HOTTEST_SURFACE_K: f64 = 3000.0;

/// Definition: columns the cache test solves before asking again for the
/// first, more than the cache holds.
const DISTINCT_COLUMNS: usize = 1100;

/// Definition: the step, K, between the cache test's distinct surfaces.
const DISTINCT_STEP_K: f64 = 0.01;

/// Definition: a caller's rounding of a vapour pressure, bar.
const ROUNDING_BAR: f64 = -1e-12;

/// Source: Earth's clear-sky outgoing longwave radiation, the cloud-free
/// scenes of CERES EBAF Ed4.0, July 2005 to June 2015: 268.1 W/m² (CERES
/// EBAF Ed4.0 Data Quality Summary, NASA Langley, 2018, Table 6-1;
/// `docs/science/radiative-transfer.md`, study 32).
const CERES_CLEAR_SKY_W_M2: f64 = 268.1;

/// Source: Earth's all-sky outgoing longwave radiation over the same
/// years, 240.1 W/m² (CERES EBAF Ed4.0 Data Quality Summary, Table 6-1):
/// what Earth emits, whose effective temperature sets the test's skin.
const CERES_ALL_SKY_W_M2: f64 = 240.1;

/// Source: the methane of CERES's years, July 2005 to June 2015, ppb:
/// its global mean of 2011, the middle of the span, 1803.1 ppb (NOAA;
/// AGAGE 1803.6; IPCC AR6 WG1, Gulev et al. 2021, Table 2.2), rounded.
const CERES_CH4_PPB: f64 = 1803.0;

/// Source: the N₂O of CERES's years, ppb, as [`CERES_CH4_PPB`]: its
/// global mean of 2011, 324.2 ppb (NOAA; AGAGE 324.7, CSIRO 324.0; IPCC
/// AR6 WG1, Gulev et al. 2021, Table 2.2, p. 302). No air of the model
/// holds N₂O (its law is #737); the CERES test's does, as Earth's
/// measured air did, so that methane's band shares its overlap.
pub(super) const CERES_N2O_PPB: f64 = 324.2;

/// Source: what methane takes from Earth's clear-sky outgoing radiation,
/// removed from a present-day atmosphere, W/m²: 1.5 at 1921 ppb (Hogan &
/// Matricardi 2020, Table 4, LBLRTM on 50 profiles) and 1.87 at 1.8 ppm
/// (Höpfner et al. 2012, Table 1, KOPRA, the cloud-free columns of one
/// day), each widened by the error study 36 allows a k-distribution
/// against the line-by-line codes, RRTMGP's 8.2 % on RFMIP's methane
/// step (`docs/science/longwave-absorbers.md`, "Decisions";
/// [`super::rfmip_tests::rrtmgp_error`]).
const METHANE_LINE_BY_LINE_W_M2: (f64, f64) = (1.5, 1.87);

/// Source: what N₂'s and O₂'s collision-induced pairs take from Earth's
/// clear-sky outgoing radiation, W/m², each gas's absorption removed from
/// a present-day atmosphere and the two summed: 0.15 + 0.096 (Hogan &
/// Matricardi 2020, Table 4, LBLRTM on 50 profiles) and 0.17 + 0.11
/// (Höpfner et al. 2012, *Geophys. Res. Lett.* 39, L10706,
/// doi:10.1029/2012GL051409, Table 1, KOPRA, the cloud-free global mean
/// of one day; "0.28 Wm-2" in their conclusions).
const PAIRS_LINE_BY_LINE_W_M2: (f64, f64) = (0.15 + 0.096, 0.17 + 0.11);

/// Calibration: how much more than the larger of
/// [`PAIRS_LINE_BY_LINE_W_M2`] the column's N₂ and O₂ pairs may take,
/// W/m², 0.15. Study 36 (`docs/science/longwave-absorbers.md`, "In the
/// app") measured 0.406 W/m² on this test's column, 0.126 more than
/// Höpfner et al.'s 0.28: N₂'s pairs take about 0.27 against 0.15 to
/// 0.17, most of the excess in N₂'s roto-translational band below
/// 650 cm⁻¹, which water hides, and O₂'s 0.134 against 0.096 to 0.11.
/// Its cause is not isolated (the column's dry upper air, HITRAN's newer
/// N₂–N₂ far wing, or the N₂–O₂ roto-translational band HITRAN does not
/// give): issue #718. The bound is that excess rounded up, so that the
/// test fails if it grows; #718 brings it to zero, or records the
/// departure. What was searched and not found: a third line-by-line
/// value, or a published error of either source on these pairs.
const PAIRS_EXCESS_W_M2: f64 = 0.15;

/// Source: what N₂ and O₂ take from the outgoing radiation of an air in
/// which they alone absorb, W/m²: 2.8 each, against the 365.7 W/m² of
/// the same air without absorbers (Höpfner et al. 2012, §3, paragraph 15,
/// KOPRA on a mid-latitude standard atmosphere), 5.6 for the two ("would
/// exceed the OLR reduction due to CH4", 4.3 W/m², "by a factor of
/// around 1.3").
const PAIRS_ALONE_W_M2: f64 = 2.8 + 2.8;

/// Calibration: the width of the plausibility band of
/// [`PAIRS_ALONE_W_M2`], a share, 0.26: the spread of two line-by-line
/// codes on N₂'s pairs over the same 42 profiles, ARTS's 6.0 % of
/// methane's effect against KOPRA's 8.1 % (Höpfner et al. 2012, §5,
/// paragraph 20), `1 − 6.0 / 8.1`. Taken as the band's width, a choice:
/// the test's column (a dry adiabat from a 288 K surface, 390.1 W/m²
/// without absorbers) is not Höpfner et al.'s standard atmosphere (a
/// 283 K black body's 365.7 W/m²), and no source gives the removal on it.
const PAIRS_ALONE_SHARE: f64 = 1.0 - 6.0 / 8.1;

/// Source: what ozone takes from Earth's outgoing radiation, W/m², from
/// 2.7 % of the 155 W/m² greenhouse under all skies (Schmidt et al. 2010,
/// *J. Geophys. Res.* 115, D20106, doi:10.1029/2010JD014287, Table 1,
/// removed alone), to 10 W/m² under a clear sky with its overlaps (Kiehl
/// & Trenberth 1997, *BAMS* 78, 197, Table 3). No global-mean
/// line-by-line clear-sky value was found (study 32, study 34):
/// [`earths_ozone_takes_what_the_sources_find`] holds the column's
/// [`EARTH_OZONE_COLUMN`] in this window.
const OZONE_W_M2: (f64, f64) = (0.027 * 155.0, 10.0);

/// Source: the mean global CO₂ of CERES's years, July 2005 to June 2015,
/// about 389 ppm (NOAA Global Monitoring Laboratory, global annual means,
/// `co2_annmean_gl.txt`, 378.98 ppm in 2005 to 399.65 ppm in 2015, read
/// 2026-11-25).
const CERES_CO2_PPM: f64 = 389.0;

/// Definition: the surface temperatures, K, over which the smoothness
/// test sweeps Earth's column, 284 to 292 K: the climate's thermostat
/// (288 K) and the reference Earth's 285.82 K at 280 ppm inside,
/// the 273.16 K level sweeping 1.5 km of its troposphere.
const SMOOTH_RANGE_K: (f64, f64) = (284.0, 292.0);

/// Definition: the step, K, of the smoothness test's surfaces, a
/// quarter of a kelvin: a 4 K sawtooth (study 32) spans 16 of them.
const SMOOTH_STEP_K: f64 = 0.25;

/// Calibration: how much the rise of the column's outgoing radiation over
/// one [`SMOOTH_STEP_K`] may differ from the rise over the next, as a
/// share of the larger. It bounds the model's own numerics: no published
/// tolerance on a column model's smoothness was found in the sources
/// read (Koll & Cronin 2018 say only that the radiation rises), so the
/// bound is placed between two measured ends (study 32,
/// `docs/science/radiative-transfer.md`, "The phase step of the moist
/// adiabat"). A smooth emission changes its rise little from one step to
/// the next: as `T⁴`, by `3/T` per kelvin, 0.26 % over 0.25 K at 288 K;
/// the column, with its humidity and clouds, by 1.3 % clear and 1.4 %
/// cloudy after the split. A step whose phase is wrong over part of its
/// span shifts the whole column above by a share of the step's lapse
/// (the latent heat jumps by fusion's 6.01 kJ/mol on 45 kJ/mol), a jump
/// that does not shrink with the sweep's step while the rise does: before
/// the split the rise changed by 32 % clear and 192 % cloudy. 10 % sits a
/// factor 7 above the first and 3 under the second. Not derived from the
/// fusion share: the change of the rise scales as the jump over the
/// sweep's step, so a share of the latent heat alone does not set it.
/// The same bound holds CO₂'s column across its own triple point
/// (`a_co2_column_is_smooth_across_its_triple_point`): 5.6 % since its
/// split, 176 % before (three steps falling), a factor 1.8 under the bound
/// and 18 above it. It holds Titan's column across its N₂ onset too, over
/// steps of [`ONSET_STEP_K`] (a kink changes the rise by the same share
/// at any step): measured on #999's branch by the code, before methane
/// condensed in the adiabat, 5.6 % with the onset found exactly, 59 %
/// with it taken linear across its step, a factor 1.8 under the bound and
/// 5.9 above; in the mixed air whose methane condenses, 5.1 % across
/// its methane onset and cold trap
/// (`titans_column_rises_across_its_methane_onset_and_trap`), measured on
/// #1451's change; its N₂ onset aloft has its own bound
/// ([`TITAN_N2_ONSET_RISE_CHANGE`]).
const SMOOTH_RISE_CHANGE: f64 = 0.1;

/// The skin temperature of a body of equilibrium temperature `t_eq_k`.
fn skin(t_eq_k: f64) -> Kelvin {
    skin_temperature(Kelvin(t_eq_k))
}

/// `gases` with the vapour of a moist surface at `temperature_k`, with
/// all the water it can hold ([`surface_vapour`]).
fn moist(gases: PartialPressures, temperature_k: f64) -> PartialPressures {
    PartialPressures {
        h2o: surface_vapour(Kelvin(temperature_k), Bar(f64::INFINITY)).0,
        ..gases
    }
}

/// The skin of the moist plateau's own body ([`balance::skin`] of
/// [`EARTH_MOIST_PLATEAU`]).
fn plateau_skin() -> Kelvin {
    balance::skin(EARTH_MOIST_PLATEAU)
}

/// The outgoing radiation, W/m², of `gases` over `surface_k` under
/// `skin`, on `gravity`, as `profile` builds it, through `cache`.
fn olr(
    gases: &PartialPressures,
    surface_k: f64,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    cache: &mut ColumnCache,
) -> f64 {
    outgoing_longwave(
        gases,
        NO_OZONE,
        Kelvin(surface_k),
        skin,
        gravity,
        profile,
        None,
        cache,
    )
    .0
}

/// Outgoing radiation of `air` over a moist surface at `t`, under the
/// plateau's skin, on Earth.
fn moist_olr(air: PartialPressures, t: f64, cache: &mut ColumnCache) -> f64 {
    olr(
        &moist(air, t),
        t,
        plateau_skin(),
        EARTH,
        Profile::SATURATED,
        cache,
    )
}

/// Outgoing radiation of Earth's moist air over a saturated surface at
/// `t`, under the plateau's skin, on `levels` levels per decade.
fn moist_olr_on(t: f64, levels: f64, cache: &mut ColumnCache) -> f64 {
    olr(
        &moist(EARTH_AIR, t),
        t,
        plateau_skin(),
        EARTH,
        Profile::PLATEAU.on(levels),
        cache,
    )
}

#[test]
fn the_moist_plateau_is_goldblatts() {
    // The constant is the solver's own plateau: tier 1's
    // `balance::tests::the_earth_plateau_is_the_solved_plateau` holds
    // them equal, so this checks the solver against Goldblatt et al.
    let plateau = EARTH_MOIST_PLATEAU.0;
    println!("moist plateau {plateau:.2} W/m²");
    assert!(
        (plateau - SIMPSON_NAKAJIMA_W_M2.0).abs() <= PLATEAU_TOLERANCE_W_M2,
        "{plateau} W/m²"
    );
}

#[test]
fn the_plateau_ignores_co2_and_nitrogen() {
    let cache = &mut ColumnCache::default();
    let base = moist_olr(EARTH_AIR, MOIST_SURFACE_K, cache);
    for co2 in PLATEAU_CO2_BAR {
        for n2 in PLATEAU_N2_BAR {
            let air = PartialPressures {
                co2,
                n2,
                ..EARTH_AIR
            };
            let olr = moist_olr(air, MOIST_SURFACE_K, cache);
            println!("CO₂ {co2} bar, N₂ {n2} bar: {olr:.2} W/m²");
            assert!(
                (olr / base - 1.0).abs() < PLATEAU_GASES_SHARE,
                "CO₂ {co2}, N₂ {n2}: {olr} vs {base}"
            );
        }
    }
}

#[test]
fn the_runaway_anchor_is_flat() {
    // Past the curve's maximum the outgoing radiation is flat within 1 %
    // of its asymptote, the plateau, over 500-640 K, and the maximum
    // stands at most 6 % above it.
    let cache = &mut ColumnCache::default();
    let plateau = EARTH_MOIST_PLATEAU.0;
    for t in PLATEAU_SURFACES.map(|t| t.0) {
        let olr = moist_olr_on(t, PLATEAU_LEVELS_PER_DECADE, cache);
        println!("anchor at {t} K: {olr:.2} W/m²");
        assert!(
            (olr / plateau - 1.0).abs() < RUNAWAY_FLAT_SHARE,
            "{t} K: {olr} vs {plateau}"
        );
    }
    let mut peak = 0.0_f64;
    for t in PEAK_SURFACES_K {
        let olr = moist_olr_on(t, PLATEAU_LEVELS_PER_DECADE, cache);
        println!("moist column at {t} K: {olr:.2} W/m²");
        peak = peak.max(olr);
    }
    println!("peak {peak:.2} W/m² over the plateau {plateau:.2}");
    assert!(
        peak <= (1.0 + RUNAWAY_PEAK_SHARE) * plateau,
        "peak {peak} vs {plateau}"
    );
    assert!(peak > plateau, "no maximum before the plateau: {peak}");
}

#[test]
#[ignore = "heavy: the plateau on two grids, about 10 s in a debug build"]
fn the_plateaus_grid_is_converged() {
    let cache = &mut ColumnCache::default();
    let skin = plateau_skin();
    let mut mean = |levels: f64| {
        PLATEAU_SURFACES
            .iter()
            .map(|t| moist_olr_on(t.0, levels, cache))
            .sum::<f64>()
            / PLATEAU_SURFACES.len() as f64
    };
    let (plateau, fine) = (
        mean(PLATEAU_LEVELS_PER_DECADE),
        mean(2.0 * PLATEAU_LEVELS_PER_DECADE),
    );
    println!(
        "asymptote under skin {:.1} K: {plateau:.2}, twice as fine {fine:.2}",
        skin.0
    );
    assert!(
        (plateau - fine).abs() < GRID_TOLERANCE_W_M2,
        "{plateau} vs {fine}"
    );
}

#[test]
fn a_column_without_co2_or_water_radiates_through_its_pairs() {
    // Titan: 1.45 bar of N₂ and 5 % methane over 93.7 K, under the skin
    // of its 82 K equilibrium, at its gravity.
    let cache = &mut ColumnCache::default();
    let [surface, n2, ch4, t_eq] = TITAN_COLUMN;
    let air = PartialPressures {
        n2,
        ch4,
        ..PartialPressures::default()
    };
    let black = STEFAN_BOLTZMANN * surface.powi(4);
    let titan = olr(&air, surface, skin(t_eq), TITAN, Profile::CLIMATE, cache);
    println!("Titan-like column: {titan:.3} W/m² against σT⁴ {black:.3}");
    assert!(titan.is_finite() && titan > 0.0 && titan < black, "{titan}");
    // Nitrogen alone absorbs only through its own pairs (N₂–N₂): the
    // ground sends out more through it than through the air with methane's
    // pairs, less than its black body.
    let n2 = PartialPressures {
        n2,
        ..PartialPressures::default()
    };
    let nitrogen = olr(&n2, surface, skin(t_eq), TITAN, Profile::CLIMATE, cache);
    assert!(
        titan < nitrogen && nitrogen < black,
        "{titan} {nitrogen} {black}"
    );
    // Without its pairs it is transparent: the ground radiates through it.
    let bare = without_pairs(ALL_PAIRS, || {
        olr(
            &n2,
            surface,
            skin(t_eq),
            TITAN,
            Profile::CLIMATE,
            &mut ColumnCache::default(),
        )
    });
    assert!(
        (bare / black - 1.0).abs() < TRANSPARENT_TOLERANCE,
        "{bare} vs {black}"
    );
    // And with no air at all.
    let airless = olr(
        &PartialPressures::default(),
        BARE_SURFACE_K,
        Kelvin(0.0),
        EARTH,
        Profile::SATURATED,
        cache,
    );
    assert!(
        (airless - STEFAN_BOLTZMANN * BARE_SURFACE_K.powi(4)).abs() < AIRLESS_TOLERANCE_W_M2,
        "{airless}"
    );
}

/// The most the first bins surely send out is what the whole column sends
/// out in them, over the saturated column at 380 K of the runaway probe:
/// more than the light of a body as cold as Titan (#1437).
#[test]
fn the_first_bins_surely_send_out_their_share_of_the_column() {
    let [_, titan_n2, titan_ch4, titan_eq] = TITAN_COLUMN;
    let earth = moist(EARTH_AIR, MOIST_SURFACE_K);
    let titan = PartialPressures {
        n2: titan_n2,
        ch4: titan_ch4,
        h2o: earth.h2o,
        ..PartialPressures::default()
    };
    let (none, surface) = (DobsonUnit(0.0), Kelvin(MOIST_SURFACE_K));
    let titan_light = STEFAN_BOLTZMANN * titan_eq.powi(4);
    let cache = &mut ColumnCache::default();
    let mut surely = |least: f64, (gases, skin, gravity), profile| {
        let least = WattPerSquareMetre(least);
        surely_sends_out(least, gases, none, surface, skin, gravity, profile, cache)
    };
    let saturated = Profile::SATURATED;
    for case in [
        (&earth, plateau_skin(), EARTH),
        (&titan, skin(titan_eq), TITAN),
    ] {
        let (gases, skin, gravity) = case;
        let bands = with_column(gases, surface.0, skin.0, gravity.0, saturated, None, |c| {
            radiate(c, &mut Scratch::new())
        })
        .expect("a column");
        let first: f64 = bands[..BINS.div_ceil(LANES)].iter().sum();
        assert!(first > titan_light, "{first} W/m²");
        // Within a thousandth: the walk stops at the layer that settles it.
        assert!(surely(0.999 * first, case, saturated), "{first} W/m²");
        assert!(!surely(1.001 * first, case, saturated), "{first} W/m²");
        // Under clouds the first bins do not answer.
        assert!(!surely(0.0, case, Profile::CLIMATE));
    }
}

#[test]
fn the_fast_radiation_is_the_reference() {
    // The single-precision sum over the open bins against the
    // double-precision one over every band, on columns from Titan to
    // Venus and a steam runaway.
    let moist = |t: f64| moist(EARTH_AIR, t);
    let plateau_skin = plateau_skin().0;
    let [(t0, s0), (t1, s1), (t2, s2)] = EARTH_CASES_K;
    let [p0, p1] = PLATEAU_CASES_K;
    let [steam, steam_co2, steam_k, steam_skin] = STEAM_COLUMN;
    let [venus_k, venus_co2, venus_n2, venus_h2o, venus_eq] = VENUS_COLUMN;
    let [mars_k, mars_co2, mars_eq] = MARS_COLUMN;
    let [titan_k, titan_n2, titan_ch4, titan_eq] = TITAN_COLUMN;
    let cases = [
        (moist(t0), t0, s0, EARTH),
        (moist(t1), t1, s1, EARTH),
        (moist(p0), p0, plateau_skin, EARTH),
        (moist(p1), p1, plateau_skin, EARTH),
        (
            PartialPressures {
                h2o: steam,
                co2: steam_co2,
                ..EARTH_AIR
            },
            steam_k,
            steam_skin,
            EARTH,
        ),
        (
            PartialPressures {
                co2: venus_co2,
                n2: venus_n2,
                h2o: venus_h2o,
                ..PartialPressures::default()
            },
            venus_k,
            skin(venus_eq).0,
            VENUS,
        ),
        (
            PartialPressures {
                co2: mars_co2,
                ..PartialPressures::default()
            },
            mars_k,
            skin(mars_eq).0,
            MARS,
        ),
        (
            PartialPressures {
                n2: titan_n2,
                ch4: titan_ch4,
                ..PartialPressures::default()
            },
            titan_k,
            skin(titan_eq).0,
            TITAN,
        ),
        (
            PartialPressures {
                co2: THICK_CO2_BAR,
                ..EARTH_AIR
            },
            t2,
            s2,
            EARTH,
        ),
    ];
    let mut scratch = Scratch::new();
    for (gases, t, skin, gravity) in cases {
        let fast = with_column(&gases, t, skin, gravity.0, Profile::CLIMATE, None, |c| {
            radiate(c, &mut scratch)
        })
        .expect("air")
        .iter()
        .sum::<f64>();
        let reference = with_column(
            &gases,
            t,
            skin,
            gravity.0,
            Profile::CLIMATE,
            None,
            radiate_reference,
        )
        .expect("air")
        .iter()
        .sum::<f64>();
        println!("{t} K: fast {fast:.5}, reference {reference:.5} W/m²");
        let (relative, floor) = FAST_TOLERANCE;
        assert!(
            (fast - reference).abs() < relative * reference + floor,
            "{gases:?} at {t} K: {fast} vs {reference}"
        );
    }
}

#[test]
fn a_cached_column_is_the_fresh_one() {
    let gases = moist(EARTH_AIR, MOIST_SURFACE_K);
    let skin = balance::skin(SIMPSON_NAKAJIMA_W_M2);
    let column = |surface_k: f64, profile: Profile, cache: &mut ColumnCache| {
        olr(&gases, surface_k, skin, EARTH, profile, cache).to_bits()
    };
    let cache = &mut ColumnCache::default();
    let first = column(MOIST_SURFACE_K, Profile::CLIMATE, cache);
    assert_eq!(column(MOIST_SURFACE_K, Profile::CLIMATE, cache), first);
    let fresh = column(
        MOIST_SURFACE_K,
        Profile::CLIMATE,
        &mut ColumnCache::default(),
    );
    assert_eq!(fresh, first);
    // The sky, the grid and the top are in the key: each profile is its
    // own column, the same through the cache as fresh.
    for profile in [
        Profile::CLEAR,
        Profile::SATURATED,
        Profile::CLIMATE.on(2.0 * LEVELS_PER_DECADE),
        Profile::CLIMATE.up_to(TOP_SHARE / 100.0),
    ] {
        let cached = column(MOIST_SURFACE_K, profile, cache);
        let alone = column(MOIST_SURFACE_K, profile, &mut ColumnCache::default());
        assert_eq!(cached, alone, "{profile:?}");
        assert_ne!(cached, first, "{profile:?} answered as the climate's");
    }
    // Past a full cache the first column is gone, and recomputed the same.
    // The columns that fill it are airless, which cost a black body each,
    // and are kept like any other.
    for i in 1..=DISTINCT_COLUMNS {
        let surface_k = BARE_SURFACE_K + i as f64 * DISTINCT_STEP_K;
        let bare = olr(
            &PartialPressures::default(),
            surface_k,
            skin,
            EARTH,
            Profile::CLIMATE,
            cache,
        );
        assert_eq!(
            bare.to_bits(),
            (STEFAN_BOLTZMANN * surface_k.powi(4)).to_bits()
        );
    }
    assert_eq!(column(MOIST_SURFACE_K, Profile::CLIMATE, cache), first);
}

#[test]
fn extreme_surfaces_stay_finite() {
    let cache = &mut ColumnCache::default();
    let [steam, co2, _, steam_skin] = STEAM_COLUMN;
    let steam_air = PartialPressures {
        h2o: steam,
        co2,
        ..EARTH_AIR
    };
    let [venus_surface, venus_co2, _, _, venus_eq] = VENUS_COLUMN;
    let venus_air = PartialPressures {
        co2: venus_co2,
        ..PartialPressures::default()
    };
    for (gases, surface, skin_k, gravity) in [
        (EARTH_AIR, COLDEST_SURFACE_K, 0.0, EARTH),
        (steam_air, HOTTEST_SURFACE_K, steam_skin, EARTH),
        (venus_air, venus_surface, skin(venus_eq).0, VENUS),
    ] {
        let olr = olr(
            &gases,
            surface,
            Kelvin(skin_k),
            gravity,
            Profile::CLIMATE,
            cache,
        );
        let black = STEFAN_BOLTZMANN * surface.powi(4);
        println!("{surface} K under {skin_k} K: {olr:e} W/m² against σT⁴ {black:e}");
        assert!(
            olr.is_finite() && olr > 0.0 && olr <= black,
            "{surface} K: {olr} vs {black}"
        );
    }
}

#[test]
fn a_negative_rounding_is_no_gas() {
    let cache = &mut ColumnCache::default();
    let skin = skin(BARE_SURFACE_K);
    let clean = olr(
        &EARTH_AIR,
        BARE_SURFACE_K,
        skin,
        EARTH,
        Profile::CLIMATE,
        cache,
    );
    let rounded = PartialPressures {
        h2o: ROUNDING_BAR,
        ch4: f64::NAN,
        ..EARTH_AIR
    };
    let dirty = olr(
        &rounded,
        BARE_SURFACE_K,
        skin,
        EARTH,
        Profile::CLIMATE,
        cache,
    );
    assert_eq!(dirty.to_bits(), clean.to_bits(), "{dirty} vs {clean}");
}

#[test]
fn mars_and_titan_have_no_cloud_greenhouse() {
    // Their airs hold no water, so the climate's column, cloudy where
    // water clouds form, is the clear one (legacy l.2628), at their
    // measured surface temperatures.
    let cache = &mut ColumnCache::default();
    for (name, air, surface, effective, gravity) in [
        (
            "Mars",
            MARS_SURFACE_AIR,
            MARS_SURFACE_K,
            MARS_EFFECTIVE_K,
            MARS,
        ),
        (
            "Titan",
            TITAN_SURFACE_AIR,
            TITAN_SURFACE_K,
            TITAN_EFFECTIVE_K,
            TITAN,
        ),
    ] {
        let skin = skin(effective);
        let clear = olr(&air, surface, skin, gravity, Profile::CLEAR, cache);
        let all = olr(&air, surface, skin, gravity, Profile::CLIMATE, cache);
        println!("{name}: clear {clear:.4}, all sky {all:.4} W/m²");
        assert!(
            (all / clear - 1.0).abs() < CLOUDLESS_TOLERANCE,
            "{name}: {all} vs {clear}"
        );
    }
}

#[test]
fn thin_steam_stays_on_the_plateau_at_680_k() {
    // 10 bar of pure steam: the column is still on the plateau at 680 K
    // (legacy l.4207; its scan for where the plateau ends asserted
    // nothing and is not ported).
    let steam = PartialPressures {
        h2o: THIN_STEAM_BAR,
        ..PartialPressures::default()
    };
    let olr = olr(
        &steam,
        THIN_STEAM_SURFACE_K,
        Kelvin(0.0),
        EARTH,
        Profile::SATURATED,
        &mut ColumnCache::default(),
    );
    println!("10 bar of steam at 680 K: {olr:.2} W/m²");
    assert!(
        (olr / SIMPSON_NAKAJIMA_W_M2.0 - 1.0).abs() < THIN_STEAM_SHARE,
        "{olr} W/m²"
    );
}

/// Source: rows of the JANAF tables as `docs/science/gas-heat-capacity.md`
/// prints them ("The tables"), J mol⁻¹ K⁻¹: CO₂ at 200 K, 32.359
/// (C-095), water vapour at 200 K, 33.349 (H-064), and N₂ at 100 and
/// 200 K, 29.104 and 29.107 (N-023) (Chase 1998).
const JANAF_ROWS: (f64, f64, (f64, f64)) = (32.359, 33.349, (29.104, 29.107));

/// Definition: temperatures, K, at which the column's heat capacities
/// are checked: the 200 K row, Venus's surface (737 K, NASA Venus Fact
/// Sheet), CO₂'s condensation on a cold world (170 K), and the middle of
/// N₂'s 100 to 200 K rows (150 K).
const CP_TEMPERATURES: (f64, f64, f64, f64) = (200.0, 737.0, 170.0, 150.0);

fn pure_co2() -> DryAir {
    DryAir::of(&PartialPressures {
        co2: 1.0,
        ..PartialPressures::default()
    })
}

/// The dry adiabat `d T / d ln p = T R / c_p(T)` reads CO₂'s heat
/// capacity at the step's temperature: its 200 K row as printed, and the
/// tables at Venus's 737 K (`docs/science/gas-heat-capacity.md`, "The dry
/// adiabat").
#[test]
fn dry_adiabat_reads_cp_at_its_temperature() {
    let air = pure_co2();
    let (cold, venus, _, _) = CP_TEMPERATURES;
    let (co2_200, _, _) = JANAF_ROWS;
    let expected = cold * MOLAR_GAS_CONSTANT / co2_200;
    assert!((lapse(&air, cold, 0.0) / expected - 1.0).abs() < 1e-12);
    let expected = venus * MOLAR_GAS_CONSTANT / molar_heat_capacity(HeatGas::Co2, venus);
    assert!((lapse(&air, venus, 0.0) / expected - 1.0).abs() < 1e-12);
}

/// CO₂'s pseudo-adiabat reads its own heat capacity and the rest of the
/// air's at the step's temperature (study 45, § 4).
#[test]
fn co2_pseudo_adiabat_reads_its_cp_at_t() {
    let air = DryAir::of(&PartialPressures {
        co2: 0.5,
        n2: 0.4,
        ar: 0.1,
        ..PartialPressures::default()
    });
    let (_, _, t, _) = CP_TEMPERATURES;
    let p = air.pressure;
    let condensate = co2_condensate(t);
    let expected = pseudo_adiabat(
        t,
        p,
        co2_saturation_bar_over(t, condensate),
        co2_latent_j_mol_over(t, condensate),
        (0.4 * molar_heat_capacity(HeatGas::N2, t) + 0.1 * AR_HEAT_CAPACITY) / 0.5,
        molar_heat_capacity(HeatGas::Co2, t),
    );
    let got = co2_lapse(&air, t, p, condensate);
    assert!(
        (got / expected - 1.0).abs() < 1e-12,
        "{got} against {expected}"
    );
}

/// A pure vapour's dry slope reads water's own table, H-064, at 200 K:
/// 33.349, where the Shomate fit the column used to read gave 1.2 % more.
#[test]
fn steam_follows_h064() {
    let air = pure_co2();
    let (cold, _, _, _) = CP_TEMPERATURES;
    let (_, steam_200, _) = JANAF_ROWS;
    let expected = cold * MOLAR_GAS_CONSTANT / steam_200;
    assert!((lapse(&air, cold, 1.0) / expected - 1.0).abs() < 1e-12);
}

/// An air with no gas left beside the condensable falls back to N₂, read
/// at the step's temperature: at 150 K, midway between N₂'s 100 and 200 K
/// rows (Review Focus 4 of the plan).
#[test]
fn airless_rest_falls_back_to_nitrogen_at_t() {
    let (_, _, _, t) = CP_TEMPERATURES;
    let (_, _, (n2_100, n2_200)) = JANAF_ROWS;
    let expected = (n2_100 + n2_200) / 2.0;
    let close = |got: f64| (got - expected).abs() < 1e-12;
    assert!(close(pure_co2().cp_without_co2(t)));
    let nitrogen = DryAir::of(&PartialPressures {
        n2: 1.0,
        ..PartialPressures::default()
    });
    assert!(close(nitrogen.cp_without_n2(t)));
    let methane = DryAir::of(&PartialPressures {
        ch4: 1.0,
        ..PartialPressures::default()
    });
    assert!(close(methane.cp_without_ch4(t)));
    assert!(close(DryAir::of(&PartialPressures::default()).cp(t)));
}

/// Argon's heat capacity, 5/2 R (Chase 1998, NIST-JANAF table Ar-001),
/// sets the dry slope `d ln T / d ln p = R / c_p` of pure argon at 2/5,
/// and Earth's argon, 0.93 % of its dry air's moles, lowers the air's
/// heat capacity from 29.18 to 29.10 J/(mol·K) at 298.15 K (derived from
/// the JANAF tables' N₂, O₂, Ar and CO₂ at the fact sheet's volume
/// shares, `docs/science/radiative-transfer.md`).
#[test]
fn argon_has_a_monatomic_gass_heat_capacity() {
    /// Definition: a monatomic ideal gas, `c_p = 5/2 R`, so `R / c_p`.
    const MONATOMIC_SLOPE: f64 = 0.4;
    let argon = DryAir::of(&PartialPressures {
        ar: 1.0,
        ..PartialPressures::default()
    });
    let slope = MOLAR_GAS_CONSTANT / argon.cp(BARE_SURFACE_K);
    assert!((slope / MONATOMIC_SLOPE - 1.0).abs() < 1e-4, "{slope}");

    let air = crate::radiation::test_points::EARTH_DRY_AIR_BY_VOLUME;
    /// Source: the heat capacity of Earth's dry air with its argon at
    /// 298.15 K, 29.10 J/(mol·K) (`docs/science/radiative-transfer.md`,
    /// on argon's heat capacity, derived from the JANAF tables: 29.102),
    /// with half its last printed digit.
    const EARTH_DRY_CP: (f64, f64) = (29.10, 0.005);
    let cp = DryAir::of(&air).cp(STANDARD_TEMPERATURE.0);
    assert!((cp - EARTH_DRY_CP.0).abs() <= EARTH_DRY_CP.1, "{cp}");
    let without = DryAir::of(&PartialPressures { ar: 0.0, ..air }).cp(STANDARD_TEMPERATURE.0);
    assert!(without > cp, "{without} {cp}");
}

// The column under an upper profile (rule C, Wiki study 46 § 9, the
// cold trap of § 5; issue #852).

/// A level of a test column: its pressure, bar, its temperature, K, and
/// its water's share of the air.
struct UpperLevel {
    p: f64,
    t: f64,
    water: f64,
}

/// The climate's column of Earth's air ([`earth_upper_air`]) over `surface_k`,
/// on Earth, under `upper`, with no skin: with `None`, its adiabat.
fn column_under(surface_k: f64, upper: Option<&UpperProfile>) -> Vec<UpperLevel> {
    let gases = earth_upper_air(surface_k);
    with_column(
        &gases,
        surface_k,
        0.0,
        EARTH.0,
        Profile::CLIMATE,
        upper,
        |c| {
            (0..=c.top())
                .map(|i| {
                    let level = c.levels[i];
                    UpperLevel {
                        p: level.total(),
                        t: c.temperature[i],
                        water: level.h2o / level.total(),
                    }
                })
                .collect()
        },
    )
    .expect("Earth's column")
}

/// The temperature of `column` at `p_bar`, linear in `ln p`, held at its
/// ends.
fn column_at(column: &[UpperLevel], p_bar: f64) -> f64 {
    let x = p_bar.ln();
    let above = column.partition_point(|l| l.p >= p_bar);
    if above == 0 {
        return column[0].t;
    }
    if above == column.len() {
        return column[above - 1].t;
    }
    let (a, b) = (&column[above - 1], &column[above]);
    let f = (x - a.p.ln()) / (b.p.ln() - a.p.ln());
    a.t + f * (b.t - a.t)
}

/// Definition: levels per decade of the constructed profiles' grid, the
/// climate column's.
const UPPER_LEVELS_PER_DECADE: f64 = 20.0;

/// Definition: the constructed profiles' lowest level, bar, under
/// Earth's surface.
const UPPER_BOTTOM_BAR: f64 = 1.1;

/// Definition: the constructed profiles' highest level, bar, the climate
/// column's top on Earth.
const UPPER_TOP_BAR: f64 = 1e-4;

/// A profile built on the climate column's adiabat over Earth's 288 K
/// surface: on [`UPPER_LEVELS_PER_DECADE`] from [`UPPER_BOTTOM_BAR`] to
/// [`UPPER_TOP_BAR`] with the `extra` levels, each level's temperature
/// `shape(p, adiabat)`.
fn constructed(extra: &[f64], shape: impl Fn(f64, f64) -> f64) -> UpperProfile {
    let column = column_under(EARTH_SURFACE_K, None);
    let mut grid: Vec<f64> = (0..)
        .map(|k| UPPER_BOTTOM_BAR * 10f64.powf(-f64::from(k) / UPPER_LEVELS_PER_DECADE))
        .take_while(|&p| p >= UPPER_TOP_BAR)
        .chain(extra.iter().copied())
        .collect();
    grid.sort_by(|a, b| b.total_cmp(a));
    grid.dedup();
    let adiabat: Vec<f64> = grid.iter().map(|&p| column_at(&column, p)).collect();
    let temperature = grid
        .iter()
        .zip(&adiabat)
        .map(|(&p, &a)| shape(p, a))
        .collect();
    UpperProfile::new(grid, temperature, adiabat).expect("a valid profile")
}

/// Definition: the pocket profile's radiative pocket, bar, from 0.7 to
/// 0.8 (Wiki study 46 § 9: the cloud's pockets sit from 0.61 to 0.78 bar).
const POCKET_BAR: (f64, f64) = (0.7, 0.8);

/// Definition: the pocket's excess over the adiabat, K (study 46 § 9:
/// 0.84 to 5.41 K).
const POCKET_K: f64 = 2.0;

/// Definition: the pocket profile's tropopause, bar (study 46 § 9: 0.247
/// bar on the ozone Earth).
const POCKET_TROPOPAUSE_BAR: f64 = 0.25;

/// Definition: how much warmer than the 288 K adiabat at the tropopause
/// the pocket profile's isothermal stratosphere is, K.
const STRATOSPHERE_OVER_K: f64 = 0.5;

/// Definition: a pressure inside the pocket, bar.
const IN_POCKET_BAR: f64 = 0.75;

/// Definition: a level of the pocket profile's stratosphere, bar, where
/// [`moved_pocket_profile`] moves its temperature.
const MOVED_BAR: f64 = 0.01;

/// The profile of the column tests: on the 288 K adiabat, convective to
/// 0.8 bar, a pocket [`POCKET_K`] warmer from 0.8 to 0.7, convective to
/// 0.25, an isotherm above.
fn pocket_profile() -> UpperProfile {
    moved_pocket_profile(0.0)
}

/// [`pocket_profile`] with its temperature at [`MOVED_BAR`] `moved_k`
/// warmer.
fn moved_pocket_profile(moved_k: f64) -> UpperProfile {
    let stratosphere = column_at(&column_under(EARTH_SURFACE_K, None), POCKET_TROPOPAUSE_BAR)
        + STRATOSPHERE_OVER_K;
    let nodes = [
        POCKET_BAR.1,
        IN_POCKET_BAR,
        POCKET_BAR.0,
        POCKET_TROPOPAUSE_BAR,
        MOVED_BAR,
    ];
    constructed(&nodes, |p, a| {
        if p.total_cmp(&MOVED_BAR).is_eq() {
            stratosphere + moved_k
        } else if p <= POCKET_TROPOPAUSE_BAR {
            stratosphere
        } else if (POCKET_BAR.0..=POCKET_BAR.1).contains(&p) {
            a + POCKET_K
        } else {
            a
        }
    })
}

/// Definition: the share of a temperature within which a level read
/// through its summed partial pressures matches (rounding of the sum).
const LEVEL_SHARE: f64 = 1e-12;

/// Checks that the column over `surface_k` under `upper` is its adiabat
/// plus the profile's excess up to the switch, and the profile from
/// there, the switch being the first level at or above the tropopause
/// where the adiabat plus the excess is no warmer than the profile.
/// Returns the switch's index and the index of the first level at or
/// above the tropopause. The excess is read in σ, as the code reads it
/// ([`UpperProfile::excess_in_sigma`]): the oracle restates the code's
/// rule and cites no source.
fn check_switch(surface_k: f64, upper: &UpperProfile) -> (usize, usize) {
    let adiabat = column_under(surface_k, None);
    let column = column_under(surface_k, Some(upper));
    let ground = adiabat[0].p;
    let tropopause = upper.tropopause().0.0;
    let first = adiabat
        .iter()
        .position(|l| l.p <= tropopause)
        .expect("a level above the tropopause");
    let switch = (first..adiabat.len())
        .find(|&i| {
            let l = &adiabat[i];
            l.t + upper.excess_in_sigma(l.p, ground) <= upper.at(l.p)
        })
        .expect("a switch");
    for (i, (a, c)) in adiabat.iter().zip(&column).enumerate() {
        assert!(
            (c.p / a.p - 1.0).abs() <= LEVEL_SHARE,
            "level {i}: {} against {} bar",
            c.p,
            a.p
        );
        let expected = if i < switch {
            a.t + upper.excess_in_sigma(a.p, ground)
        } else {
            upper.at(a.p)
        };
        assert!(
            (c.t - expected).abs() <= LEVEL_SHARE * expected,
            "{surface_k} K, level {i} at {} bar: {} against {expected} (switch {switch})",
            c.p,
            c.t
        );
    }
    (switch, first)
}

#[test]
fn the_pocket_moves_with_the_surface() {
    let upper = pocket_profile();
    for surface_k in [EARTH_SURFACE_K, EARTH_SURFACE_K + 2.0] {
        let adiabat = column_under(surface_k, None);
        let column = column_under(surface_k, Some(&upper));
        let i = (0..column.len())
            .min_by(|&a, &b| {
                let off = |j: usize| (column[j].p / IN_POCKET_BAR).ln().abs();
                off(a).total_cmp(&off(b))
            })
            .expect("levels");
        assert!(
            (POCKET_BAR.0..=POCKET_BAR.1).contains(&column[i].p),
            "{surface_k} K: {} bar",
            column[i].p
        );
        assert_eq!(column[i].t, adiabat[i].t + POCKET_K, "{surface_k} K");
        check_switch(surface_k, &upper);
    }
}

/// Definition: a surface warmer, and one colder, than the pocket
/// profile's own 288 K, K.
const WARMER_K: f64 = 292.0;

/// Definition: a surface colder than the pocket profile's own, K.
const COLDER_K: f64 = 284.0;

#[test]
fn the_column_switches_where_the_adiabat_meets_the_profile() {
    let upper = pocket_profile();
    let (switch, first) = check_switch(WARMER_K, &upper);
    assert!(
        switch > first,
        "warmer: switch {switch}, tropopause {first}"
    );
    let (switch, first) = check_switch(COLDER_K, &upper);
    assert_eq!(switch, first, "colder");
}

/// Definition: the continuity sweep's surfaces, K, warmer than the
/// pocket profile's own 288 K, where its switch climbs two levels: a
/// probe of [`check_switch`] from 288 to 308 K by 0.05 K found the switch
/// at level 17 up to 303.05 K, 18 from 303.10, 19 from 305.45 (it climbs
/// a level every 2.2 to 3.5 K), and this window holds the two closest
/// climbs.
const SWEEP_K: (f64, f64) = (302.9, 305.6);

/// Definition: the continuity sweep's step, K (55 surfaces).
const SWEEP_STEP_K: f64 = 0.05;

/// Calibration: how many times the median change of the outgoing flux
/// between neighbouring surfaces the largest may be, 3: a step of the
/// flux at the switch would stand far above a smooth curve's changes
/// (the spec's tier-1 test, `docs/superpowers/specs/2026-12-01-t11-rce-loop-design.md`).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SMOOTH_FACTOR: f64 = 3.0;

#[test]
fn the_outgoing_flux_has_no_step_across_the_switch() {
    let upper = pocket_profile();
    let mut cache = ColumnCache::default();
    let steps = ((SWEEP_K.1 - SWEEP_K.0) / SWEEP_STEP_K).round() as u32;
    let surfaces: Vec<f64> = (0..=steps)
        .map(|k| SWEEP_K.0 + f64::from(k) * SWEEP_STEP_K)
        .collect();
    // The switch must climb at least twice in the window, or the sweep
    // would not cross it.
    let switches: Vec<usize> = surfaces
        .iter()
        .map(|&s| check_switch(s, &upper).0)
        .collect();
    let climbs = switches.windows(2).filter(|w| w[1] != w[0]).count();
    assert!(
        climbs >= 2,
        "the switch climbs {climbs} times: {switches:?}"
    );
    let flux: Vec<f64> = surfaces
        .iter()
        .map(|&surface_k| {
            outgoing_longwave(
                &earth_upper_air(surface_k),
                NO_OZONE,
                Kelvin(surface_k),
                earth_skin(),
                EARTH,
                Profile::CLIMATE,
                Some(&upper),
                &mut cache,
            )
            .0
        })
        .collect();
    let mut changes: Vec<f64> = flux.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let largest = changes.iter().copied().fold(0.0, f64::max);
    changes.sort_by(f64::total_cmp);
    let median = changes[changes.len() / 2];
    eprintln!("largest {largest} W/m², median {median}");
    assert!(
        largest < SMOOTH_FACTOR * median,
        "largest {largest} W/m² against median {median}"
    );
}

/// Definition: the crossing profile's tropopause, bar: the first level of
/// Earth's 288 K column at or above it (0.578 bar) is the profile's
/// tropopause. The continuity test's 0.25 bar has no crossing where the
/// switch sits at the tropopause (a probe from 250 to 340 K by 1 K: the
/// vapour lifts level 13 across 0.25 bar at 325 K, where the switch is
/// at level 31), and a crossing made there on the column's own levels
/// moves the flux by under twice the median change (1.8 times, 2 K
/// over); at 0.6 bar the probe found 17 times.
const CROSSING_TROPOPAUSE_BAR: f64 = 0.6;

/// Definition: the crossing sweep's surfaces, K (31 surfaces by
/// [`SWEEP_STEP_K`]): around the profile's own 288 K, where one of the
/// column's levels sits at the tropopause's pressure, colder surfaces
/// putting it above, warmer ones under.
const CROSSING_SWEEP_K: (f64, f64) = (287.5, 289.0);

/// A profile solved, as the equilibrium solves it, on the levels of
/// Earth's column over `surface_k` itself (its first level the ground):
/// on the adiabat up to the first level at or above
/// [`CROSSING_TROPOPAUSE_BAR`], an isotherm [`POCKET_K`] warmer than the
/// adiabat there from it up.
fn crossing_profile(surface_k: f64) -> UpperProfile {
    let column = column_under(surface_k, None);
    let pressure: Vec<f64> = column.iter().map(|l| l.p).collect();
    let adiabat: Vec<f64> = column.iter().map(|l| l.t).collect();
    let k = pressure
        .iter()
        .position(|&p| p <= CROSSING_TROPOPAUSE_BAR)
        .expect("a level above the tropopause");
    let stratosphere = adiabat[k] + POCKET_K;
    let temperature = adiabat
        .iter()
        .enumerate()
        .map(|(i, &a)| if i >= k { stratosphere.max(a) } else { a })
        .collect();
    UpperProfile::new(pressure, temperature, adiabat).expect("a valid profile")
}

#[test]
fn the_switch_holds_when_the_vapour_lifts_the_surface_pressure() {
    let upper = crossing_profile(EARTH_SURFACE_K);
    let tropopause = upper.tropopause().0.0;
    let steps = ((CROSSING_SWEEP_K.1 - CROSSING_SWEEP_K.0) / SWEEP_STEP_K).round() as u32;
    let surfaces: Vec<f64> = (0..=steps)
        .map(|k| CROSSING_SWEEP_K.0 + f64::from(k) * SWEEP_STEP_K)
        .collect();
    // The case is real: the vapour lifts the surface pressure, and a
    // level of the column crosses the tropopause's pressure in the window.
    let above = |surface_k: f64| {
        column_under(surface_k, None)
            .iter()
            .filter(|l| l.p <= tropopause)
            .count()
    };
    let (first, last) = (above(surfaces[0]), above(surfaces[surfaces.len() - 1]));
    assert!(
        first > last,
        "levels above the tropopause: {first} at {} K, {last} at {} K",
        surfaces[0],
        surfaces[surfaces.len() - 1]
    );
    let mut cache = ColumnCache::default();
    let flux: Vec<f64> = surfaces
        .iter()
        .map(|&surface_k| {
            outgoing_longwave(
                &earth_upper_air(surface_k),
                NO_OZONE,
                Kelvin(surface_k),
                earth_skin(),
                EARTH,
                Profile::CLIMATE,
                Some(&upper),
                &mut cache,
            )
            .0
        })
        .collect();
    let mut changes: Vec<f64> = flux.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let largest = changes.iter().copied().fold(0.0, f64::max);
    changes.sort_by(f64::total_cmp);
    let median = changes[changes.len() / 2];
    eprintln!("largest {largest} W/m², median {median}");
    assert!(
        largest < SMOOTH_FACTOR * median,
        "largest {largest} W/m² against median {median}"
    );
}

/// Definition: the slope, K per e-fold of pressure, of the constructed
/// stratospheres either side of their cold point (steeper than the
/// saturation's own `R T² / L`, some 7 K at 206 K, so that the cold point
/// holds the least water).
const COLD_SLOPE_K: f64 = 10.0;

/// A profile on the 288 K adiabat whose stratosphere has its cold point
/// at `cold` (bar, K), warming by [`COLD_SLOPE_K`] per e-fold either side.
fn cold_point_profile(cold: (f64, f64)) -> UpperProfile {
    let upper = constructed(&[cold.0], |p, a| {
        a.max(cold.1 + COLD_SLOPE_K * (p / cold.0).ln().abs())
    });
    assert_eq!(upper.cold_point(), (Bar(cold.0), Kelvin(cold.1)));
    upper
}

/// The water's share of the air at every level of Earth's 288 K column
/// under `upper` above `p_bar`.
fn water_above(upper: &UpperProfile, p_bar: f64) -> Vec<f64> {
    let column = column_under(EARTH_SURFACE_K, Some(upper));
    let above: Vec<f64> = column
        .iter()
        .filter(|l| l.p < p_bar)
        .map(|l| l.water)
        .collect();
    assert!(!above.is_empty());
    above
}

/// Source: the ozone Earth's cold point of Wiki study 46 § 5, 206.4 K at
/// 0.0982 bar, where the ice saturates at 42.90 ppmv.
const OZONE_EARTH_COLD_POINT: (f64, f64) = (0.0982, 206.4);

/// Source: the saturation at [`OZONE_EARTH_COLD_POINT`], ppmv, and half
/// its last printed digit (Wiki study 46 § 5, 42.90).
const OZONE_EARTH_SATURATION_PPMV: (f64, f64) = (42.90, 0.005);

/// Source: the stratosphere's least water, 3e-6 g per g of air (Manabe &
/// Wetherald 1967, *J. Atmos. Sci.* 24, 241, eq. 3).
const MANABE_WETHERALD_FLOOR: f64 = 3e-6;

/// Source: that floor in Earth's air, ppmv, and half its last printed
/// digit (Wiki study 46 § 5: 4.82 ppmv).
const FLOOR_PPMV: (f64, f64) = (4.82, 0.005);

#[test]
fn the_cold_trap_keeps_manabe_and_wetheralds_floor() {
    let upper = cold_point_profile(OZONE_EARTH_COLD_POINT);
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let dry = PartialPressures { h2o: 0.0, ..gases }.molar_mass();
    let floor = MANABE_WETHERALD_FLOOR * dry / H2O_MOLAR_MASS;
    assert!(
        (floor / PER_MILLION - FLOOR_PPMV.0).abs() <= FLOOR_PPMV.1,
        "{} ppmv",
        floor / PER_MILLION
    );
    let (p, t) = OZONE_EARTH_COLD_POINT;
    let saturation = vapour_saturation_bar(t) / p / PER_MILLION;
    assert!(
        (saturation - OZONE_EARTH_SATURATION_PPMV.0).abs() <= OZONE_EARTH_SATURATION_PPMV.1,
        "{saturation} ppmv"
    );
    for water in water_above(&upper, p) {
        assert!(
            (water / floor - 1.0).abs() < LEVEL_SHARE,
            "{water} against {floor}"
        );
        assert!(water / PER_MILLION < saturation);
    }
}

/// Source: the cold point of the Earth without O₂ of Wiki study 46 § 9,
/// 146.1 K at 0.0044 bar, where the ice saturates under 0.005 ppmv (§ 5).
const OXYGEN_FREE_COLD_POINT: (f64, f64) = (0.0044, 146.1);

/// Source: the saturation's bound at [`OXYGEN_FREE_COLD_POINT`], ppmv
/// (Wiki study 46 § 5, "under 0.005 ppmv").
const OXYGEN_FREE_SATURATION_PPMV: f64 = 0.005;

#[test]
fn a_cold_point_too_cold_for_the_floor_holds_its_saturation() {
    let upper = cold_point_profile(OXYGEN_FREE_COLD_POINT);
    let (p, t) = OXYGEN_FREE_COLD_POINT;
    let saturation = vapour_saturation_bar(t).min(p) / p;
    assert!(saturation / PER_MILLION < OXYGEN_FREE_SATURATION_PPMV);
    for water in water_above(&upper, p) {
        assert!(
            (water / saturation - 1.0).abs() < LEVEL_SHARE,
            "{water} against {saturation}"
        );
    }
}

/// Definition: a cold point (bar, K) high and cold enough that the
/// humidity law gives less than the floor under the switch while the ice
/// there holds more.
const HIGH_COLD_POINT: (f64, f64) = (0.05, 190.0);

#[test]
fn the_floor_holds_under_the_switch_where_the_law_gives_less() {
    let upper = cold_point_profile(HIGH_COLD_POINT);
    let (switch, _) = check_switch(EARTH_SURFACE_K, &upper);
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let dry = PartialPressures { h2o: 0.0, ..gases }.molar_mass();
    let floor = MANABE_WETHERALD_FLOOR * dry / H2O_MOLAR_MASS;
    // Without a profile, the level under the switch holds the humidity law.
    let law = column_under(EARTH_SURFACE_K, None)[switch - 1].water;
    let column = column_under(EARTH_SURFACE_K, Some(&upper));
    let rule = |l: &UpperLevel| floor.min(vapour_saturation_bar(l.t).min(l.p) / l.p);
    let (under, at) = (&column[switch - 1], &column[switch]);
    assert!(
        law < floor && rule(under) == floor,
        "law {law}, floor {floor}"
    );
    for level in [under, at] {
        assert!(
            (level.water / rule(level) - 1.0).abs() < LEVEL_SHARE,
            "{} bar: {} against {}",
            level.p,
            level.water,
            rule(level)
        );
    }
}

/// Definition: how much warmer, K, the second profile is at
/// [`MOVED_BAR`].
const MOVED_K: f64 = 1.0;

#[test]
fn a_column_under_another_profile_is_not_remembered() {
    let (first, second) = (pocket_profile(), moved_pocket_profile(MOVED_K));
    let mut cache = ColumnCache::default();
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let mut olr = |upper: &UpperProfile| {
        outgoing_longwave(
            &gases,
            NO_OZONE,
            Kelvin(EARTH_SURFACE_K),
            earth_skin(),
            EARTH,
            Profile::CLIMATE,
            Some(upper),
            &mut cache,
        )
        .0
    };
    let (a, b) = (olr(&first), olr(&second));
    assert_ne!(a, b);
}

/// Earth's measured air at `co2_ppm` of its dry air, with the vapour of
/// a surface at `surface_k` ([`surface_vapour`] of an ocean).
fn earth_at(co2_ppm: f64, surface_k: f64) -> PartialPressures {
    PartialPressures {
        co2: co2_ppm * PER_MILLION * EARTH_PRESSURE_BAR,
        ..moist(EARTH_MEASURED_AIR, surface_k)
    }
}

/// [`earth_at`] 280 ppm and 288 K with CERES's methane ([`CERES_CH4_PPB`]
/// of its dry air): the CERES test's air, which [`earth_clear`] gives
/// CERES's N₂O too.
pub(super) fn ceres_air() -> PartialPressures {
    PartialPressures {
        ch4: CERES_CH4_PPB * 1e-9 * EARTH_PRESSURE_BAR,
        ..earth_at(PREINDUSTRIAL_PPM, EARTH_SURFACE_K)
    }
}

/// The clear-sky outgoing radiation, W/m², of `gases` with the ozone
/// column `ozone` and `n2o_ppb` of N₂O in its dry air over Earth's 288 K
/// surface, under Earth's skin, on Earth's gravity: [`outgoing_longwave`]'s
/// column, with the N₂O no air of the model holds yet.
fn earth_clear(gases: &PartialPressures, ozone: DobsonUnit, n2o_ppb: f64) -> f64 {
    let mut scratch = Scratch::new();
    with_column(
        gases,
        EARTH_SURFACE_K,
        earth_skin().0,
        EARTH.0,
        Profile::CLEAR,
        None,
        |c| radiate(&c.with_ozone(ozone).with_n2o(n2o_ppb * 1e-9), &mut scratch),
    )
    .expect("Earth's column")
    .iter()
    .sum()
}

#[test]
fn earths_test_column_is_the_climates_without_n2o() {
    // `earth_clear` stands for `outgoing_longwave` (the climate's path)
    // but for its N₂O: without N₂O the two are the same bits.
    let air = ceres_air();
    let climate = outgoing_longwave(
        &air,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        earth_skin(),
        EARTH,
        Profile::CLEAR,
        None,
        &mut ColumnCache::default(),
    );
    assert_eq!(earth_clear(&air, EARTH_OZONE_COLUMN, 0.0), climate.0);
}

#[test]
fn earths_ozone_takes_what_the_sources_find() {
    // Issue #704: Earth's 300 DU laid out as the column lays it
    // (calibration 5 of `docs/science/ozone.md`), removed from the CERES
    // test's air, clear.
    let air = ceres_air();
    let taken = earth_clear(&air, NO_OZONE, CERES_N2O_PPB)
        - earth_clear(&air, EARTH_OZONE_COLUMN, CERES_N2O_PPB);
    let (low, high) = OZONE_W_M2;
    println!("Earth's ozone takes {taken:.3} W/m², the sources {low:.3} to {high}");
    assert!(
        (low..=high).contains(&taken),
        "{taken} against {low} to {high}"
    );
}

#[test]
fn earths_methane_takes_what_line_by_line_codes_find() {
    // Issue #704: CERES's methane removed from the CERES test's air, with
    // Earth's ozone and CERES's N₂O (whose band overlaps methane's, as in
    // the line-by-line codes' air), clear.
    let air = ceres_air();
    let without = PartialPressures { ch4: 0.0, ..air };
    let taken = earth_clear(&without, EARTH_OZONE_COLUMN, CERES_N2O_PPB)
        - earth_clear(&air, EARTH_OZONE_COLUMN, CERES_N2O_PPB);
    let error = super::rfmip_tests::rrtmgp_error(
        super::rfmip_tests::RRTMGP_W_M2,
        super::rfmip_tests::LINE_BY_LINE_W_M2,
    );
    let (low, high) = METHANE_LINE_BY_LINE_W_M2;
    let (low, high) = (low * (1.0 - error), high * (1.0 + error));
    println!("Earth's methane takes {taken:.3} W/m², line by line {low:.3} to {high:.3}");
    assert!(
        (low..=high).contains(&taken),
        "{taken} against {low} to {high}"
    );
}

/// The skin of Earth: [`skin_temperature`] (`2^-¼` of it) of the
/// effective temperature of CERES's all-sky outgoing radiation,
/// `(240.1 / σ)^¼` = 255.09 K: 214.51 K, the skin the test columns use.
pub(super) fn earth_skin() -> Kelvin {
    skin((CERES_ALL_SKY_W_M2 / STEFAN_BOLTZMANN).powf(0.25))
}

/// Definition: every pair of [`spectrum::PAIRS`], as the bits of
/// [`spectrum::PAIRS_LEFT_OUT`].
const ALL_PAIRS: u8 = u8::MAX >> (u8::BITS as usize - spectrum::PAIR_COUNT);

/// The bits of [`spectrum::PAIRS_LEFT_OUT`] of the pairs made only of
/// `gases`.
fn pairs_of(gases: &[spectrum::Partner]) -> u8 {
    spectrum::PAIRS
        .iter()
        .enumerate()
        .filter(|(_, p)| gases.contains(&p.gases.0) && gases.contains(&p.gases.1))
        .fold(0, |bits, (i, _)| bits | (1 << i))
}

/// Restores [`spectrum::PAIRS_LEFT_OUT`] to none when dropped, so that a
/// panic inside [`without_pairs`] leaves no pair out for the next test on
/// the thread.
struct PairsBack;

impl Drop for PairsBack {
    fn drop(&mut self) {
        spectrum::PAIRS_LEFT_OUT.with(|left| left.set(0));
    }
}

/// `f`, with the pairs of `bits` left out of the spectrum on this thread
/// ([`spectrum::PAIRS_LEFT_OUT`]); `f` takes a fresh cache.
fn without_pairs<R>(bits: u8, f: impl FnOnce() -> R) -> R {
    spectrum::PAIRS_LEFT_OUT.with(|left| left.set(bits));
    let _back = PairsBack;
    f()
}

/// What the pairs of `bits` take from the clear-sky outgoing radiation,
/// W/m², of `gases` over a surface at `surface_k` under Earth's skin, on
/// Earth's gravity: the radiation with them left out less with them in.
fn pairs_take(bits: u8, gases: &PartialPressures, surface_k: f64) -> f64 {
    let clear = || {
        olr(
            gases,
            surface_k,
            earth_skin(),
            EARTH,
            Profile::CLEAR,
            &mut ColumnCache::default(),
        )
    };
    without_pairs(bits, clear) - clear()
}

#[test]
fn earths_nitrogen_and_oxygen_pairs_take_what_line_by_line_codes_find() {
    // Study 36: N₂'s and O₂'s pairs (N₂–N₂, O₂–O₂, O₂–N₂) on Earth's
    // measured air at 288 K and 280 ppm, clear, against the two
    // line-by-line sources, with the excess of issue #718 named: the
    // column takes about 0.4 W/m² where the sources give 0.25 to 0.28.
    use spectrum::Partner::{N2, O2};
    let taken = pairs_take(
        pairs_of(&[N2, O2]),
        &earth_at(PREINDUSTRIAL_PPM, EARTH_SURFACE_K),
        EARTH_SURFACE_K,
    );
    let (low, high) = PAIRS_LINE_BY_LINE_W_M2;
    println!(
        "Earth's N₂ and O₂ pairs take {taken:.3} W/m², line by line {low:.3} to {high:.3} \
         (+{PAIRS_EXCESS_W_M2} of issue #718)"
    );
    assert!(
        (low..=high + PAIRS_EXCESS_W_M2).contains(&taken),
        "{taken} W/m² against {low} to {high} + {PAIRS_EXCESS_W_M2}"
    );
}

#[test]
fn an_air_of_nitrogen_and_oxygen_alone_loses_what_hopfner_finds() {
    // Plausibility (Höpfner et al. 2012, §3): Earth's N₂ and O₂ alone,
    // no water, no CO₂, over 288 K, clear; their pairs' removal.
    use spectrum::Partner::{N2, O2};
    let taken = pairs_take(pairs_of(&[N2, O2]), &EARTH_MEASURED_AIR, EARTH_SURFACE_K);
    println!("N₂ and O₂ alone: their pairs take {taken:.3} W/m², Höpfner {PAIRS_ALONE_W_M2}");
    assert!(
        (taken / PAIRS_ALONE_W_M2 - 1.0).abs() <= PAIRS_ALONE_SHARE,
        "{taken} W/m² against {PAIRS_ALONE_W_M2} ± {PAIRS_ALONE_SHARE:.2}"
    );
}

/// The rises of the outgoing radiation `olr_at(surface_k)`, W/m², over
/// steps of [`SMOOTH_STEP_K`] across `(from, to)`.
fn rises_over((from, to): (f64, f64), mut olr_at: impl FnMut(f64) -> f64) -> Vec<f64> {
    let step = SMOOTH_STEP_K;
    let n = ((to - from) / step).round() as usize;
    let olrs: Vec<f64> = (0..=n).map(|i| olr_at(from + i as f64 * step)).collect();
    olrs.windows(2).map(|w| w[1] - w[0]).collect()
}

/// The most a rise of `rises` changes over the next, as a share of the
/// larger.
fn most_change(rises: &[f64]) -> f64 {
    rises
        .windows(2)
        .map(|w| (w[1] - w[0]).abs() / w[0].abs().max(w[1].abs()))
        .fold(0.0, f64::max)
}

/// The rises of the column's outgoing radiation, W/m², over steps of
/// [`SMOOTH_STEP_K`] across [`SMOOTH_RANGE_K`].
fn rises(profile: Profile, cache: &mut ColumnCache) -> Vec<f64> {
    rises_over(SMOOTH_RANGE_K, |t| {
        olr(
            &earth_at(PREINDUSTRIAL_PPM, t),
            t,
            earth_skin(),
            EARTH,
            profile,
            cache,
        )
    })
}

#[test]
fn earths_column_is_smooth_in_its_surface() {
    // The outgoing radiation rises with the surface (Koll & Cronin 2018,
    // doi:10.1073/pnas.1809868115) and, smooth in it, by about as much
    // over each step as over the next: a step of the moist adiabat whose
    // latent heat switches phase inside its span (study 32) makes the
    // rise jump where the surface moves that span across 273.16 K.
    let share = SMOOTH_RISE_CHANGE;
    let cache = &mut ColumnCache::default();
    for profile in [Profile::CLEAR, Profile::CLIMATE] {
        let rises = rises(profile, cache);
        let worst = most_change(&rises);
        println!("{profile:?}: rises {rises:.3?}, most change {worst:.4}");
        assert!(
            rises.iter().all(|&r| r > 0.0),
            "{profile:?} falls: {rises:?}"
        );
        assert!(worst <= share, "{profile:?}: a rise changes by {worst:.3}");
    }
}

/// Definition: a dry air of 12.5 bar of CO₂ over 0.75 bar of nitrogen,
/// whose CO₂ saturates at about 239 K at the surface (its saturation curve,
/// [`co2_saturation_bar`]): a cold, CO₂-rich air whose column condenses
/// CO₂ from the surface, or from just above it, up across CO₂'s triple
/// point (216.592 K) to its skin, as a methane Earth's collapsed climate
/// past its outer edge does (#703, measured at 1.272 AU).
const CO2_RICH_AIR: PartialPressures = PartialPressures {
    n2: 0.75,
    co2: 12.5,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the surface temperatures, K, over which the smoothness test
/// sweeps [`CO2_RICH_AIR`]'s column, 232 to 239 K: colder than its
/// surface's CO₂ saturation (about 239.4 K), so that the column condenses
/// from the surface up, and the level where it crosses CO₂'s triple point
/// sweeping two of its layers. Past the saturation the column's outgoing
/// radiation flattens (rises of a few mW/m² per step), whose share of
/// change the test cannot read.
const CO2_SMOOTH_RANGE_K: (f64, f64) = (232.0, 239.0);

/// Definition: the skin of [`CO2_RICH_AIR`]'s column, 190 K, below CO₂'s
/// triple point, so that its CO₂ pseudo-adiabat crosses it (the methane
/// Earth of #703 at 1.272 AU had a skin of 190.68 K).
const CO2_RICH_SKIN: Kelvin = Kelvin(190.0);

#[test]
fn a_co2_column_is_smooth_across_its_triple_point() {
    // CO₂'s latent heat jumps by fusion's at its triple point (sublimation
    // below, vaporisation above): a step of its pseudo-adiabat that takes
    // the phase of its midpoint for its whole span shifts the column above
    // by about 1 K, and its outgoing radiation by about 1.3 W/m², where the
    // surface moves that midpoint across 216.592 K (#703's methane Earth,
    // whose collapse stopped on the jump). The bound is the water column's
    // ([`SMOOTH_RISE_CHANGE`]).
    let cache = &mut ColumnCache::default();
    for profile in [Profile::CLEAR, Profile::CLIMATE] {
        let rises = rises_over(CO2_SMOOTH_RANGE_K, |t| {
            olr(&CO2_RICH_AIR, t, CO2_RICH_SKIN, EARTH, profile, cache)
        });
        let worst = most_change(&rises);
        println!("{profile:?}: rises {rises:.3?}, most change {worst:.4}");
        assert!(
            rises.iter().all(|&r| r > 0.0),
            "{profile:?} falls: {rises:?}"
        );
        assert!(
            worst <= SMOOTH_RISE_CHANGE,
            "{profile:?}: a rise changes by {worst:.3}"
        );
    }
}

/// Definition: the substeps of the reference integration of one step of
/// CO₂'s pseudo-adiabat, 2000: each spans 1/2000 of the step, so that the
/// one that crosses the triple point errs by under a thousandth of the
/// jump a whole step makes.
const CO2_STEP_SUBSTEPS: usize = 2000;

/// Calibration: how far, K, one step of CO₂'s pseudo-adiabat across its
/// triple point may land from the same step cut into
/// [`CO2_STEP_SUBSTEPS`], 0.01 K. It bounds the model's own numerics: no
/// published tolerance on the step of a pseudo-adiabat was found in the
/// sources read (Kasting 1991 and Kopparapu et al. 2013 give the slope,
/// not its integration; no dedicated search was made), so the bound is
/// placed between two measured ends: split at the triple point, a step of a
/// twentieth of a decade from 216.8 to 218 K misses by 1.0e-3 to
/// 3.4e-3 K (3.5e-4 K for a step that does not cross it, at 222 and
/// 226 K); taken over the phase of each of its points, as before the
/// split, by 0.08 to 0.45 K. 0.01 K sits a factor 3 above the first and
/// 8 under the second.
const CO2_STEP_TOLERANCE_K: f64 = 0.01;

#[test]
fn a_co2_step_across_its_triple_point_takes_each_phase_on_its_part() {
    // One step of CO₂'s pseudo-adiabat that crosses its triple point
    // agrees with the same step cut into many, each over the condensate
    // stable where it starts: liquid down to 216.592 K, frost below.
    // Before the split, the step took the phase of each point it read
    // for its whole span, and missed by up to 0.45 K.
    let air = DryAir::of(&CO2_RICH_AIR);
    let h = std::f64::consts::LN_10 / 20.0;
    for start in [216.8, 217.2, 217.6, 218.0] {
        let p = co2_saturation_bar(start) / CO2_RICH_AIR.co2 * CO2_RICH_AIR.total();
        let one = co2_step(&air, start, p, h);
        let (mut t, mut from) = (start, p);
        let small = h / CO2_STEP_SUBSTEPS as f64;
        for _ in 0..CO2_STEP_SUBSTEPS {
            t = co2_step(&air, t, from, small);
            from *= (-small).exp();
        }
        println!("{start} K: one step {one:.5} K, {CO2_STEP_SUBSTEPS} steps {t:.5} K");
        assert!(
            one < CO2_TRIPLE_TEMPERATURE,
            "{start} K: the step ends at {one} K"
        );
        assert!(
            (one - t).abs() < CO2_STEP_TOLERANCE_K,
            "{start} K: {one} against {t}"
        );
    }
}

/// Source: Earth's longwave cloud effect against the clear sky of the
/// same air without its clouds, the one a column computes: 25.7 W/m²
/// (Loeb et al. 2020, *J. Climate* 33, 61, doi:10.1175/JCLI-D-19-0381.1,
/// Table 3, as `docs/science/radiative-transfer.md` reads it). Against
/// the cloud-free scenes it is [`CERES_CLEAR_SKY_W_M2`] less
/// [`CERES_ALL_SKY_W_M2`], 28.0 W/m².
const TOTAL_REGION_CLOUD_EFFECT_W_M2: f64 = 25.7;

/// Definition: the most passes [`ceres_settled_profile`] takes before it
/// fails, a guard with no source so that a column that never settles
/// fails the test instead of looping; Earth's settles in 4.
const CERES_SETTLE_PASSES: usize = 8;

/// The upper profile of the column of `air` over Earth's 288 K surface,
/// held there, settled under its own light (issue #916): from the column
/// held at CERES's skin ([`skin_profile`]), each pass lights the profile
/// as the climate does ([`upper_shortwave`]: the table's Sun at Earth's
/// mean flux, the climate's ground, the cover law's clouds, no deck) and
/// solves the equilibrium at the held surface from it (the held solve of
/// the free surface's search, `rce_free::solve_held`), until a pass after
/// the first takes no step: the profile is then the equilibrium of its own
/// light and its own water.
fn ceres_settled_profile(air: &PartialPressures) -> UpperProfile {
    use crate::constants::SOLAR_EFFECTIVE_TEMPERATURE;
    use crate::radiation::albedo::{Underneath, tests::earth_cover_ground, upper_shortwave};
    use crate::radiation::clouds::cloud_cover;
    use crate::radiation::rce::{Heating, MAX_ITERATIONS};
    use crate::radiation::rce_free::solve_held;
    use crate::radiation::starlight::SOLAR_METALLICITY;
    use crate::radiation::test_points::EARTH_INCOMING_W_M2;
    use crate::units::{Dex, Fraction};
    let surface = Kelvin(EARTH_SURFACE_K);
    let under = Underneath {
        ground: earth_cover_ground(),
        clouds: cloud_cover(surface, Bar(air.h2o)),
        deck: Fraction::new(0.0).expect("a fraction"),
    };
    let mut current = skin_profile(air, surface, earth_skin(), EARTH, Profile::CLIMATE)
        .expect("Earth's skin profile");
    for pass in 1..=CERES_SETTLE_PASSES {
        let light = upper_shortwave(
            air,
            EARTH_OZONE_COLUMN,
            surface,
            EARTH,
            SOLAR_EFFECTIVE_TEMPERATURE,
            Dex(SOLAR_METALLICITY),
            under,
            &current,
        );
        let heating = Heating {
            pressure_bar: light.pressure_bar,
            absorbed_w_m2: light
                .absorbed
                .iter()
                .map(|a| a * EARTH_INCOMING_W_M2)
                .collect(),
        };
        let start = (pass > 1).then_some(&current);
        let (solved, next) = solve_held(
            air,
            EARTH_OZONE_COLUMN,
            surface,
            earth_skin(),
            EARTH,
            &heating,
            start,
            Profile::CLIMATE,
            MAX_ITERATIONS,
        )
        .expect("Earth's equilibrium");
        current = next;
        if pass > 1 && solved.iterations == 0 {
            return current;
        }
    }
    panic!("Earth's column did not settle in {CERES_SETTLE_PASSES} passes");
}

#[test]
fn earths_clouds_take_what_ceres_measures() {
    // Issues #705 and #916: the clouds' longwave effect of the column of
    // CERES's years (Earth's measured air at 288 K, 389 ppm, CERES's
    // methane and N₂O, 300 DU, under CERES's skin) under its settled
    // upper atmosphere ([`ceres_settled_profile`]), the clear sky less
    // the all-sky, between CERES's two clear skies. `CLOUD_EMISSIVITY` is
    // fitted on the lower one, so this holds the fit.
    let air = PartialPressures {
        ch4: CERES_CH4_PPB * 1e-9 * EARTH_PRESSURE_BAR,
        ..earth_at(CERES_CO2_PPM, EARTH_SURFACE_K)
    };
    let upper = ceres_settled_profile(&air);
    let ((tropopause, tropopause_k), (cold, cold_k)) = (upper.tropopause(), upper.cold_point());
    println!(
        "Settled: tropopause {:.4} bar, {:.2} K; cold point {:.4} bar, {:.2} K",
        tropopause.0, tropopause_k.0, cold.0, cold_k.0
    );
    let sky = |profile: Profile| -> f64 {
        let mut scratch = Scratch::new();
        with_column(
            &air,
            EARTH_SURFACE_K,
            earth_skin().0,
            EARTH.0,
            profile,
            Some(&upper),
            |c| {
                let column = c.with_ozone(EARTH_OZONE_COLUMN);
                radiate(&column.with_n2o(CERES_N2O_PPB * 1e-9), &mut scratch)
            },
        )
        .expect("Earth's column")
        .iter()
        .sum()
    };
    let (clear, all) = (sky(Profile::CLEAR), sky(Profile::CLIMATE));
    let effect = clear - all;
    println!("Clear sky {clear:.3} W/m², all sky {all:.3} W/m²");
    let high = CERES_CLEAR_SKY_W_M2 - CERES_ALL_SKY_W_M2;
    println!(
        "Earth's clouds take {effect:.3} W/m², CERES {TOTAL_REGION_CLOUD_EFFECT_W_M2} to {high:.1}"
    );
    assert!(
        (TOTAL_REGION_CLOUD_EFFECT_W_M2..=high).contains(&effect),
        "{effect}"
    );
}

/// Definition: the surface temperatures, K, of the nitrogen world's three
/// states that study 38 checked its column on (`docs/science/nitrogen-phases.md`):
/// its frost at 59.25 K, its melting frost at 62.75 K and its liquid at
/// 64.4 K, each under the N₂ its ground leaves in the air.
const NITROGEN_STATES_K: [f64; 3] = [59.25, 62.75, 64.4];

/// Calibration: how far, K, the column over a saturated N₂ frost may
/// stray from N₂'s saturation temperature at each level's pressure,
/// 0.002 K. It bounds the model's own numerics (a midpoint step every
/// twentieth of a decade, [`LEVELS_PER_DECADE`]): measured 4.5e-4 to
/// 5.5e-4 K on [`NITROGEN_STATES_K`]'s frost grounds, against 10.7 to
/// 11.1 K one e-fold of pressure up on the dry adiabat the column drew
/// before (issue #741). Over a liquid ground the column crosses the
/// triple point, and the frost's curve sits 0.27 % over the liquid's
/// there: the test adds that join, carried up as a temperature.
const NITROGEN_PROFILE_TOLERANCE_K: f64 = 0.002;

/// Source: study 38's line-by-line sum (HITRAN's N₂–N₂ pairs, diffusivity
/// 1.66) of the outgoing radiation of a pure N₂ air along its saturation
/// curve over [`NITROGEN_STATES_K`], as a share of `σ T⁴`: 0.9818, 0.9503
/// and 0.9290 (`docs/science/nitrogen-phases.md`, "The profile is not";
/// Wiki study 38, finding 5). An integration independent of the column's.
const NITROGEN_SATURATED_OLR_SHARES: [f64; 3] = [0.9818, 0.9503, 0.9290];

/// Calibration: how far, as a share, the column's outgoing radiation may
/// fall from [`NITROGEN_SATURATED_OLR_SHARES`], 1.5 %. Fitted against the
/// same study's check of its sum on the dry adiabat the column drew
/// before (0.9424, 0.8607 and 0.8407 against the model's 0.9432, 0.8705
/// and 0.8417): the two integrations agreed within 0.08 to 1.1 % there,
/// and 1.5 % sits over that spread while the dry adiabat's own shares lie
/// 3.9 to 9.4 % under the saturated ones. No published tolerance found.
const NITROGEN_OLR_TOLERANCE: f64 = 0.015;

/// The temperature, K, at which N₂'s saturation pressure is `p_bar`
/// ([`nitrogen_saturation_bar`]), by bisection between 20 K and N₂'s
/// critical point.
fn nitrogen_saturation_k(p_bar: f64) -> f64 {
    let (mut cold, mut warm) = (20.0, NITROGEN_CRITICAL_TEMPERATURE.0);
    while warm - cold > 1e-9 {
        let mid = 0.5 * (cold + warm);
        if nitrogen_saturation_bar(mid) < p_bar {
            cold = mid;
        } else {
            warm = mid;
        }
    }
    0.5 * (cold + warm)
}

/// A pure N₂ air at its saturation over a ground at `surface_k`, as the
/// climate's `condense` leaves it.
fn saturated_nitrogen(surface_k: f64) -> PartialPressures {
    PartialPressures {
        n2: nitrogen_saturation_bar(surface_k),
        ..PartialPressures::default()
    }
}

#[test]
fn a_saturated_nitrogen_column_follows_its_saturation_curve() {
    // An air of pure N₂ in equilibrium with its frost or its liquid
    // condenses as it rises, and its latent heat holds it on its
    // saturation curve, `d T / d ln p = R T² / L` (Pierrehumbert 2010,
    // §2.7): every level sits at N₂'s saturation temperature at its
    // pressure (study 38's implementation outline). The column drew the
    // dry adiabat before (issue #741), 11 K colder one e-fold up. Its
    // outgoing radiation meets study 38's line-by-line sum along the
    // saturation curve.
    let cache = &mut ColumnCache::default();
    for (surface_k, expected) in NITROGEN_STATES_K
        .into_iter()
        .zip(NITROGEN_SATURATED_OLR_SHARES)
    {
        let gases = saturated_nitrogen(surface_k);
        let surface_bar = gases.n2;
        let (temperatures, step) =
            with_column(&gases, surface_k, 0.0, TITAN.0, Profile::CLEAR, None, |c| {
                (c.temperature.to_vec(), c.step)
            })
            .expect("an air");
        // Over a liquid ground, the join of the two curves at the triple
        // point, carried up as a temperature (`R T² / L` over the frost).
        let triple = NITROGEN_TRIPLE_TEMPERATURE.0;
        let join = if surface_k > triple {
            let ln_join = (nitrogen_saturation_bar_over(triple, Condensate::Ice)
                / nitrogen_saturation_bar_over(triple, Condensate::Liquid))
            .ln();
            ln_join * MOLAR_GAS_CONSTANT * triple * triple
                / nitrogen_latent_j_mol_over(triple, Condensate::Ice)
        } else {
            0.0
        };
        let bound = NITROGEN_PROFILE_TOLERANCE_K + join;
        // The levels under the top, whose step is the grid's.
        let mut worst: f64 = 0.0;
        for (i, &t) in temperatures[..temperatures.len() - 1].iter().enumerate() {
            let p = surface_bar * (-(i as f64) * step).exp();
            worst = worst.max((t - nitrogen_saturation_k(p)).abs());
        }
        let olr = olr(
            &gases,
            surface_k,
            Kelvin(0.0),
            TITAN,
            Profile::CLIMATE,
            cache,
        );
        let measured = olr / (STEFAN_BOLTZMANN * surface_k.powi(4));
        let up = nitrogen_saturation_k(surface_bar / std::f64::consts::E);
        let dry =
            surface_k * (-MOLAR_GAS_CONSTANT / molar_heat_capacity(HeatGas::N2, surface_k)).exp();
        println!(
            "{surface_k} K, {surface_bar:.5} bar: off its curve by {worst:.5} K (bound {bound:.5}); \
             one e-fold up {up:.3} K (dry adiabat {dry:.3} K); OLR {measured:.4} of σT⁴ \
             against {expected}"
        );
        assert!(worst <= bound, "{surface_k} K: {worst} K off its curve");
        assert!(
            (measured / expected - 1.0).abs() <= NITROGEN_OLR_TOLERANCE,
            "{surface_k} K: OLR {measured} of σT⁴ against {expected}"
        );
    }
}

/// Definition: the surface temperatures, K, over which the smoothness test
/// sweeps a saturated N₂ air ([`saturated_nitrogen`]), 63.5 to 66 K. The
/// ground stays over N₂'s liquid, above its triple point (63.14 K), and
/// the column, cooling as it rises, crosses 63.14 K going up: in its
/// first layer at 63.5 K, in its fourth at 66 K. The range starts above
/// the triple point because a ground under it reads the frost's curve,
/// and the air's own pressure would step by the 0.27 % join of the two
/// curves.
const NITROGEN_SMOOTH_RANGE_K: (f64, f64) = (63.5, 66.0);

/// Calibration: the most a rise of a saturated N₂ column's outgoing
/// radiation over [`NITROGEN_SMOOTH_RANGE_K`] may change over the next, as
/// a share of the larger, 1 %. The water column's bound
/// ([`SMOOTH_RISE_CHANGE`], 10 %) does not see N₂'s jump: its fusion
/// heat is 8 % of its sublimation heat and its column sends out about
/// 1 W/m², so a step taken over the phase of each point it reads changes a
/// rise by 6.3 % (measured, the rises 0.0102 to 0.0109 W/m² per 0.25 K),
/// and the split step by 0.26 %. No source gives a number; 1 % sits a
/// factor 3.8 above the second and 6.3 under the first.
const NITROGEN_SMOOTH_RISE_CHANGE: f64 = 0.01;

#[test]
fn a_nitrogen_column_is_smooth_across_its_triple_point() {
    // N₂'s latent heat jumps by fusion's at its triple point, 0.54 kJ/mol
    // between its two curves: a step of its pseudo-adiabat that takes the
    // phase of a point it reads for its whole span shifts the column above
    // where the surface moves that point across 63.14 K, as CO₂'s did.
    // Without water, the climate's sky and the clear one agree.
    let cache = &mut ColumnCache::default();
    for profile in [Profile::CLEAR, Profile::CLIMATE] {
        let rises = rises_over(NITROGEN_SMOOTH_RANGE_K, |t| {
            olr(
                &saturated_nitrogen(t),
                t,
                Kelvin(0.0),
                TITAN,
                profile,
                cache,
            )
        });
        let worst = most_change(&rises);
        println!("{profile:?}: rises {rises:.4?}, most change {worst:.4}");
        assert!(
            rises.iter().all(|&r| r > 0.0),
            "{profile:?} falls: {rises:?}"
        );
        assert!(
            worst <= NITROGEN_SMOOTH_RISE_CHANGE,
            "{profile:?}: a rise changes by {worst:.4}"
        );
    }
}

/// Definition: the substeps of the reference integration of one step of
/// N₂'s pseudo-adiabat, 2000, as CO₂'s ([`CO2_STEP_SUBSTEPS`]).
const N2_STEP_SUBSTEPS: usize = 2000;

/// Calibration: how far, K, one step of N₂'s pseudo-adiabat across its
/// triple point may land from the same step cut into
/// [`N2_STEP_SUBSTEPS`], 0.001 K, placed between two measured ends as
/// CO₂'s ([`CO2_STEP_TOLERANCE_K`], no published tolerance found): split
/// at the triple point, a step of a twentieth of a decade from 63.3 to
/// 63.6 K on a pure N₂ air misses by 8.8e-5 to 1.3e-4 K (5e-5 K for a
/// step that does not cross it, at 65 and 66 K); taken over the phase of
/// each point it reads, by 0.013 to 0.022 K. 0.001 K sits a factor 8
/// above the first and 13 under the second.
const N2_STEP_TOLERANCE_K: f64 = 0.001;

#[test]
fn a_nitrogen_step_across_its_triple_point_takes_each_phase_on_its_part() {
    // One step of N₂'s pseudo-adiabat that crosses its triple point
    // agrees with the same step cut into many, each over the condensate
    // stable where it starts: liquid down to 63.14 K, frost below.
    let air = DryAir::of(&saturated_nitrogen(64.0));
    let h = std::f64::consts::LN_10 / LEVELS_PER_DECADE;
    for start in [63.3, 63.4, 63.5, 63.6] {
        let p = nitrogen_saturation_bar(start);
        let one = n2_step(&air, start, p, h);
        let (mut t, mut from) = (start, p);
        let small = h / N2_STEP_SUBSTEPS as f64;
        for _ in 0..N2_STEP_SUBSTEPS {
            t = n2_step(&air, t, from, small);
            from *= (-small).exp();
        }
        println!("{start} K: one step {one:.6} K, {N2_STEP_SUBSTEPS} steps {t:.6} K");
        assert!(
            one < NITROGEN_TRIPLE_TEMPERATURE.0,
            "{start} K: the step ends at {one} K"
        );
        assert!(
            (one - t).abs() < N2_STEP_TOLERANCE_K,
            "{start} K: {one} against {t}"
        );
    }
}

/// Source: the pressure, bar, at which Titan's methane reaches
/// saturation, 1.0 bar: its mixing ratio is uniform from the ground up to
/// about 7 km, where the relative humidity reaches 100 % (Niemann et al.
/// 2010, *J. Geophys. Res.* 115, E12006, doi:10.1029/2010JE003659, §4.1),
/// and Huygens's HASI profile is at 1.0 bar and 85.82 K at 7.52 km, where
/// 5.65 % of methane meets `methane_saturation_bar` (study 39,
/// `docs/science/nitrogen-phases.md`, "Titan's column against Huygens").
const TITAN_METHANE_ONSET_BAR: f64 = 1.0;

/// Calibration: how far, bar, the column's first level saturated in
/// methane may sit from [`TITAN_METHANE_ONSET_BAR`], 0.13 bar: one step
/// of the climate's grid at 1 bar, `1 bar × (10^(1/20) − 1)` = 0.122 bar
/// at [`LEVELS_PER_DECADE`], rounded up, since the onset is read at the
/// first level past it (the user's decision of 2026-12-19, Wiki study
/// 91). Measured on the sourced Titan over its 93.65 K ground: 1.0386 bar
/// and 85.790 K, the level under it (1.1653 bar) at 0.869 of saturation.
/// No published tolerance found.
const TITAN_METHANE_ONSET_TOLERANCE_BAR: f64 = 0.13;

/// Definition: the relative rounding of a level's methane against the
/// share the column gives it, 1e-12.
const METHANE_SHARE_ROUNDING: f64 = 1e-12;

#[test]
fn titans_methane_holds_its_ground_share_up_to_its_saturation() {
    // Issue #744: the column held the cold trap's mixing ratio at every
    // level, 2.03 %, 36 % of Titan's measured methane low down. Its methane
    // is now its parcel's: the ground's 5.65 % (Niemann et al. 2010)
    // up to where the air saturates, near 1 bar, then what saturation
    // leaves, never more (no supersaturation: Firanescu et al. 2011,
    // 100 ± 6 % up to about 20 km), up to the cold trap where the air
    // reaches the skin; every level above keeps the share it had there,
    // the skin's saturation over the trap's pressure, which lies between
    // the pressures of the two levels round it (#1451).
    let skin_k = skin(TITAN_EFFECTIVE_K).0;
    let (levels, temperatures) = with_column(
        &TITAN_SURFACE_AIR,
        TITAN_SURFACE_K,
        skin_k,
        TITAN.0,
        Profile::CLIMATE,
        None,
        |c| (c.levels.to_vec(), c.temperature.to_vec()),
    )
    .expect("an air");
    assert_eq!(levels[0].ch4, TITAN_SURFACE_AIR.ch4);
    let total = TITAN_SURFACE_AIR.total();
    let ground = TITAN_SURFACE_AIR.ch4 / total;
    let mut trapped = None;
    let mut onset = None;
    let mut below_bar = None;
    for (level, &t) in levels.iter().zip(&temperatures) {
        let p = level.total();
        let saturation = methane_saturation_bar(t);
        let humidity = level.ch4 / saturation;
        if t > skin_k {
            assert!(
                humidity <= 1.0 + METHANE_SHARE_ROUNDING,
                "{p} bar, {t} K: {humidity} of saturation"
            );
            let expected = (ground * p).min(saturation);
            assert!(
                (level.ch4 / expected - 1.0).abs() <= METHANE_SHARE_ROUNDING,
                "{p} bar, {t} K: {} bar against {expected}",
                level.ch4
            );
            below_bar = Some(p);
        } else if let Some(under) = below_bar.take() {
            let share = level.ch4 / p;
            let at_skin = methane_saturation_bar(skin_k);
            assert!(
                share >= at_skin / under * (1.0 - METHANE_SHARE_ROUNDING)
                    && share <= at_skin / p * (1.0 + METHANE_SHARE_ROUNDING),
                "{p} bar: {share} against the skin's saturation over {under} to {p} bar"
            );
            trapped = Some(share);
        } else {
            let kept = trapped.expect("a level at the trap");
            assert!(
                (level.ch4 / (kept * p) - 1.0).abs() <= METHANE_SHARE_ROUNDING,
                "{p} bar, {t} K: {} bar against {}",
                level.ch4,
                kept * p
            );
        }
        if onset.is_none() && ground * p > saturation {
            onset = Some((p, t));
        }
        let n2 = level.n2 / nitrogen_saturation_bar(t);
        println!(
            "{p:.4} bar, {t:.3} K: CH4 {:.4} % ({humidity:.3} of saturation), N2 {n2:.3} of \
             saturation",
            100.0 * level.ch4 / p
        );
    }
    let (onset_bar, onset_k) = onset.expect("Titan's methane saturates");
    println!("Methane saturates from {onset_bar:.4} bar, {onset_k:.3} K");
    assert!(
        (onset_bar - TITAN_METHANE_ONSET_BAR).abs() <= TITAN_METHANE_ONSET_TOLERANCE_BAR,
        "{onset_bar} bar against {TITAN_METHANE_ONSET_BAR}"
    );
}

/// Source: Titan's cold point, bar and K: the minimum of HASI's profile
/// (Fulchignoni et al. 2005; Wiki study 39).
const TITAN_COLD_POINT: (f64, f64) = (0.0934, 70.33);

/// Definition: the pressures, bar, between which the test's profile of
/// Titan holds a stable pocket ([`POCKET_K`]), between its tropopause
/// and the higher pressure of its methane's onset
/// ([`TITAN_METHANE_ONSET_BAR`]).
const TITAN_POCKET_BAR: (f64, f64) = (0.6, 0.8);

/// Definition: the tropopause, bar, of the test's profile of Titan.
const TITAN_TEST_TROPOPAUSE_BAR: f64 = 0.3;

#[test]
fn titans_methane_keeps_its_least_share_under_an_upper_profile() {
    // Under the equilibrium's profile nothing freezes at the switch: each
    // level thins the methane to its saturation, so it holds the least
    // share its saturation left on the way up, the cold point's above it.
    // The 0.1 bar rule took over at the switch before (#1451, #1426).
    // Under the tropopause too a level reads its own temperature, the
    // adiabat plus the profile's excess, so that its methane does not jump
    // where the tropopause passes it (#1496): the pocket shows it.
    let titan = |upper: Option<&UpperProfile>| {
        with_column(
            &TITAN_SURFACE_AIR,
            TITAN_SURFACE_K,
            skin(TITAN_EFFECTIVE_K).0,
            TITAN.0,
            Profile::CLIMATE,
            upper,
            |c| (c.levels.to_vec(), c.temperature.to_vec()),
        )
        .expect("an air")
    };
    let (levels, adiabat) = titan(None);
    let grid: Vec<f64> = levels.iter().map(PartialPressures::total).collect();
    let (cold_bar, cold_k) = TITAN_COLD_POINT;
    let temperature = grid
        .iter()
        .zip(&adiabat)
        .map(|(&p, &a)| {
            if (TITAN_POCKET_BAR.0..=TITAN_POCKET_BAR.1).contains(&p) {
                a + POCKET_K
            } else if p > TITAN_TEST_TROPOPAUSE_BAR {
                a
            } else {
                a.max(cold_k + COLD_SLOPE_K * (p / cold_bar).ln().abs())
            }
        })
        .collect();
    let upper = UpperProfile::new(grid, temperature, adiabat).expect("a valid profile");
    assert!(
        upper.tropopause().0.0 <= TITAN_TEST_TROPOPAUSE_BAR,
        "the pocket lies under the tropopause"
    );
    let (levels, temperatures) = titan(Some(&upper));
    let mut least = TITAN_SURFACE_AIR.ch4 / TITAN_SURFACE_AIR.total();
    for (level, &t) in levels.iter().zip(&temperatures) {
        let p = level.total();
        least = least.min(methane_saturation_bar(t) / p);
        assert!(
            (level.ch4 / (least * p) - 1.0).abs() <= METHANE_SHARE_ROUNDING,
            "{p} bar, {t} K: {} bar against {}",
            level.ch4,
            least * p
        );
    }
}

/// Definition: the test's cold N₂ air: its ground, K, its N₂, bar, and
/// its methane there as a share of its saturation. Unsaturated at the
/// ground, both gases condense within its first ten levels.
const COLD_AIR: (f64, f64, f64) = (84.0, 1.4, 0.95);

#[test]
fn a_condensing_air_holds_no_more_gas_than_its_pressure() {
    // Where the N₂ condenses, its share is read over the parcel's methane.
    // A pocket warmer than the parcel leaves more methane than that: capped
    // at the room left, or the level holds 0.2 % too much gas (#1496).
    let (ground_k, n2, humidity) = COLD_AIR;
    let air = PartialPressures {
        n2,
        ch4: humidity * methane_saturation_bar(ground_k),
        ..PartialPressures::default()
    };
    let column = |upper: Option<&UpperProfile>| {
        with_column(&air, ground_k, 1.0, TITAN.0, Profile::CLIMATE, upper, |c| {
            (c.levels.to_vec(), c.temperature.to_vec())
        })
        .expect("an air")
    };
    let (levels, adiabat) = column(None);
    let step = std::f64::consts::LN_10 / Profile::CLIMATE.levels_per_decade;
    let grid: Vec<f64> = (0..levels.len())
        .map(|i| air.total() * (-(i as f64) * step).exp())
        .collect();
    let temperature = grid
        .iter()
        .zip(&adiabat)
        .map(|(&p, &a)| {
            let pocket = (TITAN_POCKET_BAR.0..=TITAN_POCKET_BAR.1).contains(&p);
            a + if pocket { POCKET_K } else { 0.0 }
        })
        .collect();
    let upper = UpperProfile::new(grid.clone(), temperature, adiabat).expect("a valid profile");
    let (levels, _) = column(Some(&upper));
    // The top level is left out: its step is cut short.
    for (level, p) in levels.iter().zip(grid).rev().skip(1) {
        let total = level.total();
        assert!(
            total <= p * (1.0 + METHANE_SHARE_ROUNDING),
            "{total} bar of gas at {p} bar"
        );
    }
}

/// A pure methane air at its saturation over a ground at `surface_k`.
fn saturated_methane(surface_k: f64) -> PartialPressures {
    PartialPressures {
        ch4: methane_saturation_bar(surface_k),
        ..PartialPressures::default()
    }
}

/// Definition: the surface temperatures, K, over which the smoothness test
/// sweeps a saturated methane air ([`saturated_methane`]), 91 to 94 K.
/// The ground stays over methane's liquid, above its triple point
/// (90.6941 K), and the column, which cools by `R T² / L`, about 7.7 K
/// per e-fold of pressure there (0.89 K per layer of
/// [`LEVELS_PER_DECADE`]; derived from 8.8 kJ/mol), crosses it in its
/// first layer at 91 K and in its fourth at 94 K, as
/// [`NITROGEN_SMOOTH_RANGE_K`] does N₂'s.
const METHANE_SMOOTH_RANGE_K: (f64, f64) = (91.0, 94.0);

/// Calibration: the most a rise of a saturated methane column's outgoing
/// radiation over [`METHANE_SMOOTH_RANGE_K`] may change over the next, as
/// a share of the larger, 2 %, placed between two measured ends as N₂'s
/// ([`NITROGEN_SMOOTH_RISE_CHANGE`]): the split step changes a rise by
/// 1.797 %, a step taken over the phase of each point it reads by 39.5 %,
/// so 2 % sits a factor 1.1 above the first and 20 under the second
/// (the user's decision of
/// 2026-12-19, Wiki study 91). No source gives a number.
const METHANE_SMOOTH_RISE_CHANGE: f64 = 0.02;

#[test]
fn a_methane_column_is_smooth_across_its_triple_point() {
    // Methane's latent heat jumps at its triple point, from the liquid
    // curve's slope to the frost's: a step of its pseudo-adiabat that
    // takes the phase of a point it reads for its whole span shifts the
    // column above where the surface moves that point across 90.69 K, as
    // N₂'s and CO₂'s did.
    let cache = &mut ColumnCache::default();
    let rises = rises_over(METHANE_SMOOTH_RANGE_K, |t| {
        olr(
            &saturated_methane(t),
            t,
            Kelvin(0.0),
            TITAN,
            Profile::CLEAR,
            cache,
        )
    });
    let worst = most_change(&rises);
    println!("rises {rises:.5?}, most change {worst:.5}");
    assert!(rises.iter().all(|&r| r > 0.0), "falls: {rises:?}");
    assert!(
        worst <= METHANE_SMOOTH_RISE_CHANGE,
        "a rise changes by {worst:.5}"
    );
}

/// Definition: the substeps of the reference integration of one step of
/// methane's pseudo-adiabat, 2000, as N₂'s ([`N2_STEP_SUBSTEPS`]).
const CH4_STEP_SUBSTEPS: usize = 2000;

/// Calibration: how far, K, one step of methane's pseudo-adiabat across
/// its triple point may land from the same step cut into
/// [`CH4_STEP_SUBSTEPS`], 0.001 K: N₂'s bound ([`N2_STEP_TOLERANCE_K`],
/// placed between its split and unsplit steps' measured 1.3e-4 K and
/// 0.013 K) reused for methane, the user's decision of 2026-12-19 (Wiki
/// study 91). Measured on methane: 4.5e-5 to 2.1e-4 K split, 0.019 K
/// with each point's phase (from 90.9 K), so 0.001 K sits a factor 4.8
/// above the first and 19 under the second. No published tolerance
/// found.
const CH4_STEP_TOLERANCE_K: f64 = 0.001;

/// Definition: the temperatures, K, from which one step of a pure methane
/// air's pseudo-adiabat crosses its triple point (90.6941 K): a step of a
/// twentieth of a decade cools it by about 0.89 K there
/// ([`METHANE_SMOOTH_RANGE_K`]).
const CH4_STEP_STARTS_K: [f64; 4] = [90.9, 91.1, 91.3, 91.5];

#[test]
fn a_methane_step_across_its_triple_point_takes_each_phase_on_its_part() {
    // One step of methane's pseudo-adiabat that crosses its triple point
    // agrees with the same step cut into many, each over the condensate
    // stable where it starts: liquid down to 90.69 K, frost below.
    let air = DryAir::of(&saturated_methane(METHANE_SMOOTH_RANGE_K.0));
    let h = std::f64::consts::LN_10 / LEVELS_PER_DECADE;
    for start in CH4_STEP_STARTS_K {
        let p = methane_saturation_bar(start);
        let one = ch4_step(&air, start, p, h);
        let (mut t, mut from) = (start, p);
        let small = h / CH4_STEP_SUBSTEPS as f64;
        for _ in 0..CH4_STEP_SUBSTEPS {
            t = ch4_step(&air, t, from, small);
            from *= (-small).exp();
        }
        println!("{start} K: one step {one:.6} K, {CH4_STEP_SUBSTEPS} steps {t:.6} K");
        assert!(
            one < METHANE_TRIPLE_TEMPERATURE,
            "{start} K: the step ends at {one} K"
        );
        assert!(
            (one - t).abs() < CH4_STEP_TOLERANCE_K,
            "{start} K: {one} against {t}"
        );
    }
}

/// Definition: a methane air thicker than methane's critical pressure
/// (45.992 bar, Setzmann & Wagner 1991), bar: 100 bar of methane over
/// [`THICK_CH4_N2`] of N₂.
const THICK_CH4: f64 = 100.0;
/// Definition: the N₂ of [`THICK_CH4`]'s air, bar.
const THICK_CH4_N2: f64 = 10.0;
/// Definition: the surfaces of the methane critical-point sweep, in
/// half-kelvins (370 to 400, the surfaces 185 to 200 K by 0.5 K): they
/// bracket methane's critical point (190.564 K), where the column's step
/// crosses it however the grid falls.
const CH4_CRITICAL_SWEEP_K: (u32, u32) = (370, 400);

#[test]
fn a_methane_column_cools_through_its_critical_point_finite() {
    // Methane condenses only below its critical point: a step that starts
    // above it with the gas thicker than its critical pressure starts its
    // pseudo-adiabat just below it, as CO₂'s and N₂'s do (#796).
    let air = PartialPressures {
        ch4: THICK_CH4,
        n2: THICK_CH4_N2,
        ..PartialPressures::default()
    };
    let cache = &mut ColumnCache::default();
    let (from, to) = CH4_CRITICAL_SWEEP_K;
    for half_kelvins in from..=to {
        let surface = f64::from(half_kelvins) / 2.0;
        let out = olr(
            &air,
            surface,
            Kelvin(SWEEP_SKIN_K),
            EARTH,
            Profile::CLIMATE,
            cache,
        );
        assert!(out.is_finite() && out > 0.0, "{surface} K: {out} W/m²");
    }
}

/// Definition: a dry air far thicker than CO₂'s and N₂'s critical
/// pressures (73.773 and 33.958 bar), bar: 1 060 bar of CO₂ and 80 bar
/// of N₂, the air of the runaway the ice threshold's search failed on
/// (#796), rounded.
const THICK_CO2: f64 = 1060.0;
/// Definition: the N₂ of [`THICK_CO2`]'s air, bar.
const THICK_N2: f64 = 80.0;

/// Definition: the coarse surfaces of the critical-point sweep, K, from
/// 250 to 450 by 10, and 268 K, where the runaway's N₂ crossed its point
/// (#796). Before #813 the columns of 250 to 294 K (N₂'s crossing) and of
/// 305 to 450 K (CO₂'s) radiated NaN: both ranges hold sweep points.
const CRITICAL_SWEEP_COARSE_K: (u32, u32, u32) = (250, 450, 10);

/// Definition: the fine surfaces of the critical-point sweep, in
/// half-kelvins (600 to 620, the surfaces 300 to 310 K by 0.5 K): they
/// bracket CO₂'s critical point (304.13 K), where the column's step
/// crosses it however the grid falls.
const CRITICAL_SWEEP_FINE_K: (u32, u32) = (600, 620);

/// Definition: the surface where the runaway's N₂ crossed its critical
/// point (#796), K.
const CRITICAL_SWEEP_RUNAWAY_K: f64 = 268.0;

/// Definition: the skin of the sweep's columns, K, near the runaway's
/// (127.35 K), colder than N₂'s critical point.
const SWEEP_SKIN_K: f64 = 120.0;

#[test]
fn a_column_cools_through_its_gases_critical_points_finite() {
    // CO₂ and N₂ condense only below their critical points: a step that
    // starts above one and ends below it with the gas thicker than its
    // critical pressure starts its pseudo-adiabat just below the critical
    // point, not at the step's start, where the curve is infinite and
    // the latent heat 0 (#796: such columns radiated NaN).
    let air = PartialPressures {
        co2: THICK_CO2,
        n2: THICK_N2,
        ..PartialPressures::default()
    };
    let cache = &mut ColumnCache::default();
    let (from, to, by) = CRITICAL_SWEEP_COARSE_K;
    let (fine_from, fine_to) = CRITICAL_SWEEP_FINE_K;
    let surfaces = (from..=to)
        .step_by(by as usize)
        .map(f64::from)
        .chain((fine_from..=fine_to).map(|half_kelvins| f64::from(half_kelvins) / 2.0))
        .chain([CRITICAL_SWEEP_RUNAWAY_K]);
    for surface in surfaces {
        let out = olr(
            &air,
            surface,
            Kelvin(SWEEP_SKIN_K),
            EARTH,
            Profile::CLIMATE,
            cache,
        );
        assert!(out.is_finite() && out > 0.0, "{surface} K: {out} W/m²");
    }
}

/// Source: study 44 § 5 (Wiki), derived values, K/km, 273-300 K, as the
/// page prints them: from its own script, not the engine's; printed next
/// to the engine's, never asserted (no source gives a tolerance, and the
/// study's script is lost).
const STUDY_44_MOIST_LAPSE_K_KM: [(f64, f64); 5] = [
    (273.0, 5.92),
    (280.0, 5.69),
    (283.0, 5.35),
    (288.0, 4.82),
    (300.0, 3.83),
];

fn moist_lapse_of_earth(t: f64) -> f64 {
    moist_lapse_rate(&EARTH_AIR, Kelvin(t), Bar(1.013_25), EARTH)
}

/// The AMS Glossary of Meteorology's closed form of the
/// saturation-adiabatic lapse rate, K/m, `Γ_m = g (1 + L r_s / (R_d T)) /
/// (c_pd + L² r_s ε / (R_d T²))`, at `t` and 1 atm of Earth's dry air, from
/// the engine's own `L`, `e_s` and dry `c_p`: printed beside the engine's
/// and the study's, never asserted.
fn ams_moist_lapse_of_earth(t: f64) -> f64 {
    let condensate = Condensate::at(t);
    let dry = DryAir::of(&EARTH_AIR);
    let m_dry = EARTH_AIR.molar_mass();
    let r_d = MOLAR_GAS_CONSTANT / m_dry;
    let epsilon = H2O_MOLAR_MASS / m_dry;
    let latent = vapour_latent_j_mol_over(t, condensate) / H2O_MOLAR_MASS;
    let e_s = vapour_saturation_bar_over(t, condensate);
    let r_s = epsilon * e_s / (1.013_25 - e_s);
    let cp = dry.cp(t) / m_dry;
    EARTH.0 * (1.0 + latent * r_s / (r_d * t))
        / (cp + latent * latent * r_s * epsilon / (r_d * t * t))
}

/// Definition: hydrostatics, `d z = -(R T / (M̄ g)) d ln p`, turns the
/// column's `d T / d ln p` into `-d T / d z`.
#[test]
fn moist_lapse_is_the_column_s_adiabat_in_height() {
    for (t, study) in STUDY_44_MOIST_LAPSE_K_KM {
        let dry = DryAir::of(&EARTH_AIR);
        let per_ln_p = water_lapse(&dry, t, 1.013_25, Condensate::at(t));
        let m = saturated_molar_mass(&dry, t, 1.013_25);
        let back = moist_lapse_of_earth(t) * MOLAR_GAS_CONSTANT * t / (m * EARTH.0);
        assert!(
            (back / per_ln_p - 1.0).abs() < 1e-12,
            "{t} K: {back} vs {per_ln_p}"
        );
        eprintln!(
            "moist lapse {t} K: {:.4} K/km (AMS closed form {:.4}, study 44: {study})",
            1e3 * moist_lapse_of_earth(t),
            1e3 * ams_moist_lapse_of_earth(t)
        );
    }
}

/// Source: the saturated adiabat is shallower than the dry one and
/// shallows as the air warms (AMS Glossary of Meteorology,
/// "saturation-adiabatic lapse rate").
#[test]
fn moist_lapse_below_the_dry_adiabat() {
    let mut previous = f64::INFINITY;
    for (t, _) in STUDY_44_MOIST_LAPSE_K_KM {
        let dry = DryAir::of(&EARTH_AIR);
        let dry_adiabat = EARTH.0 * EARTH_AIR.molar_mass() / dry.cp(t);
        let gamma = moist_lapse_of_earth(t);
        assert!(
            gamma > 0.0 && gamma < dry_adiabat,
            "{t} K: {gamma} vs {dry_adiabat}"
        );
        assert!(gamma < previous, "{t} K: {gamma} does not fall");
        previous = gamma;
    }
}

/// Source: study 37's reference Earth's dry air by weight, bar: 0.746 of
/// N₂, 0.228 of O₂ and 0.01294 of argon, with the `Modern` methane law's
/// 3.6782e-7 bar (`docs/science/surface-temperature.md`, "What the map
/// does"; the same air as `STUDY_37_AIR` in the gases' and the spatial
/// energy balance's tests).
const STUDY_37_AIR: crate::radiation::gases::Weights = crate::radiation::gases::Weights {
    n2: 0.746,
    co2: 0.0,
    h2o: 0.0,
    ch4: 3.6782e-7,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.228,
    ar: 0.012_94,
};

/// Definition: one standard atmosphere, 1.01325 bar (101 325 Pa, CGPM
/// 1954), the surface of the moist ascent's tests.
const ASCENT_SURFACE: Bar = Bar(1.013_25);

/// Source: the Olympics' crest, 2.43 km above a base at 283 K
/// (`docs/science/precipitation.md`, "Calibrations", the fit of `k`; the
/// crest is measured, the base illustrative), as `(K, m)`.
const OLYMPICS_CREST: (f64, f64) = (283.0, 2430.0);

/// Definition: a step of the moist ascent's convergence test, 5 m, ten
/// times finer than [`ASCENT_STEP`].
const FINE_ASCENT_STEP: crate::units::Metre = crate::units::Metre(5.0);

/// Definition: the relative precision of a 1 cm rise against the
/// derivatives it starts from (a numerical bound, not a physical one:
/// the slopes change along the rise by about 1e-5 per metre, so a 1 cm
/// rise stays within 1e-7 of them).
const ASCENT_START_PRECISION: f64 = 1e-6;

/// Definition: how far the 50 m and the 5 m ascents may differ, K and bar
/// (the step's convergence, numerical).
const ASCENT_CONVERGENCE: (f64, f64) = (1e-3, 1e-5);

/// Definition: a rise of 1 cm, the moist ascent's local tests.
const ONE_CENTIMETRE: crate::units::Metre = crate::units::Metre(0.01);

/// Definition: a 1 cm rise of saturated air cools it by the moist lapse
/// rate times 1 cm, to first order.
#[test]
fn moist_ascent_starts_on_the_lapse_rate() {
    let air = STUDY_37_AIR.partial_pressures();
    let t = Kelvin(EARTH_SURFACE_K);
    let (top, _) = moist_ascent(&air, t, ASCENT_SURFACE, EARTH, ONE_CENTIMETRE);
    let expected = moist_lapse_rate(&air, t, ASCENT_SURFACE, EARTH) * ONE_CENTIMETRE.0;
    let drop = t.0 - top.0;
    assert!(
        (drop / expected - 1.0).abs() < ASCENT_START_PRECISION,
        "{drop} K vs {expected} K"
    );
}

/// Definition: hydrostatics, `d ln p / d z = -M̄ g / (R T)`, with the
/// moist mean molar mass the column reads for the height of a level.
#[test]
fn moist_ascent_is_hydrostatic() {
    let air = STUDY_37_AIR.partial_pressures();
    let t = EARTH_SURFACE_K;
    let (_, top) = moist_ascent(&air, Kelvin(t), ASCENT_SURFACE, EARTH, ONE_CENTIMETRE);
    let m = saturated_molar_mass(&DryAir::of(&air), t, ASCENT_SURFACE.0);
    let expected = m * EARTH.0 / (MOLAR_GAS_CONSTANT * t) * ONE_CENTIMETRE.0;
    let fall = (ASCENT_SURFACE.0 / top.0).ln();
    assert!(
        (fall / expected - 1.0).abs() < ASCENT_START_PRECISION,
        "{fall} vs {expected}"
    );
}

/// Definition: the ascent's steps converge: 50 m and 5 m steps reach the
/// same crest.
#[test]
fn moist_ascent_converges() {
    let air = STUDY_37_AIR.partial_pressures();
    let (t, rise) = OLYMPICS_CREST;
    let rise = crate::units::Metre(rise);
    let coarse = moist_ascent(&air, Kelvin(t), ASCENT_SURFACE, EARTH, rise);
    let fine = moist_ascent_by(
        &air,
        Kelvin(t),
        ASCENT_SURFACE,
        EARTH,
        rise,
        FINE_ASCENT_STEP,
    );
    let (kelvin, bar) = ASCENT_CONVERGENCE;
    assert!(
        (coarse.0.0 - fine.0.0).abs() < kelvin,
        "{coarse:?} vs {fine:?}"
    );
    assert!(
        (coarse.1.0 - fine.1.0).abs() < bar,
        "{coarse:?} vs {fine:?}"
    );
}

/// Definition: no rise, no change.
#[test]
fn moist_ascent_of_zero_is_identity() {
    let air = STUDY_37_AIR.partial_pressures();
    let t = Kelvin(EARTH_SURFACE_K);
    let (top_t, top_p) = moist_ascent(&air, t, ASCENT_SURFACE, EARTH, crate::units::Metre(0.0));
    assert_eq!((top_t.0, top_p.0), (t.0, ASCENT_SURFACE.0));
}

/// #1073: [`radiate`] walks its bins in lanes on rayon's threads; its
/// bands are those of a single lane, the sequential walk, at any thread
/// count, on a column that stops where every bin is opaque (a steam
/// runaway) and on columns that reach the ground (Venus, Mars, an Earth
/// under a cloud).
#[test]
fn the_radiation_does_not_depend_on_the_thread_count() {
    let [steam, steam_co2, steam_k, steam_skin] = STEAM_COLUMN;
    let [venus_k, venus_co2, venus_n2, venus_h2o, venus_eq] = VENUS_COLUMN;
    let [mars_k, mars_co2, mars_eq] = MARS_COLUMN;
    let [(earth_k, earth_skin), ..] = EARTH_CASES_K;
    let cases = [
        (
            PartialPressures {
                co2: venus_co2,
                n2: venus_n2,
                h2o: venus_h2o,
                ..PartialPressures::default()
            },
            venus_k,
            skin(venus_eq).0,
            VENUS,
        ),
        (
            PartialPressures {
                h2o: steam,
                co2: steam_co2,
                ..EARTH_AIR
            },
            steam_k,
            steam_skin,
            EARTH,
        ),
        (
            PartialPressures {
                co2: mars_co2,
                ..PartialPressures::default()
            },
            mars_k,
            skin(mars_eq).0,
            MARS,
        ),
        (moist(EARTH_AIR, earth_k), earth_k, earth_skin, EARTH),
    ];
    for (gases, t, skin, gravity) in cases {
        // The bands' bits, and the layer each lane with bins stopped
        // above (0: the ground).
        let run = |lanes: usize| {
            let mut scratch = Scratch::with_lanes(lanes);
            let bands = with_column(&gases, t, skin, gravity.0, Profile::CLIMATE, None, |c| {
                radiate(c, &mut scratch)
            })
            .expect("air")
            .map(f64::to_bits);
            let stops = scratch.lanes.iter().filter(|l| !l.bins.is_empty());
            (bands, stops.map(|l| l.next).collect::<Vec<_>>())
        };
        let on = |threads: usize| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(|| run(LANES))
        };
        let (sequential, stop) = run(1);
        assert_eq!(stop[0] > 0, gases.h2o == steam, "{gases:?} at {t} K");
        for threads in [1, 3, 4, LANES] {
            let (bands, stops) = on(threads);
            assert_eq!(bands, sequential, "{gases:?} at {t} K on {threads}");
            assert!(stops.iter().all(|&s| s == stop[0]), "{stops:?} vs {stop:?}");
        }
    }
}

/// Definition: Wiki study 79's thick CO₂ air, by weight, bar: the
/// methane Earth of the heavy climate tests frozen at 19.75 bar of CO₂
/// (0.746 bar N₂, 2.11 bar CH₄, 0.0007 bar of water), whose CO₂ first
/// saturates a little above a surface over about 248 K (#999).
const THICK_CO2_AIR: Weights = Weights {
    n2: 0.746,
    co2: 19.75,
    h2o: 0.0007,
    ch4: 2.11,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the skin of [`THICK_CO2_AIR`]'s column, K, the methane
/// Earth's of Wiki study 79 (189.67 K).
const THICK_CO2_SKIN: Kelvin = Kelvin(189.67);

/// Definition: the surfaces, K, over which [`THICK_CO2_AIR`]'s outgoing
/// radiation is scanned, 249 to 254 K: its CO₂ onset crosses a level at
/// 251.30 K at 20 levels per decade, and at 249.6, 251.3 and 253.0 K at
/// 40 (Wiki study 79, § 2).
const THICK_CO2_RANGE_K: (f64, f64) = (249.0, 254.0);

/// Definition: the surfaces, K, over which the outgoing radiation of
/// [`TITAN_SURFACE_AIR`] is scanned, 93 to 96 K: its methane onset sits
/// near 1 bar over its 93.65 K ground and climbs with a warmer one,
/// crossing a level of the grid near 94.9 K, and its cold trap crosses
/// one near 94.47 K, while the ground stays clear of its own saturation
/// (its 5.65 % meets methane's curve near 88.35 K, where the rise kinks;
/// measured on this change).
const TITAN_ONSET_RANGE_K: (f64, f64) = (93.0, 96.0);

/// Definition: the step, K, of the onset scans, Wiki study 79's 0.05 K.
const ONSET_STEP_K: f64 = 0.05;

/// The rises, W/m², of `olr_at(surface_k)` over steps of
/// [`ONSET_STEP_K`] across `(from, to)`.
fn onset_rises((from, to): (f64, f64), mut olr_at: impl FnMut(f64) -> f64) -> Vec<f64> {
    let n = ((to - from) / ONSET_STEP_K).round() as usize;
    let olrs: Vec<f64> = (0..=n)
        .map(|i| olr_at(from + i as f64 * ONSET_STEP_K))
        .collect();
    olrs.windows(2).map(|w| w[1] - w[0]).collect()
}

#[test]
fn a_thick_co2_column_rises_across_its_onset() {
    // Where CO₂ first saturates aloft, the split of that step at a
    // fraction taken linear in the excess misses the onset by up to 0.01
    // of a step, a miss that vanishes at both ends: the outgoing
    // radiation sawed by 0.013 W/m² per level step and fell on its
    // plateau, so the balance could have several roots (#999, Wiki study
    // 79). Found exactly, the onset leaves it rising with the surface.
    let cache = &mut ColumnCache::default();
    let rises = onset_rises(THICK_CO2_RANGE_K, |t| {
        olr(
            &THICK_CO2_AIR.partial_pressures(),
            t,
            THICK_CO2_SKIN,
            EARTH,
            Profile::CLEAR,
            cache,
        )
    });
    assert!(rises.iter().all(|&r| r >= 0.0), "falls: {rises:?}");
}

#[test]
fn titans_column_rises_across_its_methane_onset_and_trap() {
    // Methane's onset step is split as CO₂'s and N₂'s, found by
    // bisection, and the levels above the cold trap keep the share the
    // parcel has at the trap's place in its layer: where either crosses a
    // level as the ground warms, Titan's outgoing radiation keeps rising,
    // its rise changing no more than the water column's
    // ([`SMOOTH_RISE_CHANGE`]). Its N₂ does not saturate
    // over these grounds: its onset aloft is
    // `titans_mixed_air_rises_across_its_nitrogen_onset_aloft`'s.
    let cache = &mut ColumnCache::default();
    let rises = onset_rises(TITAN_ONSET_RANGE_K, |t| {
        olr(
            &TITAN_SURFACE_AIR,
            t,
            skin(TITAN_EFFECTIVE_K),
            TITAN,
            Profile::CLEAR,
            cache,
        )
    });
    let worst = most_change(&rises);
    println!("rises {rises:.5?}, most change {worst:.4}");
    assert!(rises.iter().all(|&r| r >= 0.0), "falls: {rises:?}");
    assert!(worst <= SMOOTH_RISE_CHANGE, "a rise changes by {worst:.3}");
}

/// Definition: the surfaces, K, over which the outgoing radiation of
/// [`TITAN_SURFACE_AIR`] is scanned across its N₂ onset aloft, 81.75 to
/// 88.25 K: methane saturates from the ground (its 5.65 % meets its curve
/// near 88.35 K, where the rise kinks by 41 %) while N₂'s onset climbs
/// from level 3 to level 12, crossing one every 0.5 K or so, and past
/// 87.05 K the air reaches the skin before N₂ saturates (measured by
/// scanning 78 to 97 K in steps of [`ONSET_STEP_K`]). Colder, the rise
/// kinks by up to 17 % between 78.3 and 81.1 K, a cause not isolated (#1427).
const TITAN_N2_ONSET_RANGE_K: (f64, f64) = (81.75, 88.25);

/// Definition: the ground methanes, bar, over which
/// [`the_radiation_has_no_step_in_the_grounds_methane`] scans an air of
/// 1.39 bar of N₂, by steps of 0.0005 bar: they hold 0.05969 bar, where
/// the 0.1 bar rule used to start to trap it.
const GROUND_METHANE_RANGE_BAR: (f64, f64) = (0.050, 0.065);

/// Definition: the N₂, bar, the ground, K, and the skin, K, of that scan:
/// those of the Titans whose upper air did not settle on the step (#1451).
const GROUND_METHANE_AIR: (f64, f64, f64) = (1.39, 90.5, 71.97);

/// Definition: the steps of that scan, 30 of 0.0005 bar.
const GROUND_METHANE_STEPS: u32 = 30;

/// Calibration: the most the outgoing radiation may move over a step of
/// that scan, as a share of it, 0.5 %: a tenth of the step it had at
/// 0.05969 bar, 4.9 %, and thirteen times the 0.038 % the methane itself
/// moves it by at most (measured on #1451's change and, the second, since
/// Titan's hydrogen, #720). Searched: no source gives a tolerance on a
/// column model's smoothness (see [`SMOOTH_RISE_CHANGE`];
/// `docs/science/radiative-transfer.md`, "Methane's pseudo-adiabat").
const GROUND_METHANE_CHANGE: f64 = 0.005;

#[test]
fn the_radiation_has_no_step_in_the_grounds_methane() {
    // #1451: over a threshold in the ground's methane the column took the
    // 0.1 bar rule's mixing ratio above its trap, 4.1 % where the parcel
    // left 1 % just under it, and the outgoing radiation fell at once.
    let (n2, ground, skin_k) = GROUND_METHANE_AIR;
    let cache = &mut ColumnCache::default();
    let (from, to) = GROUND_METHANE_RANGE_BAR;
    let olrs: Vec<f64> = (0..=GROUND_METHANE_STEPS)
        .map(|i| {
            let air = PartialPressures {
                n2,
                ch4: from + (to - from) * f64::from(i) / f64::from(GROUND_METHANE_STEPS),
                ..PartialPressures::default()
            };
            olr(&air, ground, Kelvin(skin_k), TITAN, Profile::CLIMATE, cache)
        })
        .collect();
    let worst = olrs
        .windows(2)
        .map(|w| (w[1] / w[0] - 1.0).abs())
        .fold(0.0, f64::max);
    println!("moves by at most {worst:.2e}");
    assert!(worst <= GROUND_METHANE_CHANGE, "{worst}: {olrs:?}");
}

/// Calibration: the most a rise of Titan's outgoing radiation over
/// [`TITAN_N2_ONSET_RANGE_K`] may change over the next, as a share of the
/// larger, 12 %, over the 11.7 % measured at 82.3 K, where N₂'s onset
/// crosses a level (the user's decision of 2026-12-27). The same crossing
/// changed it by 7.3 % before Titan's air held hydrogen (#720), whose
/// pairs flatten the rise there by a quarter and raise the onset's step
/// by as much, from 9.2e-5 to 1.14e-4 W/m². Searched: no source gives a
/// tolerance (see [`SMOOTH_RISE_CHANGE`]).
const TITAN_N2_ONSET_RISE_CHANGE: f64 = 0.12;

#[test]
fn titans_mixed_air_rises_across_its_nitrogen_onset_aloft() {
    // N₂'s onset step is split as CO₂'s, its path before the onset on
    // methane's pseudo-adiabat in Titan's mixed air: where the onset
    // crosses a level as the ground warms, the outgoing radiation keeps
    // rising, its rise changing by at most
    // [`TITAN_N2_ONSET_RISE_CHANGE`]. The
    // search of the onset lets the methane condense along the step: held
    // at the share of the level below, it placed the onset too high and
    // the air above jumped by 0.015 K at each crossing (#1451).
    let cache = &mut ColumnCache::default();
    let rises = onset_rises(TITAN_N2_ONSET_RANGE_K, |t| {
        olr(
            &TITAN_SURFACE_AIR,
            t,
            skin(TITAN_EFFECTIVE_K),
            TITAN,
            Profile::CLEAR,
            cache,
        )
    });
    let worst = most_change(&rises);
    println!("rises {rises:.6?}, most change {worst:.4}");
    assert!(rises.iter().all(|&r| r >= 0.0), "falls: {rises:?}");
    assert!(
        worst <= TITAN_N2_ONSET_RISE_CHANGE,
        "a rise changes by {worst:.3}"
    );
}

/// Definition: the temperature, K, whose CO₂ frost pressure
/// ([`co2_saturation_bar`]) the trace of CO₂ added to Titan's air holds
/// at its ground, 80 K: colder than the 93.65 K ground and than
/// methane's onset (near 85.8 K, about 1 bar), warmer than the skin
/// (about 70 K), so that the air, saturated in methane from its onset
/// up, reaches CO₂'s frost point aloft, below the skin.
const TRACE_CO2_FROST_K: f64 = 80.0;

#[test]
fn co2_saturates_aloft_in_methane_saturated_air() {
    // A trace of CO₂ in Titan's air: once methane saturates, the air
    // follows methane's pseudo-adiabat, and cooling up it reaches CO₂'s
    // frost point at a level still warmer than the skin; CO₂ saturates
    // there (`co2_saturates`, the test that sends the climate to
    // `Profile::CO2_PLATEAU`), whatever gas sets the lapse.
    let trace = co2_saturation_bar(TRACE_CO2_FROST_K);
    let air = PartialPressures {
        co2: trace,
        ..TITAN_SURFACE_AIR
    };
    let share = trace / air.total();
    let skin = skin(TITAN_EFFECTIVE_K);
    let surface = TITAN_SURFACE_K;
    // The premise, from the column's temperatures and the gases' curves:
    // methane saturates at a level under the first where the unthinned
    // CO₂ reaches its frost pressure, itself warmer than the skin.
    let (ch4_onset, co2_onset) = with_column(
        &air,
        surface,
        skin.0,
        TITAN.0,
        Profile::CLIMATE,
        None,
        |c| {
            let first = |saturated: &dyn Fn(&PartialPressures, f64) -> bool| {
                c.levels
                    .iter()
                    .zip(c.temperature)
                    .position(|(l, &t)| t > skin.0 && saturated(l, t))
            };
            (
                first(&|l, t| l.ch4 >= methane_saturation_bar(t) * (1.0 - METHANE_SHARE_ROUNDING)),
                first(&|l, t| share * l.total() >= co2_saturation_bar(t)),
            )
        },
    )
    .expect("an air");
    println!("methane saturates at level {ch4_onset:?}, CO₂ at {co2_onset:?}");
    assert!(matches!((ch4_onset, co2_onset), (Some(a), Some(b)) if a < b));
    assert!(co2_saturates(
        &air,
        Kelvin(surface),
        skin,
        TITAN,
        Profile::CLIMATE
    ));
}

/// Definition: a root near 0 for the bisection's test, as an onset at
/// a step's very start.
const NEAR_ZERO_ROOT: f64 = 1e-12;

#[test]
fn the_onset_is_the_excess_root_to_an_f64() {
    // The bisection runs until its bracket is no wider than
    // `f64::EPSILON`, the resolution of a fraction on [0, 1]: it returns
    // a fraction at which the excess is no longer negative, within that
    // of the root, in 52 halvings even for a root near 0.
    let root = std::f64::consts::FRAC_1_SQRT_2;
    let f = onset_fraction(|g| g - root);
    assert!(f >= root && f - root <= f64::EPSILON, "{f}");
    let curved = |g: f64| g * g - 0.5;
    let f = onset_fraction(curved);
    assert!(curved(f) >= 0.0 && (f - root).abs() <= f64::EPSILON, "{f}");
    let calls = std::cell::Cell::new(0_u32);
    let f = onset_fraction(|g| {
        calls.set(calls.get() + 1);
        g - NEAR_ZERO_ROOT
    });
    assert!(
        f >= NEAR_ZERO_ROOT && f - NEAR_ZERO_ROOT <= f64::EPSILON,
        "{f}"
    );
    assert_eq!(calls.get(), f64::MANTISSA_DIGITS - 1, "halvings");
}

#[test]
fn the_adiabat_continued_from_its_own_levels_is_the_column_s() {
    // `continued_adiabat` lifts each level's air by the column's own step
    // (`climb`): started from a level of the column's adiabat, it lands on
    // the next one, to the bit, through water's onset and triple point
    // (Earth), CO₂'s condensation aloft (Mars), from the surface and
    // across its triple point (the CO₂-rich air), methane's and N₂'s
    // aloft (Titan) and from a liquid ground across its triple point (the
    // saturated nitrogen and methane). On Titan and the nitrogen, N₂'s frost curve sits 0.27 %
    // over its liquid's at the triple point: a parcel whose saturation
    // were decided afresh there would rise dry, by up to 0.011 K on Titan
    // in the branch's probe (Wiki study 83 § 13), before
    // condensing again, which is why a parcel no warmer than the adiabat
    // keeps the adiabat's saturations.
    let cases: [(&str, PartialPressures, f64, MetrePerSecondSquared, Profile); 7] = [
        (
            "Earth",
            earth_upper_air(EARTH_SURFACE_K),
            EARTH_SURFACE_K,
            EARTH,
            Profile::CLIMATE,
        ),
        (
            "Earth, plateau",
            earth_upper_air(EARTH_SURFACE_K),
            EARTH_SURFACE_K,
            EARTH,
            Profile::PLATEAU,
        ),
        (
            "Mars",
            MARS_SURFACE_AIR,
            MARS_SURFACE_K,
            MARS,
            Profile::CLIMATE,
        ),
        (
            "CO₂-rich",
            CO2_RICH_AIR,
            CO2_SMOOTH_RANGE_K.0,
            EARTH,
            Profile::CLEAR,
        ),
        (
            "Titan",
            TITAN_SURFACE_AIR,
            TITAN_SURFACE_K,
            TITAN,
            Profile::CLIMATE,
        ),
        (
            "nitrogen",
            saturated_nitrogen(NITROGEN_STATES_K[2]),
            NITROGEN_STATES_K[2],
            TITAN,
            Profile::CLEAR,
        ),
        (
            "methane",
            saturated_methane(METHANE_SMOOTH_RANGE_K.1),
            METHANE_SMOOTH_RANGE_K.1,
            TITAN,
            Profile::CLEAR,
        ),
    ];
    for (name, gases, surface_k, gravity, profile) in cases {
        let (_, adiabat) =
            column_temperatures(&gases, surface_k, 0.0, gravity.0, profile).expect("an air");
        let continued = continued_adiabat(&gases, surface_k, gravity.0, profile, &adiabat)
            .expect("one temperature per level");
        assert_eq!(continued, adiabat[1..], "{name}");
    }
    // Not one temperature per level: none.
    let gases = earth_upper_air(EARTH_SURFACE_K);
    assert!(
        continued_adiabat(&gases, EARTH_SURFACE_K, EARTH.0, Profile::CLIMATE, &[1.0]).is_none()
    );
}

/// Source: a parcel warmer than the ground's adiabat has its condensation
/// decided afresh and rises dry until it saturates (the user's decision of
/// 2026-12-14, Wiki study 83 § 13), so over a dry step it follows
/// the dry adiabat `T₁ = T₀ (p₁ / p₀)^(R / c_p)` (Robinson & Catling 2012,
/// eq. 7 with α = 1, the dry adiabat of eq. 10), and it never
/// cools faster.
#[test]
fn a_parcel_warmer_than_the_adiabat_rises_dry() {
    /// Definition: an isothermal column held at 250 K, far warmer than
    /// Earth's adiabat aloft (40 to 85 K above 0.01 bar).
    const WARM_K: f64 = 250.0;
    /// Definition: the levels read as dry, above 0.01 bar, where the
    /// column's water is its cold trap's trace and CO₂ is far from its
    /// frost at 250 K.
    const ALOFT_BAR: f64 = 0.01;
    /// Definition: the climate's tolerance on a temperature, 0.01 K
    /// (`system::climate::TOLERANCE`), against the midpoint step's error
    /// and the trace of water.
    const WITHIN_K: f64 = 0.01;
    /// Definition: a tropospheric parcel warmed by 5 K over the adiabat.
    const WARMED_K: f64 = 5.0;
    /// Definition: the troposphere's levels read, deeper than 0.5 bar.
    const TROPOSPHERE_BAR: f64 = 0.5;
    let gases = earth_upper_air(EARTH_SURFACE_K);
    let (pressure, adiabat) =
        column_temperatures(&gases, EARTH_SURFACE_K, 0.0, EARTH.0, Profile::CLIMATE)
            .expect("an air");
    let poisson = |t: f64, i: usize| {
        let r = pressure[i + 1] / pressure[i];
        let cp = gases.dry_molar_heat_capacity(t, super::ar_heat_capacity());
        t * r.powf(crate::constants::MOLAR_GAS_CONSTANT / cp)
    };
    let warm = vec![WARM_K; pressure.len()];
    let continued = continued_adiabat(&gases, EARTH_SURFACE_K, EARTH.0, Profile::CLIMATE, &warm)
        .expect("one temperature per level");
    let aloft: Vec<usize> = (0..continued.len())
        .filter(|&i| pressure[i] < ALOFT_BAR)
        .collect();
    assert!(!aloft.is_empty());
    for &i in &aloft {
        let dry = poisson(WARM_K, i);
        assert!(
            (continued[i] - dry).abs() < WITHIN_K,
            "level {i}: {} K against Poisson's {dry} K",
            continued[i]
        );
    }
    // A tropospheric parcel warmed over the saturated adiabat rises dry
    // until it saturates: it cools, but never faster than a dry step.
    let warmed: Vec<f64> = adiabat.iter().map(|t| t + WARMED_K).collect();
    let continued = continued_adiabat(&gases, EARTH_SURFACE_K, EARTH.0, Profile::CLIMATE, &warmed)
        .expect("one temperature per level");
    for i in (0..continued.len()).filter(|&i| pressure[i] > TROPOSPHERE_BAR) {
        assert!(continued[i] < warmed[i], "level {i} cools");
        assert!(
            continued[i] >= poisson(warmed[i], i) - WITHIN_K,
            "level {i}: {} K, colder than a dry step {} K",
            continued[i],
            poisson(warmed[i], i)
        );
    }
}

/// Source: Venus's mean surface temperature, 737 K, surface gravity,
/// 8.87 m/s², and air, 96.5 % CO₂ and 3.5 % N₂ by volume (NASA Venus
/// Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html).
const VENUS_FACT_SHEET: (Kelvin, MetrePerSecondSquared, f64) =
    (Kelvin(737.0), MetrePerSecondSquared(8.87), 0.965);

/// Under CO₂'s critical point a surface keeps its saturation (von Paris
/// et al. 2013, eq. 5; Wiki study 85).
#[test]
fn a_surface_under_the_critical_point_keeps_the_co2_saturation() {
    let gases = PartialPressures {
        co2: 10.0,
        n2: 1.0,
        ..PartialPressures::default()
    };
    for t in [150.0, CO2_TRIPLE_TEMPERATURE, 290.0] {
        let kept = co2_kept(&gases, Kelvin(t), STANDARD_GRAVITY, Profile::CLIMATE);
        assert_eq!(kept.map(|b| b.0), Some(co2_saturation_bar(t)), "{t} K");
    }
}

/// Venus keeps its 92 bar of CO₂ at 737 K (NASA Venus Fact Sheet): its
/// adiabat reaches CO₂'s critical temperature far under the critical
/// pressure (Lebonnois & Schubert 2017; Wiki study 85).
#[test]
fn venus_keeps_its_supercritical_co2() {
    let (surface, gravity, co2_share) = VENUS_FACT_SHEET;
    let total = crate::constants::VENUS_SURFACE_PRESSURE.0;
    let gases = PartialPressures {
        co2: co2_share * total,
        n2: (1.0 - co2_share) * total,
        ..PartialPressures::default()
    };
    let kept = co2_kept(&gases, surface, gravity, Profile::CLIMATE)
        .expect("an air")
        .0;
    assert!(kept > gases.co2, "{kept} bar");
}

/// An air of 385 bar of CO₂ over a surface just above CO₂'s critical point
/// cools through it above the critical pressure: out of the model's
/// domain, it keeps less than it holds but more than the critical pressure
/// (the CO₂ thins upward). The air is study 85's super-Earth's, a test
/// input.
#[test]
fn a_column_cooling_through_the_critical_point_above_its_pressure_keeps_less() {
    let gases = PartialPressures {
        co2: 384.72,
        n2: 6.0361,
        h2o: 0.037924,
        ..PartialPressures::default()
    };
    let kept = co2_kept(&gases, Kelvin(305.76), STANDARD_GRAVITY, Profile::CLIMATE)
        .expect("an air")
        .0;
    let critical = CO2_CRITICAL_PRESSURE_PA / PASCALS_PER_BAR;
    assert!(kept < gases.co2 && kept > critical, "{kept} bar");
}

/// The air of the two tests below at `co2` bar and its surface's
/// temperature, a test input shaped like a dry steam run of #1421's seed
/// 103: its surface warms with its CO₂ (430 K at 514 bar, 290 K at 60 bar,
/// as that run's collapse scanned at a fixed starlight).
fn steam_run(co2: f64) -> (PartialPressures, Kelvin) {
    let t = 290.0 + 140.0 * (co2 / 60.0).ln() / (514.0_f64 / 60.0).ln();
    let gases = PartialPressures {
        co2,
        n2: 3.0,
        so2: 0.08,
        ..PartialPressures::default()
    };
    (gases, Kelvin(t))
}

/// The CO₂ a surface keeps from CO₂'s critical temperature up is read
/// where the adiabat cools through it, before any CO₂ condenses there
/// (Wiki studies 85 and 93): whichever two levels of the grid the crossing
/// falls between, it grows with the air's CO₂, and more slowly than it.
/// Faster, the gap a collapse closes (`c − kept(c)`) would fold and one
/// starlight could have several balances: before #1447 it folded once per
/// level of the grid, on any grid, and the albedo of dry steam runs cycled
/// between them (Wiki study 93 § 6).
#[test]
fn the_co2_kept_above_the_critical_point_never_outruns_the_air() {
    for profile in [Profile::CLIMATE, Profile::CO2_PLATEAU] {
        // 1000 airs spaced by 0.1 % of CO₂, from 450 down to 165 bar.
        let airs: Vec<(f64, f64, Option<usize>)> = (0..1000)
            .map(|step| {
                let co2 = 450.0 * 0.999_f64.powi(step);
                let (gases, t) = steam_run(co2);
                let kept = co2_kept(&gases, t, STANDARD_GRAVITY, profile)
                    .expect("an air")
                    .0;
                // The first level of the grid colder than the critical point.
                let (_, temperature) =
                    column_temperatures(&gases, t.0, 0.0, STANDARD_GRAVITY.0, profile)
                        .expect("an air");
                let crossing = temperature
                    .iter()
                    .position(|&level| level < CO2_CRITICAL_TEMPERATURE);
                (co2, kept, crossing)
            })
            .collect();
        // The sweep carries the crossing across several levels of the grid.
        let changes = airs.windows(2).filter(|w| w[0].2 != w[1].2).count();
        assert!(changes >= 3, "{changes} changes of level");
        for pair in airs.windows(2) {
            let [(c0, k0, _), (c1, k1, _)] = pair else {
                unreachable!()
            };
            let slope = (k1 / k0).ln() / (c1 / c0).ln();
            assert!(
                slope > 0.0 && slope < 1.0,
                "{profile:?}, {c0} → {c1} bar: kept {k0} → {k1} bar, slope {slope}"
            );
        }
    }
}

/// The CO₂ kept above the critical point is the adiabat's, not the
/// grid's: the grid a collapse whose CO₂ condenses searches on
/// ([`Profile::CO2_PLATEAU`]) gives what one twice as fine gives (Wiki
/// study 93 § 6), in a dry air and in airs whose water saturates on the
/// way up to the crossing or at the surface. Measured at most 2.3e-5
/// apart (1.7e-4 for [`Profile::CLIMATE`], in the wettest air).
#[test]
fn the_co2_kept_above_the_critical_point_does_not_depend_on_the_grid() {
    /// Calibration: a copy of `system::climate::COLLAPSE_TOLERANCE` (study
    /// 25), the share by which a collapsed climate's CO₂ may exceed what
    /// its surface keeps: the grid moves a collapse by less than its search
    /// resolves.
    const WITHIN: f64 = 1e-4;
    for h2o in [0.0, 0.1, 5.0] {
        for step in 0..60 {
            let (dry, t) = steam_run(450.0 * 0.98_f64.powi(step));
            let gases = PartialPressures { h2o, ..dry };
            let kept = |profile| {
                co2_kept(&gases, t, STANDARD_GRAVITY, profile)
                    .expect("an air")
                    .0
            };
            let grid = Profile::CO2_PLATEAU;
            let fine = kept(grid.on(2.0 * CO2_PLATEAU_LEVELS_PER_DECADE));
            let off = (kept(grid) / fine - 1.0).abs();
            assert!(
                off < WITHIN,
                "{} bar of CO₂, {h2o} of H₂O: {off} off {fine} bar",
                gases.co2
            );
        }
    }
}

#[test]
fn a_hazy_column_holds_its_hydrogen_and_its_trapped_ethane_and_acetylene() {
    // Titan's column as McKay, Pollack & Courtin 1989 lay it out (Appendix,
    // p. 44): Titan's mole fractions times its haze's strength above the
    // cold trap, the tropopause at the skin temperature; at and under it
    // the mixing ratio saturation leaves at the trap, never more than the
    // gas above holds, down to the ground. Its hydrogen, which nothing
    // condenses, keeps one ratio to the N₂ and the methane (Niemann et al.
    // 2010, #720). Earth's has none.
    let levels =
        |air: &PartialPressures, surface: f64, skin_k: Kelvin, gravity: MetrePerSecondSquared| {
            with_column(
                air,
                surface,
                skin_k.0,
                gravity.0,
                Profile::CLIMATE,
                None,
                |c| (0..=c.top()).map(|i| c.level(i)).collect::<Vec<_>>(),
            )
            .expect("a column")
        };
    let strength = super::super::veils::haze(&TITAN_SURFACE_AIR);
    let trap = skin(TITAN_EFFECTIVE_K);
    let titan = levels(&TITAN_SURFACE_AIR, TITAN_SURFACE_K, trap, TITAN);
    let mut trapped = 0;
    for level in &titan {
        let p = level.pressure_bar();
        for (bar, titan_share, saturation) in [
            (
                level.c2h6_bar,
                TITAN_ETHANE,
                ethane_saturation_bar as fn(f64) -> f64,
            ),
            (level.c2h2_bar, TITAN_ACETYLENE, acetylene_saturation_bar),
        ] {
            let mixed = strength * titan_share * p;
            let expected = if p < TROPOPAUSE_BAR {
                mixed
            } else {
                mixed.min(saturation(trap.0) / TROPOPAUSE_BAR * p)
            };
            assert!(
                bar > 0.0 && bar == expected,
                "{p} bar: {bar} against {expected}"
            );
            trapped += usize::from(bar < mixed);
        }
        let hydrogen = strength * TITAN_HYDROGEN * (level.gases.n2 + level.gases.ch4);
        assert!(
            level.h2_bar > 0.0 && level.h2_bar == hydrogen,
            "{p} bar: {} of hydrogen against {hydrogen}",
            level.h2_bar
        );
        // The haze's profile ends at Huygens's ground, where the column's
        // own ground sits since its levels hold all their methane (#744).
        if p < TITAN_SURFACE_AIR.total() {
            assert!(level.haze_per_ln_p > 0.0, "{p} bar");
        }
    }
    // The cold tropopause traps both under it.
    assert!(trapped > 0, "{trapped}");
    let earth = levels(&EARTH_AIR, EARTH_SURFACE_K, Kelvin(0.0), EARTH);
    assert!(earth.iter().all(|l| l.c2h6_bar == 0.0
        && l.c2h2_bar == 0.0
        && l.h2_bar == 0.0
        && l.haze_per_ln_p == 0.0
        && l.ice_per_ln_p == 0.0));
}

/// Definition: an Archean-like air for the haze ramp's check: 1 bar of
/// N₂ and 0.01 bar of CO₂ under a 288 K surface and a 255 K equilibrium
/// (Earth's), its methane set by the ratio.
const RAMP_AIR: (f64, f64, f64) = (0.01, 288.0, 255.0);

/// Definition: the relative step, either side of a bound of the haze's
/// ramp, at which the outgoing radiation is read.
const RAMP_STEP: f64 = 1e-9;

/// Definition: how far, W/m², the outgoing radiation may move across a
/// bound of the ramp over [`RAMP_STEP`]: a jump would be the haze's
/// whole effect, tenths of a W/m².
const RAMP_JUMP_W_M2: f64 = 1e-6;

#[test]
fn the_haze_ramp_keeps_the_infrared_continuous() {
    // The carbon thermostat's root (`system`'s `gain_at`) reads the haze
    // only through the column's outgoing radiation: across both bounds of
    // `veils::haze`'s ramp the haze, its ethane and acetylene and its ice
    // grow from nothing, so the radiation moves continuously.
    use super::super::veils::{HAZE_ONSET_CH4_PER_CO2, HAZE_THICK_CH4_PER_CO2};
    let cache = &mut ColumnCache::default();
    let (co2, surface, t_eq) = RAMP_AIR;
    let mut at = |r: f64| {
        let air = PartialPressures {
            n2: 1.0,
            co2,
            ch4: r * co2,
            ..PartialPressures::default()
        };
        olr(&air, surface, skin(t_eq), EARTH, Profile::CLIMATE, cache)
    };
    for bound in [HAZE_ONSET_CH4_PER_CO2, HAZE_THICK_CH4_PER_CO2] {
        let (under, over) = (at(bound * (1.0 - RAMP_STEP)), at(bound * (1.0 + RAMP_STEP)));
        assert!(
            (over - under).abs() < RAMP_JUMP_W_M2,
            "{bound}: {under} against {over}"
        );
    }
}
