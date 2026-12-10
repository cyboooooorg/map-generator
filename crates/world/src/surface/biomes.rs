//! The named biome of each cell, read from the fields the climate and
//! the surface layers stored (study 61; `science::biome`).

use science::biome::{Biome, land};
use science::koppen::Class;
use science::surface::Material;
use timeline::{Code, LiquidKind};

use super::fields::{LIQUID, LIQUIDS, MATERIAL, SEA_CODE, VEGETATION};
use crate::climate::{KOPPEN, SEA_ICE};
use crate::fields::{Field, FieldId, Storage, Values, World};

/// The named biome: `science::biome::Biome`'s [`biome_code`], 0 to 20.
pub const BIOME: &str = "surface.biome";

/// Definition: the biomes in the order of their codes, in the order of
/// study 61, § 5: a biome's code is its place here.
pub const BIOMES: [Biome; 21] = {
    use Biome::*;
    [
        None,
        Ocean,
        SeaIce,
        HydrocarbonSea,
        NitrogenSea,
        LavaSea,
        IceSheet,
        SaltFlat,
        LavaFlows,
        RegolithPlain,
        Desert,
        BareGround,
        TropicalRainforest,
        Savanna,
        Steppe,
        MediterraneanScrub,
        SubtropicalForest,
        OceanicForest,
        ContinentalForest,
        Taiga,
        Tundra,
    ]
};

/// Definition: the code of a biome on the map, its place in [`BIOMES`].
#[must_use]
pub fn biome_code(biome: Biome) -> u8 {
    use Biome::*;
    match biome {
        None => 0,
        Ocean => 1,
        SeaIce => 2,
        HydrocarbonSea => 3,
        NitrogenSea => 4,
        LavaSea => 5,
        IceSheet => 6,
        SaltFlat => 7,
        LavaFlows => 8,
        RegolithPlain => 9,
        Desert => 10,
        BareGround => 11,
        TropicalRainforest => 12,
        Savanna => 13,
        Steppe => 14,
        MediterraneanScrub => 15,
        SubtropicalForest => 16,
        OceanicForest => 17,
        ContinentalForest => 18,
        Taiga => 19,
        Tundra => 20,
    }
}

/// The biome of a code, `None` above 20.
#[must_use]
pub fn biome_from_code(code: u8) -> Option<Biome> {
    BIOMES.get(usize::from(code)).copied()
}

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
        .map(biome_code)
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
