//! Radius and internal luminosity of a giant planet, read in the tables of
//! Fortney, Marley & Barnes 2007 (ApJ 659, 1661), and the radius of their
//! ice-rock core (their Eq. 7).
//!
//! The table is `crates/science/data/giants-fortney2007.tsv`, the 25 `.dat`
//! files of the authors' page as published; its provenance, units and
//! validity limits are in `crates/science/data/GIANTS.md`. The study behind
//! the choices is
//! `docs/superpowers/studies/2026-11-21-planet-model-2a/giants-and-envelopes.md`
//! (§1.3 interpolation and limits, §1.4 core radius, §1.6 test values).
//!
//! The radius is at 1 bar and uninflated (no extra heating of hot
//! Jupiters); the luminosity is the model's internal luminosity `L`, plus
//! the heat of the helium rain the model lacks (`rained`; Wiki study
//! 120).
//!
//! A giant richer in heavy elements than these tables hold at its mass (a
//! giant the escape stripped of gas, issue #1166) is read at the largest
//! core they cover there and scaled by the evolution models of Baraffe,
//! Chabrier & Barman 2008 (A&A 482, 315, doi:10.1051/0004-6361:20079321),
//! `crates/science/data/giants-baraffe2008.tsv` (see [`giant`]; Wiki study
//! 73).

use crate::constants::{EARTH_EQUATORIAL_RADIUS, EARTH_MASSES_PER_JUPITER_MASS};
use crate::numeric::{bracket, clamp_to};
use crate::units::{EarthFlux, EarthMass, EarthRadius, Gyr, Metre, Watt};
use std::sync::LazyLock;

/// The Fortney et al. 2007 table, 4 550 rows.
const TABLE: &str = include_str!("../data/giants-fortney2007.tsv");

/// The Baraffe, Chabrier & Barman 2008 irradiated tracks, 1 769 rows.
const BARAFFE_TABLE: &str = include_str!("../data/giants-baraffe2008.tsv");

/// Source: Jupiter's equatorial radius at 1 bar, 71 492 km (NASA Jupiter
/// Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/, read 2026-11-21):
/// the R_J of Fortney et al. 2007 (study `giants-and-envelopes.md`,
/// Conventions), the unit of the table's radii.
pub const JUPITER_RADIUS: Metre = Metre(71_492e3);

/// Definition: watts in one erg per second (1 erg = 1e-7 J, CGS to SI).
const WATTS_PER_ERG_PER_SECOND: f64 = 1e-7;

/// Source: the lower mass of a giant in the California Legacy Survey IV
/// (Rosenthal et al. 2023, p. 2), "0.1 M_J or 30 M_earth", roughly where
/// runaway gas accretion can begin; Lopez & Fortney 2014 (ApJ 792, 1,
/// arXiv:1311.0329) § 4: "From 10−50 M⊕, we have the Neptunes and
/// super-Neptunes with 10− 30% of their mass in the envelope". The edge
/// between ice and gas giants, inside the validity of Thorngren et al.
/// 2016's heavy-element fit (from 20 M⊕); the system draw parts small
/// planets and giants at the same mass (Wiki study 64, issue #1108).
pub const GAS_GIANT_MIN_MASS: EarthMass = EarthMass(30.0);

/// Source: Thorngren et al. 2016, "The Mass-Metallicity Relation for Giant
/// Planets" (ApJ 831, 64, arXiv:1511.07854), section V.1 p. 9: a fit to
/// the log of 47 planets gives `Mz = (57.9 +/- 7.03) M^(0.61 +/- 0.08)`,
/// `Mz` in Earth masses and `M` in Jupiter masses (the paper's unit for
/// planet masses there; the only reading under which `Mz < M`). This is the
/// 57.9 M_E of heavy elements at one Jupiter mass.
pub const HEAVY_MASS_AT_ONE_JUPITER: f64 = 57.9;

/// Source: Thorngren et al. 2016 (arXiv:1511.07854), section V.1 p. 9, the
/// exponent of the fit above, 0.61.
pub const HEAVY_MASS_EXPONENT: f64 = 0.61;

/// Source: Thorngren et al. 2016 (arXiv:1511.07854), section V.1 p. 9: "the
/// intrinsic spread was the factor 10^sigma = 1.82", the 1-sigma scatter of
/// the data around the fit, as a factor.
pub const HEAVY_MASS_SPREAD: f64 = 1.82;

/// Source: Fortney et al. 2007, the core of every giant of Tables 2 to 4
/// and of the `.dat` files: 50/50 ice and rock by mass (study §1.1).
const ICE_MASS_FRACTION: f64 = 0.5;

/// Source: Fortney et al. 2007 Eq. 7 (arXiv:astro-ph/0612671 v4, which
/// corrects the coefficients), for an ice-rock sphere:
/// `R = (a1 imf + a0) (log M)^2 + (b1 imf + b0) log M + (c1 imf + c0)`,
/// `R` in Earth radii, `M` in Earth masses, `log` decimal (study §1.4).
/// Each pair is `[x1, x0]`, in the order a, b, c.
const EQ_7: [[f64; 2]; 3] = [[0.0912, 0.1603], [0.3330, 0.7387], [0.4639, 1.1193]];

/// Calibration: the age after which [`core_bounds`] asks every distance to
/// bracket the mass, a modelling choice. The 0.1 Gyr block itself is left
/// out: at 0.02 au, a 10 M⊕ core starts at 21.54 M⊕ there, and such a
/// missing corner falls back to the next age (see [`giant`]). Fortney et
/// al. 2007 give no age from which their grid is complete; the page
/// [What are planets made of?](../../../docs/science/planet-interiors.md#giants-and-the-metallic-hydrogen-boundary),
/// section on giants, says why.
const CORE_BOUNDS_AFTER_AGE: Gyr = Gyr(0.1);

/// Source: Fortney & Hubbard 2004 (ApJ 608, 1039, arXiv:astro-ph/0402620),
/// abstract and section 3.1, for giants with a 10 M⊕ core and no star: the
/// age, Gyr, at which helium starts to separate from the metallic
/// hydrogen, by mass in Jupiter masses. Their helium phase diagram is
/// itself chosen so that Jupiter and Saturn reach their known ages and
/// temperatures.
const RAIN_ONSET: [(f64, f64); 3] = [(0.15, 0.7), (1.0, 3.25), (3.0, 10.0)];

/// Source: Fortney & Hubbard 2004, section 3.2: the delay, Gyr, the star
/// adds to [`RAIN_ONSET`], by equilibrium temperature, K, at their Bond
/// albedo of 0.343: none for an isolated giant, 0.3 Gyr at 10 au from the
/// Sun and "about 2 Gyr" at 5 au.
const RAIN_DELAY: [(f64, f64); 3] = [(0.0, 0.0), (79.2, 0.3), (112.0, 2.0)];

/// Source: Fortney & Hubbard 2004, sections 3.1 and 3.2: the lightest
/// giant with a rain, Jupiter masses, by equilibrium temperature, K. Far
/// from a star, 0.15, "approximately the lowest mass" with metallic
/// hydrogen, still so at 79.2 K; at 112 K those under 0.7 cool to the
/// temperature of the starlight before the helium separates.
const RAIN_LEAST_MASS: [(f64, f64); 2] = [(79.2, 0.15), (112.0, 0.7)];

/// Source: Fortney & Hubbard 2004, section 3.2: the solar distance, au,
/// of the last point of [`RAIN_DELAY`].
const RAIN_DELAY_DISTANCE: f64 = 5.0;

/// Source: Fortney & Hubbard 2004, section 3.1: the cooling rate "decreases
/// by a factor of 4.5 upon the onset of phase separation".
const RAIN_SLOWING: f64 = 4.5;

/// Source: Fortney & Hubbard 2004, section 3.1: the luminosity over the
/// model without rain is at most 2.25 from 0.15 to 0.3 Jupiter masses and
/// "near 1.7" for the heavier ones, of which 0.5 is the next they model.
const RAIN_MOST: [(f64, f64); 2] = [(0.3, 2.25), (0.5, 1.7)];

/// A giant planet read in the tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Giant {
    /// Radius at 1 bar.
    pub radius: EarthRadius,
    /// Internal luminosity (the heat the interior loses), helium rain
    /// included.
    pub luminosity: Watt,
    /// The age the tables were read at: the age asked, clamped to the
    /// tables' 1 Myr to 10 Gyr. When an interpolation corner had no row and
    /// fell back to an older age, the geometric mean of the ages actually
    /// read, weighted as the corners.
    pub age_used: Gyr,
    /// The mass the tables were read at: the mass asked, or the tables'
    /// top mass (3 593.81 M⊕) for a heavier giant (see [`mass_read`]).
    pub mass_used: EarthMass,
}

/// Why a giant cannot be read in the tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GiantError {
    /// The mass or the core lies outside the rows of the tables: a mass
    /// that a corner of the interpolation has no row for at its age nor at
    /// any older one, with a core no larger than the tables cover at that
    /// mass ([`core_bounds`]) or a heavy fraction above Baraffe et al.
    /// 2008's 0.9 (or a mass outside their tracks).
    OutOfTable { mass: EarthMass, core: EarthMass },
}

impl std::fmt::Display for GiantError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutOfTable { mass, core } => {
                write!(
                    f,
                    "science.giant.out-of-table: mass={}, core={}",
                    mass.0, core.0
                )
            }
        }
    }
}

impl std::error::Error for GiantError {}

/// The radius, internal luminosity and age read of a giant of `mass` with a
/// heavy-element core of `core`, at `age`, under the bolometric `flux` of
/// its star.
///
/// The tables are for a solar-luminosity star; another star is read at the
/// flux-equivalent distance `d_eq = 1 au / sqrt(flux / F⊕)` (study §1.3).
/// Radius and `log L` are interpolated linearly in `log mass`, `log age`,
/// `core` and `log d_eq`. The age is clamped to 1 Myr to 10 Gyr and `d_eq`
/// to 0.02 to 9.5 au; a mass above the tables is read at their top mass
/// ([`mass_read`], reported in [`Giant::mass_used`]); a lighter mass and
/// the core are never extrapolated. An
/// interpolation corner whose block has no row at the mass (a young,
/// irradiated, light model the authors excluded) takes the nearest older
/// age that has one, and [`Giant::age_used`] says so.
///
/// A core above the largest the tables cover at the mass (from [`core_bounds`]:
/// 50 M⊕ under 129.15 M⊕, 25 M⊕ under 59.95 M⊕) is read by `metal_rich`:
/// at that largest core, scaled by Baraffe et al. 2008. Every giant the
/// tables cover reads as before.
///
/// # Errors
///
/// [`GiantError::OutOfTable`] when a corner has no row at the mass at its
/// age or any older one and `metal_rich` cannot read it either: the core
/// is not above the largest the tables cover at the mass, or its heavy
/// fraction `core / mass` lies outside Baraffe et al.'s 0.02 to 0.9 or the
/// mass outside their tracks.
pub fn giant(
    mass: EarthMass,
    core: EarthMass,
    age: Gyr,
    flux: EarthFlux,
) -> Result<Giant, GiantError> {
    if !(mass.0 > 0.0 && mass.0.is_finite()) {
        return Err(GiantError::OutOfTable { mass, core });
    }
    let read = |age| fortney(mass, core, age, flux).or_else(|| metal_rich(mass, core, age, flux));
    let dry = read(age).ok_or(GiantError::OutOfTable { mass, core })?;
    Ok(Giant {
        luminosity: rained(mass, age, flux, dry.luminosity, |age| {
            read(age).map(|g| g.luminosity)
        }),
        ..dry
    })
}

/// Calibration: the luminosity of a giant of `mass` at `age`, `dry` without
/// helium rain, once the numbers of Fortney & Hubbard 2004 are put on
/// these tables (Wiki study 120 § 3, the user's of 2026-12-31): from the
/// onset `t0`, the planet cools [`RAIN_SLOWING`] times slower, so it has
/// the luminosity `at` the age `t0 + (t - t0) / 4.5`, up to [`RAIN_MOST`]
/// times `dry`. Between their models `t0` is linear in the logarithms of
/// mass and age, the most in the logarithm of the mass, the delay in the
/// temperature, and the first two lines go on past their ends. The
/// lightest giant with a rain ([`RAIN_LEAST_MASS`]) is linear in its
/// logarithm against the temperature, and goes on past 112 K: 3 Jupiter
/// masses at 3 au from the Sun, where the paper expects no effect "within
/// a few au". Their models have cores of 10 M⊕; the rule reads any core.
/// Searched: a table or a law of the luminosity with helium rain;
/// none found (`docs/science/gas-giant-bands.md#the-heat-of-the-rewrite`).
///
/// The radius stays the tables': the paper's grows by 1 000 to 2 000 km.
fn rained(
    mass: EarthMass,
    age: Gyr,
    flux: EarthFlux,
    dry: Watt,
    at: impl Fn(Gyr) -> Option<Watt>,
) -> Watt {
    let jupiters = mass.0 / EARTH_MASSES_PER_JUPITER_MASS;
    let far = RAIN_DELAY[2].0;
    let equilibrium = far * (flux.0 * RAIN_DELAY_DISTANCE.powi(2)).powf(0.25);
    let [cold, _] = RAIN_LEAST_MASS;
    let least = line(
        &RAIN_LEAST_MASS.map(|(t, m)| (t, m.ln())),
        equilibrium.max(cold.0),
    );
    if jupiters.ln() < least {
        return dry;
    }
    let onset = line(&RAIN_ONSET.map(|(m, t)| (m.ln(), t.ln())), jupiters.ln()).exp()
        + line(&RAIN_DELAY, equilibrium);
    if age.0 <= onset {
        return dry;
    }
    let [light, heavy] = RAIN_MOST;
    let most = line(
        &RAIN_MOST.map(|(m, most)| (m.ln(), most)),
        jupiters.clamp(light.0, heavy.0).ln(),
    );
    let slowed = Gyr(onset + (age.0 - onset) / RAIN_SLOWING);
    at(slowed).map_or(dry, |wet| Watt(wet.0.clamp(dry.0, most * dry.0)))
}

/// `y` at `x` on the broken line through `points` (at least two, by
/// increasing `x`), whose first and last segments go on past its ends.
fn line(points: &[(f64, f64)], x: f64) -> f64 {
    let after = points
        .partition_point(|&(at, _)| at <= x)
        .clamp(1, points.len() - 1);
    let ((x0, y0), (x1, y1)) = (points[after - 1], points[after]);
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}

/// [`giant`] in the Fortney et al. 2007 tables alone; `None` where a corner
/// has no row.
fn fortney(mass: EarthMass, core: EarthMass, age: Gyr, flux: EarthFlux) -> Option<Giant> {
    let grid = &*GRID;
    let cores = bracket(&grid.cores, core.0)?;
    let age = clamp_to(&grid.ages, age.0);
    let ages = bracket(&grid.log_ages, age.log10())?;
    let d_eq = clamp_to(&grid.distances, 1.0 / flux.0.sqrt());
    let distances = bracket(&grid.log_distances, d_eq.log10())?;
    let mass_used = mass_read(mass, grid);
    let log_mass = mass_used.0.log10();

    let (mut radius_rj, mut log_l, mut log_age_read) = (0.0, 0.0, 0.0);
    let mut fell_back = false;
    // The one age every corner read at, if they all read at the same one.
    let mut one_age: Option<Option<usize>> = None;
    for (c, wc) in cores.terms() {
        for (d, wd) in distances.terms() {
            for (a, wa) in ages.terms() {
                let weight = wc * wd * wa;
                let (read_at, row) = (a..grid.ages.len())
                    .find_map(|older| grid.block(c, d, older).at(log_mass).map(|r| (older, r)))?;
                fell_back |= read_at != a;
                one_age = match one_age {
                    None => Some(Some(read_at)),
                    Some(Some(seen)) if seen == read_at => Some(Some(seen)),
                    Some(_) => Some(None),
                };
                radius_rj += weight * row.radius_rj;
                log_l += weight * row.log_l;
                log_age_read += weight * grid.log_ages[read_at];
            }
        }
    }
    Some(Giant {
        radius: EarthRadius(radius_rj * JUPITER_RADIUS.0 / EARTH_EQUATORIAL_RADIUS.0),
        luminosity: Watt(10f64.powf(log_l) * WATTS_PER_ERG_PER_SECOND),
        age_used: Gyr(match (fell_back, one_age.flatten()) {
            (false, _) => age,
            (true, Some(read_at)) => grid.ages[read_at],
            (true, None) => 10f64.powf(log_age_read),
        }),
        mass_used,
    })
}

/// Calibration: a giant whose `core` exceeds the largest the Fortney et
/// al. 2007 tables cover at its mass, `cap` ([`core_bounds`]), as the
/// escape leaves it (issue #1166): Fortney's giant with the core `cap`,
/// its radius multiplied by Baraffe, Chabrier & Barman 2008's
/// `R(M, Z) / R(M, Z_cap)`, `Z = core / mass`, `Z_cap = cap / mass`, read
/// at the age Fortney's tables were read at. Fortney keeps the flux and
/// age dependence; Baraffe et al. only say how much the extra heavy
/// elements shrink the planet. Two calibrations (Wiki study 73, option B,
/// decided 2026-12-09): their tracks, at Z = 0.02, 0.1, 0.5 and 0.9, are
/// read linearly in Z (and in log mass and log age, as Fortney's, each
/// track clamped to its own 0.01 to 10 Gyr), and their one irradiation, a
/// Sun at 0.045 au, stands for every flux (their non-irradiated grid moves
/// the ratio by 3 to 5 % at 100 M⊕). Where both models exist they agree
/// within −2.3 to +6.5 % (study 73 § 3); the radius jumps by at most
/// 2.3 % at Fortney's floors at 0.045 au and 1 Gyr, −3.8 to +11.2 % over
/// 0.02 to 9.5 au and 0.1 to 10 Gyr (the most when young and close in).
///
/// The internal luminosity, age and mass read stay those of Fortney's
/// giant with the core `cap`: Baraffe et al.'s luminosity rises with Z
/// where Fortney's falls with the core, so their ratio would widen the
/// step at the floors (up to 3.4 times Fortney's own row, against up to
/// 2.3 at the cap). No grid of such planets at several fluxes was found:
/// the page
/// [What are planets made of?](../../../docs/science/planet-interiors.md#giants-and-the-metallic-hydrogen-boundary),
/// calibrations of the giants, says what was searched.
///
/// `None` when the core is not above `cap`, or `Z` or the mass lies outside
/// the Baraffe tracks (Z above 0.9 included).
fn metal_rich(mass: EarthMass, core: EarthMass, age: Gyr, flux: EarthFlux) -> Option<Giant> {
    let (_, cap) = core_bounds(mass)?;
    if core.0 <= cap.0 {
        return None;
    }
    let at_cap = fortney(mass, cap, age, flux)?;
    let tracks = &*BARAFFE;
    let radius = tracks.radius_rj(mass, core.0 / mass.0, at_cap.age_used)?;
    let radius_cap = tracks.radius_rj(mass, cap.0 / mass.0, at_cap.age_used)?;
    Some(Giant {
        radius: EarthRadius(at_cap.radius.0 * radius / radius_cap),
        ..at_cap
    })
}

/// The lowest and highest tabulated cores (0, 10, 25, 50 or 100 M⊕) whose
/// rows bracket `mass` at every distance and every tabulated age after
/// 0.1 Gyr: the range a giant's core is drawn in. [`giant`] reads any core
/// between them at every age and flux, a young corner without its row
/// falling back to an older age.
///
/// A mass above the tables is read at their top mass, as in [`giant`].
/// `None` when no core qualifies (below 12.92 M⊕): [`giant`] refuses such
/// a mass at some age or distance.
pub fn core_bounds(mass: EarthMass) -> Option<(EarthMass, EarthMass)> {
    let grid = &*GRID;
    let log_mass = mass_read(mass, grid).0.log10();
    let first_age = grid.ages.partition_point(|&a| a <= CORE_BOUNDS_AFTER_AGE.0);
    let covered: Vec<f64> = (0..grid.cores.len())
        .filter(|&c| {
            (0..grid.distances.len()).all(|d| {
                (first_age..grid.ages.len()).all(|a| grid.block(c, d, a).at(log_mass).is_some())
            })
        })
        .map(|c| grid.cores[c])
        .collect();
    Some((EarthMass(*covered.first()?), EarthMass(*covered.last()?)))
}

/// Calibration: a giant heavier than the tables' top mass (3 593.81 M⊕,
/// 11.3 M_J) is read at that mass. Giants are drawn up to about 13 M_J
/// (4 130 M⊕) and no table of Fortney et al. 2007 goes beyond; their
/// radius is nearly flat there (at 4.5 Gyr, 9.5 au and no core, 1.055 to
/// 1.023 R_J from 2 154 to 3 594 M⊕, Table 4), so the top row stands in
/// for the heavier ones. What was searched and not found: the page
/// [What are planets made of?](../../../docs/science/planet-interiors.md#giants-and-the-metallic-hydrogen-boundary),
/// section on giants.
fn mass_read(mass: EarthMass, grid: &Grid) -> EarthMass {
    EarthMass(mass.0.min(grid.top_mass))
}

/// The radius of the 50/50 ice-rock core of Fortney et al. 2007's giants,
/// by their Eq. 7 (decimal logarithm, study §1.4). The fit holds over
/// 0.01 to 100 M⊕, to 2.5 % on average against their Table 1.
pub fn ice_rock_core_radius(mass: EarthMass) -> EarthRadius {
    let x = mass.0.log10();
    let [a, b, c] = EQ_7.map(|[slope, offset]| slope * ICE_MASS_FRACTION + offset);
    EarthRadius(a * x * x + b * x + c)
}

/// One row of a block, the mass and luminosity as decimal logarithms.
#[derive(Clone, Copy, Debug)]
struct Row {
    log_mass: f64,
    radius_rj: f64,
    /// Decimal logarithm of `L` in erg/s.
    log_l: f64,
}

/// The rows of one core, distance and age, by increasing mass.
#[derive(Debug, Default)]
struct Block(Vec<Row>);

impl Block {
    /// The row at `log_mass`, interpolated linearly between its neighbours;
    /// `None` outside the block's masses.
    fn at(&self, log_mass: f64) -> Option<Row> {
        let rows = &self.0;
        let (first, last) = (rows.first()?, rows.last()?);
        if !(log_mass >= first.log_mass && log_mass <= last.log_mass) {
            return None;
        }
        let i = rows.partition_point(|r| r.log_mass <= log_mass);
        if i == rows.len() {
            return Some(*last);
        }
        let (lo, hi) = (rows[i - 1], rows[i]);
        let t = (log_mass - lo.log_mass) / (hi.log_mass - lo.log_mass);
        Some(Row {
            log_mass,
            radius_rj: lo.radius_rj + t * (hi.radius_rj - lo.radius_rj),
            log_l: lo.log_l + t * (hi.log_l - lo.log_l),
        })
    }
}

/// The table as a grid of blocks over core, distance and age.
#[derive(Debug)]
struct Grid {
    /// Core masses, M⊕, increasing.
    cores: Vec<f64>,
    /// Distances, au, increasing.
    distances: Vec<f64>,
    log_distances: Vec<f64>,
    /// Ages, Gyr, increasing.
    ages: Vec<f64>,
    log_ages: Vec<f64>,
    /// The largest mass of any row, M⊕.
    top_mass: f64,
    /// Indexed by core, then distance, then age.
    blocks: Vec<Block>,
}

impl Grid {
    fn index(&self, core: usize, distance: usize, age: usize) -> usize {
        (core * self.distances.len() + distance) * self.ages.len() + age
    }

    fn block(&self, core: usize, distance: usize, age: usize) -> &Block {
        &self.blocks[self.index(core, distance, age)]
    }
}

/// The parsed table, built on first use.
static GRID: LazyLock<Grid> = LazyLock::new(|| parse(TABLE));

/// Parses the table; a malformed line panics with its line number.
fn parse(text: &str) -> Grid {
    const FILE: &str = "giants-fortney2007.tsv";
    let mut rows: Vec<(usize, [f64; 6])> = Vec::new();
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
        if fields.len() != 6 {
            panic!("{FILE} line {number}: {} fields, expected 6", fields.len());
        }
        // Every column is positive but the core, which may be zero.
        let values = std::array::from_fn(|i| match fields[i].trim().parse::<f64>() {
            Ok(v) if v.is_finite() && (v > 0.0 || (i == 0 && v == 0.0)) => v,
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
    let (cores, distances, ages) = (axis(0), axis(1), axis(2));
    let mut grid = Grid {
        log_distances: distances.iter().map(|d| d.log10()).collect(),
        log_ages: ages.iter().map(|a| a.log10()).collect(),
        blocks: (0..cores.len() * distances.len() * ages.len())
            .map(|_| Block::default())
            .collect(),
        top_mass: rows.iter().map(|(_, r)| r[3]).fold(0.0, f64::max),
        cores,
        distances,
        ages,
    };
    let position = |axis: &[f64], v: f64| axis.iter().position(|&g| g == v).expect("on its axis");
    for (number, [core, distance, age, mass, radius_rj, luminosity]) in rows {
        let index = grid.index(
            position(&grid.cores, core),
            position(&grid.distances, distance),
            position(&grid.ages, age),
        );
        let block = &mut grid.blocks[index].0;
        let log_mass = mass.log10();
        if block.last().is_some_and(|r| r.log_mass >= log_mass) {
            panic!("{FILE} line {number}: mass {mass} does not increase");
        }
        block.push(Row {
            log_mass,
            radius_rj,
            log_l: luminosity.log10(),
        });
    }
    if let Some(i) = grid.blocks.iter().position(|b| b.0.len() < 2) {
        panic!("{FILE}: block {i} (core, distance, age) has fewer than two rows");
    }
    grid
}

/// One evolutionary track of Baraffe et al. 2008: one mass and heavy
/// fraction, by increasing age. Their luminosity column is not read (see
/// [`metal_rich`]).
#[derive(Debug, Default)]
struct Track {
    log_ages: Vec<f64>,
    radius_rj: Vec<f64>,
}

impl Track {
    /// Radius (R_J) at `log_age`, linear in it, the age clamped to the
    /// track.
    fn radius_rj(&self, log_age: f64) -> f64 {
        let ages = bracket(&self.log_ages, clamp_to(&self.log_ages, log_age)).expect("age clamped");
        ages.terms().map(|(i, w)| w * self.radius_rj[i]).sum()
    }
}

/// The tracks of one heavy fraction, by increasing mass.
#[derive(Debug, Default)]
struct Enrichment {
    z: f64,
    log_masses: Vec<f64>,
    tracks: Vec<Track>,
}

/// The Baraffe et al. 2008 tracks, by increasing heavy fraction.
#[derive(Debug)]
struct Tracks {
    zs: Vec<f64>,
    enrichments: Vec<Enrichment>,
}

impl Tracks {
    /// Radius (R_J) of a planet of `mass` and heavy fraction `z` at `age`,
    /// linear in `z`, `log mass` and `log age`; `None` for a `z` or a mass
    /// outside the tracks.
    fn radius_rj(&self, mass: EarthMass, z: f64, age: Gyr) -> Option<f64> {
        let (log_mass, log_age) = (mass.0.log10(), age.0.log10());
        let mut radius = 0.0;
        for (zi, wz) in bracket(&self.zs, z)?.terms() {
            let enrichment = &self.enrichments[zi];
            for (mi, wm) in bracket(&enrichment.log_masses, log_mass)?.terms() {
                radius += wz * wm * enrichment.tracks[mi].radius_rj(log_age);
            }
        }
        Some(radius)
    }
}

/// The parsed Baraffe tracks, built on first use.
static BARAFFE: LazyLock<Tracks> = LazyLock::new(|| parse_tracks(BARAFFE_TABLE));

/// Parses the Baraffe table; a malformed line panics with its line number.
fn parse_tracks(text: &str) -> Tracks {
    const FILE: &str = "giants-baraffe2008.tsv";
    let mut enrichments: Vec<Enrichment> = Vec::new();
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
        // Every column is positive but `log L`, which is negative.
        let [z, mass, age, radius_rj, _log_l]: [f64; 5] =
            std::array::from_fn(|i| match fields[i].trim().parse::<f64>() {
                Ok(v) if v.is_finite() && (v > 0.0 || i == 4) => v,
                _ => panic!(
                    "{FILE} line {number}: {:?} is not a valid number",
                    fields[i]
                ),
            });
        if enrichments.last().is_none_or(|e| e.z != z) {
            if enrichments.last().is_some_and(|e| e.z > z) {
                panic!("{FILE} line {number}: z {z} does not increase");
            }
            enrichments.push(Enrichment {
                z,
                ..Enrichment::default()
            });
        }
        let enrichment = enrichments.last_mut().expect("pushed");
        let log_mass = mass.log10();
        if enrichment.log_masses.last() != Some(&log_mass) {
            if enrichment.log_masses.last().is_some_and(|&m| m > log_mass) {
                panic!("{FILE} line {number}: mass {mass} does not increase");
            }
            enrichment.log_masses.push(log_mass);
            enrichment.tracks.push(Track::default());
        }
        let track = enrichment.tracks.last_mut().expect("pushed");
        let log_age = age.log10();
        if track.log_ages.last().is_some_and(|&a| a >= log_age) {
            panic!("{FILE} line {number}: age {age} does not increase");
        }
        track.log_ages.push(log_age);
        track.radius_rj.push(radius_rj);
    }
    if enrichments
        .iter()
        .any(|e| e.tracks.len() < 2 || e.tracks.iter().any(|t| t.log_ages.len() < 2))
    {
        panic!(
            "{FILE}: a heavy fraction with fewer than two tracks, or a track with fewer than two ages"
        );
    }
    Tracks {
        zs: enrichments.iter().map(|e| e.z).collect(),
        enrichments,
    }
}

/// Thorngren et al. 2016's fit of the heavy-element mass of a giant of
/// `mass`, `57.9 (M / M_J)^0.61` M⊕, the centre of its 1-sigma scatter
/// [`HEAVY_MASS_SPREAD`]. The paper fits 20 M⊕ to 20 M_J.
pub fn heavy_mass_fit(mass: EarthMass) -> EarthMass {
    EarthMass(
        HEAVY_MASS_AT_ONE_JUPITER
            * (mass.0 / EARTH_MASSES_PER_JUPITER_MASS).powf(HEAVY_MASS_EXPONENT),
    )
}

#[cfg(test)]
#[path = "giants_tests.rs"]
mod tests;
