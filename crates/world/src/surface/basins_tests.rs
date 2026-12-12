// Expected values are the rules of docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md, "Material, in this order", salt in closed basins"; the inputs are hand-built.

use super::*;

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
    assert!(basins(&grid, &height, &sea(&theta)).is_empty());
}

#[test]
fn a_bowl_is_one_basin() {
    let (grid, centre, theta) = setup();
    let height = bowl(&theta);
    let found = basins(&grid, &height, &sea(&theta));
    assert_eq!(found.len(), 1);
    let floor = &found[0].floor;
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
    assert!(found[0].area > area(&|k| floor.contains(&k)));
    assert!(found[0].area <= area(&|k| theta[k] <= 2.0 + 0.1));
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
    assert!(basins(&grid, &height, &sea(&theta)).is_empty());
}

#[test]
fn no_sea_no_basin() {
    let (grid, _, theta) = setup();
    let none = vec![0; grid.cell_count()];
    assert!(basins(&grid, &bowl(&theta), &none).is_empty());
}

#[test]
fn a_dry_bowl_holds_salt_at_its_bottom() {
    let (grid, centre, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let found = basins(&grid, &height, &sea);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let salty = salt(
        &grid,
        drainage.floors(),
        &lakes(&grid, &drainage, &vec![50.0; n], &vec![2000.0; n]),
    );
    let floor = &found[0].floor;
    let m = floor.iter().take_while(|&&k| salty[k]).count();
    assert!(salty[centre]);
    assert_eq!(
        salty.iter().filter(|&&s| s).count(),
        m,
        "salt is a prefix of the floor"
    );
    let lake = lake_share(RUNOFF_SHARE, 50.0, 2000.0).unwrap() * found[0].area;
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
            .iter()
            .map(Option::is_some)
            .collect()
    };
    assert_eq!(closed(50.0, 2000.0), [true]);
    assert_eq!(closed(1000.0, 800.0), [false]);
}

#[test]
fn a_wet_bowl_overflows() {
    let (grid, _, theta) = setup();
    let (height, sea) = (bowl(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let salty = salt(
        &grid,
        drainage.floors(),
        &lakes(&grid, &drainage, &vec![1000.0; n], &vec![800.0; n]),
    );
    assert!(salty.iter().all(|&s| !s));
}
