//! The engine entry point: from the inputs to one timeline per body.
//!
//! [`generate`] draws the system ([`draw_with`] with the planet model's
//! classifier), runs the planet model once on each placement, then
//! builds one keyframe per body at the present (the star's: one per marked
//! date, #1526). One `Trace` serves the
//! whole system; each keyframe freezes the part of it its state holds.
//! [`generate_with`] is the same with the classifier injected, for the
//! callers that also need the draw (the CLI report, the regression
//! references).

use std::collections::BTreeMap;

use science::units::Gyr;
use timeline::{BodyState, Designation, Keyframe, Timeline, Trace};

use crate::marks::{KEYFRAME_THRESHOLDS, marked_dates, with_present};
use crate::moons;
use crate::planet::{Chain, model, model_at, model_with_moon};
use crate::sources::light;
use crate::star;
use crate::{Classify, Drawn, ENGINE_VERSION, Inputs, Request, SystemError, draw_with};

/// What one generation produced.
#[derive(Debug)]
pub struct Generated {
    /// The draw: star, family, placements. Its traced values hold ids of
    /// `trace`'s nodes.
    pub drawn: Drawn,
    /// The system's trace: the draw's nodes, then the planet model's. The
    /// star's keyframes freeze their own graphs from it ([`star_at`] works
    /// on a clone), so it holds none of their nodes.
    pub trace: Trace,
    /// One timeline per body: the star's, then one per placement in the
    /// draw's order (closest first), then one per moon (`Drawn::moons`,
    /// grouped by planet, closest first). A planet or a moon has one
    /// keyframe, at the present; the star's has one per marked date plus
    /// the present's (#1526). A keyframe's state holds ids of that keyframe's own graph.
    pub timelines: Vec<Timeline>,
}

/// The timelines of the system `inputs` asks for: the star's first, then
/// one per planet in the draw's order, then one per moon (grouped by
/// planet, closest first: #1296, #1297), each with one keyframe at
/// the present, the star's with one per marked date too. A planet's timeline carries its body seed.
///
/// # Errors
///
/// Those of the draw (an input out of range, a request it cannot place,
/// `BodyRequestNotDrawn` for a body request), of the planet model, and a
/// contract error if a state fails its keyframe's checks.
pub fn generate(inputs: &Inputs) -> Result<Vec<Timeline>, SystemError> {
    generate_with(inputs, Chain).map(|generated| generated.timelines)
}

/// [`generate`] with the draw's classifier injected, keeping the draw and
/// the trace. The classifier is called by the draw only; the planet model
/// runs once per placement, reusing the chain the classifier carried
/// ([`Chain`] carries it, #771; a plain closure does not, and the model
/// then runs the chain itself).
///
/// The timelines are stamped [`ENGINE_VERSION`] whatever `classify` is,
/// though only [`Chain`], or a classifier that delegates to it, gives what
/// that version promises: timelines made with another classifier (a
/// test's stand-in) must never reach a cache.
///
/// # Errors
///
/// As [`generate`], plus those of `classify`.
pub fn generate_with(inputs: &Inputs, classify: impl Classify) -> Result<Generated, SystemError> {
    let mut trace = Trace::new();
    let mut drawn = draw_with(inputs, &mut trace, classify)?;
    let (mut states, impacts): (Vec<_>, Vec<_>) = drawn
        .placements
        .iter()
        .map(|placement| model_with_moon(placement, &mut trace))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    // The moons read their modelled planets: the giants' regular moons
    // (#1296), a rocky planet's impact, debris and captured moons (#1297).
    let empty = BTreeMap::new();
    let asked = match &inputs.request {
        Request::System(request) => &request.archetypes,
        Request::Body(_) => &empty,
    };
    drawn.moons = moons::draw(&mut drawn, &mut states, &impacts, asked, &mut trace)?;
    for moon in &drawn.moons {
        states.push(model(moon, &mut trace)?);
    }
    // The escape census (crates/regression/tests/escape_census.rs) reads
    // its planets from `draw_with` and `model` alone: the moons must not
    // move a planet's orbit or radius (#1387); `the_reference_planets`
    // (crates/regression/tests/planets.rs) fails if they do (#1391).
    // Every keyframe after the last model call: each freezes the whole
    // trace's subgraph its state holds.
    let present = *drawn.age.value();
    // The star's: one per marked date (#1526), the present's from the draw.
    let dates = with_present(
        marked_dates(
            *drawn.star.mass.value(),
            *drawn.star.metallicity.value(),
            KEYFRAME_THRESHOLDS,
        )?,
        present,
    );
    let mut star_keyframes = Vec::with_capacity(dates.len());
    for date in dates {
        star_keyframes.push(if date.0.to_bits() == present.0.to_bits() {
            Keyframe::new(present, BodyState::Star(drawn.star.clone()), &trace)?
        } else {
            star_at(&drawn, &trace, date)?
        });
    }
    let mut timelines = Vec::with_capacity(1 + states.len());
    timelines.push(Timeline::new(
        drawn.designation,
        drawn.seed,
        ENGINE_VERSION,
        present,
        star_keyframes,
    )?);
    for (placement, state) in drawn.placements.iter().chain(&drawn.moons).zip(states) {
        timelines.push(Timeline::new(
            placement.designation,
            placement.seed,
            ENGINE_VERSION,
            present,
            vec![Keyframe::new(present, BodyState::Planet(state), &trace)?],
        )?);
    }
    Ok(Generated {
        drawn,
        trace,
        timelines,
    })
}

/// The keyframe of the planet `body` of the draw `drawn` at `date` instead
/// of the present (#1526), `trace` being the system's ([`Generated`]'s
/// two fields): the star at that date (`star::at`), the planet's trial
/// under its light (`Trial::at`) and the planet chain run once on it
/// (`planet::model_at`), on a copy of the trace. Nothing is
/// carried from another date, so a keyframe does not depend on which
/// others were asked before it.
///
/// # Errors
///
/// `SystemError::NotAPlanet` when `body` is not a planet of the draw (the
/// star, a moon: #1527), `SystemError::Stellar` for a date outside the
/// star's main sequence, and the planet model's.
pub fn planet_at(
    drawn: &Drawn,
    trace: &Trace,
    body: Designation,
    date: Gyr,
) -> Result<Keyframe, SystemError> {
    let placement = drawn
        .placements
        .iter()
        .find(|placement| placement.designation == body)
        .ok_or(SystemError::NotAPlanet { body })?;
    let mut trace = trace.clone();
    let star = star::at(&drawn.star, date, &mut trace)?;
    let light = light(&star)?;
    let dated = placement.trial.at(&star, &light, &mut trace)?;
    let state = model_at(placement, dated, &mut trace)?;
    Ok(Keyframe::new(date, BodyState::Planet(state), &trace)?)
}

/// The keyframe of the star of the draw `drawn` at `date` instead of the
/// present (#1526), `trace` being the system's: `star::at` on a copy of
/// the trace. It is the path the draw's keyframes take.
///
/// # Errors
///
/// `SystemError::Stellar` for a date outside the star's main sequence,
/// `SystemError::NotANumber` for a NaN date.
pub fn star_at(drawn: &Drawn, trace: &Trace, date: Gyr) -> Result<Keyframe, SystemError> {
    let mut trace = trace.clone();
    let star = star::at(&drawn.star, date, &mut trace)?;
    Ok(Keyframe::new(date, BodyState::Star(star.state), &trace)?)
}

#[cfg(test)]
mod tests {
    use timeline::Seed;

    use super::*;
    use crate::{BodyRequest, INPUTS_SCHEMA, Request};

    #[test]
    fn a_body_request_is_not_drawn() {
        let inputs = Inputs {
            schema: INPUTS_SCHEMA,
            seed: Seed::new(1),
            present: None,
            request: Request::Body(BodyRequest {
                host_mass: None,
                metallicity: None,
                archetype: None,
            }),
        };
        assert_eq!(generate(&inputs), Err(SystemError::BodyRequestNotDrawn));
    }
}
