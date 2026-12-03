//! The stored surface fields.

use science::constants::{JULIAN_YEAR_DAYS, ZERO_CELSIUS};
use science::energy_balance::insolation::declination;
use science::surface::{
    Material, SnowStep, daylight, heat_index, pet_mm, snow_year, summer_warmth, vegetation_cover,
};
use science::units::{Day, Metre, Radian, Second};
use timeline::{Code, LiquidKind, SEASON_STEPS};

use super::{Forcing, SurfaceError, basins, notes, rock, salt};
use crate::climate::{self, Rain, Steps};
use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;

/// The sea's liquid: 0 on land, else [`liquid_code`].
pub const LIQUID: &str = "surface.liquid";
/// The season the snow lies in.
pub const SNOW_SEASON: &str = "surface.snow-season";
/// What covers the ground.
pub const MATERIAL: &str = "surface.material";
/// The vegetation of the land.
pub const VEGETATION: &str = "surface.vegetation";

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

/// The liquid of each cell: the kind's code on the sea, 0 on land and
/// everywhere when the surface has no liquid.
pub fn liquid(forcing: &Forcing, sea: &[u8]) -> (FieldId, Field) {
    let code = forcing.liquid.map_or(0, liquid_code);
    let values = sea.iter().map(|&s| if s == 1 { code } else { 0 }).collect();
    (
        FieldId(Code::of(LIQUID)),
        Field {
            values: Values::U8(values),
            categorical: true,
            storage: Storage::Exact,
        },
    )
}

/// Definition: a step's midpoint is half a step after its start.
const MIDPOINT: f64 = 0.5;

/// The surface fields of a body and the notes of the layers left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// The fields to store, by id.
    pub fields: Vec<(FieldId, Field)>,
    /// The codes of the layers that could not be laid.
    pub notes: Vec<String>,
}

/// What one land cell's year does with water and cold.
struct Year {
    snow_days: f64,
    perennial: bool,
    precipitation: f64,
    pet: f64,
    swi: f64,
}

/// The snow year, the annual precipitation and evapotranspiration (mm)
/// and the summer warmth of cell `k`, from its `celsius` steps and rain.
fn year(
    forcing: &Forcing,
    rain: &Rain,
    k: usize,
    latitude: Radian,
    celsius: &[f64],
    declinations: &[Radian],
) -> Year {
    let window = Day(forcing.year.0.max(JULIAN_YEAR_DAYS));
    let days = Day(forcing.year.0 / SEASON_STEPS as f64);
    let seconds = Second::from(days).0;
    let j = heat_index(celsius);
    let steps: Vec<SnowStep> = (0..SEASON_STEPS)
        .map(|s| SnowStep {
            celsius: celsius[s],
            precipitation_mm: f64::from(rain.at(s, k)) * seconds,
            days,
        })
        .collect();
    let pet = (0..SEASON_STEPS)
        .map(|s| pet_mm(celsius[s], j, daylight(latitude, declinations[s]), days))
        .sum();
    let snow = snow_year(&steps, window);
    Year {
        snow_days: snow.snow_days,
        perennial: snow.perennial,
        precipitation: steps.iter().map(|s| s.precipitation_mm).sum(),
        pet,
        swi: summer_warmth(celsius, window),
    }
}

/// The four surface fields of a body: the sea's liquid, the snow season,
/// the material and the vegetation, and the notes of what is missing.
///
/// Without `rain` (no water cycle) there is no snow season, no
/// vegetation and no salt: the ice is the land inside the climate's ice
/// edge, and the rest is regolith or young rock. The vegetation needs
/// the rain and `forcing.plants`.
///
/// # Errors
///
/// [`SurfaceError::Climate`] for an ice edge this engine does not know.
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
    // shortcut: circular orbit for the day length, upgrade to the climate's
    // Seasons (eccentricity, perihelion) if a W4 census shows it matters.
    let declinations: Vec<Radian> = (0..SEASON_STEPS)
        .map(|s| {
            let lon = std::f64::consts::TAU * (s as f64 + MIDPOINT) / SEASON_STEPS as f64;
            declination(forcing.obliquity, Radian(lon))
        })
        .collect();
    let years: Vec<Option<Year>> = (0..n)
        .map(|k| {
            let rain = rain.filter(|_| sea[k] == 0)?;
            let celsius: Vec<f64> = (0..SEASON_STEPS)
                .map(|s| f64::from(steps.at(s, k)) - ZERO_CELSIUS)
                .collect();
            let latitude = Radian(grid.point(k)[2].clamp(-1.0, 1.0).asin());
            Some(year(forcing, rain, k, latitude, &celsius, &declinations))
        })
        .collect();
    let per = |f: fn(&Year) -> f64| -> Vec<f32> {
        years
            .iter()
            .map(|y| y.as_ref().map_or(0.0, |y| f(y) as f32))
            .collect()
    };

    let mut ice = vec![false; n];
    let mut salty = vec![false; n];
    if rain.is_some() {
        for (k, y) in years.iter().enumerate() {
            ice[k] = y.as_ref().is_some_and(|y| y.perennial);
        }
        let found = basins(grid, height, sea);
        salty = salt(grid, &found, &per(|y| y.precipitation), &per(|y| y.pet));
    } else {
        for k in (0..n).filter(|&k| sea[k] == 0) {
            ice[k] = climate::iced(climate.ice_edge, grid.point(k)[2])?;
        }
    }
    let candidates: Vec<bool> = (0..n)
        .map(|k| sea[k] == 0 && !ice[k] && !salty[k])
        .collect();
    let bare = rock(grid, radius, cones, height, &candidates, forcing.young_lava);
    let ground = if rain.is_some() {
        Material::Soil
    } else {
        Material::Regolith
    };
    let material: Vec<u8> = (0..n)
        .map(|k| match () {
            () if sea[k] != 0 => science::surface::SEA_CODE,
            () if ice[k] => Material::Ice.code(),
            () if salty[k] => Material::Salt.code(),
            () if bare[k] => Material::Rock.code(),
            () => ground.code(),
        })
        .collect();

    let mut fields = vec![liquid(forcing, sea)];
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
    if rain.is_some() && forcing.plants {
        let cover = (0..n)
            .map(|k| match &years[k] {
                Some(y) if material[k] != Material::Ice.code() && !salty[k] => {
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
