//! Sourced physical constants, and the properties of the archetypes' host
//! stars (`G2V_MASS`, `K0V_MASS`, `K2V_MASS`, `SOLAR_AGE`).

use crate::radiation::gases::{CH4_MOLAR_MASS, N2_MOLAR_MASS};
use crate::units::{
    Bar, EarthMass, Gyr, Kelvin, Kilogram, KilogramPerCubicMetre, Metre, MetrePerSecond,
    MetrePerSecondSquared, Pascal, Second, SolarMass, Watt, WattPerSquareMetre,
};

/// Definition: IAU 2012 Resolution B2, 149 597 870 700 m exactly.
pub const ASTRONOMICAL_UNIT: Metre = Metre(149_597_870_700.0);

/// Definition: standard acceleration of gravity, 9.806 65 m/s2 exactly (CGPM
/// 1901, 3rd General Conference on Weights and Measures).
pub const STANDARD_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(9.806_65);

/// Definition: one standard atmosphere, 101 325 Pa exactly (10th CGPM,
/// 1954; BIPM, SI Brochure), the pressure of a normal boiling point.
pub(crate) const STANDARD_ATMOSPHERE: Pascal = Pascal(101_325.0);

/// Source: Mars's mean surface gravity, 3.73 m/s² (NASA Mars Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html, "Surface gravity
/// (mean)"). The sheet's other two values are surface accelerations,
/// rotation included: 3.69 at the equator, 3.73 at the pole.
pub const MARS_SURFACE_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(3.73);

/// Source: the Moon's surface gravity, 1.62 m/s² (NASA Moon Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html, "Surface
/// gravity"): the reference of the crater chronology
/// (`crate::impacts`).
pub const MOON_SURFACE_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(1.62);

/// Source: the Moon's volumetric mean radius, 1737.4 km (NASA Moon Fact
/// Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html,
/// "Volumetric mean radius").
pub const MOON_MEAN_RADIUS: Metre = Metre(1_737_400.0);

/// Definition: IAU 2015 Resolution B3 nominal solar radius (Prša et al.
/// 2016, AJ 152, 41).
pub const SOLAR_RADIUS: Metre = Metre(6.957e8);

/// Definition: IAU 2015 Resolution B3 nominal solar luminosity (Prša et al.
/// 2016, AJ 152, 41).
pub const SOLAR_LUMINOSITY: Watt = Watt(3.828e26);

/// Definition: IAU 2015 Resolution B3 nominal total solar irradiance at
/// 1 au (Prša et al. 2016, AJ 152, 41). One Earth flux.
pub const SOLAR_IRRADIANCE: WattPerSquareMetre = WattPerSquareMetre(1361.0);

/// Definition: IAU 2015 Resolution B3 nominal solar mass parameter GM, in
/// m^3/s^2 (Prša et al. 2016, AJ 152, 41).
pub const SOLAR_MASS_PARAMETER: f64 = 1.327_124_4e20;

/// Definition: IAU 2015 Resolution B3 nominal Earth equatorial radius
/// (Prša et al. 2016, AJ 152, 41). The mean radius (6371 km) is not this.
pub const EARTH_EQUATORIAL_RADIUS: Metre = Metre(6.378_1e6);

/// Definition: IAU 2015 Resolution B3 nominal Earth mass parameter GM, in
/// m^3/s^2 (Prša et al. 2016, AJ 152, 41).
pub const EARTH_MASS_PARAMETER: f64 = 3.986_004e14;

/// Definition: IAU 2015 Resolution B3 nominal Jupiter mass parameter GM, in
/// m^3/s^2 (Prša et al. 2016, AJ 152, 41). Divided by
/// [`EARTH_MASS_PARAMETER`] it gives [`EARTH_MASSES_PER_JUPITER_MASS`].
pub const JUPITER_MASS_PARAMETER: f64 = 1.266_865_3e17;

/// Definition: Jupiter's mass in Earth masses, 317.83: the ratio of the
/// IAU 2015 nominal mass parameters, with no dependence on G.
pub const EARTH_MASSES_PER_JUPITER_MASS: f64 = JUPITER_MASS_PARAMETER / EARTH_MASS_PARAMETER;

/// Source: CODATA 2018 Newtonian constant of gravitation, in
/// m^3 kg^-1 s^-2 (Tiesinga et al. 2021, Rev. Mod. Phys. 93, 025010).
pub const GRAVITATIONAL_CONSTANT: f64 = 6.674_30e-11;

/// Source: CODATA 2018 Stefan-Boltzmann constant, in W m^-2 K^-4
/// (Tiesinga et al. 2021, Rev. Mod. Phys. 93, 025010).
pub const STEFAN_BOLTZMANN: f64 = 5.670_374_419e-8;

/// Definition: the nominal solar mass parameter divided by
/// [`GRAVITATIONAL_CONSTANT`].
pub const SOLAR_MASS: Kilogram = Kilogram(SOLAR_MASS_PARAMETER / GRAVITATIONAL_CONSTANT);

/// Definition: the nominal Earth mass parameter divided by
/// [`GRAVITATIONAL_CONSTANT`].
pub const EARTH_MASS: Kilogram = Kilogram(EARTH_MASS_PARAMETER / GRAVITATIONAL_CONSTANT);

/// Source: Earth's core mass fraction, 0.325 of its mass (Wang,
/// Lineweaver & Ireland 2018, Icarus 299, 460,
/// doi:10.1016/j.icarus.2017.08.024, as quoted by Plotnykov & Valencia
/// 2020, MNRAS 499, 932, arXiv:2010.06480; Zeng, Sasselov & Jacobsen 2016,
/// doi:10.3847/0004-637X/819/2/127, Table 1).
pub const EARTH_CORE_MASS_FRACTION: f64 = 0.325;

/// Source: Mars's core mass fraction, 0.21 (Khan et al. 2023, Nature 622,
/// 718, doi:10.1038/s41586-023-06586-4, as quoted by Skinner, Pudritz &
/// Cloutier 2026, section 3.2). Its abstract's core, radius 1675 ± 30 km
/// and density 6.65 ± 0.1 g/cm³ under a molten silicate layer of about
/// 150 km, weighs 1.31e23 kg, 0.204 (0.19 to 0.22) of Mars's 0.64169e24
/// kg (NASA NSSDC Mars fact sheet). Samuel et al. 2023 (Nature 622, 712,
/// doi:10.1038/s41586-023-06601-8, abstract: 1650 ± 20 km, 6.5 g/cm³)
/// give 0.19. The earlier 1830 ± 40 km core of Stähler et al. 2021
/// (doi:10.1126/science.abi7730), without that layer, gave 0.24, the
/// value legacy-final pinned (#1008).
pub const MARS_CORE_MASS_FRACTION: f64 = 0.21;

/// Source: Callisto's core density, about 2500 kg/m3, iron-free rock with
/// organics (Cascioli et al. 2026, Geophys. Res. Lett. 53, e2025GL120812,
/// doi:10.1029/2025GL120812, their solution with the basins' mascons, of
/// C/MR² 0.345 ± 0.005; second-hand, read in a search extract; Wiki study
/// 126).
pub const CALLISTO_CORE_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(2500.0);

/// Calibration: Callisto's water share, 0.296, the one that gives its mean
/// radius, 2410.3 km (Nimmo et al. 2026, Space Sci. Rev. 222, 50, Table 1),
/// over a core of [`CALLISTO_CORE_DENSITY`] (study 126, section 4). No
/// published share goes with that core.
pub const CALLISTO_WATER_FRACTION: f64 = 0.296;

/// Source: Enceladus's core density, 2300 kg/m3, the middle of 2270 to 2330
/// (Park et al. 2024, JGR Planets 129, e2023JE008054,
/// doi:10.1029/2023JE008054, abstract).
pub const ENCELADUS_CORE_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(2300.0);

/// Calibration: Enceladus's water share, 0.285, the one that gives its mean
/// radius, 252.1 km (NASA Saturnian satellite fact sheet), over a core of
/// [`ENCELADUS_CORE_DENSITY`] (study 126, section 4).
pub const ENCELADUS_WATER_FRACTION: f64 = 0.285;

/// Source: Titan's mass, 1.3452e23 kg = 0.0225 Earth masses (NASA
/// Saturnian satellite fact sheet; JPL Solar System Dynamics).
pub const TITAN_MASS: EarthMass = EarthMass(0.0225);

/// Source: Ganymede's iron core over its iron and rock, 0.085 / (0.085 +
/// 0.46) = 0.156 (Rodriguez-Mozos & Moya 2022, arXiv:2203.01065, Table 5,
/// model column), the split the interior's validation uses. The share of
/// every giant's moon that keeps an iron core (#1657, the user's choice): it
/// also lands Io on 0.371 for the 0.3782 ± 0.0002 measured (Nimmo et al.
/// 2026, Table 1).
pub const GANYMEDE_CORE_MASS_FRACTION: f64 = 0.085 / (0.085 + 0.46);

/// Source: Titan's core radius, 2026 km (Petricca et al. 2025, Nature
/// 648, 556, doi:10.1038/s41586-025-09818-x, Results).
pub const TITAN_CORE_RADIUS: Metre = Metre(2026e3);

/// Source: Titan's core density, 2591 kg/m3, iron-free hydrated rock
/// (same paper; Methods, "Modelling Titan's interior": uniform layers,
/// average properties).
pub const TITAN_CORE_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(2591.0);

/// Definition: Titan's water share, what its core's volume at its density
/// leaves of its mass, `1 - ρc (4/3) π rc³ / M`, about 0.328 (study 89).
pub const TITAN_WATER_FRACTION: f64 = 1.0
    - TITAN_CORE_DENSITY.0 * 4.0 / 3.0
        * std::f64::consts::PI
        * TITAN_CORE_RADIUS.0
        * TITAN_CORE_RADIUS.0
        * TITAN_CORE_RADIUS.0
        / (TITAN_MASS.0 * EARTH_MASS.0);

/// Source: Mercury's core mass fraction, 0.7136 (Skinner, Pudritz &
/// Cloutier 2026, arXiv:2604.15304, from the 1975 km core radius of
/// Genova et al. 2019; read in the interior study's
/// `prototype-report.md`), the value the interior's validation uses.
/// Earlier two-layer fits give a little more: Margot et al. 2018
/// (arXiv:1806.02024, section 5.3, eqs. 21 and 22: Rc/R = 0.8209, ρc/ρ =
/// 1.3344) 0.738, Hauck et al. 2013 (doi:10.1002/jgre.20091: 2020 km,
/// 6980 kg/m³) 0.73. Legacy-final archetypes/mercury-like.toml pinned
/// 0.70, unsourced.
pub const MERCURY_CORE_MASS_FRACTION: f64 = 0.7136;

/// Source: Venus's core mass fraction, 0.30 (Skinner, Pudritz & Cloutier
/// 2026, arXiv:2604.15304, section 3.4: "a slightly lower wCore of 0.3
/// near the median of the distribution reported by Shah et al. (2022)",
/// ApJ 926, 217), the value the interior's validation uses. Venus's
/// moment of inertia, 0.337 ± 0.024 (Margot et al. 2021), is too loose to
/// settle it: their two-layer core of about 3500 km, ± more than 500 km,
/// gives 0.27 to 0.51. Legacy-final archetypes/venus-like.toml pinned
/// 0.31, unsourced.
pub const VENUS_CORE_MASS_FRACTION: f64 = 0.30;

/// Definition: the day of 86 400 SI seconds (IAU and SI).
pub const DAY: Second = Second(86_400.0);

/// Source: Mars's rotation period against the stars, 24.6229 h (NASA Mars
/// Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html,
/// "Sidereal rotation period", read 2026-12-28). Earth's is
/// [`crate::energy_balance::diffusion::EARTH_SIDEREAL_DAY`].
pub const MARS_SIDEREAL_DAY: Second = Second(24.6229 * 3600.0);

/// Source: Venus's rotation period against the stars, 5832.6 h (NASA Venus
/// Fact Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html,
/// "Sidereal rotation period", read 2026-12-29). The sheet's minus sign is
/// the retrograde sense, which the obliquity, 177.36°, carries.
pub const VENUS_SIDEREAL_DAY: Second = Second(5832.6 * 3600.0);

/// Source: Jupiter's rotation period against the stars, 9.9250 h, System III
/// (1965.0) (NASA Jupiter Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html, read
/// 2026-12-29).
pub const JUPITER_SIDEREAL_DAY: Second = Second(9.9250 * 3600.0);

/// Source: the rotation period of Saturn's interior, 10 h 33 min 38 s
/// (+1 min 52 s, -1 min 19 s), from the waves its oscillations raise in the
/// C ring (Mankovich et al. 2019, ApJ 871, 1, arXiv:1805.10286v2,
/// abstract), "significantly faster" than the radio periods; the NASA fact
/// sheet keeps the radio one, 10.656 h (the user's choice, #1535).
pub const SATURN_SIDEREAL_DAY: Second = Second((10.0 * 60.0 + 33.0) * 60.0 + 38.0);

/// Source: Uranus's rotation period, 17.247864 ± 0.000010 h, from its
/// aurorae followed over 2011-2022 (Lamy et al. 2025, Nature Astronomy,
/// doi:10.1038/s41550-025-02492-z, abstract); Voyager 2's was
/// 17.24 ± 0.01 h. Its sense is retrograde, which the obliquity, 97.77°,
/// carries.
pub const URANUS_SIDEREAL_DAY: Second = Second(17.247864 * 3600.0);

/// Source: Neptune's rotation period against the stars, 16.11 h, Voyager
/// 2's radio one (NASA Neptune Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html, read
/// 2026-12-29).
pub const NEPTUNE_SIDEREAL_DAY: Second = Second(16.11 * 3600.0);

/// Definition: days in a Julian year (IAU).
pub const JULIAN_YEAR_DAYS: f64 = 365.25;

/// Definition: the kelvin value of 0 °C, 273.15 K exactly (SI Brochure,
/// 9th edition 2019, § 2.3.1).
pub const ZERO_CELSIUS: f64 = 273.15;

/// Definition: a centimetre per Julian year in metres per second, 0.01 m
/// over [`JULIAN_YEAR_DAYS`] days of [`DAY`].
pub const CENTIMETRE_PER_YEAR: MetrePerSecond = MetrePerSecond(0.01 / (JULIAN_YEAR_DAYS * DAY.0));

/// Definition: years in a gigayear (SI prefix).
pub const YEARS_PER_GYR: f64 = 1e9;

/// Source: Boltzmann constant, 1.380 649e-23 J/K, exact since the SI
/// redefinition of 2019 (CODATA 2018, Tiesinga et al. 2021, Rev. Mod.
/// Phys. 93, 025010; NIST CODATA value `k`).
pub const BOLTZMANN: f64 = 1.380_649e-23;

/// Source: Avogadro constant, 6.022 140 76e23 /mol, exact since the SI
/// redefinition of 2019 (CODATA 2018, Tiesinga et al. 2021, Rev. Mod.
/// Phys. 93, 025010; NIST CODATA value `N_A`).
pub const AVOGADRO: f64 = 6.022_140_76e23;

/// Source: Loschmidt constant `n0 = p0 / (k T0)` at 273.15 K and
/// 101.325 kPa, 2.686 780 111e25 m^-3, exact (CODATA 2018, Tiesinga et al.
/// 2021, Rev. Mod. Phys. 93, 025010; NIST CODATA value `n_0`, read on
/// physics.nist.gov/cuu/Constants/ as `docs/science/radiative-transfer.md`
/// cites it).
pub const LOSCHMIDT: f64 = 2.686_780_111e25;

/// Definition: speed of light in vacuum, 299 792 458 m/s exactly (SI,
/// 17th CGPM 1983).
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// Definition: Planck constant, 6.626 070 15e-34 J s exactly since the SI
/// redefinition of 2019 (CODATA 2022; NIST CODATA value `h`).
pub const PLANCK: f64 = 6.626_070_15e-34;

/// Definition: molar gas constant `R = k N_A`, J/(mol K), exact
/// (CODATA 2018 prints 8.314 462 618... J/(mol K)); the product of
/// [`BOLTZMANN`] and [`AVOGADRO`] to its last digit.
pub const MOLAR_GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// Source: second radiation constant `c2 = h c / k`, 1.438 776 877e-2 m K
/// (exact, CODATA 2018, Tiesinga et al. 2021, Rev. Mod. Phys. 93, 025010;
/// NIST CODATA value `c_2`), here in cm K for wavenumbers in cm^-1, to
/// its printed digits.
pub const SECOND_RADIATION_CONSTANT_CM_K: f64 = 1.438_776_877;

/// Definition: pascals in a bar (exact, SI-accepted unit).
pub const PASCALS_PER_BAR: f64 = 1e5;

/// Definition: metres in a kilometre (exact, SI prefix).
pub const METRES_PER_KILOMETRE: f64 = 1000.0;

/// Definition: millimetres in a metre (exact, SI prefix).
pub const MILLIMETRES_PER_METRE: f64 = 1000.0;

/// Definition: joules in a kiloelectronvolt, a thousand times the
/// elementary charge 1.602 176 634e-19 C, exact since the SI
/// redefinition of 2019 (CODATA 2018, Tiesinga et al. 2021, Rev. Mod.
/// Phys. 93, 025010; NIST CODATA value `e`).
pub const JOULES_PER_KEV: f64 = 1.602_176_634e-16;

/// Source: the electron's mass energy, 510.998 950 00 keV (CODATA 2018,
/// Tiesinga et al. 2021, Rev. Mod. Phys. 93, 025010; NIST CODATA value
/// `m_e c^2`): what each of the two photons of a positron's annihilation
/// at rest carries.
pub const ELECTRON_MASS_ENERGY_KEV: f64 = 510.998_95;

/// Definition: degrees in a half turn, so that a degree is pi/180 rad.
pub const DEGREES_PER_HALF_TURN: f64 = 180.0;

/// Source: IUGG mean radius R1 = (2a + b) / 3 of the GRS80 ellipsoid,
/// 6 371 008.7714 m (Moritz 2000, "Geodetic Reference System 1980",
/// J. Geodesy 74, 128-162; value read on the Wikipedia page of GRS80, which
/// quotes it and cites that paper). Earth's volumetric mean radius is
/// 6 371 000.79 m, 8 m smaller; no law here is sensitive to that.
pub const EARTH_MEAN_RADIUS: Metre = Metre(6_371_008.771_4);

/// Source: the mean density of the Earth, 5 514 kg/m³ (NASA Earth fact
/// sheet).
pub const EARTH_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(5514.0);

/// Definition: IAU 2015 Resolution B3 nominal solar effective temperature,
/// 5772 K (Prša et al. 2016, AJ 152, 41).
pub const SOLAR_EFFECTIVE_TEMPERATURE: Kelvin = Kelvin(5772.0);

/// Source: Pecaut & Mamajek (2013, ApJS 208, 9), mass of G2V, via the
/// legacy star table (`legacy-final` crates/mapgen/src/star.rs).
pub const G2V_MASS: SolarMass = SolarMass(1.00);

/// Source: Pecaut & Mamajek (2013), mass of K0V, via the legacy star
/// table (`legacy-final` crates/mapgen/src/star.rs).
pub const K0V_MASS: SolarMass = SolarMass(0.88);

/// Source: Pecaut & Mamajek (2013), mass of K2V, via the legacy star
/// table (`legacy-final` crates/mapgen/src/star.rs).
pub const K2V_MASS: SolarMass = SolarMass(0.82);

/// Source: the Sun's age, 4.57 Gyr (Bahcall, Serenelli & Basu 2005, ApJ
/// 621, L85); legacy-final archetypes (`age_gyr`) took it for the age of
/// the Solar System.
pub const SOLAR_AGE: Gyr = Gyr(4.57);

/// Source: age of the Universe, 13.8 Gyr (Planck 2018 results VI, A&A 641,
/// A6: 13.787 +/- 0.020 Gyr, TT,TE,EE+lowE+lensing+BAO).
pub const AGE_OF_UNIVERSE: Gyr = Gyr(13.8);

/// Source: the mass of Earth's dry atmosphere, 5.1352e18 kg (Trenberth &
/// Smith 2005, J. Climate 18, 864, doi:10.1175/JCLI-3299.1, abstract).
/// Wiki study 77.
pub const EARTH_DRY_AIR_MASS: Kilogram = Kilogram(5.1352e18);

/// Definition: the weight of Earth's dry air, bar, `m g / (4 π R²)` as
/// the model weighs a gas ([`EARTH_N2_WEIGHT`]): [`EARTH_DRY_AIR_MASS`]
/// on [`STANDARD_GRAVITY`] over a sphere of [`EARTH_MEAN_RADIUS`], about
/// 0.987 31 bar. The total of the engines' Earth air
/// (`balance::EARTH_DRY_AIR`). Wiki study 77.
pub const EARTH_DRY_AIR_WEIGHT: Bar = Bar(EARTH_DRY_AIR_MASS.0 * STANDARD_GRAVITY.0
    / (4.0 * std::f64::consts::PI * EARTH_MEAN_RADIUS.0 * EARTH_MEAN_RADIUS.0)
    / PASCALS_PER_BAR);

/// Source: the weight of Earth's N2 today, 0.746 bar, `m g / (4 π R²)` as
/// the model weighs a gas: N2 is 78.08 % of dry air by volume, O2 20.95 %,
/// Ar 9340 ppm and CO2 420 ppm (NASA Earth Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html, read
/// 2026-12-09), so 75.51 % by mass (molar masses 28.0134, 31.9988, 39.948
/// and 44.0095 g/mol) of the dry air's 5.1352e18 kg (Trenberth & Smith
/// 2005, J. Climate 18, 864, doi:10.1175/JCLI-3299.1), at 9.80665 m/s²
/// over a sphere of 6371 km. Study 23 part 5 and Wiki study 74.
pub const EARTH_N2_WEIGHT: Bar = Bar(0.746);

/// Source: the weight of Earth's CO2 today, 6.30e-4 bar: 420 ppm by
/// volume of dry air (NASA Earth Fact Sheet, read 2026-12-09), by mass
/// 420e-6 × 44.0095 / 28.968, of the dry air's 5.1352e18 kg weighed as
/// [`EARTH_N2_WEIGHT`] is. Wiki study 74.
pub const EARTH_CO2_WEIGHT: Bar = Bar(6.30e-4);

/// Source: Mars's surface pressure, 6.36 mbar at its mean radius, 4.0 to
/// 8.7 mbar with the seasons (NASA Mars Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html, read
/// 2026-12-09). Wiki study 74.
pub const MARS_SURFACE_PRESSURE: Bar = Bar(6.36e-3);

/// Source: Titan's surface pressure, 1.467 bar (Fulchignoni et al. 2005,
/// Nature 438, 785, doi:10.1038/nature04314).
pub const TITAN_SURFACE_PRESSURE: Bar = Bar(1.467);

/// Source: Titan's CH4 at the surface, 5.65 % by volume (Niemann et al.
/// 2010, J. Geophys. Res. 115, E12006, doi:10.1029/2010JE003659), the
/// rest N2 (98.4 % N2 in the lower stratosphere, Niemann et al. 2010 as
/// Scherf et al. 2020 quote it; the traces are left out).
pub const TITAN_METHANE_BY_VOLUME: f64 = 0.0565;

/// Definition: Titan's N2 as a weight, about 1.418 bar: the chain's
/// partial pressures are weights (`column_pressure`, study 23), so the
/// measured pressure [`TITAN_SURFACE_PRESSURE`] times the mass share of
/// N2 in an air of [`TITAN_METHANE_BY_VOLUME`] CH4,
/// `(1 - x) M_N2 / ((1 - x) M_N2 + x M_CH4)`, with the molar masses of
/// `science::radiation::gases`. The surface's composition stands for the
/// column's (study 28 of the Wiki).
pub const TITAN_N2: Bar = Bar(TITAN_SURFACE_PRESSURE.0
    * (1.0 - TITAN_METHANE_BY_VOLUME)
    * N2_MOLAR_MASS
    / ((1.0 - TITAN_METHANE_BY_VOLUME) * N2_MOLAR_MASS + TITAN_METHANE_BY_VOLUME * CH4_MOLAR_MASS));

/// Source: Titan's lakes and seas hold over 7e4 km³ of liquid, about a
/// metre over the globe, and the air's methane about 6 m of precipitable
/// liquid, so the seas hold about a sixth of the air's methane (Birch et
/// al. 2025, arXiv:2502.02556, § III.1, citing Hayes 2016, Annu. Rev.
/// Earth Planet. Sci. 44, 57, doi:10.1146/annurev-earth-060115-012247,
/// and Tokano et al. 2006, Nature 442, 432, doi:10.1038/nature04948). A
/// ratio of liquid volumes, not of methane: the sea volume is a lower
/// bound, though the seas also hold dissolved N₂ and some ethane.
pub const TITAN_SEAS_PER_AIR: f64 = 1.0 / 6.0;

/// Definition: the methane seen on Titan, its air's by weight
/// ([`TITAN_SURFACE_PRESSURE`] less [`TITAN_N2`], 0.049 bar) and its
/// seas' ([`TITAN_SEAS_PER_AIR`] of it), about 0.057 bar: the stock the
/// young methane pulse is fitted on
/// (`science::photochemistry::METHANE_PULSE_SHARE`, study 89 § 10; see
/// *Titan's methane stock* in `docs/science/planet-atmospheres.md`).
pub const TITAN_METHANE_SEEN: Bar =
    Bar((TITAN_SURFACE_PRESSURE.0 - TITAN_N2.0) * (1.0 + TITAN_SEAS_PER_AIR));

/// Source: Venus's surface pressure, 92 bar (NASA Venus Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html, read
/// 2026-12-09).
/// Wiki study 74.
pub const VENUS_SURFACE_PRESSURE: Bar = Bar(92.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masses_from_mass_parameters_match_the_published_masses() {
        // Published: Sun 1.98847e30 kg (CODATA/IAU), Earth 5.9722e24 kg.
        assert!((SOLAR_MASS.0 / 1.988_47e30 - 1.0).abs() < 1e-4);
        assert!((EARTH_MASS.0 / 5.972_2e24 - 1.0).abs() < 1e-4);
    }

    /// Definition: exact SI 2019 value of the Planck constant, J s.
    const PLANCK: f64 = 6.626_070_15e-34;
    /// Definition: exact SI value of the speed of light, m/s.
    const LIGHT_SPEED: f64 = 299_792_458.0;

    fn close(value: f64, published: f64, tolerance: f64) {
        assert!(
            (value / published - 1.0).abs() < tolerance,
            "{value} against {published}"
        );
    }

    #[test]
    fn mars_core_fraction_follows_from_khan_2023_core() {
        /// Source: Khan et al. 2023, Nature 622, 718, abstract: core radius
        /// 1675 ± 30 km, m.
        const RADIUS: f64 = 1.675e6;
        /// Source: Khan et al. 2023, abstract: core density 6.65 g/cm³, kg/m³.
        const DENSITY: f64 = 6650.0;
        /// Source: NASA NSSDC Mars fact sheet, Mars's mass, kg.
        const MARS_MASS: f64 = 0.64169e24;
        let core = 4.0 / 3.0 * std::f64::consts::PI * RADIUS.powi(3) * DENSITY;
        close(MARS_CORE_MASS_FRACTION, core / MARS_MASS, 0.05);
    }

    #[test]
    fn every_constant_matches_its_published_value() {
        let rows: [(&str, f64, f64); 8] = [
            // Source: IAU 2012 Resolution B2, exact.
            ("ASTRONOMICAL_UNIT", ASTRONOMICAL_UNIT.0, 149_597_870_700.0),
            // Source: IAU 2015 Resolution B3, nominal solar radius.
            ("SOLAR_RADIUS", SOLAR_RADIUS.0, 6.957e8),
            // Source: IAU 2015 Resolution B3, nominal solar luminosity.
            ("SOLAR_LUMINOSITY", SOLAR_LUMINOSITY.0, 3.828e26),
            // Source: IAU 2015 Resolution B3, nominal irradiance.
            ("SOLAR_IRRADIANCE", SOLAR_IRRADIANCE.0, 1361.0),
            // Source: IAU 2015 Resolution B3, nominal GM_sun.
            ("SOLAR_MASS_PARAMETER", SOLAR_MASS_PARAMETER, 1.327_124_4e20),
            // Source: IAU 2015 Resolution B3, nominal equatorial radius.
            (
                "EARTH_EQUATORIAL_RADIUS",
                EARTH_EQUATORIAL_RADIUS.0,
                6.378_1e6,
            ),
            // Source: IAU 2015 Resolution B3, nominal GM_earth.
            ("EARTH_MASS_PARAMETER", EARTH_MASS_PARAMETER, 3.986_004e14),
            // Source: CODATA 2018, G.
            (
                "GRAVITATIONAL_CONSTANT",
                GRAVITATIONAL_CONSTANT,
                6.674_30e-11,
            ),
        ];
        for (name, value, published) in rows {
            assert_eq!(value, published, "{name}");
        }
    }

    #[test]
    fn the_stefan_boltzmann_constant_follows_from_k_h_and_c() {
        // sigma = 2 pi^5 k^4 / (15 h^3 c^2), computed from the exact SI
        // 2019 values, independently of the stored number.
        let sigma = 2.0 * std::f64::consts::PI.powi(5) * BOLTZMANN.powi(4)
            / (15.0 * PLANCK.powi(3) * LIGHT_SPEED.powi(2));
        close(STEFAN_BOLTZMANN, sigma, 1e-9);
    }

    #[test]
    fn the_gas_and_radiation_constants_follow_from_k_h_and_c() {
        close(MOLAR_GAS_CONSTANT, BOLTZMANN * AVOGADRO, 1e-15);
        // h c / k, in m K, converted to cm K.
        let c2_cm_k = PLANCK * LIGHT_SPEED / BOLTZMANN * 100.0;
        close(SECOND_RADIATION_CONSTANT_CM_K, c2_cm_k, 1e-9);
    }

    /// A consistency check between the stored irradiance and luminosity,
    /// not a published value: the flux of the nominal Sun at 1 au.
    #[test]
    fn one_earth_flux_is_the_solar_luminosity_spread_over_one_au() {
        let l = SOLAR_LUMINOSITY.0;
        let a = ASTRONOMICAL_UNIT.0;
        let s = l / (4.0 * std::f64::consts::PI * a * a);
        assert!((s / SOLAR_IRRADIANCE.0 - 1.0).abs() < 1e-3);
    }
}
