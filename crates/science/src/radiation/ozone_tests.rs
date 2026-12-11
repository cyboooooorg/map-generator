//! Tests of ozone's column and cross-sections against their sources:
//! Serdyuchenko et al. 2014's measured peaks, Rugheimer et al. 2013's and
//! Segura et al. 2005's columns.

use super::*;
use crate::radiation::starlight::band_edge_m;
use crate::radiation::test_points::{DRY_AIR_MOLAR_MASS, dobson_column};

/// Source: the Hartley band's peak at 223 K, 1.165e-17 cm² at 255.3 nm
/// (Serdyuchenko et al. 2014, data file `serdyuchenkogorshelev5digits.dat`,
/// as `docs/science/ozone.md`, "What ozone absorbs", reads it).
const HARTLEY_PEAK: (f64, f64) = (255.3e-9, 1.165e-17);

/// Source: the Chappuis band's peak at 223 K, 5.16e-21 cm² at 602.5 nm
/// (same file and page).
const CHAPPUIS_PEAK: (f64, f64) = (602.5e-9, 5.16e-21);

/// Source: the Hartley band's peak at 233 K, 1.165e-17 cm² at 255.45 nm,
/// and the Chappuis band's, 5.153e-21 cm² at 602.4 nm (same file and
/// page).
const PEAKS_233_K: [(f64, f64); 2] = [(255.45e-9, 1.165e-17), (602.4e-9, 5.153e-21)];

/// Source: how far the Hartley maximum and the Chappuis band move from 193
/// to 293 K, under 1 % (Serdyuchenko et al. 2014, p. 626: 0.5 to 1 % for
/// the Hartley maximum, under 1 % for the Chappuis band).
const PEAK_SHIFT_193_293_K: f64 = 0.01;

/// Definition: how far a band's highest g-point may lie from the peak the
/// band holds, relative: the source's rounding to four digits, 1e-3.
const PEAK_TOLERANCE: f64 = 1e-3;

/// Source: Rugheimer et al. 2013, Table 2: the column, cm⁻², of an
/// Earth-like planet at present O₂ around each grid star (effective
/// temperature, K) and around the Sun (5.3e18).
const RUGHEIMER_TABLE_2: [(f64, f64); 12] = [
    (7000.0, 1.2e19),
    (6750.0, 1.1e19),
    (6500.0, 9.6e18),
    (6250.0, 8.3e18),
    (6000.0, 7.3e18),
    (5750.0, 5.1e18),
    (5500.0, 3.2e18),
    (5250.0, 4.1e18),
    (5000.0, 3.3e18),
    (4750.0, 2.6e18),
    (4500.0, 2.6e18),
    (4250.0, 3.5e18),
];

/// Source: Rugheimer et al. 2013, Table 2, the Sun's column, cm⁻².
const RUGHEIMER_SUN: f64 = 5.3e18;

/// Source: Segura et al. 2005, Table 2: the column, cm⁻², around the
/// quiescent model M dwarfs (effective temperature, K) and the Sun
/// (8.4e18).
const SEGURA_TABLE_2: [(f64, f64); 3] = [(3100.0, 1.2e18), (3400.0, 2.4e18), (3650.0, 3.2e18)];

/// Source: Segura et al. 2005, Table 2, the Sun's column, cm⁻².
const SEGURA_SUN: f64 = 8.4e18;

/// Earth's O₂ (`balance::EARTH_DRY_AIR`, about 0.207 bar).
const EARTH_O2: Bar = Bar(crate::balance::EARTH_DRY_AIR.o2);

/// Definition: the tolerance of an identity.
const EXACT: f64 = 1e-9;

/// Source: one Dobson unit, 2.687e16 molecules per cm² (Cooke et al. 2022,
/// §3.1).
const COOKE_DOBSON_UNIT: f64 = 2.687e16;

/// The band (bluest first) that holds `lambda_m`.
fn band_of(lambda_m: f64) -> usize {
    (0..BANDS)
        .find(|&b| band_edge_m(b) <= lambda_m && lambda_m < band_edge_m(b + 1))
        .expect("a wavelength inside the bands")
}

#[test]
fn the_bands_keep_serdyuchenkos_peaks() {
    let table = &*CROSS_SECTIONS;
    assert!((table.weights.iter().sum::<f64>() - 1.0).abs() < EXACT);
    let check = |t_k: f64, (lambda_m, peak): (f64, f64)| {
        let band = &table.at(t_k)[band_of(lambda_m)];
        let top = band[G - 1];
        println!("{t_k} K, {lambda_m:e} m: {top:e} cm² against {peak:e}");
        assert!((top / peak - 1.0).abs() <= PEAK_TOLERANCE, "{band:?}");
        // The g-points are sorted, and none passes the peak.
        assert!(band.windows(2).all(|w| w[0] <= w[1]), "{band:?}");
    };
    check(OZONE_LAYER_K, HARTLEY_PEAK);
    check(OZONE_LAYER_K, CHAPPUIS_PEAK);
    for peak in PEAKS_233_K {
        check(233.0, peak);
    }
    // From 223 to 233 K the peak bands move by less than they do from 193
    // to 293 K.
    for (lambda_m, _) in [HARTLEY_PEAK, CHAPPUIS_PEAK] {
        let b = band_of(lambda_m);
        let (cold, warm) = (table.at(OZONE_LAYER_K)[b], table.at(233.0)[b]);
        for (c, w) in cold.iter().zip(&warm) {
            assert!(
                (w / c - 1.0).abs() < PEAK_SHIFT_193_293_K,
                "{cold:?} {warm:?}"
            );
        }
    }
    // No band holds more than the Hartley peak, and nothing past 1.1 µm.
    let most = table
        .at(OZONE_LAYER_K)
        .iter()
        .flatten()
        .copied()
        .fold(0.0, f64::max);
    assert!(most <= HARTLEY_PEAK.1 * (1.0 + PEAK_TOLERANCE), "{most}");
    assert!(
        table.at(OZONE_LAYER_K)[band_of(1.2e-6)..]
            .iter()
            .flatten()
            .all(|s| *s == 0.0)
    );
}

#[test]
fn a_dobson_unit_is_cookes() {
    let per_du = molecules_per_cm2(DobsonUnit(1.0));
    assert!((per_du / COOKE_DOBSON_UNIT - 1.0).abs() < 1e-3, "{per_du}");
}

#[test]
fn the_column_follows_rugheimers_and_seguras_ratios() {
    let column = |t: f64| ozone_column(EARTH_O2, Kelvin(t)).0;
    // The Sun gives Earth's 300 DU.
    assert!((column(SOLAR_EFFECTIVE_TEMPERATURE.0) - 300.0).abs() < EXACT);
    for (t, c) in RUGHEIMER_TABLE_2 {
        let expected = 300.0 * c / RUGHEIMER_SUN;
        assert!((column(t) - expected).abs() < EXACT, "{t} K: {}", column(t));
    }
    for (t, c) in SEGURA_TABLE_2 {
        let expected = 300.0 * c / SEGURA_SUN;
        assert!((column(t) - expected).abs() < EXACT, "{t} K: {}", column(t));
    }
    // Held past the ends of the grid.
    assert_eq!(column(2300.0), column(3100.0));
    assert_eq!(column(27_000.0), column(7000.0));
    // Linear between two grid points.
    let mid = 0.5 * (column(6000.0) + column(6250.0));
    assert!((column(6125.0) - mid).abs() < EXACT);
}

#[test]
fn an_air_without_oxygen_holds_no_ozone() {
    for o2 in [0.0, -1e-12, f64::NAN] {
        assert_eq!(ozone_column(Bar(o2), SOLAR_EFFECTIVE_TEMPERATURE).0, 0.0);
    }
    // Any O₂ holds a modern air's column.
    assert_eq!(
        ozone_column(Bar(1e-6), SOLAR_EFFECTIVE_TEMPERATURE),
        EARTH_OZONE_COLUMN
    );
    // A star of no temperature is the Sun.
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(ozone_column(EARTH_O2, Kelvin(t)), EARTH_OZONE_COLUMN);
    }
}

/// Source: the weighted ozone column of RFMIP's 100 present-day sites,
/// 293.9 DU (Pincus et al. 2016, GMD 9, 3447; each site's column from
/// `crates/science/data/rfmip-longwave.tsv` integrated linear in `ln p`
/// and weighted by its `profile_weight`, as the tier-3
/// `column::rfmip_tests` print it; study 54 § 1's 294.6 DU came from an
/// earlier integration), laid from [`GLOBAL_OZONE`]'s first row,
/// 1.013 bar.
const RFMIP_GLOBAL_COLUMN: (f64, f64) = (1.013, 293.9);

/// Calibration: how far [`GLOBAL_OZONE`]'s own column (294.40 DU) may lie
/// from [`RFMIP_GLOBAL_COLUMN`] (+0.17 %), relative: 1 %, a chosen bound
/// for the sites read at the table's 42 pressures, its four digits and
/// the sites' own surfaces (the bound the U.S. Standard shape's test
/// took before #878); no source gives the error of such a reading
/// (`docs/science/ozone.md`, calibration 5).
const GLOBAL_COLUMN_TOLERANCE: f64 = 0.01;

/// The global shape holds RFMIP's weighted column: reading the sites at
/// 42 pressures keeps the ozone they hold (Wiki study 55 § 1).
#[test]
fn the_global_shape_holds_rfmips_column() {
    let (surface, column) = RFMIP_GLOBAL_COLUMN;
    let own = dobson_column(
        |p| shape_mixing_ratio(p) * p,
        surface,
        crate::constants::STANDARD_GRAVITY.0,
    );
    assert!(
        (own / column - 1.0).abs() < GLOBAL_COLUMN_TOLERANCE,
        "{own} DU against {column}"
    );
}

/// The field [`GLOBAL_OZONE`] is read from: RFMIP's 100 present-day sites
/// (`crates/science/data/RFMIP.md`), each an `S` row (its weight third)
/// followed by its `L` rows (pressure in Pa second, ozone in mol/mol
/// fifth), from the surface up.
const RFMIP_FIELD: &str = include_str!("../../data/rfmip-longwave.tsv");

/// Definition: how far a row of [`GLOBAL_OZONE`] may lie from the mean it
/// rounds, relative: half a unit of its fifth significant digit over a
/// mantissa of at least 1, 5e-5.
const TABLE_ROUNDING: f64 = 5e-5;

/// A site's ozone at `p_bar`: linear in `ln p` between its levels, held
/// at its ends, as Wiki study 55 § 1 reads it.
fn site_ozone(levels: &[(f64, f64)], p_bar: f64) -> f64 {
    let (first, last) = (levels[0], levels[levels.len() - 1]);
    if p_bar >= first.0 {
        return first.1;
    }
    if p_bar <= last.0 {
        return last.1;
    }
    let i = levels.partition_point(|l| l.0 > p_bar);
    let (a, b) = (levels[i - 1], levels[i]);
    a.1 + (p_bar / a.0).ln() / (b.0 / a.0).ln() * (b.1 - a.1)
}

/// Every row of [`GLOBAL_OZONE`] is the `profile_weight` mean of RFMIP's
/// sites at its pressure (Wiki study 55 § 1), so that a typo in one row,
/// which the column test cannot see, fails, and the table can be built
/// again from the field.
#[test]
fn the_global_shape_is_rfmips_weighted_sites() {
    let mut sites: Vec<(f64, Vec<(f64, f64)>)> = Vec::new();
    for line in RFMIP_FIELD.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "S" => sites.push((f[2].parse().expect("a weight"), Vec::new())),
            "L" => sites.last_mut().expect("a site before its levels").1.push((
                f[1].parse::<f64>().expect("a pressure") / PASCALS_PER_BAR,
                f[4].parse().expect("an ozone mixing ratio"),
            )),
            _ => {}
        }
    }
    assert_eq!(sites.len(), 100);
    for &(p, row) in &GLOBAL_OZONE {
        let mean: f64 = sites.iter().map(|(w, l)| w * site_ozone(l, p)).sum();
        assert!(
            (row / mean - 1.0).abs() < TABLE_ROUNDING,
            "{p} bar: the table holds {row}, the sites {mean}"
        );
    }
}

#[test]
fn a_laid_out_column_holds_its_dobson_units() {
    // Calibration 5: the shape scaled to the column, from the surface to
    // space, on Earth's air, a thin air and a thick one.
    let g = crate::constants::STANDARD_GRAVITY.0;
    for surface in [0.006, 1.013, 90.0] {
        let profile = OzoneProfile::of(EARTH_OZONE_COLUMN, surface, DRY_AIR_MOLAR_MASS, g);
        assert!(profile.holds());
        let column = dobson_column(|p| profile.bar_at(p), surface, g);
        assert!(
            (column / EARTH_OZONE_COLUMN.0 - 1.0).abs() < 1e-3,
            "{surface} bar: {column} DU"
        );
    }
    assert!(!OzoneProfile::of(DobsonUnit(0.0), 1.0, DRY_AIR_MOLAR_MASS, g).holds());
    assert_eq!(OzoneProfile::NONE.bar_at(0.01), 0.0);
}

/// Definition: the temperatures of Serdyuchenko et al. 2014's file, K, 193
/// to 293 K in steps of 10 K (its header).
const FILE_TEMPERATURES_K: [f64; 11] = [
    193.0, 203.0, 213.0, 223.0, 233.0, 243.0, 253.0, 263.0, 273.0, 283.0, 293.0,
];

#[test]
fn the_table_holds_eleven_temperatures() {
    let mut held = CROSS_SECTIONS.temperatures.clone();
    held.sort_by(f64::total_cmp);
    assert_eq!(held, FILE_TEMPERATURES_K);
    // Sorted at parse time, whatever the order of the rows.
    assert_eq!(CROSS_SECTIONS.temperatures, FILE_TEMPERATURES_K);
}

#[test]
fn sigma_is_the_table_at_its_temperatures() {
    let table = &*CROSS_SECTIONS;
    for t in FILE_TEMPERATURES_K {
        for b in 0..BANDS {
            assert_eq!(table.sigma(b, t), Some(table.at(t)[b]), "{t} K, band {b}");
        }
        assert_eq!(table.sigma(BANDS, t), None);
    }
}

#[test]
fn sigma_is_linear_between_temperatures() {
    let table = &*CROSS_SECTIONS;
    let b = band_of(HARTLEY_PEAK.0);
    let (cold, warm) = (table.at(223.0)[b], table.at(233.0)[b]);
    let mid = table.sigma(b, 228.0).unwrap();
    for g in 0..G {
        let mean = 0.5 * (cold[g] + warm[g]);
        assert!((mid[g] / mean - 1.0).abs() < 1e-15, "g {g}: {mid:?}");
    }
}

#[test]
fn sigma_is_held_outside_the_table() {
    let table = &*CROSS_SECTIONS;
    for b in [0, band_of(HARTLEY_PEAK.0), band_of(CHAPPUIS_PEAK.0)] {
        assert_eq!(table.sigma(b, 150.0), Some(table.at(193.0)[b]));
        assert_eq!(table.sigma(b, 320.0), Some(table.at(293.0)[b]));
    }
}
