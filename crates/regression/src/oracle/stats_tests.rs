use super::*;

// The expected values of this file are computed by hand.

#[test]
fn weighted_quantile_reads_the_weights() {
    assert_eq!(
        weighted_quantiles(&[3.0, 1.0, 2.0], &[2.0, 1.0, 1.0], [0.5, 0.51]),
        [2.0, 3.0]
    );
    assert!(weighted_quantiles(&[], &[], [0.5])[0].is_nan());
}

#[test]
fn quartiles_interpolate() {
    assert_eq!(quartiles(&[1.0, 2.0, 3.0, 4.0]), [1.75, 2.5, 3.25]);
}
