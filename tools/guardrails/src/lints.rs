//! No member opts out of the workspace lints, and no domain crate allows
//! the determinism and boundary lints away.

use std::fs;
use std::path::Path;

/// Crates held to the strict root `clippy.toml`.
pub const DOMAIN: [&str; 5] = ["science", "timeline", "system", "world", "catalogue"];

/// Lint groups that switch `disallowed_methods` and `disallowed_types` off.
const GROUPS: [&str; 2] = ["clippy::all", "clippy::style"];

/// Whether whitespace-free `source` names `group` as a whole path (not
/// `clippy::all_foo`).
fn allows(source: &str, group: &str) -> bool {
    source.match_indices(group).any(|(at, _)| {
        !source[at + group.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    })
}

/// One line per `science::` path of `timeline`'s code (comments left out)
/// other than `science::units`: the timeline depends on the units of
/// science only (CLAUDE.md, Architecture). `assert_error_codes` is a test
/// helper.
pub fn timeline_science_paths(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("crates/timeline/src");
    let mut found = Vec::new();
    let mut scanned = 0;
    for entry in walkdir::WalkDir::new(&dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
    {
        scanned += 1;
        let source = fs::read_to_string(entry.path())
            .map_err(|error| format!("{}: {error}", entry.path().display()))?;
        for (number, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            for (at, _) in code.match_indices("science::") {
                let rest = &code[at + "science::".len()..];
                let module = rest.trim_start_matches('{');
                if !(module.starts_with("units") || module.starts_with("assert_error_codes")) {
                    found.push(format!(
                        "{}:{}: {}",
                        entry.path().display(),
                        number + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    if scanned == 0 {
        return Err(format!("{}: no Rust source scanned", dir.display()));
    }
    Ok(found)
}

/// One line per escape under `root`: a member of `crates/*` or `tools/*`
/// whose manifest lacks `[lints] workspace = true`, or a domain crate
/// source that allows `clippy::disallowed_methods` or `disallowed_types`.
pub fn escapes(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for group in ["crates", "tools"] {
        let mut members: Vec<_> = fs::read_dir(root.join(group))
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .collect()
            })
            .unwrap_or_default();
        members.sort();
        for member in members
            .iter()
            .filter(|dir| dir.join("Cargo.toml").is_file())
        {
            let manifest = fs::read_to_string(member.join("Cargo.toml")).unwrap_or_default();
            let inherits = manifest
                .parse::<toml::Table>()
                .ok()
                .and_then(|table| table.get("lints")?.get("workspace")?.as_bool())
                == Some(true);
            if !inherits {
                found.push(format!(
                    "{}: lacks [lints] workspace = true",
                    member.display()
                ));
            }
        }
    }
    for name in DOMAIN {
        let dir = root.join("crates").join(name);
        let mut scanned = 0;
        for entry in walkdir::WalkDir::new(&dir)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        {
            scanned += 1;
            let Ok(source) = fs::read_to_string(entry.path()) else {
                found.push(format!("{}: unreadable", entry.path().display()));
                continue;
            };
            let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
            if compact.contains("clippy::disallowed_methods")
                || compact.contains("clippy::disallowed_types")
            {
                found.push(format!(
                    "{}: names a disallowed_* lint (allow or expect it away)",
                    entry.path().display()
                ));
            }
            // The disallowed_* lints belong to `style`, itself in `all`.
            if GROUPS.iter().any(|group| allows(&compact, group)) {
                found.push(format!(
                    "{}: allows a lint group that holds the disallowed_* lints",
                    entry.path().display()
                ));
            }
        }
        if scanned == 0 {
            found.push(format!("{}: no Rust source scanned", dir.display()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(root: &Path, dir: &str, manifest: &str) {
        fs::create_dir_all(root.join(dir).join("src")).unwrap();
        fs::write(root.join(dir).join("Cargo.toml"), manifest).unwrap();
    }

    /// Every domain crate with a clean `lib.rs`.
    fn domain(root: &Path) {
        for name in DOMAIN {
            member(
                root,
                &format!("crates/{name}"),
                &format!("[package]\nname = \"{name}\"\n\n[lints]\nworkspace = true\n"),
            );
            fs::write(root.join(format!("crates/{name}/src/lib.rs")), "").unwrap();
        }
    }

    #[test]
    fn opting_out_of_the_workspace_lints_is_reported() {
        let root = tempfile::tempdir().unwrap();
        domain(root.path());
        member(
            root.path(),
            "crates/system",
            "[package]\nname = \"system\"\n\n[lints.clippy]\ndisallowed_methods = \"allow\"\n",
        );
        member(root.path(), "tools/x", "[package]\nname = \"x\"\n");
        let found = escapes(root.path());
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].ends_with("crates/system: lacks [lints] workspace = true"));
        assert!(found[1].ends_with("tools/x: lacks [lints] workspace = true"));
    }

    #[test]
    fn allowing_a_disallowed_lint_in_a_domain_crate_is_reported() {
        let root = tempfile::tempdir().unwrap();
        domain(root.path());
        member(
            root.path(),
            "crates/adapters",
            "[package]\nname = \"adapters\"\n\n[lints]\nworkspace = true\n",
        );
        fs::write(
            root.path().join("crates/world/src/lib.rs"),
            "#![allow( clippy::disallowed_methods )]\n",
        )
        .unwrap();
        fs::write(
            root.path().join("crates/adapters/src/lib.rs"),
            "#![allow(clippy::disallowed_methods)]\n",
        )
        .unwrap();
        let found = escapes(root.path());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("crates/world/src/lib.rs: names a disallowed_* lint"));
    }

    #[test]
    fn allowing_a_lint_group_in_a_domain_crate_is_reported() {
        let root = tempfile::tempdir().unwrap();
        domain(root.path());
        fs::write(
            root.path().join("crates/system/src/lib.rs"),
            "#![allow(clippy::all)]\n#[expect( clippy::style )]\nfn f() {}\n",
        )
        .unwrap();
        fs::write(
            root.path().join("crates/world/src/lib.rs"),
            "#![allow(clippy::all_kinds_of_things)]\n",
        )
        .unwrap();
        let found = escapes(root.path());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("crates/system/src/lib.rs: allows a lint group"));
    }

    #[test]
    fn a_missing_or_empty_domain_crate_is_reported() {
        let root = tempfile::tempdir().unwrap();
        domain(root.path());
        fs::remove_dir_all(root.path().join("crates/world")).unwrap();
        fs::remove_file(root.path().join("crates/science/src/lib.rs")).unwrap();
        let found = escapes(root.path());
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].ends_with("crates/science: no Rust source scanned"));
        assert!(found[1].ends_with("crates/world: no Rust source scanned"));
    }

    #[test]
    fn timeline_reaching_past_the_units_of_science_is_reported() {
        let root = tempfile::tempdir().unwrap();
        assert!(timeline_science_paths(root.path()).is_err(), "no source");
        fs::create_dir_all(root.path().join("crates/timeline/src")).unwrap();
        fs::write(
            root.path().join("crates/timeline/src/lib.rs"),
            "use science::units::Gyr;\nuse science::{units::K};\n/// `science::xuv::XUV`\nconst A: u8 = 0; // science::impacts\nuse science::impacts::rates;\n",
        )
        .unwrap();
        let found = timeline_science_paths(root.path()).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with("lib.rs:5: use science::impacts::rates;"));
    }
}
