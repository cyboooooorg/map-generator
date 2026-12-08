use super::*;

/// Source: the age of Lopez & Fortney 2014 Table 3, 1 Gyr.
const TABLE_3_AGE: Gyr = Gyr(1.0);

/// Source: the age of Lopez & Fortney 2014 Table 4, 10 Gyr.
const TABLE_4_AGE: Gyr = Gyr(10.0);

/// Source: Lopez & Fortney 2014 (ApJ 792, 1), Table 3 ("Low Mass Planet
/// Radii at 1 Gyr, Solar Metallicity"), three printed cells as
/// (flux F⊕, mass M⊕, envelope %, radius R⊕): row 10 F⊕ / 2.4 M⊕, column
/// 0.5 %: 1.86; row 0.1 F⊕ / 13 M⊕, column 5 %: 3.11; row 1000 F⊕ /
/// 1 M⊕, column 20 %: 8.75. Read on 2026-11-21 in the ar5iv rendering of
/// arXiv:1311.0329 (the page whose sha256 `GIANTS.md` records).
const TABLE_3_CELLS: [(f64, f64, f64, f64); 3] = [
    (10.0, 2.4, 0.5, 1.86),
    (0.1, 13.0, 5.0, 3.11),
    (1000.0, 1.0, 20.0, 8.75),
];

/// Definition: half the last printed digit of the table (0.01 R⊕).
const PRINTED_PRECISION: f64 = 0.005;

/// Definition: percent to fraction.
const PER_CENT: f64 = 100.0;

/// Source: Lopez & Fortney 2014 Table 3, row 10 F⊕, columns 2.4 and
/// 3.6 M⊕ at 1 %: 2.08 and 2.12 R⊕ (mass, radius).
const MASS_NEIGHBOURS: [(f64, f64); 2] = [(2.4, 2.08), (3.6, 2.12)];

/// Source: Lopez & Fortney 2014 Table 3, row 10 F⊕ / 5.5 M⊕, columns
/// 1 % and 2 %: 2.19 and 2.45 R⊕ (envelope %, radius).
const ENVELOPE_NEIGHBOURS: [(f64, f64); 2] = [(1.0, 2.19), (2.0, 2.45)];

/// Source: Lopez & Fortney 2014 Table 3, column 1 % at 5.5 M⊕, rows
/// 10 and 1000 F⊕: 2.19 and 2.52 R⊕ (flux, radius).
const FLUX_NEIGHBOURS: [(f64, f64); 2] = [(10.0, 2.19), (1000.0, 2.52)];

/// Source: Lopez & Fortney 2014, row 10 F⊕ / 5.5 M⊕, column 1 %: 2.19 R⊕
/// at 1 Gyr (Table 3) and 2.13 R⊕ at 10 Gyr (Table 4).
const AGE_NEIGHBOURS: [(f64, f64); 2] = [(1.0, 2.19), (10.0, 2.13)];

/// Source: a printed node of Table 3 used as the fixed coordinates when
/// another axis varies: 10 F⊕, 5.5 M⊕, 1 %.
const NODE: (f64, f64, f64) = (10.0, 5.5, 1.0);

/// Definition: half the lowest tabulated fraction, 5e-5.
const HALF_LOWEST: f64 = 5e-5;

/// Definition: a mass below the tables' 1 M⊕.
const LIGHT: EarthMass = EarthMass(0.5);

/// Definition: an envelope above the tables' 20 %.
const TOO_THICK: f64 = 0.25;

/// Definition: a mass above the law's 30 M⊕ (`EXTRAPOLATED_MAX_MASS`).
const TOO_HEAVY: EarthMass = EarthMass(35.0);

/// Source: the Neptunes of 20 to 30 M⊕ in Lopez & Fortney 2014 Table 1,
/// as (name, mass M⊕, H/He % of their models, measured radius R⊕, its
/// sigma on the side the law lands, GJ 436 b's +0.09 of +0.09/-0.10):
/// GJ 436 b, Kepler-4 b, HAT-P-11 b (Wiki study 64, § 4). K2-27 b, the
/// study's fourth, is not in Table 1 and weighs over 30 M⊕.
const NEPTUNES: [(&str, f64, f64, f64, f64); 3] = [
    ("GJ 436 b", 23.0, 12.0, 4.22, 0.09),
    ("Kepler-4 b", 24.5, 7.7, 4.00, 0.21),
    ("HAT-P-11 b", 26.2, 15.1, 4.73, 0.15),
];

/// Source: the bolometric fluxes (F⊕) and ages (Gyr) of [`NEPTUNES`], in
/// its order, NASA Exoplanet Archive `pscomppars` (read 2026-12-08):
/// GJ 436 b 29 F⊕ (ExoFOP), 6 Gyr (Kokori et al. 2023); Kepler-4 b
/// 1245 F⊕ (Berger et al. 2018), 4.5 Gyr (Borucki et al. 2010); HAT-P-11 b
/// 101 F⊕ (Berger et al. 2018), 2.69 Gyr (Bourrier et al. 2023).
const NEPTUNE_FLUXES_AND_AGES: [(f64, f64); 3] = [(29.0, 6.0), (1245.0, 4.5), (101.0, 2.69)];

fn fraction(percent: f64) -> Fraction {
    Fraction::new(percent / PER_CENT).unwrap()
}

/// Lopez & Fortney's planet radius: their Eq. 1 core plus the thickness.
fn radius(mass: f64, percent: f64, flux: f64, age: Gyr) -> f64 {
    let f = fraction(percent);
    let thickness = envelope_thickness(EarthMass(mass), f, EarthFlux(flux), age).unwrap();
    (mass * (1.0 - f.get())).powf(CORE_RADIUS_EXPONENT) + thickness.0
}

fn geometric_mean([(a, _), (b, _)]: [(f64, f64); 2]) -> f64 {
    (a * b).sqrt()
}

fn between(value: f64, [(_, a), (_, b)]: [(f64, f64); 2]) -> bool {
    value > a.min(b) && value < a.max(b)
}

#[test]
fn table_nodes_are_returned_exactly() {
    for (flux, mass, percent, printed) in TABLE_3_CELLS {
        let r = radius(mass, percent, flux, TABLE_3_AGE);
        assert!(
            (r - printed).abs() < PRINTED_PRECISION,
            "{flux} F⊕, {mass} M⊕, {percent} %: {r} against {printed}"
        );
    }
}

#[test]
fn between_nodes_the_radius_lies_between_them() {
    let (flux, mass, percent) = NODE;
    let by_mass = radius(geometric_mean(MASS_NEIGHBOURS), percent, flux, TABLE_3_AGE);
    assert!(between(by_mass, MASS_NEIGHBOURS), "mass: {by_mass}");
    let by_envelope = radius(mass, geometric_mean(ENVELOPE_NEIGHBOURS), flux, TABLE_3_AGE);
    assert!(
        between(by_envelope, ENVELOPE_NEIGHBOURS),
        "envelope: {by_envelope}"
    );
    let by_flux = radius(mass, percent, geometric_mean(FLUX_NEIGHBOURS), TABLE_3_AGE);
    assert!(between(by_flux, FLUX_NEIGHBOURS), "flux: {by_flux}");
    let by_age = radius(mass, percent, flux, Gyr(geometric_mean(AGE_NEIGHBOURS)));
    assert!(between(by_age, AGE_NEIGHBOURS), "age: {by_age}");
}

/// A calibrated rule (below the tables' 1e-4 the thickness scales with
/// the fraction), not a published value.
#[test]
fn calibrated_thickness_goes_to_zero_below_the_tables() {
    let (flux, mass, _) = NODE;
    let at = |f: Fraction| {
        envelope_thickness(EarthMass(mass), f, EarthFlux(flux), TABLE_3_AGE)
            .unwrap()
            .0
    };
    let lowest = at(LOWEST_TABULATED);
    assert!(lowest > 0.0);
    let half = at(Fraction::new(HALF_LOWEST).unwrap());
    assert!((half - lowest / 2.0).abs() < f64::EPSILON * lowest);
    assert_eq!(at(Fraction::new(0.0).unwrap()), 0.0);
}

#[test]
fn a_light_planet_reads_the_1_earth_mass_row() {
    let (flux, _, percent) = NODE;
    let at = |mass| envelope_thickness(mass, fraction(percent), EarthFlux(flux), TABLE_3_AGE);
    assert_eq!(at(LIGHT).unwrap(), at(MIN_MASS).unwrap());
}

#[test]
fn above_20_percent_is_refused() {
    let (flux, mass, _) = NODE;
    let envelope = Fraction::new(TOO_THICK).unwrap();
    let refused = envelope_thickness(EarthMass(mass), envelope, EarthFlux(flux), TABLE_3_AGE);
    assert_eq!(
        refused,
        Err(EnvelopeError::OutOfTable {
            mass: EarthMass(mass),
            envelope
        })
    );
}

/// Above the tables' 20 M⊕, the tables scaled by Eq. 3's mass exponent
/// give each measured Neptune of 20 to 30 M⊕ its radius within one sigma
/// (Wiki study 64, § 4).
#[test]
fn neptunes_are_read_above_the_tables() {
    for ((name, mass, percent, measured, sigma), (flux, age)) in
        NEPTUNES.into_iter().zip(NEPTUNE_FLUXES_AND_AGES)
    {
        let r = radius(mass, percent, flux, Gyr(age));
        assert!(
            (r - measured).abs() <= sigma,
            "{name}: {r} R⊕, measured {measured} +/- {sigma}"
        );
    }
}

#[test]
fn the_law_reads_up_to_its_own_bound() {
    let (flux, _, percent) = NODE;
    let read = envelope_thickness(
        EXTRAPOLATED_MAX_MASS,
        fraction(percent),
        EarthFlux(flux),
        TABLE_4_AGE,
    );
    assert!(read.is_ok(), "{read:?}");
}

#[test]
fn above_30_earth_masses_is_refused() {
    let (flux, _, percent) = NODE;
    let refused = envelope_thickness(TOO_HEAVY, fraction(percent), EarthFlux(flux), TABLE_4_AGE);
    assert!(matches!(refused, Err(EnvelopeError::OutOfTable { .. })));
}

#[test]
fn every_value_is_finite_and_positive_across_the_grid() {
    for mass in [0.1, 1.0, 3.0, 20.0] {
        for envelope in [1e-6, 1e-4, 3e-3, 0.2] {
            for flux in [0.0, 0.1, 50.0, 1e5] {
                for age in [0.0, 0.1, 4.5, 20.0] {
                    let t = envelope_thickness(
                        EarthMass(mass),
                        Fraction::new(envelope).unwrap(),
                        EarthFlux(flux),
                        Gyr(age),
                    )
                    .unwrap();
                    assert!(
                        t.0.is_finite() && t.0 > 0.0,
                        "{mass} {envelope} {flux} {age}"
                    );
                }
            }
        }
    }
}

#[test]
fn lammer_bounds_hit_the_grid_rows() {
    for row in &LAMMER_2014[..LAMMER_2014.len() - 1] {
        let (low, high) = lammer_bounds(row.0).unwrap();
        assert!((low / row.1 - 1.0).abs() < 1e-12, "{row:?}: {low}");
        assert!((high / row.2 - 1.0).abs() < 1e-12, "{row:?}: {high}");
    }
}

#[test]
fn lammer_bounds_lie_between_their_rows() {
    // Log-linear between 1 and 2 M⊕: the geometric means at their geometric mean.
    let (low, high) = lammer_bounds(2f64.sqrt()).unwrap();
    assert!((low / (8.1e-6f64 * 6.1e-5).sqrt() - 1.0).abs() < 1e-12);
    assert!((high / (2.5e-2f64 * 0.11).sqrt() - 1.0).abs() < 1e-12);
}

#[test]
fn lammer_bounds_are_none_outside_the_grid() {
    for mass in [0.05, 5.0, 6.0, f64::NAN] {
        assert_eq!(lammer_bounds(mass), None, "{mass}");
    }
}
