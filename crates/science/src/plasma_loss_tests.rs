use super::*;
use crate::constants::GRAVITATIONAL_CONSTANT;
use crate::escape::escape_velocity;

/// Source: mass and 1-bar equatorial radius, NASA NSSDCA Jupiter fact sheet.
const JUPITER: PlasmaHost = PlasmaHost {
    mass: Kilogram(1.898e27),
    radius: Metre(7.1492e7),
};
/// Source: as [`JUPITER`], NASA NSSDCA Saturn fact sheet.
const SATURN: PlasmaHost = PlasmaHost {
    mass: Kilogram(5.683e26),
    radius: Metre(6.0268e7),
};
/// Source: mass, mean radius and orbit, NASA NSSDCA Jovian satellite fact sheet.
const IO: (f64, f64, f64) = (8.932e22, 1.8215e6, 4.218e8);
/// Source: mass, mean radius and orbit, NASA NSSDCA Jovian satellite fact sheet.
const EUROPA: (f64, f64, f64) = (4.800e22, 1.5608e6, 6.711e8);
/// Source: mass, mean radius and orbit, NASA NSSDCA Jovian satellite fact sheet.
const GANYMEDE: (f64, f64, f64) = (1.4819e23, 2.6312e6, 1.0704e9);
/// Source: mass, mean radius and orbit, NASA NSSDCA Jovian satellite fact sheet.
const CALLISTO: (f64, f64, f64) = (1.0759e23, 2.4103e6, 1.8827e9);
/// Source: mass, mean radius and orbit, NASA NSSDCA Saturnian satellite fact sheet.
const TITAN: (f64, f64, f64) = (1.3455e23, 2.5747e6, 1.22187e9);

fn gravity((mass, radius, _): (f64, f64, f64)) -> MetrePerSecondSquared {
    MetrePerSecondSquared(GRAVITATIONAL_CONSTANT * mass / (radius * radius))
}

fn loss(moon: (f64, f64, f64), host: PlasmaHost, age: f64) -> Bar {
    let velocity = escape_velocity(Kilogram(moon.0), Metre(moon.1));
    plasma_loss(gravity(moon), velocity, host, Metre(moon.2), Gyr(age))
}

/// Johnson 2004, Table 2, in 4 Gyr. Io and Callisto pin the unit and the
/// distance, Titan the giant's mass. He scales Europa's from Io's by the
/// pressure alone; its escape energy, 0.021 eV/u for Io's 0.034, makes it
/// 1.6 times his.
#[test]
fn the_moons_lose_what_johnson_gives() {
    for (moon, host, published) in [
        (IO, JUPITER, 2000.0),
        (EUROPA, JUPITER, 150.0 * 0.034 / 0.021),
        (GANYMEDE, JUPITER, 20.0),
        (CALLISTO, JUPITER, 2.0),
        (TITAN, SATURN, 0.3),
    ] {
        let lost = Pascal::from(loss(moon, host, 4.0)).0 / gravity(moon).0 / ATOMIC_MASS.0 / 1e30;
        assert!(
            (lost / published - 1.0).abs() < 0.13,
            "{lost} against {published}"
        );
    }
}

/// Callisto has only an exosphere, Titan keeps its 1.5 bar.
#[test]
fn callisto_loses_a_thin_air_and_titan_little_of_its_own() {
    assert!(loss(CALLISTO, JUPITER, 4.57).0 > 0.03);
    assert!(loss(TITAN, SATURN, 4.57).0 < 0.015);
    let half = loss(TITAN, SATURN, 2.0).0 / loss(TITAN, SATURN, 4.0).0;
    assert!((half - 0.5).abs() < 1e-12, "{half}");
}

#[test]
fn the_loss_falls_with_distance_and_stops_growing_inside_io() {
    for pair in [5.9, 8.0, 9.4, 12.0, 15.0, 20.0, 26.4, 60.0].windows(2) {
        assert!(jovian_loss(pair[0]) > jovian_loss(pair[1]), "{pair:?}");
    }
    for (radii, loss) in JOVIAN_LOSS {
        assert!((jovian_loss(radii) / loss - 1.0).abs() < 1e-12, "{radii}");
    }
    assert_eq!(jovian_loss(2.0), JOVIAN_LOSS[0].1);
}

/// The loss grows with the giant's mass up to Jupiter's, and no further.
#[test]
fn a_giant_above_jupiter_takes_what_jupiter_takes() {
    let of = |share: f64| {
        let mass = Kilogram(JUPITER.mass.0 * share);
        loss(CALLISTO, PlasmaHost { mass, ..JUPITER }, 4.0).0
    };
    assert!(of(0.5) < 0.5 * of(1.0));
    assert!((of(10.0) / of(2.0) - 1.0).abs() < 1e-12);
    assert!((of(2.0) / of(1.0) - 1.0).abs() < 0.01);
}
