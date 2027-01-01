//! A surface's impacts against the Moon's: the flux and crater size of
//! `science::impacts::rates`, from its star, its orbit and its bulk, and
//! for a moon from its planet's mass and its distance to it (#977).
//! Ported from `legacy-final:crates/mapgen/src/impacts.rs` (`rates`,
//! `giant_moon_flux`) without the system's impact factor (the belts are
//! T8's: the impactors are the Solar System's).

use crate::placement::Trial;
use crate::planet::InteriorError;
use science::escape::escape_velocity;
use science::impacts::rates;
use science::units::{Kilogram, Metre, MetrePerSecond};
use timeline::{Bulk, Code, Impacts, Trace};

/// The cause codes of the impacts.
mod codes {
    /// Impact flux per unit area on the surface against the Moon's
    /// (`science::impacts::rates`), among the Solar System's impactors, from
    /// the primary's mass, the semi-major axis, the surface gravity and the
    /// radius; for a moon, from its planet's mass and its distance to it
    /// too.
    pub(crate) const IMPACT_FLUX: &str = "planet.impacts.flux";
    /// Diameter of the crater an impactor digs on the surface against the
    /// Moon's (π-scaling, `science::impacts::rates`), from the same nodes as
    /// [`IMPACT_FLUX`].
    pub(crate) const IMPACT_CRATER_SCALE: &str = "planet.impacts.crater-scale";
}

/// The impacts on the surface of the body of `trial`, of bulk `bulk`,
/// against the Moon's. The star is the primary, whose mass sets the
/// impactors' speed and the ice line their belt sits at. A moon is struck
/// on its planet's orbit, focused by its planet's gravity at its distance.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn impacts(
    trial: &Trial,
    bulk: &Bulk,
    trace: &mut Trace,
) -> Result<Impacts, InteriorError> {
    let star = trial.sources.primary().mass;
    let a = trial.star_orbit().semi_major_axis;
    let (gravity, radius) = (bulk.surface_gravity, bulk.radius);
    let mut from = vec![star.node(), a.node(), gravity.node(), radius.node()];
    let host_escape = if trial.heliocentric.is_some() {
        let (host, axis) = (trial.host_mass, trial.orbit.semi_major_axis);
        from.extend([host.node(), axis.node()]);
        escape_velocity(Kilogram::from(*host.value()), Metre::from(*axis.value()))
    } else {
        MetrePerSecond(0.0)
    };
    let r = rates(
        *star.value(),
        *a.value(),
        *gravity.value(),
        Metre::from(*radius.value()),
        host_escape,
    );
    Ok(Impacts {
        flux: trace.record(Code::of(codes::IMPACT_FLUX), r.flux, &from)?,
        crater_scale: trace.record(Code::of(codes::IMPACT_CRATER_SCALE), r.crater_scale, &from)?,
    })
}
