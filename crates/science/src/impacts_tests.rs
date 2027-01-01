use super::*;

/// A planet as `rates` reads it: surface gravity (m/s²), mean radius (km)
/// and semi-major axis (au), around the Sun.
#[derive(Clone, Copy)]
struct Planet {
    name: &'static str,
    gravity: f64,
    radius_km: f64,
    orbit_au: f64,
}

/// Source: NASA Planetary Fact Sheets (nssdc.gsfc.nasa.gov/planetary/
/// factsheet), "Surface gravity", "Volumetric mean radius" and
/// "Semimajor axis" of Mercury, Venus, Earth and Mars.
const PLANETS: [Planet; 4] = [
    Planet {
        name: "Mercury",
        gravity: 3.70,
        radius_km: 2439.7,
        orbit_au: 0.387,
    },
    Planet {
        name: "Venus",
        gravity: 8.87,
        radius_km: 6051.8,
        orbit_au: 0.723,
    },
    Planet {
        name: "Earth",
        gravity: 9.80,
        radius_km: 6371.0,
        orbit_au: 1.0,
    },
    Planet {
        name: "Mars",
        gravity: 3.71,
        radius_km: 3389.5,
        orbit_au: 1.524,
    },
];

/// Definition: metres per kilometre.
const KM: f64 = 1000.0;

/// Definition: a planet orbits no host but its star.
const NO_HOST: MetrePerSecond = MetrePerSecond(0.0);

fn rates_of(p: &Planet, star: SolarMass) -> ImpactRates {
    rates(
        star,
        AstronomicalUnit(p.orbit_au),
        MetrePerSecondSquared(p.gravity),
        Metre(p.radius_km * KM),
        NO_HOST,
    )
}

/// The crater of the same impactor against the Moon's, by π-scaling, from
/// a gravity and an impact speed ratio.
fn pi_scaled(gravity_ratio: f64, speed_ratio: f64) -> f64 {
    gravity_ratio.powf(-MU / (2.0 + MU)) * speed_ratio.powf(2.0 * MU / (2.0 + MU))
}

/// Definition: the tolerance the page gives the look-alikes, 20 %.
const WITHIN: f64 = 0.2;

fn near(x: f64, target: f64) -> bool {
    (x / target - 1.0).abs() <= WITHIN
}

#[test]
fn the_solar_systems_planets_have_their_published_crater_production() {
    /// Source: impact rate, mean impact speed and surface gravity against
    /// the Moon's, Le Feuvre & Wieczorek 2011, Table 3 (Mercury, Venus,
    /// Earth); for Mars, Hartmann 2005 (PSI isochron page): 2.6 times the
    /// Moon's flux and a crater 0.865 × 0.868 = 0.751 times the Moon's.
    const TARGETS: [(f64, f64, f64); 3] = [(1.82, 2.16, 2.2), (1.75, 1.28, 5.3), (1.58, 1.04, 5.9)];
    /// Source: see [`TARGETS`].
    const MARS: (f64, f64) = (2.6, 0.751);
    for (p, (flux, speed, gravity)) in PLANETS.iter().zip(TARGETS) {
        let r = rates_of(p, SolarMass(1.0));
        assert!(near(r.flux.0, flux), "{} flux {}", p.name, r.flux.0);
        let scale = pi_scaled(gravity, speed);
        assert!(
            near(r.crater_scale.0, scale),
            "{} scale {} against {scale}",
            p.name,
            r.crater_scale.0
        );
    }
    let mars = rates_of(&PLANETS[3], SolarMass(1.0));
    assert!(near(mars.flux.0, MARS.0), "Mars flux {}", mars.flux.0);
    assert!(
        near(mars.crater_scale.0, MARS.1),
        "Mars scale {}",
        mars.crater_scale.0
    );
}

#[test]
fn the_moon_gets_the_moons_flux() {
    let moon = rates(
        SolarMass(1.0),
        AstronomicalUnit(1.0),
        MOON_SURFACE_GRAVITY,
        MOON_MEAN_RADIUS,
        NO_HOST,
    );
    assert!((moon.flux.0 - 1.0).abs() < 1e-12, "{}", moon.flux.0);
}

#[test]
fn the_moons_cited_impact_speed_is_the_reference() {
    // Earth's crater takes its speed against the Moon's cited 19.7 km/s,
    // not against a Moon rebuilt from Earth's encounter speed (17.3 km/s).
    let earth = &PLANETS[2];
    let g = MetrePerSecondSquared(earth.gravity);
    let v_inf = encounter_speed(SolarMass(1.0), AstronomicalUnit(1.0)).0;
    let v_esc = escape_speed(g, Metre(earth.radius_km * KM)).0;
    let expected = pi_scaled(
        g.0 / MOON_SURFACE_GRAVITY.0,
        (v_inf.powi(2) + v_esc.powi(2)).sqrt() / MOON_IMPACT_SPEED.0,
    );
    let scale = rates_of(earth, SolarMass(1.0)).crater_scale.0;
    assert!(
        (scale / expected - 1.0).abs() < 1e-12,
        "{scale} against {expected}"
    );
}

#[test]
fn no_orbit_or_star_pushes_the_impacts_past_their_ceilings() {
    /// Definition: the swept orbits, au, from legacy's closest request
    /// (`request::ORBIT_AU.min`) to 30 au, and the steps.
    const ORBITS: (f64, f64, i32) = (0.005, 30.0, 200);
    /// Definition: the swept star masses, solar masses: an M dwarf, the
    /// Sun and an A star.
    const STARS: [f64; 3] = [0.15, 1.0, 2.5];
    for p in &PLANETS {
        let ceiling = crater_ceiling(MetrePerSecondSquared(p.gravity)).0;
        for star in STARS {
            let (lo, hi, steps) = (ORBITS.0.ln(), ORBITS.1.ln(), ORBITS.2);
            for k in 0..=steps {
                let orbit = (lo + (hi - lo) * f64::from(k) / f64::from(steps)).exp();
                let r = rates(
                    SolarMass(star),
                    AstronomicalUnit(orbit),
                    MetrePerSecondSquared(p.gravity),
                    Metre(p.radius_km * KM),
                    NO_HOST,
                );
                let at = format!("{} around {star} Msun at {orbit} au", p.name);
                assert!(r.flux.0.is_finite() && r.flux.0 > 0.0, "{at}: {}", r.flux.0);
                assert!(r.flux.0 <= MOST_IMPACTS, "{at}: flux {}", r.flux.0);
                assert!(
                    r.crater_scale.0.is_finite() && r.crater_scale.0 <= ceiling * (1.0 + 1e-12),
                    "{at}: scale {} over {ceiling}",
                    r.crater_scale.0
                );
            }
        }
    }
}

#[test]
fn no_orbit_gets_more_than_a_few_times_marss_flux() {
    // Ported from legacy: from 0.3 to 3 au of the Sun, a Mars-sized and an
    // Earth-sized planet stay within 3.5 times Mars's 2.6, the crossers'
    // ceiling at work near the belt.
    /// Source: Mars's flux against the Moon's, 2.6 (Hartmann 2005).
    const MARS_FLUX: f64 = 2.6;
    /// Definition: legacy's bound, a few times Mars's flux.
    const FEW: f64 = 3.5;
    /// Definition: the swept orbits, au, and the steps, as legacy swept
    /// them.
    const ORBITS: (f64, f64, i32) = (0.3, 0.01, 270);
    for p in [&PLANETS[2], &PLANETS[3]] {
        for k in 0..=ORBITS.2 {
            let orbit = ORBITS.0 + ORBITS.1 * f64::from(k);
            let flux = rates_of(
                &Planet {
                    orbit_au: orbit,
                    ..*p
                },
                SolarMass(1.0),
            )
            .flux
            .0;
            assert!(
                flux.is_finite() && flux > 0.0 && flux < FEW * MARS_FLUX,
                "{} at {orbit} au: {flux}",
                p.name
            );
        }
    }
}

#[test]
fn the_ceilings_are_smooth_and_never_crossed() {
    for s in [1.0, 10.0, 1e3, 1e9] {
        assert!(bounded(s, MOST_IMPACTS) <= MOST_IMPACTS, "{s}");
        assert!(bounded(s, MOST_CROSSERS) <= MOST_CROSSERS, "{s}");
        assert!(bounded_speed(s) <= FASTEST_IMPACT, "{s}");
    }
    assert!((bounded(1.0, MOST_IMPACTS) - 1.0).abs() < 1e-12);
    assert_eq!(bounded_speed(SPEED_KNEE), SPEED_KNEE);
    // The slope is 1 on both sides of the knee.
    /// Definition: the step of the finite difference.
    const H: f64 = 1e-6;
    let slope = (bounded_speed(SPEED_KNEE + H) - SPEED_KNEE) / H;
    assert!((slope - 1.0).abs() < 1e-4, "{slope}");
}

/// A giant and its moons, as `rates` reads them.
struct Giant {
    /// Gravitational parameter, 10⁶ km³/s².
    gm: f64,
    orbit_au: f64,
    moons: &'static [Moon],
}

/// A moon: its gravitational parameter (km³/s²), mean radius (km) and
/// semi-major axis (km); the published mean time between its impacts of
/// bodies over 1 km (Myr) and their mean speed (km/s).
struct Moon(&'static str, f64, f64, f64, f64, f64);

/// Source: NASA Planetary Fact Sheets (GM and semi-major axis of the
/// giants); JPL Solar System Dynamics, "Planetary Satellite Physical
/// Parameters" and "Mean Elements" (GM, mean radius and semi-major axis of
/// the moons); Nesvorný et al. 2023 (arXiv:2307.15670), Tables 1 to 3, with
/// comet disruption (times between impacts and speeds).
const GIANTS: [Giant; 3] = [
    Giant {
        gm: 126.687,
        orbit_au: 5.203,
        moons: &[
            Moon("Io", 5959.9, 1821.5, 421_800.0, 2.7, 31.5),
            Moon("Europa", 3202.7, 1560.8, 671_100.0, 5.1, 25.2),
            Moon("Ganymede", 9887.8, 2631.2, 1_070_400.0, 3.2, 20.0),
            Moon("Callisto", 7179.3, 2410.3, 1_882_700.0, 5.7, 15.5),
        ],
    },
    Giant {
        gm: 37.931,
        orbit_au: 9.537,
        moons: &[
            Moon("Mimas", 2.503, 198.2, 186_000.0, 230.0, 26.6),
            Moon("Enceladus", 7.210, 252.1, 238_400.0, 160.0, 23.3),
            Moon("Tethys", 41.21, 531.1, 295_000.0, 41.0, 20.9),
            Moon("Dione", 73.12, 561.4, 377_700.0, 45.0, 18.4),
            Moon("Rhea", 153.94, 763.5, 527_200.0, 32.0, 15.8),
            Moon("Titan", 8978.1, 2574.8, 1_221_900.0, 5.0, 11.2),
            Moon("Iapetus", 120.52, 734.3, 3_561_700.0, 150.0, 7.7),
        ],
    },
    Giant {
        gm: 5.794,
        orbit_au: 19.191,
        moons: &[
            Moon("Miranda", 4.3, 235.8, 129_846.0, 65.0, 12.7),
            Moon("Ariel", 83.5, 578.9, 190_929.0, 16.0, 10.6),
            Moon("Umbriel", 85.1, 584.7, 265_986.0, 18.0, 9.2),
            Moon("Titania", 226.9, 788.9, 436_298.0, 17.0, 7.3),
            Moon("Oberon", 205.3, 761.4, 583_511.0, 23.0, 6.5),
        ],
    },
];

/// Escape speed at the distance `km` of a body of parameter `gm`, km³/s².
fn escape_at(gm: f64, km: f64) -> MetrePerSecond {
    MetrePerSecond((2.0 * gm / km).sqrt() * KM)
}

/// The surface gravity and the rates of `moon` round `giant`.
fn moon_rates(giant: &Giant, &Moon(_, gm, radius, axis, ..): &Moon) -> (f64, ImpactRates) {
    let gravity = gm / radius.powi(2) * KM;
    let rates = rates(
        SolarMass(1.0),
        AstronomicalUnit(giant.orbit_au),
        MetrePerSecondSquared(gravity),
        Metre(radius * KM),
        escape_at(giant.gm * 1e6, axis),
    );
    (gravity, rates)
}

/// The moons of Jupiter and Saturn get the published flux within 25 %,
/// inside the factor of 3 to 6 between published rates of Jupiter's
/// impacts (arXiv:2501.17509). Uranus's get a sixth of it: the declared
/// departure (`docs/science/impact-craters.md`).
#[test]
fn a_giants_moons_are_struck_as_published() {
    /// Source: the Earth is struck by a body over 1 km every 650 kyr
    /// (Nesvorný et al. 2024, NEOMOD 2, arXiv:2312.09406) and 20 times as
    /// often as the Moon (Nesvorný et al. 2023, NEOMOD, arXiv:2306.09521).
    const MOON_IMPACTS_PER_MYR: f64 = 1.0 / 0.65 / 20.0;
    /// Definition: the tolerance on Jupiter's and Saturn's moons.
    const WITHIN_MOONS: f64 = 0.25;
    /// Definition: the range of Uranus's moons, this law's over published.
    const URANUS: std::ops::Range<f64> = 0.12..0.19;
    for (giant, held) in GIANTS.iter().zip([true, true, false]) {
        for moon in giant.moons {
            let Moon(name, _, radius, _, every, _) = *moon;
            let area = (radius * KM / MOON_MEAN_RADIUS.0).powi(2);
            let published = 1.0 / every / area / MOON_IMPACTS_PER_MYR;
            let ratio = moon_rates(giant, moon).1.flux.0 / published;
            let ok = if held {
                (ratio - 1.0).abs() <= WITHIN_MOONS
            } else {
                URANUS.contains(&ratio)
            };
            assert!(ok, "{name}: {ratio} times {published}");
        }
    }
}

/// Every moon's crater is the one its published impact speed digs on its
/// own gravity: the law's speeds are within 6 % of the published ones.
#[test]
fn a_giants_moons_craters_follow_the_published_speeds() {
    /// Definition: 6 % on the speed, through π-scaling's 0.43 power.
    const WITHIN_CRATER: f64 = 0.026;
    for giant in &GIANTS {
        for moon in giant.moons {
            let Moon(name, .., speed) = *moon;
            let (gravity, r) = moon_rates(giant, moon);
            let published = pi_scaled(
                gravity / MOON_SURFACE_GRAVITY.0,
                bounded_speed(speed * KM / MOON_IMPACT_SPEED.0),
            );
            let ratio = r.crater_scale.0 / published;
            assert!((ratio - 1.0).abs() <= WITHIN_CRATER, "{name}: {ratio}");
        }
    }
}

/// A host's focusing keeps the ceilings, however heavy and close it is,
/// and the Moon's own host barely focuses.
#[test]
fn a_hosts_focusing_keeps_the_ceilings() {
    let struck = |escape| {
        rates(
            SolarMass(1.0),
            AstronomicalUnit(1.0),
            MOON_SURFACE_GRAVITY,
            MOON_MEAN_RADIUS,
            escape,
        )
    };
    // Definition: up to the escape speed from ten Jupiters at one Jupiter
    // radius, about 190 km/s.
    for km_s in [1.0, 30.0, 190.0] {
        let r = struck(MetrePerSecond(km_s * KM));
        assert!(r.flux.0 > 1.0 && r.flux.0 <= MOST_IMPACTS, "{}", r.flux.0);
        assert!(r.crater_scale.0 <= crater_ceiling(MOON_SURFACE_GRAVITY).0);
    }
    // Source: the Moon's semi-major axis, 384 400 km (NASA Moon Fact Sheet).
    let moon = struck(escape_at(EARTH_MASS_PARAMETER / 1e9, 384_400.0));
    assert!((1.0..1.01).contains(&moon.flux.0), "{}", moon.flux.0);
}
