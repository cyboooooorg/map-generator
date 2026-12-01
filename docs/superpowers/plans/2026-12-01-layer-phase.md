# Layer phase (#868) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Name the equation-of-state phase of each interior layer in the
timeline contract and show it in the cross-section, with worlds
byte-identical.

**Architecture:** `science::eos::Phase` gains a `name`; the system
engine records it as a traced `timeline::LayerPhase` on each shell built
from an equation of state; `adapters` labels and shades it.

**Tech Stack:** Rust workspace (`science`, `timeline`, `system`,
`adapters`), `mise` tasks.

**Spec:** `docs/superpowers/specs/2026-12-01-layer-phase-design.md`

## Global Constraints

- No density law, bound or drawn value changes.
- Contract codes, exactly: `liquid-iron-alloy`, `solid-iron-alloy`,
  `olivine-pyroxene`, `bridgmanite-periclase`, `liquid-water`, `ice-ih`,
  `ice-iii`, `ice-v`, `ice-vi`, `ice-vii`.
- `Layer::phase` is `Some` exactly for shells built from an
  equation-of-state phase (`condensed()`), `None` elsewhere.
- System `ENGINE_VERSION` becomes 13; `REPORT_SCHEMA` stays 3.
- Do not touch `crates/adapters/src/png.rs` (mapgen2's W3b).
- Commits: Conventional Commits, English, docs in the same commit.

## Review Focus

- A timeline serialised before this change (no `phase` key) still
  deserialises, with `phase: None` (test in Task 2).
- `water(t)` index 1 is ice VI while the melting curve's index 1 is
  ice III: the name must come from the table, never the index (Task 3
  tests both tables).
- A mini-Neptune's rocky core goes through `condensed()` too: its
  shells get phases, its envelope does not (Task 3).
- A phase variant added later and missing from `text.rs` or `colour`
  must not fail the export (fallback test in Task 4).
- The trace nodes added shift node ids; the cause-graph tests that
  assert sources per shell field must include the new field (Task 3).

---

### Task 1: Name the phases in `science::eos`

**Files:**

- Modify: `crates/science/src/eos.rs` (`Phase` at ~372, constructors
  `core_alloy` ~503, `mantle` ~527, `ice_vii` ~551, `water` ~574,
  `water_on_melting_curve` ~607, tests module ~632)
- Modify: other `Phase { .. }` literals (`crates/science/src/dynamo.rs`,
  `crates/science/src/structure.rs`), `crates/science/README.md`
  (~42, `MaterialEos`: each phase is named)

**Interfaces:**

- Produces: `pub enum PhaseName { LiquidIronAlloy, SolidIronAlloy,
  OlivinePyroxene, BridgmanitePericlase, LiquidWater, IceIh, IceIii,
  IceV, IceVi, IceVii }` (derive `Clone, Copy, Debug, PartialEq, Eq,
  Hash`), and `Phase { up_to, density_law, pub name: PhaseName }`.

- [ ] **Step 1: Failing test** `each_table_names_its_phases` in the eos
  tests: the `name`s of `core_alloy()` are `[LiquidIronAlloy,
  SolidIronAlloy]`, `mantle()` `[OlivinePyroxene, BridgmanitePericlase]`,
  `water(Kelvin(300.0)).unwrap()` `[LiquidWater, IceVi, IceVii]`,
  `water_on_melting_curve()` `[IceIh, IceIii, IceV, IceVi, IceVii]`,
  `ice_vii()` `[IceVii]`.
- [ ] **Step 2:** `cargo test -p science each_table_names` fails to
  compile (no `name`).
- [ ] **Step 3:** add the enum and the field, set it in every
  constructor; synthetic phases in other modules' tests take any
  plausible name.
- [ ] **Step 4:** `cargo test -p science` passes.
- [ ] **Step 5:** commit `feat(science): name each phase of the
  equations of state`.

### Task 2: `LayerPhase` in the contract

**Files:**

- Modify: `crates/timeline/src/interior.rs` (enum after `Transport`,
  `Layer` 44-56, `traced_fields!` 58-64), `crates/timeline/src/lib.rs`
  (re-export), `crates/timeline/src/fixtures.rs:31`,
  `crates/timeline/README.md` (~56-62)

**Interfaces:**

- Produces: `timeline::LayerPhase` (`contract_enum!`, variants named as
  `PhaseName`, codes from Global Constraints); `Layer { .., pub phase:
  Option<Traced<LayerPhase>> }`, documented "The phase of the
  equation of state the layer is cut from; `None` for a layer without
  one (envelope, steam, a giant's core, a star's zones)".

- [ ] **Step 1: Failing tests** in the timeline tests:
  `layer_phase_codes_are_kebab_case` (each variant's `code()` and its
  serde string equal the listed code);
  `a_layer_without_a_phase_key_reads_as_none` (serialise a fixture
  layer, remove the `"phase"` key from the JSON value, deserialise:
  `phase == None`, rest equal).
- [ ] **Step 2:** `cargo test -p timeline phase` fails.
- [ ] **Step 3:** add the enum, the field and its `traced_fields!`
  entry; the fixture sets `phase: None`. README: the layer fields and
  `LayerPhase`, and that `phase` is optional. Every other `Layer`
  literal in the workspace (`system/src/planet/chain.rs:241`,
  `system/src/star.rs:210`, `adapters/src/text.rs:94`,
  `adapters/tests/cross_section.rs:24`) gets `phase: None` so the
  workspace builds.
- [ ] **Step 4:** `cargo test -p timeline` passes, `cargo build
  --workspace --tests` builds.
- [ ] **Step 5:** commit `feat(timeline): name each interior layer's
  phase`.

### Task 3: The system engine records the phase

**Files:**

- Modify: `crates/system/src/planet/interior.rs` (`ShellRecord` 50-57,
  `condensed()` ~392-444, steam shell ~605),
  `crates/system/src/planet/enveloped.rs` (~275, ~423),
  `crates/system/src/planet/chain.rs:241`, `crates/system/src/star.rs:210`,
  `crates/system/src/planet/codes.rs` (~126-142),
  `crates/system/src/lib.rs:33-63`, `crates/system/README.md:167-176`
- Test: `crates/system/src/planet/tests.rs` (near
  `an_earth_trial_has_earths_bulk_and_no_water_layer` ~342 and
  `a_temperate_water_world_has_a_water_layer` ~474)

**Interfaces:**

- Consumes: `PhaseName` (Task 1), `LayerPhase` (Task 2).
- Produces: `codes::LAYER_PHASE = "planet.layer.phase"`;
  `ShellRecord.phase: Option<Traced<LayerPhase>>`; a private
  `fn layer_phase(PhaseName) -> LayerPhase` (exhaustive match).

- [ ] **Step 1: Failing tests:**
  - `an_earths_layers_name_their_phases`: the Earth trial's core
    shells, centre out, have phases forming a subsequence of
    `[SolidIronAlloy, LiquidIronAlloy]` ending with `LiquidIronAlloy`
    (whether the model's centre passes 328.851 GPa is not asserted), and
    its mantle shells exactly `[BridgmanitePericlase, OlivinePyroxene]`;
    on every shell, `state == Liquid` exactly when the phase is
    `LiquidIronAlloy` or `LiquidWater`. In the existing source loop of
    `tests.rs` (~398-413, `an_earth_trial_has_earths_bulk_and_no_water_layer`),
    the phase node joins the checked nodes: code `LAYER_PHASE`, sources
    `[structure (central pressure), layer mass]`.
  - `a_temperate_water_world_names_its_water_phases`: water shells are,
    centre out, a subsequence of `[IceVii, IceVi, LiquidWater]` ending
    with `LiquidWater`.
  - `a_cold_icy_body_names_its_ices`: a water world beyond the ice
    line below 273.31 K: ice shells are a subsequence of `[IceVii,
    IceVi, IceV, IceIii, IceIh]` ending with `IceIh`, all `Material::Ice`.
  - `layers_without_an_equation_of_state_have_no_phase`: steam,
    envelope, a giant's core and a star's layers have `phase == None`;
    a mini-Neptune's condensed shells all have `Some`.
- [ ] **Step 2:** `cargo test -p system phase` fails.
- [ ] **Step 3:** in `condensed()`, `phase: Some(trace.record(
  Code::of(codes::LAYER_PHASE), layer_phase(eos.phases()[shell.phase]
  .name), &from)?)` with `eos` the `MaterialEos` of
  `layers[shell.layer]`; `None` in the other constructions; `chain.rs`
  copies it. `ENGINE_VERSION` 13 with its doc line ("13: a layer names
  the phase of its equation of state (#868); no drawn value changes")
  and the README's version section.
- [ ] **Step 4:** `cargo test -p system` and `cargo test -p regression`
  pass, the `Drawn` digests unchanged.
- [ ] **Step 5:** commit `feat(system)!: record each layer's phase`
  with a `BREAKING CHANGE:` footer saying engine 13 (as 6e71dd44 did).

### Task 4: Labels and shades in `adapters`

**Files:**

- Modify: `crates/adapters/src/text.rs` (catalogue, `layer_label`
  52-65, tests 92-130), `crates/adapters/src/cross_section.rs`
  (`colour` 208-231), `crates/adapters/tests/cross_section.rs:24`,
  `crates/adapters/README.md:77-101`, `crates/cli/README.md:53-75`

**Interfaces:**

- Consumes: `LayerPhase` (Task 2).
- Produces: `pub fn phase(LayerPhase) -> Option<&'static str>`: the
  words a label adds (`"olivine, pyroxene"`, `"bridgmanite,
  periclase"`, `"Ih"`, `"III"`, `"V"`, `"VI"`, `"VII"`), `None` when
  the material and state already say it (core alloys, liquid water);
  `layer_label` puts the words after the material, bare for an
  `Ice` layer, in parentheses otherwise, and gives:

  | Layer | Label |
  |---|---|
  | Rock, olivine-pyroxene | `Rock (olivine, pyroxene), solid` |
  | Rock, bridgmanite-periclase | `Rock (bridgmanite, periclase), solid` |
  | Ice, ice-ih … ice-vii | `Ice Ih, solid` … `Ice VII, solid` |
  | Iron, liquid-iron-alloy | `Iron, liquid` |
  | Water, liquid-water | `Water, liquid` |

  A variant missing from the catalogue falls back to its code, in
  parentheses after the material (`Rock (some-code), solid`).

- [ ] **Step 1: Failing tests** in `text.rs`: each row of the table
  (the five ices each); in `cross_section.rs` tests: the two mantle
  phases have different fills, the five ices have five different
  fills, a layer with `phase: None` keeps today's fill, a non-solid
  layer keeps its material-and-state fill whatever its phase.
- [ ] **Step 2:** `cargo test -p adapters` fails.
- [ ] **Step 3:** implement; for a solid layer `colour` matches on the
  phase first (mantle and ice phases), then falls back to
  `(material, state)`, so a partly molten or liquid layer keeps its
  state's fill. Shades: upper mantle `#8b5a2b`
  (today's rock), lower mantle a darker `#6b4423`; ices from `#cfe8f5`
  (Ih) darkening to about `#7fa8c4` (VII). READMEs: the labels and
  shades by phase.
- [ ] **Step 4:** `cargo test -p adapters` passes; run the CLI's
  `system --cross-sections DIR` on a seed whose report holds a cold
  icy body (search a few seeds) and check its SVG legend shows
  distinct ices and the rocky planets two named mantle layers.
- [ ] **Step 5:** commit `feat(adapters): label and shade each layer's
  phase`.

### Task 5: Verification

- [ ] `mise run test` (tiers 1 and 2 with their budgets),
  `mise run test:heavy` (output pasted in the PR), `mise run lint`,
  `mise run md:lint`: all pass. (origin/main has no `test:slow` task
  any more: the tiers replaced it.)
- [ ] `world-coherence-checker`: worlds of origin/main and the branch
  byte-identical.
- [ ] `branch-reviewer` on the branch with the spec and this plan.
- [ ] PR into `main` with `Closes #868`.
