//! What a planet's hydrogen-helium envelope loses to its stars' X-ray and
//! extreme-ultraviolet (XUV) light over its age, and the body that is
//! left: the energy-limited escape of Owen & Wu 2017 (eq. 19,
//! [`energy_limited_loss`]) with the Roche-lobe factor of Erkaev et al.
//! 2007 ([`roche`]) on the body the boil-off left
//! ([`super::boil_off`]), capped by the envelope. Ported from
//! `legacy-final:crates/mapgen/src/planet/escape.rs`
//! (`envelope_after_escape`).
//!
//! The loss is taken at the radius of the body the boil-off left, before
//! the loss: an upper bound, the planet shrinking as it thins (as in
//! legacy).

use super::MINI_NEPTUNE_MAX_MASS;
use super::codes;
use super::draws::Drawn;
use super::enveloped::Body;
use super::interior::{InteriorError, interior};
use crate::Trial;
use science::escape::{
    MIN_ENVELOPE, energy_limited_loss, roche_factor, roche_lobe_ratio, runs_away,
};
use science::units::{EarthMass, Fraction, Kilogram, Metre};
use timeline::{Code, NodeId, Trace, Traced};

/// A planet once the escape has taken its share of the envelope.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Escaped {
    /// The trial at the kept mass (`planet.mass.kept`), or the trial as
    /// given when nothing was lost.
    pub trial: Trial,
    /// The composition with the kept envelope fraction
    /// (`planet.envelope.kept-fraction`), or as given when nothing was
    /// lost. The water fraction (of the planet without its envelope)
    /// stays.
    pub drawn: Drawn,
    /// The body built again at the kept mass and envelope, or the body the
    /// boil-off left when nothing was lost.
    pub body: Body,
    /// The envelope lost (`planet.envelope.lost`); `None`, and no node
    /// recorded, when nothing was lost.
    pub lost: Option<Traced<Kilogram>>,
    /// Whether the planet is a remnant core (`planet.remnant-core`, study
    /// 69 § 3): a `Giant`, or a `MiniNeptune` of at least
    /// [`MINI_NEPTUNE_MAX_MASS`] (an ice giant), on the trial before the
    /// escape, which the escape left without an envelope. Recorded for
    /// every planet.
    pub remnant_core: Traced<bool>,
}

/// The Roche-lobe factor `K` ([`roche_factor`], Erkaev et al. 2007,
/// eq. 11) of a body of `radius` and `mass` on the orbit of `trial`, at
/// its semi-major axis round its host star (the primary of its sources,
/// the star whose mass sets its period), and the two nodes it derives from
/// besides the radius and the mass: the semi-major axis and the host's
/// mass. The other stars are left out: Erkaev's lobe is that of a planet
/// and one star (§ 2), and the system draw lights a planet by its host
/// alone. One code path for the escape and the steam
/// ([`super::water`]).
pub(crate) fn roche(trial: &Trial, radius: Metre, mass: Kilogram) -> (Fraction, [NodeId; 2]) {
    let (a, host) = (&trial.orbit.semi_major_axis, &trial.sources.primary().mass);
    let ratio = roche_lobe_ratio(
        Metre::from(*a.value()),
        mass,
        Kilogram::from(*host.value()),
        radius,
    );
    (roche_factor(ratio), [a.node(), host.node()])
}

/// The planet `trial` of composition `drawn` and `body` (the body the
/// boil-off left, [`super::boil_off::boiled_off`]) once its envelope
/// `f M` has lost [`energy_limited_loss`] at the body's radius and the
/// trial's mass, under the XUV fluence of all its stars, divided by the
/// body's Roche-lobe factor ([`roche`], `planet.envelope.roche-factor`,
/// recorded with the loss), capped to `[0, f M]` (all of it for a body
/// filling its Roche lobe):
///
/// - the kept mass is `M - lost`;
/// - a mini-Neptune keeps the fraction `(f M - lost) / (M - lost)`; under
///   [`MIN_ENVELOPE`] its envelope is gone: the fraction is 0 and the mass
///   `M - f M`, and the body is rebuilt rocky;
/// - a giant keeps `1 - Mz / M'`, from its drawn heavy mass `Mz` and the
///   kept mass `M'` (the same value, with its own cause), with the same
///   floor, tested on that very fraction;
/// - a giant the floor keeps but whose kept mass, at the radius before the
///   loss, is puffier than [`RUNAWAY_DENSITY`](science::escape::RUNAWAY_DENSITY)
///   under at least [`RUNAWAY_MIN_FLUX`](science::escape::RUNAWAY_MIN_FLUX)
///   runs away ([`runs_away`], Thorngren et al. 2023): it is stripped to
///   its heavy mass `Mz`, fraction 0, `planet.envelope.runaway` among the
///   causes of both.
///
/// The floor applies whatever the loss, as in legacy
/// (`envelope_after_escape`): a drawn envelope under [`MIN_ENVELOPE`] is
/// gone even when no XUV light reaches the planet. No loss is recorded
/// then (`lost` is `None`): the floor, not the escape, drops it, so the
/// kept mass and fraction derive from the trial's mass and the drawn
/// fraction alone; a zero-loss node would put the stars' light in the
/// cause of a value it did not change.
///
/// Without an envelope, or when nothing is lost from an envelope at or
/// above the floor, the body is returned as given and only the
/// remnant-core tag is recorded, false; otherwise [`interior`](super::interior::interior) builds the
/// body again.
///
/// # Errors
///
/// The errors of the trace and of [`interior`](super::interior::interior).
pub(crate) fn escaped(
    trial: &Trial,
    drawn: &Drawn,
    body: Body,
    trace: &mut Trace,
) -> Result<Escaped, InteriorError> {
    let (mass, f) = (trial.mass, drawn.envelope_fraction);
    let total = Kilogram::from(*mass.value());
    let envelope = total * f.value().get();
    let radius = body.bulk().radius;
    let (_, fluence) = trial.sources.band_total(|s| &s.xuv);
    let (k, orbit) = roche(trial, Metre::from(*radius.value()), total);
    let loss = energy_limited_loss(Metre::from(*radius.value()), total, fluence, k)
        .0
        .clamp(0.0, envelope.0);
    // The kept mass and fraction, computed once: the floor tests the
    // fraction recorded.
    let kept = EarthMass::from(Kilogram(total.0 - loss));
    let left = match drawn.heavy_mass {
        Some(heavy) => 1.0 - heavy.value().0 / kept.0,
        None => (envelope.0 - loss) / (total.0 - loss),
    };
    // A giant puffier than the runaway density once escaped loses its
    // whole envelope (Thorngren et al. 2023), at the radius before the
    // loss; tested only when the floor has not already dropped it.
    let runaway = drawn.heavy_mass.is_some()
        && loss > 0.0
        && left >= MIN_ENVELOPE
        && runs_away(
            Kilogram(total.0 - loss),
            Metre::from(*radius.value()),
            trial.sources.total_flux(),
        );
    let stripped = left < MIN_ENVELOPE || runaway;
    // An ice giant's or giant's envelope on the trial before the escape,
    // as `classify` splits them (study 69 § 3).
    let giant = match body {
        Body::Giant(_) => true,
        Body::MiniNeptune { .. } => mass.value().0 >= MINI_NEPTUNE_MAX_MASS,
        Body::Rocky(_) => false,
    };
    if envelope.0 == 0.0 || (loss == 0.0 && !stripped) {
        let remnant_core = trace.record(
            Code::of(codes::REMNANT_CORE),
            false,
            &[mass.node(), f.node()],
        )?;
        return Ok(Escaped {
            trial: trial.clone(),
            drawn: *drawn,
            body,
            lost: None,
            remnant_core,
        });
    }
    let lost = if loss > 0.0 {
        let mut roche_from: Vec<NodeId> = vec![radius.node(), mass.node()];
        roche_from.extend(orbit);
        let k = trace.record(Code::of(codes::ENVELOPE_ROCHE_FACTOR), k, &roche_from)?;
        let mut from: Vec<NodeId> = vec![radius.node(), mass.node(), k.node()];
        from.extend(trial.sources.iter().map(|s| s.xuv.fluence.node()));
        from.push(f.node());
        Some(trace.record(Code::of(codes::ENVELOPE_LOST), Kilogram(loss), &from)?)
    } else {
        None
    };
    // The floor's cause: the mass, the drawn fraction and the loss if any.
    let mut floored: Vec<NodeId> = vec![mass.node(), f.node()];
    floored.extend(lost.map(|l| l.node()));
    if runaway {
        let mut from: Vec<NodeId> = vec![mass.node(), radius.node()];
        from.extend(lost.map(|l| l.node()));
        from.extend(trial.sources.iter().map(|s| s.flux.node()));
        floored.push(
            trace
                .record(Code::of(codes::ENVELOPE_RUNAWAY), true, &from)?
                .node(),
        );
    }

    let kept_mass = match lost {
        Some(lost) if !stripped => trace.record(
            Code::of(codes::MASS_KEPT),
            kept,
            &[mass.node(), lost.node()],
        )?,
        _ => trace.record(
            Code::of(codes::MASS_KEPT),
            *mass.value() * (1.0 - f.value().get()),
            &floored,
        )?,
    };
    let kept_fraction = match (stripped, drawn.heavy_mass) {
        (true, _) => trace.record(
            Code::of(codes::ENVELOPE_KEPT_FRACTION),
            Fraction::new(0.0).expect("zero is a fraction"),
            &floored,
        )?,
        (false, Some(heavy)) => trace.record(
            Code::of(codes::ENVELOPE_KEPT_FRACTION),
            Fraction::try_from(left).map_err(InteriorError::NotAFraction)?,
            &[kept_mass.node(), heavy.node()],
        )?,
        (false, None) => trace.record(
            Code::of(codes::ENVELOPE_KEPT_FRACTION),
            Fraction::try_from(left).map_err(InteriorError::NotAFraction)?,
            &floored,
        )?,
    };
    let remnant_core = trace.record(
        Code::of(codes::REMNANT_CORE),
        stripped && giant,
        &[mass.node(), kept_fraction.node()],
    )?;
    let trial = Trial {
        mass: kept_mass,
        ..trial.clone()
    };
    let drawn = Drawn {
        envelope_fraction: kept_fraction,
        ..*drawn
    };
    let body = interior(&trial, &drawn, trace)?;
    Ok(Escaped {
        trial,
        drawn,
        body,
        lost,
        remnant_core,
    })
}
