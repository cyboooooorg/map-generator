use super::*;
use crate::constants::EARTH_MEAN_RADIUS;
use crate::units::{Watt, WattPerSquareMetre};

/// Source: Earth's heat loss, 44.2 TW (Pollack, Hurter & Johnson 1993,
/// doi:10.1029/93RG01249, abstract).
const EARTH_HEAT_LOSS: Watt = Watt(44.2e12);

fn intensity(flux: f64) -> f64 {
    volcanic_intensity(WattPerSquareMetre(flux)).unwrap().get()
}

#[test]
fn a_flux_that_is_not_finite_is_refused() {
    // NaN used to pass the `flux <= 0` guard and come out as 1, a heat pipe
    // (#1185).
    for flux in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            volcanic_intensity(WattPerSquareMetre(flux)).is_err(),
            "{flux}"
        );
    }
}

#[test]
fn earths_heat_flux_is_its_mean_flux() {
    // 44.2 TW over Earth's surface: 0.087 W/m² (Pollack et al. 1993).
    let flux = heat_flux(EARTH_HEAT_LOSS, EARTH_MEAN_RADIUS);
    assert!((flux.0 / EARTH_HEAT_FLUX.0 - 1.0).abs() < 0.01, "{flux:?}");
}

#[test]
fn volcanism_meets_its_anchors() {
    // Earth (Pollack et al. 1993) at its calibrated value, a heat pipe
    // (Moore & Webb 2013) at 1.
    assert!((intensity(EARTH_HEAT_FLUX.0) - EARTH_VOLCANIC_INTENSITY).abs() < 1e-12);
    assert!((intensity(FULL_VOLCANISM_FLUX.0) - 1.0).abs() < 1e-12);
    assert_eq!(intensity(10.0 * FULL_VOLCANISM_FLUX.0), 1.0);
    assert_eq!(intensity(0.0), 0.0);
    assert_eq!(intensity(-1.0), 0.0);
    // Monotonic between them.
    let mut last = 0.0;
    for i in 1..=300 {
        let v = intensity(i as f64 * 0.01);
        assert!(v >= last, "{i}: {v} < {last}");
        last = v;
    }
}
