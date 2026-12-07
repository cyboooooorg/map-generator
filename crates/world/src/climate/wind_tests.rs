use super::*;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const RADIUS: Metre = Metre(1.0e6);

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
        let w = upwind(&odd, RADIUS, &surface, &dry(&odd), Radian(hadley), RADIUS);
        assert_eq!((w.shadow[pole], w.crest[pole]), (0.0, surface[pole]));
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
        self.upwind_over(hadley, window, &dry(&self.grid))
    }

    fn upwind_over(&self, hadley: f64, window: Metre, wet: &[bool]) -> Upwind {
        upwind(
            &self.grid,
            RADIUS,
            &self.surface,
            wet,
            Radian(hadley),
            window,
        )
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
        // Easterlies: the sides swap.
        let e = s.upwind(FRAC_PI_2, s.window);
        for i in -5..=-2 {
            let k = s.at(i);
            assert_eq!((e.shadow[k], e.crest[k]), (2000.0, 2000.0), "cell {i}");
        }
        assert_eq!(e.shadow[s.at(3)], 0.0);
    }
}

#[test]
fn the_wind_turns_over_a_band_round_the_hadley_edge() {
    // #997: the easterlies' and the westerlies' windows meet over one
    // band of `x = sin φ` centred on the edge, so a cell's shadow does
    // not step where the edge crosses its parallel. Cell 3 is in the
    // westerlies' lee (2000 m) and in the easterlies' open air (0 m).
    let south = Scene::new(-PI / 4.0, 0.0);
    for s in scenes().into_iter().chain([south]) {
        let k = s.at(3);
        let x = s.grid.point(k)[2].abs();
        for (offset, share) in [
            (-0.5, 0.0),
            (-0.25, 0.25),
            (0.0, 0.5),
            (0.25, 0.75),
            (0.5, 1.0),
        ] {
            let edge = (x - offset * BAND_WIDTH).asin();
            let u = s.upwind(edge, s.window);
            let expected = 2000.0 * share;
            assert!(
                (f64::from(u.shadow[k]) - expected).abs() < 1e-3,
                "offset {offset}: shadow {} against {expected}",
                u.shadow[k]
            );
            assert_eq!(u.crest[k] - s.surface[k], u.shadow[k], "offset {offset}");
        }
    }
}

#[test]
fn a_hadley_cell_up_to_the_pole_leaves_no_westerlies() {
    // A slow rotator's edge is capped at the pole: the easterlies cover
    // the hemisphere, the band round the edge included.
    let s = Scene::new(80_f64.to_radians(), 0.0);
    let u = s.upwind(FRAC_PI_2, s.window);
    assert_eq!(u.shadow[s.at(3)], 0.0);
    assert_eq!(u.shadow[s.at(-3)], 2000.0);
}

#[test]
fn a_cell_that_is_its_own_crest_casts_no_shadow_in_the_band() {
    // Both winds' crests are the cell's own height: the mix gives it
    // back exactly, so no shadow of an ulp either way.
    let mut s = Scene::new(PI / 4.0, 0.0);
    s.surface.fill(3071.37);
    for i in 0..40 {
        let edge = (FRAC_PI_4 - 0.05 + 0.0025 * f64::from(i)).min(1.5);
        let u = s.upwind(edge, s.window);
        assert!(u.shadow.iter().all(|&d| d == 0.0), "edge {edge}");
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

/// The sweep against the walk it replaced, on ridges one cell wide.
///
/// The sweep samples each cell's window from the parallel nearest it (up
/// to half a sample away in latitude), from the sample nearest its
/// longitude (up to half a sample away along the parallel), with a window
/// rounded to whole samples of the ring (whose step is at most a sample).
/// So the bound: every cell's crest and shadow are the walk's, or else the
/// walk's from a start moved by at most half a sample in latitude and one
/// sample in longitude with a window one sample shorter or longer; and
/// the moved ones stay a small share of the cells (1.7 % here, asserted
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
    );
    let crest_from = |p: [f64; 3], k: usize, east: bool, r: f64| {
        walk_window(&grid, p, k, east, r)
            .iter()
            .fold(surface[k], |a, &c| a.max(surface[c]))
    };
    let mut moved = 0;
    for (k, (&crest, &shadow)) in new.crest.iter().zip(&new.shadow).enumerate() {
        let p = grid.point(k);
        let east = p[2].abs() < hadley.sin();
        assert_eq!(shadow, crest - surface[k], "cell {k}");
        // Within a half band of the edge the two winds' crests mix
        // (#997, `the_wind_turns_over_a_band_round_the_hadley_edge`).
        if (p[2].abs() - hadley.sin()).abs() < BAND_WIDTH / 2.0 {
            continue;
        }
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
fn a_sea_gap_resets_the_shadow() {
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
        let w = s.upwind_over(0.0, s.window, &wet);
        // Before the sea the crest's shadow is whole; on the sea and past
        // it, it is gone.
        assert_eq!(w.shadow[s.at(1)], 2000.0);
        for i in 2..=6 {
            assert_eq!(w.shadow[s.at(i)], 0.0, "cell {i}");
        }
        // Without the sea, the same cells keep the crest's shadow.
        let open = s.upwind(0.0, s.window);
        assert_eq!(open.shadow[s.at(5)], 2000.0);
    }
}

/// The sweep against a direct walk of the same ring samples, on varied
/// heights with seas: the shadow walks upwind to the first sea sample
/// within the window, and the crest is the top of that walk.
#[test]
fn the_sweep_matches_a_direct_walk_of_the_ring() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let wet: Vec<bool> = (0..n).map(|k| (k * 13) % 7 == 0).collect();
    let surface: Vec<f32> = (0..n)
        .map(|k| {
            if wet[k] {
                0.0
            } else {
                ((k * 37) % 11) as f32 * 250.0
            }
        })
        .collect();
    let (hadley, window) = (PI / 6.0, Metre(RADIUS.0 * 0.6));
    let w = upwind(&grid, RADIUS, &surface, &wet, Radian(hadley), window);
    let rings = rings(&grid);
    for k in 0..n {
        let p = grid.point(k);
        let h = surface[k];
        let mut top = h;
        if let Some(ring) = &rings[row_of(&grid, p)] {
            let m = ring.cells.len();
            let j = ring.sample_of(p);
            let walk = |east: bool| {
                let (mut top, mut land) = (h, !wet[k]);
                for i in 1..=ring.window(window.0 / RADIUS.0) {
                    let c = ring.cells[if east {
                        (j + i) % m
                    } else {
                        (j + m * i - i) % m
                    }];
                    land &= !wet[c];
                    if land {
                        top = top.max(surface[c]);
                    }
                }
                top
            };
            // The two winds meet over a band round the edge (#997).
            let westerly = ((p[2].abs() - hadley.sin()) / BAND_WIDTH + 0.5).clamp(0.0, 1.0) as f32;
            let from_east = walk(true);
            top = from_east + westerly * (walk(false) - from_east);
        }
        assert_eq!(w.shadow[k], top - h, "cell {k}");
        assert_eq!(w.crest[k], top, "cell {k}");
    }
}
