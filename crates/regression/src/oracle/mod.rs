//! The oracle (#865): what the engines produce, per archetype, as
//! distributions over a fixed seed set. It compared them with the worlds
//! of `legacy-final` until #1476; its first design is
//! `docs/superpowers/specs/2026-12-07-legacy-oracle-design.md`.

pub mod sample;
pub mod stats;
pub mod timing;

use science::units::Metre;

/// Definition: the archetypes the oracle draws, also those of the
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

/// Definition: the moon archetypes the oracle draws after the planets'
/// (#1486): the worlds with a sea of hydrocarbons or a frost of nitrogen,
/// each asked with its host giant. Apart from [`ARCHETYPES`]: the erosion
/// census reads planets only, and these moons have no water cycle.
pub const MOON_ARCHETYPES: [&str; 2] = ["titan-like", "triton-like"];

/// Definition: the seeds of every archetype.
pub const SEEDS: std::ops::RangeInclusive<u32> = 1..=16;

/// Definition: the cell size of its worlds, as `map-generator world`.
pub const CELL: Metre = Metre(15e3);
