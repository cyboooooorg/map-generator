use super::*;
use crate::stats::distance_to;
use science::constants::{EARTH_MEAN_RADIUS, STANDARD_GRAVITY};
use science::relief::plates::{
    Boundary, PLATE_COUNT, PLATE_RMS_SPEED, RELIEF_LEVELS, RELIEF_SPEED, TRENCH_DEPTH,
    TRENCH_WIDTH, boundary_height, orogen_elevation, orogeny_weight, relief_reach, relief_strength,
};

/// A body of 306 km radius: on `Grid::new(GRID)` its cells are about
/// 15 km, a quarter of a trench's width.
const SMALL_RADIUS: Metre = Metre(306e3);

/// Cells per face side of the profile tests.
const GRID: u32 = 32;

/// The body of the ranges test, 1500 km in radius (cells about 75 km):
/// large enough for a collision's flank not to cover the whole sphere, so
/// mid-ocean ridges can lie clear of it, as on Earth.
const RANGES_RADIUS: Metre = Metre(1500e3);

/// Continents in one hemisphere (x > 0), ocean in the other, as the
/// legacy tests.
fn hemisphere(grid: &Grid) -> Vec<bool> {
    (0..grid.cell_count())
        .map(|k| grid.point(k)[0] > 0.0)
        .collect()
}

fn draw(grid: &Grid, seed: u64) -> PlateMap {
    PlateMap::draw(
        grid,
        Seed::new(seed),
        &hemisphere(grid),
        &hemisphere(&speed_grid()),
    )
}

#[test]
fn a_plate_moves_the_same_way_at_every_cell_size() {
    // Read on the world's grid, the speeds differed with it (study 109,
    // section 5): they are read on the fixed grid.
    for seed in 1..=2 {
        let coarse = draw(&Grid::new(8), seed);
        let fine = draw(&Grid::new(16), seed);
        assert_eq!(coarse.motion(), fine.motion(), "seed {seed}");
    }
}

#[test]
fn plates_cover_the_sphere_with_varied_sizes() {
    // legacy-final:crates/mapgen/src/plates.rs:1186.
    let grid = Grid::new(24);
    let map = draw(&grid, 3);
    let count = map.count();
    assert!(
        (PLATE_COUNT.0 as usize..=PLATE_COUNT.1 as usize).contains(&count),
        "{count}"
    );
    assert_eq!(map.plate().len(), grid.cell_count());
    assert_eq!(map.motion().len(), count);
    let mut area = vec![0.0f64; count];
    for (k, &plate) in map.plate().iter().enumerate() {
        area[usize::from(plate)] += grid.area(k);
    }
    let total: f64 = area.iter().sum();
    let shares: Vec<f64> = area.iter().map(|a| a / total).collect();
    // Most plates hold some ground, and they are not all alike.
    assert!(
        shares.iter().filter(|&&s| s > 0.005).count() >= count - 2,
        "{shares:?}"
    );
    let (small, large) = shares
        .iter()
        .fold((1.0f64, 0.0f64), |(a, b), &s| (a.min(s), b.max(s)));
    assert!(large > 3.0 * small.max(0.005), "{shares:?}");
}

#[test]
fn plates_move_at_their_rms_speeds() {
    // Zahirovic et al. 2015: each plate's RMS surface speed within
    // PLATE_RMS_SPEED, slab pull speeding up some of them. On the grid
    // the speeds are read on: another grid's cells give each plate a
    // slightly different area, so an RMS a little off.
    let grid = speed_grid();
    let map = draw(&grid, 5);
    let mut sum = vec![(0.0f64, 0.0f64); map.count()];
    for (k, &plate) in map.plate().iter().enumerate() {
        let v = map.velocity(usize::from(plate), grid.point(k));
        let s = &mut sum[usize::from(plate)];
        s.0 += grid.area(k) * v.iter().map(|c| c * c).sum::<f64>();
        s.1 += grid.area(k);
    }
    let (lo, hi) = PLATE_RMS_SPEED;
    let speeds: Vec<f64> = sum
        .iter()
        .filter(|s| s.1 > 0.0)
        .map(|s| (s.0 / s.1).sqrt())
        .collect();
    for &v in &speeds {
        assert!(v >= lo.0 * (1.0 - 1e-9) && v <= hi.0 * (1.0 + 1e-9), "{v}");
    }
    let middle = (lo.0 + hi.0) / 2.0;
    assert!(speeds.iter().any(|&v| v > middle), "{speeds:?}");
    assert!(speeds.iter().any(|&v| v < middle), "{speeds:?}");
}

#[test]
fn plate_map_is_deterministic() {
    let grid = Grid::new(24);
    let map = draw(&grid, 3);
    assert_eq!(map, draw(&grid, 3));
    assert_ne!(map.plate(), draw(&grid, 4).plate());
    let radius = EARTH_MEAN_RADIUS;
    assert_eq!(
        map.relief(&grid, radius, STANDARD_GRAVITY),
        draw(&grid, 3).relief(&grid, radius, STANDARD_GRAVITY)
    );
}

/// The boundary cells of `map` with their kind and strength.
fn classified(grid: &Grid, map: &PlateMap) -> Vec<(Edge, Boundary, f64)> {
    edges(grid, &map.plate, &map.continental)
        .into_iter()
        .map(|e| {
            let v = MetrePerSecond(e.convergence(&map.motion));
            let kind = e.kind(v.0);
            let strength = relief_strength(kind, v);
            (e, kind, strength)
        })
        .collect()
}

/// Strong enough to reach the top level.
fn strong(strength: f64) -> bool {
    (strength * f64::from(RELIEF_LEVELS)).round() as u32 == RELIEF_LEVELS
}

#[test]
fn boundaries_raise_ranges_and_arcs_and_sink_trenches() {
    // legacy-final:crates/mapgen/src/plates.rs:1333, on what the world pass
    // owns (the profiles' shapes are science's tests): trenches on the
    // sinking side, ranges over collisions, arcs on the overriding side,
    // no mountain ridges on mid-ocean ridges.
    let grid = Grid::new(GRID);
    let radius = RANGES_RADIUS;
    let map = draw(&grid, 5);
    let relief = map.relief(&grid, radius, STANDARD_GRAVITY);
    // Each kind's relief apart (they add up): a trench next to a
    // collision range is still a trench.
    let of = |kinds: &[Boundary]| whole(&map.relief_of(&grid, radius, STANDARD_GRAVITY, kinds));
    let subductions = of(&[Boundary::Andean, Boundary::IslandArc]);
    let collisions = of(&[Boundary::Collision]);
    let cells = classified(&grid, &map);
    let mean = |h: &[f32], ks: &[usize]| {
        ks.iter().map(|&k| f64::from(h[k])).sum::<f64>() / ks.len() as f64
    };
    let subduction = |kind: Boundary| kind == Boundary::Andean || kind == Boundary::IslandArc;
    let (mut trenches, mut ranges) = (0, 0);
    for plate in 0..map.count() as u16 {
        let own: Vec<usize> = (0..grid.cell_count())
            .filter(|&k| map.plate[k] == plate)
            .collect();
        // Trenches: sinking cells lower than the plate 2-3 trench widths
        // out by half a trench.
        let sinking: Vec<usize> = cells
            .iter()
            .filter(|(e, kind, s)| e.plate == plate && subduction(*kind) && e.sinks() && strong(*s))
            .map(|(e, _, _)| e.cell)
            .collect();
        if !sinking.is_empty() {
            let mut mask = vec![false; grid.cell_count()];
            sinking.iter().for_each(|&k| mask[k] = true);
            let d = distance_to(&grid, radius, &mask, Some(TRENCH_WIDTH * 3.0));
            let ring: Vec<usize> = own
                .iter()
                .copied()
                .filter(|&k| f64::from(d[k]) >= 2.0 * TRENCH_WIDTH.0 && d[k].is_finite())
                .collect();
            if !ring.is_empty() {
                let depth = mean(&subductions, &ring) - mean(&subductions, &sinking);
                assert!(
                    depth > TRENCH_DEPTH.0 / 2.0 * relief_scale(STANDARD_GRAVITY),
                    "plate {plate}: trench {depth} m"
                );
                trenches += 1;
            }
        }
        // Ranges: collision cells above their plate's mean.
        let collision: Vec<usize> = cells
            .iter()
            .filter(|(e, kind, s)| e.plate == plate && *kind == Boundary::Collision && strong(*s))
            .map(|(e, _, _)| e.cell)
            .collect();
        if !collision.is_empty() {
            assert!(
                mean(&collisions, &collision) > mean(&collisions, &own),
                "plate {plate}: no range"
            );
            ranges += 1;
        }
    }
    assert!(trenches > 0 && ranges > 0, "{trenches} {ranges}");
    // Arcs: on the overriding side only, a continent over an Andean margin
    // or a plate overriding an island arc. Across the trench the arc's
    // bump keeps a tail under exp(-(arc distance / sigma)²), 4e-4.
    let overrides: Vec<bool> = (0..map.count() as u16)
        .map(|p| {
            cells
                .iter()
                .any(|(e, kind, _)| e.plate == p && *kind == Boundary::IslandArc && !e.sinks())
        })
        .collect();
    let mut arcs = 0;
    for k in 0..grid.cell_count() {
        if relief.arc[k] > 1e-3 {
            assert!(
                map.continental[k] || overrides[usize::from(map.plate[k])],
                "arc {} on the sinking side at {k}",
                relief.arc[k]
            );
            arcs += 1;
        }
    }
    assert!(arcs > 0);
    // Ridges: no mountain ridges on the mid-ocean ridges, but where a
    // ridge meets a collision range: the median ridge cell stays under 0.05.
    let mut ridges: Vec<f32> = cells
        .iter()
        .filter(|(_, kind, s)| *kind == Boundary::Ridge && strong(*s))
        .map(|(e, _, _)| relief.orogeny[e.cell])
        .collect();
    assert!(!ridges.is_empty());
    ridges.sort_by(f32::total_cmp);
    let median = ridges[ridges.len() / 2];
    assert!(median < 0.05, "orogeny {median} on the median ridge cell");
}

/// The relief of the boundaries on a surface at sea level: what they add
/// and the lift of their orogens, the orogeny weight times the elevation.
fn whole(relief: &PlateRelief) -> Vec<f32> {
    (0..relief.height.len())
        .map(|k| relief.height[k] + relief.orogeny[k] * relief.elevation[k])
        .collect()
}

/// The kinds of boundary that build relief.
const RELIEF_KINDS: [Boundary; 5] = [
    Boundary::Collision,
    Boundary::Andean,
    Boundary::IslandArc,
    Boundary::Rift,
    Boundary::Ridge,
];

/// For `kind`, at Earth's gravity: the peak of its profiles and the most
/// any of them changes over `step` metres.
fn profile(kind: Boundary, step: f64) -> (f64, f64) {
    let (mut peak, mut slope) = (0.0f64, 0.0f64);
    for i in -20..=20 {
        let v = MetrePerSecond(RELIEF_SPEED.1.0 * f64::from(i) / 10.0);
        for j in -400..400 {
            let d = f64::from(j) * step / 4.0;
            let at = |d: f64| {
                boundary_height(kind, Metre(d), v).0
                    + orogeny_weight(kind, Metre(d), v).get() * orogen_elevation(kind).0
            };
            let (a, b) = (at(d), at(d + step));
            peak = peak.max(a.abs());
            slope = slope.max((a - b).abs());
        }
    }
    (peak, slope)
}

/// The step bound of the relief of `kind` on `grid` (radius
/// [`SMALL_RADIUS`]): one layer of the layer cake (the kind's peak over
/// RELIEF_LEVELS) plus the steepest change of its profile over the
/// longest edge of the grid. The relief of all kinds is their sum, so
/// each kind is held to its own bound.
fn step_bound(grid: &Grid, kind: Boundary) -> f64 {
    let edge = (0..grid.cell_count())
        .flat_map(|k| grid.neighbours(k).map(move |j| (k, j)))
        .map(|(k, j)| {
            let cos: f64 = grid
                .point(k)
                .iter()
                .zip(grid.point(j))
                .map(|(x, y)| x * y)
                .sum();
            SMALL_RADIUS.0 * cos.clamp(-1.0, 1.0).acos()
        })
        .fold(0.0f64, f64::max);
    let (peak, slope) = profile(kind, edge);
    peak / f64::from(RELIEF_LEVELS) + slope
}

/// The neighbour pairs of `map` whose relief of one kind differs by more
/// than that kind's bound, and whether each crosses a plate boundary or a
/// coastline.
fn steps(grid: &Grid, map: &PlateMap) -> Vec<(Boundary, bool)> {
    let mut found = Vec::new();
    for kind in RELIEF_KINDS {
        let bound = step_bound(grid, kind);
        let relief = whole(&map.relief_of(grid, SMALL_RADIUS, STANDARD_GRAVITY, &[kind]));
        for k in 0..grid.cell_count() {
            for j in grid.neighbours(k) {
                if f64::from((relief[k] - relief[j]).abs()) > bound {
                    let crosses =
                        map.plate[k] != map.plate[j] || map.continental[k] != map.continental[j];
                    found.push((kind, crosses));
                }
            }
        }
    }
    found
}

#[test]
fn boundary_relief_does_not_step_from_cell_to_cell() {
    // legacy-final:crates/mapgen/src/plates.rs:1243: where the nearest
    // boundary changes, the relief does not jump by a whole profile. Pairs
    // across a plate boundary or a coastline are left out: margins and
    // coasts are real steps (see the next test).
    let grid = Grid::new(GRID);
    let inner: Vec<Boundary> = steps(&grid, &draw(&grid, 3))
        .into_iter()
        .filter(|(_, crosses)| !crosses)
        .map(|(kind, _)| kind)
        .collect();
    assert!(inner.is_empty(), "steps inside plates: {inner:?}");
}

#[test]
fn margins_step_only_where_plates_or_crust_change() {
    // Every pair of neighbours whose relief differs by more than the bound
    // crosses a plate boundary or a coastline.
    let grid = Grid::new(GRID);
    let found = steps(&grid, &draw(&grid, 7));
    assert!(found.iter().all(|(_, crosses)| *crosses), "{found:?}");
}

/// #1073: the relief's distance searches run on rayon's threads; the relief
/// does not depend on the thread count.
#[test]
fn the_relief_does_not_depend_on_the_thread_count() {
    let grid = Grid::new(24);
    let map = draw(&grid, 3);
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| map.relief(&grid, EARTH_MEAN_RADIUS, STANDARD_GRAVITY))
    };
    let one = on(1);
    // Not vacuous: the searches found boundaries and raised relief.
    assert!(one.height.iter().any(|&h| h != 0.0));
    assert_eq!(one, on(4));
}

#[test]
fn only_an_advancing_andean_margin_raises_a_plateau() {
    // #1593: the trench and the arc follow every Andean margin, the
    // plateau only those whose continent advances on its trench
    // (`Edge::plateau`).
    let grid = Grid::new(GRID);
    let radius = RANGES_RADIUS;
    let (mut raised, mut bare) = (0, 0);
    for seed in [1, 5] {
        let map = draw(&grid, seed);
        let relief = map.relief_of(&grid, radius, STANDARD_GRAVITY, &[Boundary::Andean]);
        let cells = classified(&grid, &map);
        // Every advancing margin, weak ones too: each lays its share
        // of the plateau. The others are read where they are strong.
        let margins = |plateau: bool| {
            let mut mask = vec![false; grid.cell_count()];
            for (e, kind, s) in &cells {
                if *kind == Boundary::Andean
                    && e.plateau(*kind, &map.motion) == plateau
                    && (plateau || strong(*s))
                {
                    mask[e.cell] = true;
                }
            }
            mask
        };
        let (advancing, others) = (margins(true), margins(false));
        let reach = relief_reach(Boundary::Andean, RELIEF_SPEED.1);
        let near = distance_to(&grid, radius, &advancing, Some(reach));
        for k in 0..grid.cell_count() {
            if advancing[k] && map.continental[k] {
                raised += usize::from(relief.orogeny[k] > 0.0);
            }
            // Clear of every advancing margin: no plateau, whatever the
            // margin's convergence.
            if others[k] && map.continental[k] && !near[k].is_finite() {
                assert_eq!(relief.orogeny[k], 0.0, "seed {seed}, cell {k}");
                bare += 1;
            }
        }
    }
    assert!(raised > 0 && bare > 0, "{raised} {bare}");
}

/// #1593: [`ANDEAN_PLATEAU_ADVANCE`] keeps Earth's share of the
/// Andean margins' length (`andean_plateau_share`), pooled over the
/// present and dates to 300 Myr on either side.
#[test]
#[ignore = "heavy: draws the continents and plates of 56 Earths on a 120 km grid"]
fn the_plateau_threshold_keeps_earths_share_of_the_andean_margins() {
    use crate::relief::passes::{Forcing, continental_crust, continents, continents_at};
    use science::relief::plates::andean_plateau_share;
    let mut trace = timeline::Trace::new();
    let state = crate::fixtures::earth_relief_fixture(&mut trace);
    let forcing = Forcing::read(&state).unwrap();
    let grid = Grid::for_radius(EARTH_MEAN_RADIUS, Metre(120e3));
    let (mut plateaus, mut margins) = (0_usize, 0_usize);
    for offset in [0.0, 75.0, -75.0, 150.0, -150.0, 300.0, -300.0] {
        for s in 1..=8 {
            let seed = Seed::new(s);
            let crust = continental_crust(&speed_grid(), seed, &forcing);
            let mut drift = None;
            let (_, continental) = if offset == 0.0 {
                continents(&grid, seed, &forcing)
            } else {
                continents_at(
                    &grid,
                    seed,
                    &forcing,
                    Some(&mut |c| {
                        let d = drift::Drift::draw(
                            &grid,
                            seed.derive("relief.plates"),
                            forcing.radius,
                            offset,
                            c,
                            &crust,
                        );
                        let origin = d.origin.clone();
                        drift = Some(d);
                        origin
                    }),
                )
            };
            let map = match drift {
                Some(d) => d.into_map(continental),
                None => PlateMap::draw(&grid, seed.derive("relief.plates"), &continental, &crust),
            };
            for (e, kind, _) in classified(&grid, &map) {
                if kind == Boundary::Andean {
                    margins += 1;
                    plateaus += usize::from(e.plateau(kind, &map.motion));
                }
            }
        }
    }
    let share = plateaus as f64 / margins as f64;
    println!("{plateaus} of {margins} Andean boundary cells raise a plateau: {share:.4}");
    // The threshold is kept to two figures: 0.1 cm/yr moves the share by
    // about 0.005.
    assert!((share - andean_plateau_share()).abs() < 0.01, "{share}");
}

/// The share of a sphere's area each of two plates holds.
fn shares(grid: &Grid, plate: &[u16]) -> [f64; 2] {
    let mut area = [0.0; 2];
    for (k, &i) in plate.iter().enumerate() {
        area[usize::from(i)] += grid.area(k);
    }
    let total = area[0] + area[1];
    area.map(|a| a / total)
}

#[test]
fn a_plate_takes_its_continent_before_the_ocean_round_it() {
    // Two centres as far from the coast, one on each side, no weight:
    // the case is symmetric but for the costs, so at equal costs they
    // would meet on the coast. Ocean costs more, so the continent's
    // plate holds its whole continent and spills over.
    let grid = Grid::new(GRID);
    let crust = hemisphere(&grid);
    let centres = [
        [0.5f64.cos(), 0.5f64.sin(), 0.0],
        [-(0.5f64.cos()), 0.5f64.sin(), 0.0],
    ];
    let (plate, _) = grown(&grid, &crust, &centres, &[0.0, 0.0]);
    assert!((0..grid.cell_count()).all(|k| !crust[k] || plate[k] == 0));
    let [land, ocean] = shares(&grid, &plate);
    assert!(land > 0.6 && ocean > 0.1, "{land} {ocean}");
}

#[test]
fn the_cost_of_a_coast_holds_a_boundary_on_it_at_any_cell_size() {
    // A centre at the pole of each hemisphere; the ocean's starts a
    // quarter turn ahead, which makes up its slower growth: both reach
    // the coast together, and neither pays to cross it. Read on a finer
    // and a coarser grid, the boundary is that grid's own coast.
    let coarse = speed_grid();
    let crust = hemisphere(&coarse);
    let centres = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
    let quarter = std::f64::consts::FRAC_PI_2;
    let mut drawn = Drawn::new(Seed::new(1), &crust);
    (drawn.grown, drawn.reached) = grown(&coarse, &crust, &centres, &[0.0, quarter]);
    assert!((0..coarse.cell_count()).all(|k| drawn.grown[k] == u16::from(!crust[k])));
    for side in [48, 200] {
        let grid = Grid::new(side);
        let continental = hemisphere(&grid);
        let plate = drawn.plates_of(&grid, &continental);
        assert!(
            (0..grid.cell_count()).all(|k| plate[k] == u16::from(!continental[k])),
            "{side}"
        );
    }
}

/// The calibration of [`PLATE_OCEAN_COST`] and [`PLATE_COAST_COST`]:
/// the present of the generator's own Earths has Earth's lengths of
/// collision and of Andean margin, medians of seeds 1 to 8. A boundary
/// cell counts for half its width, both sides being counted.
#[test]
#[ignore = "heavy: draws the continents and plates of 8 Earths on a 120 km grid"]
fn the_plates_keep_earths_collisions_and_andean_margins() {
    use crate::relief::passes::{Forcing, continental_crust, continents};
    use science::relief::plates::{CONTINENTAL_CONVERGENT_LENGTH, andean_margin_length};
    let mut trace = timeline::Trace::new();
    let state = crate::fixtures::earth_relief_fixture(&mut trace);
    let forcing = Forcing::read(&state).unwrap();
    let cell = Metre(120e3);
    let grid = Grid::for_radius(EARTH_MEAN_RADIUS, cell);
    let (mut collisions, mut margins) = (Vec::new(), Vec::new());
    for s in 1..=8 {
        let seed = Seed::new(s);
        let crust = continental_crust(&speed_grid(), seed, &forcing);
        let (_, continental) = continents(&grid, seed, &forcing);
        let map = PlateMap::draw(&grid, seed.derive("relief.plates"), &continental, &crust);
        let kinds = classified(&grid, &map);
        let length = |kind: Boundary| {
            kinds.iter().filter(|(_, k, _)| *k == kind).count() as f64 * cell.0 / 2.0
        };
        collisions.push(length(Boundary::Collision));
        margins.push(length(Boundary::Andean));
    }
    let median = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v[3] + v[4]) / 2.0
    };
    let (collision, andean) = (median(&mut collisions), median(&mut margins));
    println!("collisions {collisions:?}\nAndean margins {margins:?}");
    println!("medians: {collision} m of collision, {andean} m of Andean margin");
    // Measured: 3 % over and 4 % under (#1600). A step of either cost
    // in the study's table (2 to 4, 0.1 to 0.3 rad) moves a median by a
    // fifth or more (Wiki study 129, section 5): 15 % tells the fitted
    // pair from its neighbours and leaves room for the 4 %.
    let near = |found: f64, earth: Metre| (found / earth.0 - 1.0).abs() < 0.15;
    assert!(
        near(collision, CONTINENTAL_CONVERGENT_LENGTH),
        "{collision}"
    );
    assert!(near(andean, andean_margin_length()), "{andean}");
}
