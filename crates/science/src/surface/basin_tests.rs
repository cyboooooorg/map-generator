//! Tests of the closed lake against the steady balance of Huybers, Rupper
//! & Roe (2015) with the routed inflow, as derived in
//! `docs/science/surface-layers.md`, "Salt in closed basins".

use super::*;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-12;

/// Definition: a precipitation of 100 (any unit of depth per time).
const RAIN: f64 = 100.0;

/// Definition: an evaporation of 1000, ten times the rain.
const DRY_AIR: f64 = 1000.0;

/// Definition: an inflow of 450 (the depth unit times an area unit).
const INFLOW: f64 = 450.0;

#[test]
fn a_wet_basin_overflows() {
    assert_eq!(lake_area(INFLOW, RAIN, RAIN), None);
    assert_eq!(lake_area(INFLOW, RAIN, RAIN / 2.0), None);
}

#[test]
fn the_lake_balances_its_inflow() {
    let lake = lake_area(INFLOW, RAIN, DRY_AIR).unwrap();
    assert!((lake - 0.5).abs() < TIGHT);
    // Inflow plus the rain on the lake equals the lake's evaporation.
    assert!((INFLOW + RAIN * lake - DRY_AIR * lake).abs() < TIGHT);
}

#[test]
fn no_inflow_leaves_no_lake() {
    assert_eq!(lake_area(0.0, RAIN, DRY_AIR), Some(0.0));
}
