// Expected values are the rules of docs/science/erosion.md, "In the app"
// and "Calibrations" (FastScape's implicit step, Braun & Willett 2013;
// the lake filling of fastscapelib-fortran's StreamPowerLaw.f90); the
// inputs are hand-built, their sizes test parameters, not data.

use super::*;
use science::surface::runoff_mm;

const RADIUS: f64 = 6.371e6;
const YEAR: f64 = 3.15576e7;
const RAIN_MM: f32 = 1000.0;
const PET_MM: f32 = 500.0;

/// The grid and each cell's angular distance from the centre of face 0.
fn setup() -> (Grid, Vec<f64>) {
    let grid = Grid::new(16);
    let c = grid.point(grid.cell(0, 8, 8));
    let theta = (0..grid.cell_count())
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    (grid, theta)
}

/// Sea beyond 2.5 rad from the centre.
fn sea(theta: &[f64]) -> Vec<u8> {
    theta.iter().map(|&t| u8::from(t > 2.5)).collect()
}

/// A dome falling to the sea, with a bowl around the centre: a lake's
/// floor inside 0.4 rad.
fn relief(theta: &[f64]) -> Vec<f32> {
    theta
        .iter()
        .map(|&t| match t {
            t if t > 2.5 => -1000.0,
            t if t < 0.4 => (2000.0 + 1000.0 * t) as f32,
            t => (3000.0 * (2.5 - t) / 2.1 + 100.0) as f32,
        })
        .collect()
}

fn run(
    grid: &Grid,
    height: &[f32],
    sea: &[u8],
    ice: &[bool],
    erodibility: Option<f64>,
) -> Option<Vec<f32>> {
    let n = grid.cell_count();
    let water = Water {
        precipitation_mm: vec![RAIN_MM; n],
        pet_mm: vec![PET_MM; n],
        ice: ice.to_vec(),
        year_seconds: YEAR,
    };
    let k = erodibility.unwrap_or_else(|| fit(grid, RADIUS, height, sea, &water).unwrap());
    erode(grid, RADIUS, height, sea, &water, k)
}

#[test]
fn the_fit_erodes_the_land_at_the_earth_rate_at_the_start() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let n = grid.cell_count();
    let water = Water {
        precipitation_mm: vec![RAIN_MM; n],
        pet_mm: vec![PET_MM; n],
        ice: vec![false; n],
        year_seconds: YEAR,
    };
    let k = fit(&grid, RADIUS, &height, &sea, &water).unwrap();
    let start: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
    let around = Around::new(&grid);
    let routing = Routing::new(&grid, &around, RADIUS, &start, &sea, &water).unwrap();
    let area: Vec<f64> = (0..n).map(|k| grid.area(k) * RADIUS * RADIUS).collect();
    // One year without deposition (a reference runoff of 0): the
    // detachment alone, which the calibration anchors on EARTH_RATE (its
    // Source: the 10Be basin median, science::surface).
    let (next, _) = step(&routing, &area, &start, k, 0.0, 1.0, &mut vec![0.0; n]);
    // Over the land that erodes: lake floors and ice are left out.
    let (mut lowered, mut land) = (0.0, 0.0);
    let eroding = routing.land.iter().enumerate();
    for j in eroding.filter_map(|(i, &j)| (!routing.links(i).is_empty()).then_some(j as usize)) {
        lowered += (start[j] - next[j]) * area[j];
        land += area[j];
    }
    let rate = lowered / land;
    assert!(
        (rate / EARTH_RATE - 1.0).abs() < 1e-3,
        "{rate} m/yr against {EARTH_RATE}"
    );
}

#[test]
fn no_erodibility_leaves_the_relief_as_it_is() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let ice = vec![false; grid.cell_count()];
    assert_eq!(run(&grid, &height, &sea, &ice, Some(0.0)).unwrap(), height);
}

#[test]
fn rivers_do_not_cut_below_their_base_level() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let ice = vec![false; grid.cell_count()];
    let fitted = run(&grid, &height, &sea, &ice, None).unwrap();
    let k = 1e3 * {
        let n = grid.cell_count();
        let water = Water {
            precipitation_mm: vec![RAIN_MM; n],
            pet_mm: vec![PET_MM; n],
            ice: ice.clone(),
            year_seconds: YEAR,
        };
        fit(&grid, RADIUS, &height, &sea, &water).unwrap()
    };
    // A thousand times harder: the base level holds however deep the cut.
    let hard = run(&grid, &height, &sea, &ice, Some(k)).unwrap();
    for (j, s) in sea.iter().enumerate() {
        if *s != 0 {
            assert_eq!(fitted[j], height[j], "the sea keeps its floor");
        } else {
            assert!(
                fitted[j] >= 0.0 && hard[j] >= 0.0,
                "cell {j} cut below the sea"
            );
        }
    }
}

#[test]
fn ice_is_not_eroded() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    // A ring of ice from 1.3 to 1.9 rad, all below the bowl's pit (2000 m):
    // the breach, which cuts the bowl's outlet whatever covers it, stops
    // above it.
    let ice: Vec<bool> = theta.iter().map(|&t| (1.3..1.9).contains(&t)).collect();
    let eroded = run(&grid, &height, &sea, &ice, None).unwrap();
    assert!(ice.iter().any(|&i| i));
    for (j, &frozen) in ice.iter().enumerate() {
        if frozen {
            // Not equality: ice still receives the deposition.
            assert!(eroded[j] >= height[j], "ice cell {j} lowered");
        }
    }
}

#[test]
fn without_sea_there_is_no_erosion() {
    let (grid, theta) = setup();
    let height = relief(&theta);
    let n = grid.cell_count();
    assert!(run(&grid, &height, &vec![0; n], &vec![false; n], Some(1.0)).is_none());
}

#[test]
fn a_lake_fills_in_proportion_to_its_depth_up_to_its_volume() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1);
    let floor = drainage.floors()[0].clone();
    let level = drainage.level();
    let area: Vec<f64> = (0..grid.cell_count()).map(|k| grid.area(k)).collect();
    let start: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
    let depth = |k: usize| f64::from(level[k]) - start[k];
    let volume: f64 = floor.iter().map(|&k| depth(k) * area[k]).sum();

    let mut half = start.clone();
    let filled = fill_lakes(&drainage, &[volume / 2.0], &[volume], 1.0, &mut half);
    assert_eq!(filled, [false], "room is left");
    for &k in &floor {
        assert!((half[k] - (start[k] + depth(k) / 2.0)).abs() < 1e-9);
    }
    let mut full = start.clone();
    let filled = fill_lakes(&drainage, &[volume * 2.0], &[volume], 1.0, &mut full);
    assert_eq!(filled, [true]);
    for &k in &floor {
        assert!((full[k] - f64::from(level[k])).abs() < 1e-9);
    }
    // An overflowing floor keeps its volume over the step, to the bit: it
    // is full whatever the division rounds to.
    let dt = RESPONSE_YEARS / STEPS as f64;
    for i in 1..1000 {
        let room = volume * f64::from(i);
        let filled = fill_lakes(&drainage, &[room / dt], &[room], dt, &mut start.clone());
        assert_eq!(filled, [true], "room {room}");
    }
}

#[test]
fn a_depression_is_full_when_no_part_of_it_has_room() {
    // Two bowls in the land of the setup: cells of each, and a shore cell
    // the step cut, off both floors, first as the lowest of its depression.
    let (grid, theta) = setup();
    let (mut height, sea) = (relief(&theta), sea(&theta));
    let shore = grid.cell(2, 8, 8);
    let pit = grid.cell(4, 8, 8);
    height[shore] = 5000.0;
    height[pit] = -5000.0;
    let before = Drainage::new(&grid, &height, &sea).unwrap();
    assert!(before.depression(shore).is_none());
    let (a, b) = (before.floors()[0][0], before.floors()[1][0]);
    assert!(full(&[a], &before, &[true, false]));
    assert!(full(&[shore, a], &before, &[true, false]));
    assert!(!full(&[a, b], &before, &[true, false]));
    assert!(!full(&[b, a], &before, &[true, false]));
    assert!(!full(&[shore], &before, &[true, true]));
}

#[test]
fn an_overflowing_lake_fills_with_the_sediment_reaching_it() {
    // Rain above evaporation: the bowl's lake overflows (Wiki study 90).
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let n = grid.cell_count();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let floor = drainage.floors()[0].clone();
    let level = drainage.level().to_vec();
    let water = Water {
        precipitation_mm: vec![RAIN_MM; n],
        pet_mm: vec![PET_MM; n],
        ice: vec![false; n],
        year_seconds: YEAR,
    };
    let start: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
    let around = Around::new(&grid);
    let routing = Routing::new(&grid, &around, RADIUS, &start, &sea, &water).unwrap();
    assert!(!routing.holds[0], "the bowl overflows");
    let eroded = run(&grid, &height, &sea, &vec![false; n], None).unwrap();
    let raised = floor.iter().filter(|&&k| eroded[k] > height[k]).count();
    assert!(raised > 0, "the floor keeps sediment");
    for &k in &floor {
        assert!(
            eroded[k] <= level[k] + 1e-3,
            "no cell above the spill level"
        );
    }
}

#[test]
fn a_floor_passes_on_only_the_sediment_it_does_not_keep() {
    // Mass conservation under Wiki study 90's rules (#1415): a floor that
    // holds a lake keeps all that reaches it; an overflowing one keeps
    // what its free volume takes. A peak, a moat around it, a rim, then
    // the sea; ice everywhere but on the cells whose water all ends in the
    // moat, so whatever is deposited past them came through the moat.
    let (grid, theta) = setup();
    let sea = sea(&theta);
    let n = grid.cell_count();
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| match t {
            t if t > 2.5 => -1000.0,
            t if t < 0.8 => (3000.0 - 2500.0 * t) as f32,
            t if t < 1.3 => (1000.0 * (t + 0.2)) as f32,
            t => (1500.0 - 1000.0 * (t - 1.3)) as f32,
        })
        .collect();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1, "one moat");
    let reach = drainage.ending(|k| drainage.depression(k).map(|_| 1.0));
    let past: Vec<usize> = (0..n)
        .filter(|&k| sea[k] == 0 && reach[k] < 1.0 - 1e-9)
        .collect();
    let mut ice = vec![false; n];
    past.iter().for_each(|&k| ice[k] = true);
    let water = Water {
        precipitation_mm: vec![RAIN_MM; n],
        pet_mm: vec![PET_MM; n],
        ice,
        year_seconds: YEAR,
    };
    let empty: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
    let around = Around::new(&grid);
    let mut routing = Routing::new(&grid, &around, RADIUS, &empty, &sea, &water).unwrap();
    let mut full = empty.clone();
    for &k in &drainage.floors()[0] {
        full[k] = f64::from(drainage.level()[k]);
    }
    let area: Vec<f64> = (0..n).map(|k| grid.area(k) * RADIUS * RADIUS).collect();
    let k = fit(&grid, RADIUS, &height, &sea, &water).unwrap();
    let runoff = reference_runoff(&grid, &sea, &water);
    // One of the engine's steps (over a much shorter one the solver stops,
    // under its tolerance, before it converges): the relief after it, and
    // the deposition past the moat (m³).
    let dt = RESPONSE_YEARS / STEPS as f64;
    let mut after = |holds: bool, start: &[f64], k: f64| {
        routing.holds[0] = holds;
        let mut raised = vec![0.0; n];
        let (next, _) = step(&routing, &area, start, k * dt, runoff, dt, &mut raised);
        let passed: f64 = past.iter().map(|&k| raised[k] * area[k]).sum();
        (next, passed)
    };
    // The volume (m³) the cells `of` gain.
    let gain = |next: &[f64], start: &[f64], of: &dyn Fn(usize) -> bool| -> f64 {
        (0..n)
            .filter(|&k| of(k))
            .map(|k| (next[k] - start[k]) * area[k])
            .sum()
    };
    let on_floor = |k: usize| drainage.depression(k).is_some();

    // Room enough, a lake or an overflow: all that leaves the peak is on
    // the floor, nothing goes past it.
    for holds in [true, false] {
        let (next, passed) = after(holds, &empty, k);
        let floor = gain(&next, &empty, &on_floor);
        let peak = gain(&next, &empty, &|k| !on_floor(k));
        assert!(floor > 0.0);
        assert!((floor / -peak - 1.0).abs() < 1e-6, "{floor} of {}", -peak);
        assert_eq!(passed, 0.0, "holds: {holds}");
    }
    // No room left: the floor does not rise; a lake still passes nothing,
    // an overflowing floor passes the sediment on.
    let (next, passed) = after(true, &full, k);
    assert_eq!(gain(&next, &full, &on_floor), 0.0);
    assert_eq!(passed, 0.0, "a lake passes nothing on");
    let (next, all) = after(false, &full, k);
    assert_eq!(gain(&next, &full, &on_floor), 0.0);
    assert!(all > 0.0, "a full floor passes the sediment on");
    // Room for half of it: the floor fills up and passes the rest on.
    let room = -gain(&next, &full, &|k| !past.contains(&k) && !on_floor(k)) / 2.0;
    let floor_area: f64 = (0..n).filter(|&k| on_floor(k)).map(|k| area[k]).sum();
    let mut half = full.clone();
    for &k in &drainage.floors()[0] {
        half[k] -= room / floor_area;
    }
    let (next, rest) = after(false, &half, k);
    let kept = gain(&next, &half, &on_floor);
    assert!((kept / room - 1.0).abs() < 1e-6, "{kept} of {room}");
    assert!(0.0 < rest && rest < all, "{rest} of {all}");
    // No sediment: nothing moves, and the share passed on is not 0 / 0
    // (`Drainage::accumulate`'s debug assertion would panic).
    assert_eq!(after(false, &empty, 0.0), (empty.clone(), 0.0));
}

#[test]
fn a_closed_basin_opens_once_its_sediment_fills_it() {
    // The two ends of a closed lake: evaporation keeps it closed, its
    // sediment's overfill opens it (García-Castellanos 2006; Wiki study
    // 116, § 11). A peak, a moat around it, a rim, then the sea, under a
    // rain the moat's lake evaporates.
    let (grid, theta) = setup();
    let sea = sea(&theta);
    let n = grid.cell_count();
    let deep: Vec<f32> = theta
        .iter()
        .map(|&t| match t {
            t if t > 2.5 => -1000.0,
            t if t < 0.8 => (3000.0 - 2500.0 * t) as f32,
            t if t < 1.3 => (1000.0 * (t + 0.2)) as f32,
            t => (1500.0 - 1000.0 * (t - 1.3)) as f32,
        })
        .collect();
    let drainage = Drainage::new(&grid, &deep, &sea).unwrap();
    let mut shallow = deep.clone();
    for &k in &drainage.floors()[0] {
        shallow[k] = drainage.level()[k] - 1.0;
    }
    let water = Water {
        precipitation_mm: vec![RAIN_MM / 4.0; n],
        pet_mm: vec![PET_MM * 4.0; n],
        ice: vec![false; n],
        year_seconds: YEAR,
    };
    let around = Around::new(&grid);
    // The share of the peak's water that ends in a lake that holds it.
    let closed = |height: &[f32]| {
        let h: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
        let routing = Routing::new(&grid, &around, RADIUS, &h, &sea, &water).unwrap();
        let ending = routing.drainage.ending(|k| {
            routing
                .drainage
                .depression(k)
                .filter(|&d| routing.holds[d])
                .map(|_| 1.0)
        });
        ending[grid.cell(0, 8, 8)]
    };
    let k = fit(&grid, RADIUS, &deep, &sea, &water).unwrap();
    let after = |height: &[f32]| closed(&erode(&grid, RADIUS, height, &sea, &water, k).unwrap());
    // All of it, but for the shares' rounding.
    let all = 1.0 - 1e-9;
    assert!(closed(&deep) > all && closed(&shallow) > all);
    assert!(after(&deep) > all, "room is left: still closed");
    // The engine's own bound of a closed catchment (`MOST` in
    // `fields.rs`): half the water.
    assert!(after(&shallow) < 0.5, "full: open to the sea");
}

#[test]
fn the_reference_runoff_is_the_land_mean() {
    let (grid, theta) = setup();
    let sea = sea(&theta);
    let n = grid.cell_count();
    // Two rains on two halves, the cells' areas unequal: a mean by cell
    // count, or one over the sea, would miss.
    let wet = |k: usize| grid.point(k)[1] > 0.0;
    let p: Vec<f32> = (0..n)
        .map(|k| if wet(k) { RAIN_MM } else { 2.0 * RAIN_MM })
        .collect();
    let water = Water {
        precipitation_mm: p.clone(),
        pet_mm: vec![PET_MM; n],
        ice: vec![false; n],
        year_seconds: YEAR,
    };
    let (mut sum, mut land) = (0.0, 0.0);
    for k in (0..n).filter(|&k| sea[k] == 0) {
        sum += runoff_mm(f64::from(p[k]), f64::from(PET_MM)) * grid.area(k);
        land += grid.area(k);
    }
    let expected = sum / land / 1000.0 / YEAR;
    let got = reference_runoff(&grid, &sea, &water);
    assert!((got / expected - 1.0).abs() < 1e-12);
}

#[test]
fn the_bytes_are_the_same_on_1_2_and_8_threads() {
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let ice = vec![false; grid.cell_count()];
    let on = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| run(&grid, &height, &sea, &ice, None).unwrap())
    };
    let bits = |h: Vec<f32>| h.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let one = bits(on(1));
    assert_eq!(one, bits(on(2)));
    assert_eq!(one, bits(on(8)));
}

#[test]
fn a_dry_half_keeps_no_more_sediment_than_it_receives() {
    // Rain on one half of the dome only: the other half runs almost dry,
    // where the deposition law alone grows without bound as the
    // discharge nears 0, while the wet half sets the reference runoff.
    let (grid, theta) = setup();
    let (height, sea) = (relief(&theta), sea(&theta));
    let n = grid.cell_count();
    let p: Vec<f32> = (0..n)
        .map(|k| {
            if grid.point(k)[1] > 0.0 {
                RAIN_MM
            } else {
                1e-3
            }
        })
        .collect();
    let water = Water {
        precipitation_mm: p,
        pet_mm: vec![PET_MM; n],
        ice: vec![false; n],
        year_seconds: YEAR,
    };
    let k = fit(&grid, RADIUS, &height, &sea, &water).unwrap();
    let eroded = erode(&grid, RADIUS, &height, &sea, &water, k).unwrap();
    let top = height.iter().fold(f32::MIN, |a, &b| a.max(b));
    assert!(eroded.iter().all(|h| h.is_finite() && *h <= top));
    // Mass: the land deposits only what it eroded, so its volume does not
    // grow (the sea keeps its floor; what reaches it is lost).
    let volume = |h: &[f32]| -> f64 {
        (0..n)
            .filter(|&k| sea[k] == 0)
            .map(|k| f64::from(h[k]) * grid.area(k))
            .sum()
    };
    assert!(volume(&eroded) <= volume(&height));
}
