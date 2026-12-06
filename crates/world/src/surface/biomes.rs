//! The named biome of each cell, read from the fields the climate and
//! the surface layers stored (study 61; `science::biome`).

use science::biome::{Biome, land};
use science::koppen::Class;
use science::surface::{Material, SEA_CODE};
use timeline::{Code, LiquidKind};

use super::fields::{LIQUID, LIQUIDS, MATERIAL, VEGETATION};
use crate::climate::{KOPPEN, SEA_ICE};
use crate::fields::{Field, FieldId, Storage, Values, World};

/// The named biome: `science::biome::Biome`'s code, 0 to 20.
pub const BIOME: &str = "surface.biome";

/// The biome field of a world, from its stored `surface.liquid`,
/// `climate.sea-ice`, `surface.material`, `climate.koppen` and
/// `surface.vegetation`; `None` when the world has no `surface.liquid`
/// (no surface). A sea cell is named by its liquid (water inside the
/// ice edge is sea ice); a land cell by [`land`], or
/// [`Biome::None`] without a material layer.
pub fn biomes(world: &World) -> Option<(FieldId, Field)> {
    let get = |code| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
    let liquid = get(LIQUID)?;
    let sea_ice = get(SEA_ICE);
    let material = get(MATERIAL);
    let class = get(KOPPEN);
    let cover = get(VEGETATION);
    let values = (0..liquid.len())
        .map(|k| {
            let l = liquid.get_f32(k) as usize;
            if l > 0 {
                return sea(LIQUIDS[l - 1], sea_ice.is_some_and(|i| i.get_f32(k) == 1.0));
            }
            let Some(code) = material.map(|m| m.get_f32(k) as u8) else {
                return Biome::None;
            };
            if code == SEA_CODE {
                return Biome::None;
            }
            land(
                Material::ALL[usize::from(code) - 1],
                class.and_then(|c| Class::from_code(c.get_f32(k) as u8)),
                cover.map(|c| f64::from(c.get_f32(k))),
            )
        })
        .map(Biome::code)
        .collect();
    Some((
        FieldId(Code::of(BIOME)),
        Field {
            values: Values::U8(values),
            categorical: true,
            storage: Storage::Exact,
        },
    ))
}

/// The biome of a sea of `liquid`.
fn sea(liquid: LiquidKind, iced: bool) -> Biome {
    match liquid {
        LiquidKind::Water if iced => Biome::SeaIce,
        LiquidKind::Water => Biome::Ocean,
        LiquidKind::Hydrocarbons => Biome::HydrocarbonSea,
        LiquidKind::Nitrogen => Biome::NitrogenSea,
        LiquidKind::Lava => Biome::LavaSea,
        // `LIQUIDS` holds only the four kinds above.
        _ => Biome::None,
    }
}

#[cfg(test)]
#[path = "biomes_tests.rs"]
mod tests;
