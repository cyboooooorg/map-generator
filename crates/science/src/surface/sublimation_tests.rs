//! Tests of the free-convection sublimation (Schorghofer 2020, Eqs.
//! 18-19, 29-30) against the laboratory and field rates the page quotes, and of
//! the step table against its own quadrature.

use super::*;
use crate::constants::{DAY, MARS_SURFACE_GRAVITY, STANDARD_GRAVITY};
use crate::radiation::gases::{CO2_MOLAR_MASS, PartialPressures};
use crate::radiation::test_points::{EARTH_N2_O2_SHARES, EARTH_PRESSURE_BAR};
use crate::units::Bar;
use crate::units::{Day, Kelvin, Pascal};

/// Definition: seconds in an hour.
const HOUR: f64 = 3600.0;

/// Definition: a cold surface, 250 K.
const COLD: Kelvin = Kelvin(250.0);

/// Definition: ice 1.15 K below its melting point, 272 K, whose vapour
/// pressure (about 560 Pa) is above [`THIN`].
const NEAR_MELTING: Kelvin = Kelvin(272.0);

/// Definition: a thin air, 100 Pa.
const THIN: Pascal = Pascal(100.0);

/// Definition: an air of one bar.
const ONE_BAR: Bar = Bar(1.0);

/// Source: Chittenden et al. (2008), Icarus 196, 477, abstract (study 50
/// § 2.5): pure ice at −15 °C, 258.15 K, in a CO₂ chamber at Mars
/// pressure.
const CHAMBER_ICE: Kelvin = Kelvin(258.15);

/// Definition: the bracket of the chamber's pressure, 600 and 1000 Pa:
/// the abstract says "Mars pressure" without a value.
const CHAMBER_PRESSURES: [Pascal; 2] = [Pascal(600.0), Pascal(1000.0)];

/// Source: Chittenden et al. (2008), abstract: `E = 0.68 + 0.025 V` mm
/// h⁻¹, so 0.68 mm h⁻¹ at zero wind (about 1 % relative humidity).
const CHAMBER_RATE_MM_H: f64 = 0.68;

/// Source: Chittenden et al. (2008), abstract: zero-wind rates "4-10
/// times higher than predicted by theory"; the law may be at most 10
/// times below the measured rate.
const CHAMBER_EXCESS: f64 = 10.0;

/// Source: Stockert, Euskirchen & Stuefer (2025), The Cryosphere 19,
/// 1739, abstract: "Mean surface sublimation rates range from 0.08–0.15
/// mm d−1" on Alaska's snow, mm per day.
const ALASKA_MM_D: (f64, f64) = (0.08, 0.15);

/// Definition: "the same order", a factor 3 either way: Alaska's rates
/// are with wind and humid air, the law's in still, dry air.
const SAME_ORDER: f64 = 3.0;

/// Definition: Earth's snow at −10 °C, 263.15 K.
const EARTH_SNOW: Kelvin = Kelvin(263.15);

/// Source: Earth's argon, "Argon (Ar) - 9340" ppm (NASA Earth fact sheet,
/// the page [`EARTH_N2_O2_SHARES`] cites), as a share by volume.
const EARTH_ARGON_SHARE: f64 = 9340e-6;

/// Source: Mars's air by volume, NASA Mars Fact Sheet
/// (nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html, read
/// 2026-12-05): CO₂ 95.1 %, N₂ 2.59 %, Ar 1.94 %, O₂ 0.16 %.
const MARS_SHARES: [f64; 4] = [0.951, 0.0259, 0.0194, 0.0016];

/// Definition: a Mars-like surface pressure, 610 Pa, just below the
/// vapour pressure of ice at 0 °C (611.15 Pa): the sweep crosses the step
/// means whose warm days boil the ice.
const MARS_PRESSURE: Pascal = Pascal(610.0);

/// Definition: the sweep of step means, °C: from −120 °C to +5 °C by
/// 0.37 °C, off the table's nodes.
const SWEEP: (f64, f64, u32) = (-120.0, 0.37, 337);

/// Definition: the plan's bound on the table's interpolation error, 1 %.
const TABLE_TOLERANCE: f64 = 0.01;

/// Definition: a warm step, +40 °C, whose cold days fall outside the
/// quadrature's range.
const WARM_STEP: f64 = 40.0;

/// Definition: a cold step, −20 °C.
const COLD_STEP: f64 = -20.0;

/// Definition: a step colder than the table, −200 °C.
const FROZEN_STEP: f64 = -200.0;

/// Definition: a step of 30 days.
const MONTH: Day = Day(30.0);

/// Source: Mars's tropical orbit period, 686.972 days (NASA Mars Fact
/// Sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html, read
/// 2026-12-05).
const MARS_YEAR: Day = Day(686.972);

/// Definition: the season steps of a year.
const STEPS: f64 = 12.0;

/// Source: issue #979, the largest stored `climate.precipitation.mean`
/// of the Mars-like bodies (seeds 1-12, after #937), 4.7e-6 kg m⁻² s⁻¹.
const LARGEST_MARS_PRECIPITATION: f64 = 4.7e-6;

/// Definition: a step at 245 K, −28.15 °C.
const STEP_245K: f64 = -28.15;

/// Definition: a vapour pressure a millionth of the surface's.
const SMALL_VAPOUR: f64 = 1e-6;

/// Definition: a small factor, 3.
const FEW: f64 = 3.0;

/// Definition: a micro-kelvin, K.
const HAIR: f64 = 1e-6;

/// Definition: a surface 5 K below the boiling ice.
const KELVIN_BELOW: f64 = 5.0;

/// Definition: a step mean far above the table, 1e300 °C.
const HUGE: f64 = 1e300;

fn pure_co2(p: Pascal) -> PartialPressures {
    PartialPressures {
        co2: Bar::from(p).0,
        ..PartialPressures::default()
    }
}

fn earth_air() -> PartialPressures {
    let p = EARTH_PRESSURE_BAR;
    PartialPressures {
        n2: p * EARTH_N2_O2_SHARES.0,
        o2: p * EARTH_N2_O2_SHARES.1,
        ar: p * EARTH_ARGON_SHARE,
        ..PartialPressures::default()
    }
}

fn mars_air() -> PartialPressures {
    let p = Bar::from(MARS_PRESSURE).0;
    let [co2, n2, ar, o2] = MARS_SHARES.map(|x| x * p);
    PartialPressures {
        co2,
        n2,
        ar,
        o2,
        ..PartialPressures::default()
    }
}

#[test]
fn air_lighter_than_vapour_does_not_sublimate() {
    let methane = PartialPressures {
        ch4: ONE_BAR.0,
        ..PartialPressures::default()
    };
    let flux = free_convection_flux(COLD, Pascal::from(ONE_BAR), &methane, STANDARD_GRAVITY);
    assert_eq!(flux.0, 0.0);
}

#[test]
fn vapour_at_the_surface_pressure_is_unbounded() {
    let flux = free_convection_flux(NEAR_MELTING, THIN, &pure_co2(THIN), STANDARD_GRAVITY);
    assert_eq!(flux.0, f64::INFINITY);
    let none = Pascal(0.0);
    let flux = free_convection_flux(COLD, none, &pure_co2(none), STANDARD_GRAVITY);
    assert_eq!(flux.0, f64::INFINITY);
}

#[test]
fn below_chittenden_lab_rate() {
    for p in CHAMBER_PRESSURES {
        let flux = free_convection_flux(CHAMBER_ICE, p, &pure_co2(p), STANDARD_GRAVITY);
        let mm_h = flux.0 * HOUR;
        assert!(
            mm_h < CHAMBER_RATE_MM_H && mm_h > CHAMBER_RATE_MM_H / CHAMBER_EXCESS,
            "{mm_h} mm/h at {p:?}"
        );
    }
}

#[test]
fn earth_snow_same_order_as_alaska() {
    let p = Pascal::from(Bar(earth_air().total()));
    let flux = free_convection_flux(EARTH_SNOW, p, &earth_air(), STANDARD_GRAVITY);
    let mm_d = flux.0 * DAY.0;
    assert!(
        mm_d > ALASKA_MM_D.0 / SAME_ORDER && mm_d < ALASKA_MM_D.1 * SAME_ORDER,
        "{mm_d} mm/d"
    );
}

#[test]
fn table_matches_direct_quadrature() {
    let earth = earth_air();
    let worlds = [
        (MARS_PRESSURE, mars_air(), MARS_SURFACE_GRAVITY),
        (Pascal::from(Bar(earth.total())), earth, STANDARD_GRAVITY),
    ];
    let mut unbounded = 0;
    for (p, air, g) in worlds {
        let table = Sublimation::new(p, &air, g);
        let (start, step, count) = SWEEP;
        for k in 0..=count {
            let celsius = start + step * f64::from(k);
            let looked_up = table.step_mm(celsius, Day(1.0));
            let direct = table.cold_flux(celsius) * DAY.0;
            if direct.is_infinite() {
                assert_eq!(looked_up, f64::INFINITY, "{celsius} °C");
                unbounded += 1;
            } else {
                assert!(
                    (looked_up / direct - 1.0).abs() < TABLE_TOLERANCE,
                    "{celsius} °C: {looked_up} against {direct}"
                );
            }
        }
    }
    // The thin air's warm steps boil their ice: the sweep crosses them.
    assert!(unbounded > 0);
}

#[test]
fn no_sublimation_without_cold_days() {
    let table = Sublimation::new(MARS_PRESSURE, &mars_air(), MARS_SURFACE_GRAVITY);
    assert_eq!(table.step_mm(WARM_STEP, MONTH), 0.0);
}

#[test]
fn a_step_colder_than_the_table_sublimates_nothing() {
    let table = Sublimation::new(MARS_PRESSURE, &mars_air(), MARS_SURFACE_GRAVITY);
    assert_eq!(table.step_mm(FROZEN_STEP, MONTH), 0.0);
}

#[test]
fn an_air_of_vapour_alone_does_not_sublimate() {
    // Above p_w the vapour is supersaturated over the ice: no loss.
    let nothing = PartialPressures::default();
    let one_bar = Pascal::from(ONE_BAR);
    let flux = free_convection_flux(COLD, one_bar, &nothing, STANDARD_GRAVITY);
    assert_eq!(flux.0, 0.0);
    let table = Sublimation::new(one_bar, &nothing, STANDARD_GRAVITY);
    assert_eq!(table.step_mm(COLD_STEP, MONTH), 0.0);
    // At zero pressure the ice boils: unbounded, without a panic.
    let table = Sublimation::new(Pascal(0.0), &nothing, STANDARD_GRAVITY);
    assert_eq!(table.step_mm(COLD_STEP, MONTH), f64::INFINITY);
}

#[test]
fn small_vapour_pressures_keep_equation_18() {
    // Schorghofer (2020): Eq. 29 "gives almost identical results for
    // small p_w" as Eq. 18, (M − M_w) p_w / (M p − (M − M_w) p_w).
    let (m, p) = (CO2_MOLAR_MASS, MARS_PRESSURE.0);
    let p_w = p * SMALL_VAPOUR;
    let excess = (m - H2O_MOLAR_MASS) * p_w;
    let eq_18 = excess / (m * p - excess);
    assert!((buoyancy(m, p_w, p) / eq_18 - 1.0).abs() < SMALL_VAPOUR * FEW);
}

#[test]
fn the_flux_diverges_as_the_ice_nears_boiling() {
    // Eq. 29 "diverges at p_w = p_0, as desired": the flux grows without
    // bound, finite until the vapour pressure reaches the surface's.
    let p = MARS_PRESSURE;
    // A hair below where p_w = p: the frost point of the surface pressure.
    let near = Kelvin(crate::water::frost_temperature(p).unwrap().0 - HAIR);
    let flux = free_convection_flux(near, p, &mars_air(), MARS_SURFACE_GRAVITY).0;
    let share = sublimation_pressure(near).0 / p.0;
    assert!(flux.is_finite(), "{flux}");
    let below = Kelvin(near.0 - KELVIN_BELOW);
    let farther = free_convection_flux(below, p, &mars_air(), MARS_SURFACE_GRAVITY).0;
    assert!(share > 1.0 - SMALL_VAPOUR, "{share}");
    assert!(flux > FEW * farther, "{flux} against {farther}");
}

#[test]
fn steps_beyond_the_table_lose_nothing() {
    let table = Sublimation::new(MARS_PRESSURE, &mars_air(), MARS_SURFACE_GRAVITY);
    for celsius in [HUGE, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(table.step_mm(celsius, MONTH), 0.0, "{celsius}");
    }
}

#[test]
fn the_tail_cut_comes_after_the_finite_loss() {
    // At 245 K, below the ~250 K where the quadrature's range reaches the
    // boiling ice, a Mars-month step already loses more than the largest
    // Mars-like precipitation brings in a step.
    let table = Sublimation::new(MARS_PRESSURE, &mars_air(), MARS_SURFACE_GRAVITY);
    let step = Day(MARS_YEAR.0 / STEPS);
    let loss = table.step_mm(STEP_245K, step);
    let snowfall = LARGEST_MARS_PRECIPITATION * step.0 * DAY.0;
    assert!(
        loss.is_finite() && loss > snowfall,
        "{loss} mm against {snowfall}"
    );
}
