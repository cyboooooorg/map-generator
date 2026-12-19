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
    let next = step(&routing, &area, &start, k, 0.0, 1.0, &mut vec![0.0; n]);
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
    // A cap of ice over half the dome, from 1 to 1.6 rad.
    let ice: Vec<bool> = theta.iter().map(|&t| (1.0..1.6).contains(&t)).collect();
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
    fill_lakes(&drainage, &[volume / 2.0], &[volume], 1.0, &mut half);
    for &k in &floor {
        assert!((half[k] - (start[k] + depth(k) / 2.0)).abs() < 1e-9);
    }
    let mut full = start.clone();
    fill_lakes(&drainage, &[volume * 2.0], &[volume], 1.0, &mut full);
    for &k in &floor {
        assert!((full[k] - f64::from(level[k])).abs() < 1e-9);
    }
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
