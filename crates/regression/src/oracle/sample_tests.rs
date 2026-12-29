use super::*;

#[test]
fn sample_of_four_cells() {
    // Expected values computed by hand on four cells of equal weight.
    let s = sample(
        &[0.0, 1.0, 2.0, 3.0],
        &[false, true, true, true],
        Some(&[250.0, 260.0, 270.0, 280.0]),
        Some(&["ocean", "steppe", "steppe", "desert"]),
        &[1.0; 4],
    );
    assert_eq!(s.land_share, 0.75);
    let g = s.biomes.unwrap();
    assert_eq!(g["steppe"], 0.5);
    assert_eq!(s.temperature_k.unwrap()[0], 265.0);
    assert_eq!(s.relief_shape, Some(1.0));
    let [p50, p99] = s.land_height_m.unwrap();
    assert_eq!(p50, 2.0);
    assert!((2.9..=3.0).contains(&p99));
}

#[test]
fn no_land_has_no_shape() {
    let s = sample(&[0.0; 2], &[false; 2], None, None, &[1.0; 2]);
    assert_eq!((s.land_share, s.relief_shape), (0.0, None));
}

#[test]
fn no_climate_has_no_temperature() {
    let s = sample(
        &[0.0, 1.0],
        &[false, true],
        None,
        Some(&["a", "b"]),
        &[1.0; 2],
    );
    assert!(s.temperature_k.is_none() && s.biomes.is_some());
}

/// A world on the six equal faces of `Grid::new(1)`, built by hand: no
/// engine runs.
fn six_cells(fields: &[(&'static str, Values)]) -> (Grid, World) {
    use timeline::{Designation, EngineVersion, SystemNumber, WorldEngine};
    let body = Designation::star(SystemNumber::new(12_345).unwrap());
    let grid = Grid::new(1);
    let mut world = World::new(
        grid.clone(),
        body,
        science::units::Gyr(0.0),
        EngineVersion(1),
        WorldEngine(1),
    );
    for (code, values) in fields {
        let field = world::Field {
            categorical: matches!(values, Values::U8(_)),
            values: values.clone(),
            storage: world::Storage::Exact,
        };
        world.insert(FieldId(Code::of(code)), field).unwrap();
    }
    (grid, world)
}

const HEIGHTS: [f32; 6] = [-2.0, -1.0, 0.0, 1.0, 2.0, 3.0];

fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-12, "{found} != {expected}");
}

#[test]
fn a_world_with_a_sea_counts_land_above_the_waterline() {
    // Expected values computed by hand, in sixths: cell 0 is the sea,
    // cells 1 (under the waterline) and 2 (at it) are off the sea and
    // not land, cells 3 to 5 are land.
    let tundra = surface::biome_code(science::biome::Biome::Tundra);
    let (grid, world) = six_cells(&[
        (relief::HEIGHT, Values::F32(HEIGHTS.to_vec())),
        (relief::SEA, Values::U8(vec![1, 0, 0, 0, 0, 0])),
        (
            world::climate::MEAN,
            Values::F32(vec![250.0, 260.0, 270.0, 280.0, 290.0, 300.0]),
        ),
        (
            surface::BIOME,
            Values::U8(vec![tundra, tundra, tundra, tundra, tundra, 255]),
        ),
    ]);
    let s = world_sample(&grid, &world).unwrap();
    close(s.land_share, 3.0 / 6.0);
    close(s.detached_share.unwrap(), 2.0 / 6.0);
    // The land heights are 1, 2 and 3 m: their median is 2 m.
    close(s.land_height_m.unwrap()[0], 2.0);
    close(s.temperature_k.unwrap()[0], 275.0);
    let biomes = s.biomes.unwrap();
    assert_eq!(biomes.len(), 2);
    close(biomes["tundra"], 5.0 / 6.0);
    // 255 is no biome's code.
    close(biomes["unmapped"], 1.0 / 6.0);
}

#[test]
fn a_world_without_a_sea_is_all_land() {
    // By hand: no sea cell, so every cell is land, under zero or not.
    let (grid, world) = six_cells(&[
        (relief::HEIGHT, Values::F32(HEIGHTS.to_vec())),
        (relief::SEA, Values::U8(vec![0; 6])),
    ]);
    let s = world_sample(&grid, &world).unwrap();
    close(s.land_share, 1.0);
    close(s.detached_share.unwrap(), 0.0);
    assert!(s.temperature_k.is_none() && s.biomes.is_none());
}

#[test]
fn a_world_without_relief_has_no_sample() {
    // Either relief field missing: the height, then the sea.
    let (grid, world) = six_cells(&[(relief::SEA, Values::U8(vec![0; 6]))]);
    assert!(world_sample(&grid, &world).is_none());
    let (grid, world) = six_cells(&[(relief::HEIGHT, Values::F32(HEIGHTS.to_vec()))]);
    assert!(world_sample(&grid, &world).is_none());
}
