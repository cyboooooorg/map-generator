use super::*;
use crate::build::{BuildError, build};
use crate::fixtures::{earth_relief_fixture, giant_fixture};
use science::assert_error_codes;
use science::units::Day;
use timeline::fixtures::leaf;
use timeline::{Designation, EngineVersion, Seed, Trace};

/// The value of `field` in the cell of `grid` at `latitude`, on the prime
/// meridian.
fn at(grid: &Grid, field: &Field, latitude: f64) -> f32 {
    let (z, x) = latitude.to_radians().sin_cos();
    field.values.get_f32(grid.index_of([x, 0.0, z]))
}

#[test]
fn a_gas_giant_lays_its_jet_and_its_bands() {
    let mut trace = Trace::new();
    let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let grid = Grid::new(16);
    let [(zonal, wind), (band, bands)] = fields(&winds(&state, ColdWinds::Gas).unwrap(), &grid);
    assert_eq!((zonal.0.as_str(), band.0.as_str()), (ZONAL, BAND));
    // Source: the mean peak of Jupiter's equatorial jet, 126 m/s (Tollefson
    // et al. 2017); its Equatorial Zone between the jets at 7°, its North and
    // South Equatorial Belts beyond (Ingersoll et al. 2004).
    let equator = at(&grid, &wind, 0.0);
    assert!((equator - 126.0).abs() < 3.0, "{equator} m/s");
    assert_eq!(at(&grid, &bands, 2.0), 2.0);
    assert_eq!(at(&grid, &bands, 12.0), 1.0);
    assert_eq!(at(&grid, &bands, -12.0), 1.0);
}

/// Source: at the equator Neptune blows at 398 m/s against its spin (Soyuer
/// et al. 2023) and Uranus at 40 (Sromovsky et al. 2015), 2 683 and 2 586 m/s
/// being the speeds of their rotation: 9.6 times faster on the same planet.
#[test]
fn an_ice_giant_blows_as_its_profile_says() {
    let mut trace = Trace::new();
    let mut equator = |profile| {
        let state = giant_fixture(&mut trace, PlanetClass::IceGiant, Some(profile));
        let kind = cold_winds(&state).unwrap().unwrap();
        let winds = winds(&state, kind).unwrap();
        winds.at(Degree(0.0)).0
    };
    let (uranus, neptune) = (equator(WindProfile::Uranus), equator(WindProfile::Neptune));
    assert!(
        neptune < 0.0 && (neptune / uranus - 9.6).abs() < 0.5,
        "{uranus} and {neptune} m/s"
    );
}

#[test]
fn a_giant_without_what_its_winds_need_is_refused() {
    let mut trace = Trace::new();
    let mut state = giant_fixture(&mut trace, PlanetClass::MiniNeptune, None);
    let refusal = |state: &PlanetState| {
        let body: Designation = "MGS 12345 b".parse().unwrap();
        let (seed, grid) = (Seed::new(1), Grid::new(1));
        build(state, state, seed, grid, body, EngineVersion(1)).unwrap_err()
    };
    let error = refusal(&state);
    assert!(
        matches!(error, BuildError::Wind(WindError::NoProfile)),
        "{error}"
    );
    state.wind_profile = Some(leaf(&mut trace, "wind", WindProfile::Uranus));
    state.spin.rotation_period = leaf(&mut trace, "day", Day(0.0));
    let error = refusal(&state);
    assert!(
        matches!(error, BuildError::Wind(WindError::OutOfDomain)),
        "{error}"
    );
}

#[test]
fn a_body_with_ground_has_no_winds_here() {
    let mut trace = Trace::new();
    assert_eq!(cold_winds(&earth_relief_fixture(&mut trace)), Ok(None));
}

#[test]
fn a_wind_error_displays_its_code() {
    assert_error_codes!(WindError {
        WindError::NoProfile => WindError::NoProfile => "world.wind.no-profile",
        WindError::OutOfDomain => WindError::OutOfDomain => "world.wind.out-of-domain",
    });
}
