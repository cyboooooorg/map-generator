//! The map generator: turns one keyframe or event state of one body
//! (a `timeline::PlanetState` its caller passes in) into a world on the
//! cube-sphere simulation grid.
//!
//! It spatializes the global state and never feeds anything back into the
//! system engine. It never reads the kind of the central object.
//!
//! Features: `fixtures` adds the `fixtures` module (reference bodies for tests and
//! previews); `testing` makes public the internals the `regression` crate
//! reads (`stats`, the relief `craters`, a few climate helpers), private
//! otherwise.

mod build;
pub mod climate;
pub mod cloud;
mod error;
mod fields;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
mod grid;
mod project;
pub mod relief;
// Internals the regression crate reads (`testing` feature); private otherwise.
#[cfg(any(test, feature = "testing"))]
pub mod stats;
#[cfg(not(any(test, feature = "testing")))]
mod stats;
pub mod storm;
pub mod surface;
pub mod wind;

use timeline::WorldEngine;

/// Definition: the version of what the map generator produces, bumped by
/// any change to it (a law, a field, a grid layout). Cached worlds of
/// another version are never read.
///
/// History: 3 stores the temperature statistics and the sea ice
/// (`climate.*`); 4 keeps the boundary between the thick and the thin
/// crust sharp (the continents' noise rises across the crust line, and a
/// wet world's highland ranges stand on the thick crust only, #636); 5
/// stores the temperatures over 20 to 4300 K instead of 20 to 3000 K
/// (#841); 6 stores the precipitation: mean, wettest and driest step (W3b,
/// #798); 7 stores the seasonal statistics (the summer half, the warm
/// season, the precipitation of each half) and the Köppen-Geiger class
/// (#861); 8 stores the surface layers: the sea's liquid, the snow
/// season, the material and the vegetation (W4b, #862); 9 adds the
/// impact craters to the relief (#634); 10 was reserved for #979, unused;
/// 11 caps the relief of impact-shaped bodies before their craters and
/// gives basins Williams & Zuber's depths (#984); 12 sublimates the
/// snowpack before calling ice perennial (#979); 13 lays regolith, not
/// soil, on land whose every step is below 0 °C (#992); 14 lays no soil
/// and no salt where liquid water cannot stand at the surface (#1011); 15
/// ices the land of a world with no water cycle inside the edge of its
/// ice sheets, not its ice line (#1018); 16 stores the named biome (W4c,
/// #863); 17 gives an impact-shaped rock body's basins the Moon's at
/// their diameter times Baker et al.'s Mercury-to-Moon ratio there,
/// grown as 1.62/g below the Moon's gravity; an icy crust keeps its own
/// transition (#1051); 18 turns the rain's wind from the easterlies to
/// the westerlies over one zonal band round the Hadley edge, not at it
/// (#997); 19 sets the rock crust's strength on Earth's central 3 km
/// transition, 9.2 MPa, with no weakening of a wet crust (#1147); 20
/// takes the lee factor refitted on the CIPM air of #1229, 0.574; 21
/// routes the water by Freeman's multiple flow directions on the filled
/// surface and its flats' gradient, sizes the closed basins' lakes from
/// the Fu runoff it carries to their floors, upstream overflow included,
/// finds the closed catchments by it, and stores the river discharge,
/// `hydrology.discharge` (#408); 22 keeps as sea only the largest
/// connected set under the waterline, lays the lakes on
/// `surface.liquid` (a closed basin's lake flooded from its pit, an
/// overflowing depression filled to its spill level) and names them
/// with the `lake` biome (#1298); 23 sizes a closed lake on its own
/// cells as it floods them, its inflow without the runoff of the cells it
/// covers and its precipitation and evaporation those of its cells
/// (#1302); 24 erodes the relief by its rivers before the climate
/// (stream power with deposition, FastScape's implicit step over
/// 2.5 Myr), places the sea level back at the ocean share and runs the
/// climate on the eroded relief (#635); 25 under-relaxes the erosion's
/// deposition between sweeps (ω = 1/2), damping their period-2
/// oscillation (#1380); 26 cuts the geysers' tiger stripes into the
/// relief of an icy body whose ice shell vents and keeps the craters out
/// of the young cap round their pole (#537); 27 fills each depression's
/// sub-depressions from their own water and merges them when full, a
/// full one standing as an open lake (#1313); 28 fills an overflowing
/// depression's floor with the sediment reaching it, up to its spill
/// level, and passes the rest on, as FastScape's lakes do (#1415); 29
/// breaches the overflowing depressions before the erosion's steps, at
/// the least total change of height (Soille 2004a), and keeps the closed
/// ones (#1420);
/// 30 refits the erodibility table on the reference world of system
/// engine 101 (#774); 31 gives the whole ocean share to the connected
/// sea, refits the erodibility table on the reference world's new sea,
/// and leaves the pits off the sea dry where no water balance sizes
/// their lakes (#773); 32 lays a sea of hydrocarbons or nitrogen from its
/// volume, and gives every world whose liquid is not water, lava's too,
/// the relief of a dry world (#773, #846); 33 takes the net evaporation
/// of an overflowing depression's lake off the water it passes on, in
/// the discharge and in the erosion (#1408); 34 lays dry salt, a playa, on
/// the lowest cell of a closed hollow whose water floods no cell (#1317);
/// 36 refits the erodibility table on the reference world of system
/// engine 117, which has Earth's day (#1533); 37 only cuts the outlets of
/// the overflowing depressions before the erosion's steps, down to the pit
/// or the base level, raises no floor, and keeps the sea placed back
/// after the erosion in the basin it was in (#1468); 39 names a world by
/// the date of its state instead of its keyframe's index, in the world
/// file's header too, so that a world exists at a date other than the
/// present (#314): the fields are unchanged; 40 lays out the climates of
/// system engine 121 (#1505), its own code unchanged; 41 leaves the
/// hollows of the land a quarter of their depth, before the erosion, on a
/// plate world whose sea can cover its thin crust, and refits the
/// erodibility table on the reference world's new relief (#1433); 42
/// cools one side of the oceans and warms the other, as the gyres do
/// (#321); 43 reads the plates' speeds (their sinking edges and their
/// geometry) on a fixed grid of 128 cells a side instead of the world's
/// own, so that a body's plates move the same way at every cell size
/// (#314, study 109); 44 drifts the plates of a world at a date other
/// than the present, with the continents on them (#314): the present's
/// worlds are unchanged; 45 dries the cold seas and the land beside them,
/// gives the coast's air the sea's anomaly, and refits the erodibility
/// table on it (#320); 47 lays the bare ground of an ice crust as ice
/// instead of regolith, and takes the tidal episode of an icy moon out of
/// the young lava (#1604, #1360, study 115); 48 raises the plateau of a
/// continental margin only where its continent advances on the trench
/// fast enough, at every date, and reads the boundaries of a dated world
/// on a smoothed plate map (#1593, study 114); 50 lays the winds and the
/// bands of a giant or a mini-Neptune, which had no world (#1605, study
/// 117): the other worlds are unchanged; 53 adds a giant's clouds and
/// colours (#298, study 119), again without a change to the other worlds;
/// 55 takes for good, at a date other than the present, the ocean floor
/// that went under another plate on the way (#1586, study 118): the
/// present's worlds are unchanged; 57 lays the ocean floor of a date
/// other than the present by its age, new floor by the time since its
/// ridge made it (#1586, study 118): the present's worlds are unchanged;
/// 58 lays the storms of a giant over its clouds (#1606, study 121): the
/// other worlds are unchanged; 59 fades the rain inland over 1500 km
/// instead of 600, fitted on Earth's measured rain, leaves the hollows of
/// the land a fifth of their depth, opens the closed basins their sediment
/// fills, and refits the erodibility table on them (#1582, study 116); 46,
/// 49, 51, 52, 54 and 56 were never released; 60 reads the mountains'
/// noise, at a date other than the present, where the crust lies at the
/// present, so that a range keeps its crests while its plate carries it
/// (#1586, study 118): the present's worlds are unchanged; 62 digs icy
/// craters as deep as Ganymede's, with a rim of 30 % of their depth, and
/// caps the noise of an airless body at the depth of the deepest crater not
/// drawn, no longer its depth and rim (#507, study 124); 63 waters the
/// east of the subtropical continents and dries their west, by the wave
/// the heated land sends westward (#1645, study 123); 64 caps this noise
/// at the depth of a 60 km crater on any grid, and under 3.5 km on an ice
/// crust (#1653, study 125); 66 lets the seas recharge the air that rains
/// inland over the length it dries on, so that a narrow sea waters its
/// shores less than an ocean does, and refits the erodibility table on it
/// (#1649, study 130); 68 lays the bright terrain of a tidal episode as
/// lanes, with its own craters, 250 m under the dark terrain (#1607, study
/// 122); 69 grows the plates over the crust, a step over the ocean
/// costing twice one over a continent and a step across a coast 0.1 rad
/// more, so that the present has Earth's lengths of collision and of
/// Andean margin, and refits the erodibility table on them (#1600, study
/// 129).
pub const ENGINE_VERSION: WorldEngine = WorldEngine(69);

/// Every field code [`build()`] can store: a world holds a subset of
/// them, by its body. A caller can refuse any other code before it
/// builds (the CLI's `--field`, #787); `build` checks in debug builds
/// that its fields are listed.
pub const FIELDS: &[&str] = &[
    relief::HEIGHT,
    relief::SEA,
    relief::TERRAIN,
    climate::MEAN,
    climate::WARMEST,
    climate::COLDEST,
    climate::SEA_ICE,
    climate::SUMMER,
    climate::WARM_SEASON,
    climate::PRECIPITATION_MEAN,
    climate::PRECIPITATION_WETTEST,
    climate::PRECIPITATION_DRIEST,
    climate::PRECIPITATION_SUMMER_MEAN,
    climate::PRECIPITATION_SUMMER_DRIEST,
    climate::PRECIPITATION_SUMMER_WETTEST,
    climate::PRECIPITATION_WINTER_DRIEST,
    climate::PRECIPITATION_WINTER_WETTEST,
    climate::KOPPEN,
    surface::LIQUID,
    surface::MATERIAL,
    surface::SNOW_SEASON,
    surface::VEGETATION,
    surface::BIOME,
    surface::DISCHARGE,
    wind::ZONAL,
    wind::BAND,
    cloud::TOP,
    cloud::RED,
    cloud::GREEN,
    cloud::BLUE,
    storm::KIND,
];

pub use build::{BuildError, Note, build, erode_relief, eroded_relief, erodibility_fit};
pub use error::WorldError;
pub use fields::{Field, FieldId, Storage, Values, World};
pub use grid::{DEFAULT_CELL, Grid, MAX_CELLS, MAX_N, default_cell};
pub use project::{Raster, project};
