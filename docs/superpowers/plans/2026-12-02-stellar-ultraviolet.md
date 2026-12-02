# The stars' ultraviolet below 320 nm (#877) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Correct the table of stellar spectra below 320 nm by the
departure measured on nearby dwarfs, so that the table's Sun is TSIS-1
and G and K hosts lose their models' excess ultraviolet.

**Architecture:** `tools/stellar-spectra` reads TSIS-1 HSRS v2 full
spectrum, then corrects each row of 4500-7500 K in a new module
`ultraviolet.rs` before writing `stellar-spectra.tsv`. The science crate
reads the corrected table unchanged; its tests check the Sun against
TSIS-1 and six LOWLIB dwarfs against their measured ratio.

**Tech Stack:** Rust (workspace toolchain), `cargo nextest` tiers through
`mise`, the throwaway Python probe of study 47 for re-deriving cited
values.

**Spec:** `docs/superpowers/specs/2026-12-02-stellar-ultraviolet-design.md`
(read it first; study 47 on the Wiki, `47-stellar-ultraviolet`, holds the
measurements).

## Global Constraints

- Worktree `~/Developer/mg-877-uv`, branch `feat/877-stellar-ultraviolet`;
  never commit to `develop`.
- Bands: 240, even in ln λ, 0.2 to 5 µm; ultraviolet = bands 0-34
  (200-319.8 nm), visible = bands 35-119 (319.8-1000 nm).
- `level(T)` at the class centres 5000, 5375, 5625, 5875, 6125, 6375,
  6875 K: 0.584, 0.671, 0.776, 0.807, 0.827, 0.849, 0.937, linear between,
  held at the end values beyond (`Calibration:`, study 47 § 4).
- Metallicity slope −0.143 per dex in ln (`Calibration:`, study 47 § 4).
- Ramp weight 1 over 4750-6875 K, linear to 0 at 4500 K and at 7500 K, 0
  beyond (`Calibration:`, study 47 § 4: 4750 K is the coolest measured
  class's edge, 6875 K the hottest's centre).
- A row's departure is exact: each row is normalised by `p` weighted by
  its own 200-320 nm light, so its 200-320 nm light over the model's,
  per 320-1000 nm light, is `1 − w + w × min(d, 1)`.
- Cap: `min(d, 1)` (`Definition:`), applied before the ramp.
- Every new number has a doc comment starting `Source:`, `Calibration:`
  or `Definition:`.
- Never widen a test window or retune a tolerance: a failing window stops
  the work and goes to the user.
- System `ENGINE_VERSION` 13 → 14.
- Tier 1 grows by under 0.5 s.
- No spectrum is committed, only binned shares and cited values.
- Commits: Conventional Commits, English, footer `Refs: #877`, the
  session's attribution lines.

## Review Focus

1. A row at 4400 K or 7600 K must come out bit-identical to the model:
   the ramp blends shape and level together (Task 2, test
   `a_row_outside_the_measure_is_unchanged`).
2. A metal-poor F row (6875 K, [M/H] −1) must not gain ultraviolet, even
   where the Sun's profile `p` exceeds its mean: the cap holds on the
   row's own light (Task 2, `the_cap_never_adds_light`, with a `p` that
   varies across the bands).
3. The Sun interpolated between corrected rows must stay on TSIS-1 within
   the measured gap (Task 3, `the_tables_sun_gives_tsis_ultraviolet`).
4. TSIS-1 v2's first bins (115-200 nm) must not leak into band 0: binning
   starts at 200 nm (Task 1, `tsis_cells_fill_each_band_by_overlap`).
5. Rows above 12 000 K (ATLAS9) pass through untouched (Task 2, covered
   by test 1 at 13 000 K).

---

### Task 1: The measured Sun from TSIS-1 HSRS v2 full spectrum

**Files:**

- Modify: `tools/stellar-spectra/fetch.sh` (the TSIS-1 download)
- Modify: `tools/stellar-spectra/SHA256SUMS` (replace the v1 line)
- Modify: `tools/stellar-spectra/src/main.rs` (`tsis`, `write_sun`, the
  continuation constants, `run`)
- Modify: `tools/stellar-spectra/README.md`
- Regenerate: `crates/science/data/tsis-sun.tsv`

**Interfaces:**

- Produces: `fn tsis_cells(text: &str) -> Result<Vec<f64>, String>` in
  `main.rs`: the 240 shares from the CSV text of
  `tsis1_hsrs_binned_fs.csv`; `fn tsis(path: &Path)` reads the file and
  calls it.

- [ ] **Step 0: Baseline**: `tools/stellar-spectra/fetch.sh` (about
  1.9 GB, kept in the git-ignored `raw/`), then
  `cargo run --release -p stellar-spectra -- --check`. Expected: both
  committed files `up to date`. If not, stop: main's tables do not
  reproduce and a later diff could not be read.

- [ ] **Step 1: Write the failing test** in `main.rs`'s `mod tests`:

```rust
#[test]
fn tsis_cells_fill_each_band_by_overlap() {
    // 1 nm cells, centres 115.5 to 5099.5 nm, all of flux 1: each band
    // holds its width; nothing below 200 nm leaks in.
    let mut text = String::from("wavelength (nm),irradiance (W/m^2/nm),uncertainty (W/m^2/nm)\n");
    for i in 115..5100 {
        text.push_str(&format!("{}.5,1.0,0.0\n", i));
    }
    let shares = tsis_cells(&text).unwrap();
    let total = (TO_M - FROM_M) / M_PER_NM;
    for (b, s) in shares.iter().enumerate() {
        let width = (band_edge_m(b + 1) - band_edge_m(b)) / M_PER_NM;
        assert!((s - width / total).abs() < 1e-9, "band {b}");
    }
}
```

- [ ] **Step 2: Run it**: `cargo test -p stellar-spectra tsis_cells`.
  Expected: FAIL, `tsis_cells` not defined.

- [ ] **Step 3: Implement `tsis_cells`**: parse the first two columns,
  make each sample a cell from centre − 0.5 nm to centre + 0.5 nm, share
  each cell among the bands by overlap, normalise to 1. Reuse the overlap
  logic of `bin_cells` if its signature allows explicit cell edges;
  otherwise add `fn bin_edges(lo_m: &[f64], hi_m: &[f64], flux: &[f64])`
  and have `bin_cells` call it. Delete `planck`, `SUN_K`,
  `TSIS_TAIL_NM`, `CONTINUATION_STEP_M` and the continuation code if
  nothing else uses them.

- [ ] **Step 4: Run it**: `cargo test -p stellar-spectra`. Expected: all
  pass.

- [ ] **Step 5: Download and check the vacuum question.**
  `fetch.sh` gets
  `https://lasp.colorado.edu/lisird/latis/dap/tsis1_hsrs_binned_fs.csv`
  into `raw/tsis/tsis1_hsrs_binned_fs.csv` (generic User-Agent, as the
  rest); drop the v1 line from `fetch.sh` and `SHA256SUMS`; add the v2
  file's SHA-256. Read Coddington et al. 2023 (doi:10.1029/2022EA002637)
  or 2021 for whether HSRS wavelengths are in vacuum; record the answer
  with its citation in the README and `SPECTRA.md` (Task 4). If they are
  in air, stop and tell the user before going on.

- [ ] **Step 6: Point `run` at the v2 file, rewrite `write_sun`'s header**
  (TSIS-1 HSRS v2 full spectrum, Coddington et al. 2023, Earth Space
  Sci. 10, e2022EA002637, doi:10.1029/2022EA002637; LISIRD
  `tsis1_hsrs_binned_fs.csv`; no continuation), regenerate:
  `tools/stellar-spectra/fetch.sh && cargo run --release -p stellar-spectra`
  (`fetch.sh` only adds the v2 file).
  Expected: `tsis-sun.tsv written`; `stellar-spectra.tsv` unchanged
  (`git diff --stat` shows only `tsis-sun.tsv`).

- [ ] **Step 7: Run the science tests that read it**:
  `cargo nextest run -p science starlight albedo ozone`.
  Expected: pass. If a window fails, stop and report the value.

- [ ] **Step 8: Commit** `feat(science): bin the measured Sun from TSIS-1 HSRS v2`.

### Task 2: The correction in the tool

**Files:**

- Create: `tools/stellar-spectra/src/ultraviolet.rs`
- Modify: `tools/stellar-spectra/src/main.rs` (`mod ultraviolet;`, `Row`
  made visible to it, the call in `run`)
- Regenerate: `crates/science/data/stellar-spectra.tsv`

**Interfaces:**

- Consumes: `Row` (`metallicity`, `teff`, `shares`) and the 240 TSIS-1
  shares of Task 1.
- Produces, in `ultraviolet.rs`:
  - `pub struct SunProfile { pub p: [f64; UV], pub mean: f64 }` with
    `pub const UV: usize = 35;` and `pub const VISIBLE: (usize, usize) = (35, 120);`
  - `pub fn sun_profile(rows: &[Row], tsis: &[f64]) -> Result<SunProfile, String>`:
    the table's Sun interpolated linearly between its rows at 5700 and
    5800 K, [M/H] 0, normalised; `p[b]` = TSIS-1's band `b` over its
    visible light, divided by the table's Sun's same; `mean` = `p`
    weighted by the table's Sun's light over bands 0-34.
  - `pub fn level(teff: f64) -> f64`, `pub fn weight(teff: f64) -> f64`
  - `pub fn departure(teff: f64, metallicity: f64, mean: f64) -> f64`:
    `min(level(teff) × exp(SLOPE × metallicity) / level_at_sun × mean, 1)`
    with `level_at_sun = level(5772) × exp(0)`.
  - `pub fn correct(row: &mut Row, sun: &SunProfile)`: returns at once
    when `weight(row.teff) == 0` (the row stays bit-identical);
    otherwise, with `own = Σ shares[b] p[b] / Σ shares[b]` over bands
    0-34 (the row's own weighting), `shares[b] *= 1 − w + w × p[b] ×
    departure / own` for bands 0-34, then renormalise the row to 1.

- [ ] **Step 1: Write the failing tests** in `ultraviolet.rs`'s
  `mod tests`, on synthetic rows (flat shares) and a synthetic TSIS-1
  whose bands 0-34 are 0.75 of the rows' (`profile()`), and a second one
  whose bands 0-34 run from 0.95 (band 0) down to 0.65 (band 34)
  (`tilted_profile()`):

```rust
#[test]
fn a_row_outside_the_measure_is_unchanged() {
    for t in [4400.0, 7600.0, 13_000.0] {
        let mut row = flat_row(t, 0.0);
        let before = row.shares.clone();
        correct(&mut row, &profile());
        assert_eq!(row.shares, before, "{t} K");
    }
}

#[test]
fn the_suns_row_becomes_tsis() {
    // At 5772 K, [M/H] 0: ultraviolet over visible equals TSIS-1's.
    let sun = profile();
    let mut row = flat_row(5772.0, 0.0);
    correct(&mut row, &sun);
    let r = uv_over_visible(&row.shares) / uv_over_visible(&flat_row(5772.0, 0.0).shares);
    assert!((r - sun.mean).abs() < 1e-12);
}

#[test]
fn the_cap_never_adds_light() {
    let sun = tilted_profile();
    for z in [-1.0, -0.5, 0.0, 0.5] {
        for t in (4500..=7500).step_by(25) {
            assert!(departure(t as f64, z, sun.mean) <= 1.0);
            let mut row = flat_row(t as f64, z);
            correct(&mut row, &sun);
            assert!(uv_over_visible(&row.shares) <= uv_over_visible(&flat_row(t as f64, z).shares) + 1e-12);
        }
    }
}

#[test]
fn the_level_passes_through_the_classes() {
    for (t, l) in [(5000.0, 0.584), (5375.0, 0.671), (5625.0, 0.776),
                   (5875.0, 0.807), (6125.0, 0.827), (6375.0, 0.849), (6875.0, 0.937)] {
        assert!((level(t) - l).abs() < 1e-12, "{t}");
    }
    assert_eq!(level(4000.0), 0.584);
    assert_eq!(level(8000.0), 0.937);
}

#[test]
fn a_rows_departure_is_its_target() {
    // On the tilted profile, a row's 200-320 nm light over the model's
    // is 1 - w + w min(d, 1), whatever p's shape.
    let sun = tilted_profile();
    for t in [4600.0, 5300.0, 6200.0, 7300.0] {
        let before = flat_row(t, 0.0);
        let mut row = before.clone();
        correct(&mut row, &sun);
        let got = uv_over_visible(&row.shares) / uv_over_visible(&before.shares);
        let w = weight(t);
        let want = 1.0 - w + w * departure(t, 0.0, sun.mean);
        assert!((got - want).abs() < 1e-12, "{t} K: {got} against {want}");
    }
}

#[test]
fn the_ramps_halve_at_their_middle() {
    assert_eq!(weight(4625.0), 0.5);
    assert_eq!(weight(7187.5), 0.5);
    assert_eq!(weight(4750.0), 1.0);
    assert_eq!(weight(6875.0), 1.0);
    assert_eq!(weight(4500.0), 0.0);
    assert_eq!(weight(7500.0), 0.0);
}
```

  `flat_row`, `profile`, `tilted_profile` and `uv_over_visible` are test
  helpers: a `Row` of 240 equal shares (`Row` derives `Clone`); a
  `SunProfile` from two flat rows at 5700 and 5800 K and a synthetic
  TSIS-1; bands 0-34 over bands 35-119.

- [ ] **Step 2: Run them**: `cargo test -p stellar-spectra ultraviolet`.
  Expected: FAIL, module missing.

- [ ] **Step 3: Implement `ultraviolet.rs`** with the constants
  `CLASS_K: [f64; 7]`, `LEVEL: [f64; 7]`, `SLOPE: f64 = -0.143`,
  `RAMP_K: [(f64, f64); 2] = [(4500.0, 4750.0), (6875.0, 7500.0)]`,
  `SUN_K: f64 = 5772.0` (`Definition:`, IAU 2015 B3), each with its doc
  comment (`Calibration:` naming study 47 § 4 and what was searched and
  not found: no published correction by temperature, study 47 "Searched
  and not found"). Module doc: what the correction is and why, with the
  formula of the spec.

- [ ] **Step 4: Run them**: `cargo test -p stellar-spectra`. Expected:
  all pass.

- [ ] **Step 5: Wire it into `run`**: after sorting the rows, build the
  profile from the uncorrected rows and the TSIS-1 shares, then correct
  every row; add a comment line to `write_table`'s header naming the
  correction (study 47, TSIS-1 v2, LOWLIB, Pal et al. 2023, ApJS 266, 41).

- [ ] **Step 6: Regenerate and check**:
  `cargo run --release -p stellar-spectra`, then the same with
  `-- --check`.
  Expected: `written`, then both files `up to date`.

- [ ] **Step 7: Commit**
  `feat(science): correct the stars' ultraviolet below 320 nm`.

### Task 3: Science tests and the user's two values

**Files:**

- Modify: `crates/science/src/radiation/starlight_tests.rs`
- Possibly modify: `crates/science/src/radiation/albedo.rs`
  (`CLOUD_ALBEDO`), only with the user's value

**Interfaces:**

- Consumes: `star_bands(star_k, metallicity) -> StarBands` (its `bands`
  are `(rayleigh_scale, share)` by band index), `measured_sun()`.
- Produces: `fn ultraviolet_ratio(bands: &[(f64, f64)]) -> f64` (test
  helper: shares of bands 0-34 over bands 35-119).

- [ ] **Step 1: Measure the Sun's gap**: a throwaway test printing
  `ln(ultraviolet_ratio(star_bands(5772, 0)) / ultraviolet_ratio(measured_sun()))`.
  Send the value to the user with the proposal "tolerance = the measured
  gap rounded up to the next 0.005 in ln". Wait for the answer.

- [ ] **Step 2: Replace `the_suns_ultraviolet_closes_the_black_bodys_gap`**
  and `GAP_CLOSED` by:

```rust
#[test]
fn the_tables_sun_gives_tsis_ultraviolet() {
    let table = ultraviolet_ratio(&star_bands(SUN_K, SOLAR_METALLICITY).bands);
    let tsis = ultraviolet_ratio(&measured_sun());
    assert!((table / tsis).ln().abs() <= SUN_ULTRAVIOLET_TOLERANCE, "{table} {tsis}");
}
```

  `SUN_ULTRAVIOLET_TOLERANCE`: the user's value, `Calibration:` (the
  interpolation between corrected rows, measured on the branch). Remove
  `GAP_CLOSED`, and `CUTS_M`, `share_below` and `black_body` if no other
  test uses them (clippy denies dead code).

- [ ] **Step 3: Re-derive the six cited values**: with study 47's probe
  (`lowlib.py` on LOWLIB's `spect.zip` and metadata, flux "Scattered
  Light & Slit Offcenter Corrected"), recompute each star's
  ultraviolet ratio. Stop if any differs from the spec's table by more
  than 0.5 %.

- [ ] **Step 4: Add the dwarfs' test**:

```rust
/// Source: Pal, T. et al. 2023, ApJS 266, 41 (LOWLIB, MAST HLSP
/// doi:10.17909/kmdt-pw63, CC BY 4.0): each star's literature T_eff (K) and
/// [Fe/H] from its metadata, and its 200-320 nm over 320-1000 nm light on
/// the table's bands, from the flux corrected for scattered light and the
/// slit, not for dust (study 47 § 4); the nearest dwarf of each class
/// with a slit offset of at most 0.5 pixel and -0.7 <= [Fe/H] <= 0.35.
/// They are among the 112 dwarfs the correction was fitted on: the test
/// checks that the corrected table reaches measured stars, it is not an
/// independent validation.
const NEARBY_DWARFS: [(&str, f64, f64, f64); 6] = [
    ("GJ 892", 4828.0, 0.03, 0.00447),
    ("HD 185144", 5283.0, -0.11, 0.01499),
    ("HD 161797", 5560.0, 0.23, 0.01822),
    ("HD 114710", 5973.0, -0.04, 0.03889),
    ("HD 9826", 6269.0, 0.19, 0.04502),
    ("HD 105452", 7049.0, -0.21, 0.10754),
];

/// Calibration: two of study 47's star-to-star scatters (0.061 in ln,
/// the residual of its fit), in ln.
const DWARF_TOLERANCE: f64 = 0.12;

#[test]
fn the_table_lights_nearby_dwarfs_as_stis_measures_them() {
    for (name, t, z, measured) in NEARBY_DWARFS {
        let table = ultraviolet_ratio(&star_bands(t, z).bands);
        assert!((table / measured).ln().abs() <= DWARF_TOLERANCE, "{name}: {table} against {measured}");
    }
}
```

- [ ] **Step 5: Run tier 1**: `mise run test:tier1`. Expected: pass,
  within budget. Any failing window elsewhere (albedo, ozone, RFMIP):
  stop, report its value and the window, wait.

- [ ] **Step 6: Earth's Bond albedo**: run the Bond albedo test
  (`albedo_tests.rs`, `EARTH_BOND_TOLERANCE` 0.0015) and print Earth's
  value. If it is outside, measure the `CLOUD_ALBEDO` that gives 0.293,
  send it to the user, and write it only once approved, with its
  `Calibration:` line updated (study 47; #877).

- [ ] **Step 7: Commit**
  `test(science): check the table's ultraviolet against TSIS-1 and STIS`.

### Task 4: Docs, engine version, tier 2 and heavy

**Files:**

- Modify: `crates/science/data/SPECTRA.md`, `docs/science/stellar-spectra.md`,
  `tools/stellar-spectra/README.md`
- Modify where stale: `docs/science/ozone.md`, `docs/science/radiative-transfer.md`,
  `docs/science/planet-atmospheres.md`, `crates/science/data/RFMIP.md`
  (lines quoting the table's Sun)
- Modify: `crates/system/src/lib.rs` (`ENGINE_VERSION`)
- Modify: tier-2 pinned values that move (`crates/regression/tests/*.rs`)

- [ ] **Step 1: `SPECTRA.md`**: TSIS-1 v2 in "Sources and terms" (SHA,
  terms, the vacuum answer of Task 1), the correction in a new section
  "The ultraviolet below 320 nm" (formula, constants, LOWLIB's terms,
  study 47), its calibrations, and "How far it can be trusted" rewritten
  for the Sun (now TSIS-1 below 320 nm) and the limits (K dwarfs' shape,
  M dwarfs, A and B stars).

- [ ] **Step 2: `docs/science/stellar-spectra.md`**: a subsection
  "The ultraviolet the models overstate" in "The science", the
  correction under "How it computes them", the calibrations under
  "Calibrations", the limits under "Where it departs from the science",
  study 47's sources under "Sources".

- [ ] **Step 3: Stale numbers**:
  `grep -rn "table's Sun" docs/science crates/science/data crates/science/src`;
  re-measure or mark each quoted value as before #877. No value is
  changed without its new measurement.

- [ ] **Step 4: Engine version**: `ENGINE_VERSION` 14 with the line
  `/// 14: the table of stellar spectra carries the ultraviolet measured on
  nearby dwarfs below 320 nm, and the measured Sun is TSIS-1 HSRS v2
  (#877).`

- [ ] **Step 5: Tier 2**: `mise run test:tier2`; update each pinned value
  that moves (a regression net), listing old and new in the PR text.

- [ ] **Step 6: Figures and CI**: `mise run docs:figures` if a figure
  draws the table; then `mise run ci`. Expected: pass.

- [ ] **Step 7: Heavy**: `mise run test:heavy`, output saved to the
  scratchpad for the PR.

- [ ] **Step 8: Commit** `docs(science): document the stars' corrected ultraviolet`
  and `feat(system): bump the engine to 14 for the stars' ultraviolet`
  (two commits).

Then the end-of-branch agents of CLAUDE.md (branch-reviewer,
test-reviewer, science-coherence-checker, issue-auditor), fixes, and the
PR (`Closes #877`, `Refs #757`, `Refs #852`), with study 47's calibrations
under their own heading.
