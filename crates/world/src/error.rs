//! Errors of the world container: codes and numbers only, never prose.

use std::error::Error;
use std::fmt;

use timeline::Code;

/// Why a field was refused by a [`World`](crate::World).
#[derive(Clone, Debug, PartialEq)]
pub enum WorldError {
    /// The field does not hold one value per cell.
    WrongLength {
        /// The field's code.
        field: Code,
        /// The grid's cell count.
        expected: usize,
        /// The number of values given.
        found: usize,
    },
    /// A field with this code is already in the world.
    Duplicate(Code),
    /// A categorical field must hold integers (`U8` or `U16`).
    Categorical(Code),
    /// A field the reader needs is not in the world.
    Missing(Code),
    /// The storage mode does not fit the field (`U16` needs an `F32`
    /// field and a finite, non-empty range).
    Storage(Code),
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorldError::WrongLength {
                field,
                expected,
                found,
            } => write!(
                f,
                "world.wrong-length: field={}, expected={expected}, found={found}",
                field.as_str()
            ),
            WorldError::Duplicate(c) => write!(f, "world.duplicate: field={}", c.as_str()),
            WorldError::Categorical(c) => write!(f, "world.categorical: field={}", c.as_str()),
            WorldError::Missing(c) => write!(f, "world.missing: field={}", c.as_str()),
            WorldError::Storage(c) => write!(f, "world.storage: field={}", c.as_str()),
        }
    }
}

impl Error for WorldError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate::ClimateError;
    use crate::relief::ReliefError;
    use crate::surface::SurfaceError;
    use science::assert_error_codes;

    #[test]
    fn every_variant_displays_its_code() {
        let field = || Code::of("relief.elevation");
        assert_error_codes!(WorldError {
            WorldError::WrongLength { .. }
                => WorldError::WrongLength { field: field(), expected: 10, found: 9 }
                => "world.wrong-length: field=relief.elevation, expected=10, found=9",
            WorldError::Duplicate(_)
                => WorldError::Duplicate(field())
                => "world.duplicate: field=relief.elevation",
            WorldError::Categorical(_)
                => WorldError::Categorical(field())
                => "world.categorical: field=relief.elevation",
            WorldError::Missing(_)
                => WorldError::Missing(field())
                => "world.missing: field=relief.elevation",
            WorldError::Storage(_)
                => WorldError::Storage(field())
                => "world.storage: field=relief.elevation",
        });
        assert_error_codes!(ReliefError {
            ReliefError::NoSurface => ReliefError::NoSurface => "world.relief.no-surface",
        });
        assert_error_codes!(ClimateError {
            ClimateError::NoZonalProfile
                => ClimateError::NoZonalProfile
                => "world.climate.no-zonal-profile",
            ClimateError::TemperatureOutOfRange { .. }
                => ClimateError::TemperatureOutOfRange { cell: 7, kelvin: 4300.5 }
                => "world.climate.temperature-out-of-range: cell=7, kelvin=4300.5",
            ClimateError::UnknownGas { .. }
                => ClimateError::UnknownGas { gas: "xe".into() }
                => "world.climate.unknown-gas: gas=xe",
            ClimateError::UnknownIceEdge
                => ClimateError::UnknownIceEdge
                => "world.climate.unknown-ice-edge",
            ClimateError::NoWaterCycle
                => ClimateError::NoWaterCycle
                => "world.climate.no-water-cycle",
            ClimateError::PrecipitationClamped { .. }
                => ClimateError::PrecipitationClamped { cells: 3 }
                => "world.climate.precipitation-clamped: cells=3",
        });
        assert_error_codes!(SurfaceError {
            SurfaceError::NoSurface => SurfaceError::NoSurface => "world.surface.no-surface",
            SurfaceError::NoPlants => SurfaceError::NoPlants => "world.surface.no-plants",
            SurfaceError::NoOutlet => SurfaceError::NoOutlet => "world.surface.no-outlet",
            SurfaceError::UnknownLiquid
                => SurfaceError::UnknownLiquid
                => "world.surface.unknown-liquid",
            SurfaceError::UnknownRenewal
                => SurfaceError::UnknownRenewal
                => "world.surface.unknown-renewal",
            SurfaceError::Climate(_)
                => SurfaceError::Climate(ClimateError::NoWaterCycle)
                => "world.climate.no-water-cycle",
            SurfaceError::NotFinite { .. }
                => SurfaceError::NotFinite { cell: 7, step: 3 }
                => "world.surface.not-finite: cell=7, step=3",
        });
    }
}
