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

fn science_unit(path: &str) -> bool {
    let path = path.trim_start();
    path.starts_with("units") || path.starts_with("assert_error_codes")
}

/// The members of a `{…}` group, split on its top-level commas, up to its
/// closing brace.
fn top_level(group: &str) -> Vec<&str> {
    let (mut depth, mut from, mut members) = (0, 0, Vec::new());
    for (i, c) in group.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => {
                members.push(&group[from..i]);
                break;
            }
            '}' => depth -= 1,
            ',' if depth == 0 => {
                members.push(&group[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    members.retain(|m| !m.trim().is_empty());
    members
}

/// One `file:line` per `science::` path of `timeline`'s code (comments
/// left out) other than `science::units`, each member of a `science::{…}`
/// group included, and per `science as` alias: the timeline depends on the units of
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
        let code: String = source
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n");
        let line_of = |at: usize| code[..at].matches('\n').count() + 1;
        for (at, _) in code.match_indices("science") {
            let rest = &code[at + "science".len()..];
            let word_start =
                at == 0 || !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
            let bad = if !word_start {
                false
            } else if let Some(path) = rest.strip_prefix("::") {
                if let Some(group) = path.strip_prefix('{') {
                    top_level(group).iter().any(|member| !science_unit(member))
                } else {
                    !science_unit(path)
                }
            } else {
                // `use science as s;` would hide every path behind `s::`.
                rest.trim_start().starts_with("as ")
            };
            if bad {
                found.push(format!("{}:{}", entry.path().display(), line_of(at)));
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
                    "{}: names a lint group that holds the disallowed_* lints (allow or expect it away)",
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
        assert!(found[0].contains("crates/system/src/lib.rs: names a lint group"));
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
            "use science::units::Gyr;\nuse science::{units::{K, Gyr}};\n/// `science::xuv::XUV`\nconst A: u8 = 0; // science::impacts\nuse science::impacts::rates;\nuse science::{\n    units::K,\n    xuv::XUV,\n};\nuse science as s;\nfn f(sciences: u8) {}\n",
        )
        .unwrap();
        let found = timeline_science_paths(root.path()).unwrap();
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].ends_with("lib.rs:5"), "{found:?}");
        assert!(found[1].ends_with("lib.rs:6"), "{found:?}");
        assert!(found[2].ends_with("lib.rs:10"), "{found:?}");
    }
}
