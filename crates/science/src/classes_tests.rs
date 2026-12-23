use super::*;
use crate::constants::{EARTH_MEAN_RADIUS, STANDARD_GRAVITY};
use crate::outgassing::{column_mass, column_pressure};
use crate::units::Bar;

/// Definition: the tolerance of an identity of the law, 1e-12.
const IDENTITY: f64 = 1e-12;

/// Source: Cowan & Abbot 2014 § 2.4: twice the radius holds four times
/// the area, twice the gravity half the depth, 2 × 3.7 = 7.4 oceans.
const TWICE_AND_TWICE: f64 = 7.4;

/// Definition: Earth's surface pressure for the inversion, 1 bar.
const ONE_BAR: Bar = Bar(1.0);

#[test]
fn an_earth_holds_three_point_seven_oceans() {
    let earth = basin_capacity_oceans(EarthRadius(1.0), STANDARD_GRAVITY);
    assert!((earth - BASIN_OCEANS).abs() < IDENTITY, "{earth}");
    let big = basin_capacity_oceans(
        EarthRadius(2.0),
        MetrePerSecondSquared(2.0 * STANDARD_GRAVITY.0),
    );
    assert!((big - TWICE_AND_TWICE).abs() < IDENTITY, "{big}");
}

#[test]
fn column_mass_inverts_column_pressure() {
    let radius = EARTH_MEAN_RADIUS;
    let mass = column_mass(ONE_BAR, STANDARD_GRAVITY, radius);
    let back = column_pressure(mass, STANDARD_GRAVITY, radius);
    assert!((back.0 - ONE_BAR.0).abs() < IDENTITY, "{back:?}");
}
