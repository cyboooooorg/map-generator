use super::*;

#[test]
fn concavity_is_within_the_measured_range() {
    // Gailleton et al. 2021, Sect. 5.3: θ = m/n over 5,033 basins has a
    // median of 0.425 and an interquartile range of 0.225 to 0.575.
    let theta = DISCHARGE_EXPONENT / SLOPE_EXPONENT;
    assert!((0.225..=0.575).contains(&theta), "θ = {theta}");
}

#[test]
fn detachment_follows_discharge_and_slope() {
    let base = detachment(1e-6, 100.0, 0.01);
    assert!((base - 1e-6 * 10.0 * 0.01).abs() < 1e-18);
    // Four times the discharge doubles it (m = 0.5); twice the slope doubles it (n = 1).
    assert!((detachment(1e-6, 400.0, 0.01) / base - 2.0).abs() < 1e-12);
    assert!((detachment(1e-6, 100.0, 0.02) / base - 2.0).abs() < 1e-12);
    assert_eq!(detachment(1e-6, 100.0, 0.0), 0.0);
    assert_eq!(detachment(1e-6, 100.0, -0.1), 0.0);
    assert_eq!(detachment(1e-6, 0.0, 0.1), 0.0);
}

#[test]
fn deposition_is_g_times_flux_over_area() {
    assert!((deposition(10.0, 1e4) - DEPOSITION * 1e-3).abs() < 1e-15);
    assert_eq!(deposition(10.0, 0.0), 0.0);
    assert_eq!(deposition(0.0, 1e4), 0.0);
}

#[test]
fn water_on_earth_keeps_earths_erodibility() {
    let earth = gravity_factor(1000.0, 9.806_65);
    assert!((earth - 1.0).abs() < 1e-12);
    // Mars, g = 3.71 m/s² (NASA Mars fact sheet): water erodes at 0.38 of Earth's K.
    assert!((gravity_factor(1000.0, 3.71) - 3.71 / 9.806_65).abs() < 1e-12);
}
