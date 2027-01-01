//! The albedo of the exposed water ice of an airless ice crust, from the
//! age of its surface and the body's rock.
//!
//! Ported from `legacy-final` (`planet/albedo.rs`, `icy_unit_albedo`)
//! without its plume fallout; see `docs/science/planet-atmospheres.md`,
//! "Icy albedo from surface age".

use super::cover::{REGOLITH_ALBEDO, share};
use crate::craters::crater_density;
use crate::units::{Fraction, Gyr};

/// Calibration: the albedo of clean, fine-grained water ice, 0.85,
/// legacy's: brighter than Enceladus's Bond albedo, 0.76 +- 0.03 (Li et
/// al. 2023, *Icarus* 394, 115429) or 0.81 +- 0.04 (Howett et al. 2010,
/// as Li et al. quote it), whose ice holds some dust.
const CLEAN_ICE_ALBEDO: f64 = 0.85;

/// Calibration: the rock dust in a fresh ice, as a share of its grains,
/// per unit of the body's rock-to-ice mass ratio, 0.006, legacy's, set on
/// Europa's Bond albedo, 0.64 +- 0.06 (arXiv:2604.14374). No source gives
/// the dust of a young ice from the body's composition.
const DUST_PER_ROCK_TO_ICE: f64 = 0.006;

/// Calibration: the rock share of a body from which a dark lag ends up
/// covering the whole of an old ice, 0.5, legacy's, from a Callisto of 45
/// to 55 % of water (29.6 % since #1407, covered whole all the same): with less rock it covers less, in proportion. The
/// whole cover is the user's choice (2026-12-31, #560), set on Callisto's
/// Bond albedo, 0.11, the regolith's own (Squyres & Veverka 1982,
/// *Icarus* 52, 117, doi:10.1016/0019-1035(82)90172-5, abstract).
const LAG_ROCK_SHARE: f64 = 0.5;

/// Calibration: the craters of 1 km or more per km2 over which the lag
/// reaches `1 - 1/e` of its cover, 0.0025 (the user's choice, 2026-12-31,
/// #560), set on Ganymede's Bond albedo, 0.35 (Squyres & Veverka 1982,
/// abstract), over its two terrains. Searched and not found: a published
/// law of an ice's albedo with its age.
const LAG_CRATERS_PER_KM2: f64 = 0.0025;

/// Definition: the single-scattering albedo of the isotropic scatterers
/// whose half-space reflects `albedo`, the inverse of
/// [`diffusive_albedo`].
fn single_scattering(albedo: f64) -> f64 {
    let gamma = (1.0 - albedo) / (1.0 + albedo);
    1.0 - gamma * gamma
}

/// The diffusive reflectance of a half-space of isotropic scatterers of
/// single-scattering albedo `w`, `(1 - g) / (1 + g)` with `g = sqrt(1 - w)`
/// (Hapke 1981, *J. Geophys. Res.* 86, 3039,
/// doi:10.1029/JB086iB04p03039, from memory), taken as the Bond albedo.
fn diffusive_albedo(w: f64) -> f64 {
    let gamma = (1.0 - w).max(0.0).sqrt();
    (1.0 - gamma) / (1.0 + gamma)
}

/// Bond albedo of a unit of exposed water ice last renewed `age` ago, on
/// a body whose rock is `rock` of its mass:
///
/// - its fresh ice is an intimate mix of clean ice
///   ([`CLEAN_ICE_ALBEDO`]) and rock dust at [`REGOLITH_ALBEDO`], the dust
///   [`DUST_PER_ROCK_TO_ICE`] times the rock-to-ice ratio: the
///   single-scattering albedos mix by grain;
/// - a dark lag at [`REGOLITH_ALBEDO`] covers patches of it, `min(1, rock /
///   LAG_ROCK_SHARE) * (1 - exp(-N / LAG_CRATERS_PER_KM2))` of the unit,
///   `N` the craters a lunar surface that old holds ([`crater_density`]).
pub fn icy_albedo(age: Gyr, rock: Fraction) -> Fraction {
    let rock = rock.get();
    // No ice left: all dust, the limit of the ratio.
    let dust = (DUST_PER_ROCK_TO_ICE * rock / (1.0 - rock).max(f64::MIN_POSITIVE)).min(1.0);
    let fresh = diffusive_albedo(
        (1.0 - dust) * single_scattering(CLEAN_ICE_ALBEDO)
            + dust * single_scattering(REGOLITH_ALBEDO),
    );
    let craters = crater_density(age);
    let lag = (rock / LAG_ROCK_SHARE).min(1.0) * (1.0 - (-craters / LAG_CRATERS_PER_KM2).exp());
    share((1.0 - lag) * fresh + lag * REGOLITH_ALBEDO)
}

#[cfg(test)]
#[path = "icy_albedo_tests.rs"]
mod tests;
