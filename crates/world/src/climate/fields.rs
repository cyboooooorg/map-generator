//! The stored climate fields: the mean, warmest and coldest temperature
//! of each cell over the season steps, its summer half and warm season,
//! the sea ice, the precipitation of the year and of each half, and the
//! Köppen-Geiger class. They are laid out from the reductions of
//! [`super::seasons()`], the one place a cell's statistics are computed;
//! [`super::Steps`] is the one place its temperature is.

use timeline::{Code, IceEdge};

use science::constants::{DAY, JULIAN_YEAR_DAYS, ZERO_CELSIUS};
use science::koppen::{Cell, Class, MONTH_DAYS, classify};

use super::seasons::{Halves, Seasons, Wetness};
use super::{ClimateError, Forcing};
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

/// The code of the summer half of each cell: 0 when steps 0 to 5 are the
/// warmer, 1 when steps 6 to 11 are.
pub const SUMMER: &str = "climate.summer";

/// The code of the time above 10 °C of each cell, days.
pub const WARM_SEASON: &str = "climate.warm-season";

/// The code of the mean precipitation of the summer half, kg m⁻² s⁻¹.
pub const PRECIPITATION_SUMMER_MEAN: &str = "climate.precipitation.summer-mean";

/// The code of the driest step precipitation of the summer half.
pub const PRECIPITATION_SUMMER_DRIEST: &str = "climate.precipitation.summer-driest";

/// The code of the wettest step precipitation of the summer half.
pub const PRECIPITATION_SUMMER_WETTEST: &str = "climate.precipitation.summer-wettest";

/// The code of the driest step precipitation of the winter half.
pub const PRECIPITATION_WINTER_DRIEST: &str = "climate.precipitation.winter-driest";

/// The code of the wettest step precipitation of the winter half.
pub const PRECIPITATION_WINTER_WETTEST: &str = "climate.precipitation.winter-wettest";

/// The code of the Köppen-Geiger class: 0 on the sea, 1 to 30 on land
/// (`science::koppen::Class`, by [`class_code`]).
pub const KOPPEN: &str = "climate.koppen";

/// Definition: the code of a Köppen-Geiger class on the map, 1 to 30, its
/// place in `Class::ALL` (Beck et al. 2023's legend) plus 1.
#[must_use]
pub fn class_code(class: Class) -> u8 {
    match class {
        Class::Af => 1,
        Class::Am => 2,
        Class::Aw => 3,
        Class::BWh => 4,
        Class::BWk => 5,
        Class::BSh => 6,
        Class::BSk => 7,
        Class::Csa => 8,
        Class::Csb => 9,
        Class::Csc => 10,
        Class::Cwa => 11,
        Class::Cwb => 12,
        Class::Cwc => 13,
        Class::Cfa => 14,
        Class::Cfb => 15,
        Class::Cfc => 16,
        Class::Dsa => 17,
        Class::Dsb => 18,
        Class::Dsc => 19,
        Class::Dsd => 20,
        Class::Dwa => 21,
        Class::Dwb => 22,
        Class::Dwc => 23,
        Class::Dwd => 24,
        Class::Dfa => 25,
        Class::Dfb => 26,
        Class::Dfc => 27,
        Class::Dfd => 28,
        Class::ET => 29,
        Class::EF => 30,
    }
}

/// The class of a code, `None` outside 1 to 30.
#[must_use]
pub fn class_from_code(code: u8) -> Option<Class> {
    Class::ALL.get(usize::from(code).checked_sub(1)?).copied()
}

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

/// The stored climate fields of `grid`, in the order [`MEAN`],
/// [`WARMEST`], [`COLDEST`], [`SUMMER`], [`WARM_SEASON`], [`SEA_ICE`].
/// The three temperatures are `f32` stored in 16 bits over
/// [`TEMPERATURE_RANGE`]; the warm season is `f32` stored exactly, in
/// days; the summer half and the sea ice are `u8`, categorical, stored
/// exactly. The sea ice is 1 on a sea cell (`sea` is 1) inside the ice
/// edge of `forcing`, with `x = sin φ` of the cell: `|x| ≥ x_edge` for a
/// cap, `|x| ≤ x_edge` for a belt, every sea cell for a global edge, none
/// without ice, and none on a sea of another liquid than water, whose
/// freezing the edge does not tell.
///
/// # Errors
///
/// [`ClimateError::UnknownIceEdge`] for an ice edge of an unknown kind.
///
/// # Panics
///
/// When `seasons` or `sea` does not hold one value per cell of `grid`.
pub fn fields(
    seasons: &Seasons,
    forcing: &Forcing,
    grid: &Grid,
    sea: &[u8],
) -> Result<[(FieldId, Field); 6], ClimateError> {
    let cells = grid.cell_count();
    assert_eq!(seasons.mean.len(), cells, "one temperature per cell");
    assert_eq!(sea.len(), cells, "one sea flag per cell");
    let mut ice = Vec::with_capacity(cells);
    for (k, &flag) in sea.iter().enumerate() {
        ice.push(u8::from(
            flag == 1 && !forcing.other_sea && iced(forcing.ice_edge, grid.point(k)[2])?,
        ));
    }
    let temperature = |v: &[f32]| Field {
        values: Values::F32(v.to_vec()),
        categorical: false,
        storage: Storage::U16 {
            min: TEMPERATURE_RANGE.0,
            max: TEMPERATURE_RANGE.1,
        },
    };
    let exact = |values| Field {
        values,
        categorical: true,
        storage: Storage::Exact,
    };
    Ok([
        (id(MEAN), temperature(&seasons.mean)),
        (id(WARMEST), temperature(&seasons.warmest)),
        (id(COLDEST), temperature(&seasons.coldest)),
        (id(SUMMER), exact(Values::U8(seasons.summer.clone()))),
        (
            id(WARM_SEASON),
            Field {
                values: Values::F32(seasons.warm_days.clone()),
                categorical: false,
                storage: Storage::Exact,
            },
        ),
        (id(SEA_ICE), exact(Values::U8(ice))),
    ])
}

fn id(code: &'static str) -> FieldId {
    FieldId(Code::of(code))
}

/// A precipitation field: `f32` in 16 bits over [`PRECIPITATION_RANGE`],
/// clamped to its top.
fn rain_field(v: &[f32]) -> Field {
    let top = PRECIPITATION_RANGE.1;
    Field {
        values: Values::F32(v.iter().map(|&x| x.min(top)).collect()),
        categorical: false,
        storage: Storage::U16 {
            min: PRECIPITATION_RANGE.0,
            max: top,
        },
    }
}

/// The stored precipitation fields of the year, in the order
/// [`PRECIPITATION_MEAN`], [`PRECIPITATION_WETTEST`],
/// [`PRECIPITATION_DRIEST`]: the mean over the season steps (the average
/// [`MEAN`] takes), the largest step and the smallest step of each cell,
/// `f32` stored in 16 bits over `PRECIPITATION_RANGE`. A value past the
/// top of the range is clamped to it; the second item is the number of
/// cells where the wettest step was (a half's wettest is never above the
/// year's, so it covers `half_fields`).
pub fn precipitation_fields(wetness: &Wetness) -> ([(FieldId, Field); 3], usize) {
    let (low, top) = PRECIPITATION_RANGE;
    // The wettest step is the largest value of the cell: it is stored at
    // the top step when within half a step of it.
    let clamped = wetness
        .wettest
        .iter()
        .filter(|&&wet| Storage::is_stored_at_top(low, top, wet))
        .count();
    (
        [
            (id(PRECIPITATION_MEAN), rain_field(&wetness.mean)),
            (id(PRECIPITATION_WETTEST), rain_field(&wetness.wettest)),
            (id(PRECIPITATION_DRIEST), rain_field(&wetness.driest)),
        ],
        clamped,
    )
}

/// The stored precipitation fields of the two halves, in the order
/// [`PRECIPITATION_SUMMER_MEAN`], [`PRECIPITATION_SUMMER_DRIEST`],
/// [`PRECIPITATION_SUMMER_WETTEST`], [`PRECIPITATION_WINTER_DRIEST`],
/// [`PRECIPITATION_WINTER_WETTEST`], stored and clamped like
/// [`precipitation_fields`].
pub fn half_fields(halves: &Halves) -> [(FieldId, Field); 5] {
    [
        (
            id(PRECIPITATION_SUMMER_MEAN),
            rain_field(&halves.summer_mean),
        ),
        (
            id(PRECIPITATION_SUMMER_DRIEST),
            rain_field(&halves.summer_driest),
        ),
        (
            id(PRECIPITATION_SUMMER_WETTEST),
            rain_field(&halves.summer_wettest),
        ),
        (
            id(PRECIPITATION_WINTER_DRIEST),
            rain_field(&halves.winter_driest),
        ),
        (
            id(PRECIPITATION_WINTER_WETTEST),
            rain_field(&halves.winter_wettest),
        ),
    ]
}

/// The Köppen-Geiger class of each cell, `u8`, categorical, stored
/// exactly: 0 on the sea (`sea` is 1), the class of
/// `science::koppen::classify` on land.
///
/// # Panics
///
/// When an input does not hold one value per cell of `sea`.
pub fn koppen(
    seasons: &Seasons,
    wetness: &Wetness,
    halves: &Halves,
    sea: &[u8],
) -> (FieldId, Field) {
    // A flux, kg m⁻² s⁻¹, is mm per second; over a day and a year or an
    // Earth month.
    let per_day = DAY.0;
    for len in [
        seasons.mean.len(),
        wetness.mean.len(),
        halves.summer_mean.len(),
    ] {
        assert_eq!(len, sea.len(), "one value per cell");
    }
    let month = |flux: f32| f64::from(flux) * per_day * MONTH_DAYS;
    let year = |flux: f32| f64::from(flux) * per_day * JULIAN_YEAR_DAYS;
    let class = (0..sea.len())
        .map(|k| {
            if sea[k] == 1 {
                return 0;
            }
            class_code(classify(&Cell {
                mat: f64::from(seasons.mean[k]) - ZERO_CELSIUS,
                hot: f64::from(seasons.warmest[k]) - ZERO_CELSIUS,
                cold: f64::from(seasons.coldest[k]) - ZERO_CELSIUS,
                map: year(wetness.mean[k]),
                // The summer half is half a year: its total is half the
                // yearly rate of its mean.
                summer: year(halves.summer_mean[k]) / 2.0,
                dry: month(wetness.driest[k]),
                summer_dry: month(halves.summer_driest[k]),
                summer_wet: month(halves.summer_wettest[k]),
                winter_dry: month(halves.winter_driest[k]),
                winter_wet: month(halves.winter_wettest[k]),
                warm_days: f64::from(seasons.warm_days[k]),
            }))
        })
        .collect();
    (
        id(KOPPEN),
        Field {
            values: Values::U8(class),
            categorical: true,
            storage: Storage::Exact,
        },
    )
}

/// Whether the ice edge covers a cell at `x = sin φ`.
///
/// # Errors
///
/// [`ClimateError::UnknownIceEdge`] for an edge kind this engine does
/// not know.
pub(crate) fn iced(edge: IceEdge, x: f64) -> Result<bool, ClimateError> {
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
