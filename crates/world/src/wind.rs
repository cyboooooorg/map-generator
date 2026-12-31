//! The winds of a planet without ground, a giant or a mini-Neptune: its
//! zonal wind and its belts and zones, by latitude alone
//! (`science::giant_winds`, `docs/science/gas-giant-bands.md`).

use rayon::prelude::*;
use science::giant_winds::{Band, ColdWinds, Giant, GiantWinds};
use science::orbit::{combined_equilibrium, zero_albedo};
use science::units::{Degree, Kelvin, Metre, Second};
use std::error::Error;
use std::fmt;
use timeline::{Code, PlanetClass, PlanetState, WindProfile};

use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;

/// The eastward wind, with the planet's spin, m s⁻¹ in the frame that
/// turns with its interior.
pub const ZONAL: &str = "wind.zonal";
/// The band: [`band_code`].
pub const BAND: &str = "wind.band";

/// Why a planet without ground has no wind map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindError {
    /// An ice giant, a hot Neptune or a mini-Neptune whose state does not
    /// say whose winds it blows (`PlanetState::wind_profile`).
    NoProfile,
    /// A radius, gravity, day, year or mass that is not above zero, or a
    /// temperature or a heat below it.
    OutOfDomain,
}

impl fmt::Display for WindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            WindError::NoProfile => "world.wind.no-profile",
            WindError::OutOfDomain => "world.wind.out-of-domain",
        })
    }
}

impl Error for WindError {}

/// Definition: the code of a band: 0 where the winds have none (a hot
/// giant), 1 a belt, 2 a zone.
#[must_use]
pub fn band_code(band: Option<Band>) -> u8 {
    match band {
        None => 0,
        Some(Band::Belt) => 1,
        Some(Band::Zone) => 2,
    }
}

/// The planet whose winds and colours `state` has when cold; `None` when its
/// class is one of a body with ground.
///
/// # Errors
///
/// [`WindError::NoProfile`] for a planet like Uranus or Neptune that does
/// not say which.
pub fn cold_winds(state: &PlanetState) -> Result<Option<ColdWinds>, WindError> {
    Ok(match state.class.value() {
        PlanetClass::GasGiant | PlanetClass::HotJupiter => Some(ColdWinds::Gas),
        PlanetClass::IceGiant | PlanetClass::HotNeptune | PlanetClass::MiniNeptune => {
            match state.wind_profile.as_ref().map(|p| *p.value()) {
                Some(WindProfile::Uranus) => Some(ColdWinds::Uranus),
                Some(WindProfile::Neptune) => Some(ColdWinds::Neptune),
                _ => return Err(WindError::NoProfile),
            }
        }
        _ => None,
    })
}

/// The temperature of `state` under all its stars if it reflected nothing.
pub(crate) fn equilibrium(state: &PlanetState) -> Kelvin {
    let stars: Vec<Kelvin> = state
        .sources
        .iter()
        .map(|s| *s.equilibrium.value())
        .collect();
    zero_albedo(combined_equilibrium(stars[0], &stars[1..]))
}

/// The winds of `state`, of the `cold` kind of [`cold_winds`].
///
/// # Errors
///
/// [`WindError::OutOfDomain`] when the state does not give what they need.
pub fn winds(state: &PlanetState, cold: ColdWinds) -> Result<GiantWinds, WindError> {
    let giant = Giant {
        cold,
        radius: Metre::from(*state.bulk.radius.value()),
        gravity: *state.bulk.surface_gravity.value(),
        rotation: Second::from(*state.spin.rotation_period.value()),
        year: Second::from(*state.year.value()),
        equilibrium: equilibrium(state),
    };
    GiantWinds::new(&giant).ok_or(WindError::OutOfDomain)
}

/// The latitude of the cell `k` of `grid`.
pub(crate) fn latitude(grid: &Grid, k: usize) -> Degree {
    Degree(grid.point(k)[2].clamp(-1.0, 1.0).asin().to_degrees())
}

/// The two fields of `winds` on `grid`.
pub fn fields(winds: &GiantWinds, grid: &Grid) -> [(FieldId, Field); 2] {
    let cells = 0..grid.cell_count();
    let zonal = cells
        .clone()
        .into_par_iter()
        .map(|k| winds.at(latitude(grid, k)).0 as f32)
        .collect();
    let band = cells
        .into_par_iter()
        .map(|k| band_code(winds.band(latitude(grid, k))))
        .collect();
    [
        (
            FieldId(Code::of(ZONAL)),
            Field {
                values: Values::F32(zonal),
                categorical: false,
                storage: Storage::Exact,
            },
        ),
        (
            FieldId(Code::of(BAND)),
            Field {
                values: Values::U8(band),
                categorical: true,
                storage: Storage::Exact,
            },
        ),
    ]
}

#[cfg(test)]
#[path = "wind_tests.rs"]
mod tests;
