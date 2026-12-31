//! The clouds and the true colours of a giant or a mini-Neptune, by band
//! (`science::giant_clouds`, `docs/science/gas-giant-bands.md`).

use rayon::prelude::*;
use science::giant_clouds::{Cloud, GiantClouds, Reflectance, Tint};
use science::giant_winds::{ColdWinds, GiantWinds};
use science::relief::volcanoes::heat_flux;
use science::units::Metre;
use timeline::{Code, PlanetState};

use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;
use crate::storm::StormKind;
use crate::wind::{equilibrium, latitude};

/// The cloud on top: [`cloud_code`], the same everywhere.
pub const TOP: &str = "cloud.top";
/// The reflectance under a white light in the red of linear sRGB, 1 for a
/// white sheet.
pub const RED: &str = "cloud.reflectance.red";
/// As [`RED`], in the green.
pub const GREEN: &str = "cloud.reflectance.green";
/// As [`RED`], in the blue.
pub const BLUE: &str = "cloud.reflectance.blue";

/// Definition: the code of a cloud: 0 a clear air, 1 methane, 2 ammonia, 3
/// water, 4 haze, 5 deep silicates, 6 high silicates.
#[must_use]
pub fn cloud_code(cloud: Cloud) -> u8 {
    match cloud {
        Cloud::Clear => 0,
        Cloud::Methane => 1,
        Cloud::Ammonia => 2,
        Cloud::Water => 3,
        Cloud::Haze => 4,
        Cloud::DeepSilicate => 5,
        Cloud::Silicate => 6,
    }
}

/// The clouds of `state`, whose cold winds are of `kind`; `None` when its
/// mass, its light or its heat is out of the laws' domain.
pub fn clouds(state: &PlanetState, kind: ColdWinds) -> Option<GiantClouds> {
    let radius = Metre::from(*state.bulk.radius.value());
    let mass = *state.bulk.mass.value();
    let heat = heat_flux(state.heat.total(), radius);
    GiantClouds::new(kind, mass, equilibrium(state), heat)
}

/// The storm of `kind` whose colour is known; `None` for one that shows in
/// `storm.kind` alone.
fn tint(kind: StormKind) -> Option<Tint> {
    match kind {
        StormKind::GreatSpot => Some(Tint::GreatSpot),
        StormKind::LargeOval => Some(Tint::OvalBa),
        StormKind::WhiteOval => Some(Tint::WhiteOval),
        StormKind::DarkSpot => Some(Tint::DarkSpot),
        StormKind::GreatWhiteSpot | StormKind::Hexagon | StormKind::PolarCyclone => None,
    }
}

/// The four fields of `clouds` on `grid`, in the bands of `winds` and under
/// `storms`, the storm of each cell.
pub fn fields(
    clouds: &GiantClouds,
    winds: &GiantWinds,
    storms: &[Option<StormKind>],
    grid: &Grid,
) -> [(FieldId, Field); 4] {
    let colours: Vec<Reflectance> = (0..grid.cell_count())
        .into_par_iter()
        .map(|k| match storms[k].and_then(tint) {
            Some(tint) => clouds.storm_colour(tint),
            None => clouds.colour(winds.band(latitude(grid, k))),
        })
        .collect();
    let field = |code, values, categorical| {
        let field = Field {
            values,
            categorical,
            storage: Storage::Exact,
        };
        (FieldId(Code::of(code)), field)
    };
    let channel = |i: usize| Values::F32(colours.iter().map(|c| c[i] as f32).collect());
    let top = vec![cloud_code(clouds.top()); grid.cell_count()];
    [
        field(TOP, Values::U8(top), true),
        field(RED, channel(0), false),
        field(GREEN, channel(1), false),
        field(BLUE, channel(2), false),
    ]
}

#[cfg(test)]
#[path = "cloud_tests.rs"]
mod tests;
