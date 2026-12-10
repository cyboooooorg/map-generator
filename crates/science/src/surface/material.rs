//! The materials a surface layer is made of. Their `u8` codes on the map
//! are `world::surface::material_code`.
//!
//! Reference: `docs/science/surface-layers.md`, "Regolith and rock"
//! (study [50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers)).

use crate::units::Gyr;

/// Calibration: the age under which a surface is young lava, 0.75 Gyr,
/// Venus's mean surface age (~750 Ma; Schaber et al. 1992, McKinnon et al.
/// 1997, quoted by Kane et al. 2019); see the page, "Regolith and rock".
pub const YOUNG_LAVA: Gyr = Gyr(0.75);

/// What covers the ground of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// Ice.
    Ice,
    /// Loose, weathered rock.
    Regolith,
    /// Bare rock.
    Rock,
    /// Soil.
    Soil,
    /// Salt of a dry closed basin.
    Salt,
    /// Sand.
    Sand,
}

impl Material {
    /// Every material.
    pub const ALL: [Material; 6] = [
        Material::Ice,
        Material::Regolith,
        Material::Rock,
        Material::Soil,
        Material::Salt,
        Material::Sand,
    ];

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
