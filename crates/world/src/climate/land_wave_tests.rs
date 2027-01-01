use super::*;

const RADIUS: Metre = Metre(6.371e6);
/// Earth's Hadley edge, 30 degrees.
const EDGE: Radian = Radian(std::f64::consts::FRAC_PI_6);

fn degrees(grid: &Grid, k: usize) -> (f64, f64) {
    let [x, y, z] = grid.point(k);
    (z.asin().to_degrees(), y.atan2(x).to_degrees())
}

/// A continent between the longitudes `west` and `east`.
fn continent(grid: &Grid, west: f64, east: f64) -> Vec<bool> {
    (0..grid.cell_count())
        .map(|k| (west..east).contains(&degrees(grid, k).1))
        .collect()
}

fn weights(grid: &Grid, land: &[bool], day: f64) -> Vec<f64> {
    land_wave(grid, RADIUS, Day(day), land, &vec![1.0; land.len()], EDGE)
}

/// The mean weight of the land from 20 to 25 degrees of latitude, either
/// side, between two longitudes.
fn mean(grid: &Grid, land: &[bool], weight: &[f64], west: f64, east: f64) -> f64 {
    let cells = (0..land.len()).filter(|&k| {
        let (lat, lon) = degrees(grid, k);
        land[k] && (20.0..25.0).contains(&lat.abs()) && (west..east).contains(&lon)
    });
    let (sum, area) = cells.fold((0.0, 0.0), |(s, a), k| {
        (s + weight[k] * grid.area(k), a + grid.area(k))
    });
    sum / area
}

#[test]
fn the_wave_is_the_steady_state_all_round_the_parallel() {
    let heat: Vec<f64> = (0..50).map(|j| f64::from(u8::from(j % 17 < 6))).collect();
    let step = 0.03;
    let warm = warmth(&heat, step);
    // A sample's warmth is its eastern neighbour's relaxed to its own heat.
    for j in 0..heat.len() {
        let east = warm[(j + 1) % heat.len()];
        let want = heat[j] + (east - heat[j]) * (-step).exp();
        assert!((warm[j] - want).abs() < 1e-12, "sample {j}");
    }
    // A reach without end: the parallel's mean, everywhere.
    let mean = heat.iter().sum::<f64>() / 50.0;
    assert!(warmth(&heat, 0.0).iter().all(|t| (t - mean).abs() < 1e-12));
}

#[test]
fn a_continent_is_wet_in_the_east_and_dry_in_the_west() {
    let grid = Grid::new(64);
    let land = continent(&grid, 0.0, 60.0);
    let w = weights(&grid, &land, 1.0);
    let part = |a, b| mean(&grid, &land, &w, a, b);
    let (west, middle, east) = (part(0.0, 20.0), part(20.0, 40.0), part(40.0, 60.0));
    assert!(west < middle && middle < east, "{west} {middle} {east}");
    assert!(
        (part(0.0, 60.0) - 1.0).abs() < 0.02,
        "the land keeps its rain"
    );
    for k in 0..land.len() {
        let (lat, _) = degrees(&grid, k);
        if !land[k] || !(9.0..36.0).contains(&lat.abs()) {
            assert!(
                (w[k] - 1.0).abs() < 1e-12,
                "nothing at sea nor out of the subtropics"
            );
        }
    }
}

#[test]
fn a_heated_land_to_the_east_dries_the_next_one() {
    // The Sahara west of Asia, across a strait.
    let grid = Grid::new(64);
    let both: Vec<bool> = (0..grid.cell_count())
        .map(|k| {
            let lon = degrees(&grid, k).1;
            (0.0..30.0).contains(&lon) || (40.0..100.0).contains(&lon)
        })
        .collect();
    let w = weights(&grid, &both, 1.0);
    assert!(mean(&grid, &both, &w, 0.0, 30.0) < mean(&grid, &both, &w, 40.0, 100.0));
}

#[test]
fn a_straight_coast_to_the_east_draws_no_line() {
    // A second continent starts north of 20 degrees: the first one's rain
    // changes over the wave's width, not from one cell to the next.
    let grid = Grid::new(128);
    let land: Vec<bool> = (0..grid.cell_count())
        .map(|k| {
            let (lat, lon) = degrees(&grid, k);
            (0.0..40.0).contains(&lon) || (lat > 20.0 && (60.0..120.0).contains(&lon))
        })
        .collect();
    let w = weights(&grid, &land, 1.0);
    for k in 0..land.len() {
        let (lat, lon) = degrees(&grid, k);
        if (10.0..25.0).contains(&lat) && (5.0..35.0).contains(&lon) {
            for j in grid.neighbours(k) {
                assert!(
                    (w[j] / w[k] - 1.0).abs() < 0.12,
                    "{lat} {lon}: {} {}",
                    w[k],
                    w[j]
                );
            }
        }
    }
}

#[test]
fn a_planet_that_hardly_turns_has_no_dry_side() {
    let grid = Grid::new(32);
    let land = continent(&grid, 0.0, 60.0);
    for w in weights(&grid, &land, 1e6) {
        assert!((w - 1.0).abs() < 1e-3, "{w}");
    }
    // Nor has a world without a sea, or without land.
    for all in [true, false] {
        let w = weights(&grid, &vec![all; land.len()], 1.0);
        assert!(w.iter().all(|w| (w - 1.0).abs() < 1e-12));
    }
}

#[test]
fn the_weights_are_the_same_at_any_thread_count() {
    let grid = Grid::new(32);
    let land = continent(&grid, -40.0, 35.0);
    let on = |threads| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build();
        pool.unwrap().install(|| weights(&grid, &land, 1.0))
    };
    assert_eq!(on(1), on(7));
}

#[test]
fn a_land_with_no_rain_to_move_has_a_finite_weight() {
    // An all-land world has no inland rain: an infinite way to the sea.
    let grid = Grid::new(16);
    let dry = vec![0.0; grid.cell_count()];
    let land = continent(&grid, 0.0, 60.0);
    let w = land_wave(&grid, RADIUS, Day(1.0), &land, &dry, EDGE);
    assert!(w.iter().all(|w| w.is_finite()));
}
