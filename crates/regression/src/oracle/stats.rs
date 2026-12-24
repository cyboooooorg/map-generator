//! Statistics of the oracle (#865): weighted quantiles and quartiles.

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

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
