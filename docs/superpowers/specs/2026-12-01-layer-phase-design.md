# Name each interior layer's phase in the timeline contract (#868)

Short design, approved on 2026-12-01.

## Why

The system engine cuts a planet's interior by the phase of each
material's equation of state, but a timeline `Layer` only carries a
material and a state. Two adjacent layers of different phases then look
the same: every rocky planet shows two "Rock, solid" layers (upper and
lower mantle), a cold icy body up to five "Ice, solid" layers (ices Ih,
III, V, VI, VII). The SVG cross-section of #864 shows them that way, and
the viewer's cut (T10), the moons (T2), the ice shells (T3) and the
stylised cross-sections (#870) will read the same contract. The rewrite
design promises layers with their "material or phase".

## Goals

- Every layer built from a phase of an equation of state names that
  phase in the contract.
- The cross-section labels and shades each phase.
- No drawn or computed value changes: worlds stay byte-identical.

## Non-goals

- No new physics, no new phase (high-pressure branches are #616).
- No phase for layers without an equation-of-state table: envelopes,
  steam, a giant's ice-rock core, a star's zones (`None`).

## Approaches

1. **Tag each phase in `science::eos` (chosen).** `science::eos::Phase`
   gains a `name` field, a science enum set by each constructor
   (`core_alloy`, `mantle`, `water`, `water_on_melting_curve`,
   `ice_vii`). The system engine maps it to the contract enum. A phase
   added later (#616) gets its name where its density law is written.
2. Translate the positional `shell.phase` in the system engine from the
   layer kind and the presence of liquid water. Smaller, but the same
   index means ice VI in `water(t)` and ice III on the melting curve,
   and it breaks silently when #616 inserts a phase.
3. Set aside by the issue: split `Material::Rock` (fixes the mantle, not
   the ices), infer the phase in adapters (redoes the engine's physics).

## Design

- `science::eos`: `pub enum PhaseName` with `LiquidIronAlloy`,
  `SolidIronAlloy`, `OlivinePyroxene`, `BridgmanitePericlase`,
  `LiquidWater`, `IceIh`, `IceIii`, `IceV`, `IceVi`, `IceVii`;
  `Phase { up_to, density_law, name }`. No number changes.
- `timeline::interior`: `contract_enum! LayerPhase` with the codes
  `liquid-iron-alloy`, `solid-iron-alloy`, `olivine-pyroxene`,
  `bridgmanite-periclase`, `liquid-water`, `ice-ih`, `ice-iii`, `ice-v`,
  `ice-vi`, `ice-vii`; `Layer` gains `phase: Option<Traced<LayerPhase>>`
  (in `traced_fields!`). Rule: `Some` exactly when the layer is a phase
  of an equation-of-state table.
- `system`: `ShellRecord` gains `phase: Option<Traced<LayerPhase>>`.
  `condensed()` reads the name of `layers[shell.layer].1.phases()
  [shell.phase]` and records it under a new node code
  `planet.layer.phase` (from the central pressure and the layer mass,
  as the state by pressure). The other shell records and the star's
  layers set `None`; `chain.rs` copies the field.
- `adapters`: `text::phase(LayerPhase)` and `layer_label` put the phase
  after the material when it adds something, in parentheses except
  after "Ice": "Rock (olivine, pyroxene), solid", "Rock (bridgmanite,
  periclase), solid", "Ice VII, solid", "Ice Ih, solid"; the core ("Iron, liquid") and liquid
  water ("Water, liquid") keep their labels, the state already says it.
  `cross_section::colour` gives each solid mantle phase and each ice
  its own shade (ices darker with pressure); a layer that is not solid,
  or of a phase without a shade, keeps the material and state colour.
- Versions: system `ENGINE_VERSION` 12 to 13 (agreed with mapgen1 and
  mapgen2 on 2026-12-01), because a cached timeline of 12 would come
  back without phases. `REPORT_SCHEMA` stays 3: an optional field added
  inside the timelines, and the report carries `engine`. The timeline
  README has no contract version and gets none.
- The new trace nodes shift the node ids of the timelines and the cause
  graph: expected with the engine bump, no drawn value moves.

## Tests and proof

- Unit tests first: the science tags of each table; the system's layers
  of an Earth-like planet (olivine-pyroxene then bridgmanite-periclase
  above 23.83 GPa, core liquid then solid), of a cold icy body (ices in
  order), of a temperate water world (liquid water, ice VI, ice VII);
  `None` on envelopes and stars; labels and colours in adapters;
  the contract enum's codes and serde round trip with and without the
  field.
- `mise run test` (tiers 1 and 2), `mise run test:heavy`, the
  regression digests unchanged, and `world-coherence-checker` proving
  worlds byte-identical against origin/main.

## Docs

`crates/timeline/README.md` (the layer fields and `LayerPhase`),
`crates/adapters/README.md` (labels and shades), `crates/cli/README.md`
(cross-sections), `crates/system/README.md` and the `ENGINE_VERSION`
doc (version 13).
