# W4b Surface Layers Implementation Plan

> **Superseded in part:** its Thornthwaite tasks were superseded on
> 2026-12-04 by the climate engine's PET (commit 1b73b6eb, #933): no
> `thornthwaite.rs`, no obliquity or day length; `science::surface::evaporation`
> gives the PET and the vegetation law was refit (`AI_HALF` 0.148,
> `AI_SLOPE` 4.19; refit again by Task 15 to 0.135 and 4.23). Task 10's CLI wiring moved into `world::build` at the
> merge of main on 2026-12-05 (#946), and the notes are stored with the
> world (#950). Task 15 (2026-12-05) caps the PET with the water
> cycle's limit. Notes marked *Built:* say where the code differs from
> a task as first written.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Four surface fields per cell (`surface.liquid`, `surface.snow-season`, `surface.material`, `surface.vegetation`) from the climate of W3/W4a and the timeline's state, with `world::ENGINE_VERSION` 8.

**Architecture:** Pure laws in `science::surface` (the climate engine's PET capped by its evaporation limit, vegetation limits, monthly snowpack, closed-lake share, material codes); a new `world::surface` module assembles them per cell from W4a's in-memory `Steps` and `Rain`, a priority-flood basin pass and W2's cone heights; `world::build` inserts the fields after the Köppen class; `adapters::png` gets their ramps.

**Tech Stack:** Rust workspace (crates `science`, `timeline`, `world`, `adapters`, `cli`, `regression`), cargo-nextest tiers, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md`; science in `docs/science/surface-layers.md` and Wiki study 50.

## Global Constraints

- Every number in `science` and `world` (outside tests) has a doc comment starting `Source:`, `Calibration:` or `Definition:` (tier-1 guardrail).
- `world` never reads the central object's kind and never writes back to the timeline or system engine.
- One code path per value: the snowpack gives both the snow season and perennial ice; the PET serves vegetation and salt; the rock order reads W2's cones, never recomputes them.
- No world generated outside tier 3; tier 2 runs on the shared references and `CHECK_GRID`.
- Domain emits codes only; names for the legend come from `science::surface::Material` and `timeline::LiquidKind` codes.
- Field codes, types and values exactly as the spec's table: `surface.liquid` U8 categorical (0 land, 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava); `surface.snow-season` F32 exact, days; `surface.material` U8 categorical (0 sea, 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt, 6 sand reserved, never written); `surface.vegetation` F32 with `Storage::U16 { min: 0.0, max: 1.0 }`.
- Notes: `world.surface.no-plants`, `world.surface.no-outlet`.
- `world::ENGINE_VERSION` = 8, History line "8 = surface layers (W4b)".
- Commits: Conventional Commits, footer `Refs: #862`, plus the session's attribution lines.
- Implementers on sonnet; Tasks 3, 7 and 15 are marked hard (opus).

## Review Focus

1. A water-cycle world whose basins have no closed depression (all slopes drain to the sea): no salt and no panic — Task 7 test `an_open_slope_has_no_basin`.
2. An eccentric or long-year world (P ≫ 365.25 d): snow days and SWI use the window max(P, 365.25 d) — Task 3 test `a_long_year_counts_its_whole_window`, Task 2 test `swi_uses_the_window`.
3. Temperatures far below freezing all year with no precipitation (dry polar cell): pack stays 0, no perennial ice from an empty pack — Task 3 test `no_snow_without_precipitation`.
4. A world with no cone at all but a young lava share (Venus-like plateless): rock still placed, by height — Task 8 test `without_cones_rock_follows_height`.
5. The surface notes reach the stored notes — `world::build`'s test `the_surface_notes_join_the_climate_notes` (Task 10's `a_hit_says_the_surface_notes_again` was deleted with the hit path, #950).
6. A thin air past the edge `e_s = p_s` (600 Pa, a frozen sea): the capped PET does not jump at the frost point — Task 15.

---

### Task 1: Read the two missing values into the science page

**Files:**
- Modify: `docs/science/surface-layers.md` (Snow on a monthly climate; Regolith and rock; Sources)
- Wiki: study 50 (clone `https://github.com/cyboooooorg/map-generator.wiki.git` into the scratchpad, edit `50-surface-layers.md`, push)

- [ ] **Step 1:** Read Bartolini et al. 2011 (HESS 15:1661, `https://hess.copernicus.org/articles/15/1661/2011/hess-15-1661-2011.pdf`): the snowfall share and melt equations, how the within-month temperature distribution is set (σ and its value in their application), the melt threshold. Quote them verbatim in both documents.
- [ ] **Step 2:** Read Kane et al. 2019 (`https://arxiv.org/pdf/1908.02783`): the sentence giving Venus's ~750 Ma mean surface age and its citations. Quote it in "Regolith and rock" as the rock-age calibration's anchor.
- [ ] **Step 3:** If a value differs from the spec (σ, the melt form, 0.75 Gyr), stop and report to the main session before any code.
- [ ] **Step 4:** `mise run md:lint` and `mise run docs:check` pass; commit `docs(science): quote the snowpack and rock-age sources for W4b`.

### Task 2: Thornthwaite PET and the vegetation limits in `science`

**Files:**
- Create: `crates/science/src/surface/thornthwaite.rs`, `thornthwaite_tests.rs`, `vegetation.rs`, `vegetation_tests.rs`
- Modify: `crates/science/src/surface/mod.rs` (mods and `pub use`)

**Interfaces:**
- Produces:
  - `pub fn heat_index(celsius: &[f64]) -> f64` — J = Σ (T/5)^1.514 over steps with T > 0.
  - `pub fn exponent(j: f64) -> f64` — a = 6.75e-7 J³ − 7.71e-5 J² + 1.792e-2 J + 0.49239.
  - `pub fn pet_mm(celsius: f64, j: f64, daylight: Fraction, days: Day) -> f64` — 0 for T ≤ 0; 16 (10T/J)^a for 0 < T < 26.5; −415.85 + 32.24 T − 0.43 T² for T ≥ 26.5; times (2·daylight)·(days/30).
  - `pub fn daylight(latitude: Radian, declination: Radian) -> Fraction` — ω₀/π with ω₀ = acos(clamp(−tan φ tan δ, −1, 1)).
  - `pub fn water_limit(ai: f64) -> f64` — 1/(1 + (ai/0.157)^(−4.06)); 0 at ai = 0. *Built:* refit on the engine's PET, 1/(1 + (ai/0.148)^(−4.19)) (#933); Task 15 may refit it again.
  - `pub fn cold_limit(swi: f64) -> f64` — piecewise linear through (0, 0), (3, 0.025), (7.5, 0.15), (10.5, 0.275), (16, 0.65), (27.5, 0.9), (35, 1), 1 beyond, 0 below 0.
  - `pub fn summer_warmth(celsius: &[f64], window: Day) -> f64` — Σ max(T, 0) × (window/len)/30.4375.
  - `pub fn vegetation_cover(ai: f64, swi: f64) -> f64` — min of the two (renamed from `cover`, which `surface::cover` already names).
- Constants (each with its tag): `HEAT_EXPONENT = 1.514`, the four `a` coefficients, `PET_SCALE = 16.0`, `HOT_BRANCH = 26.5` and its three coefficients (`Source:` Willmott et al. 1985 via the page; the 32.24/32.25 note), `MONTH_DAYS_30 = 30.0` and `DAY_HOURS_12` as `Definition:`, `AI_HALF = 0.157` and `AI_SLOPE = 4.06` (`Source:` study 50's fit), the CAVM points (`Source:` Walker et al. 2005 Table 1 for the bounds, `Calibration:` the midpoints), `koppen::MONTH_DAYS` reused for 30.4375.

- [ ] **Step 1: Write failing tests** in the two `_tests.rs` files:
  - `pet_is_zero_at_or_below_freezing`: `pet_mm(0.0, …) == 0.0`, `pet_mm(-5.0, …) == 0.0`.
  - `pet_scales_with_day_and_month_length`: `pet_mm(T, J, 0.5, Day(30.0))` equals `16 (10T/J)^a` exactly; doubling days doubles it.
  - `the_hot_branch_starts_at_26_5`: `pet_mm(27.0, …)` with daylight 0.5 and 30 days equals −415.85 + 32.24·27 − 0.43·27² within 1e-9.
  - `daylight_is_half_at_the_equinox` (δ = 0 any φ → 0.5), `polar_night_and_day` (φ = 80°, δ = ±23.44° → 0 and 1).
  - `the_water_limit_crosses_the_fit`: `water_limit(0.157) == 0.5` within 1e-12 (the fit's midpoint); at the observed median crossings of study 50 (AI 0.083, 0.160, 0.306 for 0.05, 0.5, 0.9) the law is within 0.051 of the observed value, the fit's RMSE over all bins quoted in the study (the law gives about 0.07, 0.52, 0.94 there; cite the RMSE in the test comment). `water_limit` is increasing.
  - `the_cold_limit_passes_the_cavm_midpoints`: each point exact; `cold_limit(40.0) == 1.0`; `cold_limit(-1.0) == 0.0`.
  - `swi_uses_the_window`: 12 steps at 10 °C, window 365.25 d → 120.0 within 1e-9; same steps, window 730.5 d → 240.0.
  - `cover_takes_the_smaller_limit`.
- [ ] **Step 2:** `cargo nextest run -p science surface` — FAIL (unresolved items).
- [ ] **Step 3:** Implement the functions and constants above in `thornthwaite.rs` and `vegetation.rs`.
- [ ] **Step 4:** `cargo nextest run -p science surface` — PASS; `cargo nextest run -p guardrails` — PASS (every number tagged).
- [ ] **Step 5:** Commit `feat(science): add Thornthwaite PET and the vegetation cover limits`.

*Built:* `thornthwaite.rs` was replaced by `evaporation.rs` (`potential_mm`, the engine's `η A / L`); its tests and constants went with it; `the_water_limit_crosses_the_fit` checks the refit's crossings (0.081, 0.147, 0.274).

### Task 3 (hard, opus): The monthly snowpack in `science`

**Files:**
- Create: `crates/science/src/surface/snowpack.rs`, `snowpack_tests.rs`; Modify: `surface/mod.rs`

**Interfaces:**
- Produces:
  - `pub struct SnowStep { pub celsius: f64, pub precipitation_mm: f64, pub days: Day }` — one season step: mean temperature, precipitation total over the step, step length P/12.
  - `pub struct SnowYear { pub snow_days: f64, pub perennial: bool, pub pack_end: Vec<f64> }` — `pack_end` the pack (mm) at each step end of the second pass (read by the tier-3 census)
  - `pub fn snow_year(steps: &[SnowStep], window: Day) -> SnowYear`
- Algorithm (not fixed by the signature): daily temperature within a step is logistic with mean μ = the step's temperature and scale s = √3·σ/π (Bartolini et al. 2011 Eq. 3), σ = 3 °C. Snowfall = P × 1/(1 + e^(μ/s)) (Eq. 4). Melt potential = c × E[(T⁺)²] × days (Eq. 6-7: the mean of T² over days above 0 °C times their share), c = 0.22 mm °C⁻² d⁻¹ (regional calibration, Sect. 4.2; user decision 2026-12-03). E[(T⁺)²] = ∫₀^∞ t² f(t) dt for the logistic density f: use its closed form in the dilogarithm or a fixed-order Gauss-Laguerre/Simpson quadrature accurate to 1e-9 relative (the implementer's choice; the test values below pin it). Each step: pack += snowfall, melt = min(pack, potential). Run the steps twice from 0; keep the second pass. Step snow share: 1 when the pack stays > 0 at the step's end; else min(1, pack at start / melt potential) (0 when pack at start is 0 and no snowfall; *Built:* min(1, (pack at start + snowfall) / melt potential), commit 15fc3527). `snow_days = Σ share × window/len`. `perennial` = the pack at the end of the second pass is larger than at its start (the year's net balance is positive: accumulation beats ablation, so the pack never melts out over the years; the spec's rule); then `snow_days = window`.
- Constants: `MELT_RATE = 0.22` (`Source:` Bartolini et al. 2011, Sect. 4.2, regional calibration), `SIGMA = 3.0` (`Source:` Bartolini et al. 2011, Sect. 3.1 and 4.2), the logistic scale factor √3/π as `Definition:`.

- [ ] **Step 1: Write failing tests:**
  - `no_snow_without_precipitation`: 12 steps at −20 °C, 0 mm → `snow_days == 0.0`, `perennial == false`.
  - `a_warm_year_has_no_snow`: 12 steps at 25 °C, 100 mm → 0 days.
  - `a_cold_wet_year_is_perennial`: 12 steps at −15 °C, 50 mm → `perennial`, `snow_days == window`.
  - `a_winter_pack_melts_in_spring`: an Earth-like seasonal cycle (six steps at −5 °C, six at +10 °C, 60 mm each, 30.44 d) → 0 < snow_days < 365.25 and not perennial; the count is between 6 and 9 steps' worth.
  - `a_long_year_counts_its_whole_window`: the seasonal cycle above with the same steps and window 730.5 d gives exactly twice the snow days of window 365.25 d (the window only weights the steps); the perennial case with window 3652.5 d gives 3652.5.
  - `melt_follows_bartolini`: with σ = 3, 30 days, c = 0.22: at μ = 0 the snow share is exactly 0.5 and the melt potential 0.22 × 9 × 0.5 × 30 = 29.7 mm (E[T² | T > 0] = σ² for a symmetric distribution at μ = 0; within 1e-9); at μ = −3 the snow share is 1/(1 + e^(−3/s)) ≈ 0.860 (within 1e-3, the value the page quotes).
- [ ] **Step 2:** run — FAIL. **Step 3:** implement. **Step 4:** run — PASS, guardrails PASS.
- [ ] **Step 5:** Commit `feat(science): add the monthly snowpack of Bartolini et al. (2011)`.

### Task 4: Closed-lake share and material codes in `science`

**Files:**
- Create: `crates/science/src/surface/basin.rs`, `basin_tests.rs`, `material.rs`; Modify: `surface/mod.rs`

**Interfaces:**
- Produces:
  - `pub fn lake_share(alpha: f64, precipitation: f64, evaporation: f64) -> Option<f64>` — `None` when E ≤ P (the basin overflows); else αP / (E − (1−α)P), at most 1.
  - `pub const RUNOFF_SHARE: f64 = 0.13` (`Calibration:` Great Salt Lake, Huybers et al. 2015, study 50).
  - `pub enum Material { Ice = 1, Regolith = 2, Rock = 3, Soil = 4, Salt = 5, Sand = 6 }` with `pub const ALL: [Material; 6]`, `pub fn code(self) -> u8`, `pub fn name(self) -> &'static str` (kebab-case: `ice`, `regolith`, `rock`, `soil`, `salt`, `sand`). `SEA_CODE: u8 = 0` (`Definition:`).
  - `pub const YOUNG_LAVA: Gyr = Gyr(0.75)` (`Calibration:` Venus's mean surface age, Task 1's quote).

- [ ] **Step 1: Failing tests:** `a_wet_basin_overflows` (E = P and E < P → None); `the_lake_share_matches_the_balance` (α = 0.13, P = 100, E = 1000 → 13/913 within 1e-12, and inflow αP(A_B − A_L) + P A_L = E A_L holds for the result); `a_vanishing_rain_leaves_no_lake` (P = 0, E > 0 → Some(0.0)); `material_codes_are_distinct_and_named`.
- [ ] **Steps 2-4:** run FAIL, implement, run PASS + guardrails.
- [ ] **Step 5:** Commit `feat(science): add the closed-lake share and the surface materials`.

### Task 5: Keep W2's cone heights in `Relief`

**Files:**
- Modify: `crates/world/src/relief/mod.rs:48-53` (struct) and `generate` (~line 105); tests in `crates/world/src/relief/` existing test file for `generate`.

**Interfaces:**
- Produces: `Relief { height: Field, sea: Field, cones: Vec<f32> }` — metres of the `volcanoes` pass per cell, in memory only; never inserted in the `World`.

- [ ] **Step 1:** Failing test `the_relief_keeps_its_cones`: on a fixture state with plates, `relief.cones.len() == grid.cell_count()` and every cell with `cones[k] > 0` has `height` including it (compare a run where you subtract cones: the difference equals cones exactly before the sea-level shift — or assert `cones` equals `volcanoes(...)` called with the same inputs).
- [ ] **Steps 2-4:** FAIL, store `cones` from the existing `volcanoes` call, PASS. Fix every `Relief { .. }` construction the compiler flags.
- [ ] **Step 5:** Commit `refactor(world): keep the cone heights of the relief in memory`.

### Task 6: `world::surface` forcing, liquid field, notes

**Files:**
- Create: `crates/world/src/surface/mod.rs`, `forcing.rs`, `forcing_tests.rs`, `fields.rs`; Modify: `crates/world/src/lib.rs` (`pub mod surface;`), `crates/world/src/climate/fields.rs` (make `iced` `pub(crate)`).

**Interfaces:**
- Consumes: `timeline::PlanetState` (`surface.liquid`, `surface.life`, `surface.terrain`, `spin.obliquity`, `orbit.period`), `Material`, `YOUNG_LAVA`.
- Produces:
  - Codes `pub const LIQUID: &str = "surface.liquid"`, `SNOW_SEASON = "surface.snow-season"`, `MATERIAL = "surface.material"`, `VEGETATION = "surface.vegetation"`.
  - `pub struct Forcing { pub liquid: Option<LiquidKind>, pub plants: bool, pub young_lava: Fraction, pub obliquity: Radian, pub year: Day }` (*Built:* no `obliquity`, read only by Thornthwaite's day length)
  - `impl Forcing { pub fn read(state: &PlanetState) -> Result<Forcing, SurfaceError> }` — `plants` = `Biosphere::Modern`; `young_lava` = Σ share of units with renewal `Episodic | HeatPipe | TidalEpisode` and age < `YOUNG_LAVA`, capped at 1.
  - `pub enum SurfaceError { NoSurface, NoPlants, NoOutlet, UnknownLiquid, UnknownRenewal, Climate(ClimateError) }` (`Climate` wraps `iced`'s `UnknownIceEdge` and a missing water cycle; *Built:* plus `NotFinite { cell, step }`, `world.surface.not-finite`) with `Display` codes `world.surface.no-surface`, `world.surface.no-plants`, `world.surface.no-outlet`, …
  - `pub fn liquid(forcing: &Forcing, sea: &[u8]) -> (FieldId, Field)` — U8 categorical exact; 0 on land; on sea the kind's code (1 water, 2 hydrocarbons, 3 nitrogen, 4 lava); all 0 when `liquid` is `None`.
  - `pub const LIQUIDS: [LiquidKind; 4]` (water, hydrocarbons, nitrogen, lava) and `pub fn liquid_code(kind: LiquidKind) -> u8` (its index + 1): the one place the numbers 1-4 are set, read by `liquid` and the CLI legend.
  - `pub fn notes(forcing: &Forcing, water_cycle: bool, sea: &[u8]) -> Vec<String>` — `no-plants` when `water_cycle && !plants`; `no-outlet` when `water_cycle` and no sea cell.

- [ ] **Step 1: Failing tests** (fixtures from `timeline::fixtures`): `modern_life_grows_plants` / `oxidising_life_does_not`; `only_young_lava_units_count` (units: Plates 0.6 at 0.1 Gyr, Episodic 0.3 at 0.5 Gyr, HeatPipe 0.1 at 2 Gyr → 0.3); `the_liquid_field_marks_the_sea` (water on sea cells 1, land 0; no liquid → all 0); `the_notes_follow_the_cases` (four combinations).
- [ ] **Steps 2-4:** FAIL, implement, PASS.
- [ ] **Step 5:** Commit `feat(world): read the surface forcing and lay the sea's liquid`.

### Task 7 (hard, opus): Closed basins and salt

**Files:**
- Create: `crates/world/src/surface/basins.rs`, `basins_tests.rs`

**Interfaces:**
- Produces:
  - `pub struct Basin { pub cells: Vec<usize>, pub floor: Vec<usize> }` — `cells` the catchment draining into the depression; `floor` the depression's cells (filled level above height) sorted by height ascending (ties by index).
  - `pub fn basins(grid: &Grid, height: &[f32], sea: &[u8]) -> Vec<Basin>` — priority-flood (Barnes et al. 2014) seeded with every sea cell; filled level W(k) = max(h(k), W of the cell it was reached from). Depressions = connected components (over `Grid::neighbours`) of land cells with W > h. Catchment: each land cell follows steepest descent on the original height to a lower neighbour; a cell with none (a pit) belongs to the depression containing it; the cell joins the basin of the depression its path reaches; paths reaching the sea or no depression join none. Empty when there is no sea cell.
  - `pub fn salt(grid: &Grid, basins: &[Basin], precipitation_mm: &[f32], pet_mm: &[f32]) -> Vec<bool>` — per basin: P and E the area means (weights `grid.area`) over `cells`; `lake_share(RUNOFF_SHARE, P, E)`; `None` → no salt; else mark floor cells in order while their summed area ≤ share × basin area; if share × basin area exceeds the floor's total area, the lake would rise above the depression's spill level: the basin spills and gets no salt (the same overflow as E ≤ P, one level up).

*Built:* plus `pub fn closed(grid, basins, precipitation_mm, pet_mm) -> Vec<bool>` (which basins hold their water), read by the census.

- [ ] **Step 1: Failing tests** on constructed height arrays over `Grid::new(16)` (sea = cells below a plane; heights built from `grid.point`):
  - `an_open_slope_has_no_basin`: heights rising monotonically from the sea → `basins` empty.
  - `a_bowl_is_one_basin`: a land bowl (height = distance from a point, rim higher than its surroundings, sea outside) → one basin whose floor is the bowl's sub-rim cells, lowest first.
  - `a_bowl_with_a_notch_drains`: same bowl with a channel cut to the sea → empty.
  - `no_sea_no_basin`: sea all 0 → empty.
  - `a_dry_bowl_holds_salt_at_its_bottom`: the bowl, P = 50, E = 2000 → salt cells are a prefix of `floor` with area ≈ share × basin area (within one cell's area), the lowest cell salt.
  - `a_wet_bowl_overflows`: P = 1000, E = 800 → no salt.
- [ ] **Steps 2-4:** FAIL, implement, PASS. `cargo nextest run -p world surface::` within the tier-1 per-test cap.
- [ ] **Step 5:** Commit `feat(world): find closed basins and lay their salt`.

### Task 8: Rock order

**Files:**
- Create: `crates/world/src/surface/rock.rs`, `rock_tests.rs`

**Interfaces:**
- Consumes: `stats::distance_to(grid, radius, sources, None)`.
- Produces: `pub fn rock(grid: &Grid, radius: Metre, cones: &[f32], height: &[f32], candidates: &[bool], share: Fraction) -> Vec<bool>` — n = round(share × count(candidates)); order: candidates with `cones > 0` by cone height descending, then by distance to the nearest cone ascending (`distance_to` with sources = every cell with `cones > 0`, candidate or not), then (no cone at all) by height descending; ties by index; the first n are rock.

- [ ] **Step 1: Failing tests:** `zero_share_no_rock`; `cones_come_first` (two cones of different heights, share giving 1 cell → the taller cone); `then_the_nearest_to_a_cone`; `without_cones_rock_follows_height`; `the_count_is_the_rounded_share` (share 0.25 of 40 candidates → 10).
- [ ] **Steps 2-4:** FAIL, implement, PASS.
- [ ] **Step 5:** Commit `feat(world): place young lava rock from the cones`.

### Task 9: Per-cell pass, material, vegetation and the four fields; engine 8

**Files:**
- Modify: `crates/world/src/surface/fields.rs`, `mod.rs`; Create `fields_tests.rs`; Modify `crates/world/src/lib.rs:33` (`ENGINE_VERSION = EngineVersion(8)` and History line).

**Interfaces:**
- Consumes: `climate::{Steps, Rain, Forcing as ClimateForcing}`, Tasks 2-8.
- Produces:
  - `pub struct Layers { pub fields: Vec<(FieldId, Field)>, pub notes: Vec<String> }`
  - `pub fn layers(forcing: &Forcing, climate: &ClimateForcing, grid: &Grid, radius: Metre, steps: &Steps, rain: Option<&Rain>, height: &[f32], sea: &[u8], cones: &[f32]) -> Result<Layers, SurfaceError>`
- Per cell (one pass over its `SEASON_STEPS`): Celsius from `Steps::at`; step days = year/12; window = max(year, 365.25 d); declination of step k = `insolation::declination(obliquity, 2π(k + 0.5)/12)` (shortcut comment: circular orbit, Thornthwaite's day-length factor only); latitude from `grid.point(k)[2]`; with rain: precipitation mm = flux × step seconds; `snow_year`, PET per step and annual PET, annual P, SWI. *Built:* no declination or day length; the PET of a step is `potential_mm` at the cell's temperature, with `A` read between band centres (`band_value`, held at 0 or more) and `η`'s edge value computed once per world (`Evaporation`).
- `layers` runs whenever `Steps` exist, also when W4a's `seasons` failed with `TemperatureOutOfRange` (a Venus-like world still gets its material; such a world has no rain, so no snowpack or PET is computed on out-of-range temperatures).
- Material order exactly as the spec: sea 0; ice (perennial with rain; `iced(climate.ice_edge, x)` without rain); salt (rain only, from `basins`/`salt`); rock (`rock` over the land cells left, share `forcing.young_lava`); regolith (no rain); soil (rain).
- Fields: material always; snow season only with rain (0 on sea); vegetation only with rain and `plants` (0 on sea, ice, salt; else `vegetation_cover(P/PET, swi)`; a cell whose PET is 0 has every step at or below 0 °C, so SWI = 0 and the cover is 0: pass `ai = f64::INFINITY` there); notes from Task 6's `notes`.

- [ ] **Step 1: Failing tests** with `world::fixtures` forcings on `Grid::new(8)`: `every_land_cell_has_a_material` (codes 1-5, sea 0, never 6); `a_dry_world_has_no_snow_or_plants` (rain None → two fields absent, material ∈ {1, 2, 3}); `ice_wins_over_rock`; `plants_need_modern_life`; `vegetation_is_zero_on_ice_and_salt`; `the_engine_is_eight` (`ENGINE_VERSION == EngineVersion(8)`; *Built:* deleted at the test review, it pinned a constant).
- [ ] **Steps 2-4:** FAIL, implement, PASS.
- [ ] **Step 5:** Commit `feat(world): lay the surface layers (W4b)` with body noting engine 8.

### Task 10: CLI wiring

*Built, then moved:* since the merge of main on 2026-12-05, the miss path
is `world::build` (#946): its `climate_outcome` takes the surface forcing
and the cones and calls `surface::layers`, `build` lays `surface::liquid`
when no layer did, and `BuildError::Surface` maps to `CliError::Surface`.
The hit path and `surface_hit_notes` are gone: the notes are stored with
the world (#950). The CLI keeps `labels` and the `--field` help.

**Files:**
- Modify: `crates/cli/src/world.rs` (on a miss, `climate_outcome` takes the surface forcing and `Some(&relief.cones)` and calls `surface::layers` when `Steps` exist; on the hit path that re-runs `climate_outcome` for its notes, it passes `None` and skips `layers`; `run` inserts `surface::liquid` on a miss whenever `world::surface::Forcing::read` succeeds, tidally locked worlds included; on a hit, `surface::notes` gives the surface notes, from the state and the stored sea mask), `labels` (material and liquid names), `--field` help (`crates/cli/src/world.rs:51-64`), `crates/cli/src/args.rs:312-319` test.

**Interfaces:**
- `labels(field)` returns `(code as f32, name)` for `surface.material` from `Material::ALL` (with `(0.0, "sea")`) and for `surface.liquid` from `LIQUIDS` and `liquid_code` (with `(0.0, "land")`); the names are the contract codes (`water`, …).

- [ ] **Step 1: Failing tests:** `world_help_lists_the_surface_fields` (extend the existing test with the four codes); `the_material_legend_names_every_code`; `a_hit_says_the_surface_notes_again` (a world without vegetation on a water-cycle, pre-Modern forcing → `no-plants` in `hit_notes`).
- [ ] **Steps 2-4:** FAIL, implement, PASS; `cargo nextest run -p cli`.
- [ ] **Step 5:** Commit `feat(cli): export the surface layers`.

### Task 11: PNG ramps

**Files:**
- Modify: `crates/adapters/src/png.rs` (`Ramp::material`, `Ramp::liquid`, `Ramp::snow_season(max: f32)` (0 to the field's largest value in the world, at least 1 day: `ramp_for` has the world, not the year), `Ramp::vegetation`, `ramp_for` arms), `crates/adapters/src/export.rs:85-90` (sea pixels of `surface.snow-season` and `surface.vegetation` set to `SEA_PIXEL = -1.0`, a stop of their ramps in the sea colour of `Ramp::sea_ice`; the liquid ramp's code 0 uses `Ramp::sea_ice`'s land colour).

- [ ] **Step 1: Failing tests:** `the_material_ramp_has_a_stop_per_code` (0-5); `the_liquid_ramp_has_a_stop_per_code` (0-4); `sea_pixels_of_the_vegetation_are_sea_coloured` (an exported raster's sea pixel gets the sea colour).
- [ ] **Steps 2-4:** FAIL, implement (colours are display choices: ice 240 244 248, regolith 150 145 138, rock 74 69 64, soil 139 107 74, salt 232 224 208; water 40 90 170, hydrocarbons 110 70 20, nitrogen 170 220 230, lava 230 90 20; snow grey 120 120 120 → white; vegetation tan 210 190 140 → green 30 120 40), PASS.
- [ ] **Step 5:** Commit `feat(adapters): draw the surface layers`.

### Task 12: Tier-2 checks and tier-3 census

**Files:**
- Modify: `crates/regression/tests/planets.rs` (two named checks called from `the_reference_planets`), `crates/regression/tests/climate_census.rs` (one heavy census).

- [ ] **Step 1: Tier 2** (on `CHECK_GRID`, flat height, probe sea mask as `every_land_cell_has_a_class` does): `every_land_cell_has_a_material` (all references with a zonal profile: codes 0 on sea, 1-5 on land, `surface.liquid` on sea = the state's kind code); `plants_only_with_modern_life` (vegetation present iff `Modern` and water cycle; values in [0, 1]; snow season in [0, window]).
- [ ] **Step 2: Tier 3** `the_surface_census` (`#[ignore = "heavy: generates the 15 km earth-like worlds"]`), on the earth-like references at 15 km, printed next to Earth: perennial ice share of land (Earth 12.5 %, Bamber et al. 2018 as cited); northern midwinter snow extent — the northern land area, in 10⁶ km², whose snowpack is above zero at the end of step 9 (the first after the northern winter solstice, steps starting at the northern spring equinox; Earth's late December to January: 46.6, Robinson et al. 1993; the earth-like radius is Earth's within the draw, so areas compare directly; print the radius too). It reads `SnowYear::pack_end` (Task 3); vegetated share of the dry ground of land cells with SWI > 35 and with SWI ≤ 35 (Earth: 0.786 and 0.736, study 50's global shares); the closed basins' catchment share of land (Earth: endorheic basins a fifth, Wang et al. 2018), and the salt share of land printed without a reference. No assertion beyond "ran".
- [ ] **Step 3:** `cargo nextest run -p regression` within tier 2's budget; `mise run test:heavy` runs the census.
- [ ] **Step 4:** Commit `test(regression): check and census the surface layers`.

### Task 13: Documentation

**Files:**
- Modify: `docs/science/surface-layers.md` ("In the app": field codes and notes), `crates/world/README.md` (field table :159-171, notes table :206-211, engine paragraph :184 → 8), `crates/cli/README.md` (fields), `crates/adapters/README.md` (ramps :76-93), `crates/science/README.md` if it lists modules.

- [ ] **Step 1:** Update each; `mise run md:lint`, `mise run docs:check` pass.
- [ ] **Step 2:** Commit `docs: document the surface layers`.

### Task 14: Whole check

- [ ] **Step 1:** `git fetch origin && git merge -m "chore: merge main into feat/w4b-surface-layers" origin/main` if main moved; resolve.
- [ ] **Step 2:** `mise run ci` — all green within the tier budgets.

### Task 15 (hard, opus): Cap the PET with the water cycle's evaporation limit

After #937 (main 96df4e80): the PET takes the same `min` as the water
cycle. Spec: "Vegetation cover", PET. The edge value of the cap is the
user's decision of 2026-12-05 (study 50, decision 12).

**Files:**

- Modify: `crates/science/src/energy_balance/moisture.rs`
  (`evaporation_limit_at_edge(pressure, air) -> Option<KilogramPerSquareMetreSecond>`:
  `ρ_a(T_e) V (1 − RH)`, `ρ_a` of the dry air as `bulk_limit` computes
  it, `T_e` as `evaporation_efficiency_at_edge` finds it, `None` where
  that one is `None`), its tests;
  `crates/science/src/surface/evaporation.rs` (`potential_mm` takes the
  two edge values as one `Edge { efficiency, limit }`, returns
  `min(η A / L, E_max) × seconds`, each held at its edge value past
  `T_e`), its tests; `crates/world/src/surface/fields.rs` (`Evaporation`
  keeps the `Edge`, computed once per world) and `fields_tests.rs`
  (`step_pet` builds the `Edge`; `a_thin_air_holds_eta_at_the_frost_point`
  also holds the cap there); the census
  (`crates/regression/tests/climate_census.rs`: `EARTH_AVAILABLE`
  139.9 W m⁻², 241.6 × 0.579, its `Source:` with it; the capped share
  of land cell-steps; `EARTH_VEGETATED` if the refit changes the
  shares).
- Docs: `docs/science/surface-layers.md` ("Plants against drought":
  the cap, its edge value, where it binds; Earth's `A` × 0.579 there and
  in the calibration of the water-limit law), `docs/science/precipitation.md`
  ("The evaporation limit at low pressure": its edge value, read by the
  PET only), study 50 on the Wiki, `crates/world/README.md` and
  `crates/science/README.md` (one clause each).

- [ ] **Step 1: Failing tests** (`science`): `the_limit_holds_its_edge_value`
  (E_e against `ρ_a V (1 − RH)` by hand at 600 Pa, and
  `evaporation_limit(T_e − δ)` tends to it); `potential_is_capped_by_the_limit`
  (600 Pa, 250 K, A = 100 W m⁻²: PET = `evaporation_limit` × day within
  1e-12); `potential_holds_eta_past_the_edge` extended: continuous at the
  frost point of 600 Pa with the cap binding; `potential_does_not_fall_with_warmth`
  unchanged at 1 atm (the cap binds there below 283.5 K at A = 100:
  check the `min` stays non-decreasing over the test's range).
- [ ] **Step 2:** FAIL, implement, PASS; `world`'s wiring test reads the
  capped PET.
- [ ] **Step 3:** Re-check study 50's vegetation fit on the capped PET
  with Earth's `A` × 0.579 (scripts in the 2026-12-04 session's
  `vegfit/`); if it moves, submit the new fit to the user, then update
  study 50, the page, `AI_HALF`/`AI_SLOPE` and the crossings of
  `the_water_limit_crosses_the_fit`.
- [ ] **Step 4:** Docs above; `mise run ci`.
- [ ] **Step 5:** Commit `feat(science): cap the potential evaporation with the bulk limit`.
