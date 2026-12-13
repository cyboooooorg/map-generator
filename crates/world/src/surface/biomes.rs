//! The named biome of each cell, read from the fields the climate and
//! the surface layers stored (study 61; `science::biome`).

use science::biome::{Biome, land};
use timeline::{Code, LiquidKind};

use super::fields::{LIQUID, LIQUIDS, MATERIAL, SEA_CODE, VEGETATION, material_from_code};
use crate::climate::{KOPPEN, SEA_ICE, class_from_code};
use crate::fields::{Field, FieldId, Storage, Values, World};
use crate::relief::SEA;

/// The named biome: `science::biome::Biome`'s [`biome_code`], 0 to 21.
pub const BIOME: &str = "surface.biome";

/// Definition: the biomes in the order of their codes, in the order of
/// study 61, § 5, then the lake (Wiki study 80 § 8): a biome's code is
/// its place here.
pub const BIOMES: [Biome; 22] = {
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
        Lake,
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
        Lake => 21,
    }
}

/// The biome of a code, `None` above 21.
#[must_use]
pub fn biome_from_code(code: u8) -> Option<Biome> {
    BIOMES.get(usize::from(code)).copied()
}

/// The biome field of a world, from its stored `surface.liquid`,
/// `climate.sea-ice`, `surface.material`, `climate.koppen` and
/// `surface.vegetation`, and `relief.sea`; `None` when the world has no
/// `surface.liquid` (no surface). A sea cell is named by its liquid
/// (water inside the ice edge is sea ice), a liquid off the sea is a
/// [`Biome::Lake`]; a land cell is named by [`land`], or
/// [`Biome::None`] without a material layer.
pub fn biomes(world: &World) -> Option<(FieldId, Field)> {
    let get = |code| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
    let liquid = get(LIQUID)?;
    let on_sea = get(SEA);
    let sea_ice = get(SEA_ICE);
    let material = get(MATERIAL);
    let class = get(KOPPEN);
    let cover = get(VEGETATION);
    let values = (0..liquid.len())
        .map(|k| {
            let l = liquid.get_f32(k) as usize;
            if l > 0 && on_sea.is_some_and(|s| s.get_f32(k) == 0.0) {
                return Biome::Lake;
            }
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
                material_from_code(code).expect("a stored material code"),
                class.and_then(|c| class_from_code(c.get_f32(k) as u8)),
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
