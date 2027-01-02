use super::*;
use science::constants::EARTH_MEAN_RADIUS;

fn mask(grid: &Grid, sea: impl Fn(f64, f64) -> bool) -> Vec<u8> {
    (0..grid.cell_count())
        .map(|k| {
            let [x, y, z] = grid.point(k);
            u8::from(sea(z.asin().to_degrees(), y.atan2(x).to_degrees()))
        })
        .collect()
}

/// The moisture at a latitude and a longitude, degrees.
fn at(grid: &Grid, field: &[f64], latitude: f64, longitude: f64) -> f64 {
    let ((z, ring), (y, x)) = (
        latitude.to_radians().sin_cos(),
        longitude.to_radians().sin_cos(),
    );
    field[grid.index_of([ring * x, ring * y, z])]
}

/// Definition: `∇²Y = −n(n + 1) Y` for a spherical harmonic of degree `n`,
/// so the equation divides it by `1 + n(n + 1) l²`.
#[test]
fn the_solver_damps_the_harmonics_as_the_equation_does() {
    let grid = Grid::new(64);
    let l = 0.27;
    for axis in 0..3 {
        for (degree, harmonic) in [
            (1.0, (|c| c) as fn(f64) -> f64),
            (2.0, |c| 1.5 * c * c - 0.5),
        ] {
            let source: Vec<f64> = (0..grid.cell_count())
                .map(|k| 2.0 + harmonic(grid.point(k)[axis]))
                .collect();
            let solved = solve(&grid, l, &source);
            let damping = 1.0 / (1.0 + degree * (degree + 1.0) * l * l);
            for (k, m) in solved.iter().enumerate() {
                let exact = 2.0 + damping * harmonic(grid.point(k)[axis]);
                assert!((m - exact).abs() < 0.002, "cell {k}: {m} for {exact}");
            }
        }
    }
}

/// The land's cells by each sea: a sign, not a value, whose sources are
/// the exact solutions above and below.
#[test]
fn a_narrow_sea_wets_its_shore_less_than_an_ocean() {
    let grid = Grid::for_radius(EARTH_MEAN_RADIUS, Metre(60e3));
    // A land from 0 to 90 degrees east, with a sea 3 degrees wide in it.
    let sea = mask(&grid, |_, longitude| {
        !(0.0..90.0).contains(&longitude) || (44.0..47.0).contains(&longitude)
    });
    let m = moisture(&grid, EARTH_MEAN_RADIUS, &sea);
    let (open_coast, narrow, inland) = (
        at(&grid, &m, 20.0, 1.0),
        at(&grid, &m, 20.0, 48.0),
        at(&grid, &m, 20.0, 25.0),
    );
    assert!(narrow < 0.5 * open_coast, "{narrow} against {open_coast}");
    assert!(inland < 0.5 * open_coast, "{inland} against {open_coast}");
    assert!(m.iter().all(|&m| m > 0.0 && m < 1.0));
}

/// Definition: half a planet of land against half a planet of sea. At the
/// angle `d` from the coast the equation is `m'' − tan(d) m' = (m − S) / l²`,
/// with `m` at 1/2 on the coast; the values below are its solution on Earth
/// by finite differences on 80,000 steps.
#[test]
fn the_rain_fades_inland_as_on_half_a_planet() {
    // An even side: the coast runs between two rows of cells.
    let grid = Grid::new(160);
    let sea = mask(&grid, |_, longitude| longitude < 0.0);
    let m = moisture(&grid, EARTH_MEAN_RADIUS, &sea);
    let l = DECAY_LENGTH.0 / EARTH_MEAN_RADIUS.0;
    for (lengths, exact) in [
        (0.25, 0.39255),
        (0.5, 0.30920),
        (1.0, 0.19383),
        (2.0, 0.08000),
    ] {
        let mut read = 0;
        for (k, m) in m.iter().enumerate() {
            let inland = grid.point(k)[1].asin() / l;
            if (inland - lengths).abs() < 0.005 {
                assert!((m - exact).abs() < 0.003, "{lengths}: {m} for {exact}");
                read += 1;
            }
        }
        assert!(read > 50, "{read} cells");
    }
}

#[test]
fn the_cells_of_the_map_do_not_change_the_moisture() {
    let fields = [60e3, 200e3].map(|cell| {
        let grid = Grid::for_radius(EARTH_MEAN_RADIUS, Metre(cell));
        let sea = mask(&grid, |_, longitude| !(0.0..70.0).contains(&longitude));
        let m = moisture(&grid, EARTH_MEAN_RADIUS, &sea);
        [5.0, 20.0, 35.0, 60.0].map(|longitude| at(&grid, &m, 20.0, longitude))
    });
    for (fine, coarse) in fields[0].iter().zip(&fields[1]) {
        assert!((fine / coarse - 1.0).abs() < 0.1, "{fine} {coarse}");
    }
}

#[test]
fn without_a_sea_or_without_a_land_the_moisture_is_even() {
    let grid = Grid::new(16);
    for flag in [0_u8, 1] {
        let sea = vec![flag; grid.cell_count()];
        for m in moisture(&grid, EARTH_MEAN_RADIUS, &sea) {
            assert!((m - f64::from(flag)).abs() < 1e-9);
        }
    }
}
