//! Export of a world and its PNG, in temporary directories only.

use std::fs;

use adapters::{BiomeStyle, ExportError, Ramp, decode, export, ramp_for};
use catalogue::SystemId;
use tempfile::TempDir;
use timeline::{Code, Designation, EngineVersion, SystemNumber, WorldEngine};
use world::{Field, FieldId, Grid, Storage, Values, World};

fn id(code: &str) -> FieldId {
    FieldId(Code::new(code.to_string()).unwrap())
}

fn system() -> SystemId {
    "0123456789abcdef".parse().unwrap()
}

fn sample() -> World {
    let grid = Grid::new(4);
    let cells = grid.cell_count();
    let body = Designation::planet(SystemNumber::new(10_001).unwrap(), 1).unwrap();
    let mut world = World::new(
        grid,
        body,
        science::units::Gyr(3.0),
        EngineVersion(1),
        WorldEngine(1),
    );
    let heights = (0..cells)
        .map(|k| if k < cells / 2 { -1000.0 } else { 1000.0 })
        .collect();
    let field = Field {
        values: Values::F32(heights),
        categorical: false,
        storage: Storage::Exact,
    };
    world.insert(id("relief.height"), field).unwrap();
    world
}

#[test]
fn writes_the_world_and_the_png() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out");
    let world = sample();
    let exported = export(
        &out,
        &world,
        &["world.climate.no-water-cycle".to_string()],
        system(),
        &id("relief.height"),
        16,
        &Ramp::relief(),
    )
    .unwrap();
    assert_eq!(
        exported.world.file_name().unwrap().to_str().unwrap(),
        "MGS-10001-c-01234567-n4-4008000000000000.world"
    );
    assert_eq!(
        exported.png.file_name().unwrap().to_str().unwrap(),
        "MGS-10001-c-01234567-n4-4008000000000000-relief.height.png"
    );
    assert_eq!(
        decode(&fs::read(&exported.world).unwrap()).unwrap(),
        (world, vec!["world.climate.no-water-cycle".to_string()])
    );
    let decoder = png::Decoder::new(std::io::Cursor::new(fs::read(&exported.png).unwrap()));
    let reader = decoder.read_info().unwrap();
    let info = reader.info();
    assert_eq!((info.width, info.height), (16, 8));
}

#[test]
fn a_missing_field_creates_nothing() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out");
    let result = export(
        &out,
        &sample(),
        &[],
        system(),
        &id("relief.nope"),
        16,
        &Ramp::relief(),
    );
    assert!(matches!(result, Err(ExportError::World(_))));
    assert!(!out.exists());
}

/// Pins a display choice (the colours of the ramp), not a published value.
#[test]
fn the_relief_ramp_is_blue_under_water_and_green_on_land() {
    let ramp = Ramp::relief();
    let [r, g, b] = ramp.colour(-1.0);
    assert!(b > r && b > g);
    let [r, g, b] = ramp.colour(1.0);
    assert!(g > r && g > b);
}

#[test]
fn the_sea_ice_projection_draws_land_apart_from_open_sea() {
    let dir = TempDir::new().unwrap();
    let mut world = sample();
    let cells = world.grid().cell_count();
    let mask = |values: Vec<u8>| Field {
        values: Values::U8(values),
        categorical: true,
        storage: Storage::Exact,
    };
    // The north half is land (0), the south half open sea (1); no ice.
    let sea = (0..cells).map(|k| u8::from(k >= cells / 2)).collect();
    world.insert(id("relief.sea"), mask(sea)).unwrap();
    world
        .insert(id("climate.sea-ice"), mask(vec![0; cells]))
        .unwrap();
    let exported = export(
        dir.path(),
        &world,
        &[],
        system(),
        &id("climate.sea-ice"),
        16,
        &Ramp::sea_ice(),
    )
    .unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(fs::read(&exported.png).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut data).unwrap();
    let colours: std::collections::BTreeSet<[u8; 3]> =
        data.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    assert!(colours.contains(&Ramp::sea_ice().colour(adapters::LAND)));
    assert!(colours.contains(&Ramp::sea_ice().colour(0.0)));
    assert_ne!(
        Ramp::sea_ice().colour(adapters::LAND),
        Ramp::sea_ice().colour(0.0)
    );
}

/// #891: an export at another grid, in the same directory, must not
/// replace the first one.
#[test]
fn two_grids_of_the_same_body_write_two_worlds() {
    let dir = TempDir::new().unwrap();
    let coarse = sample();
    let mut fine = World::new(
        Grid::new(5),
        *coarse.body(),
        coarse.date(),
        EngineVersion(1),
        WorldEngine(1),
    );
    let cells = fine.grid().cell_count();
    let field = Field {
        values: Values::F32(vec![0.0; cells]),
        categorical: false,
        storage: Storage::Exact,
    };
    fine.insert(id("relief.height"), field).unwrap();
    let a = export(
        dir.path(),
        &coarse,
        &[],
        system(),
        &id("relief.height"),
        16,
        &Ramp::relief(),
    )
    .unwrap();
    let b = export(
        dir.path(),
        &fine,
        &[],
        system(),
        &id("relief.height"),
        16,
        &Ramp::relief(),
    )
    .unwrap();
    assert_ne!(a.world, b.world);
    assert_eq!(decode(&fs::read(&a.world).unwrap()).unwrap().0, coarse);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
}

/// #891: two systems with the same number must not share a file.
#[test]
fn two_systems_with_the_same_number_write_two_worlds() {
    let dir = TempDir::new().unwrap();
    let world = sample();
    let other: SystemId = "fedcba9876543210".parse().unwrap();
    let a = export(
        dir.path(),
        &world,
        &[],
        system(),
        &id("relief.height"),
        16,
        &Ramp::relief(),
    )
    .unwrap();
    let b = export(
        dir.path(),
        &world,
        &[],
        other,
        &id("relief.height"),
        16,
        &Ramp::relief(),
    )
    .unwrap();
    assert_ne!(a.world, b.world);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
}

#[test]
fn liquid_pixels_of_the_vegetation_are_sea_coloured() {
    let dir = TempDir::new().unwrap();
    let mut world = sample();
    let cells = world.grid().cell_count();
    let field = |values: Vec<u8>, categorical| Field {
        values: Values::U8(values),
        categorical,
        storage: Storage::Exact,
    };
    // The sea and the lakes (#1298) carry the liquid alike.
    let liquid = (0..cells).map(|k| u8::from(k >= cells / 2)).collect();
    world
        .insert(id("surface.liquid"), field(liquid, true))
        .unwrap();
    world
        .insert(id("surface.vegetation"), field(vec![0; cells], false))
        .unwrap();
    let exported = export(
        dir.path(),
        &world,
        &[],
        system(),
        &id("surface.vegetation"),
        16,
        &Ramp::vegetation(),
    )
    .unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(fs::read(&exported.png).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut data).unwrap();
    let colours: std::collections::BTreeSet<[u8; 3]> =
        data.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    assert!(colours.contains(&Ramp::sea_ice().colour(0.0)));
    assert!(colours.contains(&Ramp::vegetation().colour(0.0)));
}

#[test]
fn a_field_that_needs_the_sea_mask_fails_without_it() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out");
    let mut world = sample();
    let cells = world.grid().cell_count();
    let ice = Field {
        values: Values::U8(vec![0; cells]),
        categorical: true,
        storage: Storage::Exact,
    };
    world.insert(id("climate.sea-ice"), ice).unwrap();
    let result = export(
        &out,
        &world,
        &[],
        system(),
        &id("climate.sea-ice"),
        16,
        &Ramp::sea_ice(),
    );
    assert!(matches!(result, Err(ExportError::World(_))));
    assert!(!out.exists());
}

#[test]
fn a_failed_png_write_leaves_no_world_without_its_png() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let world = sample();
    let field = id("relief.height");
    let first = export(&out, &world, &[], system(), &field, 16, &Ramp::relief()).unwrap();
    fs::remove_file(&first.world).unwrap();
    fs::remove_file(&first.png).unwrap();
    // The PNG's path is a directory, so only its write fails.
    fs::create_dir(&first.png).unwrap();
    let result = export(&out, &world, &[], system(), &field, 16, &Ramp::relief());
    assert!(matches!(result, Err(ExportError::Io(_))));
    assert!(!first.world.exists(), "a .world without its PNG");
}

#[test]
fn the_map_of_a_giants_bands_shows_its_storms() {
    let mut world = sample();
    let grid = world.grid().n();
    let cells = Grid::new(grid).cell_count();
    let codes = |values| Field {
        values: Values::U8(values),
        categorical: true,
        storage: Storage::Exact,
    };
    // One zone, of 0.2140 (the middle grey of sRGB, 127.5: IEC 61966-2-1),
    // and a storm in white over its first half.
    let stormy = |k: usize| k < cells / 2;
    let kind = (0..cells).map(|k| u8::from(stormy(k))).collect();
    world
        .insert(id("wind.band"), codes(vec![2; cells]))
        .unwrap();
    world.insert(id("storm.kind"), codes(kind)).unwrap();
    for code in ["red", "green", "blue"] {
        let light = |k| if stormy(k) { 1.0 } else { 0.2140 };
        let field = Field {
            values: Values::F32((0..cells).map(light).collect()),
            categorical: false,
            storage: Storage::Exact,
        };
        let code = format!("cloud.reflectance.{code}");
        world.insert(id(&code), field).unwrap();
    }
    let band = id("wind.band");
    let ramp = ramp_for(&world, &band, BiomeStyle::Realistic);
    // The legend is the zone's colour, not the storm's.
    assert_eq!(ramp.stops().len(), 1);
    assert!((127..=128).contains(&ramp.stops()[0].1[0]));
    let dir = TempDir::new().unwrap();
    let exported = export(dir.path(), &world, &[], system(), &band, 16, &ramp).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(fs::read(&exported.png).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    let (colours, _) = pixels.as_chunks::<3>();
    assert!(colours.contains(&[255; 3]), "no storm");
    let grey = |c: &[u8; 3]| c.iter().all(|v| (127..=128).contains(v));
    assert!(colours.iter().any(grey), "no zone");
}
