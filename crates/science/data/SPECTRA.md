# Stellar spectra

`stellar-spectra.tsv` gives the share of a star's 0.2-5 µm light in each
of the shortwave's 240 bands, for main-sequence stars of 2300 to
27 000 K at [M/H] −1, −0.5, 0 and +0.5. `science::radiation::starlight`
interpolates it linearly in temperature and metallicity. `tools/stellar-spectra`
regenerates it, with `tsis-sun.tsv`, the measured Sun on the same bands
that only the tests read (see its README); this file says where every number comes
from, how it was derived, and the terms it is shipped under. The study
behind it is Wiki study 35, `35-stellar-spectra-audit` (issue #655); the
correction of the ultraviolet below 320 nm is Wiki study 47,
`47-stellar-ultraviolet` (issue #877).

| Rows | Range | Source | Steps |
| --- | --- | --- | --- |
| PHOENIX | 2300-12 000 K | PHOENIX-ACES-AGSS-COND-2011, HiRes (Husser et al. 2013) | 100 K to 7000 K, 200 K above |
| ATLAS9 | 13 000-27 000 K | `ck04models` (Castelli & Kurucz 2003), log g 4.0 | 1000 K |

352 rows (88 temperatures, 4 metallicities), 868 093 bytes.

`balmer-share.tsv` gives, for the same spectra, the share of a star's
light in the Balmer continuum, 912 to 3646 Å, which drives the escape of
close planets round hot stars (`science::xuv::History::balmer`; Wiki
study 72, issue #701); see [The Balmer share](#the-balmer-share).

## Format

`#` comment lines (sources, terms, columns), then a `bands` line (`bands
240 2e-7 5e-6`: the bands' number and outer edges, m, which
`Spectra::parse` checks against the shortwave's), then one row per
spectrum, fields separated by tabs: `metallicity_dex teff_k logg source
share_1 … share_240`. `source` is the name of the downloaded file. The
shares run from the bluest band, are written to five significant
digits, and sum to 1 within 10⁻⁴ (4.8e-6 at most; the test holds 10⁻⁴;
the science crate renormalises).

`tsis-sun.tsv` has the same comment and `bands` lines, then one row of
240 shares (seven significant digits).

`balmer-share.tsv` has `#` comment lines (sources, terms, columns), no
`bands` line, then one row per spectrum of `stellar-spectra.tsv`, in the
same order: `metallicity_dex teff_k logg source share`, the share to five
significant digits.

## Sources and terms

- **PHOENIX-ACES-AGSS-COND-2011**: Husser, T.-O., Wende-von Berg, S.,
  Dreizler, S., Homeier, D., Reiners, A., Barman, T., Hauschildt, P. H.
  2013, *A&A* 553, A6, doi:10.1051/0004-6361/201219058, Tables 1 and 2.
  Grid: 2300 to 7000 K by 100 K and 7000 to 12 000 K by 200 K, log g 0 to
  6, [Fe/H] −4 to +1. Wavelengths 500 Å to 5.5 µm, in vacuum, in a
  separate file (`WAVE_PHOENIX-ACES-AGSS-COND-2011.fits`); fluxes in
  erg/s/cm²/cm. Terms: the site asks users to cite the paper ("Please cite
  this paper when using spectra from our spectral library!"), and its FTP
  welcome message says the same; no licence is stated.
- **TSIS-1 HSRS version 2**: Coddington, O. M., Richard, E. C., Harber,
  D. et al. 2021, *Geophys. Res. Lett.* 48, e2020GL091709,
  doi:10.1029/2020GL091709, and Coddington, O. M. et al. 2023, *Earth
  Space Sci.* 10, e2022EA002637, doi:10.1029/2022EA002637 (version 2,
  which corrects 202-210 nm and extends the spectrum); the full spectrum
  binned at 1 nm, `tsis1_hsrs_binned_fs.csv` from LISIRD
  (`https://lasp.colorado.edu/lisird/data/tsis1_hsrs`), cells centred
  on 115.5 to 199 999.5 nm, SHA-256
  `e63693db630363c0263847154a6aec4c3828d94ac13605dab27949de58f19bc1`.
  Wavelengths in vacuum, as PHOENIX's: the line cores of LISIRD's
  0.005 nm file fall at Na D2 589.160, D1 589.757 and Hα 656.463 nm,
  NIST's vacuum wavelengths (589.158, 589.756, 656.461 nm). Terms: none
  stated for the data; the papers are CC BY. Binned shares only, cited.
- **LOWLIB**: Pal, T., Khan, I., Worthey, G. et al. 2023, *ApJS* 266, 41,
  doi:10.3847/1538-4365/accea7; HST/STIS spectra of nearby stars, MAST
  HLSP doi:10.17909/kmdt-pw63, CC BY 4.0. Read by study 47 only (the
  fit behind the ultraviolet correction); not downloaded by
  `tools/stellar-spectra`, which ships only the fitted constants.
- **ATLAS9 `ck04models`**: Castelli, F. & Kurucz, R. L. 2003, *New Grids
  of ATLAS9 Model Atmospheres*, IAU Symp. 210, A20,
  arXiv:astro-ph/0405087, as served by STScI
  (`https://archive.stsci.edu/hlsps/reference-atlases/cdbs/grid/ck04models/`,
  its `AA_README`). Grid: 3500 to 50 000 K, log g 0 to 5, [M/H] −2.5 to
  +0.5; 0.1 to 10 µm (10 Å steps below 0.29 µm, 20 Å to 1 µm, 50 to
  200 Å beyond); fluxes in erg/s/cm²/Å. Terms: none stated in the README
  or on the page.

The table ships derived numbers only, binned shares with their citations,
as the stellar tables do with BHAC15 (`STELLAR.md`). The spectra
themselves are never committed. Decided by the user on 2026-11-25
(study 35).

## Files

`tools/stellar-spectra/SHA256SUMS` lists the SHA-256 of each of the 354
downloaded files (the PHOENIX wavelength grid, 292 PHOENIX and 60 ATLAS9
spectra as downloaded on 2026-11-25, and TSIS-1 HSRS version 2 as
downloaded on 2026-12-02). `fetch.sh` checks
them, and `cargo run --release -p stellar-spectra -- --check` checks that
the committed tables are what they give.

## Choices

- **Library** (`Definition:`, decided by the user on 2026-11-25): PHOENIX
  where it exists, which covers the hosts the system engine draws from
  2343 K up; ATLAS9 above 12 000 K, to 27 000 K, the hottest main-sequence
  host (8 M☉ at [Fe/H] −1: 26 900 K in `stellar-tracks.tsv`). Where they
  overlap, the two agree on Earth's cloudy albedo within 0.0014 (10 000
  and 12 000 K, study 35).
- **Surface gravity** (`Definition:`): one per temperature range, a
  choice near the main-sequence log g at mid-life of the stellar tables:
  5.0 below 4000 K (5.35 to 4.89), 4.5 from 4000 to 6300 K (4.61 to
  4.38), 4.0 from 6400 K (4.28 to 4.00); ATLAS9 at 4.0. Not a rounding to
  the nearest 0.5 dex, which would give 1.2 M☉'s 4.28 the 4.5. Changing
  log g by 0.5 moves Earth's albedo by under 0.0005 (study 35).
- **Metallicity**: the stellar tables' four ([Fe/H] −1 to +0.5),
  PHOENIX's and ATLAS9's [M/H] taken as [Fe/H] (solar-scaled, no alpha
  enhancement).
- **Binning** (`Definition:`): each sample weighs its flux density times
  its cell, from the midpoint with the previous sample to the midpoint
  with the next, shared among the bands it straddles by overlap.

## The ultraviolet below 320 nm

PHOENIX gives the Sun 1.32 times TSIS-1's 200-320 nm light per
320-1000 nm light, and nearby G and K dwarfs observed by HST/STIS
(LOWLIB) 1.25 to 1.7 times theirs, less for metal-poor and hotter stars
(study 47). `tools/stellar-spectra/src/ultraviolet.rs` corrects each row
of 4500 to 7500 K over bands 0-34 (200 to 319.8 nm), then renormalises it:

```text
corrected(b) = model(b) × (1 − w + w × p(b) × D / p̄_row)
D(T, Z)      = min(1, A(T, Z) / A(5772 K, 0) × p̄)
A(T, Z)      = level(T) × exp(−0.143 × Z)
```

- `p(b)`: TSIS-1 over the table's Sun in band `b`, each per its
  320-1000 nm light (the Sun interpolated between the 5700 and 5800 K rows
  at [M/H] 0), the shape every corrected row takes; `p̄` its mean weighted
  by the table's Sun's light (0.755), `p̄_row` by the row's own, so that a
  row's ultraviolet over the model's is exactly `1 − w + w D`.
- `level(T)` (`Calibration:`): each class's measured light over the
  table's at [Fe/H] 0, from study 47's fit on LOWLIB's 112 dwarfs within
  100 pc (flux corrected for scattered light and the slit, not for dust):
  0.584, 0.671, 0.776, 0.807, 0.827, 0.849 and 0.937 at 5000, 5375, 5625,
  5875, 6125, 6375 and 6875 K; linear between, held beyond.
- The slope in [Fe/H] (`Calibration:`): −0.143 ± 0.026 per dex in ln, the
  same fit; its residual scatter is 0.061 in ln.
- `w` (`Calibration:`): 1 from 4750 to 6875 K, linear to 0 at 4500 and
  7500 K, 0 beyond, where the measure stops: 4500-4750 K reads 0.84 on two
  stars, 7000-7500 K 1.00 on five. A row of weight 0 is left as it is.
- The cap at 1 (`Definition:`): the correction removes the models' excess,
  never adds light.

What was searched and not found: a published departure of model
atmospheres' ultraviolet by temperature and metallicity (study 47).

## How far it can be trusted

- **The Sun.** The table's 5772 K, [M/H] 0 Sun gives TSIS-1's 200-320 nm
  light per 320-1000 nm light within 0.04 % (the interpolation between
  corrected rows); it puts 8.34 % of its light below 400 nm and 1.03 %
  below 300 nm, where TSIS-1 HSRS version 2 puts 8.20 % and 1.04 % and a
  black body 12.31 % and 2.99 % (before #877, 8.92 % and 1.37 %). Earth's
  clear-sky albedo under it is 0.1415, under TSIS-1 0.1417. Both are
  tests (`starlight_tests.rs`, `albedo_tests.rs`), computed from
  `tsis-sun.tsv`.
- **G and K dwarfs below 320 nm.** Six nearby LOWLIB dwarfs of 4828 to
  7049 K read their measured ultraviolet within −0.060 to +0.048 in ln
  (`starlight_tests.rs`); they are among the stars the correction was
  fitted on, so this checks the correction reaches them, not its
  accuracy. The shape below 320 nm is the Sun's for every star: study 47
  could not measure K dwarfs' shape (scattered red light in the shortest
  bands), so the table does not carry one.
- **M dwarfs.** No measured spectrum covering 0.2-5 µm was compared:
  MUSCLES (France et al. 2016) observes only to 0.57 µm and uses PHOENIX
  beyond. ATLAS9 and PHOENIX differ by 0.004 to 0.008 of Earth's cloudy
  albedo at 3500-3750 K.
- **The ultraviolet of cool stars.** Photospheric models carry no
  chromosphere, and the rows below 4500 K are not corrected. Below 400 nm
  an M dwarf sends under 0.5 % of its light: this matters for
  photochemistry, not for the albedo.
- **The ultraviolet of hot stars.** Rows above 7500 K (A and B stars) are
  not corrected: LOWLIB's 7000-7500 K stars read the models' level.
- **Interpolation.** Linear in temperature and metallicity. A test
  rebuilds every interior row from its neighbours two steps apart, in
  temperature at every metallicity and in metallicity at every
  temperature: Earth's clear-sky albedo moves by 0.0019 at most (13 000
  K at [M/H] −1, across the seam with ATLAS9; 0.0019 within PHOENIX, at
  7400 K and +0.5; 0.0015 in metallicity), so about a quarter of that
  between neighbouring rows. The log g switches (3900 to 4000 K, 6300 to
  6400 K) and the PHOENIX/ATLAS9 seam (12 000 to 13 000 K) are inside
  that bound.
- **Light outside 0.2-5 µm.** The shares are of the 0.2-5 µm light. A
  27 000 K star sends about 70 % of its light at shorter wavelengths,
  which the bands do not hold (a separate issue).

## The Balmer share

`balmer-share.tsv`'s share is `∫ F_λ dλ` from 912 Å (the Lyman limit) to
3646 Å (the Balmer limit) over `σ T_eff⁴` (`Definition:` the band of
García Muñoz & Schneider 2019, ApJL 884, L43, arXiv:1910.00267, § 1, and
Giacalone et al. 2022, ApJL 935, L10, arXiv:2208.06396, § 5; `σ T_eff⁴`
is the definition of the effective temperature, σ from CODATA 2018).
Each sample of the downloaded spectrum weighs its flux density times the
part of its cell (as in the binning) that falls in the band, in the
spectrum's own units: PHOENIX's erg/s/cm²/cm, ATLAS9's erg/s/cm²/Å.
The ultraviolet correction below 320 nm is not applied: it acts on the
binned 0.2 to 5 µm shares, not on the raw spectra, and the Balmer band
reaches 91.2 nm, below the binning's first edge. The correction's ramp
(4500 to 7500 K, `RAMP_K` in `ultraviolet.rs`) is not below 7200 K, from
which the share is used: its weight is about 0.48 at 7 200 K and 0.16 at
7 400 K, so the share of those hosts is taken on the uncorrected
spectrum. The difference it leaves is not quantified (the raw spectra
are not committed). This 7 200 to 7 500 K window overlaps the one of
issue #1165 (the 7 200 K corona cut against 8 250 K in Fossati et al.
2018).

Checks (`cargo run --release -p stellar-spectra` prints the first):

- The whole spectrum over `σ T_eff⁴`: PHOENIX 0.94 to 1.01 (0.965 to
  0.987 at [M/H] 0; it stops at 5.5 µm), ATLAS9 0.998 to 1.002, so
  ATLAS9's `ck04models` fluxes are surface fluxes per Å, with no factor
  π or 4π to apply.
- The [M/H] 0 PHOENIX rows match study 72's independent integration (§ 6,
  trapezoids on the same files) to its four digits: 0.1185 at 7000 K,
  0.2117 at 8400 K, 0.3709 at 10 000 K, 0.5430 at 12 000 K; at 5800 K the
  study has 0.057 at log g 4.0 and 0.059 at 4.5.
- At 5800 K the share is 0.057 (log g 4.0; 0.059 at 4.5), against 0.052
  for the Sun from García
  Muñoz & Schneider's Balmer flux at 1 AU over the solar constant (study
  72, § 3); a black body gives 0.084 at 5772 K and 0.296 at 8500 K,
  where the table gives 0.219: the Balmer jump.
- The seam: 0.543 at 12 000 K (PHOENIX) to 0.633 at 13 000 K (ATLAS9) at
  [M/H] 0, a step of 0.090, against 0.076 from 11 000 to 12 000 K
  (PHOENIX) and 0.055 from 13 000 to 14 000 K (ATLAS9).
