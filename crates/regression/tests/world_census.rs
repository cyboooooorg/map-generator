//! The oracle (#865): the worlds of the engines per rocky archetype, then
//! per moon archetype (#1486), as distributions over seeds 1 to 32
//! (1 to 16 for `earth-like` and `super-earth`, #1061), then of the other
//! moons its systems drew with a sea, by the sea's liquid (#1503).
//! Prints a report (land share, relief shape, temperature, biome shares:
//! quartiles over the seeds) and writes it to `target/world-census.txt`;
//! asserts nothing on it, the main session judges, reading it against the
//! committed
//! `crates/regression/data/world-census.txt` (`mise run test:heavy` prints
//! the lines that differ). Until #1476 it also ran the `legacy-final`
//! binary and compared the two sides.

// The oracle writes its report and its times, in tier 3 only.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

use regression::oracle::sample::{Sample, world_sample};
use regression::oracle::stats::quartiles;
use regression::oracle::timing::{Timed, timed};
use regression::oracle::{ARCHETYPES, MOON_ARCHETYPES, oracle_seeds};
use science::units::Metre;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, LiquidKind, Seed, Timeline};
use world::{Grid, default_cell};

/// The first line of an error's text: the reason of a refusal.
fn reason(e: impl std::fmt::Display) -> String {
    e.to_string().lines().next().unwrap_or("").to_owned()
}

/// The archetypes of the oracle, in the report's order: the planets, then
/// the moons.
fn archetypes() -> impl Iterator<Item = &'static str> {
    ARCHETYPES.into_iter().chain(MOON_ARCHETYPES)
}

/// The sample of the world of `timeline`'s body at its first keyframe,
/// with the world's time; `Err` is a refusal, with its reason.
fn world_of(timeline: &Timeline) -> Result<(Sample, Timed), String> {
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        return Err("not a planet".into());
    };
    let radius = Metre::from(*state.bulk.radius.value());
    let grid = Grid::for_radius(radius, default_cell(radius));
    let (built, world_time) = timed(|| {
        world::build(
            state,
            state,
            timeline.seed,
            grid.clone(),
            timeline.body,
            system::ENGINE_VERSION,
        )
    });
    let (world, _) = built.map_err(reason)?;
    let sample = world_sample(&grid, &world).ok_or("no relief field")?;
    Ok((sample, world_time))
}

/// The liquid of the sea of `timeline`'s body; `None` without one. Lava
/// lays no sea (`SurfaceLiquid::inventory`).
fn sea(timeline: &Timeline) -> Option<&'static str> {
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        return None;
    };
    let kind = *state.surface.as_ref()?.liquid.as_ref()?.kind.value();
    (kind != LiquidKind::Lava).then(|| kind.code())
}

/// The samples of the drawn moons that have a sea, by its liquid (#1503):
/// the nitrogen seas are on moons no archetype asks for.
type MoonSeas = BTreeMap<&'static str, Samples>;

/// The world of `archetype` and `seed`, with the times of the system
/// draw and of the world; `Err` is a refusal, with its reason (the draw or
/// `world::build` failed, no placement, no relief), and has no timing.
/// The system's other moons that have a sea go to `seas`.
fn new_world(
    archetype: &'static str,
    seed: u32,
    seas: &mut MoonSeas,
) -> Result<(Sample, [Timed; 2]), String> {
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
    // The timelines hold the star, the planets, then the moons.
    let drawn = &generated.drawn;
    let asked = |p: &system::Placement| p.trial.archetype.as_ref() == Some(&id);
    let i = drawn
        .placements
        .iter()
        .position(asked)
        .or_else(|| {
            let k = drawn.moons.iter().position(asked)?;
            Some(drawn.placements.len() + k)
        })
        .ok_or("no placement")?;
    // Outside the case's clocks: its time is the asked body's.
    for (k, moon) in generated.timelines[drawn.placements.len() + 1..]
        .iter()
        .enumerate()
    {
        if let Some(liquid) = sea(moon).filter(|_| drawn.placements.len() + k != i) {
            let sample = world_of(moon).map(|(sample, _)| sample);
            seas.entry(liquid).or_default().push(sample);
        }
    }
    let (sample, world_time) = world_of(&generated.timelines[i + 1])?;
    Ok((sample, [system_time, world_time]))
}

/// The samples of one archetype, one entry per seed (`Err`: the refusal's
/// reason).
type Samples = Vec<Result<Sample, String>>;

/// The times of the accepted cases of one archetype: seed, system, world.
type Times = Vec<(u32, [Timed; 2])>;

fn run(archetype: &'static str, seas: &mut MoonSeas) -> (Samples, Times) {
    let mut times = Times::new();
    let samples = oracle_seeds(archetype)
        .map(|seed| {
            new_world(archetype, seed, seas).map(|(sample, steps)| {
                times.push((seed, steps));
                sample
            })
        })
        .collect();
    (samples, times)
}

/// Writes `name` in the target directory: CARGO_MANIFEST_DIR is
/// crates/regression, two under the workspace.
fn write_target(name: &str, text: &str) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target");
    // With CARGO_TARGET_DIR set elsewhere nothing has made it yet.
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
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
fn write_times(results: &[(Samples, Times)]) {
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
    for (archetype, (_, times)) in archetypes().zip(results) {
        for (seed, steps) in times {
            for (step, t) in STEPS.iter().zip(steps) {
                let (cpu, wall) = (t.cpu.as_secs_f64(), t.wall.as_secs_f64());
                csv.push_str(&format!("{archetype},{seed},{step},{cpu:.3},{wall:.3}\n"));
            }
        }
    }
    write_target("generation-time.csv", &csv);
}

/// The report of one archetype: the refusals, then one line per
/// statistic with the count of seeds that have it and its quartiles.
fn report(out: &mut String, archetype: &str, samples: &Samples) {
    let worlds: Vec<&Sample> = samples.iter().filter_map(|s| s.as_ref().ok()).collect();
    writeln!(
        out,
        "\n{archetype}: refused {}/{}",
        samples.len() - worlds.len(),
        samples.len()
    )
    .unwrap();
    let mut refusals: BTreeMap<&str, usize> = BTreeMap::new();
    for why in samples.iter().filter_map(|s| s.as_ref().err()) {
        *refusals.entry(why).or_default() += 1;
    }
    for (why, n) in refusals {
        writeln!(out, "  refused x{n}: {why}").unwrap();
    }
    let mut line = |label: &str, pick: &dyn Fn(&Sample) -> Option<f64>| {
        let values: Vec<f64> = worlds.iter().filter_map(|s| pick(s)).collect();
        let q = if values.is_empty() {
            "-".to_owned()
        } else {
            quartiles(&values).map(|x| format!("{x:.3}")).join("/")
        };
        writeln!(out, "  {label:<44} n={:<2} {q}", values.len()).unwrap();
    };
    line("land share, above the waterline", &|s| Some(s.land_share));
    line("under the waterline off the sea, lake or dry", &|s| {
        s.detached_share
    });
    line("relief shape", &|s| s.relief_shape);
    line("land height p50 m", &|s| s.land_height_m.map(|h| h[0]));
    line("land height p99 m", &|s| s.land_height_m.map(|h| h[1]));
    line("T mean K", &|s| s.temperature_k.map(|t| t[0]));
    line("T p5 K", &|s| s.temperature_k.map(|t| t[1]));
    line("T p95 K", &|s| s.temperature_k.map(|t| t[2]));
    let names: BTreeSet<&str> = worlds
        .iter()
        .filter_map(|s| s.biomes.as_ref())
        .flat_map(BTreeMap::keys)
        .copied()
        .collect();
    for name in names {
        line(&format!("biome {name}"), &|s| {
            s.biomes
                .as_ref()
                .map(|b| b.get(name).copied().unwrap_or(0.0))
        });
    }
}

#[test]
#[ignore = "heavy: the worlds on the default grid of 12 archetypes × 16 or 32 seeds and of their systems' moons with a sea"]
fn the_world_census() {
    // One archetype after the other: the process CPU clock of a case
    // would count the cases running beside it (#866).
    let mut seas = MoonSeas::new();
    let results: Vec<(Samples, Times)> = archetypes().map(|a| run(a, &mut seas)).collect();
    // The times stay out of the written report: they change at every run,
    // the distributions only with the engines.
    let mut census = String::from(
        "n: seeds (drawn moons: moons) with the value; then its quartiles over them\n",
    );
    let mut printed = 0;
    for (archetype, (samples, times)) in archetypes().zip(&results) {
        report(&mut census, archetype, samples);
        print!("{}", &census[printed..]);
        printed = census.len();
        report_times(times);
    }
    // Under each, n counts moons, of every archetype's systems.
    for (liquid, samples) in &seas {
        report(
            &mut census,
            &format!("drawn moons, sea of {liquid}"),
            samples,
        );
    }
    print!("{}", &census[printed..]);
    write_target("world-census.txt", &census);
    write_times(&results);
    // The distributions are a report the user reads, gated by nothing; the
    // only failure is a run where every case was refused (#1192).
    assert!(
        results.iter().flat_map(|(s, _)| s).any(Result::is_ok),
        "the oracle built no world: every case was refused"
    );
}
