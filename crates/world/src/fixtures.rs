//! Reference bodies for the relief tests and previews: Earth, Mars and
//! Venus with their published radius and gravity, on the structure of
//! the timeline's Earth-like fixture. Behind the `fixtures` feature.

use science::constants::{EARTH_MASSES_PER_JUPITER_MASS, JUPITER_SIDEREAL_DAY};
use science::constants::{EARTH_MEAN_RADIUS, MARS_SURFACE_GRAVITY, STANDARD_GRAVITY};
use science::giants::JUPITER_RADIUS;
use science::units::{Day, EarthMass, EarthRadius, Fraction, Metre, MetrePerSecondSquared};
use timeline::fixtures::{earth_like_fixture, leaf};
use timeline::{PlanetClass, PlanetState, TectonicRegime, Trace, WindProfile};

/// Source: Mars's volumetric mean radius, 3389.5 km (NASA Mars Fact
/// Sheet, <https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html>).
pub const MARS_RADIUS: Metre = Metre(3389.5e3);

/// Source: Venus's volumetric mean radius, 6051.8 km (NASA Venus Fact
/// Sheet, <https://nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html>).
const VENUS_RADIUS: Metre = Metre(6051.8e3);

/// Source: Venus's equatorial surface gravity, 8.87 m/s^2 (NASA Venus
/// Fact Sheet).
const VENUS_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(8.87);

/// An Earth-like fixture with its radius, surface gravity (m/s^2),
/// tectonic regime and ocean share replaced; `None` removes the liquid.
pub fn relief_body(
    trace: &mut Trace,
    regime: TectonicRegime,
    radius: Metre,
    gravity: f64,
    ocean_share: Option<f64>,
) -> PlanetState {
    let mut state = earth_like_fixture(trace, science::constants::SOLAR_AGE.0);
    state.bulk.radius = leaf(trace, "bulk.radius", EarthRadius::from(radius));
    state.bulk.surface_gravity = leaf(trace, "bulk.gravity", MetrePerSecondSquared(gravity));
    let surface = state.surface.as_mut().unwrap();
    surface.regime = leaf(trace, "surface.regime", regime);
    match ocean_share {
        Some(share) => {
            let liquid = surface.liquid.as_mut().unwrap();
            liquid.ocean_share = leaf(trace, "liquid.share", Fraction::new(share).unwrap());
        }
        None => surface.liquid = None,
    }
    state
}

/// Earth: mean radius 6371.0 km, standard gravity 9.80665 m/s^2 (NASA
/// Planetary Fact Sheet, <https://nssdc.gsfc.nasa.gov/planetary/factsheet/>;
/// the constants of the science crate). Plates, 71 % ocean.
pub fn earth_relief_fixture(trace: &mut Trace) -> PlanetState {
    relief_body(
        trace,
        TectonicRegime::Plates,
        EARTH_MEAN_RADIUS,
        STANDARD_GRAVITY.0,
        // Source: Earth's ocean cover, about 0.71: Cogley 1984's continental crust covers
        // 0.41 of the surface, 30.6 % of it under the sea, 1 - 0.41 x 0.694 = 0.715
        // (docs/science/mountains-and-gravity.md).
        Some(0.71),
    )
}

/// Mars: [`MARS_RADIUS`], mean surface gravity [`MARS_SURFACE_GRAVITY`]
/// (NASA Mars Fact Sheet). A stagnant lid.
pub fn mars_relief_fixture(trace: &mut Trace, ocean_share: Option<f64>) -> PlanetState {
    relief_body(
        trace,
        TectonicRegime::Stagnant,
        MARS_RADIUS,
        MARS_SURFACE_GRAVITY.0,
        ocean_share,
    )
}

/// Venus: `VENUS_RADIUS` and `VENUS_GRAVITY`; no liquid, episodic
/// resurfacing.
pub fn venus_relief_fixture(trace: &mut Trace) -> PlanetState {
    relief_body(
        trace,
        TectonicRegime::Episodic,
        VENUS_RADIUS,
        VENUS_GRAVITY.0,
        None,
    )
}

/// Source: Jupiter's gravity `G M / R²` at its equatorial radius, 24.79
/// m/s² (NASA Jupiter Fact Sheet).
const JUPITER_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(24.79);

/// Jupiter's mass, radius, gravity, day and year, without ground, as a planet of
/// `class` with the `profile` of an ice giant's winds. It keeps the Earth's
/// sunlight, too weak to change its winds by 2 m/s.
pub fn giant_fixture(
    trace: &mut Trace,
    class: PlanetClass,
    profile: Option<WindProfile>,
) -> PlanetState {
    let mut state = earth_like_fixture(trace, science::constants::SOLAR_AGE.0);
    state.surface = None;
    state.class = leaf(trace, "giant.class", class);
    state.wind_profile = profile.map(|p| leaf(trace, "giant.wind", p));
    let mass = EarthMass(EARTH_MASSES_PER_JUPITER_MASS);
    state.bulk.mass = leaf(trace, "giant.mass", mass);
    state.bulk.radius = leaf(trace, "giant.radius", EarthRadius::from(JUPITER_RADIUS));
    state.bulk.surface_gravity = leaf(trace, "giant.gravity", JUPITER_GRAVITY);
    state.spin.rotation_period = leaf(trace, "giant.day", Day::from(JUPITER_SIDEREAL_DAY));
    // Source: Jupiter's sidereal year, 4332.589 days (NASA Jupiter Fact Sheet).
    state.year = leaf(trace, "giant.year", Day(4332.589));
    state.orbit.period = state.year;
    state
}
