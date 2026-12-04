# Cloud emissivity under the RCE profile (#916) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Refit `CLOUD_EMISSIVITY` from 0.848 to 0.847 on the CERES-years
column under its settled radiative-convective equilibrium (RCE) profile, and
move the test that holds the fit onto that profile.

**Architecture:** The fit stays in `science`. A test helper settles the RCE
of the CERES-years column with its surface held at 288 K: it lights the
profile with `upper_shortwave`, solves `solve_rce` from the last profile,
and repeats until a pass takes no RCE step. The clouds' longwave effect is
the clear-sky minus the all-sky outgoing radiation of that column under the
settled profile.

**Tech Stack:** Rust workspace, `science` and `system` crates, nextest tiers.

**Spec:** issue #916; Wiki study 40 (decision), study 46 § 9, study 49; the
probe and the decisions below.

## Decisions (user, 2026-12-03)

- The fit runs on the CERES-years column held at 288 K (Earth's measured air,
  389 ppm of CO₂, 1803 ppb of CH₄, 324.2 ppb of N₂O, 300 DU, CERES's skin),
  under its settled RCE, not through `system`'s loop. The loop moves the
  thermostat's CO₂ or the surface, and `science` cannot call it.
- The method stays the same: the effect is linear in the emissivity, so the
  fit is one ratio. Because the emissivity also enters the RCE, the fit is a
  fixed point. The probe reached 0.84611 in two rounds, moving the cold point
  by under 0.01 K.
- **0.847**, rounded up as before, so that the effect is not below Loeb's
  25.7 W/m²: 25.727 W/m². 0.846 gives 25.697, under the test's floor.
- `CLOUD_ALBEDO` stays 0.317: on its own fit air, the Bond albedo moves from
  0.29294 (column held at the skin) to 0.29304 under the settled RCE. That
  is +0.0001, under a tenth of `EARTH_BOND_TOLERANCE` (0.0015).
- #680 and #757: under the settled RCE, study 40's clear column (280 ppm)
  gives 261.323 W/m² against 261.230. It stays 3.32 W/m² under the window
  of 264.64 to 273.08. Report it, add no test.
- Measured by the test after the change (no relaxation, 0.847): 25.726
  W/m², where the probe's 25.727 used the loop's relaxation; study 40's
  clear column 261.43 W/m² (261.425 against 261.230 at the skin), 3.2
  W/m² under the window. The code, the docs and the Wiki use these.

## Probe figures (release, `origin/main` 75885adc, throwaway worktree)

| Column | Clear sky | All sky | Effect at 0.848 |
| --- | --- | --- | --- |
| Held at the skin | 259.609 | 233.881 | 25.728 |
| Settled RCE (4 passes, the loop's relaxation 0.7 and stop) | 259.231 | 233.473 | 25.758 |

The settled profile: tropopause at 0.256 bar and 212.70 K, cold point at
0.0907 bar and 204.90 K, 216.74 K at 0.01 bar. The settle and the skies take
0.59 s in a debug build.

## Global Constraints

- Every number in `science` is `Source:`, `Calibration:` or `Definition:`.
- No test window widened, no value other than `CLOUD_EMISSIVITY` changed
  without the user.
- RFMIP LBLRTM data (CC BY-NC-SA): no derived file committed.
- `system::ENGINE_VERSION` becomes 17; `world`'s stays at 7.
- The pull request goes through `develop` (it changes the worlds) and pastes
  the output of `mise run test:heavy` and of `the_upper_air_census`.
- Tier 1 is measured three times, alternating with `main`, before and after.
  Tier 2's increase is measured. Any pinned tier-2 value that moves is shown
  to the user before it is pinned again.

## Review Focus

- The helper must stop on "no RCE step", not on `system`'s 0.7 and 0.05 K.
  Those are `system`'s calibrations, and copying them into `science` would
  duplicate them. With the surface held, the fixed point does not depend on
  the relaxation. Before the value changes, Step 3 checks that the effect
  matches the probe's 25.758 at 0.848 within 0.005 W/m² (a check of this
  plan, not a value in the code).
- A cap on the passes, so that a non-settling column fails the test instead
  of hanging: `CERES_SETTLE_PASSES` = 8 (`Definition:`, a numerical choice,
  the loop's own cap).
- No red step: 0.848 and 0.847 both fall in the test's window (25.7 to
  28.0). What proves the fit is the printed effect at Steps 3 and 5, and
  the fixed point checked at Step 5.

---

### Task 1: The fit on the settled column

**Files:**

- Modify: `crates/science/src/radiation/column_tests.rs`, in
  `earths_clouds_take_what_ceres_measures` (line 1814) and a new helper
  beside it.
- Modify: `crates/science/src/radiation/albedo.rs:24` (`mod tests` becomes
  `pub(crate) mod tests`, as `life_gases.rs:27` does) and
  `crates/science/src/radiation/albedo_tests.rs:363` (`earth_cover_ground`
  becomes `pub(crate)`). Only the visibility changes; nothing moves.
- Modify: `crates/science/src/radiation/column.rs:181-205`, the value and its
  `Calibration:` comment.
- Modify: `crates/science/src/radiation/albedo.rs:57-85`, one sentence in
  `CLOUD_ALBEDO`'s comment: checked under the settled RCE (#916), +0.0001,
  not refitted.
- Modify: `crates/system/src/lib.rs:74-76`, version 17 with its line.
- Modify: `docs/science/radiative-transfer.md`: "Clouds in the infrared"
  (line 504, "takes 0.848 instead"), the *Cloud emissivity* calibration
  entry (lines 1786-1805), and the current-state sentence at line 2539
  ("since #705's longwave refit … 25.71"; add the #916 refit after it).
  Leave `longwave-absorbers.md:322,442` and `planet-atmospheres.md:3428,4019`
  alone: they record past measurements.

**Interfaces:**

- Consumes: `skin_profile`, `upper_shortwave`, `solve_rce`, `Heating`
  (`pressure_bar`, `absorbed_w_m2`), `cloud_cover`, `Underneath`,
  `crate::radiation::albedo::tests::earth_cover_ground`.
- Produces: `fn ceres_settled_profile() -> UpperProfile` (a test helper in
  `column_tests.rs`). The RCE runs on the test's air without N₂O
  (`PartialPressures { ch4: CERES_CH4_PPB … , ..earth_at(CERES_CO2_PPM,
  EARTH_SURFACE_K) }`, which carries no N₂O, as the climate's air does).
  It also takes 288 K, `earth_skin()`, `EARTH`, `EARTH_OZONE_COLUMN`, the
  table's Sun (`SOLAR_EFFECTIVE_TEMPERATURE`, `Dex(SOLAR_METALLICITY)`) at
  `EARTH_INCOMING_W_M2`, and `Underneath { ground: earth_cover_ground(),
  clouds: cloud_cover(288 K, that air's vapour), deck: 0 }`. N₂O enters
  only the two skies, through `with_n2o`, as the test does today.

- [ ] **Step 1:** Write `ceres_settled_profile`. Start from `skin_profile(...,
  Profile::CLIMATE)`. On each pass, call `upper_shortwave` and build a
  `Heating` (each absorbed share × `EARTH_INCOMING_W_M2`), then call
  `solve_rce` (from `None` on pass 1, from the last profile afterwards),
  with no relaxation. Stop on the first pass after pass 1 that took 0
  steps; panic after `CERES_SETTLE_PASSES` passes.
- [ ] **Step 2:** Pass `Some(&ceres_settled_profile())` to both skies of
  `earths_clouds_take_what_ceres_measures`. Keep its window
  (`TOTAL_REGION_CLOUD_EFFECT_W_M2` to CERES's clear sky minus its all sky,
  25.7 to 28.0) and update its comment.
- [ ] **Step 3:** Run
  `cargo nextest run -p science earths_clouds_take_what_ceres_measures
  --no-capture` with the value still 0.848. Expected: PASS and
  25.758 ± 0.005 W/m². If not, stop and report to the user.
- [ ] **Step 4:** Set `CLOUD_EMISSIVITY = 0.847`. Rewrite its `Calibration:`
  comment: the column under its settled RCE (#916, decided by the user on
  2026-12-03), the ratio from 25.758 at 0.848, the fixed point 0.84611
  rounded up to 0.847 (25.727 W/m²), and why it is rounded up. Remove the
  sentence saying it will be refitted with T11. Keep the ISCCP part and the
  "searched and not found" part; the depth 1.13 becomes that of 0.847.
- [ ] **Step 5:** Run the same test. Expected: PASS, about 25.727 W/m²,
  and `0.847 × 25.7 / effect` between 0.846 and 0.847 (the fixed point
  rounds up to 0.847 again). Otherwise, stop and report.
- [ ] **Step 6:** Update the docs listed above, and add the
  `ENGINE_VERSION` 17 line: "17: the clouds' infrared emissivity is
  refitted to 0.847 under the settled upper atmosphere (#916)."
- [ ] **Step 7:** Run `mise run ci`. Expected: green.
  `grep -rn "0\.848" crates/science/src docs/science` returns only the
  history text and the ratio's starting point.
- [ ] **Step 8:** Commit
  `fix(science): refit the cloud emissivity under the RCE profile`, with
  the plan, and the footer `Closes: #916`.

### Task 2: Measurements and the pull request

- [ ] Tier 1: `mise run test:tier1` three times, alternating the branch
  (`~/Developer/mg-916`) with `main` (`~/Developer/map-generator`).
- [ ] Tier 2: `mise run test:tier2`, its time against `main`'s. Show the
  user any pinned value that moves before pinning it again.
- [ ] `mise run test:heavy`, and `the_upper_air_census` with `--no-capture`.
- [ ] Comments on #680 and #757: the clear sky under the settled RCE,
  261.323 against 261.230; 3.32 W/m² under the window; any change of
  humidity aloft means another refit.
- [ ] End-of-branch agents (`branch-reviewer`, `test-reviewer`,
  `science-coherence-checker`, then `issue-auditor`), fixes, `mise run ci`.
- [ ] PR text: an "Calibrations" heading with `CLOUD_EMISSIVITY` 0.847;
  tier times; the output of the heavy tests and the census; `Closes #916`.
- [ ] `develop`: warn mapgen2 and mapgen3, rebuild it with this branch, run
  the CLI on the oracle's seeds, give the user the oracle report and 2:1
  projections. Merge into `main` only with the user's approval.
