//! Builds science's table of stellar spectra on the shortwave's bands,
//! `crates/science/data/stellar-spectra.tsv` (see README.md): each
//! downloaded spectrum integrated over the 240 bands of
//! `science::radiation::starlight` and normalised to 1; and the share of
//! each spectrum's light in the Balmer continuum, 912 to 3646 Å,
//! `crates/science/data/balmer-share.tsv`.
//!
//! ```text
//! stellar-spectra [--raw DIR] [--out FILE] [--sun FILE] [--balmer FILE] [--check]
//! ```
//!
//! `--raw` is the directory `fetch.sh` fills (default
//! `tools/stellar-spectra/raw`), `--out` the table written (default
//! `crates/science/data/stellar-spectra.tsv`).

mod fits;
mod ultraviolet;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Definition: number of bands, the value of
/// `science::radiation::starlight::BANDS` (the science crate checks the
/// table against it).
const BANDS: usize = 240;

/// Definition: shortest wavelength of the bands, m
/// (`starlight::FROM_M`).
const FROM_M: f64 = 0.2e-6;

/// Definition: longest wavelength of the bands, m (`starlight::TO_M`).
const TO_M: f64 = 5.0e-6;

/// Definition: metres per ångström, a unit conversion.
const M_PER_ANGSTROM: f64 = 1e-10;

/// Definition: the ATLAS9 grid's surface gravity column for the hot
/// stars, log g = 4.0 (`g40`): the main-sequence log g of 2.6 to 8 M☉
/// stars at mid-life, 4.00 to 4.05 in the stellar tracks of
/// `crates/science/data/stellar-tracks.tsv`, rounded to the grid's
/// 0.5 dex step.
const ATLAS_GRAVITY: &str = "g40";

/// Definition: metres per nanometre, a unit conversion.
const M_PER_NM: f64 = 1e-9;

/// Definition: the hottest PHOENIX row, K; ATLAS9 takes over above it.
const PHOENIX_TOP_K: f64 = 12_000.0;

/// Definition: the bluest wavelength of the Balmer continuum, m: the
/// Lyman limit, 912 Å, below which the light ionises hydrogen from its
/// ground state (the XUV band's top, 1180 Å, overlaps it; García Muñoz &
/// Schneider 2019, ApJL 884, L43, arXiv:1910.00267, § 1).
const LYMAN_LIMIT_M: f64 = 912e-10;

/// Definition: the reddest wavelength of the Balmer continuum, m: the
/// Balmer limit, 3646 Å, the edge of the ionisation of hydrogen from
/// n = 2 (García Muñoz & Schneider 2019, § 1; Giacalone et al. 2022, ApJL
/// 935, L10, arXiv:2208.06396, § 5).
const BALMER_LIMIT_M: f64 = 3646e-10;

/// Source: the Stefan-Boltzmann constant, erg s⁻¹ cm⁻² K⁻⁴ (CODATA 2018,
/// exact in the SI: 5.670 374 419e-8 W m⁻² K⁻⁴).
const STEFAN_BOLTZMANN_CGS: f64 = 5.670_374_419e-5;

/// Definition: centimetres per metre, a unit conversion (PHOENIX's flux
/// is per cm of wavelength).
const CM_PER_M: f64 = 100.0;

/// One spectrum binned on the bands.
#[derive(Clone)]
struct Row {
    /// [M/H], dex.
    metallicity: f64,
    /// Effective temperature, K.
    teff: f64,
    /// log g, cgs.
    gravity: f64,
    /// The source file's name.
    source: String,
    /// Each band's share of the 0.2-5 µm light, bluest first.
    shares: Vec<f64>,
    /// The spectrum's light from 912 to 3646 Å over `σ T_eff⁴`.
    balmer: f64,
    /// The spectrum's whole light over `σ T_eff⁴`: the check of its flux
    /// units (1 for a spectrum that holds all the light).
    total: f64,
}

/// The wavelength, m, of the `e`-th edge of the bands (0 to [`BANDS`]),
/// even in `ln lambda` as `starlight::band_edge_m` makes them.
fn band_edge_m(e: usize) -> f64 {
    let step = (TO_M / FROM_M).ln() / BANDS as f64;
    FROM_M * (step * e as f64).exp()
}

/// Each band's share of a spectrum sampled at `lambda_m` (increasing) with
/// flux density `flux` per unit wavelength. Each sample stands for its
/// cell, from halfway to the previous sample to halfway to the next (the
/// end samples' cells stop at them), at its flux density; a cell that
/// straddles band edges is shared between the bands by the length that
/// falls in each. Sharing by overlap keeps a coarse grid (ATLAS9's 20 to
/// 200 Å steps against bands of 13 to 340 Å) from handing a whole cell to
/// the band of its centre, which made the shares saw-toothed. An error
/// when the samples do not span 0.2-5 µm.
fn bin(lambda_m: &[f64], flux: &[f64]) -> Result<Vec<f64>, String> {
    let n = lambda_m.len();
    if n != flux.len() || n < 2 {
        return Err(format!("{n} wavelengths for {} fluxes", flux.len()));
    }
    if lambda_m[0] > FROM_M || lambda_m[n - 1] < TO_M {
        return Err(format!(
            "the spectrum spans {:e} to {:e} m, not 0.2-5 µm",
            lambda_m[0],
            lambda_m[n - 1]
        ));
    }
    bin_cells(lambda_m, flux)
}

/// [`bin`] without its check of the span: the light of the cells that
/// fall in 0.2-5 µm, normalised to 1.
fn bin_cells(lambda_m: &[f64], flux: &[f64]) -> Result<Vec<f64>, String> {
    let n = lambda_m.len();
    let edges: Vec<f64> = (0..=BANDS).map(band_edge_m).collect();
    let mut shares = vec![0.0; BANDS];
    for i in 0..n {
        let low = if i == 0 {
            lambda_m[0]
        } else {
            0.5 * (lambda_m[i - 1] + lambda_m[i])
        };
        let high = if i == n - 1 {
            lambda_m[n - 1]
        } else {
            0.5 * (lambda_m[i] + lambda_m[i + 1])
        };
        let (low, high) = (low.max(FROM_M), high.min(TO_M));
        if high <= low {
            continue;
        }
        // The first band whose top lies above the cell's bottom.
        let mut band = edges[1..].partition_point(|top| *top <= low);
        while band < BANDS && edges[band] < high {
            let overlap = high.min(edges[band + 1]) - low.max(edges[band]);
            if overlap > 0.0 {
                shares[band] += flux[i] * overlap;
            }
            band += 1;
        }
    }
    let total: f64 = shares.iter().sum();
    if !(total > 0.0 && total.is_finite()) || shares.iter().any(|s| *s < 0.0) {
        return Err(format!("a spectrum without light in 0.2-5 µm: {total}"));
    }
    Ok(shares.into_iter().map(|s| s / total).collect())
}

/// `∫ flux dλ` from `from` to `to` (m), `lambda_m` in m: each sample
/// weighs its flux density times the part of its cell (as in [`bin`])
/// that falls between the two, so in the spectrum's flux units times
/// metres.
fn integral(lambda_m: &[f64], flux: &[f64], from: f64, to: f64) -> f64 {
    let n = lambda_m.len();
    (0..n)
        .map(|i| {
            let low = if i == 0 {
                lambda_m[0]
            } else {
                0.5 * (lambda_m[i - 1] + lambda_m[i])
            };
            let high = if i == n - 1 {
                lambda_m[n - 1]
            } else {
                0.5 * (lambda_m[i] + lambda_m[i + 1])
            };
            flux[i] * (high.min(to) - low.max(from)).max(0.0)
        })
        .sum()
}

/// `(balmer, total)` of a spectrum of effective temperature `teff`: its
/// light from 912 to 3646 Å and its whole light, each over `σ T_eff⁴`,
/// the flux turned to erg s⁻¹ cm⁻² by `per_m`, the spectrum's wavelength
/// units per metre.
fn balmer(lambda_m: &[f64], flux: &[f64], teff: f64, per_m: f64) -> (f64, f64) {
    let sigma_t4 = STEFAN_BOLTZMANN_CGS * teff.powi(4);
    let span = integral(lambda_m, flux, LYMAN_LIMIT_M, BALMER_LIMIT_M);
    let all = integral(lambda_m, flux, f64::NEG_INFINITY, f64::INFINITY);
    (span * per_m / sigma_t4, all * per_m / sigma_t4)
}

/// `(teff, log g, [M/H])` from a PHOENIX file name,
/// `lte05800-4.50-0.0.PHOENIX-…` or `lte05800-4.50+0.5.PHOENIX-…`.
fn phoenix_parameters(name: &str) -> Result<(f64, f64, f64), String> {
    let stem = name
        .strip_prefix("lte")
        .and_then(|s| s.split(".PHOENIX").next())
        .ok_or_else(|| format!("{name}: not a PHOENIX spectrum"))?;
    let bad = || format!("{name}: unreadable parameters");
    let teff: f64 = stem.get(..5).ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let gravity: f64 = stem
        .get(6..10)
        .ok_or_else(bad)?
        .parse()
        .map_err(|_| bad())?;
    let metallicity: f64 = stem.get(10..).ok_or_else(bad)?.parse().map_err(|_| bad())?;
    // `-0.0` is solar: adding zero turns it into `0`.
    Ok((teff, gravity, metallicity + 0.0))
}

/// `(teff, [M/H])` from an ATLAS9 file name, `ckm05_13000.fits` or
/// `ckp05_13000.fits`.
fn atlas_parameters(name: &str) -> Result<(f64, f64), String> {
    let bad = || format!("{name}: not an ATLAS9 spectrum");
    let stem = name.strip_suffix(".fits").ok_or_else(bad)?;
    let (z, t) = stem
        .strip_prefix("ck")
        .ok_or_else(bad)?
        .split_once('_')
        .ok_or_else(bad)?;
    let tenths: f64 = z.get(1..).ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let sign = match z.chars().next() {
        Some('m') => -1.0,
        Some('p') => 1.0,
        _ => return Err(bad()),
    };
    Ok((t.parse().map_err(|_| bad())?, sign * tenths / 10.0 + 0.0))
}

/// The files of `dir` whose names start with `prefix`, sorted.
fn files(dir: &Path, prefix: &str) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".fits"))
        })
        .collect();
    out.sort();
    Ok(out)
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned()
}

/// The PHOENIX rows: every `lte*.fits` of `dir`, on the wavelengths of
/// `WAVE_PHOENIX-ACES-AGSS-COND-2011.fits` (Å, vacuum).
fn phoenix(dir: &Path) -> Result<Vec<Row>, String> {
    let wave_bytes = std::fs::read(dir.join("WAVE_PHOENIX-ACES-AGSS-COND-2011.fits"))
        .map_err(|e| format!("the PHOENIX wavelengths: {e}"))?;
    let wave_units = fits::units(&wave_bytes)?;
    let lambda_m: Vec<f64> = fits::image(&wave_units[0])?
        .into_iter()
        .map(|a| a * M_PER_ANGSTROM)
        .collect();
    let mut rows = Vec::new();
    for path in files(dir, "lte")? {
        let name = name_of(&path);
        let (teff, gravity, metallicity) = phoenix_parameters(&name)?;
        if teff > PHOENIX_TOP_K {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        let units = fits::units(&bytes)?;
        let flux = fits::image(&units[0])?;
        let shares = bin(&lambda_m, &flux).map_err(|e| format!("{name}: {e}"))?;
        let (balmer, total) = balmer(&lambda_m, &flux, teff, CM_PER_M);
        rows.push(Row {
            metallicity,
            teff,
            gravity,
            source: name,
            shares,
            balmer,
            total,
        });
    }
    Ok(rows)
}

/// The ATLAS9 rows: every `ck*.fits` of `dir` above [`PHOENIX_TOP_K`], its
/// [`ATLAS_GRAVITY`] column on its `WAVELENGTH` column (Å).
fn atlas(dir: &Path) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for path in files(dir, "ck")? {
        let name = name_of(&path);
        let (teff, metallicity) = atlas_parameters(&name)?;
        if teff <= PHOENIX_TOP_K {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        let units = fits::units(&bytes)?;
        let table = units.get(1).ok_or_else(|| format!("{name}: no table"))?;
        let lambda_m: Vec<f64> = fits::column(table, "WAVELENGTH")?
            .into_iter()
            .map(|a| a * M_PER_ANGSTROM)
            .collect();
        let flux = fits::column(table, ATLAS_GRAVITY)?;
        let shares = bin(&lambda_m, &flux).map_err(|e| format!("{name}: {e}"))?;
        let (balmer, total) = balmer(&lambda_m, &flux, teff, 1.0 / M_PER_ANGSTROM);
        rows.push(Row {
            metallicity,
            teff,
            gravity: 4.0,
            source: name,
            shares,
            balmer,
            total,
        });
    }
    Ok(rows)
}

/// The measured Sun on the bands, from the file at `path` (see
/// [`tsis_cells`]).
fn tsis(path: &Path) -> Result<Vec<f64>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    tsis_cells(&text)
}

/// The measured Sun on the bands, from the text of TSIS-1 HSRS version 2's
/// full spectrum binned at 1 nm (Coddington et al. 2023; LISIRD
/// `tsis1_hsrs_binned_fs.csv`): a header line, then `wavelength (nm)`,
/// the centre of a 1 nm bin, and `irradiance (W/m^2/nm)`, its mean
/// spectral irradiance, per line. The bins are even, so each sample's cell
/// in [`bin`] is its bin, centre ± 0.5 nm. The data span 0.115-200 µm:
/// no continuation.
fn tsis_cells(text: &str) -> Result<Vec<f64>, String> {
    let mut lambda_m = Vec::new();
    let mut flux = Vec::new();
    for line in text.lines().skip(1) {
        let mut fields = line.split(',');
        let mut next = || -> Result<f64, String> {
            fields
                .next()
                .ok_or_else(|| format!("TSIS-1: short line {line}"))?
                .trim()
                .parse()
                .map_err(|e| format!("TSIS-1: {line}: {e}"))
        };
        lambda_m.push(next()? * M_PER_NM);
        flux.push(next()?);
    }
    bin(&lambda_m, &flux).map_err(|e| format!("TSIS-1: {e}"))
}

/// The line that carries the bands' layout, which the science crate
/// checks against its own: their number and their edges, m.
fn bands_line() -> String {
    format!("bands\t{BANDS}\t{FROM_M:e}\t{TO_M:e}\n")
}

/// The measured Sun's file: its comment header, the bands' line and its
/// 240 shares.
fn write_sun(shares: &[f64]) -> String {
    let mut out = String::from(
        "# The measured Sun on the shortwave's bands (tools/stellar-spectra, see\n\
         # crates/science/data/SPECTRA.md): TSIS-1 HSRS version 2, full spectrum binned\n\
         # at 1 nm (Coddington, O. M. et al. 2023, Earth Space Sci. 10, e2022EA002637,\n\
         # doi:10.1029/2022EA002637; LISIRD tsis1_hsrs_binned_fs.csv), vacuum\n\
         # wavelengths. The Sun the table's ultraviolet is corrected to, and the tests'.\n\
         # columns: share_1 ... share_240, bluest first\n",
    );
    out.push_str(&bands_line());
    let row: Vec<String> = shares.iter().map(|x| format!("{x:.6e}")).collect();
    out.push_str(&row.join("\t"));
    out.push('\n');
    out
}

/// The table: its comment header, then one row per spectrum, by [M/H]
/// then T_eff.
fn write_table(rows: &[Row]) -> String {
    let mut out = String::new();
    out.push_str(
        "# Stellar spectra on the shortwave's bands (tools/stellar-spectra, see\n\
         # crates/science/data/SPECTRA.md for the sources, terms and method).\n\
         # Source (PHOENIX rows, 2300-12000 K): PHOENIX-ACES-AGSS-COND-2011, Husser et al.\n\
         # 2013, A&A 553, A6, doi:10.1051/0004-6361/201219058, HiRes files; cited, no\n\
         # licence is stated; the spectra themselves are not redistributed.\n\
         # Source (ATLAS9 rows, 13000-27000 K): Castelli & Kurucz 2003, IAU Symp. 210,\n\
         # A20, arXiv:astro-ph/0405087, STScI ck04models, log g 4.0; cited, no licence\n\
         # is stated; the spectra themselves are not redistributed.\n\
         # Ultraviolet: below 320 nm the rows of 4500-7500 K are corrected to measured\n\
         # stars (Wiki study 47, issue #877): TSIS-1 HSRS v2's shape (Coddington et al.\n\
         # 2023, doi:10.1029/2022EA002637) and a level by T_eff and [M/H] fitted on HST/STIS\n\
         # dwarfs of LOWLIB (Pal et al. 2023, ApJS 266, 41, doi:10.3847/1538-4365/accea7).\n\
         # Bands: 240, even in ln(lambda) from 0.2 to 5 um, bluest first; each share is\n\
         # the band's integral of the flux over the 0.2-5 um integral.\n\
         # columns: metallicity_dex teff_k logg source share_1 ... share_240\n",
    );
    out.push_str(&bands_line());
    for row in rows {
        let _ = write!(
            out,
            "{}\t{}\t{}\t{}",
            row.metallicity, row.teff, row.gravity, row.source
        );
        for share in &row.shares {
            let _ = write!(out, "\t{share:.4e}");
        }
        out.push('\n');
    }
    out
}

/// The Balmer table: its comment header, then one row per spectrum, by
/// [M/H] then T_eff, its share to five significant digits.
fn write_balmer(rows: &[Row]) -> String {
    let mut out = String::from(
        "# The share of a star's light in the Balmer continuum (tools/stellar-spectra, see\n\
         # crates/science/data/SPECTRA.md): the flux from 912 to 3646 A (the Lyman and\n\
         # Balmer limits) over sigma T_eff^4, on the same spectra as stellar-spectra.tsv,\n\
         # without its ultraviolet correction. Wiki study 72, issue #701.\n\
         # Source (PHOENIX rows, 2300-12000 K): PHOENIX-ACES-AGSS-COND-2011, Husser et al.\n\
         # 2013, A&A 553, A6, doi:10.1051/0004-6361/201219058, HiRes files; cited, no\n\
         # licence is stated; the spectra themselves are not redistributed.\n\
         # Source (ATLAS9 rows, 13000-27000 K): Castelli & Kurucz 2003, IAU Symp. 210,\n\
         # A20, arXiv:astro-ph/0405087, STScI ck04models, log g 4.0; cited, no licence\n\
         # is stated; the spectra themselves are not redistributed.\n\
         # columns: metallicity_dex teff_k logg source share\n",
    );
    for row in rows {
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{:.4e}",
            row.metallicity, row.teff, row.gravity, row.source, row.balmer
        );
    }
    out
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut raw = root.join("raw");
    let data = root.join("../../crates/science/data");
    let mut out = data.join("stellar-spectra.tsv");
    let mut sun_out = data.join("tsis-sun.tsv");
    let mut balmer_out = data.join("balmer-share.tsv");
    let mut check = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--raw" => raw = PathBuf::from(args.next().ok_or("--raw takes a directory")?),
            "--out" => out = PathBuf::from(args.next().ok_or("--out takes a file")?),
            "--sun" => sun_out = PathBuf::from(args.next().ok_or("--sun takes a file")?),
            "--balmer" => balmer_out = PathBuf::from(args.next().ok_or("--balmer takes a file")?),
            "--check" => check = true,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let mut rows = phoenix(&raw.join("phoenix"))?;
    rows.extend(atlas(&raw.join("ck04"))?);
    rows.sort_by(|a, b| {
        a.metallicity
            .total_cmp(&b.metallicity)
            .then(a.teff.total_cmp(&b.teff))
    });
    let measured_sun = tsis(&raw.join("tsis/tsis1_hsrs_binned_fs.csv"))?;
    let profile = ultraviolet::sun_profile(&rows, &measured_sun)?;
    for row in &mut rows {
        ultraviolet::correct(row, &profile);
    }
    for library in ["lte", "ck"] {
        let totals = rows
            .iter()
            .filter(|r| r.source.starts_with(library))
            .map(|r| r.total);
        let (low, high) = totals.fold((f64::INFINITY, 0.0_f64), |(l, h), t| (l.min(t), h.max(t)));
        eprintln!("{library}*: whole light over sigma T^4 from {low:.4} to {high:.4}");
    }
    let table = write_table(&rows);
    let sun = write_sun(&measured_sun);
    let balmer = write_balmer(&rows);
    for (path, text) in [(&out, &table), (&sun_out, &sun), (&balmer_out, &balmer)] {
        if check {
            let committed =
                std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            if &committed != text {
                return Err(format!(
                    "{} differs from what the spectra give",
                    path.display()
                ));
            }
            eprintln!("{} is up to date", path.display());
        } else {
            std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            eprintln!("{} written", path.display());
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("stellar-spectra: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tsis_cells_fill_each_band_by_overlap() {
        // Definition: 1 nm cells of flux 1, centres 115.5 to 5099.5 nm (the
        // layout of TSIS-1 HSRS v2's binned file): each band holds its
        // width, and nothing below 200 nm leaks into the first band.
        let mut text =
            String::from("wavelength (nm),irradiance (W/m^2/nm),uncertainty (W/m^2/nm)\n");
        for i in 115..5100 {
            text.push_str(&format!("{i}.5,1.0,0.0\n"));
        }
        let shares = tsis_cells(&text).unwrap();
        let total = (TO_M - FROM_M) / M_PER_NM;
        for (b, s) in shares.iter().enumerate() {
            let width = (band_edge_m(b + 1) - band_edge_m(b)) / M_PER_NM;
            assert!((s - width / total).abs() < 1e-9, "band {b}");
        }
    }

    #[test]
    fn a_flat_spectrum_fills_each_band_by_its_width() {
        // Definition: a flat F_lambda puts in each band its width, which
        // grows as lambda in bands even in ln(lambda).
        // Samples even in ln(lambda) from 0.1 to 6 µm, about 1300 per band.
        let lambda: Vec<f64> = (0..=500_000)
            .map(|i| 0.1e-6 * (60.0_f64.ln() * f64::from(i) / 500_000.0).exp())
            .collect();
        let flux = vec![1.0; lambda.len()];
        let shares = bin(&lambda, &flux).unwrap();
        let sum: f64 = shares.iter().sum();
        assert!((sum - 1.0).abs() < 1e-12);
        let ratio = (TO_M / FROM_M).powf(1.0 / BANDS as f64);
        for pair in shares.windows(2) {
            assert!((pair[1] / pair[0] / ratio - 1.0).abs() < 1e-3, "{pair:?}");
        }
    }

    #[test]
    fn a_coarse_grid_fills_each_band_by_its_width() {
        // Definition: a flat F_lambda on a grid even in lambda with two to
        // three samples per band near 1 µm (ATLAS9's coarseness): sharing
        // the cells by overlap gives each band its width, where handing
        // each cell to the band of its centre made a sawtooth.
        let step = 0.004e-6;
        let lambda: Vec<f64> = (0..1500).map(|i| 0.19e-6 + step * f64::from(i)).collect();
        let flux = vec![1.0; lambda.len()];
        let shares = bin(&lambda, &flux).unwrap();
        let width: Vec<f64> = (0..BANDS)
            .map(|b| band_edge_m(b + 1) - band_edge_m(b))
            .collect();
        let total: f64 = width.iter().sum();
        for (b, (s, w)) in shares.iter().zip(&width).enumerate() {
            assert!(
                (s / (w / total) - 1.0).abs() < 1e-9,
                "band {b}: {s} {}",
                w / total
            );
        }
    }

    #[test]
    fn a_black_body_sends_plancks_share_below_the_balmer_limit() {
        // Definition: Planck's law, F_lambda = 2 pi h c^2 / lambda^5 /
        // (exp(hc / lambda k T) - 1), whose integral is sigma T^4 and whose
        // share from 912 to 3646 A at 8500 K is 0.296 (Wiki study 72, § 3).
        let (h, c, k) = (6.626_070_15e-27, 2.997_924_58e10, 1.380_649e-16);
        let teff = 8500.0;
        let lambda: Vec<f64> = (0..=400_000)
            .map(|i| 0.01e-6 * (10_000.0_f64.ln() * f64::from(i) / 400_000.0).exp())
            .collect();
        let flux: Vec<f64> = lambda
            .iter()
            .map(|l| {
                let cm = l * CM_PER_M;
                2.0 * std::f64::consts::PI * h * c * c
                    / cm.powi(5)
                    / ((h * c / (cm * k * teff)).exp() - 1.0)
            })
            .collect();
        let (share, total) = balmer(&lambda, &flux, teff, CM_PER_M);
        assert!((total - 1.0).abs() < 1e-3, "{total}");
        assert!((share - 0.296).abs() < 1e-3, "{share}");
    }

    #[test]
    fn a_short_spectrum_is_refused() {
        let lambda = [0.3e-6, 1.0e-6, 6.0e-6];
        assert!(bin(&lambda, &[1.0, 1.0, 1.0]).is_err());
    }

    #[test]
    fn file_names_give_the_parameters() {
        assert_eq!(
            phoenix_parameters("lte05800-4.50-0.0.PHOENIX-ACES-AGSS-COND-2011-HiRes.fits"),
            Ok((5800.0, 4.5, 0.0))
        );
        assert_eq!(
            phoenix_parameters("lte02300-5.00+0.5.PHOENIX-ACES-AGSS-COND-2011-HiRes.fits"),
            Ok((2300.0, 5.0, 0.5))
        );
        assert_eq!(atlas_parameters("ckm05_13000.fits"), Ok((13000.0, -0.5)));
        assert_eq!(atlas_parameters("ckp00_27000.fits"), Ok((27000.0, 0.0)));
    }
}
