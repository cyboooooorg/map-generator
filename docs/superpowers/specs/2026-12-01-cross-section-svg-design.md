# SVG cross-section of each body's layers

Issue #864, step 47 of T0 (#602). Design section "Cross-sections" of
`2026-11-20-architecture-rewrite-design.md`; slice-1 plan row 3.

## Scope

- Layers only: outer radius, material, state, and for stars the
  energy transport, read from the `InteriorProfile` of the present
  keyframe (`crates/timeline/src/interior.rs`).
- Radial profiles (density, pressure, temperature) stay out: planets
  have no samples until #772, and they stay out of T0.
- No generation change: no engine version moves.

## What the profiles hold today

- Star (`crates/system/src/star.rs:190`): one layer per zone of the
  stellar model, all `Plasma`/`Plasma`, told apart by
  `transport` (radiative or convective). Never empty (tested).
- Planet (`crates/system/src/planet/chain.rs:226`): iron core (liquid
  or solid), rock mantle, then water, ice, steam, rock-ice or an
  envelope depending on the body. No crust, ocean or atmosphere layer:
  the atmosphere is `surface.atmosphere`, outside the profile.

## Decisions

- Command shape (user, 2026-12-01): a flag of `system`,
  `--cross-sections DIR`. The report JSON stays on stdout; one SVG per
  body (star and planets) is written under `DIR`, created when missing.
- Thin layers (user, 2026-12-01): true scale plus a legend. Each layer
  is drawn at its true radius, except that a ring thinner than 2 px is
  widened to 2 px. Widening goes inward, computed from the surface
  down, so the outer radius stays exact; a widened ring pushes the
  rings below it inward, never below the centre. The legend lists
  every layer with its true radii, thickness in km and share of the
  radius, and a note says when a ring was widened.
- Star zones (user, 2026-12-01): named by transport,
  "Plasma, radiative zone" / "Plasma, convective zone"; no core is
  invented, since the layers do not single one out.
- The SVG is written by hand (circles, paths and text), not through
  `plotters`: concentric shapes need no plotting library, and the
  output stays byte-stable and dependency-free.

## Design

### adapters

- New module `text`: the minimal English text catalogue the design
  promises (`material`, `state`, `transport` labels, and `layer_label`
  which joins them). The enums are `#[non_exhaustive]`: an unknown
  variant falls back to its contract code, so a new variant never
  breaks the export.
- New module `cross_section`:
  - `cross_section_svg(body: &Designation, profile: &InteriorProfile)
    -> Result<String, CrossSectionError>`: pure, deterministic. A
    half disc cut along its vertical diameter, centre to the left,
    layers drawn as nested half discs from the outside in, one colour
    per (material, state) and per transport for stars; the title
    (designation, outer radius in km) above; the legend on the right,
    outermost layer first, one row per layer: swatch, label, inner and
    outer radius (km), thickness (km), share of the radius (%).
  - `write_cross_section(out: &Path, body: &Designation, profile:
    &InteriorProfile) -> Result<PathBuf, CrossSectionError>`: writes
    `<body slug>-interior.svg` (`MGS-00042-b-interior.svg`) through the
    staged `write_atomic`.
  - `CrossSectionError`: `Empty` (`adapters.cross-section.empty`, no
    layer), `Radius` (`adapters.cross-section.radius`, the innermost
    layer does not end above the centre, a rule `validate` lacks),
    `Invalid(ContractError)` (the profile fails
    `InteriorProfile::validate`, e.g. radii not increasing; shows the
    contract's own code), `Io(io::Error)`
    (`adapters.cross-section.io: …`). The profile is checked before
    anything is drawn.
- Re-exports in `lib.rs`; the new error in `error_codes_tests.rs`;
  `timeline` with its `fixtures` feature in the dev-dependencies of
  `Cargo.toml`; README section "Cross-sections" and the error codes
  table. `png.rs` is not touched (mapgen2, W3b PR 2).

### cli

- `SystemCommand` gets `--cross-sections <DIR>` (doc comment = help
  text). After the report is built, a new module `cross_sections`
  (`write_all(out: &Path, timelines: &[Timeline]) -> Result<Vec<PathBuf>,
  CliError>`) takes each timeline's present keyframe (the one dated
  `timeline.present`, as `world` does) and writes its interior with
  `write_cross_section` (star: `Option`, skipped when `None`; planet:
  always). The files are written after the report is built and before
  the JSON or the explanation is made, so `--explain` writes them too;
  nothing is written when the draw fails.
- Errors, following the crate's pattern of foreign errors shown with
  their own code: a new variant `CliError::CrossSection(CrossSectionError)`
  shows the adapters code; a timeline without a keyframe at its present
  reuses the existing `CliError::NoPresentKeyframe` and its code
  `cli.world.no-present-keyframe` (not renamed here: that would change
  a documented code of `world`). Both in the codes test of `error.rs`.
- README: the flag in the `system` table, a "Cross-sections" note
  under Output, the error codes it can now print.

## Tests

- `crates/adapters/tests/cross_section.rs` on profiles built with
  `timeline::fixtures::leaf` (the ready-made `fixtures::interior` puts
  a convective transport on every layer, so it only stands for a
  star): one ring per layer, legend order and labels, a 1 km layer
  drawn at 2 px with the note, outer radius exact, star labels by
  transport, empty and invalid profile errors, same input gives the
  same bytes, file name and directory creation.
- `text` unit tests: every known variant has an English label.
- CLI: argument parsing in `args.rs`; `cross_sections::write_all` on
  fixture timelines (tier 1: one file per body, a star without an
  interior is skipped, a timeline without its present keyframe fails
  with `cli.world.no-present-keyframe`); one binary test in
  `crates/cli/tests/system.rs` on a real draw, marked
  `#[ignore = "heavy: …"]` like the other real draws there.
