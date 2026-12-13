// Expected values are the rules of docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md, "Material, in this order", salt in closed basins"; the lakes, Wiki study 80 § 8.2; the closed lake's balance, Huybers, Rupper & Roe 2015 (study 80 § 8.4, #1302); the inputs are hand-built.

use super::*;
use science::surface::runoff_mm;

/// The grid, its centre cell and each cell's angular distance from it.
fn setup() -> (Grid, usize, Vec<f64>) {
    let grid = Grid::new(16);
    let centre = grid.cell(0, 8, 8);
    let c = grid.point(centre);
    let theta = (0..grid.cell_count())
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    (grid, centre, theta)
}

/// The depressions' floors of a height map ([`Drainage::floors`]), none
/// without sea.
fn floors(grid: &Grid, height: &[f32], sea: &[u8]) -> Vec<Vec<usize>> {
    Drainage::new(grid, height, sea).map_or_else(Vec::new, |d| d.floors().to_vec())
}

/// Sea beyond 2.5 rad from the centre.
fn sea(theta: &[f64]) -> Vec<u8> {
    theta.iter().map(|&t| u8::from(t > 2.5)).collect()
}

/// A bowl: rising from the centre to a rim at 2 rad, falling to a sea
/// below every land height.
fn bowl(theta: &[f64]) -> Vec<f32> {
    theta
        .iter()
        .map(|&t| if t > 2.5 { -4.0 } else { t.min(4.0 - t) as f32 })
        .collect()
}

#[test]
fn an_open_slope_has_no_basin() {
    let (grid, _, theta) = setup();
    let height: Vec<f32> = theta.iter().map(|&t| -t as f32).collect();
    assert!(floors(&grid, &height, &sea(&theta)).is_empty());
}

#[test]
fn a_bowl_is_one_basin() {
    let (grid, centre, theta) = setup();
    let height = bowl(&theta);
    let sea = sea(&theta);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1);
    let floor = &drainage.floors()[0];
    assert_eq!(floor[0], centre);
    assert!(floor.windows(2).all(|w| height[w[0]] <= height[w[1]]));
    assert!(floor.iter().all(|&k| theta[k] < 2.0));
    assert!(
        (0..grid.cell_count())
            .filter(|&k| theta[k] < 1.8)
            .all(|k| floor.contains(&k))
    );
    // Its catchment: the floor and the inner slope up to the rim.
    let area = |inside: &dyn Fn(usize) -> bool| -> f64 {
        (0..grid.cell_count())
            .filter(|&k| inside(k))
            .map(|k| grid.area(k))
            .sum()
    };
    let cells: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
    let through = drainage.accumulate(&cells, |_, _| true);
    let catchment: f64 = floor.iter().map(|&k| through[k][0]).sum();
    assert!(catchment > area(&|k| floor.contains(&k)));
    assert!(catchment <= area(&|k| theta[k] <= 2.0 + 0.1));
}

#[test]
fn a_bowl_with_a_notch_drains() {
    let (grid, centre, theta) = setup();
    let mut height = bowl(&theta);
    // A channel along a great circle from the centre, falling to the sea.
    let c = grid.point(centre);
    let cross = |u: [f64; 3], v: [f64; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    // Any axis away from the centre gives the channel's plane.
    let axis = if c[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let normal = cross(c, axis);
    let len = (0..3).map(|a| normal[a] * normal[a]).sum::<f64>().sqrt();
    let normal = normal.map(|v| v / len);
    let ahead = cross(normal, c);
    for k in 0..grid.cell_count() {
        let p = grid.point(k);
        let dot = |v: [f64; 3]| (0..3).map(|a| p[a] * v[a]).sum::<f64>();
        if theta[k] <= 2.5 && dot(normal).abs() < 0.1 && dot(ahead) > 0.0 {
            height[k] = -theta[k] as f32;
        }
    }
    assert!(floors(&grid, &height, &sea(&theta)).is_empty());
}

#[test]
fn no_sea_no_basin() {
    let (grid, _, theta) = setup();
    let none = vec![0; grid.cell_count()];
    assert!(floors(&grid, &bowl(&theta), &none).is_empty());
}

#[test]
fn a_dry_bowl_holds_its_lake_at_its_bottom() {
    let (grid, centre, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let (salty, open) = lake_cells(
        &grid,
        &drainage,
        &lakes(&grid, &drainage, &vec![400.0; n], &vec![1000.0; n]).0,
    );
    assert!(open.iter().all(|&o| !o), "a closed lake does not spill");
    let floor = &drainage.floors()[0];
    let m = floor.iter().take_while(|&&k| salty[k]).count();
    assert!(salty[centre]);
    assert_eq!(
        salty.iter().filter(|&&s| s).count(),
        m,
        "the lake is a prefix of the floor"
    );
    // The steady lake of the routed inflow: every catchment cell's Fu
    // runoff by the share of its water that reaches the floor, less the
    // runoff of the lake's own cells, whose rain enters as rain:
    // Q - r A = (E - P) A.
    let reach = drainage.ending(|k| drainage.depression(k).map(|_| 1.0));
    let r = runoff_mm(400.0, 1000.0);
    let inflow: f64 = (0..n).map(|k| r * grid.area(k) * reach[k]).sum();
    let lake = inflow / (1000.0 - 400.0 + r);
    let covered: f64 = floor[..m].iter().map(|&k| grid.area(k)).sum();
    let largest = (0..n).map(|k| grid.area(k)).fold(0.0, f64::max);
    assert!(
        covered <= lake && lake - covered < largest,
        "{covered} against {lake}"
    );
}

#[test]
fn only_a_dry_bowl_is_closed() {
    let (grid, _, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let closed = |p: f32, pet: f32| -> Vec<bool> {
        lakes(&grid, &drainage, &vec![p; n], &vec![pet; n])
            .0
            .iter()
            .map(Option::is_some)
            .collect()
    };
    assert_eq!(closed(50.0, 2000.0), [true]);
    assert_eq!(closed(1000.0, 800.0), [false]);
}

#[test]
fn a_lake_is_sized_by_its_own_rain_and_evaporation() {
    // The floor's outer cells evaporate three times more than its bottom;
    // the lake, on the bottom, balances with the bottom's E and P, not
    // the floor's means.
    let (grid, _, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let bottom = |k: usize| theta[k] < 1.0;
    let p = vec![400.0; n];
    let pet: Vec<f32> = (0..n)
        .map(|k| if bottom(k) { 1000.0 } else { 3000.0 })
        .collect();
    let (found, _) = lakes(&grid, &drainage, &p, &pet);
    let cells = found[0].as_ref().expect("a closed lake");
    assert!(!cells.is_empty() && cells.iter().all(|&k| bottom(k)));
    let reach = drainage.ending(|k| drainage.depression(k).map(|_| 1.0));
    let inflow: f64 = (0..n)
        .map(|k| runoff_mm(400.0, f64::from(pet[k])) * grid.area(k) * reach[k])
        .sum();
    let r = runoff_mm(400.0, 1000.0);
    let lake = inflow / (1000.0 - 400.0 + r);
    let covered: f64 = cells.iter().map(|&k| grid.area(k)).sum();
    let largest = (0..n).map(|k| grid.area(k)).fold(0.0, f64::max);
    assert!(
        covered <= lake && lake - covered < largest,
        "{covered} against {lake}"
    );
}

#[test]
fn a_wet_bowl_overflows() {
    let (grid, _, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let (salty, open) = lake_cells(
        &grid,
        &drainage,
        &lakes(&grid, &drainage, &vec![1000.0; n], &vec![800.0; n]).0,
    );
    assert!(salty.iter().all(|&s| !s));
    // Filled to its spill level: the whole floor, and nothing else.
    let floor = &drainage.floors()[0];
    assert!(floor.iter().all(|&k| open[k]));
    assert_eq!(open.iter().filter(|&&o| o).count(), floor.len());
}

#[test]
fn a_closed_lake_floods_from_its_pit_not_behind_a_saddle() {
    // Barnes, Callaghan & Wickert 2021 § 3.3: the flood climbs from the
    // pit through neighbours. A second hollow, higher than the lake's
    // first cells but behind a saddle, stays dry while the lake is small.
    let (grid, centre, theta) = setup();
    let mut height = bowl(&theta);
    // A hollow at 0.9 rad (height 0.9 there) dug to 0.05, under the
    // bowl's cells beyond its centre ring.
    let hollow = (0..grid.cell_count())
        .filter(|&k| (theta[k] - 0.9).abs() < 0.05)
        .min()
        .unwrap();
    height[hollow] = 0.05;
    let sea = sea(&theta);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let d = drainage.depression(centre).unwrap();
    assert_eq!(drainage.depression(hollow), Some(d), "one depression");
    // A flood of three cells: the pit and two of its neighbours.
    let mut taken = 0;
    let n = grid.cell_count();
    let (mut rank, mut queued) = (vec![0; n], vec![false; n]);
    let cells = flood(&grid, &drainage, d, &mut rank, &mut queued, |_| {
        taken += 1;
        taken <= 3
    });
    assert_eq!(cells.len(), 3);
    assert!(cells.contains(&centre));
    assert!(
        !cells.contains(&hollow),
        "the hollow behind the saddle stays dry"
    );
    // A plain sort of the floor would have wetted it: it is among the
    // three lowest cells.
    assert!(drainage.floors()[d][..3].contains(&hollow));
}

/// Two basins in a row: a pit perched at the centre, its rim at 1.5,
/// spilling into a ring-shaped basin whose rim, at 1.0, spills to the sea.
pub(in crate::surface) fn cascade(theta: &[f64]) -> Vec<f32> {
    theta
        .iter()
        .map(|&t| {
            (match t {
                t if t < 0.3 => 1.2 + t,
                t if t < 0.8 => 1.5 - (t - 0.3) * 3.0,
                t if t < 1.3 => (t - 0.8) * 2.0,
                t if t <= 2.5 => 1.0 - (t - 1.3) / 1.2,
                _ => -4.0,
            }) as f32
        })
        .collect()
}

#[test]
fn an_overflowing_basin_feeds_the_one_below() {
    let (grid, centre, theta) = setup();
    let (height, sea) = (cascade(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let pit = drainage.depression(centre).unwrap();
    let bottom = (0..grid.cell_count())
        .find(|&k| (theta[k] - 0.8).abs() < 0.05)
        .unwrap();
    let ring = drainage.depression(bottom).unwrap();
    assert_eq!(drainage.floors().len(), 2);
    assert_ne!(pit, ring);
    // Wet over the pit (E <= P: it overflows), dry over the ring.
    let n = grid.cell_count();
    let wet = |k: usize| theta[k] < 0.4;
    let p: Vec<f32> = (0..n).map(|k| if wet(k) { 1000.0 } else { 50.0 }).collect();
    let pet: Vec<f32> = (0..n)
        .map(|k| if wet(k) { 800.0 } else { 2000.0 })
        .collect();
    let (found, through) = lakes(&grid, &drainage, &p, &pet);
    assert_eq!(found[pit], None);
    // The ring's inflow is the runoff of every cell by the share of its
    // water that reaches the ring's floor, the pit's overflow included.
    let reach = drainage.ending(|k| (drainage.depression(k) == Some(ring)).then_some(1.0));
    let runoff = |k: usize| runoff_mm(f64::from(p[k]), f64::from(pet[k])) * grid.area(k);
    let inflow: f64 = (0..n).map(|k| runoff(k) * reach[k]).sum();
    assert!(reach[centre] > 1.0 - 1e-9, "{}", reach[centre]);
    // The ring's lake lies on dry cells: Q - r A = (E - P) A. Here r is
    // negligible (P 50, E 2000): this test checks the pit's overflow
    // reaching the ring; the dry bowl checks the lake's own runoff.
    let cells = found[ring].as_ref().unwrap();
    assert!(!cells.is_empty() && cells.iter().all(|&k| !wet(k)));
    let lake = inflow / (2000.0 - 50.0 + runoff_mm(50.0, 2000.0));
    let covered: f64 = cells.iter().map(|&k| grid.area(k)).sum();
    let largest = (0..n).map(|k| grid.area(k)).fold(0.0, f64::max);
    assert!(
        covered <= lake && lake - covered < largest,
        "{covered} against {lake}"
    );
    let held: f64 = drainage.floors()[ring].iter().map(|&k| through[k]).sum();
    assert!(
        (held / inflow - 1.0).abs() < 1e-9,
        "{held} against {inflow}"
    );
}
