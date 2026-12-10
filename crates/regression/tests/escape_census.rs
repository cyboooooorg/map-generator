//! The drawn population against the hot-Neptune desert and the radius
//! valley (#1151, Wiki study 75): the 14 archetypes × seeds 1 to 100, plus
//! `super-earth` and `mini-neptune` × seeds 101 to 600 for the valley,
//! every planet of every system, deduplicated (one seed draws the same
//! planets round several asked archetypes).
//!
//! Tier 3: about 2 400 systems, some 2 h of CPU in a release build, on
//! three threads.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use system::planet::Chain;
use system::{
    ArchetypeId, Generated, INPUTS_SCHEMA, Inputs, Request, SystemError, SystemRequest,
    generate_with,
};
use timeline::{BodyState, Code, Seed};

/// Definition: the archetypes the census of study 75 asks for, one per
/// system.
const ARCHETYPES: [&str; 14] = [
    "earth-like",
    "hot-jupiter",
    "hot-neptune",
    "jupiter-like",
    "lava-world",
    "mars-like",
    "mercury-like",
    "mini-neptune",
    "neptune-like",
    "ocean-world",
    "saturn-like",
    "super-earth",
    "uranus-like",
    "venus-like",
];

/// Definition: the archetypes asked again over seeds 101 to 600, to give
/// the valley about 1 000 planets (study 75, § 3).
const VALLEY_ARCHETYPES: [&str; 2] = ["super-earth", "mini-neptune"];

/// Source: the hosts of the valley's sample, 0.5 to 1.4 M☉ (Petigura et
/// al. 2022, Table 3; the user's choice of 2026-12-10, study 75), also
/// used for the desert.
const HOST_MASS: (f64, f64) = (0.5, 1.4);

/// Calibration: the highest share of drawn planets of [`HOST_MASS`] hosts
/// within 30 d inside the desert of Castro-González et al. 2024 (0.1 %
/// observed), chosen by the user on 2026-12-10 from study 75, § 5: 2.23 %
/// measured by this test's census (25 of 1 119), 14.4 % of FGK hosts
/// before #1151.
const DESERT_MAX_SHARE: f64 = 0.03;

/// Calibration: the valley's slope `m` the fit must find, chosen by the
/// user on 2026-12-10 (study 75, § 5): negative, as every published fit
/// (−0.11 ± 0.02, Petigura et al. 2022, Table 3); −0.16 by this test's
/// fit, bootstrap of the FGK census −0.19 to −0.08.
const VALLEY_SLOPE: (f64, f64) = (-0.25, -0.03);

/// Calibration: the valley's centre at 10 d, in R⊕, chosen by the user on
/// 2026-12-10 (study 75, § 5): 1.84 ± 0.03 observed (Petigura et al.
/// 2022, Table 3); 1.70 by this test's fit, bootstrap of the FGK census
/// 1.66 to 1.76, a known 8 % departure.
const VALLEY_CENTRE: (f64, f64) = (1.60, 1.95);

/// Definition: the requests the census leaves out, each for an open bug:
/// super-earth 174 fails with `contract.not-finite` on
/// `surface.zonal.water` (#1145). Any other error fails the test.
const KNOWN_FAILURES: [(&str, u64); 1] = [("super-earth", 174)];

/// Definition: the census's worker threads, few enough to leave the
/// shared machine and the oracle's timed draws their cores.
const WORKERS: usize = 3;

/// One planet of the census.
struct Row {
    key: (u64, u64, u64, u64),
    asked: bool,
    host_mass: f64,
    period: f64,
    radius: f64,
}

/// The planets of one system, or `None` when the draw finds no room for
/// the asked archetype (super-earth 26, for one) or the request is a
/// [`KNOWN_FAILURES`].
fn census_of(archetype: &'static str, seed: u64) -> Option<Vec<Row>> {
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: [(ArchetypeId(Code::of(archetype)), 1)].into(),
        }),
    };
    let Generated {
        drawn, timelines, ..
    } = match generate_with(&inputs, Chain) {
        Ok(generated) => generated,
        Err(SystemError::NoRoom { .. }) => return None,
        Err(_) if KNOWN_FAILURES.contains(&(archetype, seed)) => return None,
        Err(error) => panic!("{archetype} {seed}: {error:?}"),
    };
    let teff = drawn.star.effective_temperature.value().0;
    let host_mass = drawn.star.mass.value().0;
    let rows = drawn
        .placements
        .iter()
        .zip(&timelines[1..])
        .filter_map(
            |(placement, timeline)| match timeline.keyframes[0].state() {
                BodyState::Planet(state) => Some(Row {
                    key: (
                        seed,
                        state.orbit.semi_major_axis.value().0.to_bits(),
                        placement.trial.mass.value().0.to_bits(),
                        teff.to_bits(),
                    ),
                    asked: placement.trial.archetype.is_some(),
                    host_mass,
                    period: state.orbit.period.value().0,
                    radius: state.bulk.radius.value().0,
                }),
                _ => None,
            },
        )
        .collect();
    Some(rows)
}

/// Every system of the census on [`WORKERS`] threads, gathered in the
/// jobs' order. The first failure stops every worker.
fn census() -> Vec<Row> {
    let jobs: Vec<(&'static str, u64)> = ARCHETYPES
        .iter()
        .flat_map(|&a| (1..=100).map(move |s| (a, s)))
        .chain(
            VALLEY_ARCHETYPES
                .iter()
                .flat_map(|&a| (101..=600).map(move |s| (a, s))),
        )
        .collect();
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let results: Mutex<Vec<Option<Vec<Row>>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                while !failed.load(Ordering::Relaxed) {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(archetype, seed)) = jobs.get(i) else {
                        break;
                    };
                    let Ok(rows) = std::panic::catch_unwind(|| census_of(archetype, seed)) else {
                        failed.store(true, Ordering::Relaxed);
                        panic!("the census stopped at {archetype} {seed}");
                    };
                    results.lock().unwrap()[i] = rows;
                }
            });
        }
    });
    let mut seen = BTreeSet::new();
    results
        .into_inner()
        .unwrap()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|row| seen.insert(row.key))
        .collect()
}

fn sun_like(row: &Row) -> bool {
    (HOST_MASS.0..=HOST_MASS.1).contains(&row.host_mass)
}

/// Source: the desert of Castro-González et al. 2024, eqs. 6 to 9, in
/// `LP = log P/d` and `LR = log R/R⊕`: under `LR = −0.43 LP + 1.14` and
/// above `LR = 0.55 LP + 0.36`, left of `LP = 0.47`, closed on the left at
/// `LR` 1.20 and −0.07 (study 75, § 1.2).
fn in_desert(row: &Row) -> bool {
    let (x, y) = (row.period.log10(), row.radius.log10());
    let top = if x >= 0.12 { -0.43 * x + 1.14 } else { 1.20 };
    let bottom = if x >= -0.30 { 0.55 * x + 0.36 } else { -0.07 };
    x <= 0.47 && bottom < y && y < top
}

/// Definition: the valley's fit of study 75, § 3. The line
/// `log R = log R₀ + m log(P / 10 d)` over 3 to 32 d and 1 to 4 R⊕ that
/// minimises the planets within ±0.04 dex against the mean of the bands
/// 0.08 to 0.16 dex above and below (each holding 10 or more), `m` by
/// 0.01 from −0.30 to 0.10, `R₀` by 0.02 R⊕ from 1.40 to 2.38.
fn valley(rows: &[&Row]) -> (f64, f64) {
    let w = 0.04;
    let points: Vec<(f64, f64)> = rows
        .iter()
        .filter(|r| (3.0..=32.0).contains(&r.period) && (1.0..=4.0).contains(&r.radius))
        .map(|r| ((r.period / 10.0).log10(), r.radius.log10()))
        .collect();
    let mut best: Option<(f64, f64, f64)> = None;
    for i in -30..=10 {
        let m = f64::from(i) / 100.0;
        for j in (140..240).step_by(2) {
            let r0 = f64::from(j) / 100.0;
            let (mut inside, mut above, mut below) = (0_u32, 0_u32, 0_u32);
            for &(x, y) in &points {
                let t = y - r0.log10() - m * x;
                if t.abs() < w {
                    inside += 1;
                } else if 2.0 * w < t && t < 4.0 * w {
                    above += 1;
                } else if -4.0 * w < t && t < -2.0 * w {
                    below += 1;
                }
            }
            if above >= 10 && below >= 10 {
                let score = f64::from(inside + 1) / (f64::from(above + below) / 2.0);
                if best.is_none_or(|(s, _, _)| score < s) {
                    best = Some((score, m, r0));
                }
            }
        }
    }
    let (_, m, r0) = best.expect("no line with both flanks");
    (m, r0)
}

#[test]
#[ignore = "heavy: draws about 2 400 systems (the census of Wiki study 75)"]
fn the_drawn_population_keeps_the_desert_and_the_valley() {
    let rows = census();
    let close: Vec<&Row> = rows
        .iter()
        .filter(|r| !r.asked && sun_like(r) && r.period < 30.0)
        .collect();
    let inside = close.iter().filter(|r| in_desert(r)).count();
    let share = inside as f64 / close.len() as f64;
    let (m, r0) = valley(&rows.iter().filter(|r| sun_like(r)).collect::<Vec<_>>());
    println!(
        "desert: {inside} of {} drawn planets of 0.5-1.4 Msun hosts within 30 d ({:.2} %); valley: m {m:.2}, R0 {r0:.2} R⊕",
        close.len(),
        share * 100.0
    );
    assert!(share <= DESERT_MAX_SHARE, "desert share {share}");
    assert!(
        (VALLEY_SLOPE.0..=VALLEY_SLOPE.1).contains(&m),
        "valley slope {m}"
    );
    assert!(
        (VALLEY_CENTRE.0..=VALLEY_CENTRE.1).contains(&r0),
        "valley centre {r0}"
    );
}
