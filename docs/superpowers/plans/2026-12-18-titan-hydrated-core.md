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
  0.328.
- Targets: $C/MR^2$ within 2 % of 0.3414 (Iess et al. 2010; the band
  covers 0.341 to 0.344, study 89 § 3); radius within 2 % of 2574.7 km.
- System engine: bump from 90 to 94 (agreed with mapgen1 on 2026-12-18;
  it holds 91 to 93; if it merges first, take its number plus one). Update
  `crates/regression/data/engine-digests.csv` (mac lines from tier 2,
  Linux from CI), and retake the time reference (`test:heavy` then
  `test:heavy:reference`) in an announced quiet window.
- Before the first commit touching `crates/system`: tell mapgen1. The
  new `LayerPhase` variant is a timeline contract change: agreed by
  mapgen1 and mapgen2 on 2026-12-18.
- No build, test or probe while another session's quiet window is open.
- Any change to `docs/science` updates `docs/science/po/fr.po` in the
  same commit (`mise run docs:po`, fill fuzzy entries with non-breaking
  spaces, `msgcat` to rewrap, `mise run docs:check`). Markdown at 80
  columns; crate READMEs at 300 lines at most.
- Never `#[ignore]` a failing test. A tier-3 band that breaks is
  reported to the main session, not widened.

## Review Focus

1. A zero-mass iron core (`core_mass_fraction` 0): the integration must
   not publish an empty iron shell, nor divide by its mass anywhere
   (spin, dynamo, impacts read the structure).
2. Every other archetype and every drawn body stays byte-identical
   except through the engine number: `rock_density: None` everywhere
   but `titan-like`.
3. `DensityLaw::Constant` under the phase search (Brent's method on
   phase boundaries) and under `pressure(rho)`: a constant law has one
   density, so `pressure` cannot invert it.
4. The cross-section and the text adapters meet a phase they did not
   know: `hydrated-silicate` must render as rock, not as `FALLBACK`.
5. The shell: the core now holds about 67 % of Titan's mass as rock
   (at most 60 % before, iron included), so the radiogenic heat rises and the shell
   should thin. Task 4 measures it; nothing in this plan tunes it.

---

### Task 1: a constant-density hydrated silicate in `science`

Model: sonnet.

**Files:**

- Modify: `crates/science/src/eos.rs` (`DensityLaw`, `PhaseName`, new
  constructor)
- Modify: `crates/science/src/structure.rs` (tests: the Titan check)
- Modify: `crates/science/README.md` (the material list, if it names
  them)
- Modify: `docs/science/planet-interiors.md` (accuracy table, the
  "**Titan.**" paragraph, the "**Titan.**" bullet of "Where it departs
  from the science"), `docs/science/po/fr.po`

**Interfaces:**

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
Constraints' definition and `TITAN_MASS` (sourced test constants of
Petricca et al. 2025 in the test module). Assert
`check_body("Titan", &titan, TITAN_RADIUS, Some(TITAN_MOMENT))` with
`TITAN_MOMENT` = 0.3414 (Iess et al. 2010). Remove `TITAN_SPLIT`.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p science --lib -- hydrated_silicate icy_bodies`
Expected: compile errors on the missing items.

- [ ] **Step 3: Implement**

`Constant` returns its density at any finite pressure ≥ 0
(`EosError::OutOfRange` otherwise); its `pressure(rho)` returns
`EosError::OutOfRange` (a constant law has no inverse), and the
round-trip test near `eos.rs:822` skips it. Doc comments carry
`Source:` lines.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p science --lib`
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

### Task 2: the `hydrated-silicate` contract phase

Model: sonnet. Starts only after mapgen1 and mapgen2 agreed.

**Files:**

- Modify: `crates/timeline/src/interior.rs` (`LayerPhase`),
  `crates/timeline/README.md` (phase list)
- Modify: `crates/system/src/planet/interior.rs` (`layer_phase`)
- Modify: `crates/adapters/src/text.rs` (`phase`),
  `crates/adapters/src/cross_section.rs` and
  `crates/adapters/src/cross_section/texture.rs` (rock rendering)

**Interfaces:**

- Consumes: `PhaseName::HydratedSilicate` (Task 1).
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

- [ ] **Step 3: Implement** the variant, the `layer_phase` arm and the
  adapter arms.

- [ ] **Step 4: Run** `cargo test -p timeline -p adapters -p system --lib`.
  Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git commit -m "feat(timeline): add the hydrated-silicate layer phase"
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

- Consumes: `hydrated_silicate` (Task 1), `LayerPhase::HydratedSilicate`
  (Task 2).
- Produces: `ArchetypeComposition::rock_density: Option<f64>`
  (kg/m³; `None` keeps the drawn mantle); `Drawn::rock_density:
  Option<Traced<KilogramPerCubicMetre>>`, an input leaf under code
  `planet.rock-density`.

- [ ] **Step 1: Write the failing test**

`an_asked_titan_has_a_hydrated_core` in `chain_tests.rs`, on
`TITAN_LIKE` through `asked_moon_chain`: the interior's
`structure.moment_of_inertia` within 2 % of 0.3414; its radius within
2 % of 2574.7 km; no shell of material iron; the innermost shell's
phase is `LayerPhase::HydratedSilicate`.

- [ ] **Step 2: Run and see it fail**

Run: `cargo test -p system --lib -- an_asked_titan`
Expected: FAIL (an iron core, $C/MR^2$ near 0.319).

- [ ] **Step 3: Implement**

`titan-like`: `core_mass_fraction: Some(0.0)`,
`water_fraction: Some((W, W))` with `W` the Definition of the Global
Constraints (a `const` from `TITAN_CORE_DENSITY`, `TITAN_CORE_RADIUS`
and the mass constant shared with its placement),
`rock_density: Some(TITAN_CORE_DENSITY)`; replace its comment's "about
half its mass" with the derivation and cite study 89. In `record`,
record the leaf when the archetype sets it. In `condensed`, take
`hydrated_silicate` for the mantle when `rock_density` is set, cite its
node among the layer inputs, and leave out a zero-mass core layer. Bump
`ENGINE_VERSION` to the number agreed with mapgen1.

- [ ] **Step 4: Run** `mise run test` (tier 1) and
  `cargo clippy -p science -p timeline -p adapters -p system -- -D warnings`.
  Expected: PASS. A tier-1 test of another moon or planet that moves is
  a bug of Review Focus 2.

- [ ] **Step 5: Digests, docs, commit**

Tier 2 (`mise run test:tier2`) prints the
mac digest lines; copy them into `engine-digests.csv`. Update the docs
and `fr.po`.

```bash
git commit -m "feat(system)!: give the asked Titan a hydrated iron-free core"
```

with a `BREAKING CHANGE:` footer naming the new contract phase and the
engine number.

### Task 4: measure the shell (main session, in an announced window)

Not a subagent task: the main session announces the window to mapgen1
and mapgen2, then sends "window closed".

- [ ] **Step 1:** with a temporary counter, never committed, on the
  tier-3 asked-moon tests, read for the asked Titan on `origin/main` and
  on the branch: shell and ocean thickness, the heat at the shell's base
  by source (radiogenic, tidal, secular), the base temperature, the
  ammonia per kilogram of ice; also the radius and the surface gravity,
  which mapgen1 needs (its Titan climate work re-measures if it merges
  second).
- [ ] **Step 2:** post the table on #534. Over 230 km on the branch, the
  study's part 2 starts from it; under 230 km with an ocean, tighten
  `an_asked_titan_has_an_ocean` to `thickness < 230 km` (its doc cites
  #534's target) in Task 3's branch.
- [ ] **Step 3:** run tier 3 (`test:heavy`) and retake the reference
  (`test:heavy:reference`) in the same window; report any census band
  that breaks (`moons_census.rs`, titan-like).

### Task 5: review and pull request

- [ ] `branch-reviewer` once, on the branch against study 89 and this
  plan (no build or test during another session's window).
- [ ] Fixes, then `mise run test` again.
- [ ] `pr-shepherd`: PR into `main`, `Refs #534` (part 2, the shell,
  may remain), CI Linux digest lines into the CSV.
