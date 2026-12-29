use super::*;
use crate::climate::tests::{forcing, profile};
use science::units::{KilogramPerSquareMetreSecond, WattPerSquareMetre};
use timeline::ZonalWater;

const RADIUS: Metre = Metre(6.371e6);

/// Earth's Hadley edge, 30 degrees.
const EDGE: f64 = std::f64::consts::FRAC_PI_6;

/// A sea 30 K colder at the poles than at the equator, with a water cycle.
fn earth_sea() -> Forcing {
    sea_of(305.0, EDGE)
}

/// The same with `equator` K at the equator and its Hadley edge at `edge`.
fn sea_of(equator: f64, edge: f64) -> Forcing {
    let sea = |b: usize, _| {
        let x = (b as f64 + 0.5) * crate::climate::BAND_WIDTH - 1.0;
        equator - 30.0 * x * x
    };
    let flux = || vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS];
    let heat = vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS];
    let water = ZonalWater::new(flux(), flux(), heat, Radian(edge)).unwrap();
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
    // The same with a ring of open sea from 15 to 24 degrees.
    let ring = |lat: f64, lon: f64| lat.abs() > 24.0 || lat.abs() < 15.0 && wall(lat, lon);
    assert!(none(&earth_sea(), &mask(&grid, ring)));
    // A strait 1100 km wide at the equator between two continents.
    let strait = |_: f64, lon: f64| lon.abs() > 5.0;
    assert!(none(&earth_sea(), &mask(&grid, strait)));
    // A Hadley cell up to the pole, over an open polar sea.
    let polar = |lat: f64, lon: f64| lat.abs() < 60.0 && wall(lat, lon);
    let slow = sea_of(305.0, std::f64::consts::FRAC_PI_2);
    assert!(none(&slow, &mask(&grid, polar)));
    assert!(!none(&earth_sea(), &mask(&grid, polar)));
    // A sea at the freezing point everywhere under its ice.
    assert!(none(&sea_of(270.0, EDGE), &sea));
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
fn an_ocean_across_longitude_0_is_like_any_other() {
    // Slanted coasts, 2 degrees of longitude per degree of latitude: the
    // ocean's west coast crosses longitude 0 at 20 degrees north, so the
    // parallels on each side of it start a turn apart.
    let grid = Grid::new(48);
    let field = |turn: f64| {
        let land = move |lat: f64, lon: f64| (lon - turn - 2.0 * lat).rem_euclid(360.0) < 60.0;
        currents(&earth_sea(), &grid, RADIUS, &mask(&grid, land))
    };
    // Half a turn maps the grid onto itself, but not the samples of a
    // parallel, a cell apart at most.
    let (across, away) = (field(-100.0), field(80.0));
    for lat in [10.0, 15.0, 25.0] {
        for past in [65.0, 90.0, 270.0, 355.0] {
            let lon = past + 2.0 * lat;
            let a = at(&grid, &across, lat, lon - 100.0);
            let b = at(&grid, &away, lat, lon + 80.0);
            assert!(a != 0.0 && (a - b).abs() < 0.1, "{lat} {past}: {a} {b}");
        }
    }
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
    // Half: a bare cut would put all of it between two rows; study 110 § 5
    // finds an eighth on Earth.
    assert!(step < 0.5 * cut, "{step} against {cut}");
}

#[test]
fn a_gulf_does_not_take_the_ocean_across_an_isthmus() {
    // An isthmus from 20 to 23 degrees north, a gulf 800 km wide past it.
    let grid = Grid::new(96);
    let gulf = |lat: f64, lon: f64| {
        let inside = (23.0..29.0).contains(&lat) && (-20.0..-12.0).contains(&lon);
        wall(lat, lon) || lat > 20.0 && (-40.0..0.0).contains(&lon) && !inside
    };
    let out = currents(&earth_sea(), &grid, RADIUS, &mask(&grid, gulf));
    assert_eq!(at(&grid, &out, 25.0, -16.0), 0.0);
    assert!(at(&grid, &out, 18.0, -16.0) < -0.5);
}

#[test]
fn the_map_gives_the_law_and_every_step_takes_it() {
    let grid = Grid::new(96);
    let sea = mask(&grid, wall);
    let forcing = earth_sea();
    let out = currents(&forcing, &grid, RADIUS, &sea);
    // 25 degrees, on the west coast: dT/dphi = -30 sin(2 phi) K/rad. The
    // average over 5 degrees and the grid stay within a tenth of it.
    let latitude = 25_f64.to_radians();
    let law = anomaly(
        -30.0 * (2.0 * latitude).sin(),
        Radian(latitude),
        Radian(EDGE),
        // 1.5 degrees of longitude past the coast, of an ocean of 300.
        1.5 / 300.0,
    );
    let map = f64::from(at(&grid, &out, 25.0, 61.5));
    assert!((map - law).abs() < 0.1 * law, "{map} against {law}");
    let n = grid.cell_count();
    let steps = crate::climate::Steps::from_fn(n, |s, _| 280.0 + s as f32);
    let warmed = steps.clone().with_currents(&out);
    for s in 0..SEASON_STEPS {
        assert!((0..n).all(|k| warmed.at(s, k) == steps.at(s, k) + out[k]));
    }
}

#[test]
fn the_currents_do_not_depend_on_the_thread_count() {
    let grid = Grid::new(48);
    let sea = mask(&grid, wall);
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        let out = pool
            .build()
            .unwrap()
            .install(|| currents(&earth_sea(), &grid, RADIUS, &sea));
        out.iter().map(|a| a.to_bits()).collect::<Vec<_>>()
    };
    let one = on(1);
    assert_eq!(one, on(2));
    assert_eq!(one, on(7));
}
