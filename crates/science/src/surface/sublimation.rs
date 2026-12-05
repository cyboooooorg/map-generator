//! The sublimation of snow in still air: vapour-laden air is lighter than
//! the dry air, rises off the ice and dry air takes its place (free
//! convection, Schorghofer 2020, Eqs. 18-19 with his buoyancy of Eqs.
//! 29-30).
//!
//! Reference: `docs/science/surface-layers.md`, "Snow that turns to
//! vapour" (study
//! [50 § 2.5](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#25-sublimation-of-the-pack-issue-979)).
//!
//! The far field is dry, the vapour at the ice is saturated over ice
//! (`crate::water::sublimation_pressure`), and nothing else drives the
//! air: no wind, no thermal buoyancy, no diurnal cycle. Without wind and
//! the diurnal cycle the law is low: the few laboratory and field rates
//! are 4 to 6 times higher. The dry far field errs the other way near the
//! frost point: on Mars it overstates the loss by about a fifth at 210 K,
//! and the ice still sublimates near 198 K, where real ice is in balance
//! with the air's vapour (study 50 § 2.5). So it is not a bound either way.
//!
//! A step of the snowpack (`super::snowpack`) has a logistic spread of
//! daily temperatures; its sublimation is the expectation of the flux over
//! its days below 0 °C. For one planet the flux depends on the temperature
//! alone, so [`Sublimation`] tabulates that expectation once over the step
//! means and interpolates.

use super::snowpack::scale;
use crate::constants::{DAY, MOLAR_GAS_CONSTANT, ZERO_CELSIUS};
use crate::radiation::gases::{H2O_MOLAR_MASS, PartialPressures};
use crate::transport::{air_viscosity, vapour_diffusivity};
use crate::units::{Day, Kelvin, KilogramPerSquareMetreSecond, MetrePerSecondSquared, Pascal};
use crate::water::sublimation_pressure;

/// Source: Schorghofer (2020), ApJ 890, 49, § 2.2 and Table 2: the
/// prefactor of the free-convection flux, "in this work we adopt C =
/// 0.14", after Mills (2001).
pub const FREE_CONVECTION: f64 = 0.14;

/// Definition: the share of a step's days left out at each tail of the
/// logistic by the quadrature, 1e-6 (under 3 s of a 30-day step). It
/// bounds the quadrature's range to the mean ± `s ln((1 − 1e-6) / 1e-6)`,
/// about ±22.8 °C: a step warmer than that has no cold day counted, and a
/// step is unbounded only when ice boils inside that range. The cut does
/// not matter in practice: at 610 Pa of Mars's air a Mars-month step
/// (57.2 days) without spread loses about 11.6 mm at 240 K, 24 mm at
/// 245 K and 47 mm at 250 K (computed), and the engine's largest
/// Mars-like mean precipitation, 4.7e-6 kg m⁻² s⁻¹ (issue #979), is about
/// 23 mm a step: the finite loss takes such a pack from about 245 K,
/// before the cut makes it unbounded from about 250 K.
const TAIL: f64 = 1e-6;

/// Definition: the intervals of the composite Simpson rule over the
/// quadrature's range (even); 64 agree with 256 to about 1e-7.
const SIMPSON_INTERVALS: u32 = 64;

/// Definition: the coldest step mean of the table, −150 °C; a colder step
/// sublimates nothing (at 610 Pa of Mars's air the step's expectation at
/// −150 °C is under 1e-14 mm a day).
const TABLE_FLOOR: f64 = -150.0;

/// Definition: the step of the table, 0.5 °C; the interpolation (linear
/// in the logarithm) stays within 1 % of the quadrature (tested).
const TABLE_STEP: f64 = 0.5;

/// The free-convection sublimation of ice at `t` under `p` of `air` on
/// `gravity`, kg m⁻² s⁻¹ (1 kg m⁻² is 1 mm of water): Schorghofer's
/// (2020) Eq. 30 on a flat surface (`cos θ = 1`) into a dry far field
/// (`ρ_∞ = 0`),
///
/// ```text
/// E = C D (ρ_w − ρ_∞) [g / ν² · p_w / (p − p_w) · (1 − M_w / M) cos θ]^⅓ Sc^⅓,
/// ```
///
/// with `Sc = ν / D`, the buoyancy of his Eq. 29, [`buoyancy`], `p_w` the
/// vapour pressure over ice, `ρ_w = p_w M_w / (R T)`, `ν = η / ρ`,
/// `ρ = p M / (R T)`, `M` the dry air's molar mass and `η`, `D` its
/// viscosity and vapour diffusivity (`crate::transport`). It grows
/// without bound as `p_w` nears `p`, and is unbounded at and beyond
/// `p_w ≥ p` (the ice boils; zero pressure included). 0 when the dry air
/// is not heavier than vapour (`Δρ/ρ ≤ 0`), and 0 in an air with no dry
/// gas: an air of vapour alone above `p_w` is supersaturated over the
/// ice, which does not sublimate.
pub fn free_convection_flux(
    t: Kelvin,
    p: Pascal,
    air: &PartialPressures,
    gravity: MetrePerSecondSquared,
) -> KilogramPerSquareMetreSecond {
    let p_w = sublimation_pressure(t).0;
    if p_w >= p.0 || p.0.is_nan() {
        return KilogramPerSquareMetreSecond(f64::INFINITY);
    }
    let (Some(eta), Some(d)) = (air_viscosity(air, t), vapour_diffusivity(air, t, p)) else {
        return KilogramPerSquareMetreSecond(0.0);
    };
    let m = PartialPressures { h2o: 0.0, ..*air }.molar_mass();
    let buoyancy = buoyancy(m, p_w, p.0);
    if buoyancy <= 0.0 {
        return KilogramPerSquareMetreSecond(0.0);
    }
    let rt = MOLAR_GAS_CONSTANT * t.0;
    let nu = eta / (p.0 * m / rt);
    let rho_w = p_w * H2O_MOLAR_MASS / rt;
    KilogramPerSquareMetreSecond(
        FREE_CONVECTION * d * (buoyancy * gravity.0 / (nu * nu)).cbrt() * (nu / d).cbrt() * rho_w,
    )
}

/// The relative density excess of the air at the ice over the dry air,
/// `Δρ/ρ = p_w / (p − p_w) · (1 − M_w / M)` (Schorghofer 2020, Eq. 29),
/// for `p_w < p`: his Eq. 18, `(M − M_w) p_w / (M p − (M − M_w) p_w)`,
/// at small `p_w`, but diverging as `p_w` nears `p`, where evaporative
/// cooling must take any heat ("in the limit p_w → p_0, the sublimation
/// rate must diverge").
fn buoyancy(m: f64, p_w: f64, p: f64) -> f64 {
    p_w / (p - p_w) * (1.0 - H2O_MOLAR_MASS / m)
}

/// The expected sublimation of the steps of one planet: its surface
/// pressure, its air and its gravity, with the expectation of
/// [`free_convection_flux`] over a step's cold days tabulated by step mean.
#[derive(Clone, Debug, PartialEq)]
pub struct Sublimation {
    pressure: Pascal,
    air: PartialPressures,
    gravity: MetrePerSecondSquared,
    /// The expected flux, kg m⁻² s⁻¹, at the step means
    /// `TABLE_FLOOR + i TABLE_STEP`, up to the first mean whose cold days
    /// all fall outside the quadrature's range.
    table: Vec<f64>,
}

impl Sublimation {
    /// The table of a planet of surface pressure `p`, `air` and `gravity`.
    pub fn new(p: Pascal, air: &PartialPressures, gravity: MetrePerSecondSquared) -> Sublimation {
        let mut sublimation = Sublimation {
            pressure: p,
            air: *air,
            gravity,
            table: Vec::new(),
        };
        let top = half_range();
        let nodes = ((top - TABLE_FLOOR) / TABLE_STEP).ceil() as usize + 1;
        sublimation.table = (0..nodes)
            .map(|i| sublimation.cold_flux(TABLE_FLOOR + TABLE_STEP * i as f64))
            .collect();
        sublimation
    }

    /// The expected sublimation over a step of `days` whose mean is
    /// `celsius`, mm of water: `days × 86 400 s × E_cold(celsius)`, with
    /// `E_cold(μ)` the expectation of `E(T) 1(T < 0 °C)` over the logistic
    /// of mean μ and standard deviation `snowpack::SIGMA`. Interpolated in
    /// the table (linearly in its logarithm); unbounded between two
    /// unbounded nodes (a step is unbounded from some mean upwards), from
    /// the quadrature between a bounded and an unbounded one; 0 below the
    /// table's floor and from its top up; unbounded when the ice boils on
    /// the step's warm days.
    pub fn step_mm(&self, celsius: f64, days: Day) -> f64 {
        let top = TABLE_FLOOR + TABLE_STEP * (self.table.len() - 1) as f64;
        if celsius.is_nan() || celsius < TABLE_FLOOR || celsius >= top {
            return 0.0;
        }
        let k = (celsius - TABLE_FLOOR) / TABLE_STEP;
        let i = k.floor() as usize;
        // The rounding of `k` may land on the top node: nothing beyond it.
        let (Some(&a), Some(&b)) = (self.table.get(i), self.table.get(i + 1)) else {
            return 0.0;
        };
        let f = k - i as f64;
        let per_second = if a.is_infinite() && b.is_infinite() {
            f64::INFINITY
        } else if a.is_infinite() || b.is_infinite() {
            self.cold_flux(celsius)
        } else if a > 0.0 && b > 0.0 {
            (a.ln() + f * (b.ln() - a.ln())).exp()
        } else {
            a + f * (b - a)
        };
        // 0 × ∞ would be NaN: an empty step loses nothing.
        if days.0 > 0.0 {
            per_second * days.0 * DAY.0
        } else {
            0.0
        }
    }

    /// The expectation of the flux, kg m⁻² s⁻¹, over the days below 0 °C
    /// of a step of mean `mu`, °C: `∫ E(T) f(T) dT` over `T < 0 °C` with
    /// `f` the logistic density of scale `snowpack::scale()`, by Simpson's
    /// rule over the mean ± [`half_range`] cut at 0 °C. Unbounded when the
    /// flux is anywhere in the range.
    fn cold_flux(&self, mu: f64) -> f64 {
        let s = scale();
        let lo = mu - half_range();
        let hi = (mu + half_range()).min(0.0);
        if mu.is_nan() || lo >= hi {
            return 0.0;
        }
        let h = (hi - lo) / f64::from(SIMPSON_INTERVALS);
        let mut sum = 0.0;
        for i in 0..=SIMPSON_INTERVALS {
            let celsius = lo + h * f64::from(i);
            let flux = free_convection_flux(
                Kelvin(celsius + ZERO_CELSIUS),
                self.pressure,
                &self.air,
                self.gravity,
            )
            .0;
            if flux.is_infinite() {
                return f64::INFINITY;
            }
            let z = (-(celsius - mu) / s).exp();
            let density = z / (s * (1.0 + z) * (1.0 + z));
            let weight = if i == 0 || i == SIMPSON_INTERVALS {
                1.0
            } else if i % 2 == 1 {
                4.0
            } else {
                2.0
            };
            sum += weight * flux * density;
        }
        sum * h / 3.0
    }
}

/// The half-width of the quadrature's range around a step mean, °C:
/// `s ln((1 − TAIL) / TAIL)`, where the logistic leaves [`TAIL`] of the
/// days on each side.
fn half_range() -> f64 {
    scale() * ((1.0 - TAIL) / TAIL).ln()
}

#[cfg(test)]
#[path = "sublimation_tests.rs"]
mod tests;
