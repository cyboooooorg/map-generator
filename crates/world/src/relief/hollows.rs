//! The depth of the hollows the noise leaves on land, brought to Earth's.

use science::relief::crust::continental_share;
use science::relief::spectrum::Analogue;

use super::Forcing;
use crate::grid::Grid;
use crate::surface::{Around, fill};

/// Calibration: the share of its depth a hollow of the drawn relief
/// keeps. Fitted on ETOPO 2022's depressions on the same grids: on the
/// eroded `earth-like` worlds of the oracle's seeds 1 to 16 they cover
/// 9.0 % of the land, 112 m deep on average, at 60 km and 12.5 %, 116 m,
/// at 15 km (a probe of world engine 37, before the erodibility was
/// refitted), against ETOPO's 9.6 %, 115 m, and 12.1 %, 103 m. It stands
/// for the sediment, the subsidence and the captures of a long history;
/// no published law was found (Wiki study 106; the user's choice,
/// 2026-12-29, #1433). It was kept when the erosion census took only the
/// hollows that hold their water (Wiki study 116, § 10, #1582). See
/// `docs/science/mountains-and-gravity.md#depth-of-the-closed-hollows`.
const KEPT_DEPTH: f32 = 0.25;

/// Whether [`KEPT_DEPTH`] holds on the world of `forcing`: one with
/// Earth's crusts whose water sea can cover the whole thin crust, as
/// Earth's does. Under that share bare ocean floor is land, and a hollow
/// of it is an ocean basin, not a closed basin of a continent (the
/// user's choice, 2026-12-29, #1433).
pub(super) fn calibrated(forcing: &Forcing) -> bool {
    let thin = 1.0 - continental_share(Analogue::Earth).get();
    forcing.analogue == Analogue::Earth
        && forcing.ocean_share.is_some_and(|share| share.get() >= thin)
}

/// Leaves every hollow of the land of `height` [`KEPT_DEPTH`] of its
/// depth under its spill level, its outline kept. The cells outside the
/// hollows and those of `sea` (1, at least one cell) do not move.
pub(super) fn shallow(grid: &Grid, height: &mut [f32], sea: &[u8]) {
    let level = fill(&Around::new(grid), height, sea);
    for (h, level) in height.iter_mut().zip(level) {
        *h = level - (level - *h) * KEPT_DEPTH;
    }
}

#[cfg(test)]
#[path = "hollows_tests.rs"]
mod tests;
