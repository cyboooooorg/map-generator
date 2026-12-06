//! The thresholds of the planet classes: the hot giants' period, the
//! super-Earth's radius, the ocean world's basins, the runaway's dense
//! air, and the ice crust's icy bulk and surface water. The class itself
//! is read in `system::planet`, off the chain's result.
//!
//! Values of study
//! [27](https://github.com/cyboooooorg/map-generator/wiki/27-life-and-class-audit),
//! decided on 2026-11-24. Pages: `docs/science/planet-interiors.md`,
//! "Classes", and `docs/science/planet-atmospheres.md`, "The chain and the
//! surface classes".

use crate::constants::STANDARD_GRAVITY;
use crate::units::{Bar, Day, EarthRadius, Metre, MetrePerSecondSquared};

/// Source: a hot Jupiter has "P < 10 d" (Wright et al. 2012, *ApJ* 753,
/// 160, doi:10.1088/0004-637X/753/2/160, § 3); Dawson & Johnson 2018
/// ("Origins of hot Jupiters") use the same line. A hot giant, Jupiter or
/// Neptune, has a period of at most 10 days; the families draw their hot
/// Jupiters within it too. Page: `docs/science/planet-interiors.md`,
/// "Classes".
pub const HOT_GIANT_MAX_PERIOD: Day = Day(10.0);

/// Source: "Earth-size (Rp < 1.25 R⊕)" (Borucki et al. 2011, *ApJ* 736,
/// 19, doi:10.1088/0004-637X/736/1/19): a rocky planet of 1.25 R⊕ or more
/// is a super-Earth. Page: `docs/science/planet-interiors.md`, "Classes".
pub const SUPER_EARTH_MIN_RADIUS: EarthRadius = EarthRadius(1.25);

/// Source: an Earth-size planet's basins hold at most "5.2x10^18 m^3, or
/// a mass of 3.7 M_o" Earth oceans (Cowan & Abbot 2014, *ApJ* 781, 27,
/// doi:10.1088/0004-637X/781/1/27, § 2.4): past that no land shows. Page:
/// `docs/science/planet-atmospheres.md`, "The ocean world".
pub const BASIN_OCEANS: f64 = 3.7;

/// The Earth oceans a body of `radius` and surface `gravity` holds in its
/// basins before all its land drowns: `BASIN_OCEANS · (R/R⊕)² · (g⊕/g)`
/// (Cowan & Abbot 2014: the basins' depth scales as `1/g`, Eq. 11, and
/// their area as `R²`). `g⊕` is [`STANDARD_GRAVITY`], which stands for
/// Earth's surface gravity (a `Definition:`). Takes a positive gravity.
pub fn basin_capacity_oceans(radius: EarthRadius, gravity: MetrePerSecondSquared) -> f64 {
    BASIN_OCEANS * radius.0 * radius.0 * (STANDARD_GRAVITY.0 / gravity.0)
}

/// Calibration: the air over which a planet in runaway is a runaway
/// greenhouse rather than a bare rock, 1 bar (Venus has 92; a runaway
/// that lost its air is a bare rock). Searched and not found: a pressure
/// that parts a runaway greenhouse from a bare rock; the published
/// criteria are the absorbed light (Goldblatt et al. 2013,
/// doi:10.1038/ngeo1892) or the distance to the star (Hamano et al.
/// 2013). Kept from legacy (study 27). Page:
/// `docs/science/planet-atmospheres.md`, "The dense air".
pub const DENSE_AIR_BAR: Bar = Bar(1.0);

/// Calibration: the least global equivalent layer of surface water
/// (`science::habitable::global_equivalent_layer`) that makes an icy
/// body's crust ice, 3 km, for the ice world class and the ice lid alike
/// (`system::planet::classify::ice_crust`, #1006). Not a published value: no paper read gives a
/// surface water at which a crust craters as ice rather than rock. It is
/// inferred from three results: an ice crust shapes the craters about
/// twice as wide as it is deep (Europa's ~8 km shell gives its ~17 km
/// craters, Silber & Johnson 2017, doi:10.1002/2017JE005456; Schenk 2002,
/// doi:10.1038/417419a, ties its 4 and 8 km transitions to warm ice at 7
/// to 8 km); a shell under 3 to 4 km keeps no central peaks (Turtle &
/// Pierazzo 2001, as Silber & Johnson report it); and a crust with 30 to
/// 40 % of ice still keeps rock-like craters (Ceres, Bland et al. 2016,
/// doi:10.1038/ngeo2743; Durham et al. 1992, doi:10.1029/92JE02326, for
/// the stiffening). 3 km is the low end of the central-peak shell: about
/// 1.1 Earth oceans on an Earth-size body, 0.3 on a Mars-size one. Page:
/// `docs/science/planet-interiors.md`, "Calibration of the ice crust's
/// surface water".
pub const ICE_CRUST_MIN_LAYER: Metre = Metre(3_000.0);

/// Calibration: least share of the mass in water and ices that makes a
/// body without an envelope icy, 0.05: it responds to tides as an icy one
/// (`system::planet::heat::tidal_kind`), and with [`ICE_CRUST_MIN_LAYER`]
/// its crust is ice (`system::planet::classify::ice_crust`, the ice world
/// class and the ice lid). Searched: a published threshold of the tidal
/// response against the composition; none found (study
/// `heat-and-composition.md` section A4). From legacy: Europa (about 8 %
/// water) is icy, Io and Earth (0.02 %) are rocky. Page:
/// `docs/science/planet-interiors.md`, "Classes" and "Calibrations of the
/// interior and the heat".
pub const ICY_MIN_WATER: f64 = 0.05;

#[cfg(test)]
#[path = "classes_tests.rs"]
mod tests;
