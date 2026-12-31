// Expected values are the rule of Wiki study 104: an overflowing
// depression's outlet is cut to its pit, or to its base level when higher,
// and no cell is raised; the bowl is the erosion tests' hand-built relief,
// its sizes test parameters, not data.

use super::*;
use crate::grid::Grid;
use crate::surface::fill;

/// The grid, a dome falling to the sea beyond 2.5 rad
/// from the centre of face 0, with a bowl inside 0.4 rad (the erosion
/// tests' relief), and the sea mask.
fn bowl() -> (Grid, Vec<f64>, Vec<u8>) {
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
    (grid, height, sea)
}

fn single(height: &[f64]) -> Vec<f32> {
    height.iter().map(|&h| h as f32).collect()
}

fn depressions_of(around: &Around, height: &[f32], sea: &[u8]) -> Depressions {
    let (level, _) = links(around, height, sea);
    assert_eq!(level, fill(around, height, sea), "one filled level");
    Depressions::under(around, height, sea, &level)
}

#[test]
fn an_overflowing_bowl_is_drained_by_its_outlet_alone() {
    let (grid, start, sea) = bowl();
    let around = Around::new(&grid);
    let depressions = depressions_of(&around, &single(&start), &sea);
    assert_eq!(depressions.floors().len(), 1, "one bowl");
    let mut height = start.clone();
    assert!(breach(
        &links(&around, &single(&start), &sea).1,
        &depressions,
        &[true],
        &mut height,
        &sea
    ));

    let after = depressions_of(&around, &single(&height), &sea);
    assert!(after.floors().is_empty(), "the bowl is gone");
    // The bowl's pit stands above the sea: every cell changed is cut to it.
    let pit = start[depressions.floors()[0][0]];
    // Only the cells of the outlet path change.
    let (_, from) = links(&around, &single(&start), &sea);
    let (path, _) = outlet(
        &from,
        &depressions,
        &[true],
        &sea,
        &start,
        0,
        depressions.floors()[0][0],
    );
    for (k, (&now, &was)) in height.iter().zip(&start).enumerate() {
        let cut = path.contains(&k) && was > pit;
        assert_eq!(now, if cut { pit } else { was }, "cell {k}");
    }
}

#[test]
fn a_bowl_that_holds_its_lake_keeps_its_floor() {
    let (grid, start, sea) = bowl();
    let around = Around::new(&grid);
    let depressions = depressions_of(&around, &single(&start), &sea);
    let mut height = start.clone();
    assert!(!breach(
        &links(&around, &single(&start), &sea).1,
        &depressions,
        &[false],
        &mut height,
        &sea
    ));
    assert_eq!(height, start);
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
    let around = Around::new(&grid);
    let depressions = depressions_of(&around, &single(&start), &sea);
    let pit = depressions.at(grid.cell(0, 9, 8)).unwrap();
    let basin = depressions.at(grid.cell(0, 5, 8)).unwrap();
    let mut overflowing = vec![false; depressions.floors().len()];
    overflowing[pit] = true;
    let mut height = start.clone();
    assert!(breach(
        &links(&around, &single(&start), &sea).1,
        &depressions,
        &overflowing,
        &mut height,
        &sea
    ));

    // The closed basin keeps its floor and its rim.
    for i in 0..=6 {
        let k = grid.cell(0, i, 8);
        assert_eq!(height[k], start[k], "cell {i} of the corridor");
    }
    assert_ne!(basin, pit);
    // The saddle is cut to the basin's floor, and the pit under it is not
    // raised.
    assert_eq!(height[grid.cell(0, 7, 8)], 200.0, "the saddle");
    for i in 8..=10 {
        assert_eq!(height[grid.cell(0, i, 8)], 0.0, "cell {i} of the pit");
    }
    // The pit now drains into the basin, one depression with it.
    let after = depressions_of(&around, &single(&height), &sea);
    assert_eq!(after.floors().len(), 1, "only the closed basin is left");
}

#[test]
fn a_breach_runs_through_an_open_depression_downstream() {
    // A corridor along row 8 of face 0, walled at 9 km: the sea at i = 0, a
    // pit at 100 m (i 2 and 3) and one at 300 m (i 6 and 7) that enters the
    // first by its 600 m shoulder (i 4); both overflow.
    let grid = Grid::new(16);
    let mut start = vec![9000.0; grid.cell_count()];
    let mut sea = vec![0; grid.cell_count()];
    let corridor = [-1000.0, 1000.0, 100.0, 100.0, 600.0, 1500.0, 300.0, 300.0];
    for (i, &h) in (0..).zip(corridor.iter()) {
        start[grid.cell(0, i, 8)] = h;
    }
    sea[grid.cell(0, 0, 8)] = 1;
    let around = Around::new(&grid);
    let depressions = depressions_of(&around, &single(&start), &sea);
    assert_eq!(depressions.floors().len(), 2, "two pits");
    let mut height = start.clone();
    assert!(breach(
        &links(&around, &single(&start), &sea).1,
        &depressions,
        &[true, true],
        &mut height,
        &sea
    ));
    // Each outlet is cut to its own pit, in one pass: the upper pit does not
    // stop at the shoulder, which is no base level once the lower one ends.
    let expected = [-1000.0, 100.0, 100.0, 100.0, 300.0, 300.0, 300.0, 300.0];
    for (i, h) in (0..).zip(expected) {
        assert_eq!(height[grid.cell(0, i, 8)], h, "cell {i} of the corridor");
    }
}

#[test]
fn a_breach_never_cuts_under_the_sea_s_surface() {
    // A corridor along row 8 of face 0, walled at 9 km: a sea 1 km deep, and
    // a pit (i 2 to 4) at -500 m behind a 1 km rim. The rim is cut to the
    // sea's surface, 0 m, the river's base level; the pit under it is left
    // for the sediment: raising it would make rock (#1468).
    let grid = Grid::new(16);
    let mut start = vec![9000.0; grid.cell_count()];
    let mut sea = vec![0; grid.cell_count()];
    for (i, h) in (0..).zip([-1000.0, 1000.0, -500.0, -500.0, -500.0]) {
        start[grid.cell(0, i, 8)] = h;
    }
    sea[grid.cell(0, 0, 8)] = 1;
    let around = Around::new(&grid);
    let depressions = depressions_of(&around, &single(&start), &sea);
    assert_eq!(depressions.floors().len(), 1, "one pit");
    let mut height = start.clone();
    assert!(breach(
        &links(&around, &single(&start), &sea).1,
        &depressions,
        &[true],
        &mut height,
        &sea
    ));
    for (i, h) in (0..).zip([-1000.0, 0.0, -500.0, -500.0, -500.0]) {
        assert_eq!(height[grid.cell(0, i, 8)], h, "cell {i} of the corridor");
    }
    let after = depressions_of(&around, &single(&height), &sea);
    assert_eq!(after.floors().len(), 1, "the pit stays a depression");
}
