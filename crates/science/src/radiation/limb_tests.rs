//! Tests of the light a hazy disc intercepts against Titan's energy
//! books (Wiki study 87 § 10).

use super::*;
use crate::radiation::test_points::{EARTH_AIR, TITAN_SURFACE_AIR};

/// The factor of a body of Titan's radius, gravity and light under
/// `gases`.
fn titan_with(gases: &PartialPressures) -> f64 {
    hazy_disc(
        gases,
        WattPerSquareMetre(TITAN_INSOLATION),
        Metre(TITAN_RADIUS_KM * M_PER_KM),
        MetrePerSecondSquared(TITAN_GRAVITY),
    )
}

/// Titan's air with `share` of its methane, the rest nitrogen.
fn thinned(share: f64) -> PartialPressures {
    PartialPressures {
        ch4: TITAN_SURFACE_AIR.ch4 * share,
        ..TITAN_SURFACE_AIR
    }
}

#[test]
fn titan_takes_its_limbs_light() {
    // Li et al. 2011's limb over the column's emission height (C12, C13):
    // (2825 / 2652.76)².
    let expected = (TITAN_LIMB_KM / (TITAN_RADIUS_KM + TITAN_EMISSION_KM)).powi(2);
    let f = titan_with(&TITAN_SURFACE_AIR);
    println!("Titan's factor {f:.5} against {expected:.5}");
    // Definition: its haze's strength, 0.99975, moves the limb by
    // 65 km × 2.5e-4 = 16 m, 1.2e-5 of the factor.
    assert!((f - expected).abs() < 2e-5, "{f} against {expected}");
}

/// Source: the power Titan absorbs, (2.80 ± 0.11)e14 W (Li et al. 2011,
/// p. 5, under a constant of 15.2 W/m² at Titan).
const LI_ABSORBED_W: (f64, f64) = (2.80e14, 0.11e14);

/// Source: the solar constant at Titan Li et al. 2011 take, W/m² (after
/// Samuelson 1983), and the Bond albedo, 0.265 (their refs. 10 to 12).
const LI_LIGHT: (f64, f64) = (15.2, 0.265);

#[test]
fn titans_disc_absorbs_the_power_measured() {
    // The column's light per unit area, times the area of the sphere it
    // radiates from, under Li et al.'s own light and albedo.
    let (constant, albedo) = LI_LIGHT;
    let sphere = 4.0 * PI * ((TITAN_RADIUS_KM + TITAN_EMISSION_KM) * M_PER_KM).powi(2);
    let power = (1.0 - albedo) * constant / 4.0 * titan_with(&TITAN_SURFACE_AIR) * sphere;
    println!("{power:.4e} W");
    let (measured, uncertainty) = LI_ABSORBED_W;
    assert!((power - measured).abs() < uncertainty, "{power:.4e} W");
}

#[test]
fn no_haze_leaves_the_light_whole() {
    let nitrogen = PartialPressures {
        n2: 1.0,
        ..PartialPressures::default()
    };
    for gases in [EARTH_AIR, nitrogen, PartialPressures::default()] {
        assert_eq!(titan_with(&gases), 1.0, "{gases:?}");
    }
    // A body without light has no scale height.
    let dark = hazy_disc(
        &TITAN_SURFACE_AIR,
        WattPerSquareMetre(0.0),
        Metre(TITAN_RADIUS_KM * M_PER_KM),
        MetrePerSecondSquared(TITAN_GRAVITY),
    );
    assert_eq!(dark, 1.0);
}

#[test]
fn the_factor_grows_smoothly_with_the_haze() {
    // Down in methane by a hundredth of a decade a step, from Titan's to a
    // haze whose limb is under the emission: never up, never under 1, and
    // no step larger than the limb of an exponential haze gives. The
    // steepest strength is linear in the methane, so a step moves
    // the limb by at most 65 km × 0.023 (its scale height times the step
    // in ln), 1.1e-3 of the factor.
    let mut last = titan_with(&TITAN_SURFACE_AIR);
    for step in 1..=400 {
        let f = titan_with(&thinned(10f64.powf(-0.01 * f64::from(step))));
        assert!(f >= 1.0 && f <= last, "step {step}: {f} after {last}");
        assert!(last - f < 1.5e-3, "step {step}: {f} after {last}");
        last = f;
    }
    assert_eq!(last, 1.0);
}

#[test]
fn a_heavier_or_wider_body_gains_less() {
    let at = |radius: f64, gravity: f64| {
        hazy_disc(
            &TITAN_SURFACE_AIR,
            WattPerSquareMetre(TITAN_INSOLATION),
            Metre(TITAN_RADIUS_KM * M_PER_KM * radius),
            MetrePerSecondSquared(TITAN_GRAVITY * gravity),
        )
    };
    let titan = at(1.0, 1.0);
    assert!(at(2.0, 1.0) < titan && at(1.0, 2.0) < titan);
    assert!(at(2.0, 1.0) > 1.0 && at(1.0, 2.0) > 1.0);
}

#[test]
fn a_ground_higher_in_the_haze_moves_the_factor_smoothly() {
    // The heights are counted from the ground (C4: the haze under it is
    // cut): thinning the nitrogen by a hundredth of a decade a step raises
    // the ground past the emission height with no jump.
    let titan = TITAN_SURFACE_AIR;
    let mut last = titan_with(&titan);
    for step in 1..=600 {
        // The methane kept, so that the haze's strength is Titan's.
        let share = 10f64.powf(-0.01 * f64::from(step));
        let gases = PartialPressures {
            n2: titan.total() * share,
            ..titan
        };
        let f = titan_with(&gases);
        assert!(
            f >= 1.0 && (f - last).abs() < 5e-3,
            "step {step}: {f} after {last}"
        );
        last = f;
    }
}
