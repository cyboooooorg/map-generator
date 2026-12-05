# Sublimation of the snowpack (#979) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the snowpack loses snow by free-convection sublimation below
0 °C, so trace snowfall on cold, thin-air worlds no longer makes
perennial ice.

**Architecture:** a new `science::transport` gives the viscosity and the
vapour diffusivity of a dry air; `science::surface::sublimation` turns
them into Schorghofer's (2020) flux and a per-planet table of a step's
expected sublimation; `SnowStep` carries that loss, `snow_year` removes
it with the melt; `world::surface::fields` builds the table once per
world.

**Tech Stack:** Rust workspace, `cargo nextest` tiers, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-12-05-snowpack-sublimation-design.md`
(read it first, with study 50 § 2.5 on the Wiki and the page's "Snow
that turns to vapour").

## Global Constraints

- Every number in `science` and `world` has a doc comment starting with
  `Source:`, `Calibration:` or `Definition:` (tier-1 guardrail). No
  calibration is planned: every value below has a source.
- Port from the sources as given in study 50 § 2.5; quote the source in
  each `Source:`. Local copies, read-only: `~/Downloads/979/`
  (`the-properties-of-gases-and-liquids.pdf` = Poling 5th ed.,
  `CR_MIKE.pdf` = Wilke 1950, `document.pdf` = Fuller 1966), and
  Svehla's report at
  `/private/tmp/claude-501/-Users-cyborg-Developer-map-generator/551778f6-f45e-44d3-81d5-ae026b2263f6/scratchpad/svehla/svehla.pdf`
  (scanned; Table I(a) is on PDF pages 22-26, the printed page plus 2).
  Render pages to PNG, never write next to the sources:

  ```bash
  S=/private/tmp/claude-501/-Users-cyborg-Developer-map-generator/551778f6-f45e-44d3-81d5-ae026b2263f6/scratchpad
  swift "$S/render.swift" "$S/svehla/svehla.pdf" <outdir> 1400 <pages…>
  ```

- `world` never reads the central object's kind and sends nothing back
  to the system engine. No random draw, no I/O in domain crates.
- No world or system generated outside tier 3.
- Reuse: `science::water::sublimation_pressure`, the gas molar masses
  and `PartialPressures::molar_mass` of `science::radiation::gases`,
  `MOLAR_GAS_CONSTANT`. One code path per value.
- Commits: Conventional Commits, English, the attribution lines of the
  session; `mise run ci` green before each commit that touches code.

## Review Focus

1. An air with water vapour among its partial pressures: the transport
   properties use the dry air, renormalised (test in Task 1).
2. An air of only CH₄ or NH₃ (lighter than vapour): flux 0, no NaN
   (Task 2).
3. Surface pressure at or below the vapour pressure over ice (thin air
   near 0 °C, or zero pressure): the step's sublimation is unbounded
   and the pack empties, no NaN or panic (Tasks 2 and 3).
4. A step mean outside the table's range (very cold, or above 0 °C):
   0 below the range's floor where the flux underflows, the cold tail
   only above (Task 2).
5. A world with a water cycle but zero pressure partial sums (all
   partial pressures 0): `Sublimation::new` does not divide by zero
   (Task 2).

---

### Task 1: gas transport properties (`science::transport`)

**Files:**

- Create: `crates/science/src/transport.rs`, `crates/science/src/transport_tests.rs`
- Modify: `crates/science/src/lib.rs` (declare the module)

**Interfaces:**

- Produces:
  - `pub fn viscosity(gas: Gas, t: Kelvin) -> f64` (Pa s), one gas.
  - `pub fn air_viscosity(air: &PartialPressures, t: Kelvin)`
    `-> Option<f64>` (Pa s), Wilke over the dry gases; `None` when the
    dry partial pressures are all 0.
  - `pub fn vapour_diffusivity(air: &PartialPressures, t: Kelvin,`
    `p: Pascal) -> Option<f64>` (m² s⁻¹), Blanc over the dry gases;
    `None` likewise.
  - `pub enum Gas { N2, Co2, Ch4, Nh3, So2, O2, Ar, H2o }` (none exists
    in `science`), with its molar mass from the existing
    `radiation::gases::*_MOLAR_MASS` constants (`AR_MOLAR_MASS`
    included).

Values (study 50 § 2.5):

- Chapman-Enskog: η × 10⁶ (poise) = 26.693 √(M T) / (σ² Ω), M in g/mol,
  σ in Å (Svehla 1962 Eq. 1); Ω = A T*^−B + C e^(−D T*) + E e^(−F T*),
  A..F = 1.16145, 0.14874, 0.52487, 0.77320, 2.16178, 2.43787,
  T* = T/(ε/k) (Poling Eq. 9-4.3).
- σ (Å), ε/k (K), Svehla Table I(a): N₂ 3.798, 71.4; CO₂ 3.941, 195.2;
  H₂O 2.641, 809.1; CH₄ 3.758, 148.6; NH₃ 2.900, 558.3; SO₂ 4.112,
  335.4; O₂ 3.467, 106.7; Ar 3.542, 93.3.
- Wilke (Poling Eqs. 9-5.13, 9-5.14).
- Burgess (2024) ln D[cm² s⁻¹ at 101.325 kPa] = A + B/T + C ln T:
  H₂O-N₂ −10.324, −84.181, 1.620; H₂O-CO₂ −10.298, −180.060, 1.597.
  O₂ and Ar use N₂'s. D ∝ 1/p.
- Fuller (Poling Eq. 11-4.4) only as the ratio D(H₂O-X)/D(H₂O-ref):
  CH₄ and NH₃ to N₂, SO₂ to CO₂; volumes (Table 11-1) H₂O 13.1, N₂ 18.5,
  CO₂ 26.9, NH₃ 20.7, SO₂ 41.8, CH₄ = C 15.9 + 4 × H 2.31.
- Blanc: 1/D = Σ x_j / D_j over the dry gases (Poling Eq. 11-7.4).
- The dry air: the partial pressures without `h2o`, as
  `PartialPressures::dry` (`radiation/gases.rs:217`, private: make it
  `pub(crate)` rather than write a second one). `molar_mass()` counts
  the vapour, so the dry molar mass comes from the dry pairs. An air
  whose dry partial pressures are all 0 has no transport properties:
  return `None` from the air functions (the caller of Task 2 treats it
  as unbounded sublimation).

- [ ] **Step 1: Write the failing tests** in `transport_tests.rs`:
  - `nitrogen_viscosity_matches_lemmon_jacobsen`: `viscosity(N2, 300 K)`
    within 2 % of 17.877e-6 Pa s (Lemmon & Jacobsen 2004, Table V; their
    stated uncertainty 2 %).
  - `carbon_dioxide_viscosity_matches_fenghour`: `viscosity(Co2, 300 K)`
    within 2 % of Fenghour et al.'s (1998) zero-density value at 300 K,
    read in the paper's table (not recomputed from its equation: the
    research recomputation restored lost signs, about 15.01e-6).
  - `svehla_table_iii_is_reproduced`: N₂ and CO₂ at two temperatures of
    Svehla's Table III, within 1 % (read the values from the PDF; the
    table's collision integrals are tabulated, ours are Neufeld's fit,
    0.064 % average deviation). Cite page and row in the test.
  - `air_viscosity_matches_lemmon_jacobsen`: air as 0.7812 N₂, 0.2096 O₂,
    0.0092 Ar at 300 K within 2 % of 18.523e-6.
  - `water_vapour_is_left_out_of_the_air`: the same air plus 0.01 bar of
    H₂O gives the same viscosity and diffusivity.
  - `vapour_diffusivity_matches_its_sources` (the TN prints no table of
    Hellmann's values, so the plan's `burgess_values_are_reproduced`
    became this; user, 2026-12-05): H₂O in pure CO₂ at 101 325 Pa
    against Hellmann (2019, Fluid Phase Equilib. 485, 251) Table 4,
    column `x1 → 0`, rows 250, 273.15 and 298.15 K, with
    `D = ρ_m D × R T / p`; H₂O in pure N₂ against the single 298 K value
    the TN prints (Table 1a, 0.254 cm² s⁻¹). Tolerance: the TN's 2-3 %,
    at 3 %. Below 250 K the fit is extrapolated (a departure).
  - `diffusivity_scales_as_inverse_pressure`.
  - `blanc_of_one_gas_is_that_gas`.
  - `air_of_nothing_has_no_properties`: all partial pressures 0, or
    only `h2o` → `None` from both air functions.
- [ ] **Step 2: Run** `cargo nextest run -p science transport` — FAIL
  (module missing).
- [ ] **Step 3: Implement** the functions above.
- [ ] **Step 4: Run** the tests — PASS; `mise run ci` green.
- [ ] **Step 5: Commit** `feat(science): add gas viscosity and vapour diffusivity`
  (`Refs: #979`).

### Task 2: free-convection flux and the step table (`science::surface::sublimation`)

**Files:**

- Create: `crates/science/src/surface/sublimation.rs`, `crates/science/src/surface/sublimation_tests.rs`
- Modify: `crates/science/src/surface/mod.rs` (module, re-exports)

**Interfaces:**

- Consumes: Task 1's `air_viscosity`, `vapour_diffusivity`;
  `science::water::sublimation_pressure`.
- Produces:
  - `pub const FREE_CONVECTION: f64 = 0.14;` (`Source:` Schorghofer
    2020, § 2.2 and Table 2, after Mills 2001).
  - `pub fn free_convection_flux(t: Kelvin, p: Pascal,`
    `air: &PartialPressures, g: MetrePerSecondSquared) -> f64`
    — kg m⁻² s⁻¹; `f64::INFINITY` when `sublimation_pressure(t) >= p`;
    0 when Δρ/ρ ≤ 0 (Eq. 18).
  - `pub struct Sublimation` with
    `pub fn new(p: Pascal, air: &PartialPressures,`
    `g: MetrePerSecondSquared) -> Sublimation`
    and `pub fn step_mm(&self, celsius: f64, days: Day) -> f64` — the
    expected sublimation over a step, mm of water (1 kg m⁻² = 1 mm).

Formula (Schorghofer 2020 Eq. 19, Sc = ν/D):
`E = C · D · (Δρ/ρ · g / ν²)^(1/3) · (ν/D)^(1/3) · ρ_w`,
`Δρ/ρ = (M − M_w) p_w / (M p − (M − M_w) p_w)`, `ρ_w = p_w M_w / (R T)`,
`ν = η / ρ`, `ρ = p M / (R T)`, M the dry air's molar mass.

`step_mm`: `days × 86 400 s × E_cold(celsius)`, where `E_cold(μ)` is
the expectation of `E(T)·1(T < 0 °C)` over the logistic of mean μ and
σ = `snowpack::SIGMA` (scale `snowpack::scale()`; make it `pub(crate)`).
The table: `E_cold` tabulated at construction on a grid of μ, linear
interpolation; above the grid's top use the direct value; below its
floor 0. Grid range, step and the quadrature's points are `Definition:`
constants chosen so the interpolation error is under 1 % (Step 1 test).
If `E` is infinite anywhere on the cold side with positive weight, the
step's value is `f64::INFINITY`.

- [ ] **Step 1: Write the failing tests:**
  - `air_lighter_than_vapour_does_not_sublimate`: pure CH₄ at 1 bar,
    250 K → 0.0.
  - `vapour_at_the_surface_pressure_is_unbounded`: CO₂ at 100 Pa,
    272 K → `INFINITY`; zero pressure → `INFINITY`.
  - `below_chittenden_lab_rate`: pure CO₂, 258.15 K (−15 °C),
    `STANDARD_GRAVITY` (a chamber on Earth), at 600 Pa and at 1000 Pa
    (the chamber's pressure was not read, "Mars pressure" only: the
    test brackets it): less than 0.68 mm h⁻¹ (Chittenden et al. 2008,
    0.68 at zero wind, about 1 % RH, abstract) and more than 0.68 / 10
    ("4-10 times higher than predicted by theory", same source).
  - `earth_snow_same_order_as_alaska`: air (0.7808 N₂, 0.2095 O₂,
    0.0093 Ar), 101 325 Pa, −10 °C, `STANDARD_GRAVITY`: between 0.08 / 3 and
    0.15 × 3 mm d⁻¹ (Stockert et al. 2025, 0.08-0.15 mm d⁻¹, wind and
    humid air: same order).
  - `table_matches_direct_quadrature`: `step_mm` within 1 % of the
    direct quadrature on a sweep of μ from −120 to +5 °C on Mars's air
    (0.9532 CO₂, 0.027 N₂, 0.016 Ar at 610 Pa, 3.71 m s⁻²) and Earth's.
  - `no_sublimation_without_cold_days`: μ = +40 °C → 0 (or below 1e-9).
  - `empty_air_does_not_panic`: all partial pressures 0 →
    `step_mm` is `INFINITY`, no panic.
- [ ] **Step 2: Run** `cargo nextest run -p science sublimation` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** — PASS; `mise run ci` green.
- [ ] **Step 5: Commit**
  `feat(science): add the free-convection sublimation of snow`
  (`Refs: #979`).

### Task 3: the pack loses its sublimation (`science::surface::snowpack`)

**Files:**

- Modify: `crates/science/src/surface/snowpack.rs` (`SnowStep`,
  `snow_year`, module doc), `crates/science/src/surface/snowpack_tests.rs`

**Interfaces:**

- Consumes: Task 2's `Sublimation::step_mm` (callers fill the field).
- Produces: `SnowStep { celsius, precipitation_mm, sublimation_mm: f64, days }`;
  `snow_year(steps, window)` unchanged in signature.

In each step: `pack += snowfall; loss = melt + sublimation_mm;
pack -= pack.min(loss)`; the share of a step that empties is
`min(1, (start + snowfall) / loss)` (0 when `loss` is infinite).

- [ ] **Step 1: Write the failing tests:**
  - `sublimation_beyond_snowfall_leaves_no_ice`: twelve steps at
    −60 °C, 0.1 mm of snow each, `sublimation_mm` 1.0 each → not
    perennial, `snow_days` < window.
  - `unbounded_sublimation_empties_the_pack`: `sublimation_mm =
    INFINITY` on every step → not perennial, 0 snow days, no NaN.
  - existing tests updated with `sublimation_mm: 0.0` keep their
    expectations (`a_cold_wet_year_is_perennial` unchanged).
- [ ] **Step 2: Run** `cargo nextest run -p science snowpack` — FAIL.
- [ ] **Step 3: Implement**; update the module doc (the loss is melt plus
  sublimation, study 50 § 2.5).
- [ ] **Step 4: Run** — PASS.
- [ ] **Step 5: Commit** `feat(science): let the snowpack sublimate`
  (`Refs: #979`). The new field breaks the two other constructions
  (`crates/world/src/surface/fields.rs` `year()`,
  `crates/regression/tests/climate_census.rs` near line 567): set
  `sublimation_mm: 0.0` there in this task, no change of behaviour, so
  `mise run ci` stays green; Task 4 wires them.

### Task 4: wire the world and the census, bump the world engine

**Files:**

- Modify: `crates/world/src/surface/fields.rs` (`Evaporation` gains
  `sublimation: Sublimation`, built where `Evaporation` is built, from
  `Pascal::from(forcing.pressure)`, the dry `air`, `forcing.gravity`;
  `year()` fills `sublimation_mm` with
  `evaporation.sublimation.step_mm(celsius[s], days)`)
- Modify: `crates/regression/tests/climate_census.rs` near line 567 (a
  tier-3 census, `#[ignore = "heavy…"]`): one `Sublimation` per world,
  built from the `pressure` and `air` it already reads and
  `climate.gravity`, before the cell loop
- Modify: `crates/world/src/lib.rs:36` `ENGINE_VERSION` 8 → 9 (10 if
  #634 is on main first: check `git log origin/main` before)
- Modify: `docs/science/surface-layers.md`, "In the app" → "Seasonal
  snow" and "Material" (the pack loses its sublimation; world engine
  version), "Where it departs from the science" (no wind, no diurnal
  cycle, dry far field, lower bound) (the repo keeps no
  CHANGELOG).

- [ ] **Step 1:** replace the two `sublimation_mm: 0.0` of Task 3 with
  the table; grep `SnowStep {` to be sure no other construction exists.
- [ ] **Step 2:** `mise run ci` green (tier 2 included: a world-engine
  bump may invalidate pinned regression values; update only those that
  pin the engine version or the ice share, and say which in the commit
  body).
- [ ] **Step 3: Commit**
  `fix(world): sublimate the snowpack before calling ice perennial`
  (`Closes: #979`).

### Task 5: end-of-branch checks (main session)

- [ ] Vegetation fit untouched: `AI_HALF` 0.135 and `AI_SLOPE` 4.23 in
  `crates/science/src/surface/vegetation.rs`, study 50 appendix scripts
  unchanged (the fit reads WorldClim and CGLS, not the engine).
- [ ] Tier-3 census (`mise run test:heavy`): perennial ice of the
  reference Earth-like worlds (21.0 % before; Earth 12.5 %).
- [ ] `mise run ci`.
- [ ] `branch-reviewer`, `test-reviewer`, `science-coherence-checker` in
  parallel, then `issue-auditor`.
- [ ] Fixes, `mise run ci`.
- [ ] Warn mapgen1 and mapgen3, rebuild `develop`.
- [ ] Oracle and 2:1 projections (Mars-like, Earth-like) from a detached
  worktree.
- [ ] PR via `pr-shepherd`, with the `mise run test:heavy` output.
