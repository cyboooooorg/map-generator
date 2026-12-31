//! The stored surface fields.

use rayon::prelude::*;
use science::constants::{JULIAN_YEAR_DAYS, ZERO_CELSIUS};
use science::radiation::gases::PartialPressures;
use science::surface::{
    Edge, Material, SnowStep, Sublimation, potential_mm, snow_year, summer_warmth, vegetation_cover,
};
use science::units::{Day, Kelvin, Metre, Pascal, Second, WattPerSquareMetre};
use timeline::{Code, LiquidKind, SEASON_STEPS, ZONAL_BANDS};

use super::{Drainage, Forcing, SurfaceError, discharge_scale, lake_cells, lakes, notes, rock};
use crate::Note;
use crate::climate::{self, ClimateError, Rain, Steps, band_value};
use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;

/// The liquid of the sea and the lakes: 0 on land, else [`liquid_code`].
/// A lake is a cell with a liquid off the sea (`relief.sea` 0).
pub const LIQUID: &str = "surface.liquid";
/// The season the snow lies in.
pub const SNOW_SEASON: &str = "surface.snow-season";
/// What covers the ground.
pub const MATERIAL: &str = "surface.material";
/// The vegetation of the land.
pub const VEGETATION: &str = "surface.vegetation";
/// The mean discharge through each land cell, m³ s⁻¹.
pub const DISCHARGE: &str = "hydrology.discharge";

/// Definition: a cell is in a closed catchment when most of its water,
/// at least half, ends in a basin that holds its water.
const MOST: f64 = 0.5;

/// Definition: the code of the sea, or of a lake with no salt bed, in a
/// material layer, 0; the materials start at 1 ([`material_code`]).
pub const SEA_CODE: u8 = 0;

/// Definition: the code of a material in the layer, 1 to 6 in the order
/// of `Material::ALL`; never `SEA_CODE`.
#[must_use]
pub fn material_code(material: Material) -> u8 {
    match material {
        Material::Ice => 1,
        Material::Regolith => 2,
        Material::Rock => 3,
        Material::Soil => 4,
        Material::Salt => 5,
        Material::Sand => 6,
    }
}

/// The material of a code, `None` for [`SEA_CODE`] and outside 1 to 6.
#[must_use]
pub fn material_from_code(code: u8) -> Option<Material> {
    Material::ALL
        .get(usize::from(code).checked_sub(1)?)
        .copied()
}

/// Definition: the liquids in the order of their codes (water,
/// hydrocarbons, nitrogen, lava).
pub const LIQUIDS: [LiquidKind; 4] = [
    LiquidKind::Water,
    LiquidKind::Hydrocarbons,
    LiquidKind::Nitrogen,
    LiquidKind::Lava,
];

/// Definition: the code of a liquid on the map, its place in [`LIQUIDS`]
/// plus 1 (0 is land); 0 for a kind the engine does not know.
pub fn liquid_code(kind: LiquidKind) -> u8 {
    LIQUIDS
        .iter()
        .position(|&k| k == kind)
        .map_or(0, |i| i as u8 + 1)
}

/// The liquid of each cell: the kind's code on the sea and the `lake`
/// cells, 0 on land and everywhere when the surface has no liquid.
pub fn liquid(forcing: &Forcing, sea: &[u8], lake: &[bool]) -> (FieldId, Field) {
    let code = forcing.liquid.map_or(0, liquid_code);
    let values = sea
        .iter()
        .zip(lake)
        .map(|(&s, &l)| if s == 1 || l { code } else { 0 })
        .collect();
    (
        FieldId(Code::of(LIQUID)),
        Field {
            values: Values::U8(values),
            categorical: true,
            storage: Storage::Exact,
        },
    )
}

/// The surface fields of a body and the notes of the layers left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// The fields to store, by id.
    pub fields: Vec<(FieldId, Field)>,
    /// The layers that could not be laid.
    pub notes: Vec<Note>,
    /// The cells most of whose water ([`MOST`]) ends in a basin that
    /// holds its water (its `lakes` entry is `Some`); empty without a
    /// water cycle, and all false without sea or where liquid water
    /// cannot stand at the surface (#1011).
    pub closed_catchment: Vec<bool>,
    /// The cells of the hollows that hold their water themselves, their
    /// lake within its rim, where `closed_catchment` also counts what
    /// drains to them; empty and all false as `closed_catchment` is.
    pub closed_hollow: Vec<bool>,
}

/// What one land cell's year does with water and cold.
struct Year {
    snow_days: f64,
    perennial: bool,
    precipitation: f64,
    pet: f64,
    swi: f64,
}

/// What the potential evaporation of a cell reads of the climate: the
/// surface pressure, the dry air, the available energy `A` of every band
/// (W m⁻²) by step, and the edge values of `η` and of the bulk limit at
/// that pressure and air ([`Edge`]), computed once per world.
struct Evaporation {
    pressure: Pascal,
    air: PartialPressures,
    available: Vec<[f64; ZONAL_BANDS]>,
    edge: Edge,
    /// The snowpack's sublimation table at this pressure, air and gravity.
    sublimation: Sublimation,
}

impl Evaporation {
    /// The potential evaporation of a step of `seconds`, mm, at the
    /// temperature `kelvin` and `x = sin φ`: [`potential_mm`] with `A`
    /// read between band centres by [`band_value`] (as the rain is), the
    /// same law and the same annual PET for the vegetation and the salt.
    fn step(&self, step: usize, x: f64, kelvin: f64, seconds: f64) -> f64 {
        // Definition: `A ≥ 0` by the contract of `ZonalWater::available`;
        // the linear extrapolation poleward of the outermost band centres
        // can dip below 0 in polar night, and is held at 0 (as study 50's
        // fit did).
        let available = WattPerSquareMetre(band_value(&self.available[step], x).max(0.0));
        potential_mm(
            Kelvin(kelvin),
            self.pressure,
            &self.air,
            available,
            seconds,
            self.edge,
        )
    }
}

/// The snow year, the annual precipitation and potential evaporation
/// (mm) and the summer warmth of cell `k` at `x = sin φ`, from its
/// `kelvin` steps and rain.
///
/// # Errors
///
/// [`SurfaceError::NotFinite`] for a step temperature that is not
/// finite.
fn year(
    forcing: &Forcing,
    evaporation: &Evaporation,
    rain: &Rain,
    k: usize,
    x: f64,
    kelvin: &[f64],
) -> Result<Year, SurfaceError> {
    if let Some(step) = kelvin.iter().position(|t| !t.is_finite()) {
        return Err(SurfaceError::NotFinite { cell: k, step });
    }
    let celsius: Vec<f64> = kelvin.iter().map(|t| t - ZERO_CELSIUS).collect();
    let window = Day(forcing.year.0.max(JULIAN_YEAR_DAYS));
    let days = Day(forcing.year.0 / SEASON_STEPS as f64);
    let seconds = Second::from(days).0;
    let steps: Vec<SnowStep> = (0..SEASON_STEPS)
        .map(|s| SnowStep {
            celsius: celsius[s],
            precipitation_mm: f64::from(rain.at(s, k)) * seconds,
            sublimation_mm: evaporation.sublimation.step_mm(celsius[s], days),
            days,
        })
        .collect();
    let pet = (0..SEASON_STEPS)
        .map(|s| evaporation.step(s, x, kelvin[s], seconds))
        .sum();
    let snow = snow_year(&steps, window);
    Ok(Year {
        snow_days: snow.snow_days,
        perennial: snow.perennial,
        precipitation: steps.iter().map(|s| s.precipitation_mm).sum(),
        pet,
        swi: summer_warmth(&celsius, window),
    })
}

/// The year of each land cell under `rain` ([`year`]), `None` on the sea
/// and everywhere without rain.
///
/// # Errors
///
/// As [`layers`]: [`SurfaceError::Climate`] for `rain` on a climate that
/// publishes no water cycle, [`SurfaceError::NotFinite`] for a land
/// cell's step temperature that is not finite.
fn years(
    forcing: &Forcing,
    climate: &climate::Forcing,
    grid: &Grid,
    steps: &Steps,
    rain: Option<&Rain>,
    sea: &[u8],
) -> Result<Vec<Option<Year>>, SurfaceError> {
    let evaporation = match rain {
        Some(_) => {
            let water = climate.water.as_ref().ok_or(ClimateError::NoWaterCycle)?;
            let pressure = Pascal::from(climate.pressure);
            let air = climate.air.partial_pressures();
            // A water cycle runs only under air, `p_s > 0` (the system's
            // `water_runs`), so the edge always exists under one.
            let edge = Edge::at(pressure, &air)
                .expect("a published water cycle runs under a finite pressure above 0");
            Some(Evaporation {
                pressure,
                sublimation: Sublimation::new(pressure, &air, climate.gravity),
                air,
                edge,
                available: (0..SEASON_STEPS)
                    .map(|s| std::array::from_fn(|b| water.available(b, s).0))
                    .collect(),
            })
        }
        None => None,
    };
    // Cells run in parallel, each reading only its own values; the results are
    // collected in index order, and the first error in index order is the one
    // returned, whatever the thread count.
    let years: Vec<Result<Option<Year>, SurfaceError>> = (0..grid.cell_count())
        .into_par_iter()
        .map(|k| {
            let (Some(rain), Some(evaporation)) = (rain, &evaporation) else {
                return Ok(None);
            };
            if sea[k] != 0 {
                return Ok(None);
            }
            let kelvin: Vec<f64> = (0..SEASON_STEPS)
                .map(|s| f64::from(steps.at(s, k)))
                .collect();
            year(forcing, evaporation, rain, k, grid.point(k)[2], &kelvin).map(Some)
        })
        .collect();
    years.into_iter().collect()
}

/// The precipitation, the potential evaporation and the perennial ice of
/// [`water`].
type WaterYear = (Vec<f32>, Vec<f32>, Vec<bool>);

/// What the erosion reads of a climate ([`super::Water`]'s slices): each
/// cell's annual precipitation and potential evaporation (mm per year of
/// the body, 0 on the sea) and whether it lies under perennial snow, by
/// the same [`year`] as [`layers`].
///
/// # Errors
///
/// As [`layers`] under `rain`.
pub(crate) fn water(
    forcing: &Forcing,
    climate: &climate::Forcing,
    grid: &Grid,
    steps: &Steps,
    rain: &Rain,
    sea: &[u8],
) -> Result<WaterYear, SurfaceError> {
    let years = years(forcing, climate, grid, steps, Some(rain), sea)?;
    let per = |f: fn(&Year) -> f64| -> Vec<f32> {
        years
            .iter()
            .map(|y| y.as_ref().map_or(0.0, |y| f(y) as f32))
            .collect()
    };
    let ice = years
        .iter()
        .map(|y| y.as_ref().is_some_and(|y| y.perennial))
        .collect();
    Ok((per(|y| y.precipitation), per(|y| y.pet), ice))
}

/// The four surface fields of a body: the liquid of the sea and the
/// lakes, the snow season,
/// the material and the vegetation, and the notes of what is missing.
///
/// Lakes (Wiki studies 80 § 8 and 88) stand in the hollows of each
/// depression of the drainage that holds its water: a closed one on its
/// hollow's lowest cells, with its salt as its bed, an open one, without
/// salt, filling a hollow that spills into its neighbour; a hollow whose
/// water covers none of its cells has salt, dry, on its lowest one, a
/// playa without vegetation (Wiki study 101, #1317); a lake fills
/// each depression that overflows; without that balance (no `rain`, or
/// no liquid water) there is no lake, only the sea (#773).
/// Lakes have no vegetation, and no material but their salt or ice.
///
/// Without `rain` (no water cycle) there is no snow season, no
/// vegetation and no salt: the ice is the land inside the edge of the
/// climate's ice sheets, as far as its water reaches (#1018), and the
/// rest is regolith or young rock. Under `rain`, the land
/// left is soil where one step's mean is above 0 °C (its summer warmth
/// index is above 0) and regolith where none is. Where the crust is ice
/// (`forcing.ice_crust`) all the land is ice, `rain` or not (#1604, Wiki
/// study 115). The vegetation needs
/// the rain and `forcing.plants`.
///
/// # Errors
///
/// [`SurfaceError::Climate`] for an ice edge this engine does not know,
/// or for `rain` on a climate that publishes no water cycle;
/// [`SurfaceError::NotFinite`] for a land cell's step temperature that
/// is not finite under the rain.
///
/// # Panics
///
/// Panics when a slice does not hold one value per cell.
#[allow(clippy::too_many_arguments)]
pub fn layers(
    forcing: &Forcing,
    climate: &climate::Forcing,
    grid: &Grid,
    radius: Metre,
    steps: &Steps,
    rain: Option<&Rain>,
    height: &[f32],
    sea: &[u8],
    cones: &[f32],
) -> Result<Layers, SurfaceError> {
    let n = grid.cell_count();
    let years = years(forcing, climate, grid, steps, rain, sea)?;
    let per = |f: fn(&Year) -> f64| -> Vec<f32> {
        years
            .iter()
            .map(|y| y.as_ref().map_or(0.0, |y| f(y) as f32))
            .collect()
    };

    let mut ice = vec![false; n];
    let mut salty = vec![false; n];
    let mut lake = None;
    let mut closed_catchment = Vec::new();
    let mut closed_hollow = Vec::new();
    let mut discharge = None;
    if rain.is_some() {
        for (k, y) in years.iter().enumerate() {
            ice[k] = y.as_ref().is_some_and(|y| y.perennial);
        }
        closed_catchment = vec![false; n];
        closed_hollow = vec![false; n];
        // A closed basin holds a lake, and its salt is the lake's floor, or
        // a playa where its water floods no cell (#1317): neither without
        // liquid water (IAPWS R10-06's triple point, #1011), nor rivers.
        if forcing.can_be_liquid
            && let Some(drainage) = Drainage::new(grid, height, sea)
        {
            let (p, pet) = (per(|y| y.precipitation), per(|y| y.pet));
            let (lakes, through) = lakes(grid, &drainage, height, &p, &pet);
            let (closed, open) = lake_cells(grid, &drainage, &lakes);
            lake = Some(closed.iter().zip(&open).map(|(&c, &o)| c || o).collect());
            salty = closed;
            for &k in lakes.iter().flatten().flat_map(|held| &held.playas) {
                salty[k] = true;
            }
            // The water stops only on the floors that hold it; what an
            // overflowing floor's lake evaporates (#1408) closes no
            // catchment, since the lake has an outlet.
            let holds = |k| drainage.depression(k).is_some_and(|d| lakes[d].is_some());
            closed_hollow = (0..n).map(holds).collect();
            let ends = drainage.ending(|k| holds(k).then_some(1.0));
            closed_catchment = ends.iter().map(|&e| e >= MOST).collect();
            // The routing of the erosion floors its discharge at 0 instead
            // (`erosion::Routing::new`): the field shows the land only.
            let scale = discharge_scale(radius.0, Second::from(forcing.year).0);
            discharge = Some(
                through
                    .iter()
                    .zip(&years)
                    .map(|(q, y)| if y.is_some() { (q * scale) as f32 } else { 0.0 })
                    .collect(),
            );
        }
    } else {
        for k in (0..n).filter(|&k| sea[k] == 0) {
            ice[k] = climate::iced(climate.ice_sheet_edge, grid.point(k)[2])?;
        }
    }
    if forcing.ice_crust {
        for k in (0..n).filter(|&k| sea[k] == 0) {
            ice[k] = true;
        }
    }
    let lake: Vec<bool> = lake.unwrap_or_else(|| vec![false; n]);
    let candidates: Vec<bool> = (0..n)
        .map(|k| sea[k] == 0 && !lake[k] && !ice[k] && !salty[k])
        .collect();
    let bare = rock(grid, radius, cones, height, &candidates, forcing.young_lava);
    // Calibration: soil where liquid water can weather the ground, read
    // as a season step's mean above 0 °C (SWI > 0), not as warm days;
    // regolith elsewhere (study 50 § 3.4 and § 6, #992;
    // docs/science/surface-layers.md, "Calibrations"). Regolith too
    // wherever liquid water cannot stand at the surface: below water's
    // triple point (IAPWS R10-06, #1011).
    let ground = |k: usize| match &years[k] {
        Some(y) if forcing.can_be_liquid && y.swi > 0.0 => Material::Soil,
        _ => Material::Regolith,
    };
    let material: Vec<u8> = (0..n)
        .map(|k| match () {
            () if sea[k] != 0 => SEA_CODE,
            () if lake[k] && !salty[k] => SEA_CODE,
            () if ice[k] => material_code(Material::Ice),
            () if salty[k] => material_code(Material::Salt),
            () if bare[k] => material_code(Material::Rock),
            () => material_code(ground(k)),
        })
        .collect();

    let mut fields = vec![liquid(forcing, sea, &lake)];
    if rain.is_some() {
        fields.push(field(SNOW_SEASON, per(|y| y.snow_days), Storage::Exact));
    }
    fields.push((
        FieldId(Code::of(MATERIAL)),
        Field {
            values: Values::U8(material.clone()),
            categorical: true,
            storage: Storage::Exact,
        },
    ));
    if let Some(discharge) = discharge {
        fields.push(field(DISCHARGE, discharge, Storage::Exact));
    }
    if rain.is_some() && forcing.plants {
        let cover = (0..n)
            .map(|k| match &years[k] {
                Some(y)
                    if ![Material::Ice, Material::Salt]
                        .map(material_code)
                        .contains(&material[k])
                        && !lake[k] =>
                {
                    let ai = if y.pet > 0.0 {
                        y.precipitation / y.pet
                    } else {
                        f64::INFINITY
                    };
                    vegetation_cover(ai, y.swi) as f32
                }
                _ => 0.0,
            })
            .collect();
        fields.push(field(
            VEGETATION,
            cover,
            Storage::U16 { min: 0.0, max: 1.0 },
        ));
    }
    Ok(Layers {
        fields,
        notes: notes(forcing, rain.is_some(), sea),
        closed_catchment,
        closed_hollow,
    })
}

fn field(code: &'static str, values: Vec<f32>, storage: Storage) -> (FieldId, Field) {
    (
        FieldId(Code::of(code)),
        Field {
            values: Values::F32(values),
            categorical: false,
            storage,
        },
    )
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
