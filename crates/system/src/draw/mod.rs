//! The system draw. Owner: mapgen3.
//!
//! [`draw_with`] draws the star, the family and the planets (in a later
//! task, their designations and spins). `classify` is a parameter: the
//! planet model's `planet::Chain` is mapgen1's, and the tests pass a closure.

use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use timeline::{
    Code, Designation, PlanetClass, Seed, Spin, StarState, SystemNumber, Trace, Traced,
};

use crate::archetype::{self, ArchetypePlacement, asked_host};
use crate::error::SystemError;
use crate::families::{Family, FamilyContext, Placed, pick_family, possible};
use crate::inputs::{Inputs, Request};
use crate::placement::{Classify, Placement, Trial};
use crate::planet::KeptChain;
use crate::sources::light;
use crate::spin;
use crate::star;
use science::heat::TidalKind;
use science::units::{EarthRadius, Gyr};

mod place;

#[cfg(test)]
pub(crate) use place::same_group;
#[cfg(test)]
mod tests;

/// Definition: the first survey number of a system, 10 000 (the legacy
/// `MGS` range 10 000 to 99 999, `timeline::SystemNumber`).
const NUMBER_BASE: u64 = 10_000;

/// Definition: how many survey numbers follow [`NUMBER_BASE`], 90 000, so
/// that a system number runs from 10 000 to 99 999.
const NUMBER_SPAN: u64 = 90_000;

/// A drawn system: the star's designation, seed and state, the age, the
/// family and one placement per planet.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub designation: Designation,
    pub seed: Seed,
    pub star: StarState,
    pub age: Traced<Gyr>,
    pub family: Family,
    pub placements: Vec<Placement>,
    /// The tries of drawn slots that the planet model refused at its
    /// domain's edge (`system.draw.failed-try`, valued by the error's
    /// code, caused by the trial's mass, axis and eccentricity), in draw
    /// order (#1101).
    pub failed_tries: Vec<Traced<Code>>,
    /// The giants' moons, grouped by planet in rank order, each planet's
    /// closest first (`crate::moons`, #1296); empty until
    /// `engine::generate_with` has modelled the planets, which the moons
    /// read.
    pub moons: Vec<Placement>,
}

/// Draws the system of `inputs`, recording every node in `trace`.
///
/// The star comes first (its mass and date from the request, else from
/// the asked archetypes' host), then the family on
/// `seed.derive("family")`, then the planets, sorted by semi-major axis:
/// the closest is rank 0 (`Designation::planet(system, rank)`), its body
/// seed is `seed.derive(&designation.seed_key())` (frozen, never the
/// `Display`); its spin is drawn from the
/// trial's seed, the one the planet chain draws from, so that both see
/// the same obliquity.
///
/// # Errors
///
/// `BodyRequestNotDrawn` for a [`Request::Body`] (a single body is not
/// drawn by this entry point), the asked archetypes' errors
/// (`UnknownArchetype`, `IncompatibleHost`, `TooManyPlanets`, `NoRoom`),
/// the star's errors and a classifier error on an asked archetype.
pub fn draw_with(
    inputs: &Inputs,
    trace: &mut Trace,
    classify: impl Classify,
) -> Result<Drawn, SystemError> {
    let (mut drawn, placed) = draw_system(inputs, trace, classify)?;
    let system = drawn.designation.system;
    for (rank, planet) in (0_u32..).zip(placed) {
        let designation = Designation::planet(system, rank)?;
        let seed = inputs.seed.derive(&designation.seed_key());
        let archetype = planet.asked.as_ref().and_then(archetype::placement);
        let spin = placed_spin(
            planet.outcome.class,
            &planet.trial,
            planet.outcome.radius,
            archetype,
            planet.chain.as_ref(),
            trace,
        )?;
        drawn.placements.push(Placement {
            designation,
            seed,
            spin,
            trial: planet.trial,
            chain: planet.chain,
        });
    }
    Ok(drawn)
}

/// The spin of a placement of class `class` and radius `radius` on
/// `trial`: a planet with a surface whose chain was carried reuses the
/// spin its climate read (the formed radius's, braked by the tides,
/// [`KeptChain::spin`]); the rest is drawn here from the final radius
/// ([`spin::spin`]), an enveloped planet's then braked by the tides
/// ([`spin::tidal`]), unless its archetype's own day holds
/// ([`spin::asked_day`]), at the mass and radius its chain kept, cited with
/// what made it enveloped. Only the chain has a rocky planet's structure:
/// one placed without a chain is refused, `SpinWithoutChain` (the tests'
/// chain-less classifiers leave it untided, [`spin::untided`]).
///
/// # Errors
///
/// The trace's, and `SpinWithoutChain`.
pub(crate) fn placed_spin(
    class: PlanetClass,
    trial: &Trial,
    radius: EarthRadius,
    archetype: Option<&ArchetypePlacement>,
    chain: Option<&KeptChain>,
    trace: &mut Trace,
) -> Result<Spin, SystemError> {
    if let Some(spin) = chain.and_then(KeptChain::spin) {
        return Ok(spin);
    }
    if !spin::is_enveloped(class) {
        #[cfg(not(test))]
        return Err(SystemError::SpinWithoutChain);
        #[cfg(test)]
        {
            let primordial = spin::spin(class, &trial.mass, radius, archetype, trial.seed, trace)?;
            return spin::untided(primordial, trace);
        }
    }
    let primordial = spin::spin(class, &trial.mass, radius, archetype, trial.seed, trace)?;
    let (mass, radius, from) = match chain.and_then(KeptChain::enveloped) {
        Some((bulk, mut from)) => {
            from.insert(0, bulk.radius.node());
            (bulk.mass, *bulk.radius.value(), from)
        }
        // A chain-less classifier (the tests'): the trial's mass.
        None => (trial.mass, radius, Vec::new()),
    };
    let body = spin::Braked {
        mass: &mass,
        radius,
        moment_of_inertia: None,
        kind: TidalKind::Enveloped,
        from,
    };
    let (primordial, asked) = spin::asked_day(primordial, &body, trial, trace)?;
    match asked {
        Some(spin) => Ok(spin),
        None => spin::tidal(primordial, &body, trial, trace),
    }
}

/// The star, the family and the placed planets sorted by semi-major axis,
/// before designations. `Drawn.placements` stays empty.
pub(crate) fn draw_system(
    inputs: &Inputs,
    trace: &mut Trace,
    classify: impl Classify,
) -> Result<(Drawn, Vec<Placed>), SystemError> {
    let request = match &inputs.request {
        Request::System(request) => request,
        Request::Body(_) => return Err(SystemError::BodyRequestNotDrawn),
    };
    // A moon archetype asks its host giant (#1095); `moons::draw` places it.
    let planets = archetype::with_moon_hosts(&request.archetypes);
    let (host_mass, present) = asked_host(&planets, request.host_mass, inputs.present)?;
    let classes = archetype::host_classes(&planets);
    let star = star::star(
        host_mass,
        classes,
        request.metallicity,
        present,
        inputs.seed,
        trace,
    )?;
    let mut rng = ChaCha8Rng::seed_from_u64(inputs.seed.derive("family").get());
    let family = pick_family(&mut rng, |family| possible(family, &star.state));
    let ctx = FamilyContext::draw(family, &star.state, &mut rng);
    let light = light(&star)?;
    let system = place::System {
        star: &star,
        light: &light,
        ctx: &ctx,
        seed: inputs.seed,
    };
    let (placed, failed_tries) = place::place(&system, &planets, trace, &classify)?;
    let drawn = Drawn {
        designation: Designation::star(system_number(inputs.seed)?),
        seed: inputs.seed,
        star: star.state,
        age: star.age,
        family,
        placements: Vec::new(),
        failed_tries,
        moons: Vec::new(),
    };
    Ok((drawn, placed))
}

/// The survey number, drawn from the seed: it may collide with another
/// system's and is never a key.
///
/// Definition: `10 000 + hash("designation") % 90 000`, agreed with
/// mapgen2.
fn system_number(seed: Seed) -> Result<SystemNumber, SystemError> {
    let number = NUMBER_BASE + seed.derive("designation").get() % NUMBER_SPAN;
    // In range by construction: 10 000 to 99 999.
    Ok(SystemNumber::new(number as u32)?)
}
