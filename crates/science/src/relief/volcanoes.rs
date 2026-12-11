//! Volcanism and the shape of volcanoes: how much of a surface the
//! planet's heat makes volcanic, and the shapes real cones span (the
//! draw of a cone's size is the world crate's volcano pass,
//! `world/src/relief/passes.rs`).
//!
//! Values and their citations: the relief study,
//! `docs/superpowers/studies/2026-11-22-relief/volcanoes.md`, and its
//! calibration list (`README.md#final-calibration-list`).

use crate::constants::{MARS_SURFACE_GRAVITY, STANDARD_GRAVITY};
use crate::units::{Fraction, FractionOutOfRange, Metre, Watt, WattPerSquareMetre};
use std::f64::consts::PI;

/// Source: Earth's mean surface heat flux, 0.087 W/m², from 44.2 TW over
/// its surface (Pollack, Hurter & Johnson 1993, doi:10.1029/93RG01249).
pub const EARTH_HEAT_FLUX: WattPerSquareMetre = WattPerSquareMetre(0.087);

/// Source: Io's flux, where volcanism is total: the heat flux of a
/// heat-pipe planet, 2.5 W/m², Io's, "about 40 times Earth's heat flux"
/// carried through volcanism (Moore & Webb 2013, p. 501,
/// doi:10.1038/nature12473): the flux at which volcanism is total.
pub const FULL_VOLCANISM_FLUX: WattPerSquareMetre = WattPerSquareMetre(2.5);

/// Calibration: volcanic intensity at [`EARTH_HEAT_FLUX`], 0.5, the
/// legacy's (the middle of the range its worlds drew from). Searched and
/// not found: a law from heat flux to volcanic surface share or cone
/// density (Kite et al. 2009, Crisp 1984, Moore & Webb 2013, Kankanamge &
/// Moore 2019; relief study, calibration 2,
/// `docs/superpowers/studies/2026-11-22-relief/volcanoes.md#heat-flux-to-volcanic-intensity-no-law`).
pub const EARTH_VOLCANIC_INTENSITY: f64 = 0.5;

/// Mean heat flux through the surface of a body of radius `radius` that
/// loses `total`: `total / 4πR²`.
pub fn heat_flux(total: Watt, radius: Metre) -> WattPerSquareMetre {
    WattPerSquareMetre(total.0 / (4.0 * PI * radius.0 * radius.0))
}

/// Volcanic intensity, from 0 (no volcanism) to 1 (a heat pipe), of a
/// surface losing `flux`. Calibration (relief study, calibration 2): a
/// power law `I = 0.5 (F / F⊕)^k` through Earth's flux at
/// [`EARTH_VOLCANIC_INTENSITY`] and [`FULL_VOLCANISM_FLUX`] at 1,
/// `k = ln 2 / ln(2.5 / 0.087) = 0.206`, capped at 1. The legacy's square
/// root reached 1 at four times Earth's flux, below the heat pipe; no law
/// is published (see [`EARTH_VOLCANIC_INTENSITY`]).
///
/// # Errors
///
/// [`FractionOutOfRange`] for a NaN or an infinite `flux`.
pub fn volcanic_intensity(flux: WattPerSquareMetre) -> Result<Fraction, FractionOutOfRange> {
    if !flux.0.is_finite() {
        return Err(FractionOutOfRange(flux.0));
    }
    if flux.0 <= 0.0 {
        return Ok(Fraction::new(0.0).expect("zero is a fraction"));
    }
    let exponent =
        (1.0 / EARTH_VOLCANIC_INTENSITY).ln() / (FULL_VOLCANISM_FLUX.0 / EARTH_HEAT_FLUX.0).ln();
    let intensity = EARTH_VOLCANIC_INTENSITY * (flux.0 / EARTH_HEAT_FLUX.0).powf(exponent);
    Fraction::clamped(intensity)
}

/// Source: aspect of a volcano, its height over its basal width, "mostly
/// from 0.01 to 0.1" over 158 shield volcanoes (Grosse & Kervyn 2018,
/// doi:10.1016/j.geomorph.2017.12.017).
pub const CONE_ASPECT: (f64, f64) = (0.01, 0.1);

/// Source: volume of a volcano, "from 0.1 to >1000 km³", in cubic metres
/// (Grosse & Kervyn 2018, as [`CONE_ASPECT`]).
pub const CONE_VOLUME: (f64, f64) = (0.1e9, 1000e9);

/// Source: the tallest a volcano stands at standard gravity, 8.4 km:
/// Olympus Mons's relief, "almost 22 km" (Plescia 2004,
/// doi:10.1029/2002JE002031), scaled by Mars's mean surface gravity
/// ([`MARS_SURFACE_GRAVITY`], NASA Mars fact sheet) over standard gravity, relief standing as one over gravity
/// (Weisskopf 1975). Mauna Loa's 9 km from the sea floor agrees.
pub const CONE_HEIGHT_MAX: Metre = Metre(22e3 * MARS_SURFACE_GRAVITY.0 / STANDARD_GRAVITY.0);

#[cfg(test)]
#[path = "volcanoes_tests.rs"]
mod tests;
