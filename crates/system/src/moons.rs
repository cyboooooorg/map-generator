//! The regular moons of giant planets (#1296, step 2a of T2, #604).
//! Owner: mapgen3.
//!
//! A gas giant (`GasGiant`, `HotJupiter`) or an ice giant (`IceGiant`,
//! `HotNeptune`) grows its regular moons in a circumplanetary disc. The
//! disc's mass, its type, the moons' count and masses are drawn on the
//! planet's `moons/disc` stream, their orbits on its `moons/orbits`
//! stream (both from the planet's body seed). The moons are drawn once
//! the planet is modelled: they read its mass, radius, obliquity and
//! equilibrium temperature. Each moon then runs the planet chain on its
//! own trial ([`crate::planet::chained_in`]), seeded with
//! `system_seed.derive(moon.seed_key())`.
//!
//! - **Disc.** Its mass is a share of the giant's ([`GAS_DISC_RATIO`],
//!   [`ICE_DISC_RATIO`]). A gas giant's disc has an inner cavity (Jupiter
//!   type) or none (Saturn type), drawn by its mass ([`OPEN_SWITCH`]); an
//!   ice giant's disc comes from a giant impact ([`DiscType::Impact`]).
//!   Without a cavity one dominant moon holds most of the mass in
//!   [`DOMINANT_CHANCE`] of the discs ([`DOMINANT_BINS`]), in the chain's
//!   outer half; the other moons share the rest by weights
//!   ([`MASS_WEIGHTS`]).
//! - **Resonances.** A cavity disc traps its inner three moons in 2:1, its
//!   fourth with [`CAVITY_FOURTH_RESONANCE`]; an open disc without a
//!   dominant moon traps each pair with [`OPEN_RESONANCE_CHANCE`]; a
//!   dominant disc and an impact disc trap none.
//! - **Orbits.** The first at [`FIRST_ORBIT_RADII`] giant radii; each next
//!   one exactly 2:1 in period from a resonant neighbour, otherwise Δ
//!   mutual Hill radii beyond it (`science::orbit::mutual_hill_spacing`),
//!   Δ uniform in `[10, 28]` ([`SPACING`]). The chain stops at its count,
//!   or before a moon whose apoapsis reaches
//!   [`tides::PROGRADE_STABLE_HILL_FRACTION`] (0.36) of the giant's Hill
//!   radius at its periapsis (`science::orbit::hill_radius`); the disc's mass then goes to
//!   the moons that fit (shares and dominant place drawn again on them).
//! - **Tidal loss.** A moon heavier than the bound of Barnes & O'Brien
//!   2002 eq 8 (`science::tides::max_moon_mass`, with the giant's
//!   `ENVELOPED_K2_OVER_Q` over the system's age) is removed, the others
//!   kept where they are; its mass is lost, not shared again (a declared
//!   choice, #1296). Hot giants lose their moons this way.
//! - **Roche.** The rigid Roche limit `R_p (2 ρ_p / ρ_m)^⅓` lies inside
//!   the first orbit's lowest 4 R_p as long as `ρ_p / ρ_m < 32`, true of
//!   every giant and moon the engine makes (pinned by the tier-2 test
//!   `every_moon_is_a_moon_of_its_planet`): no floor is needed. Rings
//!   come with T8.
//! - **Composition.** A moon inside the disc's ice line ([`ICE_LINE`]) is
//!   rocky, outside it icy: the moon's trial carries that line as its
//!   `ice_line`. A moon never migrated and captures no envelope
//!   (`planet::draws`).
//!
//! Triton-like captures are step 2c (#1316). The sources and the choices
//! are on [How many moons?](../../../docs/science/how-many-moons.md).

use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::heat::ENVELOPED_K2_OVER_Q;
use science::orbit;
use science::tides;
use science::units::{
    AstronomicalUnit, Day, Degree, EarthMass, Fraction, Gyr, Kelvin, Kilogram, Metre, Second,
    SolarMass, Year,
};
use timeline::{
    BodyPath, Code, ContractError, Designation, Orbit, PlanetClass, PlanetState, Provenance, Seed,
    SystemNumber, Trace, Traced,
};

use crate::draw::placed_spin;
use crate::impact::ImpactMoon;
use crate::planet::chained_in;
use crate::random::uniform;
use crate::{Classified, Drawn, Placement, SystemError, Trial};

/// Cause codes of the moons' nodes.
mod codes {
    pub(crate) const DISC_TYPE: &str = "system.moons.disc-type";
    pub(crate) const DISC_RATIO: &str = "system.moons.disc-ratio";
    pub(crate) const DISC_MASS: &str = "system.moons.disc-mass";
    pub(crate) const ICE_LINE: &str = "system.moons.ice-line";
    pub(crate) const HOST_MASS: &str = "system.moons.host-mass";
    /// A regular moon orbits in its planet's equator: its inclination to
    /// the planet's orbit is the planet's obliquity.
    pub(crate) const INCLINATION: &str = "system.moons.inclination";
    pub(crate) const SHARE: &str = "system.moons.share";
    pub(crate) const MASS: &str = "system.moons.mass";
    pub(crate) const SEMI_MAJOR_AXIS: &str = "system.moons.semi-major-axis";
    pub(crate) const ECCENTRICITY: &str = "system.moons.eccentricity";
    pub(crate) const PERIOD: &str = "system.moons.period";
    pub(crate) const PERIHELION_LONGITUDE: &str = "system.moons.perihelion-longitude";
    /// The uniform that places the first moon in [`super::FIRST_ORBIT_RADII`].
    pub(crate) const FIRST_ORBIT_DRAW: &str = "system.moons.first-orbit-draw";
    /// The uniform that gives a spaced moon its Δ in [`super::SPACING`].
    pub(crate) const SPACING_DRAW: &str = "system.moons.spacing-draw";
    /// The heaviest moon the giant's tides leave it over the age.
    pub(crate) const MAX_MASS: &str = "system.moons.max-mass";
    /// A moon above [`MAX_MASS`], removed with its mass.
    pub(crate) const TIDAL_LOSS: &str = "system.moons.tidal-loss";
    /// The impact moon's mass, as the planet's impact draw left it.
    pub(crate) const IMPACT_MASS: &str = "system.moons.impact-mass";
    /// The impact moon's semi-major axis, where the planet's impact draw
    /// left it.
    pub(crate) const IMPACT_AXIS: &str = "system.moons.impact-axis";
    /// The impact moon's orbit starts round, in the planet's equator.
    pub(crate) const IMPACT_ROUND: &str = "system.moons.impact-round-orbit";
}

/// Source: the regular moons' total mass of a gas giant over the giant's,
/// from 1.0e-4 (Canup & Ward 2006, Nature 441, 834, abstract, "∼10⁻⁴")
/// to 2.5e-4 (Saturn's 2.47e-4; Jupiter's 2.07e-4; derived from the JPL
/// masses, study E2 of #604). Calibration: the uniform shape between them
/// (decision 1 of #1296).
pub(crate) const GAS_DISC_RATIO: (f64, f64) = (1.0e-4, 2.5e-4);

/// Source: an ice giant's regular moons over the giant's mass, centred on
/// Uranus's 1.04e-4 (derived from JPL; Ida et al. 2020, Nat. Astron. 4,
/// 880, give ≃1.0e-4 for its impact disc). Calibration: the width, 0.9e-4
/// to 1.2e-4, uniform (decision 2 of #1296).
pub(crate) const ICE_DISC_RATIO: (f64, f64) = (0.9e-4, 1.2e-4);

/// Calibration: the giant's mass, 174 M⊕, at which a gas giant's disc is
/// as likely to have no inner cavity as one, `P(open) = 1 / (1 + (M /
/// 174 M⊕)²)`: the geometric mean of Saturn's and Jupiter's masses
/// (√(95.16 × 317.8), derived), which gives Saturn an open disc 77 % of
/// the time and Jupiter 23 % (legacy's curve, decision 3 of #1296).
/// Sasaki et al. 2010 (ApJ 714, 1052) derive the two outcomes from the
/// disc type but give no usable mass threshold (study E2).
pub(crate) const OPEN_SWITCH: EarthMass = EarthMass(174.0);

/// Source: Sasaki, Stewart & Ida 2010 § 4.1: without a cavity, "in about
/// 70% of the runs, only one body remains in the outer regions".
pub(crate) const DOMINANT_CHANCE: f64 = 0.70;

/// Source: the dominant moon's share of the disc's mass, three bins of
/// Sasaki et al. 2010 § 4.1: "more than 95% … in 31 runs out of 67
/// cases, (2) more than 90% in 21 runs, and (3) less than 90% in 15
/// runs": `(chance, low, high)`, uniform inside a bin. Calibration: the
/// top bin's 0.97 (legacy's ceiling, Titan's 0.957 below it, derived from
/// JPL) and the lowest bin's 0.80 (the user's, 2026-12-13, #1296).
pub(crate) const DOMINANT_BINS: [(f64, f64, f64); 3] = [
    (31.0 / 67.0, 0.95, 0.97),
    (21.0 / 67.0, 0.90, 0.95),
    (15.0 / 67.0, 0.80, 0.90),
];

/// Source: Cilibrasi et al. 2021 (MNRAS 504, 5455, conclusions): 8.5 % of
/// the massive moons of discs without a cavity are in a resonant pair,
/// taken as each adjacent pair's chance (decision 3 of #1296).
pub(crate) const OPEN_RESONANCE_CHANCE: f64 = 0.085;

/// Source: Sasaki et al. 2010 § 4.2: "4 or 5 large bodies with
/// M > 10⁻⁵ M_p in about 80% of the runs" of a cavity disc. Calibration:
/// equal odds of each (#1296).
pub(crate) const CAVITY_COUNTS: [usize; 2] = [4, 5];

/// Source: Sasaki et al. 2010 § 4.2: "the inner three are trapped in
/// mutual resonances in all runs": the pairs from the first moon that a
/// cavity disc always traps.
pub(crate) const CAVITY_TRAPPED_PAIRS: usize = 2;

/// Source: Sasaki et al. 2010 § 4.2: "the outermost one is not trapped in
/// a resonance in about half of the runs": the fourth moon's chance.
pub(crate) const CAVITY_FOURTH_RESONANCE: f64 = 0.5;

/// Calibration: the moons of an open or impact disc, 2 to 5, uniform
/// (legacy; Uranus has 5, JPL; #1296).
pub(crate) const OTHER_COUNTS: (usize, usize) = (2, 5);

/// Calibration: each moon's weight in the disc's mass, uniform in 0.3 to
/// 1.7 and normalised (legacy; the Galilean masses over their mean are
/// 0.49 to 1.51, derived from JPL; #1296).
pub(crate) const MASS_WEIGHTS: (f64, f64) = (0.3, 1.7);

/// Calibration: the first moon's orbit, uniform in 4 to 8 giant radii
/// (legacy), inside Fujii et al. 2017's (AJ 153, 238, § 4) 3.4 to 8.5 for
/// the inner edge of a disc (decision 9 of #1296).
pub(crate) const FIRST_ORBIT_RADII: (f64, f64) = (4.0, 8.0);

/// Source: the spacing of adjacent regular moons not in resonance, among
/// moons above 1e-7 of their planet's mass: 9.9 to 28.2 mutual Hill radii
/// (derived from JPL, study E2 of #604), drawn uniform in 10 to 28
/// (decision 7 of #1296; no K50, the user's of 2026-12-13).
pub(crate) const SPACING: (f64, f64) = (10.0, 28.0);

/// Source: the forced eccentricity of a moon among others, 0.001 to 0.01:
/// Ganymede 0.0013, Io 0.0041, Europa 0.009 (JPL mean elements; decision
/// 9 of #1296). Calibration: the log-uniform shape.
pub(crate) const FORCED_ECCENTRICITY: (f64, f64) = (0.001, 0.01);

/// Source: a dominant moon's eccentricity, up to 0.03: Titan's 0.0288
/// (JPL; decision 9 of #1296). Calibration: the uniform shape.
pub(crate) const DOMINANT_ECCENTRICITY: f64 = 0.03;

/// Source: the share of the Hill radius within which a retrograde moon's
/// orbit lasts, 1/2 (Barnes & O'Brien 2002, ApJ 575, 1087; item 9 of
/// #1296). The prograde share is
/// [`tides::PROGRADE_STABLE_HILL_FRACTION`], 0.36.
pub(crate) const RETROGRADE_REACH: f64 = 0.5;

/// Calibration: the disc's ice line, `11 (T_eq / 110 K)⁴` giant radii, of
/// the giant's equilibrium temperature: legacy's, which puts Jupiter's
/// line between Europa and Ganymede, and Saturn's at 3.50 Saturn radii,
/// beyond Mimas (3.19) and inside Enceladus (3.95) (derived; decision 5
/// of #1296). `(radii, temperature, power)`.
pub(crate) const ICE_LINE: (f64, Kelvin, i32) = (11.0, Kelvin(110.0), 4);

/// Definition: a resonant pair's period ratio, 2:1.
const RESONANT_RATIO: f64 = 2.0;

/// Definition: a full turn, the perihelion longitude is uniform in
/// `[0°, 360°)`.
const FULL_TURN: Degree = Degree(360.0);

/// The kind of disc a giant grows its regular moons in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DiscType {
    /// A gas giant's disc with an inner cavity (Jupiter type).
    Cavity,
    /// A gas giant's disc without one (Saturn type).
    Open,
    /// An ice giant's disc raised by a giant impact (Ida et al. 2020).
    Impact,
}

impl DiscType {
    fn code(self) -> &'static str {
        match self {
            DiscType::Cavity => "cavity",
            DiscType::Open => "open",
            DiscType::Impact => "impact",
        }
    }
}

/// The gas giants and the ice giants: the giants with regular moons.
fn disc_kind(class: PlanetClass) -> Option<bool> {
    match class {
        PlanetClass::GasGiant | PlanetClass::HotJupiter => Some(true),
        PlanetClass::IceGiant | PlanetClass::HotNeptune => Some(false),
        _ => None,
    }
}

/// A giant's disc as drawn on its `moons/disc` stream.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Disc {
    pub kind: DiscType,
    /// The disc's mass over the giant's.
    pub ratio: f64,
    /// The dominant moon's share and the uniform that places it, for an
    /// open disc that left one.
    pub dominant: Option<(f64, f64)>,
    /// One weight per moon of the drawn count.
    pub weights: Vec<f64>,
    /// Whether each adjacent pair, from the first moon out, is in 2:1.
    pub resonant: Vec<bool>,
}

impl Disc {
    /// Draws the disc of a giant of `mass`, a gas giant when `gas`: the
    /// mass ratio, the type and dominant moon (gas giants), the count,
    /// the weights, the resonances, in that order.
    pub(crate) fn draw(gas: bool, mass: EarthMass, rng: &mut ChaCha8Rng) -> Disc {
        let (lo, hi) = if gas { GAS_DISC_RATIO } else { ICE_DISC_RATIO };
        let ratio = lo + (hi - lo) * uniform(rng);
        let (kind, share) = if gas {
            let open = 1.0 / (1.0 + (mass.0 / OPEN_SWITCH.0).powi(2));
            if uniform(rng) < open {
                let share = (uniform(rng) < DOMINANT_CHANCE).then(|| dominant_share(rng));
                (DiscType::Open, share)
            } else {
                (DiscType::Cavity, None)
            }
        } else {
            (DiscType::Impact, None)
        };
        let count = match kind {
            DiscType::Cavity => {
                let index = (uniform(rng) * CAVITY_COUNTS.len() as f64) as usize;
                CAVITY_COUNTS[index.min(CAVITY_COUNTS.len() - 1)]
            }
            DiscType::Open | DiscType::Impact => {
                let (lo, hi) = OTHER_COUNTS;
                (lo + (uniform(rng) * (hi - lo + 1) as f64) as usize).min(hi)
            }
        };
        let weights = (0..count)
            .map(|_| MASS_WEIGHTS.0 + (MASS_WEIGHTS.1 - MASS_WEIGHTS.0) * uniform(rng))
            .collect();
        let dominant = share.map(|share| (share, uniform(rng)));
        let resonant = (1..count)
            .map(|pair| match kind {
                DiscType::Cavity if pair <= CAVITY_TRAPPED_PAIRS => true,
                DiscType::Cavity if pair == CAVITY_TRAPPED_PAIRS + 1 => {
                    uniform(rng) < CAVITY_FOURTH_RESONANCE
                }
                DiscType::Open if dominant.is_none() => uniform(rng) < OPEN_RESONANCE_CHANCE,
                _ => false,
            })
            .collect();
        Disc {
            kind,
            ratio,
            dominant,
            weights,
            resonant,
        }
    }

    /// The drawn count.
    pub(crate) fn count(&self) -> usize {
        self.weights.len()
    }

    /// The dominant moon among the first `n`: in the outer half (Titan is
    /// the sixth of Saturn's seven regular moons; legacy), none for a
    /// lone moon.
    pub(crate) fn dominant(&self, n: usize) -> Option<usize> {
        let (_, place) = self.dominant?;
        (n > 1).then(|| {
            let half = n / 2;
            (half + (place * (n - half) as f64) as usize).min(n - 1)
        })
    }

    /// The shares of the disc's mass of the first `n` moons, summing to 1:
    /// the dominant moon's drawn share and the rest by weight.
    pub(crate) fn shares(&self, n: usize) -> Vec<f64> {
        let weights = &self.weights[..n];
        match (self.dominant(n), self.dominant) {
            (Some(d), Some((held, _))) => {
                let rest: f64 = (0..n).filter(|&k| k != d).map(|k| weights[k]).sum();
                (0..n)
                    .map(|k| {
                        if k == d {
                            held
                        } else {
                            (1.0 - held) * weights[k] / rest
                        }
                    })
                    .collect()
            }
            _ => {
                let total: f64 = weights.iter().sum();
                weights.iter().map(|w| w / total).collect()
            }
        }
    }
}

/// A dominant moon's share: a bin of [`DOMINANT_BINS`], then uniform in it.
fn dominant_share(rng: &mut ChaCha8Rng) -> f64 {
    let pick = uniform(rng);
    let within = uniform(rng);
    let mut below = 0.0;
    for (i, (chance, lo, hi)) in DOMINANT_BINS.into_iter().enumerate() {
        below += chance;
        // The last bin takes what the chances' rounding leaves.
        if pick < below || i == DOMINANT_BINS.len() - 1 {
            return lo + (hi - lo) * within;
        }
    }
    unreachable!("DOMINANT_BINS is not empty")
}

/// The uniforms of a giant's orbits, drawn on its `moons/orbits` stream:
/// the first orbit, then per moon its eccentricity's, its perihelion
/// longitude's and (from the second) its spacing's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OrbitDraws {
    pub first: f64,
    pub eccentricity: Vec<f64>,
    pub longitude: Vec<f64>,
    pub spacing: Vec<f64>,
}

impl OrbitDraws {
    pub(crate) fn draw(count: usize, rng: &mut ChaCha8Rng) -> OrbitDraws {
        let first = uniform(rng);
        let (mut eccentricity, mut longitude, mut spacing) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..count {
            eccentricity.push(uniform(rng));
            longitude.push(uniform(rng));
            if k > 0 {
                spacing.push(uniform(rng));
            }
        }
        OrbitDraws {
            first,
            eccentricity,
            longitude,
            spacing,
        }
    }
}

/// What the placement reads of the giant and the system.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    /// The giant's radius.
    pub radius: AstronomicalUnit,
    /// The giant's mass.
    pub mass: EarthMass,
    /// [`tides::PROGRADE_STABLE_HILL_FRACTION`] of the Hill radius at the
    /// giant's periapsis ([`hill`]).
    pub reach: AstronomicalUnit,
}

/// One placed moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    pub a: AstronomicalUnit,
    pub e: f64,
    pub period: Day,
    pub mass: EarthMass,
    pub share: f64,
    /// In 2:1 with the moon inside it.
    pub resonant: bool,
}

impl Layout {
    /// The giant's mass in solar masses, the host of Kepler's law.
    fn host(&self) -> SolarMass {
        SolarMass::from(Kilogram::from(self.mass))
    }

    /// The moons of `disc` placed with `draws`: as many as fit, the disc's
    /// mass shared among them, placed again until the count holds (each
    /// pass places fewer, so it ends).
    pub(crate) fn place(&self, disc: &Disc, draws: &OrbitDraws) -> Vec<Placed> {
        let mut n = disc.count();
        loop {
            let placed = self.place_n(disc, draws, n);
            if placed.len() == n || placed.is_empty() {
                return placed;
            }
            n = placed.len();
        }
    }

    /// The first `n` moons of `disc`, stopped before the first that does
    /// not fit.
    fn place_n(&self, disc: &Disc, draws: &OrbitDraws, n: usize) -> Vec<Placed> {
        let host = self.host();
        let shares = disc.shares(n);
        let dominant = disc.dominant(n);
        let (lo, hi) = FIRST_ORBIT_RADII;
        let mut placed: Vec<Placed> = Vec::with_capacity(n);
        for (k, &share) in shares.iter().enumerate().take(n) {
            let u = draws.eccentricity[k];
            let e = if dominant == Some(k) {
                DOMINANT_ECCENTRICITY * u
            } else {
                let (lo, hi) = FORCED_ECCENTRICITY;
                (lo.ln() + (hi / lo).ln() * u).exp()
            };
            let mass = EarthMass(self.mass.0 * disc.ratio * share);
            let resonant = k > 0 && disc.resonant[k - 1];
            let a = match placed.last() {
                None => lo + (hi - lo) * draws.first,
                Some(inner) if resonant => {
                    orbit::semi_major_axis(Day(RESONANT_RATIO * inner.period.0), host).0
                        / self.radius.0
                }
                Some(inner) => {
                    let delta = spacing(draws.spacing[k - 1]);
                    match outer_axis(inner, mass, e, delta, self.mass) {
                        Some(a) => a.0 / self.radius.0,
                        None => break,
                    }
                }
            };
            let a = AstronomicalUnit(a * self.radius.0);
            if a.0 * (1.0 + e) >= self.reach.0 {
                break;
            }
            placed.push(Placed {
                a,
                e,
                period: orbit::period(a, host),
                mass,
                share: shares[k],
                resonant,
            });
        }
        placed
    }
}

/// Δ from its uniform `u`, uniform in [`SPACING`].
pub(crate) fn spacing(u: f64) -> f64 {
    let (lo, hi) = SPACING;
    lo + (hi - lo) * u
}

/// The Hill radius of the planet of `trial`, of `mass`, at the periapsis
/// of its orbit round its star ([`orbit::hill_radius`]).
pub(crate) fn hill(trial: &Trial, mass: EarthMass) -> AstronomicalUnit {
    let around = &trial.orbit;
    AstronomicalUnit::from(orbit::hill_radius(
        Metre::from(*around.semi_major_axis.value()),
        around.eccentricity.value().get(),
        Kilogram::from(mass),
        Kilogram::from(*trial.host_mass.value()),
    ))
}

/// The heaviest moon a giant of `mass` and `radius` keeps at `age` on its
/// orbit of semi-major axis `axis` round a star of `star`:
/// [`science::tides::max_moon_mass`] with the enveloped planets' `k2/Q`.
pub(crate) fn max_moon_mass(
    star: SolarMass,
    mass: EarthMass,
    radius: AstronomicalUnit,
    axis: AstronomicalUnit,
    age: Gyr,
) -> EarthMass {
    EarthMass::from(tides::max_moon_mass(
        Kilogram::from(star),
        Kilogram::from(mass),
        Metre::from(radius),
        Metre::from(axis),
        ENVELOPED_K2_OVER_Q,
        Second::from(Year::from(age)),
    ))
}

/// The semi-major axis of a moon of `mass` and eccentricity `e` whose
/// periapsis lies `delta` mutual Hill radii beyond `inner`'s apoapsis
/// round a giant of `giant`: [`orbit::mutual_hill_spacing`] solved for
/// the outer axis. `None` when no axis gives that spacing.
pub(crate) fn outer_axis(
    inner: &Placed,
    mass: EarthMass,
    e: f64,
    delta: f64,
    giant: EarthMass,
) -> Option<AstronomicalUnit> {
    // The mutual Hill radius over the mean axis, `((m1 + m2) / 3M)^⅓`.
    let h = ((inner.mass.0 + mass.0) / (3.0 * giant.0)).cbrt();
    let half = delta * h / 2.0;
    let denominator = 1.0 - e - half;
    (denominator > 0.0).then(|| AstronomicalUnit(inner.a.0 * (1.0 + inner.e + half) / denominator))
}

/// The moons of every giant of `drawn`, whose planets are modelled as
/// `states` (in the placements' order), and the impact moon of each rocky
/// planet that kept one (`impacts`, aligned with the placements, #1297):
/// grouped by planet, closest first.
///
/// # Errors
///
/// The trace's, the contract's (a designation), and those of each moon's
/// chain and spin.
pub(crate) fn draw(
    drawn: &Drawn,
    states: &[PlanetState],
    impacts: &[Option<ImpactMoon>],
    trace: &mut Trace,
) -> Result<Vec<Placement>, SystemError> {
    let mut moons = Vec::new();
    for (rank, ((placement, state), impact)) in
        (0_u32..).zip(drawn.placements.iter().zip(states).zip(impacts))
    {
        let Some(gas) = disc_kind(*state.class.value()) else {
            moons.extend(
                impact
                    .map(|impact| {
                        of_impact(
                            (drawn.designation.system, drawn.seed),
                            rank,
                            placement,
                            state,
                            impact,
                            trace,
                        )
                    })
                    .transpose()?,
            );
            continue;
        };
        moons.extend(of_giant(drawn, rank, placement, state, gas, trace)?);
    }
    Ok(moons)
}

/// The impact moon of the rocky planet at `rank`: its only moon, number
/// 1, born round (e = 0) in the planet's equator (i = 0), where the
/// planet's impact draw left it (decided with the user 2026-12-13, #1297).
pub(crate) fn of_impact(
    (system, system_seed): (SystemNumber, Seed),
    rank: u32,
    planet: &Placement,
    state: &PlanetState,
    impact: ImpactMoon,
    trace: &mut Trace,
) -> Result<Placement, SystemError> {
    let mass = trace.record(
        Code::of(codes::IMPACT_MASS),
        impact.mass,
        &[state.bulk.mass.node(), impact.mass_from],
    )?;
    let a = trace.record(
        Code::of(codes::IMPACT_AXIS),
        impact.axis,
        &[state.bulk.mass.node(), impact.axis_from],
    )?;
    let host_mass = trace.record(
        Code::of(codes::HOST_MASS),
        SolarMass::from(Kilogram::from(*state.bulk.mass.value())),
        &[state.bulk.mass.node()],
    )?;
    let round = trace.leaf(
        Code::of(codes::IMPACT_ROUND),
        Degree(0.0),
        Provenance::Imposed,
    )?;
    let designation = Designation::moon(system, rank, 1)?;
    let seed = system_seed.derive(&designation.seed_key());
    let mut stream = ChaCha8Rng::seed_from_u64(planet.seed.derive("moons/impact-orbit").get());
    let orbit = Orbit {
        host: BodyPath::Planet { rank },
        semi_major_axis: a,
        eccentricity: trace.leaf(
            Code::of(codes::ECCENTRICITY),
            fraction(0.0, codes::ECCENTRICITY)?,
            Provenance::Imposed,
        )?,
        period: trace.record(
            Code::of(codes::PERIOD),
            orbit::period(impact.axis, *host_mass.value()),
            &[a.node(), host_mass.node()],
        )?,
        perihelion_longitude: trace.leaf(
            Code::of(codes::PERIHELION_LONGITUDE),
            Degree(FULL_TURN.0 * uniform(&mut stream)),
            Provenance::Drawn,
        )?,
        inclination: round,
    };
    let trial = Trial {
        seed,
        mass,
        orbit,
        sources: planet.trial.sources.clone(),
        received: planet.trial.received,
        age: planet.trial.age,
        metallicity: planet.trial.metallicity,
        ice_line: planet.trial.ice_line,
        archetype: None,
        host_mass,
        heliocentric: Some(planet.trial.orbit.clone()),
    };
    let Classified { outcome, chain } = chained_in(&trial, trace)?;
    let spin = placed_spin(
        outcome.class,
        &trial,
        outcome.radius,
        None,
        chain.as_ref(),
        trace,
    )?;
    Ok(Placement {
        designation,
        seed,
        spin,
        trial,
        chain,
    })
}

/// The moons of the giant at `rank`, a gas giant when `gas`.
fn of_giant(
    drawn: &Drawn,
    rank: u32,
    planet: &Placement,
    state: &PlanetState,
    gas: bool,
    trace: &mut Trace,
) -> Result<Vec<Placement>, SystemError> {
    let stream = |label: &str| ChaCha8Rng::seed_from_u64(planet.seed.derive(label).get());
    let mass = *state.bulk.mass.value();
    let disc = Disc::draw(gas, mass, &mut stream("moons/disc"));
    let draws = OrbitDraws::draw(disc.count(), &mut stream("moons/orbits"));
    let radius = AstronomicalUnit::from(Metre::from(*state.bulk.radius.value()));
    let star_orbit = &planet.trial.orbit;
    let star = *planet.trial.host_mass.value();
    let layout = Layout {
        radius,
        mass,
        reach: AstronomicalUnit(tides::PROGRADE_STABLE_HILL_FRACTION * hill(&planet.trial, mass).0),
    };
    let placed = layout.place(&disc, &draws);
    let axis = star_orbit.semi_major_axis;
    let age = drawn.age;
    if placed.is_empty() {
        return Ok(Vec::new());
    }
    // Recorded even when it removes every moon: the trace tells why.
    let bound = max_moon_mass(star, mass, radius, *axis.value(), *age.value());
    let giant = Giant::record(&disc, planet, state, radius, trace)?;
    let bound = trace.record(
        Code::of(codes::MAX_MASS),
        bound,
        &[
            planet.trial.host_mass.node(),
            state.bulk.mass.node(),
            state.bulk.radius.node(),
            axis.node(),
            age.node(),
        ],
    )?;
    let mut moons = Vec::with_capacity(placed.len());
    // The inner neighbour's axis, eccentricity and mass, which place the
    // next moon, kept or not.
    let mut inner: Option<(
        Traced<AstronomicalUnit>,
        Traced<Fraction>,
        Traced<EarthMass>,
    )> = None;
    for (k, moon) in placed.iter().enumerate() {
        let share = fraction(moon.share, codes::SHARE)?;
        let share = trace.leaf(Code::of(codes::SHARE), share, Provenance::Drawn)?;
        let moon_mass = trace.record(
            Code::of(codes::MASS),
            moon.mass,
            &[share.node(), giant.disc_mass.node()],
        )?;
        let e = fraction(moon.e, codes::ECCENTRICITY)?;
        let e = trace.leaf(Code::of(codes::ECCENTRICITY), e, Provenance::Drawn)?;
        let a = match inner {
            Some((inner, ..)) if moon.resonant => trace.record(
                Code::of(codes::SEMI_MAJOR_AXIS),
                moon.a,
                &[inner.node(), giant.host_mass.node()],
            )?,
            Some((inner_a, inner_e, inner_mass)) => {
                let u = fraction(draws.spacing[k - 1], codes::SPACING_DRAW)?;
                let u = trace.leaf(Code::of(codes::SPACING_DRAW), u, Provenance::Drawn)?;
                trace.record(
                    Code::of(codes::SEMI_MAJOR_AXIS),
                    moon.a,
                    &[
                        inner_a.node(),
                        inner_e.node(),
                        inner_mass.node(),
                        moon_mass.node(),
                        u.node(),
                        giant.host_mass.node(),
                    ],
                )?
            }
            None => {
                let u = fraction(draws.first, codes::FIRST_ORBIT_DRAW)?;
                let u = trace.leaf(Code::of(codes::FIRST_ORBIT_DRAW), u, Provenance::Drawn)?;
                trace.record(
                    Code::of(codes::SEMI_MAJOR_AXIS),
                    moon.a,
                    &[u.node(), state.bulk.radius.node()],
                )?
            }
        };
        inner = Some((a, e, moon_mass));
        if moon.mass.0 > bound.value().0 {
            trace.record(
                Code::of(codes::TIDAL_LOSS),
                moon.mass,
                &[moon_mass.node(), bound.node()],
            )?;
            continue;
        }
        let number = moons.len() as u32 + 1;
        let designation = Designation::moon(drawn.designation.system, rank, number)?;
        let seed = drawn.seed.derive(&designation.seed_key());
        let orbit = Orbit {
            host: BodyPath::Planet { rank },
            semi_major_axis: a,
            eccentricity: e,
            period: trace.record(
                Code::of(codes::PERIOD),
                moon.period,
                &[a.node(), giant.host_mass.node()],
            )?,
            perihelion_longitude: trace.leaf(
                Code::of(codes::PERIHELION_LONGITUDE),
                Degree(FULL_TURN.0 * draws.longitude[k]),
                Provenance::Drawn,
            )?,
            inclination: giant.inclination,
        };
        let trial = Trial {
            seed,
            mass: moon_mass,
            orbit,
            sources: planet.trial.sources.clone(),
            received: planet.trial.received,
            age: planet.trial.age,
            metallicity: planet.trial.metallicity,
            ice_line: giant.ice_line,
            archetype: None,
            host_mass: giant.host_mass,
            heliocentric: Some(planet.trial.orbit.clone()),
        };
        let Classified { outcome, chain } = chained_in(&trial, trace)?;
        let spin = placed_spin(
            outcome.class,
            &trial,
            outcome.radius,
            None,
            chain.as_ref(),
            trace,
        )?;
        moons.push(Placement {
            designation,
            seed,
            spin,
            trial,
            chain,
        });
    }
    Ok(moons)
}

/// `value` as a fraction, or `contract.not-finite` under `code`.
fn fraction(value: f64, code: &str) -> Result<Fraction, SystemError> {
    Fraction::new(value).ok_or_else(|| {
        SystemError::Contract(ContractError::NotFinite {
            code: code.to_owned(),
        })
    })
}

/// The nodes a giant's moons share.
struct Giant {
    disc_mass: Traced<EarthMass>,
    host_mass: Traced<SolarMass>,
    inclination: Traced<Degree>,
    ice_line: Traced<AstronomicalUnit>,
}

impl Giant {
    fn record(
        disc: &Disc,
        planet: &Placement,
        state: &PlanetState,
        radius: AstronomicalUnit,
        trace: &mut Trace,
    ) -> Result<Giant, SystemError> {
        let mass = state.bulk.mass;
        let provenance = match disc.kind {
            DiscType::Impact => Provenance::Imposed,
            DiscType::Cavity | DiscType::Open => Provenance::Drawn,
        };
        let kind = trace.leaf(
            Code::of(codes::DISC_TYPE),
            Code::of(disc.kind.code()),
            provenance,
        )?;
        let ratio = fraction(disc.ratio, codes::DISC_RATIO)?;
        let ratio = trace.leaf(Code::of(codes::DISC_RATIO), ratio, Provenance::Drawn)?;
        let disc_mass = trace.record(
            Code::of(codes::DISC_MASS),
            EarthMass(mass.value().0 * disc.ratio),
            &[ratio.node(), mass.node(), kind.node()],
        )?;
        let host_mass = trace.record(
            Code::of(codes::HOST_MASS),
            SolarMass::from(Kilogram::from(*mass.value())),
            &[mass.node()],
        )?;
        let obliquity = state.spin.obliquity;
        let inclination = trace.record(
            Code::of(codes::INCLINATION),
            *obliquity.value(),
            &[obliquity.node()],
        )?;
        let equilibrium = planet.trial.received.equilibrium;
        let (radii, at, power) = ICE_LINE;
        let line = radii * (equilibrium.value().0 / at.0).powi(power) * radius.0;
        let ice_line = trace.record(
            Code::of(codes::ICE_LINE),
            AstronomicalUnit(line),
            &[equilibrium.node(), state.bulk.radius.node()],
        )?;
        Ok(Giant {
            disc_mass,
            host_mass,
            inclination,
            ice_line,
        })
    }
}

#[cfg(test)]
#[path = "moons_tests.rs"]
mod tests;
