//! The geysers of an icy body ([`geysers`]): where its ice shell over an
//! ocean is thin enough at a pole for fractures to crack it through, the
//! ocean vents through roughly parallel fractures there, as the "tiger
//! stripes" of Enceladus's south pole (Porco et al. 2006,
//! doi:10.1126/science.1123013). The shell's `vent_cap` says where it
//! cracks; this lays the fractures out in it, for the relief to cut as
//! stripes and for the craters to leave a young cap round them.
//!
//! Ported from the tag `legacy-final` (`planet/geysers.rs`). Left out:
//! the vent criterion and its strength (the system crate decides them,
//! `IceShell::vent_cap`), the serialised form, and the viewer's twin of
//! [`meander_km`] (the viewer reconnection is #610).
use super::craters::Rng;
use science::units::{Kilometre, Metre};
use timeline::{PlanetState, Seed};

/// Source: Mean spacing of the fractures, km: Enceladus's tiger stripes are
/// about 35 km apart (Porco et al. 2006, doi:10.1126/science.1123013).
/// Each body's mean is drawn from [`MIN_GAP_KM`] to [`MAX_GAP_KM`]
/// around it.
#[cfg(test)]
pub(super) const FRACTURE_SPACING_KM: f64 = 35.0;

/// Definition: Most fractures stored, a branch included: a region that would hold
/// more at the drawn gaps gets this many, spaced wider to fill it. A storage and rendering limit, not
/// physics: the surface map and the viewer draw each fracture, and a hot
/// body with a thin shell would otherwise store over a hundred.
pub(super) const MAX_FRACTURES: usize = 12;

/// The geysers of a body: the pole they vent from and the fractures they
/// vent through.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Geysers {
    /// Whether they vent from the south pole (else the north).
    pub south: bool,
    /// The fractures, roughly parallel, inside the region; a branch, when
    /// there is one, comes last.
    pub fractures: Vec<Fracture>,
}

/// A fracture the geysers vent through: a great-circle segment
/// `length_km` long, centred on (`lat_deg`, `lon_deg`), running along
/// `azimuth_deg` from its centre both ways.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fracture {
    /// Latitude of its centre, degrees, north positive.
    pub lat_deg: f32,
    /// Longitude of its centre, degrees east, −180 to 180.
    pub lon_deg: f32,
    /// Its strike at its centre, degrees clockwise from north. At a pole,
    /// where north is not defined, 0 means along the meridian `lon_deg`
    /// (through the pole to the opposite meridian).
    pub azimuth_deg: f32,
    /// Length, km, along the surface.
    pub length_km: f32,
}

/// Calibration: How far the young terrain around the geysers' pole reaches, as a
/// multiple of the fractures' farthest end from the pole: Enceladus's
/// tiger stripes fill a cap of about 16° and its young south polar
/// terrain, bounded by a ring of cliffs and folds near 55° S, about 35°
/// (Porco et al. 2006, doi:10.1126/science.1123013). Calibration on that
/// one body.
pub(super) const YOUNG_CAP_FACTOR: f64 = 2.0;

/// Calibration: Widest the young terrain around the geysers' pole gets, degrees from
/// the pole: Enceladus's south polar terrain reaches about 35° from its
/// pole (bounded near 55° S, Porco et al. 2006,
/// doi:10.1126/science.1123013); this bounds a body whose fractures fill
/// a wider cap. Calibration, a little beyond Enceladus's.
pub(super) const YOUNG_CAP_MAX_DEG: f64 = 40.0;

/// The point of the unit sphere at `lat_deg` north and `lon_deg` east, in
/// the frame of [`crate::grid::Grid::point_at`]: `[cos lat cos lon,
/// cos lat sin lon, sin lat]`.
/// The unit vector of the south pole if `south`, else of the north pole.
pub(super) fn pole(south: bool) -> [f64; 3] {
    // Definition: the poles are at 90 degrees of latitude.
    unit_at(if south { -90.0 } else { 90.0 }, 0.0)
}

/// Angle, radians, between two unit vectors.
pub(super) fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}

pub(super) fn unit_at(lat_deg: f64, lon_deg: f64) -> [f64; 3] {
    let (sl, cl) = lat_deg.to_radians().sin_cos();
    let (so, co) = lon_deg.to_radians().sin_cos();
    [cl * co, cl * so, sl]
}

impl Fracture {
    /// Its centre, on the unit sphere (see [`unit_at`]).
    fn centre(&self) -> [f64; 3] {
        unit_at(f64::from(self.lat_deg), f64::from(self.lon_deg))
    }

    /// The unit tangent at its centre along its strike `azimuth_deg`,
    /// clockwise from north (east = north × up). At a pole, north is the
    /// direction of the meridian `lon_deg`.
    fn strike(&self) -> [f64; 3] {
        let c = self.centre();
        let (lat, lon) = (
            f64::from(self.lat_deg).to_radians(),
            f64::from(self.lon_deg).to_radians(),
        );
        // Definition: 90 degrees is a pole.
        let north = if self.lat_deg.abs() >= 90.0 {
            [lon.cos(), lon.sin(), 0.0]
        } else {
            [-lat.sin() * lon.cos(), -lat.sin() * lon.sin(), lat.cos()]
        };
        let east = cross(north, c);
        let (sa, ca) = f64::from(self.azimuth_deg).to_radians().sin_cos();
        normalize(add(scale(north, ca), scale(east, sa)))
    }

    /// Its two ends on the unit sphere of a body of `radius_km`: half its
    /// length from its centre along its strike, then along the opposite
    /// strike, on the great circle through them.
    pub(super) fn ends(&self, radius_km: f64) -> ([f64; 3], [f64; 3]) {
        let (c, d) = (self.centre(), self.strike());
        let half = f64::from(self.length_km) / 2.0 / radius_km;
        let (s, k) = half.sin_cos();
        (
            add(scale(c, k), scale(d, -s)),
            add(scale(c, k), scale(d, s)),
        )
    }

    /// Where the unit vector `p` lies relative to it on a body of
    /// `radius_km`: `(across_km, along)`, its signed distance, km, from the
    /// fracture's great circle (positive on the side of the normal
    /// centre × strike), and the position of its projection on that circle
    /// from the centre, in lengths of the fracture (−0.5 and 0.5 at the
    /// ends, positive towards the strike). `None` when the projection falls
    /// beyond the ends, when `|across_km|` is over `FRACTURE_SPACING_KM`
    /// or when the fracture has no length.
    #[cfg(test)]
    pub(super) fn offset_km(&self, p: [f64; 3], radius_km: f64) -> Option<(f64, f64)> {
        self.frame(radius_km)?.offset_km(p)
    }

    /// Its centre, strike and normal on a body of `radius_km`, worked out
    /// once for many [`FractureFrame::offset_km`] calls; `None` when it has
    /// no length.
    pub(super) fn frame(&self, radius_km: f64) -> Option<FractureFrame> {
        let span = f64::from(self.length_km) / radius_km;
        if span <= 0.0 {
            return None;
        }
        let (c, d) = (self.centre(), self.strike());
        Some(FractureFrame {
            c,
            d,
            n: normalize(cross(c, d)),
            span,
            radius_km,
        })
    }
}

/// A [`Fracture`]'s frame on a body, for the per-pixel loop of the stripes:
/// the trigonometry of its centre, strike and normal is done once.
#[derive(Clone, Copy, Debug)]
pub(super) struct FractureFrame {
    c: [f64; 3],
    d: [f64; 3],
    n: [f64; 3],
    /// Its length in radians.
    span: f64,
    radius_km: f64,
}

impl FractureFrame {
    /// Same as [`Fracture::offset_km`].
    #[cfg(test)]
    pub(super) fn offset_km(&self, p: [f64; 3]) -> Option<(f64, f64)> {
        self.offset_within_km(p, FRACTURE_SPACING_KM)
    }

    /// [`FractureFrame::offset_km`] with `max_across_km` in place of
    /// `FRACTURE_SPACING_KM`: `None` when `|across_km|` is over it.
    pub(super) fn offset_within_km(&self, p: [f64; 3], max_across_km: f64) -> Option<(f64, f64)> {
        let across_km = dot(p, self.n).clamp(-1.0, 1.0).asin() * self.radius_km;
        if across_km.abs() > max_across_km {
            return None;
        }
        let along = dot(p, self.d).atan2(dot(p, self.c)) / self.span;
        (along.abs() <= 0.5).then_some((across_km, along))
    }
}

/// Definition: Golden angle, radians: steps the phases of [`meander_km`] from one
/// fracture to the next so that no two neighbours bend alike.
const GOLDEN_ANGLE: f64 = 2.399963229728653;

/// Definition: Largest `|meander_km|`, km: the sum of the bounds of its wave (5 km),
/// bow (4 km) and hooks (8 km).
pub(super) const MAX_MEANDER_KM: f64 = 17.0;

/// Signed sideways offset, km, of the drawn centre line of the fracture
/// number `index` (its position in [`Geysers::fractures`], zero-length
/// ones included) from its great circle, at `along` its length from its
/// centre (−0.5 and 0.5 at its ends), positive on the side of the normal
/// centre × strike (see [`Fracture::offset_km`]).
///
/// Look calibration, no source: the stored fractures are straight, while
/// Enceladus's tiger stripes are wavy, slightly bowed, with hooked ends. The sum of
/// - a wave of two sines, at most 6 % of the length and 5 km;
/// - a bow over the whole fracture, at most 5 % of the length and 4 km,
///   its sign and size varying from one fracture to the next so that
///   neighbours are not parallel;
/// - a hook over the last 12 % of the length at each end, at most 8 % of
///   the length and 8 km, curling to opposite sides at the two ends and
///   alternating from one fracture to the next.
///
/// [`fractures`] keeps the drawn lines [`MIN_CLEARANCE_KM`] apart with
/// these meanders (at most [`MAX_MEANDER_KM`] each). The viewer reconnection is #610.
pub(super) fn meander_km(index: usize, along: f64, length_km: f64) -> f64 {
    use std::f64::consts::TAU;
    let k = index as f64;
    // Calibration: look constants of the wave, bow and hook, see above.
    let amp = (0.06 * length_km).min(5.0);
    // Calibration: look constants of the wave, see above.
    let wave = amp
        * (0.65 * (TAU * 0.9 * along + k * GOLDEN_ANGLE).sin()
            + 0.35 * (TAU * 2.1 * along + 1.7 + k * GOLDEN_ANGLE * 1.3).sin());
    // Calibration: look constants of the bow, see above.
    let bow =
        (0.05 * length_km).min(4.0) * (k * GOLDEN_ANGLE * 0.7).cos() * (1.0 - 4.0 * along * along);
    // Calibration: the hook starts at 0.38 of the length and spans 0.12.
    let u = (along.abs() - 0.38).max(0.0) / 0.12;
    let end = if along > 0.0 { 1.0 } else { -1.0 };
    let parity = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
    // Calibration: the hook's size, see above.
    let hook = (0.08 * length_km).min(8.0) * u * u * end * parity;
    wave + bow + hook
}

/// The young terrain around the geysers' pole: the cap their fractures
/// resurface, as Enceladus's south polar terrain, where craters are few.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct YoungTerrain {
    /// The pole the geysers vent from, on the unit sphere (see
    /// [`unit_at`]).
    pub pole: [f64; 3],
    /// Its angular radius around the pole, radians.
    pub cap_rad: f64,
}

impl YoungTerrain {
    /// The young terrain of `geysers` on a body of `radius_km`:
    /// [`YOUNG_CAP_FACTOR`] times the angle from the pole to the
    /// fractures' farthest end, at most [`YOUNG_CAP_MAX_DEG`].
    pub(super) fn of(geysers: &Geysers, radius_km: f64) -> YoungTerrain {
        // Definition: the poles are at 90 degrees of latitude.
        let pole = pole(geysers.south);
        let farthest = geysers
            .fractures
            .iter()
            .flat_map(|f| {
                let (a, b) = f.ends(radius_km);
                [a, b]
            })
            .map(|e| angle(pole, e))
            .fold(0.0, f64::max);
        YoungTerrain {
            pole,
            cap_rad: (YOUNG_CAP_FACTOR * farthest).min(YOUNG_CAP_MAX_DEG.to_radians()),
        }
    }

    /// Whether the unit vector `p` lies in it.
    pub(super) fn covers(&self, p: [f64; 3]) -> bool {
        dot(self.pole, p) >= self.cap_rad.cos()
    }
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

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub(super) fn normalize(a: [f64; 3]) -> [f64; 3] {
    scale(a, 1.0 / dot(a, a).sqrt())
}

/// The geysers of a body of `radius_km` whose ice shell cracks through
/// within `vent_cap` of each pole (`IceShell::vent_cap`, none for a body
/// that does not vent), the pole and the fractures' layout drawn from
/// `seed` (a stream of their own); `None` when it does not vent.
///
/// - **Pole.** The tides thin both poles alike; Enceladus vents from its
///   south pole only, so the seed picks one.
/// - **Region.** The fractures fill the cap around the pole where the
///   shell cracks through: the `vent_cap` as published, which the system
///   crate bounds at 30° (no second clamp here).
/// - **Fractures.** Roughly parallel across the region, as the tiger
///   stripes (Porco et al. 2006, doi:10.1126/science.1123013: four
///   fractures about 130 km long, 35 km apart), and different from one
///   body to the next ([`fractures`]): a mean spacing drawn from
///   [`MIN_GAP_KM`] to [`MAX_GAP_KM`], each gap within 20 % of it and
///   in that range,
///   across a common strike drawn from the seed, each
///   fracture turned off it by up to 15°, 60 to 100 % of its
///   edge-to-edge chord long and shifted along it by up to 15 % of the
///   chord, and on a third of the bodies a short branch splaying off
///   near the end of one. They are straight lines of the gnomonic
///   projection centred on the pole, so great circles on the body, inside
///   the region and [`MIN_CLEARANCE_KM`] apart with their meanders; their
///   count scales with the region (an asked Enceladus gets three to
///   six), at most [`MAX_FRACTURES`], spaced wider when the region
///   would hold more.
pub(super) fn geysers(state: &PlanetState, seed: Seed) -> Option<Geysers> {
    let cap = state
        .surface
        .as_ref()?
        .ice_shell
        .as_ref()?
        .value()
        .vent_cap?;
    let radius_km = Kilometre::from(Metre::from(*state.bulk.radius.value())).0;
    let mut rng = Rng::cell(seed, [0; 5]);
    let south = rng.unit() < 0.5;
    // Definition: a strike is any direction, -180 to 180 degrees.
    let strike_deg = range(&mut rng, -180.0, 180.0);
    Some(Geysers {
        south,
        fractures: fractures(radius_km, cap.0, south, strike_deg, &mut rng).0,
    })
}

/// Uniform in `[lo, hi)`.
fn range(rng: &mut Rng, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * rng.unit()
}

/// A random sign.
fn sign(rng: &mut Rng) -> f64 {
    if rng.unit() < 0.5 { 1.0 } else { -1.0 }
}

/// The fractures across a polar cap of `region_deg` on a body of
/// `radius_km`, around its south pole if `south`, striking about the
/// meridian `strike_deg`, the rest of their layout drawn from `rng` (see
/// [`geysers`]).
///
/// The body's mean spacing is drawn once, from [`MIN_GAP_KM`] to
/// [`MAX_GAP_KM`]; each try draws the gaps, then each fracture's strike, length and
/// shift; a try whose drawn lines (meanders included) come closer than
/// [`MIN_CLEARANCE_KM`] is drawn again, its strikes jittered less, the
/// last one not at all. If no try passes, the one whose lines keep
/// farthest apart is kept. With the fractures comes the index of the
/// branch's parent when the last one is a branch.
fn fractures(
    radius_km: f64,
    region_deg: f64,
    south: bool,
    strike_deg: f64,
    rng: &mut Rng,
) -> (Vec<Fracture>, Option<usize>) {
    let plane = PolarPlane {
        radius_km,
        sign: if south { -1.0 } else { 1.0 },
        edge_km: radius_km * region_deg.to_radians().tan(),
    };
    let spacing_km = range(rng, MIN_GAP_KM, MAX_GAP_KM);
    let mut best: Option<(f64, Vec<Fracture>)> = None;
    for attempt in 0..LAYOUT_TRIES {
        let jitter = 1.0 - attempt as f64 / (LAYOUT_TRIES - 1) as f64;
        let mut layout = main_fractures(&plane, strike_deg, spacing_km, jitter, rng);
        let clearance = min_clearance_km(&layout, radius_km, None);
        if clearance >= MIN_CLEARANCE_KM {
            let parent = add_branch(&mut layout, radius_km, region_deg, south, rng);
            return (layout, parent);
        }
        if best.as_ref().is_none_or(|(c, _)| clearance > *c) {
            best = Some((clearance, layout));
        }
    }
    (best.map(|(_, layout)| layout).unwrap_or_default(), None)
}

/// Calibration: Least mean spacing, km, of a body's fractures where they cross the
/// common strike: Enceladus's tiger stripes are about 35 km apart
/// (`FRACTURE_SPACING_KM`, Porco et al. 2006,
/// doi:10.1126/science.1123013); each body's mean is drawn evenly from
/// this to [`MAX_GAP_KM`], about that, once, so that bodies differ in
/// count, and each gap within [`GAP_JITTER`] of it, kept from this to
/// [`MAX_GAP_KM`] (narrower gaps let the meanders touch). Calibration
/// around the one body.
pub(super) const MIN_GAP_KM: f64 = 25.0;
/// Calibration: Widest mean spacing, km (see [`MIN_GAP_KM`]).
pub(super) const MAX_GAP_KM: f64 = 45.0;
/// Calibration: Largest share by which a gap departs from its body's mean spacing.
/// Look calibration.
const GAP_JITTER: f64 = 0.2;
/// Calibration: Largest turn, degrees, of a fracture's strike from the common one:
/// the tiger stripes are roughly, not exactly, parallel (Porco et al.
/// 2006). Look calibration.
const MAX_STRIKE_JITTER_DEG: f64 = 15.0;
/// Calibration: Shortest share of its edge-to-edge chord a fracture runs (the longest
/// is the whole chord). Look calibration.
const MIN_LENGTH_SHARE: f64 = 0.6;
/// Calibration: Largest shift of a fracture's centre along its strike, as a share of
/// its chord, so that the ends are staggered (kept inside the region).
/// Look calibration.
const MAX_SHIFT_SHARE: f64 = 0.15;
/// Calibration: Odds that a body's fractures have a branch: a short fracture splaying
/// off near one end of a main one, as the tiger stripes' ends fork.
/// Look calibration.
const BRANCH_ODDS: f64 = 1.0 / 3.0;
/// Calibration: Angle, degrees, between a branch and its parent where it leaves it.
const BRANCH_ANGLE_DEG: std::ops::Range<f64> = 20.0..40.0;
/// Calibration: Length of a branch, as a share of its parent's.
const BRANCH_LENGTH_SHARE: std::ops::Range<f64> = 0.3..0.5;
/// Calibration: Where a branch leaves its parent, in lengths from the parent's centre:
/// before the hook of its end (see [`meander_km`]) and its taper.
const BRANCH_ALONG: f64 = 0.4;
/// Calibration: Least distance, km, between the drawn lines (meanders included) of two
/// fractures, a branch and its parent aside: a trough and its two ridges
/// are 6 km across (see `stripes.rs`); this keeps plains between them, so
/// the fractures never cross. Look calibration.
pub(super) const MIN_CLEARANCE_KM: f64 = 10.0;
/// Definition: Layouts drawn before the best is kept (see [`fractures`]).
const LAYOUT_TRIES: usize = 16;
/// Definition: Tries at placing a branch inside the region and clear of the others.
const BRANCH_TRIES: usize = 8;
/// Definition: Points sampled along a fracture's drawn line for [`min_clearance_km`].
const LINE_SAMPLES: usize = 48;

/// Definition: below this squared length (unit sphere), a segment counts as
/// a point in [`segment_distance`].
const EPS: f64 = 1e-18;

/// The plane tangent to a body at the pole of its geysers, in km: its
/// straight lines are great circles of the body (gnomonic projection).
/// The angle from its x axis is the longitude.
struct PolarPlane {
    radius_km: f64,
    /// −1 around the south pole, 1 around the north.
    sign: f64,
    /// Radius, km, of the fractured region in the plane.
    edge_km: f64,
}

impl PolarPlane {
    /// The unit vector of the point `(x, y)` of the plane.
    fn point(&self, [x, y]: [f64; 2]) -> [f64; 3] {
        normalize([x, y, self.sign * self.radius_km])
    }
}

/// The main fractures of one layout: gaps drawn within [`GAP_JITTER`] of
/// `spacing_km` (and from [`MIN_GAP_KM`] to [`MAX_GAP_KM`]) across the strike `strike_deg` while they fit in the
/// region's width less half [`MIN_GAP_KM`] (at most [`MAX_FRACTURES`], spread to
/// fill the region when it would hold more), the set shifted at random in
/// what is left; each fracture's strike turned by up to `jitter` times
/// [`MAX_STRIKE_JITTER_DEG`], its length a share of its edge-to-edge chord
/// and its centre shifted along it.
fn main_fractures(
    plane: &PolarPlane,
    strike_deg: f64,
    spacing_km: f64,
    jitter: f64,
    rng: &mut Rng,
) -> Vec<Fracture> {
    let edge = plane.edge_km;
    let span = (2.0 * edge - MIN_GAP_KM / 2.0).max(0.0);
    let mut gaps: Vec<f64> = Vec::new();
    let mut total = 0.0;
    let mut capped = false;
    loop {
        let gap = (spacing_km * range(rng, 1.0 - GAP_JITTER, 1.0 + GAP_JITTER))
            .clamp(MIN_GAP_KM, MAX_GAP_KM);
        if total + gap > span {
            break;
        }
        if gaps.len() + 1 == MAX_FRACTURES {
            capped = true;
            break;
        }
        gaps.push(gap);
        total += gap;
    }
    let mut offsets = vec![0.0];
    if capped {
        // Spread as evenly as the old regular layout: the outermost
        // `(n − 1)/n` of the way to the edge.
        let n = MAX_FRACTURES as f64;
        let k = 2.0 * edge * (n - 1.0) / n / total;
        gaps.iter_mut().for_each(|g| *g *= k);
        total *= k;
    }
    for g in &gaps {
        offsets.push(offsets.last().unwrap() + g);
    }
    let slack = if capped { 0.0 } else { span - total };
    let start = -total / 2.0 + range(rng, -0.5, 0.5) * slack;
    let (sv, cv) = strike_deg.to_radians().sin_cos();
    let v = [-sv, cv];
    offsets
        .iter()
        .map(|o| {
            let o = start + o;
            let turn = jitter * range(rng, -MAX_STRIKE_JITTER_DEG, MAX_STRIKE_JITTER_DEG);
            let (su, cu) = (strike_deg + turn).to_radians().sin_cos();
            let u = [cu, su];
            // The point of the line nearest the pole, and the half chord.
            let p = [o * v[0], o * v[1]];
            let t = p[0] * u[0] + p[1] * u[1];
            let foot = [p[0] - t * u[0], p[1] - t * u[1]];
            let half = (edge * edge - foot[0] * foot[0] - foot[1] * foot[1])
                .max(0.0)
                .sqrt();
            let share = range(rng, MIN_LENGTH_SHARE, 1.0);
            let room = half * (1.0 - share);
            let shift = (range(rng, -1.0, 1.0) * MAX_SHIFT_SHARE * 2.0 * half).clamp(-room, room);
            let at = |s: f64| plane.point([foot[0] + s * u[0], foot[1] + s * u[1]]);
            let (a, b) = (at(shift - share * half), at(shift + share * half));
            segment(a, b, plane.point(foot), plane.radius_km)
        })
        .collect()
}

/// The fracture along the great circle from `a` to `b` (unit vectors) on
/// a body of `radius_km`; one of no length at `at` when they coincide.
fn segment(a: [f64; 3], b: [f64; 3], at: [f64; 3], radius_km: f64) -> Fracture {
    let angle = dot(a, b).clamp(-1.0, 1.0).acos();
    if angle <= 0.0 {
        return fracture_at(at, None, 0.0);
    }
    let c = normalize(add(a, b));
    let d = normalize(add(b, scale(c, -dot(b, c))));
    fracture_at(c, Some(d), radius_km * angle)
}

/// The fracture centred on the unit vector `c`, striking along the unit
/// tangent `d` there (north when `None`), `length_km` long: its stored
/// strike is measured as [`Fracture::strike`] reads it back, on the
/// stored (rounded) centre.
fn fracture_at(c: [f64; 3], d: Option<[f64; 3]>, length_km: f64) -> Fracture {
    let lat = c[2].clamp(-1.0, 1.0).asin().to_degrees() as f32;
    let lon = c[1].atan2(c[0]).to_degrees() as f32;
    let mut f = Fracture {
        lat_deg: lat,
        lon_deg: lon,
        azimuth_deg: 0.0,
        length_km: length_km as f32,
    };
    if let Some(d) = d {
        let north = f.strike();
        let east = cross(north, f.centre());
        f.azimuth_deg = dot(d, east).atan2(dot(d, north)).to_degrees() as f32;
    }
    f
}

/// With [`BRANCH_ODDS`], adds a branch to the main fractures `layout` of a
/// body of `radius_km`: a short fracture leaving one of them
/// [`BRANCH_ALONG`] from its centre, outwards at [`BRANCH_ANGLE_DEG`] to
/// it, its drawn line starting on its parent's (both meanders
/// accounted). A branch that would leave the region of `region_deg` or
/// come within [`MIN_CLEARANCE_KM`] of another fracture is drawn again,
/// up to [`BRANCH_TRIES`] times, then left out. Gives the parent's index
/// when it adds one.
fn add_branch(
    layout: &mut Vec<Fracture>,
    radius_km: f64,
    region_deg: f64,
    south: bool,
    rng: &mut Rng,
) -> Option<usize> {
    if rng.unit() >= BRANCH_ODDS || layout.len() >= MAX_FRACTURES {
        return None;
    }
    // Definition: the poles are at 90 degrees of latitude.
    let pole = pole(south);
    let index = layout.len();
    for _ in 0..BRANCH_TRIES {
        let parent = ((rng.unit() * index as f64) as usize).min(index - 1);
        let side = sign(rng);
        let turn =
            range(rng, BRANCH_ANGLE_DEG.start, BRANCH_ANGLE_DEG.end).to_radians() * sign(rng);
        let share = range(rng, BRANCH_LENGTH_SHARE.start, BRANCH_LENGTH_SHARE.end);
        let p = layout[parent];
        let parent_km = f64::from(p.length_km);
        let Some(frame) = p.frame(radius_km) else {
            continue;
        };
        // The parent's drawn line where the branch leaves it.
        let along = side * BRANCH_ALONG;
        let (s, k) = (along * frame.span).sin_cos();
        let on = add(scale(frame.c, k), scale(frame.d, s));
        let tangent = add(scale(frame.c, -s), scale(frame.d, k));
        let m = meander_km(parent, along, parent_km) / radius_km;
        let junction = add(scale(on, m.cos()), scale(frame.n, m.sin()));
        // Outwards along the parent, turned towards one side.
        let dir = add(
            scale(tangent, side * turn.cos()),
            scale(frame.n, turn.sin()),
        );
        let dir = normalize(add(dir, scale(junction, -dot(dir, junction))));
        // Start off the junction by the branch's own meander at its start,
        // so that its drawn line starts on the parent's.
        let length_km = share * parent_km;
        let mb = meander_km(index, -0.5, length_km) / radius_km;
        let normal = normalize(cross(junction, dir));
        let start = normalize(add(scale(junction, mb.cos()), scale(normal, -mb.sin())));
        let dir = normalize(add(dir, scale(start, -dot(dir, start))));
        let (s, k) = (length_km / radius_km).sin_cos();
        let end = add(scale(start, k), scale(dir, s));
        let inside = |e: [f64; 3]| angle(pole, e) <= region_deg.to_radians();
        if !(inside(start) && inside(end)) {
            continue;
        }
        layout.push(segment(start, end, start, radius_km));
        if min_clearance_km(layout, radius_km, Some(parent)) >= MIN_CLEARANCE_KM {
            return Some(parent);
        }
        layout.pop();
    }
    None
}

/// Least distance, km, between the drawn lines (each great circle moved
/// sideways by its [`meander_km`]) of any two of `fractures` on a body of
/// `radius_km`, the last one and the fracture `parent` aside when given
/// (a branch and the fracture it leaves); infinite with fewer than two.
pub(super) fn min_clearance_km(
    fractures: &[Fracture],
    radius_km: f64,
    parent: Option<usize>,
) -> f64 {
    let lines: Vec<Vec<[f64; 3]>> = fractures
        .iter()
        .enumerate()
        .map(|(i, f)| drawn_line(f, i, radius_km))
        .collect();
    let last = fractures.len().saturating_sub(1);
    let mut least = f64::INFINITY;
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            if parent == Some(i) && j == last {
                continue;
            }
            for a in lines[i].windows(2) {
                for b in lines[j].windows(2) {
                    least = least.min(segment_distance(a[0], a[1], b[0], b[1]) * radius_km);
                }
            }
        }
    }
    least
}

/// The drawn line of the fracture `f`, number `index`, on a body of
/// `radius_km`: [`LINE_SAMPLES`] points of its great circle moved sideways
/// by [`meander_km`] (its centre alone when it has no length).
pub(super) fn drawn_line(f: &Fracture, index: usize, radius_km: f64) -> Vec<[f64; 3]> {
    let Some(frame) = f.frame(radius_km) else {
        return vec![f.centre()];
    };
    (0..LINE_SAMPLES)
        .map(|i| {
            let along = i as f64 / (LINE_SAMPLES - 1) as f64 - 0.5;
            let (s, k) = (along * frame.span).sin_cos();
            let on = add(scale(frame.c, k), scale(frame.d, s));
            let m = meander_km(index, along, f64::from(f.length_km)) / radius_km;
            add(scale(on, m.cos()), scale(frame.n, m.sin()))
        })
        .collect()
}

/// Least distance between the segments `p0`–`p1` and `q0`–`q1` of space
/// (Ericson 2005, "Real-Time Collision Detection", 5.1.9); a chord of the
/// unit sphere stands for its short arc.
fn segment_distance(p0: [f64; 3], p1: [f64; 3], q0: [f64; 3], q1: [f64; 3]) -> f64 {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let (d1, d2, r) = (sub(p1, p0), sub(q1, q0), sub(p0, q0));
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let eps = EPS;
    let (s, t) = if a <= eps && e <= eps {
        (0.0, 0.0)
    } else if a <= eps {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = dot(d1, r);
        if e <= eps {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            let mut s = if denom > eps {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    let gap = sub(add(p0, scale(d1, s)), add(q0, scale(d2, t)));
    dot(gap, gap).sqrt()
}

#[cfg(test)]
#[path = "geysers_tests.rs"]
mod tests;
