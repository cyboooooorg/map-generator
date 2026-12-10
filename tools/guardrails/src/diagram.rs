//! The crate diagram of `CLAUDE.md` (Architecture) against the crates'
//! real dependencies (#1223).
//!
//! The diagram is the first `text` block of the `## Architecture`
//! section: one line per crate that has internal dependencies,
//! `crate ──> dep, dep`. Text in parentheses is an annotation and is
//! ignored. It is compared with the normal dependencies between workspace
//! members, not with the allowlist of `deps.rs`, which permits more.

use std::collections::{BTreeMap, BTreeSet};

use cargo_metadata::{DependencyKind, Metadata};

/// Member name to the workspace members it depends on.
pub type Edges = BTreeMap<String, BTreeSet<String>>;

const ARROW: &str = "──>";

/// The normal (not dev, not build) dependencies between workspace members.
pub fn normal_internal(meta: &Metadata) -> Edges {
    let members: BTreeSet<&str> = meta
        .workspace_packages()
        .iter()
        .map(|package| package.name.as_str())
        .collect();
    meta.workspace_packages()
        .iter()
        .map(|package| {
            let deps = package
                .dependencies
                .iter()
                .filter(|dep| dep.kind == DependencyKind::Normal)
                .filter(|dep| members.contains(dep.name.as_str()))
                .map(|dep| dep.name.clone())
                .collect();
            (package.name.to_string(), deps)
        })
        .collect()
}

/// The diagram block of `CLAUDE.md`: the first `text` fence after the
/// `## Architecture` heading, before the next `## ` heading.
pub fn block(claude_md: &str) -> Result<&str, String> {
    let section = claude_md
        .split_once("\n## Architecture\n")
        .ok_or("CLAUDE.md has no `## Architecture` section")?
        .1;
    let section = section.split("\n## ").next().unwrap_or(section);
    let body = section
        .split_once("```text\n")
        .ok_or("the Architecture section has no `text` block")?
        .1;
    Ok(body
        .split_once("```")
        .ok_or("the `text` block is not closed")?
        .0)
}

/// The diagram's edges, annotations removed. An error on a line without
/// an arrow, a crate listed twice or a diagram with no line.
pub fn parse(diagram: &str) -> Result<Edges, String> {
    let name = |text: &str| text.trim().to_string();
    let mut edges = Edges::new();
    for line in diagram.lines().filter(|line| !line.trim().is_empty()) {
        // Annotations go first, so a comma inside one splits nothing.
        let line = &without_annotations(line);
        let (from, to) = line
            .split_once(ARROW)
            .ok_or_else(|| format!("no `{ARROW}` in diagram line: {line}"))?;
        let deps = to.split(',').map(name).collect();
        if edges.insert(name(from), deps).is_some() {
            return Err(format!("{} has two lines in the diagram", name(from)));
        }
    }
    if edges.is_empty() {
        return Err("the diagram has no line".into());
    }
    Ok(edges)
}

/// `line` without its `(...)` spans; an unclosed `(` drops the rest.
fn without_annotations(line: &str) -> String {
    let mut depth = 0_u32;
    line.chars()
        .filter(|&c| match c {
            '(' => {
                depth += 1;
                false
            }
            ')' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}

/// One line per crate the workspace does not have, per arrow the code
/// lacks (`extra`) and per dependency the diagram lacks (`missing`).
pub fn mismatches(diagram: &Edges, real: &Edges) -> Vec<String> {
    let mut found = Vec::new();
    let named = diagram
        .iter()
        .flat_map(|(from, to)| std::iter::once(from).chain(to));
    for crate_name in named.collect::<BTreeSet<_>>() {
        if !real.contains_key(crate_name) {
            found.push(format!("unknown crate: {crate_name}"));
        }
    }
    let none = BTreeSet::new();
    for (from, to) in diagram {
        for target in to.difference(real.get(from).unwrap_or(&none)) {
            found.push(format!("extra arrow: {from} -> {target}"));
        }
    }
    for (from, to) in real {
        for target in to.difference(diagram.get(from).unwrap_or(&none)) {
            found.push(format!("missing arrow: {from} -> {target}"));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edges(entries: &[(&str, &[&str])]) -> Edges {
        entries
            .iter()
            .map(|(from, to)| {
                let to = to.iter().map(|name| name.to_string()).collect();
                (from.to_string(), to)
            })
            .collect()
    }

    const REAL: &[(&str, &[&str])] = &[
        ("science", &[]),
        ("timeline", &["science"]),
        ("world", &["timeline", "science"]),
    ];

    #[test]
    fn annotations_are_ignored_and_a_matching_diagram_passes() {
        let diagram = parse(
            "timeline ──> science (units only)\n\
             world  (the map) ──> timeline (read, only), science\n",
        )
        .unwrap();
        assert_eq!(diagram, edges(&REAL[1..]));
        assert!(mismatches(&diagram, &edges(REAL)).is_empty());
    }

    #[test]
    fn a_missing_arrow_an_extra_arrow_and_an_unknown_crate_fail() {
        let diagram =
            parse("timeline ──> science, world\nworld ──> science\nmoon ──> science\n").unwrap();
        assert_eq!(
            mismatches(&diagram, &edges(REAL)),
            [
                "unknown crate: moon",
                "extra arrow: moon -> science",
                "extra arrow: timeline -> world",
                "missing arrow: world -> timeline",
            ]
        );
    }

    #[test]
    fn malformed_or_empty_diagrams_are_errors() {
        assert!(parse("").is_err());
        assert!(parse("timeline -> science").is_err());
        assert!(parse("world ──> science\nworld ──> timeline").is_err());
    }

    #[test]
    fn the_block_is_the_first_text_fence_of_architecture() {
        let md = "# A\n\n## Architecture\n\nx\n\n```text\na ──> b\n```\n\n## Tests\n\n```text\nc ──> d\n```\n";
        assert_eq!(block(md).unwrap(), "a ──> b\n");
        assert!(block("# A\n\n## Architecture\n\n## Tests\n\n```text\nc\n```\n").is_err());
        assert!(block("# A\n\n## Tests\n\n```text\nc ──> d\n```\n").is_err());
        assert!(block("# A\n\n## Architecture\n\n```text\na ──> b\n").is_err());
    }
}
