//! Where the terrain units of a body lie ([`Lanes`]): the bright terrain a
//! tidal episode renewed on an icy moon, as lanes across the old dark
//! terrain (Ganymede; Wiki study 122). The units of other bodies are not
//! placed (#552).
use super::craters::Rng;
use super::geysers::{cross, dot, normalize};
use crate::fields::{Field, Storage, Values};
use crate::grid::Grid;
use rayon::prelude::*;
use science::units::Metre;
use std::f64::consts::{GOLDEN_RATIO, TAU};
use timeline::{PlanetState, Renewal, Seed};

/// The code of the terrain field: how the unit under each cell was last
/// renewed, by [`terrain_code`]. Only on a body whose units are placed.
pub const TERRAIN: &str = "surface.terrain";

/// Every [`Renewal`], in the order of its code in [`TERRAIN`], from 1.
pub const TERRAINS: [Renewal; 8] = [
    Renewal::Formation,
    Renewal::Plates,
    Renewal::Episodic,
    Renewal::HeatPipe,
    Renewal::IceLid,
    Renewal::LiquidCycle,
    Renewal::VolatileIce,
    Renewal::TidalEpisode,
];

/// The code of `renewal` in [`TERRAIN`], from 1.
pub fn terrain_code(renewal: Renewal) -> u8 {
    let place = TERRAINS.iter().position(|&r| r == renewal);
    place.expect("TERRAINS lists every renewal") as u8 + 1
}

/// Source: Ganymede's mean radius, km (JPL SSD, planetary satellite physical
/// parameters), the body the lanes' sizes below are given for.
const GANYMEDE_RADIUS_KM: f64 = 2631.2;
/// Calibration: the width of a lane, km, on Ganymede, even in the logarithm:
/// "10s to 100s of kilometers" (Pappalardo et al. 2004), without those under
/// 100 km, which leave no dark block of Galileo Regio's size (study 122,
/// `docs/science/impact-craters.md`).
const LANE_WIDTH_KM: (f64, f64) = (100.0, 900.0);
/// Calibration: the length of a lane, km, as [`LANE_WIDTH_KM`]: the largest
/// dark block is 4 to 14 % of the globe; Galileo Regio, 3,200 km across
/// (NASA), is 8.9 %.
const LANE_LENGTH_KM: (f64, f64) = (1000.0, 8000.0);
/// Calibration: how far the bright terrain lies under the dark one, m: the
/// middle of the 0 to 500 m of Schenk et al. 2021 on Ganymede, lower as in
/// Pappalardo et al. 2004 (study 122).
const BRIGHT_DEPTH: Metre = Metre(250.0);
/// Definition: the points over the sphere the lanes' share is counted on,
/// the same on every grid.
const SHARE_POINTS: u32 = 20_000;
/// Definition: the most lanes tried, against a share no lane comes nearer to.
const LANE_TRIES: u64 = 1000;

/// A stretch of a great circle, with its width.
#[derive(Clone, Copy, Debug)]
struct Lane {
    centre: [f64; 3],
    /// Unit normal of its great circle.
    normal: [f64; 3],
    /// Sine of half its width.
    across: f64,
    /// Cosine of half its length.
    along: f64,
}

impl Lane {
    fn draw(rng: &mut Rng) -> Lane {
        let centre = on_sphere(rng.unit(), rng.unit());
        let other = on_sphere(rng.unit(), rng.unit());
        let mut half = |(low, high): (f64, f64)| {
            low * (high / low).powf(rng.unit()) / GANYMEDE_RADIUS_KM / 2.0
        };
        Lane {
            centre,
            normal: normalize(cross(centre, other)),
            across: half(LANE_WIDTH_KM).sin(),
            along: half(LANE_LENGTH_KM).cos(),
        }
    }

    fn covers(&self, p: [f64; 3]) -> bool {
        let off = dot(p, self.normal);
        off.abs() <= self.across && dot(p, self.centre) >= self.along * (1.0 - off * off).sqrt()
    }
}

/// The point of the unit sphere at the fraction `turn` of a turn and the
/// fraction `height` of the axis: even in area.
fn on_sphere(turn: f64, height: f64) -> [f64; 3] {
    let z = 2.0 * height - 1.0;
    let r = (1.0 - z * z).sqrt();
    let (s, c) = (TAU * turn).sin_cos();
    [r * c, r * s, z]
}

/// The lanes of the terrain a tidal episode renewed.
#[derive(Clone, Debug)]
pub struct Lanes {
    lanes: Vec<Lane>,
    /// The episode's place among the body's units.
    pub(super) unit: usize,
}

impl Lanes {
    /// The lanes of `state`, `None` without a tidal episode's unit. They are
    /// drawn one after the other, at random places and directions, until
    /// they cover the unit's share ([`draw`]). Their sizes scale with the
    /// body's radius.
    pub(super) fn of(state: &PlanetState, seed: Seed) -> Option<Lanes> {
        let units = &state.surface.as_ref()?.terrain.units;
        let unit = units
            .iter()
            .position(|u| *u.renewal.value() == Renewal::TidalEpisode)?;
        let share = units[unit].share.value().get();
        Some(Lanes {
            lanes: draw(share, seed),
            unit,
        })
    }

    /// Lanes covering `share` of a body, whose first unit they are.
    #[cfg(test)]
    pub(super) fn with(share: f64, seed: Seed) -> Lanes {
        Lanes {
            lanes: draw(share, seed),
            unit: 0,
        }
    }

    /// Whether the unit vector `p` lies on a lane.
    pub(super) fn covers(&self, p: [f64; 3]) -> bool {
        self.lanes.iter().any(|lane| lane.covers(p))
    }

    /// Gives the lanes of `height` back their heights of `fresh`.
    pub(super) fn restore(&self, grid: &Grid, height: &mut [f32], fresh: &[f32]) {
        height
            .par_iter_mut()
            .zip(fresh)
            .enumerate()
            .filter(|(k, _)| self.covers(grid.point(*k)))
            .for_each(|(_, (h, fresh))| *h = *fresh);
    }

    /// Lowers the lanes of `height` (metres) by [`BRIGHT_DEPTH`] and gives
    /// the field [`TERRAIN`].
    pub(super) fn lay(&self, grid: &Grid, state: &PlanetState, height: &mut [f32]) -> Field {
        let units = &state
            .surface
            .as_ref()
            .expect("units have a surface")
            .terrain
            .units;
        let code = |k: usize| terrain_code(*units[k].renewal.value());
        // The episode's unit comes with one other, the lid it broke.
        let (bright, dark) = (code(self.unit), code(usize::from(self.unit == 0)));
        let codes = height
            .par_iter_mut()
            .enumerate()
            .map(|(k, h)| {
                if self.covers(grid.point(k)) {
                    *h -= BRIGHT_DEPTH.0 as f32;
                    bright
                } else {
                    dark
                }
            })
            .collect();
        Field {
            values: Values::U8(codes),
            categorical: true,
            storage: Storage::Exact,
        }
    }
}

/// Lanes covering about `share` of the sphere: a lane stays if it brings them
/// nearer to it, until it is reached or after [`LANE_TRIES`].
fn draw(share: f64, seed: Seed) -> Vec<Lane> {
    let n = f64::from(SHARE_POINTS);
    let mut dark: Vec<[f64; 3]> = (0..SHARE_POINTS)
        .map(|i| on_sphere(f64::from(i) / GOLDEN_RATIO, (f64::from(i) + 0.5) / n))
        .collect();
    let goal = (1.0 - share) * n;
    let mut lanes = Vec::new();
    for i in 0..LANE_TRIES {
        let missing = dark.len() as f64 - goal;
        if missing <= 0.0 {
            break;
        }
        let lane = Lane::draw(&mut Rng::cell(seed, [i, 0, 0, 0, 0]));
        let covered = dark.iter().filter(|&&p| lane.covers(p)).count();
        if (covered as f64 - missing).abs() < missing {
            dark.retain(|&p| !lane.covers(p));
            lanes.push(lane);
        }
    }
    lanes
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
