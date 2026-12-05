//! Tests of the closed-lake share against the balance of Huybers, Rupper &
//! Roe (2015) as derived in `docs/science/surface-layers.md`, "Salt in
//! closed basins".

use super::*;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-12;

/// Definition: a precipitation of 100 (any unit; the share is a ratio).
const RAIN: f64 = 100.0;

/// Definition: an evaporation of 1000, ten times the rain.
const DRY_AIR: f64 = 1000.0;

#[test]
fn a_wet_basin_overflows() {
    assert_eq!(lake_share(RUNOFF_SHARE, RAIN, RAIN), None);
    assert_eq!(lake_share(RUNOFF_SHARE, RAIN, RAIN / 2.0), None);
}

#[test]
fn the_lake_share_matches_the_balance() {
    let share = lake_share(RUNOFF_SHARE, RAIN, DRY_AIR).unwrap();
    assert!((share - 13.0 / 913.0).abs() < TIGHT);
    // Inflow plus own rain equals evaporation, over a basin of area 1.
    let inflow = RUNOFF_SHARE * RAIN * (1.0 - share) + RAIN * share;
    assert!((inflow - DRY_AIR * share).abs() < 1e-9);
}

#[test]
fn a_vanishing_rain_leaves_no_lake() {
    assert_eq!(lake_share(RUNOFF_SHARE, 0.0, DRY_AIR), Some(0.0));
}

#[test]
fn the_share_never_exceeds_the_basin() {
    let share = lake_share(1.0, RAIN, RAIN * (1.0 + 1e-12)).unwrap();
    assert!(share <= 1.0);
}
