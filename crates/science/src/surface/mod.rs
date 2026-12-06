//! The surface of a planet: what condenses on it, what covers it and how
//! bright its ground is.
//!
//! Ported from `legacy-final` (`planet/albedo.rs`, `cover` and the ground
//! of `shortwave_budget`) with the values of study
//! [24](https://github.com/cyboooooorg/map-generator/wiki/24-surface-cover-audit);
//! see `docs/science/planet-atmospheres.md`, "Climate and surface
//! liquid". The laws take a temperature, a water inventory and a radius,
//! and no solver.
//!
//! The map's surface layers (`snowpack`, `evaporation`, `vegetation`,
//! `basin`, `material`) are not ported: they follow study
//! [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers);
//! see `docs/science/surface-layers.md`.

mod basin;
mod condense;
mod cover;
mod evaporation;
mod liquids;
mod material;
mod snowpack;
mod sublimation;
mod vegetation;

pub use basin::*;
pub use condense::*;
pub use cover::*;
pub use evaporation::*;
pub use liquids::*;
pub use material::*;
pub use snowpack::*;
pub use sublimation::*;
pub use vegetation::*;
