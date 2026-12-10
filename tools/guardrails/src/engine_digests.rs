//! The engine-digests gate (#1177): a digest of what an engine produces
//! (`crates/regression/data/engine-digests.csv`, pinned by tier 2) may
//! change only with that engine's version, since the caches are keyed on
//! the versions alone (CLAUDE.md, Architecture). The file is compared with
//! `main`'s. Each engine has one line per platform (`std::env::consts::OS`):
//! macOS and Linux's libm differ by an ulp in places, which moves a digest
//! (the first Linux run of #1177 moved reference 7 and the world).

use std::collections::BTreeMap;

/// One pinned line: its engine's version and its digests, as written.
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

/// The lines `engine,version,os,digests` of `text`, by `engine,os`; `#`
/// starts a comment line.
///
/// # Errors
///
/// A line without four fields, a version that is not a number, an engine
/// named twice for one platform, or one engine at two versions.
pub fn parse(text: &str) -> Result<BTreeMap<String, Pinned>, String> {
    let mut pinned = BTreeMap::new();
    for line in text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
    {
        let mut fields = line.splitn(4, ',');
        let (Some(engine), Some(version), Some(os), Some(digests)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("not engine,version,os,digests: {line}"));
        };
        let version = version
            .parse()
            .map_err(|_| format!("not a version: {line}"))?;
        let line = Pinned {
            version,
            digests: digests.to_owned(),
        };
        if pinned.iter().any(|(key, other): (&String, &Pinned)| {
            engine_of(key) == engine && other.version != line.version
        }) {
            return Err(format!("{engine} at two versions"));
        }
        if pinned.insert(format!("{engine},{os}"), line).is_some() {
            return Err(format!("{engine} named twice for {os}"));
        }
    }
    Ok(pinned)
}

/// Every breach of `current` against `base` (`main`'s file): an engine
/// `main` pins that `current` drops, a version
/// lower than `main`'s, or a digest changed while its engine's version
/// (or the version of an engine that covers it) stayed `main`'s. An
/// engine `main` does not pin yet is free; a `main` file that pins no
/// engine is a breach, since nothing would be compared (#1184).
/// The engine of a key `engine,os`.
fn engine_of(key: &str) -> &str {
    key.split(',').next().unwrap_or(key)
}

#[must_use]
pub fn check(current: &BTreeMap<String, Pinned>, base: &BTreeMap<String, Pinned>) -> Vec<String> {
    let version = |pinned: &BTreeMap<String, Pinned>, engine: &str| {
        pinned
            .iter()
            .find(|(key, _)| engine_of(key) == engine)
            .map(|(_, line)| line.version)
    };
    let raised = |engine: &str| match (version(current, engine), version(base, engine)) {
        (Some(now), Some(then)) => now > then,
        _ => false,
    };
    if base.is_empty() {
        return vec!["main's file pins no engine: nothing to compare with".to_owned()];
    }
    let mut breaches: Vec<String> = base
        .keys()
        .filter(|engine| !current.contains_key(*engine))
        .map(|engine| format!("{engine}: main pins it, this file does not"))
        .collect();
    for (key, now) in current {
        let engine = engine_of(key);
        let Some(then) = base.get(key) else {
            continue;
        };
        if now.version < then.version {
            breaches.push(format!(
                "{key}: version {} is below main's {}; merge main",
                now.version, then.version
            ));
        } else if now.digests != then.digests {
            let covered = COVERED_BY
                .iter()
                .any(|&(covered, by)| covered == engine && raised(by));
            if !raised(engine) && !covered {
                breaches.push(format!(
                    "{key}: its digests changed against main's at version {}; raise {engine}::ENGINE_VERSION",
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

    const MAIN: &str = "# comment\nsystem,62,macos,aa bb\nworld,19,macos,cc\n";

    #[test]
    fn the_same_file_passes() {
        assert!(check(&pinned(MAIN), &pinned(MAIN)).is_empty());
    }

    #[test]
    fn a_digest_changed_without_a_bump_fails() {
        let breaches = check(
            &pinned("system,62,macos,aa bd\nworld,19,macos,cc\n"),
            &pinned(MAIN),
        );
        assert_eq!(breaches.len(), 1, "{breaches:?}");
        assert!(breaches[0].starts_with("system,"), "{breaches:?}");
    }

    #[test]
    fn a_digest_changed_with_its_bump_passes() {
        assert!(
            check(
                &pinned("system,63,macos,aa bd\nworld,19,macos,cc\n"),
                &pinned(MAIN)
            )
            .is_empty()
        );
    }

    #[test]
    fn a_system_bump_covers_the_world_digest() {
        assert!(
            check(
                &pinned("system,63,macos,aa bd\nworld,19,macos,cd\n"),
                &pinned(MAIN)
            )
            .is_empty()
        );
        let breaches = check(
            &pinned("system,62,macos,aa bb\nworld,19,macos,cd\n"),
            &pinned(MAIN),
        );
        assert_eq!(breaches.len(), 1, "{breaches:?}");
        assert!(breaches[0].starts_with("world,"), "{breaches:?}");
    }

    #[test]
    fn a_world_bump_does_not_cover_the_system_digests() {
        let breaches = check(
            &pinned("system,62,macos,aa bd\nworld,20,macos,cd\n"),
            &pinned(MAIN),
        );
        assert_eq!(breaches.len(), 1, "{breaches:?}");
    }

    #[test]
    fn a_version_below_mains_fails() {
        assert_eq!(
            check(
                &pinned("system,61,macos,aa bb\nworld,19,macos,cc\n"),
                &pinned(MAIN)
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_new_engine_passes_and_an_empty_main_fails() {
        assert_eq!(check(&pinned(MAIN), &pinned("# only a comment\n")).len(), 1);
        assert!(
            check(
                &pinned("system,62,macos,aa bb\nworld,19,macos,cc\nx,1,macos,ee\n"),
                &pinned(MAIN)
            )
            .is_empty()
        );
    }

    #[test]
    fn each_platform_is_checked_on_its_own() {
        let main = "system,62,macos,aa\nsystem,62,linux,ab\n";
        assert!(
            check(
                &pinned("system,62,macos,aa\nsystem,62,linux,ab\n"),
                &pinned(main)
            )
            .is_empty()
        );
        assert_eq!(
            check(
                &pinned("system,62,macos,aa\nsystem,62,linux,ac\n"),
                &pinned(main)
            )
            .len(),
            1
        );
        assert!(
            check(
                &pinned("system,63,macos,ad\nsystem,63,linux,ac\n"),
                &pinned(main)
            )
            .is_empty()
        );
        assert!(parse("system,63,macos,ad\nsystem,62,linux,ac\n").is_err());
    }

    #[test]
    fn a_dropped_engine_fails() {
        assert_eq!(
            check(&pinned("system,62,macos,aa bb\n"), &pinned(MAIN)).len(),
            1
        );
    }

    #[test]
    fn a_malformed_line_is_an_error() {
        assert!(parse("system,62,macos").is_err());
        assert!(parse("system,sixty,macos,aa").is_err());
        assert!(parse("system,62,macos,aa\nsystem,63,macos,bb").is_err());
    }
}
