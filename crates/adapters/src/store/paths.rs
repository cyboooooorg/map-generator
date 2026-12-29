//! Where each file lives under the store root.

use std::path::{Path, PathBuf};

use catalogue::{KeyframeKey, SystemId, WorldKey};
use timeline::{Designation, EngineVersion};

/// The directory of the stored systems.
pub(super) fn systems_dir(root: &Path) -> PathBuf {
    root.join("systems")
}

/// The file holding the inputs of a system.
pub(super) fn inputs_file(root: &Path, id: SystemId) -> PathBuf {
    systems_dir(root).join(id.to_string()).join("inputs.json")
}

/// The root of every cache.
pub(super) fn cache_dir(root: &Path) -> PathBuf {
    root.join("cache")
}

/// The directory of the cache entries of one system and engine version.
pub(super) fn entry_dir(root: &Path, engine: EngineVersion, id: SystemId) -> PathBuf {
    cache_dir(root)
        .join(engine.0.to_string())
        .join(id.to_string())
}

/// The cached timelines of a system for an engine version.
pub(super) fn timelines_file(root: &Path, engine: EngineVersion, id: SystemId) -> PathBuf {
    entry_dir(root, engine, id).join("timelines.json")
}

/// The key of the timelines file in `uses.json`: its path relative to
/// `cache/`, with `/` separators.
pub(super) fn timelines_use_key(engine: EngineVersion, id: SystemId) -> String {
    format!("{}/{id}/timelines.json", engine.0)
}

/// The marker that proves `cache/` is the store's (#1257).
pub(super) fn marker_file(root: &Path) -> PathBuf {
    cache_dir(root).join("CACHEDIR.TAG")
}

/// The usage ledger.
pub(super) fn uses_file(root: &Path) -> PathBuf {
    cache_dir(root).join("uses.json")
}

/// The directory of the cached worlds of one system and engine version.
pub(super) fn worlds_dir(root: &Path, engine: EngineVersion, id: SystemId) -> PathBuf {
    entry_dir(root, engine, id).join("worlds")
}

/// The directory of the cached keyframes of one system and engine version.
pub(super) fn keyframes_dir(root: &Path, engine: EngineVersion, id: SystemId) -> PathBuf {
    entry_dir(root, engine, id).join("keyframes")
}

/// The cached keyframe of a key: `<date bits as 16 hex digits>.json`.
pub(super) fn keyframe_file(root: &Path, key: &KeyframeKey) -> PathBuf {
    keyframes_dir(root, key.engine, key.system)
        .join(body_slug(&key.body))
        .join(format!("{:016x}.json", key.date))
}

/// The date bits of a keyframe file name, `None` unless canonical (16
/// lowercase hex digits).
pub(super) fn parse_keyframe_name(name: &str) -> Option<u64> {
    let bits = u64::from_str_radix(name.strip_suffix(".json")?, 16).ok()?;
    (format!("{bits:016x}.json") == name).then_some(bits)
}

/// The key of a keyframe file in `uses.json`: its path relative to `cache/`.
pub(super) fn keyframe_use_key(key: &KeyframeKey) -> String {
    format!(
        "{}/{}/keyframes/{}/{:016x}.json",
        key.engine.0,
        key.system,
        body_slug(&key.body),
        key.date
    )
}

/// The directory name of a body: its designation with `-` for spaces.
pub(crate) fn body_slug(body: &Designation) -> String {
    body.to_string().replace(' ', "-")
}

/// The stem shared by the files an export writes for `body` of system
/// `system`: `<body slug>-<first 8 hex digits of the id>`
/// (`MGS-12345-b-0123abcd`). The id keeps two systems with the same
/// number apart.
pub(crate) fn export_stem(system: SystemId, body: &Designation) -> String {
    format!("{}-{}", body_slug(body), &system.to_string()[..8])
}

/// The body of a directory name made by [`body_slug`].
/// `None` for a name that is not the canonical one (a path the store
/// would never write).
pub(super) fn parse_body_slug(slug: &str) -> Option<Designation> {
    let body: Designation = slug.replace('-', " ").parse().ok()?;
    (body_slug(&body) == slug).then_some(body)
}

/// The engine version of a cache directory name, `None` unless canonical
/// (`5`, never `05` or `+5`).
pub(super) fn parse_engine(name: &str) -> Option<u32> {
    name.parse()
        .ok()
        .filter(|engine: &u32| engine.to_string() == name)
}

/// The system id of a cache directory name, `None` unless canonical.
pub(super) fn parse_id(name: &str) -> Option<SystemId> {
    name.parse()
        .ok()
        .filter(|id: &SystemId| id.to_string() == name)
}

/// The cached world of a key.
pub(super) fn world_file(root: &Path, key: &WorldKey) -> PathBuf {
    worlds_dir(root, key.engine, key.system)
        .join(body_slug(&key.body))
        .join(format!(
            "{:016x}-{}-w{}.world",
            key.date, key.grid, key.world.0
        ))
}

/// The date bits, grid and world engine version of a world file name
/// (`<date bits, 16 hex digits>-<grid>-w<world>.world`), without its
/// directory. Any other form, such as the older
/// `<keyframe index>-<grid>-w<world>.world`, is `None`.
pub(super) fn parse_world_name(name: &str) -> Option<(u64, u32, u32)> {
    let (date, rest) = name.strip_suffix(".world")?.split_once('-')?;
    let (grid, world) = rest.split_once("-w")?;
    let parsed = (
        u64::from_str_radix(date, 16).ok()?,
        grid.parse().ok()?,
        world.parse().ok()?,
    );
    // Canonical only: `1-8-w1.world` is no file the store writes.
    (format!("{:016x}-{}-w{}.world", parsed.0, parsed.1, parsed.2) == name).then_some(parsed)
}

/// The key of a world file in `uses.json`: its path relative to `cache/`.
pub(super) fn world_use_key(key: &WorldKey) -> String {
    format!(
        "{}/{}/worlds/{}/{:016x}-{}-w{}.world",
        key.engine.0,
        key.system,
        body_slug(&key.body),
        key.date,
        key.grid,
        key.world.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #314: a world file is named by the 16 lowercase hex digits of its
    /// date's bits; the index of the layout before is no name.
    #[test]
    fn world_names_carry_the_date_bits() {
        let date = 3.0_f64.to_bits();
        assert_eq!(
            parse_world_name("4008000000000000-8-w39.world"),
            Some((date, 8, 39))
        );
        for other in [
            "3-8-w1.world",
            "4008000000000000-8.world",
            "400800000000000-8-w39.world",
            "400800000000000A-8-w39.world",
            "4008000000000000-08-w39.world",
        ] {
            assert_eq!(parse_world_name(other), None, "{other}");
        }
    }

    #[test]
    fn body_slugs_round_trip_for_every_kind_of_body() {
        for text in [
            "MGS 12345 A",
            "MGS 12345 b",
            "MGS 12345 b I",
            "MGS 12345 zz XIV",
        ] {
            let body: Designation = text.parse().unwrap();
            let slug = body_slug(&body);
            assert_eq!(slug, text.replace(' ', "-"));
            assert_eq!(parse_body_slug(&slug), Some(body));
        }
        for bad in ["MGS-12345-b-IIII", "MGS-12345-b--I", "MGS-12345-b-i"] {
            assert_eq!(parse_body_slug(bad), None, "{bad}");
        }
    }
}
