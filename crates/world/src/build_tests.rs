use super::*;
use crate::relief::Relief;
use science::assert_error_codes;
use timeline::SystemNumber;

fn number() -> SystemNumber {
    SystemNumber::new(10_001).unwrap()
}

#[test]
fn a_build_error_displays_its_inner_code() {
    assert_error_codes!(BuildError {
        BuildError::Relief(_)
            => BuildError::Relief(ReliefError::NoSurface)
            => "world.relief.no-surface",
        BuildError::Climate(_)
            => BuildError::Climate(ClimateError::UnknownIceEdge)
            => "world.climate.unknown-ice-edge",
        BuildError::World(_)
            => BuildError::World(WorldError::Missing(Code::of("a.b")))
            => "world.missing: field=a.b",
    });
}

#[test]
fn a_zonal_climate_gives_the_six_climate_fields() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let forcing = uniform_forcing(280.0, 285.0, 0.0065);
    let (fields, notes) = outcome(Ok(forcing), &grid, &relief).unwrap();
    // The forcing has no water cycle: the temperature fields only.
    assert_eq!(notes, ["world.climate.no-water-cycle"]);
    let codes: Vec<&str> = fields.iter().map(|(id, _)| id.0.as_str()).collect();
    assert_eq!(
        codes,
        [
            climate::MEAN,
            climate::WARMEST,
            climate::COLDEST,
            climate::SUMMER,
            climate::WARM_SEASON,
            climate::SEA_ICE
        ]
    );
}

#[test]
fn a_temperature_outside_the_stored_range_keeps_the_relief_and_says_so() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let forcing = uniform_forcing(5.0, 5.0, 0.0);
    let (fields, notes) = outcome(Ok(forcing), &grid, &relief).unwrap();
    assert!(fields.is_empty());
    let note = &notes[0];
    assert!(
        note.starts_with("world.climate.temperature-out-of-range: cell="),
        "{note}"
    );
}

/// `uniform_forcing` with a water cycle evaporating `flux` kg m-2 s-1
/// everywhere and no net transport, so that the rain is `flux`.
fn wet_forcing(flux: f64) -> Forcing {
    use science::units::{KilogramPerSquareMetreSecond, Radian};
    use timeline::{SEASON_STEPS, ZONAL_BANDS, ZonalWater};
    let rows = |k: f64| vec![[KilogramPerSquareMetreSecond(k); SEASON_STEPS]; ZONAL_BANDS];
    let mut forcing = uniform_forcing(280.0, 285.0, 0.0065);
    forcing.water = Some(ZonalWater::new(rows(flux), rows(0.0), Radian(0.4)).unwrap());
    forcing
}

#[test]
fn a_water_cycle_adds_the_three_precipitation_fields_and_keeps_them_without_a_temperature() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let rain = [
        climate::PRECIPITATION_MEAN,
        climate::PRECIPITATION_WETTEST,
        climate::PRECIPITATION_DRIEST,
    ];
    let codes = |fields: &[(FieldId, Field)]| -> Vec<String> {
        fields
            .iter()
            .map(|(id, _)| id.0.as_str().to_owned())
            .collect()
    };
    // In range: the temperature fields, then the rain, and no note.
    let (fields, notes) = outcome(Ok(wet_forcing(3e-5)), &grid, &relief).unwrap();
    assert!(notes.is_empty(), "{notes:?}");
    let temperature = [
        climate::MEAN,
        climate::WARMEST,
        climate::COLDEST,
        climate::SUMMER,
        climate::WARM_SEASON,
        climate::SEA_ICE,
    ];
    let halves = [
        climate::PRECIPITATION_SUMMER_MEAN,
        climate::PRECIPITATION_SUMMER_DRIEST,
        climate::PRECIPITATION_SUMMER_WETTEST,
        climate::PRECIPITATION_WINTER_DRIEST,
        climate::PRECIPITATION_WINTER_WETTEST,
    ];
    assert_eq!(
        codes(&fields),
        [
            temperature.as_slice(),
            rain.as_slice(),
            halves.as_slice(),
            [climate::KOPPEN].as_slice()
        ]
        .concat()
    );
}

#[test]
fn an_out_of_range_world_stores_no_class() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let mut forcing = wet_forcing(3e-5);
    forcing.profile = uniform_forcing(5.0, 5.0, 0.0).profile;
    let (fields, notes) = outcome(Ok(forcing), &grid, &relief).unwrap();
    let codes: Vec<&str> = fields.iter().map(|(id, _)| id.0.as_str()).collect();
    assert_eq!(
        codes,
        [
            climate::PRECIPITATION_MEAN,
            climate::PRECIPITATION_WETTEST,
            climate::PRECIPITATION_DRIEST,
        ]
    );
    assert_eq!(notes.len(), 1);
    assert!(notes[0].starts_with("world.climate.temperature-out-of-range"));
}

#[test]
fn rain_past_the_stored_range_is_clamped_and_noted() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let (_, notes) = outcome(Ok(wet_forcing(1e-2)), &grid, &relief).unwrap();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with("world.climate.precipitation-clamped: cells="));
}

#[test]
fn a_zonal_climate_without_water_says_so_and_a_missing_profile_says_nothing_here() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let none = outcome(Err(ClimateError::NoZonalProfile), &grid, &relief).unwrap();
    assert!(none.0.is_empty() && none.1.is_empty());
}

/// A world holding `wettest` (and the mean, unless `mean` is false),
/// quantised as the cache codec stores it (`Storage::quantize`, which
/// `adapters::world_codec` uses).
fn rain_world(wettest: f32, mean: bool) -> World {
    let grid = Grid::new(1);
    let cells = grid.cell_count();
    let body = Designation::planet(number(), 1).unwrap();
    let mut world = World::new(grid, body, 0, EngineVersion(1), EngineVersion(1));
    let (min, max) = climate::PRECIPITATION_RANGE;
    let stored = |v: f32| min + Storage::quantize(min, max, v) / Storage::STEPS * (max - min);
    let field = |v: f32| Field {
        values: Values::F32(vec![stored(v); cells]),
        categorical: false,
        storage: Storage::U16 { min, max },
    };
    if mean {
        let id = FieldId(Code::of(climate::PRECIPITATION_MEAN));
        world.insert(id, field(1e-5)).unwrap();
    }
    let id = FieldId(Code::of(climate::PRECIPITATION_WETTEST));
    world.insert(id, field(wettest)).unwrap();
    world
}

#[test]
fn a_cache_hit_says_the_precipitation_notes_again() {
    let top = climate::PRECIPITATION_RANGE.1;
    let cells = Grid::new(1).cell_count();
    // Clamped cells sit at the top of the range once stored.
    assert_eq!(
        hit_notes(true, &rain_world(top, true)),
        [format!(
            "world.climate.precipitation-clamped: cells={cells}"
        )]
    );
    // A world within the range says nothing.
    assert!(hit_notes(true, &rain_world(top / 2.0, true)).is_empty());
    // No stored precipitation under a forcing that was read: no water cycle.
    let mut dry = rain_world(top / 2.0, false);
    assert_eq!(hit_notes(true, &dry), ["world.climate.no-water-cycle"]);
    // Without a forcing the zonal note already said it.
    assert!(hit_notes(false, &dry).is_empty());
    dry = rain_world(top / 2.0, true);
    assert!(hit_notes(false, &dry).is_empty());
}

#[test]
fn an_unknown_ice_edge_is_fatal() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let error = outcome(Err(ClimateError::UnknownIceEdge), &grid, &relief).unwrap_err();
    assert!(matches!(
        error,
        BuildError::Climate(ClimateError::UnknownIceEdge)
    ));
}

fn outcome(
    forcing: Result<Forcing, ClimateError>,
    grid: &Grid,
    relief: &Relief,
) -> Result<Outcome, BuildError> {
    climate_outcome(
        forcing,
        grid,
        Metre(6.371e6),
        &relief.height.values,
        &relief.sea.values,
        Day(365.25),
    )
}

/// A forcing without ice, at `land` K on land and `sea` K at sea in
/// every band and step.
fn uniform_forcing(land: f64, sea: f64, lapse: f64) -> Forcing {
    use science::radiation::gases::Weights;
    use science::units::{Bar, Kelvin, MetrePerSecondSquared};
    use timeline::{IceEdge, SeasonalProfile, ZONAL_BANDS};
    let rows = |k: f64| -> Vec<[Kelvin; timeline::SEASON_STEPS]> {
        (0..ZONAL_BANDS)
            .map(|_| std::array::from_fn(|_| Kelvin(k)))
            .collect()
    };
    Forcing {
        profile: SeasonalProfile::new(rows(land), rows(sea)).unwrap(),
        ice_edge: IceEdge::None,
        lapse,
        water: None,
        air: Weights::default(),
        pressure: Bar(0.0),
        gravity: MetrePerSecondSquared(9.81),
    }
}

/// A flat relief of an all-sea grid.
fn flat_relief(grid: &Grid) -> Relief {
    let cells = grid.cell_count();
    Relief {
        height: Field {
            values: Values::F32(vec![0.0; cells]),
            categorical: false,
            storage: Storage::Exact,
        },
        sea: Field {
            values: Values::U8(vec![1; cells]),
            categorical: true,
            storage: Storage::Exact,
        },
    }
}
