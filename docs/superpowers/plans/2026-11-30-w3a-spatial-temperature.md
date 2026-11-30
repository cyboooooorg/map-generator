# W3a Spatial Temperature Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use
> superpowers:subagent-driven-development (implementers on sonnet; Task 1
> and Task 2 on opus, physics and numerics) or
> superpowers:executing-plans. No review subagent after each task: the
> implementer runs `mise run ci`; the end-of-branch agents review once.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** turn the timeline's zonal seasonal climate into a temperature
for every cell at every season step, store its statistics and the sea
ice as world fields, and check the map's mean against the timeline.

**Architecture:** the laws (γ(p_s), Γ_s, the coast weight) go in a new
`science::energy_balance::spatial` module; `world` gets a `climate`
module that reads the present `PlanetState`, the grid and the relief,
builds the twelve step temperatures in memory (one function), then
derives four stored fields from them. The CLI runs it after the relief,
reports a non-fatal code when there is no zonal profile, and exports
the new fields.

**Tech Stack:** Rust (`science`, `world`, `adapters`, `cli`,
`regression`), nextest tiers.

**Spec:**
[W3a design](../specs/2026-11-30-w3a-spatial-temperature-design.md),
[surface temperature](../../science/surface-temperature.md) (study 43),
[gas heat capacity](../../science/gas-heat-capacity.md) (study 45).

## Global Constraints

- Branch `feat/w3a-spatial-temperature`, worktree
  `../map-generator-w3a`, rebased on `main` c905eac8, which holds #834
  (#828): the lapse rate reads
  `PartialPressures::dry_heat_capacity(temperature: Kelvin)`.
- `world` reads `timeline` and `science` only; never the kind of the
  central object; nothing feeds back into the system.
- One code path: `world::climate::steps` computes every step
  temperature; statistics, checks and later stages read its output.
- Names say "step", never "month" (`SEASON_STEPS` = 12, `ZONAL_BANDS` =
  36, `x = sin φ`, band 0 southernmost, step 0 the northern spring
  equinox).
- Stored temperatures: `f32` kelvin, `Storage::U16 { min: 20.0, max:
  3000.0 }`; a value outside is an error, never clamped.
- `world::ENGINE_VERSION` 2 → 3, or 4 if mapgen3's #636 (relief)
  lands first: the main session confirms the number with mapgen3 before
  the PR. `system::ENGINE_VERSION` does not
  move.
- Every number in `science`: `Source:`, `Calibration:` or `Definition:`;
  values copied from `docs/science/surface-temperature.md`.
- Tier-1 tests on hand-built profiles and grids `Grid::new(n)` with
  `n ≤ 32`, each under 10 s. No world generated outside tier 3.
- Never write in `~/Developer/cyboooooorg/map-generator`; no `npm ci`,
  no `web:check` in the worktree.

## Review Focus

1. A cell at a pole (`|x| = 1`) or exactly on a band centre or edge:
   the interpolation returns the centre's value on a centre and stays
   finite at the poles.
2. An airless or near-airless body (`p_s ≤ 0.01` bar, `p_s = 0`):
   `γ = 0` before any logarithm, `Γ_s = 0`, no NaN.
3. An ocean world (`ocean_share = 1`, no land cell) and a dry world
   (no sea cell, `d = ∞`, `w = ⟨w⟩ = 1`): no division by zero, the sea
   row or land row as is.
4. A temperature above 3000 K or under 20 K (a runaway, a cold
   moon): `world.climate.temperature-out-of-range` with the cell and the
   value, never a clamp, and NaN treated as out of range.
5. A tidally locked planet (`zonal: None`): the world keeps its relief,
   the CLI succeeds and reports `world.climate.no-zonal-profile`.

Their tests: 1 and 3 in Task 2, 2 in Task 1, 4 in Task 3, 5 in Task 4.

---

### Task 1: The laws in `science`

**Files:**

- Create: `crates/science/src/energy_balance/spatial.rs` (and
  `spatial_tests.rs` if the crate's pattern puts tests apart)
- Modify: `crates/science/src/energy_balance/mod.rs` (declare it)

**Interfaces:**

- Produces:
  - `pub fn lapse_share(pressure: Bar) -> f64`: γ, 0 at or below
    0.01 bar, 0.30 at 0.5 bar, 0.50 at or above 2 bar, linear in
    `ln p` between. Prefixes as the page's table and § Calibrations
    say: 0.30 at 0.5 bar and 0.50 at 2 bar `Source:` Forget et al. 2013
    (−1.5 and −2.5 over −5.05 K/km); the 0.01 bar where γ leaves 0, and
    the interpolation in `ln p`, `Calibration:`.
  - `pub fn dry_adiabat(gravity: MetrePerSecondSquared,
    air: &PartialPressures, mean: Kelvin) -> f64`: `g / c_p` in K/m,
    `c_p = air.dry_heat_capacity(mean)`.
  - `pub fn surface_lapse_rate(pressure: Bar,
    gravity: MetrePerSecondSquared, air: &PartialPressures,
    mean: Kelvin) -> f64`:
    Γ_s in K/m, `lapse_share(p) · dry_adiabat(g, air, mean)`;
    returns 0 when `lapse_share` is 0, before reading `c_p`.
  - `pub const COAST_LENGTH: Metre = Metre(680e3);` (`Calibration:`,
    the page's 20-station fit).
  - `pub fn coast_weight(distance: Metre) -> f64`: `1 − e^(−d/L)`, 1 at
    `d = ∞`.

- [ ] **Step 1: Failing tests**, expected values from the pages:
  - `lapse_share_at_its_points`: 0 at 0.01 and 0.001 bar, 0.30 at 0.5,
    0.50 at 2 and 90, 0.40 at 1 bar (±1e-12); 0 at 0 bar (Review
    Focus 2);
  - `earth_surface_lapse_rate`: the page's reference Earth air, study
    37's weights (0.746 N₂, 0.228 O₂, 0.01294 Ar, bar; as `STUDY_37_AIR`
    in `radiation/gases.rs` tests) through `Weights::partial_pressures`,
    not `EARTH_DRY_AIR` (no argon, 1010.6 J kg⁻¹ K⁻¹); 1 bar, g =
    9.80665, mean 288 K → `c_p` 1004.4 (±0.1), `dry_adiabat` 9.76 K/km
    (±0.005) and Γ_s 3.90 K/km (±0.005; surface-temperature.md);
  - `mars_dry_adiabat`: pure CO₂, mean 200 K, g = 3.73: `dry_adiabat`
    5.07 K/km (±0.005; gas-heat-capacity.md, Forget et al. 2013: 5.05),
    and `surface_lapse_rate` at Mars's 0.006 bar is 0 (γ below
    0.01 bar);
  - `airless_has_no_lapse`: `p_s = 0` and an empty air → 0, finite;
  - `coast_weight_at_its_distances`: 0.07, 0.63, 0.86 at 50, 680,
    1360 km (±0.005), 1 at infinity.
- [ ] **Step 2: Run** `cargo nextest run -p science spatial`, expect
  failure.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, expect PASS.**
- [ ] **Step 5: Commit**
  `feat(science): add the map's lapse rate and coast weight`.

### Task 2: The step temperatures in `world`

**Files:**

- Create: `crates/world/src/climate/mod.rs`, `climate/steps.rs`,
  `climate/tests.rs` (or the crate's `_tests.rs` pattern)
- Modify: `crates/world/src/lib.rs` (`pub mod climate;`)

**Interfaces:**

- Consumes: Task 1; `timeline::{PlanetState, ZonalClimate,
  SeasonalProfile, IceEdge, ZONAL_BANDS, SEASON_STEPS}`;
  `Grid::point(k)[2]` as `x`; `Grid::area(k)`;
  `stats::distance_to(grid, radius, &sea, None)`.
- Produces:
  - `pub struct Forcing { profile: SeasonalProfile, ice_edge: IceEdge,
    lapse: f64 /* K/m */ }`
    with `pub fn read(state: &PlanetState) -> Result<Forcing, ClimateError>`:
    the present surface's `zonal` (else `ClimateError::NoZonalProfile`),
    `atmosphere.surface_pressure` (0 if no atmosphere), the gas weights
    turned into `science::radiation::gases::Weights` then
    `partial_pressures()` (a timeline gas with no `Weights` field: stop
    and report), `bulk.surface_gravity`, `climate.surface_temperature`.
  - `pub fn band_value(rows: &[f64; ZONAL_BANDS], x: f64) -> f64`:
    linear between centres `x_i = −1 + (i + ½)h`, `h = 2/36`, linear
    extrapolation from the two outermost centres for `|x| > 1 − 1/36`.
  - `pub struct Steps` holding `SEASON_STEPS × cell_count` kelvins
    (`f32`), layout private, with
    `pub fn at(&self, step: usize, cell: usize) -> f32`
    and `pub fn cell_count(&self) -> usize`.
  - `pub fn steps(forcing: &Forcing, grid: &Grid, radius: Metre,
    height: &[f32], sea: &[u8]) -> Steps`:
    per step, per cell: the sea row or the land row at `x` (the mask is
    the authority); land cells get the coast law
    `T_sea + (T_land − T_sea) · w(d) / ⟨w⟩` with `⟨w⟩` the area-weighted
    mean of `w` over the land cells of the cell's band
    (`band = min(⌊(x + 1)/h⌋, 35)`); then `T −= lapse · h_k` on every
    land cell (mask 0), which on a dry world warms the cells below the
    datum; sea cells are not cooled.
    No cap on `w/⟨w⟩`. `pub fn coast_factors(...) -> Vec<f64>`
    (`w/⟨w⟩` per land cell) exposed for the tier-3 census.
  - `pub enum ClimateError { NoZonalProfile,
    TemperatureOutOfRange { cell: usize, kelvin: f32 } }`,
    `Display` `world.climate.no-zonal-profile`,
    `world.climate.temperature-out-of-range: cell=…, kelvin=…`; add both
    to the error-codes test of `world/src/error.rs`.

- [ ] **Step 1: Failing tests** (hand-built `SeasonalProfile::new`,
  `Grid::new(8..32)`, hand-made heights and `relief::sea_mask`):
  - `a_linear_profile_is_reproduced`: rows `a + b·x_i` → `a + b·x` at
    every cell, interior and polar (1e-9), including `x = ±1` and a
    band centre (Review Focus 1);
  - `the_coast_keeps_each_bands_land_mean`: a land row and a sea row
    each uniform over all 36 bands (so the interpolation is constant),
    different from each other, a mixed mask, flat heights: the
    area-mean of the land cells of each band equals the land row (1e-9);
  - `sea_is_not_cooled_with_depth`: sea cell with negative height takes
    the sea row;
  - `a_dry_world_uses_the_land_row`: no sea cell → `T_land − Γ h`,
    cells below the datum warmed (Review Focus 3);
  - `an_ocean_world_uses_the_sea_row` (Review Focus 3);
  - `the_height_cools_by_the_lapse_rate`: two land cells of one band at
    the same distance, 1000 m apart, differ by `lapse · 1000`.
- [ ] **Step 2: Run, expect failure.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, expect PASS.**
- [ ] **Step 5: Commit**
  `feat(world): build the step temperatures from the zonal climate`.

### Task 3: The stored fields

**Files:**

- Create: `crates/world/src/climate/fields.rs`
- Modify: `crates/world/src/lib.rs` (`ENGINE_VERSION` 2 → 3, with its
  history line)

**Interfaces:**

- Produces: `pub const MEAN: &str = "climate.temperature.mean"`,
  `WARMEST = "climate.temperature.warmest"`, `COLDEST =
  "climate.temperature.coldest"`, `SEA_ICE = "climate.sea-ice"`;
  `pub const TEMPERATURE_RANGE: (f32, f32) = (20.0, 3000.0)`
  (`Definition:` #450's acceptance range, carried by #602);
  `fields(steps: &Steps, forcing: &Forcing, grid: &Grid, sea: &[u8])
  -> Result<[(FieldId, Field); 4], ClimateError>` (public):
  mean of the 12 steps, the warmest step, the coldest step (each
  `Values::F32`, `Storage::U16` over the range, error on the first cell
  out of range or NaN); sea ice `Values::U8`, categorical, `Exact`: 1 on
  sea cells inside the edge (`Cap { x }`: `|x_cell| ≥ x`; `Belt { x }`:
  `|x_cell| ≤ x`; `Global`: every sea cell; `None`: none).

- [ ] **Step 1: Failing tests:** each `IceEdge` variant on a small grid;
  statistics on a hand-built profile (mean, warmest, coldest of a known
  step series); `a_temperature_past_3000_k_is_an_error` and under 20 K,
  NaN (Review Focus 4); the four fields insert into a `World` without
  `WorldError`.
- [ ] **Step 2: Run, expect failure.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run, expect PASS.**
- [ ] **Step 5: Commit**
  `feat(world)!: store the temperature statistics and the sea ice`
  with `BREAKING CHANGE:` (world engine 3, cached worlds rebuilt).

### Task 4: The CLI and the exports

**Files:**

- Modify: `crates/cli/src/world.rs` (after the relief inserts, before
  `WorldCache::put`: `climate::Forcing::read`, `steps`, `fields`,
  inserts; read `relief.height`/`relief.sea` values before they move,
  clone the grid before `World::new`), `crates/cli/src/error.rs`
  (`Climate(ClimateError)` for the fatal variant), `Summary` gains
  `notes: Vec<String>` (codes of non-fatal outcomes, empty otherwise),
  the `--field` help text lists the new codes;
  `crates/adapters/src/png.rs` `ramp_for`: a temperature ramp for the
  three temperature fields and a two-colour ramp for `SEA_ICE` (display
  choices, no physical value).
- Test: `crates/cli` tier-1 tests of `world::run` on fixtures, and
  `crates/adapters` ramp tests.

- [ ] **Step 1: Failing tests:** a fixture with `zonal: None` (every
  `world::fixtures` body is one: `earth_relief_fixture`)
  gives a world with only the relief and `notes ==
  ["world.climate.no-zonal-profile"]` (Review Focus 5); `ramp_for`
  returns the temperature ramp for `MEAN`, `WARMEST`, `COLDEST` and the
  sea-ice ramp for `SEA_ICE`. If `world::run` cannot be driven on a
  fixture within tier 1, test the climate step function the CLI calls
  instead, and say so.
- [ ] **Step 2: Run, expect failure.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run `mise run test:tier1`, expect PASS**, note its time.
- [ ] **Step 5: Commit** `feat(cli): build and export the climate fields`.

### Task 5: The tier-2 checks, the census, the docs

**Files:**

- Modify: `crates/regression/tests/planets.rs` (two checks joined to the
  driver that calls `land_and_sea_annual_means_are_equal`);
  a new heavy test (`#[ignore = "heavy: generates worlds"]`, next to
  `crates/cli/tests/world.rs:63`) printing the largest `w/⟨w⟩` per band
  on 15 km worlds of the oracle's seeds (the set in
  `.claude/agents/world-coherence-checker.md`; the reference seeds 1–8
  if it names none);
  `docs/science/surface-temperature.md` (§ In the app: what the map does
  now, the linear interpolation in `x`; § The check of the map's mean:
  the polar term `3h²M/8 + h²M/24` with its derivation; § Where it
  departs: the mostly-coastal band with no cap, measured at tier 3);
  `crates/world/README.md` (the climate step, its fields and codes);
  `crates/science/README.md` (`spatial`).

- [ ] **Step 1: Tier-2 tests:**
  - `the_map_mean_matches_the_global_mean`: for each reference planet
    with a profile, `Grid::new(16)`, a hand-built height ramp and
    `relief::sea_mask` with its ocean share; the area mean of the annual
    `T + Γ_s h` against `surface.climate.surface_temperature`, within
    `(35/36)(h²M/8 + h²M/24) + (1/36)(3h²M/8 + h²M/24) + quadrature`,
    `M` from second differences of the annual band means over `h²`,
    the quadrature term computed on the profile itself. If a body fails
    by more than its tolerance, stop and report: the spec says the
    check measures, it does not correct.
  - `the_sea_ice_bounds_its_zone`: area share of all cells inside the
    edge against `1 − x` (cap) or `x` (belt), within the grid's
    quadrature measured on the same grid.
- [ ] **Step 2: Run `mise run test:tier2`, expect PASS.**
- [ ] **Step 3: Docs** as listed; `mise run docs:check`.
- [ ] **Step 4: `mise run ci`** (expect PASS; tier times reported) and
  `mise run test:heavy` (save the output and the census for the PR);
  render downscaled 2:1 projections of the three temperature fields
  and the sea ice for two or three bodies (`sips -Z 800`), for the
  user before the merge.
- [ ] **Step 5: Commit**
  `test(regression): check the map's mean and sea ice against the timeline`
  and `docs: describe the map's spatial temperature`.
