//! The fluvial erosion pass (#635): the fit of its erodibility table on
//! the earth-like reference world, and what the pass does to the relief,
//! the lakes and the closed basins of the oracle's planet archetypes
//! over seeds 1 to 16, before and after.
//!
//! Tier 3: it builds worlds at 15 km.

use regression::oracle::{ARCHETYPES, CELL, SEEDS};
use regression::{in_order, references};
use science::units::Metre;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, PlanetState, Seed};
use world::climate::{Forcing, steps_and_rain};
use world::relief::{Relief, generate};
use world::surface::{self, Drainage, LIQUID};
use world::{Grid, Values, erode_relief, erodibility_fit};

/// Definition: the cell sizes of the erodibility table, m (#635).
const TABLE_CELLS: [f64; 3] = [15e3, 60e3, 240e3];

/// Definition: how far the table's erodibility may stray from the fit on
/// the reference world: the table is written to four significant digits,
/// and its sizes are the grids' nominal ones.
const TABLE_TOLERANCE: f64 = 0.01;

/// Definition: the census's cores, the world's passes included
/// ([`in_order`]'s pool, #1390), as the escape census's: six, about the
/// uncapped census's 5.4 cores on average (#1362), the rest left to the
/// oracle's timed draws.
const WORKERS: usize = 6;

/// Definition: the hypsometry's thresholds, m above the sea (study 84's
/// ETOPO comparison, `docs/science/erosion.md`).
const LOW: f32 = 500.0;
const HIGH: f32 = 2000.0;
const TOP: f32 = 4000.0;

/// Source: Earth's hollows that hold their water, on the project's 15 km
/// grid: ETOPO 2022's depressions (NOAA NCEI 2022) whose lake does not
/// overflow under CRU CL 2.0's rain (New et al. 2002) in the engine's
/// water balance, their share of the land and their area-weighted mean
/// depth, m (Wiki study 116, § 10). The Black Sea and the Baltic, closed
/// at 15 km for lack of their straits, count as sea (the user's decision,
/// 2026-12-31, #1582). ETOPO's other depressions, 7.3 % of the land, are
/// left out: they overflow, and the pass breaches the worlds' ones (the
/// user's decision, 2026-12-30, #1582).
const EARTH_CLOSED_HOLLOWS: (f64, f64) = (0.0439, 103.5);

/// Calibration: how far the eroded `earth-like` worlds' medians may stray
/// from [`EARTH_CLOSED_HOLLOWS`], as a share of them: twice the 13 % the
/// calibrated depth left on all of ETOPO's hollows (Wiki study 106, § 4),
/// kept for the hollows that hold their water (the user's decision,
/// 2026-12-30, #1582).
const HOLLOWS_TOLERANCE: f64 = 0.26;

/// The `earth-like` planet of the reference requests (request 7), at its
/// present keyframe, with its seed.
fn reference_earth() -> (&'static PlanetState, Seed) {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    references()
        .iter()
        .flat_map(|r| r.drawn.placements.iter().zip(r.planet_timelines()))
        .find_map(|(placement, timeline)| {
            if placement.trial.archetype.as_ref() != Some(&earth_like) {
                return None;
            }
            let (_, keyframe) = timeline.present_keyframe()?;
            match keyframe.state() {
                BodyState::Planet(state) => Some((state, timeline.seed)),
                _ => None,
            }
        })
        .expect("an earth-like reference planet")
}

/// Prints the erodibility fitted on the reference world at each of the
/// table's sizes, and checks the table against it.
#[test]
#[ignore = "heavy: builds the earth-like reference relief and its climate at 15, 60 and 240 km"]
fn the_erodibility_table_erodes_the_reference_at_the_earth_rate() {
    let (state, seed) = reference_earth();
    let radius = Metre::from(*state.bulk.radius.value());
    let mut failures = Vec::new();
    for cell in TABLE_CELLS {
        let grid = Grid::for_radius(radius, Metre(cell));
        let fitted = erodibility_fit(state, seed, &grid)
            .expect("the reference world builds")
            .expect("the pass runs on the reference world");
        let table = surface::erodibility(cell);
        println!(
            "{:.0} km: fitted K = {fitted:.4e}, table {table:.4e}",
            cell / 1e3
        );
        let close = (table / fitted - 1.0).abs() < TABLE_TOLERANCE;
        if !close {
            failures.push(format!(
                "{:.0} km: table {table:.4e}, fit {fitted:.4e}",
                cell / 1e3
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

/// What a relief's world holds, as shares of its land.
#[derive(Clone, Copy, Debug, Default)]
struct Census {
    land: f64,
    low: f64,
    high: f64,
    top: f64,
    mean_height: f64,
    lakes: f64,
    closed: f64,
    /// The hollows' share of the land, and their mean depth, m.
    hollows: f64,
    depth: f64,
    /// The same for the hollows that hold their water.
    closed_hollows: f64,
    closed_depth: f64,
}

/// The census of `relief` under the climate and surface of `state` (the
/// flow of `world::build`), `None` without a surface.
fn census(state: &PlanetState, grid: &Grid, relief: &Relief) -> Option<Census> {
    let (Values::F32(height), Values::U8(sea)) = (&relief.height.values, &relief.sea.values) else {
        panic!("the height is f32 and the sea mask u8")
    };
    let radius = Metre::from(*state.bulk.radius.value());
    let n = grid.cell_count();
    let total: f64 = (0..n).map(|k| grid.area(k)).sum();
    let area =
        |f: &dyn Fn(usize) -> bool| -> f64 { (0..n).filter(|&k| f(k)).map(|k| grid.area(k)).sum() };
    let land = area(&|k| sea[k] == 0);
    if land == 0.0 {
        return None;
    }
    let mean_height = (0..n)
        .filter(|&k| sea[k] == 0)
        .map(|k| f64::from(height[k]) * grid.area(k))
        .sum::<f64>()
        / land;
    let mut c = Census {
        land: land / total,
        low: area(&|k| sea[k] == 0 && height[k] < LOW) / land,
        high: area(&|k| sea[k] == 0 && height[k] > HIGH) / land,
        top: area(&|k| sea[k] == 0 && height[k] > TOP) / land,
        mean_height,
        lakes: f64::NAN,
        closed: f64::NAN,
        hollows: f64::NAN,
        depth: f64::NAN,
        closed_hollows: f64::NAN,
        closed_depth: f64::NAN,
    };
    let drainage = Drainage::new(grid, height, sea);
    if let Some(drainage) = &drainage {
        let level = drainage.level();
        let floor = area(&|k| sea[k] == 0 && level[k] > height[k]);
        let volume: f64 = (0..n)
            .filter(|&k| sea[k] == 0)
            .map(|k| f64::from(level[k] - height[k]) * grid.area(k))
            .sum();
        c.hollows = floor / land;
        c.depth = volume / floor;
    }
    let (Ok(climate), Ok(forcing)) = (Forcing::read(state), surface::Forcing::read(state)) else {
        return Some(c);
    };
    let (map, rain) = steps_and_rain(&climate, grid, radius, height, sea);
    let layers = surface::layers(
        &forcing,
        &climate,
        grid,
        radius,
        &map,
        rain.as_ref(),
        height,
        sea,
        &relief.cones,
    )
    .ok()?;
    let Some((_, liquid)) = layers
        .fields
        .iter()
        .find(|(id, _)| id.0 == Code::of(LIQUID))
    else {
        return Some(c);
    };
    let Values::U8(liquid) = &liquid.values else {
        panic!("the liquid is u8")
    };
    c.lakes = area(&|k| sea[k] == 0 && liquid[k] != 0) / land;
    if !layers.closed_catchment.is_empty() {
        c.closed = area(&|k| layers.closed_catchment[k]) / land;
        let held = area(&|k| layers.closed_hollow[k]);
        c.closed_hollows = held / land;
        if let Some(drainage) = &drainage {
            let level = drainage.level();
            c.closed_depth = (0..n)
                .filter(|&k| layers.closed_hollow[k])
                .map(|k| f64::from(level[k] - height[k]) * grid.area(k))
                .sum::<f64>()
                / held;
        }
    }
    Some(c)
}

fn median(mut values: Vec<f64>) -> f64 {
    values.retain(|v| v.is_finite());
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(f64::total_cmp);
    let m = values.len() / 2;
    if values.len() % 2 == 1 {
        values[m]
    } else {
        (values[m - 1] + values[m]) / 2.0
    }
}

/// A case's outcome: whether the pass changed the relief, then the census
/// of the relief alone and of the eroded relief.
type Row = (bool, Census, Census);

/// One case of the census: the archetype's planet of `seed`, its relief
/// alone and eroded, whether the pass changed it, and their census; `None`
/// when the system, the planet, the relief or a census is not built.
fn case(archetype: &'static str, seed: u32) -> Option<Row> {
    let id = ArchetypeId(Code::of(archetype));
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(u64::from(seed)),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: [(id.clone(), 1)].into(),
        }),
    };
    let generated = generate_with(&inputs, Chain).ok()?;
    let i = generated
        .drawn
        .placements
        .iter()
        .position(|p| p.trial.archetype.as_ref() == Some(&id))?;
    let timeline = &generated.timelines[i + 1];
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        return None;
    };
    let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
    let before = generate(state, timeline.seed, &grid).ok()?;
    let mut after = before.clone();
    erode_relief(state, &grid, &mut after).ok()?;
    let eroded = before != after;
    let b = census(state, &grid, &before)?;
    let a = census(state, &grid, &after)?;
    Some((eroded, b, a))
}

/// Every case of the census on [`WORKERS`] threads, in the archetypes'
/// and the seeds' order ([`in_order`]).
fn cases() -> Vec<(&'static str, u32, Option<Row>)> {
    let jobs: Vec<(&'static str, u32)> = ARCHETYPES
        .iter()
        .flat_map(|&a| SEEDS.map(move |s| (a, s)))
        .collect();
    let rows = in_order(&jobs, WORKERS, |&(archetype, seed)| case(archetype, seed));
    jobs.into_iter()
        .zip(rows)
        .map(|((archetype, seed), row)| (archetype, seed, row))
        .collect()
}

/// Prints, per archetype and seed of the oracle, the hypsometry, the
/// lakes and the closed basins of the relief alone and of the eroded
/// relief, then the medians. It asserts that the `earth-like` hollows that
/// hold their water are near Earth's in area and depth (#1433, #1582),
/// and that every `earth-like` is built and eroded by the pass: that
/// archetype sets Earth's bulk water and keeps its temperate state (`system::archetype`), so a
/// sea, land and liquid water at the surface, the pass's conditions
/// (#1362); the rest is a report (#635).
#[test]
#[ignore = "heavy: builds the oracle's worlds at 15 km"]
fn the_erosion_census() {
    let cases = cases();
    let mut uneroded = Vec::new();
    let mut hollows = (f64::NAN, f64::NAN);
    for archetype in ARCHETYPES {
        let mut rows: [Vec<Census>; 2] = Default::default();
        for (_, seed, row) in cases.iter().filter(|(a, _, _)| *a == archetype) {
            if archetype == "earth-like" && !matches!(row, Some((true, _, _))) {
                uneroded.push(*seed);
            }
            let Some((eroded, b, a)) = row else {
                continue;
            };
            println!(
                "{archetype} {seed}: eroded {eroded} | land {:.3} -> {:.3}, <500 m {:.3} -> {:.3}, >2 km {:.3} -> {:.3}, >4 km {:.3} -> {:.3}, mean {:.0} -> {:.0} m, lakes {:.3} -> {:.3}, closed {:.3} -> {:.3}, hollows {:.3} -> {:.3}, {:.0} -> {:.0} m deep, closed hollows {:.3} -> {:.3}, {:.0} -> {:.0} m deep",
                b.land,
                a.land,
                b.low,
                a.low,
                b.high,
                a.high,
                b.top,
                a.top,
                b.mean_height,
                a.mean_height,
                b.lakes,
                a.lakes,
                b.closed,
                a.closed,
                b.hollows,
                a.hollows,
                b.depth,
                a.depth,
                b.closed_hollows,
                a.closed_hollows,
                b.closed_depth,
                a.closed_depth
            );
            rows[0].push(*b);
            rows[1].push(*a);
        }
        for (label, row) in ["relief alone", "eroded"].iter().zip(&rows) {
            let m = |f: fn(&Census) -> f64| median(row.iter().map(f).collect());
            println!(
                "MEDIAN {archetype} {label} ({} of {} seeds built): <500 m {:.3}, >2 km {:.3}, >4 km {:.3}, mean {:.0} m, lakes {:.3}, closed {:.3}, hollows {:.3}, {:.0} m deep, closed hollows {:.3}, {:.0} m deep",
                row.len(),
                SEEDS.count(),
                m(|c| c.low),
                m(|c| c.high),
                m(|c| c.top),
                m(|c| c.mean_height),
                m(|c| c.lakes),
                m(|c| c.closed),
                m(|c| c.hollows),
                m(|c| c.depth),
                m(|c| c.closed_hollows),
                m(|c| c.closed_depth)
            );
        }
        if archetype == "earth-like" {
            let m = |f: fn(&Census) -> f64| median(rows[1].iter().map(f).collect());
            hollows = (m(|c| c.closed_hollows), m(|c| c.closed_depth));
        }
    }
    assert!(
        uneroded.is_empty(),
        "earth-like not built or not eroded on seeds {uneroded:?}"
    );
    assert!(hollows.0.is_finite(), "no hollow measured on earth-like");
    let near = |value: f64, earth: f64| (value / earth - 1.0).abs() <= HOLLOWS_TOLERANCE;
    assert!(
        near(hollows.0, EARTH_CLOSED_HOLLOWS.0) && near(hollows.1, EARTH_CLOSED_HOLLOWS.1),
        "earth-like closed hollows {hollows:?} against Earth's {EARTH_CLOSED_HOLLOWS:?}"
    );
}
