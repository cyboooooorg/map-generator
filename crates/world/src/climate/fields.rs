//! The stored climate fields: the mean, warmest and coldest temperature
//! of each cell over the season steps, and the sea ice. They are laid
//! out from [`Steps`], the one place a cell's temperature is computed.

use timeline::{Code, IceEdge, SEASON_STEPS};

use super::{ClimateError, Forcing, Rain, Steps};
use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;

/// The code of the mean temperature over the season steps, K.
pub const MEAN: &str = "climate.temperature.mean";

/// The code of the warmest step temperature of each cell, K.
pub const WARMEST: &str = "climate.temperature.warmest";

/// The code of the coldest step temperature of each cell, K.
pub const COLDEST: &str = "climate.temperature.coldest";

/// The code of the mean precipitation over the season steps, kg m⁻² s⁻¹.
pub const PRECIPITATION_MEAN: &str = "climate.precipitation.mean";

/// The code of the wettest step precipitation of each cell, kg m⁻² s⁻¹.
pub const PRECIPITATION_WETTEST: &str = "climate.precipitation.wettest";

/// The code of the driest step precipitation of each cell, kg m⁻² s⁻¹.
pub const PRECIPITATION_DRIEST: &str = "climate.precipitation.driest";

/// The code of the sea ice: 1 on a sea cell inside the ice edge, 0
/// elsewhere.
pub const SEA_ICE: &str = "climate.sea-ice";

/// Source: the range the temperature fields store, K. Its top is
/// [`science::steam::PUBLISHED_SURFACE_TOP`], 4300 K, the hottest surface
/// of Turbet et al. 2020's steam profiles (§ 2.1 and § 2.2,
/// arXiv:1911.08878v3); no published steam or CO₂ profile reaches higher
/// (study 41). Its bottom is a definition: 20 K, the acceptance range of
/// #450 carried by #602.
///
/// A cell outside it is an error, never clamped. The system engine marks
/// a planet whose global mean lies past the top; the map tests each
/// cell's step, so a planet under it on average with a hotter step gets
/// the out-of-range note (#841,
/// `docs/science/surface-temperature.md#the-stored-range`). 65 535 steps
/// over the range: 0.065 K a step.
pub const TEMPERATURE_RANGE: (f32, f32) = (20.0, science::steam::PUBLISHED_SURFACE_TOP.0 as f32);

/// Source: the range the precipitation fields store, kg m⁻² s⁻¹. Its top
/// is the wettest calendar month on record, 9300 mm at Cherrapunji, July
/// 1861 (WMO, Guide to Hydrological Practices, WMO-No. 168, 5th ed.,
/// 1994, through the Bureau of Meteorology's table of world record
/// rainfalls), spread over its 31 days; its bottom is a definition, no
/// rain. 65 535 steps over the range: the step is the range / 65 535.
///
/// A value past the top is clamped to it and counted: the CLI notes it.
pub const PRECIPITATION_RANGE: (f32, f32) = (0.0, (9300.0 / (31.0 * 86_400.0)) as f32);

fn in_range(kelvin: f32) -> bool {
    // NaN fails both comparisons.
    kelvin >= TEMPERATURE_RANGE.0 && kelvin <= TEMPERATURE_RANGE.1
}

/// The stored climate fields of `grid`, in the order [`MEAN`],
/// [`WARMEST`], [`COLDEST`], [`SEA_ICE`]. The three temperatures are
/// `f32` stored in 16 bits over [`TEMPERATURE_RANGE`]; the sea ice is
/// `u8`, categorical, stored exactly: 1 on a sea cell (`sea` is 1) inside
/// the ice edge of `forcing`, with `x = sin φ` of the cell: `|x| ≥ x_edge`
/// for a cap, `|x| ≤ x_edge` for a belt, every sea cell for a global
/// edge, none without ice.
///
/// # Errors
///
/// [`ClimateError::TemperatureOutOfRange`] on the first cell with a step
/// temperature outside [`TEMPERATURE_RANGE`] or not a number;
/// [`ClimateError::UnknownIceEdge`] for an ice edge of an unknown kind.
///
/// # Panics
///
/// When `steps` or `sea` does not hold one value per cell of `grid`.
pub fn fields(
    steps: &Steps,
    forcing: &Forcing,
    grid: &Grid,
    sea: &[u8],
) -> Result<[(FieldId, Field); 4], ClimateError> {
    let cells = grid.cell_count();
    assert_eq!(steps.cell_count(), cells, "one temperature per cell");
    assert_eq!(sea.len(), cells, "one sea flag per cell");
    let mut mean = Vec::with_capacity(cells);
    let mut warmest = Vec::with_capacity(cells);
    let mut coldest = Vec::with_capacity(cells);
    for cell in 0..cells {
        let (mut sum, mut hot, mut cold) = (0.0_f64, f32::MIN, f32::MAX);
        for step in 0..SEASON_STEPS {
            let kelvin = steps.at(step, cell);
            if !in_range(kelvin) {
                return Err(ClimateError::TemperatureOutOfRange { cell, kelvin });
            }
            sum += f64::from(kelvin);
            hot = hot.max(kelvin);
            cold = cold.min(kelvin);
        }
        mean.push((sum / SEASON_STEPS as f64) as f32);
        warmest.push(hot);
        coldest.push(cold);
    }
    let mut ice = Vec::with_capacity(cells);
    for (k, &flag) in sea.iter().enumerate() {
        ice.push(u8::from(
            flag == 1 && iced(forcing.ice_edge, grid.point(k)[2])?,
        ));
    }
    let temperature = |v: Vec<f32>| Field {
        values: Values::F32(v),
        categorical: false,
        storage: Storage::U16 {
            min: TEMPERATURE_RANGE.0,
            max: TEMPERATURE_RANGE.1,
        },
    };
    let id = |code: &'static str| FieldId(Code::of(code));
    Ok([
        (id(MEAN), temperature(mean)),
        (id(WARMEST), temperature(warmest)),
        (id(COLDEST), temperature(coldest)),
        (
            id(SEA_ICE),
            Field {
                values: Values::U8(ice),
                categorical: true,
                storage: Storage::Exact,
            },
        ),
    ])
}

/// The stored precipitation fields of `rain`, in the order
/// [`PRECIPITATION_MEAN`], [`PRECIPITATION_WETTEST`],
/// [`PRECIPITATION_DRIEST`]: the mean over the season steps (the average
/// [`MEAN`] takes), the largest step and the smallest step of each cell,
/// `f32` stored in 16 bits over [`PRECIPITATION_RANGE`]. A value past the
/// top of the range is clamped to it; the second item is the number of
/// cells where one was.
pub fn precipitation_fields(rain: &Rain) -> ([(FieldId, Field); 3], usize) {
    let cells = rain.cell_count();
    let top = PRECIPITATION_RANGE.1;
    let mut mean = Vec::with_capacity(cells);
    let mut wettest = Vec::with_capacity(cells);
    let mut driest = Vec::with_capacity(cells);
    let mut clamped = 0;
    for cell in 0..cells {
        let (mut sum, mut wet, mut dry) = (0.0_f64, f32::MIN, f32::MAX);
        for step in 0..SEASON_STEPS {
            let flux = rain.at(step, cell);
            sum += f64::from(flux);
            wet = wet.max(flux);
            dry = dry.min(flux);
        }
        let average = (sum / SEASON_STEPS as f64) as f32;
        // The wettest step is the largest value of the cell: it is
        // stored at the top step when within half a step of it.
        clamped += usize::from(Storage::is_stored_at_top(PRECIPITATION_RANGE.0, top, wet));
        mean.push(average.min(top));
        wettest.push(wet.min(top));
        driest.push(dry.min(top));
    }
    let field = |v: Vec<f32>| Field {
        values: Values::F32(v),
        categorical: false,
        storage: Storage::U16 {
            min: PRECIPITATION_RANGE.0,
            max: top,
        },
    };
    let id = |code: &'static str| FieldId(Code::of(code));
    (
        [
            (id(PRECIPITATION_MEAN), field(mean)),
            (id(PRECIPITATION_WETTEST), field(wettest)),
            (id(PRECIPITATION_DRIEST), field(driest)),
        ],
        clamped,
    )
}

/// Whether the ice edge covers a cell at `x = sin φ`.
///
/// # Errors
///
/// [`ClimateError::UnknownIceEdge`] for an edge kind this engine does
/// not know.
fn iced(edge: IceEdge, x: f64) -> Result<bool, ClimateError> {
    Ok(match edge {
        IceEdge::None => false,
        IceEdge::Cap { x: edge } => x.abs() >= edge,
        IceEdge::Belt { x: edge } => x.abs() <= edge,
        IceEdge::Global => true,
        _ => return Err(ClimateError::UnknownIceEdge),
    })
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
