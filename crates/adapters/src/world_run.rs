//! The world use case: stored inputs to a cached world and its export.
//!
//! [`run_at`] (exported as `run_world`) resolves the system, takes its timelines from the cache or
//! from an injected producer (so it is tested without running the system
//! engine), builds the world with [`world::build`] or reads it from the
//! cache, stores what the caller asked to store, exports the world file
//! and the PNG, then evicts the caches. It prints nothing and knows no
//! command line: the CLI wires it and shows the [`WorldRun`] it returns.

use std::fmt;
use std::path::{Component, Path, PathBuf};

use catalogue::{
    CacheKey, Engines, KeyframeCache, KeyframeKey, StoredSystem, SystemId, SystemRepository,
    TimelineCache, WorldCache, WorldKey,
};
use science::units::{Gyr, Metre};
use system::{ENGINE_VERSION, Inputs, SystemError};
use timeline::{BodyState, Code, Designation, Keyframe, SystemNumber, Timeline};
use world::relief::HEIGHT;
use world::wind::ZONAL;
use world::{BuildError, FieldId, Grid, World};

use crate::{
    BiomeStyle, CodecError, ExportError, Exported, FsStore, Ramp, StoreError, decode, encode,
    export, ramp_for, render_notes,
};

/// `path` made absolute, with its longest existing ancestor canonicalised
/// (symlinks resolved) and the rest, which may not exist yet, folded
/// lexically: its `..` and `.` name directories the export creates, so
/// `new/../cache` reaches `cache` once written.
fn resolved(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for ancestor in absolute.ancestors() {
        if let Ok(mut real) = ancestor.canonicalize() {
            for part in absolute
                .strip_prefix(ancestor)
                .unwrap_or(Path::new(""))
                .components()
            {
                match part {
                    Component::ParentDir => {
                        real.pop();
                    }
                    Component::CurDir => {}
                    // A part past a `..` may exist (a symlink into the cache).
                    other => {
                        real.push(other);
                        if let Ok(link) = real.canonicalize() {
                            real = link;
                        }
                    }
                }
            }
            return real;
        }
    }
    absolute
}

/// Definition: the widest PNG export, in pixels. A 16384 x 8192 px
/// export peaks at about 1.5 to 2 GiB: the f32 raster (512 MiB), a second
/// one for the sea mask of the sea-ice, snow and vegetation maps (512
/// MiB), the RGB image (384 MiB), the encoder's growing buffer and the
/// PNG; a wider one would allocate until the process aborts. A stated
/// memory limit, no source.
pub const MAX_WIDTH: u32 = 16384;

/// What to build and where to write it.
#[derive(Clone, Debug)]
pub struct WorldRequest {
    /// The body part of the designation: `b`, `c`… for the planets, `b I`,
    /// `b II`… for their moons, `A` for the star. The system number comes
    /// from the drawn system.
    pub body: String,
    /// The cell size; [`world::default_cell`] of the body when `None`.
    pub cell: Option<Metre>,
    /// The field to project; by default `relief.height`, or `wind.zonal`
    /// for a planet without ground.
    pub field: Option<FieldId>,
    /// The PNG width in pixels: even, 2 to [`MAX_WIDTH`], 2048 by default.
    pub width: u32,
    /// How `surface.biome` and `wind.band` are drawn.
    pub biome_style: BiomeStyle,
    /// The directory the world file and the PNG are written to.
    pub out: PathBuf,
    /// Whether the run writes the store: false for a drawn seed, whose
    /// inputs would fill it with systems never asked for again.
    pub store: bool,
}

/// What a run did.
#[derive(Clone, Debug)]
pub struct WorldRun {
    /// The system's id, stored or not.
    pub system: SystemId,
    /// The cache key of the world.
    pub key: WorldKey,
    /// Whether the timelines came from the cache in this run.
    pub timelines_cached: bool,
    /// Whether the world came from the cache in this run.
    pub world_cached: bool,
    /// The cache entries the eviction removed after the export, also those
    /// it removed before an error.
    pub evicted: Vec<CacheKey>,
    /// The error that stopped the eviction, which does not fail the run.
    pub eviction_error: Option<String>,
    /// The files written.
    pub exported: Exported,
    /// The field the PNG shows.
    pub field: FieldId,
    /// The ramp the PNG was coloured with.
    pub ramp: Ramp,
    /// Codes of non-fatal outcomes: `world.climate.no-zonal-profile` when
    /// the keyframe has no zonal climate, and
    /// `world.climate.temperature-out-of-range: cell=…, kelvin=…` when a
    /// temperature leaves the stored range (no temperature field is
    /// stored); `world.climate.no-water-cycle` when the keyframe has no
    /// water cycle and `world.climate.precipitation-clamped: cells=…` when
    /// precipitation was clamped to the stored range. Empty otherwise.
    /// A cache hit reads them back from the world's cache entry, where the
    /// build that made the world stored them.
    pub notes: Vec<String>,
}

/// A body whose timeline has no keyframe at its present; shows
/// `adapters.no-present-keyframe`. Shared by the world use case and the
/// cross-section export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresentError(pub Designation);

impl fmt::Display for PresentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "adapters.no-present-keyframe: body={}", self.0)
    }
}

impl std::error::Error for PresentError {}

/// A request the use case refuses; each variant shows its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldRefusal {
    /// The PNG width is odd, zero or above [`MAX_WIDTH`].
    Width(u32),
    /// `out` lies under the store's `cache/`, which eviction empties.
    OutInCache(PathBuf),
    /// The body text is not a designation's body part (`b`, `b I`…, `A`).
    InvalidBody(String),
    /// The system has no such body; carries the designation asked for,
    /// with the drawn system's number.
    NoSuchBody(Designation),
    /// The body is a star: only planets have a surface to map.
    NotAPlanet(Designation),
}

impl fmt::Display for WorldRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Width(width) => write!(f, "adapters.world.width: width={width}"),
            Self::OutInCache(out) => {
                write!(f, "adapters.world.out-in-cache: out={out:?}")
            }
            Self::InvalidBody(body) => write!(f, "adapters.world.invalid-body: body={body:?}"),
            Self::NoSuchBody(body) => write!(f, "adapters.world.no-such-body: body={body}"),
            Self::NotAPlanet(body) => write!(f, "adapters.world.not-a-planet: body={body}"),
        }
    }
}

impl std::error::Error for WorldRefusal {}

/// Why [`run_world`](crate::run_world) failed. Each variant shows the
/// code of the error it carries.
#[derive(Debug)]
pub enum WorldRunError {
    /// The request was refused before any work.
    Refused(WorldRefusal),
    /// The body's timeline has no keyframe at its present.
    NoPresentKeyframe(PresentError),
    /// The timeline producer failed.
    Producer(SystemError),
    /// The store could not be read or written.
    Store(StoreError),
    /// The world could not be built.
    Build(BuildError),
    /// The world could not be quantised through the cache codec.
    Codec(CodecError),
    /// The world could not be exported.
    Export(ExportError),
}

impl fmt::Display for WorldRunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(error) => write!(f, "{error}"),
            Self::NoPresentKeyframe(error) => write!(f, "{error}"),
            Self::Producer(error) => write!(f, "{error}"),
            Self::Store(error) => write!(f, "{error}"),
            Self::Build(error) => write!(f, "{error}"),
            Self::Codec(error) => write!(f, "{error}"),
            Self::Export(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for WorldRunError {}

impl From<WorldRefusal> for WorldRunError {
    fn from(error: WorldRefusal) -> Self {
        Self::Refused(error)
    }
}

impl From<StoreError> for WorldRunError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<BuildError> for WorldRunError {
    fn from(error: BuildError) -> Self {
        Self::Build(error)
    }
}

impl From<CodecError> for WorldRunError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

impl From<ExportError> for WorldRunError {
    fn from(error: ExportError) -> Self {
        Self::Export(error)
    }
}

/// Refuses an `out` under the store's `cache/`: eviction deletes what it
/// did not write there.
///
/// # Errors
///
/// [`WorldRefusal::OutInCache`].
pub fn refuse_in_cache(store: &FsStore, out: &Path) -> Result<(), WorldRefusal> {
    let cache = resolved(&store.root().join("cache"));
    if resolved(out).starts_with(&cache) {
        return Err(WorldRefusal::OutInCache(out.to_path_buf()));
    }
    Ok(())
}

/// Builds (or loads) the world of `request.body` at `date` (its present
/// when `None`, #314), then
/// exports it, then evicts the caches: an eviction that fails is reported
/// in [`WorldRun::eviction_error`] and does not fail the run, whose world
/// is already exported. Nothing is written to `request.out` before the world
/// exists. `timelines` is called only on a timeline cache miss; `at`
/// (the body's keyframe at a date, `system::planet_at`) only for a date
/// other than the present whose keyframe is not cached, and its keyframe
/// is cached when `request.store`. The world at a date is built from that
/// keyframe alone, with the body's seed: the same relief draw under the
/// state of that date.
///
/// # Errors
///
/// A [`WorldRefusal`], before the producer runs: a body text that is not
/// a designation's body part, a width that is odd, zero or above
/// [`MAX_WIDTH`], or an `out` under the store's `cache/`. After it, the
/// same type for a body that is missing, is a star or has no keyframe at
/// its present. Otherwise a store, producer (`at`'s too: a moon, a date
/// outside the star's life), build, codec or export failure.
pub fn run_at<E, F>(
    store: &FsStore,
    inputs: &Inputs,
    request: &WorldRequest,
    date: Option<Gyr>,
    timelines: impl FnOnce(&Inputs) -> Result<Vec<Timeline>, E>,
    at: impl FnOnce(&Inputs, Designation, Gyr) -> Result<Keyframe, F>,
) -> Result<WorldRun, WorldRunError>
where
    SystemError: From<E> + From<F>,
{
    // Any valid system number: the body part is checked before the engine
    // runs, the real number is known only once the timelines exist.
    if format!("MGS {} {}", SystemNumber::MIN.get(), request.body)
        .parse::<Designation>()
        .is_err()
    {
        return Err(WorldRefusal::InvalidBody(request.body.clone()).into());
    }
    if request.width == 0 || !request.width.is_multiple_of(2) || request.width > MAX_WIDTH {
        return Err(WorldRefusal::Width(request.width).into());
    }
    refuse_in_cache(store, &request.out)?;
    // A foreign `cache/` is refused before anything is written under the
    // root (#1257).
    if request.store {
        store.claim_cache()?;
    }
    // The stored system's id, or the one these inputs get: a drawn run is
    // not stored but reports it, the id a rerun with its `--seed` keeps.
    let (id, stored) = catalogue::resolve(store, inputs)?;
    let (all, timelines_cached) = match TimelineCache::get(store, id, ENGINE_VERSION)? {
        Some(all) => (all, true),
        None => (
            timelines(inputs).map_err(|e| WorldRunError::Producer(e.into()))?,
            false,
        ),
    };
    // The inputs become stored truth only once the engine has accepted
    // them, and before their cache entry (eviction drops the caches of
    // systems no longer stored).
    if request.store && !stored {
        SystemRepository::put(store, &StoredSystem::new(inputs.clone(), ENGINE_VERSION))?;
    }
    if request.store && !timelines_cached {
        TimelineCache::put(store, id, ENGINE_VERSION, &all)?;
    }
    // A system always has its star; without any timeline the body is
    // missing all the same, said under the lowest number.
    let number = all.first().map_or(SystemNumber::MIN, |t| t.body.system);
    let body: Designation = format!("MGS {} {}", number.get(), request.body)
        .parse()
        .map_err(|_| WorldRefusal::InvalidBody(request.body.clone()))?;
    let timeline = all
        .iter()
        .find(|timeline| timeline.body == body)
        .ok_or(WorldRefusal::NoSuchBody(body))?;
    let (_, present) = timeline
        .present_keyframe()
        .ok_or(WorldRunError::NoPresentKeyframe(PresentError(body)))?;
    let BodyState::Planet(now) = present.state() else {
        return Err(WorldRefusal::NotAPlanet(body).into());
    };
    // The present's keyframe is the timeline's; another date's is computed
    // on demand and cached by body and date, as `body_at` does.
    let asked = match date.filter(|date| date.0.to_bits() != timeline.present.0.to_bits()) {
        None => None,
        Some(date) => {
            let key = KeyframeKey {
                system: id,
                body,
                date: date.0.to_bits(),
                engine: ENGINE_VERSION,
            };
            Some(match KeyframeCache::get(store, &key)? {
                Some(hit) => hit,
                None => {
                    let keyframe =
                        at(inputs, body, date).map_err(|e| WorldRunError::Producer(e.into()))?;
                    if request.store {
                        KeyframeCache::put(store, &key, &keyframe)?;
                    }
                    keyframe
                }
            })
        }
    };
    let BodyState::Planet(state) = asked.as_ref().unwrap_or(present).state() else {
        return Err(WorldRefusal::NotAPlanet(body).into());
    };
    let radius = Metre::from(*state.bulk.radius.value());
    let cell = request.cell.unwrap_or_else(|| world::default_cell(radius));
    let grid = Grid::for_radius(radius, cell);
    let key = WorldKey {
        system: id,
        body,
        date: state.age.value().0.to_bits(),
        grid: grid.n(),
        engine: timeline.engine,
        world: world::ENGINE_VERSION,
    };
    let ((world, notes), world_cached) = match WorldCache::get(store, &key)? {
        Some(cached) => (cached, true),
        None => {
            let (world, notes) =
                world::build(state, now, timeline.seed, grid, key.body, key.engine)?;
            let built = (world, render_notes(&notes));
            if request.store {
                WorldCache::put(store, &key, &built)?;
            }
            // The cache stores the fields quantised: export what a later
            // run will read back, so a hit and a miss write the same bytes.
            (decode(&encode(&built.0, &built.1))?, false)
        }
    };
    let field = request
        .field
        .clone()
        .unwrap_or_else(|| default_field(&world));
    let ramp = ramp_for(&world, &field, request.biome_style);
    let exported = export(
        &request.out,
        &world,
        &notes,
        id,
        &field,
        request.width,
        &ramp,
    )?;
    // After the export, and never fatal: the world is already written,
    // and a cache that cannot be swept only grows until the cause goes.
    // An eviction that fails midway still reports what it removed.
    let eviction = store.try_evict(Engines {
        system: ENGINE_VERSION,
        world: world::ENGINE_VERSION,
    });
    let (evicted, eviction_error) = (eviction.removed, eviction.error.map(|e| e.to_string()));
    Ok(WorldRun {
        system: id,
        key,
        timelines_cached,
        world_cached,
        evicted,
        eviction_error,
        exported,
        field,
        ramp,
        notes,
    })
}

/// The field shown when none is asked: the relief, or the wind of a planet
/// without ground.
fn default_field(world: &World) -> FieldId {
    let height = FieldId(Code::of(HEIGHT));
    match world.field(&height) {
        Some(_) => height,
        None => FieldId(Code::of(ZONAL)),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::path::Path;

    use science::units::{Dex, Gyr, Kelvin, SolarLuminosity, SolarMass, SolarRadius};
    use system::{BodyRequest, INPUTS_SCHEMA, Request};
    use tempfile::TempDir;
    use timeline::fixtures::{earth_like_fixture, leaf};
    use timeline::{ContractError, PlanetClass, Seed, StarPhase, StarState, SystemNumber, Trace};
    use world::cloud::{BLUE, GREEN, RED, TOP};
    use world::fixtures::giant_fixture;
    use world::relief::{self, SEA};
    use world::storm::KIND;
    use world::surface::{self, LIQUID};
    use world::wind::BAND;
    use world::{Field, Storage, Values};

    use super::*;

    const WIDTH: u32 = 64;

    /// [`run_at`] at the body's present.
    fn run<E>(
        store: &FsStore,
        inputs: &Inputs,
        request: &WorldRequest,
        timelines: impl FnOnce(&Inputs) -> Result<Vec<Timeline>, E>,
    ) -> Result<WorldRun, WorldRunError>
    where
        SystemError: From<E>,
    {
        let never = |_: &Inputs, _: Designation, _: Gyr| -> Result<Keyframe, E> {
            unreachable!("no date is asked")
        };
        run_at(store, inputs, request, None, timelines, never)
    }

    fn inputs() -> Inputs {
        Inputs {
            schema: INPUTS_SCHEMA,
            seed: Seed::new(7),
            present: Some(Gyr(4.57)),
            request: Request::Body(BodyRequest {
                host_mass: None,
                metallicity: None,
                archetype: None,
            }),
        }
    }

    fn number() -> SystemNumber {
        SystemNumber::new(10_001).unwrap()
    }

    fn designation(rank: u32) -> Designation {
        Designation::planet(number(), rank).unwrap()
    }

    /// The Sun's nominal values, as in `timeline`'s keyframe tests.
    fn sun(trace: &mut Trace) -> StarState {
        StarState {
            phase: StarPhase::MainSequence,
            mass: leaf(trace, "star.mass", SolarMass(1.0)),
            radius: leaf(trace, "star.radius", SolarRadius(1.0)),
            luminosity: leaf(trace, "star.luminosity", SolarLuminosity(1.0)),
            effective_temperature: leaf(trace, "star.teff", Kelvin(5772.0)),
            metallicity: leaf(trace, "star.metallicity", Dex(0.0)),
            interior: None,
        }
    }

    /// A star timeline followed by the planet of [`timelines`].
    fn star_and_planet() -> Result<Vec<Timeline>, ContractError> {
        let mut trace = Trace::new();
        let state = sun(&mut trace);
        let keyframe = Keyframe::new(Gyr(4.57), BodyState::Star(state), &trace)?;
        let star = Timeline::new(
            Designation::star(number()),
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(4.57),
            vec![keyframe],
        )?;
        let mut all = vec![star];
        all.extend(timelines(false)?);
        Ok(all)
    }

    fn timelines(surfaceless: bool) -> Result<Vec<Timeline>, ContractError> {
        let mut trace = Trace::new();
        let mut state = earth_like_fixture(&mut trace, 4.57);
        if surfaceless {
            state.surface = None;
        }
        let keyframe = Keyframe::new(Gyr(4.57), BodyState::Planet(state), &trace)?;
        Ok(vec![Timeline::new(
            designation(1),
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(4.57),
            vec![keyframe],
        )?])
    }

    fn two_keyframes(present: f64) -> Result<Vec<Timeline>, ContractError> {
        let mut keyframes = Vec::new();
        for age in [4.0, 4.57] {
            let mut trace = Trace::new();
            let state = earth_like_fixture(&mut trace, age);
            keyframes.push(Keyframe::new(Gyr(age), BodyState::Planet(state), &trace)?);
        }
        Ok(vec![Timeline::new(
            designation(1),
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(present),
            keyframes,
        )?])
    }

    fn request(out: &Path, body: &str) -> WorldRequest {
        WorldRequest {
            body: body.to_owned(),
            cell: Some(Metre(2_000_000.0)),
            field: None,
            width: WIDTH,
            biome_style: BiomeStyle::default(),
            out: out.join("out"),
            store: true,
        }
    }

    fn count(dir: &Path) -> usize {
        fs::read_dir(dir).map_or(0, Iterator::count)
    }

    /// #314: a world at a date is keyed by that date, its keyframe comes
    /// from `at` once and from the keyframe cache afterwards, and the
    /// present asked as a date is the present's world.
    #[test]
    fn a_world_at_a_date_is_keyed_by_its_date_and_caches_its_keyframe() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let date = Gyr(3.0);
        let at_date = cached_world_at(&store, &request, &[], date);
        let at_present = cached_world(&store, &request, &[]);
        assert_ne!(at_date, at_present);

        let asked = Cell::new(0);
        let first = run_at(
            &store,
            &inputs(),
            &request,
            Some(date),
            |_| timelines(false),
            |_, body, date| -> Result<_, ContractError> {
                asked.set(asked.get() + 1);
                assert_eq!(body, designation(1));
                Ok(keyframe_at(date))
            },
        )
        .unwrap();
        assert_eq!(first.key, at_date);
        assert!(first.world_cached);
        let name = first.exported.world.file_name().unwrap().to_str().unwrap();
        assert!(
            name.ends_with(&format!("-{:016x}.world", date.0.to_bits())),
            "{name}"
        );

        let cached = |_: &Inputs, _: Designation, _: Gyr| -> Result<Keyframe, ContractError> {
            panic!("the keyframe is cached, or the date is the present")
        };
        let second = run_at(
            &store,
            &inputs(),
            &request,
            Some(date),
            |_| timelines(false),
            cached,
        )
        .unwrap();
        assert_eq!((second.key, asked.get()), (at_date, 1));
        let present = run_at(
            &store,
            &inputs(),
            &request,
            Some(Gyr(4.57)),
            |_| timelines(false),
            cached,
        )
        .unwrap();
        assert_eq!(present.key, at_present);
    }

    /// #314: the world at a date is built from the keyframe `at` gives,
    /// and carries its date.
    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_world_at_a_date_is_built_from_that_date_s_keyframe() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let date = Gyr(3.0);
        let built = run_at(
            &store,
            &inputs(),
            &request,
            Some(date),
            |_| timelines(false),
            |_, _, date| -> Result<_, ContractError> { Ok(keyframe_at(date)) },
        )
        .unwrap();
        assert!(!built.world_cached);
        let stored = WorldCache::get(&store, &built.key).unwrap().unwrap();
        assert_eq!(stored.0.date(), date);
        assert!(stored.0.field(&FieldId(Code::of(HEIGHT))).is_some());
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn first_run_generates_then_second_hits_caches() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let first = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert!(!first.timelines_cached && !first.world_cached);
        assert_eq!(first.system, first.key.system);
        let stored = WorldCache::get(&store, &first.key).unwrap().unwrap();
        assert!(stored.0.field(&FieldId(Code::of(SEA))).is_some());
        let bytes = fs::read(&first.exported.png).unwrap();

        let second = run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("the timelines are cached") },
        )
        .unwrap();
        assert!(second.timelines_cached && second.world_cached);
        assert_eq!(second.key, first.key);
        assert!(fs::read(&second.exported.png).unwrap() == bytes);
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_body_without_a_zonal_climate_keeps_its_relief_and_says_so() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let run = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert_eq!(run.notes, ["world.climate.no-zonal-profile"]);
        let stored = WorldCache::get(&store, &run.key).unwrap().unwrap();
        let codes: Vec<&str> = stored.0.fields().map(|(id, _)| id.0.as_str()).collect();
        assert_eq!(codes, [HEIGHT, SEA, surface::BIOME, LIQUID]);
        // A cache hit says it too.
        let again = self::run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("cached") },
        )
        .unwrap();
        assert!(again.world_cached);
        assert_eq!(again.notes, run.notes);
    }

    /// The planet of [`timelines`] with a zonal climate far past the
    /// stored ranges: 5000 K everywhere (above the 4300 K top) and an
    /// evaporation of 1e-2 kg m⁻² s⁻¹ (about 26 000 mm a month, above the
    /// 9300 mm top), so its build notes both.
    fn hot_and_wet() -> Result<Vec<Timeline>, ContractError> {
        use science::units::{Fraction, KilogramPerSquareMetreSecond, Radian, WattPerSquareMetre};
        use timeline::{
            IceEdge, SEASON_STEPS, SeasonalProfile, ZONAL_BANDS, ZonalClimate, ZonalWater,
        };
        let mut trace = Trace::new();
        let mut state = earth_like_fixture(&mut trace, 4.57);
        let hot = vec![[Kelvin(5000.0); SEASON_STEPS]; ZONAL_BANDS];
        let rows = |k: f64| vec![[KilogramPerSquareMetreSecond(k); SEASON_STEPS]; ZONAL_BANDS];
        let zonal = ZonalClimate {
            ice_edge: leaf(&mut trace, "zonal.ice-edge", IceEdge::None),
            ice_sheet_edge: leaf(&mut trace, "zonal.ice-sheet-edge", IceEdge::None),
            ice_share: leaf(&mut trace, "zonal.ice-share", Fraction::new(0.0).unwrap()),
            profile: leaf(
                &mut trace,
                "zonal.profile",
                SeasonalProfile::new(hot.clone(), hot)?,
            ),
            water: Some(leaf(
                &mut trace,
                "zonal.water",
                ZonalWater::new(
                    rows(1e-2),
                    rows(0.0),
                    vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS],
                    Radian(0.4),
                )?,
            )),
        };
        state.surface.as_mut().expect("a surface").zonal = Some(zonal);
        let keyframe = Keyframe::new(Gyr(4.57), BodyState::Planet(state), &trace)?;
        Ok(vec![Timeline::new(
            designation(1),
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(4.57),
            vec![keyframe],
        )?])
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_cache_hit_gives_the_notes_of_the_miss() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let miss = run(&store, &inputs(), &request, |_| hot_and_wet()).unwrap();
        assert!(!miss.world_cached);
        let prefixes = [
            "world.climate.temperature-out-of-range: cell=",
            "world.climate.precipitation-clamped: cells=",
        ];
        for prefix in prefixes {
            assert!(
                miss.notes.iter().any(|note| note.starts_with(prefix)),
                "{prefix} in {:?}",
                miss.notes
            );
        }
        let hit = self::run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("cached") },
        )
        .unwrap();
        assert!(hit.world_cached);
        assert_eq!(hit.notes, miss.notes);
        // The exported file carries them too, the same bytes as the miss's.
        let exported = decode(&fs::read(&hit.exported.world).unwrap()).unwrap();
        assert_eq!(exported.1, miss.notes);
        assert_eq!(
            fs::read(&hit.exported.world).unwrap(),
            fs::read(&miss.exported.world).unwrap()
        );
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_drawn_seed_stores_nothing_but_still_exports() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = WorldRequest {
            store: false,
            ..request(dir.path(), "c")
        };
        let run = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert!(run.exported.png.is_file());
        assert!(SystemRepository::get(&store, run.system).unwrap().is_none());
        assert!(
            TimelineCache::get(&store, run.system, ENGINE_VERSION)
                .unwrap()
                .is_none()
        );
        assert!(WorldCache::get(&store, &run.key).unwrap().is_none());
        assert!(!dir.path().join("store").exists());
    }

    /// The world key [`run`] computes for the planet of [`timelines`], with
    /// a world made by hand (a flat `relief.height`) put under it in the
    /// cache with `notes`: a run then hits it without building a world.
    fn cached_world(store: &FsStore, request: &WorldRequest, notes: &[&str]) -> WorldKey {
        cached_world_at(store, request, notes, timelines(false).unwrap()[0].present)
    }

    /// The planet of [`timelines`] at `date`, as `system::planet_at` would
    /// give it.
    fn keyframe_at(date: Gyr) -> Keyframe {
        let mut trace = Trace::new();
        let state = earth_like_fixture(&mut trace, date.0);
        Keyframe::new(date, BodyState::Planet(state), &trace).unwrap()
    }

    /// [`cached_world`] for the world of the planet at `date`.
    fn cached_world_at(
        store: &FsStore,
        request: &WorldRequest,
        notes: &[&str],
        date: Gyr,
    ) -> WorldKey {
        use world::{Field, Storage, Values, World};
        let all = timelines(false).unwrap();
        let present = &keyframe_at(date);
        let BodyState::Planet(state) = present.state() else {
            panic!("a planet")
        };
        let radius = Metre::from(*state.bulk.radius.value());
        let grid = Grid::for_radius(radius, request.cell.unwrap());
        let key = WorldKey {
            system: SystemId::of(&inputs()),
            body: all[0].body,
            date: present.date().0.to_bits(),
            grid: grid.n(),
            engine: all[0].engine,
            world: world::ENGINE_VERSION,
        };
        let cells = grid.cell_count();
        let mut world = World::new(grid, key.body, present.date(), key.engine, key.world);
        let height = Field {
            values: Values::F32(vec![0.0; cells]),
            categorical: false,
            storage: Storage::Exact,
        };
        world.insert(FieldId(Code::of(HEIGHT)), height).unwrap();
        let notes = notes.iter().map(|note| note.to_string()).collect();
        WorldCache::put(store, &key, &(world, notes)).unwrap();
        key
    }

    /// Tier 1's view of [`a_cache_hit_gives_the_notes_of_the_miss`]: the
    /// notes stored with a cached world come back from the hit (#1222).
    #[test]
    fn a_cache_hit_returns_the_stored_notes() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let notes = [
            "world.climate.no-zonal-profile",
            "world.climate.no-water-cycle",
        ];
        let key = cached_world(&store, &request, &notes);
        let hit = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert!(hit.world_cached);
        assert_eq!(hit.key, key);
        assert_eq!(hit.notes, notes);
        let exported = decode(&fs::read(&hit.exported.world).unwrap()).unwrap();
        assert_eq!(exported.1, notes);
    }

    /// Tier 1's view of [`a_drawn_seed_stores_nothing_but_still_exports`],
    /// on a cached world: a run with `store: false` writes neither the
    /// system nor its timelines, and still exports (#1222). That a miss
    /// with `store: false` writes no world needs a build: tier 3 only.
    #[test]
    fn a_drawn_seed_stores_no_system_nor_timelines() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = WorldRequest {
            store: false,
            ..request(dir.path(), "c")
        };
        cached_world(&store, &request, &[]);
        let run = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert!(run.world_cached && !run.timelines_cached);
        assert!(run.exported.png.is_file() && run.exported.world.is_file());
        assert!(SystemRepository::get(&store, run.system).unwrap().is_none());
        assert!(
            TimelineCache::get(&store, run.system, ENGINE_VERSION)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn malformed_body_is_refused_before_the_engine_runs() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        for bad in ["", "b c", "aa", "MGS 10001 b", "b IIII", "b 0"] {
            let request = request(dir.path(), bad);
            let error = run(
                &store,
                &inputs(),
                &request,
                |_| -> Result<_, ContractError> { panic!("the engine must not run") },
            )
            .unwrap_err();
            assert!(
                matches!(error, WorldRunError::Refused(WorldRefusal::InvalidBody(_))),
                "{bad:?}: {error}"
            );
        }
    }

    #[test]
    fn star_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "A");
        let error = run(&store, &inputs(), &request, |_| star_and_planet()).unwrap_err();
        assert!(
            matches!(error, WorldRunError::Refused(WorldRefusal::NotAPlanet(d)) if d == Designation::star(number())),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn unknown_body_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        // A moon's designation parses; the system has none (#1296).
        for body in ["d", "b I"] {
            let request = request(dir.path(), body);
            let error = run(&store, &inputs(), &request, |_| timelines(false)).unwrap_err();
            let asked = format!("MGS {} {body}", number().get());
            assert!(
                matches!(&error, WorldRunError::Refused(WorldRefusal::NoSuchBody(d)) if d.to_string() == asked),
                "{error}"
            );
            assert_eq!(count(&request.out), 0);
        }
    }

    #[test]
    fn surfaceless_planet_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let error = run(&store, &inputs(), &request, |_| timelines(true)).unwrap_err();
        assert!(
            matches!(
                error,
                WorldRunError::Build(BuildError::Relief(relief::ReliefError::NoSurface))
            ),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn a_world_without_relief_shows_its_wind() {
        let body = designation(1);
        let mut world = World::new(
            Grid::new(1),
            body,
            Gyr(1.0),
            ENGINE_VERSION,
            world::ENGINE_VERSION,
        );
        assert_eq!(default_field(&world).0.as_str(), ZONAL);
        let height = Field {
            values: Values::F32(vec![0.0; 6]),
            categorical: false,
            storage: Storage::Exact,
        };
        world.insert(FieldId(Code::of(HEIGHT)), height).unwrap();
        assert_eq!(default_field(&world).0.as_str(), HEIGHT);
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_giant_exports_its_winds_by_default() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let giant = |_: &Inputs| -> Result<Vec<Timeline>, ContractError> {
            let mut trace = Trace::new();
            let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
            let age = *state.age.value();
            let keyframe = Keyframe::new(age, BodyState::Planet(state), &trace)?;
            let (body, seed) = (designation(1), Seed::new(1));
            Ok(vec![Timeline::new(
                body,
                seed,
                ENGINE_VERSION,
                age,
                vec![keyframe],
            )?])
        };
        let first = run(&store, &inputs(), &request, giant).unwrap();
        assert!(
            first
                .exported
                .png
                .to_string_lossy()
                .ends_with("wind.zonal.png")
        );
        assert_eq!(first.notes, Vec::<String>::new());
        let again = run(&store, &inputs(), &request, giant).unwrap();
        assert!(again.world_cached);
        let (world, _) = decode(&std::fs::read(&again.exported.world).unwrap()).unwrap();
        let codes: Vec<&str> = world.fields().map(|(id, _)| id.0.as_str()).collect();
        assert_eq!(codes, [BLUE, GREEN, RED, TOP, KIND, BAND, ZONAL]);
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_failing_eviction_still_exports() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        // The store's cache, with a directory the sweep cannot read.
        let id = StoredSystem::new(inputs(), ENGINE_VERSION).id;
        TimelineCache::put(&store, id, ENGINE_VERSION, &[]).unwrap();
        let locked = dir.path().join("store/cache/1/locked");
        fs::create_dir_all(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let request = request(dir.path(), "c");
        let run = run(&store, &inputs(), &request, |_| timelines(false));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        let run = run.unwrap();
        assert!(run.exported.world.exists() && run.exported.png.exists());
        assert!(run.eviction_error.is_some());
        assert!(run.evicted.is_empty());
    }

    #[test]
    #[ignore = "heavy: generates a world"]
    fn zero_budget_still_exports() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), 0);
        let request = request(dir.path(), "c");
        let run = run(&store, &inputs(), &request, |_| timelines(false)).unwrap();
        assert!(run.exported.world.exists() && run.exported.png.exists());
        assert!(run.evicted.contains(&CacheKey::World(run.key.clone())));
        assert!(
            run.evicted
                .iter()
                .any(|key| matches!(key, CacheKey::Timelines { .. }))
        );
        let mut leftovers = Vec::new();
        let mut stack = vec![dir.path().join("store")];
        while let Some(path) = stack.pop() {
            for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "world")
                    || path.file_name().is_some_and(|n| n == "timelines.json")
                {
                    leftovers.push(path);
                }
            }
        }
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    /// #314: `at`'s error is the producer's, and a run that stores nothing
    /// keeps no keyframe.
    #[test]
    fn a_date_s_error_is_the_producer_s_and_a_drawn_run_keeps_no_keyframe() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let mut request = request(dir.path(), "c");
        let date = Gyr(3.0);
        let error = run_at(
            &store,
            &inputs(),
            &request,
            Some(date),
            |_| timelines(false),
            |_, _, _| Err(ContractError::NoKeyframe),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            WorldRunError::Producer(SystemError::Contract(ContractError::NoKeyframe))
        ));

        let key = cached_world_at(&store, &request, &[], date);
        request.store = false;
        run_at(
            &store,
            &inputs(),
            &request,
            Some(date),
            |_| timelines(false),
            |_, _, date| -> Result<_, ContractError> { Ok(keyframe_at(date)) },
        )
        .unwrap();
        let keyframe = KeyframeKey {
            system: key.system,
            body: key.body,
            date: key.date,
            engine: key.engine,
        };
        assert!(KeyframeCache::get(&store, &keyframe).unwrap().is_none());
    }

    #[test]
    fn producer_error_is_passed_through() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let called = Cell::new(false);
        let error = run(&store, &inputs(), &request, |_| {
            called.set(true);
            Err(ContractError::NoKeyframe)
        })
        .unwrap_err();
        assert!(called.get());
        assert!(matches!(
            error,
            WorldRunError::Producer(SystemError::Contract(ContractError::NoKeyframe))
        ));
        // Inputs the engine refuses are not stored truth.
        assert!(
            SystemRepository::get(&store, SystemId::of(&inputs()))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_width_above_the_limit_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = WorldRequest {
            width: MAX_WIDTH + 2,
            ..request(dir.path(), "c")
        };
        let error = run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("refused before the producer") },
        )
        .unwrap_err();
        assert!(
            matches!(error, WorldRunError::Refused(WorldRefusal::Width(_))),
            "{error}"
        );
        assert!(!dir.path().join("store").exists());
    }

    #[test]
    fn an_out_under_the_cache_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        for out in [
            "store/cache",
            "store/cache/deeper/not/yet",
            "new/../store/cache/x",
            "new/./../store/./cache",
        ] {
            let request = WorldRequest {
                out: dir.path().join(out),
                ..request(dir.path(), "c")
            };
            let error = run(
                &store,
                &inputs(),
                &request,
                |_| -> Result<_, ContractError> { panic!("refused before the producer") },
            )
            .unwrap_err();
            assert!(
                matches!(error, WorldRunError::Refused(WorldRefusal::OutInCache(_))),
                "{error}"
            );
        }
        assert!(!dir.path().join("store").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_dot_dot_that_leaves_the_cache_is_not_refused() {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join("store/cache")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("store/cache"), dir.path().join("link"))
            .unwrap();
        let cache = resolved(&dir.path().join("store/cache"));
        for out in [
            "new/../out",
            "store/cache/../elsewhere",
            "link/../x",
            "new/../link/../x",
        ] {
            assert!(
                !resolved(&dir.path().join(out)).starts_with(&cache),
                "{out}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn an_out_through_a_link_to_the_cache_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        std::fs::create_dir_all(dir.path().join("store/cache")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("store/cache"), dir.path().join("link"))
            .unwrap();
        let request = WorldRequest {
            out: dir.path().join("new/../link/x"),
            ..request(dir.path(), "c")
        };
        let error = run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("refused before the producer") },
        )
        .unwrap_err();
        assert!(
            matches!(error, WorldRunError::Refused(WorldRefusal::OutInCache(_))),
            "{error}"
        );
    }

    #[test]
    fn a_foreign_cache_is_refused_before_anything_is_stored() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        fs::create_dir_all(dir.path().join("store/cache")).unwrap();
        fs::write(dir.path().join("store/cache/notes.txt"), b"mine").unwrap();
        let error = run(
            &store,
            &inputs(),
            &request(dir.path(), "c"),
            |_| -> Result<_, ContractError> { panic!("refused before the producer") },
        )
        .unwrap_err();
        assert!(
            matches!(error, WorldRunError::Store(StoreError::ForeignCache(_))),
            "{error}"
        );
        assert!(!dir.path().join("store/systems").exists());
    }

    #[test]
    fn odd_width_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = WorldRequest {
            width: 63,
            ..request(dir.path(), "c")
        };
        let error = run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("refused before the producer") },
        )
        .unwrap_err();
        assert!(
            matches!(error, WorldRunError::Refused(WorldRefusal::Width(63))),
            "{error}"
        );
        assert!(
            error
                .to_string()
                .starts_with("adapters.world.width: width=63")
        );
        assert!(!dir.path().join("store").exists());
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn no_present_keyframe_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let error = run(&store, &inputs(), &request, |_| two_keyframes(4.3)).unwrap_err();
        assert!(
            matches!(error, WorldRunError::NoPresentKeyframe(_)),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }
}
