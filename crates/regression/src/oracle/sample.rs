//! One sample per world, built by one code path from both sides.

use std::collections::BTreeMap;

use science::constants::ZERO_CELSIUS;
use timeline::Code;
use world::Grid;
use world::{FieldId, Values, World, relief, surface};

use super::legacy::{ELEVATION_M, LegacyWorld};
use super::mapping::{legacy_group, named_group};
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
    /// Shares of the whole surface per biome group.
    pub groups: Option<BTreeMap<&'static str, f64>>,
    /// The legacy export clamps temperatures to its range: p5 at the floor
    /// or p95 at the ceiling. Always false on the new side.
    pub temperature_clipped: bool,
    /// Share of the surface at or under the waterline but off the
    /// connected sea (#1298): lakes or dry pits. `None` on the legacy side.
    pub detached_share: Option<f64>,
}

/// The one code path: both sides feed it their per-cell arrays, `height`
/// in metres above the shoreline.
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
        land_height_m,
        temperature_k,
        groups,
        temperature_clipped: false,
        detached_share: None,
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
    let table: Vec<&'static str> = w.biome_keys.iter().map(|k| legacy_group(k)).collect();
    let groups: Vec<&'static str> = w.biome_ids.iter().map(|&i| table[usize::from(i)]).collect();
    // The shoreline is the zero: legacy water starts `waterline` below the sea.
    let datum = if w.dry { 0.0 } else { w.waterline };
    let metres: Vec<f32> = w
        .elevation
        .iter()
        .map(|&e| (e - w.sea_level - datum) * ELEVATION_M)
        .collect();
    let mut s = sample(&metres, &land, Some(&kelvin), Some(&groups), &weights);
    // Definition: one quantisation step of the 16-bit temperature layer.
    let step = f64::from(w.temperature_range.1 - w.temperature_range.0) / 65535.0;
    let (floor, ceiling) = (
        f64::from(w.temperature_range.0) + ZERO_CELSIUS,
        f64::from(w.temperature_range.1) + ZERO_CELSIUS,
    );
    s.temperature_clipped = s
        .temperature_k
        .is_some_and(|t| t[1] <= floor + step || t[2] >= ceiling - step);
    s
}

/// A new world; `None` only when a relief field is missing.
pub fn new_sample(grid: &Grid, world: &World) -> Option<Sample> {
    let values = |code: &'static str| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
    let height = values(relief::HEIGHT)?;
    let sea = values(relief::SEA)?;
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n).map(|k| height.get_f32(k)).collect();
    // Definition: on a world with a sea, land is above the waterline, as
    // on the legacy side: a pit under it apart from the sea (#1298) is not
    // land here either. A world without a sea is all land.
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
    let groups: Option<Vec<&'static str>> = match values(surface::BIOME) {
        Some(Values::U8(codes)) => Some(
            codes
                .iter()
                .map(|&c| world::surface::biome_from_code(c).map_or("unmapped", named_group))
                .collect(),
        ),
        _ => None,
    };
    let mut s = sample(
        &heights,
        &land,
        temperature.as_deref(),
        groups.as_deref(),
        &weights,
    );
    s.detached_share = Some(detached / total);
    Some(s)
}
