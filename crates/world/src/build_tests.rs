use super::*;
use crate::Storage;
use crate::relief::Relief;
use science::assert_error_codes;
use science::units::Fraction;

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
        BuildError::Surface(_)
            => BuildError::Surface(SurfaceError::UnknownLiquid)
            => "world.surface.unknown-liquid",
        BuildError::Wind(_)
            => BuildError::Wind(WindError::NoProfile)
            => "world.wind.no-profile",
    });
}

#[test]
fn a_zonal_climate_gives_the_six_climate_fields() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let forcing = uniform_forcing(280.0, 285.0, 0.0065);
    let (fields, notes) = outcome(Ok(forcing), &grid, &relief).unwrap();
    // The forcing has no water cycle: the temperature fields only.
    assert_eq!(notes, [Note::NoWaterCycle]);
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
    assert!(
        matches!(notes[0], Note::TemperatureOutOfRange { .. }),
        "{notes:?}"
    );
}

/// `uniform_forcing` with a water cycle evaporating `flux` kg m-2 s-1
/// everywhere and no net transport, so that the rain is `flux`.
fn wet_forcing(flux: f64) -> Forcing {
    use science::units::{KilogramPerSquareMetreSecond, Radian, WattPerSquareMetre};
    use timeline::{SEASON_STEPS, ZONAL_BANDS, ZonalWater};
    let rows = |k: f64| vec![[KilogramPerSquareMetreSecond(k); SEASON_STEPS]; ZONAL_BANDS];
    let mut forcing = uniform_forcing(280.0, 285.0, 0.0065);
    forcing.water = Some(
        ZonalWater::new(
            rows(flux),
            rows(0.0),
            vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS],
            Radian(0.4),
        )
        .unwrap(),
    );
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
    // Every climate field is one a caller may ask for (`crate::FIELDS`).
    let unlisted: Vec<_> = codes(&fields)
        .into_iter()
        .filter(|code| !crate::FIELDS.contains(&code.as_str()))
        .collect();
    assert!(unlisted.is_empty(), "{unlisted:?}");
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
    assert!(matches!(notes[0], Note::TemperatureOutOfRange { .. }));
}

#[test]
fn rain_past_the_stored_range_is_clamped_and_noted() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let (_, notes) = outcome(Ok(wet_forcing(1e-2)), &grid, &relief).unwrap();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(matches!(notes[0], Note::PrecipitationClamped { .. }));
}

#[test]
fn a_zonal_climate_without_water_says_so_and_a_missing_profile_says_nothing_here() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let none = outcome(Err(ClimateError::NoZonalProfile), &grid, &relief).unwrap();
    assert!(none.0.is_empty() && none.1.is_empty());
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
        None,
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
        ice_sheet_edge: IceEdge::None,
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
        terrain: None,
        cones: vec![0.0; cells],
    }
}

#[test]
fn the_surface_notes_join_the_climate_notes() {
    let grid = Grid::new(1);
    let relief = flat_relief(&grid);
    let surface = water_surface(true);
    let (fields, notes) = climate_outcome(
        Ok(wet_air()),
        &grid,
        Metre(6.371e6),
        &relief.height.values,
        &relief.sea.values,
        Day(365.25),
        Some((&surface, &relief.cones)),
    )
    .unwrap();
    // Definition: a water cycle without plants notes `no-plants` (spec,
    // "Vegetation cover"; `surface::notes`), and the all-sea grid has an
    // outlet.
    assert_eq!(notes, [Note::NoPlants]);
    assert!(fields.iter().any(|(id, _)| id.0.as_str() == LIQUID));
}

/// A relief with sea on the southern hemisphere and land rising with
/// the latitude on the northern one.
fn coast_relief(grid: &Grid) -> Relief {
    let mut relief = flat_relief(grid);
    let (Values::F32(height), Values::U8(sea)) =
        (&mut relief.height.values, &mut relief.sea.values)
    else {
        unreachable!()
    };
    for k in 0..grid.cell_count() {
        let z = grid.point(k)[2];
        if z > 0.0 {
            sea[k] = 0;
            height[k] = (1000.0 * z) as f32;
        }
    }
    relief
}

/// A surface whose liquid is water, liquid or not at its pressure.
fn water_surface(can_be_liquid: bool) -> surface::Forcing {
    surface::Forcing {
        liquid: Some(timeline::LiquidKind::Water),
        plants: false,
        young_lava: Fraction::new(0.0).unwrap(),
        ice_crust: false,
        year: Day(365.25),
        can_be_liquid,
    }
}

/// `wet_forcing` under 1 bar: a water cycle `surface::water` can read.
fn wet_air() -> Forcing {
    let mut forcing = wet_forcing(1e-5);
    forcing.pressure = science::units::Bar(1.0);
    forcing
}

fn erodes(
    forcing: Result<Forcing, ClimateError>,
    surface: Option<surface::Forcing>,
    grid: &Grid,
    relief: &Relief,
) -> bool {
    erosion_water(&forcing, surface.as_ref(), grid, Metre(6.371e6), relief)
        .unwrap()
        .is_some()
}

#[test]
fn the_erosion_runs_on_a_coast_with_a_water_cycle_and_liquid_water() {
    let grid = Grid::new(4);
    let relief = coast_relief(&grid);
    assert!(erodes(
        Ok(wet_air()),
        Some(water_surface(true)),
        &grid,
        &relief
    ));
}

#[test]
fn the_erosion_is_skipped_without_any_of_its_conditions() {
    let grid = Grid::new(4);
    let coast = coast_relief(&grid);
    let mut land = coast.clone();
    land.sea.values = Values::U8(vec![0; grid.cell_count()]);
    let wet = || Ok(wet_air());
    let water = || Some(water_surface(true));
    // No zonal climate.
    assert!(!erodes(
        Err(ClimateError::NoZonalProfile),
        water(),
        &grid,
        &coast
    ));
    // No surface.
    assert!(!erodes(wet(), None, &grid, &coast));
    // Water that cannot be liquid on the surface (#1011).
    assert!(!erodes(wet(), Some(water_surface(false)), &grid, &coast));
    // A surface liquid other than water, even where water could be
    // liquid (#1343), or none.
    for liquid in [Some(timeline::LiquidKind::Hydrocarbons), None] {
        let mut other = water_surface(true);
        other.liquid = liquid;
        assert!(!erodes(wet(), Some(other), &grid, &coast));
    }
    // No sea, then no land.
    assert!(!erodes(wet(), water(), &grid, &land));
    assert!(!erodes(wet(), water(), &grid, &flat_relief(&grid)));
    // No water cycle.
    let mut dry = wet_air();
    dry.water = None;
    assert!(!erodes(Ok(dry), water(), &grid, &coast));
}

#[test]
fn a_skipped_erosion_leaves_the_drawn_relief() {
    // The wiring of `eroded_relief` only: Venus lacks several conditions
    // at once (no liquid, no zonal climate); the tests above take them one
    // by one.
    let mut trace = timeline::Trace::default();
    let state = crate::fixtures::venus_relief_fixture(&mut trace);
    let grid = Grid::new(8);
    let seed = Seed::new(1);
    assert_eq!(
        eroded_relief(&state, seed, &grid).unwrap(),
        relief::generate(&state, seed, &grid).unwrap()
    );
}

#[test]
fn a_drift_past_its_reach_is_noted() {
    assert_eq!(drift_note(0.0), None);
    assert_eq!(drift_note(300.0), None);
    assert_eq!(drift_note(-300.0), None);
    assert_eq!(drift_note(300.5), Some(Note::DriftPastReach { myr: 300.5 }));
    assert_eq!(
        drift_note(-4000.0),
        Some(Note::DriftPastReach { myr: -4000.0 })
    );
}
