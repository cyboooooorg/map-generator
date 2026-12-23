use super::*;
use crate::fields::{Storage, Values};
use science::units::Fraction;
use timeline::fixtures::earth_like_fixture;
use timeline::{Seed, Trace};

fn below(grid: &Grid, h: &[f32]) -> f64 {
    let total: f64 = (0..h.len()).map(|k| grid.area(k)).sum();
    let wet: f64 = (0..h.len())
        .filter(|&k| h[k] < 0.0)
        .map(|k| grid.area(k))
        .sum();
    wet / total
}

fn ramp(grid: &Grid) -> Vec<f32> {
    (0..grid.cell_count())
        .map(|k| (k as f32 * 37.0) % 1000.0)
        .collect()
}

#[test]
fn sea_level_leaves_the_ocean_share_under_water() {
    let grid = Grid::new(16);
    let h = ramp(&grid);
    let level = sea_level(&grid, &h, Some(Fraction::new(0.71).unwrap()));
    let shifted: Vec<f32> = h.iter().map(|v| v - level).collect();
    let cell = (0..grid.cell_count())
        .map(|k| grid.area(k))
        .fold(0.0, f64::max);
    let total: f64 = (0..grid.cell_count()).map(|k| grid.area(k)).sum();
    // Ties in the ramp put a few equal cells on the same side.
    let ties = h.iter().filter(|&&v| v == level).count() as f64;
    let tolerance = (1.0 + ties) * cell / total;
    assert!(
        (below(&grid, &shifted) - 0.71).abs() <= tolerance,
        "{}",
        below(&grid, &shifted)
    );
}

/// The share of the sphere the sea covers once `h` is measured from its
/// sea level at `share`.
fn sea_share(grid: &Grid, h: &[f32], share: f64) -> f64 {
    let share = Some(Fraction::new(share).unwrap());
    let level = sea_level(grid, h, share);
    let shifted: Vec<f32> = h.iter().map(|v| v - level).collect();
    let sea = sea_mask(grid, &shifted, share);
    let area = |k: usize| grid.area(k);
    let total: f64 = (0..h.len()).map(area).sum();
    (0..h.len()).filter(|&k| sea[k] == 1).map(area).sum::<f64>() / total
}

#[test]
fn a_detached_basin_takes_no_part_of_the_ocean_share() {
    // Wiki study 95 (#773): a bowl around the centre of face 0, and a
    // basin deeper than all of it on the opposite face, which no sea
    // reaches at this share.
    let grid = Grid::new(16);
    let axis = grid.point(grid.cell(0, 8, 8));
    let mut h: Vec<f32> = (0..grid.cell_count())
        .map(|k| {
            let cos: f64 = grid.point(k).iter().zip(axis).map(|(x, y)| x * y).sum();
            (-1000.0 * cos) as f32
        })
        .collect();
    for i in 3..13 {
        for j in 3..13 {
            h[grid.cell(1, i, j)] = -5000.0;
        }
    }
    // The basin is 100 of 1536 cells, over 6 % of the sphere.
    let sea = sea_share(&grid, &h, 0.3);
    assert!((sea - 0.3).abs() < 0.01, "{sea}");
}

#[test]
fn at_a_sill_the_sea_takes_the_nearest_area() {
    // Wiki study 95 (#773): faces 0 and 1, opposite, are basins, face 2
    // the sill between them, the rest land. The sea covers one face or
    // three.
    let grid = Grid::new(4);
    let face = grid.cell_count() / 6;
    let h: Vec<f32> = (0..grid.cell_count())
        .map(|k| [0.0, 10.0, 50.0, 100.0, 100.0, 100.0][k / face])
        .collect();
    for (share, want) in [(0.3, 1.0 / 6.0), (0.4, 0.5)] {
        let sea = sea_share(&grid, &h, share);
        assert!((sea - want).abs() < 1e-9, "{share}: {sea}");
    }
}

#[test]
fn a_dry_world_is_measured_from_its_mean() {
    let grid = Grid::new(8);
    let h = ramp(&grid);
    assert_eq!(sea_level(&grid, &h, None), area_mean(&grid, &h));
    assert_eq!(
        sea_level(&grid, &h, Some(Fraction::new(0.0).unwrap())),
        area_mean(&grid, &h)
    );
}

#[test]
fn a_full_ocean_covers_every_cell() {
    let grid = Grid::new(8);
    let h = ramp(&grid);
    let level = sea_level(&grid, &h, Some(Fraction::new(1.0).unwrap()));
    assert!(h.iter().all(|&v| v - level <= 0.0));
}

#[test]
fn a_planet_without_surface_has_no_relief() {
    let mut trace = Trace::new();
    let mut state = earth_like_fixture(&mut trace, 4.57);
    state.surface = None;
    assert_eq!(
        generate(&state, Seed::new(1), &Grid::new(4)),
        Err(ReliefError::NoSurface)
    );
}

#[test]
fn the_smallest_grid_still_has_relief() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let field = generate(&state, Seed::new(1), &Grid::new(1))
        .unwrap()
        .height;
    let Values::F32(v) = &field.values else {
        panic!("heights are f32")
    };
    assert_eq!(v.len(), 6);
    assert!(v.iter().all(|x| x.is_finite()));
    assert!(!field.categorical);
    assert!(matches!(field.storage, Storage::U16 { .. }));
}

#[test]
fn the_relief_carries_its_sea_mask() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let relief = generate(&state, Seed::new(1), &Grid::new(1)).unwrap();
    let (Values::F32(h), Values::U8(sea)) = (&relief.height.values, &relief.sea.values) else {
        panic!("heights are f32, the mask u8")
    };
    assert!(relief.sea.categorical);
    assert_eq!(relief.sea.storage, Storage::Exact);
    // The sea is a part of the cells at or under the waterline.
    assert!(h.iter().zip(sea).all(|(&h, &m)| m == 0 || h <= 0.0));
    assert!(sea.contains(&1));
}

#[test]
fn the_ocean_share_of_the_state_is_met_on_a_grid() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let grid = Grid::new(8);
    let field = generate(&state, Seed::new(2), &grid).unwrap().sea;
    let Values::U8(sea) = &field.values else {
        panic!("the mask is u8")
    };
    let share = *state
        .surface
        .as_ref()
        .unwrap()
        .liquid
        .as_ref()
        .unwrap()
        .ocean_share
        .value();
    let area = |k: usize| grid.area(k);
    let total: f64 = (0..sea.len()).map(area).sum();
    let cell = (0..sea.len()).map(area).fold(0.0, f64::max);
    let wet: f64 = (0..sea.len()).filter(|&k| sea[k] == 1).map(area).sum();
    assert!((wet / total - share.get()).abs() <= 2.0 * cell / total);
}

#[test]
fn mountains_rise_on_continental_cells_only() {
    let orogeny = [1.0_f32, 0.72, 0.5, 0.0];
    let continental = [true, false, true, false];
    assert_eq!(
        continental_only(&orogeny, &continental),
        vec![1.0, 0.0, 0.5, 0.0]
    );
}

#[test]
fn a_wet_world_without_plates_raises_its_highlands_on_thick_crust() {
    // #636: a range on the thin crust would lift lowland cells above the
    // dichotomy's line. A dry world has no step, so its highlands ignore
    // the crusts.
    let grid = Grid::new(24);
    let seed = Seed::new(5);
    let mut trace = Trace::new();
    let wet = Forcing::read(&crate::fixtures::mars_relief_fixture(&mut trace, Some(0.3))).unwrap();
    let dry = Forcing {
        ocean_share: None,
        ..wet
    };
    let (_, continental) = continents(&grid, seed, &wet);
    let all = highlands(&grid, seed);
    let on_wet = plateless_weight(&grid, seed, &wet, &continental);
    let on_dry = plateless_weight(&grid, seed, &dry, &continental);
    assert!(
        (0..grid.cell_count()).any(|k| !continental[k] && all[k] > 0.0),
        "some highlands fall on thin crust"
    );
    for k in 0..grid.cell_count() {
        let want = if continental[k] { all[k] } else { 0.0 };
        assert_eq!(on_wet[k], want, "wet, cell {k}");
    }
    assert_eq!(on_dry, all);
}

#[test]
fn a_dry_world_has_no_sea_cell() {
    let grid = Grid::new(1);
    let h: Vec<f32> = (0..grid.cell_count()).map(|k| k as f32 - 3.0).collect();
    let n = h.len();
    assert_eq!(sea_mask(&grid, &h, None), vec![0; n]);
    assert_eq!(
        sea_mask(&grid, &h, Some(Fraction::new(0.0).unwrap())),
        vec![0; n]
    );
}

#[test]
fn a_full_ocean_marks_every_cell() {
    let grid = Grid::new(4);
    let mut h = ramp(&grid);
    let sea = sea_level(&grid, &h, Some(Fraction::new(1.0).unwrap()));
    h.iter_mut().for_each(|v| *v -= sea);
    assert!(
        sea_mask(&grid, &h, Some(Fraction::new(1.0).unwrap()))
            .iter()
            .all(|&m| m == 1)
    );
}

#[test]
fn the_mask_is_the_cells_at_or_under_the_sea() {
    let grid = Grid::new(8);
    let share = Some(Fraction::new(0.71).unwrap());
    let mut h = ramp(&grid);
    let level = sea_level(&grid, &h, share);
    h.iter_mut().for_each(|v| *v -= level);
    let sea = sea_mask(&grid, &h, share);
    assert!(sea.contains(&0) && sea.contains(&1));
    assert!(h.iter().zip(&sea).all(|(&h, &m)| (m == 1) == (h <= 0.0)));
}

#[test]
fn a_pit_apart_from_the_sea_is_not_sea() {
    // Wiki study 80 § 8.1 (#1298): the sea is the largest connected set.
    // #1298: a face of the cube under the waterline, and one cell under
    // it on another face, ringed by land: the sea is the face only.
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut h = vec![100.0_f32; n];
    let face = n / 6;
    h[..face].iter_mut().for_each(|v| *v = -100.0);
    let pit = grid.cell(5, 4, 4);
    h[pit] = -500.0;
    let sea = sea_mask(&grid, &h, Some(Fraction::new(0.2).unwrap()));
    assert_eq!(sea[pit], 0, "the pit is not sea");
    assert!(sea[..face].iter().all(|&m| m == 1), "the face is sea");
    assert_eq!(sea.iter().filter(|&&m| m == 1).count(), face);
}

#[test]
fn equal_sets_keep_the_one_with_the_lowest_cell() {
    // Wiki study 80 § 8.1 (#1298): a tie goes to the lowest cell index.
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut h = vec![100.0_f32; n];
    let (a, b) = (grid.cell(0, 4, 4), grid.cell(5, 4, 4));
    h[a] = -1.0;
    h[b] = -1.0;
    // Same area by the cube's symmetry between faces.
    assert_eq!(grid.area(a), grid.area(b));
    let sea = sea_mask(&grid, &h, Some(Fraction::new(0.1).unwrap()));
    assert!(a < b);
    assert_eq!((sea[a], sea[b]), (1, 0));
}

#[test]
fn the_relief_keeps_its_cones() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let grid = Grid::new(1);
    let relief = generate(&state, Seed::new(1), &grid).unwrap();
    assert_eq!(relief.cones.len(), grid.cell_count());
    assert!(relief.cones.iter().all(|&c| c.is_finite() && c >= 0.0));
}

/// An Enceladus-sized airless stagnant-lid body whose shell vents within
/// `cap` of a pole.
fn vented(trace: &mut Trace, cap: Option<f64>) -> PlanetState {
    use science::units::{Degree, Metre};
    use timeline::fixtures::leaf;
    use timeline::{IceShell, TectonicRegime};
    let mut state =
        crate::fixtures::relief_body(trace, TectonicRegime::Stagnant, Metre(252.1e3), 0.113, None);
    let surface = state.surface.as_mut().unwrap();
    surface.atmosphere = None;
    surface.ice_shell = Some(leaf(
        trace,
        "test.ice-shell",
        IceShell {
            thickness: Metre(21e3),
            polar_thickness: Metre(5e3),
            lid: Metre(5e3),
            ocean: Metre(10e3),
            convecting: false,
            base_temperature: science::units::Kelvin(273.0),
            vent_cap: cap.map(Degree),
        },
    ));
    state
}

#[test]
fn geysers_change_the_relief_only_in_the_young_cap() {
    let mut trace = Trace::new();
    let (with, without) = (vented(&mut trace, Some(16.0)), vented(&mut trace, None));
    let grid = Grid::for_radius(science::units::Metre(252.1e3), science::units::Metre(9e3));
    assert!(grid.n() <= 48, "{}", grid.n());
    let heights = |s: &PlanetState| match generate(s, Seed::new(5), &grid).unwrap().height.values {
        Values::F32(v) => v,
        _ => panic!("heights are f32"),
    };
    let (a, b) = (heights(&with), heights(&without));
    // A dry world is measured from its mean height, so the stripes and
    // the craters removed shift every cell by the same small amount: the
    // median difference.
    let mut diffs: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
    diffs.sort_by(f32::total_cmp);
    let shift = diffs[diffs.len() / 2];
    let (mut changed, mut lowest) = (0, 90.0_f64);
    for k in 0..a.len() {
        assert!(a[k].is_finite());
        if (a[k] - b[k] - shift).abs() > 1e-3 {
            changed += 1;
            let z = grid.point(k)[2];
            lowest = lowest.min(z.abs().clamp(-1.0, 1.0).asin().to_degrees());
        }
    }
    assert!(changed > 0);
    let deepest = diffs.iter().map(|d| d - shift).fold(0.0_f32, f32::min);
    // The noise cap runs before the stripes, so they keep their depth:
    // 500 m at the full 2 km width, scaled by width to keep the area of
    // the cross-section where the width is floored at 1.5 cells (13.5 km
    // here, 74 m; 37 m when the cap shrank them after the cut).
    let width_km = (1.5 * 252.1 * std::f64::consts::FRAC_PI_2 / f64::from(grid.n())).max(2.0);
    let expected_m = 500.0 * 2.0 / width_km;
    assert!(
        f64::from(-deepest) >= 0.95 * expected_m,
        "{deepest} m, expected {expected_m}"
    );
    // Colatitude is 90 degrees minus the latitude.
    let farthest = 90.0 - lowest;
    assert!(farthest <= super::geysers::YOUNG_CAP_MAX_DEG, "{farthest}");
}
