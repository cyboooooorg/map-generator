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
`zonal.water.limited` cause node and takes engine version 20.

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
- `ENGINE_VERSION` = 20 (reserved for #937).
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
    q*(288)` within 1e-15 relative, `ρ_a = p M_dry / (R T)`.
  - `the_limit_continues_past_boiling_at_the_surface`: under
    `EARTH_DRY_AIR` at 1 atm, find by bisection the `T̄` where
    `e_s(T̄ + 0.76) = p_s` (between 370 and 374 K). At `T̄ + 0.1` (still
    `e_s(T̄) < p_s`) the limit is `Some` and equals `ρ_a V (1 − RH
    q*(T̄))`; at `T̄ − 1e-6` and `T̄ + 1e-6` it differs by less than 1e-6
    relative (no jump).
  - `mars_sublimation_is_bounded`: `air = PartialPressures { co2:
    0.006, ..` zero for the rest `}`, `p_s` = 600 Pa, `T̄` = 210 K, `A`
    = 55 W m⁻² (the page's illustration, a test input). A sol is
    88 775.244 s (Definition: the Martian solar day, Allison & McEwen
    2000); µm of water a sol = kg m⁻² s⁻¹ × sol × 1000. Assert the
    Penman share `η A / L` > 62 and the limit < 43 (Source: Naar et al.
    2026 p. 16 and Dundas & Byrne 2010, 43–62 µm a sol, derived on the
    page). Print both (the page: 348 and 1.8).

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
    available[b][s] / latent_heat(t)` bit for bit (`t` the band-step's
    land and sea mean; on Earth the cap does not bind and no band-step
    is clamped).
  - `available_share_gives_earth_80`: unchanged body, now with
    `with_ocean` passing `TRANSFER_VELOCITY`; add `println!` of
    `water.limited`, `assert!(water.limited > 0)` (the page: the limit
    binds on Earth, study 51 § 6.2), `assert_eq!(water.bounded, 0)`
    stays.
  - `the_equatorial_evaporation_minimum` (#943): runs through
    `with_ocean`, so it now has the limit; leave it, it must still pass
    (108.2 against 123.6 W m⁻² in the probe).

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
    inputs.transfer_velocity, SURFACE_AIR_DIFFERENCE.0)`; `E =
    penman.min(limit)`, `limited += 1` where `limit < penman`;
    `latent_total += latent_heat(t) * E`. The limit is `Some` wherever
    `eta` is.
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

### Task 3: The engine wires it, version 20

**Files:**

- Modify: `crates/system/src/planet/chain.rs:383-393`
- Modify: `crates/system/src/planet/climate/record.rs:742-870`
- Modify: `crates/system/src/planet/codes.rs:474-530`
- Modify: `crates/system/src/lib.rs:40-83`, `crates/system/README.md:141-182`
- Modify: `crates/timeline/src/planet.rs:590-597` (doc of `available`)
- Test: `crates/regression/tests/planets.rs:1502-1600, 1634-1700`
- Modify: `crates/regression/tests/climate_census.rs:158-215`

**Interfaces:**

- Consumes: `TRANSFER_VELOCITY`, `Water::limited`.
- Produces: `codes::ZONAL_WATER_LIMITED = "planet.surface.zonal.water.limited"`.

- [ ] **Step 1: Write the failing tier-2 test**

  In `the_water_node_cites_its_causes`: add `"limited"` to the listed
  water nodes; the `limited` node's causes are the profile, the
  pressure, the dry gases, `efficiency` and `available`; `capped`,
  `clamped` and the `zonal.water` node each cite `limited`. Update the
  test's doc comment. In `the_earth_like_water_cycle`, print
  `limited`.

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
  - `lib.rs`: entry 20, "the water cycle's evaporation is bounded by
    the bulk formula (#937), and `AVAILABLE_SHARE` is refit to 0.579";
    `EngineVersion(20)`.
  - `crates/system/README.md`: version 20, the `.water.limited` node
    next to `.water.bounded`.
  - `timeline/src/planet.rs`: the `available` doc says the potential
    evaporation is `min(η A / L, evaporation_limit)`.
  - `climate_census.rs`: print each sea planet's limited band-steps
    (`limited` node or `water.limited` as the census reads the cycle).

- [ ] **Step 4: Run tiers 1 and 2, then the CI**

  Run: `mise run ci`
  Expected: green within the budgets.

- [ ] **Step 5: Commit**

  `feat(system): wire the evaporation limit, engine 20` with `Refs:
  #937`.

### Task 4 (main session): end of branch

The repository's end of branch: `mise run test:heavy` (census, then the
oracle on `develop` from a detached worktree after warning mapgen1 and
mapgen3), the end-of-branch agents, the PR with the calibration heading
(`AVAILABLE_SHARE` 0.5015 → 0.579) and `Closes #937`.
