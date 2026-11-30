//! The climate of the map: the timeline's zonal seasonal climate laid on
//! every cell of the grid, at each of the [`SEASON_STEPS`](timeline::SEASON_STEPS) season steps.
//!
//! A cell reads the band means of its row, land or sea by the sea mask,
//! linearly between band centres in `x = sin φ`; a land cell's seasonal
//! swing is weighted by its distance to the sea, and its temperature
//! falls with its height by the planet's surface lapse rate
//! (`science::energy_balance::spatial`; `docs/science/surface-temperature.md`,
//! "What the map will do"). The map reads only the keyframe's physical
//! forcings: it never feeds anything back into the system engine.

mod fields;
mod steps;

use std::error::Error;
use std::fmt;

use science::energy_balance::spatial::surface_lapse_rate;
use science::radiation::gases::Weights;
use science::units::Bar;
use timeline::{Atmosphere, Gas, IceEdge, PlanetState, SeasonalProfile, ZONAL_BANDS};

pub use fields::{COLDEST, MEAN, SEA_ICE, TEMPERATURE_RANGE, WARMEST, fields};
pub use steps::{Steps, coast_factors, steps};

/// Definition: the width `h = 2 / ZONAL_BANDS` of a band in `x = sin φ`.
pub const BAND_WIDTH: f64 = 2.0 / ZONAL_BANDS as f64;

/// Why the climate of a body cannot be laid on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClimateError {
    /// The keyframe carries no zonal climate (no surface, or a tidally
    /// locked rotator, #604).
    NoZonalProfile,
    /// A cell's temperature falls outside the stored range.
    TemperatureOutOfRange {
        /// The cell.
        cell: usize,
        /// Its temperature, K.
        kelvin: f32,
    },
}

impl fmt::Display for ClimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClimateError::NoZonalProfile => write!(f, "world.climate.no-zonal-profile"),
            ClimateError::TemperatureOutOfRange { cell, kelvin } => write!(
                f,
                "world.climate.temperature-out-of-range: cell={cell}, kelvin={kelvin}"
            ),
        }
    }
}

impl Error for ClimateError {}

/// What the map's climate reads of a keyframe.
#[derive(Clone, Debug, PartialEq)]
pub struct Forcing {
    /// The land and sea temperatures by band and step.
    pub profile: SeasonalProfile,
    /// The ice extent the zonal climate's albedo used.
    pub ice_edge: IceEdge,
    /// The surface lapse rate `Γ_s`, K/m, positive as the surface cools
    /// with height ([`surface_lapse_rate`]).
    pub lapse: f64,
}

impl Forcing {
    /// The forcing of the planet whose state is `state`.
    ///
    /// # Errors
    ///
    /// [`ClimateError::NoZonalProfile`] when the state has no surface or
    /// its surface no zonal climate.
    pub fn read(state: &PlanetState) -> Result<Forcing, ClimateError> {
        let surface = state.surface.as_ref().ok_or(ClimateError::NoZonalProfile)?;
        let zonal = surface.zonal.as_ref().ok_or(ClimateError::NoZonalProfile)?;
        let (pressure, air) = surface
            .atmosphere
            .as_ref()
            .map_or((Bar(0.0), Weights::default()), |atmosphere| {
                (*atmosphere.surface_pressure.value(), weights(atmosphere))
            });
        let lapse = surface_lapse_rate(
            pressure,
            *state.bulk.surface_gravity.value(),
            &air.partial_pressures(),
            *surface.climate.surface_temperature.value(),
        );
        Ok(Forcing {
            profile: zonal.profile.value().clone(),
            ice_edge: *zonal.ice_edge.value(),
            lapse,
        })
    }
}

/// The weights of the gases of `atmosphere`, bar, one [`Weights`] field
/// per [`Gas`]; a gas it lacks is none.
fn weights(atmosphere: &Atmosphere) -> Weights {
    let w = |gas: Gas| atmosphere.partial.get(&gas).map_or(0.0, |p| p.value().0);
    Weights {
        n2: w(Gas::N2),
        co2: w(Gas::Co2),
        h2o: w(Gas::H2o),
        ch4: w(Gas::Ch4),
        nh3: w(Gas::Nh3),
        so2: w(Gas::So2),
        o2: w(Gas::O2),
        ar: w(Gas::Ar),
    }
}

/// The value at `x = sin φ` of the band means `rows`, each taken as the
/// value at its band's centre `x_i = −1 + (i + ½) h`: linear between the
/// two centres around `x`, and extrapolated linearly from the two
/// outermost centres poleward of them (`|x| > 1 − h/2`).
pub fn band_value(rows: &[f64; ZONAL_BANDS], x: f64) -> f64 {
    // `t` is `x` in band widths from the first centre.
    let t = (x + 1.0) / BAND_WIDTH - 0.5;
    let i = (t.floor().max(0.0) as usize).min(ZONAL_BANDS - 2);
    rows[i] + (rows[i + 1] - rows[i]) * (t - i as f64)
}

/// The band that holds `x = sin φ`: `⌊(x + 1) / h⌋`, held within the
/// bands.
pub(crate) fn band_of(x: f64) -> usize {
    (((x + 1.0) / BAND_WIDTH).floor().max(0.0) as usize).min(ZONAL_BANDS - 1)
}

#[cfg(test)]
mod tests;
