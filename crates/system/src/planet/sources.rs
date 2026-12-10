//! What a planet receives from all its stars: each combined value is one
//! cause node, citing every star's (#1183). The laws are
//! `science::orbit`'s; one star's combined value is its own, bit for bit.

use super::codes;
use science::orbit::{combined_equilibrium, combined_light};
use science::units::{EarthFlux, JoulePerSquareMetre, Kelvin};
use timeline::{
    Code, ContractError, NodeId, NodeValueOf, StellarSource, StellarSources, Trace, Traced,
};

/// The bolometric flux under all the stars (`planet.bolometric-flux`).
pub(crate) fn flux(
    sources: &StellarSources,
    trace: &mut Trace,
) -> Result<Traced<EarthFlux>, ContractError> {
    combined(
        sources,
        codes::BOLOMETRIC_FLUX,
        |s| s.flux,
        combined_light,
        trace,
    )
}

/// The equilibrium temperature under all the stars
/// (`planet.equilibrium-temperature`).
pub(crate) fn equilibrium(
    sources: &StellarSources,
    trace: &mut Trace,
) -> Result<Traced<Kelvin>, ContractError> {
    combined(
        sources,
        codes::EQUILIBRIUM_TEMPERATURE,
        |s| s.equilibrium,
        combined_equilibrium,
        trace,
    )
}

/// The X-ray and extreme-ultraviolet fluence from all the stars
/// (`planet.xuv-fluence`).
pub(crate) fn xuv_fluence(
    sources: &StellarSources,
    trace: &mut Trace,
) -> Result<Traced<JoulePerSquareMetre>, ContractError> {
    combined(
        sources,
        codes::XUV_FLUENCE,
        |s| s.xuv.fluence,
        combined_light,
        trace,
    )
}

/// The Balmer-continuum fluence from all the stars
/// (`planet.balmer-fluence`).
pub(crate) fn balmer_fluence(
    sources: &StellarSources,
    trace: &mut Trace,
) -> Result<Traced<JoulePerSquareMetre>, ContractError> {
    combined(
        sources,
        codes::BALMER_FLUENCE,
        |s| s.balmer.fluence,
        combined_light,
        trace,
    )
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
