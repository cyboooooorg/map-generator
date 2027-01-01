//! The placement loop: turns the asked archetypes and the family's slots
//! into placed, classified planets.
//!
//! Slots run in order: the asked archetypes first (id order, copies 1 to
//! k), then the family's slots in the order its module gives. Each slot
//! reads its own stream, `seed.derive("trial/<label>")`, and its
//! perihelion longitudes `seed.derive("orbit/<label>")`; the label is the
//! archetype id for its first copy, `<id>/<k>` for copy k ≥ 2, and
//! `slot-<n>` for family slot n. A try proposes a mass and an axis,
//! reads the group of a circular trial before its climate, draws the
//! eccentricity from that group, then checks the star, the Roche floor,
//! the spacing to every placed planet and a hot Jupiter's clearing; then
//! it classifies the eccentric trial (#771), spends the try when it
//! leaves the group or, for an asked archetype that keeps its class, ends
//! another class (#1111), and checks again on that outcome. A classifier
//! error of a drawn slot, at either read, spends the try when its code is
//! a [`DOMAIN_EDGE`] (recorded as a failed try) and fails the system
//! otherwise; an asked slot returns every one (#1101). A drawn slot that
//! spends its [`SLOT_TRIES`] stays empty; an asked one is refused with
//! `NoRoom`. A
//! compact chain ends at its first proposal beyond 1071 d (Weiss et al.
//! 2018): that slot and every later family slot stay empty, with no
//! retry.
//! Asked archetypes go first, so they never meet a drawn neighbour and
//! are never moved. Rejected tries keep their nodes in the trace.
//!
//! Every loop is bounded: [`MAX_PLANETS`] is checked before any
//! allocation, each slot has [`SLOT_TRIES`] tries, a compact mass
//! [`SCATTER_REDRAWS`] redraws, and the final re-check removes one planet
//! per pass.

use std::collections::BTreeMap;

use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::envelope::{EnvelopeError, LAMMER_2014};
use science::giants::GiantError;
use science::habitable::runaway_flux;
use science::orbit::{self, Pair, TWO_PLANET_FLOOR, mean_flux_factor};
use science::units::{
    AstronomicalUnit, Day, Degree, EarthFlux, EarthMass, Fraction, Gyr, Radian, SolarMass,
};
use timeline::{BodyPath, Code, Orbit, PlanetClass, Provenance, Seed, Trace, Traced};

use crate::archetype::{self, ArchetypePlacement, Band, Eccentricity};
use crate::error::SystemError;
use crate::families::laws::{
    COMPANION_AXIS, SMALL_MASS_MAX, SMALL_MASS_MIN, eccentricity, eccentricity_group, ice_scale,
    k50_sigma_e, small_eccentricity_below,
};
use crate::families::table::SLOT_TRIES;
use crate::families::{
    FULTON_OUTER_SUPPORT, Family, FamilyContext, Placed, SlotKind, ends_chain, propose,
};
use crate::planet::{InteriorError, MINI_NEPTUNE_MAX_MASS, NO_ENVELOPE_BELOW, Received};
use crate::random::{log_uniform, normal, uniform};
use crate::sources::{Light, sources};
use crate::star::Star;
use crate::{ArchetypeId, Classified, Classify, Trial, TrialOutcome};

/// Cause codes of the placement's nodes.
mod codes {
    pub(crate) const ICE_LINE: &str = "system.draw.ice-line";
    pub(crate) const MASS: &str = "system.draw.mass";
    pub(crate) const SEMI_MAJOR_AXIS: &str = "system.draw.semi-major-axis";
    pub(crate) const INSOLATION: &str = "system.draw.insolation";
    pub(crate) const PERIOD: &str = "system.draw.period";
    pub(crate) const ECCENTRICITY: &str = "system.draw.eccentricity";
    pub(crate) const PERIHELION_LONGITUDE: &str = "system.draw.perihelion-longitude";
    /// Every planet in the invariable plane, inclination 0: a declared
    /// departure until mutual inclinations are drawn (#503).
    pub(crate) const COPLANAR: &str = "system.draw.coplanar";
    pub(crate) const CLASS: &str = "system.draw.class";
    pub(crate) const FAILED_TRY: &str = "system.draw.failed-try";
}

/// Definition: the codes of the classifier errors that mark the edge of
/// the planet model's domain, where its tables or fits end: a giant past
/// the Fortney et al. 2007 tables and Baraffe et al. 2008's tracks
/// (`science.giant.out-of-table`), an envelope past the Lopez & Fortney
/// 2014 tables (`science.envelope.out-of-table`), a giant without a heavy
/// mass that the tables and Thorngren et al. 2016's fit share
/// (`system.interior.no-heavy-mass-range`), a giant whose radius leaves
/// no room for an envelope (`system.interior.no-envelope`). A drawn try
/// that meets one is spent and recorded; any other error fails the
/// system (user decision, 2026-12-09, #1101).
pub(super) const DOMAIN_EDGE: [&str; 4] = [
    "science.giant.out-of-table",
    "science.envelope.out-of-table",
    "system.interior.no-heavy-mass-range",
    "system.interior.no-envelope",
];

/// The [`DOMAIN_EDGE`] code of `error`, if it is one: decided on the
/// error's variants, the codes `Display` shows (pinned by
/// `assert_error_codes!` and `the_domain_edge_codes_are_the_decided_ones`).
fn domain_edge(error: &SystemError) -> Option<&'static str> {
    let SystemError::Planet(interior) = error else {
        return None;
    };
    Some(match interior {
        InteriorError::Giant(GiantError::OutOfTable { .. }) => DOMAIN_EDGE[0],
        InteriorError::Envelope(EnvelopeError::OutOfTable { .. }) => DOMAIN_EDGE[1],
        InteriorError::NoHeavyMassRange(_) => DOMAIN_EDGE[2],
        InteriorError::NoEnvelope => DOMAIN_EDGE[3],
        _ => return None,
    })
}

/// Definition: the contract's rank limit, `Designation::planet` refuses
/// ranks from 650 (letters `b` to `zz`): a request reaching it is refused
/// before any slot is built.
pub(crate) const MAX_PLANETS: u64 = 650;

/// Source: the scatter of planet radii around their cluster's radius,
/// lognormal of scale σ_R = 0.31 ± 0.07 (He et al. 2019 Table 5, p16, eq.
/// 8 p4; study S 1.4). A compact mass is scattered by `σ_R / slope`, the
/// slope being the planet model's `dln R / dln M`.
const CLUSTER_RADIUS_SIGMA: f64 = 0.31;

/// Definition: the mass ratio of the two trials that probe the model's
/// mass-radius slope (the plan: one probe at M, one at 1.1 M).
const PROBE_STEP: f64 = 1.1;

/// Definition: the masses (in Earth masses) where the planet model's
/// envelope regime jumps, 0.1 (`NO_ENVELOPE_BELOW`), 5 (the last row of
/// `LAMMER_2014`, where the regime switch of `envelope.rs` leaves the
/// table), 10 (`MINI_NEPTUNE_MAX_MASS`) and 30 M⊕ (`GAS_GIANT_MIN_MASS`):
/// a slope probe must not straddle one. They follow that model, not a
/// source of their own.
const ENVELOPE_REGIME_BOUNDS: [f64; 4] = [
    NO_ENVELOPE_BELOW,
    LAMMER_2014[LAMMER_2014.len() - 1].0,
    MINI_NEPTUNE_MAX_MASS,
    science::giants::GAS_GIANT_MIN_MASS.0,
];

/// Definition: redraws of a compact mass outside `[0.1, 30)` M⊕ before it
/// falls back to the system mass (always inside), so that a very wide
/// scatter cannot loop.
const SCATTER_REDRAWS: u32 = 64;

/// Source: the Rayleigh scale of mutual inclinations of compact systems,
/// 1.40 (+0.54/-0.39) degrees (He et al. 2019 Table 5 p16; Xie 2016 mean
/// 1.4 degrees; study S 3.1), the `σ_inc` that `orbit::k50` takes.
const MUTUAL_INCLINATION_SIGMA: Degree = Degree(1.4);

/// Source: hot Jupiters stop close to twice the Roche limit (Ford & Rasio
/// 2006, abstract p1; study G 1.2), the inner edge of a migrating giant
/// (Owen & Lai 2018, § 4; Wiki study 75, § 3): the periapsis of a body
/// that formed a giant stays beyond twice the Roche axis of the giant as
/// it formed.
const GIANT_ROCHE_FACTOR: f64 = 2.0;

/// Definition: a full turn, the perihelion longitude is uniform in
/// `[0°, 360°)`.
const FULL_TURN: Degree = Degree(360.0);

/// What the placement reads of the system: the star, its light, the
/// family's context and the system seed.
pub(crate) struct System<'a> {
    pub star: &'a Star,
    pub light: &'a Light,
    pub ctx: &'a FamilyContext,
    pub seed: Seed,
}

/// Places the `asked` archetypes, then the family's slots, and returns
/// every kept planet sorted by semi-major axis, with the tries spent on a
/// [`DOMAIN_EDGE`] error (`system.draw.failed-try` nodes, in draw order).
///
/// # Errors
///
/// `TooManyPlanets` when the asked counts and the family's slots reach
/// [`MAX_PLANETS`] (checked before any slot is built); `UnknownArchetype`
/// for an id without a placement; `NoRoom` when an asked archetype spends
/// its tries; a classifier error on an asked archetype, and one outside
/// [`DOMAIN_EDGE`] on a drawn slot or the slope probe; trace errors.
pub(crate) fn place(
    system: &System<'_>,
    asked: &BTreeMap<ArchetypeId, u32>,
    trace: &mut Trace,
    classify: &impl Classify,
) -> Result<(Vec<Placed>, Vec<Traced<Code>>), SystemError> {
    let ctx = system.ctx;
    let slots = u64::from(ctx.counts.small) + u64::from(ctx.counts.giants);
    let total = asked.values().map(|&count| u64::from(count)).sum::<u64>() + slots;
    if total >= MAX_PLANETS {
        return Err(SystemError::TooManyPlanets { count: total });
    }
    let state = &system.star.state;
    let ice_line = trace.record(
        Code::of(codes::ICE_LINE),
        ctx.ice_line,
        &[state.mass.node()],
    )?;
    let rules = Rules {
        host: ctx.host,
        age: *system.star.age.value(),
        sigma_e: k50_sigma_e(ctx),
        total,
    };
    let mut placer = Placer {
        system,
        ice_line,
        rules,
        slope: None,
        classify,
        failed_tries: Vec::new(),
    };
    // Below 650 by the check above.
    let mut placed = Vec::with_capacity(total as usize);
    for (id, &count) in asked {
        if count == 0 {
            continue;
        }
        let Some(archetype) = archetype::placement(id) else {
            return Err(SystemError::UnknownArchetype {
                archetype: id.clone(),
            });
        };
        for copy in 1..=count {
            let label = if copy == 1 {
                id.0.as_str().to_owned()
            } else {
                format!("{}/{copy}", id.0.as_str())
            };
            placed.push(placer.asked(id, archetype, label, &placed, trace)?);
        }
    }
    if ctx.family == Family::Compact && slots > 0 {
        placer.slope = placer.slope(&placed, trace)?;
    }
    fill_family(
        ctx.counts.small + ctx.counts.giants,
        &mut placed,
        |n, placed| placer.slot(Slot::Family(n), format!("slot-{n}"), placed, trace),
    )?;
    recheck(&mut placed, &rules);
    Ok((placed, placer.failed_tries))
}

/// What a slot gave: a planet, nothing (its tries are spent), or the end
/// of the chain.
#[expect(
    clippy::large_enum_variant,
    reason = "a transient return value, moved once"
)]
pub(super) enum Filled {
    Planet(Placed),
    Empty,
    ChainEnds,
}

/// What a try gave: a kept trial, a rejection, or the end of the chain.
#[expect(
    clippy::large_enum_variant,
    reason = "a transient return value, moved once"
)]
enum Try {
    Kept(Trial, Classified),
    Spent,
    ChainEnds,
}

/// Fills family slots `0..count` in order: a planet is pushed, an empty
/// slot skipped, and a chain end stops the loop, leaving every later slot
/// empty.
pub(super) fn fill_family(
    count: u32,
    placed: &mut Vec<Placed>,
    mut slot: impl FnMut(u32, &[Placed]) -> Result<Filled, SystemError>,
) -> Result<(), SystemError> {
    for n in 0..count {
        match slot(n, placed)? {
            Filled::Planet(planet) => placed.push(planet),
            Filled::Empty => {}
            Filled::ChainEnds => break,
        }
    }
    Ok(())
}

/// A slot: an asked archetype or a family slot (0-based, family slots
/// only).
#[derive(Clone, Copy)]
enum Slot<'a> {
    Asked(&'a ArchetypeId, &'static ArchetypePlacement),
    Family(u32),
}

/// A try's mass and axis, before classifying, and the flux the axis
/// comes from when an asked insolation band set it.
struct Proposed {
    mass: EarthMass,
    a: AstronomicalUnit,
    flux: Option<EarthFlux>,
}

/// The state shared by every slot of one system.
struct Placer<'a, 's, C> {
    system: &'a System<'s>,
    ice_line: Traced<AstronomicalUnit>,
    rules: Rules,
    /// The model's `dln R / dln M` at the compact system mass; `None`
    /// keeps every compact planet at the system mass.
    slope: Option<f64>,
    classify: &'a C,
    /// The tries spent on a domain-edge error, in draw order.
    failed_tries: Vec<Traced<Code>>,
}

impl<C: Classify> Placer<'_, '_, C> {
    /// An asked archetype's slot: its planet, or `NoRoom` once its tries
    /// are spent.
    fn asked(
        &mut self,
        id: &ArchetypeId,
        placement: &'static ArchetypePlacement,
        label: String,
        placed: &[Placed],
        trace: &mut Trace,
    ) -> Result<Placed, SystemError> {
        match self.slot(Slot::Asked(id, placement), label, placed, trace)? {
            Filled::Planet(planet) => Ok(planet),
            Filled::Empty | Filled::ChainEnds => Err(SystemError::NoRoom {
                archetype: id.clone(),
            }),
        }
    }

    /// Runs the tries of one slot on its streams; `Empty` when they are
    /// spent, `ChainEnds` at the first try beyond a compact chain's edge.
    fn slot(
        &mut self,
        slot: Slot<'_>,
        label: String,
        placed: &[Placed],
        trace: &mut Trace,
    ) -> Result<Filled, SystemError> {
        let seed = self.system.seed.derive(&format!("trial/{label}"));
        let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
        let mut longitudes =
            ChaCha8Rng::seed_from_u64(self.system.seed.derive(&format!("orbit/{label}")).get());
        for _ in 0..SLOT_TRIES {
            match self.attempt(slot, seed, &mut rng, &mut longitudes, placed, trace)? {
                Try::Kept(trial, Classified { outcome, chain }) => {
                    let asked = match slot {
                        Slot::Asked(id, _) => Some(id.clone()),
                        Slot::Family(_) => None,
                    };
                    return Ok(Filled::Planet(Placed {
                        trial,
                        outcome,
                        chain,
                        label,
                        asked,
                    }));
                }
                Try::Spent => {}
                Try::ChainEnds => return Ok(Filled::ChainEnds),
            }
        }
        Ok(Filled::Empty)
    }

    /// One try: `Spent` when it is rejected (or, for a drawn slot, when the
    /// classifier meets a [`DOMAIN_EDGE`], recorded by
    /// [`Self::failed_try`]), `ChainEnds` when a compact proposal lies
    /// beyond the edge. Any other classifier error, and every one of an
    /// asked slot, is returned (#1101).
    fn attempt(
        &mut self,
        slot: Slot<'_>,
        seed: Seed,
        rng: &mut ChaCha8Rng,
        longitudes: &mut ChaCha8Rng,
        placed: &[Placed],
        trace: &mut Trace,
    ) -> Result<Try, SystemError> {
        let ctx = self.system.ctx;
        let (proposed, provenance, archetype) = match slot {
            Slot::Asked(id, placement) => (
                match self.band(placement, rng) {
                    Some(proposed) => proposed,
                    None => return Ok(Try::Spent),
                },
                Provenance::Input,
                Some((id, placement)),
            ),
            Slot::Family(n) => {
                let proposal = propose(ctx, n, rng, placed);
                if ends_chain(ctx, &proposal) {
                    return Ok(Try::ChainEnds);
                }
                // The rocky proposer's no-room fallback puts the planet past
                // the ice line: the try is spent.
                if ctx.family == Family::SolarLike
                    && proposal.kind == SlotKind::Small
                    && proposal.a.0 > ctx.ice_line.0
                {
                    return Ok(Try::Spent);
                }
                // A drawn giant past Fulton's support, `30 au × ice line /
                // 2.7 au` (G 3.1), spends the try.
                if proposal.kind == SlotKind::Giant
                    && proposal.a.0 > FULTON_OUTER_SUPPORT.0 * ice_scale(ctx.ice_line)
                {
                    return Ok(Try::Spent);
                }
                let mass = if ctx.family == Family::Compact {
                    self.compact_mass(rng)
                } else {
                    proposal.mass
                };
                let proposed = Proposed {
                    mass,
                    a: proposal.a,
                    flux: None,
                };
                (proposed, Provenance::Drawn, None)
            }
        };
        let circular = self.circular(
            seed,
            &proposed,
            provenance,
            archetype.map(|(id, _)| id),
            trace,
        )?;
        // The group read of the circular trial, before any climate: its
        // class group draws the eccentricity and runs the checks.
        let group = match self.classify.group(&circular, trace) {
            Ok(outcome) => outcome,
            Err(error) if archetype.is_some() => return Err(error),
            Err(error) => {
                self.failed_try(error, &circular, trace)?;
                return Ok(Try::Spent);
            }
        };
        // An eccentricity is asked only when the archetype gives its range;
        // a bound keeps it drawn, from the small planets' law.
        let (e, e_provenance) = match archetype.and_then(|(_, placement)| placement.eccentricity) {
            Some(Eccentricity::Range(lo, hi)) => (lo + (hi - lo) * uniform(rng), Provenance::Input),
            Some(Eccentricity::SmallBelow(max)) => {
                (small_eccentricity_below(ctx, max, rng), Provenance::Drawn)
            }
            None => (eccentricity(ctx, group.class, rng), Provenance::Drawn),
        };
        let longitude = Degree(FULL_TURN.0 * uniform(longitudes));
        let Some(e) = Fraction::new(e).filter(|e| e.get() < 1.0) else {
            return Ok(Try::Spent);
        };
        if !self.clear_of_the_star(proposed.a, e, &group) {
            return Ok(Try::Spent);
        }
        let eccentricity = trace.leaf(Code::of(codes::ECCENTRICITY), e, e_provenance)?;
        let perihelion = trace.leaf(
            Code::of(codes::PERIHELION_LONGITUDE),
            longitude,
            Provenance::Drawn,
        )?;
        let orbit = Orbit {
            eccentricity,
            perihelion_longitude: perihelion,
            ..circular.orbit
        };
        let sources = sources(
            self.system.star,
            self.system.light,
            &orbit.semi_major_axis,
            &orbit.eccentricity,
            trace,
        )?;
        let received = Received::of(&sources, trace)?;
        let trial = Trial {
            orbit,
            sources,
            received,
            ..circular
        };
        let asked = archetype.is_some();
        if !self.spaced(&trial, group.class, asked, placed) || !self.cleared(&trial, &group, placed)
        {
            return Ok(Try::Spent);
        }
        // The full read of the eccentric trial, the planet the draw keeps
        // (#771): its failure is handled as the group's. Nothing is
        // recorded in `trace` until the chain is adopted.
        let Classified { outcome, mut chain } = match self.classify.classify(&trial, trace) {
            Ok(classified) => classified,
            Err(error) if asked => return Err(error),
            Err(error) => {
                self.failed_try(error, &trial, trace)?;
                return Ok(Try::Spent);
            }
        };
        let wrong_class = archetype
            .and_then(|(id, _)| archetype::kept_classes(id))
            .is_some_and(|classes| !classes.contains(&outcome.class));
        if wrong_class
            || !same_group(group.class, outcome.class)
            || !self.clear_of_the_star(proposed.a, e, &outcome)
            || !self.spaced(&trial, outcome.class, asked, placed)
            || !self.cleared(&trial, &outcome, placed)
        {
            return Ok(Try::Spent);
        }
        // The class is the chain's when it ran one, else read from the
        // eccentric trial's mass, axis and flux.
        let causes = match chain.as_mut() {
            Some(kept) => {
                kept.adopt_into(trace)?;
                vec![kept.class().node()]
            }
            None => {
                let mut causes = vec![trial.mass.node(), trial.orbit.semi_major_axis.node()];
                causes.extend(trial.sources.iter().map(|source| source.flux.node()));
                causes
            }
        };
        trace.record(Code::of(codes::CLASS), outcome.class, &causes)?;
        Ok(Try::Kept(trial, Classified { outcome, chain }))
    }

    /// A drawn trial the classifier refused: a [`DOMAIN_EDGE`] error is
    /// recorded as a `system.draw.failed-try` node, valued by its code and
    /// caused by the trial's mass, axis and eccentricity, and kept in
    /// `failed_tries` (so the CLI shows it); any other error is returned.
    fn failed_try(
        &mut self,
        error: SystemError,
        trial: &Trial,
        trace: &mut Trace,
    ) -> Result<(), SystemError> {
        let Some(code) = domain_edge(&error) else {
            return Err(error);
        };
        let orbit = &trial.orbit;
        let node = trace.record(
            Code::of(codes::FAILED_TRY),
            Code::of(code),
            &[
                trial.mass.node(),
                orbit.semi_major_axis.node(),
                orbit.eccentricity.node(),
            ],
        )?;
        self.failed_tries.push(node);
        Ok(())
    }

    /// An asked archetype's band and mass: the flux (or period)
    /// log-uniform in its band, then the mass log-uniform in its range.
    /// `None` when a [`Band::BelowRunaway`] or [`Band::Dry`] is empty, its
    /// host's limit below its low end (or its ice-line floor): the try is
    /// spent, and the asked slot ends with `NoRoom` once its tries are.
    fn band(&self, placement: &ArchetypePlacement, rng: &mut ChaCha8Rng) -> Option<Proposed> {
        let state = &self.system.star.state;
        let host = *state.mass.value();
        let insolation = |rng: &mut ChaCha8Rng, lo: f64, hi: f64| {
            let flux = EarthFlux(log_uniform(rng, lo, hi));
            let a = AstronomicalUnit((state.luminosity.value().0 / flux.0).sqrt());
            (a, Some(flux))
        };
        // The orbit's mean flux, the one `planet::water` tests, is the
        // circular flux times the eccentricity's factor.
        let runaway_cap = |placement: &ArchetypePlacement| {
            debug_assert!(
                placement.eccentricity.is_some(),
                "a band capped at the runaway limit needs its eccentricity range"
            );
            let widest = placement.eccentricity.map_or(0.0, Eccentricity::widest);
            let widest =
                Fraction::new(widest).expect("the archetype table's eccentricity is a fraction");
            runaway_flux(*state.effective_temperature.value()).0 / mean_flux_factor(widest)
        };
        let (a, flux) = match placement.band {
            Band::Insolation(lo, hi) => insolation(rng, lo.0, hi.0),
            Band::BelowRunaway(lo, hi) => {
                let cap = hi.0.min(runaway_cap(placement));
                if cap < lo.0 {
                    return None;
                }
                insolation(rng, lo.0, cap)
            }
            Band::Dry(lo, hi) => {
                // The flux at the ice line: a brighter flux keeps `a` inside it
                // (a draw exactly on the floor, odds 2^-53, lands on the line).
                let floor =
                    lo.0.max(state.luminosity.value().0 / self.ice_line.value().0.powi(2));
                let cap = hi.0.min(runaway_cap(placement));
                if cap < floor {
                    return None;
                }
                insolation(rng, floor, cap)
            }
            Band::Period(lo, hi) => (
                orbit::semi_major_axis(Day(log_uniform(rng, lo.0, hi.0)), host),
                None,
            ),
        };
        let (lo, hi) = placement.mass;
        Some(Proposed {
            mass: EarthMass(log_uniform(rng, lo.0, hi.0)),
            a,
            flux,
        })
    }

    /// A compact planet's mass: the system mass scattered by
    /// `exp(N(0, 1) σ_R / slope)`, drawn again outside `[0.1, 30)` M⊕ up
    /// to [`SCATTER_REDRAWS`] times; the system mass without a slope or
    /// once the redraws are spent.
    fn compact_mass(&self, rng: &mut ChaCha8Rng) -> EarthMass {
        let mass = self.system.ctx.system_mass;
        let Some(slope) = self.slope else {
            return mass;
        };
        for _ in 0..SCATTER_REDRAWS {
            let scattered = mass.0 * (normal(rng) * CLUSTER_RADIUS_SIGMA / slope).exp();
            if (SMALL_MASS_MIN.0..SMALL_MASS_MAX.0).contains(&scattered) {
                return EarthMass(scattered);
            }
        }
        mass
    }

    /// The model's `dln R / dln M` at the compact system mass: two trials
    /// at the first slot's proposal (on a copy of its stream, so its own
    /// first try proposes the same axis), at M and 1.1 M, or at M and
    /// M / 1.1 when 1.1 M crosses an envelope bound. `None` (no scatter)
    /// when both sides cross one, when a trial meets a [`DOMAIN_EDGE`]
    /// (recorded as a failed try, as a slot's), or when the slope is not
    /// positive. Any other classifier error is returned, as a drawn slot's
    /// is (#1101).
    fn slope(&mut self, placed: &[Placed], trace: &mut Trace) -> Result<Option<f64>, SystemError> {
        let mass = self.system.ctx.system_mass;
        let Some(other) = probe_mass(mass) else {
            return Ok(None);
        };
        let seed = self.system.seed.derive("trial/slot-0");
        let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
        let a = propose(self.system.ctx, 0, &mut rng, placed).a;
        let mut radius = |mass: EarthMass, trace: &mut Trace| {
            let proposed = Proposed {
                mass,
                a,
                flux: None,
            };
            let trial = self.circular(seed, &proposed, Provenance::Drawn, None, trace)?;
            // The final radius (a steam world's envelope included): the
            // scatter is in observed radius (He et al. 2019). The probe's
            // chain is dropped, never adopted.
            match self.classify.classify(&trial, trace) {
                Ok(classified) => Ok(Some(classified.outcome.radius.0)),
                Err(error) => self.failed_try(error, &trial, trace).map(|()| None),
            }
        };
        let at = radius(mass, trace)?;
        let beside = radius(other, trace)?;
        let (Some(at), Some(beside)) = (at, beside) else {
            return Ok(None);
        };
        let slope = (beside / at).ln() / (other.0 / mass.0).ln();
        Ok((slope > 0.0 && slope.is_finite()).then_some(slope))
    }

    /// The trial of a try on a circular orbit: its mass, axis and period,
    /// eccentricity and perihelion longitude imposed at zero, and the
    /// sources at that orbit. An axis set by an insolation band is
    /// recorded from the band's flux (the leaf) and the luminosity.
    fn circular(
        &self,
        seed: Seed,
        proposed: &Proposed,
        provenance: Provenance,
        archetype: Option<&ArchetypeId>,
        trace: &mut Trace,
    ) -> Result<Trial, SystemError> {
        let star = self.system.star;
        let host = &star.state.mass;
        let mass = trace.leaf(Code::of(codes::MASS), proposed.mass, provenance)?;
        let a = match proposed.flux {
            Some(flux) => {
                let flux = trace.leaf(Code::of(codes::INSOLATION), flux, provenance)?;
                trace.record(
                    Code::of(codes::SEMI_MAJOR_AXIS),
                    proposed.a,
                    &[flux.node(), star.state.luminosity.node()],
                )?
            }
            None => trace.leaf(Code::of(codes::SEMI_MAJOR_AXIS), proposed.a, provenance)?,
        };
        let period = trace.record(
            Code::of(codes::PERIOD),
            orbit::period(proposed.a, *host.value()),
            &[a.node(), host.node()],
        )?;
        let zero = Fraction::new(0.0).expect("0 is a fraction");
        let eccentricity = trace.leaf(Code::of(codes::ECCENTRICITY), zero, Provenance::Imposed)?;
        let perihelion_longitude = trace.leaf(
            Code::of(codes::PERIHELION_LONGITUDE),
            Degree(0.0),
            Provenance::Imposed,
        )?;
        let inclination =
            trace.leaf(Code::of(codes::COPLANAR), Degree(0.0), Provenance::Imposed)?;
        let sources = sources(star, self.system.light, &a, &eccentricity, trace)?;
        let received = Received::of(&sources, trace)?;
        Ok(Trial {
            seed,
            mass,
            orbit: Orbit {
                host: BodyPath::Star,
                semi_major_axis: a,
                eccentricity,
                period,
                perihelion_longitude,
                inclination,
            },
            sources,
            received,
            age: star.age,
            metallicity: star.state.metallicity,
            ice_line: self.ice_line,
            archetype: archetype.cloned(),
            host_mass: *host,
            heliocentric: None,
            host_radius: None,
            laplace: None,
            chondritic: None,
            resonance: None,
            locked: false,
        })
    }

    /// The periapsis stays outside the star and the Roche floor: for a
    /// body that formed a gas giant (`Formation::giant`), twice the floor
    /// of the giant as it formed, not of the core the escape may leave of
    /// it (#1151, Wiki study 75, § 3); for any other body, ice giants
    /// included, the floor of the body kept, whose envelope overflowing its
    /// lobe is lost to the escape (`K = 0`) and leaves a rocky core, as ultra-short-period planets "might be the
    /// exposed rocky cores of 'gas dwarfs'" (Winn et al. 2018). A NaN
    /// fails every check.
    fn clear_of_the_star(&self, a: AstronomicalUnit, e: Fraction, outcome: &TrialOutcome) -> bool {
        let ctx = self.system.ctx;
        let periapsis = a.0 * (1.0 - e.get());
        let formed = outcome.formation;
        let (density, factor) = if formed.giant {
            (formed.mean_density, GIANT_ROCHE_FACTOR)
        } else {
            (outcome.mean_density, 1.0)
        };
        let roche = orbit::semi_major_axis(orbit::roche_period(density), ctx.host);
        periapsis >= ctx.stellar_radius.0 && periapsis >= factor * roche.0
    }

    /// The spacing to every placed planet, by [`Rules`].
    fn spaced(&self, trial: &Trial, class: PlanetClass, asked: bool, placed: &[Placed]) -> bool {
        let k50 = self
            .rules
            .k50(placed.iter().map(|p| &p.trial).chain([trial]));
        placed.iter().all(|planet| {
            let faces = faces_k50(
                (class, asked),
                (planet.outcome.class, planet.asked.is_some()),
            );
            self.rules.holds(&planet.trial, trial, faces, k50)
        })
    }

    /// No planet inside the hot Jupiters' cleared zone, `1 au × ice line /
    /// 2.7 au`: none of Huang 2016's hot Jupiters has a companion inside
    /// the outer companion's band (study G 1.4, row 3).
    fn cleared(&self, trial: &Trial, outcome: &TrialOutcome, placed: &[Placed]) -> bool {
        let zone = COMPANION_AXIS.0.0 * ice_scale(self.system.ctx.ice_line);
        let hot = outcome.class == PlanetClass::HotJupiter;
        placed.iter().all(|planet| {
            let inside = |t: &Trial| t.orbit.semi_major_axis.value().0 < zone;
            !(planet.outcome.class == PlanetClass::HotJupiter && inside(trial)
                || hot && inside(&planet.trial))
        })
    }
}

/// The second mass of the slope probe: 1.1 M, or M / 1.1 when an
/// envelope bound lies in `(M, 1.1 M]`; `None` when one lies on each
/// side.
pub(super) fn probe_mass(mass: EarthMass) -> Option<EarthMass> {
    let crosses = |lo: f64, hi: f64| ENVELOPE_REGIME_BOUNDS.iter().any(|&b| lo < b && b <= hi);
    let (up, down) = (mass.0 * PROBE_STEP, mass.0 / PROBE_STEP);
    if !crosses(mass.0, up) {
        Some(EarthMass(up))
    } else if !crosses(down, mass.0) {
        Some(EarthMass(down))
    } else {
        None
    }
}

/// Whether two classes draw their eccentricity from the same law
/// (`families::laws::eccentricity`): hot Jupiters, the other giants (gas
/// and ice), and every other class. The draw spends a try whose eccentric
/// read leaves the group its circular read drew the eccentricity from.
pub(crate) fn same_group(one: PlanetClass, other: PlanetClass) -> bool {
    eccentricity_group(one) == eccentricity_group(other)
}

/// Whether a pair faces K50 (when the system counts 3 or more planets):
/// both planets small (neither a gas giant, a hot Jupiter nor an ice
/// giant) and at least one drawn. Each side is its class and whether it
/// was asked. A pair with a giant keeps the two-planet floor only (user
/// decision, 2026-11-22): Pu & Wu's fit covers planets of 3 to 9 M⊕, and
/// adjacent giants follow their own sourced axis ratio.
fn faces_k50(one: (PlanetClass, bool), other: (PlanetClass, bool)) -> bool {
    let giant = |class: PlanetClass| {
        matches!(
            class,
            PlanetClass::GasGiant | PlanetClass::HotJupiter | PlanetClass::IceGiant
        )
    };
    !(one.1 && other.1) && !giant(one.0) && !giant(other.0)
}

/// The spacing rules of a system: every pair keeps `2√3` mutual Hill
/// radii; a pair of small planets holding a drawn one keeps K50 as well
/// when the system counts 3 or more planets ([`faces_k50`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rules {
    pub host: SolarMass,
    pub age: Gyr,
    /// The family's σ_e for K50.
    pub sigma_e: f64,
    /// Asked counts plus family slots.
    pub total: u64,
}

impl Rules {
    /// Pu & Wu's median-survival spacing at the star's age, with `T1` the
    /// shortest period of `trials`, the family's σ_e and the compact
    /// systems' inclination scale.
    fn k50<'t>(&self, trials: impl Iterator<Item = &'t Trial>) -> f64 {
        let innermost = trials
            .map(|t| t.orbit.period.value().0)
            .fold(f64::INFINITY, f64::min);
        orbit::k50(
            self.age,
            Day(innermost),
            self.sigma_e,
            Radian::from(MUTUAL_INCLINATION_SIGMA),
        )
    }

    /// Whether a pair keeps `2√3` and, when it `faces` K50 ([`faces_k50`])
    /// in a system of 3 or more, `k50`. A NaN spacing fails.
    fn holds(&self, one: &Trial, other: &Trial, faces: bool, k50: f64) -> bool {
        let pair = |t: &Trial| Pair {
            mass: *t.mass.value(),
            a: *t.orbit.semi_major_axis.value(),
            e: *t.orbit.eccentricity.value(),
        };
        let (one, other) = (pair(one), pair(other));
        let (inner, outer) = if one.a.0 <= other.a.0 {
            (one, other)
        } else {
            (other, one)
        };
        let delta = orbit::mutual_hill_spacing(inner, outer, self.host);
        let k50_applies = faces && self.total >= 3;
        delta >= TWO_PLANET_FLOOR && (!k50_applies || delta >= k50)
    }
}

/// Re-checks the pairs of adjacent planets with the final `T1` and
/// returns `placed` sorted by axis. `placed` comes in placement order: of
/// the outermost violating pair, the drawn planet placed later is
/// dropped (never, say, the giant an eccentric family placed first), one
/// per pass, until none violates. Asked planets are never dropped; two
/// asked neighbours face only `2√3`, already met when placed. Each pass
/// removes a planet or ends.
pub(crate) fn recheck(placed: &mut Vec<Placed>, rules: &Rules) {
    let mut ordered: Vec<(usize, Placed)> = placed.drain(..).enumerate().collect();
    ordered.sort_by(|(_, a), (_, b)| {
        let axis = |p: &Placed| p.trial.orbit.semi_major_axis.value().0;
        axis(a).total_cmp(&axis(b))
    });
    for _ in 0..=ordered.len() {
        let k50 = rules.k50(ordered.iter().map(|(_, p)| &p.trial));
        let victim = (1..ordered.len()).rev().find_map(|outer| {
            let (inner, outer_planet) = (&ordered[outer - 1], &ordered[outer]);
            let faces = faces_k50(
                (inner.1.outcome.class, inner.1.asked.is_some()),
                (outer_planet.1.outcome.class, outer_planet.1.asked.is_some()),
            );
            if rules.holds(&inner.1.trial, &outer_planet.1.trial, faces, k50) {
                return None;
            }
            [(outer - 1, inner), (outer, outer_planet)]
                .into_iter()
                .filter(|(_, (_, planet))| planet.asked.is_none())
                .max_by_key(|(_, (order, _))| *order)
                .map(|(index, _)| index)
        });
        match victim {
            Some(index) => {
                ordered.remove(index);
            }
            None => break,
        }
    }
    placed.extend(ordered.into_iter().map(|(_, planet)| planet));
}

#[cfg(test)]
mod chain_end_tests {
    use std::cell::Cell;

    use super::super::tests::parts;
    use super::*;
    use crate::families::tests::placed as test_planet;
    use crate::stand_in::classify;

    /// A compact family slot whose proposal lands past 1071 d ends the
    /// chain: the slot gives `ChainEnds`, with no retry and no
    /// classification.
    #[test]
    fn a_compact_slot_past_the_edge_ends_the_chain_without_a_retry() {
        let (star, light, ctx, mut trace) = parts(7, 1.0, Family::Compact);
        let system = System {
            star: &star,
            light: &light,
            ctx: &ctx,
            seed: Seed::new(7),
        };
        let ice_line = trace
            .record(
                Code::of(codes::ICE_LINE),
                ctx.ice_line,
                &[star.state.mass.node()],
            )
            .unwrap();
        let calls = Cell::new(0_u32);
        let classify = |trial: &Trial, trace: &Trace| {
            calls.set(calls.get() + 1);
            classify(trial, trace)
        };
        let mut placer = Placer {
            system: &system,
            ice_line,
            rules: Rules {
                host: ctx.host,
                age: *star.age.value(),
                sigma_e: k50_sigma_e(&ctx),
                total: 4,
            },
            slope: None,
            classify: &classify,
            failed_tries: Vec::new(),
        };
        // The next period is at least 1.2 times 1000 d: past 1071 d on
        // every try.
        let a = orbit::semi_major_axis(Day(1000.0), ctx.host);
        let placed = [test_planet(&mut trace, 1.0, a.0, 0.0, false)];
        let filled = placer
            .slot(Slot::Family(1), "slot-1".to_owned(), &placed, &mut trace)
            .unwrap();
        assert!(matches!(filled, Filled::ChainEnds));
        assert_eq!(calls.get(), 0, "the classifier is never called");
    }
}

#[cfg(test)]
mod band_tests {
    use super::super::tests::parts;
    use super::*;
    use crate::stand_in::classify;

    /// The stand-in classifier, as a nameable type.
    type Stand = fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>;

    const CAPPED: [&str; 2] = ["ocean-world", "super-earth"];

    fn placement(name: &'static str) -> &'static ArchetypePlacement {
        archetype::placement(&ArchetypeId(Code::of(name))).unwrap()
    }

    /// The ends of a band capped at the runaway limit.
    fn capped(placement: &ArchetypePlacement) -> (EarthFlux, EarthFlux) {
        match placement.band {
            Band::BelowRunaway(lo, hi) | Band::Dry(lo, hi) => (lo, hi),
            _ => panic!("the band is capped"),
        }
    }

    /// The circular flux at the ice line of a `host` M☉ star.
    fn ice_floor(host: f64) -> f64 {
        with_placer(host, |placer, _| {
            placer.system.star.state.luminosity.value().0 / placer.ice_line.value().0.powi(2)
        })
    }

    /// Runs `body` on a placer around a `host` M☉ star.
    fn with_placer<T>(
        host: f64,
        body: impl FnOnce(&mut Placer<'_, '_, Stand>, &mut Trace) -> T,
    ) -> T {
        let (star, light, ctx, mut trace) = parts(3, host, Family::SolarLike);
        let system = System {
            star: &star,
            light: &light,
            ctx: &ctx,
            seed: Seed::new(3),
        };
        let ice_line = trace
            .record(
                Code::of(codes::ICE_LINE),
                ctx.ice_line,
                &[star.state.mass.node()],
            )
            .unwrap();
        let mut placer = Placer {
            system: &system,
            ice_line,
            rules: Rules {
                host: ctx.host,
                age: *star.age.value(),
                sigma_e: k50_sigma_e(&ctx),
                total: 1,
            },
            slope: None,
            classify: &(classify as Stand),
            failed_tries: Vec::new(),
        };
        body(&mut placer, &mut trace)
    }

    /// The fluxes of 2000 draws of `placement`'s band around a `host` M☉
    /// star; `None` for a spent try.
    fn draws(host: f64, placement: &ArchetypePlacement) -> Vec<Option<EarthFlux>> {
        with_placer(host, |placer, _| {
            let mut rng = ChaCha8Rng::seed_from_u64(5);
            (0..2000)
                .map(|_| placer.band(placement, &mut rng).map(|p| p.flux.unwrap()))
                .collect()
        })
    }

    /// The runaway limit of the `host` M☉ star of [`draws`].
    fn limit(host: f64) -> f64 {
        let (star, ..) = parts(3, host, Family::SolarLike);
        runaway_flux(*star.state.effective_temperature.value()).0
    }

    /// The mean flux factor of `placement`'s widest eccentricity.
    fn widest(placement: &ArchetypePlacement) -> f64 {
        let e = placement.eccentricity.unwrap().widest();
        mean_flux_factor(Fraction::new(e).unwrap())
    }

    /// Around an M dwarf the limit, Kopparapu et al. 2014's runaway
    /// greenhouse fit at the host's temperature (`runaway_flux`), cuts
    /// both capped bands: no draw's mean flux at the widest eccentricity
    /// passes it (#1066).
    #[test]
    fn a_cool_host_cuts_the_band_at_its_runaway_limit() {
        let limit = limit(0.2);
        for name in CAPPED {
            let placement = placement(name);
            let (lo, hi) = capped(placement);
            assert!(limit < hi.0, "{name}: the limit {limit} cuts the band");
            let fluxes: Vec<f64> = draws(0.2, placement)
                .into_iter()
                .map(|f| f.unwrap().0 * widest(placement))
                .collect();
            for flux in &fluxes {
                assert!((lo.0..=limit).contains(flux), "{name}: {flux} vs {limit}");
            }
            let top = fluxes.iter().copied().fold(0.0, f64::max);
            assert!(top > 0.99 * limit, "{name}: the band reaches the cap");
        }
    }

    /// Above the band the limit changes nothing: the same draws as the
    /// plain insolation band.
    #[test]
    fn a_limit_above_the_band_leaves_the_draw_unchanged() {
        for name in CAPPED {
            let placement = placement(name);
            let (lo, hi) = capped(placement);
            assert!(limit(1.3) > hi.0 * widest(placement), "{name}");
            assert!(ice_floor(1.3) < lo.0, "{name}: the ice line cuts the band");
            let plain = ArchetypePlacement {
                band: Band::Insolation(lo, hi),
                ..placement.clone()
            };
            assert_eq!(draws(1.3, placement), draws(1.3, &plain), "{name}");
        }
    }

    /// A band above the host's limit leaves nothing to draw: every try
    /// is spent, and the asked archetype is refused with `NoRoom`.
    #[test]
    fn a_band_above_the_limit_is_refused_with_no_room() {
        let above: &'static ArchetypePlacement = Box::leak(Box::new(ArchetypePlacement {
            band: Band::BelowRunaway(EarthFlux(2.0), EarthFlux(3.0)),
            ..placement("super-earth").clone()
        }));
        assert!(limit(1.0) < 2.0);
        assert!(draws(1.0, above).iter().all(Option::is_none));
        let id = ArchetypeId(Code::of("super-earth"));
        let refused = with_placer(1.0, |placer, trace| {
            placer.asked(&id, above, "super-earth".to_owned(), &[], trace)
        });
        assert!(matches!(refused, Err(SystemError::NoRoom { archetype }) if archetype == id));
        // A dry band whose ice-line floor lies above its top: refused too.
        let beyond: &'static ArchetypePlacement = Box::leak(Box::new(ArchetypePlacement {
            band: Band::Dry(EarthFlux(0.1), EarthFlux(0.2)),
            ..placement("super-earth").clone()
        }));
        assert!(ice_floor(2.0) > 0.2);
        assert!(draws(2.0, beyond).iter().all(Option::is_none));
        let refused = with_placer(2.0, |placer, trace| {
            placer.asked(&id, beyond, "super-earth".to_owned(), &[], trace)
        });
        assert!(matches!(refused, Err(SystemError::NoRoom { archetype }) if archetype == id));
    }

    /// Around a host bright for its mass the flux at the ice line
    /// (`L / ice_line²`) lies above the band's low end: every super-Earth
    /// draw stays inside the line, and the band reaches down to it (#1065).
    #[test]
    fn a_bright_host_raises_the_dry_band_to_its_ice_line() {
        let placement = placement("super-earth");
        let (lo, _) = capped(placement);
        let floor = ice_floor(2.0);
        assert!(floor > lo.0, "the ice line {floor} lies inside the band");
        let fluxes: Vec<f64> = draws(2.0, placement)
            .into_iter()
            .map(|f| f.unwrap().0)
            .collect();
        assert!(
            fluxes.iter().all(|f| *f >= floor),
            "a draw beyond the ice line"
        );
        let bottom = fluxes.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(bottom < 1.01 * floor, "the band reaches the ice line");
    }
}
