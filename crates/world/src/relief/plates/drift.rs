//! The plates at a date other than the present: each plate turned from
//! where it lies today by its own rotations, stage after stage. Ported
//! from `legacy-final:crates/mapgen/src/plates.rs` (`stage_omega`,
//! `omega_at`, `Plates::at_epoch`, `epoch_cells`), with each stage's
//! speeds read on that stage's own boundaries (#314, Wiki study 109).
//!
//! **Stages.** Every [`STAGE`] a plate gets a new Euler pole and speed,
//! drawn from the pass seed, the plate and the stage alone; its rotation
//! vector moves linearly from one stage to the next, and the present is
//! stage 0. The rotations are composed in steps of [`STEP`].
//!
//! **Cells.** A cell at the date belongs to the plates whose crust has
//! come to lie there: continental crust overrides oceanic crust (which
//! dives under it), then the lower plate index wins. Ocean floor that
//! went under another plate on the way is gone for good ([`consumed`],
//! #1586). Where no plate lies, the plates have parted or the floor is
//! gone: new oceanic crust, which joins the nearest plate and has the
//! age of its making at a ridge ([`new_floor_age`]). The boundaries are then
//! read on a smoothed map ([`BOUNDARY_SMOOTHING`], #1593): the crust
//! keeps its place.

use super::{Drawn, PlateMap, cross, dot, pulled, random_direction, rms_factors, scale, unit};
use crate::grid::Grid;
use rayon::prelude::*;
use science::constants::{DAY, JULIAN_YEAR_DAYS};
use science::relief::plates::PLATE_RMS_SPEED;
use science::units::Metre;
use std::collections::VecDeque;
use timeline::Seed;

/// Calibration: how long a plate keeps a rotation, 75 Myr, against the
/// rotations of Müller et al.'s (2019, doi:10.1029/2018TC005462) plate
/// model: the correlation of a plate's rotation vector with itself a
/// lag later, pooled over eight large plates, falls to a half and to a
/// quarter at the lags a stage of 47, 73, 75, 85 or 85 Myr gives,
/// depending on the span read; 75 is their median. Searched and not
/// found: a published duration of steady plate motion (Wiki study 109,
/// section 3; `docs/science/plate-tectonics.md`, "Where it departs from
/// the science").
pub(crate) const STAGE_MYR: f64 = 75.0;

/// Source: how far from the present the drifted continents still read as
/// a reconstruction, 300 Myr: half (the choice made here, from scattered
/// continents to gathered ones) of the supercontinent cycle, for which
/// Mitchell et al. (2021, doi:10.1038/s43017-021-00160-0) find "a
/// statistical basis for such a ~600 Myr duration". The drift goes on
/// past it, with a note (`docs/science/plate-tectonics.md`).
pub const DRIFT_REACH_MYR: f64 = 300.0;

/// Calibration: length a date's plate map is smoothed over before its
/// boundaries are read, 375 km: the smallest tried that makes the high
/// ground of a date independent of the cell size. On an Earth fixture
/// 75 Myr ahead (seeds 1 to 4, the plateau's threshold then at
/// 6.6 cm/yr), land above 2 km is 28.7, 32.2, 37.5 and
/// 41.5 % of the land on cells of 240, 120, 60 and 30 km without it
/// (the turned plates' ragged edges lengthen as the cells shrink) and
/// 29.0, 29.6, 31.0 and 29.3 % with it; 168 km does not do it. No
/// published value applies: the length answers the ragged edges this
/// drift leaves, not a property of plates, and none was searched for
/// (Wiki study 114, section 11;
/// `docs/science/plate-tectonics.md`, "Where it departs from the
/// science").
pub(crate) const BOUNDARY_SMOOTHING: Metre = Metre(375e3);

/// Definition: step the rotations are composed in, 1 Myr, the legacy's
/// (`legacy-final:crates/mapgen/src/plates.rs:69`): a discretisation.
pub(crate) const STEP_MYR: f64 = 1.0;

/// Definition: seconds in a million Julian years, a unit conversion.
const SECONDS_PER_MYR: f64 = 1e6 * JULIAN_YEAR_DAYS * DAY.0;

/// The plates of a body at a date, before its crust is known.
pub(crate) struct Drift {
    /// Plate of each cell at the date.
    plate: Vec<u16>,
    /// Rotation of each plate at the date, as [`PlateMap`]'s.
    motion: Vec<[f64; 3]>,
    /// Where the crust of each cell lies at the present, a unit vector;
    /// `None` for the new crust of a gap.
    pub origin: Vec<Option<[f64; 3]>>,
    /// The age in Myr of the new crust of a gap ([`new_floor_age`]); `None`
    /// for the crust the plates carried.
    pub age: Vec<Option<f32>>,
}

impl Drift {
    /// The plates of a body of radius `radius` drawn from its pass seed
    /// `seed`, as they lie on `grid` `offset_myr` from the present
    /// (negative in the past). `continental` tells the crust of each
    /// cell of `grid` at the present, `crust` that of each cell of
    /// [`super::speed_grid`], where the plates grow and every stage's
    /// speeds are read.
    ///
    /// # Panics
    ///
    /// As [`PlateMap::draw`].
    pub(crate) fn draw(
        grid: &Grid,
        seed: Seed,
        radius: Metre,
        offset_myr: f64,
        continental: &[bool],
        crust: &[bool],
    ) -> Drift {
        assert_eq!(continental.len(), grid.cell_count(), "one flag per cell");
        let coarse = super::speed_grid();
        assert_eq!(crust.len(), coarse.cell_count(), "one flag per cell");
        let drawn = Drawn::new(seed, crust);
        let count = drawn.poles.len();
        // Radians per Myr for one m/s of a plate's `motion`.
        let turn = SECONDS_PER_MYR / radius.0;
        // The plates on the speed grid, for the stages and the smoothing.
        let there = drawn.grown.clone();
        let stages = stages(&drawn, &there, crust, turn, offset_myr);
        let turned = rotations(&stages, turn, offset_myr);
        let here = drawn.plates_of(grid, continental);
        // Ocean floor that went under another plate on the way is gone:
        // its plate no longer claims the place it would lie at.
        let way = consumed(&coarse, &there, crust, &stages, turn, offset_myr);
        let (plate, origin) = cells(grid, &turned, |o| {
            let k = grid.index_of(o);
            if !continental[k] && way.lost[coarse.index_of(o)] != NEVER {
                return (u16::MAX, false);
            }
            (here[k], continental[k])
        });
        // The plate holding crust at a place of the present, the floor
        // lost by step `s` left out: what `cells` read above, step by step.
        let holds = |o: [f64; 3], s: u32| {
            let k = grid.index_of(o);
            (continental[k] || way.lost[coarse.index_of(o)] > s).then_some(here[k])
        };
        let age = new_floor_age(
            grid,
            &caps(&coarse, &there, count),
            holds,
            &way.states,
            &turned,
            &plate,
            &origin,
            offset_myr,
        );
        // The boundaries are read on a smoothed map, the crust keeps its
        // own place (`origin`). The present's map is the drawn one,
        // boundary for boundary.
        let plate = if offset_myr == 0.0 {
            plate
        } else {
            let (sample, _) = cells(&coarse, &turned, |o| {
                let k = coarse.index_of(o);
                if way.lost[k] != NEVER {
                    return (u16::MAX, false);
                }
                (there[k], crust[k])
            });
            let reach = BOUNDARY_SMOOTHING.0 / radius.0;
            majority(grid, &coarse, &sample, count, reach)
        };
        let motion = (0..count)
            .map(|i| rotation_at(&stages, i, offset_myr))
            .collect();
        Drift {
            plate,
            motion,
            origin,
            age,
        }
    }

    /// The plate map, `continental` telling the crust of each cell at
    /// the date.
    ///
    /// # Panics
    ///
    /// Panics when `continental` does not hold one flag per cell.
    pub(crate) fn into_map(self, continental: Vec<bool>) -> PlateMap {
        assert_eq!(continental.len(), self.plate.len(), "one flag per cell");
        PlateMap {
            plate: self.plate,
            continental,
            motion: self.motion,
        }
    }
}

impl Drawn {
    /// The pole and the RMS speed before slab pull of each plate at
    /// stage `stage` (other than 0, the present), drawn from the seed,
    /// the plate and the stage alone.
    fn stage(&self, stage: i64) -> (Vec<[f64; 3]>, Vec<f64>) {
        let (slow, fast) = PLATE_RMS_SPEED;
        (0..self.poles.len())
            .map(|i| {
                let at =
                    |what: &str| unit(self.seed.derive(&format!("stage/{stage}/{what}/{i}")).get());
                (
                    random_direction(at("pole/u"), at("pole/v")),
                    slow.0 + (fast.0 - slow.0) * at("speed"),
                )
            })
            .unzip()
    }
}

/// Rotation of each plate at each stage from the present to `offset_myr`
/// and the stage past it, outward: `[0]` the present's, `[i]` that of
/// stage `i` on `offset_myr`'s side. Each stage's speeds follow slab pull
/// on its own boundaries, on the speed grid (`crust` its crust at the
/// present; `turn` radians per Myr for one m/s of `motion`).
fn stages(
    drawn: &Drawn,
    present: &[u16],
    crust: &[bool],
    turn: f64,
    offset_myr: f64,
) -> Vec<Vec<[f64; 3]>> {
    let coarse = super::speed_grid();
    let sign = if offset_myr < 0.0 { -1.0 } else { 1.0 };
    let last = (offset_myr.abs() / STAGE_MYR).ceil() as i64;
    let mut stages = vec![pulled(&coarse, present, crust, &drawn.poles, &drawn.speeds)];
    for stage in 1..=last {
        let (poles, speeds) = drawn.stage(sign as i64 * stage);
        // The stage's own map needs its rotation, so its speeds: the
        // drawn ones, over the plates' present geometry, until its
        // boundaries are known (the legacy's order).
        let geometry = rms_factors(&coarse, present, &poles);
        stages.push(
            (0..poles.len())
                .map(|i| scale(poles[i], speeds[i] / geometry[i]))
                .collect(),
        );
        let t = sign * stage as f64 * STAGE_MYR;
        let turned = rotations(&stages, turn, t);
        let (plate, origin) = cells(&coarse, &turned, |o| {
            let k = coarse.index_of(o);
            (present[k], crust[k])
        });
        let crust_then: Vec<bool> = origin
            .iter()
            .map(|o| o.is_some_and(|o| crust[coarse.index_of(o)]))
            .collect();
        stages[stage as usize] = pulled(&coarse, &plate, &crust_then, &poles, &speeds);
    }
    stages
}

/// Rotation of plate `plate` at `t` Myr from the present, as
/// [`PlateMap`]'s `motion`: linear between `stages[i]`, the plates'
/// rotations `i` stages from the present on `t`'s side, held past the
/// last one.
fn rotation_at(stages: &[Vec<[f64; 3]>], plate: usize, t: f64) -> [f64; 3] {
    let u = t.abs() / STAGE_MYR;
    let i = (u.floor() as usize).min(stages.len() - 1);
    let (a, b) = (
        stages[i][plate],
        stages[(i + 1).min(stages.len() - 1)][plate],
    );
    let f = u - i as f64;
    [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * f)
}

type Matrix = [[f64; 3]; 3];

/// Definition: the rotation by no angle, the identity matrix.
const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Per plate, the rotation carrying it from where it lies today to
/// where it lies `t` Myr from the present: its rotation vector
/// ([`rotation_at`] times `turn`, radians per Myr) composed in steps of
/// [`STEP_MYR`] at most, each at its midpoint.
fn rotations(stages: &[Vec<[f64; 3]>], turn: f64, t: f64) -> Vec<Matrix> {
    let steps = (t.abs() / STEP_MYR).ceil().max(1.0) as usize;
    let dt = t / steps as f64;
    (0..stages[0].len())
        .map(|plate| {
            (0..steps).fold(IDENTITY, |r, i| {
                let omega = rotation_at(stages, plate, (i as f64 + 0.5) * dt);
                multiply(&rotation(scale(omega, turn * dt)), &r)
            })
        })
        .collect()
}

/// Definition: the step of a floor that never went under a plate, past
/// every step of a drift.
const NEVER: u32 = u32::MAX;

/// What the way from the present to a date did to the ocean floor.
struct Consumed {
    /// Per cell of the speed grid, the step ([`STEP_MYR`] each, counted
    /// from the present) at which its ocean floor went under another
    /// plate; [`NEVER`] for the floor still there and for continental
    /// crust.
    lost: Vec<u32>,
    /// The plates' rotations after each step, `[0]` the present's, up to
    /// the last step before the date.
    states: Vec<Vec<Matrix>>,
}

/// The ocean floor of the speed grid `coarse` that has gone under
/// another plate between the present and `offset_myr`: `present` the
/// plate of each cell at the present, `crust` whether its crust is
/// continental. Every [`STEP_MYR`] on the way, where two plates claim
/// the same place, the one [`cells`] would hide there loses its floor
/// for good; continental crust is never lost. Without it a floor hidden at
/// one date showed again at the next, and half of the present's ocean
/// floor outlived a billion years (study 118, sections 3 and 8).
fn consumed(
    coarse: &Grid,
    present: &[u16],
    crust: &[bool],
    stages: &[Vec<[f64; 3]>],
    turn: f64,
    offset_myr: f64,
) -> Consumed {
    let n = coarse.cell_count();
    let mut lost = vec![NEVER; n];
    let dt = STEP_MYR.copysign(offset_myr);
    let steps = (offset_myr.abs() / STEP_MYR).ceil() as usize;
    let caps = caps(coarse, present, stages[0].len());
    let mut states = vec![vec![IDENTITY; stages[0].len()]];
    // The ocean floor still there, in the order of the cells.
    let mut floor: Vec<usize> = (0..n).filter(|&o| !crust[o]).collect();
    // The date itself is left to `cells`, which hides the loser there.
    for i in 0..steps.saturating_sub(1) {
        let mut turned = states[i].clone();
        for (plate, r) in turned.iter_mut().enumerate() {
            let omega = rotation_at(stages, plate, (i as f64 + 0.5) * dt);
            *r = multiply(&rotation(scale(omega, turn * dt)), r);
        }
        // Where each plate's cap lies now: `turned` carries a unit
        // vector of the present to its place at this step.
        let now: Vec<([f64; 3], f64)> = caps
            .iter()
            .zip(&turned)
            .map(|(&(centre, reach), r)| (r.map(|row| dot(row, centre)), reach))
            .collect();
        // Read on the floor still there before this step, so the order
        // of the cells, and the thread count, do not matter.
        let under: Vec<usize> = floor
            .par_iter()
            .copied()
            .filter(|&o| under(coarse, present, crust, &lost, &turned, &now, o))
            .collect();
        for &o in &under {
            lost[o] = (i + 1) as u32;
        }
        floor.retain(|&o| lost[o] == NEVER);
        states.push(turned);
    }
    Consumed { lost, states }
}

#[cfg(test)]
impl Consumed {
    /// Whether the floor of each cell was lost on the way.
    fn gone(&self) -> Vec<bool> {
        self.lost.iter().map(|&s| s != NEVER).collect()
    }
}

/// Definition: the points of the ring [`new_floor_age`] looks for another
/// plate's crust on, one every 45°. A discretisation of the circle, not a
/// physical value.
const RING: usize = 8;

/// Definition: the steps [`new_floor_age`] strides back at a time before it
/// looks at each step of the stride it stopped in. A truncation of the
/// search, which can miss crust that lay near a point for fewer steps;
/// not a physical value.
const STRIDE: usize = 4;

/// The age in Myr of the new crust of each cell of `grid` at
/// `offset_myr`, `None` where a plate carried its crust (`origin`).
///
/// New crust is made at a ridge, half way between two plates' crust, and
/// rides its plate from then on: `plate`, the plate of the nearest
/// carried crust. Carried back with that plate, a point was made when the
/// crust of another plate lay as near as its own plate's does at the
/// date, or when crust lay on the point itself: between the latest step
/// at which one of [`RING`] points around it, that far away, or its own
/// place, was under a plate, and the step after. `holds` gives the plate
/// that holds crust at a place of the present, the floor lost by a step
/// left out, as [`cells`] reads it; `caps` are the plates' caps at the
/// present, `states` their rotations at each step ([`consumed`]) and
/// `turned` those at the date (study 118, sections 4 and 10).
#[allow(clippy::too_many_arguments)]
fn new_floor_age(
    grid: &Grid,
    caps: &[([f64; 3], f64)],
    holds: impl Fn([f64; 3], u32) -> Option<u16> + Sync,
    states: &[Vec<Matrix>],
    turned: &[Matrix],
    plate: &[u16],
    origin: &[Option<[f64; 3]>],
    offset_myr: f64,
) -> Vec<Option<f32>> {
    let n = grid.cell_count();
    if origin.iter().all(Option::is_some) {
        return vec![None; n];
    }
    // The carried cell each cell of a gap is nearest to, breadth first as
    // its plate in `cells`.
    let mut source = vec![usize::MAX; n];
    let mut queue: VecDeque<usize> = (0..n).filter(|&c| origin[c].is_some()).collect();
    for &c in &queue {
        source[c] = c;
    }
    while let Some(c) = queue.pop_front() {
        for j in grid.neighbours(c) {
            if source[j] == usize::MAX {
                source[j] = source[c];
                queue.push_back(j);
            }
        }
    }
    let cell = (4.0 * std::f64::consts::PI / n as f64).sqrt();
    let last = states.len();
    let state = |s: usize| if s == last { turned } else { &states[s] };
    // Where each plate's cap lies at each step.
    let lids: Vec<Vec<[f64; 3]>> = (0..=last)
        .map(|s| {
            state(s)
                .iter()
                .zip(caps)
                .map(|(r, &(centre, _))| r.map(|row| dot(row, centre)))
                .collect()
        })
        .collect();
    let angles: Vec<f64> = caps.iter().map(|&(_, cos)| cos.acos()).collect();
    // Whether plate `j` holds crust at the place `x` at step `s`.
    let covered = |x: [f64; 3], s: usize, j: usize| {
        if dot(x, lids[s][j]) < caps[j].1 {
            return false;
        }
        holds(back(&state(s)[j], x), s as u32) == Some(j as u16)
    };
    (0..n)
        .into_par_iter()
        .map(|c| {
            if origin[c].is_some() || source[c] == usize::MAX {
                return None;
            }
            let k = usize::from(plate[c]);
            let p = grid.point(c);
            // The walk counts cells, not kilometres: slide along the
            // carried crust to the cell that is nearest on the sphere.
            let mut near = (dot(p, grid.point(source[c])), source[c]);
            while let Some(nearer) = grid
                .neighbours(near.1)
                .filter(|&j| origin[j].is_some())
                .map(|j| (dot(p, grid.point(j)), j))
                .find(|&(d, _)| d > near.0)
            {
                near = nearer;
            }
            // The carried cell reaches half a cell nearer than its centre.
            let reach = near.0.clamp(-1.0, 1.0).acos();
            let reach = (reach - cell / 2.0).max(0.0);
            // The point and its ring, where they lie on the plate at the
            // present.
            let axis = if p[0].abs() < p[1].abs() {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let u = cross(p, axis);
            let u = scale(u, 1.0 / dot(u, u).sqrt());
            let v = cross(p, u);
            let (sin, cos) = reach.sin_cos();
            let centre = back(&turned[k], p);
            let ring: [[f64; 3]; RING] = std::array::from_fn(|i| {
                let (s, c) = (i as f64 * std::f64::consts::TAU / RING as f64).sin_cos();
                back(
                    &turned[k],
                    [0, 1, 2].map(|a| cos * p[a] + sin * (c * u[a] + s * v[a])),
                )
            });
            // A plate whose cap, widened by the ring's radius, does not
            // hold the point holds none of the ring either.
            let wide: Vec<f64> = angles
                .iter()
                .map(|a| (a + reach).min(std::f64::consts::PI).cos())
                .collect();
            let made = |s: usize| {
                let at = |x: [f64; 3]| state(s)[k].map(|row| dot(row, x));
                let here = at(centre);
                (0..wide.len())
                    .filter(|&j| dot(here, lids[s][j]) >= wide[j])
                    .any(|j| {
                        covered(here, s, j)
                            || (j != k && ring.iter().any(|&x| covered(at(x), s, j)))
                    })
            };
            // Every place holds crust at the present, step 0.
            let mut s = last;
            let step = loop {
                let next = s.saturating_sub(STRIDE);
                if next == 0 || made(next) {
                    break (next + 1..s).rev().find(|&m| made(m)).unwrap_or(next);
                }
                s = next;
            };
            // Made between that step and the next: half way.
            let made_at = ((step as f64 + 0.5) * STEP_MYR).min(offset_myr.abs());
            Some((offset_myr.abs() - made_at) as f32)
        })
        .collect()
}

/// Per plate, a cap that holds all its cells of `present`: its centre, a
/// unit vector, and the cosine of its angular radius (the whole sphere,
/// cosine −1, for a plate with no cell or cells all around).
fn caps(coarse: &Grid, present: &[u16], count: usize) -> Vec<([f64; 3], f64)> {
    let mut sums = vec![[0.0; 3]; count];
    for (c, &k) in present.iter().enumerate() {
        let p = coarse.point(c);
        sums[usize::from(k)] = [0, 1, 2].map(|i| sums[usize::from(k)][i] + p[i]);
    }
    let centres: Vec<[f64; 3]> = sums
        .iter()
        .map(|&v| {
            let length = dot(v, v).sqrt();
            if length > 0.0 {
                scale(v, 1.0 / length)
            } else {
                v
            }
        })
        .collect();
    let mut reach = vec![1.0_f64; count];
    for (c, &k) in present.iter().enumerate() {
        let k = usize::from(k);
        reach[k] = reach[k].min(dot(coarse.point(c), centres[k]));
    }
    // A cell's centre stands for its whole cell: widen by a cell.
    let cell = (4.0 * std::f64::consts::PI / coarse.cell_count() as f64).sqrt();
    centres
        .into_iter()
        .zip(reach)
        .map(|(centre, cos)| {
            let angle = cos.clamp(-1.0, 1.0).acos() + cell;
            let cos = if dot(centre, centre) > 0.0 && angle < std::f64::consts::PI {
                angle.cos()
            } else {
                -1.0
            };
            (centre, cos)
        })
        .collect()
}

/// Whether the ocean floor of the present cell `o` lies under another
/// plate, the plates turned by `turned` and their caps lying at `caps`:
/// whether [`cells`] would keep another claim on its place, continental
/// crust first, then the lower plate index.
fn under(
    coarse: &Grid,
    present: &[u16],
    crust: &[bool],
    lost: &[u32],
    turned: &[Matrix],
    caps: &[([f64; 3], f64)],
    o: usize,
) -> bool {
    let own = usize::from(present[o]);
    let p = turned[own].map(|row| dot(row, coarse.point(o)));
    turned.iter().enumerate().any(|(k, r)| {
        if k == own || dot(p, caps[k].0) < caps[k].1 {
            return false;
        }
        let other = coarse.index_of(back(r, p));
        usize::from(present[other]) == k && lost[other] == NEVER && (crust[other] || k < own)
    })
}

/// The rotation by the vector `v`: about its direction, by its length
/// in radians (Rodrigues' formula).
fn rotation(v: [f64; 3]) -> Matrix {
    let angle = dot(v, v).sqrt();
    if angle == 0.0 {
        return IDENTITY;
    }
    let axis = scale(v, 1.0 / angle);
    let (s, c) = angle.sin_cos();
    // R p = c p + s (axis × p) + (1 − c) (axis · p) axis, column by column.
    let columns = IDENTITY.map(|e| {
        let turned = cross(axis, e);
        let along = dot(axis, e) * (1.0 - c);
        [0, 1, 2].map(|i| c * e[i] + s * turned[i] + along * axis[i])
    });
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| columns[j][i]))
}

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// The plate of each cell of `grid` on a smoothed map: the one, of
/// `count`, holding most of the area of the cells of `coarse` (their
/// plates in `sample`) whose centre lies within `reach` radians of the
/// cell's own; the lower index on a tie. The cell of `coarse` under the
/// cell's centre always counts.
fn majority(grid: &Grid, coarse: &Grid, sample: &[u16], count: usize, reach: f64) -> Vec<u16> {
    let points: Vec<[f64; 3]> = (0..coarse.cell_count()).map(|k| coarse.point(k)).collect();
    let cos = reach.cos();
    (0..grid.cell_count())
        .into_par_iter()
        .map_init(
            // Per thread: the cell each coarse cell was last counted for
            // (plus one), and the window being walked.
            || (vec![0_usize; points.len()], Vec::new()),
            |(seen, window), c| {
                let p = grid.point(c);
                let start = coarse.index_of(p);
                let mut area = vec![0.0_f64; count];
                window.clear();
                window.push(start);
                seen[start] = c + 1;
                while let Some(k) = window.pop() {
                    area[usize::from(sample[k])] += coarse.area(k);
                    for j in coarse.neighbours(k) {
                        if seen[j] != c + 1 && dot(p, points[j]) >= cos {
                            seen[j] = c + 1;
                            window.push(j);
                        }
                    }
                }
                // A sum over a set walked in a fixed order: the same
                // bytes on any number of threads.
                let mut best = 0;
                for i in 1..count {
                    if area[i] > area[best] {
                        best = i;
                    }
                }
                best as u16
            },
        )
        .collect()
}

/// `m` transposed applied to `p`: for a rotation, its inverse.
fn back(m: &Matrix, p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2])
}

/// The plate of each cell of `grid` once every plate has turned by its
/// rotation of `turned`, and where the cell's crust lies at the present
/// (`None` in a gap). `present` gives the plate and whether the crust is
/// continental at a unit vector of the present map.
fn cells(
    grid: &Grid,
    turned: &[Matrix],
    present: impl Fn([f64; 3]) -> (u16, bool),
) -> (Vec<u16>, Vec<Option<[f64; 3]>>) {
    let n = grid.cell_count();
    let mut plate = vec![u16::MAX; n];
    let mut origin = vec![None; n];
    let mut queue = VecDeque::new();
    for c in 0..n {
        let p = grid.point(c);
        let mut best: Option<(u16, bool, [f64; 3])> = None;
        for (k, r) in turned.iter().enumerate() {
            let o = back(r, p);
            let (owner, continental) = present(o);
            if usize::from(owner) == k && best.is_none_or(|(_, b, _)| continental && !b) {
                best = Some((owner, continental, o));
            }
        }
        if let Some((k, _, o)) = best {
            plate[c] = k;
            origin[c] = Some(o);
            queue.push_back(c);
        }
    }
    // New crust in the gaps: each cell joins the nearest covered cell's
    // plate, breadth first.
    while let Some(c) = queue.pop_front() {
        for j in grid.neighbours(c) {
            if plate[j] == u16::MAX {
                plate[j] = plate[c];
                queue.push_back(j);
            }
        }
    }
    (plate, origin)
}

#[cfg(test)]
#[path = "drift_tests.rs"]
mod tests;
