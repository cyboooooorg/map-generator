# Legacy oracle per archetype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A tier-3 test that prints, per rocky archetype over seeds 1-16, the legacy and new distributions of land share, relief shape, temperature and named-biome shares, with Cliff's δ and k-sample Anderson–Darling.

**Architecture:** An `oracle` module in `crates/regression/src` holds the statistics, the legacy-to-named biome mapping, the legacy runner and reader, and one per-seed sample builder fed by both sides. The heavy test in `crates/regression/tests/legacy_oracle.rs` runs the new engine in-process and the `legacy-final` binary (built by `mise run oracle:legacy`) as a process.

**Tech Stack:** Rust 1.99, `png` and `serde_json` (workspace), cargo-nextest, mise, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-07-legacy-oracle-design.md`

## Global Constraints

- Archetypes: `earth-like`, `mars-like`, `venus-like`, `mercury-like`, `ocean-world`, `lava-world`, `super-earth`. Seeds `1..=16`.
- New side: 15 km grid (`Metre(15e3)`), `world::build` at keyframe 0. Legacy side: `--width 2048 --height 1024 --no-svg --no-noise-maps`.
- Report only, no threshold on δ or p. The heavy test fails only on a crash or an unreadable output: a panic of the new engine, a legacy exit code 101 (a Rust panic), or a legacy output that does not read after exit 0. A refusal is counted, not failed: an `Err` from the system draw or `world::build` on the new side, any other non-zero exit on the legacy side. An archetype with every seed refused prints `n = 0`.
- Romano et al. (2006) labels: |δ| < 0.147 negligible, < 0.33 small, < 0.474 medium, else large.
- Anderson–Darling: midrank version, standardized `T`, Table 2 coefficients `b0 = [0.675, 1.281, 1.645, 1.96, 2.326, 2.573, 3.085]`, `b1 = [-0.245, 0.25, 0.678, 1.149, 1.822, 2.364, 3.615]`, `b2 = [-0.105, -0.305, -0.362, -0.391, -0.396, -0.345, -0.154]`, `α = [0.25, 0.1, 0.05, 0.025, 0.01, 0.005, 0.001]`; p floored at 0.001, capped at 0.25.
- Every constant gets a doc comment starting `Source:` or `Definition:`, even though guardrails do not check `regression`.
- No engine change: `ENGINE_VERSION` of system and world unchanged. No world generated outside the `#[ignore = "heavy: …"]` test.
- Never write in `~/Developer/cyboooooorg/map-generator`.

## Review Focus

- A seed whose new world is refused (`world.relief.no-surface`) or whose legacy run exits non-zero but not 101: counted as refused, never a failure (Tasks 3 and 5).
- A planet with no land (an ocean world) or all land: land share 0 or 1, relief shape `None`, excluded from that row's `n`. A new world without a zonal climate or a surface (`climate.temperature.mean` or `surface.biome` absent): its temperature or biome values are `None`, excluded likewise, never read as 0 (Task 4).
- Ties in the samples (many seeds at land share 0): δ and Anderson–Darling midrank stay defined (Task 1).
- `MAPGEN_LEGACY_BIN` unset or pointing nowhere: the heavy test fails at once with a message naming `mise run oracle:legacy` (Task 5).
- A legacy biome key not in study 61 § 6 (a new variant): reported as `unmapped`, never dropped (Task 2).

---

### Task 1: Statistics

**Files:**
- Create: `crates/regression/src/oracle/mod.rs` (`pub mod stats;`; Tasks 2-4 each add their own `pub mod` line here)
- Create: `crates/regression/src/oracle/stats.rs`, tests in `crates/regression/src/oracle/stats_tests.rs`
- Modify: `crates/regression/src/lib.rs` (`pub mod oracle;`)

**Interfaces:**
- Produces:
  - `pub fn weighted_quantile(values: &[f64], weights: &[f64], share: f64) -> f64` (sort by value, first value whose cumulative weight reaches `share` of the total)
  - `pub fn quartiles(values: &[f64]) -> [f64; 3]` (unweighted, linear interpolation between order statistics, numpy's default)
  - `pub fn cliff_delta(a: &[f64], b: &[f64]) -> f64` (`(#(a>b) − #(a<b)) / (|a|·|b|)`)
  - `pub fn magnitude(delta: f64) -> &'static str` (`"negligible" | "small" | "medium" | "large"`)
  - `pub struct AndersonDarling { pub t: f64, pub p: f64 }`, `pub fn anderson_darling(samples: &[&[f64]]) -> AndersonDarling` (midrank, k ≥ 2, Scholz & Stephens eq. 7 and the variance of eq. 4, as SciPy 1.18.1 `anderson_ksamp`; p from `exp(polyval(polyfit(critical, ln α, 2), T))` with `critical = b0 + b1/√(k−1) + b2/(k−1)`)

- [ ] **Step 1: Write the failing tests**

```rust
// Source: Scholz & Stephens (1987) four-laboratory example; expected
// values from SciPy 1.18.1 anderson_ksamp(variant='midrank').
const X1: [f64; 8] = [38.7, 41.5, 43.8, 44.5, 45.5, 46.0, 47.7, 58.0];
const X2: [f64; 8] = [39.2, 39.3, 39.7, 41.4, 41.8, 42.9, 43.3, 45.8];
const X3: [f64; 8] = [34.0, 35.0, 39.0, 40.0, 43.0, 43.0, 44.0, 45.0];
const X4: [f64; 8] = [34.0, 34.8, 34.8, 35.4, 37.2, 37.8, 41.2, 42.8];

#[test] fn anderson_darling_matches_the_four_laboratories() {
    let r = anderson_darling(&[&X1, &X2, &X3, &X4]);
    assert!((r.t - 4.479_780_627_135_335).abs() < 1e-9);
    assert!((r.p - 0.002_225_442_310_933_587).abs() < 1e-9);
}
#[test] fn anderson_darling_two_samples() {
    let r = anderson_darling(&[&X1, &X2]);
    assert!((r.t - 1.718_309_674_436_089_3).abs() < 1e-9);
    assert!((r.p - 0.063_514_677_287_608_39).abs() < 1e-9);
}
#[test] fn anderson_darling_caps_and_floors() {
    let a: Vec<f64> = (1..=8).map(f64::from).collect();
    let r = anderson_darling(&[&a, &a]);
    assert!((r.t - -1.467_924_105_743_62).abs() < 1e-9 && r.p == 0.25);
    let lo: Vec<f64> = (1..=16).map(f64::from).collect();
    let hi: Vec<f64> = (101..=116).map(f64::from).collect();
    let r = anderson_darling(&[&lo, &hi]);
    assert!((r.t - 15.973_979_557_267_928).abs() < 1e-9 && r.p == 0.001);
}
// Definition: counted by hand. a = [1, 2, 3], b = [2, 2]:
// a>b: 3>2 twice = 2; a<b: 1<2 twice = 2 → δ = 0; and a = [3, 4], b = [1, 2, 3]
// → greater 5, less 0, δ = 5/6.
#[test] fn cliff_delta_counts_pairs() {
    assert_eq!(cliff_delta(&[1.0, 2.0, 3.0], &[2.0, 2.0]), 0.0);
    assert!((cliff_delta(&[3.0, 4.0], &[1.0, 2.0, 3.0]) - 5.0 / 6.0).abs() < 1e-12);
}
#[test] fn magnitude_follows_romano() {
    assert_eq!(magnitude(0.146), "negligible");
    assert_eq!(magnitude(-0.147), "small");
    assert_eq!(magnitude(0.33), "medium");
    assert_eq!(magnitude(-0.474), "large");
}
#[test] fn weighted_quantile_reads_the_weights() {
    assert_eq!(weighted_quantile(&[1.0, 2.0, 3.0], &[1.0, 1.0, 2.0], 0.5), 2.0);
    assert_eq!(weighted_quantile(&[1.0, 2.0, 3.0], &[1.0, 1.0, 2.0], 0.51), 3.0);
}
#[test] fn quartiles_interpolate() {
    assert_eq!(quartiles(&[1.0, 2.0, 3.0, 4.0]), [1.75, 2.5, 3.25]);
}
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo nextest run -p regression oracle::stats`
Expected: compile errors (functions missing).

- [ ] **Step 3: Implement the functions in `stats.rs`** with the signatures above; each constant array with `/// Source: Scholz & Stephens (1987), Table 2, as quoted by SciPy 1.18.1.` The quadratic least-squares fit is the 3×3 normal equations solved directly.

- [ ] **Step 4: Run them to see them pass**

Run: `cargo nextest run -p regression oracle::stats`
Expected: 7 passed.

- [ ] **Step 5: Commit** `test(regression): add Cliff's delta and k-sample Anderson-Darling`

### Task 2: Legacy-to-named biome mapping

**Files:**
- Create: `crates/regression/src/oracle/mapping.rs`, tests in `mapping_tests.rs`

**Interfaces:**
- Produces: `pub fn legacy_group(key: &str) -> &'static str` and `pub fn named_group(biome: science::biome::Biome) -> &'static str`. Groups are `Biome::name()` strings, except `"temperate-forests"` (new `MediterraneanScrub`, `SubtropicalForest`, `OceanicForest`, `ContinentalForest`; legacy `Forest`) and `"unmapped"`. Legacy keys are the serde names of `legacy-final`'s `Biome` (`DeepOcean`, …), table from Wiki study 61 § 6, cited in the module doc.

- [ ] **Step 1: Failing test** `every_row_of_study_61_maps`: one `assert_eq!` per row of § 6 (for example `legacy_group("DeepOcean") == "ocean"`, `legacy_group("FrozenOcean") == "sea-ice"`, `legacy_group("DustPlain") == "regolith-plain"`, `legacy_group("AcidFlatland") == "bare-ground"`, `legacy_group("Plain") == "steppe"`, `legacy_group("Forest") == "temperate-forests"`, `legacy_group("Wetland") == "unmapped"`, `legacy_group("NotABiome") == "unmapped"`), and `named_group(Biome::OceanicForest) == "temperate-forests"`, `named_group(Biome::Taiga) == "taiga"`.
- [ ] **Step 2: Run** `cargo nextest run -p regression oracle::mapping`; expected: compile error.
- [ ] **Step 3: Implement** with two `match` expressions.
- [ ] **Step 4: Run**; expected: pass.
- [ ] **Step 5: Commit** `test(regression): map legacy biomes to named ones (study 61)`

### Task 3: Legacy binary, runner and reader

**Files:**
- Create: `crates/regression/src/oracle/legacy.rs`, tests in `legacy_tests.rs`
- Modify: `crates/regression/Cargo.toml` (`png.workspace = true`, `serde_json.workspace = true` as dependencies)
- Modify: `mise.toml` (task `oracle:legacy`; `test:heavy` exports `MAPGEN_LEGACY_BIN`)
- Modify: `.github/workflows/heavy.yml` (cache step)

**Interfaces:**
- Produces:
  - `pub struct LegacyWorld { pub width: usize, pub height: usize, pub elevation: Vec<f32>, pub sea_level: f32, pub temperature_c: Vec<f32>, pub biome_keys: Vec<String> }` (`biome_keys[i]` is the key of pixel `i`, row 0 at the north pole)
  - `pub fn read_raw_data(dir: &Path) -> Result<LegacyWorld, String>`: `world.json` (`sea_level`, `layers.elevation|temperature.{file,min,max}`, `biomes[].{id,key}`), 16-bit grey decoded `min + p / 65535 · (max − min)`, `biomes.png` 8-bit ids
  - `pub fn run_legacy(bin: &Path, archetype: &str, seed: u32, out: &Path) -> Result<Option<LegacyWorld>, String>`: runs `bin --planet <a> --seed <s> --width 2048 --height 1024 --no-svg --no-noise-maps --systems-dir <out>`; exit 0 → finds the single `raw_data/world.json` under `out` and reads it (`Ok(Some)`, or `Err` when unreadable); exit 101 → `Err(stderr)` (a panic); any other non-zero exit → `Ok(None)` (a refusal)
  - 16-bit PNG samples are big-endian (PNG spec); `png` hands them as bytes

- [ ] **Step 1: Failing test** `reads_a_raw_data_directory`: writes into a temp dir a `world.json` with `sea_level: 0.1`, elevation range `[-1, 1]`, temperature range `[-200, 600]`, biomes `[{id:0,key:"DeepOcean"},{id:5,key:"Tundra"}]`, and 2×1 PNGs (elevation pixels `[0, 65535]`, temperature `[0, 65535]`, biomes `[0, 5]`), then asserts `elevation == [-1.0, 1.0]`, `temperature_c == [-200.0, 600.0]`, `biome_keys == ["DeepOcean", "Tundra"]`, `sea_level == 0.1`.
- [ ] **Step 2: Run** `cargo nextest run -p regression oracle::legacy`; expected: compile error.
- [ ] **Step 3: Implement** `read_raw_data` and `run_legacy`.
- [ ] **Step 4: Run**; expected: pass.
- [ ] **Step 5: `mise` task `oracle:legacy`**: does nothing when `target/legacy-final/target/release/map-generator` exists (the tag never moves); otherwise `git worktree add --detach target/legacy-final legacy-final` when the worktree is absent, then `cargo build --release --locked -p map-generator --manifest-path target/legacy-final/Cargo.toml` (the CLI package and binary at the tag are both `map-generator`). `test:heavy` gets `depends = ["oracle:legacy"]` and `env.MAPGEN_LEGACY_BIN = "{{config_root}}/target/legacy-final/target/release/map-generator"`.
- [ ] **Step 6: Run it once by hand** and run the binary on `earth-like` seed 1 into the scratchpad; confirm `read_raw_data` reads it (a throwaway `cargo run --example` is not committed; a `dbg!` in a scratch test is enough). Record the wall time of one legacy world.
- [ ] **Step 7: `heavy.yml`**: after checkout, a step `id: legacy` runs `git fetch --no-tags --depth=1 origin refs/tags/legacy-final:refs/tags/legacy-final` and writes `sha=$(git rev-parse legacy-final^{commit})` to `$GITHUB_OUTPUT`; then an `actions/cache` step (its current major, checked with `gh api repos/actions/cache/releases/latest`) on `target/legacy-final/target/release/map-generator`, key `legacy-final-${{ steps.legacy.outputs.sha }}-rust-1.99-${{ runner.os }}`. Validate with `mise x aqua:rhysd/actionlint -- actionlint`.
- [ ] **Step 8: Commit** `test(regression): build and read the legacy-final binary`

### Task 4: Per-seed sample

**Files:**
- Create: `crates/regression/src/oracle/sample.rs`, tests in `sample_tests.rs`

**Interfaces:**
- Consumes: `weighted_quantile` (Task 1), `legacy_group`, `named_group` (Task 2), `LegacyWorld` (Task 3).
- Produces:
  - `pub struct Sample { pub land_share: f64, pub relief_shape: Option<f64>, pub temperature_k: Option<[f64; 3]>, pub groups: Option<BTreeMap<&'static str, f64>> }` (temperature: weighted mean, p5, p95; groups: shares of the whole surface)
  - `pub fn sample(height: &[f32], land: &[bool], temperature_k: Option<&[f32]>, groups: Option<&[&'static str]>, weights: &[f64]) -> Sample`: the one code path; `relief_shape` is `(q90 − q50) / (q99 − q50)` of land heights weighted, `None` when no land or `q99 == q50`
  - `pub fn legacy_sample(w: &LegacyWorld) -> Sample`: weights `cos` of the pixel-centre latitude, land `elevation − sea_level ≥ waterline` and every pixel land when `dry` (legacy `BiomeRules::open_water`, `biome.rs:593`; `LegacyWorld` gains `waterline: f32` and `dry: bool`, read from `look.rules.waterline` / `look.rules.dry` with the legacy defaults −0.15 and false, `biome.rs:518`), `temperature_c + 273.15` (the legacy layer is the annual mean in °C, `legacy-final` `world.rs:354`; add `science::constants::ZERO_CELSIUS`), groups through `legacy_group`
  - `pub fn new_sample(grid: &Grid, world: &World) -> Option<Sample>`: fields `relief.height`, `relief.sea` (land where 0), `climate.temperature.mean` (optional), `surface.biome` (optional, `Biome::from_code` then `named_group`); weights `grid.area(k)`; `None` only when a relief field is missing

- [ ] **Step 1: Failing tests**: `sample_of_four_cells` (heights `[0, 1, 2, 3]`, land `[false, true, true, true]`, weights `[1, 1, 1, 1]`, temperatures `[250, 260, 270, 280]`, groups `["ocean", "steppe", "steppe", "desert"]` → `land_share == 0.75`, `groups["steppe"] == 0.5`, `temperature_k.unwrap()[0] == 265.0`, `relief_shape == Some(1.0)`, since q50 = 2 and q90 = q99 = 3); `no_land_has_no_shape` (`relief_shape == None`, `land_share == 0.0`); `no_climate_has_no_temperature` (`temperature_k: None` in, `None` out, `groups` still `Some`); `legacy_weights_follow_latitude` (a 2×2 `LegacyWorld` has equal weights per row, so `land_share` of one land row is 0.5).
- [ ] **Step 2: Run** `cargo nextest run -p regression oracle::sample`; expected: compile error.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run**; expected: pass.
- [ ] **Step 5: Commit** `test(regression): build one oracle sample per world`

### Task 5: The heavy oracle and its docs

**Files:**
- Create: `crates/regression/tests/legacy_oracle.rs`
- Modify: `crates/regression/README.md`, `.claude/agents/world-coherence-checker.md`, `CLAUDE.md` (Tests: one line naming the report), `docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md` (Legacy oracle: point to the test and the seed set)

**Interfaces:**
- Consumes: everything above; `system::generate_with(&inputs, system::planet::Chain)` (as `system::generate` does) to keep `drawn.placements`; placement `i` is `timelines[i + 1]`; pick the placement whose `trial.archetype` is the requested `ArchetypeId`; `world::build(&state, timeline.seed, grid, timeline.body, 0, system::ENGINE_VERSION)` as `the_biome_census`.

- [ ] **Step 1: Write `the_legacy_oracle`** (`#[ignore = "heavy: legacy and new worlds of 7 archetypes × 16 seeds"]`): reads `MAPGEN_LEGACY_BIN` (panic: `"set MAPGEN_LEGACY_BIN: run mise run oracle:legacy"`); per archetype and seed, builds both samples, counting `refused` on each side (`Err` from the system draw or from `world::build`, `Ok(None)` from `run_legacy`); a temp dir per legacy run under `std::env::temp_dir()`, removed after reading. A crash or an unreadable output fails the test (Global Constraints). Then prints, per archetype: `refused legacy x/16, new y/16`; per statistic (`land share`, `relief shape` with the caveat `legacy index not in metres; affine assumed`, `T mean K`, `T p5 K`, `T p95 K`, each biome group present on either side): `n`, quartiles of both, `δ` with its magnitude, `T` and `p` of Anderson–Darling (only when both `n ≥ 2`).
- [ ] **Step 2: Run it**: `mise run test:heavy -- -E 'test(the_legacy_oracle)' --no-capture`; expected: pass, the report printed; note the wall time.
- [ ] **Step 3: Docs**: README lists the module and the test; the agent's prose points to `the_legacy_oracle` and its fixed seeds instead of asking for them; `CLAUDE.md` Tests and the design say the report comes from `mise run test:heavy`.
- [ ] **Step 4: `mise run ci`**; expected: green, tier 2 still under 480 s.
- [ ] **Step 5: Commit** `test(regression): run the legacy oracle per archetype in tier 3` with `Closes: #865`.
