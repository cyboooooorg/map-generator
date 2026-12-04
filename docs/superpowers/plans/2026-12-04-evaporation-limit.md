# The evaporation limit at low pressure: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bound the water cycle's evaporation by the bulk formula, `E =
min(η A / L, ρ_a V [q*(T̄ + ΔT) − RH q*(T̄)])`, and refit
`AVAILABLE_SHARE` to 0.579 (issue #937).

**Architecture:** One public law in `science::energy_balance::moisture`
(`evaporation_limit`), called by `water_cycle` (and later by W4b's
PET). `WaterInputs` carries the transfer velocity so the study 44
reproductions pass `f64::INFINITY` (no limit) without a switch in the
engine. The system engine wires the constant, records a
`zonal.water.limited` cause node and takes engine version 22.

**Tech Stack:** Rust workspace, cargo-nextest tiers, mise tasks.

**Spec:** `docs/superpowers/specs/2026-12-04-evaporation-limit-design.md`

## Global Constraints

- Worktree `~/Developer/mg-937`, branch `feat/937-evaporation-limit`;
  never write in `~/Developer/cyboooooorg/map-generator`.
- Every new number in `science` and `system` has a doc comment starting
  `Source:`, `Calibration:` or `Definition:` (tier-1 guardrail).
- `TRANSFER_VELOCITY` = 9.141e-3 m s⁻¹; `SURFACE_AIR_DIFFERENCE` =
  0.76 K; `RH` is the existing `MOIST_RELATIVE_HUMIDITY` (0.8);
  `AVAILABLE_SHARE` = 0.579.
- `ENGINE_VERSION` = 22 (main is at 21).
- No world or system generated outside tier 3; tier 2 asserts on the
  shared reference systems only.
- Tier 1: 10 s per test locally.
- Implementers run `mise run ci` at the end of each task.

## Review Focus

1. A temperature where `e_s(T̄ + ΔT) ≥ p_s > e_s(T̄)`: the limit must
   use `q*_s = 1`, finite, no `None` (Task 1,
   `the_limit_continues_past_boiling_at_the_surface`).
2. `transfer_velocity = f64::INFINITY`: `min(ηA/L, ∞)` must give `ηA/L`
   exactly, no NaN (the deficit is > 0 since `RH` < 1) (Task 2,
   `an_infinite_velocity_leaves_the_penman_share`).
3. A thin atmosphere where the band is at the boiling edge: `E` stays 0
   where `η` is `None`, as today (`boiling_band_evaporates_nothing`
   keeps passing, Task 2).
4. Over ice: the limit is a mass flux, independent of `L` (Task 1, the
   law's form; `latent_total` adds `L(t) E`, Task 2).
5. The global cap after the limit: `capped` must still see the limited
   `latent_total` (Task 2, `cap_scales_evaporation` keeps passing).

---

### Task 1: The law `evaporation_limit`

**Files:**

- Modify: `crates/science/src/energy_balance/moisture.rs` (constants
  near `MOIST_RELATIVE_HUMIDITY`, `:94`; the function near
  `evaporation_efficiency`, `:281`)
- Test: `crates/science/src/energy_balance/moisture_tests.rs`

**Interfaces:**

- Produces:
  - `pub const TRANSFER_VELOCITY: f64` (m s⁻¹)
  - `pub const SURFACE_AIR_DIFFERENCE: Kelvin`
  - `evaporation_limit`, public:

    ```rust
    pub fn evaporation_limit(t: Kelvin, pressure: Pascal, air: &PartialPressures)
        -> Option<KilogramPerSquareMetreSecond>
    ```

  - `bulk_limit`, private:

    ```rust
    fn bulk_limit(t: Kelvin, pressure: Pascal, air: &PartialPressures,
        velocity: f64, difference: f64) -> Option<KilogramPerSquareMetreSecond>
    ```

    `evaporation_limit` passes it the two constants.

- [ ] **Step 1: Write the failing tests**

  - `transfer_velocity_is_large_and_yeager`: `U` = 8.0 (Source: Wentz et
    al. 2007), `c_d = (2.7 / U + 0.142 + U / 13.09) * 1e-3`,
    `c_e = 34.6 * c_d.sqrt() * 1e-3` (Source: Large & Yeager 2004, Eqs. 6a–b);
    `assert!((c_e * U - TRANSFER_VELOCITY).abs() < 5e-7)`.
  - `the_limit_without_delta_t`: at 288 K, 1 atm, `EARTH_DRY_AIR`,
    `bulk_limit(.., TRANSFER_VELOCITY, 0.0)` equals `ρ_a V (1 − RH)
    q*(288)` within 1e-12 relative (the order of the operations may
    differ by a few ulps), `ρ_a = p M_dry / (R T)`.
  - `the_limit_continues_past_boiling_at_the_surface`: under
    `EARTH_DRY_AIR` at 1 atm, find by bisection the `T̄` where
    `e_s(T̄ + 0.76) = p_s` (between 370 and 374 K). At `T̄ + 0.1` (still
    `e_s(T̄) < p_s`) the limit is `Some` and equals `ρ_a V (1 − RH
    q*(T̄))`; at `T̄ − 1e-6` and `T̄ + 1e-6` it differs by less than 1e-5
    relative (no jump; the smooth change over 2 × 10⁻⁶ K is about
    5 × 10⁻⁷ relative there, `dq*/dT` ≈ 0.06 K⁻¹ as `e_s` nears `p_s`).
  - `mars_sublimation_is_bounded`: `air = PartialPressures { co2:
    0.006, ..PartialPressures::default() }`, `p_s` = 600 Pa, `T̄` = 210
    K, `A` = 55 W m⁻² (the page's illustration, a test input). The
    sources' range is 43–62 µm of **ice** a sol (Naar et al. 2026 p. 16
    and Dundas & Byrne 2010, derived on the page). Convert both fluxes
    to µm of ice a sol: kg m⁻² s⁻¹ × sol / `ICE_DENSITY` × 10⁶, with a
    sol of 88 775.244 s (Definition: the Martian solar day) and
    `ICE_DENSITY` = 916.72 kg m⁻³ (Source: ice Ih at its normal
    melting point, as `eos.rs:747` cites it; that constant is private
    to `eos`, so the test keeps its own with the same citation). Assert
    the Penman share `η A / L` > 62 and the limit < 43. Print both
    (the page, in µm of water: 348 and 1.8). The test constants carry
    their doc comments like the file's other test constants.

- [ ] **Step 2: Run them; they fail to compile**

  Run:

  ```bash
  cargo nextest run -p science -E 'test(transfer_velocity) | test(the_limit) | test(mars_sublimation)'
  ```

  Expected: compile error, `evaporation_limit` not found.

- [ ] **Step 3: Implement**

  The constants with the spec's `Source:` doc comments (copy them from
  the spec's "Where the code goes"). `bulk_limit`: `None` where
  `Saturation::at(t, ..)` is `None`; `q_s =
  Saturation::at(Kelvin(t.0 + difference), ..).map_or(1.0, |s| s.q)`;
  the dry air's molar mass as `Saturation::at` takes it (`h2o: 0.0`);
  returns `ρ_a × velocity × (q_s − MOIST_RELATIVE_HUMIDITY × q*(t))`.
  `evaporation_limit`'s doc cites the law, Siler, Roe, Armour & Feldl
  2018 Eq. 2 and Richter & Xie 2008 Eq. 2, and the `q*_s = 1`
  continuation (study 51 § 7.5).

- [ ] **Step 4: Run them; they pass**

  Same command. Expected: 4 passed.

- [ ] **Step 5: Commit**

  `feat(science): bound evaporation by the bulk formula` with `Refs:
  #937`.

### Task 2: The water cycle takes the limit, and the refit

**Files:**

- Modify: `crates/science/src/energy_balance/moisture.rs` (`WaterInputs`
  `:352`, `Water` `:378`, `water_cycle` loop `:675-697`,
  `AVAILABLE_SHARE` `:80-86`, module doc `:1-56`)
- Modify: `crates/science/src/energy_balance/moisture_tests.rs`
  (`inputs()` `:382`, `with_ocean()` `:812`, `available_share_gives_earth_80` `:825`)
- Modify: `crates/science/README.md:263`,
  `docs/science/precipitation.md` (every "not yet in the engine" of the
  limit, the Departures item of the limit)

**Interfaces:**

- Consumes: Task 1's `bulk_limit`, `TRANSFER_VELOCITY`,
  `SURFACE_AIR_DIFFERENCE`.
- Produces: `WaterInputs::transfer_velocity: f64` (m s⁻¹);
  `Water::limited: usize`; `AVAILABLE_SHARE` = 0.579.

- [ ] **Step 1: Write the failing tests**

  - `an_infinite_velocity_leaves_the_penman_share`: Earth's profile,
    `with_ocean` but `transfer_velocity: f64::INFINITY`: `limited` = 0,
    no NaN, and every `evaporation[b][s]` equals `efficiency[b][s] ×
    available[b][s] / latent_heat(Kelvin(band_mean(&profile, b, s)))`
    bit for bit (`band_mean`, `moisture_tests.rs:397`, is the cycle's
    own land and sea mix; on Earth the cap does not bind and no
    band-step is clamped).
  - `available_share_gives_earth_80`: unchanged body, now with
    `with_ocean` passing `TRANSFER_VELOCITY`; add `println!` of
    `water.limited`, `assert!(water.limited > 0)` (the page: the limit
    binds on Earth, study 51 § 6.2), `assert_eq!(water.bounded, 0)`
    stays.
  - The other tests built on `with_ocean` now run the limit and must
    still pass unchanged: `the_equatorial_evaporation_minimum` (108.2
    against 123.6 W m⁻² in the probe), `the_ocean_leaves_p_minus_e`
    (`net` does not read `E`), `available_is_bounded_at_zero` (`bounded`
    counts before the limit) and the short-transport panic test
    (`:918`).

- [ ] **Step 2: Run them; they fail**

  Run: `cargo nextest run -p science moisture::tests`
  Expected: compile error on `transfer_velocity` / `limited`.

- [ ] **Step 3: Implement**

  - `WaterInputs` gains `transfer_velocity: f64`, doc: "`TRANSFER_VELOCITY`
    in the engine; `f64::INFINITY` reproduces a model without the limit
    (study 44's)". `inputs()` passes `f64::INFINITY`; `with_ocean()`
    passes `TRANSFER_VELOCITY` (so every test built on `inputs()`
    keeps study 44's model unchanged).
  - In the `A` loop: `let penman = eta * a / latent_heat(t);` then the
    limit `bulk_limit(t, inputs.pressure, inputs.air,
    inputs.transfer_velocity, SURFACE_AIR_DIFFERENCE.0)`, `Some`
    wherever `eta` is. Where `limit < penman`: `E = limit`, `latent_total
    += latent_heat(t) * limit`, `limited += 1`; otherwise `E = penman`
    and `latent_total += eta * a` as today, so a band-step the limit
    does not touch stays bit for bit what engine 21 gives.
  - `Water::limited: usize`, doc like `bounded`'s.
  - `AVAILABLE_SHARE` → `Fraction::new(0.579)`, its `Calibration:`
    comment per the spec (0.578693, 80.024 W m⁻², with the ocean's share
    and the limit, Trenberth, Fasullo & Kiehl 2009, link
    `precipitation.md#calibrations`).
  - Module doc and `water_cycle` doc: the limit, its departure removed
    from the list.
  - Docs: `crates/science/README.md:263` (0.579, the limit);
    `precipitation.md` removes "not yet in the engine" from the limit's
    text and says the engine applies it.

- [ ] **Step 4: Run the science tests**

  Run: `cargo nextest run -p science`
  Expected: all pass; `available_share_gives_earth_80` prints `L⟨E⟩`
  80.024 and `limited` 204.

- [ ] **Step 5: Commit**

  `feat(science): limit the water cycle's evaporation and refit the share`
  with `Refs: #937`.

### Task 3: The engine wires it, version 22

**Files:**

- Modify: `crates/system/src/planet/chain.rs:383-393`
- Modify: `crates/system/src/planet/climate/record.rs:742-870`
- Modify: `crates/system/src/planet/codes.rs:474-530`
- Modify: `crates/system/src/lib.rs:40-85`, `crates/system/README.md:141-196`
- Modify: `crates/timeline/src/planet.rs:590-597` (doc of `available`)
- Test: `crates/regression/tests/planets.rs:1502-1600, 1634-1700`

**Interfaces:**

- Consumes: `TRANSFER_VELOCITY`, `Water::limited`.
- Produces: `codes::ZONAL_WATER_LIMITED = "planet.surface.zonal.water.limited"`.

- [ ] **Step 1: Write the failing tier-2 test**

  In `the_water_node_cites_its_causes`: add `"limited"` to the listed
  water nodes; the `limited` node's causes are the profile, the
  pressure, the dry gases, `efficiency` and `available`; `capped`,
  `clamped` and the `zonal.water` node each cite `limited`. Update the
  test's doc comment. In `the_earth_like_water_cycle`, print
  `limited` with the test's `cause("limited")` (`planets.rs:1712`).

- [ ] **Step 2: Run it; it fails**

  Run: `cargo nextest run -p regression the_water_node_cites_its_causes`
  Expected: FAIL, no `limited` node.

- [ ] **Step 3: Implement**

  - `chain.rs`: `transfer_velocity: TRANSFER_VELOCITY`.
  - `codes.rs`: `ZONAL_WATER_LIMITED`, doc like `ZONAL_WATER_BOUNDED`'s
    ("band-steps where the bulk formula bounded `E` below the Penman
    share"); add it to the `ZONAL_WATER` doc's list.
  - `record.rs`: after `available`, record `limited =
    BandSteps(cycle.water.limited)` from `[profile, pressure, dry gases…,
    efficiency, available]`; add `limited.node()` to `capped`'s,
    `clamped`'s and the final `from`. Update the `water_nodes` doc.
  - `lib.rs`: drop "; 20 is #937's" from entry 21 (`:84`); add entry
    22, "the water cycle's evaporation is bounded by the bulk formula
    (#937), and `AVAILABLE_SHARE` is refit to 0.579";
    `EngineVersion(22)`. There is no 20: #957 took 21 first.
  - `crates/system/README.md`: "Versions" (`:195`) says 22 since #937
    and drops "20 being #937's"; the `.water.limited` node next to
    `.water.bounded` (`:142`).
  - `timeline/src/planet.rs`: the `available` doc says the potential
    evaporation is `min(η A / L, evaporation_limit)`.
  - The census (`climate_census.rs`) reads the timeline's
    `ZonalWater`, which has no `limited`, and no cause graph: leave it;
    it already prints the zonal shape against ICOADS, rerun in Task 4.

- [ ] **Step 4: Run tiers 1 and 2, then the CI**

  Run: `mise run ci`
  Expected: green within the budgets.

- [ ] **Step 5: Commit**

  `feat(system): wire the evaporation limit, engine 22` with `Refs:
  #937`.

### Task 4 (main session): end of branch

The repository's end of branch: `mise run test:heavy` (census, then the
oracle on `develop` from a detached worktree after warning mapgen1 and
mapgen3), the end-of-branch agents, the PR with the calibration heading
(`AVAILABLE_SHARE` 0.5015 → 0.579) and `Closes #937`.
