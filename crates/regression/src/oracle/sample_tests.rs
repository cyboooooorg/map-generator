use super::*;

fn lw(elevation: Vec<f32>, waterline: f32, dry: bool) -> LegacyWorld {
    LegacyWorld {
        width: 2,
        height: 2,
        elevation,
        sea_level: 0.0,
        waterline,
        dry,
        temperature_c: vec![0.0; 4],
        biome_keys: vec!["Tundra".into(); 4],
    }
}

#[test]
fn sample_of_four_cells() {
    let s = sample(
        &[0.0, 1.0, 2.0, 3.0],
        &[false, true, true, true],
        Some(&[250.0, 260.0, 270.0, 280.0]),
        Some(&["ocean", "steppe", "steppe", "desert"]),
        &[1.0; 4],
    );
    assert_eq!(s.land_share, 0.75);
    let g = s.groups.unwrap();
    assert_eq!(g["steppe"], 0.5);
    assert_eq!(s.temperature_k.unwrap()[0], 265.0);
    assert_eq!(s.relief_shape, Some(1.0));
}

#[test]
fn no_land_has_no_shape() {
    let s = sample(&[0.0; 2], &[false; 2], None, None, &[1.0; 2]);
    assert_eq!((s.land_share, s.relief_shape), (0.0, None));
}

#[test]
fn no_climate_has_no_temperature() {
    let s = sample(
        &[0.0, 1.0],
        &[false, true],
        None,
        Some(&["a", "b"]),
        &[1.0; 2],
    );
    assert!(s.temperature_k.is_none() && s.groups.is_some());
}

#[test]
fn legacy_weights_follow_latitude() {
    let s = legacy_sample(&lw(vec![1.0, 1.0, -1.0, -1.0], -0.15, false));
    assert!((s.land_share - 0.5).abs() < 1e-12);
}

#[test]
fn legacy_land_starts_at_the_waterline() {
    // Elevation 0.1 above a sea at 0 is land with waterline -0.15, not with 0.2.
    assert_eq!(
        legacy_sample(&lw(vec![-0.1; 4], -0.15, false)).land_share,
        1.0
    );
    assert_eq!(
        legacy_sample(&lw(vec![-0.1; 4], 0.0, false)).land_share,
        0.0
    );
}

#[test]
fn a_dry_legacy_world_is_all_land() {
    assert_eq!(legacy_sample(&lw(vec![-1.0; 4], 0.0, true)).land_share, 1.0);
}
