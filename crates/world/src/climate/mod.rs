//! The climate of the map: the timeline's zonal seasonal climate laid on
//! every cell of the grid, at each of the [`SEASON_STEPS`](timeline::SEASON_STEPS) season steps.
//!
//! A cell reads the band means of its row, land or sea by the sea mask,
//! linearly between band centres in `x = sin φ`; a land cell's seasonal
//! swing is weighted by its distance to the sea, and its temperature
//! falls with its height by the planet's surface lapse rate
//! (`science::energy_balance::spatial`; `docs/science/surface-temperature.md`,
//! "What the map does"). The map reads only the keyframe's physical
//! forcings: it never feeds anything back into the system engine.

mod band;
mod coast;
mod currents;
mod fields;
mod land_wave;
mod rain;
mod recharge;
mod seasons;
mod steps;
mod terrain;
mod wind;

use std::error::Error;
use std::fmt;

use science::energy_balance::spatial::surface_lapse_rate;
use science::radiation::gases::Weights;
use science::units::{Bar, Day, Metre, MetrePerSecondSquared};
use timeline::{
    Atmosphere, IceEdge, LiquidKind, PlanetState, SeasonalProfile, ZONAL_BANDS, ZonalWater,
};

use crate::grid::Grid;

pub use fields::{
    COLDEST, KOPPEN, MEAN, PRECIPITATION_DRIEST, PRECIPITATION_MEAN, PRECIPITATION_SUMMER_DRIEST,
    PRECIPITATION_SUMMER_MEAN, PRECIPITATION_SUMMER_WETTEST, PRECIPITATION_WETTEST,
    PRECIPITATION_WINTER_DRIEST, PRECIPITATION_WINTER_WETTEST, SEA_ICE, SUMMER, TEMPERATURE_RANGE,
    WARM_SEASON, WARMEST, class_code, class_from_code, fields, koppen, precipitation_fields,
};
pub(crate) use fields::{half_fields, iced};
pub use rain::Rain;
pub use seasons::{Halves, Seasons, Wetness, halves, seasons, wetness};
#[cfg(any(test, feature = "testing"))]
pub use steps::{Steps, coast_factors, sea_distance, steps};
#[cfg(not(any(test, feature = "testing")))]
pub(crate) use steps::{Steps, sea_distance, steps};
// What only the regression crate reads is public under the `testing` feature.
#[cfg(any(test, feature = "testing"))]
pub use band::band_value;
#[cfg(not(any(test, feature = "testing")))]
pub(crate) use band::band_value;
use coast::coastal_air;
use currents::currents;
use rain::precipitation;
pub(crate) use terrain::local_rise;
pub(crate) use wind::upwind;

/// Definition: the width `h = 2 / ZONAL_BANDS` of a band in `x = sin φ`.
pub const BAND_WIDTH: f64 = 2.0 / ZONAL_BANDS as f64;

/// Why the climate of a body cannot be laid on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum ClimateError {
    /// The keyframe carries no zonal climate (no surface, a tidally
    /// locked rotator, #604, or a seasonal profile out of its domain,
    /// #1145).
    NoZonalProfile,
    /// A cell's temperature falls outside the stored range.
    TemperatureOutOfRange {
        /// The cell.
        cell: usize,
        /// Its temperature, K.
        kelvin: f32,
    },
    /// The air holds a gas the radiation laws have no weight field for.
    UnknownGas {
        /// The gas's code.
        gas: String,
    },
    /// The ice edge is of a kind this engine does not know.
    UnknownIceEdge,
    /// The keyframe carries no water cycle, so no precipitation can be
    /// laid on the map.
    NoWaterCycle,
}

impl fmt::Display for ClimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClimateError::NoZonalProfile => write!(f, "world.climate.no-zonal-profile"),
            ClimateError::TemperatureOutOfRange { cell, kelvin } => write!(
                f,
                "world.climate.temperature-out-of-range: cell={cell}, kelvin={kelvin}"
            ),
            ClimateError::UnknownGas { gas } => write!(f, "world.climate.unknown-gas: gas={gas}"),
            ClimateError::UnknownIceEdge => write!(f, "world.climate.unknown-ice-edge"),
            ClimateError::NoWaterCycle => write!(f, "world.climate.no-water-cycle"),
        }
    }
}

impl Error for ClimateError {}

/// What the map's climate reads of a keyframe.
#[derive(Clone, Debug, PartialEq)]
pub struct Forcing {
    /// The land and sea temperatures by band and step.
    pub profile: SeasonalProfile,
    /// The profile's ice line: the edge of the sea ice.
    pub ice_edge: IceEdge,
    /// The edge of the ice sheets the zonal climate's albedo used, as far
    /// as the water reaches (#1018): the land ice of a world with no
    /// water cycle.
    pub ice_sheet_edge: IceEdge,
    /// The surface lapse rate `Γ_s`, K/m, positive as the surface cools
    /// with height ([`surface_lapse_rate`]).
    pub lapse: f64,
    /// The zonal water cycle (evaporation, net moisture, the Hadley
    /// edge); none on a keyframe that publishes none.
    pub water: Option<ZonalWater>,
    /// The weights of the air's gases, bar.
    pub air: Weights,
    /// The surface pressure.
    pub pressure: Bar,
    /// The surface gravity.
    pub gravity: MetrePerSecondSquared,
    /// The sidereal rotation period.
    pub rotation: Day,
    /// Whether the liquid is not water (lava has no sea): no sea ice (the
    /// ice edge is water's), and temperatures measured from the relief's
    /// mean ([`steps`]).
    pub other_sea: bool,
}

impl Forcing {
    /// The forcing of the planet whose state is `state`.
    ///
    /// # Errors
    ///
    /// [`ClimateError::NoZonalProfile`] when the state has no surface or
    /// its surface no zonal climate; [`ClimateError::UnknownGas`] when
    /// its air holds a gas without a weight field.
    pub fn read(state: &PlanetState) -> Result<Forcing, ClimateError> {
        let surface = state.surface.as_ref().ok_or(ClimateError::NoZonalProfile)?;
        let zonal = surface.zonal.as_ref().ok_or(ClimateError::NoZonalProfile)?;
        let (pressure, air) = match surface.atmosphere.as_ref() {
            Some(atmosphere) => (*atmosphere.surface_pressure.value(), weights(atmosphere)?),
            None => (Bar(0.0), Weights::default()),
        };
        let gravity = *state.bulk.surface_gravity.value();
        let lapse = surface_lapse_rate(
            pressure,
            gravity,
            &air.partial_pressures(),
            *surface.climate.surface_temperature.value(),
        );
        Ok(Forcing {
            profile: zonal.profile.value().clone(),
            ice_edge: *zonal.ice_edge.value(),
            ice_sheet_edge: *zonal.ice_sheet_edge.value(),
            lapse,
            water: zonal.water.as_ref().map(|water| water.value().clone()),
            air,
            pressure,
            gravity,
            rotation: *state.spin.rotation_period.value(),
            other_sea: surface
                .liquid
                .as_ref()
                .is_some_and(|l| *l.kind.value() != LiquidKind::Water),
        })
    }
}

/// The temperature ([`steps()`], with the ocean currents on the sea and
/// its coasts) and the rain ([`precipitation`], `None` without a water
/// cycle) of every cell at every step, on `height` and `sea`: the one
/// chain of the erosion's first climate and of the climate a world stores
/// (#1363).
pub fn steps_and_rain(
    forcing: &Forcing,
    grid: &Grid,
    radius: Metre,
    height: &[f32],
    sea: &[u8],
) -> (Steps, Option<Rain>) {
    let distance = sea_distance(grid, radius, sea);
    let currents = currents(forcing, grid, radius, sea);
    let steps = steps(forcing, grid, height, sea, &distance)
        .with_currents(&coastal_air(grid, radius, sea, &currents));
    let rain = precipitation(forcing, grid, radius, height, sea, &currents);
    (steps, rain)
}

/// The weights of the gases of `atmosphere`, bar
/// ([`Weights::from_codes`]); a gas it lacks is none.
///
/// # Errors
///
/// [`ClimateError::UnknownGas`] for a gas without a [`Weights`] field.
fn weights(atmosphere: &Atmosphere) -> Result<Weights, ClimateError> {
    let gases = atmosphere.partial.iter();
    Weights::from_codes(gases.map(|(gas, weight)| (gas.code(), weight.value().0)))
        .map_err(|unknown| ClimateError::UnknownGas { gas: unknown.0 })
}

/// The two band centres `band_value` reads at `x = sin φ`: `(i, u)`,
/// the value being `(1 − u)·rows[i] + u·rows[i + 1]`. `u` lies in
/// `[0, 1)` between the centres, below 0 or above 1 poleward of the
/// outermost ones (the linear extrapolation).
pub(crate) fn band_segment(x: f64) -> (usize, f64) {
    // `t` is `x` in band widths from the first centre.
    let t = (x + 1.0) / BAND_WIDTH - 0.5;
    let i = (t.floor().max(0.0) as usize).min(ZONAL_BANDS - 2);
    (i, t - i as f64)
}

/// The band that holds `x = sin φ`: `⌊(x + 1) / h⌋`, held within the
/// bands.
pub fn band_of(x: f64) -> usize {
    (((x + 1.0) / BAND_WIDTH).floor().max(0.0) as usize).min(ZONAL_BANDS - 1)
}

#[cfg(test)]
mod tests;
