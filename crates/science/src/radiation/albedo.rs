//! The shortwave budget: where the star's light goes on a body whose
//! ground albedo, water cloud cover and sulphuric deck are given (ported
//! from `legacy-final`'s `planet/albedo.rs`, `paths_through` and the part
//! of `shortwave_budget` after the surface cover, which comes with the
//! global climate).
//!
//! The air alone (its haze, its Rayleigh depth and its column) sets the
//! light's paths ([`Paths`]); the ground and the clouds under them are
//! one cheap sum over the paths. The climate asks for the albedo of the
//! same air many times while its cover settles, so the caller keeps the
//! last airs' paths in a [`ShortwaveCache`].

use super::column::{Profile, levels, levels_under};
use super::gases::PartialPressures;
use super::rayleigh::rayleigh_depth_550;
use super::shortwave::{Air, HEMISPHERE_BEAMS, INSOLATION_WEIGHTED_COS, Paths, TopLight};
use super::starlight::{StarBands, star_bands};
use super::upper::UpperProfile;
use super::veils::{DECK_ALBEDO, HAZE_ABSORPTION, HAZE_ALBEDO, haze};
use crate::units::{Dex, DobsonUnit, Fraction, Kelvin, MetrePerSecondSquared};

#[cfg(test)]
#[path = "albedo_tests.rs"]
pub(crate) mod tests;

/// Calibration: albedo of the tops of a water cloud layer, as the
/// reflectance of the cloud cover's share of the disc, 0.323. Fitted on
/// Earth's Bond albedo, 0.293 (CERES; Stephens et al. 2015,
/// doi:10.1002/2014RG000449; Kato et al. 2018,
/// doi:10.1175/JCLI-D-17-0523.1, give 0.2915), by bisection to three
/// digits (0.32069 before rounding; 0.29314 with 0.321) over Earth's
/// inputs as the climate takes them: the ground its own cover gives it at
/// 288 K, 0.1448 (one ocean, Earth's obliquity, the ice of its annual
/// energy balance profile weighted by sunlight: `surface::cover`,
/// `surface::ground_albedo`), its dry air with 400 ppm of CO₂ at 77 %
/// relative humidity over 288 K (Manabe & Wetherald 1967) and the 300 DU
/// of ozone its O₂ holds ([`super::ozone::ozone_column`]), the cloud
/// cover the law gives it, 0.682 ([`super::clouds::cloud_cover`]),
/// standard gravity and the Sun at 5772 K and solar metallicity from the
/// table of spectra ([`super::starlight::star_bands`]).
///
/// Refitted twice for issue #851. With the ozone laid in every layer of
/// the column and the albedo lit by the direct beam at the
/// insolation-weighted zenith angle, Earth fell to 0.29137 under 0.322
/// and the fit gave 0.32566, kept 0.326. The albedo then went back to
/// diffuse light at the top, the set-up of a Bond albedo (the beam's
/// single angle biases it, Wiki study 34, issue #727), the heating
/// staying under the beam ([`super::shortwave::Paths::budget`]): Earth
/// rose to 0.29535 under 0.326, and the fit gave 0.32069, kept 0.321.
/// Before #851 the fit was 0.32233, kept 0.322, over a ground of 0.1445
/// (the cover of the 42 K ice line, before #796).
///
/// Refitted for issue #877 (Wiki study 47), when the table's ultraviolet
/// below 320 nm was corrected to measured stars: Earth rose to 0.29471
/// under 0.321, and 0.317 gives 0.29294 (0.315 gave 0.29205, 0.318
/// 0.29338); decided by the user on 2026-12-02.
///
/// Refitted for issue #955, when O₂, CH₄ and ozone's lines entered the
/// shortwave (more light taken by the air): Earth fell to 0.29027 under
/// 0.317; 0.322 gives 0.29248, 0.323 0.29292 and 0.324 0.29336, a fit
/// of 0.3232, kept 0.323; decided by the user on 2026-12-06. Measured
/// again on the shortwave table's nine g-points (same day): 0.29248,
/// 0.29292 and 0.29337, the same fit. Once ozone's lines took the ozone
/// above the column's top level (same day), Earth went from 0.2929247 to
/// 0.2929210 under 0.323: the same fit.
///
/// Refitted with ozone's shortwave (issues #653 and #705, Wiki study 34),
/// over the climate's own ground rather than CERES's clear-sky surface,
/// 0.122 (Kato et al. 2018, Table 5), as decided by the user on
/// 2026-11-25: fitted over 0.122, the climate's Earth came out at 0.304
/// whatever absorbers the air held. It was 0.296 (fitted over 0.122
/// without ozone, under the table's Sun, issue #655, study 35), and 0.276
/// under the black-body Sun before; the legacy took 0.252, fitted on 0.30
/// over its own cover. What was searched and not found: a single cloud
/// reflectance for a one-column model, which no observation gives (a
/// thick cloud reflects 0.5 to 0.7; Earth's cover counts thin clouds
/// too).
///
/// The fit absorbed five errors of the port, in clear-sky albedo against
/// the observed sky, and absorbs four since #955: its O₂ bands, missing
/// when it was first fitted, made it brighter (issue #653, about +0.002);
/// they are in since #955, whose refit removes them. The four left: the
/// table's Sun against the measured one made it
/// brighter (about +0.0023, Wiki study 35; −0.0002 since issue #877); the two-stream layer's
/// Rayleigh reflection makes it darker (about −0.0028 against an exact
/// column, issue #727); the aerosols' reflection it does not carry makes
/// it darker (about 0.017, a documented departure,
/// `docs/science/ozone.md`); and Earth's column at 77 % holds 1.735 cm of
/// water, what one column needs for the observed field's outgoing
/// longwave, where its absorbed sunlight would need about 2.4 cm (about
/// 0.0025 of Bond albedo, brighter; Wiki study 33, issue #654). The
/// clouds' reflectance makes up the rest: refit it when any of these
/// lands. Checked under the upper atmosphere the climate's column settles
/// to (issue #916): Earth's Bond albedo on this fit's air moves from
/// 0.29294 to 0.29304, under the fit's three digits, so it is kept. See
/// `docs/science/radiative-transfer.md`, "The cloud's water, the deck and
/// the haze", and `docs/science/ozone.md`, "Calibrations".
pub(crate) const CLOUD_ALBEDO: f64 = 0.323;

/// Definition: airs a [`ShortwaveCache`] remembers, the legacy memo's size
/// (a numerical choice with no source: audit, Wiki study 19).
const REMEMBERED_AIRS: usize = 32;

/// The inputs of an air's paths, as bits: the eight partial pressures,
/// its ozone column, the surface temperature, the gravity, and the star's
/// temperature and metallicity.
type AirKey = [u64; 13];

/// What lies under the air: the ground's albedo, the share of the sky
/// under water clouds, and the share of the disc under a sulphuric deck
/// ([`super::veils::sulphuric_deck`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Underneath {
    /// Albedo of the ground (its ocean, land, ice and frost together).
    pub ground: Fraction,
    /// Share of the sky under water clouds
    /// ([`super::clouds::cloud_cover`]).
    pub clouds: Fraction,
    /// Share of the disc under a sulphuric acid deck.
    pub deck: Fraction,
}

/// Where the star's light goes, as shares of it: reflected to space (the
/// Bond albedo) and absorbed by the air; the ground absorbs the rest.
/// What the air absorbs is absorbed by the planet: the climate takes only
/// the reflected light out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShortwaveBudget {
    /// Share of the light reflected to space.
    pub bond_albedo: Fraction,
    /// Share of the light absorbed by the air (its gases and haze).
    pub absorbed_by_air: Fraction,
}

/// What [`shortwave_budget`] keeps between calls, owned by the caller:
/// the last [`REMEMBERED_AIRS`] airs and their light's paths, the oldest
/// replaced first (allocated on first use), and the last star's bands
/// (keyed on its temperature and metallicity).
/// One cache per thread of work; a hit returns the bits a fresh air
/// gives.
#[derive(Default)]
pub struct ShortwaveCache {
    airs: Vec<(AirKey, Paths)>,
    next: usize,
    star: Option<([u64; 2], StarBands)>,
}

impl std::fmt::Debug for ShortwaveCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShortwaveCache")
            .field("remembered", &self.airs.len())
            .field("star", &self.star.as_ref().map(|(_, s)| s.star_k))
            .finish()
    }
}

impl ShortwaveCache {
    /// The light's paths through `gases` and `ozone` Dobson units of
    /// ozone over a surface at `surface_k` on a body of gravity
    /// `gravity_m_s2` under a star of `star_k` and metallicity
    /// `star_dex`: its haze, its Rayleigh depth and its column with its
    /// ozone, whatever lies beneath.
    fn paths(
        &mut self,
        gases: &PartialPressures,
        ozone: f64,
        surface_k: f64,
        gravity_m_s2: f64,
        star_k: f64,
        star_dex: f64,
    ) -> &Paths {
        let key: AirKey = [
            gases.n2,
            gases.co2,
            gases.h2o,
            gases.ch4,
            gases.nh3,
            gases.so2,
            gases.o2,
            gases.ar,
            ozone,
            surface_k,
            gravity_m_s2,
            star_k,
            star_dex,
        ]
        .map(f64::to_bits);
        if let Some(i) = self.airs.iter().position(|(k, _)| *k == key) {
            return &self.airs[i].1;
        }
        let star_key = [star_k.to_bits(), star_dex.to_bits()];
        let star = match &mut self.star {
            Some((bits, bands)) if *bits == star_key => bands,
            slot => &slot.insert((star_key, star_bands(star_k, star_dex))).1,
        };
        let h = haze(gases);
        let column = levels(
            gases,
            surface_k,
            gravity_m_s2,
            DobsonUnit(ozone),
            Profile::SHORTWAVE,
        );
        let air = Air {
            haze: (h * HAZE_ALBEDO, 1.0 - h * (HAZE_ALBEDO + HAZE_ABSORPTION)),
            rayleigh_550: rayleigh_depth_550(gases, gravity_m_s2),
            column: column.as_ref(),
            mu0: INSOLATION_WEIGHTED_COS,
        };
        let paths = Paths::through(&air, &star.bands);
        if self.airs.capacity() == 0 {
            self.airs.reserve_exact(REMEMBERED_AIRS);
        }
        let at = self.next;
        if self.airs.len() < REMEMBERED_AIRS {
            self.airs.push((key, paths));
        } else {
            self.airs[at] = (key, paths);
        }
        self.next = (at + 1) % REMEMBERED_AIRS;
        &self.airs[at].1
    }
}

/// Where the light of a star at `star` of metallicity `metallicity`
/// ([M/H]; its spectrum, [`super::starlight::star_bands`]) goes on a body
/// of surface gravity
/// `gravity` whose air `gases`, with `ozone` of ozone in it
/// ([`super::ozone::ozone_column`] under that star), lies over a surface
/// at `surface` with `underneath` below it: the share reflected (its Bond
/// albedo) and the share its air absorbs.
///
/// A whole deck reflects [`DECK_ALBEDO`] and lets nothing through.
/// Otherwise the light crosses the air's haze, its Rayleigh scattering,
/// the ozone laid out in its column ([`super::ozone`]) and the
/// near-infrared absorption of the column (built as
/// [`Profile::SHORTWAVE`] says), the water clouds (their cover times
/// [`CLOUD_ALBEDO`]) at their tops inside it, down to the ground; the
/// deck's share of the disc then reflects [`DECK_ALBEDO`] over the rest.
/// A star whose temperature is not positive or not finite (NaN, infinite)
/// is at the Sun's temperature, a metallicity that is not finite the
/// Sun's. A negative or NaN partial pressure counts as none, and so does
/// an ozone column that is negative or not finite; without air (no column
/// to lie in) the ozone counts for nothing and the ground's albedo
/// comes back. A gravity that is
/// not finite or not positive is no air, and no ozone: the budget is that
/// of a body without air, the ground under the clouds and the deck.
///
/// `cache` keeps the last airs' paths, keyed on the exact bits of their
/// inputs: a hit returns the bits a fresh air gives.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per input of the budget, as the climate holds them"
)]
pub fn shortwave_budget(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface: Kelvin,
    gravity: MetrePerSecondSquared,
    star: Kelvin,
    metallicity: Dex,
    underneath: Underneath,
    cache: &mut ShortwaveCache,
) -> ShortwaveBudget {
    let deck = underneath.deck.get();
    if deck >= 1.0 {
        return ShortwaveBudget {
            bond_albedo: fraction(DECK_ALBEDO),
            absorbed_by_air: fraction(0.0),
        };
    }
    let weightless = !(gravity.0 > 0.0 && gravity.0.is_finite());
    let paths = if weightless {
        // No air: its gravity would only make the Rayleigh depth infinite.
        cache.paths(
            &PartialPressures::default(),
            0.0,
            surface.0,
            1.0,
            star.0,
            metallicity.0,
        )
    } else {
        let ozone = if ozone.0.is_finite() && ozone.0 > 0.0 {
            ozone.0
        } else {
            0.0
        };
        cache.paths(gases, ozone, surface.0, gravity.0, star.0, metallicity.0)
    };
    let below = paths.budget(underneath.ground.get(), cloud_reflectance(underneath));
    let albedo = fraction(deck * DECK_ALBEDO + (1.0 - deck) * below.albedo);
    ShortwaveBudget {
        bond_albedo: albedo,
        absorbed_by_air: fraction(((1.0 - deck) * below.air).min(1.0 - albedo.get())),
    }
}

/// The reflectance of the water clouds' layer over `underneath`'s sky.
fn cloud_reflectance(underneath: Underneath) -> f64 {
    (underneath.clouds.get() * CLOUD_ALBEDO).clamp(0.0, 1.0)
}

/// The star's light on the levels of an upper profile: the
/// [`ShortwaveBudget`] and the share of the light each layer absorbs.
#[derive(Clone, Debug, PartialEq)]
pub struct UpperLight {
    /// The budget read off the same fluxes: the albedo is the light going
    /// up at the top, the air's share the net flux at the top less that
    /// at the ground, the deck applied as [`shortwave_budget`] applies it.
    pub budget: ShortwaveBudget,
    /// The pressure of each interface of the column, bar, from the ground
    /// up (0 at the top); empty when no light heats the air (a whole
    /// deck, no air).
    pub pressure_bar: Vec<f64>,
    /// The share of the star's light the air's gases absorb between
    /// interface `i` and `i + 1` of `pressure_bar` (the cloud cover and
    /// the deck's share applied), the haze's slab left out (`haze`): the
    /// heating the equilibrium takes. Its sum and `haze` make
    /// `budget.absorbed_by_air`. Empty with `pressure_bar`.
    pub absorbed: Vec<f64>,
    /// The share of the star's light the methane haze's slab absorbs on
    /// top of the column (the deck's share applied), in the albedo and
    /// `budget.absorbed_by_air` but not in `absorbed`: one slab at the top
    /// would land all of it on the top level, where Titan's haze heats a
    /// span of heights (issue #750; `docs/science/radiative-transfer.md`,
    /// "The upper atmosphere's equilibrium").
    pub haze: f64,
}

/// [`shortwave_budget`] over the levels of an `upper` profile, with the
/// light each layer absorbs: the column is the climate's clear grid
/// ([`Profile::CLEAR`]) under the profile ([`levels_under`]), its ozone
/// at each layer's own temperature, the water clouds those of
/// `underneath` (the column holds none of its own). The albedo, the light
/// the air absorbs and the haze's share are lit by diffuse light at the
/// top ([`TopLight::Diffuse`]), the set-up of the Bond albedo; the layers
/// take the shape of the sunlit hemisphere's beams ([`HEMISPHERE_BEAMS`]),
/// scaled to the diffuse light's total, so that the budget still closes
/// (Wiki study 56, issue #954). The inputs are read as
/// [`shortwave_budget`] reads them. Without air, or under a whole deck, no
/// light heats the air: the budget is [`shortwave_budget`]'s and the
/// vectors are empty. No cache: one call per pass of the equilibrium.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per input of the budget, as the climate holds them"
)]
pub fn upper_shortwave(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface: Kelvin,
    gravity: MetrePerSecondSquared,
    star: Kelvin,
    metallicity: Dex,
    underneath: Underneath,
    upper: &UpperProfile,
) -> UpperLight {
    upper_shortwave_lit(
        &HEMISPHERE_BEAMS,
        gases,
        ozone,
        surface,
        gravity,
        star,
        metallicity,
        underneath,
        upper,
    )
}

/// [`upper_shortwave`] with the layers shaped by `beams`, pairs of a
/// cosine and a weight summing to 1: the tests compare the rule with a
/// finer one.
#[expect(
    clippy::too_many_arguments,
    reason = "upper_shortwave's inputs and the beams"
)]
pub(crate) fn upper_shortwave_lit(
    beams: &[(f64, f64)],
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface: Kelvin,
    gravity: MetrePerSecondSquared,
    star: Kelvin,
    metallicity: Dex,
    underneath: Underneath,
    upper: &UpperProfile,
) -> UpperLight {
    let plain = || UpperLight {
        budget: shortwave_budget(
            gases,
            ozone,
            surface,
            gravity,
            star,
            metallicity,
            underneath,
            &mut ShortwaveCache::default(),
        ),
        pressure_bar: Vec::new(),
        absorbed: Vec::new(),
        haze: 0.0,
    };
    let deck = underneath.deck.get();
    let airy = gravity.0 > 0.0 && gravity.0.is_finite();
    if deck >= 1.0 || !airy {
        return plain();
    }
    let ozone = if ozone.0.is_finite() && ozone.0 > 0.0 {
        ozone.0
    } else {
        0.0
    };
    let Some(column) = levels_under(
        gases,
        surface.0,
        gravity.0,
        DobsonUnit(ozone),
        Profile::CLEAR,
        upper,
    ) else {
        return plain();
    };
    let bands = star_bands(star.0, metallicity.0);
    let h = haze(gases);
    let air = Air {
        haze: (h * HAZE_ALBEDO, 1.0 - h * (HAZE_ALBEDO + HAZE_ABSORPTION)),
        rayleigh_550: rayleigh_depth_550(gases, gravity.0),
        column: Some(&column),
        mu0: INSOLATION_WEIGHTED_COS,
    };
    let (ground, cloud) = (underneath.ground.get(), cloud_reflectance(underneath));
    let fluxes = Paths::fluxes(&air, &bands.bands, ground, cloud, TopLight::Diffuse);
    let net = |i: usize| fluxes.down[i] - fluxes.up[i];
    let top = fluxes.pressure_bar.len() - 1;
    let mut absorbed: Vec<f64> = (0..top)
        .map(|i| (1.0 - deck) * (net(i + 1) - net(i)))
        .collect();
    // The haze is a symmetric slab (r, t) over the top layer: the light
    // going up under it is `(up − r down) / t` at the top, and it absorbs
    // `1 − r − t` of the light crossing it either way.
    let (r, t) = air.haze;
    let slab = |down: f64, up: f64| {
        if h > 0.0 && t > 0.0 {
            (1.0 - r - t) * (down + (up - r * down) / t)
        } else {
            0.0
        }
    };
    let haze = (1.0 - deck) * slab(fluxes.down[top], fluxes.up[top]);
    if let Some(layer) = absorbed.last_mut() {
        *layer -= haze;
    }
    // The layers' shape under the hemisphere's beams, the haze's slab taken
    // off its top layer, scaled to the diffuse light's total (study 56, § 4).
    let (mut down, mut up) = (vec![0.0; top + 1], vec![0.0; top + 1]);
    for &(mu0, weight) in beams {
        let beam = Paths::fluxes(
            &Air { mu0, ..air },
            &bands.bands,
            ground,
            cloud,
            TopLight::Beam,
        );
        for i in 0..=top {
            down[i] += weight * beam.down[i];
            up[i] += weight * beam.up[i];
        }
    }
    let mut shape: Vec<f64> = (0..top)
        .map(|i| (down[i + 1] - up[i + 1]) - (down[i] - up[i]))
        .collect();
    if let Some(layer) = shape.last_mut() {
        *layer -= slab(down[top], up[top]);
    }
    let (lit, total): (f64, f64) = (shape.iter().sum(), absorbed.iter().sum());
    // A column whose layers absorb nothing under the beams keeps the
    // diffuse light's layers.
    if lit > 0.0 {
        absorbed = shape.iter().map(|a| a * total / lit).collect();
    }
    let albedo = fraction(deck * DECK_ALBEDO + (1.0 - deck) * fluxes.up[top]);
    UpperLight {
        budget: ShortwaveBudget {
            bond_albedo: albedo,
            absorbed_by_air: fraction(((1.0 - deck) * (net(top) - net(0))).min(1.0 - albedo.get())),
        },
        pressure_bar: fluxes.pressure_bar,
        absorbed,
        haze,
    }
}

/// `x` as a share, held within 0 to 1 against the rounding of the sums
/// (a path that absorbs nothing leaves `1 - a - ground` a few ulps below
/// zero). A NaN reads as none.
fn fraction(x: f64) -> Fraction {
    Fraction::new(x.clamp(0.0, 1.0))
        .unwrap_or_else(|| Fraction::new(0.0).expect("zero is a fraction"))
}
