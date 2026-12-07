use super::*;

// Source: Scholz & Stephens (1987) four-laboratory example; expected
// values from SciPy 1.18.1 anderson_ksamp(variant='midrank').
const X1: [f64; 8] = [38.7, 41.5, 43.8, 44.5, 45.5, 46.0, 47.7, 58.0];
const X2: [f64; 8] = [39.2, 39.3, 39.7, 41.4, 41.8, 42.9, 43.3, 45.8];
const X3: [f64; 8] = [34.0, 35.0, 39.0, 40.0, 43.0, 43.0, 44.0, 45.0];
const X4: [f64; 8] = [34.0, 34.8, 34.8, 35.4, 37.2, 37.8, 41.2, 42.8];

#[test]
fn anderson_darling_matches_the_four_laboratories() {
    let r = anderson_darling(&[&X1, &X2, &X3, &X4]);
    assert!((r.t - 4.479_780_627_135_335).abs() < 1e-9);
    assert!((r.p - 0.002_225_442_310_933_587).abs() < 1e-9);
}

#[test]
fn anderson_darling_two_samples() {
    let r = anderson_darling(&[&X1, &X2]);
    assert!((r.t - 1.718_309_674_436_089_3).abs() < 1e-9);
    assert!((r.p - 0.063_514_677_287_608_39).abs() < 1e-9);
}

#[test]
fn anderson_darling_caps_and_floors() {
    let a: Vec<f64> = (1..=8).map(f64::from).collect();
    let r = anderson_darling(&[&a, &a]);
    assert!((r.t - -1.467_924_105_743_62).abs() < 1e-9 && r.p == 0.25);
    let lo: Vec<f64> = (1..=16).map(f64::from).collect();
    let hi: Vec<f64> = (101..=116).map(f64::from).collect();
    let r = anderson_darling(&[&lo, &hi]);
    assert!((r.t - 15.973_979_557_267_928).abs() < 1e-9 && r.p == 0.001);
}

// Definition: counted by hand. a = [1, 2, 3], b = [2, 2]:
// a>b: 3>2 twice = 2; a<b: 1<2 twice = 2 → δ = 0; and a = [3, 4], b = [1, 2, 3]
// → greater 5, less 0, δ = 5/6.
#[test]
fn cliff_delta_counts_pairs() {
    assert_eq!(cliff_delta(&[1.0, 2.0, 3.0], &[2.0, 2.0]), 0.0);
    assert!((cliff_delta(&[3.0, 4.0], &[1.0, 2.0, 3.0]) - 5.0 / 6.0).abs() < 1e-12);
}

#[test]
fn magnitude_follows_romano() {
    assert_eq!(magnitude(0.146), "negligible");
    assert_eq!(magnitude(-0.147), "small");
    assert_eq!(magnitude(0.33), "medium");
    assert_eq!(magnitude(-0.474), "large");
}

#[test]
fn weighted_quantile_reads_the_weights() {
    assert_eq!(
        weighted_quantile(&[1.0, 2.0, 3.0], &[1.0, 1.0, 2.0], 0.5),
        2.0
    );
    assert_eq!(
        weighted_quantile(&[1.0, 2.0, 3.0], &[1.0, 1.0, 2.0], 0.51),
        3.0
    );
}

#[test]
fn quartiles_interpolate() {
    assert_eq!(quartiles(&[1.0, 2.0, 3.0, 4.0]), [1.75, 2.5, 3.25]);
}
