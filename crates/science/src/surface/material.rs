//! The materials a surface layer is made of, and their codes.
//!
//! Reference: `docs/science/surface-layers.md`, "Regolith and rock"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)).

use crate::units::Gyr;

/// Definition: the code of the sea in a material layer, 0; the materials
/// start at 1.
pub const SEA_CODE: u8 = 0;

/// Calibration: the age under which a surface is young lava, 0.75 Gyr,
/// Venus's mean surface age (~750 Ma; Schaber et al. 1992, McKinnon et al.
/// 1997, quoted by Kane et al. 2019); see the page, "Regolith and rock".
pub const YOUNG_LAVA: Gyr = Gyr(0.75);

/// What covers the ground of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// Ice.
    Ice = 1,
    /// Loose, weathered rock.
    Regolith = 2,
    /// Bare rock.
    Rock = 3,
    /// Soil.
    Soil = 4,
    /// Salt of a dry closed basin.
    Salt = 5,
    /// Sand.
    Sand = 6,
}

impl Material {
    /// Every material, in code order.
    pub const ALL: [Material; 6] = [
        Material::Ice,
        Material::Regolith,
        Material::Rock,
        Material::Soil,
        Material::Salt,
        Material::Sand,
    ];

    /// The material's code in a layer, never [`SEA_CODE`].
    #[must_use]
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The material's kebab-case name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Material::Ice => "ice",
            Material::Regolith => "regolith",
            Material::Rock => "rock",
            Material::Soil => "soil",
            Material::Salt => "salt",
            Material::Sand => "sand",
        }
    }
}

#[cfg(test)]
#[path = "material_tests.rs"]
mod tests;
