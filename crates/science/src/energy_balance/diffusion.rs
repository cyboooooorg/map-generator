//! The diffusion coefficient `D` of the energy balance: how efficiently
//! the air carries heat towards the colder latitudes, per unit area on the
//! sphere of unit radius (North, Cahalan & Coakley 1981's units), scaled
//! from Earth's by the air and the rotation (Williams & Kasting 1997).
//! Study 42 of the Wiki, § 4 and § 9; reader's page
//! `docs/science/energy-balance-climate.md`, "The heat transport".

use crate::balance::EARTH_DRY_AIR;
use crate::radiation::gases::PartialPressures;
use crate::radiation::gases::heat_capacity::STANDARD_TEMPERATURE;
use crate::units::{Kelvin, Second, WattPerSquareMetreKelvin};

/// Calibration: Earth's diffusion coefficient, 0.494 W m⁻² K⁻¹, fitted so
/// that Earth's second Legendre mode `T₂` is North, Cahalan & Coakley
/// 1981's observed −28.0 °C (p. 96–97) at Earth's 288 K mean, with the
/// edge of its ice solved in the same model (self-consistent: 0.4937,
/// rounded to three decimals): modes 2 to 6, the exact annual insolation
/// at 23.44°, `Q = 340.25 W m⁻²`, the solver's `B = 1.98 W m⁻² K⁻¹` and
/// its co-albedos 0.720 ice-free and 0.473 under ice, the ice edge at
/// −5 °C (`d_e_is_fitted_on_ncc81_t2`; study 42, § 4, Wiki 86e8844;
/// `docs/science/energy-balance-climate.md`, "Calibrations"). Every
/// source fits this value to Earth (0.649 NCC81, 0.58 Williams & Kasting
/// 1997, 0.54 Spiegel et al. 2008, 0.600 Vladilo et al. 2013), none
/// derives it. It is Earth's own: [`diffusion`] gives it to
/// [`EARTH_AIR`] under [`EARTH_SIDEREAL_DAY`].
pub const D_E: WattPerSquareMetreKelvin = WattPerSquareMetreKelvin(0.494);

/// Source: Earth's nominal mean angular velocity, ω = 7.292115 × 10⁻⁵
/// rad/s (IERS Conventions 2010, IERS Technical Note 36, Table 1.2, after
/// GRS80): its rotation against the stars, the Ω of Williams & Kasting's
/// Coriolis scaling.
pub const EARTH_ANGULAR_VELOCITY: f64 = 7.292_115e-5;

/// Definition: Earth's rotation period against the stars, 2π / ω
/// ([`EARTH_ANGULAR_VELOCITY`], about 86 164.10 s): the rotation [`D_E`]
/// holds for.
pub const EARTH_SIDEREAL_DAY: Second = Second(2.0 * std::f64::consts::PI / EARTH_ANGULAR_VELOCITY);

/// Definition: the temperature, K, at which the heat capacity of
/// [`EARTH_AIR`] is read in [`diffusion`]'s ratio: the JANAF tables'
/// standard temperature, 298.15 K ([`STANDARD_TEMPERATURE`]), where every
/// gas's heat capacity was held when [`D_E`] was fitted (the user's
/// choice, study 45, § 4). Earth's air at its 288 K mean now gets 0.035 %
/// under [`D_E`], its heat capacity's change between the two
/// (`docs/science/gas-heat-capacity.md`, "Check values").
pub const DIFFUSION_REFERENCE_TEMPERATURE: Kelvin = STANDARD_TEMPERATURE;

/// Definition: the air [`D_E`] holds for, the model's Earth dry air
/// ([`crate::balance::EARTH_DRY_AIR`], the CIPM-2007 air at the weight of
/// Earth's dry air, #1229): [`diffusion`] reads its pressure, heat
/// capacity and molar mass as the reference of Williams & Kasting's
/// ratio, so that Earth gets [`D_E`] exactly (the model's Earth, which
/// weighs its own air, to 0.03 % in pressure; Wiki study 77).
pub const EARTH_AIR: PartialPressures = EARTH_DRY_AIR;

/// The diffusion coefficient of an `air` (its vapour left out) on a body
/// whose sidereal rotation period is `rotation` and whose global mean
/// surface temperature is `temperature`. Source: Williams &
/// Kasting 1997, eq. 9 (Icarus 129, 254, after Stone 1972's baroclinic
/// eddy flux), written against Earth's own air rather than their round
/// reference state (study 42, § 4):
///
/// ```text
/// D = D_E (p/p_E) (c_p/c_pE) (m/m_E)⁻² (Ω/Ω_E)⁻²,   Ω = 2π / P
/// ```
///
/// with `p` the dry air's pressure, `c_p` its specific heat capacity at
/// `temperature` ([`PartialPressures::dry_heat_capacity`]; Earth's at
/// [`DIFFUSION_REFERENCE_TEMPERATURE`]) and `m` its molar mass
/// ([`PartialPressures::molar_mass`]), each against [`EARTH_AIR`], and
/// `P` against [`EARTH_SIDEREAL_DAY`]. An airless body gets 0: its
/// latitudes are in local radiative balance. Tested by its authors from
/// about 1/3 to 3 bar under a 24 h day only (a departure outside, as is
/// the radius, which no source scales).
pub fn diffusion(
    air: &PartialPressures,
    rotation: Second,
    temperature: Kelvin,
) -> WattPerSquareMetreKelvin {
    let dry = PartialPressures { h2o: 0.0, ..*air };
    let pressure = dry.total();
    if pressure <= 0.0 {
        return WattPerSquareMetreKelvin(0.0);
    }
    let earth = EARTH_AIR;
    let mass = earth.molar_mass() / dry.molar_mass();
    let period = rotation.0 / EARTH_SIDEREAL_DAY.0;
    D_E * ((pressure / earth.total())
        * (dry.dry_heat_capacity(temperature)
            / earth.dry_heat_capacity(DIFFUSION_REFERENCE_TEMPERATURE))
        * (mass * mass)
        * (period * period))
}
