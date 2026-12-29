use super::*;
use crate::energy_balance::moisture::EARTH_HADLEY_EDGE;

/// The anomaly at `latitude` degrees on Earth, for a gradient in K per
/// degree of latitude.
fn earth(gradient: f64, latitude: f64, across: f64) -> f64 {
    let latitude = Radian(latitude.to_radians());
    anomaly(gradient.to_degrees(), latitude, EARTH_HADLEY_EDGE, across)
}

#[test]
fn the_sides_of_earths_oceans_have_the_measured_signs() {
    // World Ocean Atlas 2023, study 110 § 3: the gradient, then the west
    // and the east anomaly within 500 km of the coasts. The law, not
    // averaged over latitude here, gives twice the measured warmth on the
    // west side at 25-30 degrees, 1.5 K too much: its worst, a known limit
    // (study 110 § 6).
    for (latitude, gradient, west, east) in [
        (22.5, -0.33, 1.3, -3.1),
        (27.5, -0.44, 1.5, -3.4),
        (47.5, -0.65, -2.3, 3.0),
    ] {
        assert!(earth(gradient, latitude, 0.0) * west > 0.0);
        assert!((earth(gradient, latitude, 0.0) - west).abs() < 1.6);
        assert!((earth(gradient, latitude, 1.0) - east).abs() < 1.6);
    }
}

#[test]
fn no_gradient_no_anomaly_and_none_far_from_the_gyres() {
    assert_eq!(earth(0.0, 25.0, 1.0), 0.0);
    assert_eq!(earth(-0.5, 81.0, 1.0), 0.0);
    // The flip: 40 degrees on Earth.
    assert!(earth(-0.5, 39.0, 1.0) < 0.0 && earth(-0.5, 41.0, 1.0) > 0.0);
    assert_eq!(earth(-0.5, 25.0, 0.5), 0.0);
    // The two coasts cancel out.
    assert_eq!(earth(-0.5, 25.0, 0.0), -earth(-0.5, 25.0, 1.0));
}

#[test]
fn the_flip_follows_the_hadley_edge() {
    // Study 110 § 7: 40/30 of the edge, so 20 degrees for an edge of 15,
    // and nothing past twice that.
    let east = |latitude: f64| {
        let edge = Radian(15_f64.to_radians());
        anomaly(-30.0, Radian(latitude.to_radians()), edge, 1.0)
    };
    assert!(east(19.0) < 0.0 && east(21.0) > 0.0 && east(39.9) > 0.0);
    assert_eq!(east(40.1), 0.0);
}
