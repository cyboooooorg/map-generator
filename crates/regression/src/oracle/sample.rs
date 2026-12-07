//! One sample per world, built by one code path from both sides.

use std::collections::BTreeMap;

use science::biome::Biome;
use science::constants::ZERO_CELSIUS;
use timeline::Code;
use world::grid::Grid;
use world::{FieldId, Values, World, relief, surface};

use super::legacy::LegacyWorld;
use super::mapping::{legacy_group, named_group};
use super::stats::weighted_quantile;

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
    /// Shares of the whole surface per biome group.
    pub groups: Option<BTreeMap<&'static str, f64>>,
}

/// The one code path: both sides feed it their per-cell arrays.
pub fn sample(
    height: &[f32],
    land: &[bool],
    temperature_k: Option<&[f32]>,
    groups: Option<&[&'static str]>,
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
    let relief_shape = (!h.is_empty())
        .then(|| {
            let q = |s| weighted_quantile(&h, &hw, s);
            let (q50, q90, q99) = (q(0.5), q(0.9), q(0.99));
            (q99 > q50).then(|| (q90 - q50) / (q99 - q50))
        })
        .flatten();
    let temperature_k = temperature_k.map(|t| {
        let t: Vec<f64> = t.iter().map(|&v| f64::from(v)).collect();
        let mean = t.iter().zip(weights).map(|(v, w)| v * w).sum::<f64>() / total;
        [
            mean,
            weighted_quantile(&t, weights, 0.05),
            weighted_quantile(&t, weights, 0.95),
        ]
    });
    let groups = groups.map(|g| {
        let mut shares = BTreeMap::new();
        for (&name, &w) in g.iter().zip(weights) {
            *shares.entry(name).or_insert(0.0) += w / total;
        }
        shares
    });
    Sample {
        land_share: land_area / total,
        relief_shape,
        temperature_k,
        groups,
    }
}

/// A legacy world: pixel weights are the cosine of the latitude.
///
/// Land is `elevation - sea_level >= waterline`, every pixel when `dry`
/// (`legacy-final:crates/mapgen/src/biome.rs:593`, `BiomeRules::open_water`).
pub fn legacy_sample(w: &LegacyWorld) -> Sample {
    let weights: Vec<f64> = (0..w.elevation.len())
        .map(|i| {
            let y = (i / w.width) as f64;
            (std::f64::consts::FRAC_PI_2 - (y + 0.5) / w.height as f64 * std::f64::consts::PI).cos()
        })
        .collect();
    let land: Vec<bool> = w
        .elevation
        .iter()
        .map(|&e| w.dry || e - w.sea_level >= w.waterline)
        .collect();
    let kelvin: Vec<f32> = w
        .temperature_c
        .iter()
        .map(|&c| c + ZERO_CELSIUS as f32)
        .collect();
    let groups: Vec<&'static str> = w.biome_keys.iter().map(|k| legacy_group(k)).collect();
    sample(&w.elevation, &land, Some(&kelvin), Some(&groups), &weights)
}

/// A new world; `None` only when a relief field is missing.
pub fn new_sample(grid: &Grid, world: &World) -> Option<Sample> {
    let values = |code: &'static str| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
    let height = values(relief::HEIGHT)?;
    let sea = values(relief::SEA)?;
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n).map(|k| height.get_f32(k)).collect();
    let land: Vec<bool> = (0..n).map(|k| sea.get_f32(k) == 0.0).collect();
    let weights: Vec<f64> = (0..n).map(|k| grid.area(k)).collect();
    let temperature: Option<Vec<f32>> =
        values("climate.temperature.mean").map(|v| (0..n).map(|k| v.get_f32(k)).collect());
    let groups: Option<Vec<&'static str>> = match values(surface::BIOME) {
        Some(Values::U8(codes)) => Some(
            codes
                .iter()
                .map(|&c| Biome::from_code(c).map_or("unmapped", named_group))
                .collect(),
        ),
        _ => None,
    };
    Some(sample(
        &heights,
        &land,
        temperature.as_deref(),
        groups.as_deref(),
        &weights,
    ))
}
