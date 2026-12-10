//! What a planet receives from all its stars: each combined value is one
//! cause node, citing every star's, recorded once per trial when its
//! sources are set (#1183). The laws are `science::orbit`'s; one star's
//! combined value is its own, bit for bit.

use super::codes;
use science::orbit::{combined_equilibrium, combined_light};
use science::units::{EarthFlux, JoulePerSquareMetre, Kelvin};
use timeline::{
    Code, ContractError, NodeId, NodeValueOf, StellarSource, StellarSources, Trace, Traced,
};

/// The light of all a trial's stars, each value one node citing every
/// star's: what the planet chain reads instead of summing the stars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Received {
    /// The bolometric flux (`planet.bolometric-flux`).
    pub flux: Traced<EarthFlux>,
    /// The equilibrium temperature (`planet.equilibrium-temperature`).
    pub equilibrium: Traced<Kelvin>,
    /// The X-ray and extreme-ultraviolet fluence (`planet.xuv-fluence`).
    pub xuv_fluence: Traced<JoulePerSquareMetre>,
    /// The Balmer-continuum fluence (`planet.balmer-fluence`).
    pub balmer_fluence: Traced<JoulePerSquareMetre>,
}

impl Received {
    /// Records the four combined values of `sources` in `trace`.
    ///
    /// # Errors
    ///
    /// The trace's, when a star's node is not in it.
    pub fn of(sources: &StellarSources, trace: &mut Trace) -> Result<Received, ContractError> {
        Ok(Received {
            flux: combined(
                sources,
                codes::BOLOMETRIC_FLUX,
                |s| s.flux,
                combined_light,
                trace,
            )?,
            equilibrium: combined(
                sources,
                codes::EQUILIBRIUM_TEMPERATURE,
                |s| s.equilibrium,
                combined_equilibrium,
                trace,
            )?,
            xuv_fluence: combined(
                sources,
                codes::XUV_FLUENCE,
                |s| s.xuv.fluence,
                combined_light,
                trace,
            )?,
            balmer_fluence: combined(
                sources,
                codes::BALMER_FLUENCE,
                |s| s.balmer.fluence,
                combined_light,
                trace,
            )?,
        })
    }
}

/// Records `law` over every star's `each` as one node `code`.
fn combined<T: NodeValueOf + Copy>(
    sources: &StellarSources,
    code: &'static str,
    each: impl Fn(&StellarSource) -> Traced<T>,
    law: impl Fn(T, &[T]) -> T,
    trace: &mut Trace,
) -> Result<Traced<T>, ContractError> {
    let first = *each(sources.primary()).value();
    let rest: Vec<T> = sources.iter().skip(1).map(|s| *each(s).value()).collect();
    let from: Vec<NodeId> = sources.iter().map(|s| each(s).node()).collect();
    trace.record(Code::of(code), law(first, &rest), &from)
}
