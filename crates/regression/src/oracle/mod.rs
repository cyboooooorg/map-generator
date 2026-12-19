//! The legacy oracle (#865): worlds of `legacy-final` and of the rewrite,
//! compared per archetype as distributions over a fixed seed set. See
//! `docs/superpowers/specs/2026-12-07-legacy-oracle-design.md`.

pub mod legacy;
pub mod mapping;
pub mod sample;
pub mod stats;
pub mod timing;

use science::units::Metre;

/// Definition: the archetypes the oracle compares, also those of the
/// erosion census (#1362).
pub const ARCHETYPES: [&str; 7] = [
    "earth-like",
    "mars-like",
    "venus-like",
    "mercury-like",
    "ocean-world",
    "lava-world",
    "super-earth",
];

/// Definition: the seeds of every archetype.
pub const SEEDS: std::ops::RangeInclusive<u32> = 1..=16;

/// Definition: the cell size of the new side, as `map-generator world`.
pub const CELL: Metre = Metre(15e3);
