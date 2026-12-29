//! What a column sends out past the longwave table's top,
//! [`SPECTRUM_TOP_CM`] (5000 cm⁻¹, 2 µm): the tail band (`spectrum::TAIL`) of
//! [`super::radiate`] (study 41, issue #775).
//!
//! - **The near infrared, 5000 to 16 872 cm⁻¹ (2 to 0.6 µm)**, on the
//!   bins of the shortwave table (`shortwave.bin`, [`SHORTWAVE`]): the
//!   same HITRAN2024 lines of CO₂, water, methane, O₂ and ozone, MT_CKD
//!   4.3's continua and O₂'s pairs the column's light crosses
//!   (`OPACITY.md`, "Shortwave table"), the bin that straddles 5000 cm⁻¹
//!   counted from 5000 cm⁻¹ only. The air emits and absorbs there as it
//!   does in the longwave bins: each layer sends out its mean Planck flux
//!   times what it takes of the transmission to space; within a bin the
//!   gases' g-points overlap at random (Lacis & Oinas 1991, *JGR* 96,
//!   9027), the thin g-points of methane, O₂ and ozone merged
//!   ([`GasPoints`]), the continua and pairs with them; a
//!   layer's depth is the logarithmic mean of the rates at its two levels
//!   times its span, and the air above the top is uniform (half the top's
//!   rate). The air does not scatter there.
//! - **Past 16 872 cm⁻¹ (0.6 µm)**, where the shortwave table holds no
//!   absorption, the air only scatters: each band of the star's light
//!   ([`super::super::starlight`], 0.2 to 0.6 µm) lets the ground's
//!   Planck flux out through the Rayleigh depth of the air above it,
//!   `τ_R(550 nm) (550 nm / λ)⁴` ([`rayleigh_depth_550`],
//!   [`rayleigh_scale`]), with the transmission of a conservative
//!   two-stream layer, `1 / (1 + (D/2) τ)` (Meador & Weaver 1980, with
//!   the longwave's diffusivity `D`: the light it carries is the ground's
//!   own, diffuse, which the longwave crosses at 1.66; the shortwave's
//!   layers take PIFM's closure under the star's beams since #989, Wiki
//!   study 59, and keep this one out of it). A scattering
//!   air emits nothing. Past 0.2 µm (50 000 cm⁻¹) the light takes the
//!   bluest band's transmission.
//!
//! The two parts and the longwave bins split the black body at their
//! edges exactly ([`spectrum::planck_over`]), so that nothing is counted
//! twice and a transparent air sends out `σT⁴`. The parts a column's
//! warmest level cannot send out ([`NEGLIGIBLE`] of its `σT⁴`) are left
//! out of the sum and taken as clear, as [`super::summed_bins`] takes the
//! longwave bins. Water clouds cover the sky here as they do in the
//! longwave bins ([`super::radiate`]): a grey layer at their top.
//!
//! The shortwave table's grid stops at 900 K and 100 bar, as the
//! longwave table's does: a hotter level reads its 900 K lines and a
//! deeper one scales them as `p` (`OPACITY.md`, Grid). Past 4300 K the
//! surface is outside every published steam profile (Turbet et al. 2020),
//! which the climate marks (`science::steam::PUBLISHED_SURFACE_TOP`).

use std::sync::LazyLock;

use super::super::rayleigh::rayleigh_depth_550;
use super::super::shortwave::{LINE_GAS_COUNT, LevelAbsorption, SHORTWAVE, THIN};
use super::super::spectrum::{self, DIFFUSIVITY, SPECTRUM_TOP_CM};
use super::super::starlight::{self, band_edge_m, rayleigh_scale};
use super::sweep::{LevelFluxes, StreamWork, Streams, sweep_streams};
use super::{Column, NEGLIGIBLE, OPAQUE};
use crate::constants::STEFAN_BOLTZMANN;

#[cfg(test)]
#[path = "column_beyond_tests.rs"]
mod tests;

/// Definition: wavenumber, cm⁻¹, of a wavelength in metres.
fn wavenumber_cm(wavelength_m: f64) -> f64 {
    // Definition: 1e-2 m per cm, so a wavenumber in cm⁻¹ is 1 / (wavelength in cm).
    1e-2 / wavelength_m
}

/// The edges of the region past [`SPECTRUM_TOP_CM`], ascending, cm⁻¹:
/// the near infrared's (5000 cm⁻¹, then the shortwave table's edges
/// above it) and the visible's (the star's bands from 0.6 µm to 0.2 µm).
struct Edges {
    edges: Vec<f64>,
    /// The first bin of the shortwave table counted.
    first_bin: usize,
    /// The index of the edge at 16 872 cm⁻¹ (the shortwave table's top),
    /// where the near infrared ends.
    visible_from: usize,
}

/// Definition: the edges of every column's region past
/// [`SPECTRUM_TOP_CM`] ([`Edges`]), from the shortwave table's and the
/// star's bands, taken once.
static EDGES: LazyLock<Edges> = LazyLock::new(|| {
    let table = &*SHORTWAVE;
    let first_bin = table
        .edges_cm
        .windows(2)
        .position(|e| e[1] > SPECTRUM_TOP_CM)
        .expect("the shortwave table reaches past 5000 cm⁻¹");
    let mut edges = vec![SPECTRUM_TOP_CM];
    edges.extend_from_slice(&table.edges_cm[first_bin + 1..]);
    let visible_from = edges.len() - 1;
    // The star's bands bluer than the table, reddest first.
    let visible = starlight::BANDS - table.bins;
    edges.extend(
        (0..visible)
            .rev()
            .map(|band| wavenumber_cm(band_edge_m(band))),
    );
    Edges {
        edges,
        first_bin,
        visible_from,
    }
});

/// Workspace of [`beyond`]: the absorption at a layer's two levels, each
/// layer's depths, each gas's points per bin, the Planck fluxes and
/// transmissions of each part. Kept in the caller's `ColumnCache` with
/// the longwave's (`super::Scratch`), so that a column's sum allocates
/// nothing once its vectors have grown.
pub(super) struct Workspace {
    rate: LevelAbsorption,
    rate_below: LevelAbsorption,
    planck: Vec<f64>,
    planck_below: Vec<f64>,
    ground: Vec<f64>,
    seen: Vec<f64>,
    out: Vec<f64>,
    seen_above: Vec<f64>,
    out_above: Vec<f64>,
    /// [`level_fluxes`]'s: each level's Planck flux per interval.
    levels_planck: Vec<f64>,
    /// Each layer's slant depths ([`layer_depths`]): per gas with lines,
    /// `[layer][bin][g-point]`, and of the smooth part, `[layer][bin]`;
    /// the air above the top is the last layer.
    layers_lines: [Vec<f64>; LINE_GAS_COUNT],
    layers_smooth: Vec<f64>,
    /// Each gas's points in each bin ([`GasPoints`]).
    points: Vec<[GasPoints; LINE_GAS_COUNT]>,
    /// [`near_infrared`]'s slant depth to space of each gas's points,
    /// `[bin][gas][point]`, and of the smooth part per bin.
    depth: Vec<f64>,
    smooth: Vec<f64>,
    /// [`level_fluxes`]'s weight of each stream of a bin.
    weight: Vec<f64>,
}

impl Workspace {
    pub(super) fn new() -> Self {
        Self {
            rate: LevelAbsorption::new(0..0, 0),
            rate_below: LevelAbsorption::new(0..0, 0),
            planck: Vec::new(),
            planck_below: Vec::new(),
            ground: Vec::new(),
            seen: Vec::new(),
            out: Vec::new(),
            seen_above: Vec::new(),
            out_above: Vec::new(),
            levels_planck: Vec::new(),
            layers_lines: std::array::from_fn(|_| Vec::new()),
            layers_smooth: Vec::new(),
            points: Vec::new(),
            depth: Vec::new(),
            smooth: Vec::new(),
            weight: Vec::new(),
        }
    }
}

/// A gas's points in one bin, over the whole column: each a weight and
/// the g-points it holds (a bit per g-point), its depth in a layer their
/// weighted mean. CO₂'s and water's are their g-points; another gas's
/// g-points whose slant depth through the whole column is under
/// [`THIN`] are merged into one, as the shortwave merges them
/// ([`super::super::shortwave`]): what the random overlap of the five
/// gases' g-points would cost (9⁵ streams a bin in [`level_fluxes`]) is
/// then spent where a gas is thick.
#[derive(Clone, Copy, Debug, Default)]
struct GasPoints {
    count: usize,
    points: [(f64, u16); MAX_G],
}

/// Definition: the most g-points per bin [`GasPoints`] holds, the bits of
/// its mask; the shortwave table has nine (`OPACITY.md`).
const MAX_G: usize = 16;

impl GasPoints {
    /// The points of gas `gas` of a bin whose slant depths through the
    /// whole column are `column`, under the g-points' `weights`.
    fn of(gas: usize, column: &[f64], weights: &[f64]) -> Self {
        assert!(weights.len() <= MAX_G, "over {MAX_G} g-points");
        let mut out = Self::default();
        let mut thin = (0.0, 0u16);
        for (g, (&w, &d)) in weights.iter().zip(column).enumerate() {
            if gas < MERGED_FROM || d > THIN {
                out.points[out.count] = (w, 1 << g);
                out.count += 1;
            } else {
                thin.0 += w;
                thin.1 |= 1 << g;
            }
        }
        if thin.1 != 0 {
            out.points[out.count] = thin;
            out.count += 1;
        }
        out
    }

    /// The depth of point `p` in a layer of g-point depths `depths`.
    fn depth(&self, p: usize, depths: &[f64], weights: &[f64]) -> f64 {
        let (w, mask) = self.points[p];
        if mask.is_power_of_two() {
            return depths[mask.trailing_zeros() as usize];
        }
        (0..weights.len())
            .filter(|g| mask & (1 << g) != 0)
            .map(|g| weights[g] * depths[g])
            .sum::<f64>()
            / w
    }
}

/// Definition: the first gas of [`LevelAbsorption::lines`] whose thin
/// g-points [`GasPoints`] merges, methane (CO₂'s and water's are kept,
/// as before the other gases came in).
const MERGED_FROM: usize = 2;

/// Each layer's slant depths in the bins between the ascending `edges`
/// of `column` (from `first_bin` of the shortwave table), into
/// `ws.layers_lines` and `ws.layers_smooth`, the air above the top last
/// (uniform, half the top's rate), and each gas's points per bin into
/// `ws.points`: a layer's depth is the logarithmic mean of the rates at
/// its two levels times its slant span.
fn layer_depths(column: &Column, edges: &[f64], first_bin: usize, ws: &mut Workspace) {
    let table = &*SHORTWAVE;
    let parts = edges.len() - 1;
    let n = column.top();
    let g = table.g();
    let m = parts * g;
    let bins = first_bin..first_bin + parts;
    ws.rate.resize(bins.clone(), g);
    ws.rate_below.resize(bins, g);
    for v in &mut ws.layers_lines {
        v.resize((n + 1) * m, 0.0);
    }
    ws.layers_smooth.resize((n + 1) * parts, 0.0);
    let layer = |depth: &mut [f64], slant: f64, top: &[f32], bottom: &[f32]| {
        for ((d, a), b) in depth.iter_mut().zip(top).zip(bottom) {
            *d = slant * spectrum::log_mean(f64::from(*a), f64::from(*b));
        }
    };
    ws.rate_below.fill(table, &column.level(0));
    for j in 0..n {
        ws.rate.fill(table, &column.level(j + 1));
        let slant = DIFFUSIVITY * column.span(j);
        for (layers, (top, bottom)) in ws
            .layers_lines
            .iter_mut()
            .zip(ws.rate.lines.iter().zip(&ws.rate_below.lines))
        {
            layer(&mut layers[j * m..(j + 1) * m], slant, top, bottom);
        }
        layer(
            &mut ws.layers_smooth[j * parts..(j + 1) * parts],
            slant,
            &ws.rate.smooth,
            &ws.rate_below.smooth,
        );
        std::mem::swap(&mut ws.rate, &mut ws.rate_below);
    }
    // `rate_below` is now the top level's: the uniform air above it, half
    // its rate.
    for (layers, rate) in ws.layers_lines.iter_mut().zip(&ws.rate_below.lines) {
        for (d, r) in layers[n * m..].iter_mut().zip(rate) {
            *d = DIFFUSIVITY * 0.5 * f64::from(*r);
        }
    }
    for (d, r) in ws.layers_smooth[n * parts..]
        .iter_mut()
        .zip(&ws.rate_below.smooth)
    {
        *d = DIFFUSIVITY * spectrum::smooth_above(f64::from(*r));
    }
    ws.points.resize(parts, Default::default());
    for (b, points) in ws.points.iter_mut().enumerate() {
        for (gas, (point, layers)) in points.iter_mut().zip(&ws.layers_lines).enumerate() {
            let mut column = [0.0; MAX_G];
            for j in 0..=n {
                for (c, d) in column.iter_mut().zip(&layers[j * m + b * g..][..g]) {
                    *c += d;
                }
            }
            *point = GasPoints::of(gas, &column, &table.weights);
        }
    }
}

/// What a column sends out past [`SPECTRUM_TOP_CM`], W/m².
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sent {
    /// All of it, its air, its clouds and its ground ([`beyond`]).
    pub(super) total: f64,
    /// The ground's own light that reaches space through the clear
    /// column (no cloud): the near infrared's transmitted to space from
    /// the ground (none when the column is opaque above it), the
    /// visible's through the Rayleigh depth, and the parts left out of
    /// the sum, clear.
    pub(super) ground: f64,
}

/// What `column` sends out past [`SPECTRUM_TOP_CM`], W/m² (the module's
/// documentation), its clouds and its ground included, in the
/// workspace `ws`.
pub(super) fn beyond(column: &Column, ws: &mut Workspace) -> f64 {
    sent(column, ws).total
}

/// The intervals of [`EDGES`] that `column` sums: all but the last ones
/// whose flux at its warmest level, with the rest past them, is
/// negligible ([`NEGLIGIBLE`]); with the ground's Planck flux on every
/// interval in `ws.ground`.
fn summed(column: &Column, ws: &mut Workspace) -> usize {
    let edges = &EDGES.edges;
    let len = edges.len();
    for v in [&mut ws.planck, &mut ws.planck_below, &mut ws.ground] {
        v.resize(len, 0.0);
    }
    let warmest = column.temperature.iter().copied().fold(0.0, f64::max);
    spectrum::planck_over(warmest, edges, &mut ws.planck);
    let floor = NEGLIGIBLE * STEFAN_BOLTZMANN * warmest.powi(4);
    let mut summed = len;
    let mut rest = 0.0;
    while summed > 0 && rest + ws.planck[summed - 1] <= floor {
        rest += ws.planck[summed - 1];
        summed -= 1;
    }
    spectrum::planck_over(column.ground_k(), edges, &mut ws.ground);
    summed
}

/// The ground's light in the intervals `column` leaves out (from
/// `summed`), clear, W/m².
fn left_out(column: &Column, summed: usize, ws: &Workspace) -> f64 {
    ws.ground[summed..]
        .iter()
        .map(|b| column.ground_sent(*b, 1.0))
        .sum()
}

/// [`beyond`], with the ground's share of it.
pub(super) fn sent(column: &Column, ws: &mut Workspace) -> Sent {
    let Edges {
        edges,
        first_bin,
        visible_from,
    } = &*EDGES;
    let (first_bin, visible_from) = (*first_bin, *visible_from);
    let summed = summed(column, ws);
    let left_out = left_out(column, summed, ws);
    let nir = summed.min(visible_from);
    let (air, air_cloud, nir_ground) = near_infrared(column, &edges[..=nir], first_bin, ws);
    let (light, light_cloud) = visible(column, edges, visible_from, summed, ws);
    let blend = |clear: f64, sent: Option<f64>| match (column.cloud, sent) {
        (Some(cloud), Some(sent)) => clear - cloud.weight * (clear - sent),
        _ => clear,
    };
    Sent {
        total: blend(air, air_cloud) + blend(light, light_cloud) + left_out,
        ground: nir_ground + light + left_out,
    }
}

/// What `column` sends past [`SPECTRUM_TOP_CM`] at every level, added to
/// `out.up` and `out.down` ([`super::sweep`]): the near infrared's
/// intervals swept up and down per stream, each stream one point of each
/// gas ([`GasPoints`]: the random overlap of [`beyond`] written as the
/// product it is), the continua and pairs with them, on [`beyond`]'s layer depths
/// and Planck fluxes and under the sweep's cloud screen; the scattering
/// part's net flux, which neither emits nor absorbs in the air, the
/// same at every level ([`beyond`]'s, clear under the cloud's layer and
/// screened above it) and counted upward; the intervals left out, the
/// ground's, clear. A grey ground of `emissivity` reflects the near
/// infrared's downward streams ([`sweep_streams`]) and sends `ε B` in the
/// intervals left out and in the scattering part: the part holds no
/// downward flux, so neither the light the air scatters back down nor the
/// cloud's is reflected there (a column hot enough to reach it, Wiki
/// study 86 § 5). Returns what leaves the top: [`beyond`]'s, to rounding
/// (the test `the_tail_at_every_level_is_beyond_s`).
pub(super) fn level_fluxes(
    column: &Column,
    emissivity: f64,
    ws: &mut Workspace,
    streams: &mut StreamWork,
    layers: &mut Vec<f64>,
    out: &mut LevelFluxes,
) -> f64 {
    let Edges {
        edges,
        first_bin,
        visible_from,
    } = &*EDGES;
    let (first_bin, visible_from) = (*first_bin, *visible_from);
    let summed = summed(column, ws);
    // The ground's own light where the column is clear: nothing comes
    // down there to reflect, so a grey ground sends `ε B`.
    let left_out = emissivity * left_out(column, summed, ws);
    let nir = summed.min(visible_from);
    let n = column.top();
    let mut top = left_out;
    if nir > 0 {
        let w = &SHORTWAVE.weights;
        let g = w.len();
        let parts = nir;
        let near = &edges[..=nir];
        let m = parts * g;
        layer_depths(column, near, first_bin, ws);
        // Each level's Planck flux per interval.
        ws.levels_planck.resize((n + 1) * (parts + 1), 0.0);
        for i in 0..=n {
            let at = &mut ws.levels_planck[i * (parts + 1)..(i + 1) * (parts + 1)];
            spectrum::planck_over(column.temperature[i], near, at);
        }
        for b in 0..parts {
            let points = &ws.points[b];
            let count: usize = points.iter().map(|p| p.count).product();
            ws.weight.resize(count, 0.0);
            layers.resize((n + 1) * count, 0.0);
            // Every combination of the gases' points (an odometer over
            // `at`, the last gas fastest), the layers' transmissions per
            // stream, the air above the top last.
            let mut at = [0usize; LINE_GAS_COUNT];
            for c in 0..count {
                let mut weight = 1.0;
                for (point, &p) in points.iter().zip(&at) {
                    weight *= point.points[p].0;
                }
                ws.weight[c] = weight;
                for j in 0..=n {
                    let mut depth = 0.0;
                    for ((point, &p), layer) in points.iter().zip(&at).zip(&ws.layers_lines) {
                        depth += point.depth(p, &layer[j * m + b * g..][..g], w);
                    }
                    layers[j * count + c] = (-(depth + ws.layers_smooth[j * parts + b])).exp();
                }
                if let Some(next) = (0..LINE_GAS_COUNT)
                    .rev()
                    .find(|&k| at[k] + 1 < points[k].count)
                {
                    at[next] += 1;
                    at[next + 1..].fill(0);
                }
            }
            let planck = &ws.levels_planck;
            top += sweep_streams(
                &Streams {
                    weight: &ws.weight,
                    layers: &layers[..n * count],
                    above: &layers[n * count..(n + 1) * count],
                    planck: &|i| planck[i * (parts + 1) + b],
                    cloud: column.cloud,
                    emissivity,
                },
                streams,
                out,
            );
        }
    }
    let (light, light_cloud) = visible(column, edges, visible_from, summed, ws);
    let light = emissivity * light;
    let screened = match (column.cloud, light_cloud) {
        (Some(cloud), Some(sent)) => light - cloud.weight * (light - sent),
        _ => light,
    };
    for (i, up) in out.up.iter_mut().enumerate() {
        let above_cloud = column.cloud.is_some_and(|c| i > c.layer);
        *up += left_out + if above_cloud { screened } else { light };
    }
    // In the cloud's own layer, the middle lies over the screen or under it.
    for (j, middle) in out.middle.iter_mut().enumerate() {
        let above_cloud = column
            .cloud
            .is_some_and(|c| j > c.layer || (j == c.layer && c.up <= 0.5));
        *middle += left_out + if above_cloud { screened } else { light };
    }
    top + screened
}

/// The near infrared between the ascending `edges` (from `first_bin` of
/// the shortwave table up; the last edge closes the last bin summed),
/// summed from the top down as [`super::radiate`] sums the longwave bins:
/// the clear column's radiation, W/m², what its cloud top sends out
/// (`above_c + seen_c B_c`, each linear in `ln p` across its layer), when
/// it has a cloud and the sum passed it, and the ground's light in it
/// that reaches space (none when the sum stops on an opaque column).
fn near_infrared(
    column: &Column,
    edges: &[f64],
    first_bin: usize,
    ws: &mut Workspace,
) -> (f64, Option<f64>, f64) {
    let parts = edges.len() - 1;
    if parts == 0 {
        return (0.0, None, 0.0);
    }
    layer_depths(column, edges, first_bin, ws);
    let w = &SHORTWAVE.weights;
    let g = w.len();
    let n = column.top();
    let m = parts * g;
    // Each bin's slant depth to space per point of each gas, and of the
    // smooth part; its transmission to space and its radiation.
    ws.depth.resize(m * LINE_GAS_COUNT, 0.0);
    for v in [&mut ws.smooth, &mut ws.seen, &mut ws.out] {
        v.resize(parts, 0.0);
    }
    let edges_len = edges.len();
    let Workspace {
        planck,
        planck_below,
        ground,
        seen,
        out,
        seen_above,
        out_above,
        layers_lines,
        layers_smooth,
        points,
        depth,
        smooth,
        ..
    } = ws;
    let (mut planck, mut planck_below) = (&mut planck[..edges_len], &mut planck_below[..edges_len]);
    // Adds layer `j`'s depths (`j = n`, the air above the top).
    let deepen = |depth: &mut [f64], smooth: &mut [f64], j: usize| {
        for b in 0..parts {
            for (gas, (point, layer)) in points[b].iter().zip(&*layers_lines).enumerate() {
                let at = (b * LINE_GAS_COUNT + gas) * g;
                for p in 0..point.count {
                    depth[at + p] += point.depth(p, &layer[j * m + b * g..][..g], w);
                }
            }
            smooth[b] += layers_smooth[j * parts + b];
        }
    };
    let through = |depth: &[f64], smooth: &[f64], b: usize| {
        let mut t = 1.0;
        for (gas, point) in points[b].iter().enumerate() {
            let at = (b * LINE_GAS_COUNT + gas) * g;
            t *= (0..point.count)
                .map(|p| point.points[p].0 * (-depth[at + p]).exp())
                .sum::<f64>();
        }
        t * (-smooth[b]).exp()
    };
    // The uniform air above the top.
    depth.fill(0.0);
    smooth.fill(0.0);
    deepen(depth, smooth, n);
    spectrum::planck_over(column.temperature[n], edges, planck);
    for b in 0..parts {
        seen[b] = through(depth, smooth, b);
        out[b] = planck[b] * (1.0 - seen[b]);
    }
    let mut cloud_top = None;
    for i in (0..n).rev() {
        let at_cloud = column.cloud.filter(|c| c.layer == i);
        if at_cloud.is_some() {
            out_above.clone_from(out);
            seen_above.clone_from(seen);
        }
        spectrum::planck_over(column.temperature[i], edges, planck_below);
        deepen(depth, smooth, i);
        let mut open = false;
        for b in 0..parts {
            let below = through(depth, smooth, b);
            out[b] += 0.5 * (planck[b] + planck_below[b]) * (seen[b] - below);
            seen[b] = below;
            open |= below > OPAQUE;
        }
        if let Some(cloud) = at_cloud {
            let mid = |below: f64, above: f64| below + cloud.up * (above - below);
            let sent = (0..parts)
                .map(|b| {
                    mid(out[b], out_above[b])
                        + mid(seen[b], seen_above[b]) * mid(planck_below[b], planck[b])
                })
                .sum();
            cloud_top = Some(sent);
        }
        std::mem::swap(&mut planck, &mut planck_below);
        if !open {
            return (out.iter().sum(), cloud_top, 0.0);
        }
    }
    // `ground` holds the ground's Planck flux on every edge (`sent`).
    let from_ground: f64 = (0..parts)
        .map(|b| column.ground_sent(ground[b], seen[b]))
        .sum();
    (
        out.iter().sum::<f64>() + from_ground,
        cloud_top,
        from_ground,
    )
}

/// The scattering part, the intervals `from..summed` of `edges` (the last
/// interval the rest past 0.2 µm): the ground's Planck flux (`ws.ground`)
/// through the Rayleigh depth of the whole column, and, under a cloud,
/// its top's (the Planck flux linear in `ln p` across its layer, as
/// [`super::radiate`] takes it) through the air above it, the share of
/// the surface pressure over the top.
fn visible(
    column: &Column,
    edges: &[f64],
    from: usize,
    summed: usize,
    ws: &mut Workspace,
) -> (f64, Option<f64>) {
    if summed <= from {
        return (0.0, None);
    }
    let surface = column.levels[0];
    let tau = rayleigh_depth_550(&surface, column.gravity_m_s2);
    let last = edges.len() - 1;
    // Interval `j` is the star's band `last − j − 1` (bluest first); the
    // rest past 0.2 µm takes band 0's.
    let through = |j: usize, mass: f64| {
        let scale = rayleigh_scale((last - j).saturating_sub(1));
        1.0 / (1.0 + 0.5 * DIFFUSIVITY * tau * scale * mass)
    };
    let clear = (from..summed)
        .map(|j| column.ground_sent(ws.ground[j], through(j, 1.0)))
        .sum();
    let cloudy = column.cloud.map(|cloud| {
        let i = cloud.layer;
        let p_top = column.levels[i].total() * (-cloud.up * column.span(i)).exp();
        let mass = p_top / surface.total();
        let (below, above) = (&mut ws.planck, &mut ws.planck_below);
        spectrum::planck_over(column.temperature[i], edges, below);
        spectrum::planck_over(column.temperature[i + 1], edges, above);
        (from..summed)
            .map(|j| (below[j] + cloud.up * (above[j] - below[j])) * through(j, mass))
            .sum()
    });
    (clear, cloudy)
}
