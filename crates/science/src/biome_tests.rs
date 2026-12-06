//! Tests of the named biomes against study 61, § 5.

use super::*;
use crate::koppen::Class;
use crate::surface::Material;

#[test]
fn codes_follow_the_table() {
    for (i, b) in Biome::ALL.iter().enumerate() {
        assert_eq!(usize::from(b.code()), i);
        assert_eq!(Biome::from_code(b.code()), Some(*b));
        assert!(b.name().chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }
    assert_eq!(Biome::from_code(21), None);
    assert_eq!(Biome::Tundra.code(), 20);
}

#[test]
fn each_class_has_the_formation_of_the_study() {
    use Biome::*;
    use Class::*;
    let table: [(&[Class], Biome); 9] = [
        (&[Af, Am], TropicalRainforest),
        (&[Aw], Savanna),
        (&[BWh, BWk], Desert),
        (&[BSh, BSk], Steppe),
        (&[Csa, Csb, Csc], MediterraneanScrub),
        (&[Cfa, Cwa], SubtropicalForest),
        (&[Cfb, Cfc, Cwb, Cwc], OceanicForest),
        (&[Dsa, Dsb, Dwa, Dwb, Dfa, Dfb], ContinentalForest),
        (&[Dsc, Dsd, Dwc, Dwd, Dfc, Dfd], Taiga),
    ];
    for (classes, biome) in table {
        for &class in classes {
            assert_eq!(
                land(Material::Soil, Some(class), Some(1.0)),
                biome,
                "{class:?}"
            );
        }
    }
    assert_eq!(land(Material::Soil, Some(ET), Some(1.0)), Tundra);
    assert_eq!(land(Material::Soil, Some(EF), Some(1.0)), BareGround);
}

#[test]
fn the_ground_comes_before_the_climate() {
    let af = Some(Class::Af);
    assert_eq!(land(Material::Ice, af, Some(1.0)), Biome::IceSheet);
    assert_eq!(land(Material::Salt, af, Some(1.0)), Biome::SaltFlat);
    assert_eq!(land(Material::Rock, af, Some(1.0)), Biome::LavaFlows);
    assert_eq!(
        land(Material::Regolith, af, Some(1.0)),
        Biome::RegolithPlain
    );
}

#[test]
fn bare_under_a_tenth_of_cover() {
    let cfb = Some(Class::Cfb);
    assert_eq!(land(Material::Soil, cfb, Some(0.099)), Biome::BareGround);
    assert_eq!(land(Material::Soil, cfb, Some(0.1)), Biome::OceanicForest);
    assert_eq!(land(Material::Soil, cfb, None), Biome::BareGround);
    assert_eq!(land(Material::Soil, None, Some(1.0)), Biome::BareGround);
}

#[test]
fn a_desert_stays_a_desert_without_plants() {
    for cover in [None, Some(0.0), Some(1.0)] {
        assert_eq!(land(Material::Soil, Some(Class::BWk), cover), Biome::Desert);
    }
}

#[test]
fn sand_follows_the_soil() {
    let bsh = Some(Class::BSh);
    assert_eq!(
        land(Material::Sand, bsh, Some(0.5)),
        land(Material::Soil, bsh, Some(0.5))
    );
}
