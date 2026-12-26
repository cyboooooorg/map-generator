//! The starlight a hazy body intercepts beyond its solid disc (issue
//! #1402, Wiki study 87 § 10, `docs/science/radiative-transfer.md`, "The
//! light a hazy disc intercepts"): the haze's limb stands far above the
//! ground, so the disc it holds up to the star is wider than the sphere
//! its column radiates from.

use std::f64::consts::PI;

use super::gases::{CH4_MOLAR_MASS, N2_MOLAR_MASS, PartialPressures};
use super::haze::{GRID_TOP_KM, SCALE_HEIGHT_KM, altitude_km, depth_above};
use super::veils::haze;
use crate::constants::{GRAVITATIONAL_CONSTANT, SOLAR_IRRADIANCE, TITAN_METHANE_BY_VOLUME};
use crate::units::{Metre, MetrePerSecondSquared, WattPerSquareMetre};

#[cfg(test)]
#[path = "limb_tests.rs"]
mod tests;

/// Source: the wavelength, m, the limb is read at, 0.48 µm, the Sun's
/// peak (Li et al. 2011, *Geophys. Res. Lett.* 38, L23201,
/// doi:10.1029/2011GL050053, p. 5: "the radius of the limb of Titan for
/// the wavelength of Sun's peak radiation (~0.48 µm)").
const LIMB_WAVELENGTH_M: f64 = 0.48e-6;

/// Calibration: C12 of Wiki study 87, the user's choice of 2026-12-24:
/// the radius of Titan's limb, km, 2825: the one Li et al. 2011 (as
/// [`LIMB_WAVELENGTH_M`]) take for the light Titan absorbs, after
/// Tomasko & Smith 1982 and Smith 1980. Searched: Smith 1980's own radii
/// put it 49 km higher and the radius of Titan's transits (Robinson et
/// al. 2014, *PNAS* 111, 9042) 81 km higher; no source says which
/// tangent optical depth the photometric limb is.
const TITAN_LIMB_KM: f64 = 2825.0;

/// Source: Titan's mean radius, km (JPL Solar System Dynamics, Planetary
/// Satellite Physical Parameters: 2574.76).
pub(crate) const TITAN_RADIUS_KM: f64 = 2574.76;

/// Source: Titan's surface gravity, m/s², `G M / R²` from its mass,
/// 1345.5e20 kg, and mean radius, 2575 km (NASA Saturnian Satellite Fact
/// Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/saturniansatfact.html).
const TITAN_GRAVITY: f64 = GRAVITATIONAL_CONSTANT * 1345.5e20 / (2575e3 * 2575e3);

/// Source: Titan's distance to the Sun, au: Saturn's semi-major axis,
/// 9.57 (NASA Saturn Fact Sheet).
const TITAN_ORBIT_AU: f64 = 9.57;

/// Definition: the mean light at the top of Titan's air, W/m², the solar
/// irradiance over 4 at [`TITAN_ORBIT_AU`]: 3.715.
pub(crate) const TITAN_INSOLATION: f64 =
    SOLAR_IRRADIANCE.0 / 4.0 / (TITAN_ORBIT_AU * TITAN_ORBIT_AU);

/// Calibration: C13 of Wiki study 87, the user's choice of 2026-12-24:
/// the height, km, Titan's column radiates from, 78: the mean area of
/// the spheres each layer radiates from, weighted by what it sends to
/// space, on this column with Huygens's temperatures (78.3 km measured
/// on 2026-12-24, 79.4 km on the climate's grid; 76.7 km since
/// #1451, a factor on Titan's light of 1.135 instead of 1.134, and
/// 77.7 km on that grid: 78 kept, the user's decision of 2026-12-26).
/// Searched: no source gives the emission's mean radius.
const TITAN_EMISSION_KM: f64 = 78.0;

/// Definition: metres in a kilometre.
const M_PER_KM: f64 = 1e3;

/// Definition: the halvings of the limb's bracket: 1122 km over 2⁴⁰ is
/// 1 µm.
const HALVINGS: usize = 40;

/// The optical depth along the line that grazes a haze at `z_km` over a
/// body of radius `radius_km`, whose vertical depth above is `depth` and
/// whose scale height is `scale_km`: `τ √(2π (R + z) / H)` (Fortney 2005,
/// *MNRAS* 364, 649, doi:10.1111/j.1365-2966.2005.09587.x, Eq. 6; Robinson
/// et al. 2014, *PNAS* 111, 9042, doi:10.1073/pnas.1403473111, Eq. 8).
fn tangent_depth(depth: f64, radius_km: f64, z_km: f64, scale_km: f64) -> f64 {
    depth * (2.0 * PI * (radius_km + z_km) / scale_km).sqrt()
}

/// The factor on the starlight a body absorbs per unit area of its
/// column, for the light its haze intercepts beyond its solid disc:
/// `((R + z_L) / (R + z_e))²`, `z_L` the height of the haze's limb and
/// `z_e` that its column radiates from, over the ground. 1 exactly
/// without haze ([`super::veils`]'s strength of `gases`), never under 1.
///
/// `insolation` is the mean light at the top of its air before any
/// albedo, `S / 4`.
///
/// Calibration (C14 of Wiki study 87, the user's choice of 2026-12-24;
/// searched: no source gives another hazy world's limb): the haze is
/// laid in pressure on Titan's profile ([`super::haze`]), and
/// - the limb is where the line grazing the haze has the optical depth
///   it has at Titan's limb ([`TITAN_LIMB_KM`]), so a thinner haze's
///   sits lower;
/// - each height is Titan's times `(T / T_Titan) (g_Titan / g)
///   (M_Titan / M)`, the ratio of the scale heights, `T` the equilibrium
///   temperature without albedo (it does not depend on the climate being
///   solved), `M` the dry air's mean molar mass;
/// - both are counted from the pressure of the body's ground in Titan's
///   profile, an air thicker than Titan's from Titan's ground.
///
/// Page: `docs/science/radiative-transfer.md`, "The light a hazy disc
/// intercepts".
pub fn hazy_disc(
    gases: &PartialPressures,
    insolation: WattPerSquareMetre,
    radius: Metre,
    gravity: MetrePerSecondSquared,
) -> f64 {
    let strength = haze(gases);
    if strength <= 0.0 {
        return 1.0;
    }
    let dry = PartialPressures { h2o: 0.0, ..*gases };
    let titan_mass =
        (1.0 - TITAN_METHANE_BY_VOLUME) * N2_MOLAR_MASS + TITAN_METHANE_BY_VOLUME * CH4_MOLAR_MASS;
    let stretch = (insolation.0.max(0.0) / TITAN_INSOLATION).powf(0.25)
        * (TITAN_GRAVITY / gravity.0)
        * (titan_mass / dry.molar_mass());
    let radius_km = radius.0 / M_PER_KM;
    if !(stretch > 0.0 && stretch.is_finite() && radius_km > 0.0) {
        return 1.0;
    }
    let ground = altitude_km(dry.total());
    let height = |z: f64| stretch * (z - ground).max(0.0);
    let limb_of_titan = TITAN_LIMB_KM - TITAN_RADIUS_KM;
    let limb_depth = tangent_depth(
        depth_above(LIMB_WAVELENGTH_M, limb_of_titan),
        TITAN_RADIUS_KM,
        limb_of_titan,
        SCALE_HEIGHT_KM,
    );
    let clear = |z: f64| {
        let depth = strength * depth_above(LIMB_WAVELENGTH_M, z);
        tangent_depth(depth, radius_km, height(z), stretch * SCALE_HEIGHT_KM) <= limb_depth
    };
    let mut low = TITAN_EMISSION_KM.max(ground);
    if clear(low) {
        return 1.0;
    }
    let mut high = GRID_TOP_KM;
    for _ in 0..HALVINGS {
        let mid = 0.5 * (low + high);
        if clear(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    ((radius_km + height(high)) / (radius_km + height(TITAN_EMISSION_KM))).powi(2)
}
