//! The stars lighting a planet: one entry per star, the primary first.

use crate::{ContractError, NodeId, Traced, TracedFields};
use science::units::{
    EarthFlux, JoulePerSquareMetre, Kelvin, SolarLuminosity, SolarMass, WattPerSquareMetre,
};
use serde::{Deserialize, Serialize};

/// One star as a planet sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StellarSource {
    /// Orbit-mean bolometric flux, eccentricity factor applied.
    pub flux: Traced<EarthFlux>,
    /// Equilibrium temperature from this star alone, at Earth's Bond
    /// albedo 0.3 (255 K at one Earth flux), eccentricity factor applied.
    pub equilibrium: Traced<Kelvin>,
    /// Effective temperature of the star.
    pub effective_temperature: Traced<Kelvin>,
    /// Mass of the star.
    pub mass: Traced<SolarMass>,
    /// Luminosity of the star.
    pub luminosity: Traced<SolarLuminosity>,
    /// X-ray and extreme-ultraviolet light, 1 to 1180 Å
    /// (`science::xuv::XUV`): zero from a star without a corona.
    pub xuv: BandLight,
    /// H I Lyman α line, 1216 Å (`science::xuv::LYMAN_ALPHA`).
    pub lyman_alpha: BandLight,
    /// Balmer continuum, 912 to 3646 Å (`science::xuv::History::balmer`):
    /// zero from a star with a corona, the two never overlapping in time.
    pub balmer: BandLight,
}

/// What a planet receives from one star in one band of its high-energy
/// light (`science::xuv::History::exposure`), at the same eccentricity
/// factor as the bolometric flux.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BandLight {
    /// Present orbit-mean flux.
    pub flux: Traced<WattPerSquareMetre>,
    /// Energy per unit area received from the star's birth to the
    /// present, the orbit taken as it is today.
    pub fluence: Traced<JoulePerSquareMetre>,
}

impl TracedFields for BandLight {
    fn for_each_node(&mut self, f: &mut dyn FnMut(&mut NodeId)) {
        self.flux.for_each_node(f);
        self.fluence.for_each_node(f);
    }
}

impl TracedFields for StellarSource {
    fn for_each_node(&mut self, f: &mut dyn FnMut(&mut NodeId)) {
        self.flux.for_each_node(f);
        self.equilibrium.for_each_node(f);
        self.effective_temperature.for_each_node(f);
        self.mass.for_each_node(f);
        self.luminosity.for_each_node(f);
        self.xuv.for_each_node(f);
        self.lyman_alpha.for_each_node(f);
        self.balmer.for_each_node(f);
    }
}

/// One to three stars, the primary first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<StellarSource>")]
pub struct StellarSources(Vec<StellarSource>);

impl TryFrom<Vec<StellarSource>> for StellarSources {
    type Error = ContractError;

    fn try_from(list: Vec<StellarSource>) -> Result<Self, Self::Error> {
        StellarSources::new(list)
    }
}

impl StellarSources {
    /// The sources of a planet: one to three, else `NoSource` or
    /// `TooManySources`, with masses in non-increasing order (primary
    /// first), else `SourcesNotOrdered`.
    pub fn new(list: Vec<StellarSource>) -> Result<Self, ContractError> {
        match list.len() {
            0 => return Err(ContractError::NoSource),
            1..=3 => {}
            n => return Err(ContractError::TooManySources(n)),
        }
        if list
            .windows(2)
            .any(|pair| pair[0].mass.value().0 < pair[1].mass.value().0)
        {
            return Err(ContractError::SourcesNotOrdered);
        }
        Ok(StellarSources(list))
    }

    /// The first star.
    pub fn primary(&self) -> &StellarSource {
        &self.0[0]
    }

    /// The stars, primary first.
    pub fn iter(&self) -> std::slice::Iter<'_, StellarSource> {
        self.0.iter()
    }

    /// The number of stars, 1 to 3.
    // Never empty by construction, so no `is_empty`.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl TracedFields for StellarSources {
    fn for_each_node(&mut self, f: &mut dyn FnMut(&mut NodeId)) {
        self.0.for_each_node(f);
    }
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
