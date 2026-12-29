use super::*;
use crate::relief::plates::speed_grid;
use science::constants::{CENTIMETRE_PER_YEAR, EARTH_MEAN_RADIUS};

/// Continents in one hemisphere (x > 0), as the plate tests.
fn hemisphere(grid: &Grid) -> Vec<bool> {
    (0..grid.cell_count())
        .map(|k| grid.point(k)[0] > 0.0)
        .collect()
}

fn drift(grid: &Grid, seed: u64, offset_myr: f64) -> Drift {
    Drift::draw(
        grid,
        Seed::new(seed),
        EARTH_MEAN_RADIUS,
        offset_myr,
        &hemisphere(grid),
        &hemisphere(&speed_grid()),
    )
}

#[test]
fn a_steady_rotation_turns_by_its_speed_times_the_time() {
    // 5 cm/yr at the equator of a pole along z, for 100 Myr on Earth:
    // 5000 km of arc, an angle of 5000 km / 6371 km about z.
    let motion = vec![vec![[0.0, 0.0, 5.0 * CENTIMETRE_PER_YEAR.0]]];
    let turn = SECONDS_PER_MYR / EARTH_MEAN_RADIUS.0;
    let r = &rotations(&motion, turn, 100.0)[0];
    let angle = 5.0e6 / EARTH_MEAN_RADIUS.0;
    let p = [0, 1, 2].map(|i| r[i][0]);
    assert!((p[0] - angle.cos()).abs() < 1e-12, "{p:?}");
    assert!((p[1] - angle.sin()).abs() < 1e-12, "{p:?}");
    assert!(p[2].abs() < 1e-12, "{p:?}");
    // And back again in the past.
    let q = back(&rotations(&motion, turn, -100.0)[0], [1.0, 0.0, 0.0]);
    assert!((q[0] - p[0]).abs() < 1e-12 && (q[1] - p[1]).abs() < 1e-12);
}

#[test]
fn the_present_is_not_drifted() {
    let grid = Grid::new(16);
    let present = PlateMap::draw(
        &grid,
        Seed::new(3),
        &hemisphere(&grid),
        &hemisphere(&speed_grid()),
    );
    let drifted = drift(&grid, 3, 0.0);
    assert!(
        drifted
            .origin
            .iter()
            .enumerate()
            .all(|(k, o)| *o == Some(grid.point(k)))
    );
    assert_eq!(drifted.into_map(hemisphere(&grid)), present);
}

#[test]
fn every_cell_has_a_plate_and_the_plates_have_moved() {
    let grid = Grid::new(16);
    for offset in [-150.0, 150.0] {
        let d = drift(&grid, 3, offset);
        let count = d.motion.len();
        assert!(d.plate.iter().all(|&p| usize::from(p) < count));
        let moved = d
            .origin
            .iter()
            .enumerate()
            .filter(|(k, o)| o.is_some_and(|o| dot(o, grid.point(*k)) < 0.999))
            .count();
        assert!(moved > grid.cell_count() / 2, "{offset}: {moved}");
        let gaps = d.origin.iter().filter(|o| o.is_none()).count();
        assert!(gaps > 0 && gaps < grid.cell_count() / 2, "{offset}: {gaps}");
    }
}

#[test]
fn the_map_is_continuous_across_the_end_of_a_stage() {
    // Drawing one more stage does not move the plates at its start.
    let grid = Grid::new(12);
    let before = drift(&grid, 7, STAGE_MYR - 1e-6);
    let after = drift(&grid, 7, STAGE_MYR + 1e-6);
    let differing = before
        .plate
        .iter()
        .zip(&after.plate)
        .filter(|(a, b)| a != b)
        .count();
    assert!(differing <= grid.cell_count() / 100, "{differing}");
}
