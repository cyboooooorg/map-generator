//! Tier 3: PNG previews of the relief of Earth, Mars and Venus at 60 km
//! cells, written under `target/relief-previews/<name>/` for the eye.

use adapters::{BiomeStyle, export, ramp_for};
use science::units::Metre;
use timeline::{Designation, PlanetState, Seed, SystemNumber, Trace};
use world::fixtures::{earth_relief_fixture, mars_relief_fixture, venus_relief_fixture};
use world::relief::{HEIGHT, SEA, generate};
use world::{FieldId, Grid, World};

const CELL: Metre = Metre(60e3);
const WIDTH: u32 = 2048;

fn preview(name: &str, rank: u32, state: &PlanetState) {
    let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
    let relief = generate(state, Seed::new(1), &grid).unwrap();
    let body = Designation::planet(SystemNumber::new(10_001).unwrap(), rank).unwrap();
    let mut world = World::new(
        grid,
        body,
        science::units::Gyr(0.0),
        system::ENGINE_VERSION,
        world::ENGINE_VERSION,
    );
    let id = FieldId(timeline::Code::new(HEIGHT.to_string()).unwrap());
    world.insert(id.clone(), relief.height).unwrap();
    let sea = FieldId(timeline::Code::new(SEA.to_string()).unwrap());
    world.insert(sea, relief.sea).unwrap();
    let out = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target"))
        .join("relief-previews")
        .join(name);
    let exported = export(
        &out,
        &world,
        &[],
        "0000000000000000".parse().unwrap(),
        &id,
        WIDTH,
        &ramp_for(&world, &id, BiomeStyle::default()),
    )
    .unwrap();
    assert!(
        exported.png.exists(),
        "{name}: no PNG at {:?}",
        exported.png
    );
    eprintln!("{name}: {}", exported.png.display());
}

#[test]
#[ignore = "heavy: three 60 km worlds written as PNG previews"]
fn relief_previews() {
    let mut trace = Trace::new();
    preview("earth", 1, &earth_relief_fixture(&mut trace));
    preview("mars", 2, &mars_relief_fixture(&mut trace, None));
    preview("venus", 3, &venus_relief_fixture(&mut trace));
}
