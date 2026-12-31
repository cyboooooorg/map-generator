//! A planet's or a moon's impact flux and crater size against the Moon's, from its
//! orbit: the asteroids' supply where it orbits, their speed there and the
//! planet's own gravity. Every ratio is against the Moon, the reference of
//! the lunar crater chronology: a body at 1 au from a Sun-like star, with
//! the Moon's gravity and escape speed. See `docs/science/impact-craters.md`
//! (The flux from the orbit; Where it departs from the science).
//!
//! Ported from the tag `legacy-final` (`impacts.rs`, `rates`), with two
//! changes decided for #958: the impactors are the Solar System's (the
//! legacy's system impact factor needs the belts, T8), and the belt sits
//! at the disk's ice line ([`crate::orbit::ice_line`]), not at
//! `2.7 √L` au. A moon adds its planet's gravity to the same rule (#977):
//! legacy's `giant_moon_flux` with the moon's own focusing, its speed and
//! its gravity in the crater size, and the focusing under [`MOST_IMPACTS`].

use crate::constants::{
    EARTH_EQUATORIAL_RADIUS, EARTH_MASS_PARAMETER, MOON_MEAN_RADIUS, MOON_SURFACE_GRAVITY,
};
use crate::orbit::{ICE_LINE_OF_THE_SUN, ice_line};
use crate::units::{
    AstronomicalUnit, Metre, MetrePerSecond, MetrePerSecondSquared, MoonCrater, MoonFlux, SolarMass,
};

/// Source: the Moon's mean impact speed, 19.7 km/s (Le Feuvre &
/// Wieczorek 2011, "Nonuniform cratering of the Moon and a revised crater
/// chronology of the inner Solar System", *Icarus* 214, 1,
/// doi:10.1016/j.icarus.2011.03.010; the text beside Table 3, read in the
/// HAL accepted manuscript hal-00768797).
pub const MOON_IMPACT_SPEED: MetrePerSecond = MetrePerSecond(19_700.0);

/// Source: Earth's mean impact speed over the Moon's, 1.04 (Le Feuvre &
/// Wieczorek 2011, Table 3).
pub const EARTH_IMPACT_RATIO: f64 = 1.04;

/// Source: the π-scaling exponent μ of hard rock, 0.55 (0.55 for wet
/// soil and water too, 0.41 for dry sand and lunar regolith): Holsapple's
/// scaling table, as reproduced by Singer, Jolliff & McKinnon 2020 (*JGR
/// Planets* 125, e2019JE006313, doi:10.1029/2019JE006313, Table S1, "from
/// a website maintained by Dr. Holsapple", after Holsapple 1993, *Annu.
/// Rev. Earth Planet. Sci.* 21, 333). Holsapple's own site was not
/// reachable.
pub const MU: f64 = 0.55;

/// Source: main-belt asteroids per near-Earth asteroid, both larger than
/// 1 km: (1.2 ± 0.5) × 10⁶ in the main belt (Tedesco & Désert 2002, *AJ*
/// 123, 2070, abstract) over 981 ± 19 near-Earth ones (Mainzer et al.
/// 2011, *ApJ* 743, 156, abstract).
pub const BELT_PER_CROSSER: f64 = 1.2e6 / 981.0;

/// Calibration: the spread of the belt's eccentricities, as a Rayleigh
/// law's σ: how far inside the belt its asteroids still cross an orbit.
/// No source gives it; set so that Mars (NASA fact sheet: 1.524 au from
/// the Sun, 3.71 m/s², 3389.5 km) gets Hartmann's 2.6 times the Moon's
/// flux (Hartmann 2005, *Icarus* 174, 294, the PSI isochron page) under
/// [`MOST_CROSSERS`] and [`MOST_IMPACTS`]: 2.61. Legacy's 0.135 was set on
/// its `mars-like` archetype's inputs and gives the real Mars 2.91.
pub const BELT_ECCENTRICITY: f64 = 0.1305;

/// Calibration: the most crossers an orbit gets against the Moon's, the
/// ceiling of [`bounded`]. A planet near the belt clears it or is
/// destabilised by it, so the belt's own asteroids never strike it as
/// they strike each other; the Mars-crossers that remain give Mars about
/// three times the Moon's flux (Le Feuvre & Wieczorek 2011, Table 3: 2.76
/// averaged, 3.20 today). No source gives the rate between Mars and the
/// belt: 6, about twice what Mars gets, keeps Mars's 2.6 reachable.
pub const MOST_CROSSERS: f64 = 6.0;

/// Calibration: the most impacts an orbit gets against the Moon's, the
/// crossers, their speed and the planet's focusing together, the ceiling
/// of [`bounded`]: the encounter speed grows as `√(M★ / a)` without end
/// close to a star. No source; 20 keeps the Solar System's look-alikes
/// within a few percent of their unbounded flux (Mercury, Venus and Earth
/// lose 2 to 3 %). A moon's focusing by its planet is under it too (#977):
/// Io loses 17 %.
pub const MOST_IMPACTS: f64 = 20.0;

/// Calibration: the fastest mean impact a crater is scaled with, against
/// [`MOON_IMPACT_SPEED`], the ceiling of [`bounded_speed`]: Mercury's mean
/// impact speed, 2.16 times the Moon's (Le Feuvre & Wieczorek 2011,
/// Table 3), the fastest of the terrestrial planets. The speed's
/// `√(M★ / a)` reaches any value close to a star, and π-scaling has not
/// been tested much beyond the Solar System's impact speeds.
pub const FASTEST_IMPACT: f64 = 2.16;

/// Calibration: the speed ratio up to which [`bounded_speed`] leaves the
/// impact speed as it is. No source; above every Solar System
/// look-alike's (Mercury's 1.42 by this rule), so that none of them
/// moves.
pub const SPEED_KNEE: f64 = 1.5;

/// Source: the mean square speed a moon meets its impactors at adds
/// `3 v_K²` to `v∞²`, `v_K` its orbital speed: the `2 v_K²` of their fall to
/// it and the `v_K²` of its own motion, at right angles on average (Zahnle
/// et al. 2003, *Icarus* 163, 263, as quoted by arXiv:2501.17509, "with
/// Pythagoras' theorem"). In squares of the planet's escape speed there,
/// `√2 v_K`: 1.5.
const MOON_ENCOUNTER: f64 = 1.5;

/// A body's impacts against the Moon's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactRates {
    /// Impactors striking it per unit area and time.
    pub flux: MoonFlux,
    /// Diameter of the crater the same impactor digs on it.
    pub crater_scale: MoonCrater,
}

/// Escape speed of a body of surface gravity `g` and radius `radius`,
/// `√(2 g R)`.
fn escape_speed(g: MetrePerSecondSquared, radius: Metre) -> MetrePerSecond {
    MetrePerSecond((2.0 * g.0 * radius.0).sqrt())
}

/// Encounter speed of the impactors far from a body (`v∞`) on an orbit of
/// semi-major axis `orbit` around a star of mass `star`: Earth's, its mean
/// impact speed ([`MOON_IMPACT_SPEED`] × [`EARTH_IMPACT_RATIO`]) without
/// its own escape speed `√(2 G M⊕ / R⊕)` (11.2 km/s), 17.2 km/s, scaled as
/// the orbital speed `√(G M★ / a)`.
fn encounter_speed(star: SolarMass, orbit: AstronomicalUnit) -> MetrePerSecond {
    let earth_escape = (2.0 * EARTH_MASS_PARAMETER / EARTH_EQUATORIAL_RADIUS.0).sqrt();
    let earth = ((MOON_IMPACT_SPEED.0 * EARTH_IMPACT_RATIO).powi(2) - earth_escape.powi(2)).sqrt();
    MetrePerSecond(earth * (star.0 / orbit.0).sqrt())
}

/// The asteroids crossing an orbit `x` times the belt's distance, against
/// the near-Earth ones: those everywhere (1), and the belt's own where
/// their eccentricity reaches it, `1 − x` for a Rayleigh law of spread
/// [`BELT_ECCENTRICITY`].
fn crossers(x: f64) -> f64 {
    let e = 1.0 - x;
    1.0 + BELT_PER_CROSSER * (-e * e / (2.0 * BELT_ECCENTRICITY * BELT_ECCENTRICITY)).exp()
}

/// A ratio `s` against the Moon's bounded smoothly by `ceiling`:
/// `s C / (s + C − 1)`, 1 at the Moon's and rising to the ceiling, never
/// above it.
fn bounded(s: f64, ceiling: f64) -> f64 {
    s * ceiling / (s + ceiling - 1.0)
}

/// An impact speed ratio `s` against the Moon's, unchanged up to
/// [`SPEED_KNEE`] and bounded smoothly beyond it by [`FASTEST_IMPACT`]
/// (`tanh`, its slope continuous at the knee).
fn bounded_speed(s: f64) -> f64 {
    if s <= SPEED_KNEE {
        return s;
    }
    let room = FASTEST_IMPACT - SPEED_KNEE;
    SPEED_KNEE + room * ((s - SPEED_KNEE) / room).tanh()
}

/// Impact flux and crater size of a body of surface gravity `gravity`
/// and radius `radius`, on an orbit of semi-major axis `orbit` around a
/// star of mass `star`, against the Moon's, among the Solar System's
/// impactors. A moon takes its planet's `orbit`, and `host_escape`, the
/// escape speed from its planet at the moon's distance; 0 for a planet.
///
/// The flux per unit area is the impact rate of a body in a swarm,
/// crossers × encounter speed × gravitational cross-section
/// `π R² (1 + (v_host² + v_esc²) / v∞²)`, each against the Moon's (the
/// host's focusing: Zahnle et al. 2003, as quoted by arXiv:2501.17509);
/// the crossers are
/// those of a belt at the star's ice line ([`crossers`], [`ice_line`]),
/// bounded by [`MOST_CROSSERS`], the whole flux by [`MOST_IMPACTS`]. The
/// crater of the same impactor scales as `g^(−μ/(2+μ)) v^(2μ/(2+μ))`
/// (π-scaling in the gravity regime, [`MU`]), with the impact speed
/// `v = √(v∞² + 1.5 v_host² + v_esc²)` against the Moon's cited [`MOON_IMPACT_SPEED`],
/// bounded by [`bounded_speed`].
pub fn rates(
    star: SolarMass,
    orbit: AstronomicalUnit,
    gravity: MetrePerSecondSquared,
    radius: Metre,
    host_escape: MetrePerSecond,
) -> ImpactRates {
    let v_inf = encounter_speed(star, orbit).0;
    let v_esc = escape_speed(gravity, radius).0;
    let moon_inf = encounter_speed(SolarMass(1.0), AstronomicalUnit(1.0)).0;
    let moon_esc = escape_speed(MOON_SURFACE_GRAVITY, MOON_MEAN_RADIUS).0;

    let supply = bounded(
        crossers(orbit.0 / ice_line(star).0) / crossers(1.0 / ICE_LINE_OF_THE_SUN.0),
        MOST_CROSSERS,
    );
    let speed = v_inf / moon_inf;
    let focusing = (1.0 + (v_esc / v_inf).powi(2) + (host_escape.0 / v_inf).powi(2))
        / (1.0 + (moon_esc / moon_inf).powi(2));
    let flux = bounded(supply * speed * focusing, MOST_IMPACTS);

    // Against the Moon's cited speed, not one rebuilt from Earth's
    // encounter speed (17.3 km/s): Le Feuvre & Wieczorek's Moon and Earth
    // do not share one v∞.
    let impact = (v_inf.powi(2) + v_esc.powi(2) + MOON_ENCOUNTER * host_escape.0.powi(2)).sqrt();
    ImpactRates {
        flux: MoonFlux(flux),
        crater_scale: pi_scaled(gravity, bounded_speed(impact / MOON_IMPACT_SPEED.0)),
    }
}

/// The largest crater [`rates`] gives a body of surface gravity
/// `gravity` against the Moon's: the π-scaled crater at the fastest
/// impact, [`FASTEST_IMPACT`]. Public as the law's bound: the tier-2
/// test of the published impacts checks every surface under it.
pub fn crater_ceiling(gravity: MetrePerSecondSquared) -> MoonCrater {
    pi_scaled(gravity, FASTEST_IMPACT)
}

/// The crater of the same impactor against the Moon's, on a surface of
/// gravity `gravity` struck `speed` times as fast as the Moon:
/// `(g / g_m)^(−μ/(2+μ)) (v / v_m)^(2μ/(2+μ))`.
fn pi_scaled(gravity: MetrePerSecondSquared, speed: f64) -> MoonCrater {
    MoonCrater(
        (gravity.0 / MOON_SURFACE_GRAVITY.0).powf(-MU / (2.0 + MU))
            * speed.powf(2.0 * MU / (2.0 + MU)),
    )
}

#[cfg(test)]
#[path = "impacts_tests.rs"]
mod tests;
