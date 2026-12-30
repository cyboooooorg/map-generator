//! The surface of the map: what lies on the ground and in the sea of
//! each cell, read from the keyframe's physical forcings. The map never
//! reads the kind of the central object.

mod basins;
mod biomes;
mod breach;
mod drainage;
mod erosion;
mod fields;
mod forcing;
mod hierarchy;
mod rock;

use std::error::Error;
use std::fmt;

use crate::climate::ClimateError;

pub(crate) use basins::{discharge_scale, lake_cells, lakes};
pub use biomes::{BIOME, BIOMES, biome_code, biome_from_code, biomes};
pub(crate) use drainage::{Around, fill};
pub use drainage::{Drainage, FREEMAN_EXPONENT};
pub use erosion::erodibility;
pub(crate) use erosion::{Water, erode, fit};
pub use fields::{
    DISCHARGE, LIQUID, LIQUIDS, Layers, MATERIAL, SNOW_SEASON, VEGETATION, layers, liquid_code,
    material_code,
};
pub(crate) use fields::{liquid, water};
pub use forcing::Forcing;
pub(crate) use forcing::{ice_crust, notes};
pub use hierarchy::Held;
pub(crate) use rock::rock;

/// Why the surface of a body cannot be laid on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceError {
    /// The body has no solid surface.
    NoSurface,
    /// The liquid is of a kind this engine does not know.
    UnknownLiquid,
    /// A terrain unit renewed in a way this engine does not know.
    UnknownRenewal,
    /// The climate the layers read failed.
    Climate(ClimateError),
    /// A land cell's step temperature is not finite.
    NotFinite {
        /// The cell.
        cell: usize,
        /// The season step.
        step: usize,
    },
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurfaceError::NoSurface => write!(f, "world.surface.no-surface"),
            SurfaceError::UnknownLiquid => write!(f, "world.surface.unknown-liquid"),
            SurfaceError::UnknownRenewal => write!(f, "world.surface.unknown-renewal"),
            SurfaceError::Climate(e) => e.fmt(f),
            SurfaceError::NotFinite { cell, step } => {
                write!(f, "world.surface.not-finite: cell={cell}, step={step}")
            }
        }
    }
}

impl Error for SurfaceError {}

impl From<ClimateError> for SurfaceError {
    fn from(e: ClimateError) -> Self {
        SurfaceError::Climate(e)
    }
}
