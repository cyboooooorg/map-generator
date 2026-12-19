//! The shortwave: the sunlight a column absorbs, reflects and lets
//! through (ported from `legacy-final`'s `planet/shortwave.rs`).
//!
//! Each band of the star's light crosses the column ([`Levels`], built
//! as [`super::column::Profile::SHORTWAVE`] says) in pieces cut at the
//! cloud tops ([`CLOUD_TOP_SHARE`] of the surface pressure): the lines of
//! CO2, water, methane, O2 and ozone ([`LINE_GASES`]), the water and CO2
//! continua and the O2 pairs absorb from 0.6 um to 5 um, ozone's
//! cross-sections take each band's light from 0.2 to 1.1 um (its lines,
//! which HITRAN gives to about 7000 cm-1, 1.4 um, and its cross-sections,
//! from 8983 cm-1, share no bin)
//! ([`super::ozone`]) in every piece, as the column lays the air's ozone
//! out ([`ozone_columns`]), Rayleigh scattering is shared among the
//! pieces by their mass, a methane haze is laid by height in them
//! ([`super::haze`]), and each piece is a two-stream layer (PIFM's
//! closure with the asymmetry factor, [`pifm`]) under diffuse light and
//! the Sun's beam at each of [`HEMISPHERE_BEAMS`]' cosines
//! ([`beam_layer`]), stacked by adding ([`Stack`]). The water clouds at
//! their tops are a pair that passes the beam on at its transmission
//! ([`Stack::over`]). The same layers give the
//! light reflected and absorbed ([`Paths::budget`], folded into stacks)
//! and the fluxes at every interface of the column ([`Paths::fluxes_lit`], by
//! the adding method's recursion), both lit by the sunlit hemisphere's
//! beams ([`HEMISPHERE_BEAMS`]), whose mean is the Bond albedo's set-up
//! (`docs/science/radiative-transfer.md`, "The direct beam", the light at
//! the top; Wiki study 59).
//!
//! Within a band, the g-points of ozone's cross-sections and of each gas
//! with lines overlap at random, as in the longwave column (Lacis & Oinas
//! 1991, *JGR* 96, 9027): each combination of one g-point per gas is a
//! stack of its own, weighted by the product of their weights (ozone's
//! cross-sections alone with Rayleigh in the bands the gases' table does
//! not reach). The g-points of a gas whose whole column is
//! thin (slant depth under [`THIN`]) are merged into one first, which
//! leaves their mean transmission unchanged to the square of their
//! depth; ozone's ([`super::ozone::CROSS_SECTIONS`]) are merged by the
//! same rule.

use rayon::prelude::*;
use std::ops::Range;
use std::sync::LazyLock;

use super::column::{CLOUD_TOP_SHARE, LANES, Levels};
use super::fast_math;
use super::gases::{CH4_MOLAR_MASS, CO2_MOLAR_MASS, H2O_MOLAR_MASS, O2_MOLAR_MASS, O3_MOLAR_MASS};
use super::haze::haze_pieces;
use super::ktable::{
    CH4_SELF_SET, CH4_SET, CO2_SELF_SET, CO2_SET, SW_O2_SET, SW_O3_SET, Table, WATER_FOREIGN_SET,
    WATER_SELF_SET,
};
use super::ozone::{self, CM2_PER_M2, CROSS_SECTIONS, OZONE_LAYER_K};
use super::spectrum::{self, DIFFUSIVITY, Level};
use super::starlight::{BANDS, band_edge_m};

#[cfg(test)]
#[path = "shortwave_tests.rs"]
mod tests;

/// The shortwave table of the lines of [`LINE_GASES`]
/// (`crates/science/data/shortwave.bin`, see [`super::ktable`]), with
/// MT_CKD 4.3's water and CO2 continua and O2's pairs binned on its bins,
/// checked against the star's bands.
pub(crate) static SHORTWAVE: LazyLock<Table> = LazyLock::new(|| {
    let table = Table::parse(include_bytes!("../../data/shortwave.bin"))
        .expect("crates/science/data/shortwave.bin is a shortwave table");
    assert!(
        !table.edges_cm.is_empty(),
        "shortwave.bin is a longwave table"
    );
    assert_eq!(table.water_continuum.len(), table.bins);
    let first = BANDS - table.bins;
    for (j, &edge) in table.edges_cm.iter().enumerate() {
        let lambda_m = band_edge_m(BANDS - j);
        assert!(
            (1e-2 / lambda_m / edge - 1.0).abs() < 1e-9,
            "the shortwave table's bins are not the star's bands"
        );
    }
    assert!(first > 0);
    table
});

/// Calibration: slant optical depth, along [`DIFFUSIVITY`], under which
/// a gas's whole column at a g-point counts as thin: its g-points that
/// thin are merged into one, their weighted mean depth, before the gases
/// are paired (module documentation). A numerical tolerance, not a
/// physical constant, with no source: merging changes their mean
/// transmission by at most half the square of their depth, 5e-3 of their
/// weight, at the diffusivity's slant (a beam at a cosine of 0.069 slants
/// 1/0.069 = 14.4 times the vertical depth, 8.7 times the diffusivity's,
/// so the bound does not hold there); on Earth's air the legacy measured that it moves the Bond
/// albedo by 2e-5 against a tolerance of 1e-2, and cuts the pairs of
/// g-points to stack by a third; measured on this port (under the table's
/// Sun, cloud albedo 0.296), Earth's all-sky Bond albedo is 0.292859
/// without merging and 0.292846 with it (1.3e-5); under PIFM and the hemisphere's
/// four beams, whose lowest cosine (0.069) stretches the slant 14 times
/// the vertical depth,
/// 0.29318 with and without it to five digits (#989, `CLOUD_ALBEDO`
/// 0.325).
pub(crate) const THIN: f64 = 0.1;

/// Definition: the number of gases whose lines the shortwave table holds
/// ([`LINE_GASES`]).
pub(crate) const LINE_GAS_COUNT: usize = 5;

/// A gas of [`LINE_GASES`]: its sets by air and by itself, its molar
/// mass and its partial pressure at a level.
type LineGas = (usize, usize, f64, fn(&Level) -> f64);

/// Definition: the gases whose lines the shortwave table holds, in the
/// order of [`LevelAbsorption::lines`]: CO₂, water, methane, O₂ and
/// ozone, each with its sets broadened by air and by itself (O₂ and
/// ozone have their air set only, given twice, as the longwave's ozone),
/// its molar mass, kg/mol, and its partial pressure at a level, bar
/// (`OPACITY.md`, Shortwave table).
const LINE_GASES: [LineGas; LINE_GAS_COUNT] = [
    (CO2_SET, CO2_SELF_SET, CO2_MOLAR_MASS, |l| l.gases.co2),
    (WATER_FOREIGN_SET, WATER_SELF_SET, H2O_MOLAR_MASS, |l| {
        l.gases.h2o
    }),
    (CH4_SET, CH4_SELF_SET, CH4_MOLAR_MASS, |l| l.gases.ch4),
    (SW_O2_SET, SW_O2_SET, O2_MOLAR_MASS, |l| l.gases.o2),
    (SW_O3_SET, SW_O3_SET, O3_MOLAR_MASS, |l| l.ozone_bar),
];

/// The absorption of one level of the column, per unit `ln p` (vertical
/// optical depths), in the bins `bins` of the table: the lines of each
/// gas of [`LINE_GASES`] at each bin and g-point
/// (`(b − bins.start) * g-points + g`, the table's g-points), and the continua and O₂'s pairs at each
/// bin. The column's sum past the longwave table (`column::beyond`)
/// reads it on its near-infrared bins.
pub(crate) struct LevelAbsorption {
    pub(crate) bins: std::ops::Range<usize>,
    pub(crate) lines: [Vec<f32>; LINE_GAS_COUNT],
    pub(crate) smooth: Vec<f32>,
    by_air: Vec<f32>,
    by_self: Vec<f32>,
    /// The table's g-points per bin.
    g: usize,
}

impl LevelAbsorption {
    /// The absorption of `level` in every bin of `table`.
    fn of(table: &Table, level: &Level) -> Self {
        let mut out = Self::new(0..table.bins, table.g());
        out.fill(table, level);
        out
    }

    /// No absorption in the bins `bins` of a table of `g` g-points per
    /// bin, a buffer for [`Self::fill`].
    pub(crate) fn new(bins: std::ops::Range<usize>, g: usize) -> Self {
        let m = bins.len() * g;
        Self {
            lines: std::array::from_fn(|_| vec![0.0; m]),
            smooth: vec![0.0; bins.len()],
            by_air: vec![0.0; m],
            by_self: vec![0.0; m],
            bins,
            g,
        }
    }

    /// This buffer for the bins `bins` of a table of `g` g-points per
    /// bin, its vectors resized (they keep their capacity, so a buffer
    /// reused on fewer bins allocates nothing).
    pub(crate) fn resize(&mut self, bins: std::ops::Range<usize>, g: usize) {
        let m = bins.len() * g;
        for v in self
            .lines
            .iter_mut()
            .chain([&mut self.by_air, &mut self.by_self])
        {
            v.resize(m, 0.0);
        }
        self.smooth.resize(bins.len(), 0.0);
        self.bins = bins;
        self.g = g;
    }

    /// The absorption of `level` in its bins of `table`, whose g-points
    /// the buffer was sized for.
    pub(crate) fn fill(&mut self, table: &Table, level: &Level) {
        debug_assert_eq!(self.g, table.g());
        for v in &mut self.lines {
            v.fill(0.0);
        }
        self.smooth.fill(0.0);
        let p = level.pressure_bar();
        let t = level.temperature_k;
        if p <= 0.0 || t <= 0.0 || level.gravity_m_s2 <= 0.0 {
            return;
        }
        let points = self.bins.start * self.g..self.bins.end * self.g;
        // Each gas's lines ([`Table::lines`]).
        for (&(by_air_set, by_self_set, molar, bar), out) in LINE_GASES.iter().zip(&mut self.lines)
        {
            let partial = bar(level);
            if partial > 0.0 {
                table.lines(
                    level,
                    partial,
                    molar,
                    (by_air_set, by_self_set),
                    points.clone(),
                    &mut self.by_air,
                    &mut self.by_self,
                    out,
                );
            }
        }
        let o2_pairs = spectrum::o2_pair_factors(level);
        for (smooth, b) in self.smooth.iter_mut().zip(self.bins.clone()) {
            *smooth = (water_continuum(table, b, level)
                + co2_continuum(table, b, level)
                + co2_pairs(table, b, level)
                + o2_pairs_depth(table, b, level, o2_pairs)) as f32;
        }
    }
}

/// Optical depth per `ln p` of MT_CKD 4.3's water continuum in bin `b`
/// at `level`: the longwave's ([`spectrum::water_continuum_depth`]) with
/// the bin's binned coefficients at its centre.
fn water_continuum(table: &Table, b: usize, level: &Level) -> f64 {
    spectrum::water_continuum_depth(table.water_continuum[b], centre_cm(table, b), level)
}

/// Optical depth per `ln p` of MT_CKD 4.3's CO2 continuum in bin `b` at
/// `level`: the longwave's ([`spectrum::co2_continuum_depth`]) with the
/// bin's binned coefficient at its centre; `contnm.f90` gives it to
/// 10 000 cm-1.
fn co2_continuum(table: &Table, b: usize, level: &Level) -> f64 {
    spectrum::co2_continuum_depth(
        table.co2_continuum[b],
        table.co2_continuum_t_eff_k,
        centre_cm(table, b),
        level,
    )
}

/// Centre of bin `b` of `table`, cm-1.
fn centre_cm(table: &Table, b: usize) -> f64 {
    0.5 * (table.edges_cm[b] + table.edges_cm[b + 1])
}

/// Optical depth per `ln p` of CO2-CO2 collision-induced absorption in
/// bin `b` at `level`: the mean over the bin of the longwave's
/// ([`spectrum::co2_pairs`], binned from HITRAN's `CO2-CO2_2024.cia`,
/// Karman et al. 2019, *Icarus* 328, 160,
/// doi:10.1016/j.icarus.2019.02.034), taken every
/// [`spectrum::CIA_CELL_CM`] across it. It grows as the CO2 density
/// squared and is not broadened. Inside the shortwave table's range
/// the file lists CO2-CO2 bands at 2510-3250 cm-1 (3.1-4.0 um) and
/// 3995-4500 cm-1 (the 2.3 um band); it holds none at 1.73 um (5800
/// cm-1) or 1.18 um, so they are left out.
fn co2_pairs(table: &Table, b: usize, level: &Level) -> f64 {
    if level.gases.co2 <= 0.0 {
        return 0.0;
    }
    let (lo, hi) = (table.edges_cm[b], table.edges_cm[b + 1]);
    if lo >= spectrum::CO2_CIA_TOP_CM {
        return 0.0;
    }
    let cell = spectrum::CIA_CELL_CM;
    let n = ((hi - lo) / cell).ceil().max(1.0) as usize;
    let step = (hi - lo) / n as f64;
    (0..n)
        .map(|i| spectrum::co2_pairs(lo + (i as f64 + 0.5) * step, level))
        .sum::<f64>()
        / n as f64
}

/// Optical depth per `ln p` of O₂–O₂ and O₂–N₂ collision-induced
/// absorption in bin `b` at `level`, given the two pairs' factors
/// ([`spectrum::o2_pair_factors`]): the bin's mean coefficients of the
/// shortwave table (HITRAN's `O2-O2_2024.cia` and `O2-N2_2024.cia`,
/// `OPACITY.md`, Shortwave table) at the level's temperature times each
/// factor. Only in the bins past [`spectrum::SPECTRUM_TOP_CM`]: below it
/// the longwave column takes the same files' pairs from `pairs-cia.tsv`
/// ([`spectrum::PAIRS`]), and the shortwave none, as before the pairs
/// were binned (the bin that straddles 5000 cm⁻¹ holds none).
fn o2_pairs_depth(table: &Table, b: usize, level: &Level, (o2_o2, o2_n2): (f64, f64)) -> f64 {
    if table.edges_cm[b] < spectrum::SPECTRUM_TOP_CM || o2_o2 + o2_n2 <= 0.0 {
        return 0.0;
    }
    let t = level.temperature_k;
    table.pair(0, b, t) * o2_o2 + table.pair(1, b, t) * o2_n2
}

/// Source: ECMWF's ecRad, `calc_two_stream_gammas_sw`
/// (`radiation_two_stream.F90`, read 2026-12-06), which writes the PIFM
/// closure of Zdunkowski et al. 1980 (*Contrib. Atmos. Phys.* 53, 147, as
/// cited there; the article itself was not opened):
/// `γ₁ = 2 − ω (1.25 + 0.75 g)`. The share of `ω` that `γ₁` loses at
/// `g` = 0 (Rayleigh's phase function).
const PIFM_GAMMA1_SCATTERING: f64 = 1.25;

/// Source: ecRad, `calc_two_stream_gammas_sw` (as
/// [`PIFM_GAMMA1_SCATTERING`]): `γ₂ = ω (0.75 − 0.75 g)`, the share of
/// `ω` that `γ₂` takes at `g` = 0.
const PIFM_GAMMA2: f64 = 0.75;

/// Source: ecRad, `calc_two_stream_gammas_sw` (as
/// [`PIFM_GAMMA1_SCATTERING`]): its `factor = 0.75 g`, by which the
/// asymmetry factor `g` enters `γ₁ = 2 − ω (1.25 + factor)`,
/// `γ₂ = ω (0.75 − factor)` and `γ₃ = 0.5 − μ₀ factor`.
const PIFM_ASYMMETRY: f64 = 0.75;

/// The two-stream coefficients `(γ₁, γ₂)` of a layer of single scattering
/// albedo `omega` and asymmetry factor `g`, PIFM's
/// ([`PIFM_GAMMA1_SCATTERING`], [`PIFM_GAMMA2`], [`PIFM_ASYMMETRY`]):
/// `γ₁ = 2 − ω (1.25 + 0.75 g)`, `γ₂ = ω (0.75 − 0.75 g)`; under
/// Rayleigh's phase function (`g` = 0) `γ₁ = 2 − 1.25 ω`, `γ₂ = 0.75 ω`,
/// the same bits. `γ₁ − γ₂ = 2 (1 − ω)` whatever `g`. A layer that only absorbs takes diffuse light at the
/// slant 2, the exact mean of isotropic light through a thin layer
/// (`2 E₃(τ) ≈ 1 − 2τ`). The shortwave took the hemispheric coefficients
/// at the longwave's diffusivity 1.66 until issues #989 and #727: Wiki
/// study 59 measured PIFM under the hemisphere's beams nearest an exact
/// column among five published closures
/// (`docs/science/radiative-transfer.md`, "The shortwave half", why PIFM
/// under the beams).
fn pifm(omega: f64, g: f64) -> (f64, f64) {
    let factor = PIFM_ASYMMETRY * g;
    (
        2.0 - omega * (PIFM_GAMMA1_SCATTERING + factor),
        omega * (PIFM_GAMMA2 - factor),
    )
}

/// Reflectance and transmission of a homogeneous layer of absorption
/// optical depth `absorption` and scattering optical depth `scattering`
/// (vertical) of asymmetry factor `g` (0 for Rayleigh's, the haze's
/// delta-scaled one mixed in, [`super::haze`]), under diffuse light: the two-stream solution
/// of Meador & Weaver 1980 (*J. Atmos. Sci.* 37, 630,
/// doi:10.1175/1520-0469(1980)037<0630:TSATRT>2.0.CO;2, eqs. 18, 25 and
/// 26, quoted from the ECMWF ecRad code that implements them; the article
/// itself was not opened), `R = γ₂ sinh(λτ) / (λ cosh(λτ) + γ₁ sinh(λτ))`,
/// `T = λ / (λ cosh(λτ) + γ₁ sinh(λτ))`, `λ = √(γ₁² − γ₂²)`, with PIFM's
/// coefficients ([`pifm`]), `ω` the single scattering albedo. A pure
/// absorber transmits `e^{−2τ}`, and a pure scatterer reflects
/// `0.75 τ / (1 + 0.75 τ)` (see `docs/science/radiative-transfer.md`,
/// "The shortwave half"). Since `γ₁ − γ₂ = 2 (1 − ω)`,
/// `λ² = 2 (1 − ω)(γ₁ + γ₂)`, taken from the absorption so as not to lose
/// it to rounding when the scattering dominates.
pub(crate) fn layer(absorption: f64, scattering: f64, g: f64) -> (f64, f64) {
    let tau = absorption.max(0.0) + scattering.max(0.0);
    if tau <= 0.0 {
        return (0.0, 1.0);
    }
    let omega = scattering.max(0.0) / tau;
    let (g1, g2) = pifm(omega, g);
    let lambda = (2.0 * (absorption.max(0.0) / tau) * (g1 + g2)).sqrt();
    let x = lambda * tau;
    // cosh and sinh / λ, both times 2 e^{−x}, so that a thick layer does
    // not overflow.
    let e = (-x).exp();
    let cosh = 0.5 * (1.0 + e * e);
    // Definition: under x = 1e-8, `e^{-x} sinh x / lambda` is `tau` within a relative
    // x (1e-8), and a pure scatterer (lambda = 0) divides nothing by zero.
    let sinh_over = if x < 1e-8 {
        tau
    } else if x < 1e-2 {
        // Definition: below it `1 - e^{-2x}` loses digits: `expm1`.
        -(-2.0 * x).exp_m1() / (2.0 * lambda)
    } else {
        (1.0 - e * e) / (2.0 * lambda)
    };
    let denominator = cosh + g1 * sinh_over;
    (g2 * sinh_over / denominator, e / denominator)
}

/// [`layer`] in single precision with [`fast_math::exp`], for the many
/// layers of the shortwave paths (within 1e-6 of it).
#[inline]
pub(crate) fn layer_fast(absorption: f32, scattering: f32, g: f32) -> (f32, f32) {
    let tau = absorption.max(0.0) + scattering.max(0.0);
    if tau <= 0.0 {
        return (0.0, 1.0);
    }
    let omega = scattering.max(0.0) / tau;
    let factor = PIFM_ASYMMETRY as f32 * g;
    let (g1, g2) = (
        2.0 - omega * (PIFM_GAMMA1_SCATTERING as f32 + factor),
        omega * (PIFM_GAMMA2 as f32 - factor),
    );
    let lambda = (2.0 * (absorption.max(0.0) / tau) * (g1 + g2)).sqrt();
    let x = lambda * tau;
    let e = fast_math::exp(-x);
    let cosh = 0.5 * (1.0 + e * e);
    // `1 − e^{−2x}` loses its digits for a thin layer: its series there.
    // Definition: the cut x = 1e-2 is that of `layer`.
    let sinh_over = if x < 1e-2 {
        tau * (1.0 - x * (1.0 - x * (2.0 / 3.0)))
    } else {
        (1.0 - e * e) / (2.0 * lambda)
    };
    let denominator = cosh + g1 * sinh_over;
    (g2 * sinh_over / denominator, e / denominator)
}

/// Source: Cronin 2014 (*J. Atmos. Sci.* 71, 2994,
/// doi:10.1175/JAS-D-13-0392.1, insolation-weighted cosine of the
/// zenith angle): the single `μ₀` of a global-mean column, with the beam
/// set so that its flux times `μ₀` is `S₀/4`, much closer than the
/// daytime-weighted 1/2 to the angle that gives the planet's mean
/// absorbed light (0.550 to 0.686 in his Table 1;
/// `docs/science/radiative-transfer.md`, "The direct beam", the angle).
/// It sets the tests' beam ([`Paths::through_beam`]); the albedo and the
/// heating are lit by [`HEMISPHERE_BEAMS`].
#[cfg(test)]
pub(crate) const INSOLATION_WEIGHTED_COS: f64 = 2.0 / 3.0;

/// Definition: the four-point Gauss-Legendre rule on `[0, 1]` for the
/// sunlit hemisphere's mean, `2 ∫₀¹ μ F(μ) dμ ≈ Σ wᵢ F(μᵢ)`: each pair is
/// a cosine `μᵢ = (1 ± xᵢ)/2` and its weight `wᵢ = μᵢ aᵢ`, from the roots
/// `xᵢ = ±√(3/7 ∓ (2/7)√(6/5))` of the Legendre polynomial `P₄` and their
/// weights `aᵢ = (18 ± √30)/36` (Abramowitz & Stegun 1964, § 25.4.29).
/// The weights sum to 1. It held the heating's shape of 24 midpoint
/// cosines within 0.22 % on every reference column, and Earth's
/// equilibrium within 0.06 K (Wiki study 56, issue #954); it lights the
/// albedo and the heating since issues #989 and #727 (Wiki study 59;
/// `docs/science/radiative-transfer.md`, "The direct beam", the light at
/// the top).
pub(crate) const HEMISPHERE_BEAMS: [(f64, f64); 4] = [
    (0.069_431_844_202_973_71, 0.024_152_203_412_833_244),
    (0.330_009_478_207_571_87, 0.215_214_082_271_785),
    (0.669_990_521_792_428_1, 0.436_931_072_590_761_14),
    (0.930_568_155_797_026_3, 0.323_702_641_724_620_6),
];

/// Source: ECMWF's ecRad, `calc_two_stream_gammas_sw`
/// (`radiation_two_stream.F90`), which writes the PIFM closure of
/// Zdunkowski et al. 1980 (*Contrib. Atmos. Phys.* 53, 147, as cited
/// there; the article itself was not opened): `γ₃ = 1/2 − ¾ g μ₀`, the
/// share of the scattered beam sent upward in Meador & Weaver 1980's
/// equations, which is `1/2` for a phase function symmetric forward and
/// backward (`g` = 0, Rayleigh's): such a function scatters as much light
/// into each hemisphere, whatever the beam's angle. A forward-peaked
/// one (`g` > 0) sends less up ([`PIFM_ASYMMETRY`]).
const RAYLEIGH_GAMMA3: f64 = 0.5;

/// Source: ECMWF's ecRad, `calc_reflectance_transmittance_sw`
/// (`radiation_two_stream.F90`): the floor of `k² = γ₁² − γ₂²`, so that
/// a layer that only scatters (`k` = 0, where the beam's fractions are
/// 0/0) is solved with `k` = 1e-6.
const K_SQUARED_FLOOR: f64 = 1e-12;

/// Source: ecRad, `calc_reflectance_transmittance_sw`: `μ₀` is moved
/// when `|1 − kμ₀|` is within this many machine epsilons (of an `f64`).
const SINGULAR_EPSILONS: f64 = 1000.0;

/// Source: ecRad, `calc_reflectance_transmittance_sw`: `μ₀` is then
/// multiplied by one minus this many machine epsilons (of the working
/// precision).
const SHIFT_EPSILONS: f64 = 10.0;

/// A homogeneous layer under diffuse light and under the Sun's beam:
/// its diffuse reflectance and transmission (those of [`layer`]), and,
/// per unit of the beam's flux on a horizontal plane at its top, the
/// beam it reflects into the upward diffuse stream, lets through
/// unscattered, and scatters into the downward diffuse stream at its
/// base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Beam {
    pub(crate) ref_diff: f64,
    pub(crate) trans_diff: f64,
    pub(crate) ref_dir: f64,
    pub(crate) trans_dir_dir: f64,
    pub(crate) trans_dir_diff: f64,
}

/// [`layer`] under a beam at cosine of zenith angle `mu0` too (see
/// [`Beam`]): the direct solution of Meador & Weaver 1980 (*J. Atmos.
/// Sci.* 37, 630, doi:10.1175/1520-0469(1980)037<0630:TSATRT>2.0.CO;2,
/// eqs. 14 to 18, quoted from `calc_reflectance_transmittance_sw` of
/// ECMWF's ecRad, which writes them multiplied through by `e^{−kτ}`
/// against overflow and per unit of flux on a plane facing the Sun,
/// i.e. times `μ₀`, divided out here; the article itself was not
/// opened), with `γ₁`, `γ₂` those of [`layer`] (PIFM's, [`pifm`]),
/// `γ₃ = 1/2 − ¾ g μ₀` ([`RAYLEIGH_GAMMA3`], [`PIFM_ASYMMETRY`]; 1/2 at
/// Rayleigh's `g` = 0), `γ₄ = 1 − γ₃`,
/// `α₁ = γ₁γ₄ + γ₂γ₃`, `α₂ = γ₁γ₃ + γ₂γ₄`, `k = √(γ₁² − γ₂²)`,
/// `E = e^{−kτ}`, `E₀ = e^{−τ/μ₀}`:
///
/// - `R_dir = ω [(1 − kμ₀)(α₂ + kγ₃) − (1 + kμ₀)(α₂ − kγ₃)E²
///   − 2kE(γ₃ − α₂μ₀)E₀] / ((1 − k²μ₀²)[k + γ₁ + (k − γ₁)E²])`,
/// - `T_dir,diff = ω [2kE(γ₄ + α₁μ₀) − E₀((1 + kμ₀)(α₁ + kγ₄)
///   − (1 − kμ₀)(α₁ − kγ₄)E²)] / (same)`,
/// - `T_dir,dir = E₀`.
///
/// As ecRad does, `k²` is floored at [`K_SQUARED_FLOOR`], `μ₀` is moved
/// off the 0/0 at `kμ₀ = 1` ([`SINGULAR_EPSILONS`], [`SHIFT_EPSILONS`]),
/// and `R_dir` is clipped to `[0, 1]`, `T_dir,diff` to `[0, 1 − R_dir]`
/// (`docs/science/radiative-transfer.md`, "The direct beam"). There the
/// layer is the one of a `μ₀` a few machine epsilons off, not the exact
/// limit: continuous across it, but not exact at it.
pub(crate) fn beam_layer(absorption: f64, scattering: f64, g: f64, mu0: f64) -> Beam {
    let (ref_diff, trans_diff) = layer(absorption, scattering, g);
    let (ref_dir, trans_dir_dir, trans_dir_diff) = direct(absorption, scattering, g, mu0);
    Beam {
        ref_diff,
        trans_diff,
        ref_dir,
        trans_dir_dir,
        trans_dir_diff,
    }
}

/// [`beam_layer`] with its diffuse pair `diffuse` from [`layer_fast`]
/// (made once per path, shared by the hemisphere's beams), for the many
/// layers of the shortwave paths (within 1e-5 of it). The beam's
/// fractions stay in double precision ([`direct`]): their numerators
/// and denominators are differences of nearly equal terms when the layer
/// barely absorbs (`k` → 0) or `kμ₀` is near 1, which single precision
/// loses (ecRad's own comment says the routine is not secure in it).
#[inline]
pub(crate) fn beam_layer_fast(
    absorption: f32,
    scattering: f32,
    g: f32,
    (ref_diff, trans_diff): (f32, f32),
    mu0: f32,
) -> Beam {
    let (ref_dir, trans_dir_dir, trans_dir_diff) = direct(
        f64::from(absorption),
        f64::from(scattering),
        f64::from(g),
        f64::from(mu0),
    );
    Beam {
        ref_diff: f64::from(ref_diff),
        trans_diff: f64::from(trans_diff),
        ref_dir,
        trans_dir_dir,
        trans_dir_diff,
    }
}

/// The beam's fractions of [`beam_layer`]: `(R_dir, T_dir,dir,
/// T_dir,diff)`, per unit of the beam's flux on a horizontal plane.
fn direct(absorption: f64, scattering: f64, g: f64, mu0: f64) -> (f64, f64, f64) {
    let (absorption, scattering) = (absorption.max(0.0), scattering.max(0.0));
    let tau = absorption + scattering;
    if tau <= 0.0 {
        return (0.0, 1.0, 0.0);
    }
    let omega = scattering / tau;
    let (g1, g2) = pifm(omega, g);
    let g3 = RAYLEIGH_GAMMA3 - mu0 * (PIFM_ASYMMETRY * g);
    let g4 = 1.0 - g3;
    let alpha1 = g1 * g4 + g2 * g3;
    let alpha2 = g1 * g3 + g2 * g4;
    // k² = γ₁² − γ₂² = 2 (1 − ω)(γ₁ + γ₂), from the absorption as in `layer`.
    let k = (2.0 * (absorption / tau) * (g1 + g2))
        .max(K_SQUARED_FLOOR)
        .sqrt();
    let mut mu0 = mu0;
    if (1.0 - k * mu0).abs() < SINGULAR_EPSILONS * f64::EPSILON {
        mu0 *= 1.0 - SHIFT_EPSILONS * f64::EPSILON;
    }
    let e0 = (-(tau / mu0).max(0.0)).exp();
    let e = (-k * tau).exp();
    let e2 = e * e;
    let k_mu0 = k * mu0;
    let k_2_e = 2.0 * k * e;
    // ecRad's factor without its μ₀: per unit of flux on a horizontal
    // plane rather than on a plane facing the Sun.
    let factor = omega / ((1.0 - k_mu0 * k_mu0) * (k + g1 + (k - g1) * e2));
    let ref_dir = factor
        * ((1.0 - k_mu0) * (alpha2 + k * g3)
            - (1.0 + k_mu0) * (alpha2 - k * g3) * e2
            - k_2_e * (g3 - alpha2 * mu0) * e0);
    let trans_dir_diff = factor
        * (k_2_e * (g4 + alpha1 * mu0)
            - e0 * ((1.0 + k_mu0) * (alpha1 + k * g4) - (1.0 - k_mu0) * (alpha1 - k * g4) * e2));
    let ref_dir = ref_dir.clamp(0.0, 1.0);
    (ref_dir, e0, trans_dir_diff.clamp(0.0, 1.0 - ref_dir))
}

/// The layers above the ground, from the top down, stacked: their
/// reflectance to the diffuse light from above (`down`) and from below
/// (`up`), their diffuse transmission (`through`, the same both ways),
/// and, per unit of the Sun's beam on a horizontal plane at their top,
/// the beam they send back up as diffuse light at their top
/// (`ref_dir`), let through unscattered (`trans_dir_dir`) and send down
/// as diffuse light at their base (`trans_dir_diff`), the light
/// reflected back and forth between the layers counted (the adding
/// method, `docs/science/radiative-transfer.md`, "The direct beam").
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stack {
    pub(crate) down: f64,
    pub(crate) up: f64,
    pub(crate) through: f64,
    pub(crate) ref_dir: f64,
    pub(crate) trans_dir_dir: f64,
    pub(crate) trans_dir_diff: f64,
}

/// `1 / (1 − a b)`, the light reflected back and forth between a
/// reflectance `a` above and `b` below. Where both are 1 there is no
/// light to bounce: a stack that reflects all the light lets none
/// through, and every term the bounce multiplies holds that
/// transmission, so the bounce is 0 there rather than infinite (which
/// would give NaN).
fn bounce(a: f64, b: f64) -> f64 {
    let gap = 1.0 - a * b;
    if gap > 0.0 { 1.0 / gap } else { 0.0 }
}

impl Stack {
    /// Definition: nothing, a stack that reflects nothing and lets all
    /// the light through, the beam unscattered.
    pub(crate) const EMPTY: Stack = Stack {
        down: 0.0,
        up: 0.0,
        through: 1.0,
        ref_dir: 0.0,
        trans_dir_dir: 1.0,
        trans_dir_diff: 0.0,
    };

    /// The stack with the homogeneous layer `layer` under it, the beam
    /// carried through ([`beam_layer`]).
    pub(crate) fn over_beam(self, layer: Beam) -> Stack {
        self.then(Stack {
            down: layer.ref_diff,
            up: layer.ref_diff,
            through: layer.trans_diff,
            ref_dir: layer.ref_dir,
            trans_dir_dir: layer.trans_dir_dir,
            trans_dir_diff: layer.trans_dir_diff,
        })
    }

    /// The stack with a symmetric layer of reflectance `r` and
    /// transmission `t` under it, a pair that says nothing of angles
    /// (the water clouds): it reflects the beam into the
    /// diffuse stream at `r` and passes it on as a beam at `t`, with no
    /// slant of its own, so that the stack is continuous as the pair
    /// vanishes (`docs/science/radiative-transfer.md`, "The direct beam",
    /// the pairs with no angle).
    pub(crate) fn over(self, r: f64, t: f64) -> Stack {
        self.then(Stack {
            down: r,
            up: r,
            through: t,
            ref_dir: r,
            trans_dir_dir: t,
            trans_dir_diff: 0.0,
        })
    }

    /// The stack with the stack `below` under it (the adding of two
    /// stacks; each transmits the diffuse light the same both ways). The
    /// beam that leaves `self` unscattered meets `below` as a beam; the
    /// diffuse light it makes between them bounces as the diffuse light
    /// does (`adding_ica_sw` of ECMWF's ecRad, after Lacis & Hansen 1974
    /// and Shonk & Hogan 2008, as cited there).
    pub(crate) fn then(self, below: Stack) -> Stack {
        let bounce = bounce(self.up, below.down);
        // The beam's diffuse light between the two stacks, going down
        // and going up.
        let down_between =
            (self.trans_dir_diff + self.up * self.trans_dir_dir * below.ref_dir) * bounce;
        let up_between = self.trans_dir_dir * below.ref_dir + below.down * down_between;
        Stack {
            down: self.down + self.through * self.through * below.down * bounce,
            up: below.up + below.through * below.through * self.up * bounce,
            through: self.through * below.through * bounce,
            ref_dir: self.ref_dir + self.through * up_between,
            trans_dir_dir: self.trans_dir_dir * below.trans_dir_dir,
            trans_dir_diff: self.trans_dir_dir * below.trans_dir_diff
                + below.through * down_between,
        }
    }

    /// Over a ground of albedo `ground`, which reflects the beam and the
    /// diffuse light alike, lit by the beam at its top: the share of the
    /// beam reflected to space, and the share the ground absorbs
    /// ([`Paths::budget`]; the heating under the beam is
    /// [`Paths::fluxes_lit`]'s).
    pub(crate) fn on(self, ground: f64) -> (f64, f64) {
        let bounce = bounce(self.up, ground);
        // The diffuse light coming down onto the ground, then all of it.
        let diffuse = (self.trans_dir_diff + self.up * ground * self.trans_dir_dir) * bounce;
        let at_ground = self.trans_dir_dir + diffuse;
        (
            self.ref_dir + self.through * ground * at_ground,
            (1.0 - ground) * at_ground,
        )
    }
}

/// Where the star's light goes, as shares of it: reflected to space (the
/// Bond albedo of the sky over the ground) and absorbed by the air (its
/// gases and haze); the rest is absorbed by the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Budget {
    pub(crate) albedo: f64,
    pub(crate) air: f64,
}

/// One piece of the column between two of its levels (or a part of one,
/// cut at the cloud tops): its levels from the bottom, the share of the
/// span between them it covers (from `from` to `to`, 0 at the lower
/// level), its span in `ln p`, and the share of the air's mass in it.
#[derive(Clone, Copy, Debug)]
struct Piece {
    lower: usize,
    from: f64,
    to: f64,
    span: f64,
    mass: f64,
}

/// The pieces of `levels` from the top down, the column cut at the cloud
/// tops, and the index of the first piece below the clouds.
fn pieces(levels: &Levels) -> (Vec<Piece>, usize) {
    let n = levels.spans.len();
    let surface = levels.levels[0].pressure_bar();
    let cloud_up = -CLOUD_TOP_SHARE.ln();
    let mut out = Vec::with_capacity(n + 1);
    let mut below_cloud = 0;
    let mut up = 0.0;
    for (i, &span) in levels.spans.iter().enumerate() {
        let cuts: &[(f64, f64)] = if up <= cloud_up && cloud_up < up + span {
            let x = (cloud_up - up) / span;
            &[(0.0, x), (x, 1.0)]
        } else {
            &[(0.0, 1.0)]
        };
        for &(from, to) in cuts {
            let p = |share: f64| surface * (-(up + share * span)).exp();
            // The air above the top weighs into the top piece.
            let top = if i + 1 == n && to == 1.0 { 0.0 } else { p(to) };
            out.push(Piece {
                lower: i,
                from,
                to,
                span: (to - from) * span,
                mass: (p(from) - top) / surface,
            });
            // Definition: a tolerance, in `ln p`, against the rounding of `up + to * span`.
            if up + to * span <= cloud_up + 1e-12 {
                below_cloud = out.len();
            }
        }
        up += span;
    }
    out.reverse();
    let cloud_at = out.len() - below_cloud;
    (out, cloud_at)
}

/// Vertical optical depth of `piece` for a rate per `ln p` of `lower` at
/// its lower level and `upper` at its upper level, taken exponential in
/// `ln p` between them: the tests' double-precision depth, which
/// [`piece_depth_fast`] is held to.
#[cfg(test)]
fn piece_depth(piece: &Piece, lower: f64, upper: f64) -> f64 {
    if lower <= 0.0 || upper <= 0.0 {
        let at = |x: f64| lower + (upper - lower) * x;
        return piece.span * 0.5 * (at(piece.from) + at(piece.to));
    }
    let at = |x: f64| {
        if x == 0.0 {
            lower
        } else if x == 1.0 {
            upper
        } else {
            lower * (upper / lower).powf(x)
        }
    };
    piece.span * spectrum::reference::log_mean(at(piece.from), at(piece.to))
}

/// `piece_depth` (the tests' double-precision depth) in single precision
/// with [`fast_math`]'s `exp` and `ln`, for the many depths of
/// [`Paths::through`].
#[inline]
fn piece_depth_fast(piece: &Piece, lower: f32, upper: f32) -> f64 {
    let span = piece.span as f32;
    if lower <= 0.0 || upper <= 0.0 {
        let at = |x: f32| lower + (upper - lower) * x;
        return f64::from(span * 0.5 * (at(piece.from as f32) + at(piece.to as f32)));
    }
    let ln_ratio = fast_math::ln(upper) - fast_math::ln(lower);
    let at = |x: f64| {
        if x == 0.0 {
            lower
        } else if x == 1.0 {
            upper
        } else {
            lower * fast_math::exp(ln_ratio * x as f32)
        }
    };
    let (a, b) = (at(piece.from), at(piece.to));
    let ln_ab = ln_ratio * (piece.to - piece.from) as f32;
    // Under 1e-4 the exact mean's `b - a` cancels in f32; the arithmetic mean's error is under 1e-9.
    // Definition: the cut on `ln_ab`, from that cancellation against that error.
    let mean = if ln_ab.abs() < 1e-4 {
        0.5 * (a + b)
    } else {
        (b - a) / ln_ab
    };
    f64::from(span * mean)
}

/// What the air alone sets of the light's way: the strength of its
/// methane haze ([`super::veils`], laid by height in its column,
/// [`super::haze`]), its Rayleigh depth at 550 nm and its column
/// ([`super::column::levels`], with its ozone; `None` without air); the
/// ground and the clouds under it are the cover's ([`Paths::budget`]).
pub(crate) struct Air<'a> {
    pub(crate) haze: f64,
    pub(crate) rayleigh_550: f64,
    pub(crate) column: Option<&'a Levels>,
}

/// Ozone's column in each of `pieces` of `levels`, molecules per cm²
/// ([`OzoneColumns`]): the mean of its two levels' ozone per unit `ln p`
/// ([`Level::molecules_per_ln_p`]) times its span. The top piece also
/// holds the rest of the air's column ([`Levels::ozone_cm2`]), the ozone
/// above the top level, as it holds the air's mass above it. Where the
/// air's column is less than the levels lay out (the trapezoid's error,
/// or a column given with the levels), every piece is scaled down by the
/// same share. Either way the pieces hold the whole column.
fn ozone_columns(levels: &Levels, pieces: &[Piece]) -> OzoneColumns {
    let per_ln_p: Vec<f64> = levels
        .levels
        .iter()
        .map(|level| level.molecules_per_ln_p(level.ozone_bar) / CM2_PER_M2)
        .collect();
    let mut out: Vec<f64> = pieces
        .iter()
        .map(|piece| 0.5 * (per_ln_p[piece.lower] + per_ln_p[piece.lower + 1]) * piece.span)
        .collect();
    let laid: f64 = out.iter().sum();
    let whole = levels.ozone_cm2.max(0.0);
    let (above_top, share) = if whole >= laid {
        (whole - laid, 1.0)
    } else {
        (0.0, whole / laid)
    };
    if let Some(top) = out.first_mut() {
        *top += above_top;
    }
    out.iter_mut().for_each(|c| *c *= share);
    let top_per_ln_p = per_ln_p.last().copied().unwrap_or(0.0);
    OzoneColumns {
        pieces: out,
        share,
        above_top_span: if top_per_ln_p > 0.0 {
            above_top / top_per_ln_p
        } else {
            0.0
        },
    }
}

/// The ozone of each piece ([`ozone_columns`]): the column its
/// cross-sections take, and what ozone's lines, integrated between the
/// levels ([`piece_depth_fast`]), need to take the same column.
struct OzoneColumns {
    /// Each piece's ozone, molecules per cm², from the top down.
    pieces: Vec<f64>,
    /// The share of what the levels lay out every piece keeps (1 unless
    /// the air's column is less).
    share: f64,
    /// The ozone above the top level, in spans of `ln p` of the top
    /// level's ozone, which the top piece holds (0 when the top level
    /// holds none).
    above_top_span: f64,
}

impl OzoneColumns {
    /// Ozone's line depths `depths` of the pieces, from the top down, as
    /// the levels lay them, brought to the column the cross-sections
    /// take: each kept at [`Self::share`], and the top piece given the
    /// ozone above the top level at the top level's rate `top_rate` (its
    /// depth per unit `ln p`).
    fn hold(&self, depths: &mut [f64], top_rate: f32) {
        depths.iter_mut().for_each(|d| *d *= self.share);
        if let Some(top) = depths.first_mut() {
            *top += f64::from(top_rate) * self.above_top_span;
        }
    }
}

/// Definition: the index of ozone in [`LINE_GASES`], its last gas.
const OZONE_LINES: usize = LINE_GAS_COUNT - 1;

/// The light's paths through an air ([`Air`]), whatever the ground and
/// the clouds under it: for each band and each pair of g-points, its
/// weight in the light and the stacks of the air above the cloud tops and
/// below them. A given air gives given paths, so that the climate, which
/// asks for the albedo of the same air under covers that change with its
/// temperature, solves the air once ([`Paths::budget`] then costs a few
/// operations per path).
#[derive(Clone, Debug)]
pub(crate) struct Paths {
    paths: Vec<(f64, Stack, Stack)>,
}

/// What [`walk`] hands each path's layers to: each layer as it is made,
/// from the top down (its index, and the index of the first layer under
/// the cloud tops), then the path's weight in the light. The layers come
/// one by one so that a fold into stacks runs alongside their making.
trait Walker {
    fn layer(&mut self, i: usize, layer: Beam, cloud_at: usize);
    fn path(&mut self, weight: f64);
}

/// The layers of each path of `bands` (as [`Paths::through`] takes them)
/// through `air`, from the top down, its haze in them (each piece's
/// [`super::haze::haze_pieces`], mixed with the gases: the absorption
/// and the scattering add, the asymmetry factor is the haze's scattering
/// times its own over the whole scattering), the clouds left out,
/// handed to a walker under each of `beams` (a cosine and a weight, the
/// path's weight times the beam's): a path's depths and its diffuse pair
/// are made once, its beam fractions once per beam. The bands are split
/// into `lanes` runs of neighbours, each walked on rayon's threads by a
/// walker of its own (`walker()`); the walkers come back in band order,
/// for the caller to gather in that order, so that the result does not
/// depend on the thread count. Returns, with them, the pressure at the
/// base of each layer, bar (the surface's, or 0 without a column, under
/// the one layer of an air without levels).
fn walk<W: Walker + Send>(
    air: &Air,
    bands: &[(f64, f64)],
    beams: &[(f64, f64)],
    lanes: usize,
    walker: impl Fn() -> W + Sync,
) -> (Vec<f64>, Vec<W>) {
    let share = bands.len().div_ceil(lanes);
    let in_lanes = |run: &(dyn Fn(Range<usize>, &mut W) + Sync)| -> Vec<W> {
        (0..lanes)
            .into_par_iter()
            .map(|j| {
                let mut w = walker();
                run(
                    (j * share).min(bands.len())..((j + 1) * share).min(bands.len()),
                    &mut w,
                );
                w
            })
            .collect()
    };
    let column = air.column.filter(|c| !c.spans.is_empty());
    let Some(levels) = column else {
        // No air: the Rayleigh layer (none, or a trace) over the clouds,
        // and no ozone, which lies in an air.
        let walkers = in_lanes(&|range, walker| {
            for &(scale, weight) in &bands[range] {
                for &(mu0, w) in beams {
                    walker.layer(0, beam_layer(0.0, air.rayleigh_550 * scale, 0.0, mu0), 1);
                    walker.path(weight * w);
                }
            }
        });
        let surface = air
            .column
            .and_then(|c| c.levels.first())
            .map_or(0.0, Level::pressure_bar);
        return (vec![surface], walkers);
    };
    let table = &*SHORTWAVE;
    let (pieces, cloud_at) = pieces(levels);
    let bases: Vec<f64> = pieces
        .iter()
        .map(|piece| {
            levels.levels[piece.lower].pressure_bar()
                * (-piece.from * levels.spans[piece.lower]).exp()
        })
        .collect();
    let absorption: Vec<LevelAbsorption> = levels
        .levels
        .iter()
        .map(|level| LevelAbsorption::of(table, level))
        .collect();
    let ozone_cm2 = ozone_columns(levels, &pieces);
    // The haze of each band's pieces, none without one.
    let haze = (air.haze > 0.0).then(|| {
        let bounds: Vec<f64> = std::iter::once(0.0).chain(bases.iter().copied()).collect();
        haze_pieces(air.haze, bands, &bounds)
    });
    let first_absorbed = bands.len() - table.bins;
    // Each piece's ozone at its own temperature, under an upper profile:
    // the mean of its two levels' (the top piece, which holds the air
    // above the top level, its lower level's).
    let temperatures: Option<Vec<f64>> = levels.real_temperatures.then(|| {
        let top = levels.levels.len() - 1;
        pieces
            .iter()
            .map(|piece| {
                let lower = levels.levels[piece.lower].temperature_k;
                if piece.lower + 1 == top && piece.to == 1.0 {
                    lower
                } else {
                    0.5 * (lower + levels.levels[piece.lower + 1].temperature_k)
                }
            })
            .collect()
    });
    // The tests' hooks (thread-locals) are read above, on this thread:
    // a lane reads only the tables and the absorption at each level.
    let walkers = in_lanes(&|range, walker| {
        // Ozone's cross-sections, then each gas of `LINE_GASES`.
        let mut gases: Vec<Points> = (0..=LINE_GAS_COUNT)
            .map(|i| Points::new(pieces.len(), if i == 0 { ozone::G } else { table.g() }))
            .collect();
        let mut smooth = vec![0.0; pieces.len()];
        let mut sum = vec![0.0; pieces.len()];
        let mut at = [0usize; LINE_GAS_COUNT + 1];
        // Each piece's absorption, scattering, asymmetry factor and
        // diffuse pair on the path.
        let mut optics = vec![(0.0_f32, 0.0_f32, 0.0_f32, (0.0_f32, 1.0_f32)); pieces.len()];
        let mut emit = |weight: f64, depths: &dyn Fn(usize) -> f64, band: usize| {
            let scale = bands[band].0;
            let hazy = haze
                .as_deref()
                .map(|h| &h[band * pieces.len()..(band + 1) * pieces.len()]);
            for (k, (piece, o)) in pieces.iter().zip(optics.iter_mut()).enumerate() {
                let (mut a, mut s) = (
                    depths(k) as f32,
                    (air.rayleigh_550 * scale * piece.mass) as f32,
                );
                let mut g = 0.0;
                if let Some(&[ha, hs, hg]) = hazy.map(|h| &h[k]) {
                    a += ha;
                    s += hs;
                    if s > 0.0 {
                        g = hg / s;
                    }
                }
                *o = (a, s, g, layer_fast(a, s, g));
            }
            for &(mu0, w) in beams {
                for (k, &(a, s, g, diffuse)) in optics.iter().enumerate() {
                    walker.layer(k, beam_layer_fast(a, s, g, diffuse, mu0 as f32), cloud_at);
                }
                walker.path(weight * w);
            }
        };
        for i in range {
            let weight = bands[i].1;
            // A band without light lights no path.
            if weight == 0.0 {
                continue;
            }
            let (ozone, lines) = gases.split_first_mut().expect("ozone's points");
            ozone.ozone(i, &ozone_cm2.pieces, temperatures.as_deref());
            if i < first_absorbed {
                for (wo, d_o) in ozone.points() {
                    emit(weight * wo, &|k| d_o[k], i);
                }
                continue;
            }
            let bin = bands.len() - 1 - i;
            for (k, piece) in pieces.iter().enumerate() {
                let (lower, upper) = (&absorption[piece.lower], &absorption[piece.lower + 1]);
                smooth[k] = piece_depth_fast(piece, lower.smooth[bin], upper.smooth[bin]);
                for (gas, points) in lines.iter_mut().enumerate() {
                    let (lower, upper) = (&lower.lines[gas], &upper.lines[gas]);
                    let n = table.g();
                    for g in 0..n {
                        let at = bin * n + g;
                        points.depth[g][k] = piece_depth_fast(piece, lower[at], upper[at]);
                    }
                }
            }
            // Ozone's lines take the column its cross-sections take, the
            // ozone above the top level in the top piece.
            let top = &absorption[absorption.len() - 1].lines[OZONE_LINES];
            for (g, depths) in lines[OZONE_LINES].depth.iter_mut().enumerate() {
                ozone_cm2.hold(depths, top[bin * table.g() + g]);
            }
            for points in lines.iter_mut() {
                points.merge(&table.weights);
            }
            // Every combination of the gases' points kept (an odometer over
            // `at`), each a path of the product of their weights.
            at.fill(0);
            loop {
                let mut w = weight;
                sum.copy_from_slice(&smooth);
                for (points, &p) in gases.iter().zip(&at) {
                    let (wp, d) = &points.kept[p];
                    w *= wp;
                    for (s, d) in sum.iter_mut().zip(d) {
                        *s += d;
                    }
                }
                emit(w, &|k| sum[k], i);
                let Some(next) = (0..at.len()).find(|&j| at[j] + 1 < gases[j].count) else {
                    break;
                };
                at[next] += 1;
                at[..next].fill(0);
            }
        }
    });
    (bases, walkers)
}

/// A pair with no angle ([`Stack::over`]) as a layer: it reflects the
/// beam at `r` into the diffuse stream and passes it on as a beam at `t`.
fn pair(r: f64, t: f64) -> Beam {
    Beam {
        ref_diff: r,
        trans_diff: t,
        ref_dir: r,
        trans_dir_dir: t,
        trans_dir_diff: 0.0,
    }
}

/// The shortwave fluxes at each interface of a column, from the ground
/// (index 0) to the top, as shares of the light at the top: the pressure
/// of each interface, bar (0 at the top, whose piece holds the air above
/// the top level), the light going down (the beam and the diffuse light)
/// and the light going up. The net downward flux is `down − up`; the
/// heating of the air between two interfaces is the difference of their
/// net fluxes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fluxes {
    pub(crate) pressure_bar: Vec<f64>,
    pub(crate) down: Vec<f64>,
    pub(crate) up: Vec<f64>,
}

/// One path's fluxes by the adding method with a beam source
/// (`adding_ica_sw` of ECMWF's ecRad, after Lacis & Hansen 1974 and
/// Shonk & Hogan 2008, as cited there; `docs/science/radiative-transfer.md`,
/// "The direct beam", the layers together), its fractions per unit of
/// flux on a horizontal plane (ecRad's `cos_sza` factors dropped).
#[derive(Default)]
struct Adding {
    /// The beam at each interface, from the top down.
    direct: Vec<f64>,
    /// The diffuse albedo of everything below each interface.
    albedo: Vec<f64>,
    /// The upward diffuse flux the beam makes below each interface.
    source: Vec<f64>,
    /// `1 / (1 − R A)` of each layer over what lies below it.
    bounce: Vec<f64>,
}

impl Adding {
    /// `weight` times the fluxes of `layers` (from the top down) over a
    /// ground of albedo `ground` at the interfaces `at` (indices of the
    /// interfaces between the layers, 0 at the top, `layers.len()` at the
    /// ground), into `out`, a pair of the light going down and going up
    /// per interface of `at`.
    fn add(
        &mut self,
        layers: &[Beam],
        ground: f64,
        weight: f64,
        at: &[usize],
        out: &mut [(f64, f64)],
    ) {
        let n = layers.len();
        for v in [
            &mut self.direct,
            &mut self.albedo,
            &mut self.source,
            &mut self.bounce,
        ] {
            v.resize(n + 1, 0.0);
        }
        self.direct[0] = 1.0;
        for (i, layer) in layers.iter().enumerate() {
            self.direct[i + 1] = self.direct[i] * layer.trans_dir_dir;
        }
        self.albedo[n] = ground;
        self.source[n] = ground * self.direct[n];
        for (i, layer) in layers.iter().enumerate().rev() {
            let below = self.albedo[i + 1];
            let b = bounce(layer.ref_diff, below);
            self.bounce[i] = b;
            self.albedo[i] = layer.ref_diff + layer.trans_diff * layer.trans_diff * below * b;
            self.source[i] = layer.ref_dir * self.direct[i]
                + layer.trans_diff
                    * (self.source[i + 1] + below * layer.trans_dir_diff * self.direct[i])
                    * b;
        }
        // The diffuse light going down: none at the top under the beam.
        let mut diffuse = 0.0;
        let mut out = at.iter().zip(out.iter_mut()).peekable();
        for i in 0..=n {
            if i > 0 {
                let layer = &layers[i - 1];
                diffuse = (layer.trans_diff * diffuse
                    + layer.ref_diff * self.source[i]
                    + layer.trans_dir_diff * self.direct[i - 1])
                    * self.bounce[i - 1];
            }
            if let Some((_, (d, u))) = out.next_if(|(k, _)| **k == i) {
                *d = weight * (self.direct[i] + diffuse);
                *u = weight * (self.albedo[i] * diffuse + self.source[i]);
            }
        }
    }
}

/// [`Paths::through`]'s [`Walker`]: each path's layers folded into its
/// stacks above the cloud tops and below them.
struct Folding {
    above: Stack,
    below: Stack,
    paths: Vec<(f64, Stack, Stack)>,
}

impl Walker for Folding {
    #[inline]
    fn layer(&mut self, i: usize, layer: Beam, cloud_at: usize) {
        if i == 0 {
            (self.above, self.below) = (Stack::EMPTY, Stack::EMPTY);
        }
        if i < cloud_at {
            self.above = self.above.over_beam(layer);
        } else {
            self.below = self.below.over_beam(layer);
        }
    }

    fn path(&mut self, weight: f64) {
        self.paths.push((weight, self.above, self.below));
    }
}

/// [`Paths::fluxes_lit`]'s [`Walker`]: each path's column (the layers
/// above the cloud tops, the `cloud`, the layers below them) over
/// a ground of albedo `ground`, its fluxes at the interfaces `at` (the
/// top, then the base of each layer, above the clouds' pair at the cloud
/// tops) times the path's weight, kept in `fluxes` path after path, for
/// [`Paths::fluxes_lit`] to sum in the paths' order.
struct Summing {
    cloud: Beam,
    ground: f64,
    column: Vec<Beam>,
    at: Vec<usize>,
    adding: Adding,
    /// Each path's light going down and going up at each interface of
    /// `at`.
    fluxes: Vec<(f64, f64)>,
    /// Whether the path's last layer lies under the cloud tops.
    under_clouds: bool,
}

impl Walker for Summing {
    #[inline]
    fn layer(&mut self, i: usize, layer: Beam, cloud_at: usize) {
        if i == 0 {
            self.column.clear();
        }
        if i == cloud_at {
            self.column.push(self.cloud);
        }
        self.column.push(layer);
        if self.at.len() < i + 2 {
            // The first path lays out the interfaces: the top, then the
            // base of each layer.
            if i == 0 {
                self.at.push(0);
            }
            self.at.push(i + 1 + usize::from(i >= cloud_at));
        }
        self.under_clouds = i >= cloud_at;
    }

    fn path(&mut self, weight: f64) {
        if !self.under_clouds {
            // All the layers lie above the cloud tops: the clouds lie on
            // the ground.
            self.column.push(self.cloud);
        }
        let from = self.fluxes.len();
        self.fluxes.resize(from + self.at.len(), (0.0, 0.0));
        self.adding.add(
            &self.column,
            self.ground,
            weight,
            &self.at,
            &mut self.fluxes[from..],
        );
    }
}

impl Paths {
    /// The paths of `bands` (each band's `(550 nm / lambda)^4` and its
    /// share of the light, bluest first, as
    /// [`super::starlight::StarBands`] holds them) through `air`, lit by
    /// the sunlit hemisphere's beams ([`HEMISPHERE_BEAMS`]): each path is
    /// walked under each beam, its weight times the beam's
    /// (`docs/science/radiative-transfer.md`, "The direct beam", the
    /// light at the top).
    pub(crate) fn through(air: &Air, bands: &[(f64, f64)]) -> Paths {
        Paths::lit(air, bands, &HEMISPHERE_BEAMS, LANES)
    }

    /// The paths of `bands` through `air` under the one beam at the
    /// cosine `mu0`: the light the air absorbs at each RFMIP site's own
    /// zenith angle (`rfmip_tests.rs`), and the tests' closures.
    #[cfg(test)]
    pub(crate) fn through_beam(air: &Air, mu0: f64, bands: &[(f64, f64)]) -> Paths {
        Paths::lit(air, bands, &[(mu0, 1.0)], LANES)
    }

    /// The paths of `bands` through `air` under `beams`, pairs of a cosine
    /// and a weight summing to 1, walked in `lanes` lanes ([`walk`]) and
    /// laid end to end in band order.
    fn lit(air: &Air, bands: &[(f64, f64)], beams: &[(f64, f64)], lanes: usize) -> Paths {
        let share = bands.len().div_ceil(lanes);
        let (_, lanes) = walk(air, bands, beams, lanes, || Folding {
            above: Stack::EMPTY,
            below: Stack::EMPTY,
            paths: Vec::with_capacity(share * 4 * beams.len()),
        });
        let mut paths = Vec::with_capacity(lanes.iter().map(|lane| lane.paths.len()).sum());
        for lane in lanes {
            paths.extend(lane.paths);
        }
        Paths { paths }
    }

    /// [`Paths::fluxes_lit`] under the one beam at the cosine `mu0`: the
    /// light reflected at the top and the light the air absorbs (the net
    /// flux at the top less that at the ground) are the budget of
    /// [`Paths::through_beam`]'s paths (the tests' closures, and RFMIP's
    /// sites at their own angles).
    #[cfg(test)]
    pub(crate) fn fluxes(
        air: &Air,
        mu0: f64,
        bands: &[(f64, f64)],
        ground: f64,
        cloud: f64,
    ) -> Fluxes {
        Self::fluxes_lit(air, bands, &[(mu0, 1.0)], ground, cloud)
    }

    /// The [`Fluxes`] of `bands` through `air` over a ground of albedo
    /// `ground`, with the water clouds' layer of reflectance `cloud` at
    /// the cloud tops, lit by `beams` (a cosine and a weight each, the
    /// weights summing to 1) and weighted, in one walk of the paths: the
    /// interfaces are the top and the base of each piece of the column
    /// ([`Levels`], cut at the cloud tops), or, with no air, the top and
    /// the ground. At the cloud
    /// tops, the fluxes are those above the clouds' layer, which absorbs
    /// nothing, so that the net flux is the same under it. Under
    /// [`HEMISPHERE_BEAMS`] they close on [`Paths::budget`].
    pub(crate) fn fluxes_lit(
        air: &Air,
        bands: &[(f64, f64)],
        beams: &[(f64, f64)],
        ground: f64,
        cloud: f64,
    ) -> Fluxes {
        Self::fluxes_in_lanes(air, bands, beams, ground, cloud, LANES)
    }

    /// [`Paths::fluxes_lit`] walked in `lanes` lanes ([`walk`]): each
    /// lane keeps its paths' fluxes, summed here path after path in band
    /// order, as one walk sums them.
    fn fluxes_in_lanes(
        air: &Air,
        bands: &[(f64, f64)],
        beams: &[(f64, f64)],
        ground: f64,
        cloud: f64,
        lanes: usize,
    ) -> Fluxes {
        let cloud = cloud.clamp(0.0, 1.0);
        let (bases, lanes) = walk(air, bands, beams, lanes, || Summing {
            cloud: pair(cloud, 1.0 - cloud),
            ground,
            column: Vec::new(),
            at: Vec::new(),
            adding: Adding::default(),
            fluxes: Vec::new(),
            under_clouds: false,
        });
        // Every path has the same interfaces, laid out by each lane's first.
        let interfaces = lanes.iter().map(|l| l.at.len()).max().unwrap_or(0);
        let (mut down, mut up) = (vec![0.0; interfaces], vec![0.0; interfaces]);
        for lane in lanes.iter().filter(|l| !l.at.is_empty()) {
            debug_assert_eq!(lane.at.len(), interfaces);
            for path in lane.fluxes.chunks_exact(interfaces) {
                for (k, &(d, u)) in path.iter().enumerate() {
                    down[k] += d;
                    up[k] += u;
                }
            }
        }
        let mut pressure_bar = Vec::with_capacity(bases.len() + 1);
        pressure_bar.push(0.0);
        pressure_bar.extend(bases);
        down.resize(pressure_bar.len(), 0.0);
        up.resize(pressure_bar.len(), 0.0);
        for v in [&mut pressure_bar, &mut down, &mut up] {
            v.reverse();
        }
        Fluxes {
            pressure_bar,
            down,
            up,
        }
    }

    /// The [`Budget`] of these paths over a ground of albedo `ground`,
    /// with the water clouds' layer of reflectance `cloud` at the cloud
    /// tops, lit by the beams the paths were walked under: the sunlit
    /// hemisphere's ([`Paths::through`]), whose mean is the Bond albedo's
    /// diffuse light from every direction (an exact column gives the same
    /// albedo under both within 1e-4, Wiki study 59; a single beam at
    /// `INSOLATION_WEIGHTED_COS` (2/3) falls 0.0075 low on Earth's clear sky,
    /// study 34, issue #727). The heating at each level is lit the same
    /// way ([`Paths::fluxes_lit`], all four in one walk);
    /// `docs/science/radiative-transfer.md`, "The direct beam", the light
    /// at the top.
    pub(crate) fn budget(&self, ground: f64, cloud: f64) -> Budget {
        let cloud = cloud.clamp(0.0, 1.0);
        let mut out = Budget {
            albedo: 0.0,
            air: 0.0,
        };
        for (weight, above, below) in &self.paths {
            let stack = above.over(cloud, 1.0 - cloud).then(*below);
            let (a, ground) = stack.on(ground);
            out.albedo += weight * a;
            out.air += weight * (1.0 - a - ground);
        }
        out
    }
}

/// A gas's g-points in one band (the shortwave table's, or ozone's
/// cross-sections'): each one's vertical depth in each piece of the
/// column, and, once merged ([`Points::merge`]), the points kept with
/// their weights.
struct Points {
    /// Depth of each g-point in each piece.
    depth: Vec<Vec<f64>>,
    /// The points kept: their weights and depths per piece (the first
    /// `count` of them; the rest are buffers).
    kept: Vec<(f64, Vec<f64>)>,
    count: usize,
}

impl Points {
    /// Buffers for `g` g-points over `pieces` pieces.
    fn new(pieces: usize, g: usize) -> Self {
        Self {
            depth: (0..g).map(|_| vec![0.0; pieces]).collect(),
            kept: (0..=g).map(|_| (0.0, vec![0.0; pieces])).collect(),
            count: 0,
        }
    }

    /// Keeps each g-point whose whole column is thicker than [`THIN`]
    /// along the slant, and merges the others into one, of their total
    /// weight and their weighted mean depth in each piece.
    fn merge(&mut self, weights: &[f64]) {
        debug_assert_eq!(weights.len(), self.depth.len());
        self.count = 0;
        let mut thin_weight = 0.0;
        let thin_at = weights.len();
        self.kept[thin_at].1.iter_mut().for_each(|d| *d = 0.0);
        for (g, &w) in weights.iter().enumerate() {
            let column: f64 = self.depth[g].iter().sum();
            if DIFFUSIVITY * column > THIN {
                let (kw, kd) = &mut self.kept[self.count];
                *kw = w;
                kd.copy_from_slice(&self.depth[g]);
                self.count += 1;
            } else {
                thin_weight += w;
                for (t, d) in self.kept[thin_at].1.iter_mut().zip(&self.depth[g]) {
                    *t += w * d;
                }
            }
        }
        if thin_weight > 0.0 {
            self.kept[thin_at]
                .1
                .iter_mut()
                .for_each(|d| *d /= thin_weight);
            self.kept[thin_at].0 = thin_weight;
            self.kept.swap(self.count, thin_at);
            self.count += 1;
        }
    }

    /// Ozone's points in band `band` (bluest first) of pieces holding
    /// `columns` molecules per cm² of it: each g-point of
    /// [`CROSS_SECTIONS`] its cross-section times each piece's column,
    /// merged with the table's weights as a gas's are ([`Points::merge`]).
    /// The cross-section is that at [`OZONE_LAYER_K`] in every piece, or,
    /// given the pieces' `temperatures` (K), each piece's own
    /// ([`CrossSections::sigma`]). One point of no depth in a band where
    /// it absorbs nothing, or without ozone.
    fn ozone(&mut self, band: usize, columns: &[f64], temperatures: Option<&[f64]>) {
        let table = &*CROSS_SECTIONS;
        let sigma = table.at(OZONE_LAYER_K).get(band);
        match sigma {
            Some(sigma) if sigma.iter().any(|s| *s > 0.0) && columns.iter().any(|c| *c > 0.0) => {
                match temperatures {
                    None => {
                        for (depth, s) in self.depth.iter_mut().zip(sigma) {
                            for (d, c) in depth.iter_mut().zip(columns) {
                                *d = s * c;
                            }
                        }
                    }
                    Some(temperatures) => {
                        for (k, (c, t)) in columns.iter().zip(temperatures).enumerate() {
                            let s = table.sigma(band, *t).unwrap_or([0.0; ozone::G]);
                            for (depth, s) in self.depth.iter_mut().zip(s) {
                                depth[k] = s * c;
                            }
                        }
                    }
                }
                self.merge(&table.weights);
            }
            _ => {
                self.kept[0].0 = 1.0;
                self.kept[0].1.iter_mut().for_each(|d| *d = 0.0);
                self.count = 1;
            }
        }
    }

    /// The points kept, each with its weight and depths.
    fn points(&self) -> impl Iterator<Item = (f64, &[f64])> {
        self.kept[..self.count]
            .iter()
            .map(|(w, d)| (*w, d.as_slice()))
    }
}
