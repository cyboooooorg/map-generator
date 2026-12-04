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

/// Definition: kilometres per metre.
const KM: f64 = 1000.0;

fn rates_of(p: &Planet, star: SolarMass) -> ImpactRates {
    rates(
        star,
        AstronomicalUnit(p.orbit_au),
        MetrePerSecondSquared(p.gravity),
        Metre(p.radius_km * KM),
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
        let ceiling = pi_scaled(p.gravity / MOON_SURFACE_GRAVITY.0, FASTEST_IMPACT);
        for star in STARS {
            let (lo, hi, steps) = (ORBITS.0.ln(), ORBITS.1.ln(), ORBITS.2);
            for k in 0..=steps {
                let orbit = (lo + (hi - lo) * f64::from(k) / f64::from(steps)).exp();
                let r = rates(
                    SolarMass(star),
                    AstronomicalUnit(orbit),
                    MetrePerSecondSquared(p.gravity),
                    Metre(p.radius_km * KM),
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
