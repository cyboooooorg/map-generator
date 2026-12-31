//! The internal heat of a planet: radiogenic, secular and tidal power,
//! each recorded with the nodes it comes from.

use super::classify::ICY_MIN_WATER;
use super::codes;
use super::enveloped::Body;
use super::interior::Water;
use super::interior::{Interior, InteriorError};
use crate::Trial;
use crate::moons::RESONANT_RATIO;
use science::constants::ASTRONOMICAL_UNIT;
use science::heat::{Rock, TidalKind, enveloped, k2_over_q, radiogenic, secular, tidal};
use science::tides::{circularisation_time, damped_eccentricity};
use science::units::{Dex, EarthMass, Fraction, Kilogram, Metre, Second, Watt, Year};
use timeline::{Code, Heat, NodeId, Trace, Traced, WindProfile};

/// Calibration: least share of the mass in hydrogen and helium that makes
/// a body respond to tides as an enveloped one, 0.001. Searched: a
/// published threshold; none found (study `heat-and-composition.md`
/// section A4). From legacy: from 0.1 % the envelope lifts a 5 Earth-mass
/// core by about 0.15 Earth radii (Lopez & Fortney 2014, ApJ 792, 1).
pub(crate) const ENVELOPED_MIN_ENVELOPE: f64 = 1e-3;

/// The kind of body that sets its tidal response: enveloped from
/// [`ENVELOPED_MIN_ENVELOPE`], whatever its water; otherwise icy from
/// [`ICY_MIN_WATER`]; otherwise rocky.
pub(crate) fn tidal_kind(envelope_fraction: f64, water_fraction: f64) -> TidalKind {
    if envelope_fraction >= ENVELOPED_MIN_ENVELOPE {
        TidalKind::Enveloped
    } else if water_fraction >= ICY_MIN_WATER {
        TidalKind::Icy
    } else {
        TidalKind::Rocky
    }
}

/// The tidal kind of `body` with the envelope fraction `envelope`
/// ([`tidal_kind`]): a water beyond the laws is not part of the condensed
/// planet that responds to the tide, so it does not make the body icy.
pub(crate) fn body_tidal_kind(body: &Body, envelope: f64) -> TidalKind {
    let water = match body {
        Body::Rocky(interior) | Body::MiniNeptune { core: interior, .. } => match interior.water {
            Water::BeyondLaw { .. } => 0.0,
            _ => interior.composition.water_fraction.value().get(),
        },
        Body::Giant(_) => 0.0,
    };
    tidal_kind(envelope, water)
}

/// Definition: a giant's radiogenic power, 0 W: the internal luminosity
/// of the Fortney et al. 2007 tables, its secular heat, already includes
/// whatever its interior radiates, and the helium rain added to it is the
/// rest.
const GIANT_RADIOGENIC: Watt = Watt(0.0);

/// Calibration: the heat of a planet that takes after Uranus over
/// Mordasini 2020's law, 0.30: 0.078 W/m² (Wang et al. 2025,
/// arXiv:2502.20722) over the 0.262 the law gives the real Uranus (a core
/// of 12.1 M⊕ under 2.5, Linder et al. 2019). Models make Uranus too bright
/// and no law says when a planet is so cold; that it goes with Uranus's
/// winds is a choice (Wiki study 120 § 4, choices 3 and 4, the user's of
/// 2026-12-31; `docs/science/gas-giant-bands.md`).
const URANUS_HEAT_SHARE: f64 = 0.30;

/// The eccentricity the tides leave a giant's drawn moon at the age of
/// `trial` ([`damped_eccentricity`], #1520): its drawn one damped, on the
/// `body` it is and the response its heat takes ([`body_tidal_kind`]),
/// to 0, or, for the inner moon of a 2:1 pair, to the eccentricity whose
/// tide is the pair's heat ([`Trial::resonance`]), larger or smaller than
/// the drawn one, so that its orbit and its heat agree (below the cap; a
/// second steam loss keeps the first one's orbit and heat).
///
/// `None` for the others, which keep theirs: a planet, a rocky planet's
/// moon (a small rigid body, far stiffer than these `k2/Q`), an asked moon
/// (its archetype gives its orbit) and a round orbit.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn eccentricity_left(
    trial: &Trial,
    body: &Body,
    envelope: &Traced<Fraction>,
    trace: &mut Trace,
) -> Result<Option<Traced<Fraction>>, InteriorError> {
    let orbit = &trial.orbit;
    let drawn = orbit.eccentricity.value().get();
    // Every giant's moon, and no other body, is chondritic (#1354).
    if trial.chondritic.is_none() || trial.archetype.is_some() || drawn <= 0.0 {
        return Ok(None);
    }
    let bulk = body.bulk();
    let host = Kilogram::from(*trial.host_mass.value());
    let radius = Metre::from(*bulk.radius.value());
    let axis = Metre(orbit.semi_major_axis.value().0 * ASTRONOMICAL_UNIT.0);
    let k2_over_q = k2_over_q(body_tidal_kind(body, envelope.value().get()));
    let forced = trial.resonance.as_ref().map_or(0.0, |pair| {
        // The tide goes as e²: `tidal` at e = 1 is its coefficient.
        let coefficient = tidal(host, radius, axis, 1.0, k2_over_q);
        // Definition: at most the eccentricity at which the moon reaches
        // its partner's orbit, 2^(2/3) times its axis.
        (pair.value().0 / coefficient.0)
            .sqrt()
            .min(RESONANT_RATIO.powf(2.0 / 3.0) - 1.0)
    });
    let left = damped_eccentricity(
        drawn,
        forced,
        circularisation_time(
            host,
            Kilogram::from(*bulk.mass.value()),
            radius,
            axis,
            k2_over_q,
        ),
        Second::from(Year::from(*trial.age.value())),
    );
    let mut from = vec![
        orbit.eccentricity.node(),
        trial.age.node(),
        trial.host_mass.node(),
        bulk.mass.node(),
        bulk.radius.node(),
        orbit.semi_major_axis.node(),
        envelope.node(),
    ];
    if let Body::Rocky(interior) | Body::MiniNeptune { core: interior, .. } = body {
        from.push(interior.composition.water_fraction.node());
    }
    from.extend(trial.resonance.as_ref().map(Traced::node));
    let left = Fraction::new(left).expect("an eccentricity between the drawn and the forced one");
    Ok(Some(trace.record(
        Code::of(codes::ECCENTRICITY_DAMPED),
        left,
        &from,
    )?))
}

/// The heat sources of the planet at the age of the trial.
///
/// - A rocky planet: radiogenic and secular power of the interior's mantle
///   (its recorded mass node, which holds a dry planet's water).
/// - A mini-Neptune: its core's radiogenic power, and as the secular one
///   the rest of the whole planet's heat ([`science::heat::enveloped`],
///   times [`URANUS_HEAT_SHARE`] for one that takes after Uranus), at least
///   its core's own.
/// - A giant: its internal luminosity (`GiantRecord`) as the secular power, no
///   radiogenic power apart ([`GIANT_RADIOGENIC`]).
///
/// The tide comes from the primary star on the trial's orbit, with a
/// response set by the composition and the envelope, on the radius of the
/// whole planet. A moon in a 2:1 pair records the larger of that tide and
/// the pair's equilibrium heat ([`Trial::resonance`]), the resonance node
/// among its sources then.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn heat(
    trial: &Trial,
    body: &Body,
    abundance: &Traced<Dex>,
    envelope: &Traced<Fraction>,
    trace: &mut Trace,
) -> Result<Heat, InteriorError> {
    let radius = body.bulk().radius;
    let (radiogenic_power, secular_power, water) = match body {
        Body::Rocky(interior) => {
            let radiogenic = condensed_radiogenic(trial, interior, abundance, trace)?;
            let (power, from) = condensed_secular(trial, interior);
            let secular = trace.record(Code::of(codes::HEAT_SECULAR), power, &from)?;
            let water = interior.composition.water_fraction;
            (radiogenic, secular, Some(water.node()))
        }
        Body::MiniNeptune {
            core: interior,
            envelope,
            ..
        } => {
            let radiogenic = condensed_radiogenic(trial, interior, abundance, trace)?;
            let (core, mut from) = condensed_secular(trial, interior);
            let whole = enveloped(
                *envelope.mass_without.value(),
                EarthMass::from(*envelope.mass.value()),
                *trial.age.value(),
            );
            let share = if *envelope.profile.value() == WindProfile::Uranus {
                URANUS_HEAT_SHARE
            } else {
                1.0
            };
            let secular = Watt((whole.0 * share - radiogenic.value().0).max(core.0));
            from.extend([
                envelope.mass_without.node(),
                envelope.mass.node(),
                envelope.profile.node(),
                radiogenic.node(),
            ]);
            let secular = trace.record(Code::of(codes::HEAT_SECULAR), secular, &from)?;
            let water = interior.composition.water_fraction;
            (radiogenic, secular, Some(water.node()))
        }
        Body::Giant(record) => {
            let luminosity = record.luminosity;
            let radiogenic = trace.record(
                Code::of(codes::HEAT_RADIOGENIC),
                GIANT_RADIOGENIC,
                &[luminosity.node()],
            )?;
            let secular = trace.record(
                Code::of(codes::HEAT_SECULAR),
                *luminosity.value(),
                &[luminosity.node()],
            )?;
            (radiogenic, secular, None)
        }
    };

    let primary = trial.host_mass;
    let orbit = &trial.orbit;
    let kind = body_tidal_kind(body, envelope.value().get());
    let mut from = vec![
        primary.node(),
        radius.node(),
        orbit.semi_major_axis.node(),
        orbit.eccentricity.node(),
    ];
    from.extend(water);
    from.push(envelope.node());
    let own = tidal(
        Kilogram::from(*primary.value()),
        Metre::from(*radius.value()),
        Metre(orbit.semi_major_axis.value().0 * ASTRONOMICAL_UNIT.0),
        orbit.eccentricity.value().get(),
        k2_over_q(kind),
    );
    let power = match &trial.resonance {
        Some(pair) => {
            from.push(pair.node());
            Watt(own.0.max(pair.value().0))
        }
        None => own,
    };
    let tidal_power = trace.record(Code::of(codes::HEAT_TIDAL), power, &from)?;
    Ok(Heat {
        radiogenic: radiogenic_power,
        tidal: tidal_power,
        secular: secular_power,
    })
}

/// The rock whose uranium, thorium and potassium make the heat and the
/// argon of `interior`, the mass they are counted per and the nodes that
/// mass comes from: a chondritic moon's (`trial.chondritic`, #1354) core
/// and mantle together, whose abundances are per kilogram of rock and
/// iron; otherwise Earth's silicate, the mantle alone.
pub(super) fn radioactive_rock(
    trial: &Trial,
    interior: &Interior,
) -> (Rock, Kilogram, Vec<NodeId>) {
    match &trial.chondritic {
        Some(mark) => (
            Rock::Chondritic,
            Kilogram(interior.core_mass.value().0 + interior.mantle_mass.value().0),
            vec![
                interior.core_mass.node(),
                interior.mantle_mass.node(),
                mark.node(),
            ],
        ),
        None => (
            Rock::EarthSilicate,
            *interior.mantle_mass.value(),
            vec![interior.mantle_mass.node()],
        ),
    }
}

/// The radiogenic power of a condensed interior, from its rock
/// ([`radioactive_rock`]) at the age of the trial.
fn condensed_radiogenic(
    trial: &Trial,
    interior: &Interior,
    abundance: &Traced<Dex>,
    trace: &mut Trace,
) -> Result<Traced<Watt>, InteriorError> {
    let age = trial.age;
    let (rock, rock_mass, mut from) = radioactive_rock(trial, interior);
    from.extend([abundance.node(), age.node()]);
    Ok(trace.record(
        Code::of(codes::HEAT_RADIOGENIC),
        radiogenic(
            rock,
            rock_mass,
            10f64.powf(abundance.value().0),
            *age.value(),
        ),
        &from,
    )?)
}

/// The secular power of a condensed interior, from its mantle at the age
/// of the trial, and the nodes it comes from.
fn condensed_secular(trial: &Trial, interior: &Interior) -> (Watt, Vec<NodeId>) {
    let (silicate, age) = (interior.mantle_mass, trial.age);
    (
        secular(*silicate.value(), *age.value()),
        vec![silicate.node(), age.node()],
    )
}
