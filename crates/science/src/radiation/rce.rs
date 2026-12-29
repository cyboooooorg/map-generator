//! The pieces of the upper atmosphere's radiative-convective equilibrium
//! (issue #852, Wiki study 46 § 2) that the equilibrium setting its own
//! surface temperature ([`super::rce_free`]) iterates with: its column's
//! start ([`Equilibrium::start`]), each level's gain ([`gains`]), the
//! Anderson mixing of its steps ([`mix`]), what it resolves
//! ([`resolved`]), the star's heating ([`Heating`]), its settings and its
//! failures.
//!
//! An accelerated Λ-iteration: each step moves every level by its gain
//! (the infrared's flux convergence over the half-layers around it plus
//! its heating) over the diagonal of the Λ operator
//! ([`LevelFluxes::lambda`]), at most [`STEP_CAP_K`], the last
//! [`ANDERSON_DEPTH`] steps mixed as the probe of Wiki study 46 § 2 mixes
//! them (the method is Anderson's mixing, after Anderson 1965, not read).
//! The infrared is the climate's cloudy column's ([`Profile::CLIMATE`],
//! its cloud screen both ways, Wiki study 46 § 9), swept once a step
//! ([`Sweep`]). Newton schemes cost a sweep per level and lost to it
//! (study 46 § 2). Until Wiki study 83 this module solved alone, by
//! Manabe & Wetherald's (1967) adjustment at a held surface temperature,
//! `T = max(T_radiative, adiabat)`; the ground's block of
//! [`super::rce_free`] replaces it. Ported from the
//! study's probe (`column_rce.rs`, never committed: `run_anderson`,
//! `gains`, `solve_dense`, `solve`), with the heating as an argument.

use super::column::{LevelFluxes, Profile, Sweep, column_sweep, column_temperatures, skin_profile};
use super::gases::PartialPressures;
use super::upper::UpperProfile;
use crate::units::{DobsonUnit, Kelvin, MetrePerSecondSquared};

#[cfg(test)]
#[path = "rce_tests.rs"]
mod tests;

/// Calibration: how many past steps the Anderson mixing combines, 3: Wiki
/// study 46 § 2 measured, on Earth, 12 iterations with depth 3 against 26
/// for the plain accelerated Λ-iteration, both converged (the probe's).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(crate) const ANDERSON_DEPTH: usize = 3;

/// Calibration: the most a level moves in one step, K, 15: the probe's
/// cap, Wiki study 46 § 2 ("numerical settings", under which Earth, the
/// M-dwarf Earth, the Earth without O₂, Mars and Titan converged; in the
/// uncommitted probe, `run_anderson(.., 15.0, 60, ..)`). The free
/// surface's search ([`super::rce_free`]) takes it too, as the most its
/// first step and each step of its march move the surface (Wiki study 83
/// § 12; its probe marched at most 7.4 K a step).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(crate) const STEP_CAP_K: f64 = 15.0;

/// Calibration: the equilibrium has converged when no level's gain
/// exceeds this share of the outgoing infrared flux, 1e-4: Wiki study 46
/// § 2 measured that it moves Earth's levels by under 0.4 K against a
/// tolerance of 0.002 W/m² and halves the sweeps (0.025 W/m² on Earth,
/// 1e-4 of the flux on Titan as on Earth). The free surface's search
/// ([`super::rce_free`]) takes the same share of the light the planet
/// absorbs as its tolerance on the ground's block's budget (Wiki study 83
/// § 12).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(crate) const TOLERANCE_SHARE: f64 = 1e-4;

/// Calibration: the least tolerance, W/m², 1e-6: the probe's floor,
/// `(TOLERANCE_SHARE * olr).max(1e-6)` (Wiki study 46 § 2, "numerical
/// settings"), so that an air that sends out next to nothing still has
/// a tolerance a step can meet (far under Earth's 0.024 W/m² and Titan's).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(super) const TOLERANCE_FLOOR_W_M2: f64 = 1e-6;

/// Calibration: the most steps an equilibrium takes before it is said
/// not to converge, 60: the probe's cap, Wiki study 46 § 2 ("numerical
/// settings"; in the uncommitted probe, `run_anderson(.., 15.0, 60, ..)`),
/// five times the 12 Earth took in the probe (7 in this code after #877,
/// from the skin).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(crate) const MAX_ITERATIONS: usize = 60;

/// Calibration: the mixing starts again from the plain step when the
/// largest gain grows past this many times the last one, 1.5: the
/// probe's restart of Wiki study 46 § 2 (it changes the path, not the
/// equilibrium reached).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(super) const RESTART_GROWTH: f64 = 1.5;

/// Calibration: the ridge, (K)², added to the diagonal of the mixing's
/// least-squares system so that two equal past steps leave it solvable,
/// 1e-10: a numerical choice of the probe, Wiki study 46 § 2 ("numerical
/// settings"), far under the squared steps it is added to.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const ANDERSON_RIDGE_K2: f64 = 1e-10;

/// Calibration: the least Λ diagonal, W/m²/K, a step divides by, so that
/// a level that neither emits nor absorbs does not divide by zero, 1e-9:
/// a numerical choice of the probe, Wiki study 46 § 2 ("numerical
/// settings").
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(super) const LAMBDA_FLOOR_W_M2_K: f64 = 1e-9;

/// The temperature, K, the solve leaves undetermined at each level once it
/// stops: `ε_i = tolerance / max(λ_i, LAMBDA_FLOOR_W_M2_K)`, the step it
/// declines to take where a level gains under `tolerance` (W/m²), each
/// level's Λ diagonal `lambda` (W/m²/K) floored as a step divides by it
/// (Wiki study 49 § 6). A diagonal (Jacobi) estimate: it ignores the
/// coupling of the levels through Λ's other terms, so it is not a strict
/// bound.
pub(crate) fn resolved(tolerance_w_m2: f64, lambda: &[f64]) -> Vec<f64> {
    lambda
        .iter()
        .map(|l| tolerance_w_m2 / l.max(LAMBDA_FLOOR_W_M2_K))
        .collect()
}

/// The star's heating of an air, as [`super::albedo::upper_shortwave`]
/// lays it out: `absorbed_w_m2[i]` is absorbed between the interfaces
/// `pressure_bar[i]` and `pressure_bar[i + 1]`, bar, from the ground up
/// (the last interface is the top of the atmosphere, 0). The caller sums
/// [`super::albedo::UpperLight::absorbed`] times each star's absorbed
/// flux. Empty, no heating (a whole deck, no air); a layer without both
/// its interfaces is not read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heating {
    /// The interfaces, bar, from the ground up.
    pub pressure_bar: Vec<f64>,
    /// What each layer between two interfaces absorbs, W/m².
    pub absorbed_w_m2: Vec<f64>,
}

/// Why no equilibrium came out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RceFailure {
    /// No air: the column has no levels.
    NoAir,
    /// The iteration stopped after `iterations` steps with a level still
    /// gaining `residual_w_m2`, over the tolerance ([`TOLERANCE_SHARE`] of
    /// the outgoing flux at the start, at least [`TOLERANCE_FLOOR_W_M2`]).
    NotConverged {
        iterations: usize,
        residual_w_m2: f64,
    },
    /// Two of the column's levels share a pressure (its last step in
    /// ln p rounded to zero), so no profile can be built on them.
    LevelsNotFalling,
    /// The search for the surface temperature of
    /// [`super::rce_free::solve_rce_free`] stopped after `evaluations`
    /// equilibria without one whose ground's block balances (Manabe &
    /// Strickler 1964, eq. 4): the last still gained `residual_w_m2`, over
    /// the search's tolerance.
    NoSurfaceRoot {
        evaluations: usize,
        residual_w_m2: f64,
    },
}

/// An equilibrium being solved: the column's sweep at its current
/// temperatures, its levels' pressures and adiabat, and each level's
/// heating.
pub(super) struct Equilibrium {
    pub(super) sweep: Sweep,
    /// The levels' pressures, bar, from the ground up.
    pub(super) pressure_bar: Vec<f64>,
    /// Their current temperatures, K (the sweep's).
    pub(super) temperature_k: Vec<f64>,
    /// The column's adiabat continued without the skin, K: the floor.
    pub(super) adiabat_k: Vec<f64>,
    /// The star's heating of each level, W/m²: half of each layer around
    /// it, the top level all the air above it; none at the ground.
    pub(super) heat_w_m2: Vec<f64>,
}

impl Equilibrium {
    /// The start of a held solve ([`super::rce_free`]): the column under
    /// `previous`, or
    /// under the skin's profile ([`skin_profile`]) without one (the column
    /// held at the skin where it never reaches it), never under the
    /// adiabat. The column's water is its start's for the whole solve. `Err(NoAir)`
    /// without air.
    #[expect(
        clippy::too_many_arguments,
        reason = "the inputs of one column, its heating and its start"
    )]
    pub(super) fn start(
        gases: &PartialPressures,
        ozone: DobsonUnit,
        surface: Kelvin,
        skin: Kelvin,
        gravity: MetrePerSecondSquared,
        heating: &Heating,
        previous: Option<&UpperProfile>,
        profile: Profile,
    ) -> Result<Equilibrium, RceFailure> {
        let (_, adiabat_k) = column_temperatures(gases, surface.0, 0.0, gravity.0, profile)
            .ok_or(RceFailure::NoAir)?;
        let skin_start;
        let start = match previous {
            Some(previous) => Some(previous),
            None => {
                skin_start = skin_profile(gases, surface, skin, gravity, profile);
                skin_start.as_ref()
            }
        };
        let (sweep, pressure_bar, temperature_k) =
            column_sweep(gases, ozone, surface.0, skin.0, gravity.0, profile, start)
                .ok_or(RceFailure::NoAir)?;
        let heat_w_m2 = per_level(&on_layers(heating, &pressure_bar));
        let mut equilibrium = Equilibrium {
            sweep,
            pressure_bar,
            temperature_k,
            adiabat_k,
            heat_w_m2,
        };
        for i in 1..equilibrium.pressure_bar.len() {
            let t = equilibrium.temperature_k[i].max(equilibrium.adiabat_k[i]);
            equilibrium.set_temperature(i, t);
        }
        Ok(equilibrium)
    }

    /// Moves level `i` to `t_k`.
    fn set_temperature(&mut self, i: usize, t_k: f64) {
        if t_k != self.temperature_k[i] {
            self.temperature_k[i] = t_k;
            self.sweep.set_temperature(i, t_k);
        }
    }

    /// The infrared fluxes at the current temperatures (for the tests).
    #[cfg(test)]
    fn fluxes(&self) -> LevelFluxes {
        let mut fluxes = LevelFluxes::default();
        self.sweep
            .fluxes(&mut super::column::SweepWork::new(), &mut fluxes);
        fluxes
    }
}

/// Each level's gain, W/m², into `gain`: the infrared convergence between
/// the middles of the two layers around it ([`LevelFluxes::middle`]; the
/// top level's up to space) plus its heating `heat_w_m2` (one per level,
/// the ground first); none at the ground, whose temperature is held.
///
/// Until #1505 it took half the convergence of each layer around it, as
/// the probe's `gains`. That mean cancels an error alternating from level
/// to level, as each layer's mean Planck flux does, so the solve could
/// stop on one (Wiki study 107 § 3).
pub(super) fn gains(fluxes: &LevelFluxes, heat_w_m2: &[f64], gain: &mut Vec<f64>) {
    let n = heat_w_m2.len() - 1;
    gain.clear();
    gain.resize(n + 1, 0.0);
    for (i, (g, heat)) in gain.iter_mut().zip(heat_w_m2).enumerate().skip(1) {
        let above = if i < n {
            fluxes.middle[i]
        } else {
            fluxes.outgoing
        };
        *g = fluxes.middle[i - 1] - above + heat;
    }
}

/// The next temperatures from the past ones `xs` and their steps `rs`
/// (the oldest first): the last ones moved by their step, or Anderson's
/// mix of them, the combination that makes the steps' difference least in
/// least squares over the levels above the ground (the probe's).
pub(super) fn mix(xs: &[Vec<f64>], rs: &[Vec<f64>]) -> Vec<f64> {
    let m = xs.len();
    let k = m - 1;
    let (x, r) = (&xs[k], &rs[k]);
    let n = x.len() - 1;
    let mut target: Vec<f64> = (0..=n).map(|i| x[i] + r[i]).collect();
    if m < 2 {
        return target;
    }
    let mut a = vec![0.0; k * k];
    let mut b = vec![0.0; k];
    for i in 0..k {
        for j in 0..k {
            let s: f64 = (1..=n).map(|c| (r[c] - rs[i][c]) * (r[c] - rs[j][c])).sum();
            a[i * k + j] = s + if i == j { ANDERSON_RIDGE_K2 } else { 0.0 };
        }
        b[i] = (1..=n).map(|c| (r[c] - rs[i][c]) * r[c]).sum();
    }
    solve_dense(&mut a, &mut b, k);
    for (c, t) in target.iter_mut().enumerate() {
        let base = x[c] + r[c];
        *t = base
            - (0..k)
                .map(|j| b[j] * (base - (xs[j][c] + rs[j][c])))
                .sum::<f64>();
    }
    target
}

/// Solves `a x = b` for the `m × m` matrix `a` (row-major) by Gaussian
/// elimination with partial pivoting, `x` into `b`.
fn solve_dense(a: &mut [f64], b: &mut [f64], m: usize) {
    for c in 0..m {
        let mut p = c;
        for r in c + 1..m {
            if a[r * m + c].abs() > a[p * m + c].abs() {
                p = r;
            }
        }
        if p != c {
            for k in 0..m {
                a.swap(c * m + k, p * m + k);
            }
            b.swap(c, p);
        }
        let d = a[c * m + c];
        for r in c + 1..m {
            let f = a[r * m + c] / d;
            if f != 0.0 {
                for k in c..m {
                    a[r * m + k] -= f * a[c * m + k];
                }
                b[r] -= f * b[c];
            }
        }
    }
    for c in (0..m).rev() {
        let mut s = b[c];
        for k in c + 1..m {
            s -= a[c * m + k] * b[k];
        }
        b[c] = s / a[c * m + c];
    }
}

/// The heating, W/m², of each layer of the column whose levels are at
/// `pressure_bar` (from the ground up), the air above its top level last:
/// each layer of `heating` shared among them by the pressure they have in
/// common, its total kept (the shortwave's interfaces are the column's
/// levels and its cloud tops). A layer with no pressure in common with
/// the column (no thickness, or under its ground) goes whole to the one
/// that holds its top.
fn on_layers(heating: &Heating, pressure_bar: &[f64]) -> Vec<f64> {
    let n = pressure_bar.len() - 1;
    let bound = |j: usize| if j <= n { pressure_bar[j] } else { 0.0 };
    let mut q = vec![0.0; n + 1];
    for (k, &absorbed) in heating.absorbed_w_m2.iter().enumerate() {
        let (Some(&high), Some(&low)) =
            (heating.pressure_bar.get(k), heating.pressure_bar.get(k + 1))
        else {
            break;
        };
        let common = |j: usize| (high.min(bound(j)) - low.max(bound(j + 1))).max(0.0);
        let total: f64 = (0..=n).map(common).sum();
        if total > 0.0 {
            for (j, layer) in q.iter_mut().enumerate() {
                *layer += absorbed * common(j) / total;
            }
        } else {
            let j = (0..=n).find(|&j| high >= bound(j + 1)).unwrap_or(n);
            q[j] += absorbed;
        }
    }
    q
}

/// Each level's share of the layers' heating `q` (the air above the top
/// last): half of each layer around it, the top level all the air above
/// it, the ground none (the probe's `per_level`).
fn per_level(q: &[f64]) -> Vec<f64> {
    let n = q.len() - 1;
    let mut heat = vec![0.0; n + 1];
    for i in 1..=n {
        heat[i] = 0.5 * q[i - 1] + if i < n { 0.5 * q[i] } else { q[n] };
    }
    heat
}
