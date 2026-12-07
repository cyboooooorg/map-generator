//! The legacy oracle (#865): worlds of `legacy-final` and of the rewrite
//! compared per rocky archetype, as distributions over seeds 1 to 16, never
//! seed by seed. Prints a report (land share, relief shape, temperature,
//! biome group shares: quartiles of both sides, Cliff's delta,
//! Anderson-Darling); asserts nothing on it, the main session judges.
//!
//! Tier 3: needs the legacy binary (`mise run oracle:legacy`, which
//! `mise run test:heavy` runs and points `MAPGEN_LEGACY_BIN` to).
//! Design: `docs/superpowers/specs/2026-12-07-legacy-oracle-design.md`.

// The oracle runs the legacy binary and reads its files, in tier 3 only.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use regression::oracle::legacy::run_legacy;
use regression::oracle::sample::{Sample, legacy_sample, new_sample};
use regression::oracle::stats::{anderson_darling, cliff_delta, magnitude, quartiles};
use science::units::Metre;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, Seed};
use world::grid::Grid;

/// Definition: the archetypes the oracle compares.
const ARCHETYPES: [&str; 7] = [
    "earth-like",
    "mars-like",
    "venus-like",
    "mercury-like",
    "ocean-world",
    "lava-world",
    "super-earth",
];

/// Definition: the seeds of every archetype.
const SEEDS: std::ops::RangeInclusive<u32> = 1..=16;

/// Definition: the cell size of the new side, as `map-generator world`.
const CELL: Metre = Metre(15e3);

/// The new world of `archetype` and `seed`; `None` is a refusal (an `Err`
/// of the draw or of `world::build`, no such placement, no relief field).
fn new_world(archetype: &'static str, seed: u32) -> Option<Sample> {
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
    let (world, _) = world::build(
        state,
        timeline.seed,
        grid.clone(),
        timeline.body,
        0,
        system::ENGINE_VERSION,
    )
    .ok()?;
    new_sample(&grid, &world)
}

/// Both sides' samples of one archetype, one entry per seed (`None`: refused).
type Pairs = Vec<(Option<Sample>, Option<Sample>)>;

fn run(bin: &std::path::Path, archetype: &'static str) -> Pairs {
    SEEDS
        .map(|seed| {
            let dir = std::env::temp_dir().join(format!(
                "legacy-oracle-{}-{archetype}-{seed}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let legacy = run_legacy(bin, archetype, seed, &dir)
                .unwrap_or_else(|e| panic!("legacy {archetype} seed {seed}: {e}"));
            std::fs::remove_dir_all(&dir).ok();
            (
                legacy.map(|w| legacy_sample(&w)),
                new_world(archetype, seed),
            )
        })
        .collect()
}

/// One report line: both sides' quartiles, delta, Anderson-Darling.
fn line(label: &str, legacy: &[f64], new: &[f64]) {
    let q = |v: &[f64]| {
        if v.is_empty() {
            "-".to_owned()
        } else {
            quartiles(v).map(|x| format!("{x:.3}")).join("/")
        }
    };
    let mut tail = String::from("delta -, T -, p -");
    if !legacy.is_empty() && !new.is_empty() {
        let d = cliff_delta(legacy, new);
        let pooled: Vec<f64> = legacy.iter().chain(new).copied().collect();
        let distinct = pooled.iter().any(|&x| x != pooled[0]);
        let ad = (legacy.len() >= 2 && new.len() >= 2 && distinct)
            .then(|| anderson_darling(&[legacy, new]));
        tail = match ad {
            Some(a) => format!(
                "delta {d:+.2} ({}), T {:.2}, p {:.3}",
                magnitude(d),
                a.t,
                a.p
            ),
            None => format!("delta {d:+.2} ({}), T -, p -", magnitude(d)),
        };
    }
    println!(
        "  {label:<34} legacy n={:<2} {}  new n={:<2} {}  {tail}",
        legacy.len(),
        q(legacy),
        new.len(),
        q(new),
    );
}

/// The values of `pick` over one side's seeds, `None`s left out.
fn column(side: &[&Sample], pick: impl Fn(&Sample) -> Option<f64>) -> Vec<f64> {
    side.iter().filter_map(|s| pick(s)).collect()
}

fn report(archetype: &str, pairs: &Pairs) {
    let legacy: Vec<&Sample> = pairs.iter().filter_map(|p| p.0.as_ref()).collect();
    let new: Vec<&Sample> = pairs.iter().filter_map(|p| p.1.as_ref()).collect();
    println!(
        "\n{archetype}: refused legacy {}/{n}, new {}/{n}",
        pairs.len() - legacy.len(),
        pairs.len() - new.len(),
        n = pairs.len()
    );
    let both = |label: &str, pick: &dyn Fn(&Sample) -> Option<f64>| {
        line(label, &column(&legacy, pick), &column(&new, pick));
    };
    both("land share", &|s| Some(s.land_share));
    both(
        "relief shape (legacy index not in metres; affine assumed)",
        &|s| s.relief_shape,
    );
    // Source: legacy-final crates/mapgen/src/climate.rs:14, TEMPERATURE_RANGE
    // (-200, 600) °C: its raw_data export clamps every temperature to it.
    let ceiling_k = 600.0 + science::constants::ZERO_CELSIUS;
    let clipped = legacy
        .iter()
        .filter(|s| s.temperature_k.is_some_and(|t| t[2] >= ceiling_k - 0.01))
        .count();
    if clipped > 0 {
        println!(
            "  note: legacy temperatures clipped at {ceiling_k} K on {clipped} seeds (its export's range): its T rows are lower bounds"
        );
    }
    both("T mean K", &|s| s.temperature_k.map(|t| t[0]));
    both("T p5 K", &|s| s.temperature_k.map(|t| t[1]));
    both("T p95 K", &|s| s.temperature_k.map(|t| t[2]));
    let names: BTreeSet<&str> = legacy
        .iter()
        .chain(&new)
        .filter_map(|s| s.groups.as_ref())
        .flat_map(BTreeMap::keys)
        .copied()
        .collect();
    for name in names {
        both(&format!("biome {name}"), &|s| {
            s.groups
                .as_ref()
                .map(|g| g.get(name).copied().unwrap_or(0.0))
        });
    }
}

#[test]
#[ignore = "heavy: legacy and new worlds of 7 archetypes × 16 seeds"]
fn the_legacy_oracle() {
    let bin = PathBuf::from(
        std::env::var_os("MAPGEN_LEGACY_BIN")
            .expect("set MAPGEN_LEGACY_BIN: run mise run oracle:legacy"),
    );
    assert!(
        bin.is_file(),
        "{} is not a file: run mise run oracle:legacy",
        bin.display()
    );
    // One thread per archetype (a legacy world takes seconds); the report
    // keeps the fixed order.
    let results: Vec<Pairs> = std::thread::scope(|scope| {
        let handles: Vec<_> = ARCHETYPES
            .map(|a| {
                let bin = &bin;
                scope.spawn(move || run(bin, a))
            })
            .into();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (archetype, pairs) in ARCHETYPES.iter().zip(&results) {
        report(archetype, pairs);
    }
}
