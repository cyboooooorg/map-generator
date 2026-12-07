//! `guardrails budget <junit.xml> <seconds> <tier>`: fails when a test
//! tier ran past its budget (CLAUDE.md, Tests).
//! `guardrails generation-time <measured> <reference> <margin>`: fails when
//! an archetype's summed CPU time passed its reference by the margin (#866).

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
        } => generation_time(&measured, &reference, &margin),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn generation_time(
    measured: &std::path::Path,
    reference: &std::path::Path,
    margin: &str,
) -> Result<(), String> {
    use guardrails::generation_time::{Outcome, check, parse};
    if !measured.is_file() {
        println!("generation time: oracle not run, not checked");
        return Ok(());
    }
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))
            .and_then(|text| parse(&text).map_err(|e| format!("{}: {e}", path.display())))
    };
    let measured = read(measured)?;
    if !reference.is_file() {
        println!("generation time: no reference yet, not checked");
        return Ok(());
    }
    let reference = read(reference)?;
    // An unset margin only reports: it is the user's to fix (#866).
    let (margin, gated) = match margin.parse::<f64>() {
        Ok(margin) => (margin, true),
        Err(_) => (0.0, false),
    };
    match check(&measured, &reference, margin) {
        Outcome::Skipped {
            measured,
            reference,
        } => println!(
            "generation time: machine {measured:?} is not the reference's {reference:?}, not checked"
        ),
        Outcome::Compared {
            archetypes,
            slower,
            cases,
            missing,
        } => {
            for ((archetype, seed, step), cpu, reference) in &cases {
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
                    if slower.iter().any(|(a, ..)| a == archetype) {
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
                if gated {
                    ""
                } else {
                    " (no margin set: report only)"
                }
            );
            if gated && !slower.is_empty() {
                return Err("generation time: past the margin".to_owned());
            }
        }
    }
    Ok(())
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
