//! The `world` command: stored inputs to a cached world and its export.
//!
//! The pipeline [`run`] takes the timelines from an injected producer so
//! it is tested without running the system engine; [`command`] wires the
//! real one in. The world itself is built by [`world::build`]: this
//! module only adds the store, the caches, the eviction and the export.

use std::path::{Path, PathBuf};

use clap::Args;
use serde::Serialize;

use adapters::{BiomeStyle, Exported, FsStore, Ramp, export, ramp_for};
use catalogue::{
    CacheKey, Engines, StoredSystem, SystemId, SystemRepository, TimelineCache, WorldCache,
    WorldKey,
};
use science::biome::Biome;
use science::koppen::Class;
use science::surface::Material;
use science::units::Metre;
use system::{ENGINE_VERSION, Inputs};
use timeline::{BodyState, Code, Designation, EngineVersion, SystemNumber, Timeline};
use world::climate;
use world::relief::HEIGHT;
use world::surface::{self, LIQUID, LIQUIDS, MATERIAL};
use world::{FieldId, Grid};

use crate::args::{GlobalArgs, RootSeed, SystemArgs, parse_biome_style};
use crate::error::CliError;

/// Definition: metres in a kilometre, for `--cell-km`.
const METRES_PER_KM: f64 = 1000.0;

/// `map-generator world`: the draw's flags, the body, and the export.
#[derive(Args, Debug)]
pub struct WorldCommand {
    #[command(flatten)]
    pub system: SystemArgs,
    /// The body: the last part of its designation, `b`, `c`… for the
    /// planets in order from the star, `A` for the star (refused: it has
    /// no surface).
    #[arg(long)]
    pub body: String,
    /// The grid's cell size in km, above 0.
    #[arg(
        long,
        value_name = "KM",
        allow_negative_numbers = true,
        default_value_t = world::DEFAULT_CELL.0 / METRES_PER_KM,
        value_parser = parse_cell_km
    )]
    pub cell_km: f64,
    /// The field to project: `relief.height`, `relief.sea` (the sea mask),
    /// `climate.temperature.mean`, `climate.temperature.warmest`,
    /// `climate.temperature.coldest` (K), `climate.sea-ice` (0 or 1),
    /// `climate.summer` (0 or 1: the half of the year's twelve steps that
    /// is warmer, steps 0 to 5 or 6 to 11), `climate.warm-season` (days
    /// above the warm threshold), or `climate.precipitation.mean`,
    /// `climate.precipitation.wettest`, `climate.precipitation.driest`
    /// and, per half of the year, `climate.precipitation.summer-mean`,
    /// `climate.precipitation.summer-driest`,
    /// `climate.precipitation.summer-wettest`,
    /// `climate.precipitation.winter-driest`,
    /// `climate.precipitation.winter-wettest` (kg m-2 s-1), or
    /// `climate.koppen` (the Koppen-Geiger class, 1 to 30, 0 on the sea;
    /// the summary's `labels` give each code's symbol). The climate fields
    /// exist only for a body with a zonal climate, the precipitation ones
    /// only when it also has a water cycle, the halves' and the class only
    /// when its temperatures are also within the stored range. The surface
    /// fields: `surface.liquid` (the liquid of the sea: 0 on land, then
    /// 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava), `surface.material`
    /// (0 sea, 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt, 6 sand),
    /// `surface.snow-season` (days of snow cover), `surface.vegetation`
    /// (cover, 0 to 1) and `surface.biome` (the named biome, 0 to 20); the
    /// summary's `labels` name the codes of the liquid, the material and
    /// the biome. They exist only for a body with a surface; the snow
    /// season needs a water cycle and the vegetation also a modern
    /// biosphere.
    #[arg(long, value_name = "CODE", default_value = HEIGHT, value_parser = parse_field)]
    pub field: FieldId,
    /// The PNG width in pixels, even, from 2 to 16384; the height is half.
    #[arg(long, value_name = "PIXELS", default_value_t = 2048, allow_negative_numbers = true, value_parser = parse_width)]
    pub width: u32,
    /// How `surface.biome` is drawn: `realistic`, the ground's flat
    /// colours as seen from orbit (no shading), or `schematic`, colours
    /// that tell every two biomes apart. Other fields ignore it.
    #[arg(long, value_name = "STYLE", default_value = "realistic", value_parser = parse_biome_style)]
    pub biome_style: BiomeStyle,
    /// The directory the world file and the PNG are written to, as
    /// <body>-<id8>-n<grid>-<keyframe>.world and
    /// <body>-<id8>-n<grid>-<keyframe>-<field>.png (<id8>: the first 8 hex
    /// digits of the system's id).
    #[arg(long, value_name = "DIR")]
    pub out: PathBuf,
}

/// Parses `--cell-km`: a finite cell size above 0 km.
pub fn parse_cell_km(text: &str) -> Result<f64, String> {
    let km = text
        .parse::<f64>()
        .map_err(|error| format!("the cell size {text:?} is not a number: {error}"))?;
    if km.is_finite() && km > 0.0 {
        Ok(km)
    } else {
        Err(format!(
            "the cell size must be finite and above 0 km, got {text}"
        ))
    }
}

/// Definition: the widest PNG export, in pixels. A 16384 x 8192 px
/// export peaks at about 1.5 to 2 GiB: the f32 raster (512 MiB), a second
/// one for the sea mask of the sea-ice, snow and vegetation maps (512
/// MiB), the RGB image (384 MiB), the encoder's growing buffer and the
/// PNG; a wider one would allocate until the process aborts. A stated
/// memory limit, no source.
pub const MAX_WIDTH: u32 = 16384;

/// `path` made absolute, with its longest existing ancestor canonicalised
/// (symlinks resolved) and the rest, which may not exist yet, kept as is.
fn resolved(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for ancestor in absolute.ancestors() {
        if let Ok(real) = ancestor.canonicalize() {
            return real.join(absolute.strip_prefix(ancestor).unwrap_or(Path::new("")));
        }
    }
    absolute
}

/// Parses `--width`: an even number of pixels from 2 to [`MAX_WIDTH`], as
/// the 2:1 projection needs.
pub fn parse_width(text: &str) -> Result<u32, String> {
    let width = text
        .parse::<u32>()
        .map_err(|error| format!("the width {text:?} is not a number of pixels: {error}"))?;
    if width == 0 || !width.is_multiple_of(2) {
        return Err(format!("the width must be even and above 0, got {width}"));
    }
    if width > MAX_WIDTH {
        return Err(format!(
            "the width must be at most {MAX_WIDTH}, got {width}"
        ));
    }
    Ok(width)
}

/// Parses `--field`: a code the world generator can store
/// ([`world::FIELDS`]), refused before anything is drawn or built; the
/// export still refuses a field this body's world lacks.
pub fn parse_field(text: &str) -> Result<FieldId, String> {
    let code = Code::new(text.to_owned()).map_err(|error| format!("{error}"))?;
    if !world::FIELDS.contains(&code.as_str()) {
        return Err(format!(
            "no world stores the field {text:?}; see --help for the fields"
        ));
    }
    Ok(FieldId(code))
}

/// What the `world` command prints.
#[derive(Serialize, Debug)]
struct Summary {
    system: SystemId,
    body: Designation,
    keyframe: u32,
    /// The grid's subdivision count.
    grid: u32,
    /// The system engine the timeline comes from.
    engine: EngineVersion,
    /// The map generator that made the world.
    world_engine: EngineVersion,
    timelines_cached: bool,
    world_cached: bool,
    /// How many cache entries the eviction removed after the export.
    evicted: usize,
    /// The error that stopped the eviction (the world is still exported).
    #[serde(skip_serializing_if = "Option::is_none")]
    eviction_error: Option<String>,
    world: PathBuf,
    png: PathBuf,
    /// The stops of the ramp the PNG is coloured with, as
    /// `[value, [r, g, b]]` in the field's unit: its legend.
    ramp: Vec<(f32, [u8; 3])>,
    /// The name of each class code (`[1.0, "Af"]`), for `climate.koppen`,
    /// `surface.liquid`, `surface.material` and `surface.biome`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    labels: Vec<(f32, &'static str)>,
    /// Codes of non-fatal outcomes (a world without climate fields);
    /// empty when there is none.
    notes: Vec<String>,
}

/// Runs the command with the real system engine and returns the JSON
/// summary for stdout. `main` resolves the seed first; a drawn seed
/// adds nothing to the store (rerun with `--seed` to keep the system).
///
/// # Errors
///
/// Those of [`run`], and a summary that cannot be written as JSON.
pub fn command(
    command: &WorldCommand,
    global: &GlobalArgs,
    root: RootSeed,
) -> Result<String, CliError> {
    let request = WorldRequest {
        body: command.body.clone(),
        cell: Metre(command.cell_km * METRES_PER_KM),
        field: command.field.clone(),
        width: command.width,
        biome_style: command.biome_style,
        out: command.out.clone(),
        store: !root.drawn,
    };
    let done = run(
        &global.store(),
        &command.system.inputs(root.seed),
        &request,
        system::generate,
    )?;
    let summary = Summary {
        system: done.system,
        body: done.key.body,
        keyframe: done.key.keyframe,
        grid: done.key.grid,
        engine: done.key.engine,
        world_engine: done.key.world,
        timelines_cached: done.timelines_cached,
        world_cached: done.world_cached,
        evicted: done.evicted.len(),
        eviction_error: done.eviction_error,
        world: done.exported.world,
        png: done.exported.png,
        ramp: done.ramp.stops().to_vec(),
        labels: labels(&command.field),
        notes: done.notes,
    };
    Ok(serde_json::to_string_pretty(&summary)?)
}

/// The legend's class names: the 30 of `climate.koppen`, the materials
/// of `surface.material`, the liquids of `surface.liquid` and the English
/// names of the biomes of `surface.biome`, none for another field.
fn labels(field: &FieldId) -> Vec<(f32, &'static str)> {
    match field.0.as_str() {
        climate::KOPPEN => Class::ALL
            .iter()
            .map(|c| (f32::from(c.code()), c.symbol()))
            .collect(),
        MATERIAL => std::iter::once((0.0, "sea"))
            .chain(
                Material::ALL
                    .iter()
                    .map(|m| (f32::from(m.code()), m.name())),
            )
            .collect(),
        LIQUID => std::iter::once((0.0, "land"))
            .chain(
                LIQUIDS
                    .iter()
                    .map(|&k| (f32::from(surface::liquid_code(k)), k.code())),
            )
            .collect(),
        surface::BIOME => Biome::ALL
            .iter()
            .map(|&b| (f32::from(b.code()), adapters::biome_name(b)))
            .collect(),
        _ => Vec::new(),
    }
}

/// What to build and where to write it.
#[derive(Clone, Debug)]
pub struct WorldRequest {
    /// The body part of the designation: `b`, `c`… for the planets, `A`
    /// for the star. The system number comes from the drawn system.
    pub body: String,
    /// The cell size, [`world::DEFAULT_CELL`] by default.
    pub cell: Metre,
    /// The field to project, `relief.height` by default.
    pub field: FieldId,
    /// The PNG width in pixels: even, 2 to [`MAX_WIDTH`], 2048 by default.
    pub width: u32,
    /// How `surface.biome` is drawn.
    pub biome_style: BiomeStyle,
    pub out: PathBuf,
    /// Whether the run writes the store: false for a drawn seed, whose
    /// inputs would fill it with systems never asked for again.
    pub store: bool,
}

/// What a run did.
#[derive(Clone, Debug)]
pub struct WorldRun {
    pub system: SystemId,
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
    pub exported: Exported,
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

/// Builds (or loads) the world of `request.body` at its present, then
/// exports it, then evicts the caches: an eviction that fails is reported
/// in [`WorldRun::eviction_error`] and does not fail the run, whose world
/// is already exported. Nothing is written to `request.out` before the world
/// exists. `timelines` is called only on a timeline cache miss.
///
/// # Errors
///
/// A body text that is not a designation's body part (refused before the
/// producer runs), an odd or zero width, a store, producer, relief or
/// export failure, or a body that is missing, is a star, or has no
/// keyframe at its present.
pub fn run<E>(
    store: &FsStore,
    inputs: &Inputs,
    request: &WorldRequest,
    timelines: impl FnOnce(&Inputs) -> Result<Vec<Timeline>, E>,
) -> Result<WorldRun, CliError>
where
    CliError: From<E>,
{
    // Any valid system number: the body part is checked before the engine
    // runs, the real number is known only once the timelines exist.
    if format!("MGS {} {}", SystemNumber::MIN.get(), request.body)
        .parse::<Designation>()
        .is_err()
    {
        return Err(CliError::InvalidBody(request.body.clone()));
    }
    if request.width == 0 || !request.width.is_multiple_of(2) || request.width > MAX_WIDTH {
        return Err(CliError::Width(request.width));
    }
    // Eviction deletes what it did not write under `<root>/cache`.
    let cache = resolved(&store.root().join("cache"));
    if resolved(&request.out).starts_with(&cache) {
        return Err(CliError::OutInCache(request.out.clone()));
    }
    // The stored system's id, or the one these inputs get: a drawn run is
    // not stored but reports it, the id a rerun with its `--seed` keeps.
    let (id, stored) = catalogue::resolve(store, inputs)?;
    let (all, timelines_cached) = match TimelineCache::get(store, id, ENGINE_VERSION)? {
        Some(all) => (all, true),
        None => (timelines(inputs)?, false),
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
        .map_err(|_| CliError::InvalidBody(request.body.clone()))?;
    let timeline = all
        .iter()
        .find(|timeline| timeline.body == body)
        .ok_or(CliError::NoSuchBody(body))?;
    let index = timeline
        .keyframes
        .iter()
        .position(|keyframe| keyframe.date() == timeline.present)
        .ok_or(CliError::NoPresentKeyframe(body))?;
    let BodyState::Planet(state) = timeline.keyframes[index].state() else {
        return Err(CliError::NotAPlanet(body));
    };
    let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), request.cell);
    let key = WorldKey {
        system: id,
        body,
        keyframe: u32::try_from(index).expect("a timeline has fewer than 2^32 keyframes"),
        grid: grid.n(),
        engine: timeline.engine,
        world: world::ENGINE_VERSION,
    };
    let ((world, notes), world_cached) = match WorldCache::get(store, &key)? {
        Some(cached) => (cached, true),
        None => {
            let built = world::build(
                state,
                timeline.seed,
                grid,
                key.body,
                key.keyframe,
                key.engine,
            )?;
            if request.store {
                WorldCache::put(store, &key, &built)?;
            }
            // The cache stores the fields quantised: export what a later
            // run will read back, so a hit and a miss write the same bytes.
            (
                adapters::decode(&adapters::encode(&built.0, &built.1))?,
                false,
            )
        }
    };
    let ramp = ramp_for(&world, &request.field, request.biome_style);
    let exported = export(
        &request.out,
        &world,
        &notes,
        id,
        &request.field,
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
        ramp,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::path::Path;
    use world::relief::{self, SEA};

    use science::units::Gyr;
    use science::units::{Dex, Kelvin, SolarLuminosity, SolarMass, SolarRadius};
    use system::{BodyRequest, INPUTS_SCHEMA, Request};
    use tempfile::TempDir;
    use timeline::fixtures::{earth_like_fixture, leaf};
    use timeline::{ContractError, Keyframe, Seed, StarPhase, StarState, SystemNumber, Trace};

    use super::*;

    const WIDTH: u32 = 64;

    #[test]
    fn a_field_the_world_never_stores_is_refused_before_the_build() {
        assert_eq!(
            parse_field("surface.biome").unwrap().0.as_str(),
            "surface.biome"
        );
        let error = parse_field("relief.slope").unwrap_err();
        assert!(error.contains("relief.slope"), "{error}");
        assert!(parse_field("not a code").is_err());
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
            cell: Metre(2_000_000.0),
            field: FieldId(Code::of(HEIGHT)),
            width: WIDTH,
            biome_style: BiomeStyle::default(),
            out: out.join("out"),
            store: true,
        }
    }

    fn count(dir: &Path) -> usize {
        fs::read_dir(dir).map_or(0, Iterator::count)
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
        let again = super::run(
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
        let hit = super::run(
            &store,
            &inputs(),
            &request,
            |_| -> Result<_, ContractError> { panic!("cached") },
        )
        .unwrap();
        assert!(hit.world_cached);
        assert_eq!(hit.notes, miss.notes);
        // The exported file carries them too, the same bytes as the miss's.
        let exported = adapters::decode(&fs::read(&hit.exported.world).unwrap()).unwrap();
        assert_eq!(exported.1, miss.notes);
        assert_eq!(
            fs::read(&hit.exported.world).unwrap(),
            fs::read(&miss.exported.world).unwrap()
        );
    }

    #[test]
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

    #[test]
    fn the_koppen_legend_names_its_classes() {
        let koppen = labels(&FieldId(Code::of(climate::KOPPEN)));
        assert_eq!(koppen.len(), 30);
        let symbols: Vec<_> = Class::ALL.iter().map(|c| c.symbol()).collect();
        assert_eq!(koppen.iter().map(|l| l.1).collect::<Vec<_>>(), symbols);
        assert!(
            koppen
                .iter()
                .enumerate()
                .all(|(i, l)| l.0 == (i + 1) as f32)
        );
        assert!(labels(&FieldId(Code::of(HEIGHT))).is_empty());
    }

    #[test]
    fn malformed_body_is_refused_before_the_engine_runs() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        for bad in ["", "b c", "aa", "MGS 10001 b"] {
            let request = request(dir.path(), bad);
            let error = run(
                &store,
                &inputs(),
                &request,
                |_| -> Result<_, ContractError> { panic!("the engine must not run") },
            )
            .unwrap_err();
            assert!(
                matches!(error, CliError::InvalidBody(_)),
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
            matches!(error, CliError::NotAPlanet(d) if d == Designation::star(number())),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn unknown_body_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "d");
        let error = run(&store, &inputs(), &request, |_| timelines(false)).unwrap_err();
        let asked = format!("MGS {} d", number().get());
        assert!(
            matches!(&error, CliError::NoSuchBody(d) if d.to_string() == asked),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn surfaceless_planet_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let error = run(&store, &inputs(), &request, |_| timelines(true)).unwrap_err();
        assert!(
            matches!(error, CliError::Relief(relief::ReliefError::NoSurface)),
            "{error}"
        );
        assert_eq!(count(&request.out), 0);
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "heavy: generates a world"]
    fn a_failing_eviction_still_exports() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        // A cache directory the sweep cannot read.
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
            CliError::Contract(ContractError::NoKeyframe)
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
        assert_eq!(parse_width("16384"), Ok(16384));
        assert!(parse_width("16386").is_err());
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
        assert!(matches!(error, CliError::Width(_)), "{error}");
        assert!(!dir.path().join("store").exists());
    }

    #[test]
    fn an_out_under_the_cache_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        for out in ["store/cache", "store/cache/deeper/not/yet"] {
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
            assert!(matches!(error, CliError::OutInCache(_)), "{error}");
        }
        assert!(!dir.path().join("store").exists());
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
        assert!(matches!(error, CliError::Width(63)), "{error}");
        assert!(error.to_string().starts_with("cli.world.width: width=63"));
        assert!(!dir.path().join("store").exists());
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn no_present_keyframe_is_refused() {
        let dir = TempDir::new().unwrap();
        let store = FsStore::new(dir.path().join("store"), u64::MAX);
        let request = request(dir.path(), "c");
        let error = run(&store, &inputs(), &request, |_| two_keyframes(4.3)).unwrap_err();
        assert!(matches!(error, CliError::NoPresentKeyframe(_)), "{error}");
        assert_eq!(count(&request.out), 0);
    }

    #[test]
    fn the_material_legend_names_every_code() {
        let material = labels(&FieldId(Code::of(MATERIAL)));
        assert_eq!(material.len(), 7);
        assert_eq!(material[0].1, "sea");
        assert!(material.iter().enumerate().all(|(i, l)| l.0 == i as f32));
        let liquid = labels(&FieldId(Code::of(LIQUID)));
        assert_eq!(liquid.len(), 5);
        assert_eq!(liquid[0].1, "land");
        assert!(liquid.iter().enumerate().all(|(i, l)| l.0 == i as f32));
        let biome = labels(&FieldId(Code::of(surface::BIOME)));
        assert_eq!(biome.len(), 21);
        assert_eq!(biome[17], (17.0, "oceanic forest"));
        assert!(biome.iter().enumerate().all(|(i, l)| l.0 == i as f32));
    }
}
