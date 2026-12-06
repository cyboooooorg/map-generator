//! The terrain draw's ranges (#982): the draw places an age linearly in
//! its range, and a liquid cycle's range slides from a dry lid's to
//! Titan's as the air thickens.

use super::*;
use crate::planet::draws::{LABELS, uniform_draw};
use timeline::Seed;

#[test]
fn a_draw_spans_its_range() {
    assert_eq!(within([0.2, 1.0], 0.0), 0.2);
    assert_eq!(within([0.2, 1.0], 1.0), 1.0);
    assert_eq!(at(EPISODIC_SURFACE_AGE, 0.5).0, 0.55);
}

#[test]
fn a_liquid_cycle_starts_where_a_dry_lid_ends() {
    assert_eq!(cycle_share(0.0), STAGNANT_AGE_SHARE);
    assert_eq!(cycle_share(1.0), LIQUID_CYCLE_AGE_SHARE);
    let [low, high] = cycle_share(0.5);
    assert!(low < STAGNANT_AGE_SHARE[0] && low > LIQUID_CYCLE_AGE_SHARE[0]);
    assert!(high > STAGNANT_AGE_SHARE[1] && high < LIQUID_CYCLE_AGE_SHARE[1]);
}

#[test]
fn the_terrain_draws_from_its_own_sub_seed() {
    let seed = Seed::new(7);
    let draw = uniform_draw(seed.derive(LABELS.terrain));
    assert!(draw > 0.0 && draw < 1.0, "{draw}");
    assert_eq!(draw, uniform_draw(seed.derive(LABELS.terrain)));
    assert_ne!(draw, uniform_draw(seed.derive(LABELS.life)));
    assert_ne!(draw, uniform_draw(Seed::new(8).derive(LABELS.terrain)));
}

#[test]
fn a_young_planet_bounds_its_regime_age() {
    let drawn = at(EPISODIC_SURFACE_AGE, 1.0);
    assert_eq!(no_older(drawn, Gyr(0.5)), Gyr(0.5));
    assert_eq!(no_older(drawn, Gyr(4.5)), drawn);
}
