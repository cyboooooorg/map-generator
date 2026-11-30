# W3b PR 1: the zonal water cycle in the engine, implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the system engine computes the evaporation `E` and `P − E` per
latitude band and season step from the seasonal energy balance's own
transport, and the Hadley edge `Φ_w`; the timeline publishes them.

**Architecture:** `science::energy_balance::seasonal` returns, next to
the band temperatures, the zonal mean temperature and the transport at
the 37 band edges (from the Legendre modes) and the absorbed sunlight per
band. A new law, `science::energy_balance::water`, partitions that
transport (study 44). `system` wires it in `zonal_of`, records it, and
`timeline::ZonalClimate` gains `water: Option<Traced<ZonalWater>>`.

**Tech Stack:** Rust workspace, cargo-nextest tiers, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-11-30-w3b-precipitation-design.md`
(read with `docs/science/precipitation.md` "In the app" and the Wiki
study [44](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation)
§ 1-4, the formulas' source). PR 2 (the map) gets its own plan once
this contract is merged.

## Global Constraints

- Branch `feat/798-water-cycle`, worktree `~/Developer/mg-798`; never
  write to `~/Developer/cyboooooorg/map-generator`.
- `system::ENGINE_VERSION` becomes `EngineVersion(11)` (9 and 10 are
  mapgen1's #851 and #852; whoever merges last renumbers the history).
- Every number in `science` carries a doc comment starting `Source:`,
  `Calibration:` or `Definition:`; the calibrated ones are listed under
  their own heading in the PR description.
- No world or system generated outside tier 3; tier 2 asserts on the
  shared references only.
- The domain emits codes, never text; one code path per value: `P` is
  formed in one accessor, `F` only from the seasonal modes.
- Units: mass fluxes in `KilogramPerSquareMetreSecond` (new unit);
  1 kg m⁻² s⁻¹ = 86 400 mm a day (`Definition:`).
- Study 44 values used verbatim: RH 0.8; `h_T = 1.06 h(x₀)`;
  `σ_x = 0.6 sin Φ_w`; `Φ_w = 30° (p_s/p_E)^−0.13 (ε/ε_E)^0.14
  (Ω/Ω_E)^−0.44 (P_orb/P_orb,E)^0.13`, inputs clamped to `Ω/Ω_E` ∈
  [1/16, 1], `p_s/p_E` ∈ [0.5, 30], `ε` ∈ [10°, 90°], `P_orb` ∈ [45, 1440]
  days (1/8 to 4 × 360), `Φ_w` capped at 90°; `η = 1/(1 + β₀)`,
  `β₀ = c_p / (α L q*)`, `α = L/(R_v T²)`, `q* = μ e_s / (p_s − (1 − μ) e_s)`.
- Run `mise run ci` before every commit that ends a task.

## Review Focus

1. A band or step where `e_s ≥ p_s` inside a planet that otherwise runs
   (a hot summer band): `E = 0` there, no NaN; the step's `E − P` still
   sums to 0 (Task 3 test `boiling_band_evaporates_nothing`).
2. The energy-flux equator at a pole (high obliquity, summer pole
   warmest): `w` is half a Gaussian from that pole, `g_ms > 0`
   (Task 3 test `polar_flux_equator_keeps_positive_stability`).
3. A frozen sea (snowball, `T̄` under 273.16 K everywhere): the ice
   curve is used, `E` is small and finite, `P ≥ 0` (Task 3 test
   `snowball_runs_on_the_ice_curve`).
4. A planet with air and no water sea, or no air: `water` is `None`,
   nothing is recorded (Task 5 test `no_water_sea_has_no_water_cycle`).
5. Deserialising a `ZonalWater` with 35 rows or a NaN: rejected with a
   `ContractError` code, as `SeasonalProfile` is (Task 4 tests).

---

### Task 1: the transport and the sunlight at the band edges

**Files:**

- Modify: `crates/science/src/units.rs` (new unit)
- Modify: `crates/science/src/energy_balance/insolation.rs` (one helper)
- Modify: `crates/science/src/energy_balance/seasonal.rs:139-210`
- Test: `crates/science/src/energy_balance/seasonal_tests.rs`
- Modify: `docs/science/energy-balance-climate.md` ("The seasons": the
  edge transport, one paragraph)

**Interfaces:**

- Produces:
  - `unit!(KilogramPerSquareMetreSecond, "kg m-2 s-1")` in `units.rs`.
  - `pub fn legendre_slope(n: usize, x: f64) -> f64` in `insolation.rs`:
    `(1 − x²) P′ₙ(x) = n (Pₙ₋₁(x) − x Pₙ(x))` (0 for `n = 0`), a
    `Definition:` (the Legendre identity), finite at the poles.
  - `Profile` gains:

    ```rust
    /// `T̄ = f_L T_L + f_W T_W` at the ZONAL_BANDS + 1 band edges, south to north.
    pub edge_mean: Vec<[Kelvin; SEASON_STEPS]>,
    /// The poleward transport over 2πa², `−D (1 − x²) ∂T̄/∂x`, W m⁻², at the edges.
    pub edge_flux: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    /// The absorbed sunlight `Σ fluxes · distance_factor · daily_insolation · a(x)`,
    /// band mean, step mean, W m⁻².
    pub absorbed: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    ```

  - `pub const ZONAL_EDGES: usize = ZONAL_BANDS + 1;` (`Definition:`).

- [ ] **Step 1: Write the failing tests** in `seasonal_tests.rs`, on the
  file's Earth inputs (`earth_annual(0.0)`, `EARTH_TILT`, `OCEAN`):
  - `the_edge_flux_vanishes_at_the_poles`: `edge_flux[0][i]` and
    `edge_flux[36][i]` are 0 within 1e-12 W m⁻² for every step.
  - `the_edge_flux_is_the_diffusion_of_the_modes`: for every band and
    step, `(edge_flux[b+1] − edge_flux[b]) / h` equals the band mean of
    the diffusion term `−D Σ n(n+1) T̄ₙ Pₙ` (`legendre_integral`, the same
    step-mean modes) within 1e-9 relative: the divergence of the edge
    flux is the model's own transport term.
  - `the_edge_mean_brackets_the_band_means`: each interior `edge_mean`
    lies between its two neighbouring band means of `T̄` (or within 1e-6 K
    of one of them).
  - `absorbed_sunlight_is_the_forcing_s_mean`: the area mean of
    `absorbed` over bands and steps equals `Σ fluxes × ⟨Ĥ a⟩` computed with
    `AnnualInsolation::at` and the co-albedos, within 1e-6 relative; a
    band in polar night at a solstice step has `absorbed` 0.
  - `legendre_slope_is_the_identity`: against a centred difference of
    `legendre` times `1 − x²` at x = −0.9, 0, 0.37, 0.95, n = 0..6,
    within 1e-8; exactly 0 at x = ±1.

- [ ] **Step 2: Run them, expect FAIL** (missing fields):
  `cargo nextest run -p science energy_balance::seasonal`.

- [ ] **Step 3: Implement.** In `seasonal()`, after `solve`, form the
  zonal mean modes per internal step `(1 − f_W) land + f_W sea` with
  `f_W = ocean`; at each edge `x_e = −1 + e h` evaluate
  `Σ c_n Pₙ(x_e)` (`edge_mean`) and `−annual.d · Σ c_n legendre_slope(n, x_e)`
  (`edge_flux`), averaged over the `per` internal steps of each season
  step as `land`/`sea` are. `absorbed`: per internal step the band
  integral of `light · daily_insolation · co_albedo` with `integrate`
  (the same integrand and breaks as `solve`'s forcing, not its
  projection: the projection rings in polar night), divided by `h`,
  averaged per season step. Expose the co-albedo closure and the
  breaks from `solve` through a small private helper rather than
  duplicating them.

- [ ] **Step 4: Run the tests, expect PASS**, then `mise run ci`. Check
  that the time of `the_seasonal_solve_runs_once_per_planet`'s file and
  of tier 1 stays in budget (the edges add 37 × 7 evaluations per
  internal step).

- [ ] **Step 5: Commit** `feat(science): give the seasonal profile its
  transport at the band edges`.

### Task 2: the moist lapse rate, public

**Files:**

- Modify: `crates/science/src/radiation/column.rs:586-625`
- Test: `crates/science/src/radiation/column_tests.rs`

**Interfaces:**

- Produces: `pub fn moist_lapse_rate(air: &PartialPressures, temperature:
  Kelvin, pressure: Bar, gravity: MetrePerSecondSquared) -> f64`, K m⁻¹,
  the saturated pseudo-adiabat `d T / d ln p` of `water_lapse` turned into
  height by hydrostatics (`dz = −(R T / (M̄ g)) d ln p`, `M̄` the dry air's
  molar mass): a wrapper on the private `water_lapse` with
  `Condensate::at(T)`, one code path. Used by PR 2 for `H_m(T_c)`.

- [ ] **Step 1: Failing test** `moist_lapse_matches_study_44`: Earth's
  dry air (N₂ 0.78, O₂ 0.21, Ar 0.0093 bar), 1.01325 bar,
  9.80665 m s⁻²: 5.92, 5.69, 5.35, 4.82, 3.83 K km⁻¹ at 273, 280, 283,
  288, 300 K, each within 0.005 K km⁻¹ (the page's rounding; `Source:`
  the page's "Map" step 4 derived values, study 44 § 5).
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement** in `column.rs`, doc comment citing the
  pseudo-adiabat already documented there.
- [ ] **Step 4: Run, expect PASS.** If a value misses by more than the
  rounding, stop and report: do not adjust the test.
- [ ] **Step 5: Commit** `feat(science): expose the moist lapse rate`.

### Task 3: the water cycle law

**Files:**

- Create: `crates/science/src/energy_balance/water.rs`
- Create: `crates/science/src/energy_balance/water_tests.rs`
- Modify: `crates/science/src/energy_balance/mod.rs` (`pub mod water;`)
- Modify: `crates/science/src/water.rs` only if `Condensate`,
  `vapour_saturation_bar_over`, `vapour_latent_j_mol_over` need
  `pub(crate)` re-export paths (they are `pub(crate)` already).

**Interfaces:**

- Consumes: `Profile { land, sea, edge_mean, edge_flux, absorbed }`
  (Task 1), `PartialPressures`, `H2O_MOLAR_MASS`, `MOLAR_GAS_CONSTANT`.
- Produces:

  ```rust
  /// Calibration: the share of the absorbed sunlight available to
  /// evaporate, refit in the model that runs (Step 6).
  pub const AVAILABLE_SHARE: Fraction;
  /// Source: Siler, Roe & Armour 2018, the model's relative humidity.
  pub const RELATIVE_HUMIDITY: f64 = 0.8;
  /// Calibration: Siler, Roe & Armour 2018's h_T = 1.06 h.
  pub const HADLEY_TOP: f64 = 1.06;
  /// Calibration: Earth's Hadley edge, 30°, the anchor of the width law.
  pub const EARTH_HADLEY_EDGE: Radian;
  /// Definition: σ_x = 0.6 sin Φ_w keeps Siler's 0.3 at 30°.
  pub const WIDTH_PER_SINE: f64 = 0.6;
  // Source: Guendelman & Kaspi 2019 Eq. 21 exponents and tested ranges.

  pub struct HadleyEdge { pub latitude: Radian, pub clamped: [bool; 4], pub capped: bool }
  pub fn hadley_edge(pressure: Bar, obliquity: Radian, rotation: Second, year: Second) -> HadleyEdge;

  /// η, None where e_s ≥ p_s (no surface liquid).
  pub fn evaporation_share(t: Kelvin, pressure: Pascal, air: &PartialPressures) -> Option<f64>;

  pub struct WaterInputs<'a> {
      pub profile: &'a Profile,
      pub ocean: Fraction,
      pub air: &'a PartialPressures,   // dry gases, bar
      pub pressure: Pascal,
      pub share: f64,                  // AVAILABLE_SHARE in the engine
      pub surface_light: Fraction,     // 1 − bond − absorbed_by_air
      pub insolation: WattPerSquareMetre, // annual.q, the cap's mean flux
      pub hadley: Radian,              // Φ_w
  }

  pub struct Water {
      pub evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>, // after cap and clamp
      pub net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,         // P − E
      pub flux_equator: [f64; SEASON_STEPS],  // x₀, band centre of argmax T̄
      pub share: Vec<[f64; SEASON_STEPS]>,    // η (0 where none), for the trace
      pub available: Vec<[WattPerSquareMetre; SEASON_STEPS]>, // A
      pub capped: bool,
      pub clamped: usize,                     // band-steps where P was raised to 0
  }

  pub fn water_cycle(inputs: &WaterInputs) -> Water;
  ```

  `net` is `P − E`. `Water` has no precipitation accessor: `P = E + net`
  is formed only by `ZonalWater::precipitation` (Task 4).

- [ ] **Step 1: Failing tests** in `water_tests.rs` (each expected value
  copied with its `Source:` line from the page or study 44):
  - `eta_matches_siler`: `evaporation_share(288 K, 100 000 Pa, Earth
    dry air)` = 0.626 ± 0.0005, and 0.623 ± 0.0005 at 101 325 Pa; at
    288 K: 0.771, 0.455, 0.143 at 0.5, 2, 10 bar (± 0.0005).
  - `eta_slope_inside_ogorman`: `d ln η / dT` at fixed `A`: 2.9 % K⁻¹ at
    280 K and 2.1 % K⁻¹ at 288 K (± 0.05 %), both inside 1.4 to 3.4.
  - `no_eta_past_boiling`: `None` at 400 K and 1 bar.
  - `hadley_edge_cases`: the page's table — Earth 30.0°, Ω/4 55.2°,
    Ω/16 capped at 90° with `capped`, 2Ω 30.0° with the rotation
    clamped, 10 bar 22.3°, Mars-like 36.5°, Venus-like 54.4° (± 0.05°);
    `σ_x` 0.300, 0.493, 0.600, 0.300, 0.227, 0.357, 0.488 (± 0.0005).
  - `earth_check_table`: a `Profile` built by hand from Earth's observed
    annual profile `T̄ = 288 − 28.0 P₂ − 3.5 P₄` (same at every step,
    land = sea), its `edge_flux` analytic with `D_E = 0.494`, `absorbed`
    from `AnnualInsolation::new(23.44°)` with the free and ice
    co-albedos of `earth_annual` and the edge at `x_s = 0.893`, every
    step equal; 1 atm, `σ_x = 0.3`; `share` chosen so the global annual
    `L⟨E⟩` is 122.1 W m⁻² × ⟨absorbed⟩ / ⟨absorbed⟩ (i.e. `A_E` =
    122.1); `surface_light` 1 (no cap). Assert, in mm a day, the nine
    rows of the page's "Earth check" table (`E`, `E − P`, `P`) within
    0.005, global `L⟨E⟩` = 80.00 ± 0.005 W m⁻², area mean of `net` 0
    within 1e-12, the sign changes of `E − P` at the band edges nearest
    9.6° and 37.7°, `clamped` = 0. If rows miss by more than the
    rounding because of a convention the study's script used (a
    constant `L`, for one), stop and report before changing anything.
  - `net_conserves_every_step`: on the Earth inputs with a seasonal
    profile from `seasonal()` (Task 1), the area mean of `net` is 0
    within 1e-12 of `⟨E⟩` at every step, and `E + net ≥ 0` everywhere.
  - `cap_scales_evaporation`: same inputs with `surface_light` 0.1:
    `capped`, global `L⟨E⟩` = 0.1 × `insolation`, `net` unchanged.
  - Review Focus 1 `boiling_band_evaporates_nothing`: one hand-built hot
    band (`e_s ≥ p_s` there): its `E` is 0, no NaN anywhere,
    conservation holds.
  - Review Focus 2 `polar_flux_equator_keeps_positive_stability`: a step
    whose warmest band is the northernmost: `flux_equator` is its
    centre, every `h_T − h > 0`, outputs finite.
  - Review Focus 3 `snowball_runs_on_the_ice_curve`: `T̄` = 240 K
    everywhere minus a small P₂: finite `E > 0`, `P ≥ 0`.

- [ ] **Step 2: Run, expect FAIL** (`cargo nextest run -p science
  energy_balance::water`).

- [ ] **Step 3: Implement `water.rs`.** Per step: band `T̄` from
  `land`/`sea`/`ocean`; `x₀` the centre of the warmest band; per edge,
  `q*`, `dq*/dT` (analytic from Clausius–Clapeyron, `α q*` times the
  `p_s` correction of the mixing-ratio form), `h = c_p T + L RH q*`,
  `dh/dT = c_p + L RH dq*/dT`, `w = exp(−(x − x₀)²/σ_x²)`,
  `h_T = 1.06 h(x₀)` (at the warmest band's `T̄`); the water mass flux

  ```text
  F_m(x) = (1 − w) F RH (dq*/dT) / (dh/dT)  −  w F RH q* / (h_T − h)
  E − P (band b) = (F_m(x_{b+1}) − F_m(x_b)) / h,   h = 2/36
  ```

  (study 44's `F_q / L`, `L` cancelling edge by edge, so mass is
  conserved exactly). An edge where `e_s ≥ p_s` has `F_m = 0`. Per
  band: `A = share × absorbed`, `E = η A / L(T̄)` (`L` per kg:
  `vapour_latent_j_mol_over / H2O_MOLAR_MASS`), 0 where `η` is `None`.
  Then the cap on the annual global mean `L E` against
  `surface_light × insolation` (scale every `E` uniformly, `capped`),
  then the clamp (where `E + net < 0`, raise `E` to `−net`, count it).
  Every constant documented as listed in Interfaces; the clamp/cap
  interplay noted in the module doc as a departure (design,
  "Calls settled after the builder check").

- [ ] **Step 4: Run, expect PASS**, `mise run ci`.

- [ ] **Step 5: Refit `AVAILABLE_SHARE`.** Add
  `available_share_gives_earth_80`: the Earth inputs of
  `seasonal_tests.rs` (`earth_annual(0.0)`, 23.44°, `OCEAN` 0.7, the
  Earth year) through `seasonal()` then `water_cycle` with
  `AVAILABLE_SHARE`, 1 atm Earth air, `surface_light` 1: the annual
  global `L⟨E⟩` is 80.0 ± 0.05 W m⁻² (Trenberth et al. 2009). Fit the
  constant by bisection in a throwaway run, write it with 4 significant
  figures, its `Calibration:` comment (what, how, the study's 0.510 for
  comparison, link to the page's "Calibrations"), and run the test
  again.

- [ ] **Step 6: Commit** `feat(science): add the zonal water cycle of
  study 44`.

### Task 4: the timeline contract

**Files:**

- Modify: `crates/timeline/src/planet.rs:440-470` (`ZonalClimate`)
- Test: `crates/timeline/src/planet_tests.rs` (or the file holding
  `SeasonalProfile`'s tests)
- Modify: `crates/timeline/README.md:36-47`

**Interfaces:**

- Consumes: `KilogramPerSquareMetreSecond`, `ZONAL_BANDS`,
  `SEASON_STEPS`.
- Produces:

  ```rust
  pub struct ZonalWater { /* private */ evaporation, net, hadley_edge: Radian }
  impl ZonalWater {
      pub fn new(evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
                 net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
                 hadley_edge: Radian) -> Result<Self, ContractError>;
      pub fn evaporation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond;
      pub fn net(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond;   // P − E
      pub fn precipitation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond; // E + net, the one place P is formed
      pub fn hadley_edge(&self) -> Radian;
  }
  // ZonalClimate gains:
  /// The water cycle (`planet.surface.zonal.water`); None where it does not run.
  pub water: Option<Traced<ZonalWater>>,
  ```

  Serde through a raw form (`try_from`), as `SeasonalProfile`; errors
  `ContractError::ProfileBands`-like for the row count and
  `NotFinite { code: "surface.zonal.water" }`; `NodeValueOf` reports the
  band count. `precipitation` is clamped at 0 from below only for the
  rounding of `E + net` (≥ −1e-12 of `E`), otherwise the constructor
  rejects a negative `P` with `NegativePrecipitation`.

- [ ] **Step 1: Failing tests**: `zonal_water_round_trips` (serde JSON),
  `zonal_water_rejects_35_rows`, `zonal_water_rejects_nan`,
  `zonal_water_rejects_negative_rain`, `precipitation_is_e_plus_net`,
  `a_zonal_climate_without_water_deserialises_to_none` (a JSON without
  the member).
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement**; register any new `ContractError` variant's
  code in the error-code tests (`science::assert_error_codes!` in
  `crates/adapters/src/error_codes_tests.rs`).
- [ ] **Step 4: Run, expect PASS**; `mise run ci`.
- [ ] **Step 5: Commit** `feat(timeline): publish the zonal water cycle`.

### Task 5: the engine wiring

**Files:**

- Modify: `crates/system/src/planet/climate/body.rs:100-111, 280-305,
  502-535` (`ZonalInputs`, a surface-light method)
- Modify: `crates/system/src/planet/chain.rs:311-375` (`zonal_of`)
- Modify: `crates/system/src/planet/climate/record.rs:543-618`
- Modify: `crates/system/src/planet/codes.rs:448-462`
- Modify: `crates/system/src/lib.rs:40-56` (version 11 and its history)
- Modify: `crates/system/README.md:121`
- Test: the `system` unit tests next to `record.rs`/`chain.rs`

**Interfaces:**

- Consumes: Tasks 1, 3, 4.
- Produces:
  - `ZonalInputs` gains `air: PartialPressures` (the dry air the columns
    used) and `surface_light: Fraction`: the flux-weighted mean over the
    stars of `1 − bond_albedo − absorbed_by_air` of `shortwave_budget`
    at the settled `t`, air and ice, computed by a new
    `ClimateBody::surface_light(t, air, ice) -> Fraction` beside
    `derived_albedo` (same loop, same cache).
  - Codes: `ZONAL_WATER = "planet.surface.zonal.water"`,
    `ZONAL_WATER_HADLEY_EDGE = "planet.surface.zonal.water.hadley-edge"`,
    `ZONAL_WATER_FLUX_EQUATOR = "planet.surface.zonal.water.flux-equator"`
    (the 12 `x₀` as latitudes, degrees),
    `ZONAL_WATER_SURFACE_LIGHT = "planet.surface.zonal.water.surface-light"`,
    `ZONAL_WATER_SHARE = "planet.surface.zonal.water.evaporation-share"`
    (the area-mean `η`, sunlight-weighted, a number),
    `ZONAL_WATER_AVAILABLE = "planet.surface.zonal.water.available"`
    (the global annual mean `A`, W m⁻²).
  - The Hadley-edge node's value is the latitude; its inputs are the
    pressure, obliquity, rotation and orbit-period nodes; which clamps
    acted is recorded as the node's parameters the way other clamped
    values in `record.rs` record theirs (follow the existing pattern;
    if none exists, add one child node per acted clamp with a code
    `…hadley-edge.clamped`, value the clamped input's name).

- [ ] **Step 1: Failing tests** (system unit tests, hand-built inputs, no
  generated system):
  - Review Focus 4 `no_water_sea_has_no_water_cycle`: `zonal_of`-level
    helper with `ocean_share` `None` or 0, or `p_s = 0` → `water` is
    `None` and no `…zonal.water` node is recorded.
  - `the_water_node_cites_the_profile_and_the_air`: the `…zonal.water`
    node's causes include the profile node, the surface pressure, the
    ocean share, the surface-light and the Hadley-edge nodes.
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement.** In `zonal_of`, after `seasonal()`: if the
  pressure is positive and `ocean_share > 0`, compute `hadley_edge`
  (pressure, obliquity, rotation period, orbit period) and
  `water_cycle` with `AVAILABLE_SHARE`, `inputs.surface_light`,
  `inputs.annual.q`; pass the result to `record::zonal`, which records
  the nodes above and builds `ZonalWater::new(evaporation, net,
  hadley.latitude)`. Bump `ENGINE_VERSION` to 11 with a history line:
  "11: a planet's zonal climate publishes its water cycle, the
  evaporation and P − E per band and month and the Hadley edge (#798)."
- [ ] **Step 4: Run, expect PASS**; `mise run ci` (the tier-2 digests
  fail here: Task 6 regenerates them).
- [ ] **Step 5: Commit** `feat(system)!: publish the zonal water cycle`
  with a `BREAKING CHANGE:` footer (engine version 11, timelines
  re-derived).

### Task 6: tier 2 on the reference systems

**Files:**

- Modify: `crates/regression/tests/planets.rs` (beside the zonal tests,
  lines 832-1240)

- [ ] **Step 1: Tests**:
  - `every_water_sea_has_a_water_cycle`: every reference planet whose
    surface has a zonal climate, `p_s > 0` and `ocean_share > 0` has
    `water`; every other has none.
  - `the_water_cycle_balances`: for each `water`, at every step the
    area mean of `net` is 0 within 1e-12 of the step's mean `E`, and
    `precipitation ≥ 0` in every band and step.
  - `the_earth_like_water_cycle`: on `EARTH_LIKE_REFERENCE`, prints the
    sunlight-weighted `η`, the global `A`, the global `L⟨E⟩` in W m⁻² and
    mm a day, the surface light, `Φ_w`, and `x₀` per step (degrees, from
    the flux-equator node); asserts the surface light is at least 0.235
    (80 / 340.25: the cap does not bind, page "Earth check") and that
    `Φ_w` is 30° (its 0.062 d spin is past the rotation clamp).
  - The Donohoe range (5.3° S to 7.2° N, Donohoe et al. 2013) is a
    print here, the study's "check for the plan": the reference's tilt
    is drawn, not Earth's. Its assertion is tier 1 (Task 3's
    `seasonal()`-based Earth inputs): add there
    `earth_flux_equator_stays_in_donohoe_range`, every step's `x₀` band
    overlapping [−5.3°, 7.2°] widened by one band (`x₀` is a band
    centre, so the check holds to the band's resolution).
- [ ] **Step 2: Regenerate** `golden_digests` and
  `the_reference_planets_are_pinned` per their documented procedure;
  paste the diff summary in the commit body.
- [ ] **Step 3: Run tier 2** (`mise run test:regression` or the CI
  command): PASS, inside its 8 min budget.
- [ ] **Step 4: Commit** `test(regression): check the water cycle on the
  reference systems`.

### Task 7: documentation and the heavy run

**Files:**

- Modify: `docs/science/precipitation.md` ("In the app": the engine part
  runs; "Calibrations": the refitted `AVAILABLE_SHARE` next to the
  study's 0.510; "Departures": the clamp may lift the global rain past
  the cap; "Left to the plan of #798": what PR 1 settled struck,
  the rest pointed to PR 2)
- Modify: `docs/superpowers/specs/2026-11-28-w3-spatial-climate-design.md`
  step 5 (PR 1 done)
- Modify: `crates/timeline/README.md`, `crates/system/README.md` if not
  done in Tasks 4-5

- [ ] **Step 1:** Edit the pages; `mise run docs:check` and
  markdownlint pass.
- [ ] **Step 2:** `mise run ci` green.
- [ ] **Step 3:** `mise run test:heavy`, keep the output for the PR
  description (oracle report and censuses).
- [ ] **Step 4:** `generation-profiler` on the draw before (main) and
  after (this branch): the water cycle runs once per published planet;
  report the measured change.
- [ ] **Step 5: Commit** `docs(science): record the water cycle in the
  engine`.

Then the end-of-branch agents (branch-reviewer, test-reviewer,
science-coherence-checker, issue-auditor) on the branch with the spec
and this plan; mapgen1 reviews; PR via `pr-shepherd` with `Refs #798`
(PR 2 closes it).
