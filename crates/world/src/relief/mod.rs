//! The relief of a body: noise over the sphere, shaped by the spectrum of
//! the science crate, the plates whose boundaries raise and sink it, and
//! the continents, mountains and volcanoes built on them, and the impact
//! craters dug over them.

// Read by the regression crate behind the `testing` feature; private otherwise.
#[cfg(any(test, feature = "testing"))]
pub mod craters;
#[cfg(not(any(test, feature = "testing")))]
mod craters;
mod geysers;
mod hollows;
mod noise;
mod passes;
pub(crate) mod plates;
mod stripes;
mod terrain;

use crate::fields::{Field, Storage, Values};
use crate::grid::Grid;
use crate::stats::{area_mean, connected_fill, connected_quantile, connected_sets, held_areas};
use science::constants::YEARS_PER_GYR;
use science::relief::plates::{Boundary, RIDGE_FLOOR_AGE, floor_age, floor_height};
use science::relief::spectrum::HEIGHT_RANGE;
use science::units::{Fraction, Gyr, Kilometre, Metre};
use std::error::Error;
use std::fmt;
use timeline::{PlanetState, Seed};

pub(crate) use passes::{
    Forcing, cell_length, continental_crust, continents, continents_at, highlands, mountains,
    raise_orogens, volcanoes,
};
pub use plates::DRIFT_REACH_MYR;
pub(crate) use plates::PlateMap;
pub use terrain::{TERRAIN, TERRAINS, terrain_code};

/// Why a body's relief cannot be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReliefError {
    /// The body has no solid surface: the keyframe carries none.
    NoSurface,
    /// The body's radius is not positive: no cell has a size, no surface
    /// a heat flux.
    NoRadius,
}

impl fmt::Display for ReliefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReliefError::NoSurface => write!(f, "world.relief.no-surface"),
            ReliefError::NoRadius => write!(f, "world.relief.no-radius"),
        }
    }
}

impl Error for ReliefError {}

/// The code of the height field.
pub const HEIGHT: &str = "relief.height";

/// The code of the sea mask: 1 where the surface is under the sea, 0
/// elsewhere.
pub const SEA: &str = "relief.sea";

/// The fields the relief lays on the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Relief {
    /// [`HEIGHT`]: metres above the sea.
    pub height: Field,
    /// [`SEA`]: `u8`, categorical, stored exactly.
    pub sea: Field,
    /// [`TERRAIN`], on a body whose terrain units are placed.
    pub terrain: Option<Field>,
    /// Metres the volcanoes pass added to each cell's height, before the
    /// sea-level shift. Kept in memory for the surface layers: never
    /// stored in the world.
    pub cones: Vec<f32>,
}

/// The sea mask of `heights`, given above the sea: 1 on the sea, 0
/// elsewhere. The sea is the largest connected set of cells at or under
/// the waterline, by area, through the grid's neighbours; a tie goes to
/// the set holding the lowest cell index (#1298; Wiki study 80 § 8).
/// The other sets are not sea: the surface's drainage treats them as
/// depressions. A dry world (no liquid, or a share of 0) has no sea
/// cell, whatever its heights.
///
/// # Panics
///
/// Panics when `heights` does not hold one value per cell of `grid`.
pub fn sea_mask(grid: &Grid, heights: &[f32], ocean_share: Option<Fraction>) -> Vec<u8> {
    assert_eq!(heights.len(), grid.cell_count(), "one height per cell");
    if ocean_share.is_some_and(|share| share.get() > 0.0) {
        connected_sea(grid, heights, None)
    } else {
        vec![0; heights.len()]
    }
}

/// The largest connected set of cells at or under 0 ([`sea_mask`]); with
/// `held`, the one that holds the largest area of its cells
/// ([`move_sea`]).
fn connected_sea(grid: &Grid, heights: &[f32], held: Option<&[u8]>) -> Vec<u8> {
    let areas = held_areas(grid, held);
    let mut largest: (f64, Vec<usize>) = (0.0, Vec::new());
    for set in connected_sets(grid, |k| heights[k] <= 0.0) {
        let area: f64 = set.iter().map(|&k| areas[k]).sum();
        // Strictly larger: the first set found, holding the lowest index,
        // keeps a tie.
        if area > largest.0 {
            largest = (area, set);
        }
    }
    let mut sea = vec![0; grid.cell_count()];
    for k in largest.1 {
        sea[k] = 1;
    }
    sea
}

/// The height of the sea: the one at which the sea ([`sea_mask`]) alone
/// covers `ocean_share` of the sphere, or the nearest area it can reach
/// where drowning a sill makes it jump. The share is that of a connected
/// ocean, so the pits apart from the sea take no part of it (#773; Wiki
/// study 95). The area mean on a dry world (no liquid, or a share of 0),
/// the maximum for a share of 1.
pub fn sea_level(grid: &Grid, heights: &[f32], ocean_share: Option<Fraction>) -> f32 {
    match ocean_share.map(Fraction::get) {
        Some(share) if share > 0.0 => connected_quantile(grid, heights, share, None),
        _ => area_mean(grid, heights),
    }
}

/// Places the sea back on `heights` changed since `sea` was laid: shifts
/// them to the level at which the sea covers `ocean_share`, or the nearest
/// area it can reach, and redraws `sea`. The sea stays in its basin: it is
/// the connected set that holds the largest area of the sea before, not
/// the largest of all ([`sea_level`]), which another basin can become
/// (#1468; Wiki study 104).
///
/// # Panics
///
/// Panics when `heights` or `sea` does not hold one value per cell of
/// `grid`.
pub fn move_sea(grid: &Grid, heights: &mut [f32], ocean_share: Fraction, sea: &mut Vec<u8>) {
    let level = connected_quantile(grid, heights, ocean_share.get(), Some(sea));
    for h in heights.iter_mut() {
        *h -= level;
    }
    *sea = connected_sea(grid, heights, Some(sea));
}

/// The height of every cell of `grid` above the sea, in metres, and the
/// sea mask cut from the same sea level, of the body whose state is
/// `state` and whose seed is `seed`. A water sea covers the ocean share
/// ([`sea_level`]); a sea of another liquid holds its volume
/// ([`Forcing::liquid_depth`]), laid last on the relief of a dry world.
/// The closed hollows of a world like Earth then lose most of their depth
/// (`hollows`).
///
/// # Errors
///
/// [`ReliefError::NoSurface`] when the state has no solid surface.
pub fn generate(state: &PlanetState, seed: Seed, grid: &Grid) -> Result<Relief, ReliefError> {
    generate_at(state, state, seed, grid)
}

/// How far `state` is from `present`, the same planet's state at its
/// present, for its plates, in Myr (negative in the past): 0 unless the
/// planet has plates at both dates, since only plates drift (#314). A
/// planet whose regime differs at the date keeps a relief of its own
/// draw (dating the change is #1549).
pub fn drift_myr(state: &PlanetState, present: &PlanetState) -> f64 {
    let plates = |state| Forcing::read(state).is_ok_and(|forcing| forcing.plates);
    if plates(state) && plates(present) {
        // Definition: whole years, so that a date asked 300 Myr from the
        // present is 300 Myr from it, whatever the dates' last bits.
        let years = ((state.age.value().0 - present.age.value().0) * YEARS_PER_GYR).round();
        // Definition: years in a million years (SI prefix).
        years / 1e6
    } else {
        0.0
    }
}

/// [`generate`] for `state` at a date other than the present, whose state
/// is `present`: the plates lie where their rotations have carried them
/// since ([`drift_myr`], `plates::Drift`), with the continents on them;
/// the boundaries' relief, the mountains and the rest are drawn where
/// they lie at the date.
///
/// # Errors
///
/// As [`generate`].
pub fn generate_at(
    state: &PlanetState,
    present: &PlanetState,
    seed: Seed,
    grid: &Grid,
) -> Result<Relief, ReliefError> {
    generate_drifted(state, drift_myr(state, present), seed, grid)
}

/// Height in metres of each cell's ocean floor above the old floor, by
/// its age, on a body whose plates stand `offset` Myr from the present:
/// new crust by the age the drift gives it, the floor the plates carried
/// by its age at the present plus the time since. That present age is the
/// one its height stood for near the present's ridges (`before` the
/// present's continental cells, `crust` those of the speed grid), so the
/// floor of a date close to the present stands as the present's; a floor
/// carried for [`RIDGE_FLOOR_AGE`] or more is old whatever it was.
fn dated_floor(
    grid: &Grid,
    seed: Seed,
    forcing: &Forcing,
    offset: f64,
    drift: &plates::Drift,
    before: &[bool],
    crust: &[bool],
) -> Vec<f32> {
    // Myr to Gyr.
    let gyr = |myr: f64| Gyr(myr / 1000.0);
    let away = gyr(offset.abs());
    let present = (away < RIDGE_FLOOR_AGE).then(|| {
        PlateMap::draw(grid, seed.derive("relief.plates"), before, crust)
            .relief_of(grid, forcing.radius, forcing.gravity, &[Boundary::Ridge])
            .height
    });
    drift
        .origin
        .iter()
        .zip(&drift.age)
        .map(|(origin, age)| {
            let age = match (origin, age, &present) {
                (_, Some(age), _) => gyr(f64::from(*age)),
                (Some(o), None, Some(present)) => {
                    floor_age(Metre(f64::from(present[grid.index_of(*o)]))) + away
                }
                _ => return 0.0,
            };
            floor_height(age).0 as f32
        })
        .collect()
}

/// [`generate_at`] with the plates `offset` Myr from the present
/// ([`drift_myr`]: 0 for a planet that does not drift).
///
/// # Errors
///
/// As [`generate`].
pub fn generate_drifted(
    state: &PlanetState,
    offset: f64,
    seed: Seed,
    grid: &Grid,
) -> Result<Relief, ReliefError> {
    let forcing = Forcing::read(state)?;
    let crust = forcing
        .plates
        .then(|| continental_crust(&plates::speed_grid(), seed, &forcing));
    let mut drift = None;
    let mut before = None;
    let (mut height, continental) = match &crust {
        Some(crust) if offset != 0.0 => continents_at(
            grid,
            seed,
            &forcing,
            Some(&mut |continental| {
                let drawn = plates::Drift::draw(
                    grid,
                    seed.derive("relief.plates"),
                    forcing.radius,
                    offset,
                    continental,
                    crust,
                );
                let origin = drawn.origin.clone();
                drift = Some(drawn);
                before = Some(continental.to_vec());
                origin
            }),
        ),
        _ => continents(grid, seed, &forcing),
    };
    // Where each cell's crust lies at the present, at a date.
    let mut carried = None;
    let (weight, arcs) = if let Some(crust) = &crust {
        let relief =
            match (drift, before) {
                (Some(mut drift), Some(before)) => {
                    // At a date the ocean floor stands by its age, not by its
                    // distance to a ridge.
                    let floor = dated_floor(grid, seed, &forcing, offset, &drift, &before, crust);
                    carried = Some(std::mem::take(&mut drift.origin));
                    let plates = drift.into_map(continental.clone());
                    let relief = plates.relief_off_ridges(grid, forcing.radius, forcing.gravity);
                    for ((h, add), land) in height.iter_mut().zip(&floor).zip(&continental) {
                        if !land {
                            *h += add;
                        }
                    }
                    relief
                }
                _ => PlateMap::draw(grid, seed.derive("relief.plates"), &continental, crust)
                    .relief(grid, forcing.radius, forcing.gravity),
            };
        for (h, add) in height.iter_mut().zip(&relief.height) {
            *h += add;
        }
        raise_orogens(
            grid,
            &mut height,
            &relief.orogeny,
            &relief.elevation,
            &continental,
            forcing.ocean_share,
        );
        (continental_only(&relief.orogeny, &continental), relief.arc)
    } else {
        (
            plateless_weight(grid, seed, &forcing, &continental),
            vec![0.0; grid.cell_count()],
        )
    };
    // A range keeps its crests while its plate carries it: the noise is
    // read where the crust lies at the present.
    let ranges = mountains(grid, seed, &forcing, &weight, |k| {
        noise_place(grid, carried.as_deref(), k)
    });
    let cones = volcanoes(grid, seed, &forcing, &arcs);
    for ((h, m), c) in height.iter_mut().zip(&ranges).zip(&cones) {
        *h += m + c;
    }
    craters::cap_noise(grid, state, &mut height);
    let geysers = geysers::geysers(state, seed.derive("relief.geysers"));
    let radius_km = Kilometre::from(forcing.radius).0;
    if let Some(geysers) = &geysers {
        stripes::cut_stripes(grid, geysers, radius_km, &mut height);
    }
    let lanes = terrain::Lanes::of(state, seed.derive("relief.terrain"));
    let terrain = lanes.as_ref().map(|l| l.lay(grid, state, &mut height));
    let young = geysers
        .as_ref()
        .map(|g| geysers::YoungTerrain::of(g, radius_km));
    craters::craters(
        grid,
        seed.derive("relief.craters"),
        state,
        &mut height,
        forcing.ocean_share,
        young.as_ref(),
        lanes.as_ref(),
    );
    let level = match forcing.liquid_depth {
        Some(depth) => connected_fill(grid, &height, depth.0),
        None => sea_level(grid, &height, forcing.ocean_share),
    };
    for h in &mut height {
        *h -= level;
    }
    let sea = match forcing.liquid_depth {
        Some(_) => connected_sea(grid, &height, None),
        None => sea_mask(grid, &height, forcing.ocean_share),
    };
    // The hollows are apart from the sea, which keeps its cells and level.
    if hollows::calibrated(&forcing) {
        hollows::shallow(grid, &mut height, &sea);
    }
    let sea = Field {
        values: Values::U8(sea),
        categorical: true,
        storage: Storage::Exact,
    };
    let range = HEIGHT_RANGE.0 as f32;
    let height = Field {
        values: Values::F32(height),
        categorical: false,
        storage: Storage::U16 {
            min: -range,
            max: range,
        },
    };
    Ok(Relief {
        height,
        sea,
        terrain,
        cones,
    })
}

/// The mountains' weight of a world without plates: its [`highlands`].
/// With liquid water they stand on the `continental` (thick) cells only,
/// as on a plate world: a range on the thin crust would lift lowland cells above
/// the dichotomy's line (#636). A dry world has no step between its
/// crusts, so its highlands ignore them.
pub(crate) fn plateless_weight(
    grid: &Grid,
    seed: Seed,
    forcing: &Forcing,
    continental: &[bool],
) -> Vec<f32> {
    let weight = highlands(grid, seed);
    if forcing.ocean_share.is_some() {
        continental_only(&weight, continental)
    } else {
        weight
    }
}

/// Where the mountains' noise of cell `k` is read: where its crust lies at
/// the present (`origin`, [`plates::Drift::origin`]) at a date, the cell's
/// own place at the present and on crust the drift made since.
fn noise_place(grid: &Grid, origin: Option<&[Option<[f64; 3]>]>, k: usize) -> [f64; 3] {
    origin
        .and_then(|origin| origin[k])
        .unwrap_or_else(|| grid.point(k))
}

/// A mountains' weight (the orogeny of the plates, or the highlands of a
/// wet world without them, [`plateless_weight`]) kept on the
/// `continental` cells only, 0 elsewhere: the ridged mountains stand
/// [`science::relief::highlands::MOUNTAIN_RELIEF`] above a plateau, which
/// only continental crust has (the same rule as [`raise_orogens`]), so an
/// oceanic cell inside a collision's reach keeps its floor.
///
/// # Panics
///
/// Panics when `orogeny` and `continental` differ in length.
pub(crate) fn continental_only(orogeny: &[f32], continental: &[bool]) -> Vec<f32> {
    assert_eq!(orogeny.len(), continental.len(), "one crust per cell");
    orogeny
        .iter()
        .zip(continental)
        .map(|(&w, &thick)| if thick { w } else { 0.0 })
        .collect()
}

#[cfg(test)]
#[path = "generate_tests.rs"]
mod tests;
