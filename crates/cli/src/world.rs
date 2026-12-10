//! The `world` command: parses the flags, runs `adapters::run_world` with
//! the real system engine and prints its summary as JSON. The use case
//! itself (store, caches, build, export, eviction) lives in `adapters`.

use std::path::PathBuf;

use clap::Args;
use serde::Serialize;

use adapters::{BiomeStyle, MAX_WIDTH, WorldRequest};
use catalogue::SystemId;
use science::units::Metre;
use timeline::{Code, Designation, EngineVersion, WorldEngine};
use world::FieldId;
use world::relief::HEIGHT;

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
    world_engine: WorldEngine,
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
/// Those of `adapters::run_world`, and a summary that cannot be written as JSON.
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
    let done = adapters::run_world(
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
        labels: adapters::field_labels(&command.field),
        notes: done.notes,
    };
    Ok(serde_json::to_string_pretty(&summary)?)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_width_above_the_limit_is_refused() {
        assert_eq!(parse_width("16384"), Ok(16384));
        assert!(parse_width("16386").is_err());
    }
}
