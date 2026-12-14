//! Fluvial erosion and deposition: the stream-power law driven by
//! discharge, with the ξ-q deposition term, and the factor that carries
//! Earth's erodibility to another gravity and liquid.
//!
//! Reference: `docs/science/erosion.md` and study
//! [84](https://github.com/cyboooooorg/map-generator/wiki/84-fluvial-erosion-stream-power).
//! The laws know no grid: the world pass solves them over its cells and
//! fits the erodibility per cell size (#635).

/// Source: the discharge exponent m = 0.5 of the unit-stream-power law
/// with channel width `W ∝ Q^0.5` (Whipple & Tucker 1999, JGR 104(B8),
/// 17661, eqs. 6 and 10b with a = 1, b = 1/2, written on discharge),
/// study 84 § 3.
pub const DISCHARGE_EXPONENT: f64 = 0.5;

/// Source: the slope exponent n = a = 1 of the unit-stream-power law
/// (Whipple & Tucker 1999, eq. 10c), FastScape's convention, which keeps
/// the implicit step exact (Braun & Willett 2013). Measured n is 1.3 to
/// 2.3 (Ruetenik et al. 2023) and about 2 (Lague 2014): a departure,
/// study 84 § 12.
pub const SLOPE_EXPONENT: f64 = 1.0;

/// Source: the dimensionless deposition coefficient G = 1.6 of the ξ-q
/// model (Davy & Lague 2009), the median of natural river profiles for
/// n = 1 in Hergarten 2020b (Earth Surf. Dyn. 8, 841, Sect. 6), citing
/// Guerit et al. 2019, whose abstract gives 0 to above 0.4; study 84 § 6.
pub const DEPOSITION: f64 = 1.6;

/// Source: the time a river network takes to respond to a change of
/// uplift, 0.25 to 2.5 Myr (Whipple 2001, Am. J. Sci. 301, 313, a
/// minimum by its own statement), its upper end, in years; study 84 § 8.
/// The world erodes its relief for this long.
pub const RESPONSE_YEARS: f64 = 2.5e6;

/// Source: Earth's land-mean erosion rate, 54 m/Myr, in metres per year:
/// the median of 1149 ¹⁰Be basin rates (Portenga & Bierman 2011, GSA
/// Today 21(8), 4) and the large-river denudation rate (Wittmann et al.
/// 2020, Earth-Sci. Rev. 204, 103147), study 84 § 4.3. The world fits
/// its erodibility so that the earth-like reference world erodes at this
/// mean.
pub const EARTH_RATE: f64 = 54e-6;

/// The detachment rate `E = K Q^m S^n`, in the unit of `erodibility`
/// times discharge to the m ([`DISCHARGE_EXPONENT`], [`SLOPE_EXPONENT`]):
/// `discharge` in m³/s, `slope` the downhill gradient. Zero on a flat or
/// uphill gradient and without discharge.
#[must_use]
pub fn detachment(erodibility: f64, discharge: f64, slope: f64) -> f64 {
    if discharge <= 0.0 || slope <= 0.0 {
        return 0.0;
    }
    erodibility * discharge.powf(DISCHARGE_EXPONENT) * slope.powf(SLOPE_EXPONENT)
}

/// The deposition rate `D = G Qs / A` of the ξ-q model (Davy & Lague
/// 2009, JGR 114, F03007; Hergarten 2020b, Sect. 6), with `A` the
/// drained area weighted by runoff, `Q / p`, as FastScape weights it by
/// precipitation (`StreamPowerLaw.f90`, study 84 § 6): the transport
/// length grows with the water flux, not with the bare area. `sediment`
/// is the volume flux entering a cell (m³ per a time unit), `discharge`
/// its water flux (m³ per a time unit) and `reference_runoff` the runoff
/// at which `A` is the bare area, in m per the same time unit as
/// `discharge` (m³ s⁻¹ with m s⁻¹, as `hydrology.discharge` is per
/// second); times [`DEPOSITION`], in m per the time unit of `sediment`.
/// Under a uniform runoff equal to the reference it is `G Qs / A`. Zero
/// without discharge.
#[must_use]
pub fn deposition(sediment: f64, discharge: f64, reference_runoff: f64) -> f64 {
    if discharge <= 0.0 || sediment <= 0.0 {
        return 0.0;
    }
    DEPOSITION * sediment * reference_runoff / discharge
}

/// The factor `(ρ g)^a / (ρ_w g₀)^a`, a = [`SLOPE_EXPONENT`], by which
/// Earth's erodibility carries to a liquid of density `liquid_density`
/// (kg/m³) under the surface gravity `gravity` (m/s²): the `ρ^a g^a` of
/// Whipple & Tucker 1999, eq. 10a, against liquid water
/// ([`LIQUID_WATER_DENSITY`]) at standard gravity ([`STANDARD_GRAVITY`]).
/// It assumes the bed's erodibility `k_e` and the channels' width
/// coefficient `k_w` unchanged (study 84 § 5).
///
/// [`LIQUID_WATER_DENSITY`]: crate::habitable::LIQUID_WATER_DENSITY
/// [`STANDARD_GRAVITY`]: crate::constants::STANDARD_GRAVITY
#[must_use]
pub fn gravity_factor(liquid_density: f64, gravity: f64) -> f64 {
    let earth = crate::habitable::LIQUID_WATER_DENSITY.0 * crate::constants::STANDARD_GRAVITY.0;
    (liquid_density * gravity / earth).powf(SLOPE_EXPONENT)
}

#[cfg(test)]
#[path = "erosion_tests.rs"]
mod tests;
