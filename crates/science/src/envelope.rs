//! Thickness of a mini-Neptune's hydrogen-helium envelope, read in the
//! tables of Lopez & Fortney 2014 ("Understanding the Mass-Radius Relation
//! for Sub-Neptunes", ApJ 792, 1, arXiv:1311.0329), Tables 2 to 4 (solar
//! metallicity, 100 Myr, 1 Gyr and 10 Gyr).
//!
//! The table is `crates/science/data/mini-neptunes-lopez2014.tsv`; its
//! provenance, units and validity limits are in
//! `crates/science/data/GIANTS.md`. The study behind the choices is
//! `docs/superpowers/studies/2026-11-21-planet-model-2a/giants-and-envelopes.md`
//! (§2.1 the model, §2.2 the tables, §2.4 the proposal).
//!
//! The tables give the planet radius at 20 mbar (core, convective envelope
//! and the isothermal atmosphere above it). The thickness is that radius
//! minus the authors' own core radius (their Eq. 1), so that a caller adds
//! it to a core of its own.

use crate::numeric::{bracket, clamp_to};
use crate::units::{EarthFlux, EarthMass, EarthRadius, Fraction, Gyr};
use std::sync::LazyLock;

/// The Lopez & Fortney 2014 Tables 2 to 4, 792 rows.
const TABLE: &str = include_str!("../data/mini-neptunes-lopez2014.tsv");

/// Source: Lopez & Fortney 2014 Tables 2 to 4, the first envelope column,
/// 0.01 % of the planet mass.
pub const LOWEST_TABULATED: Fraction = Fraction::new(1e-4).unwrap();

/// Source: Lopez & Fortney 2014 Tables 2 to 4, the last envelope column,
/// 20 % of the planet mass.
pub const HIGHEST_TABULATED: Fraction = Fraction::new(0.20).unwrap();

/// Source: Lopez & Fortney 2014 Tables 2 to 4, the lightest mass row,
/// 1 M⊕.
pub const MIN_MASS: EarthMass = EarthMass(1.0);

/// Source: Lopez & Fortney 2014 Tables 2 to 4, the heaviest mass row,
/// 20 M⊕.
pub const MAX_MASS: EarthMass = EarthMass(20.0);

/// Calibration: the heaviest planet the law reads, 30 M⊕, past the
/// tables' [`MAX_MASS`] by Eq. 3's mass exponent. Lopez & Fortney 2014
/// fit Eq. 3 on their models of 1 to 20 M⊕ and state no range for it; the
/// extrapolation holds within one sigma
/// on GJ 436 b, Kepler-4 b and HAT-P-11 b (23 to 26.2 M⊕) and within 2 %
/// on K2-27 b (30.9 M⊕), and no source bounds it further. Its own bound,
/// apart from the ice/gas giant edge of the draw (Wiki study 65, § 3 and
/// § 5; page [What are planets made of?](../../../docs/science/planet-interiors.md#mini-neptunes-and-their-envelopes),
/// calibrations of the envelope's thickness).
pub const EXTRAPOLATED_MAX_MASS: EarthMass = EarthMass(30.0);

/// Source: Lopez & Fortney 2014 Eq. 1, the radius of their Earth-like
/// core, `R_core = (M_core / M⊕)^0.25` R⊕ ("to within about 2 %"; study
/// §2.1).
const CORE_RADIUS_EXPONENT: f64 = 0.25;

/// Source: Lopez & Fortney 2014 Eq. 3, the exponent of the planet mass in
/// their fit of the envelope thickness, `R_env ∝ M^−0.21`. Above
/// [`MAX_MASS`] the thickness read at [`MAX_MASS`] is scaled by
/// `(M / MAX_MASS)^−0.21`: Eq. 3 anchored on the tables (the ratio of Eq. 3
/// at `M` to Eq. 3 at 20 M⊕, at the same envelope, flux and age), checked
/// within one sigma (under 2 %) against GJ 436 b, Kepler-4 b and
/// HAT-P-11 b at the NASA Exoplanet Archive's fluxes and ages (Wiki study
/// 64, § 4). Eq. 3 fits their enhanced-opacity models and the
/// tables are solar metallicity; between the tables' 13 and 20 M⊕ rows
/// (5 to 20 % of gas) the thickness falls as `M^−0.15` on average, from
/// −0.37 to +0.01, so −0.21 lies inside what the tables do.
const ENVELOPE_MASS_EXPONENT: f64 = -0.21;

/// Definition: percent to fraction, the unit of the table's envelope
/// column.
const PER_CENT: f64 = 100.0;

/// Source: Lammer et al. 2014, "Origin and loss of nebula-captured
/// hydrogen envelopes from sub- to super-Earths in the habitable zone of
/// Sun-like stars" (MNRAS, arXiv:1401.2765), Tables 1 to 3 p. 4-5: for a
/// rocky core of each mass (M_E) in a nebula at 1 au, the minimum and
/// maximum envelope mass fraction over the grid of dust depletion
/// (0.001 to 0.1) and accretion rate (1e-5 to 1e-8 per year), as tabulated
/// in `draw-bounds.md` section 4a. Rows: (core mass, minimum, maximum).
pub const LAMMER_2014: [(f64, f64, f64); 6] = [
    (0.1, 4.4e-8, 1.0e-4),
    (0.5, 1.5e-6, 5.9e-3),
    (1.0, 8.1e-6, 2.5e-2),
    (2.0, 6.1e-5, 0.11),
    (3.0, 2.0e-4, 0.33),
    (5.0, 8.7e-4, 0.35),
];

/// Why an envelope cannot be read in the tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnvelopeError {
    /// The mass is above [`EXTRAPOLATED_MAX_MASS`] (or not a positive finite number),
    /// or the envelope above [`HIGHEST_TABULATED`].
    OutOfTable { mass: EarthMass, envelope: Fraction },
}

impl std::fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutOfTable { mass, envelope } => write!(
                f,
                "science.envelope.out-of-table: mass={}, envelope={}",
                mass.0,
                envelope.get()
            ),
        }
    }
}

impl std::error::Error for EnvelopeError {}

/// The thickness of the hydrogen-helium envelope of a planet of
/// `total_mass`, `envelope` of it in hydrogen and helium, under the
/// bolometric `flux` of its star at `age`: the table radius at 20 mbar
/// minus Lopez & Fortney's core radius `M_core^0.25` (their Eq. 1, with
/// `M_core = (1 − envelope) total_mass`). The caller adds it to its own
/// core.
///
/// The radius is interpolated linearly in `log mass`, `log envelope`,
/// `log flux` and `log age`. The flux is clamped to 0.1 to 1000 F⊕ and the
/// age to 0.1 to 10 Gyr. A planet below [`MIN_MASS`] is read at
/// [`MIN_MASS`] (see `mass_read`); one above [`MAX_MASS`], up to
/// [`EXTRAPOLATED_MAX_MASS`], is read at [`MAX_MASS`] and its thickness scaled
/// by `(M / MAX_MASS)^−0.21` (see [`ENVELOPE_MASS_EXPONENT`]); an envelope below [`LOWEST_TABULATED`]
/// scales the thickness at [`LOWEST_TABULATED`] down to zero (see
/// `below_the_tables`). The thickness is never negative: at every node the
/// table radius exceeds the core radius; the core radius is convex in
/// `log mass`, so it stays under its interpolation along that axis; along
/// the envelope axis it is concave in `log f` and may exceed its
/// interpolation, by less than the least margin of a node's radius over its core,
/// 0.0053 R⊕ (20 M⊕, 0.01 %, 0.1 F⊕, 1 Gyr).
///
/// # Errors
///
/// [`EnvelopeError::OutOfTable`] when the mass is above
/// [`EXTRAPOLATED_MAX_MASS`] or not
/// a positive finite number, or the envelope above [`HIGHEST_TABULATED`].
pub fn envelope_thickness(
    total_mass: EarthMass,
    envelope: Fraction,
    flux: EarthFlux,
    age: Gyr,
) -> Result<EarthRadius, EnvelopeError> {
    let refused = EnvelopeError::OutOfTable {
        mass: total_mass,
        envelope,
    };
    if !(total_mass.0 > 0.0 && total_mass.0 <= EXTRAPOLATED_MAX_MASS.0)
        || envelope.get() > HIGHEST_TABULATED.get()
    {
        return Err(refused);
    }
    let grid = &*GRID;
    let mass = mass_read(total_mass);
    let f = envelope.get().max(LOWEST_TABULATED.get());
    let axes = [
        bracket(&grid.log_ages, clamp_to(&grid.ages, age.0).log10()),
        bracket(&grid.log_fluxes, clamp_to(&grid.fluxes, flux.0).log10()),
        bracket(&grid.log_masses, mass.0.log10()),
        bracket(&grid.log_envelopes, f.log10()),
    ];
    let [Some(ages), Some(fluxes), Some(masses), Some(envelopes)] = axes else {
        return Err(refused);
    };
    let mut radius = 0.0;
    for (a, wa) in ages.terms() {
        for (l, wl) in fluxes.terms() {
            for (m, wm) in masses.terms() {
                for (e, we) in envelopes.terms() {
                    radius += wa * wl * wm * we * grid.radius(a, l, m, e);
                }
            }
        }
    }
    let core = (mass.0 * (1.0 - f)).powf(CORE_RADIUS_EXPONENT);
    let above_the_tables = (total_mass.0 / mass.0)
        .max(1.0)
        .powf(ENVELOPE_MASS_EXPONENT);
    Ok(EarthRadius(
        below_the_tables(radius - core, envelope) * above_the_tables,
    ))
}

/// Calibration: a planet lighter than the tables' 1 M⊕ is read at 1 M⊕
/// (plan call of the planet model PR 2a: it keeps the radius continuous
/// at 1 M⊕ and underestimates a light planet's envelope). No model of
/// Lopez & Fortney goes below 1 M⊕. What was searched and not found: the
/// page [What are planets made of?](../../../docs/science/planet-interiors.md#mini-neptunes-and-their-envelopes),
/// section on mini-Neptunes. A planet above the tables' 20 M⊕ is read at
/// 20 M⊕, the caller scaling the thickness (see [`ENVELOPE_MASS_EXPONENT`]).
fn mass_read(mass: EarthMass) -> EarthMass {
    EarthMass(mass.0.clamp(MIN_MASS.0, MAX_MASS.0))
}

/// Calibration: below the tables' lowest envelope (1e-4 of the mass) the
/// thickness at 1e-4 is scaled by `envelope / 1e-4`, linearly to zero
/// with no envelope. The tables stop at 0.01 % and no model of a thinner
/// envelope was found; the rule gives no thickness without gas and is
/// continuous at 1e-4. What was searched and not found: the page
/// [What are planets made of?](../../../docs/science/planet-interiors.md#mini-neptunes-and-their-envelopes),
/// section on mini-Neptunes.
fn below_the_tables(thickness_at_lowest: f64, envelope: Fraction) -> f64 {
    thickness_at_lowest * (envelope.get() / LOWEST_TABULATED.get()).min(1.0)
}

/// The table as a full grid over age, flux, mass and envelope.
#[derive(Debug)]
struct Grid {
    /// Ages, Gyr, increasing.
    ages: Vec<f64>,
    log_ages: Vec<f64>,
    /// Fluxes, F⊕, increasing.
    fluxes: Vec<f64>,
    log_fluxes: Vec<f64>,
    /// Decimal logarithms of the masses (M⊕), increasing.
    log_masses: Vec<f64>,
    /// Decimal logarithms of the envelope fractions (not percent),
    /// increasing.
    log_envelopes: Vec<f64>,
    /// Radii in R⊕, indexed by age, then flux, then mass, then envelope.
    radii: Vec<f64>,
}

impl Grid {
    fn index(&self, age: usize, flux: usize, mass: usize, envelope: usize) -> usize {
        ((age * self.fluxes.len() + flux) * self.log_masses.len() + mass) * self.log_envelopes.len()
            + envelope
    }

    fn radius(&self, age: usize, flux: usize, mass: usize, envelope: usize) -> f64 {
        self.radii[self.index(age, flux, mass, envelope)]
    }
}

/// The parsed table, built on first use.
static GRID: LazyLock<Grid> = LazyLock::new(|| parse(TABLE));

/// Parses the table; a malformed line, or a grid with a missing or
/// repeated cell, panics.
fn parse(text: &str) -> Grid {
    const FILE: &str = "mini-neptunes-lopez2014.tsv";
    let mut rows: Vec<(usize, [f64; 5])> = Vec::new();
    let mut header_seen = false;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if !header_seen {
            header_seen = true;
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 5 {
            panic!("{FILE} line {number}: {} fields, expected 5", fields.len());
        }
        let values = std::array::from_fn(|i| match fields[i].trim().parse::<f64>() {
            Ok(v) if v.is_finite() && v > 0.0 => v,
            _ => panic!(
                "{FILE} line {number}: {:?} is not a valid number",
                fields[i]
            ),
        });
        rows.push((number, values));
    }

    let axis = |column: usize| {
        let mut values: Vec<f64> = rows.iter().map(|(_, r)| r[column]).collect();
        values.sort_by(f64::total_cmp);
        values.dedup();
        values
    };
    let (ages, fluxes, masses, percents) = (axis(0), axis(1), axis(2), axis(3));
    let cells = ages.len() * fluxes.len() * masses.len() * percents.len();
    if rows.len() != cells {
        panic!("{FILE}: {} rows, expected {cells}", rows.len());
    }
    let log = |axis: &[f64]| axis.iter().map(|v| v.log10()).collect::<Vec<f64>>();
    let mut grid = Grid {
        log_ages: log(&ages),
        log_fluxes: log(&fluxes),
        log_masses: log(&masses),
        log_envelopes: percents.iter().map(|p| (p / PER_CENT).log10()).collect(),
        radii: vec![f64::NAN; cells],
        ages,
        fluxes,
    };
    let position = |axis: &[f64], v: f64| axis.iter().position(|&g| g == v).expect("on its axis");
    let mut seen = vec![false; cells];
    for (number, [age, flux, mass, percent, radius]) in rows {
        let index = grid.index(
            position(&grid.ages, age),
            position(&grid.fluxes, flux),
            position(&masses, mass),
            position(&percents, percent),
        );
        if std::mem::replace(&mut seen[index], true) {
            panic!("{FILE} line {number}: cell repeated");
        }
        grid.radii[index] = radius;
    }
    grid
}

/// Lammer et al. 2014's minimum and maximum at `mass` (within the grid),
/// interpolated linearly in the logarithms of mass and of the fraction;
/// `None` outside `[0.1, 5)` M⊕, the first row's mass to the last's.
pub fn lammer_bounds(mass: f64) -> Option<(f64, f64)> {
    let upper = LAMMER_2014.partition_point(|row| row.0 <= mass);
    let (a, b) = (LAMMER_2014[upper.checked_sub(1)?], *LAMMER_2014.get(upper)?);
    let t = (mass / a.0).ln() / (b.0 / a.0).ln();
    let at = |lo: f64, hi: f64| (lo.ln() + t * (hi / lo).ln()).exp();
    Some((at(a.1, b.1), at(a.2, b.2)))
}

#[cfg(test)]
#[path = "envelope_tests.rs"]
mod tests;
