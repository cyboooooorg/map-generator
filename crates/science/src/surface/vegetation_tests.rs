//! Tests of the vegetation limits against the fit of study 50 and the
//! CAVM table (Walker et al. 2005, Table 1).

use super::*;

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-12;

#[test]
fn the_water_limit_crosses_the_fit() {
    assert!((water_limit(AI_HALF) - 0.5).abs() < TIGHT);
    assert_eq!(water_limit(0.0), 0.0);
    // Study 50, section 4.2: with the engine's capped PET the medians
    // of the bins cross 0.05, 0.5 and 0.9 at AI 0.075, 0.132 and 0.253;
    // the fit's RMSE over all bins is 0.039 (the law gives about 0.08,
    // 0.48 and 0.93 there).
    for (ai, observed) in [(0.075, 0.05), (0.132, 0.5), (0.253, 0.9)] {
        assert!((water_limit(ai) - observed).abs() < 0.039, "ai {ai}");
    }
    let mut last = 0.0;
    for k in 1..400 {
        let f = water_limit(f64::from(k) * 0.01);
        assert!(f > last);
        last = f;
    }
}

#[test]
fn the_cold_limit_passes_the_cavm_midpoints() {
    // Walker et al. 2005, Table 1: the middles of the subzone ranges.
    for (swi, cover) in [
        (0.0, 0.0),
        (3.0, 0.025),
        (7.5, 0.15),
        (10.5, 0.275),
        (16.0, 0.65),
        (27.5, 0.9),
        (35.0, 1.0),
    ] {
        assert!((cold_limit(swi) - cover).abs() < TIGHT, "swi {swi}");
    }
    assert_eq!(cold_limit(40.0), 1.0);
    assert_eq!(cold_limit(-1.0), 0.0);
}

#[test]
fn swi_uses_the_window() {
    let year = [10.0; 12];
    assert!((summer_warmth(&year, Day(365.25)) - 120.0).abs() < 1e-9);
    assert!((summer_warmth(&year, Day(730.5)) - 240.0).abs() < 1e-9);
}

#[test]
fn cover_takes_the_smaller_limit() {
    assert_eq!(vegetation_cover(10.0, 3.0), cold_limit(3.0));
    assert_eq!(vegetation_cover(AI_HALF, 40.0), water_limit(AI_HALF));
}
