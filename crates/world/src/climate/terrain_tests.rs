use super::*;

const RADIUS: Metre = Metre(1.0e6);

fn longitude(grid: &Grid, k: usize) -> f64 {
    let p = grid.point(k);
    p[1].atan2(p[0])
}

/// The cell spacing on the sphere, m (the largest cell's size).
fn spacing(grid: &Grid) -> f64 {
    RADIUS.0 * std::f64::consts::FRAC_PI_2 / f64::from(grid.n())
}

#[test]
fn a_plateau_gets_no_windward_rise() {
    let grid = Grid::new(48);
    // A plateau over every longitude within 1 rad of 0, ten cells wide
    // at least inside the radius.
    let surface: Vec<f32> = (0..grid.cell_count())
        .map(|k| {
            if longitude(&grid, k).abs() < 1.0 {
                2000.0
            } else {
                0.0
            }
        })
        .collect();
    let reach = Metre(3.0 * spacing(&grid));
    let rise = local_rise(&grid, RADIUS, &surface, reach);
    let mut interior = 0;
    let mut edge = 0;
    for (k, &rise) in rise.iter().enumerate() {
        let lon = longitude(&grid, k).abs();
        let far = grid.point(k)[2].abs() < 0.5;
        if far && lon < 0.8 {
            assert_eq!(rise, 0.0, "interior cell {k}");
            interior += 1;
        }
        if far && lon < 1.0 && lon > 1.0 - 0.5 * spacing(&grid) / RADIUS.0 {
            assert_eq!(rise, 2000.0, "edge cell {k}");
            edge += 1;
        }
    }
    assert!(interior > 100 && edge > 5, "{interior} and {edge}");
}

#[test]
fn a_slope_rises_from_its_local_base() {
    let grid = Grid::new(48);
    // A ramp in z: 1 m per 1 km of arc along the meridian.
    let surface: Vec<f32> = (0..grid.cell_count())
        .map(|k| (grid.point(k)[2].asin() * RADIUS.0 / 1e3) as f32)
        .collect();
    let reach = Metre(2.5 * spacing(&grid));
    let rise = local_rise(&grid, RADIUS, &surface, reach);
    let mut checked = 0;
    for k in (0..grid.cell_count())
        .step_by(40)
        .filter(|&k| grid.point(k)[2].abs() < 0.8)
    {
        let p = grid.point(k);
        let low = (0..grid.cell_count())
            .filter(|&j| {
                let q = grid.point(j);
                let cos: f64 = p.iter().zip(q).map(|(a, b)| a * b).sum();
                RADIUS.0 * cos.clamp(-1.0, 1.0).acos() <= reach.0
            })
            .map(|j| surface[j])
            .fold(f32::INFINITY, f32::min);
        assert!((rise[k] - (surface[k] - low)).abs() < 1e-3, "cell {k}");
        assert!(rise[k] > 0.0, "cell {k}");
        checked += 1;
    }
    assert!(checked > 50);
}

#[test]
fn the_radius_includes_the_cell() {
    let grid = Grid::new(16);
    let surface: Vec<f32> = (0..grid.cell_count())
        .map(|k| (k % 7) as f32 * 100.0)
        .collect();
    let rise = local_rise(&grid, RADIUS, &surface, Metre(0.1 * spacing(&grid)));
    assert!(rise.iter().all(|&r| r == 0.0));
}
