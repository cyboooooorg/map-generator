// Expected values: Freeman's partition (Prescott et al. 2025, eq. 6), the
// analytic specific catchment areas of an outward cone (Prescott et al.
// 2025, eq. 1) and of a plane, with Freeman's errors on both (Table 2),
// Barnes, Lehman & Mulla
// 2014a's flats; the inputs are hand-built grids.

use super::*;

/// Definition: Prescott et al. 2025's test grid, 101 cells a side, and its
/// cone's radius, 50 cells (p. 247, Table 2).
const PRESCOTT_SIDE: i32 = 101;
const PRESCOTT_CONE: f64 = 50.0;

/// Source: Prescott et al. 2025, Table 2, Freeman's MFD (p = 1.1): mean
/// absolute error of the specific catchment area, m, on the outward cone
/// and on the plane oriented 30° (Δx = 1 m).
const PRESCOTT_CONE_MAE: f64 = 0.33;
const PRESCOTT_PLANE_MAE: f64 = 3.55;

/// Source: Prescott et al. 2025, p. 247: on the outward cone Freeman's
/// MFD "overpredicts a values by less than 5 % everywhere".
const PRESCOTT_CONE_OVER: f64 = 0.05;

/// The grid, a cell at the centre of face 0, and each cell's angle from it.
fn setup(n: u32) -> (Grid, usize, Vec<f64>) {
    let grid = Grid::new(n);
    let centre = grid.cell(0, i64::from(n / 2), i64::from(n / 2));
    let points = cell_points(&grid);
    let theta = (0..grid.cell_count())
        .map(|k| angle(&points, centre, k))
        .collect();
    (grid, centre, theta)
}

/// The width of cell `k` (unit sphere): the side of a square of its area.
fn width(grid: &Grid, k: usize) -> f64 {
    grid.area(k).sqrt()
}

/// The specific catchment area of each cell: the area passing through
/// it over its width (unit sphere).
fn specific(drainage: &Drainage, grid: &Grid) -> Vec<f64> {
    let area: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
    drainage
        .accumulate(&area, |_, _, _| 1.0)
        .iter()
        .enumerate()
        .map(|(k, a)| a[0] / width(grid, k))
        .collect()
}

/// The mean of `a` over the cells of Prescott's square grid (cell
/// centres 0 to 100) that `inside` accepts.
fn prescott_mean(inside: impl Fn(f64, f64) -> Option<f64>) -> f64 {
    let (mut sum, mut count) = (0.0, 0.0);
    for i in 0..PRESCOTT_SIDE {
        for j in 0..PRESCOTT_SIDE {
            if let Some(a) = inside(f64::from(i), f64::from(j)) {
                sum += a;
                count += 1.0;
            }
        }
    }
    sum / count
}

#[test]
fn freeman_shares_follow_the_slope_to_the_power_p() {
    let (grid, centre, theta) = setup(16);
    // A cone falling from the centre to a sea beyond 1 rad.
    let height: Vec<f32> = theta.iter().map(|&t| (1.0 - t) as f32).collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 1.0)).collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let k = grid.offset(centre, 3, 1);
    let mut shares = Vec::new();
    drainage.shares(k, &mut shares);
    let total: f64 = shares.iter().map(|s| s.1).sum();
    assert!((total - 1.0).abs() < 1e-12);
    let points = cell_points(&grid);
    let slope = |j: usize| f64::from(height[k] - height[j]) / angle(&points, k, j);
    let lower: Vec<usize> = around(&grid, k)
        .filter(|&j| height[j] < height[k])
        .collect();
    assert_eq!(shares.len(), lower.len());
    let sum: f64 = lower.iter().map(|&j| slope(j).powf(1.1)).sum();
    for &(j, s) in &shares {
        assert!((s - slope(j).powf(1.1) / sum).abs() < 1e-12);
    }
}

#[test]
fn an_outward_cone_drains_as_r_over_2() {
    let n = 256;
    let (grid, _, theta) = setup(n);
    let cell = std::f64::consts::FRAC_PI_2 / f64::from(n);
    let rim = PRESCOTT_CONE * cell;
    let height: Vec<f32> = theta.iter().map(|&t| (rim - t) as f32).collect();
    // The sea two cells past the rim, so that the rim's cells drain as
    // the cone's.
    let sea: Vec<u8> = theta
        .iter()
        .map(|&t| u8::from(t > rim + 2.0 * cell))
        .collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let a = specific(&drainage, &grid);
    // Prescott et al. 2025, eq. 1: a = Δx + r/2; on the unit sphere the
    // cap over its rim, tan(θ/2), for r/2.
    let analytic = |k: usize| width(&grid, k) + (theta[k] / 2.0).tan();
    let cone: Vec<usize> = (0..grid.cell_count()).filter(|&k| theta[k] < rim).collect();
    let mae = cone
        .iter()
        .map(|&k| (a[k] - analytic(k)).abs())
        .sum::<f64>()
        / cone.len() as f64;
    let mean = cone.iter().map(|&k| analytic(k)).sum::<f64>() / cone.len() as f64;
    let prescott = prescott_mean(|i, j| {
        let r = (i - 50.0).hypot(j - 50.0);
        (r <= PRESCOTT_CONE).then_some(1.0 + r / 2.0)
    });
    // Prescott, p. 247: Freeman's MFD "overpredicts a values by less than
    // 5 % everywhere" on the outward cone.
    let over = cone
        .iter()
        .map(|&k| a[k] / analytic(k) - 1.0)
        .fold(f64::MIN, f64::max);
    assert!(over < PRESCOTT_CONE_OVER, "{over}");
    assert!(mae / mean <= PRESCOTT_CONE_MAE / prescott);
}

#[test]
fn a_tilted_plane_drains_without_bands() {
    let n = 128;
    let (grid, centre, theta) = setup(n);
    let cell = std::f64::consts::FRAC_PI_2 / f64::from(n);
    let rim = PRESCOTT_CONE * cell;
    // Face 0's axes are (0, 1, 0) and (0, 0, 1); the slope falls 30° off
    // the first.
    let (c30, s30) = (30_f64.to_radians().cos(), 30_f64.to_radians().sin());
    let u = [0.0, c30, s30];
    let up = |p: [f64; 3]| p[0] * u[0] + p[1] * u[1] + p[2] * u[2];
    let height: Vec<f32> = (0..grid.cell_count())
        .map(|k| {
            if theta[k] > rim {
                -2.0
            } else {
                -up(grid.point(k)) as f32
            }
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > rim)).collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let a = specific(&drainage, &grid);
    // Water runs down the meridians towards the pole u; a meridian's
    // width shrinks as cos φ (φ the latitude, sin φ = p.u). Upslope of p
    // it enters the disc at φ0, so a = (sin φ - sin φ0) / cos φ.
    let c = grid.point(centre);
    let entry = |p: [f64; 3]| {
        // Walk up p's meridian (away from u) to the disc's edge, bisecting.
        let phi = up(p).asin();
        let east = [0, 1, 2].map(|i| p[i] - phi.sin() * u[i]);
        let len = east.iter().map(|x| x * x).sum::<f64>().sqrt();
        let east = east.map(|x| x / len);
        let at = |f: f64| [0, 1, 2].map(|i| f.cos() * east[i] + f.sin() * u[i]);
        let inside = |f: f64| {
            let q = at(f);
            (q[0] * c[0] + q[1] * c[1] + q[2] * c[2]).acos() <= rim
        };
        let (mut lo, mut hi) = (phi, -std::f64::consts::FRAC_PI_2);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if inside(mid) { lo = mid } else { hi = mid }
        }
        (lo, phi)
    };
    let analytic = |k: usize| {
        let (phi0, phi) = entry(grid.point(k));
        width(&grid, k) + (phi.sin() - phi0.sin()) / phi.cos()
    };
    let plane: Vec<usize> = (0..grid.cell_count()).filter(|&k| theta[k] < rim).collect();
    let mae = plane
        .iter()
        .map(|&k| (a[k] - analytic(k)).abs())
        .sum::<f64>()
        / plane.len() as f64;
    let mean = plane.iter().map(|&k| analytic(k)).sum::<f64>() / plane.len() as f64;
    // Prescott's plane fills the square; a = Δx + the length upslope to
    // the square's edge, the slope falling 30° off the x axis.
    let prescott = prescott_mean(|i, j| {
        let (dx, dy) = (-c30, -s30);
        let to_x = if dx < 0.0 { i / -dx } else { (100.0 - i) / dx };
        let to_y = if dy < 0.0 { j / -dy } else { (100.0 - j) / dy };
        Some(1.0 + to_x.min(to_y))
    });
    assert!(mae / mean <= PRESCOTT_PLANE_MAE / prescott);
}

#[test]
fn a_plateau_drains_off_without_lines() {
    let (grid, _, theta) = setup(32);
    let edge = 0.6;
    // A flat cap, then a slope down to a sea; the second cap has a hill
    // in its middle, a higher edge.
    for hill in [0.0, 0.2] {
        let height: Vec<f32> = theta
            .iter()
            .map(|&t| match t {
                t if t < hill => 2.0,
                t if t <= edge => 1.0,
                t => (1.0 + edge - t) as f32,
            })
            .collect();
        let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 1.2)).collect();
        let kept = height.clone();
        let drainage = Drainage::new(&grid, &height, &sea).unwrap();
        assert_eq!(height, kept, "heights untouched");
        // The flat: the cap's cells whose neighbours are all on it.
        let on = |k: usize| theta[k] >= hill && theta[k] <= edge;
        let flat: Vec<usize> = (0..grid.cell_count())
            .filter(|&k| on(k) && around(&grid, k).all(on))
            .collect();
        assert!(flat.len() > 100);
        // Every cell of the flat drains: all its water reaches the sea.
        let reached = drainage.ending(|k| (sea[k] != 0).then_some(1.0));
        let mut shares = Vec::new();
        for &k in &flat {
            assert!(drainage.mask[k] > 0.0);
            assert!((reached[k] - 1.0).abs() < 1e-9, "cell {k}: {}", reached[k]);
            // No line (#408): no cell of the flat sends all its water to
            // one neighbour, so none follows a grid line.
            drainage.shares(k, &mut shares);
            assert!(shares.len() > 1, "cell {k} has one receiver");
        }
    }
}

#[test]
fn the_order_puts_every_cell_before_its_receivers() {
    let (grid, _, theta) = setup(16);
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| {
            if t <= 0.5 {
                1.0
            } else {
                (1.5 - t).max(0.2) as f32
            }
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let mut rank = vec![0; grid.cell_count()];
    for (i, &k) in drainage.order.iter().enumerate() {
        rank[k as usize] = i;
    }
    let mut shares = Vec::new();
    for k in 0..grid.cell_count() {
        drainage.shares(k, &mut shares);
        if sea[k] == 0 {
            assert!(!shares.is_empty(), "land cell {k} drains");
        }
        assert!(shares.iter().all(|&(j, _)| rank[j] > rank[k]));
    }
}

#[test]
fn no_sea_no_drainage() {
    let (grid, _, theta) = setup(8);
    let height: Vec<f32> = theta.iter().map(|&t| t as f32).collect();
    let sea = vec![0; grid.cell_count()];
    assert!(Drainage::new(&grid, &height, &sea).is_none());
}

#[test]
fn the_neighbour_table_holds_each_cells_neighbours_and_angles() {
    // Corners included: the cube's corners repeat a neighbour (#1359).
    let grid = Grid::new(8);
    let (table, points) = (Around::new(&grid), cell_points(&grid));
    for k in 0..grid.cell_count() {
        let expected: Vec<(usize, f64)> = around(&grid, k)
            .map(|j| (j, angle(&points, k, j)))
            .collect();
        assert_eq!(table.of(k).collect::<Vec<_>>(), expected, "cell {k}");
    }
}

#[test]
fn an_overflowing_floor_passes_its_share_of_what_reaches_it() {
    // A dome falling to the sea with a bowl at its top: one floor.
    let (grid, _, theta) = setup(16);
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| match t {
            t if t > 2.5 => -1000.0,
            t if t < 0.4 => (2000.0 + 1000.0 * t) as f32,
            t => (3000.0 * (2.5 - t) / 2.1 + 100.0) as f32,
        })
        .collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1);
    let area: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
    // What the sea receives from the land, and what reached the floor.
    let to_sea = |share: f64| {
        let mut floor = 0.0;
        let through = drainage.accumulate(&area, |_, [total], _| {
            floor = total;
            share
        });
        let sea_in: f64 = (0..grid.cell_count())
            .filter(|&k| sea[k] != 0)
            .map(|k| through[k][0] - area[k][0])
            .sum();
        (sea_in, floor)
    };
    let (all, floor) = to_sea(1.0);
    let (quarter, same) = to_sea(0.25);
    let (none, _) = to_sea(0.0);
    assert_eq!(floor, same, "the floor receives the same either way");
    assert!(((all - quarter) - 0.75 * floor).abs() < 1e-9 * all);
    assert!(((all - none) - floor).abs() < 1e-9 * all);
}
