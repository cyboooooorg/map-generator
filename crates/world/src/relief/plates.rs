//! Tectonic plates on the grid: where the plates lie, how they turn, and
//! the relief their boundaries raise and sink. Ported from
//! `legacy-final:crates/mapgen/src/plates.rs` for the present only (no
//! drift).
//!
//! **Plates grown over the crust.** Each plate grows from its centre
//! over the speed grid by the cheapest path, a step over oceanic crust
//! costing more than one over continental crust and a step across a
//! coast more still ([`PLATE_OCEAN_COST`], [`PLATE_COAST_COST`]): a
//! plate takes a continent whole before the ocean round it, and two
//! plates tend to meet at a coast or in an ocean, as Earth's do. A
//! centre's weight is a head start, so plates have varied sizes. A world
//! cell reads its plate from the speed grid, whatever its own size.
//!
//! **Motion.** Each plate turns about an Euler pole of its own; its RMS
//! surface speed rises with the share of its edge where it sinks (slab
//! pull, [`science::relief::plates::slab_pull_speed`]).
//!
//! **Boundaries.** A cell next to another plate is on a boundary; what
//! kind of boundary follows from how the two plates move across it and
//! the crust on each side. The relief of each kind is a layer cake over
//! the boundaries' strengths, each layer a function of a distance field
//! ([`crate::stats::distance_to`]), so it fades continuously where one
//! boundary meets another instead of jumping on the line halfway between
//! them (see [`PlateMap::relief`]).

use crate::grid::Grid;
use crate::stats::{cell_points, distance_to_from};
use rayon::prelude::*;
use science::constants::CENTIMETRE_PER_YEAR;
use science::relief::plates::{
    Boundary, PLATE_COUNT, PLATE_RMS_SPEED, RELIEF_LEVELS, RELIEF_SPEED, arc_weight,
    boundary_height, orogen_elevation, orogeny_weight, relief_level, relief_reach, relief_strength,
    slab_pull_speed,
};
use science::relief::spectrum::relief_scale;
use science::units::{Metre, MetrePerSecond, MetrePerSecondSquared, Radian};
use timeline::Seed;

/// Calibration: largest weight of a plate centre, 0.35 rad: a plate of
/// weight `w` starts its growth `w` of path over continental crust
/// ahead of an unweighted one ([`grown`]), so plates come in varied
/// sizes. The legacy's, where it was the weight of a power diagram
/// (`legacy-final:crates/mapgen/src/plates.rs:49`), to fit on Sornette &
/// Pisarenko's 0.25 exponent ([`science::relief::plates::PLATE_SIZE_EXPONENT`]) and PB2002's areas,
/// not yet fitted; searched and not found: a
/// source for the spread device itself (relief study, calibration 11,
/// `docs/superpowers/studies/2026-11-22-relief/plates.md#plate-count-and-sizes`).
pub(crate) const PLATE_WEIGHT: Radian = Radian(0.35);

/// Calibration: cost of a step of a plate's growth over oceanic crust,
/// in steps over continental crust, 2. Fitted with
/// [`PLATE_COAST_COST`] on the two lengths of Earth's boundaries the
/// engine's own draw missed: 23 003 km of continental convergent
/// boundary and about 15 400 km of Andean margin
/// ([`science::relief::plates::CONTINENTAL_CONVERGENT_LENGTH`],
/// [`science::relief::plates::andean_margin_length`]), on the
/// generator's own Earths at the present, seeds 1 to 8 (Wiki study 129,
/// section 5; the heavy test
/// `the_plates_keep_earths_collisions_and_andean_margins`). Searched and
/// not found: a published rule or statistic of where a plate boundary
/// lies relative to a coast (study 129, section 2;
/// `docs/science/plate-tectonics.md`, "Calibration: plates grown over
/// the crust").
pub(crate) const PLATE_OCEAN_COST: f64 = 2.0;

/// Calibration: cost of a step of a plate's growth across a coast,
/// 0.1 rad of path over continental crust more. Fitted with
/// [`PLATE_OCEAN_COST`], which see.
pub(crate) const PLATE_COAST_COST: Radian = Radian(0.1);

/// Definition: half-width, in grid cells, of the window the direction
/// across a boundary is taken over: one neighbour gives only one of 8
/// directions, which jump from cell to cell along a stepped boundary. A
/// numerical device, the legacy's (`legacy-final:crates/mapgen/src/plates.rs:58`;
/// relief study, plates.md).
pub(crate) const BOUNDARY_WINDOW: u32 = 3;

/// Calibration: speed of the continent towards its trench from which an
/// Andean margin raises its plateau, 6.5 cm/yr: the speed that
/// `science::relief::plates::andean_plateau_share` of the Andean
/// boundary cells of the generator's own Earths reach, pooled over the
/// present and the dates 75, 150 and 300 Myr on either side, seeds 1 to
/// 8 (6.45, 6.51 and 6.43 cm/yr on cells of 240, 120 and 60 km; the
/// heavy test `the_plateau_threshold_keeps_earths_share_of_the_andean_margins`).
/// Fitted before the plates grew over the crust and kept since: on
/// them the share is 0.122 on 120 km cells, within the test's 0.01 of
/// the target's 0.117 (world engine 69, #1600).
/// The speeds are those of the frame the plates' rotations are drawn
/// in, so the value holds for this generator only. Searched and not
/// found: a published threshold that tells which margins raise a
/// plateau (Schellart 2017, doi:10.1038/s41467-017-01847-z, names the
/// continent's advance as the cause and gives none; Wiki study 114,
/// sections 9 and 11; `docs/science/plate-tectonics.md`, "Where it
/// departs from the science").
pub(crate) const ANDEAN_PLATEAU_ADVANCE: MetrePerSecond =
    MetrePerSecond(6.5 * CENTIMETRE_PER_YEAR.0);

/// Definition: cells a side of the grid the plates' speeds are read on
/// (their sinking edges and their geometry), the same for every world
/// grid, so that a body's plates move the same way at every cell size:
/// read on the world's own grid, a plate's speed differed by up to
/// 0.79 cm/yr between 120 km and 30 km cells (Wiki study 109, section
/// 5). The size is a choice of discretisation, half the legacy's 256
/// (`legacy-final:crates/mapgen/src/plates.rs:55`): the speeds do not
/// converge with the cell size, so a finer grid only costs more.
pub(crate) const SPEED_GRID: u32 = 128;

/// The grid the plates' speeds are read on ([`SPEED_GRID`]).
pub(crate) fn speed_grid() -> Grid {
    Grid::new(SPEED_GRID)
}

/// The plates of a body on its grid.
#[derive(Clone, Debug, PartialEq)]
pub struct PlateMap {
    /// Plate of each cell.
    plate: Vec<u16>,
    /// Whether the crust of each cell is continental.
    continental: Vec<bool>,
    /// Rotation of each plate: its Euler pole times its angular speed
    /// times the body's radius, in m/s, so that the velocity of the plate
    /// at the unit vector `p` is `motion × p` in m/s, whatever the radius.
    motion: Vec<[f64; 3]>,
}

/// What a pass seed draws of the plates, whatever the grid: where they
/// lie at the present, and each one's pole and RMS speed before slab
/// pull.
struct Drawn {
    seed: Seed,
    poles: Vec<[f64; 3]>,
    speeds: Vec<f64>,
    /// The crust of each cell of [`speed_grid`] the plates grew over.
    crust: Vec<bool>,
    /// The plate of each cell of [`speed_grid`] at the present.
    grown: Vec<u16>,
    /// The cost at which its plate reached each cell of [`speed_grid`].
    reached: Vec<f64>,
}

impl Drawn {
    /// The plates of the pass seed `seed`, from its children only, grown
    /// over `crust`, which tells the continental cells of [`speed_grid`].
    fn new(seed: Seed, crust: &[bool]) -> Drawn {
        let draw = |label: &str| unit(seed.derive(label).get());
        let span = f64::from(PLATE_COUNT.1 - PLATE_COUNT.0 + 1);
        let count = (PLATE_COUNT.0 + (draw("count") * span) as u32).min(PLATE_COUNT.1) as usize;
        let mut centres = Vec::with_capacity(count);
        let mut weights = Vec::with_capacity(count);
        let mut poles = Vec::with_capacity(count);
        let mut speeds = Vec::with_capacity(count);
        let (slow, fast) = PLATE_RMS_SPEED;
        for i in 0..count {
            let at = |what: &str| draw(&format!("{what}/{i}"));
            centres.push(random_direction(at("centre/u"), at("centre/v")));
            weights.push(PLATE_WEIGHT.0 * at("weight"));
            poles.push(random_direction(at("pole/u"), at("pole/v")));
            speeds.push(slow.0 + (fast.0 - slow.0) * at("speed"));
        }
        let (grown, reached) = grown(&speed_grid(), crust, &centres, &weights);
        Drawn {
            seed,
            poles,
            speeds,
            crust: crust.to_vec(),
            grown,
            reached,
        }
    }

    /// The plate of each cell of `grid` at the present, `continental`
    /// telling its crust: the growth is carried on from the speed grid
    /// to the cell's own point. Among the speed grid's cell that holds
    /// the point and its neighbours, those of the cell's crust each offer
    /// their plate at the cost it reached them plus the path from their
    /// centre to the point, and the cheapest wins: a boundary does not
    /// step with the speed grid's cells, and one grown along a coast
    /// follows the coast of `grid` itself. Where none is of the cell's
    /// crust, the plate of the cell that holds the point.
    fn plates_of(&self, grid: &Grid, continental: &[bool]) -> Vec<u16> {
        let coarse = speed_grid();
        (0..grid.cell_count())
            .map(|k| {
                let p = grid.point(k);
                let held = coarse.index_of(p);
                let step = if continental[k] {
                    1.0
                } else {
                    PLATE_OCEAN_COST
                };
                let from = std::iter::once(held)
                    .chain(coarse.neighbours(held))
                    .filter(|&c| self.crust[c] == continental[k])
                    .map(|c| {
                        let path = dot(coarse.point(c), p).clamp(-1.0, 1.0).acos();
                        (c, self.reached[c] + step * path)
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map_or(held, |(c, _)| c);
                self.grown[from]
            })
            .collect()
    }
}

/// The plate of each cell of `grid`, each plate grown from the cell of
/// its centre by the cheapest path: a step costs its angle, times
/// [`PLATE_OCEAN_COST`] over oceanic crust (`crust` false), plus
/// [`PLATE_COAST_COST`] across a coast; the plate of weight `w` starts
/// `w` ahead of one of none. A cell goes to the plate that reaches it
/// first; ties go to the lower cell, then the lower plate. With each
/// cell's plate, the cost at which it was reached.
fn grown(
    grid: &Grid,
    crust: &[bool],
    centres: &[[f64; 3]],
    weights: &[f64],
) -> (Vec<u16>, Vec<f64>) {
    use std::cmp::Reverse;
    let n = grid.cell_count();
    // Costs are never negative, so their bits sort as they do.
    let mut heap = std::collections::BinaryHeap::new();
    let ahead = weights.iter().copied().fold(0.0, f64::max);
    for (i, centre) in centres.iter().enumerate() {
        let start = ahead - weights[i];
        let plate = u16::try_from(i).expect("at most PLATE_COUNT plates");
        heap.push(Reverse((start.to_bits(), grid.index_of(*centre), plate)));
    }
    let mut plate = vec![u16::MAX; n];
    let mut cheapest = vec![0.0; n];
    let cost = |c: usize| if crust[c] { 1.0 } else { PLATE_OCEAN_COST };
    while let Some(Reverse((bits, k, i))) = heap.pop() {
        if plate[k] != u16::MAX {
            continue;
        }
        plate[k] = i;
        let reached = f64::from_bits(bits);
        cheapest[k] = reached;
        for j in grid.neighbours(k) {
            if plate[j] != u16::MAX {
                continue;
            }
            let step = dot(grid.point(k), grid.point(j)).clamp(-1.0, 1.0).acos();
            let coast = if crust[k] == crust[j] {
                0.0
            } else {
                PLATE_COAST_COST.0
            };
            let there = reached + step * (cost(k) + cost(j)) / 2.0 + coast;
            heap.push(Reverse((there.to_bits(), j, i)));
        }
    }
    (plate, cheapest)
}

/// The rotation of each plate once slab pull has set its speed: on
/// `grid` (the speed grid), `plate` and `crust` telling the plate and the
/// crust of each cell, a plate of pole `poles[i]` and drawn RMS speed
/// `speeds[i]` moves at [`slab_pull_speed`] of the share of its edge
/// where it sinks at the drawn speeds (legacy `pull_by_slabs`).
fn pulled(
    grid: &Grid,
    plate: &[u16],
    crust: &[bool],
    poles: &[[f64; 3]],
    speeds: &[f64],
) -> Vec<[f64; 3]> {
    let count = poles.len();
    let geometry = rms_factors(grid, plate, poles);
    let drawn: Vec<[f64; 3]> = (0..count)
        .map(|i| scale(poles[i], speeds[i] / geometry[i]))
        .collect();
    let mut edge = vec![0usize; count];
    let mut sinking = vec![0usize; count];
    for e in edges(grid, plate, crust) {
        let own = usize::from(e.plate);
        edge[own] += 1;
        if e.convergence(&drawn) > RELIEF_SPEED.0.0 && e.sinks() {
            sinking[own] += 1;
        }
    }
    (0..count)
        .map(|i| {
            let share = if edge[i] > 0 {
                sinking[i] as f64 / edge[i] as f64
            } else {
                0.0
            };
            scale(poles[i], slab_pull_speed(share).0 / geometry[i])
        })
        .collect()
}

/// A boundary cell: the plates on each side, the direction across, the
/// crust on each side.
struct Edge {
    cell: usize,
    point: [f64; 3],
    /// Towards the other plate, in the tangent plane, unit.
    across: [f64; 3],
    plate: u16,
    other: u16,
    continental: bool,
    other_continental: bool,
}

impl Edge {
    /// Speed at which the two plates close across the boundary, m/s,
    /// negative where they part.
    fn convergence(&self, motion: &[[f64; 3]]) -> f64 {
        let a = cross(motion[usize::from(self.plate)], self.point);
        let b = cross(motion[usize::from(self.other)], self.point);
        dot(sub(a, b), self.across)
    }

    /// Speed at which the continental side of a boundary between a
    /// continent and an ocean moves towards the other side, m/s, negative
    /// where it retreats: the upper plate's own advance on its trench, in
    /// the frame the plates' rotations are drawn in.
    fn advance(&self, motion: &[[f64; 3]]) -> f64 {
        let (upper, sign) = if self.continental {
            (self.plate, 1.0)
        } else {
            (self.other, -1.0)
        };
        sign * dot(cross(motion[usize::from(upper)], self.point), self.across)
    }

    /// Whether an Andean margin raises its plateau here: where its
    /// continent advances at [`ANDEAN_PLATEAU_ADVANCE`] or more. The
    /// other margins keep their trench and their arc alone; `false` for
    /// the other kinds.
    fn plateau(&self, kind: Boundary, motion: &[[f64; 3]]) -> bool {
        kind == Boundary::Andean && self.advance(motion) >= ANDEAN_PLATEAU_ADVANCE.0
    }

    /// Whether the cell's plate sinks under the other one: oceanic crust
    /// under continental crust, or under the other oceanic plate where
    /// that one rides over (the lower index), as the legacy.
    fn sinks(&self) -> bool {
        !self.continental && (self.other_continental || self.plate > self.other)
    }

    /// What the boundary is, from the crust on each side and whether the
    /// plates close (`convergence` positive) or part.
    fn kind(&self, convergence: f64) -> Boundary {
        match (self.continental, self.other_continental, convergence > 0.0) {
            (true, true, true) => Boundary::Collision,
            (false, false, true) => Boundary::IslandArc,
            (_, _, true) => Boundary::Andean,
            (true, true, false) => Boundary::Rift,
            (false, false, false) => Boundary::Ridge,
            _ => Boundary::Transform,
        }
    }
}

/// The kinds of boundary that build relief, and among them the
/// subductions, whose two sides get their own distances.
const KINDS: [Boundary; 5] = [
    Boundary::Collision,
    Boundary::Andean,
    Boundary::IslandArc,
    Boundary::Rift,
    Boundary::Ridge,
];
const SUBDUCTIONS: [Boundary; 2] = [Boundary::Andean, Boundary::IslandArc];

/// What the plate boundaries do to the surface, per cell.
#[derive(Clone, Debug, PartialEq)]
pub struct PlateRelief {
    /// Height added (negative: lowered), metres.
    pub height: Vec<f32>,
    /// Elevation above sea level the orogen of the strongest orogeny
    /// weight (a collision range or an Andean plateau) raises the column
    /// to where that weight is 1, metres, 0 where none: an elevation, not
    /// a height to add ([`orogen_elevation`], scaled by [`relief_scale`]).
    pub elevation: Vec<f32>,
    /// Weight of a volcanic arc, in `[0, 1]`: where arc cones stand.
    pub arc: Vec<f32>,
    /// Weight of mountain ridges, in `[0, 1]`: collision ranges and
    /// Andean plateaus.
    pub orogeny: Vec<f32>,
}

impl PlateMap {
    /// The plates of a body drawn from its pass seed `seed` on `grid`,
    /// `continental` telling the crust of each cell. `crust` tells it on
    /// [`speed_grid`], where the plates grow and their speeds are read
    /// (which plates sink along which share of their edge), whatever
    /// `grid`. Draws from
    /// `seed`'s children only.
    ///
    /// # Panics
    ///
    /// Panics when `continental` does not hold one flag per cell of
    /// `grid`, or `crust` one per cell of [`speed_grid`].
    pub fn draw(grid: &Grid, seed: Seed, continental: &[bool], crust: &[bool]) -> PlateMap {
        assert_eq!(continental.len(), grid.cell_count(), "one flag per cell");
        let coarse = speed_grid();
        assert_eq!(crust.len(), coarse.cell_count(), "one flag per cell");
        let drawn = Drawn::new(seed, crust);
        // The speeds are read on the fixed grid, not on the world's.
        let motion = pulled(&coarse, &drawn.grown, crust, &drawn.poles, &drawn.speeds);
        PlateMap {
            plate: drawn.plates_of(grid, continental),
            continental: continental.to_vec(),
            motion,
        }
    }

    /// Number of plates.
    pub fn count(&self) -> usize {
        self.motion.len()
    }

    /// Plate of each cell.
    #[cfg(test)]
    pub fn plate(&self) -> &[u16] {
        &self.plate
    }

    /// Rotation of each plate, m/s: see [`PlateMap::velocity`].
    #[cfg(test)]
    pub fn motion(&self) -> &[[f64; 3]] {
        &self.motion
    }

    /// Velocity of plate `plate` at the unit vector `p`, m/s, in the
    /// tangent plane.
    #[cfg(test)]
    pub fn velocity(&self, plate: usize, p: [f64; 3]) -> [f64; 3] {
        cross(self.motion[plate], p)
    }

    /// The relief the plate boundaries build on a body of radius `radius`
    /// and surface gravity `gravity`.
    ///
    /// Each boundary cell is classified by its convergence (from the two
    /// plates' rotations) and the crust on each side
    /// ([`science::relief::plates::Boundary`]), and given its strength
    /// ([`relief_strength`]) rounded to one of [`RELIEF_LEVELS`] levels.
    /// The relief of a kind is the layer cake
    /// `Σ_ℓ profile(d_ℓ, v_ℓ) − profile(d_ℓ, v_{ℓ−1})`, `d_ℓ` the distance
    /// to its boundary cells at least `ℓ / L` strong and `v_ℓ` the
    /// convergence of that strength ([`relief_level`]): the discretised
    /// `∫₀¹ profile(d_{s≥t}) dt`, continuous in every distance, so the
    /// relief never jumps where the nearest boundary cell changes. A
    /// subduction's distance is positive on its overriding side: for an
    /// Andean margin the continental cells (plateau and arc), for an island
    /// arc the plates that mostly override (whole plates, so the side never
    /// switches inside one); the trench is on both. The relief therefore
    /// steps only across plate boundaries and coastlines. Heights of
    /// all kinds add up; the orogens' elevations, the arc and orogeny
    /// weights take the strongest kind, the elevation that of the kind
    /// with the strongest orogeny. Heights are [`boundary_height`] and
    /// elevations [`orogen_elevation`], scaled by [`relief_scale`],
    /// except the ridges' (thermal isostasy, the same at any gravity).
    pub fn relief(
        &self,
        grid: &Grid,
        radius: Metre,
        gravity: MetrePerSecondSquared,
    ) -> PlateRelief {
        self.relief_of(grid, radius, gravity, &KINDS)
    }

    /// [`PlateMap::relief`] without the ridges: that of a date other than
    /// the present, whose ocean floor stands by its age.
    pub(crate) fn relief_off_ridges(
        &self,
        grid: &Grid,
        radius: Metre,
        gravity: MetrePerSecondSquared,
    ) -> PlateRelief {
        let kinds: Vec<Boundary> = KINDS
            .into_iter()
            .filter(|&k| k != Boundary::Ridge)
            .collect();
        self.relief_of(grid, radius, gravity, &kinds)
    }

    /// [`PlateMap::relief`] of the boundaries of `kinds` only.
    pub(crate) fn relief_of(
        &self,
        grid: &Grid,
        radius: Metre,
        gravity: MetrePerSecondSquared,
        kinds: &[Boundary],
    ) -> PlateRelief {
        let n = grid.cell_count();
        let levels = RELIEF_LEVELS;
        let edges: Vec<(Edge, Boundary, u32, bool)> = edges(grid, &self.plate, &self.continental)
            .into_iter()
            .map(|e| {
                let v = MetrePerSecond(e.convergence(&self.motion));
                let kind = e.kind(v.0);
                let level = (relief_strength(kind, v) * f64::from(levels)).round() as u32;
                let plateau = e.plateau(kind, &self.motion);
                (e, kind, level, plateau)
            })
            .collect();
        // Convergence of strength level `l` of `kind`; level 0 is no
        // motion, where every profile is flat.
        let speed = |kind: Boundary, l: u32| {
            if l == 0 {
                MetrePerSecond(0.0)
            } else {
                relief_level(kind, f64::from(l) / f64::from(levels))
            }
        };
        // Every search below reads the same cell centres: map them once.
        let points = cell_points(grid);
        // Distance to the cells of `kind` on `side` at least `l` strong
        // (with `plateaus`, only those that raise a plateau), within the
        // reach of the profile at that strength.
        let distance = |kind: Boundary, side: Option<bool>, l: u32, plateaus: bool| {
            let mut sources = vec![false; n];
            for (e, k, level, plateau) in &edges {
                if *k == kind
                    && *level >= l
                    && side.is_none_or(|over| over != e.sinks())
                    && (*plateau || !plateaus)
                {
                    sources[e.cell] = true;
                }
            }
            let reach = relief_reach(kind, speed(kind, l));
            sources
                .contains(&true)
                .then(|| distance_to_from(grid, &points, radius, &sources, Some(reach)))
        };
        let scale = relief_scale(gravity);
        let mut out = PlateRelief {
            height: vec![0.0; n],
            elevation: vec![0.0; n],
            arc: vec![0.0; n],
            orogeny: vec![0.0; n],
        };
        for &kind in kinds {
            let gain = if kind == Boundary::Ridge { 1.0 } else { scale };
            let mut arc = vec![0.0f64; n];
            let mut orogeny = vec![0.0f64; n];
            // The searches of all levels are independent: run them in
            // parallel (a subduction's two sides too), collected in level
            // order, then accumulate in order.
            // Up to 2 * levels fields of `n` cells are alive at once.
            // An Andean margin has two more per level: the distances to
            // its edges that raise a plateau, which only some do.
            type Fields = [Option<Vec<f32>>; 2];
            let sides = |l: u32, plateaus: bool| -> Fields {
                let (over, under) = rayon::join(
                    || distance(kind, Some(true), l, plateaus),
                    || distance(kind, Some(false), l, plateaus),
                );
                [over, under]
            };
            let all_fields: Vec<(Fields, Fields)> = (1..=levels)
                .into_par_iter()
                .map(|l| {
                    if kind == Boundary::Andean {
                        rayon::join(|| sides(l, false), || sides(l, true))
                    } else if SUBDUCTIONS.contains(&kind) {
                        (sides(l, false), [None, None])
                    } else {
                        ([distance(kind, None, l, false), None], [None, None])
                    }
                })
                .collect();
            for l in 1..=levels {
                let (lo, hi) = (speed(kind, l - 1), speed(kind, l));
                let (fields, plateaus) = &all_fields[(l - 1) as usize];
                if fields.iter().all(Option::is_none) {
                    continue;
                }
                // The side of each cell. An Andean margin is ocean sinking
                // under a continent: its overriding side is continental by
                // definition (`Boundary::Andean`), so continental cells take
                // it, with its plateau and arc, and oceanic cells the
                // sinking side, with the trench. An island arc stands on
                // the overriding plate: a whole plate takes one side, the
                // one most of its edge cells of this level are on, so the
                // side never switches inside a plate; plates with no such
                // edge take the sinking side (the trench's symmetric
                // flank, no arc).
                let mut role = vec![(0usize, 0usize); self.count()];
                for (e, k, level, _) in &edges {
                    if *k == kind && *level >= l {
                        let r = &mut role[usize::from(e.plate)];
                        if e.sinks() {
                            r.1 += 1;
                        } else {
                            r.0 += 1;
                        }
                    }
                }
                for k in 0..n {
                    let side = match kind {
                        Boundary::Andean => self.continental[k],
                        Boundary::IslandArc => {
                            let (over, under) = role[usize::from(self.plate[k])];
                            over > 0 && over >= under
                        }
                        // Symmetric kinds: their one field.
                        _ => true,
                    };
                    let Some(d) = signed(fields, k, side) else {
                        continue;
                    };
                    let d = Metre(d);
                    let h = boundary_height(kind, d, hi).0 - boundary_height(kind, d, lo).0;
                    out.height[k] += (h * gain) as f32;
                    arc[k] += arc_weight(kind, d, hi).get() - arc_weight(kind, d, lo).get();
                    // The plateau of an Andean margin is laid from the
                    // edges that raise one, its trench and arc from all.
                    let d = if kind == Boundary::Andean {
                        signed(plateaus, k, side).map(Metre)
                    } else {
                        Some(d)
                    };
                    if let Some(d) = d {
                        orogeny[k] +=
                            orogeny_weight(kind, d, hi).get() - orogeny_weight(kind, d, lo).get();
                    }
                }
            }
            let top = (orogen_elevation(kind).0 * gain) as f32;
            for k in 0..n {
                if orogeny[k] as f32 > out.orogeny[k] {
                    out.elevation[k] = top;
                }
                out.arc[k] = out.arc[k].max(arc[k] as f32);
                out.orogeny[k] = out.orogeny[k].max(orogeny[k] as f32);
            }
        }
        out
    }
}

/// The distance at cell `k` from the boundary cells of one level, the
/// nearer of the fields' (for a subduction, both its sides'), counted
/// positive on the overriding side (`over`) and negative on the sinking
/// side. The nearer of both, not the side's own, so a cell at a boundary
/// is at distance 0 on either side and the trench is whole whatever the
/// grid's size. `None` beyond the reach of both.
fn signed(fields: &[Option<Vec<f32>>; 2], k: usize, over: bool) -> Option<f64> {
    let d = fields
        .iter()
        .flatten()
        .map(|f| f64::from(f[k]))
        .filter(|d| d.is_finite())
        .reduce(f64::min)?;
    Some(if over { d } else { -d })
}

/// The boundary cells of `grid`: those next to another plate than their
/// own, with the direction across the boundary taken over the cells
/// within [`BOUNDARY_WINDOW`] neighbour steps that lie on the other plate
/// (one neighbour only gives one of 8 directions).
fn edges(grid: &Grid, plate: &[u16], continental: &[bool]) -> Vec<Edge> {
    (0..grid.cell_count())
        .filter_map(|k| {
            let a = plate[k];
            let (across_cell, b) = grid
                .neighbours(k)
                .map(|j| (j, plate[j]))
                .find(|&(_, other)| other != a)?;
            let p = grid.point(k);
            let mut window = vec![k];
            let mut frontier = vec![k];
            for _ in 0..BOUNDARY_WINDOW {
                let mut next = Vec::new();
                for &c in &frontier {
                    for j in grid.neighbours(c) {
                        if !window.contains(&j) {
                            window.push(j);
                            next.push(j);
                        }
                    }
                }
                frontier = next;
            }
            let towards = window
                .iter()
                .filter(|&&j| plate[j] == b)
                .fold([0.0; 3], |t, &j| add(t, sub(grid.point(j), p)));
            let across = normalise(sub(towards, scale(p, dot(towards, p))));
            Some(Edge {
                cell: k,
                point: p,
                across,
                plate: a,
                other: b,
                continental: continental[k],
                other_continental: continental[across_cell],
            })
        })
        .collect()
}

/// Per plate, `√mean(1 − (pole · p)²)` over its cells, weighted by area:
/// the RMS of `|pole × p|`, which turns an RMS surface speed into the
/// rotation's magnitude. 1 for a plate holding no cell.
fn rms_factors(grid: &Grid, plate: &[u16], poles: &[[f64; 3]]) -> Vec<f64> {
    let mut sums = vec![(0.0f64, 0.0f64); poles.len()];
    for (k, &i) in plate.iter().enumerate() {
        let i = usize::from(i);
        let c = dot(poles[i], grid.point(k));
        sums[i].0 += grid.area(k) * (1.0 - c * c);
        sums[i].1 += grid.area(k);
    }
    sums.into_iter()
        .map(|(s, a)| if s > 0.0 { (s / a).sqrt() } else { 1.0 })
        .collect()
}

/// A uniform draw in `[0, 1)` from the top 53 bits of `h`.
pub(crate) fn unit(h: u64) -> f64 {
    let bits = f64::MANTISSA_DIGITS;
    (h >> (u64::BITS - bits)) as f64 / (1u64 << bits) as f64
}

/// A uniformly random unit vector from two uniform draws.
pub(super) fn random_direction(u: f64, v: f64) -> [f64; 3] {
    let z = 2.0 * u - 1.0;
    let r = (1.0 - z * z).max(0.0).sqrt();
    let phi = std::f64::consts::TAU * v;
    [r * phi.cos(), r * phi.sin(), z]
}

pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    a.map(|c| c * s)
}

pub(super) fn normalise(a: [f64; 3]) -> [f64; 3] {
    let n = dot(a, a).sqrt();
    if n > 0.0 { scale(a, 1.0 / n) } else { a }
}

mod drift;
pub use drift::DRIFT_REACH_MYR;
pub(crate) use drift::Drift;

#[cfg(test)]
#[path = "plates_tests.rs"]
mod tests;
