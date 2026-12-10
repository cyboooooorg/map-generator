//! A planet's impacts against the Moon's: the flux and crater size of
//! `science::impacts::rates`, from its star, its orbit and its bulk.
//! Ported from `legacy-final:crates/mapgen/src/impacts.rs` (`rates`)
//! without the system's impact factor (the belts are T8's: the impactors
//! are the Solar System's) and without the moons (T2).

use crate::planet::InteriorError;
use science::impacts::rates;
use science::units::Metre;
use timeline::{Bulk, Code, Impacts, Orbit, StellarSources, Trace};

/// The cause codes of the impacts.
mod codes {
    /// Impact flux per unit area on the surface against the Moon's
    /// (`science::impacts::rates`), among the Solar System's impactors, from
    /// the primary's mass, the semi-major axis, the surface gravity and the
    /// radius.
    pub(crate) const IMPACT_FLUX: &str = "planet.impacts.flux";
    /// Diameter of the crater an impactor digs on the surface against the
    /// Moon's (π-scaling, `science::impacts::rates`), from the same nodes as
    /// [`IMPACT_FLUX`].
    pub(crate) const IMPACT_CRATER_SCALE: &str = "planet.impacts.crater-scale";
}

/// The impacts on the surface of a planet of bulk `bulk` on the orbit
/// `orbit` around the stars `sources`, against the Moon's. The star is the
/// primary, whose mass sets the impactors' speed and the ice line their
/// belt sits at. Both values derive from the primary's mass, the
/// semi-major axis, the surface gravity and the radius.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn impacts(
    sources: &StellarSources,
    orbit: &Orbit,
    bulk: &Bulk,
    trace: &mut Trace,
) -> Result<Impacts, InteriorError> {
    let star = sources.primary().mass;
    let a = orbit.semi_major_axis;
    let (gravity, radius) = (bulk.surface_gravity, bulk.radius);
    let r = rates(
        *star.value(),
        *a.value(),
        *gravity.value(),
        Metre::from(*radius.value()),
    );
    let from = [star.node(), a.node(), gravity.node(), radius.node()];
    Ok(Impacts {
        flux: trace.record(Code::of(codes::IMPACT_FLUX), r.flux, &from)?,
        crater_scale: trace.record(Code::of(codes::IMPACT_CRATER_SCALE), r.crater_scale, &from)?,
    })
}
