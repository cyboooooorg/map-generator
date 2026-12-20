// Expected values are the rule of Wiki study 92: an overflowing
// depression ends at the least total change of height (Soille 2004a), found
// here by an exhaustive search; the bowl is the erosion tests' hand-built
// relief, its sizes test parameters, not data.

use super::*;
use crate::grid::Grid;

/// The grid, each cell's area, a dome falling to the sea beyond 2.5 rad
/// from the centre of face 0, with a bowl inside 0.4 rad (the erosion
/// tests' relief), and the sea mask.
fn bowl() -> (Grid, Vec<f64>, Vec<f64>, Vec<u8>) {
    let grid = Grid::new(16);
    let c = grid.point(grid.cell(0, 8, 8));
    let theta: Vec<f64> = (0..grid.cell_count())
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    let height = theta
        .iter()
        .map(|&t| match t {
            t if t > 2.5 => -1000.0,
            t if t < 0.4 => 2000.0 + 1000.0 * t,
            t => 3000.0 * (2.5 - t) / 2.1 + 100.0,
        })
        .collect();
    let sea = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let area = (0..grid.cell_count()).map(|k| grid.area(k)).collect();
    (grid, area, height, sea)
}

fn single(height: &[f64]) -> Vec<f32> {
    height.iter().map(|&h| h as f32).collect()
}

#[test]
fn an_overflowing_bowl_ends_at_the_least_change_of_height() {
    let (grid, area, start, sea) = bowl();
    let around = Around::new(&grid);
    let drainage = Drainage::with(&around, &single(&start), &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1, "one bowl");
    let mut height = start.clone();
    assert!(breach(
        &around,
        &drainage,
        &[true],
        &area,
        &mut height,
        &sea
    ));

    let after = Drainage::with(&around, &single(&height), &sea).unwrap();
    assert!(after.floors().is_empty(), "the bowl is gone");

    // Every change is a fill to one level or a cut to it, so the cost of
    // any level is that of the same rule: search them all.
    let changed: f64 = (0..height.len())
        .map(|k| (height[k] - start[k]).abs() * area[k])
        .sum();
    let floor = &drainage.floors()[0];
    let (low, spill) = (start[floor[0]], f64::from(drainage.level()[floor[0]]));
    let mut path = Vec::new();
    let from = links(&around, &single(&start), &sea);
    let mut k = floor[0];
    while from[k] != u32::MAX && sea[from[k] as usize] == 0 {
        k = from[k] as usize;
        let on_floor = drainage.depression(k) == Some(0);
        path.push((k, on_floor));
        if !on_floor && start[k] < low {
            break;
        }
    }
    let shape = Floor::new(floor, &start, &area);
    let least = (0..=1000)
        .map(|i| low + (spill - low) * f64::from(i) / 1000.0)
        .map(|level| shape.fill(level) + cut(&path, level, &start, &area).0)
        .fold(f64::INFINITY, f64::min);
    assert!(changed <= least * (1.0 + 1e-9), "{changed} against {least}");
    // The bowl's rim is narrow and its floor wide: cutting the rim costs
    // less than filling the floor to its spill.
    assert!(changed < shape.fill(spill));
}

#[test]
fn a_bowl_that_holds_its_lake_keeps_its_floor() {
    let (grid, area, start, sea) = bowl();
    let around = Around::new(&grid);
    let drainage = Drainage::with(&around, &single(&start), &sea).unwrap();
    let mut height = start.clone();
    assert!(!breach(
        &around,
        &drainage,
        &[false],
        &area,
        &mut height,
        &sea
    ));
    assert_eq!(height, start);
}

#[test]
fn the_fill_takes_the_volume_under_the_level() {
    // Two cells of areas 1 and 2 at 0 and 10 m.
    let floor = Floor::new(&[0, 1], &[0.0, 10.0], &[1.0, 2.0]);
    assert_eq!(floor.fill(0.0), 0.0);
    assert_eq!(floor.fill(5.0), 5.0);
    assert_eq!(floor.fill(12.0), 12.0 + 2.0 * 2.0);
}

#[test]
fn a_breach_stops_at_a_closed_depression_downstream() {
    // A corridor along row 8 of face 0, walled at 9 km: the sea at i = 0,
    // a closed basin (i 4 to 6, rim 500 m at i = 3), a saddle at i = 7 and
    // a deeper pit upstream (i 8 to 10) that overflows into the basin.
    let grid = Grid::new(16);
    let mut start = vec![9000.0; grid.cell_count()];
    let mut sea = vec![0; grid.cell_count()];
    let corridor = [
        -1000.0, 100.0, 100.0, 500.0, 200.0, 200.0, 200.0, 1500.0, 0.0, 0.0, 0.0,
    ];
    for (i, &h) in (0..).zip(corridor.iter()) {
        start[grid.cell(0, i, 8)] = h;
    }
    sea[grid.cell(0, 0, 8)] = 1;
    let area: Vec<f64> = (0..grid.cell_count()).map(|k| grid.area(k)).collect();
    let around = Around::new(&grid);
    let drainage = Drainage::with(&around, &single(&start), &sea).unwrap();
    let pit = drainage.depression(grid.cell(0, 9, 8)).unwrap();
    let basin = drainage.depression(grid.cell(0, 5, 8)).unwrap();
    let mut overflowing = vec![false; drainage.floors().len()];
    overflowing[pit] = true;
    let mut height = start.clone();
    assert!(breach(
        &around,
        &drainage,
        &overflowing,
        &area,
        &mut height,
        &sea
    ));

    // The closed basin keeps its floor and its rim.
    for i in 0..=6 {
        let k = grid.cell(0, i, 8);
        assert_eq!(height[k], start[k], "cell {i} of the corridor");
    }
    assert_ne!(basin, pit);
    // The pit now drains into the basin.
    let after = Drainage::with(&around, &single(&height), &sea).unwrap();
    assert_eq!(after.floors().len(), 1, "only the closed basin is left");
}

#[test]
fn a_breach_never_cuts_under_the_sea_floor_it_reaches() {
    // A corridor along row 8 of face 0, walled at 9 km: a sea cell whose
    // floor (300 m) stands above a pit (i 2 to 4, at 0 m) behind a 1 km rim.
    // Cutting the one-cell rim costs less than filling the three-cell pit,
    // so the least change would cut to the pit: the sea floor bounds it.
    let grid = Grid::new(16);
    let mut start = vec![9000.0; grid.cell_count()];
    let mut sea = vec![0; grid.cell_count()];
    for (i, h) in (0..).zip([300.0, 1000.0, 0.0, 0.0, 0.0]) {
        start[grid.cell(0, i, 8)] = h;
    }
    sea[grid.cell(0, 0, 8)] = 1;
    let area: Vec<f64> = (0..grid.cell_count()).map(|k| grid.area(k)).collect();
    let around = Around::new(&grid);
    let drainage = Drainage::with(&around, &single(&start), &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1, "one pit");
    let mut height = start.clone();
    assert!(breach(
        &around,
        &drainage,
        &[true],
        &area,
        &mut height,
        &sea
    ));
    for i in 1..=4 {
        assert_eq!(
            height[grid.cell(0, i, 8)],
            300.0,
            "cell {i} of the corridor"
        );
    }
}
