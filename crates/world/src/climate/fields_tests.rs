use super::*;
use crate::climate::{Rain, Steps, halves, sea_distance, seasons, steps, wetness};
use crate::error::WorldError;
use crate::fields::World;
use crate::grid::Grid;
use science::radiation::gases::Weights;
use science::units::{Bar, Day, Kelvin, Metre, MetrePerSecondSquared};
use timeline::SEASON_STEPS;
use timeline::{
    Designation, EngineVersion, SeasonalProfile, SystemNumber, WorldEngine, ZONAL_BANDS,
};

const RADIUS: Metre = Metre(6.371e6);

fn forcing(sea: impl Fn(usize) -> f64, edge: IceEdge, lapse: f64) -> Forcing {
    let rows = |f: &dyn Fn(usize) -> f64| {
        (0..ZONAL_BANDS)
            .map(|_| std::array::from_fn(|s| Kelvin(f(s))))
            .collect()
    };
    Forcing {
        profile: SeasonalProfile::new(rows(&|s| f64::from(s as u32) + 250.0), rows(&sea)).unwrap(),
        ice_edge: edge,
        ice_sheet_edge: edge,
        lapse,
        water: None,
        air: Weights::default(),
        pressure: Bar(0.0),
        gravity: MetrePerSecondSquared(9.81),
        // No turn, no wet and dry side of the land (`land_wave`).
        rotation: science::units::Day(f64::INFINITY),
        other_sea: false,
    }
}

/// Steps of an all-sea grid: the sea row, constant in space.
fn sea_steps(f: &Forcing, grid: &Grid) -> (Steps, Vec<u8>) {
    let sea = vec![1; grid.cell_count()];
    let height = vec![0.0; grid.cell_count()];
    (
        steps(f, grid, &height, &sea, &sea_distance(grid, RADIUS, &sea)),
        sea,
    )
}

/// The fields of `st` on a year of 365.25 days.
fn stored(
    st: &Steps,
    f: &Forcing,
    grid: &Grid,
    sea: &[u8],
) -> Result<[(FieldId, Field); 6], ClimateError> {
    fields(&seasons(st, Day(365.25))?, f, grid, sea)
}

fn f32s(field: &Field) -> &[f32] {
    match &field.values {
        Values::F32(v) => v,
        other => panic!("not f32: {other:?}"),
    }
}

fn ice(edge: IceEdge, grid: &Grid, sea: &[u8]) -> Vec<u8> {
    // The sea ice follows the profile's ice line, whatever the sheets
    // (#1018): the sheets here are none.
    let f = Forcing {
        ice_sheet_edge: IceEdge::None,
        ..forcing(|_| 280.0, edge, 0.0)
    };
    let (st, _) = sea_steps(&f, grid);
    let [.., (id, field)] = stored(&st, &f, grid, sea).unwrap();
    assert_eq!(id.0.as_str(), SEA_ICE);
    assert!(field.categorical);
    assert_eq!(field.storage, Storage::Exact);
    match field.values {
        Values::U8(v) => v,
        other => panic!("not u8: {other:?}"),
    }
}

#[test]
fn the_statistics_of_a_known_step_series() {
    // Sea at 200 + step: mean 205.5, warmest 211, coldest 200.
    let f = forcing(|s| 200.0 + s as f64, IceEdge::None, 0.0);
    let grid = Grid::new(4);
    let (st, sea) = sea_steps(&f, &grid);
    let [mean, warmest, coldest, ..] = stored(&st, &f, &grid, &sea).unwrap();
    assert_eq!(mean.0.0.as_str(), MEAN);
    assert_eq!(warmest.0.0.as_str(), WARMEST);
    assert_eq!(coldest.0.0.as_str(), COLDEST);
    for (id_field, expected) in [(&mean, 205.5), (&warmest, 211.0), (&coldest, 200.0)] {
        let field = &id_field.1;
        assert!(!field.categorical);
        assert_eq!(
            field.storage,
            Storage::U16 {
                min: TEMPERATURE_RANGE.0,
                max: TEMPERATURE_RANGE.1
            }
        );
        assert!(f32s(field).iter().all(|&t| (t - expected).abs() < 1e-3));
    }
}

#[test]
fn a_temperature_past_the_published_top_is_an_error() {
    let past = f64::from(TEMPERATURE_RANGE.1) + 0.5;
    let f = forcing(|s| if s == 5 { past } else { 280.0 }, IceEdge::None, 0.0);
    let grid = Grid::new(4);
    let (st, sea) = sea_steps(&f, &grid);
    let err = stored(&st, &f, &grid, &sea).unwrap_err();
    assert_eq!(
        err,
        ClimateError::TemperatureOutOfRange {
            cell: 0,
            kelvin: past as f32
        }
    );
}

#[test]
fn a_temperature_under_20_k_is_an_error() {
    let f = forcing(|s| if s == 0 { 19.5 } else { 280.0 }, IceEdge::None, 0.0);
    let grid = Grid::new(4);
    let (st, sea) = sea_steps(&f, &grid);
    assert!(matches!(
        stored(&st, &f, &grid, &sea),
        Err(ClimateError::TemperatureOutOfRange { cell: 0, .. })
    ));
}

#[test]
fn the_range_bounds_are_stored() {
    let (low, high) = TEMPERATURE_RANGE;
    let f = forcing(
        |s| f64::from(if s == 0 { low } else { high }),
        IceEdge::None,
        0.0,
    );
    let grid = Grid::new(4);
    let (st, sea) = sea_steps(&f, &grid);
    assert!(stored(&st, &f, &grid, &sea).is_ok());
}

/// The top is the hottest surface of Turbet et al. 2020's steam
/// profiles, "between 300 and 4300 K" (§ 2.1, arXiv:1911.08878).
#[test]
fn the_top_is_the_hottest_published_surface() {
    assert_eq!(TEMPERATURE_RANGE.1, 4300.0);
}

#[test]
fn a_nan_temperature_is_an_error() {
    // A land cell with a NaN lapse rate has a NaN temperature.
    let f = forcing(|_| 280.0, IceEdge::None, f64::NAN);
    let grid = Grid::new(4);
    let sea = vec![0; grid.cell_count()];
    let height = vec![0.0; grid.cell_count()];
    let st = steps(&f, &grid, &height, &sea, &sea_distance(&grid, RADIUS, &sea));
    let err = stored(&st, &f, &grid, &sea).unwrap_err();
    assert!(matches!(
        err,
        ClimateError::TemperatureOutOfRange { cell: 0, kelvin } if kelvin.is_nan()
    ));
}

/// A mixed mask: the sea in the cells with a positive first coordinate.
fn mixed(grid: &Grid) -> Vec<u8> {
    (0..grid.cell_count())
        .map(|k| u8::from(grid.point(k)[0] > 0.0))
        .collect()
}

#[test]
fn no_edge_has_no_ice() {
    let grid = Grid::new(8);
    assert!(
        ice(IceEdge::None, &grid, &mixed(&grid))
            .iter()
            .all(|&i| i == 0)
    );
}

#[test]
fn a_global_edge_ices_every_sea_cell_only() {
    let grid = Grid::new(8);
    let sea = mixed(&grid);
    assert_eq!(ice(IceEdge::Global, &grid, &sea), sea);
}

#[test]
fn a_sea_of_another_liquid_takes_no_water_ice() {
    let grid = Grid::new(4);
    let mut f = forcing(|_| 90.0, IceEdge::Global, 0.0);
    f.other_sea = true;
    let (st, sea) = sea_steps(&f, &grid);
    let [.., (_, ice)] = stored(&st, &f, &grid, &sea).unwrap();
    assert_eq!(ice.values, Values::U8(vec![0; grid.cell_count()]));
}

#[test]
fn a_cap_ices_the_sea_poleward_of_its_edge() {
    let grid = Grid::new(16);
    let sea = mixed(&grid);
    let got = ice(IceEdge::Cap { x: 0.8 }, &grid, &sea);
    for k in 0..grid.cell_count() {
        let expected = sea[k] == 1 && grid.point(k)[2].abs() >= 0.8;
        assert_eq!(got[k] == 1, expected, "cell {k}");
    }
    assert!(got.contains(&1) && got.contains(&0));
}

#[test]
fn a_belt_ices_the_sea_equatorward_of_its_edge() {
    let grid = Grid::new(16);
    let sea = mixed(&grid);
    let got = ice(IceEdge::Belt { x: 0.3 }, &grid, &sea);
    for k in 0..grid.cell_count() {
        let expected = sea[k] == 1 && grid.point(k)[2].abs() <= 0.3;
        assert_eq!(got[k] == 1, expected, "cell {k}");
    }
    assert!(got.contains(&1) && got.contains(&0));
}

#[test]
fn the_fifteen_fields_insert_into_a_world() {
    let f = forcing(|s| 200.0 + s as f64, IceEdge::Cap { x: 0.5 }, 0.0);
    let grid = Grid::new(6);
    let (st, sea) = sea_steps(&f, &grid);
    let six = stored(&st, &f, &grid, &sea).unwrap();
    let body = Designation::star(SystemNumber::new(12_345).unwrap());
    let cells = grid.cell_count();
    let mut world = World::new(
        grid,
        body,
        science::units::Gyr(0.0),
        EngineVersion(1),
        WorldEngine(3),
    );
    let rain = Rain::from_fn(cells, |s, _| (s + 1) as f32 * 1e-6);
    let wet = wetness(&rain);
    let summer = &seasons(&st, Day(365.25)).unwrap().summer;
    let half = halves(&rain, summer);
    let (three, _) = precipitation_fields(&wet);
    let kop = koppen(&seasons(&st, Day(365.25)).unwrap(), &wet, &half, &sea);
    let all = six
        .into_iter()
        .chain(three)
        .chain(half_fields(&half))
        .chain([kop]);
    for (id, field) in all {
        world
            .insert(id, field)
            .unwrap_or_else(|e: WorldError| panic!("{e}"));
    }
    assert_eq!(world.fields().count(), 15);
}

#[test]
fn precipitation_fields_summarise_the_steps() {
    // Cell 0: 0, 1, ..., 11 (times 1e-6); cell 1: constant 2e-6.
    let rain = Rain::from_fn(2, |s, k| if k == 0 { s as f32 * 1e-6 } else { 2e-6 });
    let (fields, clamped) = precipitation_fields(&wetness(&rain));
    assert_eq!(clamped, 0);
    let get = |i: usize| match &fields[i].1.values {
        Values::F32(v) => v.clone(),
        _ => panic!("f32"),
    };
    let steps = SEASON_STEPS as f32;
    let sum: f32 = (0..SEASON_STEPS).map(|s| s as f32).sum();
    let (mean, wet, dry) = (get(0), get(1), get(2));
    assert!((mean[0] - sum / steps * 1e-6).abs() < 1e-12);
    assert!((mean[1] - 2e-6).abs() < 1e-12);
    assert_eq!(wet[0], (SEASON_STEPS - 1) as f32 * 1e-6);
    assert_eq!(dry[0], 0.0);
    assert_eq!((wet[1], dry[1]), (2e-6, 2e-6));
    assert_eq!(fields[0].0, FieldId(Code::of(PRECIPITATION_MEAN)));
    assert_eq!(fields[1].0, FieldId(Code::of(PRECIPITATION_WETTEST)));
    assert_eq!(fields[2].0, FieldId(Code::of(PRECIPITATION_DRIEST)));
}

#[test]
fn precipitation_past_the_record_is_clamped() {
    let top = PRECIPITATION_RANGE.1;
    let rain = Rain::from_fn(2, |s, k| if k == 0 && s == 3 { 2.0 * top } else { 1e-6 });
    let (fields, clamped) = precipitation_fields(&wetness(&rain));
    assert_eq!(clamped, 1);
    let Values::F32(wet) = &fields[1].1.values else {
        panic!("f32")
    };
    assert_eq!(wet[0], top);
    assert_eq!(wet[1], 1e-6);
    let Values::F32(dry) = &fields[2].1.values else {
        panic!("f32")
    };
    assert_eq!(dry, &[1e-6, 1e-6]);
}

#[test]
fn a_value_within_half_a_step_of_the_top_counts_on_a_miss_and_on_a_hit() {
    let (low, top) = PRECIPITATION_RANGE;
    let step = (top - low) / Storage::STEPS;
    // A third of a step below the top is stored at the top; a whole step
    // below is not. The hit path reads the stored bytes with the same rule.
    let near = top - step / 3.0;
    let far = top - step;
    let rain = Rain::from_fn(3, |s, k| match (k, s) {
        (0, 3) => near,
        (1, 3) => far,
        _ => 1e-6,
    });
    let (_, clamped) = precipitation_fields(&wetness(&rain));
    assert_eq!(clamped, 1);
    assert!(Storage::is_stored_at_top(low, top, near));
    assert!(!Storage::is_stored_at_top(low, top, far));
}

#[test]
fn the_range_is_the_cherrapunji_month() {
    // Source: WMO-No. 168 (Guide to Hydrological Practices) and the
    // Indian Meteorological Department / BoM record tables: Cherrapunji,
    // July 1861, 9 300 mm in the month.
    let month = f64::from(PRECIPITATION_RANGE.1) * 31.0 * 86_400.0;
    assert!((month - 9300.0).abs() < 1e-3, "{month}");
    assert_eq!(PRECIPITATION_RANGE.0, 0.0);
}
