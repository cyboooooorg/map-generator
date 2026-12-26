//! Laws of the ice shell of a frozen body over its water layer: the
//! H₂O–NH₃ liquidus and the melting point at the shell's base, the
//! thickness of a conductive shell in a sphere, where the tides heat a
//! thin shell over an ocean, the viscosity of ice by diffusion creep, and
//! the onset and heat flux of stagnant-lid convection.
//!
//! Ported from legacy's `planet::ice_shell` (#537). The melting curves of
//! pure ice are [`crate::water`]'s (IAPWS R14-08(2011)); the solver that
//! puts these laws together on a body is `system::planet::ice_shell`.

use std::sync::OnceLock;

use crate::constants::MOLAR_GAS_CONSTANT;
use crate::units::{
    Fraction, Kelvin, KilogramPerCubicMetre, Metre, MetrePerSecondSquared, Pascal, PascalSecond,
    WattPerSquareMetre,
};
use crate::water::{
    III_V_LIQUID_PRESSURE, TRIPLE_POINT_PRESSURE, TRIPLE_POINT_TEMPERATURE, ice_ih_density,
    melting_temperature,
};

/// Source: the conductivity of water ice times its temperature, W/m:
/// `k = 651 / T` W m⁻¹ K⁻¹ (Petrenko & Whitworth 1999, *Physics of Ice*,
/// Oxford University Press; Klinger 1980 gives 567 / T), the law thermal
/// models of icy satellites' shells use (Hussmann, Sohl & Spohn 2006,
/// doi:10.1016/j.icarus.2006.06.005).
pub const ICE_CONDUCTIVITY_W_M: f64 = 651.0;

/// Calibration: the constant term of the liquidus of [`liquidus`], 273 K,
/// pure water's melting point at low pressure in legacy's quintic, which
/// it attributes to Leliwa-Kopystyński, Maruyama & Nakajima 2002
/// (doi:10.1006/icar.2002.6932) but was not checked against the paper
/// (273 rather than the triple point's 273.16 K). Checked with
/// [`LIQUIDUS_NH3`] against measured points (see there). Salts, which
/// would lower it, are left out.
const LIQUIDUS_PURE_WATER: Kelvin = Kelvin(273.0);

/// Source: ammonia mass fraction of the H₂O–NH₃ eutectic: "the liquidus
/// temperature reaches a minimum at 176.2 K for 32.6% NH3"
/// (Leliwa-Kopystyński, Maruyama & Nakajima 2002,
/// doi:10.1006/icar.2002.6932, as printed by Tjoa et al. 2020, A&A,
/// arXiv:2003.09231): a liquid richer in ammonia than this freezes no
/// colder, so [`liquidus`] holds there.
pub const NH3_EUTECTIC: Fraction = Fraction::new(0.326).unwrap();

/// Calibration: coefficients of the liquidus of [`liquidus`], K per power
/// of the ammonia mass fraction, from the first: legacy's quintic, which
/// it attributes to Leliwa-Kopystyński, Maruyama & Nakajima 2002
/// (doi:10.1006/icar.2002.6932) but was not checked against the paper.
/// It lies within 0.7 K of the liquidus measured by Chua et al. 2023
/// (ACS Earth Space Chem. 7, 1971, doi:10.1021/acsearthspacechem.3c00091,
/// table 1), always slightly low; Chua's mass fractions are read off
/// Croft, Lunine & Kargel 1988's liquidus, so the check is not
/// independent. See `docs/science/planet-interiors.md`.
const LIQUIDUS_NH3: [f64; 5] = [-53.07, -1651.4, 11842.0, -46269.0, 56695.0];

/// Source: thermal expansivity of ice Ih near its melting point, 1/K
/// (Feistel & Wagner 2006, doi:10.1063/1.2183324, about 1.6e-4 at 273 K
/// and 1 bar).
const ICE_EXPANSIVITY: f64 = 1.6e-4;

/// Source: specific heat of ice Ih near its melting point, J/(kg·K)
/// (Feistel & Wagner 2006, doi:10.1063/1.2183324, about 2097 at 273 K and
/// 1 bar).
const ICE_HEAT_CAPACITY: f64 = 2097.0;

/// Source: activation energy of volume diffusion in ice Ih, J/mol, the
/// diffusion creep of [`viscosity`] (Goldsby & Kohlstedt 2001,
/// doi:10.1029/2000JB900336, table 3: 59.4 kJ/mol).
const ICE_ACTIVATION_J_MOL: f64 = 59.4e3;

/// Source: pre-exponential factor of volume diffusion in ice Ih, m²/s
/// (Goldsby & Kohlstedt 2001, doi:10.1029/2000JB900336, table 3).
const ICE_DIFFUSION_M2_S: f64 = 9.10e-4;

/// Source: molar volume of ice Ih, m³/mol (Goldsby & Kohlstedt 2001,
/// doi:10.1029/2000JB900336, table 3).
const ICE_MOLAR_VOLUME_M3: f64 = 1.97e-5;

/// Source: the factor of the viscosity of [`viscosity`], 42:
/// `η = R T d² / (42 V_m D₀,V) exp(Q_V / R T)`, "from eq. (4) of Goldsby &
/// Kohlstedt (2001), neglecting the boundary-diffusion term", with `σ`
/// and `ε̇` scalar invariants and `σ = η ε̇` (Shibley & Goodman 2023,
/// arXiv:2309.16821, eq. 3). Bland, Showman & Tobie 2008
/// (doi:10.1016/j.icarus.2008.07.011, table 3) agree: their
/// `A = 1.2e-10` times `3^((n+1)/2) = 3` is `42 V_m D_v / (R T)` at
/// 250 K. Legacy took 84, `η = σ / (2 ε̇)`.
const VISCOSITY_FACTOR: f64 = 42.0;

/// Source: coefficient of the onset of stagnant-lid convection: a layer
/// whose basal Rayleigh number exceeds `20.9 θ⁴` convects, `θ` its
/// Frank-Kamenetskii parameter (Solomatov 1995, doi:10.1063/1.868624, as
/// printed by Hammond, Barr & Parmentier 2016, arXiv:1606.04840, §2.3,
/// eq. 3).
const ONSET_COEFFICIENT: f64 = 20.9;

/// Source: coefficient of the heat flux of stagnant-lid convection in a
/// Newtonian fluid, 0.53 (Solomatov & Moresi 2000,
/// doi:10.1029/2000JB900197, as printed by Bland, Showman & Tobie 2008,
/// doi:10.1016/j.icarus.2008.07.011, table 3, n = 1: a = 0.53,
/// β = 1/3, γ = 4/3, eqs. 9-11), in [`convective_flux`].
const CONVECTIVE_COEFFICIENT: f64 = 0.53;

/// Source: temperature drop across the rheological sublayer at the base
/// of a stagnant lid, in units of `R T_i² / Q`: "estimates typically give
/// a_rh ≈ 2" (Foley & Bercovici 2014, arXiv:1410.7652, citing Solomatov &
/// Moresi 2000, doi:10.1029/2000JB900197).
const RHEOLOGICAL_DROP: f64 = 2.0;

/// Source: coefficients `a₀₀`, `a₂₀`, `a₄₀` (times e²) of the zonal parts
/// of the eccentricity tide's angular functions `Ψ₀`, `Ψ₂`, `Ψ₄` for a
/// synchronous moon (Beuthe 2013, doi:10.1016/j.icarus.2012.11.020,
/// table 1: 21/5, −33/7, 387/140).
const ECCENTRICITY_TIDE: [f64; 3] = [21.0 / 5.0, -33.0 / 7.0, 387.0 / 140.0];

/// Source: weight of Beuthe's pattern C against pattern A in a thin shell
/// over an ocean (membrane limit, pattern B vanishing): `f_C / f_A = 24 /
/// (16/3) = 9/2` (Beuthe 2013, doi:10.1016/j.icarus.2012.11.020, eqs.
/// 48-49).
const MEMBRANE_C_OVER_A: f64 = 4.5;

/// Density of the shell's ice: ice Ih at its triple point (273.16 K,
/// 611.657 Pa) by [`ice_ih_density`], about 917 kg/m³ (Feistel & Wagner
/// 2006); the shell's compression and cooling are neglected. Computed
/// once.
pub fn ice_density() -> KilogramPerCubicMetre {
    static DENSITY: OnceLock<KilogramPerCubicMetre> = OnceLock::new();
    *DENSITY.get_or_init(|| ice_ih_density(TRIPLE_POINT_TEMPERATURE, TRIPLE_POINT_PRESSURE))
}

/// Temperature at which ice melts into an ocean holding `nh3` of ammonia
/// (kg of NH₃ per kg of liquid): the water-rich branch of the H₂O–NH₃
/// liquidus at low pressure, 273 K plus `Σ aₙ Xⁿ` for `n` from 1 to 5
/// with the coefficients [`LIQUIDUS_NH3`] (Leliwa-Kopystyński, Maruyama &
/// Nakajima 2002, doi:10.1006/icar.2002.6932; the pressure's own lowering
/// of the melting point is left out). It falls from 273 K for pure water
/// through about 259 K at 10 % to about 176.6 K at the eutectic
/// ([`NH3_EUTECTIC`], 176.2 K measured), where the fraction is held.
pub fn liquidus(nh3: Fraction) -> Kelvin {
    let x = nh3.get().min(NH3_EUTECTIC.get());
    let depression = LIQUIDUS_NH3.iter().rev().fold(0.0, |acc, a| (acc + a) * x);
    Kelvin(LIQUIDUS_PURE_WATER.0 + depression)
}

/// Temperature at the base of a shell under pressure `p`, over an ocean
/// holding `nh3` of ammonia: the melting point of ice at the pressure
/// ([`melting_temperature`], held at the ice III–ice V–liquid triple
/// point, [`III_V_LIQUID_PRESSURE`], where the ocean ends on
/// high-pressure ice) lowered by the ammonia as much as at no pressure,
/// `liquidus(0) − liquidus(X)`. Adding the two lowerings is an
/// approximation, no source: Leliwa-Kopystyński et al. 2002
/// (doi:10.1006/icar.2002.6932) measured the water–ammonia liquidus up to
/// 300 MPa (not checked here). Never colder than the eutectic
/// ([`NH3_EUTECTIC`]): no liquid is left below it.
pub fn base_temperature(p: Pascal, nh3: Fraction) -> Kelvin {
    let pure = melting_temperature(Pascal(p.0.min(III_V_LIQUID_PRESSURE.0)));
    let lowering = LIQUIDUS_PURE_WATER.0 - liquidus(nh3).0;
    Kelvin((pure.0 - lowering).max(liquidus(NH3_EUTECTIC).0))
}

/// Thickness of a conductive ice shell at the top of a sphere of
/// `radius`, its base at `base` and its surface at `surface`, carrying out
/// the heat flux `flux` (at the surface). With `k = c / T`
/// ([`ICE_CONDUCTIVITY_W_M`]), Fourier's law in a plane `q = k dT/dz`
/// integrates to `d₀ = c ln(T_b / T_s) / q` (Hussmann et al. 2006,
/// doi:10.1016/j.icarus.2006.06.005); in a sphere,
/// `Q = −4π r² (c / T) dT/dr` integrates to
/// `Q (1/r_b − 1/R) = 4π c ln(T_b / T_s)`, so that the shell is
/// `d = R d₀ / (R + d₀)`: thinner, as its base is smaller than its
/// surface. An Enceladus of 250 km under a plane 40 km gets 34 km; a
/// Europa's radius, at 100 K under 45 mW/m², about 15 km. 0 when the
/// base is no warmer than the surface, `radius` when no heat flows.
pub fn conductive_shell(
    radius: Metre,
    base: Kelvin,
    surface: Kelvin,
    flux: WattPerSquareMetre,
) -> Metre {
    let log = (base.0 / surface.0).ln();
    if log.is_nan() || log <= 0.0 {
        return Metre(0.0);
    }
    let plane = ICE_CONDUCTIVITY_W_M * log / flux.0;
    if !plane.is_finite() || plane < 0.0 {
        return radius;
    }
    Metre(radius.0 * plane / (radius.0 + plane))
}

/// The tidal heat of a thin ice shell over an ocean at the cosine of the
/// colatitude `mu`, averaged over longitude, relative to its mean over
/// the surface: from Beuthe 2013 (doi:10.1016/j.icarus.2012.11.020), the
/// eccentricity tide of a synchronous moon dissipates in a membrane shell
/// as `Ψ_A + 9/2 Ψ_C` ([`MEMBRANE_C_OVER_A`]), `Ψ_A = Ψ₀ + Ψ₂ + Ψ₄` and
/// `Ψ_C = Ψ₀ − Ψ₂ + Ψ₄/6`, whose zonal parts are `a₀₀`, `a₂₀ P₂(μ)` and
/// `a₄₀ P₄(μ)` ([`ECCENTRICITY_TIDE`]). It peaks at the poles, 1.92 times
/// the mean, and is lowest at the equator, 0.72 times: the polar thinning
/// of Ojakangas & Stevenson 1989 (doi:10.1016/0019-1035(89)90052-3) and
/// Čadek et al. 2016 (doi:10.1002/2016GL068634).
pub fn tidal_pattern(mu: f64) -> f64 {
    let [a0, a2, a4] = ECCENTRICITY_TIDE;
    let c = MEMBRANE_C_OVER_A;
    let p2 = (3.0 * mu * mu - 1.0) / 2.0;
    // Definition: the Legendre polynomial P₄(μ) = (35 μ⁴ − 30 μ² + 3) / 8.
    let p4 = (35.0 * mu.powi(4) - 30.0 * mu * mu + 3.0) / 8.0;
    let mean = (1.0 + c) * a0;
    // Source: Beuthe 2013, Ψ_C = Ψ₀ − Ψ₂ + Ψ₄/6.
    ((1.0 - c) * a2 * p2 + (1.0 + c / 6.0) * a4 * p4) / mean + 1.0
}

/// Newtonian viscosity of ice Ih at `t` of grains of size `grain`, by
/// diffusion creep: Goldsby & Kohlstedt 2001 (doi:10.1029/2000JB900336)
/// give the strain rate `ε̇ = 42 V_m σ D_v / (R T d²)`, with the volume
/// diffusion `D_v = D₀ exp(−Q / R T)` ([`ICE_DIFFUSION_M2_S`],
/// [`ICE_ACTIVATION_J_MOL`], [`ICE_MOLAR_VOLUME_M3`]); the viscosity is
/// `σ / ε̇` ([`VISCOSITY_FACTOR`]). Grain-boundary diffusion, which
/// matters only under a millimetre, is left out. About 6·10¹⁷ Pa s at
/// 273 K with 30 mm grains; it goes as the grain size squared.
pub fn viscosity(t: Kelvin, grain: Metre) -> PascalSecond {
    let diffusion = ICE_DIFFUSION_M2_S * (-ICE_ACTIVATION_J_MOL / (MOLAR_GAS_CONSTANT * t.0)).exp();
    PascalSecond(
        MOLAR_GAS_CONSTANT * t.0 * grain.0 * grain.0
            / (VISCOSITY_FACTOR * ICE_MOLAR_VOLUME_M3 * diffusion),
    )
}

/// Thermal diffusivity of ice at `t`, m²/s: its conductivity `651 / T`
/// over its density and specific heat.
fn diffusivity_m2_s(t: Kelvin) -> f64 {
    ICE_CONDUCTIVITY_W_M / t.0 / (ice_density().0 * ICE_HEAT_CAPACITY)
}

/// The rheological temperature scale `R T² / Q` of ice at `base`.
fn rheological_k(base: Kelvin) -> f64 {
    MOLAR_GAS_CONSTANT * base.0 * base.0 / ICE_ACTIVATION_J_MOL
}

/// Temperature at the base of the stagnant lid of a shell convecting over
/// an ocean at `base`: the lid conducts down to `T_i − 2 R T_i² / Q`
/// ([`RHEOLOGICAL_DROP`], Foley & Bercovici 2014, arXiv:1410.7652),
/// `T_i` taken at the base.
pub fn lid_base_temperature(base: Kelvin) -> Kelvin {
    Kelvin(base.0 - RHEOLOGICAL_DROP * rheological_k(base))
}

/// Whether an ice shell `shell` thick, its base at `base` and its surface
/// at `surface`, under `gravity`, its grains of size `grain`, convects:
/// its Rayleigh number with the viscosity at its base,
/// `Ra = ρ g α ΔT D³ / (κ η_b)`, reaches the stagnant-lid onset `20.9 θ⁴`
/// ([`ONSET_COEFFICIENT`]), with `θ = Q ΔT / (R T_b²)` the
/// Frank-Kamenetskii parameter of the viscosity's activation energy
/// (Solomatov 1995, doi:10.1063/1.868624; Barr & McKinnon 2007,
/// doi:10.1029/2006JE002781). With 30 mm grains a Ganymede's shell
/// convects from about 320 km, an Enceladus's never.
pub fn convects(
    shell: Metre,
    base: Kelvin,
    surface: Kelvin,
    gravity: MetrePerSecondSquared,
    grain: Metre,
) -> bool {
    let drop = base.0 - surface.0;
    if !(shell.0 > 0.0 && drop > 0.0) {
        return false;
    }
    let rayleigh = ice_density().0 * gravity.0 * ICE_EXPANSIVITY * drop * shell.0.powi(3)
        / (diffusivity_m2_s(base) * viscosity(base, grain).0);
    let theta = drop / rheological_k(base);
    rayleigh >= ONSET_COEFFICIENT * theta.powi(4)
}

/// Heat flux that a convecting ice shell over an ocean at `base` carries
/// up into its stagnant lid under `gravity`, its grains of size `grain`:
/// `q = 0.53 k (R T² / Q)^(4/3) (ρ g α / (κ η))^(1/3)`
/// ([`CONVECTIVE_COEFFICIENT`]), independent of the shell's thickness
/// (Solomatov & Moresi 2000, doi:10.1029/2000JB900197, for a Newtonian
/// fluid; Barr & McKinnon 2007, doi:10.1029/2006JE002781, for ice
/// shells), with the conductivity, the diffusivity and the viscosity
/// taken at the melting point of the ocean (`base`) rather than at the
/// slightly colder interior of the convecting layer, which overestimates
/// it a little.
pub fn convective_flux(
    base: Kelvin,
    gravity: MetrePerSecondSquared,
    grain: Metre,
) -> WattPerSquareMetre {
    let k = ICE_CONDUCTIVITY_W_M / base.0;
    let buoyancy = ice_density().0 * gravity.0 * ICE_EXPANSIVITY
        / (diffusivity_m2_s(base) * viscosity(base, grain).0);
    WattPerSquareMetre(
        CONVECTIVE_COEFFICIENT * k * rheological_k(base).powf(4.0 / 3.0) * buoyancy.cbrt(),
    )
}

#[cfg(test)]
#[path = "ice_tests.rs"]
mod tests;
