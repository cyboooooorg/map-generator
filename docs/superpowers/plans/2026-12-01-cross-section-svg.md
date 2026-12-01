# SVG cross-section of each body's layers: plan

Spec: `docs/superpowers/specs/2026-12-01-cross-section-svg-design.md`.
Issue #864. Branch `feat/cross-section-svg` from `main`, worktree
`../mg-cross-section`. Executed inline by the main session, test first
at every step; `mise run test:tier1`, `mise run lint` and
`mise run fmt:check` after each task.

## Task 1: English text catalogue (`crates/adapters/src/text.rs`)

1. Tests first (module tests): every `Material`, `MatterState` and
   `Transport` variant has a non-empty English label; `layer_label`
   gives "Iron, liquid" for a planet layer and "Plasma, convective
   zone" for a star layer (transport set).
2. Implement `material`, `state`, `transport`, `layer_label`; unknown
   variants fall back to the contract code.
3. `mod text; pub use …` in `lib.rs`.

## Task 2: the SVG (`crates/adapters/src/cross_section.rs`)

0. Add `timeline = { workspace = true, features = ["fixtures"] }` to
   the dev-dependencies of `crates/adapters/Cargo.toml`.
1. Tests first in `crates/adapters/tests/cross_section.rs`, on
   `InteriorProfile`s built in the test with `timeline::fixtures::leaf`
   (`fixtures::interior` sets a convective transport on every layer:
   use it only as a star):
   - one half-disc path per layer, drawn outermost first;
   - the outermost half disc has the full drawn radius;
   - a 1 km layer on an Earth-sized body is drawn 2 px thick and the
     widening note is present; absent when nothing is widened;
   - many thin layers in a row push inward without crossing the
     centre;
   - legend rows outermost first, with label, radii, thickness (km)
     and share (%);
   - the title holds the designation and the outer radius in km;
   - an empty profile fails with `adapters.cross-section.empty`; radii
     not increasing fail with the contract's code (through
     `InteriorProfile::validate`);
   - the same profile gives the same bytes;
   - labels are XML-escaped.
2. Implement `cross_section_svg` and `CrossSectionError` (`Empty`,
   `Invalid(ContractError)`, `Io`): fixed canvas, fixed number
   formatting, colour table per (material, state) and per transport,
   grey fallback.
3. Add `CrossSectionError` to `src/error_codes_tests.rs` (every
   variant displays its code).

## Task 3: the file (`write_cross_section`)

1. Tests first: writes `<slug>-interior.svg` under a missing directory
   (created), returns its path, the bytes equal `cross_section_svg`;
   a path that cannot be written fails with
   `adapters.cross-section.io`.
2. Implement with `store::write_atomic` and `store::paths::body_slug`.
3. Adapters README: section "Cross-sections" (what is drawn, the thin
   layer rule, file name), the two error codes; crate doc line in
   `lib.rs` already names SVG cross-sections and the catalogue: keep
   it true.

## Task 4: the CLI flag

1. Tests first:
   - `args.rs`: `system --cross-sections out` parses; the flag takes a
     value.
   - `cross_sections::write_all` on fixture timelines (star and two
     planets, built with `Keyframe::new` / `Timeline::new` and the
     timeline fixtures): three files with the expected names; a star
     whose `interior` is `None` is skipped; a timeline without a
     keyframe at its present fails with the existing
     `cli.world.no-present-keyframe`; an unwritable directory shows
     `adapters.cross-section.io`.
   - `error.rs` codes test: the new `CliError::CrossSection` variant.
2. Implement the flag on `SystemCommand`, the module, the call in
   `system::run` after the report and before the JSON or the
   explanation, the `CrossSection` variant (shown with the adapters
   code, like `Export`).
3. Binary test in `crates/cli/tests/system.rs`, heavy: one seed with
   `--cross-sections`, the star's and every planet's file exist and
   start with `<svg`, stdout is still the report JSON.
4. CLI README: flag row, output note, error codes. Help text from the
   doc comment.

## Task 5: look and finish

1. Draw two or three real systems with the release binary into the
   scratchpad (star, a rocky planet, a water world or giant), render
   the SVGs to PNG with `qlmanage -t` (`rsvg-convert` is not
   installed), and look at copies downscaled to 800 px, never at full
   size.
2. Add this spec and this plan to the globs of
   `.markdownlint-cli2.jsonc`, which lists the rewrite's documents one
   by one, so `mise run md:lint` covers them.
3. `mise run test`, `mise run test:heavy -- <new test name>`,
   `mise run lint`, `mise run fmt:check`, `mise run md:lint`.
4. `branch-reviewer` on the branch with the spec and this plan, fix,
   re-run the tests.
5. PR into `main` with `Closes #864` (via `pr-shepherd`, no merge).

## Peers

Before task 1, tell mapgen2 that the branch adds two modules to
`crates/adapters` and touches, outside them, `lib.rs` (module
declarations and re-exports), `Cargo.toml` (a dev-dependency),
`src/error_codes_tests.rs` (one test) and `README.md` (a new section
and error code rows), never `png.rs`.
