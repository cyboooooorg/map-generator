//! Fluvial erosion of the relief: the stream-power law with deposition,
//! solved by FastScape's implicit step on the drainage's routing.
//!
//! Reference: `docs/science/erosion.md`, "In the app".

use rayon::prelude::*;
use science::constants::MILLIMETRES_PER_METRE;
use science::surface::{
    DISCHARGE_EXPONENT, EARTH_RATE, RESPONSE_YEARS, SLOPE_EXPONENT, deposition, runoff_mm,
};

use super::breach::{breach, links};
use super::drainage::{Around, Depressions};
use super::{Drainage, discharge_scale, lakes};
use crate::grid::Grid;

/// Calibration: the time steps the duration [`RESPONSE_YEARS`] is cut
/// into. The implicit step is stable at any step for `n = 1` (Braun &
/// Willett 2013), but the routing, the lakes and the deposition are
/// redrawn only between steps. Fitted on the probe of #635 (oracle seeds
/// 1 to 16, `earth-like` at 60 km): 10 steps lowered the land by 63.7 m
/// against 68.8 m at 20, lakes on 2.4 % of the land against 2.3 %; the
/// user's choice (2026-12-14, #635). See
/// `docs/science/erosion.md#calibrations`.
pub(crate) const STEPS: usize = 10;

/// Calibration: the most passes that end the relief's overflowing
/// depressions before the erosion, and the filled ones after a step (a
/// numerical budget, not a physical value): each pass ends those the water
/// balance, or the step's sediment, finds open. On the erosion census
/// (oracle seeds 1 to 16, `earth-like` and `super-earth` at 15 km, 26
/// eroded worlds, world engine 59) every breach ended on its own, the last
/// pass that changed a height the 2nd to the 13th. See
/// `docs/science/erosion.md#calibrations`.
const BREACH_PASSES: usize = 16;

// The implicit step below is FastScape's linear form, exact for `n = 1`.
const _: () = assert!(SLOPE_EXPONENT == 1.0);

/// Source: FastScape's relative tolerance of the Gauss–Seidel iteration
/// on the sediment flux (`tol_rel`, the default of fastscapelib-fortran,
/// `FastScape_ctx.f90`): the iteration stops when the RMS
/// change of the heights is below this share of the largest height plus
/// [`ABSOLUTE_TOLERANCE`].
const RELATIVE_TOLERANCE: f64 = 1e-4;

/// Source: FastScape's absolute tolerance (`tol_abs`, m), as
/// [`RELATIVE_TOLERANCE`].
const ABSOLUTE_TOLERANCE: f64 = 1e-4;

/// Source: FastScape's cap on the Gauss–Seidel iterations
/// (`nGSStreamPowerLawMax`), as [`RELATIVE_TOLERANCE`].
const MAX_ITERATIONS: usize = 100;

/// Calibration: the weight of the new deposition against the last from
/// the second sweep on. With `G = 1.6`, past the proof of Yuan et al.
/// (2019), the sweeps oscillate with a period of 2 (#1351); relaxing by
/// `ω` maps an eigenvalue `μ` of the iteration to `1 - ω (1 - μ)`, so
/// `ω = 1/2` cancels a period-2 mode and `2/3` is the best if the fast
/// modes count too, without slow positive ones (Saad 2003, Example 4.1).
/// The spectrum is not known: measured on three oracle worlds against a
/// reference solved to 1/100 of the tolerance, 0.4 to 0.6 take about the
/// same sweeps, 4 to 6 times fewer than undamped, and 1/2 is never the
/// furthest off in RMS; 0.7 did worse (#1351, #1380). See `docs/science/erosion.md#calibrations`.
const UNDER_RELAXATION: f64 = 0.5;

/// Calibration: the erodibility `K` (m^(1 - 3m) s^m per year, with `Q`
/// in m³ s⁻¹) by cell size (m), fitted by [`fit`] so that the earth-like
/// reference world (the reference request 7's `earth-like`) erodes its
/// land at [`EARTH_RATE`] on average at the start, at each size; checked
/// by `crates/regression/tests/erosion_census.rs`. Slopes are gentler on
/// coarser cells, and no correction of `K` for 15 to 60 km cells was
/// found (study 84 § 4; the user's decision, 2026-12-14, #635). Refitted
/// with the rain's slower fall inland and the shallower hollows (world
/// engine 59, #1582). See `docs/science/erosion.md#calibrations`.
const ERODIBILITY: [(f64, f64); 3] = [(15e3, 1.019e-3), (60e3, 6.621e-4), (240e3, 4.733e-4)];

/// The erodibility of a grid of cells of `cell` m ([`ERODIBILITY`]):
/// linear in `ln K` against `ln cell` between the table's sizes, the end
/// value outside them. Calibration: no source gives `K` against the cell
/// size, so the form is a choice (the user's decision, 2026-12-15, #635;
/// `docs/science/erosion.md#calibrations`).
pub fn erodibility(cell: f64) -> f64 {
    let (first, last) = (ERODIBILITY[0], ERODIBILITY[ERODIBILITY.len() - 1]);
    if cell <= first.0 {
        return first.1;
    }
    ERODIBILITY
        .windows(2)
        .find(|w| cell <= w[1].0)
        .map_or(last.1, |w| {
            let t = (cell / w[0].0).ln() / (w[1].0 / w[0].0).ln();
            (w[0].1.ln() + t * (w[1].1 / w[0].1).ln()).exp()
        })
}

/// What the climate gives the erosion, per cell: the annual
/// precipitation and potential evaporation (mm per year of the body),
/// whether the cell is under perennial ice, and the year in seconds.
pub(crate) struct Water {
    pub precipitation_mm: Vec<f32>,
    pub pet_mm: Vec<f32>,
    pub ice: Vec<bool>,
    pub year_seconds: f64,
}

/// One step's routing: the drainage, which of its depressions hold their
/// water (a lake), each cell's discharge (m³ s⁻¹), the land cells,
/// receivers first, and each one's lower neighbours with their coefficient
/// `(Q w_k)^m / L_k` (m^(3m - 1) s^-m), none on a depression's floor and
/// under ice: the land cell at place `i` has `links[offsets[i]..offsets[i
/// + 1]]`, laid out in the order the implicit step reads them (#1359).
struct Routing<'g> {
    drainage: Drainage<'g>,
    sea: &'g [u8],
    holds: Vec<bool>,
    discharge: Vec<f64>,
    land: Vec<u32>,
    offsets: Vec<u32>,
    links: Vec<(u32, f64)>,
}

impl<'g> Routing<'g> {
    /// The routing of `height` (m above the sea level) on `grid`, `None`
    /// without sea.
    fn new(
        grid: &Grid,
        around: &'g Around,
        radius: f64,
        height: &[f64],
        sea: &'g [u8],
        water: &Water,
    ) -> Option<Routing<'g>> {
        let height: Vec<f32> = height.iter().map(|&h| h as f32).collect();
        let drainage = Drainage::with(around, &height, sea)?;
        let (lakes, through) = lakes(
            grid,
            &drainage,
            &height,
            &water.precipitation_mm,
            &water.pet_mm,
        );
        // Unlike the `hydrology.discharge` field, which zeroes the cells
        // without a climate year (the sea) for the map, the routing keeps
        // every cell's value and floors it at 0: `Q^m` with a fractional
        // `m` has no value below 0.
        let scale = discharge_scale(radius, water.year_seconds);
        let discharge: Vec<f64> = through.iter().map(|q| (q * scale).max(0.0)).collect();
        let land: Vec<u32> = drainage
            .order()
            .iter()
            .rev()
            .copied()
            .filter(|&k| sea[k as usize] == 0)
            .collect();
        let per_cell: Vec<Vec<(u32, f64)>> = land
            .par_iter()
            .map_init(Vec::new, |shares, &k| {
                let k = k as usize;
                if water.ice[k] || drainage.depression(k).is_some() {
                    return Vec::new();
                }
                drainage.shares(k, shares);
                // The shares come in the neighbours' order: one walk finds
                // each receiver's angle.
                let mut near = around.of(k);
                shares
                    .iter()
                    .map(|&(j, w)| {
                        let angle = near
                            .find(|&(i, _)| i == j)
                            .expect("a receiver is a neighbour");
                        let length = radius * angle.1;
                        (
                            j as u32,
                            (discharge[k] * w).powf(DISCHARGE_EXPONENT) / length,
                        )
                    })
                    .collect()
            })
            .collect();
        let mut offsets = Vec::with_capacity(land.len() + 1);
        offsets.push(0);
        let mut links = Vec::new();
        for cell in per_cell {
            links.extend(cell);
            offsets.push(links.len() as u32);
        }
        Some(Routing {
            holds: lakes.iter().map(Option::is_some).collect(),
            drainage,
            sea,
            discharge,
            land,
            offsets,
            links,
        })
    }

    /// The links of the land cell at place `i` of `land`.
    fn links(&self, i: usize) -> &[(u32, f64)] {
        &self.links[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}

/// The base level a receiver offers: the sea's surface (0 m) on the sea,
/// its height on land.
pub(super) fn base(height: &[f64], sea: &[u8], j: usize) -> f64 {
    if sea[j] != 0 { 0.0 } else { height[j] }
}

/// The area mean of the runoff over the land, m s⁻¹: the reference
/// runoff `p̄` of [`deposition`] (a definition, #635).
fn reference_runoff(grid: &Grid, sea: &[u8], water: &Water) -> f64 {
    let (mut runoff, mut area) = (0.0, 0.0);
    for k in (0..grid.cell_count()).filter(|&k| sea[k] == 0) {
        let p = f64::from(water.precipitation_mm[k]);
        let pet = f64::from(water.pet_mm[k]);
        runoff += runoff_mm(p, pet) * grid.area(k);
        area += grid.area(k);
    }
    runoff / area / MILLIMETRES_PER_METRE / water.year_seconds
}

/// The erodibility `K` at which the land of `height` erodes at
/// [`EARTH_RATE`] on average at the start: the rate over the area of the
/// land that erodes, over its area sum of `Σ_k (Q w_k)^m S_k` (`S_k` the
/// drop to receiver `k` over their distance). Perennial ice and
/// depression floors (a lake's or an overflowing one's) are left out:
/// they do not erode, and the rate is measured on eroding basins (the
/// user's decision, 2026-12-14, #635).
/// The fit of the erodibility table (`docs/science/erosion.md`,
/// "Calibrations"). `None` without sea, land or slope.
pub(crate) fn fit(
    grid: &Grid,
    radius: f64,
    height: &[f32],
    sea: &[u8],
    water: &Water,
) -> Option<f64> {
    if sea.iter().all(|&s| s == 0) {
        return None;
    }
    let height: Vec<f64> = height.iter().map(|&h| f64::from(h)).collect();
    let around = Around::new(grid);
    let routing = Routing::new(grid, &around, radius, &height, sea, water)?;
    let mut place = vec![usize::MAX; grid.cell_count()];
    for (i, &k) in routing.land.iter().enumerate() {
        place[k as usize] = i;
    }
    let land = (0..grid.cell_count()).filter(|&k| sea[k] == 0);
    let (mut sum, mut area) = (0.0, 0.0);
    // Only the cells that erode: ice and depression floors have no links, and
    // the rate it anchors on is measured on eroding basins.
    for k in land.filter(|&k| !routing.links(place[k]).is_empty()) {
        let slope: f64 = routing
            .links(place[k])
            .iter()
            .map(|&(j, c)| c * (height[k] - base(&height, sea, j as usize)).max(0.0))
            .sum();
        sum += grid.area(k) * slope;
        area += grid.area(k);
    }
    (sum > 0.0).then(|| EARTH_RATE * area / sum)
}

/// `height` (m above the sea level) after [`RESPONSE_YEARS`] of fluvial
/// erosion at erodibility `erodibility` (m^(1 - 3m) s^m per year), in
/// [`STEPS`] steps; `None` without sea. The sea's cells keep their
/// height.
///
/// Each step routes the water on the current relief ([`Drainage`],
/// [`lakes`]), then solves FastScape's implicit step (Braun & Willett
/// 2013; Yuan et al. 2019), receivers first: each land cell's new height
/// is `h = (h* + Σ F_k h_k) / (1 + Σ F_k)`, `F_k = K Δt (Q w_k)^m / L_k`,
/// `h*` its height raised by the deposition of what reaches it from
/// upstream ([`deposition`], at most that volume over its area); the sediment flux depends on the heights,
/// so the step repeats, the deposition under-relaxed by
/// [`UNDER_RELAXATION`] from the second sweep on, until the RMS change of the heights is below
/// [`RELATIVE_TOLERANCE`] of the largest plus [`ABSOLUTE_TOLERANCE`], at
/// most [`MAX_ITERATIONS`] times. Perennial ice receives the deposition
/// and is not eroded; a depression's floor is neither eroded nor raised
/// by the deposition. The sediment reaching a depression's floor fills it
/// in proportion to its depth, up to its spill level (FastScape; Wiki
/// study 90, #1415): an overflowing floor passes the rest on with its
/// water, as FastScape's lakes do; a floor that holds a lake has no
/// outlet, and the rest is lost (`docs/science/erosion.md`, "Where it
/// departs"), and it opens after the step that fills it ([`full`]).
pub(crate) fn erode(
    grid: &Grid,
    radius: f64,
    height: &[f32],
    sea: &[u8],
    water: &Water,
    erodibility: f64,
) -> Option<Vec<f32>> {
    let n = grid.cell_count();
    let area: Vec<f64> = (0..n).map(|k| grid.area(k) * radius * radius).collect();
    let runoff = reference_runoff(grid, sea, water);
    let dt = RESPONSE_YEARS / STEPS as f64;
    let mut h: Vec<f64> = height.iter().map(|&x| f64::from(x)).collect();
    let mut raised = vec![0.0; n];
    if sea.iter().all(|&s| s == 0) {
        return None;
    }
    let around = Around::new(grid);
    // The outlets of the relief's open lakes wear down before the
    // erosion's duration: each pass cuts those of the depressions that
    // overflow, and the water it sets running may make another overflow
    // (Wiki studies 92 and 104). No outlet wears down without erodibility.
    if erodibility > 0.0 {
        open(&around, &mut h, sea, |single, _| {
            let drainage = Drainage::with(&around, single, sea)?;
            let (held, _) = lakes(
                grid,
                &drainage,
                single,
                &water.precipitation_mm,
                &water.pet_mm,
            );
            let ending = held.iter().map(Option::is_none).collect();
            Some((drainage.into_depressions(), ending))
        })?;
    }
    for _ in 0..STEPS {
        let routing = Routing::new(grid, &around, radius, &h, sea, water)?;
        let (next, filled) = step(
            &routing,
            &area,
            &h,
            erodibility * dt,
            runoff,
            dt,
            &mut raised,
        );
        h = next;
        // A basin its sediment has filled overflows and opens, whatever its
        // lake evaporated (García-Castellanos 2006; Wiki study 116, § 11).
        if filled.contains(&true) {
            open(&around, &mut h, sea, |single, level| {
                let depressions = Depressions::under(&around, single, sea, level);
                let full = |floor: &Vec<usize>| full(floor, &routing.drainage, &filled);
                let ending = depressions.floors().iter().map(full).collect();
                Some((depressions, ending))
            })?;
        }
    }
    Some(h.iter().map(|&x| x as f32).collect())
}

/// Whether the depression `floor` of the relief a step leaves is one its
/// sediment filled: it holds cells of a depression of `before`, the
/// step's drainage, and all of these are `filled` ([`fill_lakes`]). Its
/// pit alone does not tell: a shore cell the step cut below the lake's
/// level is lower than the filled floor.
fn full(floor: &[usize], before: &Drainage, filled: &[bool]) -> bool {
    let mut parts = floor
        .iter()
        .filter_map(|&k| before.depression(k))
        .peekable();
    parts.peek().is_some() && parts.all(|d| filled[d])
}

/// Cuts the outlets of the depressions of `h` that `ending` finds in the
/// heights in single precision and their filled level, and marks, one flag
/// per floor, until a pass
/// changes nothing, at most [`BREACH_PASSES`] times. `None` when `ending`
/// gives none.
fn open(
    around: &Around,
    h: &mut [f64],
    sea: &[u8],
    ending: impl Fn(&[f32], &[f32]) -> Option<(Depressions, Vec<bool>)>,
) -> Option<()> {
    for _ in 0..BREACH_PASSES {
        let single: Vec<f32> = h.iter().map(|&x| x as f32).collect();
        let (level, from) = links(around, &single, sea);
        let (depressions, ending) = ending(&single, &level)?;
        if !breach(&from, &depressions, &ending, h, sea) {
            break;
        }
    }
    Some(())
}

/// One implicit step of `dt` years from `start`, `k_dt` the erodibility
/// times `dt`. The iteration starts from `raised`, the deposition the
/// previous step converged on (0 at the first), and leaves this step's
/// in it: a start for the fixed point, not a change of it. Under-relaxed,
/// the first step takes 4 to 6 sweeps and the others 2 or 3 on the
/// oracle's worlds (#635, #1380). Returns the heights and which
/// depressions the step's sediment filled ([`fill_lakes`]).
fn step(
    routing: &Routing,
    area: &[f64],
    start: &[f64],
    k_dt: f64,
    runoff: f64,
    dt: f64,
    raised: &mut Vec<f64>,
) -> (Vec<f64>, Vec<bool>) {
    let (n, sea) = (start.len(), routing.sea);
    let drainage = &routing.drainage;
    let level = drainage.level();
    // Each floor's free volume (m³) under its spill level: the floors are
    // neither eroded nor raised within the step, so `start` holds them.
    let room: Vec<f64> = drainage
        .floors()
        .iter()
        .map(|floor| {
            floor
                .iter()
                .map(|&k| (f64::from(level[k]) - start[k]).max(0.0) * area[k])
                .sum()
        })
        .collect();
    let mut held = vec![0.0; drainage.floors().len()];
    let (mut next, mut previous) = (start.to_vec(), start.to_vec());
    let mut sent = vec![[0.0]; n];
    for iteration in 0..MAX_ITERATIONS {
        previous.copy_from_slice(&next);
        next.copy_from_slice(start);
        for (i, &k) in routing.land.iter().enumerate() {
            let k = k as usize;
            let lifted = start[k] + raised[k];
            let (mut sum_f, mut sum_fh) = (0.0, 0.0);
            for &(j, c) in routing.links(i) {
                let f = k_dt * c;
                sum_f += f;
                sum_fh += f * base(&next, sea, j as usize);
            }
            next[k] = (lifted + sum_fh) / (1.0 + sum_f);
        }
        // The volume each cell sends on (m³ per year), carried down; a
        // floor that holds a lake keeps all of it, an overflowing one what
        // its free volume takes over the step, and passes the rest on.
        for (k, s) in sent.iter_mut().enumerate() {
            *s = [(start[k] - next[k]) * area[k] / dt];
        }
        held.fill(0.0);
        let flux = drainage.accumulate(&sent, |d, [s], _| {
            let (kept, share) = if routing.holds[d] {
                (s, 0.0)
            } else if s > 0.0 {
                let kept = s.min(room[d] / dt);
                (kept, 1.0 - kept / s)
            } else {
                (0.0, 1.0)
            };
            held[d] = kept;
            share
        });
        let last: &[f64] = raised;
        *raised = (0..n)
            .into_par_iter()
            .map(|k| {
                // A floor's sediment goes to its lake, or on with the water.
                if sea[k] != 0 || drainage.depression(k).is_some() {
                    return 0.0;
                }
                let incoming = flux[k][0] - sent[k][0];
                // Definition: a cell keeps no more than reaches it, the
                // incoming volume over its area (mass conservation); the
                // law alone diverges where the runoff, so `Q`, nears 0.
                let arrived = (incoming * dt / area[k]).max(0.0);
                let new = (deposition(incoming, routing.discharge[k], runoff) * dt).min(arrived);
                if iteration == 0 {
                    new
                } else {
                    UNDER_RELAXATION * new + (1.0 - UNDER_RELAXATION) * last[k]
                }
            })
            .collect();
        let largest = next.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        let squares: f64 = next
            .iter()
            .zip(&previous)
            .map(|(x, y)| (x - y).powi(2))
            .sum();
        let rms = (squares / n as f64).sqrt();
        if iteration > 0 && rms < RELATIVE_TOLERANCE * largest + ABSOLUTE_TOLERANCE {
            break;
        }
    }
    let filled = fill_lakes(drainage, &held, &room, dt, &mut next);
    (next, filled)
}

/// Raises the depressions' floors by the sediment `held` each keeps (m³
/// per year, over `dt` years): each cell in proportion to its depth under
/// the filled level, up to the floor's free volume `room` (m³), the
/// filled level (FastScape). Returns whether each depression is full.
fn fill_lakes(
    drainage: &Drainage,
    held: &[f64],
    room: &[f64],
    dt: f64,
    height: &mut [f64],
) -> Vec<bool> {
    let level = drainage.level();
    for (d, floor) in drainage.floors().iter().enumerate() {
        if held[d] <= 0.0 || room[d] <= 0.0 {
            continue;
        }
        let depth = |k: usize, h: &[f64]| (f64::from(level[k]) - h[k]).max(0.0);
        let share = (held[d] * dt / room[d]).min(1.0);
        for &k in floor {
            let deeper = share * depth(k, height);
            height[k] += deeper;
        }
    }
    // `step`'s own bound of what an overflowing floor keeps: the share
    // above can round under 1.
    held.iter()
        .zip(room)
        .map(|(&held, room)| held > 0.0 && held >= room / dt)
        .collect()
}

#[cfg(test)]
#[path = "erosion_tests.rs"]
mod tests;
