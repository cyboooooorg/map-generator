//! The storms of a giant at the date of its state
//! (`science::giant_storms`, `docs/science/gas-giant-bands.md`).
//!
//! A gas giant has Jupiter's or Saturn's ([`PlanetState::storms`]); an ice
//! giant that takes after Neptune has its dark spots. No other planet has
//! any, nor one whose star drives half of its wind or more. Where a storm
//! lies along its parallel is drawn from the body's seed, and does not move
//! with the date.

use rayon::prelude::*;
use science::giant_storms::{
    CHAIN_COUNT, CHAIN_OVAL, DARK_SPOT_INTERVAL, DARK_SPOT_LIFE, DARK_SPOTS, HEXAGON_CORNERS,
    JUPITER_CYCLONES, NORTH_OVAL, OVAL_BA, Oval, PolarCyclone, SATURN_CYCLONES, WHITE_SPOT_BANDS,
    cyclone_ring, great_spot, white_spot,
};
use science::giant_winds::GiantWinds;
use science::units::{Degree, Metre, Second, Year};
use timeline::{Code, Hemisphere, PlanetClass, PlanetState, Seed, StormProfile, WindProfile};

use crate::fields::{Field, FieldId, Storage, Values};
use crate::grid::Grid;
use crate::relief::plates::unit;

/// The storm: [`storm_code`].
pub const KIND: &str = "storm.kind";

/// Definition: a whole turn, in degrees.
const TURN: f64 = 360.0;

/// Definition: the latitude of a pole, in degrees.
const POLE: f64 = 90.0;

/// The kind of a storm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StormKind {
    /// Jupiter's Great Red Spot.
    GreatSpot,
    /// A white oval of Jupiter, of its chain or its north tropical one.
    WhiteOval,
    /// Jupiter's Oval BA.
    LargeOval,
    /// One of Saturn's Great White Spots, spread round the planet.
    GreatWhiteSpot,
    /// The inside of Saturn's hexagon.
    Hexagon,
    /// A cyclone at a pole or in the ring round it, up to its fastest wind.
    PolarCyclone,
    /// A dark spot of Neptune.
    DarkSpot,
}

/// Definition: the code of a storm: 0 none, 1 a great spot, 2 a white oval, 3
/// a large oval, 4 a great white spot, 5 a hexagon, 6 a polar cyclone, 7 a
/// dark spot.
#[must_use]
pub fn storm_code(kind: Option<StormKind>) -> u8 {
    match kind {
        None => 0,
        Some(StormKind::GreatSpot) => 1,
        Some(StormKind::WhiteOval) => 2,
        Some(StormKind::LargeOval) => 3,
        Some(StormKind::GreatWhiteSpot) => 4,
        Some(StormKind::Hexagon) => 5,
        Some(StormKind::PolarCyclone) => 6,
        Some(StormKind::DarkSpot) => 7,
    }
}

/// Where a storm lies, in degrees; north and east are above zero.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// An ellipse of longitudes and latitudes round a centre.
    Oval {
        latitude: f64,
        longitude: f64,
        size: Oval,
    },
    /// Every longitude between two latitudes.
    Band { south: f64, north: f64 },
    /// The six-sided cap of the pole on the `side` of its sign, a corner at
    /// `longitude`.
    Hexagon { side: f64, longitude: f64 },
    /// A round about the unit vector `centre`, out to the cosine `edge`.
    Disc { centre: [f64; 3], edge: f64 },
}

/// A point of the map, its angles taken once for all the storms: a fine grid
/// has millions of cells.
#[derive(Clone, Copy, Debug)]
struct Place {
    point: [f64; 3],
    latitude: f64,
    east: f64,
}

impl Place {
    /// The place of the unit vector `point`.
    fn of(point: [f64; 3]) -> Place {
        Place {
            point,
            latitude: point[2].clamp(-1.0, 1.0).asin().to_degrees(),
            east: point[1].atan2(point[0]).to_degrees(),
        }
    }
}

/// A storm on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    pub kind: StormKind,
    shape: Shape,
}

impl Storm {
    /// Whether it covers `place`.
    fn covers(&self, place: &Place) -> bool {
        let Place {
            point,
            latitude,
            east,
        } = *place;
        match self.shape {
            Shape::Oval {
                latitude: centre,
                longitude,
                size,
            } => {
                let away = (east - longitude + TURN / 2.0).rem_euclid(TURN) - TURN / 2.0;
                let (x, y) = (
                    2.0 * away / size.length.0,
                    2.0 * (latitude - centre) / size.width.0,
                );
                x * x + y * y <= 1.0
            }
            Shape::Band { south, north } => (south..=north).contains(&latitude),
            Shape::Hexagon { side, longitude } => {
                // Straight sides seen from above the pole: the corners' distance
                // to it, seen from the middle of a side.
                let half = TURN / 12.0; // Definition: half of a sixth of a turn.
                let turn = (east - longitude).rem_euclid(2.0 * half) - half;
                let corner = HEXAGON_CORNERS.0.to_radians().cos();
                let edge = corner * half.to_radians().cos() / turn.to_radians().cos();
                side * point[2] > 0.0 && point[0].hypot(point[1]) <= edge
            }
            Shape::Disc { centre, edge } => {
                point[0] * centre[0] + point[1] * centre[1] + point[2] * centre[2] >= edge
            }
        }
    }
}

/// The storms of `state`, whose winds are `winds`, at its date; the last ones
/// lie over the first. Uses the seed `body.derive("storms")`.
pub fn storms(state: &PlanetState, winds: &GiantWinds, body: Seed) -> Vec<Storm> {
    // No band at all: its star's jet rules.
    if winds.band(Degree(0.0)).is_none() {
        return Vec::new();
    }
    let seed = body.derive("storms");
    let draw = |label: &str| unit(seed.derive(label).get());
    let age = Year::from(*state.age.value());
    if let Some(storms) = &state.storms {
        let side = match storms.hemisphere.value() {
            Hemisphere::South => -1.0,
            _ => 1.0,
        };
        let since = Year::from(*state.age.value() - *storms.epoch.value());
        return match storms.profile.value() {
            StormProfile::Jupiter => jupiter(state, winds, since, side, &draw),
            _ => saturn(state, since, side, &draw),
        };
    }
    let neptune = state.wind_profile.as_ref().map(|p| *p.value()) == Some(WindProfile::Neptune);
    if neptune && *state.class.value() == PlanetClass::IceGiant {
        return dark_spots(age, &draw);
    }
    Vec::new()
}

/// Jupiter's storms, `since` the birth of a great spot on the `side` of its
/// sign: in the zones past the equatorial jet, the great spot in the first,
/// the large oval in the second and the chain in the third, a lone oval in
/// the first of the other side.
fn jupiter(
    state: &PlanetState,
    winds: &GiantWinds,
    since: Year,
    side: f64,
    draw: &impl Fn(&str) -> f64,
) -> Vec<Storm> {
    let [south, north] = [JUPITER_CYCLONES[1], JUPITER_CYCLONES[0]];
    let mut storms = pole(state, &south, side, draw("spot-pole"));
    storms.extend(pole(state, &north, -side, draw("other-pole")));
    let Some(first) = winds.zone(1) else {
        return storms;
    };
    let mut oval = |kind, zone: usize, side: f64, longitude: f64, size: Oval| {
        if let Some((low, high)) = winds.zone(zone) {
            let shape = Shape::Oval {
                latitude: side * (low.0 + high.0) / 2.0,
                longitude,
                size: size.on(first),
            };
            storms.push(Storm { kind, shape });
        }
    };
    let turn = |label: &str| TURN * draw(label);
    let (least, most) = CHAIN_COUNT;
    let count = least + (draw("chain") * f64::from(most - least + 1)) as u32;
    let place = TURN / f64::from(count);
    let slack = (place - CHAIN_OVAL.on(first).length.0).max(0.0);
    for i in 0..count {
        let longitude = place * f64::from(i) + slack * draw(&format!("chain/{i}"));
        oval(StormKind::WhiteOval, 3, side, longitude, CHAIN_OVAL);
    }
    oval(StormKind::LargeOval, 2, side, turn("large-oval"), OVAL_BA);
    oval(
        StormKind::WhiteOval,
        1,
        -side,
        turn("lone-oval"),
        NORTH_OVAL,
    );
    if let Some(size) = great_spot(since) {
        oval(StormKind::GreatSpot, 1, side, turn("great-spot"), size);
    }
    storms
}

/// Saturn's storms, `since` the outbreak of a Great White Spot on the `side`
/// of its sign, the hexagon's too.
fn saturn(state: &PlanetState, since: Year, side: f64, draw: &impl Fn(&str) -> f64) -> Vec<Storm> {
    let mut storms = Vec::new();
    if let Some(rank) = white_spot(since) {
        let row = draw(&format!("white-spot/{rank}")) * WHITE_SPOT_BANDS.len() as f64;
        let (low, high) = WHITE_SPOT_BANDS[row as usize];
        storms.push(Storm {
            kind: StormKind::GreatWhiteSpot,
            shape: Shape::Band {
                south: (side * low).min(side * high),
                north: (side * low).max(side * high),
            },
        });
    }
    storms.push(Storm {
        kind: StormKind::Hexagon,
        shape: Shape::Hexagon {
            side,
            longitude: TURN * draw("hexagon"),
        },
    });
    let [north, south] = SATURN_CYCLONES;
    storms.extend(pole(state, &north, side, draw("spot-pole")));
    storms.extend(pole(state, &south, -side, draw("other-pole")));
    storms
}

/// The `cyclone` of the pole on the `side` of its sign and its ring, turned
/// by the share `turn` of a turn.
fn pole(state: &PlanetState, cyclone: &PolarCyclone, side: f64, turn: f64) -> Vec<Storm> {
    let radius = Metre::from(*state.bulk.radius.value());
    let disc = |latitude: f64, longitude: f64, size: Metre| {
        let (sin, cos) = latitude.to_radians().sin_cos();
        let (y, x) = longitude.to_radians().sin_cos();
        Storm {
            kind: StormKind::PolarCyclone,
            shape: Shape::Disc {
                centre: [cos * x, cos * y, sin],
                edge: (size.0 / radius.0).cos(),
            },
        }
    };
    let mut storms = vec![disc(side * POLE, 0.0, cyclone.radius)];
    let rotation = Second::from(*state.spin.rotation_period.value());
    if let Some(ring) = cyclone_ring(cyclone, radius, rotation) {
        let count = ring.capacity as u32;
        storms.extend((0..count).map(|i| {
            let longitude = TURN * (f64::from(i) + turn) / f64::from(count);
            disc(
                side * (POLE - ring.colatitude.0),
                longitude,
                cyclone.ring_radius,
            )
        }));
    }
    storms
}

/// Neptune's dark spots at the `age` of the star.
fn dark_spots(age: Year, draw: &impl Fn(&str) -> f64) -> Vec<Storm> {
    let step = DARK_SPOT_INTERVAL.0;
    let since = age.0 - step * draw("dark-spots");
    let last = since.div_euclid(step) as i64;
    let (short, long) = (DARK_SPOT_LIFE.0.0, DARK_SPOT_LIFE.1.0);
    // The two born last: the one before is gone, a life being shorter than
    // two intervals.
    (last - 1..=last)
        .filter_map(|rank| {
            let own = |what: &str| draw(&format!("dark-spot/{rank}/{what}"));
            let life = short * (long / short).powf(own("life"));
            if since - step * rank as f64 >= life {
                return None;
            }
            let (latitude, length, width) =
                DARK_SPOTS[(own("size") * DARK_SPOTS.len() as f64) as usize];
            Some(Storm {
                kind: StormKind::DarkSpot,
                shape: Shape::Oval {
                    latitude,
                    longitude: TURN * own("longitude"),
                    size: Oval {
                        length: Degree(length),
                        width: Degree(width),
                    },
                },
            })
        })
        .collect()
}

/// The storm of each cell of `grid`.
pub fn cells(storms: &[Storm], grid: &Grid) -> Vec<Option<StormKind>> {
    (0..grid.cell_count())
        .into_par_iter()
        .map(|k| {
            let place = Place::of(grid.point(k));
            storms.iter().rfind(|s| s.covers(&place)).map(|s| s.kind)
        })
        .collect()
}

/// The field `storm.kind` of `cells`.
pub fn field(cells: &[Option<StormKind>]) -> (FieldId, Field) {
    let field = Field {
        values: Values::U8(cells.iter().map(|kind| storm_code(*kind)).collect()),
        categorical: true,
        storage: Storage::Exact,
    };
    (FieldId(Code::of(KIND)), field)
}

#[cfg(test)]
#[path = "storm_tests.rs"]
mod tests;
