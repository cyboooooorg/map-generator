//! Export of a world: its file and the PNG projection of one field.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use catalogue::SystemId;
use timeline::Code;
use world::climate::SEA_ICE;
use world::cloud::{BLUE, GREEN, RED};
use world::relief::SEA;
use world::surface::{LIQUID, SNOW_SEASON, VEGETATION};
use world::{FieldId, Raster, World, WorldError, project};

use crate::png::{LAND, Ramp, SEA_PIXEL, encode_png, encode_reflectance};
use crate::store::paths::export_stem;
use crate::store::write_atomic;
use crate::world_codec::encode;

/// The files an export wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    /// The world file, `<slug>-<id8>-n<grid>-<date>.world`.
    pub world: PathBuf,
    /// The projection, `<slug>-<id8>-n<grid>-<date>-<field code>.png`.
    pub png: PathBuf,
}

/// Why an export failed.
#[derive(Debug)]
pub enum ExportError {
    /// A file or directory could not be written.
    Io(io::Error),
    /// The field could not be projected.
    World(WorldError),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::Io(error) => write!(f, "adapters.export.io: {error}"),
            ExportError::World(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ExportError {}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> ExportError {
        ExportError::Io(error)
    }
}

impl From<WorldError> for ExportError {
    fn from(error: WorldError) -> ExportError {
        ExportError::World(error)
    }
}

/// Writes `world` of system `system` with its `notes` (one MGWORLD file)
/// and the PNG of `field` (`width` pixels wide, coloured through `ramp`)
/// under `out`, creating it when missing. The names carry the body, the
/// first 8 hex digits of the system's id, the grid's subdivision count
/// and the 16 hex digits of the date's bits
/// (`MGS-12345-b-0123abcd-n64-4012147ae147ae14.world`), so exports of
/// another system, grid or date never replace each other.
///
/// The projections (of the field and, for the fields below, of the sea
/// mask) are made first: when one fails, nothing is created. The PNG is
/// written before the `.world`.
///
/// The sea ice is 0 on land as on open sea: the land pixels of the sea
/// mask's projection are set to [`LAND`] so the sea ice's ramp draws them
/// apart.
///
/// The snow season and the vegetation are 0 on the sea as on bare land:
/// the sea pixels are set to [`SEA_PIXEL`] so their ramps draw the sea.
///
/// Those three fields need the sea mask: a world without it fails with
/// [`ExportError::World`] instead of drawing the sea as land.
///
/// # Panics
///
/// When `width` is zero or odd (the projection of [`world::project`]
/// needs an even, non-zero width).
pub fn export(
    out: &Path,
    world: &World,
    notes: &[String],
    system: SystemId,
    field: &FieldId,
    width: u32,
    ramp: &Ramp,
) -> Result<Exported, ExportError> {
    let stem = format!(
        "{}-n{}-{:016x}",
        export_stem(system, world.body()),
        world.grid().n(),
        world.date().0.to_bits()
    );
    let world_path = out.join(format!("{stem}.world"));
    let png_path = out.join(format!("{stem}-{}.png", field.0.as_str()));
    // The PNG first: a failure of the second write leaves a PNG alone,
    // never a `.world` whose PNG is missing.
    let png = if ramp.own_colours() {
        let channel = |code| project(world, &FieldId(Code::of(code)), width);
        encode_reflectance(&[channel(RED)?, channel(GREEN)?, channel(BLUE)?])
    } else {
        encode_png(&masked(world, field, width)?, ramp)
    };
    write_atomic(&png_path, &png)?;
    write_atomic(&world_path, &encode(world, notes))?;
    Ok(Exported {
        world: world_path,
        png: png_path,
    })
}

/// The projection of `field`, its sea or its land marked for the ramp where
/// the field says nothing of it.
fn masked(world: &World, field: &FieldId, width: u32) -> Result<Raster, WorldError> {
    let mut raster = project(world, field, width)?;
    if field.0.as_str() == SEA_ICE {
        let sea = project(world, &FieldId(Code::of(SEA)), width)?;
        for (pixel, sea) in raster.values.iter_mut().zip(&sea.values) {
            if *sea == 0.0 {
                *pixel = LAND;
            }
        }
    }
    // The sea and the lakes (#1298) alike: every cell under a liquid.
    if matches!(field.0.as_str(), SNOW_SEASON | VEGETATION) {
        let liquid = project(world, &FieldId(Code::of(LIQUID)), width)?;
        for (pixel, liquid) in raster.values.iter_mut().zip(&liquid.values) {
            if *liquid != 0.0 {
                *pixel = SEA_PIXEL;
            }
        }
    }
    Ok(raster)
}
