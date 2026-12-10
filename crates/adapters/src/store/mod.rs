//! The filesystem store: the systems (the only truth) and the cache of
//! their timelines, laid out as
//!
//! ```text
//! <root>/systems/<id>/inputs.json
//! <root>/cache/<engine>/<id>/timelines.json
//! <root>/cache/<engine>/<id>/worlds/<slug>/<keyframe>-<grid>-w<world>.world
//! <root>/cache/uses.json
//! ```
//!
//! Every write is staged in `<file>.<pid>-<n>.tmp`, synced, renamed,
//! then its directory is synced, so a reader never sees half a file and
//! two writers never share a staging file. (There is no lock: two writers of the same
//! file race to the rename, and the last one wins.) Eviction removes a
//! staging file only once it is ten minutes old, so it takes another
//! process's write in progress only if that write stalls longer, and a
//! file or directory another run removed meanwhile is skipped. A cache file that cannot be read or parsed is a
//! miss, never an error: the cache is regenerated from the inputs.

pub(crate) mod paths;
mod uses;

use std::fmt;
use std::fs;
use std::io;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use catalogue::{
    CacheEntry, CacheKey, CatalogueError, Engines, StoredSystem, SystemId, SystemRepository,
    TimelineCache, WorldCache, WorldKey,
};
use timeline::{EngineVersion, Timeline};

use crate::world_codec::{self, CodecError};

use uses::Uses;

/// What the store can fail on.
#[derive(Debug)]
pub enum StoreError {
    /// A file or directory could not be read or written.
    Io(io::Error),
    /// A stored system is not valid JSON of the expected shape.
    Json(serde_json::Error),
    /// The catalogue refused what was stored.
    Catalogue(CatalogueError),
    /// A world could not be encoded (decoding failures are misses).
    Codec(CodecError),
    /// A world was put under a key that does not describe it.
    KeyMismatch,
    /// The system stored under a directory has another id than the
    /// directory's (a copied or hand-edited `inputs.json`).
    IdMismatch {
        directory: SystemId,
        stored: SystemId,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io(error) => write!(f, "adapters.store.io: {error}"),
            StoreError::Json(error) => write!(f, "adapters.store.json: {error}"),
            StoreError::Catalogue(error) => write!(f, "{error}"),
            StoreError::Codec(error) => write!(f, "{error}"),
            StoreError::KeyMismatch => write!(f, "adapters.store.key-mismatch"),
            StoreError::IdMismatch { directory, stored } => write!(
                f,
                "adapters.store.id-mismatch: directory={directory}, stored={stored}"
            ),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> StoreError {
        StoreError::Io(error)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(error: serde_json::Error) -> StoreError {
        StoreError::Json(error)
    }
}

impl From<CatalogueError> for StoreError {
    fn from(error: CatalogueError) -> StoreError {
        StoreError::Catalogue(error)
    }
}

/// The store on a directory, with the byte budget of its caches.
#[derive(Clone, Debug)]
pub struct FsStore {
    root: PathBuf,
    budget: u64,
}

/// The counter that makes each staging name unique within the process.
static STAGING: AtomicU64 = AtomicU64::new(0);

/// Age past which a staging file is a leftover of an interrupted write:
/// a write lasts seconds, so a younger one may belong to another process
/// writing to the same store and is left alone.
const STALE_STAGING: Duration = Duration::from_secs(600);

/// Whether `path` is a staging file (`*.tmp`).
fn is_staging(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "tmp")
}

/// Syncs the directory `dir`, so a rename in it survives a crash. Unix
/// only (Windows cannot open a directory); a file system that cannot sync
/// a directory (`EINVAL`, `ENOTSUP`) is skipped, a real I/O error is not.
fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    match fs::File::open(dir).and_then(|handle| handle.sync_all()) {
        Err(error)
            if !matches!(
                error.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            return Err(error);
        }
        _ => {}
    }
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

/// Writes `bytes` to `path` through `<path>.<pid>-<n>.tmp`: the staging
/// file is synced to disk, renamed over `path`, then the parent
/// directory is synced so the rename itself survives a crash.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut staging = path.as_os_str().to_owned();
    staging.push(format!(
        ".{}-{}.tmp",
        std::process::id(),
        STAGING.fetch_add(1, Ordering::Relaxed)
    ));
    let staging = PathBuf::from(staging);
    let written = (|| {
        let mut file = fs::File::create(&staging)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&staging, path)?;
        path.parent().map_or(Ok(()), sync_dir)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&staging);
    }
    written
}

/// Reads `path`, `None` when it does not exist.
fn read_optional(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The subdirectories of `dir` with their names; empty when `dir` is missing.
fn subdirs(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && let Ok(name) = entry.file_name().into_string()
        {
            found.push((name, entry.path()));
        }
    }
    found.sort();
    Ok(found)
}

/// The entries of `dir`, none when another process removed it meanwhile.
fn read_dir_or_empty(dir: &Path) -> io::Result<Vec<fs::DirEntry>> {
    match fs::read_dir(dir) {
        Ok(entries) => entries.collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Deletes the files under `<dir>/<engine>/<id>/worlds/<slug>/` whose
/// name is not a world file of the current form: a cache entry of an
/// older layout, never a valid one. Staging files (`*.tmp`) are left to
/// [`remove_temporaries`]. Their keys leave the ledger, and the
/// directories the sweep emptied go too (never one it did not touch).
/// Returns whether the ledger changed.
fn remove_unparseable_worlds(dir: &Path, uses: &mut Uses) -> io::Result<bool> {
    let mut changed = false;
    for (engine_name, engine_dir) in subdirs(dir)? {
        for (id_name, id_dir) in subdirs(&engine_dir)? {
            let worlds = id_dir.join("worlds");
            for (slug_name, slug_dir) in subdirs(&worlds)? {
                let mut removed = false;
                for file in read_dir_or_empty(&slug_dir)? {
                    let name = file.file_name();
                    let current = name
                        .to_str()
                        .is_some_and(|name| paths::parse_world_name(name).is_some());
                    if !current && !is_staging(&file.path()) && file.file_type()?.is_file() {
                        match fs::remove_file(file.path()) {
                            Ok(()) => {}
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                            Err(error) => return Err(error),
                        }
                        removed = true;
                        if let Some(name) = name.to_str() {
                            let key = format!("{engine_name}/{id_name}/worlds/{slug_name}/{name}");
                            changed |= uses.uses.remove(&key).is_some();
                        }
                    }
                }
                if removed {
                    // Each `remove_dir` only succeeds on an empty directory.
                    let _ = fs::remove_dir(&slug_dir);
                    let _ = fs::remove_dir(&worlds);
                    let _ = fs::remove_dir(&id_dir);
                    let _ = fs::remove_dir(&engine_dir);
                }
            }
        }
    }
    Ok(changed)
}

/// Deletes the `*.tmp` files under `dir` last modified more than
/// [`STALE_STAGING`] ago: staging files of a write that was interrupted,
/// never valid entries. A younger one may be another process's write in
/// progress, so it stays.
fn remove_temporaries(dir: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            remove_temporaries(&path)?;
        } else if is_staging(&path) && stale(&entry)? {
            match fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}

/// Whether `entry` was last modified more than [`STALE_STAGING`] ago;
/// `false` when it is already gone.
#[expect(
    clippy::disallowed_methods,
    reason = "the clock only decides when a staging file is swept, never an output"
)]
fn stale(entry: &fs::DirEntry) -> io::Result<bool> {
    let modified = match entry.metadata() {
        Ok(metadata) => metadata.modified()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    // A time ahead of the clock is a fresh file.
    Ok(SystemTime::now()
        .duration_since(modified)
        .is_ok_and(|age| age > STALE_STAGING))
}

impl FsStore {
    /// A store rooted at `root`, whose caches may hold `budget` bytes.
    pub fn new(root: PathBuf, budget: u64) -> FsStore {
        FsStore { root, budget }
    }

    /// The ledger; a missing or corrupt one starts afresh (a use is only
    /// a hint for eviction).
    fn load_uses(&self) -> Uses {
        read_optional(&paths::uses_file(&self.root))
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn save_uses(&self, uses: &Uses) -> Result<(), StoreError> {
        let bytes = serde_json::to_vec(uses)?;
        write_atomic(&paths::uses_file(&self.root), &bytes)?;
        Ok(())
    }

    fn touch(&self, key: String) -> Result<(), StoreError> {
        let mut uses = self.load_uses();
        uses.touch(key);
        self.save_uses(&uses)
    }

    /// The cache entries on disk, with their sizes and last use.
    fn entries(&self, uses: &Uses) -> Result<Vec<CacheEntry>, StoreError> {
        let mut entries = Vec::new();
        for (engine_name, engine_dir) in subdirs(&paths::cache_dir(&self.root))? {
            let Ok(engine) = engine_name.parse::<u32>().map(EngineVersion) else {
                continue;
            };
            for (id_name, id_dir) in subdirs(&engine_dir)? {
                let Ok(system) = id_name.parse::<SystemId>() else {
                    continue;
                };
                let file = id_dir.join("timelines.json");
                if let Ok(meta) = fs::metadata(&file) {
                    let key = paths::timelines_use_key(engine, system);
                    entries.push(CacheEntry {
                        key: CacheKey::Timelines { system, engine },
                        bytes: meta.len(),
                        last_use: uses.last(&key),
                    });
                }
                for (slug, slug_dir) in subdirs(&id_dir.join("worlds"))? {
                    let Some(body) = paths::parse_body_slug(&slug) else {
                        continue;
                    };
                    for file in read_dir_or_empty(&slug_dir)? {
                        let Some((keyframe, grid, world)) =
                            file.file_name().to_str().and_then(paths::parse_world_name)
                        else {
                            continue;
                        };
                        let key = WorldKey {
                            system,
                            body,
                            keyframe,
                            grid,
                            engine,
                            world: EngineVersion(world),
                        };
                        // A world another run evicted meanwhile is no entry.
                        let bytes = match file.metadata() {
                            Ok(meta) => meta.len(),
                            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                            Err(error) => return Err(error.into()),
                        };
                        entries.push(CacheEntry {
                            bytes,
                            last_use: uses.last(&paths::world_use_key(&key)),
                            key: CacheKey::World(key),
                        });
                    }
                }
            }
        }
        Ok(entries)
    }

    /// Deletes one cache entry, forgets its use, and removes the
    /// directories it leaves empty.
    fn remove_entry(&self, key: &CacheKey, uses: &mut Uses) -> Result<(), StoreError> {
        let (file, use_key, system, engine) = match key {
            CacheKey::Timelines { system, engine } => (
                paths::timelines_file(&self.root, *engine, *system),
                paths::timelines_use_key(*engine, *system),
                *system,
                *engine,
            ),
            CacheKey::World(world) => (
                paths::world_file(&self.root, world),
                paths::world_use_key(world),
                world.system,
                world.engine,
            ),
        };
        match fs::remove_file(&file) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        uses.uses.remove(&use_key);
        // Each `remove_dir` only succeeds on an empty directory: that is
        // the point.
        if let CacheKey::World(world) = key {
            let worlds = paths::worlds_dir(&self.root, engine, system);
            let _ = fs::remove_dir(worlds.join(paths::body_slug(&world.body)));
            let _ = fs::remove_dir(worlds);
        }
        let dir = paths::entry_dir(&self.root, engine, system);
        let _ = fs::remove_dir(&dir);
        if let Some(engine_dir) = dir.parent() {
            let _ = fs::remove_dir(engine_dir);
        }
        Ok(())
    }

    /// Deletes the cache entries of the systems that are no longer
    /// stored, then those that the policy picks for the engine versions
    /// `current` and this store's budget, and the directories they leave
    /// empty. Also deletes the world files whose name is not of the
    /// current form (a cache entry of an older layout), which are not
    /// returned. Returns the keys it removed: the orphans first, then the
    /// policy's picks in policy order.
    pub fn evict(&self, current: Engines) -> Result<Vec<CacheKey>, StoreError> {
        let mut uses = self.load_uses();
        remove_temporaries(&paths::cache_dir(&self.root))?;
        let swept = remove_unparseable_worlds(&paths::cache_dir(&self.root), &mut uses)?;
        let (orphans, entries): (Vec<_>, Vec<_>) = self
            .entries(&uses)?
            .into_iter()
            .partition(|entry| !paths::inputs_file(&self.root, system_of(&entry.key)).exists());
        let mut gone: Vec<CacheKey> = orphans.into_iter().map(|entry| entry.key).collect();
        gone.sort();
        gone.extend(catalogue::evict(&entries, current, self.budget));
        for key in &gone {
            self.remove_entry(key, &mut uses)?;
        }
        if swept || !gone.is_empty() {
            self.save_uses(&uses)?;
        }
        Ok(gone)
    }
}

/// Whether `world` is the one `key` names.
fn world_matches(key: &WorldKey, world: &world::World) -> bool {
    world.body() == &key.body
        && world.keyframe() == key.keyframe
        && world.grid().n() == key.grid
        && world.engine() == key.engine
        && world.world_engine() == key.world
}

/// The system a cache entry belongs to.
fn system_of(key: &CacheKey) -> SystemId {
    match key {
        CacheKey::Timelines { system, .. } => *system,
        CacheKey::World(key) => key.system,
    }
}

impl SystemRepository for FsStore {
    type Error = StoreError;

    fn put(&self, system: &StoredSystem) -> Result<(), StoreError> {
        let bytes = serde_json::to_vec_pretty(system)?;
        write_atomic(&paths::inputs_file(&self.root, system.id), &bytes)?;
        Ok(())
    }

    fn get(&self, id: SystemId) -> Result<Option<StoredSystem>, StoreError> {
        let Some(bytes) = read_optional(&paths::inputs_file(&self.root, id))? else {
            return Ok(None);
        };
        let system: StoredSystem = serde_json::from_slice(&bytes)?;
        system.check_schema()?;
        if system.id != id {
            return Err(StoreError::IdMismatch {
                directory: id,
                stored: system.id,
            });
        }
        Ok(Some(system))
    }
}

impl TimelineCache for FsStore {
    type Error = StoreError;

    fn get(
        &self,
        system: SystemId,
        engine: EngineVersion,
    ) -> Result<Option<Vec<Timeline>>, StoreError> {
        let file = paths::timelines_file(&self.root, engine, system);
        let timelines = read_optional(&file)
            .ok()
            .flatten()
            .and_then(|bytes| serde_json::from_slice::<Vec<Timeline>>(&bytes).ok());
        if timelines.is_some() {
            // A lost tick only makes the entry look older.
            let _ = self.touch(paths::timelines_use_key(engine, system));
        }
        Ok(timelines)
    }

    fn put(
        &self,
        system: SystemId,
        engine: EngineVersion,
        timelines: &[Timeline],
    ) -> Result<(), StoreError> {
        let bytes = serde_json::to_vec(timelines)?;
        write_atomic(&paths::timelines_file(&self.root, engine, system), &bytes)?;
        self.touch(paths::timelines_use_key(engine, system))
    }
}

impl WorldCache for FsStore {
    /// A world and the notes [`world::build`] returned with it.
    type World = (world::World, Vec<String>);
    type Error = StoreError;

    fn get(&self, key: &WorldKey) -> Result<Option<Self::World>, StoreError> {
        let world = read_optional(&paths::world_file(&self.root, key))
            .ok()
            .flatten()
            .and_then(|bytes| world_codec::decode(&bytes).ok())
            // A file that holds another world than its name says is a miss.
            .filter(|(world, _)| world_matches(key, world));
        if world.is_some() {
            // A lost tick only makes the entry look older.
            let _ = self.touch(paths::world_use_key(key));
        }
        Ok(world)
    }

    fn put(&self, key: &WorldKey, (world, notes): &Self::World) -> Result<(), StoreError> {
        if !world_matches(key, world) {
            return Err(StoreError::KeyMismatch);
        }
        if world.grid().n() > world::MAX_N {
            return Err(StoreError::Codec(CodecError::Invalid(
                "grid-size".to_string(),
            )));
        }
        write_atomic(
            &paths::world_file(&self.root, key),
            &world_codec::encode(world, notes),
        )?;
        self.touch(paths::world_use_key(key))
    }
}
