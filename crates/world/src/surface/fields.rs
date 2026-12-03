//! The stored surface fields.

use timeline::{Code, LiquidKind};

use super::Forcing;
use crate::fields::{Field, FieldId, Storage, Values};

/// The sea's liquid: 0 on land, else [`liquid_code`].
pub const LIQUID: &str = "surface.liquid";
/// The season the snow lies in.
pub const SNOW_SEASON: &str = "surface.snow-season";
/// What covers the ground.
pub const MATERIAL: &str = "surface.material";
/// The vegetation of the land.
pub const VEGETATION: &str = "surface.vegetation";

/// Definition: the liquids in the order of their codes (water,
/// hydrocarbons, nitrogen, lava).
pub const LIQUIDS: [LiquidKind; 4] = [
    LiquidKind::Water,
    LiquidKind::Hydrocarbons,
    LiquidKind::Nitrogen,
    LiquidKind::Lava,
];

/// Definition: the code of a liquid on the map, its place in [`LIQUIDS`]
/// plus 1 (0 is land); 0 for a kind the engine does not know.
pub fn liquid_code(kind: LiquidKind) -> u8 {
    LIQUIDS
        .iter()
        .position(|&k| k == kind)
        .map_or(0, |i| i as u8 + 1)
}

/// The liquid of each cell: the kind's code on the sea, 0 on land and
/// everywhere when the surface has no liquid.
pub fn liquid(forcing: &Forcing, sea: &[u8]) -> (FieldId, Field) {
    let code = forcing.liquid.map_or(0, liquid_code);
    let values = sea.iter().map(|&s| if s == 1 { code } else { 0 }).collect();
    (
        FieldId(Code::of(LIQUID)),
        Field {
            values: Values::U8(values),
            categorical: true,
            storage: Storage::Exact,
        },
    )
}
