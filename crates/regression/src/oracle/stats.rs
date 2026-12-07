//! Statistics of the legacy oracle (#865): quantiles, Cliff's δ with the
//! Romano et al. (2006) labels, and the k-sample Anderson–Darling test of
//! Scholz & Stephens (1987), midrank version, ported from SciPy 1.18.1
//! `scipy.stats.anderson_ksamp(variant='midrank')`.

/// For each of `shares`, the first value whose cumulative weight reaches
/// that share of the total weight, the values taken in ascending order.
/// One sort for every share; NaN when `values` is empty.
pub fn weighted_quantiles<const N: usize>(
    values: &[f64],
    weights: &[f64],
    shares: [f64; N],
) -> [f64; N] {
    let mut pairs: Vec<(f64, f64)> = values
        .iter()
        .copied()
        .zip(weights.iter().copied())
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cumulative = Vec::with_capacity(pairs.len());
    let mut sum = 0.0;
    for (_, w) in &pairs {
        sum += w;
        cumulative.push(sum);
    }
    shares.map(|share| {
        let k = cumulative.partition_point(|&c| c < share * sum);
        pairs
            .get(k.min(pairs.len().saturating_sub(1)))
            .map_or(f64::NAN, |p| p.0)
    })
}

/// The first quartile, median and third quartile, interpolated linearly
/// between order statistics (numpy's default `linear` method).
pub fn quartiles(values: &[f64]) -> [f64; 3] {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    [0.25, 0.5, 0.75].map(|q| {
        let position = q * (sorted.len() - 1) as f64;
        let below = position.floor() as usize;
        let above = position.ceil() as usize;
        sorted[below] + (position - below as f64) * (sorted[above] - sorted[below])
    })
}

/// Cliff's δ: `(#(a > b) − #(a < b)) / (|a|·|b|)` over all pairs; ties
/// count in neither.
pub fn cliff_delta(a: &[f64], b: &[f64]) -> f64 {
    let mut balance = 0i64;
    for x in a {
        for y in b {
            balance += i64::from(x > y) - i64::from(x < y);
        }
    }
    balance as f64 / (a.len() * b.len()) as f64
}

/// Source: Romano, Kromrey, Coraggio & Skowronek (2006), thresholds of
/// |δ| between negligible, small, medium and large.
const ROMANO: [f64; 3] = [0.147, 0.33, 0.474];

/// The magnitude label of a Cliff's δ, after Romano et al. (2006).
pub fn magnitude(delta: f64) -> &'static str {
    let d = delta.abs();
    if d < ROMANO[0] {
        "negligible"
    } else if d < ROMANO[1] {
        "small"
    } else if d < ROMANO[2] {
        "medium"
    } else {
        "large"
    }
}

/// Source: Scholz & Stephens (1987), Table 2, as quoted by SciPy 1.18.1.
const B0: [f64; 7] = [0.675, 1.281, 1.645, 1.96, 2.326, 2.573, 3.085];
/// Source: Scholz & Stephens (1987), Table 2, as quoted by SciPy 1.18.1.
const B1: [f64; 7] = [-0.245, 0.25, 0.678, 1.149, 1.822, 2.364, 3.615];
/// Source: Scholz & Stephens (1987), Table 2, as quoted by SciPy 1.18.1.
const B2: [f64; 7] = [-0.105, -0.305, -0.362, -0.391, -0.396, -0.345, -0.154];
/// Source: Scholz & Stephens (1987), Table 2, as quoted by SciPy 1.18.1:
/// the significance levels of the critical values.
const ALPHA: [f64; 7] = [0.25, 0.1, 0.05, 0.025, 0.01, 0.005, 0.001];

/// The standardized k-sample Anderson–Darling statistic `T` and its
/// p-value, floored at 0.001 and capped at 0.25.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AndersonDarling {
    pub t: f64,
    pub p: f64,
}

/// The k-sample Anderson–Darling test, midrank version: `A²akN` of
/// Scholz & Stephens (1987) eq. 7, standardized by the variance of eq. 4,
/// p-value interpolated from Table 2. Port of SciPy 1.18.1
/// `anderson_ksamp(variant='midrank')` (`scipy/stats/_morestats.py`).
///
/// Needs k ≥ 2 non-empty samples and at least two distinct observations;
/// panics otherwise, as SciPy raises.
pub fn anderson_darling(samples: &[&[f64]]) -> AndersonDarling {
    let k = samples.len();
    assert!(k >= 2, "anderson_darling needs at least two samples");
    assert!(
        samples.iter().all(|s| !s.is_empty()),
        "anderson_darling needs non-empty samples"
    );
    let mut z: Vec<f64> = samples.iter().flat_map(|s| s.iter().copied()).collect();
    z.sort_by(f64::total_cmp);
    let mut z_star = z.clone();
    z_star.dedup();
    assert!(
        z_star.len() >= 2,
        "anderson_darling needs two distinct observations"
    );
    let n_total = z.len() as f64;

    // Eq. 7: l_j ties at each distinct value, B_j its midrank count.
    let left = |s: &[f64], v: f64| s.partition_point(|x| *x < v) as f64;
    let right = |s: &[f64], v: f64| s.partition_point(|x| *x <= v) as f64;
    let mut a2akn = 0.0;
    for sample in samples {
        let mut s = sample.to_vec();
        s.sort_by(f64::total_cmp);
        let n_i = s.len() as f64;
        let mut inner = 0.0;
        for &v in &z_star {
            let lj = right(&z, v) - left(&z, v);
            let bj = left(&z, v) + lj / 2.0;
            let fij = right(&s, v) - left(&s, v);
            let mij = right(&s, v) - fij / 2.0;
            inner += lj / n_total * (n_total * mij - bj * n_i).powi(2)
                / (bj * (n_total - bj) - n_total * lj / 4.0);
        }
        a2akn += inner / n_i;
    }
    a2akn *= (n_total - 1.0) / n_total;

    // Eq. 4: the variance of A²kN under the null hypothesis.
    let kf = k as f64;
    let big_h: f64 = samples.iter().map(|s| 1.0 / s.len() as f64).sum();
    let count = z.len();
    // hs_cs[j] = Σ 1/i for i from N−1 down to N−1−j; g = Σ hs_cs[j] / (j + 2).
    let mut cumulative = 0.0;
    let mut g = 0.0;
    for (j, i) in (2..count).rev().enumerate() {
        cumulative += 1.0 / i as f64;
        g += cumulative / (j + 2) as f64;
    }
    let h = cumulative + 1.0;
    let a = (4.0 * g - 6.0) * (kf - 1.0) + (10.0 - 6.0 * g) * big_h;
    let b = (2.0 * g - 4.0) * kf * kf + 8.0 * h * kf + (2.0 * g - 14.0 * h - 4.0) * big_h - 8.0 * h
        + 4.0 * g
        - 6.0;
    let c = (6.0 * h + 2.0 * g - 2.0) * kf * kf
        + (4.0 * h - 4.0 * g + 6.0) * kf
        + (2.0 * h - 6.0) * big_h
        + 4.0 * h;
    let d = (2.0 * h + 6.0) * kf * kf - 4.0 * h * kf;
    let sigma_sq = (a * n_total.powi(3) + b * n_total.powi(2) + c * n_total + d)
        / ((n_total - 1.0) * (n_total - 2.0) * (n_total - 3.0));
    let m = kf - 1.0;
    let t = (a2akn - m) / sigma_sq.sqrt();

    let critical: [f64; 7] = std::array::from_fn(|i| B0[i] + B1[i] / m.sqrt() + B2[i] / m);
    let p = if t < critical[0] {
        ALPHA[0]
    } else if t > critical[6] {
        ALPHA[6]
    } else {
        let log_alpha = ALPHA.map(f64::ln);
        let [c0, c1, c2] = quadratic_fit(&critical, &log_alpha);
        (c0 + c1 * t + c2 * t * t).exp()
    };
    AndersonDarling { t, p }
}

/// Least-squares `y ≈ c0 + c1·x + c2·x²` by the 3×3 normal equations
/// (as `numpy.polyfit(x, y, 2)`), solved by Cramer's rule.
fn quadratic_fit(x: &[f64], y: &[f64]) -> [f64; 3] {
    // s[p] = Σ x^p, r[p] = Σ x^p·y.
    let mut s = [0.0; 5];
    let mut r = [0.0; 3];
    for (xi, yi) in x.iter().zip(y) {
        for (p, sp) in s.iter_mut().enumerate() {
            *sp += xi.powi(p as i32);
        }
        for (p, rp) in r.iter_mut().enumerate() {
            *rp += xi.powi(p as i32) * yi;
        }
    }
    let matrix = [[s[0], s[1], s[2]], [s[1], s[2], s[3]], [s[2], s[3], s[4]]];
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let whole = det(matrix);
    std::array::from_fn(|col| {
        let mut replaced = matrix;
        for (row, line) in replaced.iter_mut().enumerate() {
            line[col] = r[row];
        }
        det(replaced) / whole
    })
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
