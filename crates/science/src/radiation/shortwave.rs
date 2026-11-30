//! The shortwave: the sunlight a column absorbs, reflects and lets
//! through (ported from `legacy-final`'s `planet/shortwave.rs`).
//!
//! Each band of the star's light crosses the column ([`Levels`], built
//! as [`super::column::Profile::SHORTWAVE`] says) in pieces cut at the
//! cloud tops ([`CLOUD_TOP_SHARE`] of the surface pressure): CO2's and
//! water's lines and continua absorb from 0.7 um to 5 um, Rayleigh
//! scattering is shared among the pieces by their mass, and each piece is
//! a two-stream layer under diffuse light and the Sun's beam at
//! [`Air::mu0`] ([`beam_layer`]), stacked by adding ([`Stack`]). Above
//! them all, the air's ozone ([`Air::ozone`]) is a pure absorber whose
//! cross-sections take each band's light from 0.2 to 1.1 um
//! ([`super::ozone`]); the haze on top and the water clouds at their
//! tops are diffuse pairs that turn the beam diffuse ([`Stack::over`]).
//!
//! Within a band, CO2's and water's g-points overlap at random, as in
//! the longwave column (Lacis & Oinas 1991, *JGR* 96, 9027): each pair
//! of g-points is a stack of its own, weighted by the product of their
//! weights. The g-points of a gas whose whole column is thin (slant
//! depth under [`THIN`]) are merged into one first, which leaves their
//! mean transmission unchanged to the square of their depth. Ozone's
//! g-points ([`super::ozone::CROSS_SECTIONS`], merged by the same rule)
//! overlap the gases' at random too: each pair's stack under each of
//! ozone's.

use std::sync::LazyLock;

use super::column::{CLOUD_TOP_SHARE, Levels};
use super::fast_math;
use super::gases::{CO2_MOLAR_MASS, H2O_MOLAR_MASS};
use super::ktable::{CO2_SELF_SET, CO2_SET, G, Table, WATER_FOREIGN_SET, WATER_SELF_SET};
use super::ozone::{CROSS_SECTIONS, OZONE_LAYER_K};
use super::spectrum::{self, DIFFUSIVITY, Level};
use super::starlight::{BANDS, band_edge_m};

#[cfg(test)]
#[path = "shortwave_tests.rs"]
mod tests;

/// The shortwave table of CO2's and water's lines
/// (`crates/science/data/shortwave.bin`, see [`super::ktable`]), with
/// MT_CKD 4.3's water and CO2 continua binned on its bins, checked
/// against the star's bands.
pub(crate) static SHORTWAVE: LazyLock<Table> = LazyLock::new(|| {
    let table = Table::parse(include_bytes!("../../data/shortwave.bin"))
        .expect("crates/science/data/shortwave.bin is a shortwave table of 8 g-points");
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
/// weight; on Earth's air the legacy measured that it moves the Bond
/// albedo by 2e-5 against a tolerance of 1e-2, and cuts the pairs of
/// g-points to stack by a third; measured on this port (under the table's
/// Sun, cloud albedo 0.296), Earth's all-sky Bond albedo is 0.292859
/// without merging and 0.292846 with it (1.3e-5).
const THIN: f64 = 0.1;

/// The absorption of one level of the column, per unit `ln p` (vertical
/// optical depths), in the bins `bins` of the table: each gas's lines at
/// each bin and g-point (`(b − bins.start) * G + g`), and the continua at
/// each bin. The column's sum past the longwave table
/// (`column::beyond`) reads it on its near-infrared bins.
pub(crate) struct LevelAbsorption {
    pub(crate) bins: std::ops::Range<usize>,
    pub(crate) co2: Vec<f32>,
    pub(crate) water: Vec<f32>,
    pub(crate) smooth: Vec<f32>,
    by_air: Vec<f32>,
    by_self: Vec<f32>,
}

impl LevelAbsorption {
    /// The absorption of `level` in every bin of `table`.
    fn of(table: &Table, level: &Level) -> Self {
        let mut out = Self::new(0..table.bins);
        out.fill(table, level);
        out
    }

    /// No absorption in the bins `bins`, a buffer for [`Self::fill`].
    pub(crate) fn new(bins: std::ops::Range<usize>) -> Self {
        let m = bins.len() * G;
        Self {
            co2: vec![0.0; m],
            water: vec![0.0; m],
            smooth: vec![0.0; bins.len()],
            by_air: vec![0.0; m],
            by_self: vec![0.0; m],
            bins,
        }
    }

    /// This buffer for the bins `bins`, its vectors resized (they keep
    /// their capacity, so a buffer reused on fewer bins allocates
    /// nothing).
    pub(crate) fn resize(&mut self, bins: std::ops::Range<usize>) {
        let m = bins.len() * G;
        for v in [
            &mut self.co2,
            &mut self.water,
            &mut self.by_air,
            &mut self.by_self,
        ] {
            v.resize(m, 0.0);
        }
        self.smooth.resize(bins.len(), 0.0);
        self.bins = bins;
    }

    /// The absorption of `level` in its bins of `table`.
    pub(crate) fn fill(&mut self, table: &Table, level: &Level) {
        self.co2.fill(0.0);
        self.water.fill(0.0);
        self.smooth.fill(0.0);
        let p = level.pressure_bar();
        let t = level.temperature_k;
        if p <= 0.0 || t <= 0.0 || level.gravity_m_s2 <= 0.0 {
            return;
        }
        let points = self.bins.start * G..self.bins.end * G;
        let (by_air, by_self) = (&mut self.by_air, &mut self.by_self);
        // Each gas's lines ([`Table::lines`]).
        let mut gas = |partial: f64, molar: f64, sets: (usize, usize), out: &mut [f32]| {
            if partial > 0.0 {
                table.lines(
                    level,
                    partial,
                    molar,
                    sets,
                    points.clone(),
                    by_air,
                    by_self,
                    out,
                );
            }
        };
        let g = level.gases;
        gas(
            g.co2,
            CO2_MOLAR_MASS,
            (CO2_SET, CO2_SELF_SET),
            &mut self.co2,
        );
        gas(
            g.h2o,
            H2O_MOLAR_MASS,
            (WATER_FOREIGN_SET, WATER_SELF_SET),
            &mut self.water,
        );
        for (smooth, b) in self.smooth.iter_mut().zip(self.bins.clone()) {
            *smooth = (water_continuum(table, b, level)
                + co2_continuum(table, b, level)
                + co2_pairs(table, b, level)) as f32;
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

/// Reflectance and transmission of a homogeneous layer of absorption
/// optical depth `absorption` and Rayleigh scattering optical depth
/// `scattering` (vertical), under diffuse light: the two-stream solution
/// of Meador & Weaver 1980 (*J. Atmos. Sci.* 37, 630,
/// doi:10.1175/1520-0469(1980)037<0630:TSATRT>2.0.CO;2, eqs. 18, 25 and
/// 26, quoted from the ECMWF ecRad code that implements them; the article
/// itself was not opened), `R = γ₂ sinh(λτ) / (λ cosh(λτ) + γ₁ sinh(λτ))`,
/// `T = λ / (λ cosh(λτ) + γ₁ sinh(λτ))`, `λ = √(γ₁² − γ₂²)`, with the
/// hemispheric-mean coefficients of Toon et al. 1989 (*JGR* 94, 16287,
/// doi:10.1029/JD094iD13p16287, Table 1; checked through Heng et al.
/// 2014, arXiv:1405.0026, eq. 67, and ecRad; the table itself not read) at the column's
/// diffusivity `D` = 1.66 in place of their 2: `γ₁ = D (1 − ω/2)`,
/// `γ₂ = D ω/2`, `ω` the single scattering albedo; Rayleigh's phase
/// function scatters half of the light back (`g` = 0). The same `D` as
/// the longwave column's ([`DIFFUSIVITY`], Elsasser's): a pure absorber
/// transmits `e^{−Dτ}`, and a pure scatterer reflects
/// `(D/2) τ / (1 + (D/2) τ)` (see `docs/science/radiative-transfer.md`,
/// "The shortwave half").
pub(crate) fn layer(absorption: f64, scattering: f64) -> (f64, f64) {
    let tau = absorption.max(0.0) + scattering.max(0.0);
    if tau <= 0.0 {
        return (0.0, 1.0);
    }
    let d = DIFFUSIVITY;
    let omega = scattering.max(0.0) / tau;
    let (g1, g2) = (d * (1.0 - 0.5 * omega), d * 0.5 * omega);
    // λ = D √(1 − ω), from the absorption so as not to lose it to
    // rounding when the scattering dominates.
    let lambda = d * (absorption.max(0.0) / tau).sqrt();
    let x = lambda * tau;
    // cosh and sinh / λ, both times 2 e^{−x}, so that a thick layer does
    // not overflow.
    let e = (-x).exp();
    let cosh = 0.5 * (1.0 + e * e);
    let sinh_over = if x < 1e-8 {
        tau
    } else if x < 1e-2 {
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
pub(crate) fn layer_fast(absorption: f32, scattering: f32) -> (f32, f32) {
    let tau = absorption.max(0.0) + scattering.max(0.0);
    if tau <= 0.0 {
        return (0.0, 1.0);
    }
    let d = DIFFUSIVITY as f32;
    let omega = scattering.max(0.0) / tau;
    let (g1, g2) = (d * (1.0 - 0.5 * omega), d * 0.5 * omega);
    let lambda = d * (absorption.max(0.0) / tau).sqrt();
    let x = lambda * tau;
    let e = fast_math::exp(-x);
    let cosh = 0.5 * (1.0 + e * e);
    // `1 − e^{−2x}` loses its digits for a thin layer: its series there.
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
/// zenith angle): the single `μ₀` of a global-mean column least biased
/// in the light it absorbs, with the beam set so that its flux times
/// `μ₀` is `S₀/4` (`docs/science/radiative-transfer.md`, "The direct
/// beam", the angle).
pub(crate) const INSOLATION_WEIGHTED_COS: f64 = 2.0 / 3.0;

/// Source: Meador & Weaver 1980 (*J. Atmos. Sci.* 37, 630), `γ₃`, the
/// share of the scattered beam sent upward, for a symmetric phase
/// function (`g` = 0, Rayleigh's): `1/2` in every closure, Eddington's
/// `(2 − 3gμ₀)/4` and PIFM's `1/2 − ¾gμ₀` alike (as
/// `calc_two_stream_gammas_sw` of ECMWF's ecRad writes them).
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
/// opened), with `γ₁`, `γ₂` those of [`layer`] (`D` = [`DIFFUSIVITY`]),
/// `γ₃` = 1/2 (Rayleigh, [`RAYLEIGH_GAMMA3`]), `γ₄ = 1 − γ₃`,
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
/// (`docs/science/radiative-transfer.md`, "The direct beam").
pub(crate) fn beam_layer(absorption: f64, scattering: f64, mu0: f64) -> Beam {
    let (ref_diff, trans_diff) = layer(absorption, scattering);
    let (ref_dir, trans_dir_dir, trans_dir_diff) = direct(absorption, scattering, mu0);
    Beam {
        ref_diff,
        trans_diff,
        ref_dir,
        trans_dir_dir,
        trans_dir_diff,
    }
}

/// [`beam_layer`] with its diffuse pair from [`layer_fast`], for the
/// many layers of the shortwave paths (within 1e-5 of it). The beam's
/// fractions stay in double precision ([`direct`]): their numerators
/// and denominators are differences of nearly equal terms when the layer
/// barely absorbs (`k` → 0) or `kμ₀` is near 1, which single precision
/// loses (ecRad's own comment says the routine is not secure in it).
#[inline]
pub(crate) fn beam_layer_fast(absorption: f32, scattering: f32, mu0: f32) -> Beam {
    let (ref_diff, trans_diff) = layer_fast(absorption, scattering);
    let (ref_dir, trans_dir_dir, trans_dir_diff) =
        direct(f64::from(absorption), f64::from(scattering), f64::from(mu0));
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
fn direct(absorption: f64, scattering: f64, mu0: f64) -> (f64, f64, f64) {
    let (absorption, scattering) = (absorption.max(0.0), scattering.max(0.0));
    let tau = absorption + scattering;
    if tau <= 0.0 {
        return (0.0, 1.0, 0.0);
    }
    let d = DIFFUSIVITY;
    let omega = scattering / tau;
    let g1 = d * (1.0 - 0.5 * omega);
    let g2 = d * 0.5 * omega;
    let g3 = RAYLEIGH_GAMMA3;
    let g4 = 1.0 - g3;
    let alpha1 = g1 * g4 + g2 * g3;
    let alpha2 = g1 * g3 + g2 * g4;
    // k² = γ₁² − γ₂² = D² (1 − ω), from the absorption as in `layer`.
    let k = (d * d * absorption / tau).max(K_SQUARED_FLOOR).sqrt();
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
    /// transmission `t` under it, a layer with no beam of its own (the
    /// haze, the water clouds): it treats the beam as diffuse light, so
    /// that the light under it is all diffuse. A pair that reflects
    /// nothing and lets all the light through (`r` = 0, `t` = 1) is no
    /// layer, and leaves the stack, its beam included, as it is.
    pub(crate) fn over(self, r: f64, t: f64) -> Stack {
        if r == 0.0 && t == 1.0 {
            return self;
        }
        self.then(Stack {
            down: r,
            up: r,
            through: t,
            ref_dir: r,
            trans_dir_dir: 0.0,
            trans_dir_diff: t,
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
    /// diffuse light alike: the share of the beam reflected to space, and
    /// the share the ground absorbs.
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
    let mean = if ln_ab.abs() < 1e-4 {
        0.5 * (a + b)
    } else {
        (b - a) / ln_ab
    };
    f64::from(span * mean)
}

/// What the air alone sets of the light's way: its ozone column, its
/// methane haze (its reflectance and transmission), its Rayleigh depth
/// at 550 nm, its column ([`super::column::levels`], `None` without
/// air) and the Sun's angle; the ground and the clouds under it are the cover's
/// ([`Paths::budget`]).
pub(crate) struct Air<'a> {
    /// Ozone's vertical column, molecules per cm²
    /// ([`super::ozone::molecules_per_cm2`]), a pure absorber above the
    /// haze and the column at [`OZONE_LAYER_K`].
    pub(crate) ozone: f64,
    pub(crate) haze: (f64, f64),
    pub(crate) rayleigh_550: f64,
    pub(crate) column: Option<&'a Levels>,
    /// The cosine of the Sun's zenith angle the beam comes down at
    /// ([`INSOLATION_WEIGHTED_COS`] for a global-mean column).
    pub(crate) mu0: f64,
}

/// Ozone's points in one band: the weight of each and the stack of its
/// layer (a pure absorber, which reflects nothing), the g-points of
/// [`CROSS_SECTIONS`] at [`OZONE_LAYER_K`] whose slant depth through the
/// column is under [`THIN`] merged into one, as a gas's are
/// ([`Points::merge`]). One point of no depth without ozone.
struct Ozone {
    points: [(f64, Stack); G + 1],
    count: usize,
}

impl Ozone {
    /// The points of band `band` (bluest first) under a column of
    /// `column` molecules per cm², lit by the beam at `mu0`; `None`
    /// without ozone, or in a band where it absorbs nothing.
    fn of(band: usize, column: f64, mu0: f64) -> Option<Ozone> {
        let table = &*CROSS_SECTIONS;
        let sigma = table.at(OZONE_LAYER_K).get(band)?;
        if column.is_nan() || column <= 0.0 || sigma.iter().all(|s| *s <= 0.0) {
            return None;
        }
        let mut out = Ozone {
            points: [(0.0, Stack::EMPTY); G + 1],
            count: 0,
        };
        let (mut thin_weight, mut thin_depth) = (0.0, 0.0);
        for (s, w) in sigma.iter().zip(&table.weights) {
            let depth = s * column;
            if DIFFUSIVITY * depth > THIN {
                out.points[out.count] = (*w, Self::stack(depth, mu0));
                out.count += 1;
            } else {
                thin_weight += w;
                thin_depth += w * depth;
            }
        }
        if thin_weight > 0.0 {
            out.points[out.count] = (thin_weight, Self::stack(thin_depth / thin_weight, mu0));
            out.count += 1;
        }
        Some(out)
    }

    /// The stack of a pure absorber of vertical depth `depth` under the
    /// beam at `mu0`.
    fn stack(depth: f64, mu0: f64) -> Stack {
        Stack::EMPTY.over_beam(beam_layer(depth, 0.0, mu0))
    }

    /// Pushes onto `paths` the path of weight `weight` through `above`
    /// and `below` under each of these points.
    fn push(&self, paths: &mut Vec<(f64, Stack, Stack)>, weight: f64, above: Stack, below: Stack) {
        for (w, ozone) in &self.points[..self.count] {
            paths.push((weight * w, ozone.then(above), below));
        }
    }
}

/// Pushes the path of weight `weight` through `above` and `below` onto
/// `paths`, under `ozone`'s points when the band has some.
fn push(
    paths: &mut Vec<(f64, Stack, Stack)>,
    ozone: Option<&Ozone>,
    weight: f64,
    above: Stack,
    below: Stack,
) {
    match ozone {
        Some(o) => o.push(paths, weight, above, below),
        None => paths.push((weight, above, below)),
    }
}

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

impl Paths {
    /// The paths of `bands` (each band's `(550 nm / lambda)^4` and its
    /// share of the light, bluest first, as
    /// [`super::starlight::StarBands`] holds them) through `air`.
    pub(crate) fn through(air: &Air, bands: &[(f64, f64)]) -> Paths {
        let (hr, ht) = air.haze;
        let top = Stack::EMPTY.over(hr, ht);
        let column = air.column.filter(|c| !c.spans.is_empty());
        let Some(levels) = column else {
            // No air: the Rayleigh layer (none, or a trace) over the
            // clouds, and no ozone, which lies on top of an air.
            let paths = bands
                .iter()
                .map(|&(scale, weight)| {
                    let rayleigh = beam_layer(0.0, air.rayleigh_550 * scale, air.mu0);
                    (weight, top.over_beam(rayleigh), Stack::EMPTY)
                })
                .collect();
            return Paths { paths };
        };
        let table = &*SHORTWAVE;
        let (pieces, cloud_at) = pieces(levels);
        let absorption: Vec<LevelAbsorption> = levels
            .levels
            .iter()
            .map(|level| LevelAbsorption::of(table, level))
            .collect();
        let first_absorbed = bands.len() - table.bins;
        let mut co2 = Points::new(pieces.len());
        let mut water = Points::new(pieces.len());
        let mut smooth = vec![0.0; pieces.len()];
        let stacks = |depths: &dyn Fn(usize) -> f64, scale: f64| -> (Stack, Stack) {
            let (mut above, mut below) = (top, Stack::EMPTY);
            for (i, piece) in pieces.iter().enumerate() {
                let layer = beam_layer_fast(
                    depths(i) as f32,
                    (air.rayleigh_550 * scale * piece.mass) as f32,
                    air.mu0 as f32,
                );
                if i < cloud_at {
                    above = above.over_beam(layer);
                } else {
                    below = below.over_beam(layer);
                }
            }
            (above, below)
        };
        let mut paths = Vec::with_capacity(bands.len() * 4);
        for (i, &(scale, weight)) in bands.iter().enumerate() {
            let ozone = Ozone::of(i, air.ozone, air.mu0);
            if i < first_absorbed {
                let (above, below) = stacks(&|_| 0.0, scale);
                push(&mut paths, ozone.as_ref(), weight, above, below);
                continue;
            }
            let bin = bands.len() - 1 - i;
            for (k, piece) in pieces.iter().enumerate() {
                let (lower, upper) = (&absorption[piece.lower], &absorption[piece.lower + 1]);
                smooth[k] = piece_depth_fast(piece, lower.smooth[bin], upper.smooth[bin]);
                for g in 0..G {
                    let at = bin * G + g;
                    co2.depth[g][k] = piece_depth_fast(piece, lower.co2[at], upper.co2[at]);
                    water.depth[g][k] = piece_depth_fast(piece, lower.water[at], upper.water[at]);
                }
            }
            co2.merge(&table.weights);
            water.merge(&table.weights);
            for (wc, dc) in co2.points() {
                for (ww, dw) in water.points() {
                    let (above, below) = stacks(&|k| dc[k] + dw[k] + smooth[k], scale);
                    push(&mut paths, ozone.as_ref(), weight * wc * ww, above, below);
                }
            }
        }
        Paths { paths }
    }

    /// The [`Budget`] of these paths over a ground of albedo `ground`,
    /// with the water clouds' layer of reflectance `cloud` at the cloud
    /// tops.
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

/// A gas's g-points in one band: each one's vertical depth in each piece
/// of the column, and, once merged ([`Points::merge`]), the points kept
/// with their weights.
struct Points {
    /// Depth of each g-point in each piece.
    depth: [Vec<f64>; G],
    /// The points kept: their weights and depths per piece (the first
    /// `count` of them; the rest are buffers).
    kept: Vec<(f64, Vec<f64>)>,
    count: usize,
}

impl Points {
    fn new(pieces: usize) -> Self {
        Self {
            depth: std::array::from_fn(|_| vec![0.0; pieces]),
            kept: (0..=G).map(|_| (0.0, vec![0.0; pieces])).collect(),
            count: 0,
        }
    }

    /// Keeps each g-point whose whole column is thicker than [`THIN`]
    /// along the slant, and merges the others into one, of their total
    /// weight and their weighted mean depth in each piece.
    fn merge(&mut self, weights: &[f64; G]) {
        self.count = 0;
        let mut thin_weight = 0.0;
        let thin_at = G;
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

    /// The points kept, each with its weight and depths.
    fn points(&self) -> impl Iterator<Item = (f64, &[f64])> {
        self.kept[..self.count]
            .iter()
            .map(|(w, d)| (*w, d.as_slice()))
    }
}
