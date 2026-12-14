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
    // Whipple & Tucker 1999, eqs. 10a–c: E = K Q^m S^n, with m = 0.5 and
    // n = 1 for unit stream power with W ∝ Q^0.5.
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
fn deposition_is_g_times_flux_over_the_runoff_weighted_area() {
    // Davy & Lague 2009; Hergarten 2020b, Sect. 6: D = G Qs / A. Under a
    // runoff of 0.3 m/yr equal to the reference, 1e4 m² carry 3000 m³/yr.
    assert!((deposition(10.0, 3000.0, 0.3) - DEPOSITION * 1e-3).abs() < 1e-15);
    // Half the runoff over the same area: a shorter transport length, twice the deposition.
    assert!((deposition(10.0, 1500.0, 0.3) - 2.0 * DEPOSITION * 1e-3).abs() < 1e-15);
    // The runoff-weighted area Q / p is the same whether both are per second or per year.
    let year = crate::constants::JULIAN_YEAR_DAYS * crate::constants::DAY.0;
    assert!((deposition(10.0, 3000.0 / year, 0.3 / year) - DEPOSITION * 1e-3).abs() < 1e-15);
    assert_eq!(deposition(10.0, 0.0, 0.3), 0.0);
    assert_eq!(deposition(0.0, 3000.0, 0.3), 0.0);
}

#[test]
fn water_on_earth_keeps_earths_erodibility() {
    let earth = gravity_factor(1000.0, 9.806_65);
    assert!((earth - 1.0).abs() < 1e-12);
    // Mars, g = 3.71 m/s² (NASA Mars fact sheet): with a = n = 1 water
    // erodes at 3.71 / 9.807 = 0.378 of Earth's K.
    assert!((gravity_factor(1000.0, 3.71) - 0.378).abs() < 5e-4);
}
