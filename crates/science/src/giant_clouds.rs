//! The cloud a giant or a mini-Neptune shows and the colour the eye sees,
//! from its mass, its light and its heat (study 119 of the Wiki, #298;
//! `docs/science/gas-giant-bands.md`).

use crate::constants::{EARTH_MASSES_PER_JUPITER_MASS, STEFAN_BOLTZMANN};
use crate::giant_winds::{Band, ColdWinds};
use crate::numeric::bisect;
use crate::units::{Bar, EarthMass, Kelvin, WattPerSquareMetre};
use crate::volatiles::{ammonia_frost_pressure, methane_saturation_bar};
use crate::water::{CRITICAL_POINT_TEMPERATURE, vapour_saturation_pressure};

/// Calibration: the Bond albedo of a giant that shows a cold cloud, 0.3, as
/// the timeline's equilibrium temperatures: 0.343, 0.342, 0.300 and 0.290
/// from Jupiter to Neptune (Guillot & Gautier 2014, arXiv:1405.3752,
/// Table 2); the page's "The clouds and colours of the rewrite".
const BOND_ALBEDO: f64 = 0.3;

/// Calibration: the temperature at 1 bar over the effective one, 1.31: the
/// mean of the four giants', 1.33, 1.42, 1.29 and 1.21 (Guillot & Gautier
/// 2014, Table 2); the page's "The clouds and colours of the rewrite".
const ONE_BAR: f64 = 1.31;

/// Calibration: the temperature of the coldest level, near 0.1 bar, over
/// the effective one, 0.90: the mean of the four giants', 0.90, 0.88, 0.90
/// and 0.93 (NASA planetary fact sheets); the page's "The clouds and
/// colours of the rewrite".
const COLDEST: f64 = 0.90;

/// Calibration: the slope `d ln T / d ln P` under the coldest level, 0.306:
/// from the Galileo probe's 166 K at 1 bar and 428 K at 22 bar (Seiff et
/// al. 1998, in Guillot & Gautier 2014); the page's "The clouds and colours
/// of the rewrite".
const SLOPE: f64 = 0.306;

/// Source: `log10` of the methane of a giant of Jupiter's mass over the
/// Sun's, 0.38, and its slope with the mass, -1.11 (Welbanks et al. 2019,
/// arXiv:1912.04904, the Solar System's giants).
const ENRICHMENT: (f64, f64) = (0.38, -1.11);

/// Source: the atoms of carbon, nitrogen and oxygen per atom of hydrogen in
/// the young Sun (Guillot & Gautier 2014, Table 3), in the order of `Gas`:
/// all the carbon is in methane, the nitrogen in ammonia, the oxygen in
/// water. Ammonia and water taken as enriched as methane is a calibration;
/// the page's "The clouds and colours of the rewrite".
const PROTOSOLAR: [f64; 3] = [2.75e-4, 8.19e-5, 6.06e-4];

/// Source: molecules of hydrogen and helium per atom of hydrogen, 0.5 +
/// 0.0785, with Jupiter's helium (Guillot & Gautier 2014, Table 3).
const MOLECULES_PER_HYDROGEN: f64 = 0.5785;

/// Calibration: a gas makes half of the air at most; the page's "The
/// clouds and colours of the rewrite".
const MAX_SHARE: f64 = 0.5;

/// Definition: the deepest base looked for, 10⁴ bar, far under every cloud
/// that shows.
const DEEPEST: f64 = 1e4;

/// Definition: halvings of the searches for a base and for the end of a
/// cloud, under 1e-12 of either range.
const BISECTIONS: usize = 45;

/// Calibration: the share of a look's range of temperatures over which it
/// blends into the next one, the last tenth; the page's "The clouds and colours of
/// the rewrite".
const BLEND: f64 = 0.1;

/// Calibration: the temperature above which a giant has the hot look, 950 K,
/// where silicates begin to make the clouds (equilibrium temperatures, Gao
/// et al. 2020, arXiv:2005.11939): they lie deep, under a dark clear air
/// (class IV of Sudarsky et al. 2000); the page's "The clouds and colours of
/// the rewrite".
const DEEP_SILICATES: Kelvin = Kelvin(950.0);

/// Calibration: the temperature above which a giant shows its silicates,
/// 1 600 K, where their signs are the strongest (Gao et al. 2020); the
/// page's "The clouds and colours of the rewrite".
const HIGH_SILICATES: Kelvin = Kelvin(1600.0);

/// Source: the temperatures between which the spectra of Neptune-size
/// planets are the flattest, 500 to 700 K (Brande et al. 2024,
/// arXiv:2310.07714): haze, or high clouds.
const HAZE: (Kelvin, Kelvin) = (Kelvin(500.0), Kelvin(700.0));

/// Calibration: the bases of the ammonia cloud, in bar, where a gas giant
/// has Jupiter's colours and Saturn's: those of this module for the two
/// planets, at their measured temperatures (124.4 and 95.0 K); the page's
/// "The clouds and colours of the rewrite".
const AMMONIA_BASES: (f64, f64) = (0.81, 2.80);

/// A colour in sRGB, 0 to 255; 255 is a white sheet.
type Srgb = [f64; 3];

/// Source: the zones and the belts of Jupiter, the equatorial zone and the
/// north equatorial belt (13° N) of the Hubble maps of 2015 (OPAL,
/// doi:10.17909/T9G593) on the disc's spectrum (Karkoschka 1994, Icarus 111,
/// 174); computed in study 119 of the Wiki, as every colour below.
const JUPITER: (Srgb, Srgb) = ([197.0, 201.0, 191.0], [178.0, 168.0, 148.0]);

/// Calibration: the zones and the belts of Saturn, three steps on each side
/// of the measured disc (195, 183, 154: Karkoschka 1994), whose bands differ
/// far less than Jupiter's; the page's "The clouds and colours of the
/// rewrite".
const SATURN: (Srgb, Srgb) = ([198.0, 186.0, 157.0], [192.0, 180.0, 151.0]);

/// Source: the disc of Uranus (Karkoschka 1994).
const URANUS: Srgb = [162.0, 196.0, 202.0];

/// Source: the disc of Neptune (Karkoschka 1994).
const NEPTUNE: Srgb = [141.0, 183.0, 202.0];

/// Source: a giant 2 to 5 au from a Sun-like star, white with water clouds
/// (grid of Batalha et al. 2018, doi:10.5281/zenodo.2003949, `f_sed` 1).
const WATER: Srgb = [225.0, 226.0, 225.0];

/// Source: a giant 0.5 au from a Sun-like star, clear (same grid, the Sun's
/// metals, `f_sed` 6).
const CLEAR: Srgb = [54.0, 119.0, 184.0];

/// Calibration: a hot giant has the dark blue of that same giant, a far
/// cooler one, with ten times the Sun's metals: HD 189733b is deep blue
/// (Evans et al. 2013, arXiv:1307.3239), but its spectrum is too uncertain
/// to give a colour; the page's "The clouds and colours of the rewrite".
const HOT: Srgb = [35.0, 69.0, 128.0];

/// Calibration: the haze of a mini-Neptune, whose colour was never seen, has
/// Titan's (Karkoschka 1994); the page's "The clouds and colours of the
/// rewrite".
const TITAN: Srgb = [144.0, 128.0, 97.0];

/// Calibration: the reflectance of a giant above 1 600 K, the same in every
/// colour, 0.135: the median of 26 measured albedos (Jones et al. 2026,
/// arXiv:2603.02409, Table 1), whose hue is unknown; the page's "The clouds
/// and colours of the rewrite".
const VERY_HOT_ALBEDO: f64 = 0.135;

/// Source: the great spot, Oval BA and the white ovals at 40.5° S of Jupiter
/// (the median of seven) on the same Hubble map as [`JUPITER`], computed in
/// study 121 of the Wiki, § 7.
const JUPITER_STORMS: [Srgb; 3] = [
    [193.0, 178.0, 142.0],
    [197.0, 193.0, 167.0],
    [201.0, 204.0, 192.0],
];

/// Source: Neptune's disc under the contrasts of its dark spot of 2018 in
/// December 2020, -0.103, -0.166 and -0.119 at 390, 467 and 547 nm (Wong et
/// al. 2022, Icarus 387, 115123, Table 3).
///
/// Calibration: the contrast fades to nothing at 657 nm, where it was not
/// measured: past 547 nm the spot of 2015 was brighter than its surroundings
/// (Wong et al. 2018), a companion cloud covering it.
const NEPTUNE_DARK_SPOT: Srgb = [140.0, 172.0, 187.0];

/// A storm whose colour was measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    /// Jupiter's great spot.
    GreatSpot,
    /// Jupiter's Oval BA.
    OvalBa,
    /// A white oval of Jupiter.
    WhiteOval,
    /// A dark spot of Neptune.
    DarkSpot,
}

/// The cloud on top of a giant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cloud {
    /// Methane ice, as on Uranus and Neptune.
    Methane,
    /// Ammonia ice, as on Jupiter and Saturn.
    Ammonia,
    /// Water ice or drops.
    Water,
    /// None high up: a clear air.
    Clear,
    /// The haze of a mini-Neptune or a warm ice giant.
    Haze,
    /// Silicates, deep under a dark air.
    DeepSilicate,
    /// Silicates, high.
    Silicate,
}

/// The reflectance of a giant's disc in the red, the green and the blue of
/// linear sRGB, under a white light; 1 is a white sheet.
pub type Reflectance = [f64; 3];

/// The clouds of a giant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GiantClouds {
    kind: ColdWinds,
    enrichment: f64,
    /// The effective temperature under a cloud.
    effective: f64,
    /// The one of an air that reflects nothing.
    dark: f64,
}

/// The gases whose clouds show.
#[derive(Clone, Copy)]
enum Gas {
    Methane,
    Ammonia,
    Water,
}

impl Gas {
    /// The pressure (bar) of the gas over its cloud at `t`, infinite where
    /// it has none.
    fn saturation(self, t: f64) -> f64 {
        match self {
            Self::Methane => methane_saturation_bar(t),
            Self::Ammonia => {
                ammonia_frost_pressure(Kelvin(t)).map_or(f64::INFINITY, |p| Bar::from(p).0)
            }
            Self::Water if t < CRITICAL_POINT_TEMPERATURE.0 => {
                Bar::from(vapour_saturation_pressure(Kelvin(t))).0
            }
            Self::Water => f64::INFINITY,
        }
    }
}

impl GiantClouds {
    /// The clouds of a giant of `mass`, whose stars give it `equilibrium`
    /// (at zero albedo, as [`crate::giant_winds::Giant::equilibrium`]) and
    /// whose interior gives off `heat`. `kind` tells a gas giant from a
    /// planet that looks like Uranus or like Neptune.
    ///
    /// `None` when the mass is not above zero, when the temperature or the
    /// heat is below it, when one of them is not finite, or when the planet
    /// has neither light nor heat.
    pub fn new(
        kind: ColdWinds,
        mass: EarthMass,
        equilibrium: Kelvin,
        heat: WattPerSquareMetre,
    ) -> Option<Self> {
        let light = equilibrium.0.powi(4);
        let inner = heat.0 / STEFAN_BOLTZMANN;
        let dark = (light + inner).powf(0.25);
        let valid = mass.0 > 0.0 && equilibrium.0 >= 0.0 && heat.0 >= 0.0 && dark > 0.0;
        if !valid || !mass.0.is_finite() || !dark.is_finite() {
            return None;
        }
        let (at_jupiter, slope) = ENRICHMENT;
        let jupiters = mass.0 / EARTH_MASSES_PER_JUPITER_MASS;
        Some(Self {
            kind,
            enrichment: 10_f64.powf(at_jupiter) * jupiters.powf(slope),
            effective: ((1.0 - BOND_ALBEDO) * light + inner).powf(0.25),
            dark,
        })
    }

    /// The temperature the planet radiates at, under a cold cloud.
    pub fn effective(&self) -> Kelvin {
        Kelvin(self.effective)
    }

    /// The cloud on top: the coldest gas that condenses under the coldest
    /// level of the air; past the last one, by the temperature of an air
    /// that reflects nothing.
    pub fn top(&self) -> Cloud {
        if self.effective <= self.end(Gas::Methane) {
            Cloud::Methane
        } else if self.effective <= self.end(Gas::Ammonia) {
            Cloud::Ammonia
        } else if self.effective <= self.end(Gas::Water) {
            Cloud::Water
        } else if self.dark > HIGH_SILICATES.0 {
            Cloud::Silicate
        } else if self.dark > DEEP_SILICATES.0 {
            Cloud::DeepSilicate
        } else if self.kind != ColdWinds::Gas && (HAZE.0.0..=HAZE.1.0).contains(&self.dark) {
            Cloud::Haze
        } else {
            Cloud::Clear
        }
    }

    /// The pressure at the base of the cloud on top; `None` when it is not
    /// an ice of methane, ammonia or water. Ammonia is only frost here, not
    /// a liquid: a planet of a few Earth masses near 100 K, whose ammonia
    /// would make drops above 195 K, has a base some tenths of a bar to 1 bar
    /// too high.
    pub fn base(&self) -> Option<Bar> {
        let gas = match self.top() {
            Cloud::Methane => Gas::Methane,
            Cloud::Ammonia => Gas::Ammonia,
            Cloud::Water => Gas::Water,
            _ => return None,
        };
        Some(Bar(self.base_of(gas)))
    }

    /// The colour of a belt or a zone, or of a giant without bands.
    ///
    /// The looks follow each other with the temperature, each blended into
    /// the next. A planet like Uranus or Neptune keeps its colour as long
    /// as ammonia condenses: the methane that gives it is a gas there, cloud
    /// or not. A gas giant too cold for Saturn's colours keeps them, methane
    /// cloud or not: none was ever seen.
    pub fn colour(&self, band: Option<Band>) -> Reflectance {
        // 0 in the look that spans `from` to `to`, 1 past it.
        let past =
            |t: f64, from: f64, to: f64| (1.0 - (to - t) / (BLEND * (to - from))).clamp(0.0, 1.0);
        let cold = match self.kind {
            ColdWinds::Uranus => linear(URANUS),
            ColdWinds::Neptune => linear(NEPTUNE),
            ColdWinds::Gas => {
                let (jupiter, saturn) = AMMONIA_BASES;
                let depth = (self.base_of(Gas::Ammonia) / jupiter).ln() / (saturn / jupiter).ln();
                mix(
                    banded(JUPITER, band),
                    banded(SATURN, band),
                    depth.clamp(0.0, 1.0),
                )
            }
        };
        let (ammonia, water) = (self.end(Gas::Ammonia), self.end(Gas::Water));
        let mut colour = mix(cold, linear(WATER), past(self.effective, 0.0, ammonia));
        colour = mix(colour, linear(CLEAR), past(self.effective, ammonia, water));
        let mut clear = water;
        if self.kind != ColdWinds::Gas {
            let (from, to) = (HAZE.0.0, HAZE.1.0);
            let haze = past(self.dark, clear, from) - past(self.dark, from, to);
            colour = mix(colour, linear(TITAN), haze);
            clear = to;
        }
        let (deep, high) = (DEEP_SILICATES.0, HIGH_SILICATES.0);
        colour = mix(colour, linear(HOT), past(self.dark, clear, deep));
        mix(colour, [VERY_HOT_ALBEDO; 3], past(self.dark, deep, high))
    }

    /// The colour of a storm: that of the planet's zones, times the ratio of
    /// the storm's own colour to Jupiter's equatorial zone or Neptune's disc,
    /// so that Jupiter and Neptune get the measured colours; no more than a
    /// white sheet.
    ///
    /// Calibration: the same ratio on a planet of another look, where no
    /// storm was ever seen (the page's "The storms of the rewrite").
    pub fn storm_colour(&self, tint: Tint) -> Reflectance {
        let (storm, around) = match tint {
            Tint::GreatSpot => (JUPITER_STORMS[0], JUPITER.0),
            Tint::OvalBa => (JUPITER_STORMS[1], JUPITER.0),
            Tint::WhiteOval => (JUPITER_STORMS[2], JUPITER.0),
            Tint::DarkSpot => (NEPTUNE_DARK_SPOT, NEPTUNE),
        };
        let (storm, around) = (linear(storm), linear(around));
        let zone = self.colour(Some(Band::Zone));
        std::array::from_fn(|i| (zone[i] * storm[i] / around[i]).min(1.0))
    }

    /// The share of `gas` in the molecules of the air.
    fn share(&self, gas: Gas) -> f64 {
        (self.enrichment * PROTOSOLAR[gas as usize] / MOLECULES_PER_HYDROGEN).min(MAX_SHARE)
    }

    /// The effective temperature (K) past which `gas` makes no cloud: the
    /// air is the closest to one at the foot of its coldest level.
    fn end(&self, gas: Gas) -> f64 {
        let partial = self.share(gas) * coldest_foot();
        bisect(0.0, HIGH_SILICATES.0, BISECTIONS, |t| {
            gas.saturation(COLDEST * t) < partial
        })
    }

    /// The pressure (bar) at the base of the cloud of `gas`, where the air
    /// under the coldest level stops holding it; that level's foot when the
    /// gas makes no cloud.
    fn base_of(&self, gas: Gas) -> f64 {
        let t = |p: f64| ONE_BAR * self.effective * p.powf(SLOPE);
        let share = self.share(gas);
        bisect(coldest_foot().ln(), DEEPEST.ln(), BISECTIONS, |ln_p| {
            share * ln_p.exp() > gas.saturation(t(ln_p.exp()))
        })
        .exp()
    }
}

/// The pressure (bar) at the foot of the coldest level, 0.29 bar, where the
/// slope of the deeper air reaches its temperature.
fn coldest_foot() -> f64 {
    (COLDEST / ONE_BAR).powf(1.0 / SLOPE)
}

/// The colour of `band` in `(zone, belt)`; halfway for a giant without
/// bands.
fn banded((zone, belt): (Srgb, Srgb), band: Option<Band>) -> Reflectance {
    let (zone, belt) = (linear(zone), linear(belt));
    match band {
        Some(Band::Zone) => zone,
        Some(Band::Belt) => belt,
        None => mix(zone, belt, 0.5),
    }
}

/// `a` turned into `b` by the share `t`, 0 to 1.
fn mix(a: Reflectance, b: Reflectance, t: f64) -> Reflectance {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// The reflectance of an sRGB colour (IEC 61966-2-1), all of ours above the
/// linear foot of its curve.
fn linear(colour: Srgb) -> Reflectance {
    // Definition: the transfer curve of sRGB.
    colour.map(|c| ((c / 255.0 + 0.055) / 1.055).powf(2.4))
}

#[cfg(test)]
#[path = "giant_clouds_tests.rs"]
mod tests;
