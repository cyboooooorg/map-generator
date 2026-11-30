# Gas Heat Capacity with Temperature (#828) Implementation Plan

> **For agentic workers:** executed by `science-fixer` (opus), test
> first, on its own branch and worktree. Steps use checkbox (`- [ ]`)
> syntax for tracking.

**Goal:** every gas of the column and of the energy balance takes its
heat capacity at the temperature where it is used, from the NIST-JANAF
tables, instead of its 298.15 K value.

**Architecture:** a new child module of `radiation::gases` holds the
eight JANAF columns and one lookup, linear between rows, held at the
100 K row below and the 6000 K row above. The mixture's heat capacity
takes a temperature; the column reads it at each step, the energy
balance at the `t` its caller already holds.

**Tech Stack:** Rust, `science` and `system` crates, nextest tiers.

**Spec:** `docs/science/gas-heat-capacity.md` (§ The tables, § The dry
adiabat, § In the app), Wiki study 45, issue #828 and the user's comment
there (2026-11-30).

## Global Constraints

- Branch `feat/gas-heat-capacity-temperature` from `origin/main`
  (fd59bca8 or later), worktree `../map-generator-cp`.
- Data: the JANAF text tables, `https://janaf.nist.gov/tables/<id>.txt`:
  C-095 CO₂, N-023 N₂, O-029 O₂, C-067 CH₄, H-083 NH₃, O-034 SO₂,
  Ar-001 Ar, H-064 H₂O. Download them into the scratchpad (never into
  the repository), keep the `Cp` column of every row from 100 K to
  6000 K (drop the 0 K row), copy the digits as printed.
- Every array and constant added starts its doc comment with `Source:`
  (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J. Phys.
  Chem. Ref. Data Monograph 9, table id, URL, read date) or
  `Definition:`. No other number.
- Interpolation linear in `T` between rows; below 100 K the 100 K row,
  above 6000 K the 6000 K row (user's choice, study 45 § 2).
- Temperatures read (user's choice, study 45 § 4): the column's dry
  adiabat and the water, CO₂ and N₂ pseudo-adiabats at each step's
  temperature (condensable and rest of the air alike); `Columns::of` and
  `diffusion` at the `t` passed by `ClimateBody::annual(t, air)` and
  `ClimateBody::zonal(t, air)`; Earth's reference in the diffusion
  ratio at 298.15 K.
- `system::ENGINE_VERSION` 7 → 8. The main session warns mapgen3 before
  the commit that changes it; do it in the last task only.
- Tier 1: each test under 10 s, the tier under its 2 min budget.
- Never write in `~/Developer/cyboooooorg/map-generator`. No `npm ci`,
  no `web:check` in the worktree.

## Review Focus

1. A temperature exactly on a row (298.15, 300, 250 where present) must
   return the row, not a blend with its neighbour.
2. NaN or negative temperature into the lookup: hold the 100 K row
   (treat as below the table), never panic or return NaN.
3. A table row duplicated in temperature (JANAF prints 298.15 and 300):
   the search must not divide by a zero-width interval.
4. An air with no dry gas still falls back to N₂, now N₂ at `T`.
5. The argon override used by `balance_tests` (`AR_HEAT_CAPACITY_OVERRIDE`)
   must keep working: argon stays a constant 20.786.

Each line has its test in Task 1 (1–3) or Task 2 (4–5).

---

### Task 1: The JANAF tables and the lookup

**Files:**

- Create: `crates/science/src/radiation/gases/heat_capacity.rs`
- Modify: `crates/science/src/radiation/gases.rs` (declare
  `pub mod heat_capacity;`, replace the seven `*_HEAT_CAPACITY` constants
  at lines 349–372, `dry_heat_capacity` and `dry_molar_heat_capacity`
  at 119–162)
- Test: `crates/science/src/radiation/gases/heat_capacity.rs` (`mod tests`)

**Interfaces:**

- Produces:
  - `pub enum HeatGas { N2, Co2, Ch4, Nh3, So2, O2, H2o }` (argon apart,
    constant);
  - `pub fn molar_heat_capacity(gas: HeatGas, temperature_k: f64) -> f64`,
    J/(mol·K);
  - `pub const AR_HEAT_CAPACITY: f64 = 20.786;` kept, its comment now
    citing Ar-001 (constant over the whole table);
  - `PartialPressures::dry_heat_capacity(&self, temperature: Kelvin) -> f64`
    (J kg⁻¹ K⁻¹);
  - `PartialPressures::dry_molar_heat_capacity(&self, temperature_k: f64, argon: f64) -> f64`.
  - The old `N2_HEAT_CAPACITY` … `O2_HEAT_CAPACITY` are removed; their
    users move to `molar_heat_capacity(gas, t)`.

- [ ] **Step 1: Write the failing tests** in `heat_capacity.rs`, expected
  values from the page's table (`docs/science/gas-heat-capacity.md`,
  § The tables), never from the code:

```rust
#[test]
fn rows_are_returned_as_printed() {
    // every cell of the page's table: 8 gases × 100, 200, 298.15, 500, 1000, 2000 K
    assert_eq!(molar_heat_capacity(HeatGas::Co2, 298.15), 37.129);
    assert_eq!(molar_heat_capacity(HeatGas::Ch4, 298.15), 35.639);
    assert_eq!(molar_heat_capacity(HeatGas::H2o, 200.0), 33.349);
    // … the 45 other cells
}
#[test]
fn between_rows_is_linear() {
    let mid = (29.208 + 32.359) / 2.0; // CO₂, 100 and 200 K rows
    assert!((molar_heat_capacity(HeatGas::Co2, 150.0) - mid).abs() < 1e-12);
}
#[test]
fn outside_the_table_holds_the_end_rows() {
    // 50 K, 0 K, -1 K, NaN → the 100 K row; 7000 K → the 6000 K row (value read from the table file)
}
```

  Plus the check values (one test each, tolerance on the last printed
  digit; inputs: molar masses already in `gases.rs`, gravities from the
  NASA fact sheets as the page cites them, written in the test with
  their source):

  - `mars_dry_lapse_matches_forget_2013`: pure CO₂, 200 K, g = 3.73 →
    735.3 J kg⁻¹ K⁻¹ and 5.07 K/km (Forget et al. 2013: 5.05);
  - `titan_dry_lapse_matches_voyager`: pure N₂ at 94 K (held 100 K row),
    g = 1.354 → 1.30 K/km (Voyager: 1.31);
  - `venus_near_surface_lapse`: pure CO₂ at 737 K → 1142 J kg⁻¹ K⁻¹ and
    7.8 K/km with g = 8.87;
  - `earth_air_barely_moves`: `EARTH_DRY_AIR.dry_heat_capacity` at 288
    and 298.15 K differ by under 0.03 %, about 1011.

- [ ] **Step 2: Run them, expect a compile failure**
  (`cargo nextest run -p science heat_capacity`).

- [ ] **Step 3: Implement.** One `const` array of `(f64, f64)` rows per
  gas (`Source:` with its table id), `molar_heat_capacity` as a
  search for the bracketing rows; equal temperatures return the first
  row's value. Remove the Shomate constants of water from `column.rs`
  only in Task 2.

- [ ] **Step 4: Run them, expect PASS.**

- [ ] **Step 5: Commit**
  `feat(science): read the gases' heat capacity from the JANAF tables`.

### Task 2: The column reads c_p at each step's temperature

**Files:**

- Modify: `crates/science/src/radiation/column.rs` — `DryAir` (330–360)
  drops its `cp` field for `fn cp(&self, temperature_k: f64) -> f64`;
  `cp_without_co2` and `cp_without_n2` (401–470) take `temperature_k`;
  `co2_lapse` (513), `n2_lapse` (563), `lapse` (626) and `water_lapse`
  (640) pass their `t`; `steam_cp` (161) becomes
  `molar_heat_capacity(HeatGas::H2o, t)` and the Shomate constants
  (126–153) go.
- Modify: `crates/science/src/radiation/column_tests.rs:1345`,
  `crates/science/src/balance_tests.rs:545-546` (constants → lookup).
- Test: `crates/science/src/radiation/column_tests.rs`

**Interfaces:**

- Consumes: `molar_heat_capacity`, `HeatGas`, `dry_molar_heat_capacity(t, argon)`.
- Produces: nothing public.

- [ ] **Step 1: Failing tests** in `column_tests.rs`:
  - `dry_adiabat_reads_cp_at_its_temperature`: pure CO₂ `DryAir`, `lapse`
    at 737 K and at 200 K, each equal to `t R / c_p(CO₂, t)` (1e-12);
  - `co2_pseudo_adiabat_reads_its_cp_at_t`: `co2_lapse` at 170 K matches
    `pseudo_adiabat(…, cp_without_co2(170), c_p(CO₂, 170))`;
  - `steam_follows_h064`: vapour-holding `lapse` at 200 K uses 33.349;
  - `airless_rest_falls_back_to_nitrogen_at_t` (Review Focus 4);
  - the existing argon override test still passes (Review Focus 5).
- [ ] **Step 2: Run, expect failure.**
- [ ] **Step 3: Implement** as listed under Files.
- [ ] **Step 4: Run `mise run test:tier1`, expect PASS**; note the
  tier's time.
- [ ] **Step 5: Commit**
  `feat(science): read c_p at each step of the column`.

### Task 3: The energy balance reads c_p at its caller's temperature

**Files:**

- Modify: `crates/science/src/energy_balance/seasonal.rs:117`
  (`Columns::of(air, gravity, temperature: Kelvin)`),
  `crates/science/src/energy_balance/diffusion.rs:61`
  (`diffusion(air, rotation, temperature: Kelvin)`; the planet's `c_p`
  at `temperature`, Earth's at a new
  `pub const DIFFUSION_REFERENCE_TEMPERATURE: Kelvin = Kelvin(298.15)`,
  `Definition:` the JANAF standard temperature, where D_E's reference
  air was held by the user's choice, study 45 § 4).
- Modify callers: `crates/system/src/planet/climate/body.rs:355` and
  `:530` pass their `t`; `crates/science/src/energy_balance/annual_tests.rs:388`.
- Test: `crates/science/src/energy_balance/diffusion.rs` tests (or its
  `_tests.rs`), `seasonal_tests.rs`.

- [ ] **Step 1: Failing tests:**
  - `earth_keeps_d_e_at_the_reference`: `diffusion(EARTH_AIR, EARTH_SIDEREAL_DAY, 298.15 K) == D_E`;
  - `diffusion_scales_with_cp_at_t`: a 1 bar CO₂ air at 737 K over the
    same at 298.15 K equals `c_p(CO₂, 737) / c_p(CO₂, 298.15)`;
  - `air_column_reads_cp_at_t`: `Columns::of` land minus `C_SOLID` equals
    `dry_heat_capacity(t) p / g` at 200 K for pure CO₂.
- [ ] **Step 2: Run, expect failure.**
- [ ] **Step 3: Implement**, then the two `system` callers.
- [ ] **Step 4: Run `mise run test:tier1`, expect PASS.**
- [ ] **Step 5: Commit**
  `feat(science): read the energy balance's c_p at its temperature`.

### Task 4: Engine version, regression nets, docs

**Files:**

- Modify: `crates/system/src/lib.rs:53` (`EngineVersion(8)`, and a
  `/// 8:` line: the gases' heat capacity at their temperature, #828);
  tier-2 pins in `crates/regression` that move (update each with the
  measured value; a moved value is expected, a value that moves by more
  than the page predicts is reported, not pinned);
  `docs/science/gas-heat-capacity.md` § In the app (present tense: it is
  done, drop "Until then…" and the CH₄ WebBook note, keep the
  departures); any figure `mise run docs:figures` redraws;
  `.markdownlint-cli2.jsonc` adds this plan to its globs.

- [ ] **Step 1:** wait for the main session's go on the version (it
  warns mapgen3), then bump it.
- [ ] **Step 2:** `mise run test:tier2`; update the pins that moved,
  each listed with old → new in the report.
- [ ] **Step 3:** `mise run ci`, expect PASS; report tier 1's time.
- [ ] **Step 4:** `mise run test:heavy`, save the full output to the
  scratchpad for the PR description.
- [ ] **Step 5: Commit**
  `feat(system)!: move to engine 8 for the gases' heat capacity`
  with a `BREAKING CHANGE:` footer (stored systems are recomputed) and
  `Refs: #828`.
