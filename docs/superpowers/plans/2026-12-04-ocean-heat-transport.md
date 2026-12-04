# The ocean's share of the heat transport: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking. Repository rules
> (`CLAUDE.md`) override the skill: implementers run on sonnet except
> where a task is marked **hard (opus)**; no review subagent after each
> task (the implementer runs `mise run ci`); the end-of-branch agents
> review the whole branch once.

**Goal:** remove the divergence of the ocean's share of the poleward
transport (Held 2001, inside the Hadley cell) from the water cycle's
available energy `A`, refit `AVAILABLE_SHARE` to 0.5015, and record the
new causes (issue #943).

**Architecture:** the law lives in `science`
(`crates/science/src/energy_balance/moisture.rs`): `atmosphere_share`
(Held's Eq. 12) and `ocean_transport` (`F_O` per edge, an annual mean).
`water_cycle` reads `F_O` through a new `WaterInputs` field and subtracts
its divergence from `A`, bounded at 0. The system computes `F_O` once in
`chain.rs` and records `A`'s new causes and a `bounded` node in
`record.rs`. `P − E`, `x₀`, `h_T` and the temperatures are untouched.

**Tech Stack:** Rust workspace, `cargo nextest` via `mise run ci`.

**Spec:**
[docs/superpowers/specs/2026-12-04-ocean-heat-transport-design.md](../specs/2026-12-04-ocean-heat-transport-design.md).
Science: `docs/science/precipitation.md`, "How much of the heat the ocean
carries" and "The ocean's share of the transport";
[Wiki study 53](https://github.com/cyboooooorg/map-generator/wiki/53-ocean-heat-transport).

**Working reference:** the throwaway probe
`/private/tmp/claude-501/-Users-cyborg-Developer-map-generator/4953e59e-bb6e-4152-a4a1-6b177089ff6e/scratchpad/research/oht/calc/probe943_decided.patch`
(never commit it). The decided law is its `decided_b` block (lines
147–155): `y` from `|φ_e|`, `γ` from `Saturation::at` at the annual mean
edge temperature, `F_O = (1 − f_A) F̄`, `β` from the ice edge (`open`,
lines 131–135). Its `EXACT` loop (lines 164–187) is the refit of
`AVAILABLE_SHARE`; its `ICO` array (line 15) holds the ICOADS bands.
Every other variant in it was not taken.

## Global Constraints

- Every number in `science` (tests included) has a doc comment starting
  `Source:`, `Calibration:` or `Definition:`; tier 1 fails otherwise.
- Expected values in tier-1 tests come from sources, never from the
  code's output: `F_O`'s peak (1.11 PW at 12.8°) and the 24° N transport
  are not asserted anywhere.
- One code path per value: `F_O` is computed once (`ocean_transport`),
  `A` once (`water_cycle`); the cause nodes are built where the values
  are recorded.
- No switch in the engine to turn the ocean off; the study 44
  reproductions pass zeros, not a flag.
- `AVAILABLE_SHARE` = 0.5015, `LATENT_ROUNDING` stays 0.05 W m⁻².
- `ENGINE_VERSION` takes the next free number: 18 if `origin/main` is
  still at 17 when the task runs, else the next one.
- Tier 1: 10 s per test locally; the new tests reuse `earth_profile()`
  and solve nothing else heavy.
- Markdown passes markdownlint; `mise run docs:figures` is unchanged (no
  figure draws the water cycle).
- Every commit ends with the attribution footer after its `Refs: #943`:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and
  `Claude-Session: https://claude.ai/code/session_01NRxWVdciTecCe8JKgycSVq`.

## Review Focus

1. **A Hadley edge near the pole (slow rotators):** `y < 1` at most
   edges, a large `F_O`; expected: finite `A ≥ 0`, `bounded` counts the
   band-steps. Pinned by `available_is_bounded_at_zero` (Task 3) and
   `ocean_transport_on_a_wide_cell` (Task 2).
2. **An equatorial ice belt (`Edge::Belt`):** `F_O` = 0 inside the
   belt, nonzero outside within the cell. Pinned in
   `ocean_transport_stops` (Task 2).
3. **An edge past boiling** (`Saturation::at` is `None`): `F_O` = 0
   there, no NaN. Pinned by `ocean_transport_past_boiling` (Task 2), on
   the existing `boiling_equator()` helper.
4. **The southern hemisphere's sign:** `F_O` has the sign of `F̄` at
   every edge (southward in the south). Pinned in
   `the_ocean_dominates_near_the_equator` (Task 2).
5. **A wrong-length `ocean_transport` slice:** `water_cycle` asserts
   `ZONAL_EDGES` values (`assert_eq!`, a programming error, not a
   runtime case). Pinned by `a_short_ocean_transport_panics` (Task 3,
   `#[should_panic]`).

---

### Task 1: Merge main into the branch

**Files:** none edited unless the merge conflicts.

- [ ] **Step 1: Merge**

```bash
cd /Users/cyborg/Developer/mg-943
git fetch origin
git merge --no-ff origin/main -m "chore: merge main into feat/943-ocean-transport"
```

Expected: a clean merge (the branch holds only docs). On a conflict,
keep both sides' text and commit with the same message.

- [ ] **Step 2: Note the engine version on main**

Run: `grep -n "pub const ENGINE_VERSION" crates/system/src/lib.rs`
Expected: `EngineVersion(17)` (18 is then Task 3's number); if #934 has
merged and it reads 18, Task 3 takes 19.

- [ ] **Step 3: Run the pipeline**

Run: `mise run ci`
Expected: PASS, within the tier budgets.

---

### Task 2: Held's share and the ocean's transport in `science` — hard (opus)

**Files:**

- Modify: `crates/science/src/energy_balance/moisture.rs` (new functions
  after `evaporation_efficiency`, near line 275)
- Modify: `crates/science/src/energy_balance/seasonal.rs:457`
  (`ice_intervals` becomes `pub(super)`)
- Test: `crates/science/src/energy_balance/moisture_tests.rs`

**Interfaces:**

- Consumes: `Saturation::at(t, pressure, air) -> Option<Saturation>`,
  `Saturation::energy_slope()` (`moisture.rs:229`, `:264`);
  `seasonal::ice_intervals(edge: Edge) -> Vec<(f64, f64)>`;
  `seasonal::SEAWATER_HEAT_CAPACITY` (`seasonal.rs:78`); `edge_x(e)`
  (`moisture.rs:357`); `Profile::{edge_flux, edge_mean}`.
- Produces:
  - `pub fn atmosphere_share(y: f64, gamma: f64) -> f64`
  - `pub fn ocean_transport(profile: &Profile, ocean: Fraction, ice:
    Edge, pressure: Pascal, air: &PartialPressures, hadley: Radian) ->
    Vec<WattPerSquareMetre>` (`ZONAL_EDGES` values, south to north,
    W m⁻² over `2πa²` like `edge_flux`; `Edge` is `annual::Edge`).

The spec's `ocean_transport(inputs: &WaterInputs)` cannot be built: the
engine would need its output to construct the `WaterInputs` it reads.
The function takes its six inputs explicitly instead, and `WaterInputs`
gains no `ice` field (Task 3 adds only `ocean_transport`).

- [ ] **Step 1: Write the failing tests** in `moisture_tests.rs`, each
  constant with its doc comment:

```rust
/// Source: Held 2001, *J. Atmos. Sci.* 58, p. 946, "the atmosphere
/// transports 3/13 ≈ 23%" at y = 1/3 with γ = 1.
const HELD_THIRD: (f64, f64, f64) = (1.0 / 3.0, 1.0, 3.0 / 13.0);
/// Definition: the floating-point tolerance of a closed form, 1e-12.
const EXACT: f64 = 1e-12;
/// Source: Held 2001, p. 946: the ocean carries 77 % at 10°, so it
/// dominates equatorward of it, degrees.
const HELD_OCEAN_DOMINANT: f64 = 10.0;
/// Source: Trenberth & Caron 2001, *J. Climate* 14, p. 3433: the ocean
/// dominates from 0 to 17° N, degrees.
const TRENBERTH_CARON_CROSSOVER: f64 = 17.0;

#[test]
fn held_share_at_a_third() {
    let (y, gamma, share) = HELD_THIRD;
    assert!((atmosphere_share(y, gamma) - share).abs() < EXACT);
    // Definition: Eq. 12's ends.
    assert_eq!(atmosphere_share(0.0, 1.0), 0.0);
    assert!((atmosphere_share(1.0, 1.0) - 1.0).abs() < EXACT);
}

#[test]
fn ocean_transport_stops() {
    // Earth's profile and extent (`earth_annual(0.0).extent(...)`, as
    // `earth_profile` builds it): F_O = 0 at every edge with
    // |φ| ≥ Φ_w (30°).
    // Edge::Global: F_O = 0 everywhere.
    // Edge::Cap(sin 20°): F_O = 0 at every edge with |x| ≥ sin 20°,
    //   nonzero at some edge equatorward of it.
    // Edge::Belt(sin 10°): F_O = 0 at every edge with |x| ≤ sin 10°,
    //   nonzero at some edge between 10° and 30°.
}

#[test]
fn the_ocean_dominates_near_the_equator() {
    // share_e = F_O[e] / F̄[e], F̄ the annual mean of edge_flux[e].
    // Print γ at the edges 18..=27 (Held's ≈ 1; not asserted).
    // F_O[e].0.signum() == F̄[e].signum() wherever F_O[e] != 0 (both
    //   hemispheres).
    // share_e > 0.5 (Definition: dominant is more than half) at every
    //   edge with 0 < |φ_e| < HELD_OCEAN_DOMINANT.
    // The northern crossover (share = 0.5, linear in latitude between
    //   the last edge above and the first below) is within one edge
    //   spacing of TRENBERTH_CARON_CROSSOVER:
    //   |φ_c − 17| ≤ (BAND / cos 17°) in degrees.
}

#[test]
fn ocean_transport_past_boiling() {
    // On the profile boiling_band_evaporates_nothing builds
    // (profile_of(&boiling_equator().0, &earth_absorbed())): assert at
    // least one edge has Saturation::at(annual mean edge_mean[e]) None,
    // F_O = 0 at each such edge, every value finite.
}

#[test]
fn ocean_transport_on_a_wide_cell() {
    // Earth's profile with hadley = 90° (the law's cap): every value
    // finite, F_O = 0 at the poles (F̄ = 0 there).
}
```

The comments state the assertions to write; Earth's inputs are those of
`inputs(&profile, ..)` (`moisture_tests.rs:378`) and the extent of
`earth_profile` (`moisture_tests.rs:406`). Expose the extent from a
helper `fn earth_extent() -> IceExtent` that `earth_profile` uses too.

- [ ] **Step 2: Run them to see them fail**

Run: `cargo nextest run -p science moisture`
Expected: compile error, `atmosphere_share` and `ocean_transport` not
found.

- [ ] **Step 3: Implement both functions in `moisture.rs`**

`atmosphere_share`: `3γy² / (1 + y + (3γ − 2) y²)`. Doc: `Source:`
Held 2001, *J. Atmos. Sci.* 58, 943–948, Eq. 12 (p. 946), with the
page's reconstruction note (the extracted text lost the symbols; checked
against his 3/13).

`ocean_transport`, per edge `e` (probe `decided_b`, lines 147–155):

```text
β   = ocean, or 0 where edge_x(e) lies in a closed interval of ice_intervals(ice)
F̄   = mean over the steps of edge_flux[e];  T̄ = mean of edge_mean[e]
y   = |asin(edge_x(e).clamp(-1, 1))| / hadley
F_O = 0 if y ≥ 1, β ≤ 0 (return before dividing), or Saturation::at(T̄) is None
F_O = (1 − atmosphere_share(y, energy_slope / (β · SEAWATER_HEAT_CAPACITY))) · F̄
```

Doc: the law as in the spec's "The law", with Rose & Marshall 2009,
p. 2835 for `β = 0` under the ice, and "an annual mean (Held, p. 944)".
Make `ice_intervals` `pub(super)` with no other change.

- [ ] **Step 4: Run the tests**

Run: `cargo nextest run -p science moisture`
Expected: PASS; the printed γ is 1.10–1.33 and the crossover near
15.5° (the page's table).

- [ ] **Step 5: Run the pipeline and commit**

Run: `mise run ci` (expected PASS).

```bash
git add crates/science/src/energy_balance/
git commit -m "feat(science): add the ocean's share of the Hadley transport" \
  -m "Held 2001's Eq. 12 and the ocean's transport per band edge, zero
past the Hadley edge and under the annual ice (Rose & Marshall 2009)." \
  -m "Refs: #943"
```

---

### Task 3: The available energy loses the ocean's divergence — hard (opus)

**Files:**

- Modify: `crates/science/src/energy_balance/moisture.rs` (module doc
  line 31, `AVAILABLE_SHARE` lines 67–82, `WaterInputs` line 280,
  `Water` line 303, `water_cycle` doc and body lines 520–632)
- Modify: `crates/science/src/energy_balance/moisture_tests.rs`
  (`inputs` line 378, the `WaterInputs` literals at lines 664 and 833,
  `available_share_gives_earth_80` line 803)
- Modify: `crates/system/src/planet/chain.rs:373`
- Modify: `crates/system/src/lib.rs:78` and its history comment
- Modify: `crates/system/README.md` ("Versions", line 172)
- Modify: `docs/science/precipitation.md` (lines 789, 931–933, 1058)

**Interfaces:**

- Consumes: Task 2's `ocean_transport(..)`.
- Produces: `WaterInputs::ocean_transport: &'a [WattPerSquareMetre]`;
  `Water::bounded: usize` (band-steps where the bound at 0 acted);
  `Water::available` is now the bounded `A`.

- [ ] **Step 1: Write the failing tests and switch the old ones to zeros**

In `moisture_tests.rs`:

```rust
/// Definition: no ocean transport, the model of study 44.
const NO_OCEAN: [WattPerSquareMetre; ZONAL_EDGES] = [WattPerSquareMetre(0.0); ZONAL_EDGES];
/// Source: ICOADS Release 3 (Freeman et al. 2017), 2005–2014, the ocean's
/// latent heat flux (`lflx`), W m⁻², annual band means of bands 5
/// (44° S) to 33 (59° N), Wiki study 51 § 6.1 and its appendix "the zonal
/// check of § 6.1, reproducible" (the column study 53 compares against).
const ICOADS_LATENT: [f64; 29] = [/* the probe's ICO[5..=33], line 15 */];
/// Definition: the band of ICOADS_LATENT[0].
const ICOADS_FIRST_BAND: usize = 5;
```

- `inputs(profile, share)` passes `ocean_transport: &NO_OCEAN`, so
  `earth_check_table`, the sign edges, the subtropical minimum and the
  storm track keep study 44's model; the literals at 664 and 833 too.
- `available_share_gives_earth_80`: build Earth's `F_O` with
  `ocean_transport` (Earth's extent, `OCEAN`, 1 atm, `EARTH_DRY_AIR`,
  30°) and run `water_cycle` with it at `AVAILABLE_SHARE`; the assertion
  (80.0 within `LATENT_ROUNDING`) is unchanged.
- `the_equatorial_evaporation_minimum`: same inputs; the annual mean `E`
  of band 18 (1.6°) is below band 23's (17.8°). Print the ratio (0.80 on
  the page, ICOADS 0.77) and the shape RMS over bands 5–33 (each series
  over its own mean, as the probe's `run`, lines 106–108; 0.079).
- `the_ocean_leaves_p_minus_e`: `water_cycle` with `NO_OCEAN` and with
  Earth's `F_O` give `net` equal bit for bit (`assert_eq!`).
- `available_is_bounded_at_zero`: a constructed `F_O` (Definition
  values) whose divergence in one band passes `share × absorbed` there,
  e.g. `F_O[e] = 0` everywhere but a step of 1000 W m⁻² at edge 19
  (`F_O[19..] = 1000`, divergence 18 000 W m⁻² in band 18); expect
  `available[18][s] == 0` for every step and `bounded >= SEASON_STEPS`,
  every `A ≥ 0`.
- `a_short_ocean_transport_panics`: `#[should_panic]`, a slice of
  `ZONAL_BANDS` values.

- [ ] **Step 2: Run them to see them fail**

Run: `cargo nextest run -p science moisture`
Expected: compile error, no field `ocean_transport`, no `bounded`.

- [ ] **Step 3: Implement in `moisture.rs`**

- `WaterInputs` gains `pub ocean_transport: &'a [WattPerSquareMetre]`,
  doc: "`F_O` per band edge ([`ocean_transport`]) in the engine; zeros in
  study 44's reproductions".
- `water_cycle`: `assert_eq!(inputs.ocean_transport.len(),
  ZONAL_EDGES)`; in the `A` loop (line 589), `a = (share × absorbed −
  (F_O[b+1] − F_O[b]) / BAND).max(0.0)`, `bounded += 1` where the
  unbounded value is below 0. `Water` gains `pub bounded: usize`, doc
  like `clamped`'s.
- `AVAILABLE_SHARE` = 0.5015: keep the doc's form (`Calibration:`
  first); replace the fit sentence with the spec's (fitted with the
  ocean's share; 0.501507; 0.501 and 0.502 give 79.919 and 80.079, out
  of 0.05 W m⁻²; kept to four decimals, 79.999 W m⁻²; link to
  `docs/science/precipitation.md#calibrations`). Check the fit with the
  probe's `EXACT` loop (lines 164–187) on the `decided b` row.
- Docs: the module doc's "ocean included, all taken as the atmosphere's"
  (line 31) becomes "the ocean's share inside the Hadley cell leaves `A`
  only (Held 2001), none past it"; the `water_cycle` doc's `A =
  available_share × absorbed` states the divergence and the bound.

- [ ] **Step 4: Wire the engine in `chain.rs:373`**

Before `water_cycle`, `let transport = ocean_transport(&profile, ocean,
inputs.extent.edge, Pascal::from(surface_pressure), &inputs.air,
hadley.latitude);` and pass `ocean_transport: &transport`.

- [ ] **Step 5: Bump the engine version**

`crates/system/src/lib.rs`: `ENGINE_VERSION` to the number from Task 1
(18), history line: "18: the water cycle's available energy loses the
divergence of the ocean's share of the transport inside the Hadley cell
(#943), and `AVAILABLE_SHARE` is refit to 0.5015." `crates/system/README.md`
"Versions": add 14 to 17 (from the history comment) and 18.

- [ ] **Step 6: Update the science page**

`docs/science/precipitation.md`: drop "not yet in the engine" from "The
ocean's share of the transport" (line 789; say the figures are the
engine's own tests); the Departures item at line 1058 states what the
engine now does (the ocean's share leaves `A` inside the cell, none past
it; `P − E` keeps the whole `F`); the Calibrations item (line 931) says
0.5015 is the engine's.

- [ ] **Step 7: Run the tests and the pipeline**

Run: `cargo nextest run -p science moisture`, then `mise run ci`.
Expected: PASS; `available_share_gives_earth_80` prints 79.999. The
earth-like reference planets' `E` and `P` change (that is the change),
so any tier-2 regression net that pins them fails: update each pin to
the new output and list every updated test with its old and new value
in the commit body (tier 2 is the only place a pin of the code's output
is allowed). A tier-2 test that asserts a sourced value and fails is a
finding: stop and report, do not repin it.

- [ ] **Step 8: Commit**

```bash
git add crates/science crates/system docs/science/precipitation.md
git commit -m "feat(science): take the ocean's divergence out of the available energy" \
  -m "The water cycle's A loses the divergence of the ocean's share of
the transport inside the Hadley cell (Held 2001), bounded at 0, and
AVAILABLE_SHARE is refit to 0.5015. Engine 18." \
  -m "Refs: #943"
```

---

### Task 4: The available energy's causes and the `bounded` node

**Files:**

- Modify: `crates/system/src/planet/codes.rs` (after
  `ZONAL_WATER_CLAMPED`, line 525; doc of `ZONAL_WATER_AVAILABLE`, line
  515)
- Modify: `crates/system/src/planet/climate/record.rs:814-860`
- Modify: `crates/system/README.md:136` (the code list)
- Test: `crates/regression/tests/planets.rs:1505`
  (`the_water_node_cites_its_causes`)

**Interfaces:**

- Consumes: `Water::bounded` (Task 3); the nodes already in scope in
  `record.rs`: `profile`, `pressure`, `ice_edge`, `hadley`,
  `causes.ocean_share`, `dry_gas_nodes(climate)`.
- Produces: `codes::ZONAL_WATER_BOUNDED =
  "planet.surface.zonal.water.bounded"`.

- [ ] **Step 1: Write the failing tier-2 assertions**

In `the_water_node_cites_its_causes`: add `"bounded"` to the codes
found once under the water node; replace the `available` origin check
with: its `from` contains the profile, the Hadley edge node, the ocean
share, the ice edge (`zonal.ice_edge.node()`), the surface pressure and
every dry gas node, and the `bounded` node; the `bounded` node's `from`
holds the same inputs without itself. Update the test's doc comment.

- [ ] **Step 2: Run it to see it fail**

Run: `cargo nextest run -p regression the_water_node_cites_its_causes`
Expected: FAIL, no `bounded` cause.

- [ ] **Step 3: Record the causes in `record.rs`**

Build `let divergence_inputs = [profile, hadley.node(), ice_edge,
pressure] + causes.ocean_share + dry_gas_nodes(climate)`; record
`bounded` (`BandSteps(cycle.water.bounded)`, code
`ZONAL_WATER_BOUNDED`) from it; record `available` from it plus
`bounded.node()`; add `bounded.node()` to the water node's `from`. The
`capped` and `clamped` nodes are unchanged. Document the code in
`codes.rs` like `ZONAL_WATER_CLAMPED` ("the number of band-steps where
the ocean's divergence passed the available share of the sunlight and
`A` was bounded at 0 … Recorded on every water cycle") and fix
`ZONAL_WATER_AVAILABLE`'s doc (no longer "from the profile" only). Add
`.bounded` to the README list at line 136 with one clause on what it
counts. No translation exists in `adapters` for the `zonal.water.*`
codes (`grep -rn "zonal" crates/adapters/src` is empty): add none
unless one appears after Task 1's merge.

- [ ] **Step 4: Run the test and the pipeline**

Run: `cargo nextest run -p regression the_water_node_cites_its_causes`,
then `mise run ci`.
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/system crates/regression
git commit -m "feat(system): cite the available energy's new causes" \
  -m "A reads the Hadley edge, the ocean share, the ice edge, the
pressure and the dry gases; the bound at 0 gets its own node,
planet.surface.zonal.water.bounded." \
  -m "Refs: #943"
```

---

### Task 5: The census prints the zonal evaporation against ICOADS

**Files:**

- Modify: `crates/regression/tests/climate_census.rs:112`
  (`the_precipitation_census`)

**Interfaces:**

- Consumes: `ZonalWater::evaporation(band, step)`
  (`crates/timeline/src/planet.rs:564`) through `forcing.water`.

- [ ] **Step 1: Add the line**

A `Source:` constant `ICOADS_LATENT` and `ICOADS_FIRST_BAND`, copied
from Task 3 with the same doc comments (the two crates share no test
module). Per planet with a water cycle, print once: the annual band
means of `E` over their mean for bands 5–33 beside ICOADS's (each over
its own mean), the RMS between them and `E(band 18) / E(band 23)`
against 0.77. Printed only, no assertion.

- [ ] **Step 2: Run tier 3**

Run: `mise run test:heavy`
Expected: PASS; the earth-like planet's ratio below 1 and its RMS near
the page's 0.079. Keep the whole output for the PR description.

- [ ] **Step 3: Run the pipeline and commit**

Run: `mise run ci` (expected PASS).

```bash
git add crates/regression/tests/climate_census.rs
git commit -m "test(regression): print the zonal evaporation against ICOADS" \
  -m "Refs: #943"
```

---

## After the tasks

1. Push Wiki studies 51 and 53 (the page and the constants cite both;
   study 52 is mapgen1's, already pushed) from the scratchpad clone,
   after a `git pull --rebase` there.
2. The end-of-branch agents of `CLAUDE.md` (`branch-reviewer`,
   `test-reviewer`, `science-coherence-checker`, then `issue-auditor`),
   the fixes, `mise run ci` again.
3. `develop`: warn mapgen1 and mapgen3, rebuild it from `main` with this
   branch (and #934 if it is still under test), then the oracle and the
   2:1 projections from a detached worktree.
4. The PR description: `Closes #943`; a "Calibration" heading for
`AVAILABLE_SHARE` 0.5015; the output of `mise run test:heavy`; the
departures of the spec, and the deviation above (`ocean_transport`
takes its inputs, `WaterInputs` has no `ice`).
