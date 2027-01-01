//! The seam between the draw (mapgen3) and the planet model (mapgen1).
//!
//! A [`Trial`] runs before letters exist (they follow distance once
//! every orbit is placed), so it has no designation and its own seed:
//! `system_seed.derive("trial/<archetype id>/<k>")` or
//! `"trial/slot-<n>"` (`draw/place.rs`), unique per planet, as legacy
//! `system.rs:896-920` (`git show legacy-final:<path>`).
//!
//! `planet::Chain` runs the planet model's chain on a trial (its own
//! seed, on a scratch copy of the trace) to read the class.
//!
//! The [`Placement`] adds the designation, the body seed and the spin.
//! `planet::model` runs the same chain on it from the trial's seed, as
//! `Chain` does, and the spin is drawn from that seed too, so that
//! the obliquity the climate reads is the placement's. The draw
//! classifies the circular trial and `model` runs on the eccentric one.
//! The body seed stays for what is drawn after the designation (nothing
//! in the planet model). The orbit's period is the draw's (Kepler),
//! never recomputed.
//!
//! The orbit's perihelion longitude draws from
//! `system_seed.derive("orbit/<label>")`, where the label is the trial's
//! (`earth-like`, `earth-like/2`, `slot-3`), not from the trial seed.
//!
//! Neither type is serialised.

use science::units::{
    AstronomicalUnit, Dex, EarthMass, EarthRadius, Gyr, KilogramPerCubicMetre, SolarMass, Watt,
};
use timeline::{Designation, Orbit, PlanetClass, Seed, Spin, StellarSources, Trace, Traced};

use crate::ArchetypeId;
use crate::SystemError;
use crate::planet::{KeptChain, Received};
use crate::sources::{Light, sources};
use crate::star::Star;

/// A candidate body, before designations.
#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    pub seed: Seed,
    pub mass: Traced<EarthMass>,
    pub orbit: Orbit,
    pub sources: StellarSources,
    /// The values combined over `sources`, recorded once with them: set
    /// it again with every new `sources` ([`Received::of`]).
    pub received: Received,
    pub age: Traced<Gyr>,
    pub metallicity: Traced<Dex>,
    pub ice_line: Traced<AstronomicalUnit>,
    pub archetype: Option<ArchetypeId>,
    /// The mass of the body `orbit` goes round, whose tides heat and brake
    /// this one and whose Roche lobe bounds its escape: the star's (the
    /// primary source's node) for a planet, its planet's for a moon.
    pub host_mass: Traced<SolarMass>,
    /// The radius of the planet a moon goes round, whose plasma it crosses
    /// at that many radii (#559); `None` for a planet.
    pub host_radius: Option<Traced<EarthRadius>>,
    /// The orbit round the star of the planet a moon goes round; `None`
    /// for a planet, whose own orbit is round the star.
    pub heliocentric: Option<Orbit>,
    /// Whether this moon went through Laplace-like resonances: a moon of
    /// a 2:1 chain of three or more, not its innermost (Showman &
    /// Malhotra 1997's scope). `None` for a planet and a moon in no such
    /// chain; only ever `Some(true)`.
    pub laplace: Option<Traced<bool>>,
    /// Whether this moon is made of chondritic rock (L/LL, #1354, Wiki
    /// study 94): every moon of a giant. `None` for a planet and a rocky
    /// planet's moon; only ever `Some(true)`.
    pub chondritic: Option<Traced<bool>>,
    /// The equilibrium heat of the 2:1 pair this moon is the inner member
    /// of (the resonance module); `None` for a planet and a moon in no
    /// pair.
    pub resonance: Option<Traced<Watt>>,
    /// Whether this drawn moon is locked 2:1 with a neighbour, inner or
    /// outer member of its pair: the resonance that dries its rock (#1407).
    /// `false` for a planet, a captured moon and an asked moon.
    pub locked: bool,
}

impl Trial {
    /// The orbit round the star: a planet's own, a moon's planet's. The
    /// year, the seasons, the disc's temperature, the impactors and the
    /// hot-giant test read it.
    pub fn star_orbit(&self) -> &Orbit {
        self.heliocentric.as_ref().unwrap_or(&self.orbit)
    }

    /// This planet's trial at the date of `star` (`star::at`, #1526): the
    /// light of that date on the same orbit and the star's age; the seed,
    /// the mass, the orbit, the ice line and the archetype are the
    /// draw's. Not for a moon, whose trial reads its planet (#1527).
    ///
    /// # Errors
    ///
    /// Those of the sources and of the trace.
    pub(crate) fn at(
        &self,
        star: &Star,
        light: &Light,
        trace: &mut Trace,
    ) -> Result<Trial, SystemError> {
        let sources = sources(
            star,
            light,
            &self.orbit.semi_major_axis,
            &self.orbit.eccentricity,
            trace,
        )?;
        let received = Received::of(&sources, trace)?;
        Ok(Trial {
            sources,
            received,
            age: star.age,
            ..self.clone()
        })
    }
}

/// A trial once the orbits are placed and the letters assigned.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub designation: Designation,
    pub seed: Seed,
    pub spin: Spin,
    pub trial: Trial,
    /// The planet chain the draw ran on this trial, its nodes adopted into
    /// the draw's trace, for `planet::model` to reuse; `None` when the
    /// classifier carried none (a plain closure, a placement built by
    /// hand), and `model` then runs the chain itself.
    pub chain: Option<KeptChain>,
}

/// What the draw's classifying step gives: the outcome it places, and the
/// planet chain it ran, carried to `planet::model` (`None` for a
/// classifier that keeps no chain).
#[derive(Clone, Debug, PartialEq)]
pub struct Classified {
    pub outcome: TrialOutcome,
    pub chain: Option<KeptChain>,
}

/// What `Chain` reads from a trial: the class and the bulk values the
/// draw needs to place it.
///
/// It carries plain values, not traced ones, because `Chain` runs on a
/// scratch trace whose node ids mean nothing in the draw's trace. The
/// draw records the kept class as `system.draw.class`, from the trial's
/// mass, orbit and flux nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrialOutcome {
    pub class: PlanetClass,
    pub radius: EarthRadius,
    pub mean_density: KilogramPerCubicMetre,
    /// The body as it formed, before the boil-off and the escape: the
    /// body that migrated to the orbit, whose Roche floor the draw
    /// checks (#1151).
    pub formation: Formation,
}

/// The planet as it formed, before its envelope's losses: what the
/// draw's Roche floor reads for a gas giant (#1151, Wiki study 75). A
/// giant stripped to its core arrived as a giant: its floor is the
/// giant's. An ice giant is not one here: its envelope overflowing its
/// lobe is lost and its core stays (the user's decision of 2026-12-10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Formation {
    /// The mean density of the formed body.
    pub mean_density: KilogramPerCubicMetre,
    /// Whether it formed a gas giant (the planet model's `Body::Giant`).
    pub giant: bool,
}

/// The draw's classifier, in two steps (#771): `group`, the read of a
/// circular trial before its climate, whose class group draws the
/// eccentricity and runs the placement checks; then `classify`, the full
/// read of the eccentric trial the draw keeps, which may carry the chain
/// it ran to `planet::model`. `planet::Chain` is the planet model's.
pub trait Classify {
    /// The class (at least its group), radius and density of a circular
    /// trial.
    ///
    /// # Errors
    ///
    /// The classifier's: the draw spends the try of a drawn slot on a
    /// domain-edge code (`draw::place`'s `DOMAIN_EDGE`, recorded as a
    /// failed try) and returns every other, and every error of an asked
    /// slot (#1101).
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>;

    /// The outcome of the eccentric trial the draw places, and the chain
    /// it ran, if any.
    ///
    /// # Errors
    ///
    /// As [`Classify::group`].
    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError>;
}

/// A plain classifier (the stand-in, the draw's test closures) answers
/// both steps with the same function and carries no chain.
impl<F> Classify for F
where
    F: Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>,
{
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        self(trial, trace)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        Ok(Classified {
            outcome: self(trial, trace)?,
            chain: None,
        })
    }
}
