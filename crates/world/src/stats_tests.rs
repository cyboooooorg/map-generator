use super::*;

#[test]
fn distances_follow_great_circles() {
    let grid = Grid::new(32);
    let mut sources = vec![false; grid.cell_count()];
    sources[0] = true;
    let d = distance_to(&grid, Metre(1.0), &sources, None);
    let p0 = grid.point(0);
    let anti = (0..grid.cell_count())
        .min_by(|&a, &b| {
            let da: f64 = grid.point(a).iter().zip(p0).map(|(x, y)| x * y).sum();
            let db: f64 = grid.point(b).iter().zip(p0).map(|(x, y)| x * y).sum();
            da.total_cmp(&db)
        })
        .unwrap();
    assert_eq!(d[0], 0.0);
    let pi = std::f64::consts::PI;
    assert!((f64::from(d[anti]) - pi).abs() < 0.02 * pi, "{}", d[anti]);
}

#[test]
fn area_quantile_splits_the_sphere() {
    let grid = Grid::new(32);
    let z: Vec<f32> = (0..grid.cell_count())
        .map(|k| grid.point(k)[2] as f32)
        .collect();
    let one_cell = 2.0 / 32.0;
    assert!(f64::from(area_quantile(&grid, &z, 0.5)).abs() < one_cell);
    assert!((f64::from(area_quantile(&grid, &z, 0.29)) - (2.0 * 0.29 - 1.0)).abs() < one_cell);
}

#[test]
fn area_quantile_handles_the_ends() {
    let grid = Grid::new(1);
    let v = [3.0, -1.0, 2.0, 5.0, 0.0, 4.0];
    assert_eq!(area_quantile(&grid, &v, 0.0), -1.0);
    assert_eq!(area_quantile(&grid, &v, 1.0), 5.0);
}

#[test]
fn area_mean_weights_by_area() {
    let grid = Grid::new(8);
    let v = vec![2.0f32; grid.cell_count()];
    assert!((area_mean(&grid, &v) - 2.0).abs() < 1e-6);
}

#[test]
fn distances_stop_at_their_reach() {
    let grid = Grid::new(32);
    let mut sources = vec![false; grid.cell_count()];
    sources[0] = true;
    let all = distance_to(&grid, Metre(1.0), &sources, None);
    let reach = Metre(1.0);
    let near = distance_to(&grid, Metre(1.0), &sources, Some(reach));
    for (a, b) in all.iter().zip(&near) {
        if f64::from(*a) <= reach.0 {
            assert_eq!(a, b);
        } else {
            assert_eq!(*b, f32::INFINITY);
        }
    }
    assert!(near.iter().any(|d| d.is_infinite()));
}

#[test]
fn distances_take_the_nearest_of_several_sources_and_none_is_infinite() {
    let grid = Grid::new(16);
    let cells = grid.cell_count();
    let (a, b) = (0, cells - 1);
    let only = |k: usize| {
        let mut s = vec![false; cells];
        s[k] = true;
        distance_to(&grid, Metre(1.0), &s, None)
    };
    let (da, db) = (only(a), only(b));
    let mut both = vec![false; cells];
    both[a] = true;
    both[b] = true;
    // By definition of a multi-source search: the nearest source wins.
    let d = distance_to(&grid, Metre(1.0), &both, None);
    for k in 0..cells {
        assert_eq!(d[k], da[k].min(db[k]), "{k}");
    }
    let none = distance_to(&grid, Metre(1.0), &vec![false; cells], None);
    assert!(none.iter().all(|d| d.is_infinite()));
}

#[test]
fn a_faded_field_is_the_largest_of_its_sources() {
    let grid = Grid::new(16);
    let cells = grid.cell_count();
    let (a, b, length) = (0, cells / 2, Metre(0.5));
    let from = |k: usize| {
        let mut s = vec![false; cells];
        s[k] = true;
        distance_to(&grid, Metre(1.0), &s, None)
    };
    let (da, db) = (from(a), from(b));
    let field = |k: usize| match k {
        k if k == a => 3.0,
        k if k == b => 1.0,
        _ => 0.0,
    };
    let points = cell_points(&grid);
    let fade = |v: f32, d: f32| v * (-d / length.0 as f32).exp();
    let out = faded_from(&grid, &points, Metre(1.0), (0..cells).map(field), length);
    for k in 0..cells {
        let want = fade(3.0, da[k]).max(fade(1.0, db[k]));
        assert!((out[k] - want).abs() < 1e-5, "{k}: {} for {want}", out[k]);
    }
    assert!(fade(3.0, da[b]) < 1.0, "both sources count");
    let none = faded_from(&grid, &points, Metre(1.0), (0..cells).map(|_| 0.0), length);
    assert!(none.iter().all(|&v| v == 0.0));
}

#[test]
fn connected_quantile_handles_the_ends_ties_and_a_pit_apart() {
    // Every cell of a one-cell face touches all but the opposite face.
    let grid = Grid::new(1);
    let v = [3.0, -1.0, 2.0, 5.0, 0.0, 4.0];
    assert_eq!(connected_quantile(&grid, &v, 0.0, None), -1.0);
    assert_eq!(connected_quantile(&grid, &v, 1.0, None), 5.0);
    // Equal cells go under together: the set jumps from none to all.
    assert_eq!(connected_quantile(&grid, &[7.0; 6], 0.2, None), 7.0);
    // Faces 0 and 1 are opposite: one face covers a sixth, the pit at 1
    // adds nothing, and the sill at 2 joins both into a half.
    let v = [0.0, 1.0, 2.0, 3.0, 3.0, 3.0];
    assert_eq!(connected_quantile(&grid, &v, 0.3, None), 0.0);
    assert_eq!(connected_quantile(&grid, &v, 0.4, None), 2.0);
}

#[test]
fn connected_quantile_follows_the_set_that_holds_the_cells_given() {
    // Faces 0 and 1 are opposite, apart until the sill at 2 drowns and
    // makes a half. Face 1 is the lower: alone it is the first sixth.
    let grid = Grid::new(1);
    let v = [1.0, 0.0, 2.0, 3.0, 3.0, 3.0];
    let held = [1, 0, 0, 0, 0, 0];
    assert_eq!(connected_quantile(&grid, &v, 0.1, None), 0.0);
    assert_eq!(connected_quantile(&grid, &v, 0.1, Some(&held)), 1.0);
    assert_eq!(connected_quantile(&grid, &v, 0.3, Some(&held)), 1.0);
    // Joined to cells it did not hold, it is still followed.
    assert_eq!(connected_quantile(&grid, &v, 0.4, Some(&held)), 2.0);
    assert_eq!(connected_quantile(&grid, &v, 1.0, Some(&held)), 3.0);
}

#[test]
fn connected_fill_holds_the_volume_between_the_sills() {
    // Faces 0 and 1 are opposite: apart until the sill at 2 drowns, when
    // the volume of the joined set jumps from 2 to 3 face areas.
    let grid = Grid::new(1);
    let v = [0.0, 1.0, 2.0, 3.0, 3.0, 3.0];
    // The depth that spreads `volume` face areas over the six faces.
    let fill = |volume: f64| f64::from(connected_fill(&grid, &v, volume / 6.0));
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} against {b}");
    near(fill(0.0), 0.0);
    near(fill(0.6), 0.6);
    // The pit at 1 takes nothing: its set is apart.
    near(fill(1.5), 1.5);
    // No level holds 2.4 nor 2.7: the nearest side of the sill.
    assert_eq!(fill(2.4), f64::from(2.0_f32.next_down()));
    assert_eq!(fill(2.7), 2.0);
    // Three faces: 3 L - 3; then all six, above the highest.
    near(fill(4.5), 2.5);
    near(fill(60.0), 12.0);
}

#[test]
fn connected_fill_keeps_a_deep_basin_a_broad_one_overtakes() {
    // One cell at -5000 and, apart from it, two at -10 and -9: at -9 the
    // shallow pair becomes the largest set and the volume falls from 4991
    // cells' metres to 1. Asked for 5000, the level under -9 is nearer
    // than the sill at 100, where all the cells join.
    let grid = Grid::new(4);
    // The largest cell, so that no single one overtakes it.
    let deep = (0..grid.cell_count())
        .max_by(|&a, &b| grid.area(a).total_cmp(&grid.area(b)))
        .unwrap();
    let near: Vec<usize> = grid.neighbours(deep).collect();
    let apart = |k: usize| k != deep && !near.contains(&k);
    let (shallow, beside) = (0..grid.cell_count())
        .filter(|&k| apart(k))
        .find_map(|k| Some((k, grid.neighbours(k).find(|&j| apart(j))?)))
        .unwrap();
    let mut v = vec![100.0; grid.cell_count()];
    v[deep] = -5000.0;
    v[shallow] = -10.0;
    v[beside] = -9.0;
    let sphere: f64 = (0..v.len()).map(|k| grid.area(k)).sum();
    let depth = 5000.0 * grid.area(deep) / sphere;
    assert_eq!(connected_fill(&grid, &v, depth), (-9.0_f32).next_down());
}
