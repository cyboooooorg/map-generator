use super::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const RADIUS: Metre = Metre(1.0e6);

fn longitude(p: [f64; 3]) -> f64 {
    p[1].atan2(p[0])
}

fn latitude(p: [f64; 3]) -> f64 {
    p[2].asin()
}

/// The window of cell `k`, eastward or westward, `cells` cells long.
fn window_of(grid: &Grid, k: usize, eastward: bool, cells: f64) -> Vec<usize> {
    let mut seen = vec![0; grid.cell_count()];
    let mut out = Vec::new();
    window_cells(
        grid,
        grid.point(k),
        k,
        eastward,
        cells * cell_angle(grid),
        &mut seen,
        &mut out,
    );
    out
}

#[test]
fn a_window_stays_on_its_parallel() {
    let grid = Grid::new(64);
    let angle = cell_angle(&grid);
    let mut checked = 0;
    for k in (0..grid.cell_count()).filter(|&k| grid.point(k)[2].abs() < 0.9) {
        for eastward in [true, false] {
            let cells = window_of(&grid, k, eastward, 40.0);
            assert!(cells.len() > 20, "cell {k}");
            for c in cells {
                let drift = (latitude(grid.point(c)) - latitude(grid.point(k))).abs();
                assert!(drift < angle, "cell {k}: {c} drifts {drift}");
            }
        }
        checked += 1;
    }
    assert!(checked > 20_000);
}

#[test]
fn a_window_goes_the_way_of_its_wind() {
    let grid = Grid::new(32);
    let k = grid.index_of([0.5_f64.sqrt(), 0.0, 0.5_f64.sqrt()]);
    let lon = |c: usize| longitude(grid.point(c));
    let dlon = cell_angle(&grid) / 0.5_f64.sqrt();
    let east = window_of(&grid, k, true, 4.0);
    let west = window_of(&grid, k, false, 4.0);
    assert_eq!(east[0], k);
    assert!(east[1..].iter().all(|&c| lon(c) > lon(k) + 0.4 * dlon));
    assert!(west[1..].iter().all(|&c| lon(c) < lon(k) - 0.4 * dlon));
}

#[test]
fn a_window_takes_a_parallel_once_and_a_pole_point_alone() {
    let grid = Grid::new(16);
    let k = grid.index_of([0.5_f64.sqrt(), 0.0, 0.5_f64.sqrt()]);
    let all = window_of(&grid, k, true, 1.0e6);
    let mut sorted = all.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), all.len());
    // Round the parallel: about 2 pi cos(45 deg) cells, and the rows beside
    // it where it crosses a row boundary.
    let expected = std::f64::consts::TAU * 0.5_f64.sqrt() / cell_angle(&grid);
    assert!(
        (0.8 * expected..1.4 * expected).contains(&(all.len() as f64)),
        "{}",
        all.len()
    );
    // A point on the axis has no parallel.
    let mut seen = vec![0; grid.cell_count()];
    let mut out = Vec::new();
    window_cells(&grid, [0.0, 0.0, 1.0], 0, true, 1.0, &mut seen, &mut out);
    assert_eq!(out, vec![0]);
}

/// The ridge scene on `Grid::new(32)`: cells on a parallel, `at(i)` being
/// `i` cells along it from the ridge's meridian, and the heights, 0
/// except a ridge of 2000 m one cell wide along that meridian.
struct Scene {
    grid: Grid,
    surface: Vec<f32>,
    window: Metre,
    lat: f64,
    lon: f64,
}

impl Scene {
    /// The scene whose ridge is on longitude `lon` and whose cells of
    /// interest are on latitude `lat`.
    fn new(lat: f64, lon: f64) -> Scene {
        let grid = Grid::new(32);
        let half = cell_angle(&grid) / 2.0;
        let surface = (0..grid.cell_count())
            .map(|k| {
                let p = grid.point(k);
                let dlon = (longitude(p) - lon + PI).rem_euclid(TAU) - PI;
                // The cell's own width along the parallel, over two.
                if dlon.abs() * latitude(p).cos() < half {
                    2000.0
                } else {
                    0.0
                }
            })
            .collect();
        let window = Metre(RADIUS.0 * 7.0 * cell_angle(&grid));
        Scene {
            grid,
            surface,
            window,
            lat,
            lon,
        }
    }

    /// The cell `i` cells east of the ridge's axis on the parallel.
    fn at(&self, i: i32) -> usize {
        let lon = self.lon + f64::from(i) * cell_angle(&self.grid) / self.lat.cos();
        let c = self.lat.cos();
        self.grid
            .index_of([c * lon.cos(), c * lon.sin(), self.lat.sin()])
    }

    fn upwind(&self, hadley: f64, window: Metre) -> Upwind {
        upwind(&self.grid, RADIUS, &self.surface, Radian(hadley), window)
    }
}

/// Mid-latitude, and on the cube's corner (longitude 45 degrees, latitude
/// `atan(1/sqrt 2)`), where the cells are the smallest.
fn scenes() -> [Scene; 2] {
    [
        Scene::new(PI / 4.0, 0.0),
        Scene::new((0.5_f64).sqrt().atan(), PI / 4.0),
    ]
}

#[test]
fn a_one_cell_ridge_is_never_missed() {
    for s in scenes() {
        assert_eq!(s.surface[s.at(0)], 2000.0);
        assert!(s.surface.iter().filter(|&&h| h > 0.0).count() > 10);
        // Westerlies: the lee is east of the ridge.
        let w = s.upwind(0.0, s.window);
        for i in 2..=5 {
            let k = s.at(i);
            assert_eq!((w.shadow[k], w.crest[k]), (2000.0, 2000.0), "cell {i}");
        }
        assert_eq!(w.shadow[s.at(-3)], 0.0);
        assert_eq!(w.rise[s.at(0)], 2000.0);
        // Easterlies: the sides swap.
        let e = s.upwind(FRAC_PI_2, s.window);
        for i in -5..=-2 {
            let k = s.at(i);
            assert_eq!((e.shadow[k], e.crest[k]), (2000.0, 2000.0), "cell {i}");
        }
        assert_eq!(e.shadow[s.at(3)], 0.0);
        assert_eq!(e.rise[s.at(0)], 2000.0);
    }
}

#[test]
fn the_window_stops_at_its_length() {
    for s in scenes() {
        let one = Metre(RADIUS.0 * cell_angle(&s.grid));
        let w = s.upwind(0.0, one);
        assert_eq!(w.shadow[s.at(4)], 0.0);
        assert_eq!(w.shadow[s.at(1)], 2000.0);
    }
}
