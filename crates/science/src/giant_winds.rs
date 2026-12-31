//! The zonal wind of a giant planet at each latitude, and its belts and
//! zones.
//!
//! No published law gives the peak winds of the four giants. A cold gas
//! giant's equatorial jet follows from the depth of its winds, with one
//! speed fitted on Jupiter; an ice giant takes the measured profile of
//! Uranus or Neptune; a hot giant takes the heat-engine law of Koll &
//! Komacek 2018. The three meet on the ratio of the air's radiative time to
//! the solar day.
//!
//! Reference: `docs/science/gas-giant-bands.md`, "The winds and bands of
//! the rewrite" (study
//! [117](https://github.com/cyboooooorg/map-generator/wiki/117-giant-winds-and-bands)).

use crate::constants::{NEPTUNE_SIDEREAL_DAY, STEFAN_BOLTZMANN, URANUS_SIDEREAL_DAY};
use crate::energy_balance::insolation::legendre;
use crate::units::{Degree, Kelvin, Metre, MetrePerSecond, MetrePerSecondSquared, Pascal, Second};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Source: the depth of Jupiter's winds, about 3 000 km, from its gravity
/// field (Kaspi et al. 2018, as given by Kaspi et al. 2020, Space Sci. Rev.
/// 216, 84, arXiv:1908.09613).
const JUPITER_DEPTH: Metre = Metre(3.0e6);

/// Source: Jupiter's gravity at its equatorial radius at 1 bar, `G M / R²` =
/// 24.79 m/s² (NASA Jupiter fact sheet), without the centrifugal part, as
/// [`Giant::gravity`] is given. The winds stop near one pressure,
/// 10⁵ bar (Kaspi et al. 2020), whose depth goes as 1/g.
const JUPITER_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(24.79);

/// Calibration: the deepest winds, as a share of the radius: Saturn's,
/// 1 - 0.84 (Duer-Milner et al. 2025, Science Advances,
/// doi:10.1126/sciadv.ads8899, Table S1), the deepest measured. A lighter,
/// swollen giant would go past it, where nothing is measured (study 117
/// § 3).
const DEEPEST_SHARE: f64 = 0.16;

/// Calibration: the speed of the two peaks of Jupiter's equatorial jet, the
/// mean of 144 and 109 m/s in the profile of 2016-12-11 (Tollefson et al.
/// 2017, Icarus 296, 163), for winds [`JUPITER_DEPTH`] deep. The speed is
/// proportional to the depth in the simulations of Duer et al. 2024 (GRL
/// 51, arXiv:2410.21929), which leave one speed to fit (study 117 § 3).
const JUPITER_JET: MetrePerSecond = MetrePerSecond(126.0);

/// Calibration: where the equatorial jet peaks, as a share of the way from
/// the equator to its edge: 0.44 on Jupiter, 0.31 on Saturn. Both have "a
/// similar double-peaked wind structure about the equator" (Fletcher et al.
/// 2020, Space Sci. Rev. 216, 30, arXiv:1907.01822); no law was found
/// (study 117 § 3).
const PEAK_SHARE: f64 = 0.37;

/// Calibration: the mean eastward jet past the equatorial one, as a share
/// of the equatorial peaks: 0.23 on Jupiter (its lone jet at 24° N left
/// out), 0.21 on Saturn; no theory was found (study 117 § 3).
const EASTWARD_SHARE: f64 = 0.22;

/// Calibration: the mean westward jet, as a share of the equatorial peaks:
/// 0.13 on Jupiter, 0.17 on Saturn; no theory was found (study 117 § 3).
const WESTWARD_SHARE: f64 = 0.15;

/// Source: the drift rate of Uranus's clouds in degrees an hour, the
/// coefficients of the even Legendre polynomials of the sine of the
/// planetographic latitude, order 0 to 18 (Sromovsky et al. 2015, Icarus
/// 258, 192, arXiv:1512.05009, "Fit 1 (846 pts)").
const URANUS_DRIFT: [f64; 10] = [
    -1.245_225, -3.582_487, -0.118_185, 0.848_593, 0.315_199, -0.188_857, -0.263_077, -0.026_728,
    0.104_192, 0.059_944,
];

/// Source: Uranus's equatorial and polar radii (Sromovsky et al. 2015, the
/// constants of the same fit).
const URANUS_RADII: (Metre, Metre) = (Metre(25_559e3), Metre(24_973e3));

/// Source: Neptune's wind in m/s, `a + b φ² + c φ⁴` with the latitude in
/// degrees (Sromovsky et al. 1993, Icarus 105, 110, as tabulated by
/// Fitzpatrick et al. 2014, arXiv:1312.2676, Table 1). Soyuer et al. 2022
/// print -389 for the first; -398 fits the Voyager table better (study 117
/// § 2).
const NEPTUNE_FIT: [f64; 3] = [-398.0, 0.188, -1.2e-5];

/// Source: the latitude past which Neptune's fit is brought to zero at the
/// pole (Soyuer et al. 2022, arXiv:2210.17389, after Sromovsky et al. 1993
/// and French et al. 1998). The taper is a straight line here.
const NEPTUNE_TAPER: Degree = Degree(75.0);

/// Source: Neptune's equatorial radius, 24 764 km (NASA Neptune Fact
/// Sheet).
const NEPTUNE_RADIUS: Metre = Metre(24_764e3);

/// Source: Koll & Komacek 2018 (ApJ 853, 133, arXiv:1712.07643), `k1` of
/// their shear scaling, fitted there on simulations.
const ENGINE_FACTOR: f64 = 1.1;

/// Source: Koll & Komacek 2018, the efficiency of the heat engine they take
/// for HD 189733b.
const ENGINE_EFFICIENCY: f64 = 0.2;

/// Source: Koll & Komacek 2018, the pressure where the winds are damped, 1
/// bar.
const ENGINE_PRESSURE: Pascal = Pascal(1e5);

/// Source: the specific gas constant of a hot Jupiter's air, 3 700 J/kg/K
/// (Koll & Komacek 2018, the table of their simulations).
const GAS_CONSTANT: f64 = 3_700.0;

/// Source: the heat capacity of a hydrogen-helium air, 1.3×10⁴ J/kg/K
/// (Showman, Lewis & Fortney 2015, arXiv:1411.4731).
const HEAT_CAPACITY: f64 = 1.3e4;

/// Source: the pressure of the heated part of the air, about 0.25 bar
/// (Showman, Lewis & Fortney 2015).
const HEATED_PRESSURE: Pascal = Pascal(0.25e5);

/// Definition: half the step over which [`GiantWinds::band`] reads the
/// slope of the wind.
const SLOPE_STEP: Degree = Degree(0.05);

/// Definition: the latitude of a pole.
const POLE: Degree = Degree(90.0);

/// The wind a giant would have without its star.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColdWinds {
    /// A gas giant's: jets as deep as the hydrogen that does not conduct.
    Gas,
    /// Uranus's measured profile, scaled by the planet's rotation.
    Uranus,
    /// Neptune's measured profile, scaled by the planet's rotation.
    Neptune,
}

/// The kind of a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// The wind turns with the planet's spin (cyclonic): dark on Jupiter.
    Belt,
    /// The wind turns against it (anticyclonic): bright on Jupiter.
    Zone,
}

/// What the winds of a giant are read from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Giant {
    /// Its wind without its star.
    pub cold: ColdWinds,
    /// Its equatorial radius at 1 bar. The radius of a planet with a thin
    /// envelope is at 20 mbar (`docs/science/planet-interiors.md`), four
    /// scale heights higher: a few percent at most, less than the laws' own
    /// error.
    pub radius: Metre,
    /// Its gravity there, `G M / R²`.
    pub gravity: MetrePerSecondSquared,
    /// Its rotation period against the stars.
    pub rotation: Second,
    /// Its year.
    pub year: Second,
    /// Its equilibrium temperature under its stars at zero albedo, the one
    /// Showman, Lewis & Fortney 2015 use; 0 K without a star.
    pub equilibrium: Kelvin,
}

/// The zonal winds of a giant, the same in both hemispheres.
#[derive(Clone, Debug, PartialEq)]
pub struct GiantWinds {
    cold: Profile,
    /// The peak and the e-folding latitude (degrees) of the hot jet.
    hot: (f64, f64),
    /// The share of the hot jet in the wind, 0 to 1.
    hot_share: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Profile {
    /// The latitudes (degrees) and speeds (m/s) of the jets' peaks, from
    /// the equator to the pole; the wind goes from one to the next as a
    /// half cosine.
    Jets(Vec<(f64, f64)>),
    /// Uranus's profile times a factor.
    Uranus(f64),
    /// Neptune's profile times a factor.
    Neptune(f64),
}

impl GiantWinds {
    /// The winds of `giant`; `None` when its radius, gravity, rotation or
    /// year is not above zero, its temperature is below zero, or one of them
    /// is not finite.
    pub fn new(giant: &Giant) -> Option<Self> {
        let above_zero = [
            giant.radius.0,
            giant.gravity.0,
            giant.rotation.0,
            giant.year.0,
        ];
        let temperature = giant.equilibrium.0;
        if !above_zero.iter().all(|v| v.is_finite() && *v > 0.0)
            || !temperature.is_finite()
            || temperature < 0.0
        {
            return None;
        }
        let spin = TAU / giant.rotation.0;
        let equator = spin * giant.radius.0;
        let cold = match giant.cold {
            ColdWinds::Gas => Profile::Jets(jets(giant, spin)),
            ColdWinds::Uranus => {
                Profile::Uranus(equator / (TAU / URANUS_SIDEREAL_DAY.0 * URANUS_RADII.0.0))
            }
            ColdWinds::Neptune => {
                Profile::Neptune(equator / (TAU / NEPTUNE_SIDEREAL_DAY.0 * NEPTUNE_RADIUS.0))
            }
        };
        Some(Self {
            cold,
            hot: hot_jet(giant, spin),
            hot_share: hot_share(giant),
        })
    }

    /// The eastward wind (with the planet's spin) at `latitude`, in the
    /// frame that turns with the interior.
    pub fn at(&self, latitude: Degree) -> MetrePerSecond {
        let phi = latitude.0.abs().min(POLE.0);
        let cold = self.cold.at(phi);
        if self.hot_share == 0.0 {
            return MetrePerSecond(cold);
        }
        let (peak, width) = self.hot;
        // The cosine brings the wind to zero at the pole, where east has no
        // direction, however wide the jet of a slow planet.
        let hot = peak * (-(phi / width).powi(2)).exp() * phi.to_radians().cos();
        MetrePerSecond((1.0 - self.hot_share) * cold + self.hot_share * hot)
    }

    /// The belt or the zone at `latitude`: between two jets' peaks the shear
    /// has one sign, and zones are where it is anticyclonic, the wind
    /// growing eastward towards the pole (Fletcher et al. 2020). Read on the
    /// cold wind alone: the star's jet has no band of its own. Between the
    /// two peaks of a gas giant's equatorial jet lies the equatorial zone.
    ///
    /// `None` where the hot jet makes half the wind or more: no band was
    /// ever observed on a hot giant.
    pub fn band(&self, latitude: Degree) -> Option<Band> {
        if self.hot_share >= 0.5 {
            return None;
        }
        let phi = latitude.0.abs().clamp(SLOPE_STEP.0, POLE.0 - SLOPE_STEP.0);
        let slope = self.cold.at(phi + SLOPE_STEP.0) - self.cold.at(phi - SLOPE_STEP.0);
        Some(if slope >= 0.0 { Band::Zone } else { Band::Belt })
    }

    /// The south and north edges, in one hemisphere, of the zone `n` of a gas
    /// giant from the equator, 1 the first one past the equatorial jet;
    /// `None` past the last, and for an ice giant.
    pub fn zone(&self, n: usize) -> Option<(Degree, Degree)> {
        let Profile::Jets(peaks) = &self.cold else {
            return None;
        };
        // Two peaks of the equatorial jet, then a westward and an eastward
        // one for each zone.
        let (low, high) = (peaks.get(2 * n)?, peaks.get(2 * n + 1)?);
        Some((Degree(low.0), Degree(high.0)))
    }

    /// The share of the star-driven jet in the wind, 0 to 1.
    pub fn hot_share(&self) -> f64 {
        self.hot_share
    }
}

impl Profile {
    /// The wind (m/s) at the latitude `phi`, 0 to 90 degrees.
    fn at(&self, phi: f64) -> f64 {
        match self {
            Profile::Jets(peaks) => {
                let next = peaks
                    .partition_point(|p| p.0 < phi)
                    .clamp(1, peaks.len() - 1);
                let ((from, u), (to, v)) = (peaks[next - 1], peaks[next]);
                let way = (phi - from) / (to - from);
                (u + v) / 2.0 + (u - v) / 2.0 * (PI * way).cos()
            }
            Profile::Uranus(factor) => factor * uranus(phi),
            Profile::Neptune(factor) => factor * neptune(phi),
        }
    }
}

/// The peaks of a gas giant's jets, from the equator to the pole.
fn jets(giant: &Giant, spin: f64) -> Vec<(f64, f64)> {
    let radius = giant.radius.0;
    let depth = (JUPITER_DEPTH.0 * JUPITER_GRAVITY.0 / giant.gravity.0).min(DEEPEST_SHARE * radius);
    let peak = JUPITER_JET.0 * depth / JUPITER_DEPTH.0;
    // The cylinder that touches the bottom of the winds (Kaspi et al. 2020).
    let edge = (1.0 - depth / radius).acos().to_degrees();
    let shoulder = PEAK_SHARE * edge;
    // The first westward peak, placed so that the wind changes sign at the
    // edge.
    let crossing = (-(1.0 - WESTWARD_SHARE) / (1.0 + WESTWARD_SHARE)).acos() / PI;
    let mut latitude = shoulder + (edge - shoulder) / crossing;
    let mut peaks = vec![(0.0, peak), (shoulder, peak)];
    let mut share = -WESTWARD_SHARE;
    // Calibration: Lian & Showman's "characteristic jet speed" is the mean of
    // the two shares, and their spacing the one between jets of the same
    // sign, which gives Jupiter's count; they give it within a factor of 2.
    let speed = (EASTWARD_SHARE + WESTWARD_SHARE) / 2.0 * peak;
    while latitude < POLE.0 {
        peaks.push((latitude, share * peak));
        // Half the spacing between jets of the same sign, π (2U/β)^½ (Lian
        // & Showman 2010, Icarus, arXiv:0910.3065), β at the jet's latitude.
        let beta = 2.0 * spin * latitude.to_radians().cos() / radius;
        latitude += (FRAC_PI_2 * (2.0 * speed / beta).sqrt() / radius).to_degrees();
        share = if share < 0.0 {
            EASTWARD_SHARE
        } else {
            -WESTWARD_SHARE
        };
    }
    peaks.push((POLE.0, 0.0));
    peaks
}

/// Uranus's wind (m/s) at the planetographic latitude `phi` in degrees.
fn uranus(phi: f64) -> f64 {
    let sine = phi.to_radians().sin();
    let drift: f64 = URANUS_DRIFT
        .iter()
        .enumerate()
        .map(|(i, c)| c * legendre(2 * i, sine))
        .sum();
    let (equatorial, polar) = (URANUS_RADII.0.0, URANUS_RADII.1.0);
    let radius = equatorial / (1.0 + (polar / equatorial * phi.to_radians().tan()).powi(2)).sqrt();
    // Definition: degrees an hour to radians a second. Westward is the way
    // Uranus turns.
    -radius * drift.to_radians() / 3600.0
}

/// Neptune's wind (m/s) at the latitude `phi` in degrees.
fn neptune(phi: f64) -> f64 {
    let [a, b, c] = NEPTUNE_FIT;
    let taper = ((POLE.0 - phi) / (POLE.0 - NEPTUNE_TAPER.0)).min(1.0);
    (a + b * phi.powi(2) + c * phi.powi(4)) * taper
}

/// The peak (m/s) and the e-folding latitude (degrees) of the jet the star
/// drives: Koll & Komacek 2018's shear scaling, no faster than sound
/// (Calibration: they say faster winds can end in shocks, study 117 § 5),
/// as wide as the equatorial Rossby radius `(N H / β)^½` of an isothermal
/// air (Showman, Lewis & Fortney 2015).
fn hot_jet(giant: &Giant, spin: f64) -> (f64, f64) {
    let (radius, temperature) = (giant.radius.0, giant.equilibrium.0);
    let heating = ENGINE_EFFICIENCY * STEFAN_BOLTZMANN * temperature.powi(4);
    let engine =
        ENGINE_FACTOR * (TAU * radius * heating * giant.gravity.0 / ENGINE_PRESSURE.0).cbrt();
    let sound =
        (HEAT_CAPACITY / (HEAT_CAPACITY - GAS_CONSTANT) * GAS_CONSTANT * temperature).sqrt();
    let wave = GAS_CONSTANT * (temperature / HEAT_CAPACITY).sqrt();
    let width = (wave * radius / (2.0 * spin)).sqrt() / radius;
    (engine.min(sound), width.to_degrees())
}

/// The share of the star-driven jet, `1 / (1 + τ / solar day)`: the regime
/// changes where the radiative time `τ = p c_p / (4 g σ T³)` equals the
/// solar day (Showman, Lewis & Fortney 2015).
///
/// Calibration: the form of the mix; the paper says where the change is, not
/// how wide (study 117 § 6). A planet that slows towards one face to its
/// star has a solar day that grows without a jump, so the wind has none.
fn hot_share(giant: &Giant) -> f64 {
    if giant.equilibrium.0 <= 0.0 {
        return 0.0;
    }
    let radiative = HEATED_PRESSURE.0 * HEAT_CAPACITY
        / (4.0 * giant.gravity.0 * STEFAN_BOLTZMANN * giant.equilibrium.0.powi(3));
    let solar_days = (1.0 / giant.rotation.0 - 1.0 / giant.year.0).abs();
    1.0 / (1.0 + radiative * solar_days)
}

#[cfg(test)]
#[path = "giant_winds_tests.rs"]
mod tests;
