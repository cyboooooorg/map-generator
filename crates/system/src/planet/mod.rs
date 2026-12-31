//! The planet model. Owner: mapgen1.
//!
//! ```text
//! pub fn class_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> // tests only
//! pub fn class_read(trial: &Trial, trace: &Trace) -> Result<ClassRead, SystemError> // tests only
//! pub fn group_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>
//! pub struct Chain; // impl Classify: group_of, then the chain kept
//! pub fn model(placement: &Placement, trace: &mut Trace) -> Result<PlanetState, SystemError>
//! ```
//!
//! All of them run one private chain (`chain`), from the trial seed: the
//! composition, the snowball draw and the life draw derive from
//! `trial.seed` (`placement.trial.seed` in `model`), never from the trace,
//! so the same trial gives the same answer. The chain runs on a scratch
//! copy of `trace` (so the `Traced` ids the trial holds stay valid), with
//! the obliquity drawn from the trial seed (`spin::obliquity`, the rocky
//! law, the node the draw then gives the placement's spin). `class_read`
//! (compiled for tests only, with `class_of`) returns the class, the
//! radius, the density and the obliquity the climate read, and `class_of`
//! the outcome, both dropping the chain; [`ClassRead`] stays public, the
//! regression crate builds it.
//! Legacy's `trial_class` (`legacy-final:crates/mapgen/src/system.rs:896`)
//! ran without a spin.
//!
//! The draw classifies with [`Chain`] (#771): [`group_of`] reads the
//! circular trial's ground before any climate (the class group draws the
//! eccentricity), then the chain runs once on the eccentric trial the draw
//! keeps; the draw adopts its scratch nodes and [`Placement::chain`]
//! carries it to [`model`], which builds the [`PlanetState`] from it
//! without running the chain again. A placement with no carried chain (a
//! plain classifier, a test) is modelled by running the chain on its
//! trial with the placement's obliquity, the period drawn from the formed
//! radius as the carried chain draws it.
//!
//! The errors of the chain are [`InteriorError`]s, reaching the caller as
//! `SystemError::Planet`; the spin's are the system's own.
//!
//! # The chain
//!
//! [`draws`] draws a planet's composition, [`interior`] builds its
//! structure with the `science` integrator (a planet without an envelope,
//! or a mini-Neptune's core), [`enveloped`] the mini-Neptunes and giants
//! around it, [`boil_off`] what a mini-Neptune's envelope loses to the
//! boil-off when its disc goes, [`escape`] what their envelope loses to
//! the stars' XUV light, [`heat`] computes its internal heat, [`water`]
//! the water it keeps under its stars' light and the planet left after a
//! runaway's steam, [`regime`] its tectonic regime, [`core`] its iron core
//! and its dynamo, [`air`] the air it outgasses and the cosmic shoreline
//! keeps, whether its ice stores its CO2, what the stars' ultraviolet
//! leaves of its methane, what the cold of its equilibrium
//! temperature traps and what the photochemistry makes of it. [`bare`]
//! chains them in legacy's order, from the draw to the bare air, before
//! any climate. The climate solver is a sibling module, `crate::climate`
//! (the body it settles, its albedo, its wet balance, the collapse of its
//! CO₂, the carbonate thermostat, the maximum greenhouse, the fixed points
//! of its condensation and of its albedo and emissivity, the temperate and
//! frozen branches, the snowball chance and the state its draw finds, and
//! `climate::record`, which records the settled climate in the cause
//! trace, with the codes of `climate::codes`); it reads of the planet only
//! the items re-exported here for it (`Bare`, `Leaf`,
//! [`InteriorError`]). So do the terrain unit (`crate::terrain`) and the
//! impacts (`crate::impacts`), which `chain`'s `state_of` publishes on the
//! surface, each with its own codes.
//!
//! In order, `chain` runs: the draw; the ground ([`bare`]'s `formed`: a
//! planet that kept an envelope stops there, with no spin and no
//! surface); the rotation (the obliquity, and `locked` from the spin
//! state the star's tides left, #604); [`settled`]: the ground and the
//! air, the climate, the boil loop (a wet planet with no wet balance boils:
//! run again from the steam forced on its ocean, its leftover condensed
//! again when that run does not boil) and the steam world (its
//! envelope and its inflated radius); [`life`]: the life stage, the air
//! it oxygenated and the climate solved again on that air; [`classify`]:
//! the class. Every value is recorded in the system's cause `Trace`, with
//! the codes of [`codes`].

mod air;
mod bare;
mod boil_off;
mod chain;
mod classify;
mod codes;
mod core;
mod draws;
mod envelope;
pub(crate) use envelope::{MINI_NEPTUNE_MAX_MASS, NO_ENVELOPE_BELOW};
mod enveloped;
mod escape;
mod heat;
mod ice_shell;
mod interior;
mod life;
mod regime;
mod settled;
mod sources;
mod volcanism;
mod water;

#[cfg(test)]
mod air_tests;
#[cfg(test)]
mod bare_tests;
#[cfg(test)]
mod boil_off_tests;
#[cfg(test)]
mod ceres_tests;
#[cfg(test)]
mod chain_tests;
#[cfg(test)]
mod classify_tests;
#[cfg(test)]
mod climate_chain_tests;
#[cfg(test)]
mod core_tests;
#[cfg(test)]
mod envelope_tests;
#[cfg(test)]
mod escape_tests;
#[cfg(test)]
mod ice_shell_tests;
#[cfg(test)]
mod interior_tests;
#[cfg(test)]
mod life_tests;
#[cfg(test)]
mod settled_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod volcanism_tests;
#[cfg(test)]
mod water_tests;

pub use crate::climate::ALBEDO_TOLERANCE_K;
pub use crate::spin::is_giant;
pub use crate::terrain::STAGNANT_AGE_SHARE;
pub use interior::InteriorError;
pub use sources::Received;

// What the climate (`crate::climate`), the terrain (`crate::terrain`)
// and the impacts (`crate::impacts`) read of the planet, with
// `InteriorError`.
pub(crate) use bare::Bare;
pub(crate) use classify::{ICY_MIN_WATER, ice_crust, ice_crust_bulk, liquid_node};
pub(crate) use draws::{LABELS, Leaf, uniform_draw};
pub(crate) use regime::internal_flux;

/// What the climate's own tests (`crate::climate`) read of the planet:
/// the reference bodies and their bare planet, from which they build the
/// climate's inputs. Its tests that run the planet's chain sit here
/// (`ceres_tests`, `climate_chain_tests`).
#[cfg(test)]
pub(crate) mod testing {
    pub(crate) use super::bare::bare_with;
    pub(crate) use super::tests::{
        EARTH, EARTH_WATER_FRACTION, MARS, ReferenceBody, TITAN, reference_trial, with_fluence,
        with_star,
    };
}

use crate::archetype;
use crate::draw::placed_spin;
use crate::impact::ImpactMoon;
use crate::{Classified, Classify, Placement, SystemError, Trial, TrialOutcome};
#[cfg(test)]
use chain::obliquity_of;
use chain::{Chained, Grounded, Spun, chain, grounded, state_of};
use draws::draw;
use science::units::{Degree, KilogramPerCubicMetre};
use std::sync::Arc;
use timeline::{PlanetClass, PlanetState, Spin, Storms, Trace, Traced};

/// What `class_read` read of a trial (D2): the outcome, and the obliquity
/// the climate read, `None` for a planet without a surface (one that kept
/// an envelope). Plain values: the chain ran on a scratch trace whose node
/// ids mean nothing in the caller's.
///
/// For a planet with a surface the obliquity is the one the draw gives
/// the placement of the same trial, bit for bit: both are drawn from the
/// trial seed with the rocky law, which reads neither the mass nor the
/// radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassRead {
    pub outcome: TrialOutcome,
    pub obliquity: Option<Degree>,
}

/// The chain the draw ran on a trial, carried to [`model`] so it is not
/// run again (#771): the chain's values, whose node ids were issued by a
/// scratch copy of the draw's trace, and that scratch until the draw
/// adopts it ([`KeptChain::adopt_into`]), after which the ids mean the
/// same in the draw's trace.
#[derive(Clone, Debug)]
pub struct KeptChain {
    chained: Arc<Chained>,
    adoption: Adoption,
}

/// Where a kept chain stands with the draw's trace.
#[derive(Clone, Debug)]
enum Adoption {
    /// Not adopted yet: the scratch trace its node ids belong to.
    Pending(Arc<Trace>),
    /// Adopted: its node ids are the draw's trace's.
    Adopted,
    /// An adoption was refused and the scratch is spent: its node ids
    /// belong to no trace, and it can be neither adopted nor modelled.
    Refused,
}

impl PartialEq for KeptChain {
    /// The same chain, both adopted or both not: a scratch trace is the
    /// draw's trace plus the chain's nodes, which `chained` holds.
    fn eq(&self, other: &KeptChain) -> bool {
        let adopted = |chain: &KeptChain| matches!(chain.adoption, Adoption::Adopted);
        self.chained == other.chained && adopted(self) == adopted(other)
    }
}

impl KeptChain {
    /// The mean density node the chain formed.
    pub(crate) fn mean_density(&self) -> Traced<KilogramPerCubicMetre> {
        self.chained.living.settled.bare.body.bulk().mean_density
    }

    /// Adopts the chain's scratch trace into `trace` ([`Trace::adopt`]):
    /// afterwards the chain's node ids are `trace`'s.
    ///
    /// # Errors
    ///
    /// `SystemError::Contract(NotAPrefix)` when `trace` grew since the
    /// scratch copy or is not the trace it was copied from: the scratch
    /// is spent, and the chain is never adopted afterwards
    /// (`SystemError::ChainNeverAdopted` from then on);
    /// `SystemError::ChainAdoptedTwice` when the chain was already
    /// adopted. Whatever the error, `trace` is left as it was.
    pub(crate) fn adopt_into(&mut self, trace: &mut Trace) -> Result<(), SystemError> {
        match std::mem::replace(&mut self.adoption, Adoption::Refused) {
            Adoption::Pending(scratch) => {
                trace.adopt(Arc::unwrap_or_clone(scratch))?;
                self.adoption = Adoption::Adopted;
                Ok(())
            }
            Adoption::Adopted => {
                self.adoption = Adoption::Adopted;
                Err(SystemError::ChainAdoptedTwice)
            }
            Adoption::Refused => Err(SystemError::ChainNeverAdopted),
        }
    }

    /// The spin the chain's climate read, braked by the tides, `None`
    /// for a planet that kept an envelope. Once the chain is adopted it
    /// is the placement's spin.
    pub(crate) fn spin(&self) -> Option<Spin> {
        self.chained.spin.clone()
    }

    /// What the draw brakes of a planet that kept an envelope, `None` for
    /// one with a surface: its bulk now (its final mass and radius), and
    /// the nodes that made it enveloped, its envelope fraction and its
    /// class.
    pub(crate) fn enveloped(&self) -> Option<(timeline::Bulk, Vec<timeline::NodeId>)> {
        if self.chained.rotation.is_some() {
            return None;
        }
        let bare = &self.chained.living.settled.bare;
        let from = vec![
            bare.drawn.envelope_fraction.node(),
            self.chained.class.node(),
        ];
        Some((bare.body.bulk().clone(), from))
    }

    /// The obliquity node the chain's climate read, `None` for a planet
    /// that kept an envelope: [`KeptChain::spin`]'s, for the callers
    /// outside the crate (the regression crate logs it).
    #[must_use]
    pub fn obliquity(&self) -> Option<Traced<Degree>> {
        self.spin().map(|spin| spin.obliquity)
    }

    /// The chain's class node.
    pub(crate) fn class(&self) -> Traced<PlanetClass> {
        self.chained.class
    }

    /// The chain's values once adopted.
    fn adopted(&self) -> Result<&Chained, SystemError> {
        match self.adoption {
            Adoption::Adopted => Ok(&self.chained),
            Adoption::Pending(_) | Adoption::Refused => Err(SystemError::ChainNeverAdopted),
        }
    }
}

/// The chain of `trial` run on a scratch copy of `trace`, with the
/// obliquity drawn from the trial seed, kept: the class, radius and
/// density it gives, and the chain itself, to adopt and carry to
/// [`model`]. `trace` is left as it was. `class_read` and `class_of`
/// are this, the chain dropped.
///
/// # Errors
///
/// `SystemError::Planet` when the chain fails (an interior, an envelope,
/// a trace error), and the spin's errors.
pub(crate) fn classified(trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
    let mut scratch = trace.clone();
    let chained = chain(trial, Spun::Trial, &mut scratch)?;
    let outcome = outcome_of(&chained);
    Ok(Classified {
        outcome,
        chain: Some(KeptChain {
            chained: Arc::new(chained),
            adoption: Adoption::Pending(Arc::new(scratch)),
        }),
    })
}

/// The chain of `trial` run on `trace` itself, already adopted: a moon's
/// (`crate::moons`), which no draw classifies on a scratch trace first.
///
/// # Errors
///
/// As [`classified`].
pub(crate) fn chained_in(trial: &Trial, trace: &mut Trace) -> Result<Classified, SystemError> {
    let chained = chain(trial, Spun::Trial, trace)?;
    Ok(Classified {
        outcome: outcome_of(&chained),
        chain: Some(KeptChain {
            chained: Arc::new(chained),
            adoption: Adoption::Adopted,
        }),
    })
}

/// The class, radius and density of `trial`, and the obliquity its
/// climate read: [`classified`], the chain dropped. `trace` is left as it
/// was.
///
/// # Errors
///
/// As [`classified`].
#[cfg(test)]
pub fn class_read(trial: &Trial, trace: &Trace) -> Result<ClassRead, SystemError> {
    let Classified { outcome, chain } = classified(trial, trace)?;
    Ok(ClassRead {
        outcome,
        obliquity: chain.and_then(|chain| obliquity_of(&chain.chained)),
    })
}

/// The group read of `trial` (the draw's first step, [`Chain`]): the
/// chain's ground on a scratch copy of `trace`, before any climate. A
/// planet that kept an envelope gets its class, radius and density, the
/// whole chain's; a planet with a surface gets `Rocky`, whose group (that
/// of every class with a surface) is all the draw reads, and its formed
/// body's radius and density. `trace` is left as it was.
///
/// # Errors
///
/// As [`classified`].
pub fn group_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
    let mut scratch = trace.clone();
    let drawn = draw(trial.seed, trial, &mut scratch)?;
    Ok(match grounded(trial, &drawn, &mut scratch)? {
        Grounded::Enveloped(chained) => outcome_of(&chained),
        Grounded::Formed(formed) => {
            let bulk = formed.body.bulk();
            TrialOutcome {
                class: PlanetClass::Rocky,
                radius: *bulk.radius.value(),
                mean_density: *bulk.mean_density.value(),
                formation: formed.formation,
            }
        }
    })
}

/// The planet model's classifier of the draw, in two steps
/// ([`Classify`]): [`group_of`] on the circular trial, then
/// [`classified`] on the eccentric one, its chain carried to [`model`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Chain;

impl Classify for Chain {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        group_of(trial, trace)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        classified(trial, trace)
    }
}

/// The class, radius and density the chain `chained` gives.
fn outcome_of(chained: &Chained) -> TrialOutcome {
    let bare = &chained.living.settled.bare;
    let bulk = bare.body.bulk();
    TrialOutcome {
        class: *chained.class.value(),
        radius: *bulk.radius.value(),
        mean_density: *bulk.mean_density.value(),
        formation: bare.formation,
    }
}

/// `class_read`'s outcome, for the tests.
///
/// # Errors
///
/// As `class_read`.
#[cfg(test)]
pub fn class_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
    class_read(trial, trace).map(|read| read.outcome)
}

/// The state of the planet `placement`: the chain on its trial (the
/// drawn, possibly eccentric, orbit and its sources) from the trial seed,
/// with the placement's obliquity and, for a planet with a surface, the
/// period drawn from the formed radius (the one the climate reads, which
/// the state publishes; a carried chain's is the placement's). The chain the draw carried and adopted
/// ([`Placement::chain`]) is reused; without one, the chain runs here,
/// recorded in `trace`. The state validates.
///
/// # Errors
///
/// As [`classified`]; `SystemError::Contract` when the state does not
/// validate; `SystemError::ChainNeverAdopted` when the carried chain was
/// never adopted.
pub fn model(placement: &Placement, trace: &mut Trace) -> Result<PlanetState, SystemError> {
    model_with_moon(placement, trace).map(|(state, _)| state)
}

/// The state of `placement` with its trial set at another date (`dated`,
/// `Trial::at`, #1526): the chain the draw kept gives the birth
/// inventories, and the chain runs once at that date
/// (`chain::chain_at`), on the placement's obliquity as [`model`] without
/// a carried chain.
///
/// # Errors
///
/// As [`model`]; `SystemError::ChainNeverAdopted` when the placement
/// carries no adopted chain (a classifier that keeps none): the birth
/// inventories are the kept chain's.
pub(crate) fn model_at(
    placement: &Placement,
    dated: Trial,
    trace: &mut Trace,
) -> Result<PlanetState, SystemError> {
    let present = placement
        .chain
        .as_ref()
        .ok_or(SystemError::ChainNeverAdopted)?
        .adopted()?;
    let chained = chain::chain_at(
        &dated,
        present,
        Spun::Obliquity(&placement.spin.obliquity),
        trace,
    )?;
    // The spin as the draw places it (`draw_with`): the chain's for a
    // planet with a surface, drawn again and braked by the tides up to
    // that date for one that keeps its envelope then.
    let kept = KeptChain {
        chained: Arc::new(chained),
        adoption: Adoption::Adopted,
    };
    let outcome = outcome_of(&kept.chained);
    let spin = placed_spin(
        outcome.class,
        &dated,
        outcome.radius,
        dated.archetype.as_ref().and_then(archetype::placement),
        Some(&kept),
        trace,
    )?;
    let dated = Placement {
        trial: dated,
        spin,
        chain: None,
        ..placement.clone()
    };
    let mut state = state_of(&dated, Arc::unwrap_or_clone(kept.chained), trace)?;
    // On the draw's trial, whose age is the present's: the cycle of the
    // spots does not move with the date asked.
    state.storms = storms_of(&state, &placement.trial, trace)?;
    state.validate()?;
    Ok(state)
}

/// [`model`], and the impact moon the planet keeps, which braked its spin
/// (#1297): the engine places it as a moon of the planet.
///
/// # Errors
///
/// As [`model`].
pub(crate) fn model_with_moon(
    placement: &Placement,
    trace: &mut Trace,
) -> Result<(PlanetState, Option<ImpactMoon>), SystemError> {
    let chained = match &placement.chain {
        Some(kept) => kept.adopted()?.clone(),
        None => chain(
            &placement.trial,
            Spun::Obliquity(&placement.spin.obliquity),
            trace,
        )?,
    };
    let impact_moon = chained.impact_moon;
    let mut state = state_of(placement, chained, trace)?;
    state.storms = storms_of(&state, &placement.trial, trace)?;
    state.validate()?;
    Ok((state, impact_moon))
}

/// The storms of the planet `state` of the draw's `trial`, a gas giant's
/// alone.
fn storms_of(
    state: &PlanetState,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<Option<Storms>, SystemError> {
    match state.class.value() {
        PlanetClass::GasGiant | PlanetClass::HotJupiter => Ok(Some(draws::storms(trial, trace)?)),
        _ => Ok(None),
    }
}
