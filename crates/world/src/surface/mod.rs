//! The surface of the map: what lies on the ground and in the sea of
//! each cell, read from the keyframe's physical forcings. The map never
//! reads the kind of the central object.

mod basins;
mod fields;
mod forcing;
mod rock;

use std::error::Error;
use std::fmt;

use crate::climate::ClimateError;

pub use basins::{Basin, basins, salt};
pub use fields::{
    LIQUID, LIQUIDS, Layers, MATERIAL, SNOW_SEASON, VEGETATION, layers, liquid, liquid_code,
};
pub use forcing::{Forcing, notes};
pub use rock::rock;

/// Why the surface of a body cannot be laid on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceError {
    /// The body has no solid surface.
    NoSurface,
    /// A water cycle without plants: a note, the layers still hold.
    NoPlants,
    /// A water cycle with no sea for its rivers to reach: a note.
    NoOutlet,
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
    /// A land cell's step is past `e_s = p_s` under the triple-point
    /// pressure: water has no boiling edge there, so the potential
    /// evaporation has no value.
    NoEvaporationEdge {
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
            SurfaceError::NoPlants => write!(f, "world.surface.no-plants"),
            SurfaceError::NoOutlet => write!(f, "world.surface.no-outlet"),
            SurfaceError::UnknownLiquid => write!(f, "world.surface.unknown-liquid"),
            SurfaceError::UnknownRenewal => write!(f, "world.surface.unknown-renewal"),
            SurfaceError::Climate(e) => e.fmt(f),
            SurfaceError::NotFinite { cell, step } => {
                write!(f, "world.surface.not-finite: cell={cell}, step={step}")
            }
            SurfaceError::NoEvaporationEdge { cell, step } => {
                write!(
                    f,
                    "world.surface.no-evaporation-edge: cell={cell}, step={step}"
                )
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
