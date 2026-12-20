# Titan's hydrated core (#534, part 1) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the asked Titan gets a hydrated, iron-free rock core of
constant density 2591 kg/m³ under a pinned water share, so that its
$C/MR^2$ and radius come out within 2 % of the measured values.

**Architecture:** a constant-density law in `science::eos` and a
`hydrated_silicate` material; a new contract phase `hydrated-silicate`;
an archetype pin `rock_density` that `planet::draws` records as an input
leaf and `interior::condensed` reads to swap the mantle's law. The
`titan-like` archetype pins no iron core, the derived water share and the
core's density.

**Tech Stack:** Rust (crates `science`, `timeline`, `system`,
`adapters`), mdBook docs with `docs/science/po/fr.po`.

**Spec:** [study 89](https://github.com/cyboooooorg/map-generator/wiki/89-titan-interior),
sections 5 to 7 (decisions of 2026-12-18).

## Global Constraints

- Every number in `science` and `system` carries `Source:`,
  `Calibration:` or `Definition:` (CLAUDE.md, No invented data, rule 3).
  This plan adds no calibration.
- Core density: 2591 kg/m³ and core radius 2026 km, Petricca et al.
  2025, *Nature* 648, 556, doi:10.1038/s41586-025-09818-x (Results
  text; Methods, "Modelling Titan's interior": "The radial layers are
  assumed to be uniform, that is, described by average physical
  properties").
- Water share of `titan-like`: Definition,
  `1 − ρc · (4/3) π rc³ / M`, with `M` the archetype's pinned mass,
  0.0225 Earth masses (one shared constant, not two literals). About
  0.328. The science test of Task 2 applies the same definition to its
  own `TITAN_MASS` (1345.5e20 kg), about 0.329.
- Targets: $C/MR^2$ within 2 % of 0.3414 (Iess et al. 2010; the band
  covers 0.341 to 0.344, study 89 § 3); radius within 2 % of 2574.7 km.
- System engine: bump from 90 to 94 (agreed with mapgen1 on 2026-12-18;
  it holds 91 to 93; if it merges first, take its number plus one). Update
  `crates/regression/data/engine-digests.csv` (mac lines from tier 2,
  Linux from CI; the `system` lines move to version 94 even if their
  digests, taken on the reference systems, do not change), and retake the time reference
  (`test:heavy` then `test:heavy:reference`) in an announced quiet window.
- `crates/system` touched: mapgen1 was told on 2026-12-18. The
  new `LayerPhase` variant is a timeline contract change: agreed by
  mapgen1 and mapgen2 on 2026-12-18.
- No build, test or probe while another session's quiet window is open.
- Any change to `docs/science` updates `docs/science/po/fr.po` in the
  same commit (`mise run docs:po`, fill fuzzy entries with non-breaking
  spaces, `msgcat` to rewrap, `mise run docs:check`). Markdown at 80
  columns; crate READMEs at 300 lines at most.
- Do not edit the legacy-wording sections of `planet-interiors.md`
  ("Partly differentiated moons", "A moon's core and water"): they belong
  to #1356, which this branch must not touch.
- Never `#[ignore]` a failing test. A tier-3 band that breaks is
  reported to the main session, not widened.

## Review Focus

1. A zero-mass iron core (`core_mass_fraction` 0): `structure::integrate`
   already skips a zero-mass layer (`empty_layers_are_skipped`), so no
   iron shell is published; the risk is a reader of the core's mass or
   radius (spin, dynamo, impacts) dividing by zero. Task 3's test checks
   that the asked Titan's state validates (`asked_moon_state` calls
   `validate`) with no iron shell.
2. Every other archetype and every drawn body stays byte-identical
   except through the engine number: `rock_density: None` everywhere
   but `titan-like`.
3. `DensityLaw::Constant` under the phase search (Brent's method on
   phase boundaries) and under `pressure(rho)`: a constant law has one
   density, so `pressure` cannot invert it.
4. The cross-section and the text adapters meet a phase they did not
   know: `hydrated-silicate` must render as rock, not as `FALLBACK`.
5. The shell: the core now holds about 67 % of Titan's mass as rock
   (at most 60 % before, iron included), so the radiogenic heat
   rises and the shell should thin. Task 4 measures it; nothing in
   this plan tunes it.

---

### Task 1: the `hydrated-silicate` contract phase

Model: sonnet. Agreed by mapgen1 and mapgen2 on 2026-12-18. It comes
first: `system`'s `layer_phase` matches `PhaseName` exhaustively, so
Task 2's new `PhaseName` needs this variant to compile.

**Files:**

- Modify: `crates/timeline/src/interior.rs` (`LayerPhase`),
  `crates/timeline/README.md` (phase list)
- Modify: `crates/adapters/src/text.rs` (`phase`),
  `crates/adapters/src/cross_section.rs` and
  `crates/adapters/src/cross_section/texture.rs` (rock rendering)

**Interfaces:**

- Produces: `LayerPhase::HydratedSilicate`, serialized
  `"hydrated-silicate"`.

- [ ] **Step 1: Write the failing tests**

Timeline: the variant round-trips through serde as
`"hydrated-silicate"`. Adapters: `text::phase(LayerPhase::HydratedSilicate)`
is `Some("hydrated silicate")`; a solid rock layer of that phase gets
the upper mantle's fill and texture kind (`"#8b5a2b"`,
`Kind::UpperMantle`), not the fallback.

- [ ] **Step 2: Run and see them fail**

Run: `cargo test -p timeline -p adapters`
Expected: FAIL on the missing variant.

- [ ] **Step 3: Implement** the variant and the adapter arms.

- [ ] **Step 4: Run** `cargo test -p timeline -p adapters`.
  Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(timeline): add the hydrated-silicate layer phase"
```

### Task 2: a constant-density hydrated silicate in `science`

Model: sonnet.

**Files:**

- Modify: `crates/science/src/eos.rs` (`DensityLaw`, `PhaseName`, new
  constructor)
- Modify: `crates/science/src/structure.rs` (tests: the Titan check)
- Modify: `crates/system/src/planet/interior.rs` (`layer_phase`: the
  `PhaseName::HydratedSilicate => LayerPhase::HydratedSilicate` arm)
- Modify: `crates/science/README.md` (the material list, if it names
  them)
- Modify: `docs/science/planet-interiors.md` (accuracy table, the
  "**Titan.**" paragraph, the "**Titan.**" bullet of "Where it departs
  from the science"), `docs/science/po/fr.po`

**Interfaces:**

- Consumes: `LayerPhase::HydratedSilicate` (Task 1).
- Produces: `DensityLaw::Constant(KilogramPerCubicMetre)`;
  `PhaseName::HydratedSilicate`;
  `pub fn hydrated_silicate(density: KilogramPerCubicMetre) -> MaterialEos`
  (one unbounded phase, named `HydratedSilicate`, of that constant law).

- [ ] **Step 1: Write the failing tests**

In `eos.rs` tests: `hydrated_silicate_is_constant` asserts
`hydrated_silicate(KilogramPerCubicMetre(2591.0)).density(p)` is
2591.0 at `p` = 0, 1 GPa and 10 GPa, and its phase name is
`PhaseName::HydratedSilicate`.

In `structure.rs`, replace Titan's radius-only check in
`icy_bodies_within_two_percent` by a two-layer Titan: a
`hydrated_silicate(2591)` core of mass `(1 − w) M` under
`water_on_melting_curve()` of mass `w M`, with `w` from the Global
Constraints' definition applied to the test's `TITAN_MASS`, and the core's
radius and density as test constants citing Petricca et al. 2025. Assert
`check_body("Titan", &titan, TITAN_RADIUS, Some(TITAN_MOMENT))` with
`TITAN_MOMENT` = 0.3414 (Iess et al. 2010). Remove `TITAN_SPLIT`.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p science --lib -- hydrated_silicate icy_bodies`
Expected: compile errors on the missing items.

- [ ] **Step 3: Implement**

`Constant` returns its density at any finite pressure ≥ 0
(`EosError::OutOfRange` otherwise); its `pressure(rho)` returns
`EosError::OutOfRange` (a constant law has no inverse). The round-trip
test `density_inverts_pressure` lists its materials by hand: do not add
`hydrated_silicate` to it. Doc comments carry
`Source:` lines.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p science --lib` and `cargo check -p system`
Expected: PASS. If Titan's moment is outside 2 %, stop and report the
value: no tuning (the two-layer uniform estimate of study 89 is 0.3454;
the melting curve's denser deep ice should bring it lower).

- [ ] **Step 5: Docs, then commit**

Accuracy table: the Titan $C/MR^2$ row gets the new model value and
error; the "**Titan.**" paragraph and bullet say the hydrated,
iron-free core of Petricca et al. 2025, its constant density (a
departure: not compressed) and cite study 89. Update `fr.po`.

```bash
git commit -m "feat(science): add a constant-density hydrated silicate"
```

### Task 3: the asked Titan's hydrated core

Model: opus (a format of the draw trace and an engine bump).

**Files:**

- Modify: `crates/system/src/archetype.rs` (`ArchetypeComposition`,
  `FREE`, `titan-like` placement and composition)
- Modify: `crates/system/src/planet/draws.rs` (`Drawn`, `record`)
- Modify: `crates/system/src/planet/codes.rs` (new code)
- Modify: `crates/system/src/planet/interior.rs` (`condensed`)
- Modify: `crates/system/src/lib.rs` (`ENGINE_VERSION`)
- Test: `crates/system/src/planet/chain_tests.rs`
- Modify: `docs/science/planet-interiors.md` (ice-shell section's
  "Titan's interior is #534"; the archetype's water share),
  `docs/science/po/fr.po`, `crates/regression/data/engine-digests.csv`

**Interfaces:**

- Consumes: `hydrated_silicate` (Task 2), `LayerPhase::HydratedSilicate`
  (Task 1).
- Produces: `ArchetypeComposition::rock_density: Option<f64>`
  (kg/m³; `None` keeps the drawn mantle); `Drawn::rock_density:
  Option<Traced<KilogramPerCubicMetre>>`, an input leaf under code
  `planet.rock-density`.

- [ ] **Step 1: Write the failing test**

`an_asked_titan_has_a_hydrated_core` in `chain_tests.rs`, on
`TITAN_LIKE`. From `asked_moon_chain`, the interior is
`chained.living.settled.bare.body` (`Body::Rocky(interior)`): its
`structure.moment_of_inertia` within 2 % of 0.3414 and
`structure.radius` within 2 % of 2574.7 km. From `asked_moon_state`
(which validates the state): no layer of `Material::Iron`, and the
innermost layer's phase is `LayerPhase::HydratedSilicate`.

- [ ] **Step 2: Run and see it fail**

Run: `cargo test -p system --lib -- an_asked_titan`
Expected: FAIL (an iron core and a drawn water share).

- [ ] **Step 3: Implement**

`titan-like`: `core_mass_fraction: Some(0.0)`,
`water_fraction: Some((W, W))` with `W` the Definition of the Global
Constraints (a `const` from `TITAN_CORE_DENSITY`, `TITAN_CORE_RADIUS`
and the mass constant shared with its placement),
`rock_density: Some(TITAN_CORE_DENSITY)`; replace its comment's "about
half its mass" with the derivation and cite study 89. In `record`,
record the leaf when the archetype sets it. In `condensed`, take
`hydrated_silicate` for the mantle when `rock_density` is set, cite its
node among the layer inputs. Keep the zero-mass core layer:
`integrate` skips it, and `core_mass` stays recorded (0 kg). Bump
`ENGINE_VERSION` to 94.

- [ ] **Step 4: Run** `mise run test` (tiers 1 and 2) and
  `cargo clippy -p science -p timeline -p adapters -p system --all-targets -- -D warnings`.
  Expected: PASS, except the digest check until Step 5. A tier-1 test of
  another moon or planet that moves is a bug of Review Focus 2.

- [ ] **Step 5: Digests, docs, commit**

Tier 2 prints the mac digest lines; write them into
`engine-digests.csv` under version 94, then `mise run engine:digests`
passes. Update the docs and `fr.po`.

```bash
git commit -m "feat(system): give the asked Titan a hydrated iron-free core"
```

The body names system engine 94 and study 89; footer `Refs: #534`.

### Task 4: measure the shell (main session, in an announced window)

Not a subagent task: the main session announces the window to mapgen1
and mapgen2, then sends "window closed".

- [ ] **Step 1:** with a temporary counter, never committed, on the
  tier-3 moons census (`crates/regression/tests/moons_census.rs`,
  titan-like), read for the asked Titan on `origin/main` and
  on the branch: shell and ocean thickness, the heat at the shell's base
  by source (radiogenic, tidal, secular), the base temperature, the
  ammonia per kilogram of ice; also the radius and the surface gravity,
  which mapgen1 needs (its Titan climate work re-measures if it merges
  second).
- [ ] **Step 2:** post the table on #534. Over 230 km on the branch, the
  study's part 2 starts from it; under 230 km with an ocean, tighten
  `an_asked_titan_has_an_ocean` to `thickness < 230 km` (its doc cites
  #534's target) on this branch, its own commit.
- [ ] **Step 3:** run tier 3 (`test:heavy`) and retake the reference
  (`test:heavy:reference`) in the same window; report any census band
  that breaks (`moons_census.rs`, titan-like).

### Task 6: refit the ammonia share on the sourced Titan

Model: opus (a calibration refit across tests and docs). Added on
2026-12-19 after the branch review: study 89 § 8, option A, decided by
the user. Runs after Tasks 1 to 5's fixes (commit 3b9dbade).

**Why:** `AMMONIA_DECOMPOSED` (ξ, 0.120) is a calibration fitted on the
`TITAN` fixture (water 0.45, an unsourced iron core of 0.20). With the
sourced composition (water `TITAN_WATER_FRACTION`, about 0.328, inside
Fortes 2012's 21 to 36 % that the docs already cite; the hydrated
iron-free core) the asked Titan's N2 falls by about 38 % and half its
seeds collapse to the N2 frost.

**Files:**

- Modify: `crates/system/src/planet/tests.rs` (`TITAN` fixture) and
  whatever builds a planet from a fixture (`Drawn::fixed` takes
  `rock_density: None` today) so the fixture can carry the hydrated core
- Modify: `crates/science/src/outgassing.rs` (`AMMONIA_DECOMPOSED` and
  its doc: the new fit and the inputs it absorbs)
- Modify: tests that pin numbers moved by the refit (air, settled,
  climate fixtures, ice shell); `docs/science/planet-atmospheres.md`
  (*Titan's nitrogen*: calibration paragraph, effect on the reference
  bodies, calibration table), any other doc quoting ξ or the reference
  Titan's composition (`how-many-moons.md` ~670), `fr.po`;
  `crates/regression/data/engine-digests.csv` (mac `system,94` lines if
  the digests move; system engine stays 94, this is the same PR).

- [ ] **Step 1:** the `TITAN` fixture takes the archetype's sourced
  composition: `core_mass_fraction` 0, water `TITAN_WATER_FRACTION`
  (shared with `system::archetype`, one constant), rock density
  `TITAN_CORE_DENSITY` (science constants). Its comments cite study 89
  and Petricca et al. 2025 instead of "legacy's core fraction".
- [ ] **Step 2:** refit ξ exactly as #679 did (the calibration
  paragraph of *Titan's nitrogen*): ξ = (1.418 bar − the fixture's rock
  N2) / (the N2 its kept NH3 would make at ξ = 1), kept to three
  digits. Report the new ξ and its inputs. Expect about 0.19, inside the
  0.18 to 0.36 that Erkaev et al. 2020's loss allows; say so in the doc.
  If it lands outside 0.1 to 0.4, stop and report.
- [ ] **Step 3:** `titan_holds_its_nitrogen` passes unchanged (its
  target is sourced). Every other moved test: a sourced target must
  still pass (a failure is a finding, report it, do not loosen it); a
  regression pin (a number recorded from a run) is re-pinned with the
  new value written in its doc and in the docs' "effect" paragraph.
  The reference Titan's settled climate (1.467 bar, 94 K window) must
  still pass.
- [ ] **Step 4:** `mise run test`, clippy `-D warnings` on the touched
  crates, `mise run docs:check`; mac digests rewritten if they move
  (`mise run engine:digests` then fails only on the Linux line).
- [ ] **Step 5:** commit "fix(science): refit the ammonia share on the
  sourced Titan", body: study 89 § 8, old and new ξ, `Refs: #534`.
- [ ] **Step 6 (main session, announced window):** with a temporary
  probe, measure on main and on the branch the N2, pressure and
  surface temperature of the asked Titan (8 seeds) and of the drawn
  icy moons of the moons census' free systems; then tier 3 and the
  reference again; post the table on #534 and send mapgen1 Titan's
  range.

### Task 7: a young methane pulse (#1070), then Task 6's refit

Model: opus. Decided on 2026-12-19 (study 89 § 10, design E1, τ = 470
Myr). Task 6 stopped because the sourced `TITAN` fixture outgasses about
7.7 bar of CH4 over 4.5 Gyr where the photolysis destroys about 11: a
steady supply sits on a knife's edge. Task 6's edits (the fixture with
`rock_density`, ξ 0.224) are in the worktree, uncommitted; this task
finishes them together with the pulse, in this order.

**Design E1.** The CH4 a body outgasses over its life, `S` (today's
outgassed node), is supplied evenly over its age, except a share
`METHANE_PULSE_SHARE` (f) released evenly over the last
`METHANE_PULSE_WINDOW` (τ) on top: the supply rate is
`(1 − f) S / age`, plus `f S / τ` over `[age − τ, age]`. The stock
today integrates supply minus the photolysis' destruction (the existing
Lyman α history, Y unchanged), never below zero. A body younger than τ
takes the window as its age.

- `METHANE_PULSE_WINDOW` = Gyr(0.47). Source: Mandt et al. 2012, *ApJ*
  749, 160, Abstract (Titan's methane at most 470 Myr old, from its
  12C/13C).
- `METHANE_PULSE_SHARE`: Calibration, fitted on Titan's methane seen,
  `TITAN_METHANE_SEEN` (about 0.057 bar by weight, air plus seas), on
  the sourced fixture, kept to two significant digits; expect about
  0.1. If the fit needs f outside (0, 0.5], stop and report.

**Files:** `crates/science/src/photochemistry.rs` (`methane_left` takes
the pulse; keep one function, update its callers and doc),
its tests; `crates/system/src/planet/air.rs` (the photolysed node cites
what it reads; no new input leaf unless the trace needs it);
`crates/system/src/planet/air_tests.rs` (`titan_keeps_its_methane`:
the stock within 10 % of `TITAN_METHANE_SEEN`, replacing "above seen,
below given"); Task 6's files; `docs/science/planet-atmospheres.md`
(*Titan's methane stock* rewritten: the pulse replaces the 2.11 bar
"reservoir" departure; the photolysis section; the steady-supply
departure; calibration table), `fr.po`; digests (mac `system,94`).

- [ ] **Step 1:** tests first: a science test that a supply below the
  destruction keeps nothing without a pulse and keeps the pulse's
  excess with one; `titan_keeps_its_methane` on the new target.
- [ ] **Step 2:** implement the pulse; fit f on the sourced fixture
  (report the inputs: S, destroyed over τ, the stock); then refit ξ as
  Task 6 Step 2 (expect 0.224) and check that the N2 fit still holds.
- [ ] **Step 3:** every sourced target passes: Titan's N2 1.418 bar
  ±10 %, its methane, its reducing air, `titan_has_its_seas` (1.467 bar,
  94 K window), `callisto_loses_its_methane`, Mars's trace. Regression
  pins re-pinned with their docs. A failing sourced target: stop and
  report.
- [ ] **Step 4:** `mise run test`, clippy `-D warnings`, `cargo fmt`,
  `mise run docs:check` (0 fuzzy), mac digests; remove any temporary
  probe (`zz_probe_titan` in `air_tests.rs`).
- [ ] **Step 5:** two commits: "feat(science): release a young methane
  pulse over the last 470 Myr" (`Closes: #1070` footer, `Refs: #534`),
  then "fix(science): refit the ammonia share on the sourced Titan"
  (Task 6, `Refs: #534`). Bodies: study 89 §§ 8 to 10, old and new
  values.
- [ ] **Step 6 (main session):** Task 6 Step 6's measurement, with the
  methane added.

### Task 5: review and pull request

- [ ] `branch-reviewer` once, on the branch against study 89 and this
  plan (no build or test during another session's window).
- [ ] Fixes, then `mise run test` again.
- [ ] `pr-shepherd`: PR into `main`, `Refs #534` (part 2, the shell,
  may remain), CI Linux digest lines into the CSV.
