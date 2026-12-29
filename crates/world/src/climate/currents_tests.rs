use super::*;
use crate::climate::tests::{forcing, profile};
use science::units::{KilogramPerSquareMetreSecond, WattPerSquareMetre};
use timeline::ZonalWater;

const RADIUS: Metre = Metre(6.371e6);

/// Earth's Hadley edge, 30 degrees.
const EDGE: f64 = std::f64::consts::FRAC_PI_6;

/// A sea 30 K colder at the poles than at the equator, with a water cycle.
fn earth_sea() -> Forcing {
    let sea = |b: usize, _| {
        let x = (b as f64 + 0.5) * crate::climate::BAND_WIDTH - 1.0;
        305.0 - 30.0 * x * x
    };
    let flux = || vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS];
    let heat = vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS];
    let water = ZonalWater::new(flux(), flux(), heat, Radian(EDGE)).unwrap();
    Forcing {
        water: Some(water),
        ..forcing(profile(sea, sea), 0.0)
    }
}

/// The sea mask with land where `land(latitude, longitude)`, in degrees.
fn mask(grid: &Grid, land: impl Fn(f64, f64) -> bool) -> Vec<u8> {
    (0..grid.cell_count())
        .map(|k| {
            let [x, y, z] = grid.point(k);
            u8::from(!land(z.asin().to_degrees(), y.atan2(x).to_degrees()))
        })
        .collect()
}

fn at(grid: &Grid, field: &[f32], latitude: f64, longitude: f64) -> f32 {
    let ((z, ring), (s, c)) = (
        latitude.to_radians().sin_cos(),
        longitude.to_radians().sin_cos(),
    );
    field[grid.index_of([ring * c, ring * s, z])]
}

/// A continent from pole to pole between 0 and 60 degrees east.
fn wall(_: f64, longitude: f64) -> bool {
    (0.0..60.0).contains(&longitude)
}

#[test]
fn an_ocean_is_cold_in_the_east_and_warm_in_the_west_then_the_reverse() {
    let grid = Grid::new(48);
    let sea = mask(&grid, wall);
    let out = currents(&earth_sea(), &grid, RADIUS, &sea);
    for side in [1.0, -1.0] {
        // West coast at 65 east, east coast at 5 west.
        let (west, east) = (
            |lat| at(&grid, &out, side * lat, 65.0),
            |lat| at(&grid, &out, side * lat, -5.0),
        );
        assert!(west(25.0) > 0.5 && east(25.0) < -0.5);
        assert!(west(55.0) < -0.5 && east(55.0) > 0.5);
    }
    // Each parallel keeps its mean: so does the sea, to the grid's noise.
    let mean: f64 = (0..out.len())
        .map(|k| grid.area(k) * f64::from(out[k]))
        .sum::<f64>()
        / (4.0 * std::f64::consts::PI);
    assert!(mean.abs() < 0.05, "{mean}");
    assert!((0..out.len()).all(|k| sea[k] == 1 || out[k] == 0.0));
}

#[test]
fn no_gyre_without_a_continent_the_westerlies_or_a_water_sea() {
    let grid = Grid::new(48);
    let none = |forcing: &Forcing, sea: &[u8]| {
        currents(forcing, &grid, RADIUS, sea)
            .iter()
            .all(|&a| a == 0.0)
    };
    let sea = mask(&grid, wall);
    assert!(none(&earth_sea(), &mask(&grid, |_, _| false)));
    // Greenland's 2 million km2 bound no ocean.
    let island = |lat: f64, lon: f64| lat.abs() < 6.0 && lon.abs() < 6.0;
    assert!(none(&earth_sea(), &mask(&grid, island)));
    // An ocean closed at 24 degrees, short of the westerlies at 30.
    let closed = |lat: f64, lon: f64| wall(lat, lon) || lat.abs() > 24.0;
    assert!(none(&earth_sea(), &mask(&grid, closed)));
    let dry = Forcing {
        water: None,
        ..earth_sea()
    };
    assert!(none(&dry, &sea));
    let other = Forcing {
        other_sea: true,
        ..earth_sea()
    };
    assert!(none(&other, &sea));
    assert!(!none(&earth_sea(), &sea));
}

#[test]
fn the_tip_of_a_continent_leaves_no_cut_in_the_sea() {
    // A second continent halves the ocean north of 25 degrees south only.
    let grid = Grid::new(96);
    let two = |lat: f64, lon: f64| wall(lat, lon) || lat > -25.0 && !(-150.0..150.0).contains(&lon);
    let out = currents(&earth_sea(), &grid, RADIUS, &mask(&grid, two));
    // West of the second continent, across the parallel of its tip.
    let step = (0..60)
        .map(|i| -40.0 + f64::from(i) / 2.0)
        .map(|lat| (at(&grid, &out, lat, 140.0) - at(&grid, &out, lat + 1.0, 140.0)).abs())
        .fold(0.0, f32::max);
    let cut = (at(&grid, &out, -35.0, 140.0) - at(&grid, &out, -15.0, 140.0)).abs();
    assert!(cut > 1.0, "the two seas differ: {cut}");
    assert!(step < 0.5 * cut, "{step} against {cut}");
}
