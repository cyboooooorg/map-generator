// Expected values are the rules of docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md, "Material, in this order", rock share"; the inputs are hand-built.

use super::*;
use crate::fields::Values;
use crate::surface::{LIQUID, detached, liquid};
use timeline::fixtures::{earth_like_fixture, frac, leaf};
use timeline::{TerrainUnit, Trace};

fn state() -> (Trace, PlanetState) {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    (trace, state)
}

#[test]
fn modern_life_grows_plants() {
    let (_, state) = state();
    assert!(Forcing::read(&state).unwrap().plants);
}

#[test]
fn oxidising_life_does_not() {
    let (mut trace, mut state) = state();
    state.surface.as_mut().unwrap().life = leaf(&mut trace, "life", Biosphere::Oxidising);
    assert!(!Forcing::read(&state).unwrap().plants);
}

#[test]
fn no_surface_is_an_error() {
    let (_, mut state) = state();
    state.surface = None;
    assert_eq!(Forcing::read(&state), Err(SurfaceError::NoSurface));
}

/// #1011: the published flag, and a keyframe that publishes none, which
/// reads as false.
#[test]
fn liquid_water_is_read_from_the_water() {
    let (mut trace, mut state) = state();
    for (flag, read) in [(Some(true), true), (Some(false), false), (None, false)] {
        state.surface.as_mut().unwrap().water.can_be_liquid =
            flag.map(|f| leaf(&mut trace, "water.can-be-liquid", f));
        assert_eq!(
            Forcing::read(&state).unwrap().can_be_liquid,
            read,
            "{flag:?}"
        );
    }
}

#[test]
fn only_young_lava_units_count() {
    let (mut trace, mut state) = state();
    let mut unit = |age, share, renewal| TerrainUnit {
        age: leaf(&mut trace, "u.age", science::units::Gyr(age)),
        share: leaf(&mut trace, "u.share", frac(share)),
        renewal: leaf(&mut trace, "u.renewal", renewal),
    };
    let units = vec![
        unit(0.1, 0.6, Renewal::Plates),
        unit(0.5, 0.3, Renewal::Episodic),
        unit(2.0, 0.1, Renewal::HeatPipe),
    ];
    state.surface.as_mut().unwrap().terrain.units = units;
    let young = Forcing::read(&state).unwrap().young_lava.get();
    assert!((young - 0.3).abs() < 1e-12, "{young}");
}

#[test]
fn the_liquid_field_marks_the_sea_and_the_lakes() {
    let (_, state) = state();
    let mut forcing = Forcing::read(&state).unwrap();
    let sea = [1, 0, 1, 0];
    let lake = [false, true, false, false];
    let (id, field) = liquid(&forcing, &sea, &lake);
    assert_eq!(id.0, timeline::Code::of(LIQUID));
    assert_eq!(field.values, Values::U8(vec![1, 1, 1, 0]));
    forcing.liquid = None;
    assert_eq!(
        liquid(&forcing, &sea, &lake).1.values,
        Values::U8(vec![0; 4])
    );
}

#[test]
fn detached_cells_are_under_the_waterline_off_the_sea() {
    // Wiki study 80 § 8.1 (#1298): without a balance, filled to the waterline.
    let height = [-5.0_f32, -1.0, 0.0, 3.0];
    assert_eq!(
        detached(&height, &[1, 0, 0, 0]),
        vec![false, true, true, false]
    );
    // A world with no sea has no lake to fill.
    assert_eq!(detached(&height, &[0; 4]), vec![false; 4]);
}

#[test]
fn the_notes_follow_the_cases() {
    let (_, state) = state();
    let mut forcing = Forcing::read(&state).unwrap();
    let land = [0, 0];
    let sea = [0, 1];
    assert!(notes(&forcing, true, &sea).is_empty());
    assert_eq!(notes(&forcing, true, &land), [Note::NoOutlet]);
    assert!(notes(&forcing, false, &land).is_empty());
    forcing.plants = false;
    assert_eq!(notes(&forcing, true, &sea), [Note::NoPlants]);
    assert_eq!(notes(&forcing, true, &land).len(), 2);
}
