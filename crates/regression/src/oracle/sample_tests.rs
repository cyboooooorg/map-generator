use super::*;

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
    let g = s.biomes.unwrap();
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
    assert!(s.temperature_k.is_none() && s.biomes.is_some());
}
