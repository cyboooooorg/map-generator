use super::*;

const RADIUS: Metre = Metre(6.371e6);

/// The longitude of a cell, degrees east.
fn longitude(grid: &Grid, k: usize) -> f64 {
    let [x, y, _] = grid.point(k);
    y.atan2(x).to_degrees()
}

/// A land from 0 to `width` degrees east, a sea 3 K too warm on its west
/// side and 3 K too cold on its east side.
fn between(grid: &Grid, width: f64) -> (Vec<u8>, Vec<f32>) {
    (0..grid.cell_count())
        .map(|k| {
            let l = longitude(grid, k);
            match (0.0..width).contains(&l) {
                true => (0, 0.0),
                false if (-90.0..0.0).contains(&l) => (1, 3.0),
                false => (1, -3.0),
            }
        })
        .unzip()
}

#[test]
fn the_air_takes_the_seas_anomaly_near_the_shore_only() {
    let grid = Grid::new(128);
    let (sea, currents) = between(&grid, 60.0);
    let out = coastal_air(&grid, RADIUS, &sea, &currents);
    // 3 K times exp(-d / 50 km); a cell is about 80 km wide.
    let (mut west, mut inner, mut east) = (0, 0, 0);
    for k in (0..grid.cell_count()).filter(|&k| grid.point(k)[2].abs() < 0.1) {
        let l = longitude(&grid, k);
        if sea[k] == 1 {
            assert_eq!(out[k], currents[k]);
        } else if l < 1.0 {
            assert!((0.3..3.0).contains(&out[k]), "{l}: {}", out[k]);
            west += 1;
        } else if (10.0..50.0).contains(&l) {
            assert!(out[k].abs() < 0.01, "{l}: {}", out[k]);
            inner += 1;
        } else if l > 59.0 {
            assert!((-3.0..-0.3).contains(&out[k]), "{l}: {}", out[k]);
            east += 1;
        }
    }
    assert!(west > 0 && inner > 0 && east > 0);
}

#[test]
fn a_narrow_land_goes_from_the_warm_sea_to_the_cold_one() {
    let grid = Grid::new(256);
    let (sea, currents) = between(&grid, 2.0);
    let out = coastal_air(&grid, RADIUS, &sea, &currents);
    let mut row: Vec<(f64, f32)> = (0..grid.cell_count())
        .filter(|&k| sea[k] == 0 && (0.0..0.005).contains(&grid.point(k)[2]))
        .map(|k| (longitude(&grid, k), out[k]))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    // About 220 km of land: it cools all the way, from one sea to the other.
    assert!(row.len() >= 5, "{row:?}");
    assert!(row.windows(2).all(|w| w[1].1 < w[0].1), "{row:?}");
    assert!(row[0].1 > 1.0 && row[row.len() - 1].1 < -1.0, "{row:?}");
}
