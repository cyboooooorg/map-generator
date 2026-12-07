//! The named biomes of the map: a name for what the climate class and
//! the surface layers of a cell say.
//!
//! Reference: `docs/science/biomes.md` (study
//! [61](https://github.com/cyboooooorg/map-generator/wiki/61-named-biomes)).
//! The formations are Bailey (1980)'s divisions, each keyed on a Köppen
//! type, extended to the classes sharing its letters (study 61, § 2.3).

use crate::koppen::Class;
use crate::surface::Material;

/// Source: Sulla-Menashe & Friedl (2022), MODIS C6.1 Land Cover Type
/// User Guide, Table 3, IGBP class 16 "Barren": "less than 10%
/// vegetation". A land cell whose plant cover is under it is bare.
pub const BARE_COVER: f64 = 0.1;

/// A named biome, coded 0 to 20 in the order of study 61, § 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Biome {
    /// Land with no material layer.
    None = 0,
    /// A sea of water.
    Ocean,
    /// A sea of water inside the ice edge.
    SeaIce,
    /// A sea of hydrocarbons.
    HydrocarbonSea,
    /// A sea of nitrogen.
    NitrogenSea,
    /// A sea of lava.
    LavaSea,
    /// Land under ice.
    IceSheet,
    /// The salt of a dry closed basin.
    SaltFlat,
    /// Young lava.
    LavaFlows,
    /// Regolith.
    RegolithPlain,
    /// Soil under an arid desert climate (BW).
    Desert,
    /// Soil with almost no plants.
    BareGround,
    /// Af, Am.
    TropicalRainforest,
    /// Aw.
    Savanna,
    /// BS.
    Steppe,
    /// Cs.
    MediterraneanScrub,
    /// Cfa, Cwa.
    SubtropicalForest,
    /// Cfb, Cfc, Cwb, Cwc.
    OceanicForest,
    /// D with a hot or warm summer.
    ContinentalForest,
    /// D with a cold summer or a very cold winter.
    Taiga,
    /// ET.
    Tundra,
}

impl Biome {
    /// Every biome, in the order of their codes.
    pub const ALL: [Biome; 21] = {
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

    /// The biome's code, 0 to 20.
    #[must_use]
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The biome of a code, `None` above 20.
    #[must_use]
    pub fn from_code(code: u8) -> Option<Biome> {
        Biome::ALL.get(usize::from(code)).copied()
    }

    /// The biome's kebab-case code, such as `"oceanic-forest"`.
    #[must_use]
    pub fn name(self) -> &'static str {
        use Biome::*;
        match self {
            None => "none",
            Ocean => "ocean",
            SeaIce => "sea-ice",
            HydrocarbonSea => "hydrocarbon-sea",
            NitrogenSea => "nitrogen-sea",
            LavaSea => "lava-sea",
            IceSheet => "ice-sheet",
            SaltFlat => "salt-flat",
            LavaFlows => "lava-flows",
            RegolithPlain => "regolith-plain",
            Desert => "desert",
            BareGround => "bare-ground",
            TropicalRainforest => "tropical-rainforest",
            Savanna => "savanna",
            Steppe => "steppe",
            MediterraneanScrub => "mediterranean-scrub",
            SubtropicalForest => "subtropical-forest",
            OceanicForest => "oceanic-forest",
            ContinentalForest => "continental-forest",
            Taiga => "taiga",
            Tundra => "tundra",
        }
    }
}

/// The formation of a climate class: Bailey (1980)'s division keyed on
/// it, or on the letters it shares with one (study 61, § 2.3). EF has
/// none: its land is bare.
#[must_use]
pub fn formation(class: Class) -> Biome {
    use Class::*;
    match class {
        Af | Am => Biome::TropicalRainforest,
        Aw => Biome::Savanna,
        BWh | BWk => Biome::Desert,
        BSh | BSk => Biome::Steppe,
        Csa | Csb | Csc => Biome::MediterraneanScrub,
        Cfa | Cwa => Biome::SubtropicalForest,
        Cfb | Cfc | Cwb | Cwc => Biome::OceanicForest,
        Dsa | Dsb | Dwa | Dwb | Dfa | Dfb => Biome::ContinentalForest,
        Dsc | Dsd | Dwc | Dwd | Dfc | Dfd => Biome::Taiga,
        ET => Biome::Tundra,
        EF => Biome::BareGround,
    }
}

/// The biome of a land cell from its material, its class (none without
/// one) and its plant cover (none without a vegetation layer): the
/// material first, then a desert under BW at any cover, bare ground
/// without a class or under [`BARE_COVER`], else the class's
/// [`formation`]. Sand follows the soil until it is laid (#924).
#[must_use]
pub fn land(material: Material, class: Option<Class>, cover: Option<f64>) -> Biome {
    match material {
        Material::Ice => return Biome::IceSheet,
        Material::Salt => return Biome::SaltFlat,
        Material::Rock => return Biome::LavaFlows,
        Material::Regolith => return Biome::RegolithPlain,
        Material::Soil | Material::Sand => {}
    }
    match class.map(formation) {
        Some(Biome::Desert) => Biome::Desert,
        Some(biome) if cover.is_some_and(|c| c >= BARE_COVER) => biome,
        _ => Biome::BareGround,
    }
}

#[cfg(test)]
#[path = "biome_tests.rs"]
mod tests;
