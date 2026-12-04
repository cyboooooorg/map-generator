//! The build flow: one planet keyframe to its world (relief, then the
//! climate steps, fields and precipitation) and the notes of what was
//! left out. Its callers (the CLI, later the server) only add the cache,
//! the store and the export around it.

use std::error::Error;
use std::fmt;

use science::units::{Day, Metre};
use timeline::{Code, Designation, EngineVersion, PlanetState, Seed};

use crate::climate::{self, ClimateError, Forcing};
use crate::relief::{self, HEIGHT, ReliefError, SEA};
use crate::{ENGINE_VERSION, Field, FieldId, Grid, Storage, Values, World, WorldError};

/// Why a world could not be built; it displays the inner error's code.
#[derive(Clone, Debug, PartialEq)]
pub enum BuildError {
    /// The relief could not be built.
    Relief(ReliefError),
    /// A fatal climate outcome (an unknown gas or ice edge).
    Climate(ClimateError),
    /// A field was refused by the world.
    World(WorldError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Relief(error) => write!(f, "{error}"),
            BuildError::Climate(error) => write!(f, "{error}"),
            BuildError::World(error) => write!(f, "{error}"),
        }
    }
}

impl Error for BuildError {}

impl From<ReliefError> for BuildError {
    fn from(error: ReliefError) -> Self {
        Self::Relief(error)
    }
}

impl From<ClimateError> for BuildError {
    fn from(error: ClimateError) -> Self {
        Self::Climate(error)
    }
}

impl From<WorldError> for BuildError {
    fn from(error: WorldError) -> Self {
        Self::World(error)
    }
}

/// Builds the world of `state`, keyframe `keyframe` of `body`'s timeline
/// (made by system engine `engine`, drawn with `seed`), on `grid`: the
/// relief, then the climate fields of [`climate_outcome`].
///
/// The notes are the codes of non-fatal outcomes, in this order:
/// `world.climate.no-zonal-profile` when the keyframe has no zonal
/// climate, then those of [`climate_outcome`]. Empty when there is none.
///
/// # Errors
///
/// [`BuildError::Relief`] for a body without a solid surface,
/// [`BuildError::Climate`] for an unknown gas or ice edge.
pub fn build(
    state: &PlanetState,
    seed: Seed,
    grid: Grid,
    body: Designation,
    keyframe: u32,
    engine: EngineVersion,
) -> Result<(World, Vec<String>), BuildError> {
    let forcing = Forcing::read(state);
    let mut notes = zonal_note(&forcing);
    let relief = relief::generate(state, seed, &grid)?;
    let (climate, said) = climate_outcome(
        forcing,
        &grid,
        radius(state),
        &relief.height.values,
        &relief.sea.values,
        *state.orbit.period.value(),
    )?;
    notes.extend(said);
    let mut world = World::new(grid, body, keyframe, engine, ENGINE_VERSION);
    world.insert(FieldId(Code::of(HEIGHT)), relief.height)?;
    world.insert(FieldId(Code::of(SEA)), relief.sea)?;
    for (id, field) in climate {
        world.insert(id, field)?;
    }
    Ok((world, notes))
}

/// The notes of a world read back from a cache, said again: the zonal
/// note, then, for a world without its mean temperature (whose
/// temperatures left the stored range), the climate re-run on its stored
/// relief, or else [`hit_notes`]'s guess from the stored precipitation.
///
/// Removed by #893, which stores the notes with the world.
///
/// # Errors
///
/// [`BuildError::Climate`] for an unknown gas or ice edge.
pub fn cached_notes(state: &PlanetState, world: &World) -> Result<Vec<String>, BuildError> {
    let forcing = Forcing::read(state);
    let mut notes = zonal_note(&forcing);
    if let (Ok(forcing), None) = (&forcing, world.field(&FieldId(Code::of(climate::MEAN)))) {
        let (height, sea) = (
            world.field(&FieldId(Code::of(HEIGHT))),
            world.field(&FieldId(Code::of(SEA))),
        );
        if let (Some(height), Some(sea)) = (height, sea) {
            notes.extend(
                climate_outcome(
                    Ok(forcing.clone()),
                    world.grid(),
                    radius(state),
                    &height.values,
                    &sea.values,
                    *state.orbit.period.value(),
                )?
                .1,
            );
        }
    } else {
        notes.extend(hit_notes(forcing.is_ok(), world));
    }
    Ok(notes)
}

fn radius(state: &PlanetState) -> Metre {
    Metre::from(*state.bulk.radius.value())
}

/// `world.climate.no-zonal-profile` when the forcing says so, else none.
fn zonal_note(forcing: &Result<Forcing, ClimateError>) -> Vec<String> {
    match forcing {
        Err(error @ ClimateError::NoZonalProfile) => vec![error.to_string()],
        _ => Vec::new(),
    }
}

/// The climate fields and the notes of [`climate_outcome`].
pub(crate) type Outcome = (Vec<(FieldId, Field)>, Vec<String>);

/// The climate fields of a relief and the notes of what left them out:
///
/// - the six of [`climate::fields`] (`year` is the orbital period, which
///   the warm season reads), or none when the keyframe has no
///   zonal climate (no note here: the caller reports it) or a temperature
///   leaves the stored range (the note is the error's code);
/// - the three of [`climate::precipitation_fields`] when the keyframe has
///   a water cycle, and only when the temperatures were in range the
///   five of [`climate::half_fields`] and the Koppen class (when they
///   were not, only the three year precipitation fields are kept), with
///   `world.climate.precipitation-clamped` when some cells were clamped;
///   `world.climate.no-water-cycle` otherwise.
///
/// # Errors
///
/// [`BuildError::Climate`] for an unknown gas or ice edge.
pub(crate) fn climate_outcome(
    forcing: Result<Forcing, ClimateError>,
    grid: &Grid,
    radius: Metre,
    height: &Values,
    sea: &Values,
    year: Day,
) -> Result<Outcome, BuildError> {
    let forcing = match forcing {
        Ok(forcing) => forcing,
        Err(ClimateError::NoZonalProfile) => return Ok((Vec::new(), Vec::new())),
        Err(error) => return Err(BuildError::Climate(error)),
    };
    let (Values::F32(height), Values::U8(sea)) = (height, sea) else {
        unreachable!("the relief stores its height as f32 and its sea mask as u8")
    };
    let steps = climate::steps(&forcing, grid, radius, height, sea);
    let seasons = climate::seasons(&steps, year);
    let (mut fields, mut notes, seasons) = match seasons
        .and_then(|seasons| Ok((climate::fields(&seasons, &forcing, grid, sea)?, seasons)))
    {
        Ok((fields, seasons)) => (Vec::from(fields), Vec::new(), Some(seasons)),
        Err(error @ ClimateError::TemperatureOutOfRange { .. }) => {
            (Vec::new(), vec![error.to_string()], None)
        }
        Err(error) => return Err(BuildError::Climate(error)),
    };
    match climate::precipitation(&forcing, grid, radius, height, sea) {
        None => notes.push(ClimateError::NoWaterCycle.to_string()),
        Some(rain) => {
            let wetness = climate::wetness(&rain);
            let (rain_fields, cells) = climate::precipitation_fields(&wetness);
            fields.extend(rain_fields);
            if let Some(seasons) = &seasons {
                let halves = climate::halves(&rain, &seasons.summer);
                fields.extend(climate::half_fields(&halves));
                fields.push(climate::koppen(seasons, &wetness, &halves, sea));
            }
            if cells > 0 {
                notes.push(ClimateError::PrecipitationClamped { cells }.to_string());
            }
        }
    }
    Ok((fields, notes))
}

/// The notes a cache hit says again about a world that holds its mean
/// temperature (a world without it is re-run whole): `no-water-cycle`
/// when the keyframe's forcing was read (`forcing_read`) and the world has
/// no precipitation, `precipitation-clamped` when its wettest step sits at
/// the top of the stored range (the cells there, within half a storage
/// step, were clamped).
pub(crate) fn hit_notes(forcing_read: bool, world: &World) -> Vec<String> {
    let mut notes = Vec::new();
    if !forcing_read {
        return notes;
    }
    if world
        .field(&FieldId(Code::of(climate::PRECIPITATION_MEAN)))
        .is_none()
    {
        notes.push(ClimateError::NoWaterCycle.to_string());
    }
    if let Some(wettest) = world.field(&FieldId(Code::of(climate::PRECIPITATION_WETTEST))) {
        let (low, top) = climate::PRECIPITATION_RANGE;
        let cells = (0..wettest.values.len())
            .filter(|&k| Storage::is_stored_at_top(low, top, wettest.values.get_f32(k)))
            .count();
        if cells > 0 {
            notes.push(ClimateError::PrecipitationClamped { cells }.to_string());
        }
    }
    notes
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
