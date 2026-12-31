//! Laws of physics and typed units, shared by both engines.
//!
//! Functions take and return typed quantities. Nothing here knows a body,
//! a system, a seed or an identifier, and nothing draws at random: those
//! belong to the engines. Every constant cites its source (see the crate
//! README).

pub mod balance;
pub mod biome;
pub mod classes;
pub mod constants;
pub mod craters;
pub mod dynamo;
pub mod energy_balance;
pub mod envelope;
pub mod eos;
#[doc(hidden)]
pub mod error_codes;
pub mod escape;
pub mod giant_clouds;
pub mod giant_storms;
pub mod giant_winds;
pub mod giants;
pub mod habitable;
pub mod heat;
pub mod hydrogen;
pub mod ice;
pub mod impacts;
pub mod koppen;
pub mod life;
pub mod life_gases;
pub mod numeric;
pub mod orbit;
pub mod outgassing;
pub mod photochemistry;
pub mod plasma_loss;
pub mod radiation;
pub mod relief;
pub mod steam;
pub mod stellar;
pub mod structure;
pub mod surface;
pub mod surface_age;
pub mod tectonics;
pub mod tides;
pub mod transport;
pub mod units;
pub mod volatiles;
pub mod water;
pub mod xuv;

#[cfg(test)]
mod error_codes_tests;
