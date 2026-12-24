//! One sample per world: the statistics it gives to the oracle's report.

use std::collections::BTreeMap;

use timeline::Code;
use world::Grid;
use world::{FieldId, Values, World, relief, surface};

use super::stats::weighted_quantiles;

#[cfg(test)]
#[path = "sample_tests.rs"]
mod tests;

/// The statistics one world contributes to a row of the report.
pub struct Sample {
    /// Share of the surface (by weight) that is land.
    pub land_share: f64,
    /// `(q90 - q50) / (q99 - q50)` of the land heights; `None` without land
    /// or when the upper tail is flat.
    pub relief_shape: Option<f64>,
    /// Weighted mean, p5 and p95 of the temperature, K.
    pub temperature_k: Option<[f64; 3]>,
    /// Weighted p50 and p99 of the land heights, m above the shoreline;
    /// `None` without land.
    pub land_height_m: Option<[f64; 2]>,
    /// Shares of the whole surface per biome, by its name.
    pub biomes: Option<BTreeMap<&'static str, f64>>,
    /// Share of the surface at or under the waterline but off the
    /// connected sea (#1298): lakes or dry pits. `None` from bare arrays.
    pub detached_share: Option<f64>,
}

/// The sample of per-cell arrays, `height` in metres above the
/// shoreline.
pub fn sample(
    height: &[f32],
    land: &[bool],
    temperature_k: Option<&[f32]>,
    biomes: Option<&[&'static str]>,
    weights: &[f64],
) -> Sample {
    let total: f64 = weights.iter().sum();
    let (mut h, mut hw) = (Vec::new(), Vec::new());
    for ((&v, &l), &w) in height.iter().zip(land).zip(weights) {
        if l {
            h.push(f64::from(v));
            hw.push(w);
        }
    }
    let land_area: f64 = hw.iter().sum();
    let land = (!h.is_empty()).then(|| weighted_quantiles(&h, &hw, [0.5, 0.9, 0.99]));
    let relief_shape =
        land.and_then(|[q50, q90, q99]| (q99 > q50).then(|| (q90 - q50) / (q99 - q50)));
    let land_height_m = land.map(|[q50, _, q99]| [q50, q99]);
    let temperature_k = temperature_k.map(|t| {
        let t: Vec<f64> = t.iter().map(|&v| f64::from(v)).collect();
        let mean = t.iter().zip(weights).map(|(v, w)| v * w).sum::<f64>() / total;
        let [p5, p95] = weighted_quantiles(&t, weights, [0.05, 0.95]);
        [mean, p5, p95]
    });
    let biomes = biomes.map(|g| {
        let mut shares = BTreeMap::new();
        for (&name, &w) in g.iter().zip(weights) {
            *shares.entry(name).or_insert(0.0) += w / total;
        }
        shares
    });
    Sample {
        land_share: land_area / total,
        relief_shape,
        land_height_m,
        temperature_k,
        biomes,
        detached_share: None,
    }
}

/// A world's sample; `None` only when a relief field is missing.
pub fn world_sample(grid: &Grid, world: &World) -> Option<Sample> {
    let values = |code: &'static str| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
    let height = values(relief::HEIGHT)?;
    let sea = values(relief::SEA)?;
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n).map(|k| height.get_f32(k)).collect();
    // Definition: on a world with a sea, land is above the waterline: a
    // pit under it apart from the sea (#1298) is not land. A world
    // without a sea is all land.
    let wet = (0..n).any(|k| sea.get_f32(k) == 1.0);
    let land: Vec<bool> = heights.iter().map(|&h| !wet || h > 0.0).collect();
    let weights: Vec<f64> = (0..n).map(|k| grid.area(k)).collect();
    let total: f64 = weights.iter().sum();
    let detached: f64 = (0..n)
        .filter(|&k| !land[k] && sea.get_f32(k) == 0.0)
        .map(|k| weights[k])
        .sum();
    let temperature: Option<Vec<f32>> =
        values(world::climate::MEAN).map(|v| (0..n).map(|k| v.get_f32(k)).collect());
    let biomes: Option<Vec<&'static str>> = match values(surface::BIOME) {
        Some(Values::U8(codes)) => Some(
            codes
                .iter()
                .map(|&c| world::surface::biome_from_code(c).map_or("unmapped", |b| b.name()))
                .collect(),
        ),
        _ => None,
    };
    let mut s = sample(
        &heights,
        &land,
        temperature.as_deref(),
        biomes.as_deref(),
        &weights,
    );
    s.detached_share = Some(detached / total);
    Some(s)
}
