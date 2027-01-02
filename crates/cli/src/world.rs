//! The `world` command: parses the flags, runs `adapters::run_world` with
//! the real system engine and prints its summary as JSON. The use case
//! itself (store, caches, build, export, eviction) lives in `adapters`.

use std::cell::RefCell;
use std::path::PathBuf;

use clap::Args;
use science::constants::METRES_PER_KILOMETRE;

use adapters::{BiomeStyle, MAX_WIDTH, WorldRequest};
use science::units::{Gyr, Metre};
use timeline::Code;
use world::FieldId;

use crate::args::{GlobalArgs, RootSeed, SystemArgs, parse_biome_style};
use crate::error::CliError;

/// `map-generator world`: the draw's flags, the body, and the export.
#[derive(Args, Debug)]
pub struct WorldCommand {
    #[command(flatten)]
    pub system: SystemArgs,
    /// The body: the last part of its designation, `b`, `c`… for the
    /// planets in order from the star, `b I`, `b II`… for the moons of
    /// planet `b` (upper-case Roman numerals from I; none is drawn yet),
    /// `A` for the star (refused: it has no surface).
    #[arg(long)]
    pub body: String,
    /// The date of the world, in Gyr since the star formed, instead of
    /// the present: from the ZAMS to the end of the star's life. The
    /// planet's state is computed at that date (as `system --body
    /// --date`) and cached; the relief is the same draw under that state,
    /// its plates and continents drifted from the present's on a planet
    /// with plates (#314). A moon is refused at a date other than the
    /// present (#1527).
    #[arg(long, value_name = "GYR", allow_negative_numbers = true)]
    pub date: Option<f64>,
    /// The grid's cell size in km, above 0. A body smaller than the Moon
    /// gets finer cells by default, as many as the Moon. [default: 15]
    #[arg(
        long,
        value_name = "KM",
        allow_negative_numbers = true,
        value_parser = parse_cell_km
    )]
    pub cell_km: Option<f64>,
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
    /// fields: `surface.liquid` (the liquid of the sea and the lakes: 0 on land, then
    /// 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava), `surface.material`
    /// (0 liquid, 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt, 6 sand),
    /// `surface.snow-season` (days of snow cover), `surface.vegetation`
    /// (cover, 0 to 1) and `surface.biome` (the named biome, 0 to 21); the
    /// summary's `labels` name the codes of the liquid, the material and
    /// the biome. They exist only for a body with a surface; the snow
    /// season needs a water cycle and the vegetation also a modern
    /// biosphere. `hydrology.discharge` (the mean river discharge through
    /// each land cell, m3 s-1, 0 on the sea) needs a water cycle, a sea
    /// and liquid water at the surface. `surface.terrain` (how the ground
    /// was last renewed: 5 ice-lid, the old dark terrain, 8 tidal-episode,
    /// the bright lanes) needs a past tidal episode, as on Ganymede. A
    /// giant or a mini-Neptune has no ground and holds other fields only: `wind.zonal` (the wind along the
    /// parallels, m s-1, eastward above 0), `wind.band` (0 none, 1 belt,
    /// 2 zone, drawn in the planet's true colours, its storms too),
    /// `cloud.top` (0 clear air, 1 methane, 2 ammonia, 3 water, 4 haze, 5
    /// deep silicates, 6 silicates), `storm.kind` (0 none, 1 great spot, 2
    /// white oval, 3 large oval, 4 great white spot, 5 hexagon, 6 polar
    /// cyclone, 7 dark spot), `cloud.reflectance.red`, `cloud.reflectance.green` and
    /// `cloud.reflectance.blue` (0 to 1, linear, under a white light); the
    /// summary's `labels` name the codes of the band, the cloud and the storm. [default: relief.height, or wind.zonal without ground]
    #[arg(long, value_name = "CODE", value_parser = parse_field)]
    pub field: Option<FieldId>,
    /// The PNG width in pixels, even, from 2 to 16384; the height is half.
    #[arg(long, value_name = "PIXELS", default_value_t = 2048, allow_negative_numbers = true, value_parser = parse_width)]
    pub width: u32,
    /// How `surface.biome` is drawn: `realistic`, the ground's flat
    /// colours as seen from orbit (no shading), or `schematic`, colours
    /// that tell every two biomes apart; `wind.band` likewise, the giant's
    /// own colours or contrasted ones. Other fields ignore it.
    #[arg(long, value_name = "STYLE", default_value = "realistic", value_parser = parse_biome_style)]
    pub biome_style: BiomeStyle,
    /// The directory the world file and the PNG are written to, as
    /// <body>-<id8>-n<grid>-<date>.world and
    /// <body>-<id8>-n<grid>-<date>-<field>.png (<id8>: the first 8 hex
    /// digits of the system's id; <date>: the 16 hex digits of the bits
    /// of the world's date).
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
        cell: command.cell_km.map(|km| Metre(km * METRES_PER_KILOMETRE)),
        field: command.field.clone(),
        width: command.width,
        biome_style: command.biome_style,
        out: command.out.clone(),
        store: !root.drawn,
    };
    // One draw serves the timelines and the keyframe at a date.
    let drawn = RefCell::new(None);
    let draw = |inputs: &system::Inputs| system::generate_with(inputs, system::planet::Chain);
    let done = adapters::run_world(
        &global.store(),
        &command.system.inputs(root.seed),
        &request,
        command.date.map(Gyr),
        |inputs| {
            let generated = draw(inputs)?;
            let timelines = generated.timelines.clone();
            drawn.replace(Some(generated));
            Ok::<_, system::SystemError>(timelines)
        },
        |inputs, body, date| {
            let generated = match drawn.take() {
                Some(generated) => generated,
                None => draw(inputs)?,
            };
            system::planet_at(&generated.drawn, &generated.trace, body, date)
        },
    )?;
    let summary = done.summary();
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
