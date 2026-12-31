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
//! see `docs/science/surface-layers.md`. The runoff (`runoff`) follows
//! `docs/science/rivers-and-lakes.md`, the erosion (`erosion`)
//! `docs/science/erosion.md`.

mod basin;
mod condense;
mod cover;
mod erosion;
mod evaporation;
mod icy_albedo;
mod liquids;
mod material;
mod runoff;
mod snowpack;
mod sublimation;
mod vegetation;

pub use basin::lake_area;
pub use condense::{Condensed, cold_trapped, condensables, condense, condensed_air};
pub use cover::{
    Cover, FALLOUT_ALBEDO, ICE_ALBEDO, ICE_COVERED_TEMPERATURE, ICE_FREE_TEMPERATURE,
    ICE_LINE_TEMPERATURE, Ice, N2_ICE_EMISSIVITY, RELATIVE_HUMIDITY, Sea, cover, frost_emissivity,
    ground_albedo, ice_reach, ocean_fraction, surface_vapour,
};
pub use erosion::{
    DEPOSITION, DISCHARGE_EXPONENT, EARTH_RATE, RESPONSE_YEARS, SLOPE_EXPONENT, deposition,
    detachment, gravity_factor,
};
pub use evaporation::{Edge, potential_mm};
pub use icy_albedo::icy_albedo;
pub use liquids::{
    LAVA_TEMPERATURE, Liquid, PHASE_BAND, frost, hydrocarbon_freezes, liquid, melting,
    methane_freezes, methane_sea_vapour, sea_freezes, substellar_temperature,
};
pub use material::{Material, YOUNG_LAVA};
pub use runoff::{FU_OMEGA, runoff_mm};
pub use snowpack::{MELT_RATE, SnowStep, SnowYear, snow_year};
pub use sublimation::Sublimation;
pub use vegetation::{COLD_POINTS, summer_warmth, vegetation_cover};
