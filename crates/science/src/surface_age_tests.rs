use super::*;

/// Source: a 4.57 Ga system, the Solar System's age (Zahnle et al. 2003
/// date the Galilean surfaces against it).
const SOLAR_AGE: Gyr = Gyr(4.57);

#[test]
fn callisto_keeps_an_old_surface_and_europa_a_young_one() {
    // Zahnle et al. 2003: Callisto saturated with craters, about 4 Ga;
    // Europa 40 to 90 Ma. The fluxes are the model's, not measured.
    /// Calibration: Callisto's radiogenic flux in the model, upper end,
    /// W/m2, as the page gives it (`ICE_LID_HALF_FLUX`).
    const CALLISTO: WattPerSquareMetre = WattPerSquareMetre(0.005);
    /// Calibration: Europa's tidal flux in the model, W/m2, from
    /// `ICY_K2_OVER_Q`, as the page gives it.
    const EUROPA: WattPerSquareMetre = WattPerSquareMetre(0.035);
    let callisto = SOLAR_AGE.0 * ice_lid_age_share(CALLISTO).unwrap().get();
    let europa = SOLAR_AGE.0 * ice_lid_age_share(EUROPA).unwrap().get();
    assert!(callisto > 4.0, "{callisto}");
    assert!(europa < 0.1, "{europa}");
}

#[test]
fn the_ice_lid_keeps_half_at_its_half_flux() {
    assert!((ice_lid_age_share(ICE_LID_HALF_FLUX).unwrap().get() - 0.5).abs() < 1e-12);
    assert_eq!(
        ice_lid_age_share(WattPerSquareMetre(0.0)).unwrap().get(),
        1.0
    );
}

#[test]
fn titan_keeps_its_retention_age_in_thick_air() {
    // Neish & Lorenz 2012: Titan's crater retention age is 0.2 to 1 Ga
    // under 1.5 bar.
    /// Source: Titan's surface pressure, bar (NASA fact sheet).
    const TITAN: Bar = Bar(1.5);
    assert_eq!(
        liquid_cycle_age(TITAN, SOLAR_AGE),
        Some(LIQUID_CYCLE_RETENTION)
    );
}

#[test]
fn the_liquid_cycle_age_is_continuous_in_pressure() {
    // Ported from legacy `liquid_cycle_age_is_continuous_in_pressure`.
    /// Definition: the sampled pressures, from under the eroding
    /// pressure to past ten times it, as the legacy test sampled them.
    const LOW: f64 = 0.0099;
    /// Definition: see [`LOW`].
    const HIGH: f64 = 0.11;
    /// Definition: the number of steps the legacy test took.
    const STEPS: i32 = 50;
    let ages: Vec<f64> = (0..=STEPS)
        .map(|i| {
            let p = LOW * (HIGH / LOW).powf(f64::from(i) / f64::from(STEPS));
            liquid_cycle_age(Bar(p), SOLAR_AGE).map_or(SOLAR_AGE.0, |age| age.0)
        })
        .collect();
    for pair in ages.windows(2) {
        assert!((pair[1] / pair[0] - 1.0).abs() < 0.1, "{pair:?}");
    }
    assert!((ages[STEPS as usize] - LIQUID_CYCLE_RETENTION.0).abs() < 1e-9);
}

#[test]
fn thin_air_has_no_liquid_cycle() {
    assert_eq!(liquid_cycle_age(Bar(0.005), SOLAR_AGE), None);
}

#[test]
fn the_eroding_pressure_lies_above_waters_triple_point() {
    assert!(ERODING_PRESSURE.0 > Bar::from(crate::water::TRIPLE_POINT_PRESSURE).0);
}

#[test]
fn the_eroding_ramp_runs_from_its_pressure_to_ten_times_it() {
    assert_eq!(eroding_ramp(ERODING_PRESSURE), 0.0);
    assert_eq!(eroding_ramp(Bar(10.0 * ERODING_PRESSURE.0)), 1.0);
    assert!((eroding_ramp(Bar(ERODING_PRESSURE.0 * 10f64.sqrt())) - 0.5).abs() < 1e-12);
}

/// A flux that is NaN or infinite is refused (#1185): a NaN flux used to
/// keep the whole age. A flux below zero keeps it, as no flux does.
#[test]
fn ice_lid_age_share_refuses_a_flux_that_is_not_finite() {
    for x in [f64::NAN, f64::INFINITY] {
        assert!(ice_lid_age_share(WattPerSquareMetre(x)).is_err(), "{x}");
    }
    assert_eq!(
        ice_lid_age_share(WattPerSquareMetre(-1.0)).unwrap().get(),
        1.0
    );
}
