//! Legacy-to-named biome mapping of the oracle. The table is study 61 § 6
//! of the Wiki (<https://github.com/cyboooooorg/map-generator/wiki/61-named-biomes>):
//! each legacy `legacy-final` biome key goes to the named group it
//! corresponds to, and a key outside the table goes to `"unmapped"`
//! rather than being dropped.
//!
//! Definition: the groups are `science::biome::Biome::name()` strings,
//! except `"temperate-forests"`, which merges the four new forest biomes
//! and the legacy `Forest`, and `"unmapped"`.

use science::biome::Biome;

/// Definition: the named group of a legacy biome key (its serde variant
/// name in `legacy-final`), study 61 § 6; `"unmapped"` for any key the
/// table does not list.
#[must_use]
pub fn legacy_group(key: &str) -> &'static str {
    match key {
        "DeepOcean" | "Ocean" => "ocean",
        "SeaIce" | "FrozenOcean" => "sea-ice",
        "HydrocarbonSea" => "hydrocarbon-sea",
        "MagmaSea" => "lava-sea",
        "IceCap" | "GlacialPlain" | "Snow" => "ice-sheet",
        "LavaField" | "Volcano" => "lava-flows",
        "RockyWaste" | "DustPlain" => "regolith-plain",
        "Desert" => "desert",
        "ScorchedWaste" | "AshLand" | "AcidFlatland" => "bare-ground",
        "Jungle" => "tropical-rainforest",
        "Savanna" => "savanna",
        "Plain" | "Shrubland" => "steppe",
        "Forest" => "temperate-forests",
        "Taiga" => "taiga",
        "Tundra" => "tundra",
        // Study 61 § 6, since #1298: the lake holds any liquid, iced or not.
        "Lake" | "FrozenLake" | "HydrocarbonLake" => "lake",
        _ => "unmapped",
    }
}

/// Definition: the named group of a named biome, study 61 § 6: the four
/// new forest biomes form `"temperate-forests"` with the legacy `Forest`;
/// every other biome is its own `name()`.
#[must_use]
pub fn named_group(biome: Biome) -> &'static str {
    match biome {
        Biome::MediterraneanScrub
        | Biome::SubtropicalForest
        | Biome::OceanicForest
        | Biome::ContinentalForest => "temperate-forests",
        other => other.name(),
    }
}

#[cfg(test)]
#[path = "mapping_tests.rs"]
mod tests;
