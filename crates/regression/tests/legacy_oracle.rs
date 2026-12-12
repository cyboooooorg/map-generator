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

use regression::oracle::legacy::{Legacy, run_legacy};
use regression::oracle::sample::{Sample, legacy_sample, new_sample};
use regression::oracle::stats::{anderson_darling, cliff_delta, magnitude, quartiles};
use regression::oracle::timing::{Timed, timed};
use science::units::Metre;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, Seed};
use world::Grid;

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

/// The first line of an error's text: the reason of a refusal.
fn reason(e: impl std::fmt::Display) -> String {
    e.to_string().lines().next().unwrap_or("").to_owned()
}

/// The new world of `archetype` and `seed`, with the times of the system
/// draw and of the world; `Err` is a refusal, with its reason (the draw or
/// `world::build` failed, no placement, no relief), and has no timing.
fn new_world(archetype: &'static str, seed: u32) -> Result<(Sample, [Timed; 2]), String> {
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
    let (generated, system_time) = timed(|| generate_with(&inputs, Chain));
    let generated = generated.map_err(reason)?;
    let i = generated
        .drawn
        .placements
        .iter()
        .position(|p| p.trial.archetype.as_ref() == Some(&id))
        .ok_or("no placement")?;
    let timeline = &generated.timelines[i + 1];
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        return Err("not a planet".into());
    };
    let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
    let (built, world_time) = timed(|| {
        world::build(
            state,
            timeline.seed,
            grid.clone(),
            timeline.body,
            0,
            system::ENGINE_VERSION,
        )
    });
    let (world, _) = built.map_err(reason)?;
    let sample = new_sample(&grid, &world).ok_or("no relief field")?;
    Ok((sample, [system_time, world_time]))
}

/// Both sides' samples of one archetype, one entry per seed (`Err`: the
/// refusal's reason).
type Pairs = Vec<(Result<Sample, String>, Result<Sample, String>)>;

/// The times of the accepted cases of one archetype: seed, system, world.
type Times = Vec<(u32, [Timed; 2])>;

fn run(bin: &std::path::Path, archetype: &'static str) -> (Pairs, Times) {
    let mut times = Times::new();
    let pairs = SEEDS
        .map(|seed| {
            let dir = std::env::temp_dir().join(format!(
                "legacy-oracle-{}-{archetype}-{seed}",
                std::process::id()
            ));
            // A run that crashed may have left this directory behind.
            std::fs::remove_dir_all(&dir).ok();
            std::fs::create_dir_all(&dir).unwrap();
            let legacy = match run_legacy(bin, archetype, seed, &dir)
                .unwrap_or_else(|e| panic!("legacy {archetype} seed {seed}: {e}"))
            {
                Legacy::World(w) => Ok(legacy_sample(&w)),
                Legacy::Refused(why) => Err(why),
            };
            std::fs::remove_dir_all(&dir).ok();
            let new = new_world(archetype, seed).map(|(sample, steps)| {
                times.push((seed, steps));
                sample
            });
            (legacy, new)
        })
        .collect();
    (pairs, times)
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

/// The distinct refusal reasons of one side, with counts, on one line.
fn reasons(side: &str, refusals: Vec<&String>) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for r in refusals {
        *counts.entry(r).or_default() += 1;
    }
    for (why, n) in counts {
        println!("  refused {side} x{n}: {why}");
    }
}

const STEPS: [&str; 2] = ["system", "world"];

/// Median and max CPU seconds of each step over the accepted seeds.
fn report_times(times: &Times) {
    for (i, step) in STEPS.iter().enumerate() {
        let mut cpu: Vec<f64> = times.iter().map(|t| t.1[i].cpu.as_secs_f64()).collect();
        cpu.sort_by(f64::total_cmp);
        if let Some(max) = cpu.last() {
            let median = quartiles(&cpu)[1];
            println!("  cpu {step:<6} median {median:.2} s, max {max:.2} s");
        }
    }
}

/// The measure file (guardrails `generation-time`, #866): machine and
/// commit, then one row per accepted case.
fn write_times(results: &[(Pairs, Times)]) {
    let command = |program: &str, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    };
    // Off macOS the host name keeps two unknown machines apart.
    let machine = command("sysctl", &["-n", "machdep.cpu.brand_string"])
        .or_else(|| command("hostname", &[]).map(|host| format!("unknown-{host}")))
        .unwrap_or_else(|| "unknown".to_owned());
    let commit =
        command("git", &["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".to_owned());
    let mut csv =
        format!("# machine: {machine}; commit: {commit}\narchetype,seed,step,cpu_s,wall_s\n");
    for (archetype, (_, times)) in ARCHETYPES.iter().zip(results) {
        for (seed, steps) in times {
            for (step, t) in STEPS.iter().zip(steps) {
                let (cpu, wall) = (t.cpu.as_secs_f64(), t.wall.as_secs_f64());
                csv.push_str(&format!("{archetype},{seed},{step},{cpu:.3},{wall:.3}\n"));
            }
        }
    }
    // CARGO_MANIFEST_DIR is crates/regression: the target directory is two up.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/generation-time.csv");
    std::fs::write(&path, csv).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn report(archetype: &str, pairs: &Pairs) {
    let legacy: Vec<&Sample> = pairs.iter().filter_map(|p| p.0.as_ref().ok()).collect();
    let new: Vec<&Sample> = pairs.iter().filter_map(|p| p.1.as_ref().ok()).collect();
    println!(
        "\n{archetype}: refused legacy {}/{n}, new {}/{n}",
        pairs.len() - legacy.len(),
        pairs.len() - new.len(),
        n = pairs.len()
    );
    reasons(
        "legacy",
        pairs.iter().filter_map(|p| p.0.as_ref().err()).collect(),
    );
    reasons(
        "new",
        pairs.iter().filter_map(|p| p.1.as_ref().err()).collect(),
    );
    let both = |label: &str, pick: &dyn Fn(&Sample) -> Option<f64>| {
        line(label, &column(&legacy, pick), &column(&new, pick));
    };
    both("land share", &|s| Some(s.land_share));
    both("water off the connected sea (new only, #1298)", &|s| {
        s.detached_share
    });
    both("relief shape", &|s| s.relief_shape);
    both(
        "land height p50 m (dry worlds: each engine's own datum)",
        &|s| s.land_height_m.map(|h| h[0]),
    );
    both(
        "land height p99 m (dry worlds: each engine's own datum)",
        &|s| s.land_height_m.map(|h| h[1]),
    );
    // The legacy export clamps temperatures to its layer range (-200, 600 C
    // for legacy-final `crates/mapgen/src/climate.rs:14`).
    let clipped = legacy.iter().filter(|s| s.temperature_clipped).count();
    if clipped > 0 {
        println!(
            "  note: legacy temperatures clipped at the export's floor or ceiling on {clipped} seeds: its T rows are bounded there"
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
    // One archetype after the other: the process CPU clock of a case
    // would count the cases running beside it (#866).
    let results: Vec<(Pairs, Times)> = ARCHETYPES.iter().map(|a| run(&bin, a)).collect();
    println!("delta > 0: the legacy side is larger");
    for (archetype, (pairs, times)) in ARCHETYPES.iter().zip(&results) {
        report(archetype, pairs);
        report_times(times);
    }
    write_times(&results);
    // The distributions are a report the user reads, gated by nothing; the
    // only failure is a run where no case reached both sides (#1192).
    let compared = results
        .iter()
        .flat_map(|(pairs, _)| pairs)
        .filter(|(legacy, new)| legacy.is_ok() && new.is_ok())
        .count();
    assert!(
        compared > 0,
        "the oracle compared no case: every one was refused on a side"
    );
}
