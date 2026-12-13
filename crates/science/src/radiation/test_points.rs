//! The bodies and the Earth case the radiation tests share, each defined
//! once.

use crate::constants::{
    AVOGADRO, GRAVITATIONAL_CONSTANT, PASCALS_PER_BAR, SOLAR_EFFECTIVE_TEMPERATURE,
    STANDARD_GRAVITY,
};
use crate::energy_balance::annual::{Annual, IceExtent};
use crate::energy_balance::diffusion::D_E;
use crate::energy_balance::insolation::AnnualInsolation;
use crate::radiation::albedo::{Underneath, upper_shortwave};
use crate::radiation::clouds::cloud_cover;
use crate::radiation::column::{Profile, skin_profile};
use crate::radiation::gases::PartialPressures;
use crate::radiation::ozone::{EARTH_OZONE_COLUMN, molecules_per_cm2};
use crate::radiation::rce::Heating;
use crate::radiation::starlight::SOLAR_METALLICITY;
use crate::units::{
    Bar, Dex, DobsonUnit, Fraction, Kelvin, MetrePerSecondSquared, Radian, WattPerSquareMetre,
    WattPerSquareMetreKelvin,
};

/// Source: Venus's surface gravity, 8.87 m/s² (NASA Venus Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html, "Surface
/// gravity (mean)", read 2026-11-22).
pub(crate) const VENUS_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(8.87);

/// Source: Titan's surface gravity, `G M / R²` from its mass, 1345.5e20
/// kg, and mean radius, 2575 km (NASA Saturnian Satellite Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/saturniansatfact.html, read
/// 2026-11-22): 1.354 m/s² (the legacy took 1.352).
pub(crate) const TITAN_GRAVITY: MetrePerSecondSquared =
    MetrePerSecondSquared(GRAVITATIONAL_CONSTANT * 1345.5e20 / (2575e3 * 2575e3));

/// Definition: Earth's surface temperature of the test cases, K, its mean
/// surface temperature rounded (the U.S. Standard Atmosphere 1976 takes
/// 288.15 K at sea level).
pub(crate) const EARTH_SURFACE_K: f64 = 288.0;

/// Source: the global-mean insolation of the solver, `1361/4` W m⁻² (the
/// solar irradiance of the NASA Earth fact sheet; study 42, § 4).
pub(crate) const EARTH_Q: f64 = 340.25;

/// Source: the solver's longwave slope on Earth's column, 1.98 W m⁻² K⁻¹
/// from 284 to 290 K, cloudy sky (study 42, § 3; study 32).
pub(crate) const EARTH_B: f64 = 1.98;

/// Source: the solver's co-albedos on Earth at 288 K under its clouds,
/// ice-free and under ice: 1 − 0.2796 and 1 − 0.5271 (study 42, § 4),
/// rounded as the plan of #796 takes them.
pub(crate) const EARTH_CO_ALBEDOS: (f64, f64) = (0.720, 0.473);

/// Earth's annual energy balance of the tests: [`EARTH_Q`], [`EARTH_B`],
/// [`D_E`] and [`EARTH_CO_ALBEDOS`].
pub(crate) fn earth_annual() -> Annual {
    Annual {
        q: WattPerSquareMetre(EARTH_Q),
        b: WattPerSquareMetreKelvin(EARTH_B),
        d: D_E,
        free: Fraction::new(EARTH_CO_ALBEDOS.0).expect("a co-albedo"),
        ice: Fraction::new(EARTH_CO_ALBEDOS.1).expect("a co-albedo"),
        reach: Fraction::new(1.0).expect("a share"),
    }
}

/// Earth's ice at the global mean `t` under the annual insolation of
/// `obliquity` ([`Annual::extent`] of [`earth_annual`]).
pub(crate) fn earth_ice(t: Kelvin, obliquity: Radian) -> IceExtent {
    earth_annual().extent(t, &AnnualInsolation::new(obliquity))
}

/// Definition: Earth's pre-industrial CO₂ of the test columns, 280 ppm of
/// the dry air (the reference of Myhre et al. 1998's CO₂ forcing).
pub(crate) const PREINDUSTRIAL_PPM: f64 = 280.0;

/// Definition: parts per million.
pub(crate) const PER_MILLION: f64 = 1e-6;

/// Definition: Earth's dry air of the test columns, the balance's
/// [`crate::balance::EARTH_DRY_AIR`]: the air of the moist plateau and of
/// the shortwave paths.
pub(crate) const EARTH_AIR: PartialPressures = crate::balance::EARTH_DRY_AIR;

/// Source: Titan's surface pressure, 1.467 bar (1467 hPa; Fulchignoni et
/// al. 2005, *Nature* 438, 785, doi:10.1038/nature04314, as the audit,
/// Wiki study 19, confirms).
pub(crate) const TITAN_PRESSURE_BAR: f64 = 1.467;

/// Source: Titan's surface temperature, 93.65 K (+-0.25 K; Fulchignoni et
/// al. 2005, *Nature* 438, 785, doi:10.1038/nature04314, as the audit
/// confirms).
pub(crate) const TITAN_SURFACE_K: f64 = 93.65;

/// Source: the methane share of Titan's air near its surface, 5.65 % (+-
/// 0.18 %; Niemann et al. 2010, *J. Geophys. Res. Planets* 115, E12006,
/// doi:10.1029/2010JE003659, as the audit confirms).
pub(crate) const TITAN_METHANE_SHARE: f64 = 0.0565;

/// Source: Titan's effective temperature, 82 K (McKay, Pollack & Courtin
/// 1991, *Science* 253, 1118, doi:10.1126/science.11538492, as the audit
/// quotes it).
pub(crate) const TITAN_EFFECTIVE_K: f64 = 82.0;

/// Definition: Titan's air at its surface: [`TITAN_METHANE_SHARE`] of methane, the
/// rest nitrogen, under [`TITAN_PRESSURE_BAR`].
pub(crate) const TITAN_SURFACE_AIR: PartialPressures = PartialPressures {
    n2: TITAN_PRESSURE_BAR * (1.0 - TITAN_METHANE_SHARE),
    co2: 0.0,
    h2o: 0.0,
    ch4: TITAN_PRESSURE_BAR * TITAN_METHANE_SHARE,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Source: Venus's surface pressure, 92 bar (NASA Venus Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html, "Surface
/// pressure", read 2026-11-23).
pub(crate) const VENUS_PRESSURE_BAR: f64 = 92.0;

/// Source: Venus's mean surface temperature, 737 K (NASA Venus Fact
/// Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html,
/// "Average temperature", read 2026-11-23).
pub(crate) const VENUS_SURFACE_K: f64 = 737.0;

/// Source: the SO₂ of Venus's near-surface air, 150 ppm by volume (NASA
/// Venus Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html,
/// "Surface composition", read 2026-11-23), times [`VENUS_PRESSURE_BAR`]:
/// 1.38e-2 bar.
pub(crate) const VENUS_SO2_BAR: f64 = VENUS_PRESSURE_BAR * 150e-6;

/// Source: the global mean methane of Earth's air, 1936.37 ppb (August
/// 2026; NOAA Global Monitoring Laboratory, gml.noaa.gov/ccgg/trends_ch4/,
/// "Global CH4 Monthly Means", page last updated 2026-11-19, read
/// 2026-11-23), as a mixing ratio of 1.93637e-6 (the tests' 1.9 ppm).
pub(crate) const EARTH_METHANE_MIXING_RATIO: f64 = 1936.37e-9;

/// Source: Earth's clear-sky surface albedo, the reflected over the
/// incoming shortwave at the surface under clear skies of CERES EBAF
/// Ed4.0, 29.8 / 243.8 W/m² = 0.122 (Kato et al. 2018, *J. Climate* 31,
/// 4501, doi:10.1175/JCLI-D-17-0523.1, Table 5), the ground the shortwave
/// tests put under Earth's air.
pub(crate) const EARTH_GROUND_ALBEDO: f64 = 0.122;

/// Definition: the sunlight on Earth averaged over the globe, W/m², a
/// quarter of `SOLAR_IRRADIANCE`: 340.25.
pub(crate) const EARTH_INCOMING_W_M2: f64 = crate::constants::SOLAR_IRRADIANCE.0 / 4.0;

/// Source: Earth's mean surface pressure, 1.014 bar (NASA Earth fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html, as
/// `system`'s settled tests take it).
pub(crate) const EARTH_PRESSURE_BAR: f64 = 1.014;

/// Source: Earth's dry air by volume, 78.08 % N₂, 20.95 % O₂, 9340 ppm
/// of argon and 420 ppm of CO₂ (NASA Earth fact sheet, the page
/// [`EARTH_PRESSURE_BAR`] cites: "Major: 78.08% Nitrogen (N2), 20.95%
/// Oxygen (O2)", with "Argon (Ar) - 9340" ppm among the minor gases; the
/// CO₂ as `docs/science/radiative-transfer.md` reads it). The tests' one
/// measured air (#1186); the engines take the CIPM-2007 air
/// ([`EARTH_AIR`], #1229).
pub(crate) const EARTH_DRY_AIR_BY_VOLUME: PartialPressures = PartialPressures {
    n2: 0.7808,
    co2: 420e-6,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.2095,
    ar: 9340e-6,
};

/// Definition: the shares of N₂ and O₂ in [`EARTH_DRY_AIR_BY_VOLUME`].
pub(crate) const EARTH_N2_O2_SHARES: (f64, f64) =
    (EARTH_DRY_AIR_BY_VOLUME.n2, EARTH_DRY_AIR_BY_VOLUME.o2);

/// Definition: Earth's measured air as a test input, without its CO₂ and
/// water (the tests set them) and, as study 32 measured it, without its
/// argon (`ar` is zero: the column now has a field for it, and the
/// 9340 ppm are not put in it here): [`EARTH_N2_O2_SHARES`] of
/// [`EARTH_PRESSURE_BAR`].
/// [`EARTH_AIR`] is the engines' CIPM-2007 air (#1229), not this air.
pub(crate) const EARTH_MEASURED_AIR: PartialPressures = PartialPressures {
    n2: EARTH_PRESSURE_BAR * EARTH_N2_O2_SHARES.0,
    co2: 0.0,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: EARTH_PRESSURE_BAR * EARTH_N2_O2_SHARES.1,
    ar: 0.0,
};

/// Definition: no ozone column, for a test air that leaves ozone out of
/// its infrared (`column::outgoing_longwave`) as the tests before issue
/// #704 had it.
pub(crate) const NO_OZONE: crate::units::DobsonUnit = crate::units::DobsonUnit(0.0);

/// Source: the mean molar mass of the U.S. Standard Atmosphere 1976's dry
/// air, 28.964 g/mol (NASA-TM-X-74335), kg/mol: the air whose weight
/// carries the ozone of the tests' columns.
pub(crate) const DRY_AIR_MOLAR_MASS: f64 = 28.964e-3;

/// Definition: square centimetres per square metre.
const CM2_PER_M2: f64 = 1e4;

/// The column, Dobson units, of `ozone_bar(p)` (bar of ozone at `p` bar)
/// over an air of `surface_bar` on `gravity` in a dry air of
/// [`DRY_AIR_MOLAR_MASS`]: `∫ n_O₃ d ln p` from the surface to 1e-9 bar,
/// summed on 4000 steps of `ln p` (midpoints).
pub(crate) fn dobson_column(ozone_bar: impl Fn(f64) -> f64, surface_bar: f64, gravity: f64) -> f64 {
    let (top, steps) = (1e-9_f64, 4000);
    let span = (surface_bar / top).ln();
    let per_ln_p: f64 = (0..steps)
        .map(|i| ozone_bar(surface_bar * (-(i as f64 + 0.5) * span / steps as f64).exp()))
        .sum::<f64>()
        * span
        / steps as f64;
    per_ln_p * PASCALS_PER_BAR * AVOGADRO
        / (DRY_AIR_MOLAR_MASS * gravity)
        / (molecules_per_cm2(DobsonUnit(1.0)) * CM2_PER_M2)
}

/// Source: Earth's argon, 9340 ppm of the dry air (NASA Earth fact
/// sheet, as study 29 reads it), which the 4.82 ppmv of Wiki study 46 § 5
/// holds (the dry air's molar mass, 28.96 g/mol).
const EARTH_ARGON_PPM: f64 = 9340.0;

/// Earth's air with its argon, the upper atmosphere's tests' (Wiki study
/// 46): [`EARTH_MEASURED_AIR`] with [`PREINDUSTRIAL_PPM`] of CO₂, the
/// climate's surface vapour over `surface_k` (`surface_vapour`, no limit
/// on the supply) and [`EARTH_ARGON_PPM`].
pub(crate) fn earth_upper_air(surface_k: f64) -> PartialPressures {
    PartialPressures {
        co2: PREINDUSTRIAL_PPM * PER_MILLION * EARTH_PRESSURE_BAR,
        h2o: crate::surface::surface_vapour(Kelvin(surface_k), crate::units::Bar(f64::INFINITY)).0,
        ar: EARTH_ARGON_PPM * PER_MILLION * EARTH_PRESSURE_BAR,
        ..EARTH_MEASURED_AIR
    }
}

/// The heating of Earth's air under the Sun, on the skin column (the
/// first pass of the loop): [`upper_shortwave`]'s shares times
/// [`EARTH_Q`], over Earth's ground under the cover the climate's law
/// gives.
pub(crate) fn earth_heating(gases: &PartialPressures, skin: Kelvin) -> Heating {
    let upper = skin_profile(
        gases,
        Kelvin(EARTH_SURFACE_K),
        skin,
        STANDARD_GRAVITY,
        Profile::CLIMATE,
    )
    .expect("Earth's column reaches the skin");
    let below = Underneath {
        ground: Fraction::new(EARTH_GROUND_ALBEDO).expect("a share"),
        clouds: cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(gases.h2o)),
        deck: Fraction::new(0.0).expect("a share"),
    };
    let light = upper_shortwave(
        gases,
        EARTH_OZONE_COLUMN,
        Kelvin(EARTH_SURFACE_K),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        below,
        &upper,
    );
    Heating {
        absorbed_w_m2: light.absorbed.iter().map(|a| a * EARTH_Q).collect(),
        pressure_bar: light.pressure_bar,
    }
}
