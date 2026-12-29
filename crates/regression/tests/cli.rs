//! The CLI's commands that draw a system with the planet model, through
//! the libraries (`adapters::{report, explain}`, `map_generator::dispatch`): the report
//! of a draw and `--explain`. Moved from the CLI's unit and binary tests,
//! which stay in tier 1 only where they never reach the classifier.
//!
//! No test here draws a system of its own: each draws reference 1
//! (`regression::reference_requests()[0]`, seed 1 at solar metallicity),
//! through `report` or, with the flags that give the same inputs, through
//! `dispatch`. Reference 1's planets are giants only (a hot Jupiter and a
//! gas giant), whose climates the planet model does not solve; its moons'
//! it does (#1296).
//!
//! They do not read `regression::references()`: nextest runs each test in
//! its own process, and a process that calls it generates the eight
//! systems (about 350 s in debug, measured for #785), while reference 1
//! costs each test about 2.5 s in debug (measured for #1296). Hence
//! separate tests rather than named checks of one test sharing the
//! references, as in `planets.rs` (#785).

use std::sync::OnceLock;

use adapters::{
    BodyAtError, ExplainError, FsStore, REPORT_SCHEMA, SystemReport, WorldRefusal, body_at,
    explain, report,
};
use clap::Parser;
use map_generator::args::{Cli, Command};
use map_generator::{dispatch, error::CliError};
use regression::reference_requests;
use science::units::Gyr;
use serde_json::Value;
use system::{ArchetypeId, Generated, Inputs, SystemError};
use timeline::{BodyPath, BodyState, Code, Seed, TracedFields};

/// The flags that give reference 1's inputs.
const REFERENCE_ONE: &[&str] = &["--seed", "1", "--metallicity", "0"];

fn cli(extra: &[&str]) -> Cli {
    let mut argv = vec!["map-generator", "system"];
    argv.extend_from_slice(REFERENCE_ONE);
    argv.extend_from_slice(extra);
    Cli::try_parse_from(argv).unwrap()
}

/// The stdout of `map-generator system` on reference 1 with `extra`.
fn run(extra: &[&str]) -> Result<String, CliError> {
    let run = dispatch(&cli(extra));
    assert_eq!(run.drawn_seed, None, "the seed was given");
    run.output
}

fn reference_one() -> Inputs {
    reference_requests().swap_remove(0)
}

fn report_one() -> SystemReport {
    report(&reference_one()).unwrap()
}

/// The report of reference 1 as JSON, drawn once per process.
fn reference_one_json() -> &'static Value {
    static REPORT: OnceLock<Value> = OnceLock::new();
    REPORT.get_or_init(|| serde_json::to_value(report_one()).unwrap())
}

// The report.

#[test]
fn a_body_has_a_keyframe_at_the_present_and_the_star_one_per_marked_date() {
    let report = report_one();
    assert!(!report.planets.is_empty(), "reference 1 draws a planet");
    // The star, the planets, then the giants' moons (#1296).
    let moons = &report.timelines[1 + report.planets.len()..];
    assert!(
        moons
            .iter()
            .all(|t| matches!(t.body.body, BodyPath::Moon { .. }))
    );
    assert!(matches!(
        report.timelines[0].present_keyframe().unwrap().1.state(),
        BodyState::Star(_)
    ));
    assert!(report.timelines[0].keyframes.len() > 1);
    for (timeline, planet) in report.timelines[1..].iter().zip(&report.planets) {
        assert_eq!(timeline.body, planet.designation);
    }
    for timeline in &report.timelines[1..] {
        assert_eq!(timeline.keyframes.len(), 1);
        assert_eq!(timeline.keyframes[0].date(), timeline.present);
    }
}

#[test]
#[ignore = "heavy: draws a system of its own at a fixed present (no reference fixes one); tier 2 checks the keyframe on reference 1"]
fn a_fixed_present_is_the_star_s_present() {
    let Command::System(command) = cli(&["--present", "4.5", "--host-mass", "1"]).command else {
        panic!("the system command");
    };
    let fixed = report(&command.system.inputs(Seed::new(1))).unwrap();
    for timeline in &fixed.timelines {
        assert_eq!(timeline.present, Gyr(4.5), "{}", timeline.body);
    }
}

#[test]
fn every_node_is_in_its_graph() {
    let mut report = report_one();
    let len = report.causes.nodes.len();
    report.causes.validate().unwrap();
    for planet in &mut report.planets {
        planet.for_each_node(&mut |id| assert!((id.get() as usize) < len));
    }
    for keyframe in report.timelines.iter().flat_map(|t| &t.keyframes) {
        keyframe.validate().unwrap();
    }
}

#[test]
#[ignore = "heavy: draws and reports a system of its own (215 s in debug); tier 2 keeps the coverage on the shared references"]
fn asked_archetypes_are_placed() {
    let Command::System(command) = Cli::try_parse_from([
        "map-generator",
        "system",
        "--seed",
        "3",
        "--archetype",
        "earth-like=1",
    ])
    .unwrap()
    .command
    else {
        panic!("the system command");
    };
    let report = report(&command.system.inputs(Seed::new(3))).unwrap();
    let asked = ArchetypeId(Code::of("earth-like"));
    assert!(
        report
            .planets
            .iter()
            .any(|p| p.archetype == Some(asked.clone()))
    );
}

// The command, through `dispatch`.

#[test]
fn prints_the_draw_as_json() {
    let json: Value = serde_json::from_str(&run(&[]).unwrap()).unwrap();
    assert_eq!(json["schema"], REPORT_SCHEMA);
    assert_eq!(REPORT_SCHEMA, 4);
    assert_eq!(
        json["inputs"],
        serde_json::to_value(reference_one()).unwrap(),
        "the flags give reference 1's inputs"
    );
    assert!(json.get("classifier").is_none(), "the classifier is gone");
    for key in [
        "inputs",
        "engine",
        "family",
        "timelines",
        "planets",
        "failed_tries",
        "causes",
    ] {
        assert!(json.get(key).is_some(), "missing {key}");
    }
    assert!(json["failed_tries"].is_array());
    assert!(json.get("star").is_none(), "the star is timelines[0]");
    let planets = json["planets"].as_array().unwrap();
    assert!(!planets.is_empty());
    for planet in planets {
        for key in ["designation", "archetype", "mass"] {
            assert!(planet.get(key).is_some(), "missing {key}: {planet}");
        }
        // The seed and the state are in the planet's timeline only.
        for key in ["seed", "state"] {
            assert!(planet.get(key).is_none(), "{key} twice: {planet}");
        }
    }
    let timelines = json["timelines"].as_array().unwrap();
    assert!(
        timelines.len() > planets.len(),
        "the star, the planets, the moons"
    );
    for timeline in &timelines[1..] {
        let state = &timeline["keyframes"][0]["state"]["planet"];
        assert!(state["class"].is_object(), "{timeline}");
        for key in ["orbit", "spin", "sources"] {
            assert!(!state[key].is_null(), "{key}: {timeline}");
        }
    }
}

#[test]
#[ignore = "heavy: draws a system twice (260 s in debug); tier 2 checks the draw is pure on the shared references"]
fn the_same_seed_prints_the_same_bytes() {
    let seed = |seed| Cli::try_parse_from(["map-generator", "system", "--seed", seed]).unwrap();
    assert_eq!(
        dispatch(&seed("42")).output.unwrap(),
        dispatch(&seed("42")).output.unwrap()
    );
}

// `--explain`.

#[test]
fn a_pointer_to_a_period_explains_it() {
    let text = run(&[
        "--explain",
        "/timelines/1/keyframes/0/state/planet/orbit/period",
    ])
    .unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("system.draw.period = "), "{text}");
    assert!(text.contains("system.star.mass"));
    let depth = |line: &str| line.len() - line.trim_start().len();
    for (i, line) in lines.iter().enumerate() {
        let has_sources = lines
            .get(i + 1)
            .is_some_and(|next| depth(next) > depth(line));
        assert!(
            has_sources || line.ends_with(']') || line.ends_with("(see above)"),
            "{line}"
        );
    }
}

#[test]
fn a_unique_code_explains_it() {
    let text = explain(reference_one_json(), "system.star.mass").unwrap();
    assert!(text.starts_with("system.star.mass = "));
    assert_eq!(text.lines().count(), 1);
}

#[test]
fn a_repeated_code_is_ambiguous() {
    let report = reference_one_json();
    let planets = report["planets"].as_array().unwrap().len();
    let moons = report["timelines"].as_array().unwrap().len() - 1 - planets;
    assert!(planets >= 2, "reference 1 draws {planets} planets");
    match explain(report, "system.draw.period") {
        Err(ExplainError::Ambiguous { pointers, .. }) => {
            // Each planet holds its period node twice: in its orbit and
            // as its year, the same node round the star; each moon holds
            // its planet's as its year (#1296).
            assert_eq!(pointers.len(), 2 * planets + moons, "{pointers:?}");
            assert!(
                pointers
                    .iter()
                    .all(|p| p.ends_with("/orbit/period") || p.ends_with("/year")),
                "{pointers:?}"
            );
            assert!(pointers.iter().all(|p| p.starts_with("/timelines/")));
        }
        other => panic!("expected Ambiguous, got {other:?}"),
    }
}

#[test]
fn a_code_held_by_no_field_lists_its_dependents() {
    let error = run(&["--explain", "system.draw.break-up-fraction"]).unwrap_err();
    match error {
        CliError::Explain(ExplainError::Ambiguous {
            trees,
            pointers,
            indirect,
            ..
        }) => {
            assert!(indirect, "{pointers:?}");
            assert!(trees > 0);
            assert!(!pointers.is_empty());
            assert!(pointers.iter().all(|p| p.starts_with('/')), "{pointers:?}");
        }
        other => panic!("expected an indirect Ambiguous, got {other}"),
    }
}

#[test]
fn a_pointer_to_a_designation_is_not_traced() {
    let error = explain(reference_one_json(), "/planets/0/designation").unwrap_err();
    assert!(matches!(error, ExplainError::NotTraced { .. }));
}

#[test]
fn unknown_paths_are_not_found() {
    for path in ["/planets/99/mass", "system.draw.nothing"] {
        let error = explain(reference_one_json(), path).unwrap_err();
        assert!(matches!(error, ExplainError::NotFound { .. }), "{path}");
    }
}

// A body at a date (#1526): the cache, drawn-seed, star and refusal checks
// and the end-to-end command live in `planets.rs`, on the shared reference 7.

fn seven() -> Inputs {
    reference_requests().swap_remove(6)
}

#[test]
fn a_body_that_is_no_body_part_is_refused_before_any_draw() {
    let root = tempfile::tempdir().unwrap();
    let refused = body_at(
        &FsStore::new(root.path().to_path_buf(), catalogue::DEFAULT_BUDGET),
        &seven(),
        "not a body",
        Gyr(1.0),
        true,
        |_| -> Result<Generated, SystemError> { panic!("drawn before the refusal") },
    )
    .unwrap_err();
    assert!(matches!(
        refused,
        BodyAtError::Refused(WorldRefusal::InvalidBody(_))
    ));
    assert_eq!(regression::files::entries(root.path()), 0);
}

#[test]
fn body_and_date_go_together() {
    for extra in [["--body", "b"], ["--date", "1"]] {
        let mut argv = vec!["map-generator", "system", "--seed", "1"];
        argv.extend(extra);
        assert!(Cli::try_parse_from(argv).is_err(), "{extra:?}");
    }
}
