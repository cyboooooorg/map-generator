# Stored temperature range past 3000 K Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Store the climate temperature fields over 20 to 4300 K, the top
read from `science::steam::PUBLISHED_SURFACE_TOP`, so the three hot
reference planets get their climate fields.

**Architecture:** Two pull requests. The docs one (this branch,
`docs/841-temperature-range`) adds the science first; the code one
(`feat/841-temperature-range`, from `main` once the docs PR is merged)
changes `world::climate::TEMPERATURE_RANGE`, its tests and the world
engine version.

**Tech Stack:** Rust workspace, cargo-nextest tiers, mdBook pages under
`docs/science/`.

**Spec:** `docs/superpowers/specs/2026-11-30-temperature-range-design.md`

## Global Constraints

- Upper bound: `science::steam::PUBLISHED_SURFACE_TOP` (4300 K), never a
  second literal in `world`.
- Lower bound: 20 K, unchanged, `Definition:` (#450's acceptance range).
- Resolution: (4300 − 20) / 65 535 = 0.0653 K per step.
- No world generated outside tier 3; tier 2 asserts on the shared
  reference systems only.
- Every page of `docs/science/` keeps a non-empty `## Sources`.
- English in the repository; Conventional Commits; no emoji.
- Never write to `~/Developer/cyboooooorg/map-generator`.

## Review Focus

- A step at exactly 4300 K is stored (bound inclusive), 4300.5 K is the
  out-of-range note: Task 2's unit tests pin both.
- A reference planet whose hottest step lies between 3000 and 4300 K
  gets `Ok`: Task 2's tier-2 assertion pins all three by name.
- A cold body (20 K) still stores: the existing
  `a_temperature_under_20_k_is_an_error` and `the_range_bounds_are_stored`
  keep the bottom.
- An old cached world (engine 3) is not read: the engine bump in Task 2.
- NaN stays an error: the existing `a_nan_temperature_is_an_error`.

---

### Task 1: The science page (docs PR)

**Files:**

- Modify: `docs/science/surface-temperature.md` (new `### The stored
  range` under `## In the app`, after `### The check of the map's mean`;
  a new numbered entry under `## Sources`)
- Modify: `docs/science/planet-atmospheres.md` (study 41's "two lie past
  4300 K … reference 6 c", near l. 3922: say it held then, and that
  MGS 43177 c now settles at 3701.8 K, hottest map step 3804.8 K)

- [ ] **Step 1:** Write the section: what is stored (three `u16` fields,
  20 to 4300 K, 0.0653 K a step); why 4300 K (Turbet et al. 2020's
  validity, "as far as surface temperature remains between 300 and
  4300 K", § 2.1–2.2; no published steam or CO₂ profile above, study 41;
  the engine's `planet.climate.past-published-profiles` uses the same
  bound on the global mean, the map on each cell's step, so a planet
  whose mean is under 4300 K but a step above it gets the map's note
  without the engine's mark); what was measured (the three reference planets' hottest
  steps: 3804.8, 3568.9, 3455.7 K, main 29728fb2, scratch probe); what
  was rejected (per-body range, the second-law ceiling, the rock's 1-bar
  boiling points 3127 K silica and 3300 ± 300 K forsterite, Davies et al.
  2020 via study 41); where it departs (a map past 4300 K gets no climate
  fields; the 20 K bottom is #450's definition, not studied). The code
  still stores 20 to 3000 K until the code PR lands: the section states
  the decision and says the change is pending (#841), so the page never
  describes code that is not on `main`.
- [ ] **Step 2:** Add Turbet et al. 2020 (A&A 638, A41,
  doi:10.1051/0004-6361/201937151, arXiv:1911.08878) and Davies et al.
  2020 (copy the reference from `planet-atmospheres.md`) to `## Sources`.
- [ ] **Step 3:** Fix the study 41 sentence in `planet-atmospheres.md`.
- [ ] **Step 4:** Run `mise run ci` (markdownlint, `docs:check`, the
  tier-1 page guardrail). Expected: green.
- [ ] **Step 5:** Commit the spec, the plan and the pages:
  `docs(science): justify the stored temperature range up to 4300 K`
  with `Refs: #841`.
- [ ] **Step 6:** End of branch (CLAUDE.md): `branch-reviewer`,
  `science-coherence-checker` (the branch touches `docs/science/`), then
  `issue-auditor`, in parallel where allowed, given the branch and the
  spec. Fix, re-run `mise run ci`, open the PR with `pr-shepherd`
  (`Refs #841`, not `Closes`: the code PR closes it). Merge only on the
  user's explicit approval.

### Task 2: The range in code (code PR)

**Files:**

- Modify: `crates/world/src/climate/fields.rs:24-27`
- Modify: `crates/world/src/climate/fields_tests.rs:76-108`
- Modify: `crates/world/src/lib.rs:20-26` (`ENGINE_VERSION` and its
  History line)
- Modify: `crates/world/src/error.rs:88-89` (example kelvin 3500.5 →
  4300.5)
- Modify: `crates/regression/tests/planets.rs:943-1018`
- Modify: `crates/world/README.md:117,122,143`
- Modify: `docs/science/surface-temperature.md` (`### The stored range`:
  the pending wording of Task 1 becomes the present)

**Interfaces:**

- Produces: `pub const TEMPERATURE_RANGE: (f32, f32) = (20.0,
  science::steam::PUBLISHED_SURFACE_TOP.0 as f32);`, same name, same
  type, same re-export.

- [ ] **Step 1: Failing unit tests** in `fields_tests.rs`: rename
  `a_temperature_past_3000_k_is_an_error` to
  `a_temperature_past_the_published_top_is_an_error` with 4300.5 K
  (expected `TemperatureOutOfRange { cell: 0, kelvin: 4300.5 }`);
  `the_range_bounds_are_stored` uses 20.0 and 4300.0; add
  `the_top_is_the_hottest_published_surface`:
  `assert_eq!(TEMPERATURE_RANGE.1, 4300.0)` (Turbet et al. 2020, the
  expected value from the source).
- [ ] **Step 2:** `cargo nextest run -p world climate::fields`. Expected:
  `the_range_bounds_are_stored` and
  `the_top_is_the_hottest_published_surface` fail; the renamed
  4300.5 K test already passes on main (4300.5 K is past 3000 K too) and
  pins the new top once the range moves.
- [ ] **Step 3:** Change `TEMPERATURE_RANGE` as in Interfaces. Doc
  comment: the bottom `Definition:` (#450), the top
  `Source:` through `science::steam::PUBLISHED_SURFACE_TOP` (Turbet et al.
  2020), the link to `docs/science/surface-temperature.md#the-stored-range`.
- [ ] **Step 4:** Re-run. Expected: PASS.
- [ ] **Step 5: Tier 2.** In `the_map_mean_matches_the_global_mean`,
  fix the comment "outside 20 to 3000 K", and collect the names of the
  planets that return `Ok`; assert each of `MGS 43177 b (seed 6)`,
  `MGS 43177 c (seed 6)`, `MGS 65909 d (seed 8)` is among them (the
  strings `name(r, placement)` prints). Run `cargo nextest run -p
  regression --test planets`. Expected: PASS (it fails on main).
- [ ] **Step 6:** Bump `ENGINE_VERSION` to the number agreed with
  mapgen3 (4 unless #636 lands first), History line: "stores the
  temperatures over 20 to 4300 K (#841)". Update `error.rs`'s example and
  the README lines (117, 122, 143) to 20 to 4300 K, and turn the
  pending wording of `### The stored range` into the present.
- [ ] **Step 7:** `mise run ci`. Expected: green.
- [ ] **Step 8:** Commit `feat(world)!: store the temperatures up to the
  hottest published surface` with a `BREAKING CHANGE:` footer (cached
  worlds of engine 3 are rebuilt) and `Closes: #841`.
- [ ] **Step 9:** `mise run test:heavy`, its output for the PR
  description (the engine's output changes).

### Task 3: End of the code branch

- [ ] **Step 1:** `branch-reviewer`, `test-reviewer` (tests changed),
  `science-coherence-checker` (a law's bound in an engine, the page),
  then `issue-auditor` with the reports and the draft PR text
  (`Closes #841`). Fix on the branch, re-run `mise run ci`.
- [ ] **Step 2:** Open the PR with `pr-shepherd`.
- [ ] **Step 3:** Warn mapgen1 and mapgen3, rebuild `develop` from
  `main` with the branch (`develop-rebuilder`), build it and run the CLI
  on the oracle's seeds; deliver the oracle report and downscaled 2:1
  projections of a few bodies, the three hot ones among them. Merge
  only on the user's explicit approval.
