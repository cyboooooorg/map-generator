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
    // The bounds say "most cells" and "some new crust", no more.
    let grid = Grid::new(12);
    let mut plates = Vec::new();
    for offset in [-60.0, 60.0] {
        let d = drift(&grid, 3, offset);
        plates.push(d.plate.clone());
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
    assert_ne!(plates[0], plates[1], "the past is not the future");
}

#[test]
fn each_stage_keeps_its_pole_and_takes_its_speed_from_its_own_slabs() {
    // legacy-final:crates/mapgen/src/plates.rs:1300
    // (`other_stages_are_pulled_by_slabs_too`), on the stage's own map.
    let drawn = Drawn::new(Seed::new(3));
    let crust = hemisphere(&speed_grid());
    let turn = SECONDS_PER_MYR / EARTH_MEAN_RADIUS.0;
    let found = stages(
        &drawn,
        &drawn.plates_of(&speed_grid()),
        &crust,
        turn,
        STAGE_MYR,
    );
    assert_eq!(found.len(), 2);
    let (poles, speeds) = drawn.stage(1);
    let geometry = rms_factors(&speed_grid(), &drawn.plates_of(&speed_grid()), &poles);
    let mut pulled = 0;
    for (i, motion) in found[1].iter().enumerate() {
        let speed = dot(*motion, *motion).sqrt();
        let along = dot(*motion, poles[i]) / speed;
        assert!((along - 1.0).abs() < 1e-12, "plate {i}: {along}");
        // A rotation is an RMS speed over a geometry factor of 1 at most.
        assert!(speed >= PLATE_RMS_SPEED.0.0 * (1.0 - 1e-9), "plate {i}");
        if (speed - speeds[i] / geometry[i]).abs() > 1e-3 * speed {
            pulled += 1;
        }
    }
    assert!(pulled > 0, "no stage speed follows its slabs");
}

#[test]
fn a_step_of_one_myr_composes_the_rotations_within_a_kilometre() {
    // Against steps ten times finer, on Earth. Measured over 300 Myr:
    // 0.27 km, and 0.7 km over 4 Gyr, far under a cell; one stage here.
    let drawn = Drawn::new(Seed::new(3));
    let crust = hemisphere(&speed_grid());
    let turn = SECONDS_PER_MYR / EARTH_MEAN_RADIUS.0;
    let t = STAGE_MYR;
    let found = stages(&drawn, &drawn.plates_of(&speed_grid()), &crust, turn, t);
    let coarse = rotations(&found, turn, t);
    let steps = 750;
    let dt = t / f64::from(steps);
    for (plate, coarse) in coarse.iter().enumerate() {
        let fine = (0..steps).fold(IDENTITY, |r, i| {
            let omega = rotation_at(&found, plate, (f64::from(i) + 0.5) * dt);
            multiply(&rotation(scale(omega, turn * dt)), &r)
        });
        for e in IDENTITY {
            let angle = dot(back(coarse, e), back(&fine, e)).clamp(-1.0, 1.0).acos();
            assert!(angle * EARTH_MEAN_RADIUS.0 < 1e3, "plate {plate}: {angle}");
        }
    }
}

#[test]
fn the_map_is_continuous_across_the_end_of_a_stage() {
    // Drawing one more stage does not move the plates at its start: a
    // cell in a hundred may still change hands over the two millionths
    // of a Myr between the dates, a bound of this test.
    let grid = Grid::new(8);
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

#[test]
fn a_smoothed_map_keeps_a_straight_boundary_and_drops_a_speck() {
    // Two plates split at the equator, and a speck of the southern one
    // 0.1 rad wide in the north: within 0.3 rad the speck never holds
    // most of the area (a ninth of the disc at its own centre).
    let coarse = Grid::new(16);
    let speck = [0.6, 0.0, 0.8];
    let sample: Vec<u16> = (0..coarse.cell_count())
        .map(|k| {
            let p = coarse.point(k);
            u16::from(p[2] < 0.0 || dot(p, speck) > 0.1_f64.cos())
        })
        .collect();
    assert!((0..coarse.cell_count()).any(|k| sample[k] == 1 && coarse.point(k)[2] > 0.5));
    let grid = Grid::new(24);
    let smooth = majority(&grid, &coarse, &sample, 2, 0.3);
    for (k, &plate) in smooth.iter().enumerate() {
        let z = grid.point(k)[2];
        // Within a coarse cell (0.1 rad) of the equator either plate may win.
        if z.abs() > 0.1 {
            assert_eq!(plate, u16::from(z < 0.0), "cell {k} at z = {z}");
        }
    }
}

/// #1073: the smoothing runs on rayon's threads; the smoothed map does not
/// depend on the thread count.
#[test]
fn the_smoothed_map_does_not_depend_on_the_thread_count() {
    let coarse = Grid::new(16);
    let sample: Vec<u16> = (0..coarse.cell_count()).map(|k| (k % 5) as u16).collect();
    let grid = Grid::new(24);
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| majority(&grid, &coarse, &sample, 5, 0.3))
    };
    let one = on(1);
    // Not vacuous: more than one plate wins somewhere.
    assert!(one.iter().any(|&p| p != one[0]));
    assert_eq!(one, on(4));
}

/// Two plates split at x = 0, the western one (index 1) turning about
/// the pole at `omega` rad per Myr at the present and back at the same
/// speed one stage later, the eastern one still.
fn two_plates(coarse: &Grid, omega: f64) -> (Vec<u16>, Vec<Vec<[f64; 3]>>) {
    let present = (0..coarse.cell_count())
        .map(|k| u16::from(coarse.point(k)[0] < 0.0))
        .collect();
    let stages = vec![
        vec![[0.0; 3], [0.0, 0.0, omega]],
        vec![[0.0; 3], [0.0, 0.0, -omega]],
    ];
    (present, stages)
}

#[test]
fn floor_that_went_under_another_plate_is_still_gone_once_the_plates_part() {
    // The plate turns from 0.01 rad/Myr to as much the other way over one
    // stage: it advances by 0.01 × STAGE_MYR / 4 = 0.1875 rad, half way,
    // and is back where it started at the stage's end. The floor it
    // pushed under the still plate, a lune 0.1875 rad wide, is gone.
    let coarse = Grid::new(64);
    let (present, stages) = two_plates(&coarse, 0.01);
    let ocean = vec![false; coarse.cell_count()];
    let gone = consumed(&coarse, &present, &ocean, &stages, 1.0, STAGE_MYR).gone();
    assert!(gone.iter().zip(&present).all(|(&g, &p)| !g || p == 1));
    let area = |cells: &[bool]| -> f64 {
        (0..cells.len())
            .filter(|&k| cells[k])
            .map(|k| coarse.area(k))
            .sum()
    };
    let share = area(&gone) / area(&vec![true; gone.len()]);
    let lune = 0.01 * STAGE_MYR / 4.0 / std::f64::consts::TAU;
    // Within a cell's width and a half (0.025 rad a cell) on the lune's
    // 0.1875 rad.
    assert!((share / lune - 1.0).abs() < 0.2, "{share} against {lune}");
}

#[test]
fn continental_crust_is_never_consumed() {
    let coarse = Grid::new(32);
    let (present, stages) = two_plates(&coarse, 0.01);
    let land = vec![true; coarse.cell_count()];
    let gone = consumed(&coarse, &present, &land, &stages, 1.0, STAGE_MYR).gone();
    assert!(gone.iter().all(|&g| !g));
}

/// #1073: the consumed floor is found on rayon's threads and does not
/// depend on their count.
#[test]
fn the_consumed_floor_does_not_depend_on_the_thread_count() {
    let coarse = Grid::new(32);
    let (present, stages) = two_plates(&coarse, 0.01);
    let ocean = vec![false; coarse.cell_count()];
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| consumed(&coarse, &present, &ocean, &stages, 1.0, STAGE_MYR).gone())
    };
    let one = on(1);
    assert!(one.iter().any(|&g| g));
    assert_eq!(one, on(4));
}

#[test]
fn a_continent_takes_the_floor_of_a_plate_of_lower_index() {
    // As `two_plates`, the turning plate (index 1) a continent: it rides
    // over the still plate's floor, and loses none of its own crust.
    let coarse = Grid::new(32);
    let (present, stages) = two_plates(&coarse, 0.01);
    let crust: Vec<bool> = present.iter().map(|&p| p == 1).collect();
    let gone = consumed(&coarse, &present, &crust, &stages, 1.0, STAGE_MYR).gone();
    assert!(gone.iter().any(|&g| g));
    assert!(gone.iter().zip(&present).all(|(&g, &p)| !g || p == 0));
}

#[test]
fn a_drawn_map_shows_no_floor_that_went_under_a_plate() {
    // The wiring of `Drift::draw`: no cell of the dated map reads its
    // crust on ocean floor that `consumed` lost, and some floor was lost.
    let grid = Grid::new(12);
    let coarse = speed_grid();
    let crust = hemisphere(&coarse);
    let offset = 60.0;
    let drawn = Drawn::new(Seed::new(3));
    let there = drawn.plates_of(&coarse);
    let turn = SECONDS_PER_MYR / EARTH_MEAN_RADIUS.0;
    let stages = stages(&drawn, &there, &crust, turn, offset);
    let gone = consumed(&coarse, &there, &crust, &stages, turn, offset).gone();
    assert!(gone.iter().any(|&g| g));
    let d = drift(&grid, 3, offset);
    for o in d.origin.iter().flatten() {
        // The world's own grid says whether the crust there is ocean floor.
        let ocean = grid.point(grid.index_of(*o))[0] <= 0.0;
        assert!(!(ocean && gone[coarse.index_of(*o)]), "{o:?}");
    }
}

/// The age of the new floor between two plates of ocean, split at x = 0,
/// once plate 1 has turned about z at `omega` rad/Myr for `myr`: the
/// ages, and the plates' cells at the date.
fn parted(grid: &Grid, omega: f64, myr: f64) -> (Vec<Option<f32>>, Vec<Option<[f64; 3]>>) {
    let coarse = Grid::new(64);
    let present: Vec<u16> = (0..coarse.cell_count())
        .map(|k| u16::from(coarse.point(k)[0] < 0.0))
        .collect();
    let stages = vec![vec![[0.0; 3], [0.0, 0.0, omega]]; 2];
    let ocean = vec![false; coarse.cell_count()];
    let way = consumed(&coarse, &present, &ocean, &stages, 1.0, myr);
    let turned = rotations(&stages, 1.0, myr);
    let (plate, origin) = cells(grid, &turned, |o| {
        let k = coarse.index_of(o);
        if way.lost[k] != NEVER {
            return (u16::MAX, false);
        }
        (present[k], false)
    });
    let holds = |o: [f64; 3], s: u32| {
        let k = coarse.index_of(o);
        (way.lost[k] > s).then_some(present[k])
    };
    let caps = caps(&coarse, &present, 2);
    let age = new_floor_age(
        grid,
        &caps,
        holds,
        &way.states,
        &turned,
        &plate,
        &origin,
        myr,
    );
    (age, origin)
}

#[test]
fn new_floor_is_as_old_as_its_distance_to_the_ridge_over_half_the_spreading() {
    // Plate 1 turns away from the meridian of 90° at 0.01 rad/Myr for
    // 60 Myr: a gap 0.6 rad of longitude wide, its ridge half way at
    // 90° + 0.3 rad. Each side takes half the spreading, 0.005 rad/Myr:
    // floor `d` rad of longitude from the ridge is d / 0.005 Myr old.
    let grid = Grid::new(64);
    let (age, origin) = parted(&grid, 0.01, 60.0);
    let ridge = std::f64::consts::FRAC_PI_2 + 0.3;
    let (mut count, mut sum, mut worst) = (0, 0.0_f64, 0.0_f64);
    for c in 0..grid.cell_count() {
        let p = grid.point(c);
        let lon = p[1].atan2(p[0]);
        // The gap, away from its ends at the poles and from its edges.
        if p[2].abs() > 0.3 || (lon - ridge).abs() > 0.27 {
            continue;
        }
        assert!(origin[c].is_none(), "cell {c} is in the gap");
        let expected = (lon - ridge).abs() / 0.005;
        let error = (f64::from(age[c].unwrap()) - expected).abs();
        count += 1;
        sum += error;
        worst = worst.max(error);
    }
    assert!(count > 500, "{count}");
    // A cell is π / 2 / 64 = 0.0245 rad wide, 4.9 Myr of spreading: no
    // age is off by a cell, and the mean by less than half of one.
    let mean = sum / f64::from(count);
    assert!(mean < 2.0, "mean error {mean}");
    assert!(worst < 4.9, "worst error {worst}");
    // Carried crust has no such age.
    assert!(
        age.iter()
            .zip(&origin)
            .all(|(a, o)| a.is_some() != o.is_some())
    );
}

#[test]
fn the_floors_age_does_not_depend_on_the_thread_count() {
    let grid = Grid::new(32);
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| parted(&grid, 0.01, 60.0).0)
    };
    let one = on(1);
    assert!(one.iter().any(Option::is_some));
    assert_eq!(one, on(4));
}

#[test]
fn new_floor_at_the_edge_of_a_gap_is_not_newly_made() {
    // On a grid finer than the speed grid, the two grids put a plate's
    // edge a little apart. New floor against carried crust is the oldest
    // of its gap, made as the plates parted: after 75 Myr almost none of
    // it is a few million years old (a ridge that has just opened there).
    let grid = Grid::new(192);
    let drifted = drift(&grid, 3, 75.0);
    let (mut edge, mut young) = (0, 0);
    for c in 0..grid.cell_count() {
        let Some(age) = drifted.age[c] else { continue };
        if grid.neighbours(c).any(|j| drifted.origin[j].is_some()) {
            edge += 1;
            young += usize::from(age < 5.0);
        }
    }
    assert!(edge > 1000, "{edge}");
    assert!(
        young * 10 < edge,
        "{young} of {edge} edge cells are under 5 Myr old"
    );
}
