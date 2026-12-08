# Legacy oracle per archetype: design

Issue #865, track T0 (#602), slice-1 plan row 5. Decided with the user on
2026-12-07.

## Intent

The architecture design promises a legacy oracle: worlds of the
`legacy-final` binary compared with the rewrite's, per archetype, as
distributions over a fixed set of seeds. Today it is a manual run of
`world-coherence-checker` with seeds picked per pull request. This change
makes it a standing tier-3 report that `mise run test:heavy` prints, so a
pull request that changes what the engines produce pastes it and states
how far it sits from the legacy.

## Goals

- One tier-3 test that generates both binaries' worlds on a fixed seed set
  and prints, per archetype and statistic, both distributions and their
  distance.
- A `legacy-final` binary built by a mise task and cached on the tier-3
  GitHub job under the tag's SHA.

## Non-goals

- No pass or fail on the distance to the legacy (see Approaches).
- No change to the engines: the engine versions stay as they are.
- No moons or giants: the new engine lays no surface on giants, and the
  moons' archetypes are not part of the first oracle.
- Humidity is not compared directly (see Statistics).

## Anti-goals

- Comparing seed by seed or by bytes.
- A tolerance without a source posing as one.
- Any world generated outside tier 3.

## Approaches

1. **Report (picked).** The test fails only when a binary crashes or an
   output is unreadable. Each statistic gets a sourced effect size and its
   label, with no threshold of its own. A deliberate departure from the
   legacy (sea ice, lifeless references) is read, not fought.
2. **Test with tolerances.** A tolerance is an equivalence margin (Lakens
   2017): it must come from the smallest difference that matters. No source
   says how close the rewrite should be to a legacy that held invented
   values, so every margin would be a declared calibration, and the test
   would fail on departures the generation policy accepts. Rejected.
3. **Python script, as the agent does today.** Rejected: the user prefers
   strong typing, and a Rust test reuses the engine in-process and the
   repository's area statistics.

## Seeds and archetypes

- Archetypes: earth-like, mars-like, venus-like, mercury-like, ocean-world,
  lava-world, super-earth (the rocky ones, the first pass of PR #1052).
- Seeds 1 to 16 for each, fixed (continuity with PR #1052). On each seed
  the compared body is the planet asked for: the placement whose trial
  carries the archetype on the new side, the system's focus on the legacy
  side (`--planet <archetype>` generates its focus).
- Resolution: the new engine's 15 km grid (as the censuses); the legacy at
  `--width 2048 --height 1024`, about 20 km a pixel at an Earth-sized
  equator *(builder's call: the legacy relief depends on the resolution)*.
- A seed the new engine refuses (`world.relief.no-surface`, most
  ocean-world and super-earth seeds, noted on #695) or the legacy refuses
  (a non-zero exit other than a panic's 101) stays in the set: the
  refusals are counted and printed (`refused 10/16`),
  and the statistics use the accepted seeds, with `n` printed. Drawing
  seeds until 16 are accepted would bias the sample.
- With 16 seeds only large differences are detected reliably; more seeds
  are a later choice once the cost is measured.

## Statistics

Each seed gives one value per statistic, weighted by area: cell area on
the new grid (`world::stats`), cos(latitude) on the legacy's
equirectangular rasters. The two samples per archetype are then compared.

| Statistic | Legacy | New | Comparable as |
| --- | --- | --- | --- |
| Land share | `elevation − sea_level ≥ waterline`, none under water when `dry` | `relief.sea` | share, directly |
| Relief shape | index, 25 km per unit (`legacy-final` `craters.rs:56`) | metres | (p90 − p50) / (p99 − p50) of land height, a dimensionless definition |
| Land height p50, p99 | `(elevation − sea_level − waterline) × 25 000` m (dry: no waterline) | `relief.height`, m above the sea | area-weighted over land, m above the shoreline |
| Temperature | °C | K | mean, p5, p95 in K (legacy + 273.15) |
| Biomes | `biomes.png` through study 61 § 6 | `surface.biome` | share of the surface per named biome, plus one `unmapped` row (#1042) |

- The relief shape ratio is invariant under any affine change of scale,
  so it needs neither the sea level nor a unit. The legacy height index
  is linear, 25 km per unit (Source: `legacy-final`
  `crates/mapgen/src/craters.rs:56`, `ELEVATION_KM`: "a unit of height,
  the same on every world"; `biome.rs:512`): the shape ratio stays the
  compared statistic, no conversion to metres is needed. A planet without land has no ratio.
- Humidity: the legacy writes a signed moisture index, the new engine a
  precipitation flux; they are not the same quantity. It is read through
  the desert and steppe shares of the biomes.
- The legacy's open water is `elevation − sea_level < waterline`
  (`look.rules.waterline` in `world.json`, −0.15 by default), and none on
  a `dry` world (`BiomeRules::open_water`, `legacy-final`
  `crates/mapgen/src/biome.rs:593`). On earth-like seed 1 this gives
  30.9 % land against 30.7 % of non-water biomes.
- A new world without a zonal climate or without a surface has no
  temperature or biome values: they are left out of those rows' `n`,
  never read as 0. The legacy temperature layer is the annual mean in °C.

## Comparison

Per statistic and archetype the report prints, for both binaries: `n`,
median, quartiles; then:

- **Cliff's δ** (equivalently Vargha and Delaney's A, 2000), rank-based so
  free of units, with the magnitude labels of Romano et al. (2006):
  negligible below 0.147, small below 0.33, medium below 0.474, large
  otherwise. The labels are printed, never asserted.
- **The k-sample Anderson–Darling statistic** (Scholz and Stephens 1987,
  JASA 82(399) 918–924), midrank version (ties allowed), standardized
  (`T`), with its p-value interpolated from the paper's Table 2
  coefficients as SciPy's `anderson_ksamp` does (quadratic fit of
  `ln(α)` on the critical values), floored at 0.001 and capped at 0.25.
  It is sensitive to the whole distribution and not only the median.

Both are written in `crates/regression` (so their unit tests run in tier
2, in milliseconds). Anderson–Darling is checked on the paper's
four-laboratory example against SciPy 1.18.1's output; Cliff's δ on a
case counted by hand from its definition.

## Build and wiring

- `mise run oracle:legacy` adds a detached worktree of `legacy-final`
  under `target/legacy-final`, builds its CLI with `-p` (no server) in
  release, and prints the binary's path. Both trees use Rust 1.99 from
  their `mise.toml`.
- The tier-3 test (`#[ignore = "heavy: …"]`, `crates/regression`) reads
  the binary's path from `MAPGEN_LEGACY_BIN`, set by `test:heavy` from the
  task, and fails with a clear message when it is missing. It runs the new
  engine in-process (as `craters_census.rs` does) and the legacy as a
  process writing to a temporary directory, then reads `world.json` and
  the PNG layers (new dev-dependency `png`, allowed for `regression`).
- The test also times each accepted case's system draw and world (CPU and
  wall) and writes `target/generation-time.csv`; `test:heavy` checks it
  against a reference (generation-time design, #866).
- `heavy.yml` caches the legacy binary under a key holding the tag's SHA.
- Docs: the agent `world-coherence-checker` points to the test and its
  seed set; `CLAUDE.md` and the design's Tests section name the report;
  `crates/regression/README.md` lists it.

## Left to the builder

- The measured cost of the run, reported in the PR; the seed count may be
  revisited afterwards.

## Sources

- Scholz, F. W. and Stephens, M. A. (1987). K-Sample Anderson–Darling
  Tests. JASA 82(399), 918–924. Table 2 coefficients as quoted in SciPy
  1.18.1, `scipy/stats/_morestats.py`, `anderson_ksamp`.
- Vargha, A. and Delaney, H. D. (2000). A Critique and Improvement of the
  CL Common Language Effect Size Statistics of McGraw and Wong. JEBS
  25(2), 101–132.
- Romano, J., Kromrey, J. D., Coraggio, J. and Skowronek, J. (2006).
  Appropriate statistics for ordinal level data. Annual meeting of the
  Florida Association of Institutional Research (a conference paper; the
  thresholds are Cohen's d of 0.2, 0.5 and 0.8 carried to δ).
- Lakens, D. (2017). Equivalence Tests. Social Psychological and
  Personality Science 8(4), 355–362.
