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
band. A new law, `science::energy_balance::moisture`, partitions that
transport (study 44). `system` wires it in `zonal_of`, records it, and
`timeline::ZonalClimate` gains `water: Option<Traced<ZonalWater>>`.

**Tech Stack:** Rust workspace, cargo-nextest tiers, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-11-30-w3b-precipitation-design.md`
(read with `docs/science/precipitation.md` "In the app" and the Wiki
study [44](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation)
§ 1-5, the formulas' source). PR 2 (the map) gets its own plan once
this contract is merged. Reviewed by mapgen1 on 2026-11-30 (remarks
folded in).

## Global Constraints

- Branch `feat/798-water-cycle`, worktree `~/Developer/mg-798`; never
  write to `~/Developer/cyboooooorg/map-generator`.
- `system::ENGINE_VERSION` becomes `EngineVersion(11)` (9 and 10 are
  mapgen1's #851 and #852; whoever merges last renumbers the history).
- Every number in `science` carries a doc comment starting `Source:`,
  `Calibration:` or `Definition:`; the calibrated ones are listed under
  their own heading in the PR description.
- No world or system generated outside tier 3; tier 2 asserts on the
  shared references only; tier-1 and `system` unit tests use hand-built
  or law-level inputs.
- The domain emits codes, never text; one code path per value: `P` is
  formed in one accessor (`ZonalWater::precipitation`), `F` only from
  the seasonal modes, `x₀` only from `F`'s sign change, each gas's heat
  capacity only from the NIST-JANAF law at the temperature of use (#828).
- Units: mass fluxes in `KilogramPerSquareMetreSecond` (new unit);
  1 kg m⁻² s⁻¹ = 86 400 mm a day (`Definition:`).
- Study 44 values, verbatim: RH 0.8; `h_T = 1.06 h(x₀)`;
  `σ_x = 0.6 sin Φ_w`;
  `Φ_w = 30° (p_s/p_E)^−0.13 (ε/ε_E)^0.14 (Ω/Ω_E)^−0.44 (P_orb/P_orb,E)^0.13`,
  each input clamped first to Guendelman & Kaspi's tested range,
  absolute values: `Ω` from `Ω_E/16` to `Ω_E`, `p_s` from `0.5 p_E` to
  `30 p_E`, `ε` from 10° to 90°, `P_orb` from 45 to 1440 days (1/8 to
  4 × 360 days, their year); `Φ_w` capped at 90°;
  `η = 1/(1 + β₀)`, `β₀ = c_p / (α L q*)`, `α = L/(R_v T²)`,
  `q* = μ e_s / (p_s − (1 − μ) e_s)`, `μ = M_w / M_air`.
- Earth's normalisers are `Definition:` constants of Earth's own values,
  reusing what `science` has: `Ω_E` = `EARTH_ANGULAR_VELOCITY` (sidereal,
  `energy_balance/diffusion.rs:32`), `p_E` = the total of `EARTH_AIR`
  (`diffusion.rs:52`), `P_orb,E` one Julian year (`units`' `JulianYear`),
  `ε_E` Earth's obliquity (reuse a `science` constant if one exists,
  else add `EARTH_OBLIQUITY` with its `Source:` IAU 2006,
  23.439 279°). With them Earth gives exactly 30°.
- `mise run test:tier1` before every commit; `mise run ci` at the end of
  Tasks 1, 3, 4, 6 and 7 (Task 5 leaves the tier-2 digests to Task 6).

## Review Focus

1. A band or step where `e_s ≥ p_s` inside a planet that otherwise runs
   (a hot summer band): `E = 0` there, no NaN; the step's `E − P` still
   sums to 0 (Task 3 test `boiling_band_evaporates_nothing`).
2. The energy-flux equator at a pole (high obliquity, `F > 0` at every
   interior edge): `x₀ = −1`, `w` half a Gaussian from that pole,
   `h_T − h > 0` (Task 3 test `polar_flux_equator_keeps_positive_stability`).
3. A frozen sea (`T̄` under 273.16 K everywhere): the ice curve is used,
   `E` small and finite, `P ≥ 0` (Task 3 test
   `snowball_runs_on_the_ice_curve`).
4. A planet with air and no water sea, or no air: no water cycle, no
   node (Task 5 test `the_water_cycle_runs_only_over_a_water_sea`,
   Task 6 test `every_water_sea_has_a_water_cycle`).
5. Deserialising a `ZonalWater` with 35 rows, a NaN or a negative rain:
   rejected with a `ContractError` code, as `SeasonalProfile` is (Task 4).

---

### Task 1: the transport and the sunlight at the band edges

**Files:**

- Modify: `crates/science/src/units.rs` (new unit)
- Modify: `crates/science/src/energy_balance/insolation.rs` (one helper)
- Modify: `crates/science/src/energy_balance/seasonal.rs:139-210, 344-420`
- Test: `crates/science/src/energy_balance/seasonal_tests.rs`,
  `insolation_tests.rs`
- Modify: `docs/science/energy-balance-climate.md` ("The seasons": the
  edge transport, one paragraph)

**Interfaces:**

- Produces:
  - `unit!(KilogramPerSquareMetreSecond, "kg m-2 s-1")` in `units.rs`.
  - `pub fn legendre_slope(n: usize, x: f64) -> f64` in `insolation.rs`:
    `(1 − x²) P′ₙ(x) = n (Pₙ₋₁(x) − x Pₙ(x))` (0 for `n = 0`), a
    `Definition:` (the Legendre identity), finite at the poles.
  - `pub const ZONAL_EDGES: usize = ZONAL_BANDS + 1;` (`Definition:`).
  - `Profile` gains (each `ZONAL_EDGES` or `ZONAL_BANDS` rows, south to
    north):

    ```rust
    /// T̄ = f_L T_L + f_W T_W at the band edges.
    pub edge_mean: Vec<[Kelvin; SEASON_STEPS]>,
    /// The northward transport over 2πa², −D (1 − x²) ∂T̄/∂x, at the edges.
    pub edge_flux: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    /// Absorbed sunlight, Σ fluxes · distance_factor · daily_insolation · a(x),
    /// band mean and step mean.
    pub absorbed: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    ```

- [ ] **Step 1: Write the failing tests**, on `seasonal_tests.rs`'s Earth
  inputs (`earth_annual(0.0)`, `EARTH_TILT`, `OCEAN`, `earth_year()`):
  - `legendre_slope_is_the_identity` (in `insolation_tests.rs`): against
    `(1 − x²)` times a centred difference of `legendre` (step 1e-6) at
    x = −0.9, 0, 0.37, 0.95, n = 0..6, within 1e-8; exactly 0 at x = ±1.
  - `the_edge_flux_vanishes_at_the_poles`: `edge_flux[0][i]` and
    `edge_flux[36][i]` are 0 within 1e-12 W m⁻² at every step.
  - `the_edge_flux_divergence_is_the_model_s_transport`: for every band
    and step, `(edge_flux[b+1] − edge_flux[b]) / h` equals the band mean
    of `+D Σ n(n+1) T̄ₙ Pₙ` (since `d/dx[(1 − x²) P′ₙ] = −n(n+1) Pₙ`;
    `legendre_integral` over the band, the same step-mean modes) within
    1e-9 W m⁻².
  - `the_edge_mean_lies_between_its_bands`: each interior `edge_mean`
    lies between the `T̄` of its two neighbouring bands, within 1e-6 K.
  - `absorbed_sunlight_is_the_forcing`: the area and year mean of
    `absorbed` equals `Σ fluxes` × the area mean of
    `AnnualInsolation::at(x) × co-albedo(x)` (free and ice co-albedos of
    `earth_annual`, the extent's edge), within 1e-6 relative; the
    northernmost band at step 9 (the step starting at the northern
    winter solstice) has `absorbed` exactly 0.

- [ ] **Step 2: Run, expect FAIL**:
  `cargo nextest run -p science energy_balance`.

- [ ] **Step 3: Implement.** In `seasonal()`, from `solve`'s internal
  steps, form the zonal mean modes `(1 − f_W) land + f_W sea`
  (`f_W = ocean`); at each edge `x_e = −1 + e h` evaluate `Σ cₙ Pₙ(x_e)`
  (`edge_mean`) and `−annual.d · Σ cₙ legendre_slope(n, x_e)`
  (`edge_flux`), averaged over the `per` internal steps of each season
  step as `land` and `sea` are. `absorbed`: per internal step, the band
  integral of `solve`'s forcing integrand (`light · daily_insolation ·
  co_albedo`, its breaks) with `integrate`, divided by `h`, averaged per
  season step; not the 7-mode projection, which rings in polar night.
  Move the co-albedo closure and the breaks of `solve` into a private
  helper both use, rather than duplicating them.

- [ ] **Step 4: Run, expect PASS**; `mise run ci`; check tier 1 stays
  under its 2 min budget and no test passes 5 s.

- [ ] **Step 5: Commit** `feat(science): give the seasonal profile its
  transport at the band edges`.

### Task 2: the moist lapse rate, public

**Files:**

- Modify: `crates/science/src/radiation/column.rs:586-625`
- Test: `crates/science/src/radiation/column_tests.rs`

**Interfaces:**

- Produces: `pub fn moist_lapse_rate(air: &PartialPressures, temperature:
  Kelvin, pressure: Bar, gravity: MetrePerSecondSquared) -> f64`, K m⁻¹,
  positive as the air cools upward: the saturated pseudo-adiabat
  `dT/d ln p` of the private `water_lapse` (with `Condensate::at(T)`),
  turned into height by hydrostatics, `dz = −(R T / (M̄ g)) d ln p`. One
  code path with the column. Used by PR 2 for `H_m(T_c)`.
- `M̄`: study 44 § 5 derived 5.92 … 3.83 K km⁻¹ "from the engine's
  `radiation::column`". Use the molar mass the column itself uses for
  the height of a level (`mass_per_ln_p`, `Level::molar_mass_kg`); if
  that is the moist mean (vapour at saturation), use it. At 300 K the
  dry and moist `M̄` differ by about 1 %, 0.04 K km⁻¹, eight times the
  test's tolerance (mapgen1): the test decides between them, and the
  commit body says which one matched.

- [ ] **Step 1: Failing test** `moist_lapse_matches_study_44`:
  `EARTH_DRY_AIR`, 1.01325 bar, 9.80665 m s⁻²: 5.92, 5.69, 5.35, 4.82,
  3.83 K km⁻¹ at 273, 280, 283, 288, 300 K, each within 0.005 K km⁻¹
  (`Source:` study 44 § 5, O14, derived values; the page's "Map" step 4).
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement** in `column.rs`, its doc citing the
  pseudo-adiabat documented there.
- [ ] **Step 4: Run, expect PASS.** If no convention of the column
  reproduces the five values within the rounding, stop and report: do
  not adjust the test.
- [ ] **Step 5: Commit** `feat(science): expose the moist lapse rate`.

### Task 3: the water cycle law

**Files:**

- Create: `crates/science/src/energy_balance/moisture.rs`
- Create: `crates/science/src/energy_balance/moisture_tests.rs`
- Modify: `crates/science/src/energy_balance/mod.rs` (`pub mod moisture;`,
  module doc)

**Interfaces:**

- Consumes: `Profile { land, sea, edge_mean, edge_flux, absorbed }`
  (Task 1); `PartialPressures` (its `molar_mass`, and the per-gas heat
  capacity at a temperature, `dry_heat_capacity(T)` since #828);
  `H2O_MOLAR_MASS`; `MOLAR_GAS_CONSTANT`; `crate::water`'s
  `Condensate::at`, `vapour_saturation_bar_over`,
  `vapour_latent_j_mol_over` (`pub(crate)`, usable as they are).
- Produces:

  ```rust
  /// Calibration: the share of the absorbed sunlight available at the
  /// surface to evaporate (study 44's A_E over Earth's absorbed sunlight),
  /// refit in the model that runs (Step 5).
  pub const AVAILABLE_SHARE: Fraction;
  /// Source: Siler, Roe & Armour 2018, the model's relative humidity
  /// (distinct from science::surface::RELATIVE_HUMIDITY, the cloud model's 0.77).
  pub const MOIST_RELATIVE_HUMIDITY: f64 = 0.8;
  /// Calibration: Siler, Roe & Armour 2018's h_T = 1.06 h.
  pub const HADLEY_TOP: f64 = 1.06;
  /// Calibration: Earth's Hadley edge, 30°, the width law's anchor.
  pub const EARTH_HADLEY_EDGE: Radian;
  /// Definition: σ_x = 0.6 sin Φ_w keeps Siler's 0.3 at 30°.
  pub const WIDTH_PER_SINE: f64 = 0.6;
  // Source: Guendelman & Kaspi 2019 Eq. 21, exponents and tested ranges,
  // one constant each, plus the Earth normalisers (Global Constraints).

  pub struct HadleyEdge {
      pub latitude: Radian,
      /// Which inputs were clamped: pressure, obliquity, rotation, year.
      pub clamped: [bool; 4],
      /// Whether the 90° cap acted.
      pub capped: bool,
  }
  /// `obliquity` folded into [0°, 90°] as `zonal_of`'s `annual_tilt` gives it.
  pub fn hadley_edge(pressure: Bar, obliquity: Radian, rotation: Second, year: Second) -> HadleyEdge;

  /// η at the band temperature `t`; None where e_s ≥ p_s.
  pub fn evaporation_efficiency(t: Kelvin, pressure: Pascal, air: &PartialPressures) -> Option<f64>;

  pub struct WaterInputs<'a> {
      pub profile: &'a Profile,
      pub ocean: Fraction,
      /// The dry air (no vapour), bar.
      pub air: &'a PartialPressures,
      /// The surface pressure.
      pub pressure: Pascal,
      /// AVAILABLE_SHARE in the engine; a test value in the study's check.
      pub available_share: Fraction,
      /// 1 − bond_albedo − absorbed_by_air, flux-weighted over the stars.
      pub surface_light: Fraction,
      /// The global annual mean insolation, Annual::q.
      pub insolation: WattPerSquareMetre,
      /// Φ_w.
      pub hadley: Radian,
  }

  pub struct Water {
      /// E per band and step, after the cap and the clamp.
      pub evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
      /// P − E per band and step.
      pub net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
      /// x₀ per step, sin of the energy-flux equator.
      pub flux_equator: [f64; SEASON_STEPS],
      /// η per band and step, 0 where it has no value.
      pub efficiency: Vec<[f64; SEASON_STEPS]>,
      /// A per band and step.
      pub available: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
      /// Whether the cap scaled E.
      pub capped: bool,
      /// Band-steps where P was raised to 0.
      pub clamped: usize,
  }

  pub fn water_cycle(inputs: &WaterInputs) -> Water;
  ```

  `net` is `P − E`. `Water` has no precipitation accessor: `P = E + net`
  is formed only by `ZonalWater::precipitation` (Task 4).

- [ ] **Step 1: Failing tests** in `moisture_tests.rs`, each expected
  value a `const` with its `Source:` line:
  - `eta_matches_siler`: `evaporation_efficiency(288 K, 100 000 Pa,
    EARTH_DRY_AIR)` = 0.626 ± 0.0005, 0.623 ± 0.0005 at 101 325 Pa; at
    288 K: 0.771, 0.455, 0.143 at 0.5, 2 and 10 bar (± 0.0005)
    (study 44 § 1 checks; Siler et al. "η ≈ 0.63 at 288 K").
  - `eta_slope_inside_ogorman`: `d ln η / dT` (centred, ±0.01 K) at
    1 atm: 2.9 % K⁻¹ at 280 K and 2.1 % K⁻¹ at 288 K (± 0.05 %), both
    inside O'Gorman et al. 2012's 1.4 to 3.4 % K⁻¹.
  - `no_eta_past_boiling`: `None` at 400 K and 1 bar.
  - `hadley_edge_cases` (study 44 § 3 table, ± 0.05° and ± 0.0005 on
    `σ_x`): Earth 30.0°, 0.300; Ω/4 55.2°, 0.493; Ω/16 capped at 90°,
    `capped`, 0.600; 2Ω 30.0° with the rotation clamped, 0.300; 10 bar
    22.3°, 0.227; Mars-like (0.006 bar, 1.03 d rotation, 25°, 687 d)
    36.5°, 0.357, pressure clamped; Venus-like (92 bar, 243 d, 3°,
    225 d) 54.4°, 0.488, pressure, rotation and obliquity clamped.
  - `earth_check_table` (study 44 § 2, "The Earth check"): a `Profile`
    built by hand, every step the same, land = sea: `T̄ = 288 − 28.0 P₂ −
    3.5 P₄` (NCC81's observed `T₂`, `T₄`), `edge_mean` and `edge_flux`
    analytic from it with `D_E` = 0.494; `absorbed` the annual band means
    of `Σ fluxes × AnnualInsolation::new(23.44°).at(x) × co-albedo`, with
    `earth_annual`'s free and ice co-albedos and the edge at
    `x_s = 0.893`. First assert its global mean is 239.6 ± 0.05 W m⁻²
    (study 44 § 1); if not, stop and report (the study's co-albedos
    differ). 1 atm `EARTH_DRY_AIR`, `hadley` 30° (`σ_x` 0.3),
    `available_share` = 122.1 W m⁻² / ⟨absorbed⟩ (so ⟨A⟩ = 122.1),
    `surface_light` 1. Assert, in mm a day, the nine rows of the table
    (`E`, `E − P`, `P` at 1.6°, 8.0°, 17.8°, 21.2°, 28.2°, 39.7°, 48.6°,
    66.4°, 76.5°) within 0.005; global `L⟨E⟩` 80.00 ± 0.005 W m⁻²; the
    area mean of `net` 0 within 1e-12 of `⟨E⟩`; `E − P` changing sign at
    the edges nearest 9.6° and 37.7°; `flux_equator` 0 within 1e-9 (the
    symmetric profile's `F` vanishes at the equator edge); `clamped` 0.
    If rows miss by more than the rounding because of a convention of
    the study's script (a constant `L`, `h_T` at the edge rather than
    the band), stop and report before changing anything.
  - `net_conserves_every_step`: Earth inputs through `seasonal()`
    (Task 1), 1 atm: at every step the area mean of `net` is 0 within
    1e-12 of `⟨E⟩`, and `E + net ≥ 0` everywhere.
  - `earth_flux_equator_stays_in_donohoe_range`: same inputs: every
    step's `x₀` lies between `sin(−5.3°)` and `sin(7.2°)`, Earth's
    observed seasonal range of the zonal ITCZ (Donohoe et al. 2013;
    the ITCZ is the energy-flux equator within 1-2°, Bischoff &
    Schneider 2014). If it fails, stop and report: it is a finding on
    the model, not a tolerance to widen.
  - `cap_scales_evaporation`: same inputs with `surface_light` 0.1:
    `capped`; global annual `L⟨E⟩` = 0.1 × `insolation` within 1e-9
    relative; `net` identical to the uncapped run.
  - `boiling_band_evaporates_nothing` (Review Focus 1): one hand-built
    hot band with `e_s ≥ p_s`: its `E` is 0, no NaN anywhere,
    conservation holds.
  - `polar_flux_equator_keeps_positive_stability` (Review Focus 2): a
    step with `edge_flux > 0` at every interior edge: `x₀ = −1`, every
    `h_T − h > 0`, outputs finite.
  - `snowball_runs_on_the_ice_curve` (Review Focus 3): `T̄ = 240 − 20 P₂`:
    finite `E > 0`, `P ≥ 0`.

- [ ] **Step 2: Run, expect FAIL**
  (`cargo nextest run -p science energy_balance::moisture`).

- [ ] **Step 3: Implement `moisture.rs`.** Per step:
  - band `T̄` from `land`, `sea` and `ocean`;
  - `x₀`, where `F` changes sign from ≤ 0 to > 0 going north, linearly
    interpolated between the two edges (mapgen1's remark: the definition
    of the energy-flux equator, one code path with `F`, finer than a
    band). With several such crossings (a second maximum of `T̄` at a
    summer pole), the one whose interpolated `T̄` is warmest. With none,
    the warmer pole (`x₀ = ±1`);
  - per edge, at `edge_mean`: `L` per kg (`vapour_latent_j_mol_over /
    H2O_MOLAR_MASS`, `Condensate::at(T)`), `e_s`, `q*`, `dq*/dT` (the
    derivative of the mixing-ratio form, with `de_s/dT = α e_s`), `c_p`
    of the dry air at that temperature (#828's law),
    `h = c_p T + L RH q*`, `dh/dT = c_p + L RH dq*/dT`,
    `w = exp(−(x − x₀)² / σ_x²)`, `h_T = 1.06 h(T̄(x₀))` with `T̄(x₀)`
    interpolated in `edge_mean` like `x₀`;
  - the water mass flux and its divergence:

    ```text
    F_m(x) = (1 − w) F RH (dq*/dT) / (dh/dT)  −  w F RH q* / (h_T − h)
    E − P (band b) = (F_m(x_{b+1}) − F_m(x_b)) / h,   h = 2/36
    ```

    (study 44's `F_q / L` edge by edge, so mass is conserved exactly);
    an edge with `e_s ≥ p_s` has `F_m = 0`;
  - per band: `A = available_share × absorbed`,
    `E = η(T̄) A / L(T̄)`, 0 where `η` is `None`.

  Then the cap: if the annual global mean of `L E` passes
  `surface_light × insolation`, scale every `E` by the ratio (`capped`).
  Then the clamp: where `E + net < 0`, raise `E` to `−net` (`clamped`).
  The module doc lists the departures of the page plus this one: the
  clamp can lift the global rain past the cap again (design, "Calls
  settled after the builder check").

- [ ] **Step 4: Run, expect PASS** (all but the refit test).

- [ ] **Step 5: Refit `AVAILABLE_SHARE`.** Add
  `available_share_gives_earth_80`: Earth inputs through `seasonal()` and
  `water_cycle` with `AVAILABLE_SHARE`, 1 atm `EARTH_DRY_AIR`,
  `surface_light` 1: the annual global `L⟨E⟩` is 80.0 ± 0.05 W m⁻²
  (Trenberth et al. 2009). Find the value by bisection in a throwaway
  run, write it with 4 significant figures and its `Calibration:`
  comment (fitted against what, how, the study's 0.510 for comparison,
  the link to the page's "Calibrations"), run again: PASS.

- [ ] **Step 6:** `mise run ci`; **commit** `feat(science): add the zonal
  water cycle of study 44`.

### Task 4: the timeline contract

**Files:**

- Modify: `crates/timeline/src/planet.rs:440-470` (`ZonalClimate`,
  beside `SeasonalProfile`)
- Modify: `crates/timeline/src/error.rs:50, 85, 147` (new variants)
- Test: the file holding `SeasonalProfile`'s tests
- Modify: `crates/timeline/README.md:36-47`

**Interfaces:**

- Consumes: `KilogramPerSquareMetreSecond`, `Radian`.
- Produces:

  ```rust
  pub struct ZonalWater { /* private: evaporation, net, hadley_edge */ }
  impl ZonalWater {
      pub fn new(
          evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
          net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
          hadley_edge: Radian,
      ) -> Result<Self, ContractError>;
      pub fn evaporation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond;
      /// P − E.
      pub fn net(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond;
      /// P = E + (P − E), the only place P is formed; never below 0.
      pub fn precipitation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond;
      pub fn hadley_edge(&self) -> Radian;
  }
  // ZonalClimate gains, with `#[serde(default)]`:
  /// The water cycle (`planet.surface.zonal.water`); None where it does not run.
  pub water: Option<Traced<ZonalWater>>,
  ```

  Serde through a raw form (`try_from`), as `SeasonalProfile`. New
  `ContractError` variants: `WaterBands { evaporation: usize, net: usize }`
  (not 36 rows), and `NegativePrecipitation { band, step }` where
  `E + net < −1e-12 × E` (a rounding margin only; `precipitation` returns
  `max(0, E + net)`); a NaN or infinity gives `NotFinite { code:
  "surface.zonal.water" }`. `NodeValueOf` reports the band count. Add
  `water` to `traced_fields!(ZonalClimate { … })` the way an optional
  traced member is handled elsewhere (`Surface::ocean_share`).

- [ ] **Step 1: Failing tests**: `zonal_water_round_trips` (serde JSON),
  `zonal_water_rejects_35_rows`, `zonal_water_rejects_nan`,
  `zonal_water_rejects_negative_rain`, `precipitation_is_e_plus_net`,
  `a_zonal_climate_without_water_deserialises_to_none`.
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement**; the new variants' codes join the
  error-code test (`crates/adapters/src/error_codes_tests.rs`,
  `science::assert_error_codes!`).
- [ ] **Step 4: Run, expect PASS**; `mise run ci`.
- [ ] **Step 5: Commit** `feat(timeline): publish the zonal water cycle`.

### Task 5: the engine wiring

**Files:**

- Modify: `crates/system/src/planet/climate/body.rs:100-111, 280-305,
  502-535` (`ZonalInputs`, `ClimateBody::surface_light`)
- Modify: `crates/system/src/planet/chain.rs:311-375` (`zonal_of`)
- Modify: `crates/system/src/planet/climate/record.rs:543-618`
- Modify: `crates/system/src/planet/codes.rs:448-462`
- Modify: `crates/system/src/lib.rs:40-56` (version 11, its history)
- Modify: `crates/system/README.md:121`
- Test: the `system` unit tests beside `chain.rs`

**Interfaces:**

- Consumes: Tasks 1, 3, 4.
- Produces:
  - `ZonalInputs` gains `air: PartialPressures` (the dry air
    `Columns::of` used) and `surface_light: Fraction`, from a new
    `ClimateBody::surface_light(t, air, ice) -> Fraction` beside
    `derived_albedo` (the same loop over the stars, weights and cache):
    the flux-weighted mean of `1 − bond_albedo − absorbed_by_air`, at the
    `t`, air and ice extent `zonal()` already holds.
  - `pub(crate) fn water_runs(pressure: Bar, ocean_share: Option<Fraction>) -> bool`
    in `chain.rs`: `pressure > 0` and `ocean_share > 0` (a water sea,
    liquid or frozen since #794).
  - Codes, each the node of the value named:
    `ZONAL_WATER = "planet.surface.zonal.water"` (the `ZonalWater`),
    `ZONAL_WATER_HADLEY_EDGE = "planet.surface.zonal.water.hadley-edge"`
    (`Φ_w`, degrees),
    `ZONAL_WATER_FLUX_EQUATOR = "planet.surface.zonal.water.flux-equator"`
    (the 12 `x₀` as latitudes in degrees, in the value form the trace
    has for a list; if it has none, the annual mean with the 12 values
    in the node's parameters),
    `ZONAL_WATER_SURFACE_LIGHT = "planet.surface.zonal.water.surface-light"`,
    `ZONAL_WATER_EFFICIENCY = "planet.surface.zonal.water.efficiency"`
    (the sunlight-weighted mean `η`),
    `ZONAL_WATER_AVAILABLE = "planet.surface.zonal.water.available"`
    (the global annual mean `A`, W m⁻²).
  - The Hadley-edge node's causes are the surface pressure, obliquity,
    rotation period and orbit period nodes; its parameters name the
    clamped inputs and whether the cap acted, in the form `record.rs`
    already uses for a node's parameters (read it first; if nodes carry
    no parameters, one child node per acted clamp, code
    `planet.surface.zonal.water.hadley-edge.clamped`, value the input's
    name).
  - `ZONAL_WATER`'s causes: the profile, surface pressure, ocean share,
    surface light, Hadley edge, efficiency and available nodes.

- [ ] **Step 1: Failing test** `the_water_cycle_runs_only_over_a_water_sea`
  (Review Focus 4): `water_runs` is false at 0 bar, with `None`, and
  with `Some(0)`; true at 1 bar with 0.7 and at 1 bar with 1e-6.
- [ ] **Step 2: Run, expect FAIL.**
- [ ] **Step 3: Implement.** In `zonal_of`, after `seasonal()`, when
  `water_runs(surface pressure, ocean_share)`: `hadley_edge(surface
  pressure, tilt, rotation period, orbit period)` (the `tilt` already
  folded by `annual_tilt`) and `water_cycle` with `AVAILABLE_SHARE`,
  `inputs.air`, `inputs.surface_light`, `inputs.annual.q`, the surface
  pressure from `climate.atmosphere.surface_pressure`. `record::zonal`
  records the nodes above and builds `ZonalWater::new(evaporation, net,
  hadley.latitude)`. `ENGINE_VERSION` 11, history line: "11: a planet's
  zonal climate publishes its water cycle, the evaporation and P − E by
  band and month and the Hadley edge (#798)."
- [ ] **Step 4: Run** `mise run test:tier1`: PASS (tier 2's digests move;
  Task 6).
- [ ] **Step 5: Commit** `feat(system)!: publish the zonal water cycle`,
  footer `BREAKING CHANGE: system engine 11; timelines are re-derived.`

### Task 6: tier 2 on the reference systems

**Files:**

- Modify: `crates/regression/tests/planets.rs` (beside the zonal tests,
  lines 832-1240)

- [ ] **Step 1: Tests**:
  - `every_water_sea_has_a_water_cycle`: every reference planet whose
    surface has a zonal climate, a positive surface pressure and a
    positive ocean share has `water`; every other has none and no
    `…zonal.water` node.
  - `the_water_cycle_balances`: for each `water`, at every step the area
    mean of `net` is 0 within 1e-12 of the step's mean `E`, and
    `precipitation ≥ 0` in every band and step.
  - `the_water_node_cites_its_causes`: each `…zonal.water` node has the
    causes listed in Task 5.
  - `the_earth_like_water_cycle` on `EARTH_LIKE_REFERENCE`: prints the
    efficiency, the available energy, the global `L⟨E⟩` in W m⁻² and mm a
    day, the surface light against 0.235, `Φ_w` and its clamps, and `x₀`
    per step in degrees against Donohoe's 5.3° S to 7.2° N (a print: the
    reference's tilt is drawn, the assertion is Task 3's). Asserts the
    surface light is at least 0.235 (80 / 340.25: Earth's cap does not
    bind, study 44 "Earth check") and that its Hadley edge records the
    rotation clamp (its 0.062 d spin is faster than Earth's).
- [ ] **Step 2: Regenerate** `golden_digests` and
  `the_reference_planets_are_pinned` by their documented procedure;
  the commit body summarises what moved.
- [ ] **Step 3:** `mise run ci`: PASS, tier 2 inside its 8 min budget.
- [ ] **Step 4: Commit** `test(regression): check the water cycle on the
  reference systems`.

### Task 7: documentation and the heavy run

**Files:**

- Modify: `docs/science/precipitation.md`: "In the app" (the engine
  part runs; `x₀` from `F`'s sign change), "Calibrations" (the refitted
  `AVAILABLE_SHARE` beside the study's 0.510), "Departures" (the clamp
  can lift the global rain past the cap; the surface share of the light
  moves with T11, #851 and #852, as `absorbed_by_air` does), "Left to
  the plan of #798" (what PR 1 settled struck, the rest pointed to
  PR 2)
- Modify: `docs/superpowers/specs/2026-11-28-w3-spatial-climate-design.md`
  step 5 (PR 1 done)
- Modify: `crates/timeline/README.md`, `crates/system/README.md` where
  Tasks 4-5 left them short

- [ ] **Step 1:** Edit the pages; `mise run docs:check` and
  `mise run md:lint` pass.
- [ ] **Step 2:** `mise run ci` green.
- [ ] **Step 3:** `mise run test:heavy`; keep the output for the PR
  description (oracle report, censuses).
- [ ] **Step 4:** `generation-profiler` on the draw, main against this
  branch; report the measured change.
- [ ] **Step 5: Commit** `docs(science): record the water cycle in the
  engine`.

Then the end-of-branch agents (`branch-reviewer`, `test-reviewer`,
`science-coherence-checker`, `issue-auditor`) on the branch with the spec
and this plan; mapgen1 reviews the PR; `pr-shepherd` opens it with
`Refs #798` (PR 2 closes it).
