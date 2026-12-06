//! The annual-mean diffusive energy balance of a planet by latitude, with
//! a step co-albedo at the edge of its ice sheets: the anomaly of each Legendre mode
//! about the global mean, the mean at which the edge sits at a latitude,
//! the stable branch of edges and the edge at a given mean.
//!
//! Source: North, Cahalan & Coakley 1981 (*Rev. Geophys. Space Phys.* 19,
//! 91; NCC81), eq. 22–31 and 37, in `x = sin φ`:
//!
//! ```text
//! −d/dx [ D (1 − x²) dT/dx ] + A + B T = Q S(x) a(x, x_s)
//! Tₙ = Q Hₙ(x_s) / (n(n + 1) D + B),
//! Hₙ(x_s) = (2n + 1) ∫₀¹ Pₙ S a dx,          (eq. 28–30)
//! ```
//!
//! for the even modes `n ≥ 2`; the global mean `T₀` does not depend on `D`
//! (eq. 31) and is the solver's, given. The line solves
//! `T₀ + Σₙ Tₙ(s(x_s)) Pₙ(x_s) = T_ice` (eq. 37 with the mean given
//! instead of `Q`), `s(x_s)` the sheets' edge under the line
//! ([`Annual::reach`]; `x_s` itself with water enough, #1018). Study 42 of the Wiki, § 1 and § 5; reader's page
//! `docs/science/energy-balance-climate.md`, "One equation, mode by mode"
//! and "The ice line".

use super::insolation::{AnnualInsolation, legendre};
use crate::surface::ICE_LINE_TEMPERATURE;
use crate::units::{Fraction, Kelvin, WattPerSquareMetre, WattPerSquareMetreKelvin};

/// Definition: the even Legendre modes of the shape, 2, 4 and 6 (plan of
/// #796): the truncation [`super::diffusion::D_E`] is fitted in. NCC81:
/// "the series (25) converges rapidly".
pub const SHAPE_MODES: [usize; 3] = [2, 4, 6];

/// Definition: the intervals of the scan of [`Annual::branch`], equal in
/// the edge `x_s` from the equator to the pole.
pub const BRANCH_GRID: usize = 64;

/// Definition: the halvings of a bisection, down to the precision of an
/// `f64` on an interval of the scan.
const HALVINGS: usize = 52;

/// Definition: the step in `x_s` of the centred difference that gives the
/// slope `dT₀/dx_s` while a turning point is refined.
const SLOPE_STEP: f64 = 1e-7;

/// The annual-mean energy balance of a planet: the global insolation `q`
/// (W m⁻², `S₀/4` over the orbit's year), the damping `b` (the slope of
/// the outgoing longwave at the mean), the diffusion `d`
/// ([`super::diffusion::diffusion`]) and the two co-albedos (1 − albedo),
/// `free` where the ground has no ice and `ice` where it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Annual {
    /// Global-mean insolation, W m⁻².
    pub q: WattPerSquareMetre,
    /// Damping of the outgoing longwave, `B = dOLR/dT`.
    pub b: WattPerSquareMetreKelvin,
    /// Diffusion coefficient `D`.
    pub d: WattPerSquareMetreKelvin,
    /// Co-albedo where the ground is free of ice.
    pub free: Fraction,
    /// Co-albedo under ice.
    pub ice: Fraction,
    /// The share of the sphere its water's ice sheets can cover at most
    /// (`surface::ice_reach`; 1 for a planet with water enough): the ice,
    /// and so the step of the co-albedo, stops there (#1018).
    pub reach: Fraction,
}

/// Where a planet's ice forms: polar caps (`|x| > x_s`), where the annual
/// insolation leaves the poles coldest, or an equatorial belt
/// (`|x| < x_s`), where it leaves the equator coldest (past about 54°
/// of tilt; Rose, Cronin & Bitz 2017).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Ice at the poles, poleward of the edge.
    Cap,
    /// Ice about the equator, equatorward of the edge.
    Belt,
}

/// The stable branch of edges ([`Annual::branch`]): its two turning
/// points, each as the edge `x_s` and the mean `T₀` at which the edge
/// sits there, and the orientation of the ice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Branch {
    /// The branch's coldest end, the lowest mean with partial ice: below
    /// it the planet is white (as far as its water reaches; with little
    /// water the line is global there, at `x_s = 0`).
    pub covered: (Fraction, Kelvin),
    /// The branch's warmest end, the highest mean with ice: above it the
    /// planet keeps none.
    pub free: (Fraction, Kelvin),
    /// Caps or belt.
    pub orientation: Orientation,
}

/// The edge of the ice, as `x_s = sin φ_s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// No ice.
    None,
    /// Polar caps poleward of `x_s`.
    Cap(f64),
    /// An equatorial belt equatorward of `x_s`.
    Belt(f64),
    /// Ice everywhere.
    Global,
}

/// The ice of a planet at a mean ([`Annual::extent`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IceExtent {
    /// The ice's share of the surface.
    pub share: Fraction,
    /// The ice's share of the annual light, `∫_ice S dx` over `[0, 1]`.
    pub sunlit: Fraction,
    /// Where its edge is.
    pub edge: Edge,
}

/// The ice of a planet whose water may not reach as far as its climate
/// would ice ([`Annual::ice`]; #1018, study 60 of the Wiki).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnualIce {
    /// Its ice sheets: the extent of its balance as far as its water
    /// reaches, at the coldest end of the profile.
    pub sheets: IceExtent,
    /// The profile's ice line: where the annual-mean profile under the
    /// sheets crosses [`ICE_LINE_TEMPERATURE`]. The sheets' edge when the
    /// water reaches as far as the extent.
    pub line: Edge,
}

impl Annual {
    /// Where the ice forms under `ins`: at the coldest end of the
    /// ice-free profile, the poles ([`Orientation::Cap`]) or the equator
    /// ([`Orientation::Belt`]).
    pub fn orientation(&self, ins: &AnnualInsolation) -> Orientation {
        let edge = 1.0;
        let free = |x: f64| self.anomaly(edge, x, Orientation::Cap, ins);
        if free(1.0) <= free(0.0) {
            Orientation::Cap
        } else {
            Orientation::Belt
        }
    }

    /// The anomaly `Tₙ = Q Hₙ(x_s) / (n(n + 1) D + B)` of the even mode
    /// `n` of the shape (2, 4 or 6, [`SHAPE_MODES`]) with the co-albedo's
    /// edge (the sheets') at `s`
    /// (NCC81 eq. 28–30). With `D = 0` it is the local balance `Q Hₙ / B`.
    /// The forcing `Hₙ` is taken over one hemisphere and doubled, which
    /// holds for the modes symmetric about the equator only.
    ///
    /// # Panics
    ///
    /// When `n` is not one of [`SHAPE_MODES`]: mode 0 is the mean, and
    /// an odd mode's annual forcing is not one hemisphere's.
    pub fn mode(&self, n: usize, s: Fraction, ins: &AnnualInsolation) -> Kelvin {
        assert!(
            SHAPE_MODES.contains(&n),
            "an even mode of the shape, 2 to 6, not {n}"
        );
        Kelvin(self.mode_at(n, s.get(), self.orientation(ins), ins))
    }

    /// The anomaly of the profile at `x = sin φ` with the co-albedo's edge
    /// (the sheets') at `s`,
    /// over [`SHAPE_MODES`]: `Σₙ Tₙ(x_s) Pₙ(x)`, of zero global mean.
    pub fn shape(&self, s: Fraction, x: f64, ins: &AnnualInsolation) -> Kelvin {
        Kelvin(self.anomaly(s.get(), x, self.orientation(ins), ins))
    }

    /// `T₀(s)`: the global mean at which the ice line sits at `s`, where
    /// the profile crosses [`ICE_LINE_TEMPERATURE`] (NCC81 eq. 37), the
    /// co-albedo stepping at the sheets' edge under it ([`Annual::reach`]).
    pub fn mean_at(&self, s: Fraction, ins: &AnnualInsolation) -> Kelvin {
        Kelvin(self.mean_on(s.get(), self.orientation(ins), ins))
    }

    /// The stable branch of edges and its turning points. Definition (the
    /// branch rule, study 42 § 5): the edge is the root on the branch
    /// where the mean rises as the ice retreats (`dT₀/dx_s > 0` for caps,
    /// `< 0` for a belt), between the lowest and the highest `T₀`; the
    /// other root, when the water reaches past it, a large ice cover
    /// where the mean falls as the ice retreats, is the unstable branch of
    /// every Budyko–Sellers model (NCC81 § 2). `T₀` is scanned on [`BRANCH_GRID`] intervals of `x_s`
    /// and each turning point refined by bisection on the sign of its
    /// slope.
    pub fn branch(&self, ins: &AnnualInsolation) -> Branch {
        let orientation = self.orientation(ins);
        let mean = |x: f64| self.mean_on(x, orientation, ins);
        let node = |j: usize| j as f64 / BRANCH_GRID as f64;
        let means: Vec<f64> = (0..=BRANCH_GRID).map(|j| mean(node(j))).collect();
        let (mut low, mut high) = (0, 0);
        for (j, value) in means.iter().enumerate() {
            if *value < means[low] {
                low = j;
            }
            if *value > means[high] {
                high = j;
            }
        }
        let bracket = |j: usize| (node(j.saturating_sub(1)), node((j + 1).min(BRANCH_GRID)));
        let covered = refine(&mean, bracket(low), -1.0);
        let free = refine(&mean, bracket(high), 1.0);
        Branch {
            covered: (share(covered), Kelvin(mean(covered))),
            free: (share(free), Kelvin(mean(free))),
            orientation,
        }
    }

    /// The ice sheets at the global mean `mean` ([`Annual::ice`]): the
    /// line is the root of `T₀(x_s) = mean` on the stable branch
    /// ([`Annual::branch`]), by bisection; ice everywhere below the
    /// branch, none above it; the sheets are the line's extent as far as
    /// the water reaches.
    ///
    /// Between the mean at which an ice-free planet starts to exist (its
    /// coldest line at the ice-line temperature with no ice) and the
    /// branch's maximum, both states exist; the branch rule keeps the ice
    /// (the user's ruling, study 42, § 10). A departure: the model has no
    /// memory of the climate it comes from, so it shows no hysteresis
    /// between an ice-free state and a small cap or belt. The band is
    /// 0.1 K wide on Earth (292.62 to 292.71 K, the cusp of the step
    /// albedo) and 2.9 K at a 90° tilt (276.37 to 279.24 K, belts under
    /// 17 % being unstable: Rose, Cronin & Bitz 2017's small ice-belt
    /// instability).
    pub fn extent(&self, mean: Kelvin, ins: &AnnualInsolation) -> IceExtent {
        self.ice(mean, ins).sheets
    }

    /// Its ice at `mean` under `ins`: the profile's ice line, found as
    /// [`Annual::extent`] says, and the ice sheets under it, as far as its
    /// water reaches ([`Annual::reach`]).
    ///
    /// Limited water is cold-trapped in the coldest regions (Leconte et
    /// al. 2013, § 4; Turbet et al. 2016, § 3), which the annual-mean
    /// temperature ranks first (Wordsworth et al. 2013, § 3.2.2): when
    /// the line lies past the reach, the sheets are one region of area
    /// `reach` at the colder end of the profile, caps `Cap(1 − reach)` or
    /// a belt `Belt(reach)`, and the rest of the region under the line is
    /// bare, cold ground. The co-albedo steps at the sheets' edge, not at
    /// the line ([`Annual::mean_at`]), so the ice-albedo feedback stops
    /// with the water: the branch, its turning points and the line all
    /// follow from it. With water enough the sheets are the line's
    /// extent, bit for bit.
    pub fn ice(&self, mean: Kelvin, ins: &AnnualInsolation) -> AnnualIce {
        let branch = self.branch(ins);
        let orientation = branch.orientation;
        let line = if mean.0 < branch.covered.1.0 {
            Edge::Global
        } else if mean.0 > branch.free.1.0 {
            Edge::None
        } else {
            let (mut cold, mut warm) = (branch.covered.0.get(), branch.free.0.get());
            for _ in 0..HALVINGS {
                let middle = 0.5 * (cold + warm);
                if self.mean_on(middle, orientation, ins) < mean.0 {
                    cold = middle;
                } else {
                    warm = middle;
                }
            }
            let edge = 0.5 * (cold + warm);
            match orientation {
                Orientation::Cap => Edge::Cap(edge),
                Orientation::Belt => Edge::Belt(edge),
            }
        };
        AnnualIce {
            sheets: self.sheets(line, orientation, ins),
            line,
        }
    }

    /// The ice sheets under the ice line `line`: the region the line
    /// encloses, cut to [`Annual::reach`] at its colder end, with the
    /// exact moment of the annual light over it.
    fn sheets(&self, line: Edge, orientation: Orientation, ins: &AnnualInsolation) -> IceExtent {
        let x = match (line, orientation) {
            (Edge::None, _) => {
                let none = share(0.0);
                return IceExtent {
                    share: none,
                    sunlit: none,
                    edge: Edge::None,
                };
            }
            (Edge::Global, _) if self.reach.get() >= 1.0 => {
                let all = share(1.0);
                return IceExtent {
                    share: all,
                    sunlit: all,
                    edge: Edge::Global,
                };
            }
            (Edge::Global, Orientation::Cap) => 0.0,
            (Edge::Global, Orientation::Belt) => 1.0,
            (Edge::Cap(x) | Edge::Belt(x), _) => x,
        };
        let s = self.sheet(x, orientation);
        let (area, light, edge) = match orientation {
            Orientation::Cap => (1.0 - s, ins.moment(0, s, 1.0), Edge::Cap(s)),
            Orientation::Belt => (s, ins.moment(0, 0.0, s), Edge::Belt(s)),
        };
        IceExtent {
            share: share(area),
            sunlit: share(light),
            edge: if area > 0.0 { edge } else { Edge::None },
        }
    }

    /// The edge of the sheets under an ice line at `x`: the line itself,
    /// or the edge of a region of area [`Annual::reach`] at the colder end
    /// when the line lies past it.
    fn sheet(&self, x: f64, orientation: Orientation) -> f64 {
        let r = self.reach.get();
        match orientation {
            Orientation::Cap => x.max(1.0 - r),
            Orientation::Belt => x.min(r),
        }
    }

    /// `n(n + 1) D + B`, the damping of mode `n` (NCC81 eq. 28).
    pub(super) fn damping(&self, n: usize) -> f64 {
        (n * (n + 1)) as f64 * self.d.0 + self.b.0
    }

    /// `Hₙ(x_s)`, NCC81 eq. 29, for a step co-albedo at `edge`.
    fn forcing(
        &self,
        n: usize,
        edge: f64,
        orientation: Orientation,
        ins: &AnnualInsolation,
    ) -> f64 {
        let (inner, outer) = match orientation {
            Orientation::Cap => (self.free.get(), self.ice.get()),
            Orientation::Belt => (self.ice.get(), self.free.get()),
        };
        (2 * n + 1) as f64 * (inner * ins.moment(n, 0.0, edge) + outer * ins.moment(n, edge, 1.0))
    }

    /// `Tₙ`, K.
    fn mode_at(
        &self,
        n: usize,
        edge: f64,
        orientation: Orientation,
        ins: &AnnualInsolation,
    ) -> f64 {
        self.q.0 * self.forcing(n, edge, orientation, ins) / self.damping(n)
    }

    /// `Σₙ Tₙ(x_s) Pₙ(x)` over [`SHAPE_MODES`], K.
    fn anomaly(&self, edge: f64, x: f64, orientation: Orientation, ins: &AnnualInsolation) -> f64 {
        SHAPE_MODES
            .iter()
            .map(|&n| self.mode_at(n, edge, orientation, ins) * legendre(n, x))
            .sum()
    }

    /// `T₀(x_s)`, K: the mean at which the line sits at `edge`, the
    /// co-albedo stepping at the sheets' edge ([`Annual::sheet`]).
    fn mean_on(&self, edge: f64, orientation: Orientation, ins: &AnnualInsolation) -> f64 {
        ICE_LINE_TEMPERATURE.0 - self.anomaly(self.sheet(edge, orientation), edge, orientation, ins)
    }
}

/// `x` in `[0, 1]` as a [`Fraction`] (a rounding past either end is
/// clamped).
fn share(x: f64) -> Fraction {
    Fraction::new(x.clamp(0.0, 1.0)).unwrap_or_else(|| unreachable!("a finite share"))
}

/// The turning point of `mean` in `(low, high)`, a maximum for `sign`
/// 1 and a minimum for −1: a bisection on the sign of the centred slope,
/// or the end of the bracket where the slope does not change sign there.
fn refine(mean: &impl Fn(f64) -> f64, (low, high): (f64, f64), sign: f64) -> f64 {
    let slope = |x: f64| {
        let (a, b) = ((x - SLOPE_STEP).max(0.0), (x + SLOPE_STEP).min(1.0));
        sign * (mean(b) - mean(a)) / (b - a)
    };
    if slope(low) <= 0.0 {
        return low;
    }
    if slope(high) >= 0.0 {
        return high;
    }
    let (mut rising, mut falling) = (low, high);
    for _ in 0..HALVINGS {
        let middle = 0.5 * (rising + falling);
        if slope(middle) > 0.0 {
            rising = middle;
        } else {
            falling = middle;
        }
    }
    0.5 * (rising + falling)
}

#[cfg(test)]
#[path = "annual_tests.rs"]
mod tests;
