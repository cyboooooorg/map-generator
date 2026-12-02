# T11 code 2, part 1: the RCE in `science` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give `science` everything the system engine's outer loop
(part 2) needs: fluxes lit by diffuse light, ozone at each layer's
temperature, infrared fluxes at every level, an upper-atmosphere
profile the column and the balance can take, the shortwave on that
profile's levels, and the RCE solver. No engine output changes.

**Architecture:** A new public type `UpperProfile` (the RCE's
temperatures above its tropopause, its excess over the adiabat below,
rule C of the spec's decision 4) is an explicit argument of the column, the
outgoing longwave and the balance; `None` gives today's bits. The
shortwave and the RCE run on the climate column's own grid. The RCE is
a port of study 46's probe (`~/Developer/mg-t11-loop`,
`crates/science/src/radiation/column_rce.rs`, uncommitted) onto main's
API, without its thread-local.

**Tech Stack:** Rust workspace, `cargo nextest`, `mise`.

**Spec:** `docs/superpowers/specs/2026-12-01-t11-rce-loop-design.md`
(read it first, then study 46 on the Wiki, § 2, § 5, § 6, § 9).

## Global Constraints

- Branch `feat/852-rce-science`, worktree `~/Developer/mg-852-rce`.
  Shared machine: `RAYON_NUM_THREADS=4`, nextest `--test-threads 3`,
  one full run at a time.
- No engine output changes in this pull request: `system` passes
  `None` for every new profile argument; no `ENGINE_VERSION` bump. The
  regression crate's pinned values must not move.
- Every number in `science` has a doc comment starting with `Source:`,
  `Calibration:` or `Definition:` (tier-1 guardrail). Numerical choices
  measured by study 46's probes are `Calibration:` and cite
  "Wiki study 46 § 2", "§ 3" or "§ 9"; each also gets a line in the pull
  request description and a calibration section in its page.
- Each tier-1 test under 10 s in the test build; tier 1 as a whole may
  grow by at most 5 s over all of T11 (measured in Task 1, checked in
  Task 8). Over it: stop and ask the user.
- Never widen an existing test window, never adjust a value to pass:
  stop and ask the user.
- `radiation/column.rs` is also edited by mapgen2
  (`feat/798-precipitation-map`: `moist_ascent`, `height_slopes` next to
  `moist_lapse_rate`). Before the first commit that touches
  `column.rs`, message mapgen2 (SendMessage to `mapgen2`); never edit
  `moist_lapse_rate`.
- RFMIP's LBLRTM data stay uncommitted: only cited values.
- Code, comments, docs and commits in English; Conventional Commits,
  each ending with the session's attribution lines.

## Review Focus

1. **A profile from another planet or a stale pass.** The column must
   use the profile only where its grid covers (held at its ends in ln p)
   and the cache must never serve a column built under another profile:
   Task 5's cache-key test.
2. **The root finder crossing the switch.** As the surface temperature
   moves, the switch between adiabat and profile moves; a step in the
   outgoing flux would break `regula_falsi`: Task 5's continuity test.
3. **A cold point too cold to hold the floor** (Titan, the ozone-free
   Earth): the water must be the saturation, not `r_min`: Task 5's
   146.1 K case.
4. **Airless, whole deck, no ozone.** `upper_shortwave` must return no
   heating and the plain budget; the RCE must return `Err(NoAir)`:
   Task 6 and Task 7 edge tests.
5. **Non-convergence.** The RCE must report failure, never return a
   half-converged profile as converged: Task 7's capped test.

---

### Task 1: Baseline tier 1

**Files:** none (results go in the pull request description draft,
`$SCRATCH/852-pr.md`).

- [ ] **Step 1: Measure tier 1 before T11 and today, three runs each**

The budget is "+5 s over all of T11", and #851 (T11's first code pull
request, merged as 806728b0) already ran on main. Measure on
a486d192 (main before #851, the budget's reference) and on 806728b0
(what #851 took), each in a detached worktree in the scratchpad:

```bash
RAYON_NUM_THREADS=4 cargo nextest run --profile tier1 --workspace --test-threads 3
```

three times per commit; record each `Summary [ … s]` wall time and the
five slowest tests. Expected: all pass. What is left for this branch
and part 2 together is a486d192's mean + 5 s − 806728b0's mean.

### Task 2: Diffuse light at the top of `Paths::fluxes`

**Files:**

- Modify: `crates/science/src/radiation/shortwave.rs` (`Adding::add`,
  `Summing`, `Paths::fluxes`, ~870-1135). Keep the
  `expect(dead_code)` attributes (nothing outside the tests reads the
  fluxes yet): Task 6 removes them, and gives `TopLight::Beam` its own
  `cfg_attr(not(test), expect(dead_code))`, since only tests light by
  the beam.
- Modify: `crates/science/src/radiation/shortwave_tests.rs`,
  `crates/science/src/radiation/rfmip_tests.rs` (callers)
- Modify: `docs/science/radiative-transfer.md` ("The direct beam", the
  light at the top, ~620-645; departures ~1256-1261)

**Interfaces:**

- Produces: `pub(crate) enum TopLight { Diffuse, Beam }` and
  `Paths::fluxes(air: &Air, bands: &[(f64, f64)], ground: f64, cloud: f64,
  light: TopLight) -> Fluxes`.
  `Beam` is lit at `air.mu0` as today.

- [ ] **Step 1: Write the failing test** `diffuse_fluxes_close_on_the_budget`
  in `shortwave_tests.rs`: the same set-up as
  `the_fluxes_close_on_the_budget` (Earth's air, haze `(0.0, 1.0)` and
  `(0.05, 0.9)`, cloud `0.0` and the climate's cover times
  `CLOUD_ALBEDO`), with `TopLight::Diffuse`, asserting
  `(f.up[top] - paths.budget(g, cloud).albedo).abs() < 1e-6` and
  `(net(top) - net(0) - budget.air).abs() < 1e-6`, and
  `(f.down[top] - 1.0).abs() < 1e-12`.
- [ ] **Step 2: Run it; expected FAIL** (no `TopLight`).
  `cargo nextest run -p science diffuse_fluxes_close_on_the_budget`
- [ ] **Step 3: Implement.** `Adding::add` takes the light: under
  `Diffuse` the beam at the top is 0 and the diffuse flux going down at
  the top is 1 (`direct[0] = 0.0`, the running `diffuse` starts at 1.0);
  everything else unchanged. Existing callers pass `TopLight::Beam`
  (the closure test on `budget_under_beam`, the RFMIP sites at their own
  μ₀).
- [ ] **Step 4: Run the shortwave and RFMIP tests; expected PASS**, all
  windows unchanged.
  `cargo nextest run -p science shortwave rfmip`
- [ ] **Step 5: Docs.** In `radiative-transfer.md`, "The light at the
  top": the heating is lit by diffuse light too, with the argument of
  the spec's decision 1 (μ₀ dμ₀ over the hemisphere is diffuse light;
  Cronin 2014's 2/3 the best single angle; 1/1.66 = 0.60 inside his
  0.550-0.686, Table 1) and its measured table (beam 12.26 / 13.94 /
  56.76 W/m², diffuse 12.70 / 14.44 / 58.30 above 0.10 bar, 0.22 bar,
  the ground, all-sky; measured on the column of
  `the_fluxes_close_on_the_budget`, whose humidity is the surface law's
  `RELATIVE_HUMIDITY`, hence 58.30 where the page's climate column gives
  58.56). Remove the departure "The albedo and the heating are lit
  differently". Update `Paths::budget`'s and `Fluxes`'s doc comments.
  `mise run md:lint` passes.
- [ ] **Step 6: Commit**
  `feat(science): light the fluxes by diffuse light at the top`

### Task 3: Ozone's cross-sections at eleven temperatures

**Files:**

- Modify: `tools/opacity-table/src/ozone.rs:31-35` (`TEMPERATURES_K`,
  its doc and tests)
- Regenerate: `crates/science/data/ozone.tsv`
- Modify: `crates/science/src/radiation/ozone.rs:175-245`
  (`CrossSections`)
- Modify: `crates/science/data/OPACITY.md` (the reduction keeps eleven
  temperatures), `docs/science/ozone.md` ("The cross-sections")

**Interfaces:**

- Produces: `CrossSections::sigma(&self, band: usize, t_k: f64) ->
  Option<[f64; G]>` (`None` past the table's bands, as `at(t).get(band)`
  today): linear in temperature between the table's temperatures, held
  at the coldest (193 K) and warmest (293 K) outside them. `CrossSections::at`
  stays for exact temperatures (tests and `OZONE_LAYER_K`).

- [ ] **Step 1: Tool.** `TEMPERATURES_K` = the eleven of
  `FILE_TEMPERATURES_K` (193 to 293 K by 10 K), its doc rewritten
  (Source: Serdyuchenko et al. 2014, the file's own temperatures).
  Fetch the raw file with `tools/opacity-table/fetch.sh`, run from
  `tools/opacity-table` (it writes the git-ignored `raw/` and checks the
  SHA-256), then `cargo run -p opacity-table --release -- --ozone`. The rows at
  223 and 233 K must be byte-identical to today's (check with
  `git diff --stat` and a grep of both temperatures' rows).
- [ ] **Step 2: Write the failing tests** in `ozone.rs`'s tests:
  `sigma_is_the_table_at_its_temperatures` (for every table temperature
  and band, `sigma(b, t) == Some(at(t)[b])`),
  `sigma_is_linear_between_temperatures` (at 228 K, each g-point is the
  mean of 223 and 233 K within 1e-15 relative),
  `sigma_is_held_outside_the_table` (150 K gives the 193 K row, 320 K
  the 293 K row), and `the_table_holds_eleven_temperatures`.
- [ ] **Step 3: Run; expected FAIL** (no `sigma`).
- [ ] **Step 4: Implement `sigma`.** Temperatures sorted ascending at
  parse time.
- [ ] **Step 5: Run the science tests; expected PASS**, every albedo
  value unchanged (nothing reads `sigma` yet).
- [ ] **Step 6: Docs**: `ozone.md` and `OPACITY.md` say eleven
  temperatures, linear between them, held outside; the size of
  `ozone.tsv`.
- [ ] **Step 7: Commit**
  `feat(science): keep ozone's cross-sections at eleven temperatures`

### Task 4: Infrared fluxes at every level

**Files:**

- Create: `crates/science/src/radiation/column_sweep.rs` (a submodule
  of `column`, `#[path]` as `column_beyond.rs` is)
- Create: `crates/science/src/radiation/column_sweep_tests.rs`
- Modify: `crates/science/src/radiation/column.rs` (the `mod` line
  only; tell mapgen2 first, Global Constraints)

**Interfaces:**

- Consumes: `Column`, `Column::level`, `spectrum::fast_level`,
  `deepen`, `Depths::above`, `summed_bins`, `planck_spectrum_upto`.
- Produces (the probe's `State`, `Work` and `Fluxes`, renamed):
  - `pub(crate) struct Sweep`: built from a column, it owns a copy of
    its levels, their fast levels, the layers' depths (about 3 MB for 80
    layers), the Planck terms and the cloud screen;
    `Sweep::new(column: &Column) -> Sweep`;
    `Sweep::set_temperature(&mut self, level: usize, t_k: f64)`
    refreshing only that level and the two layers next to it (the RCE
    moves one level at a time), and the screen's temperature when the
    level bounds its layer;
    `Sweep::fluxes(&self, work: &mut SweepWork, out: &mut LevelFluxes)`.
  - `pub(crate) struct LevelFluxes { pub(crate) up: Vec<f64>,
    pub(crate) down: Vec<f64>, pub(crate) outgoing: f64,
    pub(crate) lambda: Vec<f64> }`: W/m², one per level, the ground
    first; `outgoing` at the top of the column (the half-layer above the
    top level included, as `radiate`); `lambda` the diagonal of the
    approximate Λ operator per level, W/m²/K, that the RCE's iteration
    divides by (the probe's `Fluxes::lambda`).
  - `pub(crate) struct SweepWork` (the probe's `Work`), `SweepWork::new()`.

- [ ] **Step 1: Write the failing tests** in `column_sweep_tests.rs`:
  - `the_sweep_sends_out_what_radiate_does`: on the clear-sky Earth
    column of `column_tests.rs`'s CERES test, `outgoing` within 3e-4
    W/m² of the sum of `radiate` (study 46 § 2, on an older main:
    261.2301 against 261.2304; only the difference is asserted).
  - `the_cloudy_sweep_sends_out_what_radiate_does`: the same air on
    `Profile::CLIMATE` (its cloud screen, weight about 0.58 at 288 K):
    `outgoing` within 3e-4 W/m² of `radiate`'s sum. Study 46 § 9's probe,
    which started the screen at its layer's top, missed by 0.11 W/m²:
    place it as `radiate` does (`column.rs` ~1657-1760, `above_c +
    seen_c B_c` inside the layer). If 3e-4 cannot be reached, stop and
    ask the user.
  - `the_cloud_screen_takes_what_it_absorbs`: on that cloudy column,
    above the screen the downward flux equals the clear sweep's and
    below it the upward flux equals the clear sweep's (Definition: a
    thin screen changes only the light leaving it).
  - `three_key_gases_match_every_gas_expanded`: the clear column, every
    level's net flux within 3e-4 W/m² of the sweep with every gas
    expanded (a test-only setting of the key-gas count).
  - `an_isothermal_column_over_its_own_ground_carries_no_net_flux`: a
    column at 250 K throughout (a `Column` built by hand over Earth's
    levels, the tests being inside `column`'s module tree), the ground
    its lowest level: `|up - down|` at every level under 1e-6 of σT⁴
    (Definition: no net flux in equilibrium).
  - `setting_a_temperature_is_rebuilding`: on the cloudy column, a
    sweep whose level 10 and the screen's layer are moved by 5 K through
    `set_temperature` gives the same fluxes, bit for bit, as a sweep
    built new on the moved column.
- [ ] **Step 2: Run; expected FAIL** (no module).
- [ ] **Step 3: Implement**, porting the probe's `State`, `Work` and
  `fluxes` (`mg-t11-loop/crates/science/src/radiation/column_rce.rs`
  :128-460, with its cloud both ways, study 46 § 9) onto main's
  pieces. Above the screen the upward light is `(1 − w) clear + w
  cloudy`, the cloudy share starting at the screen as a black body at
  its temperature; below it the downward light likewise; `w` is
  `Cloud::weight`. Constants, each `Calibration:` (Wiki
  study 46 § 2, measured on Earth's air against every gas expanded):
  `KEY_GASES = 3`, `KEY_DEPTH = 1e-2` (slant depth over which a gas is
  a key gas), `WEAK_DEPTH = 1e-6` (over which a weaker gas is kept as a
  layer-mean overlap). Diffusivity is `spectrum::DIFFUSIVITY`.
- [ ] **Step 4: Run; expected PASS**, each test under 10 s in the test
  build (nextest prints the time).
- [ ] **Step 5: Commit**
  `feat(science): sweep the infrared fluxes at every level`

### Task 5: The upper profile in the column and the balance

**Files:**

- Create: `crates/science/src/radiation/upper.rs` (`UpperProfile`)
- Modify: `crates/science/src/radiation/column.rs` (`with_column`
  :1034-1310, `levels` :1009, `Levels` :992, `outgoing_longwave` :867,
  `ColumnKey`)
- Modify: `crates/science/src/balance.rs` (`surface_temperature` :286,
  `surface_root` :311, the call at :524)
- Modify: callers in `crates/system/src/planet/climate/` (`settle.rs`
  :400, `carbon.rs` :82, :126, :178, `body.rs` :597, `wet.rs` :75,
  :234): pass `None`
- Test: `crates/science/src/radiation/upper_tests.rs`,
  `column_tests.rs`

**Interfaces:**

- Produces:
  - `pub struct UpperProfile` (private fields: the levels' pressures,
    bar, and temperatures, K, from the tropopause up; the pressures
    below it and the excess over the adiabat there, K, zero where
    convective; the cold point) with
    `UpperProfile::new(pressure_bar: Vec<f64>, temperature_k: Vec<f64>,
    adiabat_k: Vec<f64>) -> Option<UpperProfile>` over every level from
    the ground up (`None` unless the pressures strictly decrease, the
    lengths agree and every temperature is finite and positive). The
    tropopause is the lowest level from which every level up is warmer
    than the adiabat by more than `RADIATIVE_MARGIN_K` (1e-6 K,
    `Definition:` the numerical margin of "on the adiabat", the probe's);
    none radiative: the tropopause is the top. The excess below is
    `max(T − adiabat, 0)`. The cold point is the coldest level from the
    tropopause up. Accessors: `at(&self, p_bar) -> f64` (above the
    tropopause, linear in ln p, held at the ends), `excess_at(&self,
    p_bar) -> f64` (below it, linear in ln p, zero outside),
    `tropopause() -> (Bar, Kelvin)`, `cold_point() -> (Bar, Kelvin)`,
    `fingerprint(&self) -> u64` (a hash of the bits of every vector,
    deterministic, no randomness).
  - `outgoing_longwave(gases, ozone, surface, skin, gravity, profile, upper:
    Option<&UpperProfile>, cache) -> WattPerSquareMetre`
  - `surface_temperature(starlight, gases, ozone, heat, emissivity, gravity,
    solver, ceiling, upper: Option<&UpperProfile>, cache) -> Kelvin`
  - `pub fn skin_profile(gases, surface: Kelvin, skin: Kelvin, gravity,
    profile: Profile) -> Option<UpperProfile>`: today's column
    and its adiabat through `UpperProfile::new` (the skin hold
    is warmer than the adiabat above where the column reaches the skin,
    so the tropopause falls there), the profile part 2's first pass
    lights and starts from; `None` without air or where the column
    never reaches the skin.
  - `with_column` becomes `pub(crate)` (Task 7's module calls it).
  - `pub(crate) fn levels_under(gases, surface_k, gravity_m_s2, ozone, profile,
    upper: &UpperProfile) -> Option<Levels>`;
    `Levels` gains `pub(crate) real_temperatures: bool` (`false` from
    `levels`, `true` from `levels_under`).

- [ ] **Step 0: Message mapgen2** that `with_column` is being edited
  (not `moist_lapse_rate`).
- [ ] **Step 1: Write the failing tests:**
  - No new test pins today's output (CLAUDE.md: pinning the code's
    output belongs to tier 2): `None` giving today's bits is checked by
    every existing tier-1 test passing unchanged and by tier 2's pinned
    reference planets (Step 4).
  - `the_tropopause_is_the_base_of_the_top_radiative_run`: a constructed
    profile convective to 0.8 bar, radiative from 0.8 to 0.7 (a pocket
    of 2 K), convective to 0.25, radiative above: the tropopause is at
    0.25 bar and `excess_at(0.75)` is 2 K, `excess_at(0.5)` 0.
  - `the_pocket_moves_with_the_surface`: Earth's air, that profile: at
    surfaces 288 and 290 K, the column at 0.75 bar is each surface's
    adiabat there plus 2 K, and above the switch it is `at(p)`.
  - `the_column_switches_where_the_adiabat_meets_the_profile`: with a
    surface warmer than the profile's own, the switch is the first level
    at or above the tropopause where adiabat plus excess is no warmer
    than the profile; with a colder one, at the tropopause.
  - `the_outgoing_flux_has_no_step_across_the_switch`: the same
    profile, surface 280 to 296 K by 0.01 K: the largest change of the
    outgoing flux between neighbours is under 3 times the median change.
  - `the_cold_trap_keeps_manabe_and_wetheralds_floor`: Earth's air, a
    profile with its cold point at 206.4 K, 0.0982 bar: the water above
    is `3e-6 × M_dry / M_H2O` as a volume share (4.82 ppmv; Source:
    Manabe & Wetherald 1967 eq. 3), under the saturation there (42.9
    ppmv in study 46 § 5).
  - `a_cold_point_too_cold_for_the_floor_holds_its_saturation`: a
    cold point at 146.1 K, 0.0044 bar: the water above is the
    saturation over ice there (`vapour_saturation_bar(146.1) / 0.0044`,
    under 0.005 ppmv).
  - `a_column_under_another_profile_is_not_remembered`: two profiles
    differing in one temperature give two different outgoing fluxes
    through the same `ColumnCache`.
- [ ] **Step 2: Run; expected FAIL** (no `UpperProfile`).
- [ ] **Step 3: Implement.** In `with_column`, with `upper` some: the
  adiabat as today (no skin hold), each level's temperature the
  adiabat's plus `upper.excess_at(p)` (the adiabat itself climbs
  untouched; the humidity law reads the level's temperature), until
  the switch (the rule above; the probe's `with_column_rce` and its
  `t_lvl` in the diff of `mg-t11-loop`'s `column.rs`), then
  `upper.at(p)` to the top; the water at each level above the switch
  is `min(saturation at the level, max(humidity law, r_min))`, the
  running minimum kept up the column, so that above the cold point it is
  the spec's rule; CO₂ and N₂ capped by their saturation as today.
  `R_MIN_MASS_SHARE = 3e-6` with `Source: Manabe & Wetherald (1967), eq. 3`.
  `ColumnKey` grows by one entry, `upper.map_or(0, fingerprint)`.
- [ ] **Step 4: Run all of tier 1 for `science` and `system`; expected
  PASS** and the regression crate's tier 2 unchanged
  (`cargo nextest run --profile tier2 --workspace`).
- [ ] **Step 5: Commit** `feat(science): let the column take an upper profile`

### Task 6: The shortwave on the profile's levels

**Files:**

- Modify: `crates/science/src/radiation/shortwave.rs` (`Points::ozone`
  :1236; the remaining `expect(dead_code)`)
- Modify: `crates/science/src/radiation/albedo.rs` (new function beside
  `shortwave_budget` :236; the deck and cloud logic shared)
- Test: `crates/science/src/radiation/albedo_tests.rs`,
  `shortwave_tests.rs` (the `Points::ozone` test)

**Interfaces:**

- Consumes: Task 2's `TopLight::Diffuse`, Task 3's `sigma`, Task 5's
  `levels_under`, `UpperProfile`.
- Produces:
  `pub fn upper_shortwave(gases, ozone, surface, gravity, star, metallicity,
  underneath, upper: &UpperProfile) -> UpperLight`,
  `pub struct UpperLight { pub budget: ShortwaveBudget, pub pressure_bar:
  Vec<f64>, pub absorbed: Vec<f64> }`
  where `absorbed[i]` is the share of the star's light absorbed between
  interfaces `i` and `i + 1` (ground first, as `Fluxes`), and `budget`
  is read off the same fluxes (albedo `up[top]`, air `net(top) − net(0)`,
  the deck applied as `shortwave_budget` applies it). No cache (one
  call per pass).

- [ ] **Step 1: Write the failing tests:**
  - `the_upper_light_closes_on_its_budget`: Earth, a profile at 220 K
    above a tropopause at 0.25 bar: `absorbed.sum()` equals
    `budget.absorbed_by_air` within 1e-9.
  - `ozone_at_223_k_everywhere_is_todays_ozone`: `Points::ozone` with
    every piece at 223 K gives bit-identical depths to the fixed path.
  - `a_warmer_stratosphere_takes_more_huggins_light`: the same
    profile at 233 K above the tropopause has a larger
    `budget.absorbed_by_air` than at 223 K
    (Serdyuchenko et al. 2014: the Huggins band rises with temperature;
    the albedo's study measured +0.33 % at 233 K).
  - `a_whole_deck_takes_no_light_in_the_air` and
    `an_airless_body_has_no_upper_light`: no heating, the plain budget.
- [ ] **Step 2: Run; expected FAIL.**
- [ ] **Step 3: Implement.** `Points::ozone(band, columns, temperatures:
      Option<&[f64]>)`:
  `None` → `OZONE_LAYER_K` as today; `Some` → each piece's
  `sigma(band, t)` at the mean of its two levels' temperatures (the top
  piece its lower level's). `Paths::through`/`fluxes` pass `Some` only
  when `Levels::real_temperatures`. `upper_shortwave` builds the `Air`
  as `ShortwaveCache::paths` does (haze, Rayleigh,
  `INSOLATION_WEIGHTED_COS`), on `levels_under(.., Profile::CLEAR, upper)`
  (the climate's grid; `Profile::CLIMATE`'s cloudy sky would put an
  infrared cloud in the column, while the shortwave's clouds come from
  `underneath`), and calls `Paths::fluxes(.., TopLight::Diffuse)`.
- [ ] **Step 4: Run science tier 1; expected PASS**, every existing
  albedo value unchanged.
- [ ] **Step 5: Measure** one `upper_shortwave` on Earth in the test
  and release builds (print in the test); record it for the PR (the
  spec's "about 7 ms per pass" was on the coarser albedo grid).
- [ ] **Step 6: Commit** `feat(science): light the upper profile's levels`

### Task 7: The RCE

**Files:**

- Create: `crates/science/src/radiation/rce.rs`, `rce_tests.rs`
- Modify: `crates/science/src/radiation/mod.rs` (`pub mod rce;`)

**Interfaces:**

- Consumes: Task 4's `Sweep`, `SweepWork`, `LevelFluxes`; Task 5's `UpperProfile`,
  `with_column`, `skin_profile`; Task 6's `UpperLight`.
- Produces:
  `pub fn solve_rce(gases: &PartialPressures, ozone: DobsonUnit, surface:
  Kelvin, skin: Kelvin, gravity: MetrePerSecondSquared, heating: &Heating,
  previous: Option<&UpperProfile>) -> Result<UpperProfile, RceFailure>`
  on `Profile::CLIMATE` (the climate's cloudy column, the screen in the
  infrared as Task 4 has it), its floor the adiabat continued without
  skin, starting from `previous` where it covers and from the skin
  column elsewhere, the result built by `UpperProfile::new` from every
  level's temperature and adiabat;
  behind it `pub(crate) fn solve_rce_with(.., profile: Profile,
  max_iterations: usize) -> Result<(UpperProfile, usize), RceFailure>`
  (the iterations it took), which `solve_rce` calls with
  `Profile::CLIMATE` and `MAX_ITERATIONS` and the tests call to cap
  the iterations, count them, or take the clear sky;
  `pub struct Heating { pub pressure_bar: Vec<f64>, pub absorbed_w_m2: Vec<f64>
  }`
  (per layer, ground first: the caller sums `UpperLight::absorbed` times
  each star's absorbed flux), laid onto the column's layers by pressure,
  conserving each layer's total (the fluxes' interfaces add the cloud
  tops to the column's levels, so the grids differ by those);
  `pub enum RceFailure { NoAir, NotConverged { iterations: usize, residual_w_m2:
  f64 } }`.

- [ ] **Step 1: Write the failing tests** (constructed columns, each
  under 10 s in the test build; the first three and the cloudy half
  of the fourth share one solve through a `std::sync::OnceLock`, to
  spend tier 1's time once):
  - `the_converged_profile_balances_its_heating`: Earth's air at 288 K,
    300 DU, the skin of a 255 K body (`skin_temperature`), heating
    from `upper_shortwave` under the Sun on `skin_profile`'s column
    (part 2's first pass), `absorbed` times `EARTH_Q` (340.25 W/m²),
    the ground's albedo `EARTH_GROUND_ALBEDO`, the cover the climate's
    law gives: at every
    level above the tropopause, the infrared flux divergence
    plus the heating is under `TOLERANCE_SHARE` (1e-4) times the
    outgoing flux (Definition of radiative equilibrium).
  - `no_level_is_colder_than_the_adiabat`: same run, every level at or
    above the adiabat continued from 288 K (Manabe & Wetherald 1967's
    convective adjustment).
  - `earths_stratopause_is_the_standard_atmospheres` (renamed
    `earths_stratopause_is_rfmips_global_mean` on 2026-12-02, its target
    RFMIP's global mean, 262.18 K, window 5 K; see the spec's
    "Amendments"): same run, the
    temperature at 1 hPa within 5 K of 270.6 K (Source: U.S. Standard
    Atmosphere, AFGL `afglus`, Anderson et al. 1986; Calibration of the
    window: study 46 § 4 measured 270.65 K, the lower stratosphere 5 to
    10 K cold, so 5 K is the study's own departure there; with the
    cloud, § 9 measured 273.4 K). The study's probe lit its heating by
    the beam and the code by diffuse light (+3.6 % above 0.22 bar,
    Task 2): if the test fails, stop and ask the user, never widen it.
  - `a_cloud_warms_the_air_under_it`: the same Earth with its cloud
    screen and under a clear sky (`solve_rce_with(.., Profile::CLEAR,
    ..)`): some level under the screen has a positive `excess_at` with
    the screen and none without (study 46 § 9, Manabe & Wetherald
    1967's black clouds).
  - `a_warm_start_takes_fewer_iterations`: through `solve_rce_with`,
    solving again from the result takes fewer iterations than from the
    skin.
  - `a_capped_solve_says_it_did_not_converge`: with the iteration cap
    set to 2 (test-only argument), `Err(NotConverged { .. })`.
  - `no_air_no_profile`: `Err(NoAir)`.
- [ ] **Step 2: Run; expected FAIL.**
- [ ] **Step 3: Implement**, porting `run_anderson`, `gains`,
  `solve_dense` and `solve` from the probe (`column_rce.rs` :420-800,
  read there), with the heating as an argument (no `Star`, no
  `shortwave_layers`) and no thread-local. Constants, each
  `Calibration:` citing Wiki study 46 § 2: `ANDERSON_DEPTH = 3`,
  `STEP_CAP_K = 15.0`, `TOLERANCE_SHARE = 1e-4`, `MAX_ITERATIONS = 60`
  (the probe's `run_anderson(.., 15.0, 60, ..)` call). The iteration
  uses `Sweep` and `LevelFluxes::lambda` from Task 4.
- [ ] **Step 4: Run; expected PASS**, each under 10 s.
- [ ] **Step 5: Commit**
  `feat(science): solve the upper atmosphere's radiative equilibrium`

### Task 8: Pages, budget, CI

**Files:**

- Modify: `docs/science/radiative-transfer.md` (a section on the RCE:
  method, the cold trap's water, calibrations of Tasks 4 and 7 with
  "searched and not found"; the cloud screen in the infrared and rule
  C, study 46 § 9; the departures of study 46 § 7 and the lower
  stratosphere 13.8 K under the U.S. Standard at 0.1 bar with the
  cloud, § 9)
- Modify: the page that tells the cold trap's water (find it:
  `grep -rln 'cold trap' docs/science`)

- [ ] **Step 1: Write the pages**; every new constant's page link
  resolves; `mise run docs:check` and `mise run md:lint` pass.
- [ ] **Step 2: Measure tier 1** as in Task 1, three runs. Expected:
  under the baseline + 5 s. Over: stop, report the slowest new tests
  to the user.
- [ ] **Step 3: Run `mise run ci`.** Expected: everything passes, tier 2
  unchanged.
- [ ] **Step 4: Commit**
  `docs(science): tell the upper atmosphere's equilibrium`

Then the end-of-branch agents (CLAUDE.md, "Branches and pull
requests"): `branch-reviewer`, `test-reviewer`,
`science-coherence-checker`, then `issue-auditor`; the PR text carries
`Refs #852` (part 2 closes it), the calibration lines, Task 1 and
Task 8's tier-1 times, Task 6's cost.
