use super::*;
use science::biome::Biome;

// Source of the table: Wiki study 61 section 6,
// https://github.com/cyboooooorg/map-generator/wiki/61-named-biomes
#[test]
fn every_row_of_study_61_maps() {
    assert_eq!(legacy_group("DeepOcean"), "ocean");
    assert_eq!(legacy_group("Ocean"), "ocean");
    assert_eq!(legacy_group("SeaIce"), "sea-ice");
    assert_eq!(legacy_group("FrozenOcean"), "sea-ice");
    assert_eq!(legacy_group("HydrocarbonSea"), "hydrocarbon-sea");
    assert_eq!(legacy_group("MagmaSea"), "lava-sea");
    assert_eq!(legacy_group("IceCap"), "ice-sheet");
    assert_eq!(legacy_group("GlacialPlain"), "ice-sheet");
    assert_eq!(legacy_group("Snow"), "ice-sheet");
    assert_eq!(legacy_group("LavaField"), "lava-flows");
    assert_eq!(legacy_group("Volcano"), "lava-flows");
    assert_eq!(legacy_group("RockyWaste"), "regolith-plain");
    assert_eq!(legacy_group("DustPlain"), "regolith-plain");
    assert_eq!(legacy_group("Desert"), "desert");
    assert_eq!(legacy_group("ScorchedWaste"), "bare-ground");
    assert_eq!(legacy_group("AshLand"), "bare-ground");
    assert_eq!(legacy_group("AcidFlatland"), "bare-ground");
    assert_eq!(legacy_group("Jungle"), "tropical-rainforest");
    assert_eq!(legacy_group("Savanna"), "savanna");
    assert_eq!(legacy_group("Plain"), "steppe");
    assert_eq!(legacy_group("Shrubland"), "steppe");
    assert_eq!(legacy_group("Forest"), "temperate-forests");
    assert_eq!(legacy_group("Taiga"), "taiga");
    assert_eq!(legacy_group("Tundra"), "tundra");
    // Added by #1298 (Wiki study 80 § 8), in study 61 § 6 since.
    for key in ["Lake", "FrozenLake", "HydrocarbonLake"] {
        assert_eq!(legacy_group(key), "lake", "{key}");
    }
    for key in [
        "Beach",
        "Wetland",
        "Mountain",
        "River",
        "AcidSea",
        "DeepAcidSea",
        "CausticLake",
        "AcidRiver",
        "AcidShore",
        "ToxicSwamp",
        "FreshIceFlow",
        "CryovolcanicPlain",
        "GiantZone",
        "GiantBelt",
        "GiantStorm",
        "GiantPolar",
        "NotABiome",
    ] {
        assert_eq!(legacy_group(key), "unmapped", "{key}");
    }
    assert_eq!(named_group(Biome::OceanicForest), "temperate-forests");
    assert_eq!(named_group(Biome::Taiga), "taiga");
}
