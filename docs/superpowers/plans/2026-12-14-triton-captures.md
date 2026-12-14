# Triton-like captured moons of ice giants (2c, #1316) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** an ice giant may hold one large captured moon (Triton), drawn with the
user's decisions of 2026-12-14, which clears its regular moons beyond a third of
its orbit.

**Architecture:** `crates/system/src/moons.rs::of_giant` gains a capture drawn on
its own `moons/capture` stream of the giant's seed (the disc and orbit streams
are untouched). A capture changes the regular chain's `Layout` (mass 1/200 of
the disc, first orbit in 2 to 4 radii, cut at a third of the captured orbit),
then the captured moon is placed last, through the same `placed_moon` chain,
with `ice_line` 0. Every giant moon is now checked against the rigid Roche
limit with the density its own chain computed. The orbit-frame inclination is
a new law in `science::orbit`.

**Tech Stack:** Rust (crates `science`, `system`, `regression`), mdBook + gettext
for `docs/science`.

**Spec:** the decisions comment on #1316 (2026-12-14) and the study posted on
#1316 (sources and their verification status). Decisions A-C of the same day
are in Global Constraints.

## Global Constraints

- Hosts: `PlanetClass::IceGiant` only. `HotNeptune`, `GasGiant`, `HotJupiter`
  never capture (gas giants: departure, #1345; mini-Neptunes: #1337).
- Odds 0.35 per ice giant (calibration, #1296 decision 6).
- Mass ratio uniform in 1.5e-4 to 3e-4 of the giant (calibration on Triton
  2.090e-4, JPL GM).
- Semi-major axis uniform in 12 to 16 giant radii (calibration = 2 q_min,
  Agnor & Hamilton 2006; Nogueira et al. 2011).
- Sense, to the giant's equator: retrograde with chance 2/3 (Nogueira, Brasser &
  Gomes 2011, Icarus 214, 113, §3.3).
- Inclination to the giant's equator: uniform 140° to 160° retrograde, 20° to
  70° prograde (calibrations read on Nogueira 2011 Fig. 10). Node Ω uniform in
  [0°, 360°). `Orbit.inclination` = acos(cos ε cos i − sin ε sin i cos Ω), ε the
  giant's obliquity (Nogueira §3.3).
- Eccentricity 0 (circularised; Triton's e unconfirmed). Perihelion longitude
  drawn uniform like every moon's.
- After a capture, the regular moons weigh 1/200 of the disc (#1296 decision
  6), their first orbit is uniform in 2 to 4 giant radii (decision A,
  calibration: the lower bound anchored on Naiad, 1.95 R_N, JPL, the upper one
  the usual first orbit's floor, 4), and the chain stops before a
  moon whose apoapsis reaches a_captured / 3 (Proteus / Triton = 0.332, JPL),
  on top of the 0.36 R_H reach.
- Captured moon's trial: `ice_line` = 0 AU (icy whatever the disc).
- Decision B: a capture that is unstable (past the reach of its sense:
  `RETROGRADE_REACH` 0.5 R_H when its orbit-frame inclination is above 90°,
  else 0.36 R_H; or above the Barnes & O'Brien bound) is not placed, the trace
  says why, and the regular chain stays whole (as without capture).
- Decision C: the captured moon meets the same Barnes & O'Brien eq. 8 bound
  (`max_moon_mass`, f 0.36) as the regular moons. No inward tidal decay in 2c
  (#1095).
- A giant that draws no capture keeps its trace and its moons byte-identical
  (nothing is recorded for a capture that does not form; the Roche check
  removes nothing while the first orbit is at least 4 radii, see the module
  doc). The engine is bumped anyway: captured giants change.
- Roche (decision A): every giant moon whose periapsis lies inside the rigid
  Roche limit `science::orbit::roche_limit(R_p, ρ_p, ρ_moon, Rigid)`, ρ_moon
  being the mean density its own chain computed, is removed after its chain;
  its mass is lost (as a tidal loss).
- No invented values: any value not listed here is asked to the user first.
- The system engine is bumped to the first free number above origin/main's
  when the output changes (mapgen1 holds 76: check main before choosing).
  `crates/regression/data/engine-digests.csv`: mac lines from tier 2, Linux
  lines from CI.
- Before touching `crates/science`, message mapgen1. No change in `world/`.
- No system or world generated outside tier 3; measurements use a temporary,
  never committed counter on tier-3 tests, in a window announced to mapgen1 and
  mapgen2.
- Every change to `docs/science` updates `docs/science/po/fr.po` in the same PR.

## Review Focus

1. A giant with a huge obliquity (Uranus-like, ε ≈ 98°): a capture retrograde
   to the equator can be prograde to the orbit (I < 90°), so it meets the 0.36
   reach, not 0.5. Expected: the sense used for the reach is the orbit-frame
   I, as `Rocky::stable` does. Unit test in Task 4 Step 1.
2. A Roche drop in the middle of the chain: the next moon takes the dropped
   one's number (designation, hence seed). Expected: numbers stay 1..n without
   gaps, closest first, and trial seeds stay unique among kept placements
   (`every_trial_seed_is_unique`). Tier-2 assertion in Task 4 Step 5 (numbers
   contiguous, closest first); the reviewer checks the drop path.
3. A capture whose a/3 cut falls below the first regular orbit: the chain is
   empty. Expected: the capture is still placed (number 1), no panic on the
   empty chain (today `of_giant` returns early when `placed` is empty — that
   early return must not skip the capture). No unit test (it needs a whole
   giant); the reviewer checks the early return, and tier 2 checks that every
   planet's moons are numbered from 1.
4. Determinism: the capture stream consumes the same uniforms whether or not
   it forms, so a change of odds never shifts the other draws. Test in Task 2.
5. Disc-mass accounting in tier 2 when a Roche drop removed a regular moon:
   the summed share falls below the drawn range. Expected: the tier-2 check
   accounts for it (see Task 4 Step 6) rather than being loosened for all.

---

### Task 1: The orbit-frame inclination law

**Files:**
- Modify: `crates/science/src/orbit.rs` (next to `hill_radius`, ~line 171)
- Test: the module's existing `#[cfg(test)]` block in the same crate

**Interfaces:**
- Produces: `pub fn inclination_to_orbit(obliquity: Degree, to_equator: Degree, node: Degree) -> Degree`
  — `acos(cos ε cos i − sin ε sin i cos Ω)` in degrees, in [0°, 180°]. Doc
  comment cites Nogueira, Brasser & Gomes 2011, Icarus 214, 113, §3.3,
  arXiv:1105.1179.

- [ ] **Step 0:** message mapgen1 (SendMessage) that `crates/science/src/orbit.rs` gains one function.
- [ ] **Step 1: Write the failing test** `the_orbit_frame_inclination_spans_i_minus_to_i_plus_obliquity`:
  - ε = 0 → I = i (i = 157.3°);
  - i = 0 → I = ε (ε = 28.32°), any Ω;
  - Ω = 0 → cos I = cos(i + ε): I = 360 − (i + ε) when i + ε > 180 (i 157.3, ε 28.32 → 174.38 ± 1e-9);
  - Ω = 180 → I = |i − ε| (→ 128.98 ± 1e-9);
  - for Ω in 0..360 step 1, I stays within [128.98, 174.38] + 1e-9.
- [ ] **Step 2:** `cargo test -p science orbit` → FAIL (function not defined).
- [ ] **Step 3:** implement; clamp the cosine to [−1, 1] before `acos`.
- [ ] **Step 4:** `cargo test -p science orbit` → PASS.
- [ ] **Step 5: Commit** `feat(science): add the orbit-frame inclination of a moon`.

### Task 2: The capture draw

**Files:**
- Modify: `crates/system/src/moons.rs` (constants after `RETROGRADE_INCLINATION` ~line 296; new fn after `captures` ~line 812)
- Test: `crates/system/src/moons_tests.rs`

**Interfaces:**
- Produces, each constant with its doc comment stating Source / Calibration as in Global Constraints:
  - `TRITON_ODDS: f64 = 0.35`
  - `TRITON_MASS_RATIO: (f64, f64) = (1.5e-4, 3.0e-4)`
  - `TRITON_ORBIT_RADII: (f64, f64) = (12.0, 16.0)`
  - `TRITON_RETROGRADE_SHARE: f64 = 2.0 / 3.0`
  - `TRITON_RETROGRADE_EQUATOR: (Degree, Degree) = (Degree(140.0), Degree(160.0))`
  - `TRITON_PROGRADE_EQUATOR: (Degree, Degree) = (Degree(20.0), Degree(70.0))`
  - `REMNANT_SHARE: f64 = 1.0 / 200.0`, `REMNANT_CUT: f64 = 1.0 / 3.0`,
    `REMNANT_FIRST_ORBIT_RADII: (f64, f64) = (2.0, 4.0)` (used in Task 3)
  - `pub(crate) struct Triton { pub ratio: f64, pub radii: f64, pub to_equator: Degree, pub node: Degree, pub longitude: f64, pub draws: [f64; 7] }`
    (`draws`: the seven uniforms in draw order, odds first, for the trace's Drawn leaves)
  - `pub(crate) fn triton(rng: &mut ChaCha8Rng) -> Option<Triton>`: draws, always and in this order, odds, mass, axis, sense, inclination, node, longitude (7 `uniform`s); `None` when `odds ≥ TRITON_ODDS`. Mass and axis uniform (not log) in their ranges.

- [ ] **Step 1: Write the failing tests**
  - `an_ice_giant_captures_a_triton_with_the_decided_odds_and_ranges`: 20 000 draws on `rng(40)`; formed share within 0.35 ± 0.015; retrograde share (to_equator > 90°) among formed within 2/3 ± 0.02; every ratio, radii, to_equator in its range; node in [0, 360).
  - `the_triton_draw_takes_seven_uniforms_formed_or_not`: for 200 seeds, after `triton(&mut r)` the next `uniform(&mut r)` equals the 8th uniform of a fresh `rng(seed)`.
- [ ] **Step 2:** `cargo test -p system moons` → FAIL.
- [ ] **Step 3:** implement constants and `triton`.
- [ ] **Step 4:** `cargo test -p system moons` → PASS.
- [ ] **Step 5: Commit** `feat(system): draw a Triton-like capture`.

### Task 3: The regular chain after a capture

**Files:**
- Modify: `crates/system/src/moons.rs` `Layout` (497-505) and `place_n` (541-585)
- Test: `crates/system/src/moons_tests.rs`

**Interfaces:**
- Produces: `Layout` gains `pub first: (f64, f64)` (radii of the first orbit:
  `FIRST_ORBIT_RADII` or `REMNANT_FIRST_ORBIT_RADII`) and `pub kept: f64`
  (share of the disc mass the chain holds: 1.0 or `REMNANT_SHARE`). After a
  capture, the caller sets `reach = min(0.36 R_H, REMNANT_CUT × a_captured)`.
  `place_n` uses `self.first` instead of `FIRST_ORBIT_RADII` and multiplies
  each moon's mass by `self.kept`. Every existing `Layout { .. }` literal
  (moons.rs, moons_tests.rs) sets `first: FIRST_ORBIT_RADII, kept: 1.0`:
  byte-identical without a capture.

- [ ] **Step 1: Write the failing test** `after_a_capture_the_chain_is_light_inside_a_third`: Neptune-like layout (radius 24 764 km, 17.15 M⊕, captured at 14.33 radii); for 2000 draws of `Disc::draw(false, ..)` + `OrbitDraws::draw`: every placed `a(1+e) < 14.33/3` radii; the first `a` in [2, 4] radii; when non-empty, Σ mass = 17.15 × ratio / 200 (rel. 1e-12); the share of non-empty chains > 0.99 (the first orbit, at most 4 × 1.01 radii, fits under the 4.78-radius cut).
- [ ] **Step 2:** `cargo test -p system moons` → FAIL.
- [ ] **Step 3:** implement.
- [ ] **Step 4:** `cargo test -p system` → PASS (all existing tests unchanged).
- [ ] **Step 5: Commit** `feat(system): thin and cut the regular chain after a capture`.

### Task 4: Place the capture and check the Roche limit

**Files:**
- Modify: `crates/system/src/moons.rs`: `of_giant` (1302-1428), `placed_moon` (1255-1299), `codes` (85-134), module doc (1-61); the capture reuses `Giant`'s `host_mass` node (1440-1497)
- Modify: `crates/system/src/lib.rs:286` (`ENGINE_VERSION`) and its history comment
- Modify: `crates/regression/tests/planets.rs` (`the_giants_chains_keep_the_solar_system_bounds` 907-986; `every_moon_is_a_moon_of_its_planet` 859)
- Modify: `crates/regression/data/engine-digests.csv` (mac lines)
- Test: `crates/system/src/moons_tests.rs`

**Interfaces:**
- Consumes: `science::orbit::inclination_to_orbit` (Task 1), `triton` and constants (Task 2), `Layout { first, kept }` (Task 3), `science::orbit::roche_limit(.., Rigidity::Rigid)`.
- Produces:
  - `fn captures_triton(class: PlanetClass) -> bool` (`IceGiant` only).
  - `placed_moon` returns `(Placement, Traced<KilogramPerCubicMetre>)`, the second being the moon's chain mean density node (`chained.living.settled.bare.body.bulk().mean_density`).
  - new codes (names under `system.moons.`): `triton-odds` (Drawn leaf), `triton-mass-ratio`, `triton-axis-draw`, `triton-sense`, `triton-equator-inclination`, `triton-node` (Drawn leaves), `triton-ice-line` (Imposed leaf, 0 AU), `remnant-share` (Imposed leaf 1/200, a parent of every regular moon's mass after a capture). Reuse `INCLINATION` for the captured orbit-frame I (parents: obliquity, equator inclination, node), `UNSTABLE` for a capture past its reach and for any giant moon inside the Roche limit (update its doc: no longer rocky-only), `TIDAL_LOSS` for a capture above the bound.

Flow in `of_giant`, in order:
0. Compute the Barnes & O'Brien bound's value before placing anything (it is
   needed by step 1), but record it in the trace where it is recorded today,
   so a giant without capture keeps its trace.
1. If `captures_triton(class)`, `triton(&mut stream("moons/capture"))`; compute a = radii × R, mass = ratio × M, I, and its stability (reach by I > 90°, and `≤ bound`). An unstable capture is recorded (code as above) and treated as no capture (decision B).
2. Build `Layout` (with `first`, `kept`, cut reach when captured) and place the chain; the early `return` on an empty chain applies only when there is no kept capture.
3. Place the regular moons as today; after each `placed_moon`, drop the moon (record `UNSTABLE` from its a, e, its density node, the giant's radius and mean density) when `a(1−e) ≤ roche_limit(R_p, ρ_p, ρ_moon, Rigid)`; numbers stay contiguous (`moons.len() + 1`).
4. Place the capture last (its a is beyond every regular apoapsis by construction) with e 0, its own `Orbit.inclination`, `ice_line` the `triton-ice-line` leaf; same Roche check.

- [ ] **Step 1: Write the failing tests** (unit, `moons_tests.rs`):
  - `only_ice_giants_capture_a_triton`: `captures_triton` true for `IceGiant`, false for `HotNeptune`, `GasGiant`, `HotJupiter`, `Terrestrial` (or the rocky classes listed in `PlanetClass`).
  - `a_tilted_giant_judges_the_reach_on_the_orbit_frame`: ε 98°, to_equator 150°, Ω 180° → I = 52° < 90° (Ω 0° gives 112°, retrograde), the reach used is `PROGRADE_STABLE_HILL_FRACTION` (test the small helper the flow uses for "reach of a capture": `fn capture_reach(inclination: Degree) -> f64`; `Rocky::stable` (849) makes the same choice inline: make it call this helper rather than repeat it).
- [ ] **Step 2:** `cargo test -p system moons` → FAIL.
- [ ] **Step 3:** implement the flow above; bump `ENGINE_VERSION` (first free number, see Global Constraints) with a history line `2c (#1316): Triton-like captures of ice giants; Roche check of giant moons`.
- [ ] **Step 4:** `cargo test -p system` → PASS.
- [ ] **Step 5: Tier 2 test updates** in `crates/regression/tests/planets.rs`:
  - a giant's captured moon = the moon whose `orbit.inclination` value differs from the giant's obliquity (regular moons carry exactly the obliquity); at most one, only on an `IceGiant`, numbered last;
  - for it: mass ratio in [1.5e-4, 3e-4], a in [12, 16] radii, e == 0, `trial.ice_line` == 0, I in [0°, 180°] (the drawn i is not published, so the tighter band is tested in Task 1);
  - the moon count: regular moons in 1..=5 without a capture, 0..=5 with one (the capture not counted);
  - every planet's moons are numbered 1..n without gaps, semi-major axes increasing;
  - the regular chain (the capture excluded from every check below): first orbit in [2, 4] radii when a capture is present, else [4, 8]; spacing check unchanged; disc share bounds divided by 200 when a capture is present, checked only when the chain is not empty;
  - Review Focus 5: if a reference loses a regular moon to the Roche limit, report it before changing the share assertion (do not loosen it silently);
  - `every_moon_is_a_moon_of_its_planet` must still pass unchanged (report if the captured moon's spin state breaks it).
- [ ] **Step 6:** `mise run test:tier2` → PASS except `golden_digests`; take the new mac digests from its output into `engine-digests.csv` (`system,<new>,macos,…`; keep the previous rows), rerun → PASS. Report whether any reference ice giant captured (and which).
- [ ] **Step 7: Commit** `feat(system)!: capture Triton-like moons round ice giants` with body summarising the decisions and footer `Refs: #1316`.

### Task 5: Documentation

**Files:**
- Modify: `docs/science/how-many-moons.md` (188 Triton paragraph; 257-258 "come later"; 276-401 "How it computes them" incl. 347-348 and the Roche bullet; new section "How it computes an ice giant's captured moon" after 482-540; 541-613 departures; 614-768 Sources)
- Modify: `docs/science/po/fr.po` (`mise run docs:po`, then translate every new or fuzzy msgid, following the existing translations' vocabulary)
- Modify: module docs of `crates/system/src/moons.rs` if not done in Task 4

- [ ] **Step 1:** write the new section: odds, mass, orbit (2 q_min), sense 2/3, inclinations and the I formula, e 0, icy, what is left of the regular moons (1/200, 2-4 radii, a/3 cut), decisions B and C, Roche with the chain's density. Each value with its source or "calibration".
- [ ] **Step 2:** departures: replace "No capture round giants" by: gas giants capture no large moon (#1345); a prograde capture clears the regular moons like a retrograde one, merging is not modelled; outer irregulars (Nereid, a = 222.7 R_N, e = 0.751, JPL) are not drawn; retrograde captures do not spiral in (#1095). Update the Roche bullet: the rigid limit is now checked for giant moons.
- [ ] **Step 3:** Sources: add Nogueira, Brasser & Gomes 2011 (arXiv:1105.1179); Rufu & Canup 2017 (AJ 154, 208, doi:10.3847/1538-3881/aa9184); Ćuk & Gladman 2005 (ApJ 626, L113); Vokrouhlický, Nesvorný & Levison 2008 (AJ 136, 1463); Tremaine, Touma & Namouni 2009 (AJ 137, 3706); Williams 2013 (Astrobiology 13, 315); Chyba, Jankowski & Nicholson 1989 (A&A 219, L23); keep Agnor & Hamilton 2006 (item 8). Copy the exact references from the study's Sources list.
- [ ] **Step 4:** `mise run docs:po`, translate, then `mise run docs:check` → PASS.
- [ ] **Step 5: Commit** `docs(science): document the captured moons of ice giants`.

### Task 6: Measure, reference, review (main session)

- [ ] **Step 1:** announce a window to mapgen1 and mapgen2; add a temporary counter (never committed) to `crates/regression/tests/moons_census.rs::the_giant_moons_census`: share of `IceGiant` with a placed capture, captures dropped (reach, bound), regular moons per captured giant, Roche drops of any giant moon. `mise run test:heavy`; report to the user; remove the counter (`git diff` clean on that file).
- [ ] **Step 2:** in an announced quiet window, `mise run test:heavy` then `mise run test:heavy:reference`; commit `test(regression): retake the generation-time reference after 2c`.
- [ ] **Step 3:** `mise run test:slow` (Rust crates touched).
- [ ] **Step 4:** `branch-reviewer` on the branch with this plan and the #1316 decisions (no build or test during another session's window).
- [ ] **Step 5:** `pr-shepherd`: PR into `main`, body `Closes #1316`, `Refs #604`; Linux digests from CI into `engine-digests.csv`. Merge only with the user's explicit approval.
