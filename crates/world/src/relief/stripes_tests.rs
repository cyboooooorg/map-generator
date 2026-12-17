use super::super::geysers::Fracture;
use super::*;

/// Area of the cross-section at the middle of a fracture, km², by
/// midpoint sums over `step_km`-wide bins out to ±`reach_km`, of a
/// profile drawn `width_km` wide and averaged over bins of `bin_km`.
fn area(width_km: f64, bin_km: f64) -> f64 {
    let bins = (60.0 / bin_km) as i64;
    (-bins..=bins)
        .map(|i| {
            let c = i as f64 * bin_km;
            let mean: f64 = (0..64)
                .map(|s| {
                    profile_km(
                        c + ((f64::from(s) + 0.5) / 64.0 - 0.5) * bin_km,
                        0.0,
                        width_km,
                    )
                })
                .sum::<f64>()
                / 64.0;
            mean * bin_km
        })
        .sum()
}

#[test]
fn stripe_profile_has_a_trough_and_two_ridges() {
    assert!((stripe_profile_km(0.0, 0.0) + 0.5).abs() < 1e-9);
    assert!((stripe_profile_km(2.0, 0.0) - 0.1).abs() < 1e-9);
    assert!((stripe_profile_km(-2.0, 0.0) - 0.1).abs() < 1e-9);
    assert_eq!(stripe_profile_km(0.5, 0.5), 0.0);
    assert_eq!(stripe_profile_km(6.0, 0.0), 0.0);
}

#[test]
fn a_coarse_grid_keeps_the_cross_section() {
    let fine = area(TROUGH_WIDTH_KM, 0.25);
    let coarse = area(22.5, 0.25);
    assert!(
        (fine - coarse).abs() <= 0.01 * fine.abs(),
        "{fine} {coarse}"
    );
}

#[test]
fn stripes_cut_only_near_fractures() {
    let radius_km = 252.1;
    let geysers = Geysers {
        south: true,
        fractures: vec![
            Fracture {
                lat_deg: -85.0,
                lon_deg: 0.0,
                azimuth_deg: 90.0,
                length_km: 60.0,
            },
            Fracture {
                lat_deg: -85.0,
                lon_deg: 90.0,
                azimuth_deg: 0.0,
                length_km: 0.0,
            },
        ],
    };
    let grid = Grid::for_radius(
        science::units::Metre(radius_km * 1e3),
        science::units::Metre(1e3),
    );
    let mut height = vec![0.0_f32; grid.cell_count()];
    cut_stripes(&grid, &geysers, radius_km, &mut height);
    assert!(height.iter().all(|h| h.is_finite()));
    let deepest = height.iter().copied().fold(0.0_f32, f32::min);
    assert!(deepest < -200.0, "{deepest}");
    let pole = unit_at(-90.0, 0.0);
    let farthest = (0..height.len())
        .filter(|&k| height[k] != 0.0)
        .map(|k| angle(pole, grid.point(k)).to_degrees())
        .fold(0.0, f64::max);
    assert!(farthest < 30.0, "{farthest}");
}
