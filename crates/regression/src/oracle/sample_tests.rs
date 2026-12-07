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
        temperature_range: (-200.0, 600.0),
        biome_ids: vec![0; 4],
        biome_keys: vec!["Tundra".into()],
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
    let [p50, p99] = s.land_height_m.unwrap();
    assert_eq!(p50, 2.0);
    assert!((2.9..=3.0).contains(&p99));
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
    // Four rows, centred at +-22.5 and +-67.5 degrees: the two middle rows
    // (land) weigh cos(22.5) = 0.924 each, the polar ones cos(67.5) = 0.383,
    // so the land share is 0.707; uniform weights give 0.5, flipped 0.293.
    let mut w = lw(vec![-1.0, 1.0, 1.0, -1.0], -0.15, false);
    (w.width, w.height) = (1, 4);
    let expect = 2.0 * 22.5_f64.to_radians().cos()
        / (2.0 * (22.5_f64.to_radians().cos() + 67.5_f64.to_radians().cos()));
    assert!((legacy_sample(&w).land_share - expect).abs() < 1e-12);
}

#[test]
fn legacy_temperature_clipping_is_flagged_at_both_ends() {
    let clipped = |c: f32| {
        let mut w = lw(vec![1.0; 4], -0.15, false);
        w.temperature_c = vec![c; 4];
        legacy_sample(&w).temperature_clipped
    };
    assert!(clipped(-200.0));
    assert!(clipped(600.0));
    assert!(!clipped(0.0));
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

#[test]
fn legacy_land_height_is_metres_above_the_shoreline() {
    // 0.1 above a sea at 0, shoreline at -0.15: 0.25 units of 25 km.
    let h = |dry| {
        legacy_sample(&lw(vec![0.1; 4], -0.15, dry))
            .land_height_m
            .unwrap()
    };
    assert!((h(false)[0] - 6250.0).abs() < 1e-3);
    // A dry world has no shoreline: the sea level is the zero.
    assert!((h(true)[0] - 2500.0).abs() < 1e-3);
}
