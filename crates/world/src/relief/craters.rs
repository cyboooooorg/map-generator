//! Impact craters on the relief: how many each terrain unit holds, where
//! they fall, and the shape each one digs, drawn oldest first. The laws
//! are `science::craters`'; what is here places and draws them. See
//! `docs/science/impact-craters.md` (How it computes them).
//!
//! Ported from the tag `legacy-final` (`craters.rs`): the crater lattice,
//! the profile and its superposition. Left out with their issues: wear
//! and diffusion (#962), rays and maria (#959), craters at another date
//! (#960), a locked planet's leading hemisphere (#961).

use super::geysers::YoungTerrain;
use super::terrain::Lanes;
use crate::grid::Grid;
use crate::surface::ice_crust;
use science::constants::METRES_PER_KILOMETRE;
use science::craters::{
    AIRLESS, Crust, age_at, air_screen, air_survival, complexity, crater_density, crust,
    deepest_km, depth_km, rim_km, ring_share, saturated_octave, size_share, transition_km,
    with_basins,
};
use science::habitable::OCEAN_MASS;
use science::numeric::smoothstep;
use science::units::{Bar, Fraction, Gyr, Kilometre, Metre, MetrePerSecondSquared};
use std::f64::consts::{FRAC_PI_2, PI};
use timeline::{PlanetState, Seed, TectonicRegime};

/// Calibration: the smallest crater drawn, in cells across: smaller
/// ones are sampled, not drawn (a rim a cell or two wide is a ring of
/// dots). Legacy's four pixels; 60 km on 15 km cells.
pub const MIN_CELLS: f64 = 4.0;

/// Calibration: how far ejecta reach, in crater radii: the continuous
/// blanket about one radius beyond the rim, fading out by three. No
/// source (legacy).
const EJECTA_RADII: f64 = 3.0;
/// Calibration: the irregularity of the rim outline, as a share of the
/// radius. No source (legacy).
const RIM_JITTER: f64 = 0.06;
/// Calibration: the irregularity of the ejecta blanket (its lobes), as a
/// share of its thickness. No source (legacy).
const EJECTA_LOBES: f64 = 0.4;
/// Calibration: the share of the previous relief kept inside a new
/// crater. No source (legacy).
const INHERITANCE: f64 = 0.15;
/// Calibration: between these radii (in crater radii) the ground a
/// crater's profile stands on passes from the site's mean level, under
/// its floor, to the ground at the cell, under its rim. No source
/// (legacy).
const RIM_GROUND: (f64, f64) = (0.5, 1.0);
/// Calibration: the shape of a complex crater, no source (legacy): its
/// central peak's height and the peak ring's, as shares of its depth;
/// its flat floor's radius from a crater at the transition to one
/// sixteen transitions wide, in crater radii.
const PEAK_HEIGHT: f64 = 0.3;
/// Calibration: see [`PEAK_HEIGHT`].
const RING_HEIGHT: f64 = 0.18;
/// Calibration: see [`PEAK_HEIGHT`].
const FLOOR_RADIUS: (f64, f64) = (0.25, 0.6);
/// Calibration: the radii, in crater radii, across which the cavity
/// gives way to the ejecta at the rim. No source (legacy-final
/// `crates/mapgen/src/craters.rs`, `blend`).
const RIM_BLEND: (f64, f64) = (0.92, 1.08);
/// Calibration: the power of a complex crater's wall, from its flat
/// floor up to the rim (a simple crater's bowl is the square). No
/// source (legacy-final, `blend`).
const WALL_POWER: f64 = 1.6;
/// Calibration: the width of the central peak, in crater radii (a
/// Gaussian's scale). No source (legacy-final, `blend`).
const PEAK_WIDTH: f64 = 0.13;
/// Calibration: the peak ring's radius and width, in crater radii (a
/// Gaussian's centre and scale). No source (legacy-final, `blend`).
const RING_SHAPE: (f64, f64) = (0.5, 0.07);
/// Calibration: where the site's mean level is sampled, in crater radii
/// from the centre. No source (legacy-final, `reference_level`).
const LEVEL_RADII: f64 = 0.7;
/// Calibration: where the ejecta blanket starts thinning to nothing, in
/// crater radii; it is gone at [`EJECTA_RADII`]. No source (legacy-final,
/// `blend`).
const EJECTA_FADE: f64 = 2.0;
/// Source: McGetchin, T. R., Settle, M. & Head, J. W. 1973, "Radial
/// thickness variation in impact crater ejecta: implications for lunar
/// basin deposits", *Earth and Planetary Science Letters* 20, 226-236,
/// doi:10.1016/0012-821X(73)90162-3: an ejecta blanket thins about as
/// the cube of the distance from the centre, in crater radii.
const EJECTA_DECAY: i32 = -3;
/// Calibration: a rim reaches its full height on a crater this many
/// times [`MIN_CELLS`] across. No source (legacy-final).
const RIM_GROWTH: f64 = 3.0;
/// Calibration: the octaves of diameter, over the transition, across
/// which the flat floor widens, from a crater at the transition to one
/// sixteen transitions wide (2⁴), as in [`PEAK_HEIGHT`]. No source
/// (legacy-final).
const FLOOR_OCTAVES: f64 = 4.0;
/// Calibration: the lowest harmonic of the rim outline's irregularity,
/// then of the ejecta lobes'. No source (legacy-final, `blend`).
const FIRST_HARMONIC: (u32, u32) = (2, 3);

/// What the craters of a body are drawn from, read from its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Impacts {
    /// Radius of the body, km.
    pub radius_km: f64,
    /// Each terrain unit: its age and its share of the surface.
    pub units: Vec<(Gyr, f64)>,
    /// Impact flux against the Moon's.
    pub flux: f64,
    /// Crater diameter against the Moon's for the same impactor.
    pub crater_scale: f64,
    /// Simple-to-complex transition, km.
    pub transition_km: Kilometre,
    /// What the crust is made of, as its craters feel it.
    pub crust: Crust,
    /// Surface gravity, which sets the relief basins keep against the
    /// Moon's ([`with_basins`]).
    pub gravity: MetrePerSecondSquared,
    /// Smallest crater the air lets through, km.
    pub air_km: Kilometre,
    /// Whether impacts shape the body's relief: airless, with a stagnant
    /// or episodic lid ([`noise_cap_km`]).
    pub impact_shaped: bool,
}

impl Impacts {
    /// The impacts of a planet's state; `None` without a solid surface.
    pub fn read(state: &PlanetState) -> Option<Impacts> {
        let surface = state.surface.as_ref()?;
        let gravity = *state.bulk.surface_gravity.value();
        let plates = *surface.regime.value() == TectonicRegime::Plates;
        let units = &surface.terrain.units;
        let ice_lid = ice_crust(&surface.terrain);
        let oceans = surface.water.inventory.value().0 / OCEAN_MASS.0;
        let crust = crust(ice_lid, plates, *surface.water.runaway.value(), oceans);
        let pressure = surface
            .atmosphere
            .as_ref()
            .map_or(Bar(0.0), |a| *a.surface_pressure.value());
        // Legacy's `impact_shaped`: a heat-pipe lid sinks under its lava,
        // which, not impacts, resurfaces it (Io).
        let shaped = matches!(
            surface.regime.value(),
            TectonicRegime::Stagnant | TectonicRegime::Episodic
        ) && pressure.0 < AIRLESS.0;
        Some(Impacts {
            radius_km: Kilometre::from(Metre::from(*state.bulk.radius.value())).0,
            units: units
                .iter()
                .map(|u| (*u.age.value(), u.share.value().get()))
                .collect(),
            flux: surface.impacts.flux.value().0,
            crater_scale: surface.impacts.crater_scale.value().0,
            transition_km: transition_km(crust, gravity),
            crust,
            gravity,
            air_km: air_screen(pressure, gravity),
            impact_shaped: shaped,
        })
    }
}

/// One impact crater.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crater {
    /// Centre on the unit sphere.
    pub centre: [f64; 3],
    pub diameter_km: f64,
    pub age: Gyr,
    /// Hash of the crater, for its rim and ejecta irregularities.
    shape: u64,
}

/// SplitMix64 finaliser.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A small deterministic generator for the draws of one lattice cell.
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn cell(seed: Seed, keys: [u64; 5]) -> Self {
        let mut z = seed.get();
        for v in keys {
            z = mix(z ^ v.wrapping_add(0x9E37_79B9_7F4A_7C15));
        }
        Rng(z)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// Uniform in `[0, 1)`.
    pub(super) fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Poisson draw of mean `lambda` (Knuth: the means are a few at most).
    fn poisson(&mut self, lambda: f64) -> u32 {
        let limit = (-lambda).exp();
        let (mut k, mut p) = (0, self.unit());
        while p > limit {
            k += 1;
            p *= self.unit();
        }
        k
    }
}

/// The point of cube face `face` at gnomonic coordinates `(a, b)` in
/// `[-1, 1]²`, on the unit sphere. The six faces cover the sphere once.
fn cube_point(face: u32, a: f64, b: f64) -> [f64; 3] {
    let p = match face {
        0 => [1.0, a, b],
        1 => [-1.0, -a, b],
        2 => [-a, 1.0, b],
        3 => [a, -1.0, b],
        4 => [a, b, 1.0],
        _ => [a, -b, -1.0],
    };
    let n = dot(p, p).sqrt();
    p.map(|c| c / n)
}

/// Solid angle of the gnomonic rectangle `[a0, a1] × [b0, b1]` of a cube
/// face.
fn solid_angle(a0: f64, a1: f64, b0: f64, b1: f64) -> f64 {
    let corner = |a: f64, b: f64| (a * b).atan2((1.0 + a * a + b * b).sqrt());
    corner(a1, b1) - corner(a0, b1) - corner(a1, b0) + corner(a0, b0)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How an octave `[2^k, 2^(k+1))` km of a terrain unit fills, per km² of
/// the planet: the craters formed, those kept up to saturation, and the
/// slope of `N(>D)` within it.
#[derive(Clone, Copy, Debug)]
struct OctaveFill {
    formed: f64,
    kept: f64,
    slope: f64,
}

impl OctaveFill {
    /// A unit of age `age` over `share` of the surface: the Moon's craters
    /// at its age times the flux, at `D / crater_scale`, capped at its
    /// share of saturation.
    fn new(impacts: &Impacts, (age, share): (Gyr, f64), octave: i32) -> Self {
        let low = 2f64.powi(octave);
        let scale = impacts.crater_scale;
        let (a, b) = (
            size_share(Kilometre(low / scale)),
            size_share(Kilometre(2.0 * low / scale)),
        );
        let formed = crater_density(age) * impacts.flux * share * (a - b);
        OctaveFill {
            formed,
            kept: formed.min(share * saturated_octave(Kilometre(low))),
            slope: (a / b).log2(),
        }
    }
}

/// Lattice cells per face edge of an octave: about two craters a cell,
/// at least one cell a face.
fn cells(fill: &OctaveFill, radius_km: f64) -> u32 {
    // Definition: a cube has six faces.
    let face_area = 4.0 * PI * radius_km * radius_km / 6.0;
    ((fill.kept * face_area / 2.0).sqrt().ceil() as u32).max(1)
}

/// Every crater of `min_km` or more the body keeps today, oldest first,
/// drawn from `seed`.
///
/// Diameters are split into octaves `[2^k, 2^(k+1))` km. Each octave of
/// each terrain unit has a lattice on the six faces of a cube projected
/// on the sphere; each lattice cell holds a Poisson number of craters,
/// expected from its solid angle, drawn from its own hash. The lattices
/// depend on the body and the seed, not on the grid. Each octave keeps
/// no more than its saturation, the youngest: a kept crater's age is
/// drawn among the youngest `kept / formed` of the chronology.
///
/// Calibration: the last octave is the one holding the body's radius in
/// km, `[2^k, 2^(k+1))` with `2^k <= R`, so craters stay under a bound
/// between R and 2 R (2048 km, 1.18 R, on the Moon: no basin of South
/// Pole–Aitken's 2400 km). No source gives the largest crater against
/// the radius: the largest basins observed range from 0.15 R (Callisto)
/// to about 1.9 R (Vesta), and Leliwa-Kopystynski et al. 2008 (*Icarus*
/// 195, 817, abstract only, their table not read) put the limit before
/// disruption near 1.2 R (ice) and 1.6 R (rock) on bodies of radius up
/// to 265 km; Vesta lies above it, unexplained. No limit was found for
/// bodies held by gravity (Wiki study 67, option C, #1146).
///
/// With `lanes`, each unit keeps the craters centred on its own ground, at
/// its full density. Without, it spreads them over the whole sphere at its
/// share of the density.
// shortcut: only a tidal episode's unit is placed, the other bodies' units
// are mixed over the sphere until #552 places them.
pub fn field(impacts: &Impacts, seed: Seed, min_km: f64, lanes: Option<&Lanes>) -> Vec<Crater> {
    let mut craters = Vec::new();
    // Definition: a 1 m floor on the smallest crater, which keeps `log2` finite.
    let first = min_km.max(1e-3).log2().floor() as i32;
    let largest = impacts.radius_km.log2().floor() as i32;
    for (u, &unit) in impacts.units.iter().enumerate() {
        if unit.0.0 <= 0.0 || unit.1 <= 0.0 {
            continue;
        }
        let unit = if lanes.is_some() { (unit.0, 1.0) } else { unit };
        let on_unit = |c: &Crater| lanes.is_none_or(|l| l.covers(c.centre) == (u == l.unit));
        for octave in first..=largest {
            let fill = OctaveFill::new(impacts, unit, octave);
            if fill.kept <= 0.0 {
                continue;
            }
            let cells = cells(&fill, impacts.radius_km);
            for face in 0..6 {
                for i in 0..cells {
                    for j in 0..cells {
                        let keys = [
                            u as u64,
                            octave as i64 as u64,
                            face.into(),
                            i.into(),
                            j.into(),
                        ];
                        let rng = Rng::cell(seed, keys);
                        craters.extend(
                            cell_craters(impacts, unit, octave, &fill, cells, face, i, j, rng)
                                .filter(|c| c.diameter_km >= min_km && on_unit(c)),
                        );
                    }
                }
            }
        }
    }
    craters.sort_by(|a, b| b.age.0.total_cmp(&a.age.0).then(a.shape.cmp(&b.shape)));
    craters
}

/// The craters of one lattice cell that the air lets through.
#[allow(clippy::too_many_arguments)]
fn cell_craters(
    impacts: &Impacts,
    (age, _): (Gyr, f64),
    octave: i32,
    fill: &OctaveFill,
    cells: u32,
    face: u32,
    i: u32,
    j: u32,
    mut rng: Rng,
) -> impl Iterator<Item = Crater> {
    let step = 2.0 / f64::from(cells);
    let (a0, b0) = (-1.0 + step * f64::from(i), -1.0 + step * f64::from(j));
    let omega = solid_angle(a0, a0 + step, b0, b0 + step);
    let count = rng.poisson(fill.kept * omega * impacts.radius_km * impacts.radius_km);
    let low = 2f64.powi(octave);
    let kept_share = fill.kept / fill.formed;
    let (slope, air_km) = (fill.slope, impacts.air_km);
    (0..count).filter_map(move |_| {
        let centre = cube_point(face, a0 + step * rng.unit(), b0 + step * rng.unit());
        // Power law within the octave: N(>D) ∝ D^-slope.
        let diameter_km = low * (1.0 - (1.0 - 0.5f64.powf(slope)) * rng.unit()).powf(-1.0 / slope);
        let age = age_at(kept_share * rng.unit(), age);
        let survives = rng.unit() < air_survival(Kilometre(diameter_km), air_km);
        let shape = rng.next();
        survives.then_some(Crater {
            centre,
            diameter_km,
            age,
            shape,
        })
    })
}

/// Draws `craters` (oldest first) into `height` (metres), one after the
/// other. A crater whose site lies under `sea` (the sea's height before
/// the craters, on a world with a sea) leaves nothing: sediment buries
/// it. Returns how many were drawn.
pub fn draw(
    grid: &Grid,
    impacts: &Impacts,
    craters: &[Crater],
    height: &mut [f32],
    sea: Option<f32>,
) -> usize {
    let cell = FRAC_PI_2 / f64::from(grid.n());
    let mut stamp = vec![u32::MAX; grid.cell_count()];
    // Cell centres, computed on first visit: a saturated surface visits
    // each cell about ten times. Zeroed pages cost nothing until touched,
    // and no centre is the zero vector.
    let mut points = vec![
        [0.0_f64; 3];
        if craters.is_empty() {
            0
        } else {
            grid.cell_count()
        }
    ];
    let mut frontier = Vec::new();
    let mut drawn = 0;
    for (index, crater) in craters.iter().enumerate() {
        let c = crater.centre;
        let radius = 0.5 * crater.diameter_km / impacts.radius_km;
        let (east, north) = tangent_basis(c);
        let level = reference_level(grid, height, c, radius, east, north);
        if sea.is_some_and(|s| level < f64::from(s)) {
            continue;
        }
        drawn += 1;
        let profile = Profile::shaped(crater, impacts, cell / radius);
        let cos_reach = reach(radius).cos();
        let start = grid.index_of(c);
        stamp[start] = index as u32;
        frontier.push(start);
        while let Some(k) = frontier.pop() {
            if points[k] == [0.0; 3] {
                points[k] = grid.point(k);
            }
            let v = points[k];
            let along = dot(v, c).clamp(-1.0, 1.0);
            if along < cos_reach {
                continue;
            }
            let (e, n) = (dot(v, east), dot(v, north));
            let len = (e * e + n * n).sqrt();
            // Definition: a float floor on the tangent's length, below which no direction exists.
            let direction = if len > 1e-12 {
                (e / len, n / len)
            } else {
                (1.0, 0.0)
            };
            let old = f64::from(height[k]);
            height[k] = profile.blend(along.acos() / radius, direction, old, level) as f32;
            // A cap is 4-connected: the four sides reach every cell of it.
            for j in [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dx, dy)| grid.offset(k, dx, dy)) {
                if stamp[j] != index as u32 {
                    stamp[j] = index as u32;
                    frontier.push(j);
                }
            }
        }
    }
    drawn
}

/// Angular reach of a crater of angular radius `radius`: no cell
/// farther from its centre changes.
fn reach(radius: f64) -> f64 {
    (EJECTA_RADII * (1.0 + 2.0 * RIM_JITTER) * radius).min(PI)
}

/// Mean height over a crater's site before it forms: its centre and six
/// points at [`LEVEL_RADII`].
fn reference_level(
    grid: &Grid,
    height: &[f32],
    c: [f64; 3],
    radius: f64,
    east: [f64; 3],
    north: [f64; 3],
) -> f64 {
    let (s, k) = (LEVEL_RADII * radius).sin_cos();
    let mut sum = f64::from(height[grid.index_of(c)]);
    for i in 0..6 {
        let (sp, cp) = (f64::from(i) * PI / 3.0).sin_cos();
        let p = [0, 1, 2].map(|a| k * c[a] + s * (cp * east[a] + sp * north[a]));
        sum += f64::from(height[grid.index_of(p)]);
    }
    // Definition: the mean of the centre and its six ring samples.
    sum / 7.0
}

/// East and north unit vectors of the tangent plane at `c` (any pair at
/// the poles).
fn tangent_basis(c: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let len = (c[0] * c[0] + c[1] * c[1]).sqrt();
    // Definition: a float floor on the pole test, east is undefined below it.
    let east = if len < 1e-9 {
        [1.0, 0.0, 0.0]
    } else {
        [-c[1] / len, c[0] / len, 0.0]
    };
    let north = [
        c[1] * east[2] - c[2] * east[1],
        c[2] * east[0] - c[0] * east[2],
        c[0] * east[1] - c[1] * east[0],
    ];
    (east, north)
}

/// The radial profile of one crater, metres.
#[derive(Clone, Debug)]
struct Profile {
    /// Depth from the rim crest to the floor.
    depth: f64,
    /// Rim height above the surrounding ground.
    rim: f64,
    /// Radius of the flat floor, in crater radii (0 for a bowl).
    floor: f64,
    /// Height of the central peak and of the peak ring.
    peak: f64,
    ring: f64,
    /// Rim outline and ejecta lobes: harmonics of the azimuth, each as
    /// `(a cos φ, a sin φ)` for amplitude `a` and phase `φ`.
    outline: [(f64, f64); 4],
    lobes: [(f64, f64); 4],
}

impl Profile {
    /// The profile of `crater` on the body of `impacts`, drawn on cells
    /// `cell` crater radii wide (0: infinitely fine).
    fn shaped(crater: &Crater, impacts: &Impacts, cell: f64) -> Self {
        let d = Kilometre(crater.diameter_km);
        let t = impacts.transition_km;
        let complex = complexity(d, t);
        // Rock's basins follow Williams & Zuber's depths through
        // `with_basins`, its complex craters Pike's; ice has its own curve.
        let (g, crust, shaped) = (impacts.gravity, impacts.crust, impacts.impact_shaped);
        let depth = with_basins(d, t, g, crust, shaped, |t| depth_km(d, t, crust)).0;
        let full_rim = with_basins(d, t, g, crust, shaped, |t| rim_km(d, t, crust)).0;
        // A rim a cell or two wide is sampled, not drawn: it grows from
        // nothing at the smallest crater drawn to its height at three
        // times that. The floor stays where it was.
        // Definition: a float floor on the cell size, against division by zero.
        let rim = full_rim * smoothstep(MIN_CELLS, RIM_GROWTH * MIN_CELLS, 2.0 / cell.max(1e-9));
        let complexity = ((d.0 / t.0).log2() / FLOOR_OCTAVES).clamp(0.0, 1.0);
        let ring = ring_share(d, t);
        let mut rng = Rng(crater.shape);
        let mut harmonics = || {
            [(); 4].map(|_| {
                let (a, phase) = (2.0 * rng.unit() - 1.0, 2.0 * PI * rng.unit());
                (a * phase.cos(), a * phase.sin())
            })
        };
        Profile {
            depth: (depth - (full_rim - rim)) * METRES_PER_KILOMETRE,
            rim: rim * METRES_PER_KILOMETRE,
            floor: complex * (FLOOR_RADIUS.0 + (FLOOR_RADIUS.1 - FLOOR_RADIUS.0) * complexity),
            peak: complex * (1.0 - ring) * PEAK_HEIGHT * depth * METRES_PER_KILOMETRE,
            ring: complex * ring * RING_HEIGHT * depth * METRES_PER_KILOMETRE,
            outline: harmonics(),
            lobes: harmonics(),
        }
    }

    /// Sum of harmonics `k = first..first + 4` (each weighted `2 / k`) at
    /// the azimuth of unit direction `(cos θ, sin θ)`, about `[-1, 1]`,
    /// from powers of `e^iθ`.
    fn wave(terms: &[(f64, f64); 4], first: u32, (c1, s1): (f64, f64)) -> f64 {
        let (mut c, mut s) = (1.0, 0.0);
        for _ in 0..first {
            (c, s) = (c * c1 - s * s1, c * s1 + s * c1);
        }
        let mut sum = 0.0;
        for (&(ac, as_), k) in terms.iter().zip(first..) {
            // Calibration: legacy-final's outline, each harmonic weighted 2/k
            // (#1261), with no data on crater outlines' spectra.
            sum += (ac * c - as_ * s) * 2.0 / f64::from(k);
            (c, s) = (c * c1 - s * s1, c * s1 + s * c1);
        }
        sum
    }

    /// The new height at `r` crater radii from the centre, in the unit
    /// direction `(cos θ, sin θ)` of the tangent plane, over `old`, for a
    /// crater formed on ground at `level`.
    fn blend(&self, r: f64, direction: (f64, f64), old: f64, level: f64) -> f64 {
        let r = r / (1.0 + RIM_JITTER * Self::wave(&self.outline, FIRST_HARMONIC.0, direction));
        // Share of the cavity, against the ejecta, across the rim.
        let w = 1.0 - smoothstep(RIM_BLEND.0, RIM_BLEND.1, r);
        let inside = if w > 0.0 {
            let x = r.min(1.0);
            let wall = if self.floor > 0.0 {
                ((x - self.floor) / (1.0 - self.floor))
                    .max(0.0)
                    .powf(WALL_POWER)
            } else {
                x * x
            };
            let mut cavity = self.rim - self.depth * (1.0 - wall);
            if self.peak > 0.0 {
                cavity += self.peak * (-(x / PEAK_WIDTH).powi(2)).exp();
            }
            if self.ring > 0.0 {
                cavity += self.ring * (-((x - RING_SHAPE.0) / RING_SHAPE.1).powi(2)).exp();
            }
            // The floor lies flat at the site's level, the wall and the
            // rim on the ground they are dug in.
            let ground = smoothstep(RIM_GROUND.0, RIM_GROUND.1, x);
            level + cavity + (old - level) * (ground + INHERITANCE * (1.0 - ground))
        } else {
            0.0
        };
        let outside = if w < 1.0 {
            let lobes = (1.0 + EJECTA_LOBES * Self::wave(&self.lobes, FIRST_HARMONIC.1, direction))
                .max(0.0);
            let ejecta = self.rim
                * lobes
                * r.max(1.0).powi(EJECTA_DECAY)
                * (1.0 - smoothstep(EJECTA_FADE, EJECTA_RADII, r));
            old + ejecta
        } else {
            0.0
        };
        w * inside + (1.0 - w) * outside
    }
}

/// The craters of the body whose state is `state`, drawn into `height`
/// (metres, before the sea level), from `seed`: every crater of
/// [`MIN_CELLS`] cells or more. On a world with liquid water
/// (`ocean_share` above 0), those whose site lies under the sea's height before the
/// craters leave nothing. An impact-shaped body's relief is capped first,
/// by [`cap_noise`].
pub(super) fn craters(
    grid: &Grid,
    seed: Seed,
    state: &PlanetState,
    height: &mut [f32],
    ocean_share: Option<Fraction>,
    young: Option<&YoungTerrain>,
    lanes: Option<&Lanes>,
) -> usize {
    let Some(impacts) = Impacts::read(state) else {
        return 0;
    };
    let min_km = min_crater_km(grid, &impacts);
    let field = outside_young(field(&impacts, seed, min_km, lanes), young);
    if field.is_empty() {
        return 0;
    }
    // The sea's height before the craters: a sort of every cell, so only
    // when there is a crater to place.
    let wet = ocean_share.is_some_and(|s| s.get() > 0.0);
    let sea = wet.then(|| super::sea_level(grid, height, ocean_share));
    let Some(lanes) = lanes else {
        return draw(grid, &impacts, &field, height, sea);
    };
    // The lanes cut the craters older than them, wherever those are centred.
    let bright = impacts.units[lanes.unit].0;
    let (before, after) = field.split_at(field.partition_point(|c| c.age.0 > bright.0));
    let fresh = height.to_vec();
    let drawn = draw(grid, &impacts, before, height, sea);
    lanes.restore(grid, height, &fresh);
    drawn + draw(grid, &impacts, after, height, sea)
}

/// Width of the smallest crater drawn on `grid`, km.
fn min_crater_km(grid: &Grid, impacts: &Impacts) -> f64 {
    MIN_CELLS * impacts.radius_km * FRAC_PI_2 / f64::from(grid.n())
}

/// Caps the whole relief `height` (metres) of an impact-shaped body to
/// [`noise_cap_km`], before anything is cut into it that must keep its
/// depth (the geysers' stripes; legacy flattened first too). Nothing on
/// other bodies.
pub(super) fn cap_noise(state: &PlanetState, height: &mut [f32]) {
    if let Some(impacts) = Impacts::read(state).filter(|i| i.impact_shaped) {
        cap_relief(height, noise_cap_km(&impacts));
    }
}

/// The craters of `craters` whose centre lies outside the `young` terrain
/// (all of them without): the geysers' fractures resurface their polar
/// cap, as Enceladus's south polar terrain, where craters are few.
pub(super) fn outside_young(craters: Vec<Crater>, young: Option<&YoungTerrain>) -> Vec<Crater> {
    match young {
        Some(y) => craters
            .into_iter()
            .filter(|c| !y.covers(c.centre))
            .collect(),
        None => craters,
    }
}

/// Calibration: the widest crater the noise stands for, km, on any grid:
/// the smallest one drawn on the Moon's 15 km cells, where the noise was
/// checked (#984, `docs/science/mountains-and-gravity.md`). Read off the
/// grid until #1653, it flattened a small moon on finer cells.
const NOISE_CRATER: Kilometre = Kilometre(60.0);

/// Calibration: the widest span of the noise on an ice crust, km: the
/// 0.42 km Enceladus's heights scatter by (RMS on 15 km cells, from Schenk
/// & McKinnon 2024's elevation map) times 8.3, the model's ratio of the
/// span to the RMS (study 125, `docs/science/mountains-and-gravity.md`).
/// One body: Charon's scatter by 2.5 km.
const ICE_NOISE_SPAN: Kilometre = Kilometre(3.5);

/// The span of the relief an impact-shaped body keeps before its
/// craters, km, whatever the grid: the relief of the deepest crater up to
/// [`NOISE_CRATER`] wide ([`deepest_km`]), which runs from the rim's crest
/// to the floor (the rim was added to it until #507), and at most
/// [`ICE_NOISE_SPAN`] on ice. Neither plates nor volcanism build ranges
/// there, and the drawn craters carry the rest (#984). Legacy capped it at
/// 9 km at a Moon analogue's gravity, calibrated on a Moon span of 13 km
/// with no traceable source.
pub fn noise_cap_km(impacts: &Impacts) -> f64 {
    let cap = deepest_km(NOISE_CRATER, impacts.transition_km, impacts.crust).0;
    if impacts.crust == Crust::Ice {
        cap.min(ICE_NOISE_SPAN.0)
    } else {
        cap
    }
}

/// Shrinks `height` (m) so that its span is at most `cap_km`: neither
/// plates nor volcanism build ranges on an impact-shaped body, its craters
/// carry its relief (legacy's `relief_share`). Scaled about 0: a dry
/// world is measured from its mean afterwards.
pub(crate) fn cap_relief(height: &mut [f32], cap_km: f64) {
    let (lo, hi) = height
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    let span_km = f64::from(hi - lo) / METRES_PER_KILOMETRE;
    if span_km > cap_km {
        let share = (cap_km / span_km) as f32;
        height.iter_mut().for_each(|h| *h *= share);
    }
}

#[cfg(test)]
#[path = "craters_tests.rs"]
mod tests;
