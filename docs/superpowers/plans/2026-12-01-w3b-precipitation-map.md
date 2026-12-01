# W3b PR 2: precipitation on the map, implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `world` gives every cell a precipitation per season step,
spread from the engine's band values by the inland decay and the relief
weight, and stores its annual mean, wettest and driest step.

**Architecture:** `science` gains the moist ascent (in
`radiation::column`, next to `moist_lapse_rate`) and a module
`energy_balance::orography` with the saturation scale height `H_m`, the
map's calibrations (600 km, `g`, the refit `k`) and the two weights.
`world::climate` reads `zonal.water` in `Forcing`, finds each cell's
upwind window once (`wind.rs`), spreads and renormalises `P` per band
and step (`rain.rs`), and lays out three fields (`fields.rs`). `adapters`
draws them with a fixed ramp; `cli` wires them and their notes.

**Tech Stack:** Rust workspace, cargo-nextest tiers, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-11-30-w3b-precipitation-design.md`,
sections "PR 2: the map", "Tier 3" and "PR 2: calls settled before the
plan". Read with `docs/science/precipitation.md` ("What the map will
do", "Calibrations"; find ranges with `grep -n '^#'`) and Wiki study
[44](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation).
PR 1 (#858, main a486d192) published `ZonalClimate.water`.

## Global Constraints

- Branch `feat/798-precipitation-map`, worktree `~/Developer/mg-798-map`.
  Never write to `~/Developer/cyboooooorg/map-generator`. Never run
  `mise run web:check` in the worktree.
- `world::ENGINE_VERSION` becomes `EngineVersion(6)` (agreed with
  mapgen3, reconfirmed 2026-12-01); `system::ENGINE_VERSION` stays 12 (#860).
  No timeline contract change.
- Every number in `science` has a doc comment starting `Source:`,
  `Calibration:` or `Definition:`. Calibrations are listed in the PR
  description under their own heading.
- No world or system is generated outside tier 3. Tier-1 tests use
  `Grid::new(n)` with small `n` and hand-built heights, masks and
  forcings, as `crates/world/src/climate/tests.rs` does.
- One code path per value: `P` per band is read only through
  `ZonalWater::precipitation`; `Γ_m` only from
  `science::radiation::column::moist_lapse_rate`; `L` only from
  `science::energy_balance::moisture::latent_heat`; the distance to the
  sea only from `stats::distance_to`.
- The domain emits codes: `world.climate.no-water-cycle`,
  `world.climate.precipitation-clamped`.
- Study 44 values, verbatim: decay `exp(−d / 600 km)`; window 600 km;
  `W = (1 + g h_w) exp(−h_r / (k H_m(T_c)))`, `g = 0.56 km⁻¹`;
  `H_m = 1 / ((α − 1/T) Γ_m)`, `α = L / (R_v T²)`, with `L` the latent
  heat over the condensate stable at `T` (sublimation's below 273.16 K,
  as `latent_heat` and `moist_lapse_rate` both take it); Olympics
  lee/windward 0.133 over a 2.43 km crest, base 283 K at the datum.
- Units: precipitation in kg m⁻² s⁻¹ (`KilogramPerSquareMetreSecond`;
  1 kg m⁻² s⁻¹ = 86 400 mm a day).
- Implementers: opus for Tasks 1 and 2 (physics), sonnet for the rest.
  Each task ends with `mise run ci` green; no per-task reviewer.

## Review Focus

1. **A band whose weights sum to 0** (a world with no sea cell: every
   land distance infinite, decay 0). The band keeps the engine's `P`:
   fall back to the relief weight alone, then to a uniform spread.
   Test in Task 4.
2. **A crest past boiling or a non-finite `H_m`** (a hot band, very thin
   air). No shadow: lee factor 1, never NaN in a stored field. Test in
   Tasks 2 and 4.
3. **The poles and `Φ_w` at its 90° cap.** East is undefined at a pole
   point: the window is the cell itself. With `Φ_w = 90°` every cell is
   easterly. Test in Task 3.
4. **Sea cells below the datum.** The sea's surface is at 0: a sea cell's
   height in the window is 0, so an ocean trench casts no shadow and gets
   no windward lift. Test in Task 4.
5. **A cell past the stored range.** Clamped to the top, the note
   emitted on a miss and again on a cache hit. Test in Tasks 5 and 6.

---

### Task 1: the moist ascent (science, opus)

**Files:**

- Modify: `crates/science/src/radiation/column.rs` (next to
  `moist_lapse_rate`, ~line 635)
- Test: the column's test module (where `moist_lapse_rate` is tested)
- Keep the change self-contained, right after `moist_lapse_rate`: mapgen1's
  #852 (`with_column`) edits the same file.

**Interfaces:**

- Consumes: `moist_lapse_rate(air, temperature, pressure, gravity) -> f64`
  (K/m) and the private `saturated_molar_mass(dry, t, p)` (the moist
  `M̄`).
- Produces:

  ```rust
  pub fn moist_ascent(air: &PartialPressures, temperature: Kelvin, pressure: Bar, gravity: MetrePerSecondSquared, rise: Metre) -> (Kelvin, Bar)
  ```

  the temperature and pressure of saturated air lifted by `rise` up the
  pseudo-adiabat: `dT/dz = −Γ_m(T, p)`, `dp/dz = −p M̄ g / (R T)`,
  second-order Runge–Kutta over steps of at most `ASCENT_STEP`.

- [ ] **Step 1: Write the failing tests**
  - `moist_ascent_starts_on_the_lapse_rate`: for Earth's dry air (the
    values and `Source:` of the reference air in
    `energy_balance/spatial_tests.rs`, copied as a test constant of the
    column's tests) at 288 K and 1.01325 bar, a 1 m
    rise drops `T` by `moist_lapse_rate(…) × 1 m` within 1e-6 relative.
  - `moist_ascent_is_hydrostatic`: over 1 m, `ln(p₀/p)` equals
    `M̄ g / (R T)` × 1 m within 1e-6 relative (read `M̄` through
    `saturated_molar_mass`, same module).
  - `moist_ascent_converges`: from 283 K, 1.01325 bar, a 2.43 km rise
    with `ASCENT_STEP` and with a 5 m step agree to 1e-3 K and 1e-5 bar.
    Print `T_c` (the study's table had 269.2 K with its own `Γ_m`).
  - `moist_ascent_of_zero_is_identity`: `rise = 0` returns the inputs.
- [ ] **Step 2:** run `cargo nextest run -p science moist_ascent`; expect
  a compile failure (`moist_ascent` not defined).
- [ ] **Step 3:** implement `moist_ascent` and

  ```rust
  /// Definition: the largest step of the moist ascent, 50 m (numerical; its convergence is tested).
  ```

  `const ASCENT_STEP: Metre = Metre(50.0);` The number of steps is
  `ceil(rise / ASCENT_STEP)`, equal steps.
- [ ] **Step 4:** run the tests again; expect PASS. Run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(science): lift saturated air up the moist adiabat by a height`.

### Task 2: orography, the scale height and the refit of `k` (science, opus)

**Files:**

- Create: `crates/science/src/energy_balance/orography.rs`,
  `orography_tests.rs`
- Modify: `crates/science/src/energy_balance/mod.rs` (`pub mod orography;`)
- Modify: `docs/science/precipitation.md` ("What the map will do" item 4,
  "Calibrations": `k` and the fit table, "What the engine settled": the
  `H_m` line)

**Interfaces:**

- Consumes: `moist_lapse_rate`, `moist_ascent` (Task 1),
  `moisture::latent_heat(t: Kelvin) -> f64` (J/kg),
  `constants::MOLAR_GAS_CONSTANT`, `radiation::gases::H2O_MOLAR_MASS`.
- Produces, in `science::energy_balance::orography`:
  - `pub const DECAY_LENGTH: Metre = Metre(600e3)`, `Calibration:`
    Makarieva & Gorshkov 2007's mean of non-forested transects (page,
    "How rain fades inland", "Calibrations").
  - `pub const UPWIND_WINDOW: Metre = DECAY_LENGTH`, `Calibration:` the
    study's reuse of the decay length as the search radius (one number,
    two calibrations).
  - `pub const WINDWARD_GRADIENT: f64 = 0.56e-3` (per metre),
    `Calibration:` Sauter 2020's 0.056 % per metre (Patagonia).
  - `pub const LEE_FACTOR: f64` = the refit `k`, three decimals,
    `Calibration:` fitted on the Olympics' rain shadow (Minder et al.
    2008) with the engine's `H_m` (Step 3).
  - This signature:

    ```rust
    pub fn saturation_scale_height(air: &PartialPressures, temperature: Kelvin, pressure: Bar, gravity: MetrePerSecondSquared) -> Metre
    ```

    `1 / ((α − 1/T) Γ_m)`, `α = L / (R_v T²)`,
    `R_v = MOLAR_GAS_CONSTANT / H2O_MOLAR_MASS`. A non-finite or
    non-positive result is returned as `Metre(f64::INFINITY)` (no
    shadow), documented.
  - `pub fn inland_decay(distance: Metre) -> f64`: `exp(−d / DECAY_LENGTH)`;
    `d = ∞` gives 0.
  - `pub fn relief_weight(rise: Metre, shadow: Metre, reach: Metre) -> f64`:
    `(1 + WINDWARD_GRADIENT · rise) · exp(−shadow / reach)`, with
    `reach = k H_m`; a non-finite or non-positive `reach` gives a lee
    factor of 1.

- [ ] **Step 1: Write the failing tests** in `orography_tests.rs`:
  - `scale_height_follows_its_formula`: at 273, 280, 283, 288 and 300 K,
    1.01325 bar, Earth air, `g = 9.80665`: the result equals the formula
    built by hand from `latent_heat` and `moist_lapse_rate` (1e-12
    relative). Print the five values beside the study's 2.15, 2.70,
    2.94, 3.40 and 4.71 km. With the engine's `Γ_m` they should print
    about 2.16, 2.73, 2.98, 3.46 and 4.85 km.
  - `study_scale_heights_follow_from_their_lapse_rates`: the same formula
    with the study's `Γ_m` (5.92, 5.69, 5.35, 4.82 and 3.83 K/km, `Source:`
    study 44) in place of the engine's gives the study's `H_m` within
    0.01 km, the study's rounding. This pins the correction of PR 1's
    finding: the study's 2.15 km at 273 K follows from its formula with
    sublimation's latent heat (the ice curve, as its `Γ_m` there). The
    "about 2.45 km" came from `L_v`.
  - `lee_factor_fits_the_olympics`: `(T_c, p_c) = moist_ascent(earth air,
    283 K, 1.01325 bar, g, 2.43 km)`, `H = saturation_scale_height(…,
    T_c, p_c, g)`, `k_fit = 2.43 km / (H · ln(1 / 0.133))`;
    assert `|LEE_FACTOR − k_fit| ≤ 5e-4`. The constants are `Source:`
    test constants: 0.133 (Forks 3.0 m, Sequim 0.4 m, Minder et al.
    2008), 2.43 km (the Olympics' crest), 283 K (the page's illustrative
    base, say so).
  - `lee_factor_against_the_other_ranges`: print the model's ratio for
    the Southern Alps (crest 2.5 km, base 283 K, windward weight
    `1 + g · 2.5 km`) and the southern Andes (crest 2.0 km, base 280 K)
    against < 0.091 and < 0.050; assert only the Southern Alps (the page
    says the Andes fail with the study's `k`: the print tells whether the
    refit changes that). If the Southern Alps fail after the refit, stop
    and report: do not tune.
  - `decay_and_weight`: `inland_decay(0) = 1`, `inland_decay(600 km) =
    e⁻¹`, `inland_decay(∞) = 0`; `relief_weight(0, 0, r) = 1`;
    `relief_weight(2.5 km, 0, r) = 2.40`;
    `relief_weight(0, h, ∞) = 1` and with `reach` NaN or 0 too.
- [ ] **Step 2:** run `cargo nextest run -p science orography`; expect a
  compile failure.
- [ ] **Step 3:** implement the module. Compute `k_fit` once by running
  the test with a provisional `LEE_FACTOR` and reading the print, then
  write `LEE_FACTOR` rounded to three decimals.
- [ ] **Step 4:** run the tests; expect PASS. Run `mise run ci`.
- [ ] **Step 5:** update `docs/science/precipitation.md`. Item 4 of "What
  the map will do" gets the engine's `H_m` at the five temperatures and
  the new `k`. In "Calibrations", the lee factor and the fit table are
  recomputed: new `T_c`, `H_m(T_c)` and model ratios, and `k·H_m = 1.21`
  km kept. "What the engine settled" corrects PR 1's finding: the
  study's `H_m` follow from its formula with the condensate's latent
  heat (sublimation's at 273 K). The "about 2.45 km" used `L_v`. The
  `H_m` and `k` move only through the engine's `Γ_m`. The page keeps the
  study's values (2.15 km at 273 K, `k = 0.578`) beside the engine's.
  Run `npx markdownlint-cli2 docs/science/precipitation.md`.
- [ ] **Step 6:** commit
  `feat(science): add the orographic weights and refit the lee factor`
  (body: the new `k`, the `H_m` table; `Refs: #798, #856`).

### Task 3: the forcing's water and the upwind window (world, sonnet)

**Files:**

- Modify: `crates/world/src/climate/mod.rs` (`Forcing`, `ClimateError`)
- Create: `crates/world/src/climate/wind.rs`, `wind_tests.rs`
- Modify: `crates/world/src/climate/tests.rs` (the `forcing()` helper)

**Interfaces:**

- Consumes: `timeline::ZonalWater` (`precipitation(band, step)`,
  `hadley_edge() -> Radian`), `Grid::{point, neighbours, cell_count}`,
  `orography::UPWIND_WINDOW`.
- Produces:
  - `Forcing` gains `pub water: Option<ZonalWater>`,
    `pub air: Weights`, `pub pressure: Bar`,
    `pub gravity: MetrePerSecondSquared`, filled in `Forcing::read` from
    `zonal.water`, the atmosphere (as today) and `bulk.surface_gravity`.
  - `ClimateError::NoWaterCycle` (Display `world.climate.no-water-cycle`)
    and `ClimateError::PrecipitationClamped { cells: usize }` (Display
    `world.climate.precipitation-clamped`), with the Display test in
    `crates/world/src/error.rs` extended.
  - In `wind.rs`:

    ```rust
    pub struct Upwind { pub rise: Vec<f32>, pub shadow: Vec<f32>, pub crest: Vec<f32> }
    ```

    and

    ```rust
    pub fn upwind(grid: &Grid, radius: Metre, surface: &[f32], hadley_edge: Radian, window: Metre) -> Upwind
    ```

    `surface` is the height with every sea cell at 0, built by the
    caller. For cell `k`, the window is `k` plus the cells reached by
    stepping upwind along the parallel while the summed great-circle
    distance stays ≤ `window`. Upwind is east where `|φ| < Φ_w`
    (easterlies) and west elsewhere (westerlies). `rise = h_k − min`,
    `shadow = max − h_k`, `crest = max` over the window.
  - A private step index: per cell, the neighbour whose direction is
    closest to east, the largest cosine
    `(p_n − p_k) · ê_k / |p_n − p_k|` with `ê_k = ẑ × p_k / |ẑ × p_k|`
    (not the largest projection: a diagonal neighbour ties with the
    east one on it and the walk would drift north or south), and
    likewise west. A cell
    where `|ẑ × p_k| < 1e-12` (a pole point) steps to itself, which ends
    the walk. A walk also ends if it comes back to `k`.

- [ ] **Step 1: Write the failing tests** (`wind_tests.rs`, `Grid::new(32)`):
  - `east_steps_go_east`: for every cell with `|x| < 0.9`, the east
    step's longitude is greater (mod 2π) and its `|Δφ|` is under one
    cell's angular size.
  - `a_walk_stays_on_its_parallel`: on `Grid::new(64)`, 20 east steps
    from every cell with `|x| < 0.9` end within two cells' angular size
    of the start's latitude. If it fails near the cube's edges, report
    before changing the criterion.
  - `a_ridge_shadows_its_lee`: radius and window chosen so the window
    spans six cells; heights 0 except a meridional ridge of
    2000 m one cell wide at longitude 0. With `Φ_w = 0` (all westerlies),
    a cell 2 to 5 steps east of the ridge at 45° N has `shadow = 2000`
    and `crest = 2000`. A cell just west of it has `shadow = 0`. A ridge
    cell has `rise = 2000`. With `Φ_w = 90°` (all easterlies) the sides
    swap.
  - `the_window_stops_at_its_length`: with `window` one cell long, a cell
    two cells east of the ridge has `shadow = 0`.
  - `forcing_reads_the_water`: `Forcing::read` on a state with
    `zonal.water = None` gives `water: None`. Build it like the existing
    helpers; if no state fixture exists, test the field on the helper.
- [ ] **Step 2:** run `cargo nextest run -p world wind`; expect a compile
  failure.
- [ ] **Step 3:** implement. Keep `upwind` O(cells × window / cell).
- [ ] **Step 4:** run the tests; expect PASS. Run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(world): read the water cycle and find each cell's upwind window`.

### Task 4: rain per cell and step (world, sonnet)

**Files:**

- Create: `crates/world/src/climate/rain.rs`, `rain_tests.rs`
- Modify: `crates/world/src/climate/mod.rs` (re-exports)

**Interfaces:**

- Consumes: `Forcing` (Task 3), `upwind` (Task 3), `band_value`,
  `band_of`, `stats::distance_to`, `orography::{inland_decay,
  relief_weight, saturation_scale_height, LEE_FACTOR, UPWIND_WINDOW}`,
  `column::moist_ascent` (Tasks 1 and 2).
- Produces:
  - `pub struct Rain` (private layout, step-major `Vec<f32>`, as `Steps`)
    with `pub fn at(&self, step: usize, cell: usize) -> f32` (kg m⁻² s⁻¹;
    panics out of range) and `pub fn cell_count(&self) -> usize`.
  - This signature:

    ```rust
    pub fn precipitation(forcing: &Forcing, grid: &Grid, radius: Metre, height: &[f32], sea: &[u8]) -> Option<Rain>
    ```

    It returns `None` when `forcing.water` is `None`.

Per step `s`:

1. The band rows are `P_b = water.precipitation(b, s)`. Each cell gets
   `P̃_k = max(0, band_value(P, x_k))`.
2. The decay is `D_k = inland_decay(d_k)`, with `d_k` from
   `distance_to(grid, radius, sea == 1, None)`. It is computed once per
   world, not per step.
3. The relief weight is `R_k,s = relief_weight(rise_k, shadow_k,
   reach)`. `rise` and `shadow` come from `upwind` on the surface
   `h_k = 0` on a sea cell (mask 1), the height elsewhere (Review
   Focus 4). `reach = LEE_FACTOR · H_m` is read from a table:
   - For each band `b` and step `s`, march `moist_ascent` from
     `(profile.sea(b, s), forcing.pressure)` through heights
     `z_j = j · REACH_STEP` up to the world's highest crest. Store
     `LEE_FACTOR · saturation_scale_height(T(z_j), p(z_j))`.
   - A cell reads the table at `max(0, crest)`, linear in `z`, and
     between band centres by `band_value` on the 36 rows at that height.
     A non-finite result (an `∞` row, or `∞ − ∞` in the poleward
     extrapolation) reaches `relief_weight` as is, which gives a lee
     factor of 1.
   - `REACH_STEP` is `Definition:` 100 m (numerical table resolution).
   - When `profile.sea(b, s)` is at or past water's boiling point at
     `forcing.pressure` (`science::water::boiling_temperature`, which
     takes pascals; `None` above the critical pressure means it never
     boils), the row is `∞` (no shadow).
4. The cell value is `Q_k = P̃_k · D_k · R_k,s`. Over the cells of each
   band (`band_of`, sea included), with `A_b = Σ area_k` over those
   cells, the scale is `c_b = P_b · A_b / Σ area_k Q_k`, and each cell
   gets
   `P_k = c_b · Q_k`.
   - If `Σ area_k Q_k = 0` while `P_b > 0`, use `Q_k = P̃_k · R_k,s`. If
     that is also 0, use `Q_k = R_k,s`, then `Q_k = 1`. This is Review
     Focus 1.
   - A band with no cell is skipped.
   - Compute in `f64` and store `f32`.

- [ ] **Step 1: Write the failing tests** (`rain_tests.rs`, hand-built
  `ZonalWater` through `ZonalWater::new` and a `Forcing` from the
  helper):
  - `no_water_no_rain`: `water: None` gives `None`.
  - `each_band_keeps_the_engines_rain`: on `Grid::new(24)` with a
    hand-built continent and ridge, for every band holding cells and
    every step, `Σ area P / Σ area` equals `precipitation(b, s)` within
    1e-6 relative. Every value is ≥ 0 and finite.
  - `inland_cells_are_drier`: flat land, uniform `P_b`. In a band, a
    coastal land cell gets more than a cell deeper inland, and the ratio
    of the two values equals the ratio of their decays (1e-6).
  - `the_lee_is_drier_than_the_windward_side`: westerly band, a 2000 m
    ridge. The cell just east of the ridge gets less than the cell just
    west of it, and the ridge cell gets the most.
  - `a_world_without_sea_keeps_its_rain`: every mask 0. Band means still
    equal `P_b`, no NaN (Review Focus 1).
  - `a_boiling_band_casts_no_shadow`: one band's sea row past boiling at
    the forcing's pressure, an all-sea mask and a ridge. Its cells are
    finite, and a lee cell equals a lowland cell upwind of the ridge
    (lee factor 1, same decay) within 1e-6 (Review Focus 2).
  - `a_trench_under_the_sea_casts_nothing`: the same world with a sea
    cell at −4000 m and at 0 m gives the same rain (Review Focus 4).
  - `the_reach_table_matches_the_direct_ascent`: for one band centre and
    step and a crest of 1234 m, the table's reach is within 1e-3
    relative of `LEE_FACTOR · saturation_scale_height` at
    `moist_ascent(…, 1234 m)`.
- [ ] **Step 2:** run `cargo nextest run -p world rain`; expect a compile
  failure.
- [ ] **Step 3:** implement `rain.rs`.
- [ ] **Step 4:** run the tests; expect PASS. Run `mise run ci` (tier-1
  per-test cap 10 s: keep the grids small).
- [ ] **Step 5:** commit
  `feat(world): spread the engine's rain over the cells by coast and relief`.

### Task 5: the stored fields and world 6 (world, sonnet)

**Files:**

- Modify: `crates/world/src/climate/fields.rs`, `fields_tests.rs`,
  `mod.rs` (re-exports), `crates/world/src/lib.rs` (`ENGINE_VERSION`),
  `crates/world/README.md` (climate table ~104-124, codes ~147)

**Interfaces:**

- Consumes: `Rain` (Task 4).
- Produces:
  - `pub const PRECIPITATION_MEAN: &str = "climate.precipitation.mean"`,
    `PRECIPITATION_WETTEST` (`.wettest`), `PRECIPITATION_DRIEST`
    (`.driest`).
  - This signature:

    ```rust
    pub const PRECIPITATION_RANGE: (f32, f32) = (0.0, (9300.0 / (31.0 * 86_400.0)) as f32)
    ```

    `Source:` the wettest calendar month on record: 9300 mm at
    Cherrapunji, July 1861 (WMO, Guide to Hydrological Practices,
    WMO-No. 168, 5th ed., 1994, through the Bureau of Meteorology's
    table of world record rainfalls). The doc also gives the step size
    (range / 65 535) and says that a value past the top is clamped and
    noted.
  - This signature:

    ```rust
    pub fn precipitation_fields(rain: &Rain) -> ([(FieldId, Field); 3], usize)
    ```

    the mean (the same averaging over steps as `MEAN`), the largest step
    and the smallest step of each cell, each `Values::F32`,
    `categorical: false`, `Storage::U16` over the range, and the number
    of cells clamped to the top.
  - `world::ENGINE_VERSION = EngineVersion(6)`, with the history line
    "6 stores the precipitation: mean, wettest and driest step (W3b,
    #798)".

- [ ] **Step 1: Write the failing tests** (`fields_tests.rs`):
  - `precipitation_fields_summarise_the_steps`: a hand-built `Rain`
    (one test-only constructor, `#[cfg(test)]`). Mean, max and min per
    cell are exact.
  - `precipitation_past_the_record_is_clamped`: one cell at twice the
    top. Stored at the top, count 1; the others are untouched.
  - `the_range_is_the_cherrapunji_month`: `PRECIPITATION_RANGE.1 × 31 ×
    86 400` is 9300 within f32 rounding.
- [ ] **Step 2:** run `cargo nextest run -p world fields`; expect a
  compile failure.
- [ ] **Step 3:** implement, bump `ENGINE_VERSION`, update the README
  (fields, codes, the version history).
- [ ] **Step 4:** run the tests; expect PASS. Run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(world)!: store the precipitation mean, wettest and driest step`
  with a `BREAKING CHANGE:` footer: world 6, cached worlds are
  regenerated.

### Task 6: the ramp and the CLI (adapters, cli, sonnet)

**Files:**

- Modify: `crates/adapters/src/png.rs` (`Ramp::precipitation`,
  `ramp_for` and its doc), `crates/adapters/tests/png.rs`,
  `crates/adapters/README.md` (ramps)
- Modify: `crates/cli/src/world.rs` (`climate_outcome`, the cache-hit
  notes, the `--field` doc ~49, the test ~551), `crates/cli/README.md`
  (`--field` ~103, notes ~144)

**Interfaces:**

- Consumes: `climate::precipitation`, `precipitation_fields`, the codes
  and `ClimateError` variants (Tasks 3 to 5).
- Produces:
  - `Ramp::precipitation()`. It is a display choice, on a fixed scale in
    kg m⁻² s⁻¹ so that worlds compare. The stops are at 0, 1, 3, 6, 12
    and 25 mm a day, each `/ 86 400`, running from dry tan through green
    to deep blue. `ramp_for` maps the three precipitation codes to it.
  - `climate_outcome` returns `(Vec<(FieldId, Field)>, Vec<String>)`:
    - With a forcing: the temperature fields as today.
    - The precipitation fields when `precipitation` is `Some`. They are
      stored even when the temperature left its range, because the two
      are independent.
    - The note `world.climate.no-water-cycle` when it is `None`.
    - No precipitation note without a zonal profile: the
      `no-zonal-profile` note already says it.
    - The note `world.climate.precipitation-clamped` when the clamped
      count is above 0.
  - On a cache hit, the notes are said again. When the world lacks
    `MEAN`, the existing re-run of `climate_outcome` says them all.
    Otherwise:
    - `no-water-cycle` when the forcing is `Ok` and the world has no
      `PRECIPITATION_MEAN`.
    - `precipitation-clamped` when a stored `PRECIPITATION_WETTEST`
      value equals the range top.

- [ ] **Step 1: Write the failing tests:**
  - In `png.rs`: `precipitation_ramp_runs_dry_to_wet`. The colour at 0
    is the first stop, the colour at 25 mm a day is the last stop, and
    `ramp_for` gives it for all three codes.
  - In the CLI test that lists fields: the three precipitation codes.
  - A tier-1 test of the note logic on a hand-built `World`. Extract the
    hit-path check into a function so it can be tested without a
    generated world.
- [ ] **Step 2:** run `cargo nextest run -p adapters -p cli`; expect FAIL.
- [ ] **Step 3:** implement and update both READMEs.
- [ ] **Step 4:** run the tests; expect PASS. Run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(cli): export the precipitation fields and their notes`.

### Task 7: the tier-3 census, the docs and the Wiki (sonnet)

**Files:**

- Modify: `crates/regression/tests/climate_census.rs`
- Modify: `docs/science/precipitation.md` ("In the app": the map runs;
  "Left to the plan of #798" removed and its last item, the
  energy-flux equator against Donohoe, kept as the departure that points
  to #854), `docs/superpowers/specs/2026-11-28-w3-spatial-climate-design.md`
  (step 5 done), the spec's "Documentation" list
- Wiki: study 44 (`H_m`, `k`, § 10 "Left to the plan")

**Interfaces:**

- Consumes: everything above; `regression::references()`,
  `relief::generate`.

- [ ] **Step 1:** add

  ```rust
  #[ignore = "heavy: generates the 15 km worlds of the reference planets"] fn the_precipitation_census()
  ```

  For each reference planet with a water cycle, at `CELL` (15 km):
  - Assert, for each band and step, that the area mean equals
    `precipitation(b, s)` within 1e-6 relative (absolute 1e-15 when it
    is 0).
  - Assert that every value is ≥ 0 and finite.
  - Print per band the annual land and sea means.
  - Print the global land/sea ratio and the ratio between 40° S and
    40° N (area-weighted annual means), beside Adler et al. 2018's 0.779
    and 0.937 (`Source:` constants: Table 1, 2.25/2.89 and 2.81/3.00).
  - Assert both ratios < 1 when the planet has land and sea (the user's
    criterion B). An ocean world skips the ratios and says so.
  - Print the clamped count.
- [ ] **Step 2:** run

  ```bash
  cargo nextest run -p regression --run-ignored only the_precipitation_census --no-capture
  ```

  and keep the output in `.superpowers/sdd/2026-12-01-w3b-precipitation-map/census.txt`.
  If a ratio is ≥ 1, stop and report: do not tune.
- [ ] **Step 3:** update the docs listed above and run markdownlint and
  `mise run ci` (it includes `docs:check`).
- [ ] **Step 4:** Wiki.
  - Clone `https://github.com/cyboooooorg/map-generator.wiki.git` into
    the scratchpad.
  - Update study 44: `H_m` with the engine's `Γ_m` (the five values),
    `k` refit and its table, and § 10 "Left to the plan" marked as
    settled by PR 2.
  - Commit locally and **do not push**: the main session asks the user
    first.
- [ ] **Step 5:** commit
  `test(regression): census the land and sea rain of the reference worlds`
  and, separately, `docs: record the map's precipitation (W3b, part 2)`.

## After the tasks (main session)

1. `generation-profiler`: world generation at 15 km, main against the
   branch, on the oracle's seeds.
2. The end-of-branch agents in parallel: `branch-reviewer`,
   `test-reviewer`, `science-coherence-checker`, then `issue-auditor`.
   Fix the findings, then run `mise run ci`.
3. `mise run test:heavy`: its output goes in the PR description.
4. The Wiki push (with the user's OK), then a comment on #856 and its
   closure.
5. `pr-shepherd`: `Closes #798`, `Closes #856`, `Refs #854 #855 #821
   #824 #825 #827`. The calibrations (`k` refit) go under their own
   heading.
6. `develop`: warn mapgen1 and mapgen3, rebuild, then the oracle
   (`world-coherence-checker`, seed 15 planet c among them) and the 2:1
   projections of the precipitation fields for the user.

## Addendum after #869 (decided by the user, 2026-12-01)

The tier-3 census failed criterion B on MGS 20230 b (land/sea 1.165
globally, 1.015 at 40° S–40° N). Study #869
(`.superpowers/sdd/2026-12-01-w3b-precipitation-map/study-869-findings.md`)
found no source for a windward rise measured from the sea. The user
chose:

- **Windward rise from a local base, alone.** `h_w = h − base`, where
  `base` is the lowest surface height (sea at 0) within 40 km of the
  cell, the cell included (Daly et al. 2002, Clim. Res. 22, effective
  terrain). There is no smoothing and no 2D/3D gate. The lee shadow
  keeps its 600 km upwind window.
- **Census at equal latitude.** The planet's land mean is divided by
  its sea means at the land's own latitudes, per band, weighted by the
  band's land area; bands without sea are skipped. Assert < 1 globally
  and for the bands whose centre lies within 40° S–40° N. Print beside
  Earth's 0.783 and 0.916 (GPCP v2.3 1991–2020 with the OISST mask,
  derived in Wiki study 44 § 11, issue #869). The raw ratios stay
  printed beside Adler et al.'s 0.779 and 0.937.

Task 7 resumes after Task 8, with its docs and Wiki covering both.

### Task 8: a local windward base and an equal-latitude census (sonnet)

**Files:**

- Modify: `crates/science/src/energy_balance/orography.rs` (+ tests):
  `pub const BASE_RADIUS: Metre = Metre(40e3)`, `Calibration:` Daly et
  al. 2002's effective-terrain minimum "within about 40 km", a radius
  PRISM calls "subjectively chosen" and possibly "not transferable"
  (`docs/science/precipitation.md`, Calibrations).
- Create: `crates/world/src/climate/terrain.rs` (+ tests), with this
  signature:

  ```rust
  pub fn local_rise(grid: &Grid, radius: Metre, surface: &[f32], reach: Metre) -> Vec<f32>
  ```

  It returns `h_k − min(h_j)` over the cells `j` within great-circle
  distance `reach` of `k` (`k` included), found by a walk over
  `neighbours` that stops past `reach`.
- Modify: `crates/world/src/climate/wind.rs`: `Upwind` loses `rise`,
  since only the lee shadow and the crest stay upwind. Modify
  `rain.rs` to take the rise from `local_rise(…, BASE_RADIUS)`.
- Modify: `crates/regression/tests/climate_census.rs` (the uncommitted
  `the_precipitation_census` in the worktree). Make the equal-latitude
  ratios the asserts, and keep the raw ratios printed.

**Tests (tier 1):**

- `a_plateau_gets_no_windward_rise`: a 2000 m plateau much wider than
  the radius. Its interior cells have rise 0, and a cell on its edge
  slope has rise > 0.
- `a_slope_rises_from_its_local_base`: a ramp. A cell's rise equals its
  height minus the lowest height within the radius.
- `the_radius_includes_the_cell`: a radius below the cell spacing gives
  rise 0 everywhere.
- Update the rain tests that relied on the old rise. The windward cell
  of a ridge still gets more than its lee.

Then run `mise run ci`. Run the census once and save it as `census.txt`:

```bash
cargo nextest run -p regression --run-ignored only \
  the_precipitation_census --no-capture
```

If an equal-latitude ratio is ≥ 1, stop and report; do not tune.
Commit:

- `feat(science)!: measure the windward rise from a local base (#869)`
  for the science and world change;
- `test(regression): census the land and sea rain of the reference worlds`
  for the census.
