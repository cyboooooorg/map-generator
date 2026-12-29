//! The binary layout of a cached world, little-endian:
//!
//! ```text
//! b"MGWORLD4"  u32 engine  u32 world engine
//! u16 len + designation text  u64 date (the bits of its f64, Gyr)
//! u32 grid n   u32 field count
//! per field, in code order:
//!   u16 len + code text, u8 type (0 F32, 1 U16, 2 U8),
//!   u8 categorical (0/1), u8 storage (0 exact, 1 U16 then f32 min, f32 max)
//! then the values of each field, one per cell
//! then u32 note count, per note: u16 len + note text
//! ```
//!
//! The notes are those [`world::build`] returned with the world, rendered
//! by [`render_note`] as the CLI prints them (`code` or
//! `code: key=value, ...`): a cache hit reads them back instead of
//! recomputing them.
//!
//! An `F32` field with `Storage::U16` is written as `u16`
//! (`round((v - min) / (max - min) * 65535)`, clamped): the file keeps
//! what the field is allowed to lose, and no more.

use std::fmt;

use science::units::Gyr;
use timeline::{Code, Designation, EngineVersion, WorldEngine};
use world::{Field, FieldId, Grid, MAX_N, Note, Storage, Values, World, WorldError};

/// The text of a build note, stored in the world file and printed by the
/// CLI: the note's code, then its parameters as `key=value` pairs.
pub fn render_note(note: &Note) -> String {
    match note {
        Note::NoZonalProfile => "world.climate.no-zonal-profile".to_string(),
        Note::TemperatureOutOfRange { cell, kelvin } => {
            format!("world.climate.temperature-out-of-range: cell={cell}, kelvin={kelvin}")
        }
        Note::NoWaterCycle => "world.climate.no-water-cycle".to_string(),
        Note::PrecipitationClamped { cells } => {
            format!("world.climate.precipitation-clamped: cells={cells}")
        }
        Note::NoPlants => "world.surface.no-plants".to_string(),
        Note::NoOutlet => "world.surface.no-outlet".to_string(),
        Note::DriftPastReach { myr } => format!("world.relief.drift-past-reach: myr={myr}"),
    }
}

/// [`render_note`] of each of `notes`, in order.
pub fn render_notes(notes: &[Note]) -> Vec<String> {
    notes.iter().map(render_note).collect()
}

/// The file magic. Change it (`MGWORLD4`, ...) whenever the layout above
/// changes: an old file then reads as another file (a cache miss), never
/// as a damaged one.
const MAGIC: &[u8; 8] = b"MGWORLD4";

/// Why a world file could not be decoded.
#[derive(Debug)]
pub enum CodecError {
    /// The file does not start with the world magic.
    Magic,
    /// The file ends before the layout does.
    Truncated,
    /// The bytes do not describe a valid world: `reason` names the part
    /// that is wrong, as a code (`grid-size`, `trailing-bytes`...).
    Invalid(String),
    /// The fields decoded, but the world refused one of them.
    World(WorldError),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::Magic => write!(f, "adapters.codec.magic"),
            CodecError::Truncated => write!(f, "adapters.codec.truncated"),
            CodecError::Invalid(reason) => write!(f, "adapters.codec.invalid: reason={reason}"),
            CodecError::World(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for CodecError {}

fn put_text(out: &mut Vec<u8>, text: &str) {
    // Codes and designations are short; a longer text cannot occur.
    let len = u16::try_from(text.len()).expect("text longer than 65535 bytes");
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(text.as_bytes());
}

/// The quantization step count of `Storage::U16`, owned by `world`.
const STEPS: f32 = Storage::STEPS;

/// The bytes of `world` and its `notes`.
///
/// # Panics
///
/// When a text is longer than 65 535 bytes, the field or note count does
/// not fit a `u32`, or the grid is above `MAX_N` (the decoder refuses it):
/// none can come out of the generator.
pub fn encode(world: &World, notes: &[String]) -> Vec<u8> {
    assert!(world.grid().n() <= MAX_N, "grid above the cell cap");
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&world.engine().0.to_le_bytes());
    out.extend_from_slice(&world.world_engine().0.to_le_bytes());
    put_text(&mut out, &world.body().to_string());
    out.extend_from_slice(&world.date().0.to_bits().to_le_bytes());
    out.extend_from_slice(&world.grid().n().to_le_bytes());
    let count = u32::try_from(world.fields().count()).expect("field count");
    out.extend_from_slice(&count.to_le_bytes());
    for (id, field) in world.fields() {
        put_text(&mut out, id.0.as_str());
        out.push(match field.values {
            Values::F32(_) => 0,
            Values::U16(_) => 1,
            Values::U8(_) => 2,
        });
        out.push(u8::from(field.categorical));
        match field.storage {
            Storage::Exact => out.push(0),
            Storage::U16 { min, max } => {
                out.push(1);
                out.extend_from_slice(&min.to_le_bytes());
                out.extend_from_slice(&max.to_le_bytes());
            }
        }
    }
    for (_, field) in world.fields() {
        match (&field.values, field.storage) {
            (Values::F32(values), Storage::U16 { min, max }) => {
                for v in values {
                    let t = Storage::quantize(min, max, *v);
                    // `t` is in 0..=65535 (NaN becomes 0).
                    out.extend_from_slice(&(t as u16).to_le_bytes());
                }
            }
            (Values::F32(values), Storage::Exact) => {
                for v in values {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            (Values::U16(values), _) => {
                for v in values {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            (Values::U8(values), _) => out.extend_from_slice(values),
        }
    }
    let count = u32::try_from(notes.len()).expect("note count");
    out.extend_from_slice(&count.to_le_bytes());
    for note in notes {
        put_text(&mut out, note);
    }
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
        if self.bytes.len() < n {
            return Err(CodecError::Truncated);
        }
        let (head, tail) = self.bytes.split_at(n);
        self.bytes = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, CodecError> {
        Ok(self.array::<1>()?[0])
    }

    fn u16(&mut self) -> Result<u16, CodecError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    fn u32(&mut self) -> Result<u32, CodecError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn u64(&mut self) -> Result<u64, CodecError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    fn f32(&mut self) -> Result<f32, CodecError> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    fn text(&mut self) -> Result<String, CodecError> {
        let len = usize::from(self.u16()?);
        String::from_utf8(self.take(len)?.to_vec())
            .map_err(|_| CodecError::Invalid("text-utf8".to_string()))
    }
}

fn invalid(why: &str) -> CodecError {
    CodecError::Invalid(why.to_string())
}

/// What a field's header says, before its values.
struct Header {
    id: FieldId,
    kind: u8,
    categorical: bool,
    storage: Storage,
}

/// The world in `bytes`, and its notes.
///
/// # Errors
///
/// `Magic` for another file, `Truncated` when it ends early, `Invalid`
/// for anything else that is not a world (trailing bytes included).
pub fn decode(bytes: &[u8]) -> Result<(World, Vec<String>), CodecError> {
    if bytes.len() < MAGIC.len() {
        return Err(if MAGIC.starts_with(bytes) {
            CodecError::Truncated
        } else {
            CodecError::Magic
        });
    }
    let mut r = Reader { bytes };
    if r.take(MAGIC.len())? != MAGIC {
        return Err(CodecError::Magic);
    }
    let engine = EngineVersion(r.u32()?);
    let world_engine = WorldEngine(r.u32()?);
    let body: Designation = r.text()?.parse().map_err(|_| invalid("designation"))?;
    let date = Gyr(f64::from_bits(r.u64()?));
    if !date.0.is_finite() {
        return Err(invalid("date"));
    }
    let n = r.u32()?;
    if n == 0 || n > MAX_N {
        return Err(invalid("grid-size"));
    }
    let count = r.u32()?;
    let mut headers = Vec::new();
    for _ in 0..count {
        let id = FieldId(Code::new(r.text()?).map_err(|_| invalid("field-code"))?);
        let kind = r.u8()?;
        let categorical = match r.u8()? {
            0 => false,
            1 => true,
            _ => return Err(invalid("categorical-flag")),
        };
        let storage = match r.u8()? {
            0 => Storage::Exact,
            1 => Storage::U16 {
                min: r.f32()?,
                max: r.f32()?,
            },
            _ => return Err(invalid("storage")),
        };
        headers.push(Header {
            id,
            kind,
            categorical,
            storage,
        });
    }
    // Nothing is allocated from the header before the file proves it
    // holds the values: the bytes left must cover every field.
    let cells = 6 * (n as usize).pow(2);
    let mut needed = 0usize;
    for header in &headers {
        let size = match (header.kind, header.storage) {
            (0, Storage::Exact) => 4,
            (0, Storage::U16 { .. }) | (1, _) => 2,
            (2, _) => 1,
            _ => return Err(invalid("field-type")),
        };
        needed = needed.saturating_add(cells.saturating_mul(size));
    }
    if r.bytes.len() < needed {
        return Err(CodecError::Truncated);
    }
    let grid = Grid::new(n);
    let mut world = World::new(grid, body, date, engine, world_engine);
    for header in headers {
        let values = match (header.kind, header.storage) {
            (0, Storage::U16 { min, max }) => {
                let raw = r.take(cells * 2)?;
                Values::F32(
                    raw.as_chunks::<2>()
                        .0
                        .iter()
                        .map(|c| {
                            let q = f32::from(u16::from_le_bytes(*c));
                            min + q / STEPS * (max - min)
                        })
                        .collect(),
                )
            }
            (0, Storage::Exact) => Values::F32(
                r.take(cells * 4)?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| f32::from_le_bytes(*c))
                    .collect(),
            ),
            (1, _) => Values::U16(
                r.take(cells * 2)?
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_le_bytes(*c))
                    .collect(),
            ),
            (2, _) => Values::U8(r.take(cells)?.to_vec()),
            _ => return Err(invalid("field-type")),
        };
        world
            .insert(
                header.id,
                Field {
                    values,
                    categorical: header.categorical,
                    storage: header.storage,
                },
            )
            .map_err(CodecError::World)?;
    }
    // Each note takes at least its 2 length bytes, so the file bounds
    // the count: nothing is allocated from it up front.
    let count = r.u32()?;
    let mut notes = Vec::new();
    for _ in 0..count {
        notes.push(r.text()?);
    }
    if !r.bytes.is_empty() {
        return Err(invalid("trailing-bytes"));
    }
    Ok((world, notes))
}
