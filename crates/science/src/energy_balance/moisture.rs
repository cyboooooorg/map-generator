//! The zonal water cycle of the seasonal energy balance: the evaporation
//! of every band and season step, and `P − E` as the divergence of the
//! latent part of the engine's own transport.
//!
//! Study 44 of the Wiki (§ 1–4) and the reader's page
//! `docs/science/precipitation.md`, "In the app":
//!
//! - *Evaporation* (§ 1): `L E = η(T̄, p_s) A`, the Penman share `η =
//!   1/(1 + β₀)`, `β₀ = c_p / (α L q*)` (Siler, Roe, Armour & Feldl 2018,
//!   Eqs. 10–13), of the energy available at the surface, `A`, a fixed
//!   share of the band's absorbed sunlight ([`AVAILABLE_SHARE`]). The
//!   global annual `L⟨E⟩` is capped at the surface's light, `(1 − a)
//!   S_sfc` (O'Gorman & Schneider 2008, Eq. 6). Where the bulk formula
//!   of the wind ([`evaporation_limit`]) is lower than `η A / L`, it is
//!   the evaporation (study 51 § 3).
//! - *Transport* (§ 2): the engine's northward flux `F` is split into a
//!   Hadley part `w F` and an eddy part `(1 − w) F` (Siler, Roe & Armour
//!   2018, Eqs. 4–9), the eddies carrying their latent share
//!   `L RH (dq*/dT) / (dh/dT)`, the Hadley branch `L q / (h_T − h)`
//!   against its flux. Siler's diffusivity cancels: the water cycle only
//!   partitions `F`, one code path with the energy balance.
//! - *Seasons* (§ 4): `w = exp(−(x − x₀)²/σ_x²)` and `h_T = 1.06 h(x₀)`
//!   follow the energy-flux equator `x₀`, where `F` turns northward.
//! - *Width* (§ 3): `σ_x = 0.6 sin Φ_w`, `Φ_w` from Guendelman & Kaspi
//!   2019's fit of the descending branch (Eq. 21), anchored at Earth's
//!   30° ([`hadley_edge`]).
//!
//! Departures (study 44 § 8, the page's list): no law `P(T, S, p_s)` is
//! sourced, the Penman share carries the pressure by definition only; `A`
//! keeps Earth's ratio of surface available energy to absorbed sunlight,
//! with no downward longwave and no ocean storage, so a polar night
//! evaporates nothing on Earth (an ice-free polar-night band within the
//! Hadley cell, where the ocean's transport converges, gets `A > 0`); the transport is the engine's dry-diffusive `F`;
//! the ocean's share inside the Hadley cell leaves `A` only (Held 2001),
//! none past it; land evaporates as the
//! sea does; `σ_x` and `h_T` are Earth's, the width law one GCM's fit,
//! clamped, with Earth's width for faster rotators; the ITCZ is the
//! energy-flux equator, which slow rotators break (Faulk et al. 2017);
//! where `P` would be negative it is raised to 0 and the band's `E` with
//! it, past the Penman share of its energy (O5). The limit's (study 51): one Earth-ocean `V` and `ΔT` for
//! every planet, land and ice included; the band-step deficit smaller than
//! the mean one (3.48 against 3.86 g/kg), absorbed by `AVAILABLE_SHARE`;
//! the clamp can raise `E` past the limit. And one of the design
//! (W3b, "Calls settled after the builder check"): the cap acts before
//! that clamp, so the clamp can lift the global rain past the cap again;
//! no source resolves it and it is not iterated.
//!
//! The energy-flux equator (study 44 § 4) is the argmax of `T̄`, so `g_ms
//! = h_T − h > 0` by construction: `T̄` is a polynomial in `x` (the step's
//! Legendre modes), so its global maximum over `[−1, 1]` is the warmest of
//! the poles and of every real root of `∂T̄/∂x`, all found by splitting
//! `[−1, 1]` at the roots of the next derivative and bisecting each
//! monotone piece (to the resolution of `x`), with `T̄` read from the
//! modes there. The module's choice where the study is silent: the north
//! wins a tie. The stability is still checked: should it fail at an edge
//! (unreachable), no cycle is published. Where the temperature at `x₀` is past boiling
//! (`e_s ≥ p_s`, a hot summer band), `h_T` is read at the boiling point of
//! the surface pressure, the limit of `1.06 h(x₀)` as `x₀`'s temperature
//! reaches it; an edge past boiling carries no water and reads no `h`, so
//! every edge that has a value is colder than that point and `g_ms > 0.06
//! h_b` there.

use super::annual::Edge as IceEdge;
use super::diffusion::EARTH_ANGULAR_VELOCITY;
use super::insolation::{MODES, legendre};
use super::seasonal::{
    Profile, SEASON_STEPS, SEAWATER_HEAT_CAPACITY, ZONAL_BANDS, ZONAL_EDGES, ice_intervals,
};
use crate::constants::{DAY, MOLAR_GAS_CONSTANT, PASCALS_PER_BAR, STANDARD_ATMOSPHERE};
use crate::numeric::bisect_bracket;
use crate::radiation::gases::{H2O_MOLAR_MASS, PartialPressures};
use crate::units::{
    Bar, Degree, Fraction, Kelvin, KilogramPerSquareMetreSecond, Pascal, Radian, Second,
    WattPerSquareMetre, Year,
};
use crate::water::{
    Condensate, boiling_temperature, frost_temperature, vapour_latent_j_mol_over,
    vapour_saturation_bar_over,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_6, TAU};

/// Calibration: the share of the absorbed sunlight available at the
/// surface to evaporate, `A / (Q Ĥ a)`, the same for every planet (study
/// 44 § 1, decision 2). Fitted in the model that runs so that Earth's
/// global annual `L⟨E⟩` is 80.0 W m⁻² (Trenberth, Fasullo & Kiehl 2009):
/// Earth's seasonal profile of the energy balance (Earth's law inputs, a
/// circular orbit at 23.44°, the edge at 288 K, the sea at 0.7, 1 atm of
/// `EARTH_DRY_AIR`, the whole light at the surface) through
/// [`water_cycle`], with the ocean's share of the transport
/// ([`ocean_transport`]) taken out of `A` and the bulk limit
/// ([`evaporation_limit`]) applied: the fit gives 0.578222 on the CIPM
/// air of #1229 (0.578693 on legacy's air, kept 0.579), kept to three
/// decimals, 0.578, which gives 79.983 W m⁻² with the limit binding in 204
/// of the 432 band-steps (the study's own 0.510 is on Earth's observed
/// annual profile, without the limit; `docs/science/precipitation.md#calibrations`).
pub const AVAILABLE_SHARE: Fraction = match Fraction::new(0.578) {
    Some(share) => share,
    None => panic!("a share"),
};

/// Source: Siler, Roe & Armour 2018 (*J. Climate* 31, 7481, p. 7482),
/// the model's relative humidity, "fixed at 80%" (distinct from
/// `science::surface::RELATIVE_HUMIDITY`, the cloud model's 0.77).
pub const MOIST_RELATIVE_HUMIDITY: f64 = 0.8;

/// Source: Large & Yeager 2004 (NCAR/TN-460+STR), Eqs. 6a–b, `C_E = 34.6
/// √C_D × 10⁻³` with `C_D = (2.7/U + 0.142 + U/13.09) × 10⁻³`, at `U` =
/// 8 m s⁻¹, the mean ocean wind of Wentz et al. 2007 (*Science* 317,
/// 233; 0.08 m s⁻¹ a decade being 1.0 %): `V = C_E U`, m s⁻¹.
pub const TRANSFER_VELOCITY: f64 = 9.141e-3;

/// Source: ICOADS Release 3 (Freeman et al. 2017, *Int. J. Climatol.*
/// 37, 2211), 1° enhanced monthly summaries 2005–2014, the area-weighted
/// mean of `T_s − T_a` (study 51 § 4, which holds the script).
pub const SURFACE_AIR_DIFFERENCE: Kelvin = Kelvin(0.76);

/// Calibration: Siler, Roe & Armour 2018's `h_T = 1.06 h`, the top of the
/// Hadley cell's moist static energy, which "results in the best agreement
/// with observed moisture transport" (p. 7484; study 44 § 2), taken at the
/// energy-flux equator (§ 4); `docs/science/precipitation.md#calibrations`.
pub const HADLEY_TOP: f64 = 1.06;

/// Calibration: Earth's Hadley edge, 30°, the width law's anchor: with
/// Siler, Roe & Armour's `σ_x = 0.3` it gives `σ_x = 0.6 sin Φ_w` (study
/// 44 § 3; `docs/science/precipitation.md#calibrations`).
pub const EARTH_HADLEY_EDGE: Radian = Radian(FRAC_PI_6);

/// Calibration: the width of the Hadley weight per sine of its edge,
/// Siler, Roe & Armour 2018's chosen `σ_x = 0.3` carried to the 30°
/// anchor, `0.3 / sin 30°`, so `σ_x = 0.6 sin Φ_w` (study 44 § 3, O4;
/// `docs/science/precipitation.md#calibrations`).
pub const WIDTH_PER_SINE: f64 = 0.6;

/// Calibration: the cap of the Hadley edge, the pole: the model's choice
/// where the width law's fit passes 90° (study 44 § 3, O4;
/// `docs/science/precipitation.md#calibrations`).
pub const HADLEY_CAP: Radian = Radian(FRAC_PI_2);

/// Definition: Earth's mean surface pressure in the width law, one
/// standard atmosphere (101 325 Pa, [`STANDARD_ATMOSPHERE`]), the `p_E`
/// study 44 § 3 normalises by ("each ratio against Earth's own values").
/// Guendelman & Kaspi 2019 give `p_s` in units of their Earth-like value,
/// 1 bar (their Table 1 and Fig. 9), 1.3 % lower: that unit sets only
/// the tested range, [`PRESSURE_RANGE`], in bar.
pub const EARTH_SURFACE_PRESSURE: Pascal = STANDARD_ATMOSPHERE;

/// Source: Earth's mean obliquity at J2000, 84 381.406″ = 23.439 279°
/// (IAU 2006 precession, Capitaine et al. 2003), the width law's `ε_E`.
pub const EARTH_OBLIQUITY: Radian = Radian(84_381.406 / 3_600.0 * std::f64::consts::PI / 180.0);

/// Source: Guendelman & Kaspi 2019 (*ApJ* 881, 67), Eq. 21, the
/// exponent of the surface pressure in the descending branch's latitude.
pub const PRESSURE_EXPONENT: f64 = -0.13;

/// Source: Guendelman & Kaspi 2019, Eq. 21, the exponent of the
/// obliquity.
pub const OBLIQUITY_EXPONENT: f64 = 0.14;

/// Source: Guendelman & Kaspi 2019, Eq. 21, the exponent of the rotation
/// rate.
pub const ROTATION_EXPONENT: f64 = -0.44;

/// Source: Guendelman & Kaspi 2019, Eq. 21, the exponent of the orbital
/// period.
pub const YEAR_EXPONENT: f64 = 0.13;

/// Source: Guendelman & Kaspi 2019's tested surface pressures, `p_s` =
/// 1/2 to 30 in units of their Earth-like 1 bar (their parameter list
/// and Table 1): 0.5 to 30 bar, absolute, as [`YEAR_RANGE_DAYS`] is.
pub const PRESSURE_RANGE: (Bar, Bar) = (Bar(0.5), Bar(30.0));

/// Source: Guendelman & Kaspi 2019's tested obliquities, 10° to 90°.
pub const OBLIQUITY_RANGE: (Degree, Degree) = (Degree(10.0), Degree(90.0));

/// Source: Guendelman & Kaspi 2019's tested rotation rates, 1/16 to 1
/// times Earth's.
pub const ROTATION_RANGE: (f64, f64) = (1.0 / 16.0, 1.0);

/// Source: Guendelman & Kaspi 2019's tested orbital periods, 1/8 to 4
/// times their 360-day year: 45 to 1440 days.
pub const YEAR_RANGE_DAYS: (f64, f64) = (45.0, 1_440.0);

/// The descending edge of the Hadley cell ([`hadley_edge`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HadleyEdge {
    /// `Φ_w`, capped at the pole.
    pub latitude: Radian,
    /// Which inputs were clamped: pressure, obliquity, rotation, year.
    pub clamped: [bool; 4],
    /// Whether the 90° cap acted.
    pub capped: bool,
}

/// The latitude of the Hadley cell's descending branch, study 44 § 3:
/// `Φ_w = 30° (p_s/p_E)^−0.13 (ε/ε_E)^0.14 (Ω/Ω_E)^−0.44
/// (P_orb/P_orb,E)^0.13` (Guendelman & Kaspi 2019, Eq. 21, anchored at
/// Earth's 30°), each input first clamped to the fit's tested range, the
/// result capped at 90°. `pressure` is the surface pressure (clamped in
/// bar, then normalised), `obliquity`
/// folded into [0°, 90°] as `zonal_of`'s `annual_tilt` gives it,
/// `rotation` the sidereal rotation period (`Ω = 2π / rotation`) and
/// `year` the orbital period. Earth's own values are the normalisers:
/// [`EARTH_SURFACE_PRESSURE`], [`EARTH_OBLIQUITY`],
/// [`EARTH_ANGULAR_VELOCITY`] and the Julian year.
pub fn hadley_edge(pressure: Bar, obliquity: Radian, rotation: Second, year: Second) -> HadleyEdge {
    let clamp = |value: f64, (low, high): (f64, f64)| (value.clamp(low, high), value);
    let pressure = clamp(pressure.0, (PRESSURE_RANGE.0.0, PRESSURE_RANGE.1.0));
    let tilt = clamp(
        obliquity.0,
        (
            Radian::from(OBLIQUITY_RANGE.0).0,
            Radian::from(OBLIQUITY_RANGE.1).0,
        ),
    );
    let spin = clamp(TAU / rotation.0 / EARTH_ANGULAR_VELOCITY, ROTATION_RANGE);
    let orbit = clamp(year.0 / DAY.0, YEAR_RANGE_DAYS);
    let ratio = Pascal::from(Bar(pressure.0)).0 / EARTH_SURFACE_PRESSURE.0;
    let factor = ratio.powf(PRESSURE_EXPONENT)
        * (tilt.0 / EARTH_OBLIQUITY.0).powf(OBLIQUITY_EXPONENT)
        * spin.0.powf(ROTATION_EXPONENT)
        * (orbit.0 * DAY.0 / Second::from(Year(1.0)).0).powf(YEAR_EXPONENT);
    let latitude = EARTH_HADLEY_EDGE.0 * factor;
    HadleyEdge {
        latitude: Radian(latitude.min(HADLEY_CAP.0)),
        clamped: [pressure, tilt, spin, orbit].map(|(kept, given)| kept != given),
        capped: latitude > HADLEY_CAP.0,
    }
}

/// The saturated state of the surface air at a temperature, where water
/// can stay at the surface (`e_s < p_s`).
#[derive(Clone, Copy, Debug)]
struct Saturation {
    /// `L`, J kg⁻¹, over the condensate stable at the temperature.
    latent: f64,
    /// `L_v`, J kg⁻¹, the latent heat of vaporisation, over the liquid
    /// at any temperature: the one in the moist static energy.
    vaporisation: f64,
    /// `q*`, the saturation specific humidity at the surface pressure.
    q: f64,
    /// `dq*/dT`, K⁻¹.
    dq: f64,
    /// `c_p` of the dry air at the temperature, J kg⁻¹ K⁻¹.
    cp: f64,
    /// `α = L / (R_v T²)`, K⁻¹.
    alpha: f64,
}

impl Saturation {
    /// The state at `t` under `pressure` of the dry `air`; `None` where
    /// `e_s ≥ p_s`. `q* = μ e_s / (p_s − (1 − μ) e_s)`, `μ = M_w / M_air`,
    /// and its derivative `μ p_s α e_s / (p_s − (1 − μ) e_s)²` (with
    /// `de_s/dT = α e_s`, Clausius–Clapeyron); `e_s` and `L` from
    /// `science::water`, `c_p` from the gases' heat capacity at `t` (study
    /// 44 § 1).
    fn at(t: Kelvin, pressure: Pascal, air: &PartialPressures) -> Option<Self> {
        let e = saturation_pressure_below(t, pressure)?;
        Some(Self::with_vapour(t, e, pressure.0, air))
    }

    /// The state at `t` under `p` (Pa) of the dry `air`, the saturation
    /// vapour pressure being `e` (Pa, at most `p`): the formulas of
    /// [`Saturation::at`], whose `q*` is 1 at `e = p`.
    fn with_vapour(t: Kelvin, e: f64, p: f64, air: &PartialPressures) -> Self {
        let condensate = Condensate::at(t.0);
        let molar_latent = vapour_latent_j_mol_over(t.0, condensate);
        // The same law at the same arguments is evaluated once.
        let molar_vaporisation = if condensate == Condensate::Liquid {
            molar_latent
        } else {
            vapour_latent_j_mol_over(t.0, Condensate::Liquid)
        };
        let alpha = molar_latent / (MOLAR_GAS_CONSTANT * t.0 * t.0);
        let dry = PartialPressures { h2o: 0.0, ..*air };
        let (mu, below) = Self::humidity_terms(e, p, &dry);
        Self {
            latent: molar_latent / H2O_MOLAR_MASS,
            vaporisation: molar_vaporisation / H2O_MOLAR_MASS,
            q: mu * e / below,
            dq: mu * p * alpha * e / (below * below),
            cp: dry.dry_heat_capacity(t),
            alpha,
        }
    }

    /// `μ` and `p − (1 − μ) e`, the terms of `q*`, for the `dry` air
    /// (the air without its water).
    fn humidity_terms(e: f64, p: f64, dry: &PartialPressures) -> (f64, f64) {
        let mu = H2O_MOLAR_MASS / dry.molar_mass();
        (mu, p - (1.0 - mu) * e)
    }

    /// `q* = μ e / (p − (1 − μ) e)`, the one [`Saturation::at`] holds.
    fn humidity(e: f64, p: f64, air: &PartialPressures) -> f64 {
        let dry = PartialPressures { h2o: 0.0, ..*air };
        let (mu, below) = Self::humidity_terms(e, p, &dry);
        mu * e / below
    }

    /// `η = 1/(1 + β₀)`, `β₀ = c_p / (α L q*)`.
    fn efficiency(&self) -> f64 {
        1.0 / (1.0 + self.cp / (self.alpha * self.latent * self.q))
    }

    /// The moist static energy at 80 % relative humidity, `c_p T + L_v RH
    /// q*`, J kg⁻¹. Source: the AMS Glossary of Meteorology, "moist static
    /// energy", `c_p T + g z + L_v q` with `L_v` the latent heat of
    /// vaporisation, at the surface (`z = 0`), over ice as over liquid:
    /// `h` stays continuous and growing with `T` through the triple point.
    /// Below it, `L_v` is the liquid curve's read past its end (study 44 is
    /// silent on which `L` enters `h`).
    fn energy(&self, t: Kelvin) -> f64 {
        self.cp * t.0 + self.vaporisation * MOIST_RELATIVE_HUMIDITY * self.q
    }

    /// `dh/dT = c_p + L_v RH dq*/dT`, J kg⁻¹ K⁻¹ (the slope of `L_v` and
    /// `c_p` themselves left out).
    fn energy_slope(&self) -> f64 {
        self.cp + self.vaporisation * MOIST_RELATIVE_HUMIDITY * self.dq
    }
}

/// `e_s` (Pa) over the condensate stable at `t`, where it is under
/// `pressure`: `None` where `e_s ≥ p_s`, and for a NaN pressure.
fn saturation_pressure_below(t: Kelvin, pressure: Pascal) -> Option<f64> {
    let e = vapour_saturation_bar_over(t.0, Condensate::at(t.0)) * PASCALS_PER_BAR;
    let p = pressure.0;
    // Also `None` for a NaN pressure.
    if e >= p || p.is_nan() {
        return None;
    }
    Some(e)
}

/// The Penman share of the available energy that evaporates, `η = 1/(1 +
/// β₀)`, `β₀ = c_p / (α L q*)` (Siler, Roe, Armour & Feldl 2018, Eqs. 11
/// and 13, evaluated at the surface pressure; study 44 § 1), at the band
/// temperature `t` under `pressure` of the dry `air`. `None` where `e_s ≥
/// p_s`: water cannot stay at the surface.
pub fn evaporation_efficiency(t: Kelvin, pressure: Pascal, air: &PartialPressures) -> Option<f64> {
    Saturation::at(t, pressure, air).map(|s| s.efficiency())
}

/// [`evaporation_efficiency`], [`evaporation_limit`] (`V` =
/// [`TRANSFER_VELOCITY`]) and [`latent_heat`] at `t`, from one
/// [`Saturation::at`]: the three values of the potential evaporation
/// that read it. `None` where `e_s ≥ p_s` or the pressure is NaN, as
/// [`saturation_pressure_below`] documents.
pub(crate) fn evaporation_terms(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
) -> Option<(f64, KilogramPerSquareMetreSecond, f64)> {
    let s = Saturation::at(t, pressure, air)?;
    let limit = bulk_limit_from(
        s.q,
        t,
        pressure,
        air,
        TRANSFER_VELOCITY,
        SURFACE_AIR_DIFFERENCE.0,
    );
    Some((s.efficiency(), limit, s.latent))
}

/// The Penman share at the edge of its domain, where `e_s = p_s`: `η_e =
/// 1/(1 + c_p/(α L q*))` with `q* = μ e_s/(p_s − (1 − μ) e_s) = 1` and
/// `α`, `L`, `c_p` at the edge temperature `T_e(p_s)`, where the curve
/// [`Saturation::at`] reads reaches `p_s`: the boiling point at and above
/// water's triple-point pressure ([`boiling_temperature`]), the frost
/// point under it ([`frost_temperature`], with the latent heat of
/// sublimation). [`evaporation_efficiency`] tends to it as `T → T_e` from
/// below: `q*` tends to 1 there, not to infinity, so `η_e` stays under 1.
/// The potential evaporation holds it above `T_e`: a choice of the main
/// session on 2026-12-04, not the user's decision (study 50, decision
/// 11), unlike the engine's own `E`, which stops at `e_s ≥ p_s` (study
/// 44, O6). `None` for a pressure that is not
/// finite or not above 0.
pub fn evaporation_efficiency_at_edge(pressure: Pascal, air: &PartialPressures) -> Option<f64> {
    if !pressure.0.is_finite() {
        return None;
    }
    let edge = boiling_temperature(pressure).or_else(|| frost_temperature(pressure))?;
    Some(Saturation::with_vapour(edge, pressure.0, pressure.0, air).efficiency())
}

/// What the wind can carry away from a wet surface, kg m⁻² s⁻¹: the bulk
/// formula `ρ_a V [q*(T̄ + ΔT) − RH q*(T̄)]` (Siler, Roe, Armour & Feldl
/// 2018, Eq. 2; Richter & Xie 2008, Eq. 2), at the band temperature `t`
/// under `pressure` of the dry `air`, `V` = [`TRANSFER_VELOCITY`] and `ΔT`
/// = [`SURFACE_AIR_DIFFERENCE`]. Where `e_s(T̄ + ΔT)` reaches `p_s` the
/// surface specific humidity is 1, the form's own limit (study 51 § 7.5), so
/// the limit goes on past the boiling of the warm skin. A mass flux: `L`
/// cancels, so it holds over ice as over water. `None` where `e_s(T̄) ≥
/// p_s`. `docs/science/precipitation.md`, "The evaporation limit at low pressure".
pub fn evaporation_limit(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
) -> Option<KilogramPerSquareMetreSecond> {
    bulk_limit(
        t,
        pressure,
        air,
        TRANSFER_VELOCITY,
        SURFACE_AIR_DIFFERENCE.0,
    )
}

/// [`evaporation_limit`] at the edge `e_s = p_s`, where it has no value:
/// its limit from below, `ρ_a(T_e) V (1 − RH)`, both humidities having
/// reached `q* = 1` (the skin's past its own boiling, the air's at it),
/// with `T_e` the edge temperature of [`evaporation_efficiency_at_edge`].
/// The potential evaporation holds it above `T_e`, as it holds `η_e`: a
/// choice of the user on 2026-12-05 (study 50), not the engine's `E`,
/// which stops at `e_s ≥ p_s`. `None` for a pressure that is not finite
/// or not above 0.
pub fn evaporation_limit_at_edge(
    pressure: Pascal,
    air: &PartialPressures,
) -> Option<KilogramPerSquareMetreSecond> {
    if !pressure.0.is_finite() {
        return None;
    }
    let edge = boiling_temperature(pressure).or_else(|| frost_temperature(pressure))?;
    Some(KilogramPerSquareMetreSecond(
        dry_air_density(edge, pressure, air) * TRANSFER_VELOCITY * (1.0 - MOIST_RELATIVE_HUMIDITY),
    ))
}

/// The density of the dry `air` at `t` under `pressure`, kg m⁻³ (ideal
/// gas), the `ρ_a` of the bulk limit.
fn dry_air_density(t: Kelvin, pressure: Pascal, air: &PartialPressures) -> f64 {
    let dry = PartialPressures { h2o: 0.0, ..*air };
    pressure.0 * dry.molar_mass() / (MOLAR_GAS_CONSTANT * t.0)
}

/// [`evaporation_limit`] with its two constants given.
fn bulk_limit(
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
    velocity: f64,
    difference: f64,
) -> Option<KilogramPerSquareMetreSecond> {
    let air_q = Saturation::at(t, pressure, air)?.q;
    Some(bulk_limit_from(
        air_q, t, pressure, air, velocity, difference,
    ))
}

/// [`bulk_limit`] with `air_q`, the `q*` of [`Saturation::at`] at `t`, given.
fn bulk_limit_from(
    air_q: f64,
    t: Kelvin,
    pressure: Pascal,
    air: &PartialPressures,
    velocity: f64,
    difference: f64,
) -> KilogramPerSquareMetreSecond {
    let surface_q = saturation_pressure_below(Kelvin(t.0 + difference), pressure)
        .map_or(1.0, |e| Saturation::humidity(e, pressure.0, air));
    let density = dry_air_density(t, pressure, air);
    KilogramPerSquareMetreSecond(density * velocity * (surface_q - MOIST_RELATIVE_HUMIDITY * air_q))
}

/// The atmosphere's share of the Hadley cell's poleward energy transport
/// at `y`, the latitude over the cell's edge, with `gamma` the ratio of
/// the two media's gross stabilities: `f_A = 3γy² / (1 + y + (3γ − 2)
/// y²)`, 0 at the equator and 1 at the edge. Source: Held 2001, "The
/// partitioning of the poleward energy transport between the tropical
/// ocean and atmosphere", *J. Atmos. Sci.* 58, 943–948, Eq. 12 (p. 946).
/// The extracted text of the paper lost the symbols of its equations:
/// Eq. 12 was reconstructed from his steps (Eqs. 6 and 9, `f_A = S_A /
/// (S_A + β S_O)`) and checked against his 3/13 at `y = 1/3`, `γ = 1`
/// (`docs/science/precipitation.md`, "How much of the heat the ocean
/// carries").
pub fn atmosphere_share(y: f64, gamma: f64) -> f64 {
    3.0 * gamma * y * y / (1.0 + y + (3.0 * gamma - 2.0) * y * y)
}

/// The ocean's northward transport `F_O` at every band edge (the
/// [`ZONAL_EDGES`] values, south to north, over `2πa²` like
/// [`Profile::edge_flux`]), the same in every step: Held's argument is an
/// annual mean (Held 2001, p. 944). At an edge of latitude `φ`, with `y =
/// |φ| / Φ_w` (`hadley`), `F̄` and `T̄` the annual means of the edge's
/// flux and temperature, `F_O = (1 − f_A(y, γ)) F̄` inside the cell (`y <
/// 1`, [`atmosphere_share`]) and 0 past it; `γ = (dh/dT)(T̄) / (β c_O)`
/// (Held's Eq. 11, his `c_p Γ_d / Γ_m` taken as the moist static energy's
/// slope at 80 % relative humidity, `c_O` the sea's
/// [`SEAWATER_HEAT_CAPACITY`]). `β` is the open sea at the edge: `ocean`,
/// or 0 under the annual `ice`, the profile's ice line (the sea ice's
/// edge, the co-albedo's too when the water reaches that far, #1018),
/// where "the ocean heat transport goes to zero at the ice edge" (Rose &
/// Marshall 2009, *J. Atmos. Sci.* 66, p. 2835). `F_O` is 0 where `β` is
/// 0 (before `γ` is formed) and where `T̄` is past boiling (the edge
/// carries no water). `docs/science/precipitation.md`, "The ocean's share
/// of the transport"; study 53 of the Wiki.
pub fn ocean_transport(
    profile: &Profile,
    ocean: Fraction,
    ice: IceEdge,
    pressure: Pascal,
    air: &PartialPressures,
    hadley: Radian,
) -> Vec<WattPerSquareMetre> {
    let ice = ice_intervals(ice);
    let annual = |values: &[f64; SEASON_STEPS]| values.iter().sum::<f64>() / SEASON_STEPS as f64;
    (0..ZONAL_EDGES)
        .map(|e| {
            let x = edge_x(e);
            let beta = if ice.iter().any(|&(low, high)| low <= x && x <= high) {
                0.0
            } else {
                ocean.get()
            };
            let y = x.clamp(-1.0, 1.0).asin().abs() / hadley.0;
            // A zero Hadley edge makes `y` NaN: no ocean share there.
            if y.is_nan() || y >= 1.0 || beta <= 0.0 {
                return WattPerSquareMetre(0.0);
            }
            let t = annual(&profile.edge_mean[e].map(|k| k.0));
            let Some(saturation) = Saturation::at(Kelvin(t), pressure, air) else {
                return WattPerSquareMetre(0.0);
            };
            let gamma = saturation.energy_slope() / (beta * SEAWATER_HEAT_CAPACITY);
            let flux = annual(&profile.edge_flux[e].map(|f| f.0));
            WattPerSquareMetre((1.0 - atmosphere_share(y, gamma)) * flux)
        })
        .collect()
}

/// The inputs of [`water_cycle`].
#[derive(Clone, Copy, Debug)]
pub struct WaterInputs<'a> {
    /// The seasonal profile: band temperatures, edge temperatures, the
    /// transport and the absorbed sunlight.
    pub profile: &'a Profile,
    /// The sea's share of every band.
    pub ocean: Fraction,
    /// The dry air (no vapour), bar.
    pub air: &'a PartialPressures,
    /// The surface pressure.
    pub pressure: Pascal,
    /// [`AVAILABLE_SHARE`] in the engine; a test value in the study's
    /// check.
    pub available_share: Fraction,
    /// `1 − bond_albedo − absorbed_by_air`, flux-weighted over the stars.
    pub surface_light: Fraction,
    /// The global annual mean insolation, `Annual::q`.
    pub insolation: WattPerSquareMetre,
    /// `Φ_w`.
    pub hadley: Radian,
    /// `F_O` per band edge ([`ocean_transport`]) in the engine; zeros in
    /// study 44's reproductions.
    pub ocean_transport: &'a [WattPerSquareMetre],
    /// `V`, m s⁻¹: [`TRANSFER_VELOCITY`] in the engine; `f64::INFINITY`
    /// reproduces a model without the limit (study 44's).
    pub transfer_velocity: f64,
}

/// The zonal water cycle, per band (south to north) and season step.
#[derive(Clone, Debug, PartialEq)]
pub struct Water {
    /// E per band and step, after the cap and the clamp.
    pub evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    /// P − E per band and step.
    pub net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    /// x₀ per step, sin of the energy-flux equator.
    pub flux_equator: [f64; SEASON_STEPS],
    /// η per band and step, 0 where it has no value.
    pub efficiency: Vec<[f64; SEASON_STEPS]>,
    /// A per band and step, bounded at 0.
    pub available: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    /// Whether the cap scaled E.
    pub capped: bool,
    /// Band-steps where P was raised to 0.
    pub clamped: usize,
    /// Band-steps that evaporate (`η` has a value) where A was raised to 0
    /// (the ocean's divergence passed the available share of the absorbed
    /// sunlight).
    pub bounded: usize,
    /// Band-steps that evaporate where the bulk limit
    /// ([`evaporation_limit`]) was below the Penman share and replaced it.
    pub limited: usize,
}

/// Definition: the width of a band in `x = sin φ`, `2/36`.
const BAND: f64 = 2.0 / ZONAL_BANDS as f64;

/// Definition: the halvings of the boiling-point search, past the
/// resolution of an `f64` temperature.
const BISECTIONS: usize = 64;

/// The latent heat of water vapour over the condensate stable at `t`, J
/// kg⁻¹ (`science::water`'s, from the slope of its curve): the `L` of
/// the evaporation, `L E = η A`, sublimation's below the triple point.
pub fn latent_heat(t: Kelvin) -> f64 {
    vapour_latent_j_mol_over(t.0, Condensate::at(t.0)) / H2O_MOLAR_MASS
}

/// The state of one band edge in a step.
#[derive(Clone, Copy, Debug)]
struct Edge {
    /// `h`, J kg⁻¹.
    h: f64,
    /// The latent share of the eddy flux per unit of `F` over `L`, `RH
    /// (dq*/dT) / (dh/dT)`, kg J⁻¹.
    eddy: f64,
    /// `RH q*`, the vapour the Hadley branch carries.
    vapour: f64,
}

/// One step's transport: the energy-flux equator, `h_T`, and every edge
/// (`None` where `e_s ≥ p_s`).
#[derive(Clone, Debug)]
struct Step {
    x0: f64,
    top: f64,
    edges: Vec<Option<Edge>>,
}

/// `x` of band edge `e`, `(2e − 36)/36`, written so that edge `36 − e`
/// is exactly `−x`: both hemispheres are read alike.
fn edge_x(e: usize) -> f64 {
    let bands = ZONAL_BANDS as f64;
    (2.0 * e as f64 - bands) / bands
}

/// `T̄(x) = Σ aₙ Pₙ(x)` of the step's `modes`, K.
fn mean_at(modes: &[f64; MODES], x: f64) -> f64 {
    modes
        .iter()
        .enumerate()
        .map(|(n, a)| a * legendre(n, x))
        .sum()
}

/// The monomial coefficients of `T̄ = Σ aₙ Pₙ(x)`, lowest degree first,
/// from the monomial coefficients of each `Pₙ` (Definition: Bonnet's
/// recurrence `(k + 1) Pₖ₊₁ = (2k + 1) x Pₖ − k Pₖ₋₁` on the coefficients).
/// `Pₙ` holds only powers of the parity of `n`, so mirrored modes give
/// exactly the mirrored coefficients.
fn monomial(modes: &[f64; MODES]) -> [f64; MODES] {
    let mut p = [[0.0; MODES]; MODES];
    p[0][0] = 1.0;
    p[1][1] = 1.0;
    for k in 1..MODES - 1 {
        for j in 0..MODES {
            let shifted = if j > 0 { p[k][j - 1] } else { 0.0 };
            p[k + 1][j] = ((2 * k + 1) as f64 * shifted - k as f64 * p[k - 1][j]) / (k + 1) as f64;
        }
    }
    std::array::from_fn(|j| modes.iter().zip(&p).map(|(a, pn)| a * pn[j]).sum())
}

/// The polynomial of monomial coefficients `c` (lowest first) at `x`, by
/// Horner's scheme.
fn horner(c: &[f64], x: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, a| acc * x + a)
}

/// The derivative of the polynomial `c`.
fn derivative(c: &[f64]) -> Vec<f64> {
    c.iter()
        .enumerate()
        .skip(1)
        .map(|(k, a)| k as f64 * a)
        .collect()
}

/// The root of `c` in `[a, b]`, where it is monotone: an end where it is
/// 0, else, where it changes sign, the bisected root, to the resolution
/// of an `f64` `x` (halving stops when no `f64` lies strictly between the
/// two ends; the midpoint is symmetric, so a mirrored interval gives the
/// mirrored root exactly); `None` where it keeps its sign.
fn monotone_root(c: &[f64], a: f64, b: f64) -> Option<f64> {
    let (fa, fb) = (horner(c, a), horner(c, b));
    if fa == 0.0 {
        return Some(a);
    }
    if fb == 0.0 {
        return Some(b);
    }
    if (fa < 0.0) == (fb < 0.0) {
        return None;
    }
    // Not `bisect`: it stops on the width of the bracket, with no step cap.
    let (mut low, mut high) = (a, b);
    loop {
        let mid = 0.5 * (low + high);
        if mid <= low || mid >= high {
            return Some(mid);
        }
        let f = horner(c, mid);
        if f == 0.0 {
            return Some(mid);
        }
        if (f < 0.0) == (fa < 0.0) {
            low = mid;
        } else {
            high = mid;
        }
    }
}

/// Every real root of the polynomial `c` in `[−1, 1]`, south to north:
/// the roots of its derivative (found the same way, down to a constant,
/// which has none) split `[−1, 1]` into intervals where `c` is monotone,
/// and each holds at most one root ([`monotone_root`]). Exact up to
/// rounding: no root is missed for lying close to another.
fn roots(c: &[f64]) -> Vec<f64> {
    if c.len() <= 1 {
        return Vec::new();
    }
    let mut ends = vec![-1.0];
    ends.extend(roots(&derivative(c)));
    ends.push(1.0);
    let mut found: Vec<f64> = Vec::new();
    for pair in ends.windows(2) {
        if let Some(root) = monotone_root(c, pair[0], pair[1])
            && found.last() != Some(&root)
        {
            found.push(root);
        }
    }
    found
}

/// The energy-flux equator of `step`, as `(x₀, T̄(x₀))`: the global
/// maximum of `T̄` over `[−1, 1]` (study 44 § 4: the argmax of `T̄`, where
/// `F` vanishes and runs away both ways, so `g_ms > 0`). `T̄` is a
/// polynomial in `x` (its Legendre modes), so its maximum is at a pole or
/// at a real root of `∂T̄/∂x`, every one of which [`roots`] finds; `T̄`
/// is read from the modes at each. The module's choice where the study is
/// silent: the north wins a tie (a flat `T̄`: the north pole).
fn flux_equator(profile: &Profile, step: usize) -> (f64, f64) {
    let modes = &profile.modes[step];
    let critical = roots(&derivative(&monomial(modes)));
    // South to north: `max_by` keeps the last of equals, the northernmost.
    std::iter::once(-1.0)
        .chain(critical)
        .chain(std::iter::once(1.0))
        .map(|x| (x, mean_at(modes, x)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("the poles are candidates")
}

/// `h_T = 1.06 h(T̄(x₀))`; past boiling, `h` at the boiling point of
/// `pressure` (module doc), found by bisection on the saturation curve.
fn hadley_top(t0: f64, pressure: Pascal, air: &PartialPressures) -> f64 {
    let energy = |t: f64| Saturation::at(Kelvin(t), pressure, air).map(|s| s.energy(Kelvin(t)));
    let h = energy(t0).or_else(|| {
        let (cold, _) = bisect_bracket(0.0, t0, BISECTIONS, |mid| energy(mid).is_some());
        energy(cold)
    });
    // With no edge that has a value (no air), `h_T` is never read.
    HADLEY_TOP * h.unwrap_or(0.0)
}

/// The transport of `step`: its energy-flux equator, `h_T` and the
/// state of every edge at its `T̄`.
fn transport(inputs: &WaterInputs, step: usize) -> Step {
    let (x0, t0) = flux_equator(inputs.profile, step);
    let edges = inputs
        .profile
        .edge_mean
        .iter()
        .map(|row| {
            let t = row[step];
            Saturation::at(t, inputs.pressure, inputs.air).map(|s| Edge {
                h: s.energy(t),
                eddy: MOIST_RELATIVE_HUMIDITY * s.dq / s.energy_slope(),
                vapour: MOIST_RELATIVE_HUMIDITY * s.q,
            })
        })
        .collect();
    Step {
        x0,
        top: hadley_top(t0, inputs.pressure, inputs.air),
        edges,
    }
}

/// The zonal water cycle of study 44 on the seasonal profile of
/// `inputs`. Per step: the energy-flux equator `x₀`; per edge, the
/// northward water flux over `2πa²`, kg m⁻² s⁻¹,
///
/// ```text
/// F_m(x) = (1 − w) F RH (dq*/dT)/(dh/dT) − w F RH q*/(h_T − h)
/// w = exp(−(x − x₀)²/σ_x²),  σ_x = 0.6 sin Φ_w,  h_T = 1.06 h(x₀)
/// ```
///
/// (0 at an edge where `e_s ≥ p_s`), and per band `E − P = (F_m(x_{b+1})
/// − F_m(x_b)) / (2/36)`, so the step's water is conserved exactly. Per
/// band, `E = η(T̄) A / L(T̄)`, 0 where `η` has no value, with `A =
/// max(available_share × absorbed − (F_O(x_{b+1}) − F_O(x_b)) / (2/36),
/// 0)`: the divergence of the ocean's share of the transport
/// (`ocean_transport`, the same in every step) leaves the energy the
/// surface evaporates with, and `A` is bounded at 0 where it would pass
/// it. `F_O` stays inside `F`, so `P − E` is unchanged. Then the limit:
/// where [`evaporation_limit`] (with `transfer_velocity`) is below that
/// `E`, it replaces it, and the band-step counts in `limited`. Then the cap: if
/// the global annual `L⟨E⟩` passes `surface_light × insolation`, every `E`
/// is scaled down to it; then the clamp: where `E + (P − E) < 0`, `E` is
/// raised to `−(P − E)`.
///
/// `None` when no band in any step can hold water at the surface (`e_s ≥
/// p_s` everywhere, no `η`): nothing evaporates and no cycle runs. `None`
/// too should the Hadley branch's stability `h_T − h` not be positive at
/// an edge, which [`flux_equator`] makes unreachable (a debug assertion).
///
/// # Panics
///
/// If `ocean_transport` does not hold [`ZONAL_EDGES`] values.
pub fn water_cycle(inputs: &WaterInputs) -> Option<Water> {
    let profile = inputs.profile;
    let ocean = inputs.ocean_transport;
    assert_eq!(ocean.len(), ZONAL_EDGES, "an ocean transport per band edge");
    let f_w = inputs.ocean.get();
    let sigma = WIDTH_PER_SINE * inputs.hadley.0.sin();
    let mut net = vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS];
    let mut flux_equator = [0.0; SEASON_STEPS];
    for (s, x0) in flux_equator.iter_mut().enumerate() {
        let step = transport(inputs, s);
        // `x₀` is the global maximum of `T̄` and `h` grows with `T`, so
        // `g_ms = h_T − h > 0` at every edge that has a value: this is
        // unreachable. Should it fail all the same, no cycle is published
        // rather than a Hadley branch running backwards; no fallback flux
        // is made up.
        let stable = step.edges.iter().flatten().all(|edge| step.top > edge.h);
        debug_assert!(stable, "step {s}: a Hadley stability h_T − h ≤ 0");
        if !stable {
            return None;
        }
        *x0 = step.x0;
        let water: Vec<f64> = step
            .edges
            .iter()
            .enumerate()
            .map(|(e, edge)| {
                edge.map_or(0.0, |edge| {
                    let x = edge_x(e);
                    let f = profile.edge_flux[e][s].0;
                    let w = (-((x - step.x0) / sigma).powi(2)).exp();
                    (1.0 - w) * f * edge.eddy - w * f * edge.vapour / (step.top - edge.h)
                })
            })
            .collect();
        for (b, row) in net.iter_mut().enumerate() {
            row[s] = KilogramPerSquareMetreSecond(-(water[b + 1] - water[b]) / BAND);
        }
    }

    let mut efficiency = vec![[0.0; SEASON_STEPS]; ZONAL_BANDS];
    let mut available = vec![[WattPerSquareMetre(0.0); SEASON_STEPS]; ZONAL_BANDS];
    let mut evaporation = vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS];
    let mut latent_total = 0.0;
    let mut evaporates = false;
    let mut bounded = 0;
    let mut limited = 0;
    for b in 0..ZONAL_BANDS {
        let divergence = (ocean[b + 1].0 - ocean[b].0) / BAND;
        for s in 0..SEASON_STEPS {
            let t = Kelvin((1.0 - f_w) * profile.land[b][s].0 + f_w * profile.sea[b][s].0);
            let unbounded = inputs.available_share.get() * profile.absorbed[b][s].0 - divergence;
            let a = unbounded.max(0.0);
            available[b][s] = WattPerSquareMetre(a);
            if let Some(eta) = evaporation_efficiency(t, inputs.pressure, inputs.air) {
                // Counted only where the bound changes E.
                if unbounded < 0.0 {
                    bounded += 1;
                }
                evaporates = true;
                efficiency[b][s] = eta;
                let penman = eta * a / latent_heat(t);
                let limit = bulk_limit(
                    t,
                    inputs.pressure,
                    inputs.air,
                    inputs.transfer_velocity,
                    SURFACE_AIR_DIFFERENCE.0,
                )
                .map_or(f64::INFINITY, |limit| limit.0);
                if limit < penman {
                    evaporation[b][s] = KilogramPerSquareMetreSecond(limit);
                    latent_total += latent_heat(t) * limit;
                    limited += 1;
                } else {
                    evaporation[b][s] = KilogramPerSquareMetreSecond(penman);
                    latent_total += eta * a;
                }
            }
        }
    }

    if !evaporates {
        return None;
    }
    let latent_mean = latent_total / (ZONAL_BANDS * SEASON_STEPS) as f64;
    let cap = inputs.surface_light.get() * inputs.insolation.0;
    let capped = latent_mean > cap;
    if capped {
        let ratio = cap / latent_mean;
        for e in evaporation.iter_mut().flatten() {
            e.0 *= ratio;
        }
    }

    let mut clamped = 0;
    for (row, net_row) in evaporation.iter_mut().zip(&net) {
        for (e, n) in row.iter_mut().zip(net_row) {
            if e.0 + n.0 < 0.0 {
                e.0 = -n.0;
                clamped += 1;
            }
        }
    }

    Some(Water {
        evaporation,
        net,
        flux_equator,
        efficiency,
        available,
        capped,
        clamped,
        bounded,
        limited,
    })
}

#[cfg(test)]
#[path = "moisture_tests.rs"]
mod tests;
