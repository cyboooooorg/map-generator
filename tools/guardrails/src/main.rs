//! `guardrails budget <junit.xml> <seconds> <tier>`: fails when a test
//! tier ran past its budget (CLAUDE.md, Tests).
//! `guardrails generation-time <measured> <reference> <margin>`: fails when
//! an archetype's summed CPU time passed its reference by the margin (#866).
//! `guardrails engine-digests <current> <main>`: fails when an engine's
//! pinned digests changed against `main`'s file without its version
//! raised (#1177).
//! `guardrails world-census <run> <reference> <tolerance>`: prints the
//! lines of the oracle's report that differ from the reference's, with
//! the shift of each quartile (#1478); a report, never a failure on a
//! difference.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "Workspace guardrails")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Fail when the run of a JUnit report took longer than the budget.
    Budget {
        /// nextest's JUnit report (target/nextest/<profile>/junit.xml).
        report: PathBuf,
        /// Budget in seconds.
        seconds: f64,
        /// Tier name for the message, e.g. "tier 1".
        tier: String,
    },
    /// Fail when an archetype's summed CPU time passed its reference by the margin.
    GenerationTime {
        /// The oracle's measure (target/generation-time.csv).
        measured: PathBuf,
        /// The committed reference.
        reference: PathBuf,
        /// Allowed relative excess, e.g. 0.25; empty: report only.
        margin: String,
        /// Print the archetypes past the margin without failing on them.
        #[arg(long)]
        report_only: bool,
    },
    /// Append a test run to the local log, from nextest's JUnit report (#1461).
    HistoryRecord {
        /// nextest's report (target/nextest/<profile>/junit.xml); missing: nothing is logged.
        junit: PathBuf,
        /// The log, shared by the worktrees (<git common dir>/test-runs.csv).
        log: PathBuf,
        /// The tier, e.g. tier1.
        tier: String,
        /// Seconds past which a test is logged as slow.
        slow_over: f64,
        /// The checkout the run was in.
        #[arg(long, default_value = "")]
        checkout: String,
        #[arg(long, default_value = "")]
        commit: String,
        /// The tier's budget in seconds, empty when it has none.
        #[arg(long, default_value = "")]
        budget: String,
        /// The machine's load average at the end of the run.
        #[arg(long, default_value = "")]
        load: String,
    },
    /// Print the local log of test runs: per tier, its last runs and its slow tests.
    HistoryShow {
        log: PathBuf,
        /// How many runs and slow tests to print per tier.
        #[arg(default_value_t = 10)]
        last: usize,
    },
    /// Print the lines of the oracle's report that differ from the reference's, with their shifts.
    WorldCensus {
        /// The oracle's report (target/world-census.txt).
        run: PathBuf,
        /// The committed reference.
        reference: PathBuf,
        /// Interquartile ranges of the reference past which a shifted quartile is marked, e.g. 1.
        tolerance: String,
    },
    /// Fail when a pinned engine digest changed against main's without its engine version raised.
    EngineDigests {
        /// The branch's file (crates/regression/data/engine-digests.csv).
        current: PathBuf,
        /// main's version of it.
        main: PathBuf,
    },
}

fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        Command::Budget {
            report,
            seconds,
            tier,
        } => budget(&report, seconds, &tier),
        Command::GenerationTime {
            measured,
            reference,
            margin,
            report_only,
        } => generation_time(&measured, &reference, &margin, report_only),
        Command::HistoryRecord {
            junit,
            log,
            tier,
            slow_over,
            checkout,
            commit,
            budget,
            load,
        } => history_record(
            &junit,
            &log,
            slow_over,
            [&tier, &checkout, &commit, &budget, &load],
        ),
        Command::HistoryShow { log, last } => {
            // No log yet reads as an empty one.
            let text = std::fs::read_to_string(log).unwrap_or_default();
            print!("{}", guardrails::history::report(&text, last));
            Ok(())
        }
        Command::EngineDigests { current, main } => engine_digests(&current, &main),
        Command::WorldCensus {
            run,
            reference,
            tolerance,
        } => world_census(&run, &reference, &tolerance),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn world_census(
    run: &std::path::Path,
    reference: &std::path::Path,
    tolerance: &str,
) -> Result<(), String> {
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
    };
    // A typo must not mark every line, or none.
    let tolerance = match tolerance.trim().parse::<f64>() {
        Ok(tolerance) if tolerance.is_finite() && tolerance >= 0.0 => tolerance,
        _ => return Err(format!("world census: bad tolerance {tolerance:?}")),
    };
    print!(
        "{}",
        guardrails::world_census::compare(&read(run)?, &read(reference)?, tolerance)
    );
    Ok(())
}

fn engine_digests(current: &std::path::Path, main: &std::path::Path) -> Result<(), String> {
    use guardrails::engine_digests::{check, parse};
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
            .and_then(|text| parse(&text).map_err(|e| format!("{}: {e}", path.display())))
    };
    let breaches = check(&read(current)?, &read(main)?);
    if breaches.is_empty() {
        println!("engine digests: every change has its engine version raised");
        Ok(())
    } else {
        Err(format!("engine digests:\n  {}", breaches.join("\n  ")))
    }
}

fn generation_time(
    measured: &std::path::Path,
    reference: &std::path::Path,
    margin: &str,
    report_only: bool,
) -> Result<(), String> {
    use guardrails::generation_time::{Outcome, check, parse};
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
            .and_then(|text| parse(&text).map_err(|e| format!("{}: {e}", path.display())))
    };
    // test:heavy runs the oracle first and the reference is committed: a
    // missing file means the gate would compare nothing (#1184).
    let measured =
        read(measured).map_err(|e| format!("{e} (oracle not run: a filtered test:heavy run?)"))?;
    let reference = read(reference)?;
    // An unset margin only reports: it is the user's to fix (#866). A typo
    // must not turn the gate off.
    let (margin, gated) = if margin.trim().is_empty() {
        (0.0, false)
    } else {
        match margin.trim().parse::<f64>() {
            Ok(margin) if margin.is_finite() && margin >= 0.0 => (margin, true),
            _ => return Err(format!("generation time: bad margin {margin:?}")),
        }
    };
    match check(&measured, &reference, margin) {
        Outcome::Skipped {
            measured,
            reference,
        } => eprintln!(
            "WARNING generation time: machine {measured:?} is not the reference's {reference:?}, NOT CHECKED"
        ),
        Outcome::Compared {
            archetypes,
            slower,
            cases,
            missing,
        } => {
            // Per case only where the sum failed: there it finds the culprit.
            let past = |archetype: &str| slower.iter().any(|(a, ..)| a == archetype);
            for ((archetype, seed, step), cpu, reference) in
                cases.iter().filter(|((a, ..), ..)| past(a))
            {
                println!(
                    "  {archetype} seed {seed} {step}: {cpu:.2} s CPU, reference {reference:.2} s, ratio {:.3}",
                    cpu / reference
                );
            }
            for (archetype, seed, step) in &missing {
                println!("  {archetype} seed {seed} {step}: on one side only");
            }
            for (archetype, cpu, reference) in &archetypes {
                println!(
                    "  {archetype}: {cpu:.2} s CPU, reference {reference:.2} s, ratio {:.3}{}",
                    cpu / reference,
                    if past(archetype) {
                        "  PAST THE MARGIN"
                    } else {
                        ""
                    }
                );
            }
            println!(
                "generation time: {} archetypes past the margin, {} cases on one side only{}",
                slower.len(),
                missing.len(),
                if !gated {
                    " (no margin set: report only)"
                } else if report_only {
                    " (report only)"
                } else {
                    ""
                }
            );
            if cases.is_empty() {
                return Err("generation time: no case on both sides, nothing compared".to_owned());
            }
            // A change of output moves the seeds the oracle accepts: the
            // gate holds on the cases both sides have, and the reference is
            // retaken on main, not in each pull request (#1454).
            if !missing.is_empty() {
                // An archetype with no case on both sides has no line above.
                let unchecked: std::collections::BTreeSet<&str> = missing
                    .iter()
                    .map(|(a, ..)| a.as_str())
                    .filter(|a| !archetypes.iter().any(|(b, ..)| b == a))
                    .collect();
                eprintln!(
                    "WARNING generation time: {} cases on one side only, NOT COMPARED (retaken with the reference on main); archetypes with no case compared: {unchecked:?}",
                    missing.len()
                );
            }
            // Beside other work the times pass the margin on their own (#1454).
            if gated && !report_only && !slower.is_empty() {
                return Err("generation time: past the margin".to_owned());
            }
        }
    }
    Ok(())
}

fn history_record(
    junit: &std::path::Path,
    log: &std::path::Path,
    slow_over: f64,
    [tier, checkout, commit, budget, load]: [&String; 5],
) -> Result<(), String> {
    use guardrails::history::{HEADER, line, run};
    use std::io::Write;
    // A build that failed ran no test: there is no report and no line.
    let Ok(xml) = std::fs::read_to_string(junit) else {
        return Ok(());
    };
    let line = line(&run(&xml, slow_over)?, tier, checkout, commit, budget, load);
    let header = if log.exists() {
        String::new()
    } else {
        format!("{HEADER}\n")
    };
    // One write in append mode: two worktrees ending at once keep their lines whole.
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .and_then(|mut file| file.write_all(format!("{header}{line}\n").as_bytes()))
        .map_err(|error| format!("cannot write {}: {error}", log.display()))
}

fn budget(report: &std::path::Path, seconds: f64, tier: &str) -> Result<(), String> {
    std::fs::read_to_string(report)
        .map_err(|error| format!("cannot read {}: {error}", report.display()))
        .and_then(|xml| guardrails::budget::wall_seconds(&xml))
        .and_then(|wall| {
            guardrails::budget::check(tier, wall, seconds)?;
            println!("{tier}: {wall:.1} s, budget {seconds:.0} s");
            Ok(())
        })
}

#[cfg(test)]
mod tests {
    use super::generation_time;
    use std::path::{Path, PathBuf};

    /// A fresh directory with the given CSV files, measured as `m.csv` and
    /// the reference as `r.csv`.
    fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("guardrails-gt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, rows) in files {
            let text = format!("# machine: m; commit: c\narchetype,seed,step,cpu_s,wall_s\n{rows}");
            std::fs::write(dir.join(file), text).unwrap();
        }
        dir
    }

    #[test]
    fn the_census_comparison_refuses_a_bad_tolerance_and_a_missing_report() {
        let none = Path::new("no-such-report.txt");
        for bad in ["", "1,5", "NaN", "-1"] {
            let refused = super::world_census(none, none, bad).unwrap_err();
            assert!(refused.contains("bad tolerance"), "{bad}: {refused}");
        }
        let missing = super::world_census(none, none, "1").unwrap_err();
        assert!(missing.contains("cannot read"), "{missing}");
    }

    fn run(dir: &Path, margin: &str) -> Result<(), String> {
        generation_time(&dir.join("m.csv"), &dir.join("r.csv"), margin, false)
    }

    #[test]
    fn the_gate_fails_on_a_missing_file_and_leaves_out_a_one_sided_case() {
        let slow = "earth-like,1,world,50,50\n";
        let reference = "earth-like,1,world,10,10\n";
        assert!(run(&dir("none", &[]), "0.25").is_err(), "no measure");
        assert!(
            run(&dir("noref", &[("m.csv", slow)]), "0.25").is_err(),
            "no reference"
        );
        let apart = dir(
            "apart",
            &[("m.csv", slow), ("r.csv", "lava-world,1,world,10,10\n")],
        );
        assert!(
            run(&apart, "")
                .unwrap_err()
                .contains("no case on both sides")
        );
        let extra = dir(
            "extra",
            &[
                ("m.csv", slow),
                (
                    "r.csv",
                    "earth-like,1,world,50,50\nearth-like,2,world,1,1\n",
                ),
            ],
        );
        // A case on one side only is left out, not a failure (#1454): the
        // case both sides have still passes or fails on its own.
        assert_eq!(run(&extra, "0.25"), Ok(()), "one side only");
        let extra_slow = dir(
            "extraslow",
            &[
                ("m.csv", slow),
                (
                    "r.csv",
                    "earth-like,1,world,10,10\nearth-like,2,world,1,1\n",
                ),
            ],
        );
        assert!(run(&extra_slow, "0.25").is_err(), "one side only, slow");
        // A newly accepted seed, however slow, is on the measure's side only.
        let new_seed = dir(
            "newseed",
            &[
                (
                    "m.csv",
                    "earth-like,1,world,10,10\nearth-like,2,world,99,99\n",
                ),
                ("r.csv", reference),
            ],
        );
        assert_eq!(run(&new_seed, "0.25"), Ok(()), "a new seed");
        for d in [extra_slow, new_seed] {
            let _ = std::fs::remove_dir_all(d);
        }
        let empty = dir("empty", &[("m.csv", ""), ("r.csv", "")]);
        assert!(run(&empty, "").is_err(), "empty files");
        for d in [apart, extra, empty] {
            let _ = std::fs::remove_dir_all(d);
        }
        let both = dir("both", &[("m.csv", slow), ("r.csv", reference)]);
        assert_eq!(run(&both, ""), Ok(()), "no margin: report only");
        assert!(run(&both, "0.25").is_err(), "past the margin");
        let report = generation_time(&both.join("m.csv"), &both.join("r.csv"), "0.25", true);
        assert_eq!(report, Ok(()), "report only: past the margin passes");
        let no_file = generation_time(&both.join("x.csv"), &both.join("r.csv"), "0.25", true);
        assert!(
            no_file.is_err(),
            "report only: a missing measure still fails"
        );
        for bad in ["0,25", "NaN", "-1"] {
            assert!(run(&both, bad).is_err(), "bad margin {bad}");
        }
        let _ = std::fs::remove_dir_all(both);
    }
}
