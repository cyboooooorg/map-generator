//! The engine-digests gate (#1177): a digest of what an engine produces
//! (`crates/regression/data/engine-digests.csv`, pinned by tier 2) may
//! change only with that engine's version, since the caches are keyed on
//! the versions alone (CLAUDE.md, Architecture). The file is compared with
//! `main`'s.

use std::collections::BTreeMap;

/// One engine's pinned line: its version and its digests, as written.
#[derive(Debug, PartialEq, Eq)]
pub struct Pinned {
    pub version: u32,
    pub digests: String,
}

/// Definition: the engines whose own bump also covers another's digest:
/// a world is built from a system's timeline, and the world cache keys on
/// both versions (`catalogue::evict`), so a system bump re-keys every
/// world.
const COVERED_BY: &[(&str, &str)] = &[("world", "system")];

/// The lines `engine,version,digests` of `text`, by engine; `#` starts a
/// comment line.
///
/// # Errors
///
/// A line without three fields, a version that is not a number, or an
/// engine named twice.
pub fn parse(text: &str) -> Result<BTreeMap<String, Pinned>, String> {
    let mut pinned = BTreeMap::new();
    for line in text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
    {
        let mut fields = line.splitn(3, ',');
        let (Some(engine), Some(version), Some(digests)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("not engine,version,digests: {line}"));
        };
        let version = version
            .parse()
            .map_err(|_| format!("not a version: {line}"))?;
        let line = Pinned {
            version,
            digests: digests.to_owned(),
        };
        if pinned.insert(engine.to_owned(), line).is_some() {
            return Err(format!("{engine} named twice"));
        }
    }
    Ok(pinned)
}

/// Every breach of `current` against `base` (`main`'s file): an engine
/// `main` pins that `current` drops, a version
/// lower than `main`'s, or a digest changed while its engine's version
/// (or the version of an engine that covers it) stayed `main`'s. An
/// engine `main` does not pin yet is free.
#[must_use]
pub fn check(current: &BTreeMap<String, Pinned>, base: &BTreeMap<String, Pinned>) -> Vec<String> {
    let raised = |engine: &str| match (current.get(engine), base.get(engine)) {
        (Some(now), Some(then)) => now.version > then.version,
        _ => false,
    };
    let mut breaches: Vec<String> = base
        .keys()
        .filter(|engine| !current.contains_key(*engine))
        .map(|engine| format!("{engine}: main pins it, this file does not"))
        .collect();
    for (engine, now) in current {
        let Some(then) = base.get(engine) else {
            continue;
        };
        if now.version < then.version {
            breaches.push(format!(
                "{engine}: version {} is below main's {}; merge main",
                now.version, then.version
            ));
        } else if now.digests != then.digests {
            let covered = COVERED_BY
                .iter()
                .any(|&(covered, by)| covered == engine && raised(by));
            if !raised(engine) && !covered {
                breaches.push(format!(
                    "{engine}: its digests changed against main's at version {}; raise {engine}::ENGINE_VERSION",
                    now.version
                ));
            }
        }
    }
    breaches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned(text: &str) -> BTreeMap<String, Pinned> {
        parse(text).unwrap()
    }

    const MAIN: &str = "# comment\nsystem,62,aa bb\nworld,19,cc\n";

    #[test]
    fn the_same_file_passes() {
        assert!(check(&pinned(MAIN), &pinned(MAIN)).is_empty());
    }

    #[test]
    fn a_digest_changed_without_a_bump_fails() {
        let breaches = check(&pinned("system,62,aa bd\nworld,19,cc\n"), &pinned(MAIN));
        assert_eq!(breaches.len(), 1, "{breaches:?}");
        assert!(breaches[0].starts_with("system:"), "{breaches:?}");
    }

    #[test]
    fn a_digest_changed_with_its_bump_passes() {
        assert!(check(&pinned("system,63,aa bd\nworld,19,cc\n"), &pinned(MAIN)).is_empty());
    }

    #[test]
    fn a_system_bump_covers_the_world_digest() {
        assert!(check(&pinned("system,63,aa bd\nworld,19,cd\n"), &pinned(MAIN)).is_empty());
        let breaches = check(&pinned("system,62,aa bb\nworld,19,cd\n"), &pinned(MAIN));
        assert_eq!(breaches.len(), 1, "{breaches:?}");
        assert!(breaches[0].starts_with("world:"), "{breaches:?}");
    }

    #[test]
    fn a_world_bump_does_not_cover_the_system_digests() {
        let breaches = check(&pinned("system,62,aa bd\nworld,20,cd\n"), &pinned(MAIN));
        assert_eq!(breaches.len(), 1, "{breaches:?}");
    }

    #[test]
    fn a_version_below_mains_fails() {
        assert_eq!(
            check(&pinned("system,61,aa bb\nworld,19,cc\n"), &pinned(MAIN)).len(),
            1
        );
    }

    #[test]
    fn a_new_engine_and_an_empty_main_pass() {
        assert!(check(&pinned(MAIN), &pinned("")).is_empty());
        assert!(
            check(
                &pinned("system,62,aa bb\nworld,19,cc\nx,1,ee\n"),
                &pinned(MAIN)
            )
            .is_empty()
        );
    }

    #[test]
    fn a_dropped_engine_fails() {
        assert_eq!(check(&pinned("system,62,aa bb\n"), &pinned(MAIN)).len(), 1);
    }

    #[test]
    fn a_malformed_line_is_an_error() {
        assert!(parse("system,62").is_err());
        assert!(parse("system,sixty,aa").is_err());
        assert!(parse("system,62,aa\nsystem,63,bb").is_err());
    }
}
