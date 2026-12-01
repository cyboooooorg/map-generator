use super::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const RADIUS: Metre = Metre(1.0e6);

/// Definition: a near length so long that the near shadow does not fade
/// over the scenes' windows (the far and near heights then agree).
const NO_FADE: Metre = Metre(f64::INFINITY);

/// No sea anywhere.
fn dry(grid: &Grid) -> Vec<bool> {
    vec![false; grid.cell_count()]
}

fn longitude(p: [f64; 3]) -> f64 {
    p[1].atan2(p[0])
}

fn latitude(p: [f64; 3]) -> f64 {
    p[2].asin()
}

/// Every row's ring, `None` at the poles.
fn rings(grid: &Grid) -> Vec<Option<Ring>> {
    (0..row_count(grid)).map(|r| Ring::new(grid, r)).collect()
}

/// The cells of the window of cell `k`, `k` first, each once, eastward or
/// westward, `cells` cells long: the cells under the samples of its ring
/// (from `rings`) that [`upwind`] reads.
fn window_in(
    grid: &Grid,
    rings: &[Option<Ring>],
    k: usize,
    eastward: bool,
    cells: f64,
) -> Vec<usize> {
    let p = grid.point(k);
    let mut out = vec![k];
    let Some(ring) = &rings[row_of(grid, p)] else {
        return out;
    };
    let m = ring.cells.len();
    let j = ring.sample_of(p);
    for i in 1..=ring.window(cells * cell_angle(grid)) {
        let at = if eastward { j + i } else { j + m * i - i } % m;
        let c = ring.cells[at];
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// [`window_in`] for one cell.
fn window_of(grid: &Grid, k: usize, eastward: bool, cells: f64) -> Vec<usize> {
    window_in(grid, &rings(grid), k, eastward, cells)
}

/// The walk the sweep replaced, kept to compare them: the cells at
/// `(φ_k, λ_k ± j Δλ)` for `j = 1, 2, …`, `Δλ` being the
/// [`sample_angle`] over `cos φ_k`, while the arc stays within `reach`
/// and short of a full turn; a pole point alone. The walk starts from
/// `p`, cell `k`'s centre or a point beside it.
fn walk_window(grid: &Grid, p: [f64; 3], k: usize, eastward: bool, reach: f64) -> Vec<usize> {
    let mut cells = vec![k];
    let ring = p[0].hypot(p[1]);
    if ring < 1e-12 {
        return cells;
    }
    let dlon = sample_angle(grid) / ring;
    let sign = if eastward { 1.0 } else { -1.0 };
    let (sin_lon, cos_lon) = (p[1] / ring, p[0] / ring);
    let (mut j, mut arc) = (1.0, 0.0);
    loop {
        arc += sample_angle(grid);
        if arc > reach || j * dlon >= TAU {
            break;
        }
        let (s, c) = (sign * j * dlon).sin_cos();
        let (x, y) = (cos_lon * c - sin_lon * s, sin_lon * c + cos_lon * s);
        let at = grid.index_of([ring * x, ring * y, p[2]]);
        if !cells.contains(&at) {
            cells.push(at);
        }
        j += 1.0;
    }
    cells
}

#[test]
fn a_window_stays_on_its_parallel() {
    let grid = Grid::new(64);
    let angle = cell_angle(&grid);
    let rings = rings(&grid);
    let mut checked = 0;
    for k in (0..grid.cell_count()).filter(|&k| grid.point(k)[2].abs() < 0.9) {
        for eastward in [true, false] {
            let cells = window_in(&grid, &rings, k, eastward, 40.0);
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
    // A pole has no parallel: a cell nearest it keeps a window of itself.
    assert!(Ring::new(&grid, 0).is_none());
    assert!(Ring::new(&grid, row_count(&grid) - 1).is_none());
    let odd = Grid::new(15);
    let pole = odd.index_of([0.0, 0.0, 1.0]);
    assert_eq!(row_of(&odd, odd.point(pole)), row_count(&odd) - 1);
    let surface: Vec<f32> = (0..odd.cell_count()).map(|k| (k % 7) as f32).collect();
    for hadley in [0.0, FRAC_PI_2] {
        let w = upwind(
            &odd,
            RADIUS,
            &surface,
            &dry(&odd),
            Radian(hadley),
            RADIUS,
            NO_FADE,
        );
        assert_eq!((w.far[pole], w.near[pole]), (0.0, 0.0));
        assert_eq!(w.crest[pole], surface[pole]);
    }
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
        self.upwind_over(hadley, window, &dry(&self.grid), NO_FADE)
    }

    fn upwind_over(&self, hadley: f64, window: Metre, wet: &[bool], near: Metre) -> Upwind {
        upwind(
            &self.grid,
            RADIUS,
            &self.surface,
            wet,
            Radian(hadley),
            window,
            near,
        )
    }

    /// One cell's length along the parallel, m.
    fn cell(&self) -> f64 {
        RADIUS.0 * cell_angle(&self.grid)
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
            assert_eq!((w.far[k], w.crest[k]), (2000.0, 2000.0), "cell {i}");
            assert_eq!(w.near[k], 2000.0, "cell {i}");
        }
        assert_eq!((w.far[s.at(-3)], w.near[s.at(-3)]), (0.0, 0.0));
        // Easterlies: the sides swap.
        let e = s.upwind(FRAC_PI_2, s.window);
        for i in -5..=-2 {
            let k = s.at(i);
            assert_eq!((e.far[k], e.crest[k]), (2000.0, 2000.0), "cell {i}");
        }
        assert_eq!(e.far[s.at(3)], 0.0);
    }
}

#[test]
fn the_window_stops_at_its_length() {
    for s in scenes() {
        let one = Metre(RADIUS.0 * cell_angle(&s.grid));
        let w = s.upwind(0.0, one);
        assert_eq!((w.far[s.at(4)], w.near[s.at(4)]), (0.0, 0.0));
        assert_eq!(w.far[s.at(1)], 2000.0);
    }
}

/// The sweep against the walk it replaced, on ridges one cell wide.
///
/// The sweep samples each cell's window from the parallel nearest it (up
/// to half a sample away in latitude), from the sample nearest its
/// longitude (up to half a sample away along the parallel), with a window
/// rounded to whole samples of the ring (whose step is at most a sample).
/// So the bound: every cell's crest and shadow are the walk's, or else the
/// walk's from a start moved by at most half a sample in latitude and one
/// sample in longitude with a window one sample shorter or longer; and
/// the moved ones stay a small share of the cells (1.8 % here, asserted
/// below 2.5 %), on the cells whose sampled row of cells or window end
/// meets a ridge the other misses.
#[test]
fn the_sweep_reads_what_the_walk_read() {
    let grid = Grid::new(64);
    let (angle, sample) = (cell_angle(&grid), sample_angle(&grid));
    // Ridges one cell wide along five meridians, of five heights.
    let spacing = TAU / 5.0;
    let surface: Vec<f32> = (0..grid.cell_count())
        .map(|k| {
            let p = grid.point(k);
            let lon = longitude(p).rem_euclid(TAU);
            let ridge = (lon / spacing).round();
            let off = (lon - ridge * spacing).abs() * latitude(p).cos();
            if off < angle / 2.0 {
                500.0 * (1.0 + ridge.rem_euclid(5.0) as f32)
            } else {
                0.0
            }
        })
        .collect();
    let (reach, hadley) = (7.0 * angle, PI / 6.0);
    let new = upwind(
        &grid,
        RADIUS,
        &surface,
        &dry(&grid),
        Radian(hadley),
        Metre(RADIUS.0 * reach),
        NO_FADE,
    );
    let crest_from = |p: [f64; 3], k: usize, east: bool, r: f64| {
        walk_window(&grid, p, k, east, r)
            .iter()
            .fold(surface[k], |a, &c| a.max(surface[c]))
    };
    let mut moved = 0;
    for (k, (&crest, &shadow)) in new.crest.iter().zip(&new.far).enumerate() {
        let p = grid.point(k);
        let east = p[2].abs() < hadley.sin();
        assert_eq!(shadow, crest - surface[k], "cell {k}");
        if crest_from(p, k, east, reach) == crest {
            continue;
        }
        moved += 1;
        let (lat, lon) = (latitude(p), longitude(p));
        let row = row_latitude(&grid, row_of(&grid, p));
        let found = [lat - sample / 2.0, lat, row, lat + sample / 2.0]
            .into_iter()
            .any(|lat| {
                [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().any(|d| {
                    let l = lon + d * sample / lat.cos();
                    let q = [lat.cos() * l.cos(), lat.cos() * l.sin(), lat.sin()];
                    [reach - sample, reach, reach + sample]
                        .into_iter()
                        .any(|r| crest_from(q, k, east, r) == crest)
                })
            });
        assert!(found, "cell {k}: the sweep reads {crest}");
    }
    let share = f64::from(moved) / grid.cell_count() as f64;
    assert!(share < 0.025, "{moved} cells moved");
}

#[test]
fn a_sea_gap_resets_the_far_shadow() {
    for s in scenes() {
        // A sea from 1.5 to 3.5 cells east of the ridge, at every latitude.
        let wet: Vec<bool> = (0..s.grid.cell_count())
            .map(|k| {
                let p = s.grid.point(k);
                let dlon = (longitude(p) - s.lon + PI).rem_euclid(TAU) - PI;
                let along = dlon * latitude(p).cos() / cell_angle(&s.grid);
                (1.5..3.5).contains(&along)
            })
            .collect();
        let near = Metre(2.0 * s.cell());
        let w = s.upwind_over(0.0, s.window, &wet, near);
        // Before the sea the crest's shadow is whole; past it, the far
        // shadow is gone and only the near one, faded, is left.
        assert_eq!(w.far[s.at(1)], 2000.0);
        for i in 4..=6 {
            let k = s.at(i);
            assert_eq!(w.far[k], 0.0, "cell {i}");
            assert!(
                w.near[k] > 0.0 && w.near[k] < 2000.0,
                "cell {i}: {}",
                w.near[k]
            );
        }
        // The sea cells themselves keep no far shadow either.
        assert_eq!(w.far[s.at(2)], 0.0);
        // Without the sea, the same cells keep the crest's far shadow.
        let open = s.upwind_over(0.0, s.window, &dry(&s.grid), near);
        assert_eq!(open.far[s.at(5)], 2000.0);
        assert_eq!(open.near[s.at(5)], w.near[s.at(5)]);
    }
}

#[test]
fn the_near_shadow_fades_downwind() {
    for s in scenes() {
        let length = 2.0 * s.cell();
        let w = s.upwind_over(0.0, s.window, &dry(&s.grid), Metre(length));
        let mut last = f32::INFINITY;
        for i in 1..=6 {
            let k = s.at(i);
            let near = w.near[k];
            assert!(near < last, "cell {i}: {near} after {last}");
            assert!(near <= w.far[k], "cell {i}");
            // The ridge's axis is `i` cells upwind; its cells reach up to a
            // cell east of the axis (a centre within half a cell, a cell up
            // to one wide), and the cell's sample is up to half a sample
            // (a quarter of a cell) off: 1.5 cells either way.
            let fade = |cells: f64| 2000.0 * (-cells * s.cell() / length).exp();
            let i = f64::from(i);
            assert!(
                (fade(i + 1.5)..=fade(i - 1.5)).contains(&f64::from(near)),
                "cell {i}: {near}"
            );
            last = near;
        }
    }
}

/// The sweep against a direct walk of the same ring samples, on varied
/// heights with seas: the far shadow walks upwind to the first sea sample
/// within the window, the near one takes the highest faded height of the
/// whole window.
#[test]
fn the_sweep_matches_a_direct_walk_of_the_ring() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let surface: Vec<f32> = (0..n).map(|k| ((k * 37) % 11) as f32 * 250.0).collect();
    let wet: Vec<bool> = (0..n).map(|k| (k * 13) % 7 == 0).collect();
    let surface: Vec<f32> = (0..n)
        .map(|k| if wet[k] { 0.0 } else { surface[k] })
        .collect();
    let (hadley, window, length) = (PI / 6.0, Metre(RADIUS.0 * 0.6), Metre(RADIUS.0 * 0.05));
    let w = upwind(
        &grid,
        RADIUS,
        &surface,
        &wet,
        Radian(hadley),
        window,
        length,
    );
    let rings = rings(&grid);
    for k in 0..n {
        let p = grid.point(k);
        let h = surface[k];
        let (mut far, mut near) = (h, 0.0_f64);
        if let Some(ring) = &rings[row_of(&grid, p)] {
            let m = ring.cells.len();
            let j = ring.sample_of(p);
            let east = p[2].abs() < hadley.sin();
            let mut land = !wet[k];
            for i in 1..=ring.window(window.0 / RADIUS.0) {
                let c = ring.cells[if east {
                    (j + i) % m
                } else {
                    (j + m * i - i) % m
                }];
                land &= !wet[c];
                if land {
                    far = far.max(surface[c]);
                }
                let d = i as f64 * ring.arc * RADIUS.0;
                near = near.max(f64::from(surface[c] - h) * (-d / length.0).exp());
            }
        }
        assert_eq!(w.far[k], far - h, "cell {k}");
        assert!(
            (f64::from(w.near[k]) - near).abs() <= 1e-3,
            "cell {k}: {} vs {near}",
            w.near[k]
        );
    }
}
