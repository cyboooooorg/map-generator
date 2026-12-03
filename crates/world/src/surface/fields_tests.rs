use super::*;
use crate::climate::{Rain, Steps};
use crate::{ENGINE_VERSION, EngineVersion};
use science::radiation::gases::Weights;
use science::units::{Bar, Fraction, Kelvin, MetrePerSecondSquared};
use timeline::{IceEdge, SeasonalProfile, ZONAL_BANDS};

const RADIUS: Metre = Metre(6.0e6);

fn forcing(plants: bool, young: f64) -> Forcing {
    Forcing {
        liquid: Some(LiquidKind::Water),
        plants,
        young_lava: Fraction::new(young).unwrap(),
        obliquity: Radian(0.4),
        year: Day(365.25),
    }
}

fn climate(ice_edge: IceEdge) -> climate::Forcing {
    let rows = || {
        (0..ZONAL_BANDS)
            .map(|_| std::array::from_fn(|_| Kelvin(288.0)))
            .collect::<Vec<_>>()
    };
    climate::Forcing {
        profile: SeasonalProfile::new(rows(), rows()).unwrap(),
        ice_edge,
        lapse: 0.0,
        water: None,
        air: Weights::default(),
        pressure: Bar(1.0),
        gravity: MetrePerSecondSquared(9.81),
    }
}

/// Sea where the sine of the latitude is below -0.8; land elsewhere,
/// at 288 K and 3e-5 kg m^-2 s^-1 (about 950 mm a year) except on the
/// cells `cold` picks, at 250 K.
struct World {
    grid: Grid,
    height: Vec<f32>,
    sea: Vec<u8>,
    cold: Vec<bool>,
}

fn world() -> World {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let sea = (0..n).map(|k| u8::from(grid.point(k)[2] < -0.8)).collect();
    let height = (0..n).map(|k| grid.point(k)[2] as f32).collect();
    let cold = (0..n).map(|k| grid.point(k)[2] > 0.8).collect();
    World {
        grid,
        height,
        sea,
        cold,
    }
}

fn run(w: &World, f: &Forcing, ice_edge: IceEdge, wet: bool, cones: &[f32]) -> Layers {
    let n = w.grid.cell_count();
    let steps = Steps::from_fn(n, |_, k| if w.cold[k] { 250.0 } else { 288.0 });
    let rain = Rain::from_fn(n, |_, _| 3e-5);
    layers(
        f,
        &climate(ice_edge),
        &w.grid,
        RADIUS,
        &steps,
        wet.then_some(&rain),
        &w.height,
        &w.sea,
        cones,
    )
    .unwrap()
}

fn get<'a>(l: &'a Layers, code: &'static str) -> Option<&'a Field> {
    l.fields
        .iter()
        .find(|(id, _)| id.0 == Code::of(code))
        .map(|(_, f)| f)
}

fn material(l: &Layers) -> Vec<u8> {
    match &get(l, MATERIAL).unwrap().values {
        Values::U8(v) => v.clone(),
        _ => panic!("material is U8"),
    }
}

fn floats(l: &Layers, code: &'static str) -> Vec<f32> {
    match &get(l, code).unwrap().values {
        Values::F32(v) => v.clone(),
        _ => panic!("F32 field"),
    }
}

#[test]
fn every_land_cell_has_a_material() {
    let w = world();
    let l = run(
        &w,
        &forcing(true, 0.2),
        IceEdge::None,
        true,
        &vec![0.0; w.sea.len()],
    );
    for (k, m) in material(&l).into_iter().enumerate() {
        if w.sea[k] == 1 {
            assert_eq!(m, 0);
        } else {
            assert!((1..=5).contains(&m), "cell {k}: {m}");
        }
    }
}

#[test]
fn a_dry_world_has_no_snow_or_plants() {
    let w = world();
    let l = run(
        &w,
        &forcing(true, 0.2),
        IceEdge::None,
        false,
        &vec![0.0; w.sea.len()],
    );
    assert!(get(&l, SNOW_SEASON).is_none() && get(&l, VEGETATION).is_none());
    assert!(material(&l).iter().all(|m| [0, 2, 3].contains(m)));
}

#[test]
fn ice_wins_over_rock() {
    let w = world();
    let n = w.sea.len();
    let l = run(
        &w,
        &forcing(true, 1.0),
        IceEdge::Cap { x: 0.8 },
        false,
        &vec![0.0; n],
    );
    let m = material(&l);
    assert!((0..n).filter(|&k| w.cold[k]).all(|k| m[k] == 1));
    assert!(
        (0..n)
            .filter(|&k| w.sea[k] == 0 && !w.cold[k])
            .all(|k| m[k] == 3)
    );
}

#[test]
fn plants_need_modern_life() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let l = run(&w, &forcing(false, 0.0), IceEdge::None, true, &cones);
    assert!(get(&l, VEGETATION).is_none());
    assert!(get(&l, SNOW_SEASON).is_some());
    assert!(l.notes.contains(&SurfaceError::NoPlants.to_string()));
}

#[test]
fn vegetation_is_zero_on_ice_and_salt() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let l = run(&w, &forcing(true, 0.0), IceEdge::None, true, &cones);
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    assert!(m.contains(&1), "the cold cells hold ice");
    assert!(
        (0..m.len())
            .filter(|&k| [0, 1, 5].contains(&m[k]))
            .all(|k| v[k] == 0.0)
    );
    assert!((0..m.len()).any(|k| m[k] == 4 && v[k] > 0.0));
}

#[test]
fn the_engine_is_eight() {
    assert_eq!(ENGINE_VERSION, EngineVersion(8));
}
