# Stylised cross-sections Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Draw the SVG cross-sections in a textured style by default,
keep the schematic style behind `--cross-section-style schematic`, and
add leader lines from each layer to its legend row in both styles.

**Architecture:** `cross_section.rs` keeps the layout (radii, legend,
leaders, note) and takes a `CrossSectionStyle`; a new child module
`cross_section/texture.rs` holds the textured style's palette, `<defs>`
and per-layer overlays. The CLI threads the style from a new option to
`write_cross_section`.

**Tech Stack:** Rust, hand-written SVG, clap 4 (derive).

**Spec:** `docs/superpowers/specs/2026-12-01-stylised-cross-sections-design.md`

## Global Constraints

- Plain SVG written by hand; no new dependency.
- Same profile and style give the same bytes; every `feTurbulence` has
  a fixed `seed` attribute; no other source of variation.
- No change to physics, engines, worlds or `.world` files.
- Do not touch `crates/adapters/src/png.rs`.
- Keep: one `<path class="layer" …>` per layer on its own line, with
  the arc ` A <r> ` the existing `drawn_radii` test helper parses; the
  legend texts; the true-scale radii; the 2 px widening and its note.
- Keep one `<g class="row">` per legend row on its own line, whose first
  element is the swatch `<rect x="320" y="<top>" width="16"
  height="16" …/>` in both styles (texture overlays come after it).
- Tell mapgen2 before the first commit: the branch adds a file to
  `crates/adapters/src/` and changes `lib.rs`.
- Repository text in English; Conventional Commits with the session's
  attribution lines; docs in the same change.

## Review Focus

1. A profile of a single layer (a star with one convective zone): one
   leader, from half the core radius, no panic on `inner = 0`.
2. A layer whose drawn ring was widened to 2 px: its leader dot lies
   between its drawn inner and outer radius, not its true ones.
3. A legend row below the centre of the disc (many layers): the leader
   ray points down-right and still ends at its swatch.
4. A material or phase the textured table does not know (the enums are
   `#[non_exhaustive]`): falls back to a plain fill with no texture,
   never panics.
5. Text in a title with `&`, `<`, `"`: still escaped in both styles
   (the textured style writes the layer `<title>` through its own
   function).

Each is pinned by a test: 1, 2 and 3 in Task 1
(`a_single_layer_has_one_leader_from_half_its_radius`, the widened
steam layer of `earth_like` in `one_leader_per_layer_from_its_ring_to_its_swatch`,
`leaders_never_cross`), 4 and 5 in Task 2.

---

### Task 1: Style type, leader lines, schematic style

**Files:**

- Modify: `crates/adapters/src/cross_section.rs`
- Modify: `crates/adapters/src/lib.rs:16` (export `CrossSectionStyle`)
- Modify: `crates/adapters/tests/cross_section.rs`
- Modify: `crates/cli/src/cross_sections.rs:16-38` (pass
  `CrossSectionStyle::Schematic` for now, so the CLI compiles; Task 3
  wires the option)

**Interfaces:**

- Produces:
  - `pub enum CrossSectionStyle { #[default] Textured, Schematic }`,
    deriving `Clone, Copy, Debug, Default, PartialEq, Eq`.
  - the two public functions:

    ```rust
    pub fn cross_section_svg(
        body: &Designation,
        profile: &InteriorProfile,
        style: CrossSectionStyle,
    ) -> Result<String, CrossSectionError>;
    pub fn write_cross_section(
        out: &Path,
        body: &Designation,
        profile: &InteriorProfile,
        style: CrossSectionStyle,
    ) -> Result<PathBuf, CrossSectionError>;
    ```

  - Each leader is one line: `<g class="leader">…</g>` holding the halo
    path, the line path and `<circle cx=… cy=… r="2" …/>`, appended
    after the legend rows and the note, outermost layer first.

In this task `Textured` draws exactly like `Schematic` (Task 2 styles
it).

- [ ] **Step 1: Update the existing integration tests to the new
  signatures** (`cross_section_svg(&planet(), &earth_like(),
  CrossSectionStyle::Schematic)` and so on), then add:

```rust
#[test]
fn one_leader_per_layer_from_its_ring_to_its_swatch() {
    for style in [CrossSectionStyle::Schematic, CrossSectionStyle::Textured] {
        let svg = cross_section_svg(&planet(), &earth_like(), style).unwrap();
        let leaders = leaders(&svg); // (dot x, dot y, end x, end y), outermost first
        let radii = drawn_radii(&svg); // outermost first
        assert_eq!(leaders.len(), radii.len());
        for (i, &(x, y, ex, ey)) in leaders.iter().enumerate() {
            let r = ((x - 40.0).powi(2) + (y - 310.0).powi(2)).sqrt();
            let inner = radii.get(i + 1).copied().unwrap_or(0.0);
            assert!(r > inner && r < radii[i], "layer {i}: {r} not in {inner}..{}", radii[i]);
            assert_eq!(ex, 314.0);
            assert_eq!(ey, swatch_tops(&svg)[i] + 8.0);
        }
    }
}

#[test]
fn a_single_layer_has_one_leader_from_half_its_radius() {
    let one = profile(&[(696_000.0, Material::Plasma, MatterState::Plasma, Some(Transport::Convective))]);
    let svg = cross_section_svg(&star(), &one, CrossSectionStyle::Schematic).unwrap();
    let (x, y, ..) = leaders(&svg)[0];
    assert!((((x - 40.0).powi(2) + (y - 310.0).powi(2)).sqrt() - 120.0).abs() < 0.01);
}

#[test]
fn leaders_never_cross() // a 12-layer profile (thin outer rings, so
// legend rows run below the centre at y = 310): at least one leader
// ends below the centre, and no two leader segments intersect.

#[test]
fn the_schematic_style_has_no_defs_and_the_current_fills() {
    let svg = cross_section_svg(&planet(), &earth_like(), CrossSectionStyle::Schematic).unwrap();
    assert!(!svg.contains("<defs>"));
    assert!(svg.contains(r##"fill="#c8643c""##)); // liquid iron, unchanged
}

#[test]
fn the_same_profile_gives_the_same_bytes() // existing test, now looping
                                           // over both styles
```

  Helpers in the test file: `leaders(svg) -> Vec<(f64, f64, f64, f64)>`
  reads each `class="leader"` line (dot from the circle, end from the
  `L` of the line path); `swatch_tops(svg) -> Vec<f64>` reads the `y`
  of the first `<rect` of each `class="row"` line, outermost first.
  The existing test helper `drawn_radii` reads the `class="layer"`
  lines; it is not the private `drawn_radii` of `cross_section.rs`.

- [ ] **Step 2: Run** `cargo nextest run -p adapters --test cross_section`
  — expected: compile errors, then failures on the leader tests.

- [ ] **Step 3: Implement** in `cross_section.rs`:
  - the enum and the `style` parameter; `colour` keeps the schematic
    palette unchanged;
  - `fn leader(drawn_inner: f64, drawn_outer: f64, swatch_top: f64) -> String`:
    anchor radius `(drawn_inner + drawn_outer) / 2`, end
    `(LEGEND_X - 6, swatch_top + 8)` = `(314, swatch_top + 8)`, anchor
    on the unit vector from `(CENTRE_X, cy)` to the end; drawn as a
    halo path (`stroke="#ffffff" stroke-opacity="0.8"
    stroke-width="2.2"`), a line path (`stroke="#222222"
    stroke-width="0.8"`), a circle (`r="2" fill="#222222"
    stroke="#ffffff" stroke-width="0.8"`), coordinates through `px`.
  - Leaders use the drawn radii from `drawn_radii`, never the true ones.

- [ ] **Step 4: Run** `cargo nextest run -p adapters && cargo nextest run -p map-generator`
  — expected: PASS.

- [ ] **Step 5: Commit** `feat(adapters): draw leader lines from layers to the legend`
  (body: the style parameter; `Refs: #870`).

### Task 2: Textured style

**Files:**

- Create: `crates/adapters/src/cross_section/texture.rs` (declared
  `mod texture;` in `cross_section.rs`)
- Modify: `crates/adapters/src/cross_section.rs`
- Modify: `crates/adapters/tests/cross_section.rs`

**Interfaces:**

- Consumes: `CrossSectionStyle`, `drawn_radii`, `px`, `escape` from Task 1.
- Produces (crate-private, in `texture.rs`):
  - `enum Kind` — one per row of the palette table below, plus
    `Unknown`;
  - `fn kind(layer: &Layer) -> Kind` — same decision order as
    `colour` (transport, then solid + phase, then material and state);
  - `fn defs(kinds: &[Kind], height: f64) -> String` — one `<defs>`
    block after the background, with the shared entries the given
    kinds use (filters, sheen, bands, lattices, `volume`), in a fixed
    order whatever the order of `kinds`;
  - `fn layer(kind, index, d, drawn_inner, drawn_outer, title) -> String`
    (`Kind, usize, &str, f64, f64, &str`; `index` is the layer's index
    in `profile.layers`, centre out) — a `<defs>` line with the layer's
    own `ring-<index>` gradient (and `clip-<index>` for streaks), then
    the `<path class="layer" d=… fill="url(#ring-<index>)"><title>…</title></path>`
    line, then its overlay and outline lines;
  - `fn swatch(kind: Kind, x: f64, y: f64) -> String` — the swatch
    `<rect>` first, then its overlay;
  - `fn volume(d_outer: &str) -> String` — the sphere shading path.

**Values (from the approved prototype, round 2, variant B):**

Palette `(base, light, dark)`:

| Kind | base | light | dark |
| --- | --- | --- | --- |
| Upper mantle (olivine, pyroxene) | `#9a6434` | `#b98352` | `#6e4421` |
| Lower mantle (bridgmanite, periclase) | `#6b4423` | `#875a35` | `#4a2d16` |
| Rock, other solid | `#8b5a2b` | `#a87447` | `#5f3c1b` |
| Rock, partly molten | `#c0703a` | `#e09050` | `#8a4a22` |
| Rock, porous | `#b09a78` | `#cbb795` | `#8a7658` |
| Iron, liquid | `#d0683a` | `#f09a5a` | `#9a4022` |
| Iron, solid | `#8c8c96` | `#b4b4be` | `#5e5e68` |
| Ice Ih | `#dbeef8` | `#f4fbff` | `#b4d4e6` |
| Ice III | `#c4e0f0` | `#e2f1f9` | `#9fc5dc` |
| Ice V | `#acd0e6` | `#cde4f2` | `#89b2cc` |
| Ice VI | `#94bfda` | `#b6d5e8` | `#729fbe` |
| Ice VII | `#7ca9c8` | `#9cc1da` | `#5a87a8` |
| Ice or solid water, no phase | `#cfe8f5` | `#eef8fd` | `#a8cbe0` |
| Rock and ice | `#9aa5a8` | `#b8c2c4` | `#727d80` |
| Water, liquid | `#2f6fb3` | `#5592d0` | `#1d4c80` |
| Steam | `#e3e3e3` | `#f6f6f6` | `#c2c2c2` |
| Envelope, gas | `#dcc48e` | `#efdcae` | `#b49a62` |
| Envelope, liquid | `#b89a5a` | `#d2b67a` | `#8c7240` |
| Convective zone | `#ff8c1a` | `#ffb04a` | `#d8600a` |
| Radiative zone | `#ffd34d` | `#ffe58a` | `#f0a828` |
| Plasma, no zone | `#ffb347` | `#ffcf80` | `#e08a20` |
| Unknown | `#999999` | `#999999` | `#999999` |

Layer gradient `ring-<i>`: `radialGradient`, `userSpaceOnUse`, centre
`(CENTRE_X, cy)`, `r` = drawn outer radius; stops `light` at offset
`drawn_inner / drawn_outer` (3 decimals), `dark` at 1. Outline: same
path, `fill="none" stroke="#222222" stroke-width="0.6"`.

Volume `volume`: same centre, `r=240`; stops white 0.18 at 0, white 0
at 0.7, black 0.30 at 1; one path over the outermost half disc after
all layers.

Noise filters, all with `filterUnits="userSpaceOnUse" x="0" y="0"
width="980" height="<height>"`, built as `feTurbulence` →
`feColorMatrix type="luminanceToAlpha"` → `feComponentTransfer` with
`feFuncA type="table"` → `feFlood` → `feComposite in` with the noise →
`feComposite in` with `SourceAlpha`; applied as a second copy of the
layer path with `fill="#000000" filter="url(#…)"`:

| id | type | baseFrequency | octaves | seed | tableValues | colour | used by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `grain-coarse` | fractalNoise | `0.55` | 3 | 7 | `0 0 0 0.35 0.7` | `#2a1608` | upper mantle, rock |
| `grain-fine` | fractalNoise | `1.2` | 2 | 11 | `0 0 0 0.4 0.8` | `#1a0c04` | lower mantle |
| `mottle` | fractalNoise | `0.08` | 3 | 3 | `0 0 0.25 0.5` | `#ffffff` | partly molten, rock and ice |
| `pores` | fractalNoise | `0.9` | 1 | 5 | `0 0 0 0 0 0.8` | `#3a2a18` | porous rock |
| `brushed` | fractalNoise | `0.01 0.9` | 2 | 13 | `0 0.15 0.35` | `#ffffff` | solid iron |
| `wisps` | fractalNoise | `0.03 0.09` | 4 | 17 | `0 0 0.3 0.6` | `#9a9a9a` | steam |
| `cells` | turbulence | `0.07` | 2 | 23 | `0.55 0.2 0 0 0` | `#a83a00` | convective zone, plasma |
| `facets` | fractalNoise | `0.05` | 1 | 29 | `0 0.15 0 0.25 0 0.35` | `#ffffff` | every ice (under its lattice) |

Other overlays:

- `sheen` (liquid iron, liquid water): `linearGradient`,
  `userSpaceOnUse`, from `(40, 70)` to `(280, 550)`; white stops 0 at
  0, 0.35 at 0.35, 0 at 0.5.
- `bands-gas` / `bands-liquid` (envelopes): `radialGradient`,
  `userSpaceOnUse`, centre of the cut, `r` 9 / 5, `spreadMethod="repeat"`;
  `#5a4020` stops 0 / 0.22 (gas) or 0.18 (liquid) / 0 at 0, 0.5, 1.
- `streaks` (radiative zone): a `clipPath` of the layer path holding
  60 lines from the centre every 3° from −90° to +87°, length 260,
  `stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"`.
- Lattices (`patternUnits="userSpaceOnUse"`, stroke `#ffffff`,
  opacity 0.55, width 0.6, no fill), drawn over `facets`:
  `lat-ih` hexagons of side 6 (cell 18 × 10.39), `lat-iii` 7 × 10,
  `lat-v` 8 × 8 with `patternTransform="skewX(-25)"`, `lat-vi` 5 × 8,
  `lat-vii` 5 × 5.

Legend swatch (16 × 16 at `LEGEND_X`): base colour, then the same
overlay; bands become horizontal `#5a4020` strips every 9 / 5 px at
opacity 0.15; streaks become slanted white lines every 3 px; outline
`#333333` 0.5 as today.

Only the shared `<defs>` entries the drawing uses are written (a rocky
planet has no lattice), so the bytes stay small. The sheen gradient
lives in the space of the disc, so a swatch gets its own
`sheen-swatch` gradient (object bounding box, same stops) and looks
the same on every legend row (fixed after the branch review).

- [ ] **Step 1: Write the failing tests** (integration file, plus unit
  tests in `texture.rs`):

```rust
#[test]
fn every_turbulence_has_a_fixed_seed() {
    let svg = cross_section_svg(&planet(), &icy_rocky(), CrossSectionStyle::Textured).unwrap();
    let count = svg.matches("<feTurbulence").count();
    assert!(count > 0);
    assert_eq!(svg.matches("<feTurbulence").filter(..has seed="..."..).count(), count);
}

#[test]
fn each_phase_and_zone_has_its_own_texture() // unit, texture.rs:
// the overlay of OlivinePyroxene ≠ BridgmanitePericlase; the five ices
// give five distinct lattices; Radiative ≠ Convective.

#[test]
fn a_kind_the_table_does_not_know_is_a_plain_fill() // unit: Kind::Unknown
// overlay is empty and its fill is #999999.

#[test]
fn the_textured_legend_carries_the_texture() // the swatch of a
// bridgmanite row references grain-fine.

#[test]
fn titles_are_escaped_in_the_textured_style()

#[test]
fn only_the_defs_in_use_are_written() // earth_like has no lat-ih.
```

  `icy_rocky()` is a new fixture with phases: iron liquid, lower and
  upper mantle, ices VII, VI, V, III, Ih (thin outer rings).

- [ ] **Step 2: Run** `cargo nextest run -p adapters` — expected: FAIL.
- [ ] **Step 3: Implement** `texture.rs` and the `Textured` branch of
  `cross_section_svg`, from the values above.
- [ ] **Step 4: Run** `cargo nextest run -p adapters` — expected: PASS.
  Then render seeds 15, 35 (`--archetype jupiter-like=1`) and 42 with
  the branch binary and compare with the approved round-2 renders
  (the main session checks them).
- [ ] **Step 5: Commit** `feat(adapters): draw textured cross-sections`
  (`Refs: #870`).

### Task 3: CLI option and documentation

**Files:**

- Modify: `crates/cli/src/system.rs:24-39`
- Modify: `crates/cli/src/args.rs` (parser and tests near 219-227)
- Modify: `crates/cli/src/cross_sections.rs:16`
- Modify: `crates/cli/tests/system.rs` (near line 107)
- Modify: `crates/cli/README.md` (usage line 13, options table 24,
  `## Cross-sections` at 53)
- Modify: `crates/adapters/README.md` (`## Cross-sections` at 77)

**Interfaces:**

- Consumes: `CrossSectionStyle`, `write_cross_section` (Task 1).
- Produces:
  - `SystemCommand.cross_section_style: CrossSectionStyle`,
    declared:

    ```rust
    #[arg(long, value_name = "STYLE", default_value = "textured",
          value_parser = parse_cross_section_style)]
    ```

  - `fn parse_cross_section_style(text: &str) -> Result<CrossSectionStyle, String>`
    in `args.rs`: `textured`, `schematic`, else
    `Err("expected textured or schematic")`;
  - `write_all` gains the style:

    ```rust
    pub fn write_all(out: &Path, timelines: &[Timeline], style: CrossSectionStyle)
        -> Result<Vec<PathBuf>, CliError>;
    ```

  - Help text: "The look of the cross-sections: textured (gradients and
    a texture per material, phase and zone) or schematic (flat
    fills)."

- [ ] **Step 1: Write the failing tests** in `args.rs`:
  `cross_sections_are_textured_by_default`,
  `cross_sections_can_be_schematic`, and
  `an_unknown_cross_section_style_is_refused` (`ErrorKind::ValueValidation`);
  `cross_sections_can_be_schematic` also parses
  `--cross-section-style schematic` without `--cross-sections`. In
  `crates/cli/tests/system.rs`, `cross_sections_follow_the_chosen_style`:
  seed 1 with `--cross-section-style schematic` writes files without
  `<defs>`, the default writes files with `<feTurbulence`.
- [ ] **Step 2: Run** `cargo nextest run -p map-generator` — FAIL.
- [ ] **Step 3: Implement**, then update both READMEs: the two styles,
  the leaders, the option, a copy-pasteable example
  (`map-generator system --seed 35 --archetype jupiter-like=1
  --cross-sections cuts --cross-section-style schematic`).
- [ ] **Step 4: Run** `cargo nextest run -p map-generator` and
  `mise run md:lint` — PASS.
- [ ] **Step 5: Commit** `feat(cli): choose the cross-section style`
  (`Refs: #870`).

### Task 4: Proof before the PR (main session)

- [ ] `mise run test`, `mise run lint`, `mise run fmt:check`,
  `mise run md:lint`, `mise run test:heavy`.
- [ ] `world-coherence-checker`: worlds byte-identical between
  `origin/main` and the branch.
- [ ] `branch-reviewer` on the whole branch against the spec and this
  plan.
- [ ] PR into `main` with `Closes #870`; test on `develop` after
  warning mapgen1 and mapgen2; merge only with the user's approval.
