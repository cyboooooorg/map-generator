//! The k-distribution of a bin: its absorption coefficients sorted, and
//! reduced to a few g-points (Lacis & Oinas 1991, *JGR* 96, 9027).
//!
//! Within a bin the order of the wavenumbers does not matter to a mean
//! transmission, only how much of the bin has each coefficient: sorted,
//! the coefficients form a smooth increasing function `k(g)` of the
//! cumulative share `g` from 0 to 1, and the mean transmission of a path
//! `u` is `∫ exp(−k(g) u) dg`. The g-points split `[0, 1]` into
//! [`BOUNDS`] (the longwave table and ozone's cross-sections) or
//! [`SHORTWAVE_BOUNDS`] (the shortwave table); each takes the mean
//! coefficient of its interval, with the interval's width as its weight.
//! The intervals narrow towards `g` = 1, where the line cores make `k(g)`
//! steep.

/// Number of g-points per bin of the longwave table and of ozone's
/// cross-sections.
pub const G: usize = 8;

/// Edges of the g-intervals of the longwave table and of ozone's
/// cross-sections.
pub const BOUNDS: [f64; G + 1] = [0.0, 0.3, 0.6, 0.8, 0.9, 0.96, 0.99, 0.998, 1.0];

/// Definition: the edges of the shortwave table's g-intervals, a
/// numerical resolution: [`BOUNDS`] with 0.995 added. Through [`BOUNDS`]
/// the 3.08-3.85 µm band of methane (CKDMIP's LBLRTM spectra, Hogan &
/// Matricardi 2020, *Geosci. Model Dev.* 13, 6501, median profile)
/// heated 8-10 hPa 10.6 % over line by line; through these nine
/// intervals 5.0 % (2.5 % at 89-103 hPa); with 0.98 added too (ten)
/// 2.5 % and 1.6 %, at half again the cost of a heating (150 ms against
/// 100 ms, rejected by the user on 2026-12-06); converged (400 points)
/// −2.3 % and −2.2 %, correlated-k's own error (issue #955).
pub const SHORTWAVE_BOUNDS: [f64; 10] = [0.0, 0.3, 0.6, 0.8, 0.9, 0.96, 0.99, 0.995, 0.998, 1.0];

/// Weight of each g-point: its interval's width (science reads them from
/// the table's edges).
#[cfg(test)]
pub fn weights() -> [f64; G] {
    std::array::from_fn(|i| BOUNDS[i + 1] - BOUNDS[i])
}

/// Sorts `samples` (equally spaced coefficients of one bin) and returns
/// the mean coefficient of each g-interval between `bounds`; a sample
/// that straddles an edge is shared in proportion.
pub fn reduce(samples: &mut [f64], bounds: &[f64]) -> Vec<f64> {
    samples.sort_unstable_by(f64::total_cmp);
    let n = samples.len() as f64;
    bounds
        .windows(2)
        .map(|e| {
            let (a, b) = (e[0] * n, e[1] * n);
            let mut sum = 0.0;
            let mut m = a.floor() as usize;
            while m < samples.len() && b > m as f64 {
                // The share of sample m (covering [m, m + 1)) inside [a, b).
                let share = (b.min(m as f64 + 1.0) - a.max(m as f64)).max(0.0);
                sum += share * samples[m];
                m += 1;
            }
            if b > a { sum / (b - a) } else { 0.0 }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lbl::tests::synthetic;
    use crate::lbl::{Cutoff, bin_spectrum};

    /// cm²/molecule to m²/kg for CO₂ (44.009 g/mol).
    const TO_MASS: f64 = 1e-4 * 6.022_140_76e23 / 44.009e-3;

    #[test]
    fn the_g_points_reproduce_the_line_by_line_transmission() {
        let cutoff = Cutoff {
            distance_cm: 25.0,
            pedestal: crate::lbl::Pedestal::None,
        };
        let w = weights();
        for lorentz in [0.07, 7e-3, 1e-4] {
            let lines = synthetic(150, 600.0, 620.0, lorentz, 6e-4);
            let mut k: Vec<f64> = bin_spectrum(&lines, 600.0, 620.0, cutoff, 4_000_000)
                .into_iter()
                .map(|x| x * TO_MASS)
                .collect();
            let lbl = |u: f64| k.iter().map(|k| (-k * u).exp()).sum::<f64>() / k.len() as f64;
            let paths: Vec<f64> = (0..=24)
                .map(|i| 1e-4 * 10f64.powf(i as f64 / 4.0))
                .collect();
            let exact: Vec<f64> = paths.iter().map(|&u| lbl(u)).collect();
            let g = reduce(&mut k, &BOUNDS);
            let mut worst = 0.0f64;
            for (u, t) in paths.iter().zip(&exact) {
                let ck: f64 = g.iter().zip(&w).map(|(k, w)| w * (-k * u).exp()).sum();
                worst = worst.max((ck - t).abs());
                assert!(
                    (ck - t).abs() <= 0.02,
                    "Lorentz {lorentz}, path {u:e} kg/m²: {ck:.4} against {t:.4}"
                );
            }
            println!("Lorentz {lorentz} cm⁻¹: largest error {worst:.4}");
        }
    }

    #[test]
    fn reduce_takes_interval_means() {
        let mut samples: Vec<f64> = (0..1000).rev().map(|i| i as f64).collect();
        let g = reduce(&mut samples, &BOUNDS);
        // [0, 0.3) holds 0..300: mean 149.5.
        assert!((g[0] - 149.5).abs() < 1e-9, "{g:?}");
        assert!((g[G - 1] - 998.5).abs() < 1e-9, "{g:?}");
        let mut samples: Vec<f64> = (0..1000).map(|i| i as f64).collect();
        let g = reduce(&mut samples, &SHORTWAVE_BOUNDS);
        // [0.99, 0.995) holds 990..995: mean 992.
        assert_eq!(g.len(), SHORTWAVE_BOUNDS.len() - 1);
        assert!((g[6] - 992.0).abs() < 1e-9, "{g:?}");
        assert!((weights().iter().sum::<f64>() - 1.0).abs() < 1e-15);
    }
}
