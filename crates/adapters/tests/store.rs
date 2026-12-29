//! The filesystem store, in temporary directories only.

use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;

use adapters::{FsStore, StoreError};
use catalogue::{
    CacheKey, CatalogueError, Engines, KeyframeCache, KeyframeKey, StoredSystem, SystemId,
    SystemRepository, TimelineCache, WorldCache, WorldKey,
};
use science::units::Gyr;
use system::{ArchetypeId, BodyRequest, INPUTS_SCHEMA, Inputs, Request};
use tempfile::TempDir;
use timeline::fixtures::earth_like_fixture;
use timeline::{
    BodyState, Code, Designation, EngineVersion, Keyframe, Seed, SystemNumber, Timeline, Trace,
    WorldEngine,
};

const ENGINE: EngineVersion = EngineVersion(1);

fn engines(system: EngineVersion) -> Engines {
    Engines {
        system,
        world: WorldEngine(1),
    }
}

fn stored(seed: u64) -> StoredSystem {
    StoredSystem::new(
        Inputs {
            schema: INPUTS_SCHEMA,
            seed: Seed::new(seed),
            present: None,
            request: Request::Body(BodyRequest {
                host_mass: None,
                metallicity: None,
                archetype: Some(ArchetypeId(Code::of("earth-like"))),
            }),
        },
        ENGINE,
    )
}

fn stored_id(seed: u64) -> SystemId {
    stored(seed).id
}

fn store(dir: &TempDir) -> FsStore {
    FsStore::new(dir.path().to_path_buf(), u64::MAX)
}

fn files_under(dir: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path.to_string_lossy().into_owned());
        }
    }
}

#[test]
fn a_system_round_trips() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    assert_eq!(
        SystemRepository::get(&store, system.id).unwrap(),
        Some(system)
    );
    let missing = stored(8).id;
    assert_eq!(SystemRepository::get(&store, missing).unwrap(), None);
}

#[test]
fn an_unknown_schema_on_disk_is_an_error() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    let path = dir
        .path()
        .join("systems")
        .join(system.id.to_string())
        .join("inputs.json");
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["inputs"]["schema"] = (INPUTS_SCHEMA + 1).into();
    fs::write(&path, value.to_string()).unwrap();
    let error = SystemRepository::get(&store, system.id).unwrap_err();
    assert!(matches!(
        error,
        StoreError::Catalogue(CatalogueError::UnknownSchema { .. })
    ));
}

#[test]
fn a_stored_system_keeps_its_id_when_its_inputs_no_longer_hash_to_it() {
    // What an `Inputs` migration does: the inputs on disk change, the id
    // and the directory stay.
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    let path = dir
        .path()
        .join("systems")
        .join(system.id.to_string())
        .join("inputs.json");
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["inputs"]["seed"] = serde_json::to_value(Seed::new(8)).unwrap();
    fs::write(&path, value.to_string()).unwrap();
    let loaded = SystemRepository::get(&store, system.id).unwrap().unwrap();
    assert_eq!(loaded.id, system.id);
    assert_eq!(loaded.inputs, stored(8).inputs);
}

#[test]
fn a_record_keeps_an_id_its_inputs_do_not_hash_to() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let mut system = stored(7);
    // Any id but the hash of its inputs.
    system.id = "0123456789abcdef".parse().unwrap();
    SystemRepository::put(&store, &system).unwrap();
    assert_eq!(
        SystemRepository::get(&store, system.id).unwrap(),
        Some(system)
    );
}

#[test]
fn resolve_finds_the_stored_system_of_equal_inputs() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    assert_eq!(
        catalogue::resolve(&store, &system.inputs).unwrap(),
        (system.id, false)
    );
    SystemRepository::put(&store, &system).unwrap();
    assert_eq!(
        catalogue::resolve(&store, &system.inputs).unwrap(),
        (system.id, true)
    );
}

#[test]
fn resolve_refuses_an_id_taken_by_other_inputs() {
    // A 64-bit collision, or a system migrated under the id of new inputs.
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let mut other = stored(8);
    other.id = stored_id(7);
    SystemRepository::put(&store, &other).unwrap();
    let error = catalogue::resolve(&store, &stored(7).inputs).unwrap_err();
    assert!(
        matches!(
            error,
            StoreError::Catalogue(CatalogueError::IdTaken { id }) if id == stored_id(7)
        ),
        "{error}"
    );
}

#[test]
fn a_cache_hit_survives_an_unwritable_ledger() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let id = stored(7).id;
    TimelineCache::put(&store, id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    // A directory where the ledger should be: it can be neither read nor
    // replaced.
    let ledger = dir.path().join("cache/uses.json");
    fs::remove_file(&ledger).unwrap();
    fs::create_dir(&ledger).unwrap();
    assert_eq!(
        TimelineCache::get(&store, id, ENGINE).unwrap(),
        Some(vec![planet_timeline(ENGINE)])
    );
}

/// Eight writers on one entry: each write needs its own staging name
/// (#626). The overlap comes from the thread count, not the rounds.
#[test]
fn concurrent_writers_do_not_trip_over_each_other() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..5 {
                    SystemRepository::put(&store, &system).unwrap();
                    TimelineCache::put(&store, system.id, ENGINE, &[]).unwrap();
                }
            });
        }
    });
    assert_eq!(
        SystemRepository::get(&store, system.id).unwrap(),
        Some(system)
    );
}

#[test]
fn eviction_removes_leftover_temporary_files() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, EngineVersion(1), &[]).unwrap();
    let entry = dir.path().join("cache/1").join(system.id.to_string());
    let staging = entry.join("timelines.json.4242-0.tmp");
    fs::write(&staging, b"half").unwrap();
    let written = fs::metadata(&staging).unwrap().modified().unwrap();
    let hour_ago = written - Duration::from_secs(3600);
    File::options()
        .write(true)
        .open(&staging)
        .unwrap()
        .set_modified(hour_ago)
        .unwrap();
    store.evict(engines(EngineVersion(2))).unwrap();
    assert!(!dir.path().join("cache/1").exists());
}

#[test]
fn eviction_keeps_a_staging_file_being_written() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, EngineVersion(1), &[]).unwrap();
    let entry = dir.path().join("cache/1").join(system.id.to_string());
    // Another process's write in progress, in the cache and in a world's
    // directory, which the sweep of unparseable worlds also visits.
    let writing = entry.join("timelines.json.4242-0.tmp");
    fs::write(&writing, b"half").unwrap();
    let worlds = entry.join("worlds/b");
    fs::create_dir_all(&worlds).unwrap();
    let world = worlds.join("n10-k0.world.4242-1.tmp");
    fs::write(&world, b"half").unwrap();
    store.evict(engines(EngineVersion(1))).unwrap();
    assert!(writing.exists() && world.exists());
}

#[test]
fn timelines_round_trip_and_another_engine_misses() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let id = stored(7).id;
    TimelineCache::put(
        &store,
        id,
        EngineVersion(1),
        &[planet_timeline(EngineVersion(1))],
    )
    .unwrap();
    assert_eq!(
        TimelineCache::get(&store, id, EngineVersion(1)).unwrap(),
        Some(vec![planet_timeline(EngineVersion(1))])
    );
    assert_eq!(
        TimelineCache::get(&store, id, EngineVersion(2)).unwrap(),
        None
    );
}

#[test]
fn a_corrupt_timeline_file_is_a_miss() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let id = stored(7).id;
    TimelineCache::put(&store, id, ENGINE, &[]).unwrap();
    let path = dir
        .path()
        .join("cache/1")
        .join(id.to_string())
        .join("timelines.json");
    fs::write(&path, "{").unwrap();
    assert_eq!(TimelineCache::get(&store, id, ENGINE).unwrap(), None);
}

#[test]
fn writes_leave_no_temporary_file() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    TimelineCache::get(&store, system.id, ENGINE).unwrap();
    let mut files = Vec::new();
    files_under(dir.path(), &mut files);
    let root = dir.path().to_string_lossy().into_owned();
    let mut relative: Vec<String> = files
        .iter()
        .map(|f| f.strip_prefix(&root).unwrap().to_string())
        .collect();
    relative.sort();
    let id = system.id;
    assert_eq!(
        relative,
        vec![
            "/cache/1/".to_string() + &id.to_string() + "/timelines.json",
            "/cache/CACHEDIR.TAG".to_string(),
            "/cache/uses.json".to_string(),
            "/systems/".to_string() + &id.to_string() + "/inputs.json",
        ]
    );
}

#[test]
fn eviction_drops_stale_then_least_used() {
    let dir = TempDir::new().unwrap();
    let (a, b) = (stored(1).id, stored(2).id);
    let (one, two) = (EngineVersion(1), EngineVersion(2));
    // A budget of one list: reading a makes b the least recently used.
    let one_list = serde_json::to_vec(&[planet_timeline(two)]).unwrap().len();
    let store = FsStore::new(dir.path().to_path_buf(), one_list as u64);
    SystemRepository::put(&store, &stored(1)).unwrap();
    SystemRepository::put(&store, &stored(2)).unwrap();
    TimelineCache::put(&store, a, one, &[planet_timeline(one)]).unwrap();
    TimelineCache::put(&store, a, two, &[planet_timeline(two)]).unwrap();
    TimelineCache::put(&store, b, two, &[planet_timeline(two)]).unwrap();
    TimelineCache::get(&store, a, two).unwrap();
    let gone = store.evict(engines(two)).unwrap();
    assert_eq!(
        gone,
        vec![
            CacheKey::Timelines {
                system: a,
                engine: one
            },
            CacheKey::Timelines {
                system: b,
                engine: two
            },
        ]
    );
    assert_eq!(TimelineCache::get(&store, a, one).unwrap(), None);
    assert_eq!(TimelineCache::get(&store, b, two).unwrap(), None);
    assert_eq!(
        TimelineCache::get(&store, a, two).unwrap(),
        Some(vec![planet_timeline(two)])
    );
    assert!(!dir.path().join("cache/1").exists());
}

#[test]
fn eviction_drops_caches_of_removed_systems() {
    let dir = TempDir::new().unwrap();
    let (kept, removed) = (stored(1), stored(2));
    let store = store(&dir);
    SystemRepository::put(&store, &kept).unwrap();
    SystemRepository::put(&store, &removed).unwrap();
    TimelineCache::put(&store, kept.id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    TimelineCache::put(&store, removed.id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    // A system is removed by deleting its directory by hand.
    fs::remove_dir_all(dir.path().join("systems").join(removed.id.to_string())).unwrap();
    let gone = store.evict(engines(ENGINE)).unwrap();
    assert_eq!(
        gone,
        vec![CacheKey::Timelines {
            system: removed.id,
            engine: ENGINE
        }]
    );
    assert_eq!(
        TimelineCache::get(&store, kept.id, ENGINE).unwrap(),
        Some(vec![planet_timeline(ENGINE)])
    );
    assert!(
        !dir.path()
            .join("cache/1")
            .join(removed.id.to_string())
            .exists()
    );
}

fn designation() -> Designation {
    Designation::planet(SystemNumber::new(10_001).unwrap(), 1).unwrap()
}

fn world_key(system: SystemId, world: WorldEngine) -> WorldKey {
    WorldKey {
        system,
        body: designation(),
        keyframe: 0,
        grid: 1,
        engine: ENGINE,
        world,
    }
}

#[test]
fn old_world_names_are_evicted() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    let slug = dir
        .path()
        .join("cache/1")
        .join(system.id.to_string())
        .join("worlds")
        .join(designation().to_string().replace(' ', "-"));
    fs::create_dir_all(&slug).unwrap();
    // `0-8.world` is the unversioned layout of origin/main, before the
    // world engine version joined the file name.
    let old = slug.join("0-8.world");
    fs::write(&old, b"MGWORLD1").unwrap();
    let old_key = format!(
        "1/{}/worlds/{}/0-8.world",
        system.id,
        designation().to_string().replace(' ', "-")
    );
    let ledger = dir.path().join("cache/uses.json");
    fs::write(&ledger, format!(r#"{{"tick":3,"uses":{{"{old_key}":3}}}}"#)).unwrap();
    // A directory the sweep did not empty is left alone.
    let untouched = dir
        .path()
        .join("cache/1")
        .join(system.id.to_string())
        .join("worlds/untouched");
    fs::create_dir_all(&untouched).unwrap();
    assert!(
        WorldCache::get(
            &store,
            &WorldKey {
                grid: 8,
                ..world_key(system.id, WorldEngine(1))
            }
        )
        .unwrap()
        .is_none()
    );
    store.evict(engines(ENGINE)).unwrap();
    assert!(!old.exists());
    assert!(!slug.exists(), "the directory it emptied goes");
    assert!(untouched.exists(), "a directory it did not touch stays");
    assert!(!fs::read_to_string(&ledger).unwrap().contains(&old_key));
}

#[test]
fn a_system_under_another_id_is_refused() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let (a, b) = (stored(7), stored_id(8));
    SystemRepository::put(&store, &a).unwrap();
    // A copied `inputs.json`: the directory of `b` holds the system of `a`.
    let target = dir.path().join("systems").join(b.to_string());
    fs::create_dir_all(&target).unwrap();
    fs::copy(
        dir.path()
            .join("systems")
            .join(a.id.to_string())
            .join("inputs.json"),
        target.join("inputs.json"),
    )
    .unwrap();
    let error = SystemRepository::get(&store, b).unwrap_err();
    assert!(matches!(error, StoreError::IdMismatch { .. }), "{error}");
    assert!(error.to_string().starts_with("adapters.store.id-mismatch"));
}

#[test]
fn unparseable_cache_files_are_evicted() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    let cache = dir.path().join("cache");
    let entry = cache.join("1").join(system.id.to_string());
    let write = |path: std::path::PathBuf| {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"x").unwrap();
        path
    };
    let junk = [
        write(cache.join("abc/timelines.json")),
        write(cache.join("1/not-an-id/timelines.json")),
        write(entry.join("stray.txt")),
        write(entry.join("worlds/not-a-body/0-8-w1.world")),
        write(cache.join("stray.json")),
    ];
    // A write in progress and the valid entry stay.
    let writing = write(cache.join("abc/x.json.4242-0.tmp"));
    store.evict(engines(ENGINE)).unwrap();
    for path in &junk {
        assert!(!path.exists(), "{}", path.display());
    }
    assert!(!cache.join("1/not-an-id").exists(), "its directory goes");
    assert!(writing.exists());
    assert!(cache.join("uses.json").exists());
    assert!(
        TimelineCache::get(&store, system.id, ENGINE)
            .unwrap()
            .is_some()
    );
}

#[cfg(unix)]
#[test]
fn a_failing_eviction_keeps_what_it_removed() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    // Two cached timelines of systems that are not stored: orphans.
    let (a, b) = (stored_id(1), stored_id(2));
    let (first, second) = if a < b { (a, b) } else { (b, a) };
    TimelineCache::put(&store, first, ENGINE, &[]).unwrap();
    TimelineCache::put(&store, second, ENGINE, &[]).unwrap();
    // The second one cannot be removed.
    let locked = dir.path().join("cache/1").join(second.to_string());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let eviction = store.try_evict(engines(ENGINE));
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(eviction.error, Some(StoreError::Io(_))));
    assert_eq!(
        eviction.removed,
        vec![CacheKey::Timelines {
            system: first,
            engine: ENGINE
        }]
    );
    let ledger = fs::read_to_string(dir.path().join("cache/uses.json")).unwrap();
    assert!(!ledger.contains(&first.to_string()), "{ledger}");
    assert!(ledger.contains(&second.to_string()), "{ledger}");
}

#[test]
fn non_canonical_cache_names_are_unknown_and_evicted() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, ENGINE, &[]).unwrap();
    let cache = dir.path().join("cache");
    let id = system.id.to_string();
    let junk = [
        cache.join("05").join(&id).join("timelines.json"),
        cache.join("+5").join(&id).join("timelines.json"),
        cache
            .join("1")
            .join(&id)
            .join("worlds")
            .join(designation().to_string().replace(' ', "-"))
            .join("01-8-w1.world"),
    ];
    for path in &junk {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }
    let gone = store.evict(engines(ENGINE)).unwrap();
    assert!(gone.is_empty(), "no key for a file it did not know");
    for path in &junk {
        assert!(!path.exists(), "{}", path.display());
    }
}

#[cfg(unix)]
#[test]
fn eviction_never_follows_a_symlink_out_of_the_cache() {
    use std::os::unix::fs::symlink;
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    let inputs = dir
        .path()
        .join("systems")
        .join(system.id.to_string())
        .join("inputs.json");
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("keep.txt"), b"x").unwrap();
    TimelineCache::put(&store, system.id, ENGINE, &[]).unwrap();
    let cache = dir.path().join("cache");
    symlink(&inputs, cache.join("link-to-file")).unwrap();
    symlink(&outside, cache.join("link-to-dir")).unwrap();
    store.evict(engines(ENGINE)).unwrap();
    assert!(inputs.exists());
    assert!(outside.join("keep.txt").exists());
}

#[test]
fn a_foreign_cache_directory_is_never_swept_or_written() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let cache = dir.path().join("cache");
    fs::create_dir_all(&cache).unwrap();
    let mine = cache.join("notes.txt");
    fs::write(&mine, b"the user's own file").unwrap();
    let error = store.evict(engines(ENGINE)).unwrap_err();
    assert!(matches!(&error, StoreError::ForeignCache(path) if *path == cache));
    let error = TimelineCache::put(&store, stored_id(7), ENGINE, &[]).unwrap_err();
    assert!(matches!(error, StoreError::ForeignCache(_)));
    assert!(mine.exists());
    assert!(!cache.join("CACHEDIR.TAG").exists());
}

#[test]
fn another_tools_cache_tag_is_not_the_stores() {
    let dir = TempDir::new().unwrap();
    let cache = dir.path().join("cache");
    fs::create_dir_all(&cache).unwrap();
    // Cargo, borg or ccache write the same file name with their own text.
    fs::write(
        cache.join("CACHEDIR.TAG"),
        b"Signature: 8a477f597d28d172789f06886806bc55\n# cargo\n",
    )
    .unwrap();
    fs::write(cache.join("build.log"), b"theirs").unwrap();
    let error = store(&dir).evict(engines(ENGINE)).unwrap_err();
    assert!(matches!(error, StoreError::ForeignCache(_)));
    assert!(cache.join("build.log").exists());
}

#[test]
fn an_eviction_without_a_cache_creates_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().join("root");
    let store = FsStore::new(root.clone(), u64::MAX);
    assert!(store.evict(engines(ENGINE)).unwrap().is_empty());
    assert!(!root.exists());
}

#[test]
fn a_store_made_before_the_marker_is_adopted() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let system = stored(7);
    SystemRepository::put(&store, &system).unwrap();
    TimelineCache::put(&store, system.id, ENGINE, &[planet_timeline(ENGINE)]).unwrap();
    let marker = dir.path().join("cache/CACHEDIR.TAG");
    assert!(marker.is_file(), "the first write marks the cache");
    fs::remove_file(&marker).unwrap();
    // The ledger shows the cache is the store's: it is claimed, not refused.
    assert!(store.evict(engines(ENGINE)).unwrap().is_empty());
    assert!(
        fs::read_to_string(&marker)
            .unwrap()
            .starts_with("Signature: ")
    );
    assert!(
        TimelineCache::get(&store, system.id, ENGINE)
            .unwrap()
            .is_some()
    );
}

/// A valid planet timeline of `engine` (#1178).
fn planet_timeline(engine: EngineVersion) -> Timeline {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let keyframe = Keyframe::new(Gyr(4.57), BodyState::Planet(state), &trace).unwrap();
    Timeline::new(
        "MGS 12345 b".parse().unwrap(),
        Seed::new(7),
        engine,
        Gyr(4.57),
        vec![keyframe],
    )
    .unwrap()
}

#[test]
fn a_cached_timeline_must_hold_the_contract_and_its_engine() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let id = stored(7).id;
    let valid = planet_timeline(ENGINE);
    TimelineCache::put(&store, id, ENGINE, std::slice::from_ref(&valid)).unwrap();
    assert_eq!(
        TimelineCache::get(&store, id, ENGINE).unwrap(),
        Some(vec![valid.clone()])
    );

    // Another engine's timeline under this engine's name.
    TimelineCache::put(&store, id, ENGINE, &[planet_timeline(EngineVersion(2))]).unwrap();
    assert_eq!(TimelineCache::get(&store, id, ENGINE).unwrap(), None);

    // An empty list: a system always has its star.
    TimelineCache::put(&store, id, ENGINE, &[]).unwrap();
    assert_eq!(TimelineCache::get(&store, id, ENGINE).unwrap(), None);

    // Valid JSON that breaks the contract: the present outside the keyframes.
    let mut broken = valid;
    broken.present = Gyr(9.0);
    assert!(broken.validate().is_err());
    TimelineCache::put(&store, id, ENGINE, &[broken]).unwrap();
    // A rejected list is not a use: it must not look recent to eviction.
    let uses = fs::read(dir.path().join("cache/uses.json")).unwrap();
    assert_eq!(TimelineCache::get(&store, id, ENGINE).unwrap(), None);
    assert_eq!(fs::read(dir.path().join("cache/uses.json")).unwrap(), uses);
}

fn a_keyframe() -> Keyframe {
    planet_timeline(ENGINE).keyframes[0].clone()
}

fn keyframe_key(keyframe: &Keyframe, engine: EngineVersion) -> KeyframeKey {
    KeyframeKey {
        system: stored_id(7),
        body: "MGS 12345 b".parse().unwrap(),
        date: keyframe.date().0.to_bits(),
        engine,
    }
}

fn keyframe_path(dir: &TempDir, key: &KeyframeKey) -> std::path::PathBuf {
    dir.path()
        .join(format!(
            "cache/{}/{}/keyframes/MGS-12345-b",
            key.engine.0, key.system
        ))
        .join(format!("{:016x}.json", key.date))
}

#[test]
fn a_keyframe_is_read_back() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let keyframe = a_keyframe();
    let key = keyframe_key(&keyframe, ENGINE);
    assert_eq!(KeyframeCache::get(&store, &key).unwrap(), None);
    KeyframeCache::put(&store, &key, &keyframe).unwrap();
    assert!(keyframe_path(&dir, &key).is_file());
    assert_eq!(KeyframeCache::get(&store, &key).unwrap(), Some(keyframe));
}

#[test]
fn a_keyframe_of_another_engine_is_a_miss() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let keyframe = a_keyframe();
    KeyframeCache::put(&store, &keyframe_key(&keyframe, ENGINE), &keyframe).unwrap();
    let other = keyframe_key(&keyframe, EngineVersion(2));
    assert_eq!(KeyframeCache::get(&store, &other).unwrap(), None);
}

#[test]
fn a_damaged_keyframe_file_is_a_miss() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let keyframe = a_keyframe();
    let key = keyframe_key(&keyframe, ENGINE);
    let path = keyframe_path(&dir, &key);
    KeyframeCache::put(&store, &key, &keyframe).unwrap();
    let good = fs::read(&path).unwrap();

    // Truncated bytes.
    fs::write(&path, &good[..good.len() / 2]).unwrap();
    assert_eq!(KeyframeCache::get(&store, &key).unwrap(), None);

    // A valid keyframe of another date than its name.
    let mut other = serde_json::from_slice::<serde_json::Value>(&good).unwrap();
    other["date"] = serde_json::json!(1.0);
    fs::write(&path, serde_json::to_vec(&other).unwrap()).unwrap();
    assert_eq!(KeyframeCache::get(&store, &key).unwrap(), None);

    // A keyframe that fails `validate`: a state id missing from the graph.
    let mut broken = serde_json::from_slice::<serde_json::Value>(&good).unwrap();
    broken["causes"] = serde_json::json!({ "nodes": [] });
    let text = serde_json::to_vec(&broken).unwrap();
    let parsed = serde_json::from_slice::<Keyframe>(&text).expect("the shape still parses");
    assert!(parsed.validate().is_err());
    fs::write(&path, text).unwrap();
    assert_eq!(KeyframeCache::get(&store, &key).unwrap(), None);

    // A put replaces the damage.
    KeyframeCache::put(&store, &key, &keyframe).unwrap();
    assert_eq!(
        KeyframeCache::get(&store, &key).unwrap(),
        Some(keyframe.clone())
    );

    // A put under another date's key is refused.
    let wrong = KeyframeKey { date: 0, ..key };
    assert!(matches!(
        KeyframeCache::put(&store, &wrong, &keyframe),
        Err(StoreError::KeyMismatch)
    ));
}

#[test]
fn evict_removes_keyframes_of_another_engine() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    SystemRepository::put(&store, &stored(7)).unwrap();
    let keyframe = a_keyframe();
    let (old, current) = (
        keyframe_key(&keyframe, ENGINE),
        keyframe_key(&keyframe, EngineVersion(2)),
    );
    KeyframeCache::put(&store, &old, &keyframe).unwrap();
    KeyframeCache::put(&store, &current, &keyframe).unwrap();
    let gone = store.evict(engines(EngineVersion(2))).unwrap();
    assert_eq!(gone, vec![CacheKey::Keyframe(old.clone())]);
    assert!(!keyframe_path(&dir, &old).exists());
    assert!(keyframe_path(&dir, &current).is_file());
    assert_eq!(
        KeyframeCache::get(&store, &current).unwrap(),
        Some(keyframe)
    );
}

#[test]
fn eviction_drops_least_recently_used_keyframes_and_those_of_removed_systems() {
    let dir = TempDir::new().unwrap();
    let keyframe = a_keyframe();
    let key = keyframe_key(&keyframe, ENGINE);
    let size = serde_json::to_vec(&keyframe).unwrap().len() as u64;
    let other = KeyframeKey {
        date: 1,
        ..key.clone()
    };
    // A second entry, written by hand (its date does not matter to eviction).
    let store = FsStore::new(dir.path().to_path_buf(), size);
    SystemRepository::put(&store, &stored(7)).unwrap();
    KeyframeCache::put(&store, &key, &keyframe).unwrap();
    fs::write(
        keyframe_path(&dir, &other),
        serde_json::to_vec(&keyframe).unwrap(),
    )
    .unwrap();
    // `key` was used last: the other one goes.
    KeyframeCache::get(&store, &key).unwrap();
    let gone = store.evict(engines(ENGINE)).unwrap();
    assert_eq!(gone, vec![CacheKey::Keyframe(other)]);
    assert!(keyframe_path(&dir, &key).is_file());

    // The system's inputs are removed: its keyframes go.
    fs::remove_dir_all(dir.path().join("systems")).unwrap();
    let gone = store.evict(engines(ENGINE)).unwrap();
    assert_eq!(gone, vec![CacheKey::Keyframe(key.clone())]);
    assert!(!dir.path().join("cache/1").exists());
}
