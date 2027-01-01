//! The build flow: one planet keyframe to its world (relief, then the
//! climate steps, fields and precipitation, then the surface layers) and
//! the notes of what was
//! left out (typed: `adapters` renders them). Its callers (the CLI, later the server) only add the cache,
//! the store and the export around it.

use std::error::Error;
use std::fmt;

use science::habitable::LIQUID_WATER_DENSITY;
use science::surface::gravity_factor;
use science::units::{Day, Fraction, Metre, Second};
use timeline::{Code, Designation, EngineVersion, LiquidKind, PlanetState, Seed};

use crate::climate::{self, ClimateError, Forcing};
use crate::cloud;
use crate::relief::{self, HEIGHT, Relief, ReliefError, SEA, TERRAIN};
use crate::storm;
use crate::surface::{self, LIQUID, SurfaceError};
use crate::wind::{self, WindError};
use crate::{ENGINE_VERSION, Field, FieldId, Grid, Values, World, WorldError};

/// A non-fatal outcome of a build: a field or a layer that was left out
/// or altered. The text stored with the world (`world.climate.…`) is
/// rendered by the `adapters` crate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    /// The keyframe carries no zonal climate (no surface, a tidally
    /// locked rotator, #604, or a seasonal profile out of its domain,
    /// #1145).
    NoZonalProfile,
    /// A cell's temperature fell outside the stored range: the climate
    /// fields are left out.
    TemperatureOutOfRange {
        /// The cell.
        cell: usize,
        /// Its temperature, K.
        kelvin: f32,
    },
    /// The keyframe carries no water cycle: no precipitation.
    NoWaterCycle,
    /// Precipitation was clamped to the stored range on some cells.
    PrecipitationClamped {
        /// How many cells were clamped.
        cells: usize,
    },
    /// A water cycle without plants: no vegetation layer.
    NoPlants,
    /// A water cycle with no sea for its rivers to reach.
    NoOutlet,
    /// The plates have drifted for longer than a reconstruction reaches
    /// ([`relief::DRIFT_REACH_MYR`]): the continents are the present's,
    /// their arrangement no longer their history.
    DriftPastReach {
        /// How far the date is from the present, Myr.
        myr: f64,
    },
}

/// Why a world could not be built; it displays the inner error's code.
#[derive(Clone, Debug, PartialEq)]
pub enum BuildError {
    /// The relief could not be built.
    Relief(ReliefError),
    /// A fatal climate outcome (an unknown gas or ice edge).
    Climate(ClimateError),
    /// A field was refused by the world.
    World(WorldError),
    /// A fatal surface outcome (an unknown liquid or renewal, a step
    /// temperature that is not finite).
    Surface(SurfaceError),
    /// The winds of a planet without ground could not be read.
    Wind(WindError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Relief(error) => write!(f, "{error}"),
            BuildError::Climate(error) => write!(f, "{error}"),
            BuildError::World(error) => write!(f, "{error}"),
            BuildError::Surface(error) => write!(f, "{error}"),
            BuildError::Wind(error) => write!(f, "{error}"),
        }
    }
}

impl Error for BuildError {}

impl From<ReliefError> for BuildError {
    fn from(error: ReliefError) -> Self {
        Self::Relief(error)
    }
}

impl From<WorldError> for BuildError {
    fn from(error: WorldError) -> Self {
        Self::World(error)
    }
}

/// Builds the world of `state`, `body`'s state at its own date (`state.age`:
/// the present's keyframe or a date asked, #314; made by system engine
/// `engine`, drawn with `seed`), on `grid`; `present` is the same body's
/// state at its present (`state` itself there), from which its plates
/// have drifted ([`relief::generate_at`]). The
/// relief eroded by its rivers (as [`eroded_relief`]: a first climate runs
/// on the relief for the erosion), then the climate and surface fields
/// of `climate_outcome` on the eroded relief;
/// without a zonal climate, the liquid of `surface::liquid` is the only
/// surface field. The named biome of [`surface::biomes`] is read from
/// those fields, last.
///
/// A giant or a mini-Neptune has no ground: its world holds the fields of
/// [`wind::fields`], [`cloud::fields`] and [`storm::field`] alone, with no
/// note.
///
/// The notes are the non-fatal outcomes, in this order:
/// [`Note::NoZonalProfile`] when the keyframe has no zonal
/// climate, [`Note::DriftPastReach`] when the plates have drifted for
/// longer than [`relief::DRIFT_REACH_MYR`], then those of `climate_outcome`. Empty when there is none.
///
/// # Errors
///
/// [`BuildError::Relief`] for a body without a solid surface that is no
/// giant, [`BuildError::Wind`] for a giant whose winds or clouds cannot be read,
/// [`BuildError::Climate`] for an unknown gas or ice edge,
/// [`BuildError::Surface`] for a fatal surface outcome.
pub fn build(
    state: &PlanetState,
    present: &PlanetState,
    seed: Seed,
    grid: Grid,
    body: Designation,
    engine: EngineVersion,
) -> Result<(World, Vec<Note>), BuildError> {
    if state.surface.is_none()
        && let Some(kind) = wind::cold_winds(state).map_err(BuildError::Wind)?
    {
        let winds = wind::winds(state, kind).map_err(BuildError::Wind)?;
        let clouds = cloud::clouds(state, kind).ok_or(BuildError::Wind(WindError::OutOfDomain))?;
        let storms = storm::cells(&storm::storms(state, &winds, seed), &grid);
        let fields = wind::fields(&winds, &grid)
            .into_iter()
            .chain(cloud::fields(&clouds, &winds, &storms, &grid))
            .chain([storm::field(&storms)]);
        let mut world = World::new(grid, body, *state.age.value(), engine, ENGINE_VERSION);
        for (id, field) in fields {
            world.insert(id, field)?;
        }
        return Ok((world, Vec::new()));
    }
    let forcing = Forcing::read(state);
    let mut notes = zonal_note(&forcing);
    let surface = surface_forcing(state)?;
    let offset = relief::drift_myr(state, present);
    notes.extend(drift_note(offset));
    let mut relief = relief::generate_drifted(state, offset, seed, &grid)?;
    erode_relief(state, &grid, &mut relief)?;
    let radius = Metre::from(*state.bulk.radius.value());
    let (climate, said) = climate_outcome(
        forcing,
        &grid,
        radius,
        &relief.height.values,
        &relief.sea.values,
        *state.year.value(),
        surface
            .as_ref()
            .map(|surface| (surface, relief.cones.as_slice())),
    )?;
    notes.extend(said);
    let mut world = World::new(grid, body, *state.age.value(), engine, ENGINE_VERSION);
    world.insert(FieldId(Code::of(HEIGHT)), relief.height)?;
    world.insert(FieldId(Code::of(SEA)), relief.sea)?;
    if let Some(terrain) = relief.terrain {
        world.insert(FieldId(Code::of(TERRAIN)), terrain)?;
    }
    for (id, field) in climate {
        world.insert(id, field)?;
    }
    // `layers` stores the liquid with the others; without steps (no zonal
    // climate) the liquid is all the surface holds, and only the sea's:
    // no lake has a balance (#773).
    if let Some(surface) = &surface
        && world.field(&FieldId(Code::of(LIQUID))).is_none()
    {
        let Some(Values::U8(sea)) = world.field(&FieldId(Code::of(SEA))).map(|f| &f.values) else {
            unreachable!("the relief stores its sea mask as u8")
        };
        let (id, field) = surface::liquid(surface, sea, &vec![false; sea.len()]);
        world.insert(id, field)?;
    }
    if let Some((id, field)) = surface::biomes(&world) {
        world.insert(id, field)?;
    }
    // A programming error, not a runtime one: caught by the debug tests
    // (the climate test checks its fields against the list too).
    debug_assert!(
        world
            .fields()
            .all(|(id, _)| crate::FIELDS.contains(&id.0.as_str())),
        "a field missing from world::FIELDS"
    );
    Ok((world, notes))
}

/// The relief of `state` on `grid` ([`relief::generate`]), eroded by
/// its rivers ([`surface::erode`]) where the pass runs (see
/// [`erosion_water`]): the relief [`build`] lays, before its climate.
/// The erodibility is the table's at the grid's cell size
/// ([`surface::erodibility`]) times the factor of its liquid and gravity
/// ([`gravity_factor`], liquid water: the only liquid that runs, #1343).
///
/// # Errors
///
/// As [`build`].
pub fn eroded_relief(state: &PlanetState, seed: Seed, grid: &Grid) -> Result<Relief, BuildError> {
    let mut relief = relief::generate(state, seed, grid)?;
    erode_relief(state, grid, &mut relief)?;
    Ok(relief)
}

/// [`Note::DriftPastReach`] when the plates have drifted `offset` Myr,
/// farther than [`relief::DRIFT_REACH_MYR`] either way.
fn drift_note(offset: f64) -> Option<Note> {
    (offset.abs() > relief::DRIFT_REACH_MYR).then_some(Note::DriftPastReach { myr: offset })
}

/// Erodes `relief`, drawn by [`relief::generate`] (or
/// [`relief::generate_at`]) for `state` on `grid`,
/// as [`eroded_relief`] does: a census that keeps the relief before and
/// after the pass draws it once (#1362).
///
/// # Errors
///
/// As [`eroded_relief`].
pub fn erode_relief(
    state: &PlanetState,
    grid: &Grid,
    relief: &mut Relief,
) -> Result<(), BuildError> {
    let surface = surface_forcing(state)?;
    let radius = Metre::from(*state.bulk.radius.value());
    if let Some((water, gravity)) = erosion_water(
        &Forcing::read(state),
        surface.as_ref(),
        grid,
        radius,
        relief,
    )? {
        let erodibility = surface::erodibility(relief::cell_length(grid, radius))
            * gravity_factor(LIQUID_WATER_DENSITY.0, gravity);
        let Some(ocean_share) = relief::Forcing::read(state)?.ocean_share else {
            unreachable!("a relief with a sea of water has an ocean share")
        };
        erode(relief, grid, radius, &water, erodibility, ocean_share);
    }
    Ok(())
}

/// The surface's forcing of `state`; `None` for a body without a
/// surface, which keeps its other fields.
fn surface_forcing(state: &PlanetState) -> Result<Option<surface::Forcing>, BuildError> {
    match surface::Forcing::read(state) {
        Ok(forcing) => Ok(Some(forcing)),
        Err(SurfaceError::NoSurface) => Ok(None),
        Err(error) => Err(BuildError::Surface(error)),
    }
}

/// What the erosion of `relief` reads of its first climate
/// ([`surface::water`]), with the year in seconds, and the gravity
/// (m s⁻²); `None` (no erosion) without a zonal climate, a surface where
/// water can be liquid ([`surface::Forcing::can_be_liquid`]), a water
/// cycle, a sea or land, or when the surface liquid
/// ([`surface::Forcing::liquid`]) is not water: the erosion by other
/// liquids waits on its study (#1343).
///
/// # Errors
///
/// [`BuildError::Climate`] or [`BuildError::Surface`] for a climate the
/// surface cannot read (as [`climate_outcome`]).
fn erosion_water(
    forcing: &Result<Forcing, ClimateError>,
    surface: Option<&surface::Forcing>,
    grid: &Grid,
    radius: Metre,
    relief: &Relief,
) -> Result<Option<(surface::Water, f64)>, BuildError> {
    let (Ok(forcing), Some(surface)) = (forcing, surface) else {
        return Ok(None);
    };
    let (Values::F32(height), Values::U8(sea)) = (&relief.height.values, &relief.sea.values) else {
        unreachable!("the relief stores its height as f32 and its sea mask as u8")
    };
    if !surface.can_be_liquid
        || surface.liquid != Some(LiquidKind::Water)
        || !sea.contains(&1)
        || !sea.contains(&0)
    {
        return Ok(None);
    }
    let (steps, Some(rain)) = climate::steps_and_rain(forcing, grid, radius, height, sea) else {
        return Ok(None);
    };
    let (precipitation_mm, pet_mm, ice) = surface::water(
        surface, forcing, grid, &steps, &rain, sea,
    )
    .map_err(|error| match error {
        SurfaceError::Climate(error) => BuildError::Climate(error),
        error => BuildError::Surface(error),
    })?;
    let water = surface::Water {
        precipitation_mm,
        pet_mm,
        ice,
        year_seconds: Second::from(surface.year).0,
    };
    Ok(Some((water, forcing.gravity.0)))
}

/// Erodes `relief` ([`surface::erode`]) at `erodibility`, then places the
/// sea back in its basin at `ocean_share` ([`relief::move_sea`]).
fn erode(
    relief: &mut Relief,
    grid: &Grid,
    radius: Metre,
    water: &surface::Water,
    erodibility: f64,
    ocean_share: Fraction,
) {
    let (Values::F32(height), Values::U8(sea)) =
        (&mut relief.height.values, &mut relief.sea.values)
    else {
        unreachable!("the relief stores its height as f32 and its sea mask as u8")
    };
    let Some(mut eroded) = surface::erode(grid, radius.0, height, sea, water, erodibility) else {
        return;
    };
    relief::move_sea(grid, &mut eroded, ocean_share, sea);
    *height = eroded;
}

/// The erodibility at which the relief of `state` on `grid` erodes at
/// Earth's mean rate at the start of the pass, before the factor of its
/// liquid and gravity: the fit of the erodibility table
/// (`docs/science/erosion.md`, "Calibrations"), for the tier-3 test that
/// checks it. `None` where the pass does not run.
///
/// # Errors
///
/// As [`build`].
#[doc(hidden)]
pub fn erodibility_fit(
    state: &PlanetState,
    seed: Seed,
    grid: &Grid,
) -> Result<Option<f64>, BuildError> {
    let forcing = Forcing::read(state);
    let surface = surface_forcing(state)?;
    let relief = relief::generate(state, seed, grid)?;
    let radius = Metre::from(*state.bulk.radius.value());
    let Some((water, gravity)) = erosion_water(&forcing, surface.as_ref(), grid, radius, &relief)?
    else {
        return Ok(None);
    };
    let (Values::F32(height), Values::U8(sea)) = (&relief.height.values, &relief.sea.values) else {
        unreachable!("the relief stores its height as f32 and its sea mask as u8")
    };
    Ok(surface::fit(grid, radius.0, height, sea, &water)
        .map(|k| k / gravity_factor(LIQUID_WATER_DENSITY.0, gravity)))
}

/// [`Note::NoZonalProfile`] when the forcing says so, else none.
fn zonal_note(forcing: &Result<Forcing, ClimateError>) -> Vec<Note> {
    match forcing {
        Err(ClimateError::NoZonalProfile) => vec![Note::NoZonalProfile],
        _ => Vec::new(),
    }
}

/// The climate fields and the notes of [`climate_outcome`].
type Outcome = (Vec<(FieldId, Field)>, Vec<Note>);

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
///   [`Note::PrecipitationClamped`] when some cells were clamped;
///   [`Note::NoWaterCycle`] otherwise;
/// - with a `surface` forcing (and the volcanoes' `cones`), the fields
///   and notes of [`surface::layers`] ([`Note::NoPlants`],
///   [`Note::NoOutlet`]).
///
/// # Errors
///
/// [`BuildError::Climate`] for an unknown gas or ice edge,
/// [`BuildError::Surface`] for a fatal surface outcome.
fn climate_outcome(
    forcing: Result<Forcing, ClimateError>,
    grid: &Grid,
    radius: Metre,
    height: &Values,
    sea: &Values,
    year: Day,
    surface: Option<(&surface::Forcing, &[f32])>,
) -> Result<Outcome, BuildError> {
    let forcing = match forcing {
        Ok(forcing) => forcing,
        Err(ClimateError::NoZonalProfile) => return Ok((Vec::new(), Vec::new())),
        Err(error) => return Err(BuildError::Climate(error)),
    };
    let (Values::F32(height), Values::U8(sea)) = (height, sea) else {
        unreachable!("the relief stores its height as f32 and its sea mask as u8")
    };
    let (steps, rain) = climate::steps_and_rain(&forcing, grid, radius, height, sea);
    let seasons = climate::seasons(&steps, year);
    let (mut fields, mut notes, seasons) = match seasons
        .and_then(|seasons| Ok((climate::fields(&seasons, &forcing, grid, sea)?, seasons)))
    {
        Ok((fields, seasons)) => (Vec::from(fields), Vec::new(), Some(seasons)),
        Err(ClimateError::TemperatureOutOfRange { cell, kelvin }) => (
            Vec::new(),
            vec![Note::TemperatureOutOfRange { cell, kelvin }],
            None,
        ),
        Err(error) => return Err(BuildError::Climate(error)),
    };
    match &rain {
        None => notes.push(Note::NoWaterCycle),
        Some(rain) => {
            let wetness = climate::wetness(rain);
            let (rain_fields, cells) = climate::precipitation_fields(&wetness);
            fields.extend(rain_fields);
            if let Some(seasons) = &seasons {
                let halves = climate::halves(rain, &seasons.summer);
                fields.extend(climate::half_fields(&halves));
                fields.push(climate::koppen(seasons, &wetness, &halves, sea));
            }
            if cells > 0 {
                notes.push(Note::PrecipitationClamped { cells });
            }
        }
    }
    if let Some((surface, cones)) = surface {
        let layers = surface::layers(
            surface,
            &forcing,
            grid,
            radius,
            &steps,
            rain.as_ref(),
            height,
            sea,
            cones,
        )
        .map_err(|error| match error {
            SurfaceError::Climate(error) => BuildError::Climate(error),
            error => BuildError::Surface(error),
        })?;
        fields.extend(layers.fields);
        notes.extend(layers.notes);
    }
    Ok((fields, notes))
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
