use super::*;
use crate::fields::{Storage, Values};
use science::units::{Fraction, Gyr, Kilogram};
use science::volatiles::{LIQUID_METHANE_DENSITY, LIQUID_NITROGEN_DENSITY};
use timeline::fixtures::{earth_like_fixture, leaf};
use timeline::{LiquidKind, Seed, Trace};

fn ramp(grid: &Grid) -> Vec<f32> {
    (0..grid.cell_count())
        .map(|k| (k as f32 * 37.0) % 1000.0)
        .collect()
}

/// The share of the sphere the `sea` mask covers.
fn covered(grid: &Grid, sea: &[u8]) -> f64 {
    let area = |k: usize| grid.area(k);
    let total: f64 = (0..sea.len()).map(area).sum();
    (0..sea.len())
        .filter(|&k| sea[k] == 1)
        .map(area)
        .sum::<f64>()
        / total
}

/// The share of the sphere the sea covers once `h` is measured from its
/// sea level at `share`.
fn sea_share(grid: &Grid, h: &[f32], share: f64) -> f64 {
    let share = Some(Fraction::new(share).unwrap());
    let level = sea_level(grid, h, share);
    let shifted: Vec<f32> = h.iter().map(|v| v - level).collect();
    covered(grid, &sea_mask(grid, &shifted, share))
}

#[test]
fn sea_level_leaves_the_ocean_share_under_water() {
    let grid = Grid::new(16);
    let h = ramp(&grid);
    let level = sea_level(&grid, &h, Some(Fraction::new(0.71).unwrap()));
    let area = |k: usize| grid.area(k);
    let cell = (0..grid.cell_count()).map(area).fold(0.0, f64::max);
    let total: f64 = (0..grid.cell_count()).map(area).sum();
    // The ramp's equal cells go under together, and each may join a pit
    // of the ramp to the sea.
    let ties = h.iter().filter(|&&v| v == level).count() as f64;
    let sea = sea_share(&grid, &h, 0.71);
    assert!((sea - 0.71).abs() <= (1.0 + ties) * cell / total, "{sea}");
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
    assert!((covered(&grid, sea) - share.get()).abs() <= 2.0 * cell / total);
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
fn a_sea_placed_back_stays_in_its_basin() {
    // Wiki study 104 (#1468): the sea fills all but a row of face 0, and a
    // dry basin, lower and larger, is the whole opposite face. The largest
    // set is the basin; the sea placed back is still on face 0.
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let face = n / 6;
    let mut h = vec![100.0_f32; n];
    h[8..face].iter_mut().for_each(|v| *v = -10.0);
    let mut sea = sea_mask(&grid, &h, Some(Fraction::new(0.2).unwrap()));
    let before = sea.clone();
    let opposite = (1..6)
        .find(|f| {
            let of = |k: usize| k / face;
            (0..face).all(|k| grid.neighbours(k).all(|j| of(j) != *f))
        })
        .unwrap();
    h[opposite * face..(opposite + 1) * face]
        .iter_mut()
        .for_each(|v| *v = -20.0);
    let share = Fraction::new(0.15).unwrap();
    assert_ne!(sea_mask(&grid, &h, Some(share)), before, "a rival basin");
    move_sea(&grid, &mut h, share, &mut sea);
    assert_eq!(sea, before);
    assert_eq!((h[8], h[0]), (0.0, 110.0), "the level is the sea's");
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

/// A stagnant Mars whose liquid is `kind`, `depth` metres of it over the
/// whole sphere at the density `density`.
fn other_liquid(trace: &mut Trace, kind: LiquidKind, density: f64, depth: f64) -> PlanetState {
    let mut state = crate::fixtures::mars_relief_fixture(trace, Some(0.0));
    let area = 4.0 * std::f64::consts::PI * crate::fixtures::MARS_RADIUS.0.powi(2);
    let liquid = state.surface.as_mut().unwrap().liquid.as_mut().unwrap();
    liquid.kind = leaf(trace, "liquid.kind", kind);
    liquid.inventory = leaf(trace, "liquid.inventory", Kilogram(area * depth * density));
    state
}

fn heights(relief: &Relief) -> &[f32] {
    let Values::F32(height) = &relief.height.values else {
        panic!("f32 heights")
    };
    height
}

#[test]
fn another_liquid_holds_its_volume_on_a_dry_relief() {
    let grid = Grid::new(24);
    let seed = Seed::new(3);
    let mut trace = Trace::new();
    let dry = crate::fixtures::mars_relief_fixture(&mut trace, None);
    let dry = generate(&dry, seed, &grid).unwrap();
    for (kind, density) in [
        (LiquidKind::Hydrocarbons, LIQUID_METHANE_DENSITY.0),
        (LiquidKind::Nitrogen, LIQUID_NITROGEN_DENSITY.0),
    ] {
        // 300 m: a level between two sills, so the volume is met.
        let state = other_liquid(&mut trace, kind, density, 300.0);
        let relief = generate(&state, seed, &grid).unwrap();
        let Values::U8(sea) = &relief.sea.values else {
            panic!("a u8 mask")
        };
        let height = heights(&relief);
        // The relief of the dry world (#846), measured from the sea.
        let shift = heights(&dry)[0] - height[0];
        for (a, b) in heights(&dry).iter().zip(height) {
            assert!((a - b - shift).abs() < 0.01, "{kind:?}: {a} {b} {shift}");
        }
        let (mut volume, mut total) = (0.0, 0.0);
        for k in 0..sea.len() {
            total += grid.area(k);
            volume -= grid.area(k) * f64::from(height[k]) * f64::from(sea[k]);
        }
        assert!((volume / total - 300.0).abs() < 0.1, "{}", volume / total);
    }
}

#[test]
fn lava_without_an_inventory_makes_no_sea() {
    let grid = Grid::new(8);
    let mut trace = Trace::new();
    let state = other_liquid(&mut trace, LiquidKind::Lava, 1.0, 0.0);
    let relief = generate(&state, Seed::new(3), &grid).unwrap();
    assert_eq!(relief.sea.values, Values::U8(vec![0; grid.cell_count()]));
}

/// `state` 100 Myr later.
fn later(state: &PlanetState) -> PlanetState {
    let mut then = state.clone();
    then.age = leaf(
        &mut Trace::new(),
        "planet.age",
        Gyr(state.age.value().0 + 0.1),
    );
    then
}

#[test]
fn only_a_planet_with_plates_at_both_dates_drifts() {
    let mut trace = Trace::new();
    let earth = crate::fixtures::earth_relief_fixture(&mut trace);
    let mars = crate::fixtures::mars_relief_fixture(&mut trace, None);
    assert!((drift_myr(&later(&earth), &earth) - 100.0).abs() < 1e-9);
    assert!((drift_myr(&earth, &later(&earth)) + 100.0).abs() < 1e-9);
    assert_eq!(drift_myr(&earth, &earth), 0.0);
    assert_eq!(drift_myr(&later(&mars), &mars), 0.0);
    let mut lost = later(&earth);
    lost.surface = mars.surface.clone();
    assert_eq!(drift_myr(&lost, &earth), 0.0);
    assert_eq!(drift_myr(&earth, &lost), 0.0);
}

#[test]
fn the_relief_of_a_plate_world_moves_with_the_date() {
    // 100 m on a quarter of the cells: a change that shows, not a law.
    let earth = crate::fixtures::earth_relief_fixture(&mut Trace::new());
    let grid = Grid::new(12);
    let heights = |state: &PlanetState| match generate_at(state, &earth, Seed::new(4), &grid)
        .unwrap()
        .height
        .values
    {
        Values::F32(values) => values,
        other => panic!("{other:?}"),
    };
    let present = heights(&earth);
    let then = heights(&later(&earth));
    let moved = present
        .iter()
        .zip(&then)
        .filter(|(a, b)| (*a - *b).abs() > 100.0)
        .count();
    assert!(moved > grid.cell_count() / 4, "{moved}");
}

#[test]
fn the_floor_of_a_date_next_to_the_present_stands_as_the_presents() {
    // A thousand years away the plates have not moved by a cell, and the
    // carried floor has its present age plus a thousand years: it stands
    // at most 350 m × √0.001 = 11 m lower than at the present (the crest;
    // older floor sinks by less), 12 m with the rounding. `present` is
    // capped at the crest's own height (Parsons & Sclater 1977: 2928 m
    // above the floor 70 Ma old), which the floor of a date cannot pass
    // and two ridges that add up at the present can.
    let earth = crate::fixtures::earth_relief_fixture(&mut Trace::new());
    let forcing = Forcing::read(&earth).unwrap();
    let (grid, seed) = (Grid::new(24), Seed::new(4));
    let crust = continental_crust(&plates::speed_grid(), seed, &forcing);
    let (_, before) = continents(&grid, seed, &forcing);
    let plates_seed = seed.derive("relief.plates");
    let drift = plates::Drift::draw(&grid, plates_seed, forcing.radius, 1e-3, &before, &crust);
    let floor = dated_floor(&grid, seed, &forcing, 1e-3, &drift, &before, &crust);
    let present = PlateMap::draw(&grid, plates_seed, &before, &crust)
        .relief_of(&grid, forcing.radius, forcing.gravity, &[Boundary::Ridge])
        .height;
    let mut raised = 0;
    for c in 0..grid.cell_count() {
        if drift.origin[c].is_some_and(|o| grid.index_of(o) == c) {
            let crest = floor_height(Gyr(0.0)).0 as f32;
            assert!(
                (floor[c] - present[c].min(crest)).abs() < 12.0,
                "cell {c}: {} against {}",
                floor[c],
                present[c]
            );
            raised += usize::from(present[c] > 1000.0);
        }
    }
    assert!(
        raised > 10,
        "{raised} cells stand a kilometre above the old floor"
    );
}

#[test]
fn past_seventy_million_years_carried_floor_is_old_and_new_floor_stands_by_its_age() {
    // The wiring: the value of `floor_height` is pinned in `science`.
    let earth = crate::fixtures::earth_relief_fixture(&mut Trace::new());
    let forcing = Forcing::read(&earth).unwrap();
    let (grid, seed) = (Grid::new(24), Seed::new(4));
    let crust = continental_crust(&plates::speed_grid(), seed, &forcing);
    let (_, before) = continents(&grid, seed, &forcing);
    let drift = plates::Drift::draw(
        &grid,
        seed.derive("relief.plates"),
        forcing.radius,
        75.0,
        &before,
        &crust,
    );
    let floor = dated_floor(&grid, seed, &forcing, 75.0, &drift, &before, &crust);
    let mut young = 0;
    for (c, (&height, age)) in floor.iter().zip(&drift.age).enumerate() {
        match age {
            // Parsons & Sclater 1977: 2928 m at the crest, none at 70 Ma.
            Some(age) => {
                let expected = floor_height(Gyr(f64::from(*age) / 1e3)).0 as f32;
                assert_eq!(height, expected);
                young += usize::from(height > 1000.0);
            }
            None => assert_eq!(height, 0.0, "cell {c}"),
        }
    }
    // New floor is a fifth of the cells after 75 Myr, most of it under
    // 40 Myr old, so over a kilometre up.
    assert!(
        young > 10,
        "{young} cells of new floor stand a kilometre up"
    );
}

#[test]
fn the_mountains_noise_is_read_where_the_crust_lies_at_the_present() {
    // #1586 (N1): carried crust reads its origin; the present and new
    // crust read the cell's own place.
    let grid = Grid::new(2);
    let from = grid.point(5);
    let origin = vec![Some(from), None];
    assert_eq!(noise_place(&grid, Some(&origin), 0), from);
    assert_eq!(noise_place(&grid, Some(&origin), 1), grid.point(1));
    assert_eq!(noise_place(&grid, None, 0), grid.point(0));
}
