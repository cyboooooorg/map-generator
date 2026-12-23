//! The internal heat of a planet: radiogenic, secular and tidal power,
//! each recorded with the nodes it comes from.

use super::classify::ICY_MIN_WATER;
use super::codes;
use super::enveloped::Body;
use super::interior::Water;
use super::interior::{Interior, InteriorError};
use crate::Trial;
use science::constants::ASTRONOMICAL_UNIT;
use science::heat::{Rock, TidalKind, k2_over_q, radiogenic, secular, tidal};
use science::units::{Dex, Fraction, Kilogram, Metre, Watt};
use timeline::{Code, Heat, NodeId, Trace, Traced};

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
/// whatever its interior radiates (one model for the radius and the heat).
const GIANT_RADIOGENIC: Watt = Watt(0.0);

/// The heat sources of the planet at the age of the trial.
///
/// - A rocky planet, and a mini-Neptune's core: radiogenic and secular
///   power of the interior's mantle (its recorded mass node, which holds a
///   dry planet's water).
/// - A giant: the tables' internal luminosity as the secular power, no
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
        Body::Rocky(interior) | Body::MiniNeptune { core: interior, .. } => {
            let (radiogenic, secular) = condensed(trial, interior, abundance, trace)?;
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

/// The radiogenic and secular power of a condensed interior, from its
/// rock ([`radioactive_rock`]) and its mantle (secular) at the age of the
/// trial.
fn condensed(
    trial: &Trial,
    interior: &Interior,
    abundance: &Traced<Dex>,
    trace: &mut Trace,
) -> Result<(Traced<Watt>, Traced<Watt>), InteriorError> {
    let silicate = interior.mantle_mass;
    let age = trial.age;
    let (rock, rock_mass, mut from) = radioactive_rock(trial, interior);
    from.extend([abundance.node(), age.node()]);
    let radiogenic_power = trace.record(
        Code::of(codes::HEAT_RADIOGENIC),
        radiogenic(
            rock,
            rock_mass,
            10f64.powf(abundance.value().0),
            *age.value(),
        ),
        &from,
    )?;
    let secular_power = trace.record(
        Code::of(codes::HEAT_SECULAR),
        secular(*silicate.value(), *age.value()),
        &[silicate.node(), age.node()],
    )?;
    Ok((radiogenic_power, secular_power))
}
