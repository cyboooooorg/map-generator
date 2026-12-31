use super::*;
use crate::constants::JUPITER_SIDEREAL_DAY;
use crate::giant_winds::{ColdWinds, Giant, GiantWinds};
use crate::units::{Kelvin, MetrePerSecondSquared};

/// The great spot in the year `year`.
fn spot(year: f64) -> Option<Oval> {
    great_spot(Year(year - SPOT_BIRTH))
}

#[test]
fn the_great_spot_has_its_measured_size() {
    // Source: 13,613 km long in the winter of 2023-24, the mean of Table 3
    // of Simon et al. 2024 (PSJ 5, 223), at 1,151 km a degree: 11.8°.
    // The fit of 1979-2017 is 0.7° too long by then (study 121 § 2).
    let now = spot(2024.0).unwrap();
    assert!((now.length.0 - 11.8).abs() < 0.8, "{now:?}");
    // Source: 15.1° at half contrast on the Hubble map of January 2015
    // (OPAL, doi:10.17909/T9G593), measured in study 121.
    let then = spot(2015.05).unwrap();
    assert!((then.length.0 - 15.1).abs() < 1.0, "{then:?}");
}

#[test]
fn the_great_spot_lives_until_it_is_round() {
    let last = great_spot(Year(GREAT_SPOT_LIFE.0 - 1e-6)).unwrap();
    assert!((last.length.0 - last.width.0).abs() < 1e-6, "{last:?}");
    assert_eq!(great_spot(GREAT_SPOT_LIFE), None);
    // Source: none was reported from 1713 to 1831 (Sánchez-Lavega et al.
    // 2024), nor so before the birth of the present one.
    assert_eq!(spot(1800.0), None);
    assert!(spot(1700.0).is_some());
    // Source: the next one is born with the 50.0° and 18.8° the fit of Simon
    // et al. 2018 gives for 1831.
    let next = great_spot(GREAT_SPOT_CYCLE).unwrap();
    assert!((next.length.0 - 50.0).abs() < 0.05, "{next:?}");
    assert!((next.width.0 - 18.8).abs() < 0.05, "{next:?}");
}

#[test]
fn a_white_spot_comes_every_generation() {
    // Source: the storm of 2010 lasted 7 months, none is active in 2026, and
    // six broke out from 1876.9 to 2010.9 (Sánchez-Lavega et al. 2018).
    assert_eq!(white_spot(Year(6.9 / 12.0)), Some(0));
    assert_eq!(white_spot(Year(7.1 / 12.0)), None);
    assert!((WHITE_SPOT_CYCLE.0 - 26.8).abs() < 1e-9);
    assert_eq!(white_spot(SATURN_SPOT_AGE), None);
    assert_eq!(white_spot(Year(-WHITE_SPOT_CYCLE.0)), Some(-1));
}

#[test]
fn jupiters_poles_hold_their_rings_and_saturns_none() {
    // Source: Gavriel & Kaspi 2021, their radii, rotation rates and
    // results: rings at 84.1° and 83.7° for 8.54 and 5.62 cyclones, eight
    // and five seen; no ring at either pole of Saturn.
    let (jupiter, saturn) = (Metre(69_911e3), Metre(58_232e3));
    let (day, saturn_day) = (Second(TAU / 1.76e-4), Second(TAU / 1.65e-4));
    for (cyclone, latitude, capacity) in [
        (JUPITER_CYCLONES[0], 84.1, 8.54),
        (JUPITER_CYCLONES[1], 83.7, 5.62),
    ] {
        let ring = cyclone_ring(&cyclone, jupiter, day).unwrap();
        assert!(
            (90.0 - ring.colatitude.0 - latitude).abs() < 0.05,
            "{ring:?}"
        );
        assert!((ring.capacity - capacity).abs() < 0.01, "{ring:?}");
        // Backwards, it is the same planet.
        let back = cyclone_ring(&cyclone, jupiter, Second(-day.0)).unwrap();
        assert_eq!(back, ring);
    }
    for cyclone in SATURN_CYCLONES {
        assert_eq!(cyclone_ring(&cyclone, saturn, saturn_day), None);
    }
    // Too slow to hold the cyclones within 30° of its pole.
    let slow = Second(200.0 * saturn_day.0);
    assert_eq!(cyclone_ring(&SATURN_CYCLONES[1], saturn, slow), None);
}

#[test]
fn the_spot_of_jupiter_lies_in_its_zone_at_its_size() {
    // Source: Jupiter's equatorial radius, `G M / R²` there and year (NASA
    // Jupiter Fact Sheet).
    let winds = GiantWinds::new(&Giant {
        cold: ColdWinds::Gas,
        radius: Metre(71_492e3),
        gravity: MetrePerSecondSquared(24.79),
        rotation: JUPITER_SIDEREAL_DAY,
        year: Second(4332.589 * 86_400.0),
        equilibrium: Kelvin(0.0),
    })
    .unwrap();
    let zone = winds.zone(1).unwrap();
    // Source: between jets at 19.5° and 26.5° (Simon et al. 2018, § 3.1).
    assert!(zone.0.0 > 19.5 && zone.1.0 < 26.5, "{zone:?}");
    // Twice as wide a zone holds no larger an oval, half as wide a half one.
    let south = zone.0;
    let wide = |share: f64| (south, south + (zone.1 - south) * share);
    assert_eq!(OVAL_BA.on(wide(2.0)), OVAL_BA);
    assert!((OVAL_BA.on(wide(0.5)).length.0 - 5.5).abs() < 0.01);
    let same = OVAL_BA.on(zone);
    assert!(
        (same.length.0 / OVAL_BA.length.0 - 1.0).abs() < 2e-3,
        "{same:?}"
    );
}
