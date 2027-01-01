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
/// (#1486): `titan-like` has a sea of hydrocarbons, which no planet of
/// [`ARCHETYPES`] has; the last three have an ice crust with no air to
/// speak of (#1604); each is asked with its host giant. Apart from
/// [`ARCHETYPES`]: the erosion census reads planets only.
pub const MOON_ARCHETYPES: [&str; 5] = [
    "titan-like",
    "triton-like",
    "europa-like",
    "ganymede-like",
    "enceladus-like",
];

/// Definition: the seeds of the erosion census, and of the oracle's two
/// costly archetypes (see [`oracle_seeds`]).
pub const SEEDS: std::ops::RangeInclusive<u32> = 1..=16;

/// Definition: the seeds the oracle draws of `archetype` (#1061): 1 to
/// 32, twice [`SEEDS`], so that a quartile over them is less noisy;
/// `earth-like` and `super-earth` stay on [`SEEDS`], being 35 of the
/// oracle's 46 minutes at 16 seeds each (measured with #1504), which
/// keeps the oracle near the escape census, the heavy run's other long
/// test.
pub fn oracle_seeds(archetype: &str) -> std::ops::RangeInclusive<u32> {
    match archetype {
        "earth-like" | "super-earth" => SEEDS,
        _ => 1..=32,
    }
}

/// Definition: the cell size of the erosion census's worlds, all larger
/// than the Moon: the default one of `map-generator world`.
pub const CELL: Metre = Metre(15e3);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_archetypes_keep_the_short_seed_set() {
        // A renamed archetype would fall to the long set unseen, and
        // double the oracle's time.
        let short = ARCHETYPES.iter().filter(|a| oracle_seeds(a) == SEEDS);
        assert_eq!(short.count(), 2);
        assert!(MOON_ARCHETYPES.iter().all(|a| oracle_seeds(a) != SEEDS));
    }
}
