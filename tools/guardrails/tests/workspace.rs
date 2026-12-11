//! Architecture checks on the real workspace (tier 1).

use std::fs;
use std::path::{Path, PathBuf};

use guardrails::{
    clippy_config, constants, deps, diagram, human_text, lints, literals, readme, science_pages,
    test_code,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn dependency_graph_points_inwards() {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(root())
        .no_deps()
        .exec()
        .unwrap();
    let violations = deps::violations(&deps::graph(&meta));
    assert!(
        violations.is_empty(),
        "dependencies against the architecture:\n{}",
        violations.join("\n")
    );
}

/// The crate diagram of `CLAUDE.md` draws the normal dependencies the
/// workspace really has, no more, no less (#1223).
#[test]
fn claude_md_diagram_matches_the_dependencies() {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(root())
        .no_deps()
        .exec()
        .unwrap();
    let claude_md = fs::read_to_string(root().join("CLAUDE.md")).unwrap();
    let drawn = diagram::parse(diagram::block(&claude_md).unwrap()).unwrap();
    let found = diagram::mismatches(&drawn, &diagram::normal_internal(&meta));
    assert!(
        found.is_empty(),
        "CLAUDE.md crate diagram:\n{}",
        found.join("\n")
    );
}

/// No domain crate reaches the operating system's entropy, even through a
/// dependency of a dependency.
#[test]
fn no_domain_crate_reaches_os_entropy() {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(root())
        .features(cargo_metadata::CargoOpt::AllFeatures)
        .exec()
        .unwrap();
    let found = deps::entropy_reached(&meta).unwrap();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The domain emits codes, never human text (#1221).
#[test]
fn domain_crates_emit_no_human_text() {
    let found = human_text::domain_texts(&root()).unwrap();
    assert!(
        found.is_empty(),
        "human text in a domain crate:\n{}",
        found.join("\n")
    );
}

#[test]
fn timeline_uses_only_the_units_of_science() {
    let found = lints::timeline_science_paths(&root()).unwrap();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn science_constants_are_sourced() {
    assert_sourced("crates/science/src", false);
}

/// `system` and `world` hold physical and engine constants too; their test
/// code (seeds, grid sizes) is left out, test-only module files included.
#[test]
fn system_and_world_constants_are_sourced() {
    assert_sourced("crates/system/src", true);
    assert_sourced("crates/world/src", true);
}

fn assert_sourced(dir: &str, skip_tests: bool) {
    let mut missing = Vec::new();
    for (path, source) in test_code::sources(&root().join(dir), skip_tests).unwrap() {
        let found = if skip_tests {
            constants::undocumented_outside_tests(&source)
        } else {
            constants::undocumented(&source)
        };
        for name in found {
            missing.push(format!("{}: {name}", path.display()));
        }
    }
    assert!(
        missing.is_empty(),
        "constants without a doc comment starting with {:?}:\n{}",
        constants::PREFIXES,
        missing.join("\n")
    );
}

/// The decimal numbers written inside expressions of the same crates,
/// test code left out (#1261).
#[test]
fn literals_in_expressions_are_sourced() {
    let mut missing = Vec::new();
    for dir in [
        "crates/science/src",
        "crates/system/src",
        "crates/world/src",
    ] {
        for (path, source) in test_code::sources(&root().join(dir), true).unwrap() {
            for found in literals::unexplained(&source) {
                missing.push(format!("{}: {found}", path.display()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "float literals in expressions without a `// Source:`, `// Calibration:` \
         or `// Definition:` comment after them, or above their line or statement (or name \
         them as a documented constant):\n{}",
        missing.join("\n")
    );
}

#[test]
fn science_pages_cite_their_sources() {
    let exempt: Vec<&str> = science_pages::EXEMPT
        .iter()
        .map(|(page, _)| *page)
        .collect();
    let (missing, read) = science_pages::without_sources(&root().join("docs/science"), &exempt);
    assert!(read > 0, "no page found under docs/science");
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn readmes_stay_short() {
    let long = readme::too_long(&root());
    assert!(
        long.is_empty(),
        "READMEs over their limit:\n{}",
        long.join("\n")
    );
}

#[test]
fn clippy_configs_share_the_determinism_entries() {
    let configs = clippy_config::configs(&root());
    assert!(
        configs.len() >= 4,
        "expected the root and the relaxed copies: {configs:?}"
    );
    let unexpected = clippy_config::unexpected_configs(&root());
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    let missing = clippy_config::missing_shared_entries(&root());
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn no_crate_escapes_the_lints() {
    let escapes = lints::escapes(&root());
    assert!(escapes.is_empty(), "{}", escapes.join("\n"));
}

/// `deps::graph` reads dev and build dependencies too: a world crate that
/// dev-depends on system is a violation (measured on a throwaway workspace,
/// since the real one has no internal dev-dependency yet).
#[test]
fn a_dev_dependency_across_a_boundary_is_a_violation() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    fs::write(
        path.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"system\", \"world\"]\n",
    )
    .unwrap();
    for (name, extra) in [
        ("system", ""),
        (
            "world",
            "\n[dev-dependencies]\nsystem = { path = \"../system\" }\n",
        ),
    ] {
        fs::create_dir_all(path.join(name).join("src")).unwrap();
        fs::write(path.join(name).join("src/lib.rs"), "").unwrap();
        fs::write(
            path.join(name).join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{extra}"
            ),
        )
        .unwrap();
    }
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(path)
        .no_deps()
        .exec()
        .unwrap();
    assert_eq!(deps::violations(&deps::graph(&meta)), ["world -> system"]);
}

/// `deps::entropy_reached` follows normal dependencies down the tree and
/// skips dev-dependencies (a throwaway workspace whose `science` reaches
/// `getrandom` through a path crate of the same name).
#[test]
fn entropy_through_a_dependency_is_reached() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    let mut members = Vec::new();
    for name in guardrails::lints::DOMAIN
        .iter()
        .chain(&["middle", "getrandom"])
    {
        members.push(format!("\"{name}\""));
        let deps = match *name {
            "science" => "middle = { path = \"../middle\" }\n",
            "middle" => "getrandom = { path = \"../getrandom\" }\n",
            _ => "",
        };
        let dev = if *name == "world" {
            "\n[dev-dependencies]\ngetrandom = { path = \"../getrandom\" }\n"
        } else {
            ""
        };
        fs::create_dir_all(path.join(name).join("src")).unwrap();
        fs::write(path.join(name).join("src/lib.rs"), "").unwrap();
        fs::write(
            path.join(name).join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}{dev}"
            ),
        )
        .unwrap();
    }
    fs::write(
        path.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"3\"\nmembers = [{}]\n",
            members.join(", ")
        ),
    )
    .unwrap();
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(path)
        .exec()
        .unwrap();
    assert_eq!(
        deps::entropy_reached(&meta).unwrap(),
        ["science reaches getrandom"]
    );
}

/// Without a resolved graph, or without a domain crate, the entropy check
/// is an error rather than a pass on nothing.
#[test]
fn the_entropy_check_refuses_an_empty_input() {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(root())
        .no_deps()
        .exec()
        .unwrap();
    assert!(deps::entropy_reached(&meta).is_err(), "no resolved graph");
    // A workspace of one crate that is not a domain crate.
    let empty = tempfile::tempdir().unwrap();
    fs::create_dir_all(empty.path().join("src")).unwrap();
    fs::write(empty.path().join("src/lib.rs"), "").unwrap();
    fs::write(
        empty.path().join("Cargo.toml"),
        "[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(empty.path())
        .exec()
        .unwrap();
    assert!(deps::entropy_reached(&meta).is_err(), "no domain crate");
}
