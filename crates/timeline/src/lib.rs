//! The published contract between the system engine and the map
//! generator: per body, its keyframes (the full state at a date, with
//! its cause trees) and the present date; no dated events yet.
//!
//! Data types with validation; the only behaviour is seed derivation
//! and freezing a keyframe's causes. A keyframe carries physical
//! forcings and states, never the kind of the central object.

mod cause;
mod designation;
mod error;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
mod interior;
mod keyframe;
mod macros;
mod planet;
mod seed;
mod sources;
mod star;

pub use cause::{
    CauseGraph, Code, Node, NodeId, NodeValue, NodeValueOf, Origin, Provenance, Trace, Traced,
    TracedFields,
};
pub use designation::{BodyPath, Designation, MAX_MOONS, SystemNumber, planet_letters};
pub use error::ContractError;
pub use interior::{
    InteriorProfile, Layer, LayerPhase, Material, MatterState, RadialSample, RadialSamples,
    Transport,
};
pub use keyframe::{BodyState, EngineVersion, Keyframe, Timeline, WorldEngine};
pub use planet::{
    Atmosphere, Biosphere, Bulk, ClimateState, Composition, Core, CoreState, Gas, GlobalClimate,
    Heat, Hemisphere, IceEdge, IceShell, Impacts, LiquidKind, Orbit, PRECIPITATION_MARGIN,
    PlanetClass, PlanetState, Renewal, SEASON_STEPS, SeasonalProfile, Spin, SpinState,
    StormProfile, Storms, Surface, SurfaceLiquid, TargetOutcome, TectonicRegime, Terrain,
    TerrainUnit, Water, WindProfile, ZONAL_BANDS, ZonalClimate, ZonalWater,
};
pub use seed::{Seed, fnv1a64};
pub use sources::{BandLight, StellarSource, StellarSources};
pub use star::{StarPhase, StarState};

#[cfg(test)]
#[path = "planet_tests.rs"]
mod planet_tests;
