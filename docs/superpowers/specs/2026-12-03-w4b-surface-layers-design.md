# W4b: surface layers

Issue: [#862](https://github.com/cyboooooorg/map-generator/issues/862),
step 46 of T0 ([#602](https://github.com/cyboooooorg/map-generator/issues/602)).
Science: [What covers the ground?](../../science/surface-layers.md) and
[Wiki study 50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers).
Decisions: user, 2026-12-02 and 2026-12-03 (study 50, section 8).

## Intent

T0 promises surface layers on the map. After W2 (relief), W3 (climate)
and W4a (seasonal statistics, Köppen), `world` still cannot say what the
ground is made of, what liquid fills the sea, where snow lies in winter
or where plants grow. W4c (#863, named biomes) needs these layers to
derive from. Every rule comes from study 50; nothing is ported from
legacy's biomes.

## Goals

- Four fields per cell: the sea's liquid, the length of the snow season,
  the dominant material, the vegetation cover.
- Each law in `science` with its `Source:`, `Calibration:` or
  `Definition:`, tested against published values and the project's fit.
- Tier-2 checks on the shared reference planets; a tier-3 Earth census
  printed next to its sourced references.

## Non-goals

- Sand (#924, waits on a wind speed field); a code is reserved.
- CO₂, N₂ or CH₄ frost on the map (#818, #590).
- Lakes and rivers as a layer; the closed-basin analysis is used only
  for salt.
- Plant colour by star (`plant-colours.md`); the vegetation ramp is
  green.
- Storing the PET, the aridity index or the summer warmth index: W4c
  recomputes them through the same `science` functions.

## Anti-goals

- `world` reads the kind of the central object, or feeds anything back
  to the system engine.
- A value computed twice: the snowpack decides both the snow season and
  the perennial ice; the PET serves both the vegetation and the salt.
- A number without `Source:`, `Calibration:` or `Definition:`.
- A world generated outside tier 3.

## Approaches

1. **Chosen: laws in `science::surface`, assembly in a new
   `world::surface` module, fields inserted by the CLI after the Köppen
   class**, reading W4a's in-memory `Steps` and `Rain`. Mirrors W4a.
2. Everything inside `world::climate`: an already large module grows
   with non-climate layers (material, salt). Rejected.
3. Store the PET, aridity and SWI as fields too: not asked; W4c can call
   the same functions. Rejected.

Rock placement (user, 2026-12-03, option c): the timeline gives terrain
units as shares of the surface without positions, so the young lava
share is filled into the land cells in an order set by W2's volcanoes.
Option a (one rock-or-not decision per world) was rejected as an
all-or-nothing switch; option b (rock on every cone) as not matching the
unit's share.

## What is stored

| Code | Type, storage | Unit | Meaning |
| --- | --- | --- | --- |
| `surface.liquid` | U8, categorical, exact | — | 0 land; on a sea cell the liquid's kind: 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava |
| `surface.snow-season` | F32, exact | day | days a year the ground holds snow; 0 on the sea |
| `surface.material` | U8, categorical, exact | — | 0 sea, 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt; 6 reserved for sand (#924), never written |
| `surface.vegetation` | F32, U16 over [0, 1] | — | share of the dry, snow-free ground covered by plants; 0 on the sea |

Notes:

- `surface.snow-season` is exact `f32`, like `climate.warm-season`: it
  scales with the year, so no U16 range is invented. A cell whose pack
  never melts out holds snow all year: its value is the window
  max(P, 365.25 d) and its material is ice.
- The codes and names of `surface.liquid` follow `timeline::LiquidKind`;
  the material codes are a `science::surface::Material` enum with its
  kebab-case names (`ice`, `regolith`, `rock`, `soil`, `salt`, `sand`),
  the source of the legend.

## The rules

All from study 50 and the page; constants with their tags.

### Seasonal snow and perennial ice

- The monthly snowpack of Bartolini et al. (2011): snowfall is the
  step's precipitation over the share of the step below 0 °C, from a
  logistic distribution of daily temperature around the step mean (their
  Eq. 3, scale s = √3·σ/π; snow share 1/(1 + e^(μ/s)), Eq. 4), σ = 3 °C;
  potential melt `c·(T⁺)²` per day (Eq. 6-7, the mean of T² over the
  days above 0 °C times their share), c = 0.22 mm °C⁻² d⁻¹, their
  regional calibration (Sect. 4.2; user, 2026-12-03, over the reference
  case's 0.7).
- Spin-up: the year is run twice from an empty pack; the second year is
  kept.
- Snow days: a step counts in full when the pack stays above zero
  through it; in a step where it melts out, the share
  min(1, (pack at start + snowfall of the step) / melt potential of the
  step), as if the melt were even through the step (`Definition:`;
  changed at the review of 2026-12-04, commit 15fc3527, from the pack
  at start alone).
- Perennial: the pack is larger at the end of the second year than at
  its start (it never melts out): the cell is ice.
- On a non-Earth year a step lasts P/12; snow days are summed over the
  window max(P, 365.25 d) as W4a's warm season.

### Material, in this order

1. Sea cell: 0.
2. Ice: perennial snowpack (with a water cycle). Without a water cycle,
   the land cells inside the timeline's ice edge (`IceEdge`, the same
   rule as `climate.sea-ice`).
3. Salt (water cycle only): closed basins by priority-flood
   depression filling (Barnes et al. 2014) on the height grid, the sea
   (or, on a dry world, nothing) as outlet. For a basin with
   E > P (E the area mean of the PET, P the area mean of the
   precipitation, both over the basin's cells), the lowest cells in
   filling order, over the share A_L/A_B = αP / (E − (1 − α)P) of the
   basin's area, are salt; α = 0.13 (`Calibration:`, Great Salt Lake,
   Huybers et al. 2015). A basin with E ≤ P overflows: no salt. A lake
   larger than the depression's floor would rise above its spill level:
   the basin spills, no salt either.
4. Rock: the young lava share s = Σ share of the terrain units renewed
   by `Episodic`, `HeatPipe` or `TidalEpisode` and younger than 0.75 Gyr
   (`Calibration:` Venus's mean surface age, the youngest planet-wide
   surface; Schaber et al. 1992 and McKinnon et al. 1997 as cited by
   Kane et al. 2019). `Plates`
   (sea floor), `Formation`, `IceLid`, `LiquidCycle` and `VolatileIce`
   do not count. The number of rock cells is round(s × the land cells
   left), as if the unit spread evenly between land and sea
   (`Calibration:`). They are taken in order: cells with a cone (W2's
   volcano height > 0) by height, then the rest by distance to the
   nearest cone, then (no cone at all) by height, highest first
   (`Calibration:`, the order).
5. Regolith: the other land cells of a world without a water cycle
   (Bart 2025: regolith forms at once on an airless or dry surface).
6. Soil: the other land cells of a world with a water cycle.

### Vegetation cover

- Stored only at biosphere stage `Modern` and with a water cycle.
  Otherwise not stored, note `world.surface.no-plants`.
- f = min(f_w, f_c) on land, 0 on the sea and on ice and salt cells.
- f_w = 1 / (1 + (AI/0.135)^(−4.23)), AI = P/PET over the year, the
  project's fit (study 50, `Calibration:` the fit, CGLS-LC100 2019 and
  WorldClim 2.1). AI above 3 uses the law as it is (monotone).
- PET (changed on 2026-12-04, issue 933; first Thornthwaite 1948 with
  Willmott et al. 1985's hot branch, which leaves its data above
  37.5 °C; capped on 2026-12-05 after #937): per cell and step, PET =
  min(η(T, p_s) · A / L(T), E_max(T)) × the step's seconds, the climate
  engine's evaporation law (study 44 § 1) under the bulk limit of the
  wind, `E_max` = `energy_balance::moisture::evaporation_limit` (Siler,
  Roe, Armour & Feldl 2018, Eq. 2; study 51 § 3), the same function and
  constants as the water cycle's `min` (no second path), with T
  the cell's step temperature, p_s and the dry air of the climate
  forcing, and A the timeline's `ZonalWater::available` read between
  band centres by `band_value` and held at 0 or more. Above the edge
  temperature T_e(p_s), where the engine's saturation curve reaches p_s
  (the boiling point at and above water's triple-point pressure, the
  frost point under it), η holds its edge value η_e = 1/(1 + c_p/(α L))
  (q* = 1, α, L, c_p at T_e, L of sublimation on the frost branch),
  computed once per world. Above T_e the cap has no value either
  (`evaporation_limit` is `None` where e_s(T) ≥ p_s): it holds its edge
  value, its limit as T → T_e from below, E_e = ρ_a(T_e) V (1 − RH)
  (both humidities reach `q* = 1`; ρ_a of the dry air at p_s and T_e, V
  and RH the limit's own constants), also once per world. Without it
  the PET would jump at T_e wherever the cap binds just below it: ×2.5
  at 600 Pa (1.21 → 3.03 mm/day at A = 100 W m⁻²). The user's
  decision of 2026-12-05 (study 50, decision 12). The cap binds where the air is
  cold for its A, on Earth too: at 1 atm, up to 283.5 K at A = 100
  W m⁻² (261 K at 50, 301.5 K at 200, never at 10); at 600 Pa, up to
  the frost point at A ≥ 50 W m⁻². So the vegetation fit is expected
  to move. In the last
  kelvin under T_e the cap falls with T (1.61 → 1.21 mm/day at 600 Pa):
  the bulk formula's own shape, kept. The edge rule of η is a choice
  made by the main
  session on 2026-12-04, not the user's decision (study 50, decision
  11), unlike the engine's own E, which stops at e_s ≥ p_s (study 44,
  O6). Only a non-finite step temperature is an error
  (`world.surface.not-finite`). The annual
  PET is the sum of the 12 steps, the same for the vegetation and the
  salt. f_w was refit with it (0.157 and 4.06 with Thornthwaite, then
  0.148 and 4.19 uncapped at the share 0.500; refit on 2026-12-05 with
  the cap, the user's decision), Earth's A from CERES EBAF-TOA Ed4.2.1
  × `AVAILABLE_SHARE` (0.579 since #937); `docs/science/surface-layers.md`,
  "Plants against drought".
- f_c: the CAVM table (Walker et al. 2005, Table 1), linear between the
  subzones' midpoints (0; 0), (3; 0.025), (7.5; 0.15), (10.5; 0.275),
  (16; 0.65), (27.5; 0.9), (35; 1), 1 beyond (`Calibration:` the
  midpoints). SWI = Σ max(T, 0 °C) × step length in months of
  30.4375 d, over the window max(P, 365.25 d).

## Where the code goes

- **`science::surface`** (new files next to `cover.rs`, `liquids.rs`):
  `snowpack` (the year's pack, snow days, perennial), `evaporation`
  (PET per step, with `energy_balance::moisture`'s η, its cap
  `evaporation_limit` and their edge values), `vegetation` (f_w, f_c, swi),
  `closed_lake` (A_L/A_B), `Material` (codes and names). Pure functions
  in Earth units.
- **`world::relief`**: `Relief` gains the cone heights of W2's
  `volcanoes` pass, in memory only (not inserted as a field), so the
  rock order reads the value W2 computed.
- **`world::surface`** (new): `Forcing` reads `surface.liquid`,
  `surface.life`, `surface.terrain`; one pass per cell
  over its steps gives the snowpack, the PET and the SWI; `basins`
  (priority-flood on `Grid::neighbours`); `fields(...)` returns the four
  fields. Notes: `world.surface.no-plants`, `world.surface.no-outlet`.
- **`world::build`** (`climate_outcome`, moved out of the CLI by #946):
  calls `world::surface` after the class and inserts the fields; the
  notes are stored with the world (#950), so a cache hit reads them.
- **`cli`**: `--field` help and `labels` gain the material and
  liquid names; the help-listing test grows.
- **`adapters::png`**: `Ramp::material`, `Ramp::liquid` (categorical,
  code 0 the sea or land colour), `Ramp::snow_season` (land grey to
  white over the window), `Ramp::vegetation` (bare tan to green);
  sea cells of the continuous fields drawn in the sea colour, as
  `climate.sea-ice`'s land cells are special-cased in `export.rs`.

## What the map shows where a layer means nothing

- Temperatures out of W4a's stored range (Venus-like): no climate
  field, but the material is still laid from the season steps (such a
  world has no water cycle, so only ice edge, rock and regolith).

- Sea cells: `surface.material` 0 and `surface.liquid` the kind; the
  snow season and the vegetation are 0 and drawn in the sea colour.
- No sea (dry world): `surface.liquid` all 0, drawn as land.
- No zonal profile (tidally locked): no climate, so only
  `surface.liquid` is stored; the existing note
  `world.climate.no-zonal-profile`.
- No water cycle: no snow season, no vegetation, no salt; the material
  is ice (inside the ice edge), rock or regolith; existing note
  `world.climate.no-water-cycle`.
- No plants (`Lifeless`, `Anoxic`, `Oxidising`): no vegetation field,
  note `world.surface.no-plants`.
- A water cycle but no sea cell: no outlet, so no salt, note
  `world.surface.no-outlet`.

## Versions

- `world::ENGINE_VERSION` 7 → 8 ("8 = surface layers"). Cached worlds of
  engine 7 are evicted, never migrated.
- The world codec already stores U8 categorical, F32 exact and U16
  fields: no format change.
- The system engine is main's (24 at the merge of 2026-12-05; W4b does
  not change it), the world engine goes to 8.

## Tests

- Tier 1 (`science`): Bartolini's model against cases from the paper;
  the PET against η and L by hand at 288 K and 1 atm and its
  continuity at the edge (boiling and frost branch, the frost branch
  with the cap binding), η_e against its closed form with IAPWS values
  at 1 atm, E_e against ρ_a V (1 − RH) by hand, the PET equal to
  `evaporation_limit` × seconds where the cap binds (600 Pa), PET not
  falling with T at 1 atm (the cap binding below 283.5 K at A = 100
  W m⁻²); f_w at the fit's crossings (0.075, 0.132, 0.253 give 0.05,
  0.5, 0.9 within the fit's RMSE 0.039); f_c at the table's points;
  A_L/A_B limits (E = P gives 1).
  `world`: priority-flood on constructed grids (a closed bowl, a bowl
  with an outlet), the rock order on a constructed cone set, the
  material order, the not-stored cases.
- Tier 2 (`crates/regression`, inside `the_reference_planets`, on the
  check grid): every land cell has a material in 1-5, sea cells 0;
  `surface.liquid` matches the timeline's kind on every sea cell;
  vegetation in [0, 1] and absent below `Modern`; snow season in
  [0, window].
- Tier 3 (`climate_census.rs`, heavy): on the earth-like references,
  printed next to Earth: perennial ice share of land (12.5 %, Bamber et
  al. 2018 as cited), northern-hemisphere January snow extent
  (46.6 × 10⁶ km², Robinson et al. 1993), vegetated share of dry ground
  (the fit's global shares), endorheic share (a fifth, Wang et al.
  2018), global mean annual `ZonalWater::available` (139.9 W m⁻², CERES
  EBAF-TOA Ed4.2.1 241.6 W m⁻² × 0.579, study 50), and the share of
  land cell-steps where the cap binds. No tolerance.

## Documentation

`docs/science/surface-layers.md` (In the app: field codes, once
written); `crates/world/README.md` (field table, notes, engine 8);
`crates/cli/README.md`, `crates/adapters/README.md` (ramps);
`crates/science/README.md` if it lists modules.

## Calls made after the builder check

- **Water cycle**: the gate is the existing one, `Forcing.water`
  present, the condition of the note `world.climate.no-water-cycle`.
  The system publishes `ZonalWater` only with air over a water sea
  (`crates/system/src/planet/chain.rs`, "No cycle without air over a
  water sea"), so a hydrocarbon or nitrogen sea (Titan-like) has no
  water cycle: no snow, vegetation or salt, ice inside the ice edge,
  rock or regolith elsewhere.
- **Height and sea**: every rule reads `relief.height` and `relief.sea`,
  the same arrays `steps` and `precipitation` read.
- **No sea on a water-cycle world**: no outlet, so no salt (every
  depression would be closed by definition, which no source supports);
  a note `world.surface.no-outlet`.
- **Ice edge without a water cycle**: the land cells pass the same
  latitude test `iced(edge, x)` as `climate.sea-ice`.
- **Vegetation on rock**: kept. The material is the substrate and the
  vegetation the cover over it (young lava is colonised by plants);
  only ice and salt cells, where no plant grows, are set to 0.
- **Vegetation and seasonal snow**: no reduction. The fit's share is
  that of the snow-free ground of a satellite composite (the CGLS snow
  layer is permanent snow), so the field is the cover of the growing
  season, not of winter.

## Left to the builder

- Bartolini's σ, read from the paper (first task).
- The quote for Venus's mean surface age (Kane et al. 2019 citing
  McKinnon et al. 1997), first task.
- Ramp colours (display choices).
