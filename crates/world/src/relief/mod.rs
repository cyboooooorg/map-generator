//! The relief of a body: noise over the sphere, shaped by the spectrum of
//! the science crate, the plates whose boundaries raise and sink it, and
//! the continents, mountains and volcanoes built on them, and the impact
//! craters dug over them.

// Read by the regression crate behind the `testing` feature; private otherwise.
#[cfg(any(test, feature = "testing"))]
pub mod craters;
#[cfg(not(any(test, feature = "testing")))]
mod craters;
#[cfg(any(test, feature = "testing"))]
pub mod noise;
#[cfg(not(any(test, feature = "testing")))]
mod noise;
#[cfg(any(test, feature = "testing"))]
pub mod passes;
#[cfg(not(any(test, feature = "testing")))]
mod passes;
#[cfg(any(test, feature = "testing"))]
pub mod plates;
#[cfg(not(any(test, feature = "testing")))]
mod plates;

use crate::fields::{Field, Storage, Values};
use crate::grid::Grid;
use crate::stats::{area_mean, area_quantile};
use science::relief::spectrum::HEIGHT_RANGE;
use science::units::Fraction;
use std::error::Error;
use std::fmt;
use timeline::{PlanetState, Seed};

pub use noise::{Octaves, Spectrum};
pub use passes::{Forcing, continents, highlands, mountains, raise_orogens, volcanoes};
pub use plates::{PlateMap, PlateRelief};

/// Why a body's relief cannot be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReliefError {
    /// The body has no solid surface: the keyframe carries none.
    NoSurface,
    /// The body's radius is not positive: no cell has a size, no surface
    /// a heat flux.
    NoRadius,
}

impl fmt::Display for ReliefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReliefError::NoSurface => write!(f, "world.relief.no-surface"),
            ReliefError::NoRadius => write!(f, "world.relief.no-radius"),
        }
    }
}

impl Error for ReliefError {}

/// The code of the height field.
pub const HEIGHT: &str = "relief.height";

/// The code of the sea mask: 1 where the surface is under the sea, 0
/// elsewhere.
pub const SEA: &str = "relief.sea";

/// The fields the relief lays on the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Relief {
    /// [`HEIGHT`]: metres above the sea.
    pub height: Field,
    /// [`SEA`]: `u8`, categorical, stored exactly.
    pub sea: Field,
    /// Metres the volcanoes pass added to each cell's height, before the
    /// sea-level shift. Kept in memory for the surface layers: never
    /// stored in the world.
    pub cones: Vec<f32>,
}

/// The sea mask of `heights`, given above the sea: 1 where a cell is at
/// or under the sea, 0 elsewhere. A dry world (no liquid, or a share of
/// 0) has no sea cell, whatever its heights.
pub fn sea_mask(heights: &[f32], ocean_share: Option<Fraction>) -> Vec<u8> {
    let wet = ocean_share.is_some_and(|share| share.get() > 0.0);
    heights.iter().map(|&h| u8::from(wet && h <= 0.0)).collect()
}

/// The height of the sea: the quantile that leaves `ocean_share` of the
/// area below it, the area mean on a dry world (no liquid, or a share of
/// 0), the maximum for a share of 1.
pub fn sea_level(grid: &Grid, heights: &[f32], ocean_share: Option<Fraction>) -> f32 {
    match ocean_share.map(Fraction::get) {
        Some(share) if share > 0.0 => area_quantile(grid, heights, share),
        _ => area_mean(grid, heights),
    }
}

/// The height of every cell of `grid` above the sea, in metres, and the
/// sea mask cut from the same ocean share, of the body whose state is
/// `state` and whose seed is `seed`.
///
/// # Errors
///
/// [`ReliefError::NoSurface`] when the state has no solid surface.
pub fn generate(state: &PlanetState, seed: Seed, grid: &Grid) -> Result<Relief, ReliefError> {
    let forcing = Forcing::read(state)?;
    let (mut height, continental) = continents(grid, seed, &forcing);
    let (weight, arcs) = if forcing.plates {
        let plates = PlateMap::draw(grid, seed.derive("relief.plates"), &continental);
        let relief = plates.relief(grid, forcing.radius, forcing.gravity);
        for (h, add) in height.iter_mut().zip(&relief.height) {
            *h += add;
        }
        raise_orogens(
            grid,
            &mut height,
            &relief.orogeny,
            &relief.elevation,
            &continental,
            forcing.ocean_share,
        );
        (continental_only(&relief.orogeny, &continental), relief.arc)
    } else {
        (
            plateless_weight(grid, seed, &forcing, &continental),
            vec![0.0; grid.cell_count()],
        )
    };
    let ranges = mountains(grid, seed, &forcing, &weight);
    let cones = volcanoes(grid, seed, &forcing, &arcs);
    for ((h, m), c) in height.iter_mut().zip(&ranges).zip(&cones) {
        *h += m + c;
    }
    craters::craters(
        grid,
        seed.derive("relief.craters"),
        state,
        &mut height,
        forcing.ocean_share,
    );
    let level = sea_level(grid, &height, forcing.ocean_share);
    for h in &mut height {
        *h -= level;
    }
    let sea = Field {
        values: Values::U8(sea_mask(&height, forcing.ocean_share)),
        categorical: true,
        storage: Storage::Exact,
    };
    let range = HEIGHT_RANGE.0 as f32;
    let height = Field {
        values: Values::F32(height),
        categorical: false,
        storage: Storage::U16 {
            min: -range,
            max: range,
        },
    };
    Ok(Relief { height, sea, cones })
}

/// The mountains' weight of a world without plates: its [`highlands`].
/// With liquid they stand on the `continental` (thick) cells only, as on a
/// plate world: a range on the thin crust would lift lowland cells above
/// the dichotomy's line (#636). A dry world has no step between its
/// crusts, so its highlands ignore them.
pub(crate) fn plateless_weight(
    grid: &Grid,
    seed: Seed,
    forcing: &Forcing,
    continental: &[bool],
) -> Vec<f32> {
    let weight = highlands(grid, seed);
    if forcing.ocean_share.is_some() {
        continental_only(&weight, continental)
    } else {
        weight
    }
}

/// A mountains' weight (the orogeny of the plates, or the highlands of a
/// wet world without them, [`plateless_weight`]) kept on the
/// `continental` cells only, 0 elsewhere: the ridged mountains stand
/// [`science::relief::highlands::MOUNTAIN_RELIEF`] above a plateau, which
/// only continental crust has (the same rule as [`raise_orogens`]), so an
/// oceanic cell inside a collision's reach keeps its floor.
///
/// # Panics
///
/// Panics when `orogeny` and `continental` differ in length.
pub(crate) fn continental_only(orogeny: &[f32], continental: &[bool]) -> Vec<f32> {
    assert_eq!(orogeny.len(), continental.len(), "one crust per cell");
    orogeny
        .iter()
        .zip(continental)
        .map(|(&w, &thick)| if thick { w } else { 0.0 })
        .collect()
}

#[cfg(test)]
#[path = "generate_tests.rs"]
mod tests;
