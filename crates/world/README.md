# `world`: the map generator

Turns one keyframe or event state of one body into a world on the cube-sphere
simulation grid: relief, spatialized climate, seasonal statistics, Köppen class,
surface layers, named biomes. It never feeds back into the system engine and
never reads the kind of the central object.

## What it holds

- `Grid`: the equi-angular cube sphere, cell `k = (face * n + y) * n + x`,
  eight neighbours across edges and corners, and the area of each cell.
  `Grid::for_radius(radius, default_cell(radius))` sizes a face: 15 km
  cells, finer under the Moon's radius (the Moon's count, 2 km at least),
  8 M at most (`MAX_CELLS`). Areas sum to `4 pi`: weight statistics by them.
- `World`: a grid, the body's designation, its state's date, the system
  engine version, the world engine version (`ENGINE_VERSION`, see
  below) and named fields. `World::insert` refuses a field of the wrong
  length, a duplicate code, or a storage mode that does not fit (`u16`
  storage needs finite values); errors are `WorldError` codes, never
  text. Fields are `f32`, `u16` or `u8`; categorical ones (classes) are
  integers. Each declares how it is quantised for storage.
- `project(world, field, width)`: a plate carree `Raster` of
  `width x width/2`. Each pixel is the area-weighted mean of the cells in
  its footprint, or the weighted mode for a categorical field. Pure and
  deterministic; colours and PNG encoding live in `adapters`.
- `relief::generate(state, seed, grid)`: a `Relief` with the height field
  `relief.height` of one body, in metres **above sea level**, and its sea
  mask `relief.sea` (see below), its `surface.terrain` if its units are placed,
  and the metres of its volcanoes pass per cell (`cones`, in memory only).
- `build(state, present, seed, grid, body, engine)`: the whole flow of one
  planet state to its `World` (the relief, drifted from `present`'s, a first
  climate, the erosion, the climate again, the surface layers) and its notes,
  `world::Note` values (`NoZonalProfile`, `DriftPastReach`, `TemperatureOutOfRange`,
  `NoWaterCycle`, `PrecipitationClamped`, then `NoPlants`, `NoOutlet`) in that
  order, rendered as `world.*` codes by `adapters::render_note`. `FIELDS`
  lists every code it can store, for a caller to refuse others early. A caller
  adds only the cache, the store and the export, and stores the notes with the
  world (the `MGWORLD` codec of `adapters`): nothing recomputes them on a
  cache hit. Surface layers, relief searches, precipitation, the erosion's
  cells and a projection's rows run on rayon, same at any thread count.
  A giant or a mini-Neptune has no ground: its world holds `wind.zonal` (eastward,
  m s⁻¹), `wind.band`, `cloud.top`, `storm.kind` (codes), `cloud.reflectance.*`:
  [the bands page](../../docs/science/gas-giant-bands.md#the-winds-and-bands-of-the-rewrite).

## Fixtures

The `fixtures` feature adds Earth, Mars and Venus for tests and previews; the
heavy relief tests need it: run them with `mise run test:heavy`, not `-p world`.
`testing` makes public what `regression` reads: `stats`, the relief `craters`,
`noise`, `passes`, `plates`.

## Engine version

`ENGINE_VERSION` is the world engine version (a `WorldEngine`, not the
system's `EngineVersion`), stored in every world and in its cache key.
Bump it with any change to what the map generator produces (a field, an
algorithm, a constant, a quantisation); a system engine change has its
own version, and a cached world is current only when both match.

## Relief

`relief::generate` builds the height of every cell from the physical
forcings of a `PlanetState` (radius, surface gravity, tectonic regime,
heat flux, liquid, ocean share) and a body `Seed`; it never reads what the
central object is. Passes, in order, each drawing from its own label of
the body seed (no shared stream):

1. `continents` (`relief.continents`): fractal noise of the analogue's
   Hurst exponent, the crust line (area quantile of the thick-crust
   share), Airy's step between the crusts, the continental slope.
2. Plates (`relief.plates`, plate worlds only): `PlateMap::draw` (grown
   over the crust, speeds on a 128-cell grid; `plates::Drift` at a date:
   lost floor stays gone, boundaries smoothed over 375 km), `PlateMap::relief`
   (at a date the ocean floor stands by its age, not a ridge's distance; an Andean
   plateau only where the continent advances), `raise_orogens` lifts
   continental columns. Without plates, `highlands` takes their place.
3. `mountains` (`relief.mountains`): ridged noise (read where the crust
   lies at the present) weighted by the orogeny, up to `MOUNTAIN_RELIEF`.
4. `volcanoes` (`relief.volcanoes`): cones from the heat flux, and along
   the arcs.
5. `geysers` and `stripes` (`relief.geysers`): where the ice shell has a
   `vent_cap`, troughs between ridges are cut round one pole (500 m by 2 km,
   Porco et al. 2006), and no crater is centred in the young cap round them.
   `relief.terrain` lays a tidal episode's unit as lanes 250 m lower (#1607).
6. `craters` (`relief.craters`): the impact craters of each terrain unit, from
   its age and the surface's flux and crater size against the Moon's
   (`science::craters`: the lunar chronology, Hartmann's sizes capped at
   saturation, the transition of the crust, Pike's depths and rims, peak rings,
   Williams & Zuber's basin depths, the basins' share of relief, Ganymede's
   depths on ice, the air's screen), 4 cells across or more, dug oldest first.
   On an impact-shaped body (airless, a stagnant or episodic lid) the relief
   before them is first scaled down to the depth of a 60 km crater, 3.5 km at
   most on ice (`noise_cap_km`, #1653). On a world with liquid water, those
   under the sea's height before them leave nothing. `craters::field` gives the
   crater list for tests (`crates/regression/tests/craters_census.rs`).
7. Sea level: the height at which the connected sea alone covers
   `ocean_share` (`connected_quantile`, #773; the area mean without liquid) is
   subtracted; `move_sea` puts it back, eroded. Other liquids lie by volume. Then
   `hollows` keeps 1/5 of the closed hollows' depth, on plates with 59 % of sea.

The height is stored as `relief.height`, `u16` over plus or minus 25 km
(`HEIGHT_RANGE`), a step under a metre. The sea mask `relief.sea`
(`sea_mask`) is `u8`, categorical, stored exactly: 1 on the largest
connected set of cells at or under 0 m on a world with an ocean share
above 0 or an inventory of hydrocarbons or nitrogen, 0 elsewhere (#1298;
other pits are lakes or land); none without (no liquid, lava, a frozen
ocean, #1483). The mask is cut from the same level, before the height is
quantised for storage: it is the authority on what is sea. A stored
height decodes within half a quantisation step (under 0.4 m) of its
value, so the cell at the sea level itself may read slightly above 0
once cached; read the mask, not the sign of the height. The climate (W3)
reads it for heat capacity and moisture. The same seed gives the same
relief. The censuses run in tier 2 on the shared reference planets
(`crates/regression/tests/relief.rs`, `mise run ci`): the land share and
the sea floor over 1 km and Earth's H on the wet plate-tectonics
planets, Venus within 1 km on the dry, solid, episodic ones, no
saturation and determinism; they print the rest of Earth's hypsometry,
which W2 does not model. What no reference matches stays in tier 3
(`crates/world/tests/relief_heavy.rs`, `mise run test:heavy`): no
saturation at 0.2 and 3 g, and on a wet Mars-like world the highland
share counted by height (0.55-0.61, cut at the col of the
hypsometry) and H (0.53 +- 0.08). The continents' noise rises across
the crust line and a wet world's highland ranges stand on the thick
crust only, so the boundary between the provinces stays sharp (#636).
The laws and the departures are in
[mountains and gravity](../../docs/science/mountains-and-gravity.md) and
[plate tectonics](../../docs/science/plate-tectonics.md).

## Climate

`climate::Forcing::read(state)` reads the physical forcings of a keyframe
that the map's temperature needs: the zonal seasonal profile
(`Surface.zonal`, 36 bands, 12 steps, land and sea), the ice line and
the ice sheets' edge (#1018) and the surface lapse rate `Gamma_s`
(`science::energy_balance::spatial`). It also carries the published water
cycle (`water`, none when the keyframe publishes none), the air's gas
weights, the surface pressure and gravity, which the precipitation reads.
`climate::upwind` finds, for each cell, the window upwind along its
parallel (east inside the Hadley edge, west poleward, the two mixed over
one zonal band round the edge) and returns the shadow (the highest height
above the cell's over the land up to the first sea sample upwind: the sea
resets it) and the crest, the top of that run, where the lee's reach is read. It
samples each parallel once, every half cell, on rows half a cell apart in
latitude; a cell reads the row nearest its latitude, and sliding maxima over the
row (the shadow's emptied at each sea sample) give every window at once.
`climate::local_rise` returns the cell's rise above the lowest height within 40
km of it (Daly et al. 2002's effective terrain), so a plateau rises only along
its slopes. It scans a square of cells on the cell's own face that holds every
cell within reach, and walks the neighbours only near a face's edge.

`climate::precipitation` spreads the engine's band rain over the cells at each
step: the band rain read linearly in `x = sin(lat)`, times the moisture the seas
give the air (`climate::recharge`, solved on coarse cells), the loss on and
beside a cold sea, on land the side of the continent (`coast` and `land_wave` of
`science::energy_balance`) and the relief weight (the `local_rise` and the
upwind `shadow`, the sea at 0, the reach from a table of the moist adiabat's
saturation scale height by band, step and crest height). The weights are then
scaled so each band's area-weighted mean is the engine's value, by a scale
linear in `x` between the band centres over each run of consecutive bands with
rain (constant beyond its outermost centres), so the rain does not step at the
edges inside a run. It returns `None` without a water cycle; the weights fall
back (moisture and loss, band rain, relief) where they vanish, so a world
without sea keeps its rain too. Such a band, a dry band, and a band whose node
would go negative (peeled off its run, the rest re-solved) keep a factor each.

A body with no zonal profile (no surface, locked, out of the EBM's domain) is
`ClimateError::NoZonalProfile`, and the world holds its relief only.

`climate::steps` lays the twelve step temperatures on every cell: the band rows
read linearly in `x = sin(lat)` (`band_value`), a sea cell takes the sea row, a
land cell `T_sea + (T_land - T_sea) w/<w>` (`coast_factors`: the coast weight at
the distance to the nearest sea cell over the band's land mean, no cap), then
loses `Gamma_s h` (from the mean height under a sea that is not water, #773).
`climate::steps_and_rain` chains both, for the erosion, the stored climate and
the censuses, with the currents' anomaly on the sea and the coasts
(`coastal_air`). `climate::fields` stores, from `Seasons`, six fields, and
`climate::precipitation_fields` three more from the rain. `climate::seasons`
reduces the steps once (with the heliocentric year, `PlanetState::year`, a
planet's orbital period, passed by the caller), `climate::halves` the rain of
each half-year, and `climate::half_fields` and `climate::koppen` store the rest:

| Code | Content |
| --- | --- |
| `climate.temperature.mean` | Mean of the twelve steps, K, `u16` over 20 to 4300 K |
| `climate.temperature.warmest` | Warmest step, K |
| `climate.temperature.coldest` | Coldest step, K |
| `climate.sea-ice` | 1 on a sea cell inside the profile's ice line (`ice_edge`), `u8` |
| `climate.precipitation.mean` | Mean of the twelve steps, kg m⁻² s⁻¹, `u16` over 0 to 9300 mm in 31 days |
| `climate.precipitation.wettest` | Wettest step, kg m⁻² s⁻¹ |
| `climate.precipitation.driest` | Driest step, kg m⁻² s⁻¹ |
| `climate.summer` | 0 when steps 0-5 are the cell's summer, 1 when steps 6-11 are, `u8` |
| `climate.warm-season` | Days above 10 °C over max(P, 365.25 d), `f32` exact |
| `climate.precipitation.summer-mean` | Mean of the summer half, kg m⁻² s⁻¹ |
| `climate.precipitation.summer-driest`, `.summer-wettest` | Driest and wettest step of the summer half |
| `climate.precipitation.winter-driest`, `.winter-wettest` | Driest and wettest step of the winter half |
| `climate.koppen` | Köppen-Geiger class, 1 to 30, 0 on the sea, `u8` |

A step temperature outside 20 to 4300 K is
`ClimateError::TemperatureOutOfRange`, never clamped; `build` keeps the
relief and returns it as a note. See [the surface temperature
page](../../docs/science/surface-temperature.md#the-stored-range).

The precipitation range tops at the wettest calendar month on record,
9300 mm at Cherrapunji, July 1861 (WMO-No. 168), as a flux: 65 535 steps
over it. A value past the top is clamped to it, and
`precipitation_fields` returns the number of cells where that happened
(`ClimateError::PrecipitationClamped`, which `build` returns as a note).

The doc comment of `ENGINE_VERSION` (`src/lib.rs`) gives the current
version and lists what each version changed.
The summer and warm-season fields need only the temperature; the five
half-year precipitation fields and the class need the rain too, so a
world without a water cycle has no class. The class is the one of
`science::koppen::classify` on the unclamped values. See [the climate
class page](../../docs/science/climate-classes.md#in-the-map).

## Surface

`surface::layers` lays what lies on the ground and in the sea of each cell (W4b,
engine 8; the pack sublimates from engine 12; land that never thaws is regolith
from engine 13). It reads `surface::Forcing::read(state)` (the sea's liquid;
whether water can be liquid, `Water::can_be_liquid`; the life, plants only under
a `Modern` biosphere; the terrain units, whose share renewed by lava younger
than 0.75 Gyr becomes rock; the heliocentric year, `PlanetState::year`, the
snow's window), the climate's forcing (the season steps, the rain, the ice edge,
the surface pressure `p_s`, the dry air, the surface gravity and the available
energy `ZonalWater::available` of every band and step), the relief's height and
sea mask, and the cones. The snowpack loses its melt and its sublimation
(`science::surface::Sublimation`, one table per world from `p_s`, the dry air
and the gravity), so a cold, dry cell whose snowfall sublimates every year is
not ice. It stores five fields:

| Code | Values | Storage |
| --- | --- | --- |
| `surface.liquid` | 0 land, 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava, `u8`, on the sea and the lakes; a lake is a liquid where `relief.sea` is 0 | exact, categorical |
| `surface.snow-season` | Days a year under snow, `f32`; never exactly 0 on land under a water cycle (the logistic snow share), so compare it to a number of days | exact |
| `surface.material` | 0 liquid (the sea, a lake without salt), 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt (a closed lake's bed, or a playa where `surface.liquid` is 0, engine 34, #1317), 6 sand, `u8` | exact, categorical |
| `surface.vegetation` | Cover, 0 to 1, `f32` | `u16` over 0 to 1 |
| `hydrology.discharge` | Mean river discharge through a land cell, m³ s⁻¹, `f32`; 0 on the sea; needs a water cycle, a sea and liquid water; Fu's runoff summed down `surface::Drainage` (Freeman's MFD on the filled surface and its flats), the closed basins' floors keeping theirs and the overflowing ones passing on what their lake's net evaporation leaves (engine 33, #1408), the same pass that sizes their lakes (engine 21, [rivers](../../docs/science/rivers-and-lakes.md#in-the-app)) | exact |

The snow season and the vegetation need a water cycle (the vegetation
also plants); with one, the material is ice, salt, rock, then soil where a
step's mean is above 0 °C and water can be liquid (salt too), regolith elsewhere;
without one, ice inside the ice sheets' edge (#1018), then rock or regolith;
ice on all the land of an ice crust (engine 47, #1604). No zonal climate: the
liquid only. For the lakes (#1298) see [rivers and
lakes](../../docs/science/rivers-and-lakes.md#in-the-app). The vegetation's
aridity reads the potential evaporation `science::surface::potential_mm`, the
climate engine's `η A / L` under its bulk limit (the water cycle's `min`) at
the cell's step temperature, with `A` read between band centres and held at 0
or more; past the edge `e_s = p_s` (the boiling point, or the frost point
under water's triple-point pressure) `η` and the limit hold their edge values
(`science::surface::Edge`), computed once per world. Two notes leave the
layers laid: `world.surface.no-plants` (a water cycle without plants) and
`world.surface.no-outlet` (a water cycle with no water sea for the rivers).
See [the surface layers page](../../docs/science/surface-layers.md#in-the-app).

`surface::biomes` (W4c, engine 16) adds `surface.biome` (`u8`, exact,
categorical; `science::biome::Biome` coded 0 to 21 by
`surface::biome_code`), read from the fields above, `climate.sea-ice`
and `climate.koppen`; without a zonal climate the seas and lakes are
named and the land is 0. See [the biomes page](../../docs/science/biomes.md#in-the-app).

## Error codes

`WorldError`, `ReliefError` and `ClimateError` display a code with named
parameters ([format](../timeline/README.md#error-codes)). `BuildError`,
the error of `build`, displays the code of the error it wraps.

| Code | Parameters | When |
| --- | --- | --- |
| `world.wrong-length` | `field`, `expected`, `found` | A field without one value per cell |
| `world.duplicate` | `field` | A field already in the world |
| `world.categorical` | `field` | A categorical field that is not `U8` or `U16` |
| `world.missing` | `field` | A field the reader needs is absent |
| `world.storage` | `field` | A storage mode that does not fit the field |
| `world.relief.no-surface`, `world.surface.no-surface` | | The body has no solid surface (and, from `build`, is no giant or mini-Neptune) |
| `world.wind.no-profile`, `.out-of-domain` | | An ice giant or mini-Neptune without its `wind_profile`; a radius, gravity, day, year or mass not above 0, or a temperature or a heat below it; fatal |
| `world.relief.no-radius` | | The body's radius is not positive: no cell has a size |
| `world.climate.no-zonal-profile` | | The keyframe has no zonal climate |
| `world.climate.unknown-gas` | `gas` | The air holds a gas without a weight field in the radiation laws; fatal |
| `world.climate.unknown-ice-edge` | | The ice edge is of a kind the map does not know; fatal |
| `world.climate.no-water-cycle` | | The keyframe publishes no water cycle, so no precipitation is laid |
| `world.climate.precipitation-clamped` | `cells` | Precipitation was clamped to the stored range on this many cells; a *note* |
| `world.climate.temperature-out-of-range` | `cell`, `kelvin` | A cell's step temperature is outside 20 to 4300 K or not a number; `build` keeps the relief and returns it as a note |
| `world.surface.no-plants` | | A water cycle on a world without plants; a *note* |
| `world.surface.no-outlet` | | A water cycle with no sea for the rivers; a *note* |
| `world.surface.unknown-liquid` | | The sea liquid is of a kind the map does not know; fatal |
| `world.surface.unknown-renewal` | | A terrain unit renewed in a way the map does not know; fatal |
| `world.surface.not-finite` | `cell`, `step` | A land cell's step temperature is not finite under a water cycle; fatal |

## Ports

None: the caller passes a body's state (`timeline::PlanetState`) in. An
imported-relief port (`ReliefSource`) is planned with track T9.

## Dependencies

`timeline`, `science`, never `system` (checked by `tools/guardrails`): see the
[architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md).
