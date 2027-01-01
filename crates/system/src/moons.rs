//! The regular moons of giant planets (#1296, step 2a of T2, #604), and
//! the moons of rocky planets (#1297, step 2b). Owner: mapgen3.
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
//!   the usual first orbit's lowest 4 R_p as long as `ρ_p / ρ_m < 32`,
//!   true of every giant and moon the engine makes; the first orbit
//!   after a capture starts at 2 R_p ([`REMNANT_FIRST_ORBIT_RADII`]), so
//!   every giant moon is checked against the limit with its own density,
//!   and one whose periapsis lies inside it is removed with its mass
//!   (`system.moons.unstable`), the next taking its number. Rings come
//!   with T8.
//! - **Capture.** An ice giant captures a Triton-like moon with
//!   [`TRITON_ODDS`] ([`triton`], on the `moons/capture` stream), last of
//!   its moons, on a circular orbit of 12 to 16 R_p, retrograde in two
//!   cases of three. A capture past its reach (0.5 of the Hill radius
//!   when its inclination to the giant's orbit is above 90°, else 0.36)
//!   or above the tidal bound is not placed and the chain stays whole.
//!   A placed one leaves the regular moons [`REMNANT_SHARE`] of the disc,
//!   a first orbit of 2 to 4 R_p, and a chain that stops before
//!   [`REMNANT_CUT`] of its axis.
//! - **Composition.** A moon inside the disc's ice line ([`ICE_LINE`]) is
//!   rocky, outside it icy: the moon's trial carries that line as its
//!   `ice_line`. A drawn moon never migrated, an asked one's pinned ice
//!   is a layer whatever the line (#1462), and neither captures an
//!   envelope (`planet::draws`).
//! - **Asked moons.** A moon archetype (#1095) goes round the copy of its
//!   host archetype that `archetype::moons_for` names. Its mass, axis,
//!   eccentricity and longitude are drawn in its ranges on the giant's
//!   `moons/asked/<id>` stream ([`asked_moon`]). A disc moon replaces the
//!   unclaimed drawn moon closest to it, its mass lost with it, not shared
//!   again (`system.moons.replaced`), and the drawn moons closer to it
//!   than [`SPACING`]`.0` mutual Hill radii are removed
//!   (`system.moons.unstable`, [`Layout::with_asked`]); a captured one
//!   (`triton-like`) replaces the capture, read on the same
//!   `moons/capture` uniforms, retrograde ([`asked_triton`]). Its trial
//!   carries its archetype, whose composition `planet::draws` applies.
//!   One that cannot last (a host not a giant, or not an ice giant for a
//!   captured one; past the reach, inside the Roche limit or above the
//!   tidal bound) fails with `system.asked-moon-lost`.
//! - **Resonance heat** (#1371). The inner moon of each drawn 2:1 pair,
//!   and an asked moon whose archetype names its outer partner (its mass
//!   ratio drawn last on its stream; the partner at the commensurate
//!   axis, not placed), carries the pair's equilibrium heat in
//!   `Trial::resonance` ([`crate::resonance`]), under the giant's
//!   `k2/Q` set on its innermost regular moon (Jupiter's when that moon
//!   is an asked member of a Laplace chain, #1395), recorded only round a
//!   giant with such a pair.
//! - **Rounding** (#1520). The eccentricity drawn here is the one a moon
//!   starts on; its planet chain damps it over the age
//!   (`planet::heat::eccentricity_left`), and the state publishes that.
//!
//! A rocky planet keeps the impact moon its chain left it
//! ([`crate::impact`]); one with a surface (no envelope kept) may have
//! captured moons ([`captures`]), and debris moons ([`debris`]) when it
//! has no impact moon, each candidate drawn whatever the odds. They last
//! inside the reach (0.36 of the Hill radius prograde,
//! [`RETROGRADE_REACH`] retrograde, on the inclination to the planet's
//! orbit), outside the rigid Roche limit, under the tidal bound of a
//! planet its star despun, and `k50` apart unless both are captured
//! ([`Rocky::fates`]); the impact moon is never dropped. They are numbered
//! closest first, and a corotating planet's state names its impact moon's
//! number.
//!
//! Triton-like captures are step 2c (#1316). The sources and the choices
//! are on [How many moons?](../../../docs/science/how-many-moons.md).

use std::borrow::Cow;
use std::collections::BTreeMap;

use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::heat::{ENVELOPED_K2_OVER_Q, ROCKY_K2_OVER_Q};
use science::orbit;
use science::tides;
use science::units::{
    AstronomicalUnit, Day, Degree, EarthMass, EarthRadius, Fraction, Gyr, Kelvin, Kilogram,
    KilogramPerCubicMetre, Metre, Radian, Second, SolarMass, Watt, Year,
};
use timeline::{
    BodyPath, Code, ContractError, Designation, NodeId, NodeValue, NodeValueOf, Orbit, PlanetClass,
    PlanetState, Provenance, Seed, SpinState, SystemNumber, Trace, Traced,
};

use crate::ArchetypeId;
use crate::archetype::{self, MoonOrigin, MoonPlacement};
use crate::draw::placed_spin;
use crate::impact::ImpactMoon;
use crate::planet::chained_in;
use crate::random::uniform;
use crate::resonance;
use crate::{Classified, Drawn, KeptChain, Placement, SystemError, Trial};

/// Cause codes of the moons' nodes.
mod codes {
    pub(crate) const DISC_TYPE: &str = "system.moons.disc-type";
    pub(crate) const DISC_RATIO: &str = "system.moons.disc-ratio";
    pub(crate) const DISC_MASS: &str = "system.moons.disc-mass";
    pub(crate) const ICE_LINE: &str = "system.moons.ice-line";
    pub(crate) const HOST_MASS: &str = "system.moons.host-mass";
    /// A regular moon orbits in its planet's equator: its inclination to
    /// the planet's orbit is the planet's obliquity (plus a debris moon's
    /// drawn tilt).
    pub(crate) const INCLINATION: &str = "system.moons.inclination";
    pub(crate) const SHARE: &str = "system.moons.share";
    pub(crate) const MASS: &str = "system.moons.mass";
    pub(crate) const SEMI_MAJOR_AXIS: &str = "system.moons.semi-major-axis";
    /// An asked moon's axis in radii of its giant, as asked (#1095).
    pub(crate) const AXIS_RADII: &str = "system.moons.axis-radii";
    pub(crate) const ECCENTRICITY: &str = "system.moons.eccentricity";
    pub(crate) const PERIOD: &str = "system.moons.period";
    pub(crate) const PERIHELION_LONGITUDE: &str = "system.moons.perihelion-longitude";
    /// The uniform that places the first moon in [`super::FIRST_ORBIT_RADII`].
    pub(crate) const FIRST_ORBIT_DRAW: &str = "system.moons.first-orbit-draw";
    /// The uniform that gives a spaced moon its Δ in [`super::SPACING`].
    pub(crate) const SPACING_DRAW: &str = "system.moons.spacing-draw";
    /// Whether the moon went through Laplace-like resonances (a 2:1 chain
    /// of three or more, not its innermost): drawn from the chain, or an
    /// archetype's input.
    pub(crate) const LAPLACE: &str = "system.moons.laplace";
    /// Whether the moon is made of chondritic rock (#1354): imposed on
    /// every moon of a giant, drawn, asked or captured.
    pub(crate) const CHONDRITIC: &str = "system.moons.chondritic";
    /// The heaviest moon the giant's tides leave it over the age.
    pub(crate) const MAX_MASS: &str = "system.moons.max-mass";
    /// A moon above [`MAX_MASS`], removed with its mass.
    pub(crate) const TIDAL_LOSS: &str = "system.moons.tidal-loss";
    /// The impact moon's mass, as the planet's impact draw left it.
    pub(crate) const IMPACT_MASS: &str = "system.moons.impact-mass";
    /// The impact moon's semi-major axis, where the planet's impact draw
    /// left it.
    pub(crate) const IMPACT_AXIS: &str = "system.moons.impact-axis";
    /// The impact moon's orbit starts round, in the planet's equator: its
    /// inclination to the planet's orbit is the planet's obliquity.
    pub(crate) const IMPACT_ROUND: &str = "system.moons.impact-round-orbit";
    /// The uniform of a debris moon's mass ratio or a captured moon's
    /// radius.
    pub(crate) const MASS_DRAW: &str = "system.moons.mass-draw";
    /// The uniform of a debris or captured moon's semi-major axis.
    pub(crate) const AXIS_DRAW: &str = "system.moons.axis-draw";
    /// A debris moon's tilt to its planet's equator, or a captured moon's
    /// inclination to its planet's orbit, as drawn.
    pub(crate) const DRAWN_INCLINATION: &str = "system.moons.drawn-inclination";
    /// A moon past the reach, inside the Roche limit, or (a rocky
    /// planet's) above the tidal bound, dropped.
    pub(crate) const UNSTABLE: &str = "system.moons.unstable";
    /// A drawn moon an asked one took the place of (#1095): its mass is
    /// lost, not shared again.
    pub(crate) const REPLACED: &str = "system.moons.replaced";
    /// A rocky planet's moon closer than `k50` to a heavier kept one,
    /// dropped.
    pub(crate) const TOO_CLOSE: &str = "system.moons.too-close";
    /// The odds that an ice giant captured a Triton-like moon, as drawn.
    pub(crate) const TRITON_ODDS: &str = "system.moons.triton-odds";
    /// The uniform of the captured moon's mass ratio.
    pub(crate) const TRITON_MASS_RATIO: &str = "system.moons.triton-mass-ratio";
    /// The uniform of the captured moon's semi-major axis.
    pub(crate) const TRITON_AXIS_DRAW: &str = "system.moons.triton-axis-draw";
    /// The uniform that gives the captured moon its sense.
    pub(crate) const TRITON_SENSE: &str = "system.moons.triton-sense";
    /// The captured moon's inclination to the giant's equator, as drawn.
    pub(crate) const TRITON_EQUATOR_INCLINATION: &str = "system.moons.triton-equator-inclination";
    /// The captured moon's node on the giant's equator, as drawn.
    pub(crate) const TRITON_NODE: &str = "system.moons.triton-node";
    /// The captured moon is icy whatever the disc: its ice line is 0 au.
    pub(crate) const TRITON_ICE_LINE: &str = "system.moons.triton-ice-line";
    /// The mass of an asked moon's outer 2:1 partner over its giant's, as
    /// asked (#1371).
    pub(crate) const PARTNER_RATIO: &str = "system.moons.partner-ratio";
    /// The mass of an asked moon's outer 2:1 partner, which is not placed.
    pub(crate) const PARTNER_MASS: &str = "system.moons.partner-mass";
    /// The axis of an asked moon's outer 2:1 partner.
    pub(crate) const PARTNER_AXIS: &str = "system.moons.partner-axis";
    /// The share of the disc the regular moons keep after a capture.
    pub(crate) const REMNANT_SHARE: &str = "system.moons.remnant-share";
    /// A corotating planet's moon number, its impact moon's rank among its
    /// moons closest first.
    pub(crate) const COROTATING_MOON: &str = "system.moons.corotating-moon";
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

/// Calibration: the eccentricity a moon among others starts on, 0.001 to
/// 0.01, log-uniform, anchored on the forced ones of today: Ganymede
/// 0.0013, Io 0.0041, Europa 0.009 (JPL mean elements; decision 9 of
/// #1296). The tides then damp it (#1520).
pub(crate) const STARTING_ECCENTRICITY: (f64, f64) = (0.001, 0.01);

/// Calibration: the eccentricity a dominant moon starts on, uniform up to
/// 0.03, anchored on Titan's 0.0288 of today (JPL; decision 9 of #1296).
/// The tides then damp it (#1520).
pub(crate) const DOMINANT_ECCENTRICITY: f64 = 0.03;

/// Source: the share of the Hill radius within which a retrograde moon's
/// orbit lasts, 1/2 (Barnes & O'Brien 2002, ApJ 575, 1087; item 9 of
/// #1296). The prograde share is
/// [`tides::PROGRADE_STABLE_HILL_FRACTION`], 0.36.
pub(crate) const RETROGRADE_REACH: f64 = 0.5;

/// Calibration: a rocky planet without an impact moon has debris moons
/// in 1/5 of the draws (legacy's, item 16 of #1296).
pub(crate) const DEBRIS_ODDS: f64 = 0.2;

/// Calibration: the chance of a second debris moon, the count being
/// `1 + (u < 0.5)` (value 5 of #1297, the user's 2026-12-13).
pub(crate) const DEBRIS_SECOND: f64 = 0.5;

/// Calibration: the first and the second debris moon's semi-major axes,
/// log-uniform in 2.2 to 4 and 5 to 9 planet radii (legacy's; Phobos at
/// 2.76, Deimos at 6.92 Mars radii, JPL; item 16 of #1296).
pub(crate) const DEBRIS_ORBITS: [(f64, f64); 2] = [(2.2, 4.0), (5.0, 9.0)];

/// Source: a debris moon's mass over its planet's, log-uniform under
/// 1e-7 (Canup & Salmon 2018, Sci. Adv. 4, eaar6887; item 16 of #1296).
/// Calibration: the floor, 1e-9, anchored on Phobos's 1.7e-8 of Mars
/// (JPL; value 5 of #1297, the user's 2026-12-13).
pub(crate) const DEBRIS_MASS_RATIO: (f64, f64) = (1e-9, 1e-7);

/// Calibration: a debris moon's eccentricity, uniform in 0 to 0.02
/// (legacy's; value 5 of #1297).
pub(crate) const DEBRIS_ECCENTRICITY: f64 = 0.02;

/// Calibration: a debris moon's tilt to its planet's equator, uniform in 0
/// to 2° (legacy's; value 5 of #1297).
pub(crate) const DEBRIS_INCLINATION: Degree = Degree(2.0);

/// Calibration: the density, 2.0 g/cm³, that turns a captured moon's drawn
/// radius into its mass and sets every debris or captured moon's rigid
/// Roche limit, anchored on Phobos (1.86) and Deimos (1.47, JPL) (user,
/// 2026-12-13, #1297). The density and radius a moon publishes come from
/// its own chain (`planet::chained_in`).
pub(crate) const SMALL_MOON_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(2000.0);

/// Calibration: a rocky planet captures moons in 15 % of the draws
/// (legacy's, item 16 of #1296).
pub(crate) const CAPTURE_ODDS: f64 = 0.15;

/// Calibration: the most captured moons, the count being `1 + ⌊3u⌋`
/// (value 6 of #1297, the user's 2026-12-13).
pub(crate) const CAPTURE_MAX: usize = 3;

/// Calibration: a captured moon's radius, log-uniform in 1 to 30 km
/// (legacy's, item 16 of #1296).
pub(crate) const CAPTURE_RADIUS_KM: (f64, f64) = (1.0, 30.0);

/// Calibration: a captured moon's semi-major axis, log-uniform in 0.05 to
/// 0.3 of the planet's Hill radius (legacy's, item 16 of #1296).
pub(crate) const CAPTURE_ORBIT: (f64, f64) = (0.05, 0.3);

/// Calibration: a captured moon's eccentricity, uniform in 0.1 to 0.45
/// (legacy's; value 6 of #1297).
pub(crate) const CAPTURE_ECCENTRICITY: (f64, f64) = (0.1, 0.45);

/// Calibration: the share of retrograde captured moons, 1/2 (legacy's,
/// item 16 of #1296).
pub(crate) const RETROGRADE_SHARE: f64 = 0.5;

/// Source: a prograde captured moon's inclination to its planet's orbit,
/// uniform in 10° to 55°, below the band 55° to 130° where the Kozai
/// cycles and the solar tide destabilise orbits (Carruba et al. 2002,
/// Icarus 158, 434; item 16 of #1296). Calibration: the 10° floor and the
/// uniform shape (legacy's).
pub(crate) const PROGRADE_INCLINATION: (Degree, Degree) = (Degree(10.0), Degree(55.0));

/// Source: a retrograde captured moon's inclination, uniform in 130° to
/// 170°, above the same band (Carruba et al. 2002; item 16 of #1296).
/// Calibration: the 170° ceiling and the uniform shape (legacy's).
pub(crate) const RETROGRADE_INCLINATION: (Degree, Degree) = (Degree(130.0), Degree(170.0));

/// Calibration: the share of ice giants that capture a Triton-like moon,
/// 0.35 (decision 6 of #1296).
pub(crate) const TRITON_ODDS: f64 = 0.35;

/// Calibration: a Triton-like moon's mass over its giant's, uniform in
/// 1.5e-4 to 3e-4 (Triton's 2.090e-4, JPL GM).
pub(crate) const TRITON_MASS_RATIO: (f64, f64) = (1.5e-4, 3.0e-4);

/// Calibration: a Triton-like moon's semi-major axis, uniform in 12 to 16
/// giant radii, twice the capture's pericentre floor `q_min` (Agnor &
/// Hamilton 2006, Nature 441, 192; Nogueira, Brasser & Gomes 2011, Icarus
/// 214, 113).
pub(crate) const TRITON_ORBIT_RADII: (f64, f64) = (12.0, 16.0);

/// Source: the share of retrograde Triton-like captures, 2/3 (Nogueira,
/// Brasser & Gomes 2011, Icarus 214, 113, section 3.3).
pub(crate) const TRITON_RETROGRADE_SHARE: f64 = 2.0 / 3.0;

/// Calibration: a retrograde Triton-like moon's inclination to the giant's
/// equator, uniform in 140° to 160° (read on Fig. 10 of Nogueira, Brasser
/// & Gomes 2011).
pub(crate) const TRITON_RETROGRADE_EQUATOR: (Degree, Degree) = (Degree(140.0), Degree(160.0));

/// Calibration: a prograde Triton-like moon's inclination to the giant's
/// equator, uniform in 20° to 70° (read on Fig. 10 of Nogueira, Brasser &
/// Gomes 2011).
pub(crate) const TRITON_PROGRADE_EQUATOR: (Degree, Degree) = (Degree(20.0), Degree(70.0));

/// Calibration: the share of the disc the regular moons keep after a
/// capture, 1/200 (decision 6 of #1296).
pub(crate) const REMNANT_SHARE: f64 = 1.0 / 200.0;

/// Calibration: the regular chain stops before a moon whose apoapsis
/// reaches this share of the captured moon's axis, 1/3 (Proteus / Triton =
/// 0.332, JPL).
pub(crate) const REMNANT_CUT: f64 = 1.0 / 3.0;

/// Calibration: the first orbit of the regular moons after a capture,
/// uniform in 2 to 4 giant radii: the lower bound anchored on Naiad
/// (1.95 R_N, JPL), the upper one the usual first orbit's floor (decision A
/// of #1296).
pub(crate) const REMNANT_FIRST_ORBIT_RADII: (f64, f64) = (2.0, 4.0);

/// Calibration: the disc's ice line, `11 (T_eq / 110 K)⁴` giant radii, of
/// the giant's equilibrium temperature: legacy's, which puts Jupiter's
/// line between Europa and Ganymede, and Saturn's at 3.50 Saturn radii,
/// beyond Mimas (3.19) and inside Enceladus (3.95) (derived; decision 5
/// of #1296). `(radii, temperature, power)`.
pub(crate) const ICE_LINE: (f64, Kelvin, i32) = (11.0, Kelvin(110.0), 4);

/// Definition: a resonant pair's period ratio, 2:1.
pub(crate) const RESONANT_RATIO: f64 = 2.0;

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
    /// The radii of the first orbit: [`FIRST_ORBIT_RADII`], or
    /// [`REMNANT_FIRST_ORBIT_RADII`] after a capture.
    pub first: (f64, f64),
    /// The share of the disc's mass the chain holds: 1, or
    /// [`REMNANT_SHARE`] after a capture.
    pub kept: f64,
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
        let (lo, hi) = self.first;
        let mut placed: Vec<Placed> = Vec::with_capacity(n);
        for (k, &share) in shares.iter().enumerate().take(n) {
            let u = draws.eccentricity[k];
            let e = if dominant == Some(k) {
                DOMINANT_ECCENTRICITY * u
            } else {
                let (lo, hi) = STARTING_ECCENTRICITY;
                (lo.ln() + (hi / lo).ln() * u).exp()
            };
            let mass = EarthMass(self.mass.0 * disc.ratio * share * self.kept);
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

/// A moon an archetype asks (#1095), drawn by [`asked_moon`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AskedMoon {
    pub id: ArchetypeId,
    pub mass: EarthMass,
    /// Its axis in radii of the giant, as drawn.
    pub radii: f64,
    pub e: f64,
    /// The uniform of its perihelion longitude.
    pub longitude: f64,
    /// The mass of its outer 2:1 partner over the giant's (#1371), when
    /// its archetype has one.
    pub partner: Option<f64>,
}

/// The asked moon `id` of `placement` round a giant, on the giant's `moons/asked/<id>` stream (from `seed`, the giant's): its mass,
/// axis, eccentricity and longitude, uniform in their ranges in that
/// order, then its partner's mass ratio when it has one (#1371). A
/// zero-width range is its value; its uniform is drawn all the same, so
/// the order never moves.
pub(crate) fn asked_moon(id: &ArchetypeId, placement: &MoonPlacement, seed: Seed) -> AskedMoon {
    let label = format!("moons/asked/{}", id.0.as_str());
    let mut rng = ChaCha8Rng::seed_from_u64(seed.derive(&label).get());
    let within = |rng: &mut ChaCha8Rng, (lo, hi): (f64, f64)| {
        let u = uniform(rng);
        if lo == hi { lo } else { between((lo, hi), u) }
    };
    let mass = EarthMass(within(&mut rng, (placement.mass.0.0, placement.mass.1.0)));
    let radii = within(&mut rng, placement.axis_radii);
    let e = within(&mut rng, placement.eccentricity);
    let longitude = uniform(&mut rng);
    AskedMoon {
        id: id.clone(),
        mass,
        radii,
        e,
        longitude,
        partner: placement.partner.map(|range| within(&mut rng, range)),
    }
}

impl AskedMoon {
    /// Its semi-major axis round a giant of `radius`.
    pub(crate) fn axis(&self, radius: AstronomicalUnit) -> AstronomicalUnit {
        AstronomicalUnit(self.radii * radius.0)
    }
}

/// Whether `moon` lasts round its giant of `radius`: its apoapsis inside
/// `reach`, its mass under the tidal `bound`, the checks a drawn moon
/// passes.
pub(crate) fn lasts(
    moon: &AskedMoon,
    radius: AstronomicalUnit,
    reach: AstronomicalUnit,
    bound: EarthMass,
) -> bool {
    moon.axis(radius).0 * (1.0 + moon.e) < reach.0 && moon.mass.0 <= bound.0
}

/// `Ok` when every moon of `asked` can go round a planet of `class`: a
/// giant, an ice giant for a captured one ([`captures_triton`]); else
/// `AskedMoonLost` for the first that cannot.
///
/// # Errors
///
/// `AskedMoonLost`.
pub(crate) fn asked_host_fits(
    asked: &[ArchetypeId],
    class: PlanetClass,
) -> Result<(), SystemError> {
    let fits = |id: &ArchetypeId| match archetype::moon(id).map(|m| m.origin) {
        Some(MoonOrigin::Captured) => captures_triton(class),
        _ => disc_kind(class).is_some(),
    };
    match asked.iter().find(|id| !fits(id)) {
        Some(id) => Err(SystemError::AskedMoonLost {
            archetype: id.clone(),
        }),
        None => Ok(()),
    }
}

/// Where a giant's moon comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// A drawn moon, by its index in the layout: it indexes
    /// [`OrbitDraws`]' longitudes and spacings, and its layout neighbour
    /// is `index - 1`.
    Drawn(usize),
    /// An asked moon, by its index among the asked ones.
    Asked(usize),
}

/// For each slot of `slots` (sorted by axis), whether it is in 2:1 with
/// the slot inside it: a resonant drawn moon whose layout neighbour is
/// still just inside it. An asked moon, or a drawn one an asked moon
/// replaced, breaks the link.
pub(crate) fn slot_links(slots: &[(Placed, Source)]) -> Vec<bool> {
    (0..slots.len())
        .map(|i| match (i.checked_sub(1).map(|j| slots[j].1), slots[i]) {
            (Some(Source::Drawn(inner)), (placed, Source::Drawn(k))) => {
                placed.resonant && k == inner + 1
            }
            _ => false,
        })
        .collect()
}

/// For each moon, whether it is of a 2:1 chain of three moons or more
/// and not its innermost; `links[i]` is whether moon `i` is linked to
/// the one inside it (legacy `resonance.rs:493-498`).
pub(crate) fn laplace_members(links: &[bool]) -> Vec<bool> {
    let mut members = vec![false; links.len()];
    let mut start = 0;
    while start < links.len() {
        // The chain runs from `start` over the moons linked to the one inside.
        let mut end = start + 1;
        while end < links.len() && links[end] {
            end += 1;
        }
        if end - start >= 3 {
            members[start + 1..end].fill(true);
        }
        start = end;
    }
    members
}

/// What [`Layout::with_asked`] makes of a giant's moons.
#[derive(Debug)]
pub(crate) struct WithAsked {
    /// The moons, sorted by `a`.
    pub moons: Vec<(Placed, Source)>,
    /// The drawn moons, by index, an asked one took the place of.
    pub replaced: Vec<usize>,
    /// The drawn moons, by index, removed for their spacing.
    pub removed: Vec<usize>,
}

impl Layout {
    /// The drawn moons `placed` with the `asked` ones put among them,
    /// and which drawn moons that replaced or removed. The asked moons, taken in increasing `a`, each
    /// replace the unclaimed drawn moon closest in `a` (or are appended
    /// when none is left); then every drawn moon closer than
    /// [`SPACING`]`.0` mutual Hill radii ([`orbit::mutual_hill_spacing`])
    /// to an asked one is removed.
    pub(crate) fn with_asked(&self, placed: Vec<Placed>, asked: &[AskedMoon]) -> WithAsked {
        let host = self.host();
        let mut moons: Vec<(Placed, Source)> = placed
            .into_iter()
            .enumerate()
            .map(|(k, moon)| (moon, Source::Drawn(k)))
            .collect();
        let mut replaced = Vec::new();
        let mut order: Vec<usize> = (0..asked.len()).collect();
        order.sort_by(|&x, &y| asked[x].radii.total_cmp(&asked[y].radii));
        for j in order {
            let moon = &asked[j];
            let a = moon.axis(self.radius);
            let placed = Placed {
                a,
                e: moon.e,
                period: orbit::period(a, host),
                mass: moon.mass,
                share: 0.0,
                resonant: false,
            };
            let slot = moons
                .iter()
                .enumerate()
                .filter(|(_, (_, source))| matches!(source, Source::Drawn(_)))
                .min_by(|(_, (x, _)), (_, (y, _))| {
                    (x.a.0 - a.0).abs().total_cmp(&(y.a.0 - a.0).abs())
                })
                .map(|(k, _)| k);
            match slot {
                Some(k) => {
                    if let Source::Drawn(d) = moons[k].1 {
                        replaced.push(d);
                    }
                    moons[k] = (placed, Source::Asked(j));
                }
                None => moons.push((placed, Source::Asked(j))),
            }
        }
        let pair = |moon: &Placed| orbit::Pair {
            mass: moon.mass,
            a: moon.a,
            e: Fraction::new(moon.e).expect("a placed eccentricity is finite"),
        };
        let spacing = |one: &Placed, other: &Placed| {
            let (inner, outer) = if one.a.0 <= other.a.0 {
                (one, other)
            } else {
                (other, one)
            };
            orbit::mutual_hill_spacing(pair(inner), pair(outer), host)
        };
        let asked_ones: Vec<Placed> = moons
            .iter()
            .filter(|(_, source)| matches!(source, Source::Asked(_)))
            .map(|(moon, _)| *moon)
            .collect();
        let mut removed = Vec::new();
        moons.retain(|(moon, source)| match source {
            Source::Drawn(k) if asked_ones.iter().any(|a| spacing(moon, a) < SPACING.0) => {
                removed.push(*k);
                false
            }
            _ => true,
        });
        moons.sort_by(|(x, _), (y, _)| x.a.0.total_cmp(&y.a.0));
        WithAsked {
            moons,
            removed,
            replaced,
        }
    }
}

/// The moons of every planet of `drawn`, whose planets are modelled as
/// `states` (in the placements' order): a giant's regular moons, and a
/// rocky planet's impact moon (`impacts`, aligned with the placements),
/// debris and captured moons (#1297). Grouped by planet, closest first.
/// A planet corotating with its impact moon has its state's moon number,
/// and its placement's in `drawn`, set to that moon's rank among its moons.
/// The moon archetypes of the request's `asked` (#1095) go round the
/// copies of their host archetype, in the placements' order
/// ([`archetype::moons_for`]).
///
/// # Errors
///
/// The trace's, the contract's (a designation), those of each moon's
/// chain and spin, and `AskedMoonLost` for an asked moon that cannot last.
pub(crate) fn draw(
    drawn: &mut Drawn,
    states: &mut [PlanetState],
    impacts: &[Option<ImpactMoon>],
    asked: &BTreeMap<ArchetypeId, u32>,
    trace: &mut Trace,
) -> Result<Vec<Placement>, SystemError> {
    let mut moons = Vec::new();
    let mut renamed = Vec::new();
    for (rank, ((placement, state), impact)) in
        (0_u32..).zip(drawn.placements.iter().zip(states).zip(impacts))
    {
        let wanted = match &placement.trial.archetype {
            Some(id) => {
                let copy = drawn.placements[..rank as usize]
                    .iter()
                    .filter(|earlier| earlier.trial.archetype.as_ref() == Some(id))
                    .count();
                archetype::moons_for(asked, id, copy as u32)
            }
            None => Vec::new(),
        };
        asked_host_fits(&wanted, *state.class.value())?;
        let Some(gas) = disc_kind(*state.class.value()) else {
            let (rocky, corotating) = of_rocky(
                (drawn.designation.system, drawn.seed),
                rank,
                placement,
                state,
                *impact,
                drawn.age,
                trace,
            )?;
            if let Some(corotating) = corotating {
                state.spin.state = corotating;
                renamed.push((rank, corotating));
            }
            moons.extend(rocky);
            continue;
        };
        moons.extend(of_giant(
            drawn, rank, placement, state, gas, &wanted, trace,
        )?);
    }
    // The draw's spin agrees with the modelled state's.
    for (rank, corotating) in renamed {
        drawn.placements[rank as usize].spin.state = corotating;
    }
    Ok(moons)
}

/// Where a rocky planet's moon comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    /// The giant impact's moon, as the planet's chain left it.
    Impact,
    /// A small moon of the impact's debris disc (Phobos, Deimos).
    Debris,
    /// A body captured from the planet's orbit.
    Capture,
}

/// A rocky planet's moon as drawn, before the checks of [`Rocky`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Candidate {
    pub origin: Origin,
    pub mass: EarthMass,
    pub a: AstronomicalUnit,
    pub e: f64,
    /// Against the planet's orbit, prograde below 90°: what the moon
    /// publishes and the reach reads.
    pub i: Degree,
    /// A regular moon's tilt to the planet's equator, what `k50` reads (0
    /// for the impact moon); a captured moon's `i`.
    pub tilt: Degree,
    /// The uniforms of its mass (a debris moon's mass ratio, a captured
    /// moon's radius) and of its axis; 0 for the impact moon.
    pub draws: (f64, f64),
    /// The uniform of its perihelion longitude.
    pub longitude: f64,
}

/// `lo (hi / lo)^u`: log-uniform in `(lo, hi)` from its uniform `u`.
fn log_between((lo, hi): (f64, f64), u: f64) -> f64 {
    lo * (hi / lo).powf(u)
}

/// `lo + (hi - lo) u`.
fn between((lo, hi): (f64, f64), u: f64) -> f64 {
    lo + (hi - lo) * u
}

/// The debris moons of a planet of `mass`, `radius` and `obliquity`, from
/// its `moons/debris` stream: none when it kept an impact moon. Every
/// candidate's uniforms are drawn whatever the odds and the count, so they
/// never shift the draws (legacy's rule): the odds, the count, then per
/// candidate its axis, its mass ratio, `e`, `i` and longitude.
pub(crate) fn debris(
    impact: bool,
    mass: EarthMass,
    radius: AstronomicalUnit,
    obliquity: Degree,
    rng: &mut ChaCha8Rng,
) -> Vec<Candidate> {
    let formed = uniform(rng) < DEBRIS_ODDS && !impact;
    let count = 1 + usize::from(uniform(rng) < DEBRIS_SECOND);
    let mut moons = Vec::new();
    for (k, orbit) in DEBRIS_ORBITS.into_iter().enumerate() {
        let axis = uniform(rng);
        let ratio = uniform(rng);
        let e = DEBRIS_ECCENTRICITY * uniform(rng);
        let tilt = Degree(DEBRIS_INCLINATION.0 * uniform(rng));
        let longitude = uniform(rng);
        if formed && k < count {
            moons.push(Candidate {
                origin: Origin::Debris,
                mass: EarthMass(mass.0 * log_between(DEBRIS_MASS_RATIO, ratio)),
                a: AstronomicalUnit(radius.0 * log_between(orbit, axis)),
                e,
                // shortcut: adds the tilts as if their nodes aligned (at most 2° off), until moon nodes are drawn
                // Definition: an inclination runs from 0° to 180°.
                i: Degree((obliquity.0 + tilt.0).min(180.0)),
                tilt,
                draws: (ratio, axis),
                longitude,
            });
        }
    }
    moons
}

/// The mass of a small moon of `radius` at [`SMALL_MOON_DENSITY`].
fn small_moon_mass(radius: Metre) -> EarthMass {
    let volume = 4.0 / 3.0 * std::f64::consts::PI * radius.0.powi(3);
    EarthMass::from(Kilogram(volume * SMALL_MOON_DENSITY.0))
}

/// The captured moons of a planet of Hill radius `hill`, from its
/// `moons/capture` stream, every candidate's uniforms drawn as in
/// [`debris`]: the odds, the count, then per candidate its radius, its
/// axis, `e`, its direction, `i` and longitude.
pub(crate) fn captures(hill: AstronomicalUnit, rng: &mut ChaCha8Rng) -> Vec<Candidate> {
    let formed = uniform(rng) < CAPTURE_ODDS;
    let count = (1 + (uniform(rng) * CAPTURE_MAX as f64) as usize).min(CAPTURE_MAX);
    let mut moons = Vec::new();
    for k in 0..CAPTURE_MAX {
        let size = uniform(rng);
        let axis = uniform(rng);
        let e = between(CAPTURE_ECCENTRICITY, uniform(rng));
        let band = if uniform(rng) < RETROGRADE_SHARE {
            RETROGRADE_INCLINATION
        } else {
            PROGRADE_INCLINATION
        };
        let i = Degree(between((band.0.0, band.1.0), uniform(rng)));
        let longitude = uniform(rng);
        if formed && k < count {
            let radius = Metre(1e3 * log_between(CAPTURE_RADIUS_KM, size));
            moons.push(Candidate {
                origin: Origin::Capture,
                mass: small_moon_mass(radius),
                a: AstronomicalUnit(hill.0 * log_between(CAPTURE_ORBIT, axis)),
                e,
                i,
                tilt: i,
                draws: (size, axis),
                longitude,
            });
        }
    }
    moons
}

/// The reach, in Hill radii, of an orbit inclined by `inclination` to its
/// planet's: [`RETROGRADE_REACH`] past 90° (a retrograde orbit, by
/// definition), else [`tides::PROGRADE_STABLE_HILL_FRACTION`].
pub(crate) fn capture_reach(inclination: Degree) -> f64 {
    // Definition: an orbit inclined past 90° is retrograde.
    if inclination.0 > 90.0 {
        RETROGRADE_REACH
    } else {
        tides::PROGRADE_STABLE_HILL_FRACTION
    }
}

/// Whether a giant of this class captures a Triton-like moon: ice giants
/// only (gas giants: #1345; mini-Neptunes: #1337).
pub(crate) fn captures_triton(class: PlanetClass) -> bool {
    class == PlanetClass::IceGiant
}

/// Whether a moon of `moon_density` on an orbit of `a` and `e` has its
/// periapsis inside the rigid Roche limit of its `giant` (radius, density).
fn inside_roche(
    giant: (Metre, KilogramPerCubicMetre),
    moon_density: KilogramPerCubicMetre,
    a: AstronomicalUnit,
    e: f64,
) -> bool {
    let limit = orbit::roche_limit(giant.0, giant.1, moon_density, orbit::Rigidity::Rigid);
    a.0 * (1.0 - e) <= AstronomicalUnit::from(limit).0
}

/// Whether a moon of `density` on an orbit of `a` and `e` keeps clear of
/// its `giant`'s rigid Roche limit: `Ok(false)` removes a drawn moon
/// (`asked` is `None`), an `asked` one is an error, never dropped.
///
/// # Errors
///
/// `AskedMoonLost` for an asked moon inside the limit.
pub(crate) fn roche_keeps(
    giant: (Metre, KilogramPerCubicMetre),
    density: KilogramPerCubicMetre,
    a: AstronomicalUnit,
    e: f64,
    asked: Option<&ArchetypeId>,
) -> Result<bool, SystemError> {
    if !inside_roche(giant, density, a, e) {
        return Ok(true);
    }
    match asked {
        Some(id) => Err(SystemError::AskedMoonLost {
            archetype: id.clone(),
        }),
        None => Ok(false),
    }
}

/// A Triton-like capture of an ice giant, from [`triton`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Triton {
    /// Its mass over the giant's.
    pub ratio: f64,
    /// Its semi-major axis, in giant radii.
    pub radii: f64,
    /// Its inclination to the giant's equator.
    pub to_equator: Degree,
    /// Its node on the giant's equator.
    pub node: Degree,
    /// Its perihelion longitude, a uniform draw like every moon's.
    pub longitude: f64,
    /// The seven uniforms, in draw order, odds first.
    pub draws: [f64; 7],
}

/// The Triton-like capture of an ice giant, `None` when it does not form.
/// Always seven uniforms, formed or not: the odds, the mass, the axis, the
/// sense, the inclination, the node, the longitude.
pub(crate) fn triton(rng: &mut ChaCha8Rng) -> Option<Triton> {
    let draws: [f64; 7] = std::array::from_fn(|_| uniform(rng));
    let band = if draws[3] < TRITON_RETROGRADE_SHARE {
        TRITON_RETROGRADE_EQUATOR
    } else {
        TRITON_PROGRADE_EQUATOR
    };
    (draws[0] < TRITON_ODDS).then(|| Triton {
        ratio: between(TRITON_MASS_RATIO, draws[1]),
        radii: between(TRITON_ORBIT_RADII, draws[2]),
        to_equator: Degree(between((band.0.0, band.1.0), draws[4])),
        node: Degree(draws[5] * FULL_TURN.0),
        longitude: draws[6],
        draws,
    })
}

/// An asked Triton-like capture (#1095) of the capture stream's seven
/// uniforms `draws`, of mass `ratio` of its giant's and axis `radii` giant
/// radii: always formed and retrograde, whatever the odds' and the sense's
/// uniforms, its inclination to the equator in
/// [`TRITON_RETROGRADE_EQUATOR`], its node and longitude as [`triton`]'s.
pub(crate) fn asked_triton(draws: [f64; 7], ratio: f64, radii: f64) -> Triton {
    let (lo, hi) = TRITON_RETROGRADE_EQUATOR;
    Triton {
        ratio,
        radii,
        to_equator: Degree(between((lo.0, hi.0), draws[4])),
        node: Degree(draws[5] * FULL_TURN.0),
        longitude: draws[6],
        draws,
    }
}

/// Why a candidate is not placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fate {
    Kept,
    /// Past the reach, inside the Roche limit, or above the tidal bound.
    Unstable,
    /// Closer than `k50` to the candidate at this index, heavier.
    TooClose(usize),
}

/// What the checks of a rocky planet's moons read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rocky {
    pub radius: AstronomicalUnit,
    pub mass: EarthMass,
    pub density: KilogramPerCubicMetre,
    /// The Hill radius at the planet's periapsis ([`hill`]).
    pub hill: AstronomicalUnit,
    /// The heaviest moon the planet keeps when its star despun it
    /// ([`max_moon_mass`], rocky `k2/Q`); `None` otherwise.
    pub bound: Option<EarthMass>,
    pub age: Gyr,
}

impl Rocky {
    fn host(&self) -> SolarMass {
        SolarMass::from(Kilogram::from(self.mass))
    }

    /// Whether `moon` lasts: its apoapsis inside the reach
    /// ([`tides::PROGRADE_STABLE_HILL_FRACTION`], [`RETROGRADE_REACH`]
    /// above 90°), its periapsis outside the rigid Roche limit of a
    /// [`SMALL_MOON_DENSITY`] body, its mass under the bound. The impact
    /// moon is not checked here: [`Rocky::fates`] exempts it, since the
    /// chain already braked the planet with it.
    pub(crate) fn stable(&self, moon: &Candidate) -> bool {
        let share = capture_reach(moon.i);
        let roche = AstronomicalUnit::from(orbit::roche_limit(
            Metre::from(self.radius),
            self.density,
            SMALL_MOON_DENSITY,
            orbit::Rigidity::Rigid,
        ));
        moon.a.0 * (1.0 + moon.e) < share * self.hill.0
            && moon.a.0 * (1.0 - moon.e) > roche.0
            && self.bound.is_none_or(|bound| moon.mass.0 <= bound.0)
    }

    /// `k50` of the regular (impact, debris) moons among `moons`: the
    /// system's age, the innermost one's period, the RMS of their `e` and
    /// tilt to the equator (value 7 of #1297); `None` without a regular
    /// moon.
    pub(crate) fn k50(&self, moons: &[&Candidate]) -> Option<f64> {
        let regular: Vec<_> = moons
            .iter()
            .filter(|moon| moon.origin != Origin::Capture)
            .collect();
        let n = regular.len() as f64;
        let rms = |of: &dyn Fn(&Candidate) -> f64| {
            (regular.iter().map(|moon| of(moon).powi(2)).sum::<f64>() / n).sqrt()
        };
        let innermost = regular.iter().map(|moon| moon.a.0).reduce(f64::min)?;
        Some(orbit::k50(
            self.age,
            orbit::period(AstronomicalUnit(innermost), self.host()),
            rms(&|moon| moon.e),
            Radian::from(Degree(rms(&|moon| moon.tilt.0))),
        ))
    }

    /// The spacing of `one` and `other` in mutual Hill radii, the outer's
    /// periapsis over the inner's apoapsis ([`orbit::mutual_hill_spacing`]).
    fn spacing(&self, one: &Candidate, other: &Candidate) -> f64 {
        let pair = |moon: &Candidate| orbit::Pair {
            mass: moon.mass,
            a: moon.a,
            e: Fraction::new(moon.e).expect("a drawn eccentricity is finite"),
        };
        let (inner, outer) = if one.a.0 <= other.a.0 {
            (one, other)
        } else {
            (other, one)
        };
        orbit::mutual_hill_spacing(pair(inner), pair(outer), self.host())
    }

    /// The fate of each of `candidates`: the unstable ones out, then the
    /// impact moon and the others heaviest first, each kept when at least
    /// `k50` from every kept moon. Two captured moons are never checked against each other
    /// (irregular moons overlap: Sheppard & Jewitt 2003, Nature 423, 261;
    /// Nesvorný et al. 2003, AJ 126, 398; #1297).
    pub(crate) fn fates(&self, candidates: &[Candidate]) -> Vec<Fate> {
        let mut fates: Vec<Fate> = candidates
            .iter()
            .map(|moon| {
                // The impact moon passed its own checks in the chain, which
                // already braked the planet with it: dropping it here would
                // leave a spin set by a moon that is not there.
                if moon.origin == Origin::Impact || self.stable(moon) {
                    Fate::Kept
                } else {
                    Fate::Unstable
                }
            })
            .collect();
        let mut order: Vec<usize> = (0..candidates.len())
            .filter(|&k| fates[k] == Fate::Kept)
            .collect();
        let stable: Vec<&Candidate> = order.iter().map(|&k| &candidates[k]).collect();
        let k50 = self.k50(&stable);
        // The impact moon first, so the spacing never drops it either: the
        // chain braked the planet with it.
        order.sort_by(|&x, &y| {
            let impact = |k: usize| candidates[k].origin == Origin::Impact;
            impact(y)
                .cmp(&impact(x))
                .then(candidates[y].mass.0.total_cmp(&candidates[x].mass.0))
        });
        let mut kept: Vec<usize> = Vec::new();
        for x in order {
            let moon = &candidates[x];
            let close = kept.iter().copied().find(|&y| {
                let other = &candidates[y];
                let both_captured =
                    moon.origin == Origin::Capture && other.origin == Origin::Capture;
                !both_captured && k50.is_some_and(|k50| self.spacing(moon, other) < k50)
            });
            match close {
                Some(y) => fates[x] = Fate::TooClose(y),
                None => kept.push(x),
            }
        }
        fates
    }
}

/// The indices of the kept `candidates` (by `fates`), closest first: the
/// moons' order, numbered from 1.
pub(crate) fn closest_first(candidates: &[Candidate], fates: &[Fate]) -> Vec<usize> {
    let mut kept: Vec<usize> = (0..candidates.len())
        .filter(|&k| fates[k] == Fate::Kept)
        .collect();
    kept.sort_by(|&x, &y| candidates[x].a.0.total_cmp(&candidates[y].a.0));
    kept
}

/// The planet's spin state `spin` naming `number` when it corotates with
/// a moon of another number: recorded from the old state (`None` when it
/// holds already, or does not corotate).
///
/// # Errors
///
/// The trace's.
pub(crate) fn corotating_with(
    spin: &Traced<SpinState>,
    number: u32,
    trace: &mut Trace,
) -> Result<Option<Traced<SpinState>>, SystemError> {
    match *spin.value() {
        SpinState::Corotating { moon } if moon != number => Ok(Some(trace.record(
            Code::of(codes::COROTATING_MOON),
            SpinState::Corotating { moon: number },
            &[spin.node()],
        )?)),
        _ => Ok(None),
    }
}

/// The moons of the rocky planet at `rank` (#1297): its impact moon, born
/// round (e = 0) in its equator (i = its obliquity) where its chain left it
/// (decided with the user 2026-12-13); its debris and captured moons
/// ([`debris`], [`captures`]) for a planet with a surface. They are
/// checked ([`Rocky::fates`]; a dropped one leaves `system.moons.unstable`
/// or `system.moons.too-close`), then numbered closest first, and the
/// planet's state, when it corotates with its impact moon, is given back
/// naming that moon's number.
///
/// # Errors
///
/// The trace's, the contract's (a designation), and those of each moon's
/// chain and spin.
pub(crate) fn of_rocky(
    (system, system_seed): (SystemNumber, Seed),
    rank: u32,
    planet: &Placement,
    state: &PlanetState,
    impact: Option<ImpactMoon>,
    age: Traced<Gyr>,
    trace: &mut Trace,
) -> Result<(Vec<Placement>, Option<Traced<SpinState>>), SystemError> {
    let stream = |label: &str| ChaCha8Rng::seed_from_u64(planet.seed.derive(label).get());
    let mass = *state.bulk.mass.value();
    let radius = AstronomicalUnit::from(Metre::from(*state.bulk.radius.value()));
    let hill = hill(&planet.trial, mass);
    let obliquity = *state.spin.obliquity.value();
    let mut candidates: Vec<Candidate> = impact
        .map(|impact| {
            impact_candidate(
                impact,
                obliquity,
                uniform(&mut stream("moons/impact-orbit")),
            )
        })
        .into_iter()
        .collect();
    if !crate::spin::is_enveloped(*state.class.value()) {
        candidates.extend(debris(
            impact.is_some(),
            mass,
            radius,
            obliquity,
            &mut stream("moons/debris"),
        ));
        candidates.extend(captures(hill, &mut stream("moons/capture")));
    }
    if candidates.is_empty() {
        return Ok((Vec::new(), None));
    }
    let star = *planet.trial.host_mass.value();
    let star_orbit = &planet.trial.orbit;
    let despun = !matches!(
        state.spin.state.value(),
        SpinState::Free | SpinState::Corotating { .. }
    );
    let bound = despun.then(|| {
        EarthMass::from(tides::max_moon_mass(
            Kilogram::from(star),
            Kilogram::from(mass),
            Metre::from(radius),
            Metre::from(*star_orbit.semi_major_axis.value()),
            ROCKY_K2_OVER_Q,
            Second::from(Year::from(*age.value())),
        ))
    });
    let rocky = Rocky {
        radius,
        mass,
        density: *state.bulk.mean_density.value(),
        hill,
        bound,
        age: *age.value(),
    };
    let fates = rocky.fates(&candidates);

    let host_mass = trace.record(
        Code::of(codes::HOST_MASS),
        SolarMass::from(Kilogram::from(mass)),
        &[state.bulk.mass.node()],
    )?;
    let bound = bound
        .map(|bound| {
            trace.record(
                Code::of(codes::MAX_MASS),
                bound,
                &[
                    planet.trial.host_mass.node(),
                    state.bulk.mass.node(),
                    state.bulk.radius.node(),
                    star_orbit.semi_major_axis.node(),
                    age.node(),
                    state.spin.state.node(),
                ],
            )
        })
        .transpose()?;
    // The Hill radius's causes: the planet's mass and orbit, the star.
    let hill_from = [
        state.bulk.mass.node(),
        planet.trial.host_mass.node(),
        star_orbit.semi_major_axis.node(),
        star_orbit.eccentricity.node(),
    ];
    let mut nodes = Vec::with_capacity(candidates.len());
    for moon in &candidates {
        nodes.push(Nodes::record(moon, impact, state, &hill_from, trace)?);
    }
    for (k, fate) in fates.iter().enumerate() {
        let moon = &nodes[k];
        let mut from = vec![moon.mass.node(), moon.a.node(), moon.e.node()];
        let code = match *fate {
            Fate::Kept => continue,
            Fate::Unstable => {
                from.push(moon.i.node());
                from.extend(hill_from);
                from.extend([state.bulk.radius.node(), state.bulk.mean_density.node()]);
                from.extend(bound.map(|bound| bound.node()));
                codes::UNSTABLE
            }
            Fate::TooClose(other) => {
                let other = &nodes[other];
                from.extend([other.mass.node(), other.a.node(), other.e.node()]);
                from.extend([host_mass.node(), age.node()]);
                codes::TOO_CLOSE
            }
        };
        trace.record(Code::of(code), candidates[k].mass, &from)?;
    }

    let order = closest_first(&candidates, &fates);
    let mut moons = Vec::with_capacity(order.len());
    let mut corotating = None;
    for (number, k) in (1_u32..).zip(order) {
        let (moon, traced) = (&candidates[k], &nodes[k]);
        if moon.origin == Origin::Impact {
            corotating = corotating_with(&state.spin.state, number, trace)?;
        }
        let orbit = Orbit {
            host: BodyPath::Planet { rank },
            semi_major_axis: traced.a,
            eccentricity: traced.e,
            period: trace.record(
                Code::of(codes::PERIOD),
                orbit::period(moon.a, *host_mass.value()),
                &[traced.a.node(), host_mass.node()],
            )?,
            perihelion_longitude: trace.leaf(
                Code::of(codes::PERIHELION_LONGITUDE),
                Degree(FULL_TURN.0 * moon.longitude),
                Provenance::Drawn,
            )?,
            inclination: traced.i,
        };
        let (placement, _) = placed_moon(
            (system, system_seed),
            rank,
            number,
            planet,
            (
                traced.mass,
                orbit,
                (host_mass, state.bulk.radius),
                planet.trial.ice_line,
            ),
            (None, None, None, None, false),
            trace,
        )?;
        moons.push(placement);
    }
    Ok((moons, corotating))
}

/// The impact moon `impact` as a candidate: round, in the equator of a
/// planet of `obliquity`; `longitude` its perihelion longitude's uniform.
fn impact_candidate(impact: ImpactMoon, obliquity: Degree, longitude: f64) -> Candidate {
    Candidate {
        origin: Origin::Impact,
        mass: impact.mass,
        a: impact.axis,
        e: 0.0,
        i: obliquity,
        tilt: Degree(0.0),
        draws: (0.0, 0.0),
        longitude,
    }
}

/// The traced values of a rocky planet's candidate moon.
struct Nodes {
    mass: Traced<EarthMass>,
    a: Traced<AstronomicalUnit>,
    e: Traced<Fraction>,
    i: Traced<Degree>,
}

impl Nodes {
    /// The nodes of `moon`: the impact moon's as `impact` left them
    /// (round: imposed; equatorial: inclined by the planet's obliquity); a
    /// debris moon's from its draws and the planet's mass, radius and
    /// obliquity; a captured moon's from its draws and the Hill radius's
    /// causes `hill_from`.
    fn record(
        moon: &Candidate,
        impact: Option<ImpactMoon>,
        state: &PlanetState,
        hill_from: &[timeline::NodeId],
        trace: &mut Trace,
    ) -> Result<Nodes, SystemError> {
        let e = fraction(moon.e, codes::ECCENTRICITY)?;
        if let (Origin::Impact, Some(impact)) = (moon.origin, impact) {
            return Ok(Nodes {
                mass: trace.record(
                    Code::of(codes::IMPACT_MASS),
                    impact.mass,
                    &[state.bulk.mass.node(), impact.mass_from],
                )?,
                a: trace.record(
                    Code::of(codes::IMPACT_AXIS),
                    impact.axis,
                    &[state.bulk.mass.node(), impact.axis_from],
                )?,
                e: trace.leaf(Code::of(codes::ECCENTRICITY), e, Provenance::Imposed)?,
                i: trace.record(
                    Code::of(codes::IMPACT_ROUND),
                    moon.i,
                    &[state.spin.obliquity.node()],
                )?,
            });
        }
        let (size, axis) = moon.draws;
        let size = fraction(size, codes::MASS_DRAW)?;
        let size = trace.leaf(Code::of(codes::MASS_DRAW), size, Provenance::Drawn)?;
        let axis = fraction(axis, codes::AXIS_DRAW)?;
        let axis = trace.leaf(Code::of(codes::AXIS_DRAW), axis, Provenance::Drawn)?;
        let drawn = trace.leaf(
            Code::of(codes::DRAWN_INCLINATION),
            moon.tilt,
            Provenance::Drawn,
        )?;
        let i = if moon.origin == Origin::Debris {
            trace.record(
                Code::of(codes::INCLINATION),
                moon.i,
                &[drawn.node(), state.spin.obliquity.node()],
            )?
        } else {
            drawn
        };
        let (mass_from, axis_from): (Vec<_>, Vec<_>) = if moon.origin == Origin::Debris {
            (
                vec![size.node(), state.bulk.mass.node()],
                vec![axis.node(), state.bulk.radius.node()],
            )
        } else {
            let mut from = vec![axis.node()];
            from.extend(hill_from);
            (vec![size.node()], from)
        };
        Ok(Nodes {
            mass: trace.record(Code::of(codes::MASS), moon.mass, &mass_from)?,
            a: trace.record(Code::of(codes::SEMI_MAJOR_AXIS), moon.a, &axis_from)?,
            e: trace.leaf(Code::of(codes::ECCENTRICITY), e, Provenance::Drawn)?,
            i,
        })
    }
}

/// A moon's archetype, `laplace`, `resonance`, `chondritic` and `locked` marks, as
/// [`Trial`] holds them.
type MoonMarks = (
    Option<ArchetypeId>,
    Option<Traced<bool>>,
    Option<Traced<Watt>>,
    Option<Traced<bool>>,
    bool,
);

/// What [`placed_moon`] places: the moon's mass and orbit, its planet's mass
/// and radius, and the ice line.
type MoonBody = (
    Traced<EarthMass>,
    Orbit,
    (Traced<SolarMass>, Traced<EarthRadius>),
    Traced<AstronomicalUnit>,
);

/// Moon `number` of the planet at `rank`, of `mass` on `orbit` round
/// `host_mass` and `host_radius`, its composition by `ice_line` and its asked
/// `archetype`'s (#1095), its Laplace-chain flag and its 2:1 pair's heat (#1371): its
/// trial (seeded with `system_seed.derive(moon.seed_key())`), its planet
/// chain and its spin.
///
/// # Errors
///
/// The contract's (a designation), and those of the chain and the spin.
fn placed_moon(
    (system, system_seed): (SystemNumber, Seed),
    rank: u32,
    number: u32,
    planet: &Placement,
    (mass, orbit, (host_mass, host_radius), ice_line): MoonBody,
    (archetype, laplace, resonance, chondritic, locked): MoonMarks,
    trace: &mut Trace,
) -> Result<(Placement, Traced<KilogramPerCubicMetre>), SystemError> {
    let designation = Designation::moon(system, rank, number)?;
    let seed = system_seed.derive(&designation.seed_key());
    let trial = Trial {
        seed,
        mass,
        orbit,
        sources: planet.trial.sources.clone(),
        received: planet.trial.received,
        age: planet.trial.age,
        metallicity: planet.trial.metallicity,
        ice_line,
        archetype,
        host_mass,
        host_radius: Some(host_radius),
        heliocentric: Some(planet.trial.orbit.clone()),
        laplace,
        chondritic,
        resonance,
        locked,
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
    let density = chain
        .as_ref()
        .map(KeptChain::mean_density)
        .ok_or(SystemError::ChainNeverAdopted)?;
    Ok((
        Placement {
            designation,
            seed,
            spin,
            trial,
            chain,
        },
        density,
    ))
}

/// A giant moon's mass, axis and eccentricity nodes.
type MoonNodes = (
    Traced<EarthMass>,
    Traced<AstronomicalUnit>,
    Traced<Fraction>,
);

/// A length in radii of the giant: a number with no unit.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Radii(f64);

impl NodeValueOf for Radii {
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            value: self.0,
            unit: Cow::Borrowed(Fraction::SYMBOL),
        }
    }
}

/// An asked moon's axis (#1095): its value in radii of the giant, an
/// input for a zero-width `range`, else drawn, and the axis in au that
/// comes of it and the giant's `radius` node.
fn asked_axis(
    moon: &AskedMoon,
    a: AstronomicalUnit,
    range: (f64, f64),
    radius: NodeId,
    trace: &mut Trace,
) -> Result<Traced<AstronomicalUnit>, SystemError> {
    let radii = trace.leaf(
        Code::of(codes::AXIS_RADII),
        Radii(moon.radii),
        range_provenance(range),
    )?;
    Ok(trace.record(Code::of(codes::SEMI_MAJOR_AXIS), a, &[radii.node(), radius])?)
}

/// `Input` for a zero-width range, its value; `Drawn` for a wider one.
fn range_provenance((lo, hi): (f64, f64)) -> Provenance {
    if lo == hi {
        Provenance::Input
    } else {
        Provenance::Drawn
    }
}

/// A drawn moon `k`'s axis node. Its `neighbour`, the inner moon's mass,
/// axis and eccentricity, when still just inside it, places it: a
/// resonant moon by the 2:1 period ratio (the spacing uniform plays no
/// part), another by its spacing uniform. Without one, a resonant moon's
/// value came from a drawing neighbour that is gone, so it is a drawn
/// leaf with no cause; any other has its own draw and the giant's radius.
/// `host_and_radius` are the nodes of the giant's mass and radius.
fn drawn_axis(
    moon: &Placed,
    k: usize,
    neighbour: Option<MoonNodes>,
    moon_mass: Traced<EarthMass>,
    draws: &OrbitDraws,
    (host_mass, radius): (NodeId, NodeId),
    trace: &mut Trace,
) -> Result<Traced<AstronomicalUnit>, SystemError> {
    let code = Code::of(codes::SEMI_MAJOR_AXIS);
    Ok(match neighbour {
        Some((_, inner, _)) if moon.resonant => {
            trace.record(code, moon.a, &[inner.node(), host_mass])?
        }
        Some((inner_mass, inner_a, inner_e)) => {
            let u = fraction(draws.spacing[k - 1], codes::SPACING_DRAW)?;
            let u = trace.leaf(Code::of(codes::SPACING_DRAW), u, Provenance::Drawn)?;
            trace.record(
                code,
                moon.a,
                &[
                    inner_a.node(),
                    inner_e.node(),
                    inner_mass.node(),
                    moon_mass.node(),
                    u.node(),
                    host_mass,
                ],
            )?
        }
        None if moon.resonant => trace.leaf(code, moon.a, Provenance::Drawn)?,
        None => {
            let (draw, u) = if k == 0 {
                (codes::FIRST_ORBIT_DRAW, draws.first)
            } else {
                (codes::SPACING_DRAW, draws.spacing[k - 1])
            };
            let u = fraction(u, draw)?;
            let u = trace.leaf(Code::of(draw), u, Provenance::Drawn)?;
            trace.record(code, moon.a, &[u.node(), radius])?
        }
    })
}

/// The outer 2:1 partner of an asked moon at `a` (#1371), of `ratio` (in
/// `range`) times its giant's mass `(value, node)`: its mass and axis,
/// the partner itself not placed.
fn asked_partner(
    ratio: f64,
    range: (f64, f64),
    (giant, host_mass): (EarthMass, &Traced<SolarMass>),
    a: &Traced<AstronomicalUnit>,
    trace: &mut Trace,
) -> Result<(Traced<EarthMass>, Traced<AstronomicalUnit>), SystemError> {
    let share = fraction(ratio, codes::PARTNER_RATIO)?;
    let share = trace.leaf(
        Code::of(codes::PARTNER_RATIO),
        share,
        range_provenance(range),
    )?;
    let mass = trace.record(
        Code::of(codes::PARTNER_MASS),
        EarthMass(ratio * giant.0),
        &[share.node(), host_mass.node()],
    )?;
    // Definition: Kepler's third law at the pair's period ratio, a ∝ P^(2/3).
    let axis = AstronomicalUnit(RESONANT_RATIO.powf(2.0 / 3.0) * a.value().0);
    let axis = trace.record(Code::of(codes::PARTNER_AXIS), axis, &[a.node()])?;
    Ok((mass, axis))
}

/// The leaves of an asked moon (#1095): its mass, axis and eccentricity,
/// each an input when its range is a value, else drawn.
fn asked_leaves(
    moon: &AskedMoon,
    ranges: &MoonPlacement,
    radius: (AstronomicalUnit, NodeId),
    trace: &mut Trace,
) -> Result<MoonNodes, SystemError> {
    let mass = trace.leaf(
        Code::of(codes::MASS),
        moon.mass,
        range_provenance((ranges.mass.0.0, ranges.mass.1.0)),
    )?;
    let a = asked_axis(
        moon,
        moon.axis(radius.0),
        ranges.axis_radii,
        radius.1,
        trace,
    )?;
    let e = fraction(moon.e, codes::ECCENTRICITY)?;
    let e = trace.leaf(
        Code::of(codes::ECCENTRICITY),
        e,
        range_provenance(ranges.eccentricity),
    )?;
    Ok((mass, a, e))
}

/// The moons of the giant at `rank`, a gas giant when `gas`, with the
/// moon archetypes `asked` of it (#1095): a disc moon takes the place of
/// the drawn moon closest to it ([`Layout::with_asked`]), a captured one
/// that of the Triton-like capture ([`asked_triton`]). An asked moon that
/// cannot last is an error, never dropped.
fn of_giant(
    drawn: &Drawn,
    rank: u32,
    planet: &Placement,
    state: &PlanetState,
    gas: bool,
    asked: &[ArchetypeId],
    trace: &mut Trace,
) -> Result<Vec<Placement>, SystemError> {
    let stream = |label: &str| ChaCha8Rng::seed_from_u64(planet.seed.derive(label).get());
    let disc = Disc::draw(gas, *state.bulk.mass.value(), &mut stream("moons/disc"));
    let draws = OrbitDraws::draw(disc.count(), &mut stream("moons/orbits"));
    of_giant_with(
        (drawn.designation.system, drawn.seed, drawn.age),
        rank,
        planet,
        state,
        (&disc, &draws),
        asked,
        trace,
    )
}

/// [`of_giant`] with its `disc` and orbit `draws` drawn, in the system
/// `system` of `system_seed` and `age`.
fn of_giant_with(
    (system, system_seed, age): (SystemNumber, Seed, Traced<Gyr>),
    rank: u32,
    planet: &Placement,
    state: &PlanetState,
    (disc, draws): (&Disc, &OrbitDraws),
    asked: &[ArchetypeId],
    trace: &mut Trace,
) -> Result<Vec<Placement>, SystemError> {
    let stream = |label: &str| ChaCha8Rng::seed_from_u64(planet.seed.derive(label).get());
    let mass = *state.bulk.mass.value();
    let radius = AstronomicalUnit::from(Metre::from(*state.bulk.radius.value()));
    let star_orbit = &planet.trial.orbit;
    let star = *planet.trial.host_mass.value();
    let axis = star_orbit.semi_major_axis;
    let hill = hill(&planet.trial, mass);
    let bound = max_moon_mass(star, mass, radius, *axis.value(), *age.value());
    let lost = |moon: &AskedMoon| SystemError::AskedMoonLost {
        archetype: moon.id.clone(),
    };
    // The asked moons, each with its ranges: the disc's, and the capture.
    let (mut disc_asked, mut disc_ranges, mut captured) = (Vec::new(), Vec::new(), None);
    for id in asked {
        let ranges = archetype::moon(id).expect("moons_for gives moon ids");
        let moon = asked_moon(id, ranges, planet.seed);
        match ranges.origin {
            MoonOrigin::Disc => {
                disc_asked.push(moon);
                disc_ranges.push(ranges);
            }
            MoonOrigin::Captured => captured = Some((moon, ranges)),
        }
    }
    // The capture, when it forms: its orbit-frame inclination and whether
    // it lasts. An unstable one is treated as no capture (decision B). An
    // asked one reads the same seven uniforms and always forms.
    let capture = captures_triton(*state.class.value())
        .then(|| {
            let mut rng = stream("moons/capture");
            match &captured {
                Some((moon, _)) => {
                    let draws = std::array::from_fn(|_| uniform(&mut rng));
                    let t = asked_triton(draws, moon.mass.0 / mass.0, moon.radii);
                    Some((t, moon.axis(radius), moon.mass))
                }
                None => triton(&mut rng).map(|t| {
                    (
                        t,
                        AstronomicalUnit(t.radii * radius.0),
                        EarthMass(t.ratio * mass.0),
                    )
                }),
            }
        })
        .flatten()
        .map(|(t, a, mass)| {
            let i =
                orbit::inclination_to_orbit(*state.spin.obliquity.value(), t.to_equator, t.node);
            let fate = if a.0 >= capture_reach(i) * hill.0 {
                Some(codes::UNSTABLE)
            } else if mass.0 > bound.0 {
                Some(codes::TIDAL_LOSS)
            } else {
                None
            };
            (t, i, a, mass, fate)
        });
    if let Some((moon, _)) = &captured
        && capture.is_some_and(|c| c.4.is_some())
    {
        return Err(lost(moon));
    }
    let kept = capture.filter(|c| c.4.is_none());
    let layout = Layout {
        radius,
        mass,
        reach: AstronomicalUnit(tides::PROGRADE_STABLE_HILL_FRACTION * hill.0),
        first: if kept.is_some() {
            REMNANT_FIRST_ORBIT_RADII
        } else {
            FIRST_ORBIT_RADII
        },
        kept: if kept.is_some() { REMNANT_SHARE } else { 1.0 },
    };
    let layout = match kept {
        Some((_, _, a, ..)) => Layout {
            reach: AstronomicalUnit(layout.reach.0.min(REMNANT_CUT * a.0)),
            ..layout
        },
        None => layout,
    };
    if let Some(moon) = disc_asked
        .iter()
        .find(|m| !lasts(m, radius, layout.reach, bound))
    {
        return Err(lost(moon));
    }
    let placed = layout.place(disc, draws);
    let WithAsked {
        moons: slots,
        replaced,
        removed,
    } = layout.with_asked(placed.clone(), &disc_asked);
    if slots.is_empty() && capture.is_none() {
        return Ok(Vec::new());
    }
    // Recorded even when it removes every moon: the trace tells why.
    let giant = Giant::record(disc, planet, state, radius, trace)?;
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
    let remnant = kept
        .map(|_| {
            let share = fraction(REMNANT_SHARE, codes::REMNANT_SHARE)?;
            Ok::<_, SystemError>(trace.leaf(
                Code::of(codes::REMNANT_SHARE),
                share,
                Provenance::Imposed,
            )?)
        })
        .transpose()?;
    let capture_nodes = capture
        .map(|c| capture_nodes(c, captured.as_ref(), planet, state, &giant, bound, trace))
        .transpose()?;
    let giant_body = (
        Metre::from(*state.bulk.radius.value()),
        *state.bulk.mean_density.value(),
    );
    // A drawn moon's mass, its share of the disc's.
    let drawn_mass = |moon: &Placed, trace: &mut Trace| {
        let share = fraction(moon.share, codes::SHARE)?;
        let share = trace.leaf(Code::of(codes::SHARE), share, Provenance::Drawn)?;
        let mut from = vec![share.node(), giant.disc_mass.node()];
        from.extend(remnant.map(|share| share.node()));
        Ok::<_, SystemError>(trace.record(Code::of(codes::MASS), moon.mass, &from)?)
    };
    // A drawn moon an asked one replaced, or too close to one: removed
    // with its mass, as the Roche limit removes one; it takes no number.
    for &k in &replaced {
        let moon_mass = drawn_mass(&placed[k], trace)?;
        trace.record(
            Code::of(codes::REPLACED),
            placed[k].mass,
            &[moon_mass.node()],
        )?;
    }
    for &k in &removed {
        let moon_mass = drawn_mass(&placed[k], trace)?;
        trace.record(
            Code::of(codes::UNSTABLE),
            placed[k].mass,
            &[moon_mass.node()],
        )?;
    }
    let mut moons = Vec::with_capacity(slots.len() + 1);
    // The inner neighbour's source, axis, eccentricity and mass, which
    // place the next drawn moon, kept or not.
    let mut inner: Option<(Source, MoonNodes)> = None;
    let links = slot_links(&slots);
    let members = laplace_members(&links);
    // #1371: the innermost moon's mass, axis and chain flag, which set
    // the giant's k2/Q, recorded when a pair first needs it; the outer
    // member of a drawn pair, recorded at its inner's slot and reused at
    // its own.
    let (mut innermost, mut k2_over_q, mut outer) = (None, None, None);
    for (slot, &(moon, source)) in slots.iter().enumerate() {
        let (moon_mass, a, e, longitude, archetype) = match source {
            Source::Drawn(k) => {
                let pending: Option<(Traced<EarthMass>, Traced<AstronomicalUnit>)> = outer.take();
                let moon_mass = match pending {
                    Some((moon_mass, _)) => moon_mass,
                    None => drawn_mass(&moon, trace)?,
                };
                let e = fraction(moon.e, codes::ECCENTRICITY)?;
                let e = trace.leaf(Code::of(codes::ECCENTRICITY), e, Provenance::Drawn)?;
                // Its layout neighbour, when still just inside it, places
                // it; otherwise its own draw and the giant's radius do.
                let neighbour = inner.filter(|(s, _)| k > 0 && *s == Source::Drawn(k - 1));
                let a = match pending {
                    Some((_, a)) => a,
                    None => drawn_axis(
                        &moon,
                        k,
                        neighbour.map(|(_, nodes)| nodes),
                        moon_mass,
                        draws,
                        (giant.host_mass.node(), state.bulk.radius.node()),
                        trace,
                    )?,
                };
                (moon_mass, a, e, draws.longitude[k], None)
            }
            Source::Asked(j) => {
                let asked = &disc_asked[j];
                let (moon_mass, a, e) = asked_leaves(
                    asked,
                    disc_ranges[j],
                    (radius, state.bulk.radius.node()),
                    trace,
                )?;
                (moon_mass, a, e, asked.longitude, Some(asked.id.clone()))
            }
        };
        inner = Some((source, (moon_mass, a, e)));
        // shortcut: read before the Roche and tidal losses, so a member
        // lost later still counts for its chain.
        let in_chain = match source {
            Source::Drawn(_) => members[slot],
            Source::Asked(_) => archetype
                .as_ref()
                .is_some_and(|id| archetype::moon(id).is_some_and(|m| m.laplace)),
        };
        if slot == 0 {
            innermost = Some((moon_mass, a, in_chain));
        }
        // The outer member of its 2:1 pair (#1371): the next drawn moon,
        // which this one places, or an asked moon's partner, not placed.
        // shortcut: recorded before the Roche and tidal losses, so a pair
        // member lost later still heats its partner (as `laplace`).
        let partner = match source {
            Source::Drawn(k) if links.get(slot + 1) == Some(&true) => {
                let next = &slots[slot + 1].0;
                let next_mass = drawn_mass(next, trace)?;
                let next_a = drawn_axis(
                    next,
                    k + 1,
                    Some((moon_mass, a, e)),
                    next_mass,
                    draws,
                    (giant.host_mass.node(), state.bulk.radius.node()),
                    trace,
                )?;
                outer = Some((next_mass, next_a));
                outer
            }
            Source::Drawn(_) => None,
            Source::Asked(j) => disc_asked[j]
                .partner
                .zip(disc_ranges[j].partner)
                .map(|(ratio, range)| {
                    asked_partner(ratio, range, (mass, &giant.host_mass), &a, trace)
                })
                .transpose()?,
        };
        // Never an asked moon: `lasts` checked it against the same bound.
        if moon.mass.0 > bound.value().0 {
            trace.record(
                Code::of(codes::TIDAL_LOSS),
                moon.mass,
                &[moon_mass.node(), bound.node()],
            )?;
            continue;
        }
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
                Degree(FULL_TURN.0 * longitude),
                Provenance::Drawn,
            )?,
            inclination: giant.inclination,
        };
        let provenance = match source {
            Source::Drawn(_) => Provenance::Drawn,
            Source::Asked(_) => Provenance::Input,
        };
        let laplace = in_chain
            .then(|| trace.leaf(Code::of(codes::LAPLACE), true, provenance))
            .transpose()?;
        let resonance = match (partner, innermost) {
            (Some((outer_mass, outer_a)), Some((first_mass, first_a, pushed))) => {
                let host = match k2_over_q {
                    Some(host) => host,
                    // #1395: an asked chain member in the innermost slot is
                    // pushed by an inner moon not in the system: no lock.
                    None => *k2_over_q.insert(resonance::host_k2_over_q(
                        &giant.host_mass,
                        &state.bulk.radius,
                        (&first_mass, &first_a),
                        pushed,
                        &age,
                        trace,
                    )?),
                };
                Some(resonance::pair_heat(
                    &giant.host_mass,
                    &state.bulk.radius,
                    &host,
                    (&moon_mass, &a),
                    (&outer_mass, &outer_a),
                    trace,
                )?)
            }
            _ => None,
        };
        let number = moons.len() as u32 + 1;
        let (placement, density) = placed_moon(
            (system, system_seed),
            rank,
            number,
            planet,
            (
                moon_mass,
                orbit,
                (giant.host_mass, state.bulk.radius),
                giant.ice_line,
            ),
            (
                archetype,
                laplace,
                resonance,
                Some(trace.leaf(Code::of(codes::CHONDRITIC), true, Provenance::Imposed)?),
                links[slot] || links.get(slot + 1) == Some(&true),
            ),
            trace,
        )?;
        // Numbers stay contiguous: a moon inside the Roche limit takes none.
        let asked_id = match source {
            Source::Asked(j) => Some(&disc_asked[j].id),
            Source::Drawn(_) => None,
        };
        if !roche_keeps(giant_body, *density.value(), moon.a, moon.e, asked_id)? {
            roche_loss(moon_mass, a, e, density, state, trace)?;
            continue;
        }
        moons.push(placement);
    }
    // The captured moon goes last: its axis is beyond every regular apoapsis.
    if let (Some((_, _, a_value, ..)), Some(nodes)) = (kept, capture_nodes) {
        let (e_value, e) = match &captured {
            Some((moon, ranges)) => {
                let e = fraction(moon.e, codes::ECCENTRICITY)?;
                let provenance = range_provenance(ranges.eccentricity);
                (
                    moon.e,
                    trace.leaf(Code::of(codes::ECCENTRICITY), e, provenance)?,
                )
            }
            None => {
                let e = fraction(0.0, codes::ECCENTRICITY)?;
                let e = trace.leaf(Code::of(codes::ECCENTRICITY), e, Provenance::Imposed)?;
                (0.0, e)
            }
        };
        let orbit = Orbit {
            host: BodyPath::Planet { rank },
            semi_major_axis: nodes.a,
            eccentricity: e,
            period: trace.record(
                Code::of(codes::PERIOD),
                orbit::period(a_value, *giant.host_mass.value()),
                &[nodes.a.node(), giant.host_mass.node()],
            )?,
            perihelion_longitude: nodes.longitude,
            inclination: nodes.i,
        };
        let ice_line = trace.leaf(
            Code::of(codes::TRITON_ICE_LINE),
            AstronomicalUnit(0.0),
            Provenance::Imposed,
        )?;
        let number = moons.len() as u32 + 1;
        let (placement, density) = placed_moon(
            (system, system_seed),
            rank,
            number,
            planet,
            (
                nodes.mass,
                orbit,
                (giant.host_mass, state.bulk.radius),
                ice_line,
            ),
            (
                captured.as_ref().map(|(moon, _)| moon.id.clone()),
                None,
                None,
                Some(trace.leaf(Code::of(codes::CHONDRITIC), true, Provenance::Imposed)?),
                false,
            ),
            trace,
        )?;
        let asked_id = captured.as_ref().map(|(moon, _)| &moon.id);
        if roche_keeps(giant_body, *density.value(), a_value, e_value, asked_id)? {
            moons.push(placement);
        } else {
            roche_loss(nodes.mass, nodes.a, e, density, state, trace)?;
        }
    }
    Ok(moons)
}

/// A giant moon's periapsis inside the rigid Roche limit: recorded, its
/// mass lost.
fn roche_loss(
    mass: Traced<EarthMass>,
    a: Traced<AstronomicalUnit>,
    e: Traced<Fraction>,
    density: Traced<KilogramPerCubicMetre>,
    state: &PlanetState,
    trace: &mut Trace,
) -> Result<(), SystemError> {
    trace.record(
        Code::of(codes::UNSTABLE),
        *mass.value(),
        &[
            mass.node(),
            a.node(),
            e.node(),
            density.node(),
            state.bulk.radius.node(),
            state.bulk.mean_density.node(),
        ],
    )?;
    Ok(())
}

/// The nodes of a captured moon.
struct CaptureNodes {
    mass: Traced<EarthMass>,
    a: Traced<AstronomicalUnit>,
    i: Traced<Degree>,
    longitude: Traced<Degree>,
}

/// The nodes of the capture `(drawn, inclination, axis, mass, fate)`,
/// recorded when it forms; its `fate` (past the reach, or above the
/// tidal `bound`) is recorded too when it does not last. An `asked` one
/// (#1095) has its mass and axis as leaves, in place of the odds', the
/// mass ratio's and the axis' uniforms, and no sense: it is retrograde
/// whatever its uniform.
fn capture_nodes(
    (t, i, a, mass, fate): Capture,
    asked: Option<&(AskedMoon, &MoonPlacement)>,
    planet: &Placement,
    state: &PlanetState,
    giant: &Giant,
    bound: Traced<EarthMass>,
    trace: &mut Trace,
) -> Result<CaptureNodes, SystemError> {
    let draw = |trace: &mut Trace, code: &'static str, u: f64| {
        let u = fraction(u, code)?;
        Ok::<_, SystemError>(trace.leaf(Code::of(code), u, Provenance::Drawn)?)
    };
    // The drawn uniforms first, in the order the unasked trace has always
    // recorded them; an asked capture's ranges instead.
    let uniforms = match asked {
        Some((moon, ranges)) => Err((moon, *ranges)),
        None => Ok((
            draw(trace, codes::TRITON_ODDS, t.draws[0])?,
            draw(trace, codes::TRITON_MASS_RATIO, t.draws[1])?,
            draw(trace, codes::TRITON_AXIS_DRAW, t.draws[2])?,
            draw(trace, codes::TRITON_SENSE, t.draws[3])?,
        )),
    };
    let equator = trace.leaf(
        Code::of(codes::TRITON_EQUATOR_INCLINATION),
        t.to_equator,
        Provenance::Drawn,
    )?;
    let node = trace.leaf(Code::of(codes::TRITON_NODE), t.node, Provenance::Drawn)?;
    let (mass_node, a_node) = match uniforms {
        Ok((odds, ratio, axis, _)) => (
            trace.record(
                Code::of(codes::MASS),
                mass,
                &[odds.node(), ratio.node(), state.bulk.mass.node()],
            )?,
            trace.record(
                Code::of(codes::SEMI_MAJOR_AXIS),
                a,
                &[axis.node(), state.bulk.radius.node()],
            )?,
        ),
        Err((moon, ranges)) => (
            trace.leaf(
                Code::of(codes::MASS),
                mass,
                range_provenance((ranges.mass.0.0, ranges.mass.1.0)),
            )?,
            asked_axis(moon, a, ranges.axis_radii, state.bulk.radius.node(), trace)?,
        ),
    };
    let mut i_from = vec![state.spin.obliquity.node(), equator.node(), node.node()];
    i_from.extend(uniforms.ok().map(|(.., sense)| sense.node()));
    let i_node = trace.record(Code::of(codes::INCLINATION), i, &i_from)?;
    let longitude = trace.leaf(
        Code::of(codes::PERIHELION_LONGITUDE),
        Degree(FULL_TURN.0 * t.longitude),
        Provenance::Drawn,
    )?;
    if let Some(code) = fate {
        let mut from = vec![
            mass_node.node(),
            a_node.node(),
            i_node.node(),
            giant.host_mass.node(),
            state.bulk.radius.node(),
        ];
        if code == codes::TIDAL_LOSS {
            from.push(bound.node());
        } else {
            // The Hill radius's causes, as for the rocky planets' moons.
            let star_orbit = &planet.trial.orbit;
            from.extend([
                state.bulk.mass.node(),
                star_orbit.semi_major_axis.node(),
                star_orbit.eccentricity.node(),
            ]);
        }
        trace.record(Code::of(code), mass, &from)?;
    }
    Ok(CaptureNodes {
        mass: mass_node,
        a: a_node,
        i: i_node,
        longitude,
    })
}

/// A Triton-like capture with its orbit-frame inclination, axis, mass
/// and, when it does not last, the code that says why.
type Capture = (
    Triton,
    Degree,
    AstronomicalUnit,
    EarthMass,
    Option<&'static str>,
);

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
