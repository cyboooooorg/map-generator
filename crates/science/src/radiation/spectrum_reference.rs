//! The double-precision spectrum the tests hold the column's fast one to
//! (ported from `legacy-final`'s `planet/spectrum/reference.rs`): the same table, continua and pairs
//! as [`super::fast_level`], bin by bin and band by band in `f64`, the
//! black body of each bin by its exact integral, and the uniform air
//! above a column's top. The column's own reference sum
//! (`column::radiate_reference`) and the fixed-profile radiation checks
//! read it; the generator never does.

use super::*;
use crate::radiation::ktable::Table;

/// Hemispheric flux, W/m², that a black body at `t_k` emits in bin `i`:
/// `π ∫ B_ν dν` over the bin, exact (see [`planck_between`]).
pub(crate) fn planck_bin_w_m2(i: usize, t_k: f64) -> f64 {
    let (lo, hi) = bin_edges(i);
    planck_between(lo, hi, t_k)
}

/// Hemispheric black-body flux, W/m², at `t_k` between `lo` and `hi`
/// cm⁻¹: `σT⁴` times the share of the Planck function between
/// `x = c₂ν/T` at the two edges, `(15/π⁴) ∫ x³/(eˣ − 1) dx`.
pub(crate) fn planck_between(lo: f64, hi: f64, t_k: f64) -> f64 {
    if t_k <= 0.0 || hi <= lo {
        return 0.0;
    }
    let (a, b) = (
        SECOND_RADIATION_CONSTANT_CM_K * lo / t_k,
        SECOND_RADIATION_CONSTANT_CM_K * hi / t_k,
    );
    let integral = if a >= SERIES_SWITCH {
        planck_tail(a) - planck_tail(b)
    } else if b < SERIES_SWITCH {
        planck_head(b) - planck_head(a)
    } else {
        (PLANCK_TOTAL - planck_tail(b)) - planck_head(a)
    };
    STEFAN_BOLTZMANN * t_k.powi(4) * integral.max(0.0) / PLANCK_TOTAL
}

/// The absorption of one bin at one level, per unit `ln p` (vertical
/// optical depths): each gas's lines at its g-points, and what is smooth
/// across the bin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BinAbsorption {
    /// Each gas's lines at each g-point, in the order of [`LineGas::ALL`].
    pub(crate) lines: [[f64; G]; LINE_GASES],
    /// The continua of water and CO₂ and the collision-induced pairs.
    pub(crate) smooth: f64,
}

impl BinAbsorption {
    /// Mean transmission of the bin through `amount` times this
    /// absorption (an optical depth per `ln p` times a span of `ln p`),
    /// along the slant of [`DIFFUSIVITY`]: each gas's transmission,
    /// summed over its g-points with [`weights`], multiply (random
    /// overlap), and the smooth part's with them.
    pub(crate) fn transmission(&self, amount: f64) -> f64 {
        let w = weights();
        let gas = |k: &[f64; G]| -> f64 {
            k.iter()
                .zip(w)
                .map(|(k, w)| w * (-DIFFUSIVITY * k * amount).exp())
                .sum()
        };
        self.lines.iter().map(gas).product::<f64>() * (-DIFFUSIVITY * self.smooth * amount).exp()
    }
}

/// Absorption per unit `ln p` (vertical optical depths) in bin `i` of
/// every absorber at `level`: each gas's lines at its g-points,
/// and the continua of water and CO₂ and the collision-induced pairs (see
/// the module documentation).
pub(crate) fn absorption_per_ln_p(i: usize, level: &Level) -> BinAbsorption {
    OPACITY.bin_absorption(i, level)
}

/// Optical depth per `ln p` between `lo` and `hi` cm⁻¹ of what is smooth
/// across a bin: the continua of water and CO₂ and the collision-induced
/// pairs at the bin's centre.
fn smooth_between(lo: f64, hi: f64, level: &Level) -> f64 {
    let p = level.pressure_bar();
    let t = level.temperature_k;
    if p <= 0.0 || t <= 0.0 || level.gravity_m_s2 <= 0.0 {
        return 0.0;
    }
    let nu = 0.5 * (lo + hi);
    water_continuum(nu, level)
        + co2_continuum((lo / BIN_WIDTH_CM).round() as usize, level)
        + pairs_depth(nu, level)
}

/// Optical depth per `ln p` of every collision-induced pair at `nu`
/// cm⁻¹ at `level` ([`Pair::depth`] summed over [`PAIRS`]).
pub(crate) fn pairs_depth(nu: f64, level: &Level) -> f64 {
    PAIRS
        .iter()
        .enumerate()
        .filter(|(i, _)| absorbs(*i))
        .map(|(_, pair)| pair.depth(nu, level))
        .sum()
}

/// Optical depth per `ln p` of the water continuum at `nu` cm⁻¹:
/// [`water_continuum_depth`] with [`MT_CKD`]'s coefficients at `nu`
/// ([`mt_ckd_at`]).
fn water_continuum(nu: f64, level: &Level) -> f64 {
    if level.gases.h2o <= 0.0 || nu <= 0.0 {
        return 0.0;
    }
    water_continuum_depth(mt_ckd_at(nu), nu, level)
}

/// Optical depth per `ln p` of MT_CKD's CO₂ continuum in bin `i`:
/// [`co2_continuum_depth`] with the longwave table's coefficient at the
/// bin's centre.
fn co2_continuum(i: usize, level: &Level) -> f64 {
    if i >= BINS {
        return 0.0;
    }
    let table = &*OPACITY;
    co2_continuum_depth(
        table.co2_continuum[i],
        table.co2_continuum_t_eff_k,
        BIN_TABLE.centre_cm[i],
        level,
    )
}

/// The absorption of every band at one level, per unit `ln p` (see
/// [`BinAbsorption`]; the tail holds none, see [`TAIL`]).
#[derive(Clone, Debug)]
pub(crate) struct Spectrum {
    /// Each gas's lines, per band and g-point, in the order of
    /// [`LineGas::ALL`].
    pub(crate) lines: [[[f64; G]; BANDS]; LINE_GASES],
    /// The continua of water and CO₂ and the collision-induced pairs, per
    /// band.
    pub(crate) smooth: [f64; BANDS],
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            lines: [[[0.0; G]; BANDS]; LINE_GASES],
            smooth: [0.0; BANDS],
        }
    }
}

/// [`absorption_per_ln_p`] of every band at `level` into `out` (the
/// tail holds none: the column sums it on its own, see [`TAIL`]): the
/// same sums, with what does not depend on the bin taken once per level.
pub(crate) fn absorption_spectrum(level: &Level, out: &mut Spectrum) {
    for gas in &mut out.lines {
        gas[..BINS].fill([0.0; G]);
    }
    out.smooth[..BINS].fill(0.0);
    let p = level.pressure_bar();
    let t = level.temperature_k;
    if p > 0.0 && t > 0.0 && level.gravity_m_s2 > 0.0 {
        lines_spectrum(level, out);
        smooth_spectrum(level, &mut out.smooth);
    }
    for gas in &mut out.lines {
        gas[TAIL] = [0.0; G];
    }
    out.smooth[TAIL] = 0.0;
}

/// Each gas's lines in every bin at `level`, from [`OPACITY`] as
/// [`Table::bin_absorption`] takes them.
fn lines_spectrum(level: &Level, out: &mut Spectrum) {
    let table = &*OPACITY;
    let p = level.pressure_bar();
    let t = level.temperature_k;
    let interpolate = |at: &[usize; 4], w: &[f64; 4], i: usize| {
        w[0] * f64::from(table.ln_k[at[0] + i])
            + w[1] * f64::from(table.ln_k[at[1] + i])
            + w[2] * f64::from(table.ln_k[at[2] + i])
            + w[3] * f64::from(table.ln_k[at[3] + i])
    };
    for (gas, rows) in LineGas::ALL.into_iter().zip(&mut out.lines) {
        let bar = gas.bar(level);
        if bar <= 0.0 {
            continue;
        }
        let (air_set, self_set) = gas.sets();
        let (by_air, wa, scale) = table.corners(air_set, p, t);
        let (own, ws, _) = table.corners(self_set, p, t);
        let mass = scale * level.mass_per_ln_p(bar, gas.molar_kg());
        let share = (bar / p).clamp(0.0, 1.0);
        let (air_mass, self_mass) = (mass * (1.0 - share), mass * share);
        for (b, row) in rows[..BINS].iter_mut().enumerate() {
            for (k, o) in row.iter_mut().enumerate() {
                let i = b * G + k;
                *o = air_mass * interpolate(&by_air, &wa, i).exp()
                    + self_mass * interpolate(&own, &ws, i).exp();
            }
        }
    }
}

/// [`smooth_between`] of every bin at `level` into `out`.
fn smooth_spectrum(level: &Level, out: &mut [f64; BANDS]) {
    let rates = SmoothRates::of(level);
    for (i, o) in out[..BINS].iter_mut().enumerate() {
        *o = rates.bin(i);
    }
}

/// Vertical optical depth of each band above `level`, the top of a
/// column, through a uniform air at its temperature and composition
/// above it: half its rate per `ln p` ([`absorption_spectrum`], in
/// `rate`), since every absorber grows as `p²` there (lines broadened by
/// the pressure, the continua, the pairs); the haze and the nitrile ice,
/// which do not, take their columns above `level` for a haze of strength
/// `strength` ([`haze_above`]).
pub(crate) fn depth_above(level: &Level, strength: f64, rate: &Spectrum, out: &mut Spectrum) {
    let haze = super::haze_above(level, strength);
    for i in 0..BANDS {
        for (o, r) in out.lines.iter_mut().zip(&rate.lines) {
            o[i] = r[i].map(|k| 0.5 * k);
        }
        out.smooth[i] = if i < BINS {
            super::smooth_above_bin(rate.smooth[i], i, haze)
        } else {
            smooth_above(rate.smooth[i])
        };
    }
}

impl Table {
    /// Mass absorption coefficients, m²/kg, of `set` at `p_bar` and
    /// `t_k` in `bin`, times `factor`, into `out`.
    pub(crate) fn coefficients(
        &self,
        set: usize,
        p_bar: f64,
        t_k: f64,
        bin: usize,
        factor: f64,
        out: &mut [f64; G],
    ) {
        let (at, w, scale) = self.corners(set, p_bar, t_k);
        let base = bin * G;
        for (g, o) in out.iter_mut().enumerate() {
            let i = base + g;
            let ln_k = w[0] * f64::from(self.ln_k[at[0] + i])
                + w[1] * f64::from(self.ln_k[at[1] + i])
                + w[2] * f64::from(self.ln_k[at[2] + i])
                + w[3] * f64::from(self.ln_k[at[3] + i]);
            *o = factor * scale * ln_k.exp();
        }
    }

    /// The absorption of `bin` at `level` (see [`absorption_per_ln_p`]),
    /// its smooth part taken at the bin's centre.
    pub(crate) fn bin_absorption(&self, bin: usize, level: &Level) -> BinAbsorption {
        let mut out = BinAbsorption::default();
        let p = level.pressure_bar();
        let t = level.temperature_k;
        if p <= 0.0 || t <= 0.0 || level.gravity_m_s2 <= 0.0 || bin >= self.bins {
            return out;
        }
        for (gas, row) in LineGas::ALL.into_iter().zip(&mut out.lines) {
            let bar = gas.bar(level);
            if bar <= 0.0 {
                continue;
            }
            let (air_set, self_set) = gas.sets();
            let mass = level.mass_per_ln_p(bar, gas.molar_kg());
            let share = (bar / p).clamp(0.0, 1.0);
            let mut own = [0.0; G];
            self.coefficients(air_set, p, t, bin, mass * (1.0 - share), row);
            self.coefficients(self_set, p, t, bin, mass * share, &mut own);
            for (c, s) in row.iter_mut().zip(own) {
                *c += s;
            }
        }
        let lo = bin as f64 * self.bin_width_cm;
        out.smooth = smooth_between(lo, lo + self.bin_width_cm, level);
        out
    }
}

impl super::SmoothRates {
    /// The smooth absorption per `ln p` of bin `i`.
    fn bin(&self, i: usize) -> f64 {
        let table = &*BIN_TABLE;
        let mut o = 0.0;
        if let Some((e, ln_ratio, others, scale)) = self.continuum {
            let (self_coeff, exponent, foreign_coeff) = table.continuum[i];
            let nu = table.centre_cm[i];
            let radiation = radiation_term(nu, self.t);
            o += (self_coeff * (exponent * ln_ratio).exp() * e + foreign_coeff * others)
                * scale
                * radiation;
        }
        for (pair, rates) in PAIRS.iter().zip(&self.pairs) {
            if let Some((column, scale)) = *rates
                && let Some(row) = pair.rows.get(i).copied().flatten()
            {
                o += pair.coefficient(row, column) * scale;
            }
        }
        if let Some((ln_t, scale)) = self.co2_continuum {
            let coefficient = OPACITY.co2_continuum[i];
            o += co2_continuum_per_molecule(coefficient, table.centre_cm[i], self.t, ln_t) * scale;
        }
        if let Some(haze) = self.haze {
            o += super::super::haze::infrared_share(table.centre_cm[i]) * haze;
        }
        if let Some(ice) = self.ice {
            o += super::super::haze::ice_share(table.centre_cm[i]) * ice;
        }
        o
    }
}

/// The logarithmic mean of two opacities, [`super::log_mean`], which the
/// column's sum past the longwave table reads too.
pub(crate) use super::log_mean;
