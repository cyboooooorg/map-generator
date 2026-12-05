//! The sublimation of snow in still air: vapour-laden air is lighter than
//! the dry air, rises off the ice and dry air takes its place (free
//! convection, Schorghofer 2020, Eqs. 18-19).
//!
//! Reference: `docs/science/surface-layers.md`, "Snow that turns to
//! vapour" (study
//! [50 § 2.5](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#25-sublimation-of-the-pack-issue-979)).
//!
//! The far field is dry, the vapour at the ice is saturated over ice
//! (`crate::water::sublimation_pressure`), and nothing else drives the
//! air: no wind, no thermal buoyancy, no diurnal cycle. The law is a lower
//! bound: the few laboratory and field rates are 4 to 6 times higher.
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
/// (57.2 days) without spread loses about 11.5 mm at 240 K, 23 mm at
/// 245 K and 46 mm at 250 K (computed), and the engine's largest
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
/// (2020) Eq. 19 with the Schmidt number `Sc = ν / D`,
///
/// ```text
/// E = C D (Δρ/ρ g / ν²)^⅓ (ν / D)^⅓ ρ_w,
/// Δρ/ρ = (M − M_w) p_w / (M p − (M − M_w) p_w)   (his Eq. 18),
/// ```
///
/// with `p_w` the vapour pressure over ice, `ρ_w = p_w M_w / (R T)`,
/// `ν = η / ρ`, `ρ = p M / (R T)`, `M` the dry air's molar mass and `η`,
/// `D` its viscosity and vapour diffusivity (`crate::transport`).
/// Unbounded when `p_w ≥ p` (the ice boils) or the air has no dry gas; 0
/// when the dry air is not heavier than vapour (`Δρ/ρ ≤ 0`).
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
    let m = PartialPressures { h2o: 0.0, ..*air }.molar_mass();
    let excess = (m - H2O_MOLAR_MASS) * p_w;
    let buoyancy = excess / (m * p.0 - excess);
    if buoyancy <= 0.0 {
        return KilogramPerSquareMetreSecond(0.0);
    }
    let (Some(eta), Some(d)) = (air_viscosity(air, t), vapour_diffusivity(air, t, p)) else {
        return KilogramPerSquareMetreSecond(f64::INFINITY);
    };
    let rt = MOLAR_GAS_CONSTANT * t.0;
    let nu = eta / (p.0 * m / rt);
    let rho_w = p_w * H2O_MOLAR_MASS / rt;
    KilogramPerSquareMetreSecond(
        FREE_CONVECTION * d * (buoyancy * gravity.0 / (nu * nu)).cbrt() * (nu / d).cbrt() * rho_w,
    )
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
    /// the table (linearly in its logarithm), from the quadrature where a
    /// neighbouring node is unbounded; 0 below the table's floor and above
    /// its top; unbounded when the ice boils on the step's warm days.
    pub fn step_mm(&self, celsius: f64, days: Day) -> f64 {
        if celsius.is_nan() || celsius < TABLE_FLOOR {
            return 0.0;
        }
        let k = (celsius - TABLE_FLOOR) / TABLE_STEP;
        let i = k.floor() as usize;
        let per_second = match (self.table.get(i), self.table.get(i + 1)) {
            (Some(&a), Some(&b)) => {
                let f = k - i as f64;
                if a.is_infinite() || b.is_infinite() {
                    self.cold_flux(celsius)
                } else if a > 0.0 && b > 0.0 {
                    (a.ln() + f * (b.ln() - a.ln())).exp()
                } else {
                    a + f * (b - a)
                }
            }
            _ => 0.0,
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
