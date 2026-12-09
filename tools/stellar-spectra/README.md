# stellar-spectra

Builds `crates/science/data/stellar-spectra.tsv`, the table of stellar
spectra the shortwave of the `science` crate reads
(`science::radiation::starlight::star_bands`), and
`crates/science/data/tsis-sun.tsv`, the measured Sun on the same bands,
which only the tests read, and `crates/science/data/balmer-share.tsv`,
each spectrum's light from 912 to 3646 Å (the Balmer continuum) over
`σ T_eff⁴`, which `science::xuv::History::balmer` reads (Wiki study 72,
issue #701). Each spectrum is
integrated over the shortwave's 240 bands (0.2 to 5 µm, even in
`ln lambda`) and normalised to 1; below 320 nm the rows of 4500 to
7500 K are then corrected to measured stars. The generator never runs
this tool: the table is committed, and the tool only regenerates it. Its
provenance, terms and method are in `crates/science/data/SPECTRA.md`;
the studies behind it are Wiki studies 35 (issue #655) and 47 (issue
#877).

## Purpose

A star is not a black body. Its atmosphere removes light from the blue
and the ultraviolet, where a planet's air scatters, and shapes the near
infrared, where the air absorbs. The table gives the shortwave a model
spectrum for every star the system engine draws: main-sequence stars of
2340 to about 27 000 K, [Fe/H] −1 to +0.5.

## Prerequisites

- Rust (the workspace toolchain, see `mise.toml`).
- `curl` and `shasum`, for `fetch.sh`.
- About 1.9 GB of disk for the raw downloads.

## Download

`fetch.sh` downloads the spectra into `tools/stellar-spectra/raw/`, which
is git-ignored and never committed, then checks each file against
`SHA256SUMS`. The requests are anonymous: no account, no personal data,
a generic User-Agent.

```bash
tools/stellar-spectra/fetch.sh
```

It fetches:

- PHOENIX-ACES-AGSS-COND-2011 HiRes spectra (Husser et al. 2013) and
  their wavelength grid, from
  `https://ftp.gwdg.de/pub/misc/phoenix/HiResFITS/` (where
  `phoenix.astro.physik.uni-goettingen.de/data/` redirects): 2300 to
  7000 K by 100 K and 7200 to 12 000 K by 200 K, at [M/H] −1, −0.5, 0 and
  +0.5 (directories `Z-1.0`, `Z-0.5`, `Z-0.0`, `Z+0.5`).
- ATLAS9 `ck04models` spectra (Castelli & Kurucz 2003) from
  `https://archive.stsci.edu/hlsps/reference-atlases/cdbs/grid/ck04models/`:
  13 000 to 27 000 K by 1000 K, at the same metallicities (`ckm10`,
  `ckm05`, `ckp00`, `ckp05`).
- The measured Sun, TSIS-1 HSRS version 2's full spectrum binned at
  1 nm (Coddington et al. 2023), from LISIRD:
  `https://lasp.colorado.edu/lisird/latis/dap/tsis1_hsrs_binned_fs.csv`.

One surface gravity per temperature range, a choice of study 35 near
the main-sequence log g at mid-life in the stellar tables of
`crates/science/data`: 5.0 below 4000 K (0.08 to 0.4 M☉: 5.35 to 4.89),
4.5 from 4000 to 6300 K (0.7 to 1.1 M☉: 4.61 to 4.38), and 4.0 from
6400 K (1.2 to 8 M☉: 4.28 to 4.00). It is not a rounding to the nearest
0.5 dex: 4.28 would round to 4.5. Study 35 found that log g moves
Earth's albedo by under 0.0005.

## Usage

```bash
tools/stellar-spectra/fetch.sh
cargo run --release -p stellar-spectra
```

Options: `--raw DIR` (default `tools/stellar-spectra/raw`), `--out FILE`
(default `crates/science/data/stellar-spectra.tsv`), `--sun FILE`
(default `crates/science/data/tsis-sun.tsv`), `--balmer FILE` (default
`crates/science/data/balmer-share.tsv`) and `--check`, which writes
nothing and fails if any committed file differs from what the
downloaded spectra give:

```bash
cargo run --release -p stellar-spectra -- --check
```

It takes a few seconds.

## Configuration

None beyond the options. The temperatures, metallicities and surface
gravities are fixed in `fetch.sh`: the tool bins whatever spectra it
finds, PHOENIX up to 12 000 K and ATLAS9 above. The science crate
checks that every metallicity has every temperature.

## Method

Each sample of a spectrum weighs its flux density times its cell, which
runs from the midpoint with the previous sample to the midpoint with the
next (the end samples' cells stop at the samples). A cell that straddles
band edges is shared among the bands by overlap, so that a coarse grid
(ATLAS9 has two to three samples per band near 1 µm) fills each band by
its width, without the sawtooth that handing each cell to one band made.
Each band's share is its sum over the sum of the bands. The
spectra's units (PHOENIX per cm, ATLAS9 per Å) cancel. A spectrum that
does not span 0.2-5 µm is refused. Shares are written to five
significant digits; the science crate renormalises after interpolating.
Each file carries a `bands` line (their number and their outer edges,
m), which the science crate checks against its own bands.

TSIS-1 HSRS version 2's full spectrum spans 0.115-200 µm in even 1 nm
bins, so each sample's cell is its bin and no continuation is needed.
Its wavelengths are in vacuum, as PHOENIX's are: in LISIRD's 0.005 nm
product the cores of Na D2, Na D1 and Hα lie at 589.160, 589.757 and
656.463 nm, their vacuum wavelengths (589.158, 589.756 and 656.461 nm in
the NIST Atomic Spectra Database), 0.16 to 0.18 nm from the air ones.

Once binned and sorted, every row of 4500 to 7500 K is corrected over
bands 0-34 (200 to 319.8 nm) by `ultraviolet::correct`
(`src/ultraviolet.rs`): it takes TSIS-1's shape over the table's Sun's,
scaled to a level by temperature and metallicity fitted on HST/STIS
dwarfs of LOWLIB (Pal et al. 2023), relative to the Sun's, capped so
that it never adds light, ramped to none at 4500 and 7500 K, then
renormalised. The measured Sun thus feeds the table too, not only the
tests. The formula and its calibrations are in
`crates/science/data/SPECTRA.md`, "The ultraviolet below 320 nm"; the
study is Wiki study 47. LOWLIB is not downloaded: only the fitted
constants are in the code.

The Balmer share of each spectrum is `∫ F_λ dλ` from 912 to 3646 Å, each
sample weighing its flux density times the part of its cell inside the
band, over `σ T_eff⁴`, the flux in the spectrum's own units (PHOENIX per
cm, ATLAS9 per Å). It is taken on the raw spectrum, without the
ultraviolet correction: that acts on the binned 0.2 to 5 µm shares, and
the Balmer band reaches 91.2 nm. The correction's ramp is not below
7200 K (weight about 0.48 at 7 200 K, 0.16 at 7 400 K), so the share of
those hosts is uncorrected, by an amount not quantified (the window overlaps the one of #1165).
Every run prints, for each library, the range of
the whole spectrum's light over `σ T_eff⁴`, the check of the flux units:
PHOENIX 0.94 to 1.01 (it stops at 5.5 µm), ATLAS9 0.998 to 1.002. The
checks against an independent integration are in
`crates/science/data/SPECTRA.md`, "The Balmer share".
