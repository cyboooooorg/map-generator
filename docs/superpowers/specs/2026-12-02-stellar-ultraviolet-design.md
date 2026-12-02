# The stars' ultraviolet below 320 nm (issue #877): design

## Intent

The table of stellar spectra (`crates/science/data/stellar-spectra.tsv`)
gives the Sun 32 % more light at 200-320 nm (per 320-1000 nm light) than
TSIS-1 measures. Ozone's Hartley band takes that light at the
stratopause: study 46 § 10 found it worth +12.9 K at 1 hPa in Earth's
radiative-convective equilibrium, and #852's stratopause test cannot be
pointed at RFMIP's global mean (262.18 K at 1 hPa) until it is fixed.

Study 47 (Wiki, `47-stellar-ultraviolet`) found the excess is not the
Sun's alone: on 179 nearby dwarfs observed by HST/STIS (LOWLIB), the
models give K dwarfs about 1.7 times, G dwarfs 1.25 times and F dwarfs
1.07 times their measured 200-320 nm light, less for metal-poor stars.
The fix corrects every host the measure covers, not only the Sun.

## Goals

- The table's Sun matches TSIS-1 below 320 nm.
- Every row of the table at 4500-7500 K carries the departure measured
  on LOWLIB's dwarfs, by temperature and metallicity.
- `tsis-sun.tsv` is TSIS-1 HSRS version 2, full spectrum (Coddington et
  al. 2023), measured over 0.2-5 µm with no black-body continuation.
- The generator's code path does not change: `star_bands` reads the
  corrected table.

## Non-goals

- M dwarfs (below 4500 K) and A and B stars (above 7500 K): left as the
  models give them (study 47, "Limits").
- K dwarfs' shape inside 200-320 nm: not measured; they take the Sun's.
- Chromospheric ultraviolet, flares, the light below 200 nm (#716).
- The 10 % shortwave deficit at 1 hPa under TSIS-1 (#880, #653).
- #852's RCE and its stratopause test: after this PR, on its own branch.

## Anti-goals

- No second code path: the correction is baked into the committed table
  by `tools/stellar-spectra`; nothing corrects at run time, and nothing
  in `system` or `world` knows a star is the Sun.
- No value without its line: every level, slope and ramp is a
  `Calibration:` citing study 47, or a `Definition:`.
- No widened test window, no retuned tolerance without the user.
- No committed spectrum: binned shares and cited values only, as today
  (`SPECTRA.md`, "Sources and terms").

## Constraints

- System `ENGINE_VERSION` 13 → 14: the albedo, ozone's heating and the
  climate move. The pull request pastes `mise run test:heavy`.
- Tier-1 budget: T11's ceiling is 30.34 s on average and #852's branch
  is at 26.9 s; this PR should add under 0.5 s of tier 1.
- `CLOUD_ALBEDO` (0.321, #851) is fitted on Earth's Bond albedo of 0.293
  under the table's Sun. If the corrected Sun moves Earth's Bond albedo
  past `EARTH_BOND_TOLERANCE` (0.0015), it is refitted on 0.293, and the
  user approves the value.

## Approaches (decided 2026-12-02)

1. **TSIS-1 when the star is the Sun.** Rejected: nothing marks the Sun,
   a star at 5771 K would keep the 31 %, and G and K dwarfs share the
   excess (study 47 § 4).
2. **A factor by temperature on 200-320 nm, flat in wavelength.** Simple,
   but loses the Sun's measured shape, which the G dwarfs follow band by
   band (§ 5).
3. **The Sun's measured shape times a level by temperature and
   metallicity (chosen).** The Sun becomes exact; the variation with the
   star comes from LOWLIB, the absolute level from TSIS-1.
4. **Measured spectra in place of the models below 320 nm** (as Rugheimer
   et al. 2015 did with IUE). Rejected: noisy (±15-20 % star to star),
   metallicity coverage patchy.

A per-class slope inside 200-320 nm (approach 3 with a measured tilt)
was measured and dropped: below 5250 K it spans a factor of two to
three, and its trend with temperature looks like scattered light left in
the faintest part of the STIS spectra (study 47 § 5).

## The correction

Per row of the table (temperature `T`, metallicity `Z`), per band `b` of
0-34 (200-320 nm), before the row is normalised:

```text
corrected(b) = model(b) × p(b) × f(T, Z)

p(b)    = TSIS-1 v2 over the table's Sun at 5772 K and [M/H] 0, band b,
          each per its 320-1000 nm light (bands 35-119)
A(T, Z) = level(T) × exp(slope × Z)
d(T, Z) = A(T, Z) / A(5772, 0) × p̄          the row's departure
f(T, Z) = min(d, 1) / p̄_row  inside 4750-6875 K (ramps below)
```

`p̄` is the mean of `p` weighted by the table's Sun's light over bands
0-34 (0.755): a row's departure is its 200-320 nm light over the
model's, per 320-1000 nm light. `p̄_row` is the same mean weighted by
the row's own light, so that the row's departure is exactly `min(d, 1)`
whatever `p`'s shape (a hotter row's ultraviolet is bluer, where `p` is
larger); at the Sun `p̄_row = p̄`. The table's Sun is interpolated
between its 5700 and 5800 K rows, as `star_bands` does.

- `level(T)`: linear in `T` between the centres of study 47's classes
  (5000, 5375, 5625, 5875, 6125, 6375, 6875 K: 0.584, 0.671, 0.776, 0.807,
  0.827, 0.849, 0.937). `Calibration:`, study 47 § 4.
- `slope`: −0.143 per dex. `Calibration:`, study 47 § 4.
- The cap `d ≤ 1` (`Definition:`): the correction removes the models'
  excess, never adds light.
- Ramps (`Calibration:`, where the measure stops, study 47 § 4): a
  weight `w(T)` is 1 over 4750-6875 K, falls linearly to 0 at 4500 K and
  at 7500 K, and is 0 beyond, where the row is left untouched (not
  renormalised). 4750 K is the coolest measured class's edge (4750-5000
  K reads 0.59 on nine stars, 4500-4750 K 0.84 on two); 6875 K the
  hottest class's centre (7000-7500 K reads 1.00 on five). Outside
  5000-6875 K, `level(T)` holds its end value (0.584 or 0.937). The
  correction blends shape and level together, so that a row at `w = 0`
  is the model, unchanged:

  ```text
  corrected(b) = model(b) × (1 − w + w × p(b) × min(d, 1) / p̄_row)
  ```

  The cap applies before the ramp (my call: the ramp then starts from
  the capped value).
- Band 0 to 34 only; bands 35 and up are untouched, then the row is
  renormalised to 1 as today.

At 5772 K and [M/H] 0, `d = p̄` and `f = 1`: the row becomes
`model × p`, TSIS-1's light below 320 nm (per 320-1000 nm light). The Sun is interpolated
between corrected rows, so it is exact only to the interpolation: the
gap is measured and becomes the test's tolerance (below).

## Where it lives

- `tools/stellar-spectra`:
  - `fetch.sh` and `SHA256SUMS`: TSIS-1 HSRS v2 full spectrum
    (`https://lasp.colorado.edu/lisird/latis/dap/tsis1_hsrs_binned_fs.csv`)
    in place of `tsis1_hsrs_1nm.csv`, which is dropped from both (my
    call: nothing is built from v1 any more). Columns: `wavelength (nm)`,
    the centre of a 1 nm bin (115.5, 116.5, …), `irradiance (W/m^2/nm)`,
    `uncertainty (W/m^2/nm)`. Its first bin is 115-116 nm, so band 0 is
    covered.
  - `tsis()`: reads it and bins each 1 nm cell (centre ± 0.5 nm) over
    0.2-5 µm by overlap, with no continuation. Whether HSRS's
    wavelengths are in vacuum, as PHOENIX's are, is checked in Coddington
    et al. (2021, 2023) on the branch and written in `SPECTRA.md`; a
    shift of air to vacuum (about 0.06 nm at 250 nm) is far under a band.
  - A `correct()` step between reading the rows and writing the table,
    with the calibrated constants and their doc comments.
  - Unit tests of the tool: the Sun's row reproduces `p`; a row outside
    4500-7500 K is unchanged; the cap and the ramps.
  - `--check` stays the proof that the committed tables are what the
    downloads give.
- `crates/science/data/`: the regenerated `stellar-spectra.tsv` and
  `tsis-sun.tsv`; `SPECTRA.md` gains the correction, its sources and its
  calibrations, and "How far it can be trusted" is rewritten.
- `crates/science/src/radiation/starlight.rs`: unchanged, except doc
  comments.
- `docs/science/stellar-spectra.md`: the reader's page gains the
  ultraviolet, with study 47's sources and the calibration section.
- `crates/system/src/lib.rs`: `ENGINE_VERSION` 14 with its line.

## Tests

Tier 1, in `crates/science/src/radiation/starlight_tests.rs`:

- **Replaced**: `the_suns_ultraviolet_closes_the_black_bodys_gap`
  (`GAP_CLOSED` 0.80). The table's Sun now carries TSIS-1's ultraviolet;
  the test becomes "the table's Sun gives TSIS-1's 200-320 nm light", its
  tolerance the interpolation gap measured on the branch (a calibration
  the user approves).
- **New**: "the table lights nearby dwarfs as STIS measures them". In
  each of study 47's six classes, the nearest LOWLIB dwarf (log g ≥ 3.9)
  with |slit offset| ≤ 0.5 pixel and −0.7 ≤ [Fe/H] ≤ 0.35 (a rule, not a
  choice of stars). Its measured (200-320 nm)/(320-1000 nm) light on the
  table's bands, from LOWLIB's flux corrected for scattered light and
  the slit but not for dust, binned as the study's probe did (each
  sample's cell between midpoints, a band counted only if covered to
  99 %), is a cited value (`Source:` Pal et al. 2023, LOWLIB, CC BY 4.0),
  with LOWLIB's literature T_eff and [Fe/H]:

  | Star | T_eff | [Fe/H] | Distance | Measured ratio | Over the uncorrected table |
  | --- | --- | --- | --- | --- | --- |
  | GJ 892 | 4828 K | +0.03 | 6.5 pc | 0.00447 | 0.528 |
  | HD 185144 (σ Dra) | 5283 K | −0.11 | 5.8 pc | 0.01499 | 0.670 |
  | HD 161797 (μ Her) | 5560 K | +0.23 | 8.3 pc | 0.01822 | 0.706 |
  | HD 114710 (β Com) | 5973 K | −0.04 | 9.1 pc | 0.03889 | 0.803 |
  | HD 9826 (υ And) | 6269 K | +0.19 | 13.5 pc | 0.04502 | 0.812 |
  | HD 105452 | 7049 K | −0.21 | 14.9 pc | 0.10754 | 0.997 |

  The table's ratio at each star's parameters must lie within two
  residual scatters (0.12 in ln, `Calibration:`, study 47 § 4) of the
  measured one. Anchoring on TSIS-1 puts the table about 6 % under
  LOWLIB at the Sun's class (`A(5772, 0)` ≈ 0.80 against `p̄` 0.755),
  inside the tolerance; the test documents it. The builder re-derives
  the six values from the LOWLIB files with the study's recipe and stops
  if any differs from this table by more than 0.5 %. One test, six
  interpolations: well under 0.1 s.

Kept as they are, re-run on the branch:

- `the_tables_sun_lights_earth_as_the_measured_sun`
  (`TSIS_CLEAR_SKY_TOLERANCE` 0.003): it still holds; tightening it is
  the user's call.
- `earths_ozone_takes_its_share_of_the_measured_sun`: reads `tsis-sun.tsv`
  (now v2).
- The Bond albedo and climate tests: `CLOUD_ALBEDO` refitted if needed.

Tier 2: the reference systems' pinned values move; they are
regenerated as regression nets. Tier 3: `mise run test:heavy`, pasted in
the PR.

## Order of work

1. Tool: TSIS-1 v2, then `correct()`, test first; regenerate the tables.
2. Science: the two tests; measure Earth's Bond albedo; bring the
   `CLOUD_ALBEDO` question to the user if it moves past its tolerance.
3. Docs: `SPECTRA.md`, `docs/science/stellar-spectra.md`, the tool's
   README.
4. `ENGINE_VERSION` 14, tier 2 regenerated, `mise run ci`,
   `mise run test:heavy`.
5. End-of-branch agents, then the PR (`Closes #877`, `Refs #757`,
   `Refs #852`).

## Left to the builder

- The exact form of the ramps' code and the tool's unit tests.
- Where the study's measuring scripts are kept: they are throwaway;
  the constants cite the study's tables.

Step 2 stops for the user: the Sun test's tolerance and, if needed,
`CLOUD_ALBEDO`'s value are measured, then proposed, never written first.

## Open for the user

- `CLOUD_ALBEDO`'s refit value, if Earth's Bond albedo moves past its
  tolerance.
- The tolerance of the replaced Sun test (the measured interpolation
  gap).
- Whether to tighten `TSIS_CLEAR_SKY_TOLERANCE`.
