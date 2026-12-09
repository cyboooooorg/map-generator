//! Tests of the star's bands: the table of spectra, its interpolation,
//! and the Sun it gives against the measured one.

use super::*;

/// Source: IAU 2015 Resolution B3, nominal solar effective temperature
/// (the value of `SOLAR_EFFECTIVE_TEMPERATURE`).
const SUN_K: f64 = 5772.0;

/// Definition: test temperature of an M dwarf, K.
const M_DWARF_K: f64 = 3300.0;

/// Definition: test temperature of a hot star, K.
const HOT_K: f64 = 20_000.0;

/// Definition: wavelength past which light counts as infrared here, m.
const INFRARED_M: f64 = 0.7e-6;

/// Definition: the temperatures the table covers, K: PHOENIX's coolest
/// model and ATLAS9's hottest row kept (see
/// `crates/science/data/SPECTRA.md`).
const TABLE_K: (f64, f64) = (2300.0, 27_000.0);

/// Definition: the metallicities the table covers, dex: the stellar
/// tables' (see `crates/science/data/SPECTRA.md`).
const TABLE_DEX: (f64, f64) = (-1.0, 0.5);

/// Calibration: the table's Sun's 200-320 nm over 320-1000 nm light
/// against TSIS-1's, in ln: the interpolation between the corrected rows
/// at 5700 and 5800 K leaves +0.00037 (measured on the branch of #877),
/// rounded up to the next 0.005; decided by the user on 2026-12-02.
const SUN_ULTRAVIOLET_TOLERANCE: f64 = 0.005;

/// Source: Pal, T. et al. 2023, ApJS 266, 41 (LOWLIB, MAST HLSP
/// doi:10.17909/kmdt-pw63, CC BY 4.0): each star's literature T_eff (K) and
/// [Fe/H] from its metadata, and its 200-320 nm over 320-1000 nm light on
/// the table's bands, from the flux corrected for scattered light and the
/// slit, not for dust (study 47 § 4); the nearest dwarf of each class
/// with a slit offset of at most 0.5 pixel and -0.7 <= [Fe/H] <= 0.35.
/// They are among the 112 dwarfs the correction was fitted on: the test
/// checks that the corrected table reaches measured stars, it is not an
/// independent validation.
const NEARBY_DWARFS: [(&str, f64, f64, f64); 6] = [
    ("GJ 892", 4828.0, 0.03, 0.00447),
    ("HD 185144", 5283.0, -0.11, 0.01499),
    ("HD 161797", 5560.0, 0.23, 0.01822),
    ("HD 114710", 5973.0, -0.04, 0.03889),
    ("HD 9826", 6269.0, 0.19, 0.04502),
    ("HD 105452", 7049.0, -0.21, 0.10754),
];

/// Calibration: two of study 47's star-to-star scatters (0.061 in ln,
/// the residual of its fit), in ln.
const DWARF_TOLERANCE: f64 = 0.12;

/// Definition: the tolerance of each row's sum, 1e-4: the table writes
/// five significant digits, so each share is off by at most 5e-6 of
/// itself, and the 240 shares of a row sum within 5e-6 of 1 (measured:
/// 4.8e-6 at most).
const SUM_TOLERANCE: f64 = 1e-4;

/// The share of `bands` whose centre lies below `cut_m`.
fn share_below(bands: &[(f64, f64)], cut_m: f64) -> f64 {
    bands
        .iter()
        .enumerate()
        .filter(|(i, _)| (band_edge_m(*i) * band_edge_m(i + 1)).sqrt() < cut_m)
        .map(|(_, b)| b.1)
        .sum()
}

/// The shares of bands 0-34 (below 319.8 nm) over bands 35-119 (319.8
/// to 1000 nm) of `bands`.
fn ultraviolet_ratio(bands: &[(f64, f64)]) -> f64 {
    let light = |r: std::ops::Range<usize>| bands[r].iter().map(|b| b.1).sum::<f64>();
    light(0..35) / light(35..120)
}

#[test]
fn the_table_holds_every_metallicity_at_every_temperature() {
    let s = &*SPECTRA;
    assert_eq!(s.metallicities, vec![-1.0, -0.5, 0.0, 0.5]);
    assert_eq!(s.temperatures.first(), Some(&TABLE_K.0));
    assert_eq!(s.temperatures.last(), Some(&TABLE_K.1));
    assert!(s.temperatures.windows(2).all(|w| w[0] < w[1]));
    for (m, row) in s.metallicities.iter().zip(&s.shares) {
        assert_eq!(row.len(), s.temperatures.len());
        for (t, shares) in s.temperatures.iter().zip(row) {
            let sum: f64 = shares.iter().sum();
            assert!((sum - 1.0).abs() < SUM_TOLERANCE, "{m} dex, {t} K: {sum}");
            assert!(shares.iter().all(|x| x.is_finite() && *x >= 0.0));
        }
    }
}

#[test]
fn the_bands_carry_all_the_light() {
    for k in [TABLE_K.0, M_DWARF_K, SUN_K, HOT_K, TABLE_K.1] {
        for dex in [TABLE_DEX.0, -0.25, SOLAR_METALLICITY, TABLE_DEX.1] {
            let s = star_bands(k, dex);
            assert_eq!(s.bands.len(), BANDS);
            let sum: f64 = s.bands.iter().map(|b| b.1).sum();
            assert!((sum - 1.0).abs() < 1e-12, "{k} K, {dex}: {sum}");
            assert!(
                s.bands
                    .iter()
                    .all(|b| b.0.is_finite() && b.1.is_finite() && b.0 >= 0.0 && b.1 >= 0.0)
            );
        }
    }
}

#[test]
fn a_cold_or_unknown_star_is_the_sun() {
    let sun = star_bands(SUN_K, SOLAR_METALLICITY);
    assert_eq!(sun.star_k, SUN_K);
    for k in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(star_bands(k, SOLAR_METALLICITY), sun, "{k}");
    }
    for dex in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(star_bands(SUN_K, dex), sun, "{dex}");
    }
}

#[test]
fn a_star_outside_the_table_takes_its_edge() {
    let bands = |k: f64, dex: f64| star_bands(k, dex).bands;
    assert_eq!(bands(1000.0, 0.0), bands(TABLE_K.0, 0.0));
    assert_eq!(bands(60_000.0, 0.0), bands(TABLE_K.1, 0.0));
    assert_eq!(bands(SUN_K, -3.0), bands(SUN_K, TABLE_DEX.0));
    assert_eq!(bands(SUN_K, 2.0), bands(SUN_K, TABLE_DEX.1));
}

#[test]
fn a_grid_point_is_its_row() {
    let s = &*SPECTRA;
    for (mi, m) in s.metallicities.iter().enumerate() {
        for (ti, t) in s.temperatures.iter().enumerate() {
            let row = &s.shares[mi][ti];
            let total: f64 = row.iter().sum();
            let bands = star_bands(*t, *m).bands;
            for (b, x) in bands.iter().zip(row) {
                assert!((b.1 - x / total).abs() < 1e-15, "{m} dex, {t} K");
            }
        }
    }
}

#[test]
fn a_red_star_puts_its_light_in_the_infrared() {
    let share =
        |k: f64| -> f64 { 1.0 - share_below(&star_bands(k, SOLAR_METALLICITY).bands, INFRARED_M) };
    assert!(share(M_DWARF_K) > share(SUN_K));
    assert!(share(SUN_K) > share(HOT_K));
}

#[test]
#[should_panic(expected = "the table's bands are not the shortwave's")]
fn a_table_on_other_bands_is_refused() {
    check_layout(&["bands", "240", "2e-7", "4e-6"], 0);
}

#[test]
fn the_tables_sun_gives_tsis_ultraviolet() {
    let table = ultraviolet_ratio(&star_bands(SUN_K, SOLAR_METALLICITY).bands);
    let tsis = ultraviolet_ratio(&measured_sun());
    assert!(
        (table / tsis).ln().abs() <= SUN_ULTRAVIOLET_TOLERANCE,
        "{table} {tsis}"
    );
}

#[test]
fn the_table_lights_nearby_dwarfs_as_stis_measures_them() {
    for (name, t, z, measured) in NEARBY_DWARFS {
        let table = ultraviolet_ratio(&star_bands(t, z).bands);
        assert!(
            (table / measured).ln().abs() <= DWARF_TOLERANCE,
            "{name}: {table} against {measured}"
        );
    }
}

/// Source: the Balmer share, 912 to 3646 Å over `σ T_eff⁴`, of PHOENIX
/// HiRes spectra at [M/H] 0 and log g 4.0, integrated by trapezoids
/// independently of `tools/stellar-spectra`, and of the ATLAS9 splice
/// (13 000 and 27 000 K): Wiki study 72, § 6, `(T_eff in K, share,
/// rounding)`, the rounding being half a unit of the study's last digit.
const STUDY_72_SHARES: [(f64, f64, f64); 6] = [
    (7_000.0, 0.1185, 0.5e-4),
    (8_400.0, 0.2117, 0.5e-4),
    (10_000.0, 0.3709, 0.5e-4),
    (12_000.0, 0.5430, 0.5e-4),
    (13_000.0, 0.633, 0.5e-3),
    (27_000.0, 0.92, 0.5e-2),
];

#[test]
fn the_balmer_share_is_study_72s() {
    for (t, share, rounding) in STUDY_72_SHARES {
        let ours = balmer_share(Kelvin(t), Dex(0.0));
        assert!(
            (ours - share).abs() <= rounding,
            "{t} K: {ours} against {share}"
        );
    }
    // Held at the table's edges.
    assert_eq!(
        balmer_share(Kelvin(40_000.0), Dex(2.0)),
        balmer_share(Kelvin(27_000.0), Dex(0.5))
    );
    assert_eq!(
        balmer_share(Kelvin(1_000.0), Dex(-3.0)),
        balmer_share(Kelvin(2_300.0), Dex(-1.0))
    );
}
