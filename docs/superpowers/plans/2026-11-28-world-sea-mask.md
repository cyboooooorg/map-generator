# World sea mask Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The relief writes a categorical sea mask `relief.sea`, and the
CLI export draws a world without sea cells with a dry ramp (no blues).
Closes #790.

**Architecture:** The relief owns the sea level, so it owns the mask:
`relief::generate` returns both fields, the mask cut from the same
`ocean_share` as the sea level. The export chooses its ramp from the
mask; colours stay in `adapters` and `cli`.

**Tech Stack:** Rust workspace, `cargo nextest` through `mise run ci`.

**Spec:** [W3 spatial climate design](../specs/2026-11-28-w3-spatial-climate-design.md),
"The work, in order", step 1. Issue #790.

## Global Constraints

- Branch `feat/world-sea-mask` (rename of `docs/w3-spatial-climate-design`,
  which carries the design), worktree `~/Developer/mg-w3-design`, PR into
  `main`.
- `world` depends on `timeline` and `science` only; it touches no file.
- The domain emits codes and values; colour choices live in `adapters`
  and `cli` (a display choice, not a physical value: no `Source:` needed
  outside `science`).
- `world::ENGINE_VERSION` goes from `EngineVersion(1)` to
  `EngineVersion(2)` (a new field); `system::ENGINE_VERSION` unchanged.
- No test generates a world outside the existing small-grid relief tests
  (`Grid::new(8)` or smaller) and tier 3.
- Commit messages: Conventional Commits, English, with the session's
  attribution lines.

## Review Focus

1. A share of exactly 1 marks every cell sea, including the highest cell
   (the sea level is the maximum, so its height is 0): Task 1,
   `a_full_ocean_marks_every_cell`.
2. `ocean_share` `None` and `Some(0)` are both dry (no cell marked), as
   non-water liquids are today: Task 1, `a_dry_world_has_no_sea_cell`.
3. The mask and the height agree cell by cell (sea iff height ≤ 0 on a
   wet world): Task 1, `the_mask_is_the_cells_at_or_under_the_sea`.
4. A world with a height field but no sea field (a hand-built world)
   gets the dry ramp, not the sea ramp: Task 2,
   `a_world_without_a_sea_field_is_drawn_dry`.
5. Exporting `--field relief.sea` gives a two-colour image, not a grey
   ramp over 0..1: Task 2, `the_sea_mask_has_its_own_ramp`.

---

### Task 1: The mask in the relief

**Files:**

- Modify: `crates/world/src/relief/mod.rs` (constant, `sea_mask`,
  `Relief`, `generate`)
- Modify: `crates/world/src/lib.rs:22` (engine version)
- Test: `crates/world/src/relief/generate_tests.rs`
- Modify: `crates/world/README.md` (Relief section, field list)
- Modify (call sites, `.height` only, so the workspace builds at this
  commit): `crates/cli/src/world.rs:255`,
  `crates/adapters/tests/relief_previews.rs:16`

**Interfaces:**

- Produces:
  - `pub const SEA: &str = "relief.sea";`
  - `pub fn sea_mask(heights: &[f32], ocean_share: Option<Fraction>) -> Vec<u8>`:
    1 where the cell is under the sea, 0 elsewhere; `heights` are above
    the sea (after the sea level is subtracted). A cell is sea iff the
    share is above 0 and its height is ≤ 0.
  - `pub struct Relief { pub height: Field, pub sea: Field }`, the sea
    field being `Values::U8`, `categorical: true`, `Storage::Exact`.
  - `generate` returns the mask with the height:

    ```rust
    pub fn generate(state: &PlanetState, seed: Seed, grid: &Grid)
        -> Result<Relief, ReliefError>
    ```

    (was `Result<Field, _>`); errors unchanged.
  - `world::ENGINE_VERSION == EngineVersion(2)`.

- [ ] **Step 1: Write the failing tests** in `generate_tests.rs`, and
  adapt the existing ones to `generate(..).unwrap().height`:

  ```rust
  #[test]
  fn a_dry_world_has_no_sea_cell() {
      let h = [-3.0_f32, -1.0, 0.0, 2.0];
      assert_eq!(sea_mask(&h, None), vec![0; 4]);
      assert_eq!(sea_mask(&h, Some(Fraction::new(0.0).unwrap())), vec![0; 4]);
  }

  #[test]
  fn a_full_ocean_marks_every_cell() {
      let grid = Grid::new(4);
      let mut h = ramp(&grid);
      let sea = sea_level(&grid, &h, Some(Fraction::new(1.0).unwrap()));
      h.iter_mut().for_each(|v| *v -= sea);
      assert!(sea_mask(&h, Some(Fraction::new(1.0).unwrap())).iter().all(|&m| m == 1));
  }

  #[test]
  fn the_mask_is_the_cells_at_or_under_the_sea() {
      let mut trace = Trace::new();
      let state = earth_like_fixture(&mut trace, 4.57);
      let grid = Grid::new(8);
      let relief = generate(&state, Seed::new(2), &grid).unwrap();
      let Values::F32(h) = &relief.height.values else { panic!("heights are f32") };
      let Values::U8(sea) = &relief.sea.values else { panic!("the mask is u8") };
      assert!(relief.sea.categorical);
      assert_eq!(relief.sea.storage, Storage::Exact);
      assert!(h.iter().zip(sea).all(|(&h, &m)| (m == 1) == (h <= 0.0)));
      let liquid = state.surface.as_ref().unwrap().liquid.as_ref().unwrap();
      let share = *liquid.ocean_share.value();
      let total: f64 = (0..h.len()).map(|k| grid.area(k)).sum();
      let cell = (0..h.len()).map(|k| grid.area(k)).fold(0.0, f64::max);
      let wet: f64 = (0..h.len()).filter(|&k| sea[k] == 1).map(|k| grid.area(k)).sum();
      assert!((wet / total - share.get()).abs() <= 2.0 * cell / total);
  }
  ```

  `Fraction::new(x)` returns `Option<Fraction>` (`science::units`).

- [ ] **Step 2: Run them to see them fail**

  Run: `cargo nextest run -p world --features fixtures relief`
  Expected: FAIL to compile (`sea_mask`, `Relief` not defined).

- [ ] **Step 3: Implement** `SEA`, `sea_mask`, `Relief` and the new
  `generate` return in `relief/mod.rs`: `generate` computes the mask from
  the heights after `*h -= sea`, with `forcing.ocean_share`. Bump
  `ENGINE_VERSION` to 2. Update `crate::relief` re-exports if `lib.rs`
  re-exports `generate`'s types.

- [ ] **Step 4: Run them to see them pass**

  Run: `cargo nextest run -p world --features fixtures`
  Expected: PASS.

- [ ] **Step 5: Document** in `crates/world/README.md`: the field list
  gains `relief.sea` (1 under the sea, 0 elsewhere; all 0 on a dry world,
  and on a non-water liquid until the relief reads it), and
  `relief::generate` now returns `Relief { height, sea }`.

- [ ] **Step 6: Update the two call sites** to `generate(..)?.height`
  (CLI) and `generate(..).unwrap().height` (previews), then
  `cargo build --workspace --all-targets --all-features` passes.

- [ ] **Step 7: Commit** (`feat(world): add the sea mask to the relief`,
  footer `Refs: #790`).

### Task 2: The dry ramp in the export

**Files:**

- Modify: `crates/adapters/src/png.rs` (two ramps, and `ramp_for`
  moved here from `cli`, so the CLI and the previews choose the same
  way), `crates/adapters/src/lib.rs` (re-export `ramp_for`)
- Modify: `crates/cli/src/world.rs:255-262` (insert both fields),
  `:283-302` (delete the private `ramp_for`, call `adapters::ramp_for`),
  and move its test (`:585-620`, NaN and mixed fields) to `adapters`
- Modify: `crates/adapters/tests/relief_previews.rs` (insert both fields,
  `adapters::ramp_for(&world, &id)` instead of `Ramp::relief()`)
- Test: `crates/adapters/src/png.rs` tests (or its test file if it has
  one)
- Modify: `crates/cli/README.md` (`--field` row, a line on the ramps),
  `README.md` if it lists the exported fields

**Interfaces:**

- Consumes: `world::relief::{SEA, Relief, generate}` from Task 1.
- Produces:
  - `Ramp::dry() -> Ramp`: heights in metres with no blue, a
    hypsometric tint from dark brown in the lows to pale in the highs
    (display choice; doc comment says so, like `relief()`). Stops:
    `(-8000, [62, 44, 34])`, `(-2000, [118, 86, 62])`, `(0, [166, 128, 88])`,
    `(2000, [204, 170, 122])`, `(5000, [232, 214, 180])`,
    `(10000, [250, 250, 246])`.
  - `Ramp::sea_mask() -> Ramp`: `(0, [166, 128, 88])` land,
    `(1, [44, 127, 184])` sea.
  - `pub fn ramp_for(world: &World, field: &FieldId) -> Ramp` (in
    `adapters::png`, moved from `cli`): `relief.height` gets
    `Ramp::relief()` when the world's `relief.sea` field exists and
    has a cell at 1, `Ramp::dry()`
    otherwise (absent sea field included); `relief.sea` gets
    `Ramp::sea_mask()`; absent requested field and other fields as
    today.

- [ ] **Step 1: Write the failing tests**:
  - `png.rs`: `the_dry_ramp_has_no_blue`: for every metre `v` in
    `-8000..=10000` step 250, `let [r, g, b] = Ramp::dry().colour(v)`,
    assert `b <= r && b <= g`.
  - `png.rs`, on hand-built `World`s (`Grid::new(1)`, fields
    filled by hand, no generation):
    - `a_world_with_sea_is_drawn_with_the_sea_ramp`: height + sea with
      one cell at 1 → `ramp_for(&w, &height).colour(-100.0) ==
      Ramp::relief().colour(-100.0)`;
    - `a_dry_world_is_drawn_dry`: sea all 0 → equals
      `Ramp::dry().colour(-100.0)`;
    - `a_world_without_a_sea_field_is_drawn_dry`: height only → equals
      `Ramp::dry().colour(-100.0)`;
    - `the_sea_mask_has_its_own_ramp`: `ramp_for(&w, &sea).colour(1.0)
      == Ramp::sea_mask().colour(1.0)` and `.colour(0.0)` likewise.

- [ ] **Step 2: Run them to see them fail**

  Run: `cargo nextest run -p adapters -p map-generator`
  Expected: FAIL to compile (`Ramp::dry`, `Ramp::sea_mask`,
  `adapters::ramp_for` missing).

- [ ] **Step 3: Implement** the two ramps, `ramp_for`, and the CLI
  pipeline inserting `FieldId(Code::of(HEIGHT))` and
  `FieldId(Code::of(SEA))` from the `Relief`. In `relief_previews.rs`,
  insert both fields and colour with `adapters::ramp_for` (Earth comes
  out with the sea ramp; Mars, `ocean_share` `None`, and Venus, no
  liquid, come out dry).

- [ ] **Step 4: Run them to see them pass**

  Run: `cargo nextest run -p adapters -p map-generator`
  Expected: PASS.

- [ ] **Step 5: Document** in `crates/cli/README.md`: `--field` accepts
  `relief.height` (default) and `relief.sea`; the height of a world
  without sea is drawn without blues. `crates/adapters/README.md`: the
  ramps and `ramp_for`. The root README needs no change (it lists no
  field).

- [ ] **Step 6: Commit** (`fix(cli): draw dry worlds' relief without a sea`,
  footer `Closes: #790`).

### Task 3: End of branch

- [ ] **Step 1:** `mise run ci` passes (format, clippy, tiers 1 and 2
  within budget, markdownlint, `docs:check`).
- [ ] **Step 2:** `mise run test:heavy` for the relief previews and the
  CLI world runs; then
  this, dry (was blue):

  ```bash
  cargo run --release -q -p map-generator -- \
    --root "$SCRATCH/store" world --seed 15 --body d --out "$SCRATCH/d"
  ```

  then and the same with `--body c --out "$SCRATCH/c"`
  (liquid water). `--root` keeps the store out of the checkout. Downscale
  both PNGs (`sips -Z 800`) for the user.
- [ ] **Step 3:** End-of-branch agents in parallel, given the branch and
  this plan: `branch-reviewer`, `test-reviewer`, then `issue-auditor`
  with their reports and the draft PR text (`Closes #790`, `Refs #602`).
- [ ] **Step 4:** Fix findings, re-run `mise run ci`; message mapgen1
  and mapgen3 before rebuilding `develop`, then the `develop` cycle and
  the PR (`pr-shepherd`); merge only on the user's approval.
