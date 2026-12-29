// Expected values are the rules of study 61, § 5 (docs/science/biomes.md); the inputs are hand-built.

use super::*;
use crate::climate::{KOPPEN, SEA_ICE, class_code};
use crate::grid::Grid;
use crate::surface::{liquid_code, material_code};
use science::koppen::Class;
use science::surface::Material;
use timeline::{Code, Designation, EngineVersion, LiquidKind, SystemNumber, WorldEngine};

const CELLS: usize = 24;

fn world(fields: &[(&'static str, Values)]) -> World {
    let body = Designation::star(SystemNumber::new(12_345).unwrap());
    let mut w = World::new(
        Grid::new(2),
        body,
        science::units::Gyr(0.0),
        EngineVersion(1),
        WorldEngine(1),
    );
    for (code, values) in fields {
        let categorical = !matches!(values, Values::F32(_));
        w.insert(
            FieldId(Code::of(code)),
            Field {
                values: values.clone(),
                categorical,
                storage: Storage::Exact,
            },
        )
        .unwrap();
    }
    w
}

fn codes(w: &World) -> Vec<u8> {
    let (id, field) = biomes(w).unwrap();
    assert_eq!(id.0.as_str(), BIOME);
    assert!(field.categorical);
    let Values::U8(v) = field.values else {
        panic!("u8")
    };
    v
}

/// Cell 0 a water sea, 1 water under sea ice, 2 land: the rest land.
fn layers(liquid: u8, material: u8) -> Vec<(&'static str, Values)> {
    let mut l = vec![0; CELLS];
    l[0] = liquid;
    l[1] = liquid;
    let mut ice = vec![0; CELLS];
    ice[1] = 1;
    let mut m = vec![material; CELLS];
    m[0] = 0;
    m[1] = 0;
    vec![
        (LIQUID, Values::U8(l)),
        (SEA_ICE, Values::U8(ice)),
        (MATERIAL, Values::U8(m)),
    ]
}

#[test]
fn no_liquid_field_no_biome() {
    assert!(biomes(&world(&[])).is_none());
}

#[test]
fn seas_are_named_by_their_liquid() {
    let expected = [
        (1, Biome::Ocean, Biome::SeaIce),
        (2, Biome::HydrocarbonSea, Biome::HydrocarbonSea),
        (3, Biome::NitrogenSea, Biome::NitrogenSea),
        (4, Biome::LavaSea, Biome::LavaSea),
    ];
    for (liquid, open, iced) in expected {
        let c = codes(&world(&layers(liquid, material_code(Material::Regolith))));
        assert_eq!(
            (c[0], c[1]),
            (biome_code(open), biome_code(iced)),
            "liquid {liquid}"
        );
        assert_eq!(c[2], biome_code(Biome::RegolithPlain));
    }
}

#[test]
fn land_without_material_is_none() {
    let mut l = vec![0; CELLS];
    l[0] = 1;
    let c = codes(&world(&[(LIQUID, Values::U8(l))]));
    assert_eq!(c[0], biome_code(Biome::Ocean));
    assert!(c[1..].iter().all(|&b| b == biome_code(Biome::None)));
}

#[test]
fn land_reads_class_and_cover() {
    let mut f = layers(1, material_code(Material::Soil));
    let mut class = vec![class_code(Class::Dfc); CELLS];
    class[0] = 0;
    class[1] = 0;
    class[3] = class_code(Class::BWh);
    let mut cover = vec![0.5_f32; CELLS];
    cover[4] = 0.05;
    f.push((KOPPEN, Values::U8(class)));
    f.push((VEGETATION, Values::F32(cover)));
    let c = codes(&world(&f));
    assert_eq!(c[2], biome_code(Biome::Taiga));
    assert_eq!(c[3], biome_code(Biome::Desert));
    assert_eq!(c[4], biome_code(Biome::BareGround));
}

#[test]
fn lifeless_soil_is_bare_or_desert() {
    let mut f = layers(1, material_code(Material::Soil));
    let mut class = vec![class_code(Class::Cfb); CELLS];
    class[3] = class_code(Class::BWk);
    f.push((KOPPEN, Values::U8(class)));
    let c = codes(&world(&f));
    assert_eq!(c[2], biome_code(Biome::BareGround));
    assert_eq!(c[3], biome_code(Biome::Desert));
}

#[test]
fn codes_follow_the_table() {
    for (i, b) in BIOMES.iter().enumerate() {
        assert_eq!(usize::from(biome_code(*b)), i);
        assert_eq!(biome_from_code(biome_code(*b)), Some(*b));
        assert!(b.name().chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    }
    assert_eq!(biome_from_code(22), None);
    assert_eq!(biome_code(Biome::Tundra), 20);
}

#[test]
fn a_liquid_off_the_sea_is_a_lake() {
    // Wiki study 80 § 8.1 (#1298): a liquid off the sea is a lake.
    // #1298: cell 0 is on the sea, cell 1 holds water off it (even
    // inside the ice edge), the rest is land.
    let mut fields = layers(
        liquid_code(LiquidKind::Water),
        material_code(Material::Soil),
    );
    let mut sea = vec![0; CELLS];
    sea[0] = 1;
    fields.push((SEA, Values::U8(sea)));
    let c = codes(&world(&fields));
    assert_eq!(c[0], biome_code(Biome::Ocean));
    assert_eq!(c[1], biome_code(Biome::Lake));
    assert_ne!(c[2], biome_code(Biome::Lake));
}
