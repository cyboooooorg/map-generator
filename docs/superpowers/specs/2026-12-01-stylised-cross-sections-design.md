# Stylised cross-sections with textured layers (#870)

Short design, approved on 2026-12-01 after two rounds of renders.

## Why

The SVG cross-section of #864 (`crates/adapters/src/cross_section.rs`)
is correct but schematic: flat fills and thin strokes. The user asked
for a more stylised drawing, with texture on the layers, and for the
phases named by #868 (upper and lower mantle, ices Ih to VII) to be
told apart at a glance. The schematic drawing stays useful as a plain
document view, so both are kept.

## Goals

- A textured style, the new default: volume, a texture per material,
  per phase and per stellar zone, and a textured legend.
- The schematic style, unchanged, behind a CLI option.
- Leader lines from each layer to its legend row, in both styles.

## Non-goals and anti-goals

- No change to physics, to any engine version, to worlds or `.world`
  files: they stay byte-identical.
- No new dependency: plain SVG written by hand.
- No randomness: the same profile gives the same bytes, in each style.
- No change to `png.rs` (W3b owns it).

## Approaches

Three looks were rendered with a throwaway script on seeds 15, 35
(`--archetype jupiter-like=1`) and 42:

- A, subtle: the current flat fills, one sphere shading over the
  whole disc, faint textures, flat legend swatches.
- B, strong: a radial gradient per layer, the sphere shading, full
  textures, textured legend swatches.
- C, engraved: a gradient per layer, faint textures, no sphere
  shading, white strokes between layers.

The user picked B with its textured legend, kept the schematic style
behind a CLI option, and asked for leader lines.

## Design

### Style type and API

`adapters` exports `CrossSectionStyle { Textured, Schematic }`
(`Textured` is the `Default`). `cross_section_svg(body, profile,
style)` and `write_cross_section(out, body, profile, style)` take it.

### CLI

`map-generator system --cross-sections <DIR> --cross-section-style
<textured|schematic>`, default `textured`. The option is accepted
without `--cross-sections` and then has no effect. `--style` alone was
rejected: on `system` it would not say what it styles.

### Layout shared by both styles

Unchanged: the half disc, the true-scale radii, the widening of thin
rings to 2 px from the surface down, its note, the legend columns, the
title.

New: one leader line per layer. It starts at a dot in the middle of the
layer's drawn ring (half the core's radius for the innermost layer) and
runs along the ray from the centre of the cut to the left edge of the
layer's legend swatch, at the swatch's mid-height. All leaders lie on
rays from one point, so no two cross. Drawn dark (`#222222`, 0.8 px)
over a white halo (2.2 px, opacity 0.8), the dot 2 px in radius.

### Schematic style

The current output plus the leader lines, nothing else changed.

### Textured style

As rendered in round 2 (prototype variant B):

- Each layer: a radial gradient from a lighter tint at its drawn inner
  edge to a darker one at its outer edge, then its texture, then a
  0.6 px `#222222` outline.
- A sphere shading over the whole disc: white at the centre, clear at
  70 % of the radius, black at 30 % opacity at the rim.
- A palette of (base, light, dark) per kind; the schematic palette is
  left as it is.
- Textures, every `feTurbulence` with a fixed `seed`:
  - upper mantle (olivine, pyroxene) and other solid rock: coarse grain;
    lower mantle (bridgmanite, periclase): finer, darker grain;
  - partly molten rock and rock-ice: mottling; porous rock: pores;
  - liquid iron and liquid water: a smooth diagonal sheen; solid iron:
    a brushed noise;
  - ices: a lattice by crystal system (Ih hexagonal, III and VI
    tetragonal with different cells, V monoclinic, a skewed cell, VII
    cubic) over pale facets; ice without a phase: facets only;
  - steam: wisps;
  - envelopes: soft concentric bands, closer for the liquid envelope;
  - a star's convective zones: cells; radiative zones: fine radial
    streaks clipped to the zone.
- Legend swatches carry the base colour and the same texture (bands
  and streaks drawn as their swatch-sized equivalents).

### Tests (written first)

- The same profile gives the same bytes, in each style.
- Every `feTurbulence` has a `seed` attribute.
- Each mantle phase, each ice phase and each stellar zone gets its own
  texture.
- One leader per layer; each leader's dot lies inside its drawn ring
  and its end at its swatch.
- The schematic output is the textured-free drawing: no `<defs>`, the
  current fills.
- CLI: the option parses both values, defaults to textured, and refuses
  other values.

## Left to the builder

- The exact tints of the textured palette and the texture parameters,
  starting from the prototype (`proto.py` values) and matching the
  approved renders.
- How the SVG text is factored inside `cross_section.rs`.

## Proof

`mise run test`, `lint`, `fmt:check`, `md:lint`, then `test:heavy`
(the slow suite) before the PR; `world-coherence-checker` shows worlds
byte-identical between `origin/main` and the branch.
