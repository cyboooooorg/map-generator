//! Earth's inputs shared by the tests of the energy balance (the seasonal
//! profile and the water cycle that reads it).

use super::annual::Annual;
use crate::constants::{DAY, JULIAN_YEAR_DAYS};
use crate::energy_balance::diffusion::D_E;
use crate::radiation::test_points::{EARTH_B, EARTH_CO_ALBEDOS, EARTH_Q};
use crate::units::{Fraction, Second, WattPerSquareMetre, WattPerSquareMetreKelvin};

/// Source: Earth's obliquity at J2000, 23.439° (IAU 2006 precession,
/// Capitaine et al. 2003), rounded to 23.44° as in the insolation tests.
pub(crate) const EARTH_TILT: f64 = 23.44;

/// Source: Earth's global-mean surface temperature of the fit, K (study
/// 42, § 4).
pub(crate) const EARTH_MEAN: f64 = 288.0;

/// Definition: a sea share of the land-and-sea tests, Earth's 0.71
/// rounded.
pub(crate) const OCEAN: f64 = 0.7;

pub(crate) fn fraction(x: f64) -> Fraction {
    Fraction::new(x).expect("a fraction")
}

pub(crate) fn earth_year() -> Second {
    Second(JULIAN_YEAR_DAYS * DAY.0)
}

/// Earth's annual balance of the tests on an orbit of eccentricity `e`:
/// [`EARTH_Q`] raised by the orbit's mean distance factor, [`EARTH_B`],
/// [`D_E`] and [`EARTH_CO_ALBEDOS`].
pub(crate) fn earth_annual(e: f64) -> Annual {
    Annual {
        q: WattPerSquareMetre(EARTH_Q / (1.0 - e * e).sqrt()),
        b: WattPerSquareMetreKelvin(EARTH_B),
        d: D_E,
        free: fraction(EARTH_CO_ALBEDOS.0),
        ice: fraction(EARTH_CO_ALBEDOS.1),
        reach: fraction(1.0),
    }
}
