//! The radiative-convective equilibrium that sets the surface temperature
//! (Wiki study 83, decisions of 2026-12-13; issues #757, #850, #1310):
//! Manabe & Strickler's (1964) scheme, each convective region closing its
//! own energy, with the ground's region (eq. 4) finding `T_s` where its
//! own budget balances.
//!
//! *At a held `T_s`* (scheme S1, study 83 §§ 2 and 9): the Λ-iteration of
//! [`super::rce`] (its Anderson mixing, step cap and tolerance), each step
//! followed by a weighted isotonic fit. Each level's virtual surface
//! temperature `T_v = T_s + (T − A) / s`, with `A` the column's adiabat
//! from `T_s` and `s = A / T_s` its sensitivity to `T_s`, must not fall
//! upward; adjacent levels that break it are pooled (pool-adjacent-
//! violators) with weights `λ_i s_i`, each level's Λ diagonal times its
//! sensitivity, so that a step moves a pooled block by its summed gain over
//! its summed weight: at the fixed point every block's gains sum to zero
//! (eq. 5a), every level alone balances (eq. 5b). The block holding the
//! ground is pinned exactly on `A(T_s)`; a block away from the ground
//! follows the adiabat linearised, `T = A + s (T_v − T_s)`. The block
//! layout reads the virtual temperatures within
//! [`RADIATIVE_MARGIN_K`], as [`UpperProfile`] reads "on the adiabat".
//!
//! *`T_s` free* (study 83 § 9, decision 2): a march, then Illinois's
//! regula falsi (Dowell & Jarratt 1971) on `N(T_s)`, the ground's block's
//! own budget (eq. 4 taken literally: the ground's net gain plus its
//! block's air levels' gains), each evaluation a held solve started from
//! the last one's profile. `absorbed − OLR` would also sum every other
//! level's leftover gain under the held tolerance, which grows with the
//! levels (the user's decision of 2026-12-13). Stepping `T_s` inside the
//! Λ-iteration was measured in the probe and failed (§ 9: the layout
//! changed at almost every step).
//!
//! Ported from the study's probe (`probe_s1`, `adjust`, `pav`,
//! `probe_s1_secant`, never committed), with four departures: the
//! sensitivity `s` is the dry adiabat's `A / T_s` (the probe took a
//! central difference of the column's adiabat over 1 K, a span no source
//! gives); the pooling margin is [`RADIATIVE_MARGIN_K`] (the probe's
//! 1e-9 K); [`STEP_CAP_K`] caps the fitted step, not each level's step
//! before the fit (capped first, Earth's top level, asking −23 K, took
//! from its block the energy the fit pools, and the block stalled at
//! −0.037 W/m²); and a search whose bracket closes without balancing the
//! ground's block fails ([`RceFailure::NoSurfaceRoot`]) where the probe
//! returned its last evaluation. `docs/science/radiative-transfer.md`, "The
//! equilibrium with a free surface".

use super::column::{LevelFluxes, Profile, Sweep, SweepWork};
use super::gases::PartialPressures;
use super::rce::{
    ANDERSON_DEPTH, Equilibrium, Heating, LAMBDA_FLOOR_W_M2_K, MAX_ITERATIONS, RESTART_GROWTH,
    RceFailure, STEP_CAP_K, TOLERANCE_FLOOR_W_M2, TOLERANCE_SHARE, gains, mix, resolved,
};
use super::upper::{RADIATIVE_MARGIN_K, UpperProfile};
use crate::units::{DobsonUnit, Kelvin, MetrePerSecondSquared, WattPerSquareMetre};

#[cfg(test)]
#[path = "rce_free_tests.rs"]
mod tests;

/// Calibration: the most held equilibria the search for the surface
/// temperature evaluates, 40: the probe's cap (Wiki study 83 § 9); the
/// most any probe planet took was 20 (#850, 52 bar of CO₂), the Earths 2
/// to 6.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SURFACE_EVALUATIONS: usize = 40;

/// Calibration: the most the march moves the surface temperature in one
/// evaluation, K, 60 (four times [`STEP_CAP_K`]): the probe's (Wiki study
/// 83 § 9); #850 marched from 421 to 437 K.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const MARCH_CAP_K: f64 = 4.0 * STEP_CAP_K;

/// Calibration: the bracket around the surface temperature, K, under
/// which the search stops, 1e-3: the probe's (Wiki study 83 § 9), never
/// reached there before the tolerance on `N`; a hundred
/// times under the climate loop's tolerance on the surface (0.01 K).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SURFACE_BRACKET_K: f64 = 1e-3;

/// A column whose infrared fluxes the equilibrium iterates on: the
/// climate's [`Sweep`], or a test's grey column.
trait Radiator {
    /// The buffers [`Radiator::fluxes`] works in.
    type Work;
    /// Moves level `level` to `t_k`.
    fn set_temperature(&mut self, level: usize, t_k: f64);
    /// The fluxes at every level, into `out`.
    fn fluxes(&self, work: &mut Self::Work, out: &mut LevelFluxes);
}

impl Radiator for Sweep {
    type Work = SweepWork;

    fn set_temperature(&mut self, level: usize, t_k: f64) {
        Sweep::set_temperature(self, level, t_k);
    }

    fn fluxes(&self, work: &mut SweepWork, out: &mut LevelFluxes) {
        Sweep::fluxes(self, work, out);
    }
}

/// A column held at its surface temperature, as S1 solves it: its
/// radiator, its levels from the ground up (pressures, temperatures, the
/// adiabat from `surface_k`) and each level's heating, W/m² (none at the
/// ground).
struct Held<R: Radiator> {
    radiator: R,
    work: R::Work,
    surface_k: f64,
    pressure_bar: Vec<f64>,
    temperature_k: Vec<f64>,
    adiabat_k: Vec<f64>,
    heat_w_m2: Vec<f64>,
}

/// What a held solve ends on.
pub(crate) struct Settled {
    /// The steps it took.
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) iterations: usize,
    /// What leaves the top, W/m².
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) outgoing_w_m2: f64,
    /// The ground's block's budget, W/m² ([`ground_budget`]).
    pub(crate) ground_w_m2: f64,
    /// Its tolerance, W/m².
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) tolerance_w_m2: f64,
    /// What it resolves at each level, K ([`resolved`]).
    pub(crate) resolved_k: Vec<f64>,
    /// The last level of each block, from the ground up.
    pub(crate) ends: Vec<usize>,
    /// Each level's gain, W/m² (none at the ground).
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) gain_w_m2: Vec<f64>,
}

impl<R: Radiator> Held<R> {
    /// Moves level `i` to `t_k`.
    fn set_temperature(&mut self, i: usize, t_k: f64) {
        if t_k != self.temperature_k[i] {
            self.temperature_k[i] = t_k;
            self.radiator.set_temperature(i, t_k);
        }
    }

    /// Each level's sensitivity to the surface temperature,
    /// `s = A / T_s`: a dry adiabat's at a fixed `σ = p / p_s`
    /// (`T = T_s σ^κ`), exact for the grey column's.
    fn sensitivity(&self) -> Vec<f64> {
        self.adiabat_k.iter().map(|a| a / self.surface_k).collect()
    }

    /// The virtual surface temperature of each of `t`,
    /// `T_v = T_s + (t − A) / s`, K.
    fn virtual_k(&self, t: &[f64]) -> Vec<f64> {
        t.iter()
            .zip(&self.adiabat_k)
            .map(|(t, a)| self.surface_k * t / a)
            .collect()
    }

    /// The temperatures `t` after the fit: each block of more than one
    /// level of [`pav`] on its virtual temperatures moved onto the
    /// adiabat at its pooled value, `T = A + s (T_v − T_s)` (the ground's
    /// block on `A` itself), the ground held.
    fn adjust(&self, t: &[f64], weight: &[f64]) -> Vec<f64> {
        let (ends, values) = pav(&self.virtual_k(t), weight, self.surface_k);
        let mut out = t.to_vec();
        let mut lo = 0;
        for (&hi, &v) in ends.iter().zip(&values) {
            if hi > lo {
                for (o, a) in out[lo..=hi].iter_mut().zip(&self.adiabat_k[lo..=hi]) {
                    *o = a * v / self.surface_k;
                }
            }
            lo = hi + 1;
        }
        out[0] = t[0];
        out
    }

    /// The equilibrium at the held surface temperature: the Λ-iteration
    /// of [`super::rce`] with each step fitted ([`Held::adjust`]), until
    /// no block away from the ground gains more than the tolerance in sum
    /// (a level alone counts as a block), or `max_iterations` steps. The
    /// ground's block is not counted: the ground supplies it (Manabe &
    /// Strickler 1964, eq. 4); its budget is returned, the planet
    /// absorbing `absorbed_w_m2` in all ([`ground_budget`]).
    /// `Err(NotConverged)` when the steps run out.
    fn settle(&mut self, absorbed_w_m2: f64, max_iterations: usize) -> Result<Settled, RceFailure> {
        let n = self.pressure_bar.len() - 1;
        let sensitivity = self.sensitivity();
        let mut fluxes = LevelFluxes::default();
        let mut gain = Vec::with_capacity(n + 1);
        // The last temperatures and their steps, the oldest first.
        let mut xs: Vec<Vec<f64>> = Vec::new();
        let mut rs: Vec<Vec<f64>> = Vec::new();
        let mut last = f64::INFINITY;
        let mut tolerance = f64::NAN;
        for iteration in 0..=max_iterations {
            self.radiator.fluxes(&mut self.work, &mut fluxes);
            if iteration == 0 {
                tolerance = (TOLERANCE_SHARE * fluxes.outgoing).max(TOLERANCE_FLOOR_W_M2);
            }
            gains(&fluxes, &self.heat_w_m2, &mut gain);
            let lambda: Vec<f64> = fluxes
                .lambda
                .iter()
                .map(|l| l.max(LAMBDA_FLOOR_W_M2_K))
                .collect();
            let weight: Vec<f64> = lambda
                .iter()
                .zip(&sensitivity)
                .map(|(l, s)| l * s)
                .collect();
            let (ends, _) = pav(
                &self.virtual_k(&self.temperature_k),
                &weight,
                self.surface_k,
            );
            let residual = off_ground_residual(&gain, &ends);
            if residual < tolerance {
                return Ok(Settled {
                    iterations: iteration,
                    outgoing_w_m2: fluxes.outgoing,
                    ground_w_m2: ground_budget(
                        absorbed_w_m2,
                        &self.heat_w_m2,
                        &fluxes,
                        &gain[1..=ends[0]],
                    ),
                    tolerance_w_m2: tolerance,
                    resolved_k: resolved(tolerance, &fluxes.lambda),
                    ends,
                    gain_w_m2: gain,
                });
            }
            if iteration == max_iterations {
                return Err(RceFailure::NotConverged {
                    iterations: iteration,
                    residual_w_m2: residual,
                });
            }
            if residual > RESTART_GROWTH * last {
                xs.clear();
                rs.clear();
            }
            last = residual;
            let x = self.temperature_k.clone();
            let mut target = x.clone();
            for i in 1..=n {
                target[i] += gain[i] / lambda[i];
            }
            let step: Vec<f64> = self
                .adjust(&target, &weight)
                .iter()
                .zip(&x)
                .map(|(a, x)| (a - x).clamp(-STEP_CAP_K, STEP_CAP_K))
                .collect();
            xs.push(x.clone());
            rs.push(step);
            if xs.len() > ANDERSON_DEPTH + 1 {
                xs.remove(0);
                rs.remove(0);
            }
            let next = self.adjust(&mix(&xs, &rs), &weight);
            for i in 1..=n {
                self.set_temperature(i, next[i].clamp(x[i] - STEP_CAP_K, x[i] + STEP_CAP_K));
            }
        }
        unreachable!("the last iteration returns")
    }
}

/// The largest summed gain, W/m², of a block of `ends` that does not
/// hold the ground (a level alone is a block), infinite when a gain is
/// not a number.
fn off_ground_residual(gain: &[f64], ends: &[usize]) -> f64 {
    if gain.iter().any(|g| g.is_nan()) {
        return f64::INFINITY;
    }
    ends.windows(2)
        .map(|w| gain[w[0] + 1..=w[1]].iter().sum::<f64>().abs())
        .fold(0.0, f64::max)
}

/// The budget, W/m², of the ground's block (Manabe & Strickler 1964,
/// eq. 4): the ground's own net gain plus the summed gains `block_gain_w_m2`
/// of its block's air levels. The ground takes the light the air's levels
/// do not, `absorbed_w_m2` less their heating `heat_w_m2` (so the lower
/// half of the lowest layer's heating too), and the infrared of its half
/// of the lowest layer, `−½ (net₀ + net₁)` with `net = F↑ − F↓` (the
/// half-layer the levels' gains leave it, as [`gains`] shares them).
fn ground_budget(
    absorbed_w_m2: f64,
    heat_w_m2: &[f64],
    fluxes: &LevelFluxes,
    block_gain_w_m2: &[f64],
) -> f64 {
    let net = |i: usize| fluxes.up[i] - fluxes.down[i];
    let light = absorbed_w_m2 - heat_w_m2[1..].iter().sum::<f64>();
    // A column of the ground alone sends its infrared out.
    let infrared = if fluxes.up.len() > 1 {
        -0.5 * (net(0) + net(1))
    } else {
        -fluxes.outgoing
    };
    light + infrared + block_gain_w_m2.iter().sum::<f64>()
}

/// Pool-adjacent-violators: the weighted isotonic fit of `tv` (one value
/// per level, the ground first), non-decreasing upward, the ground's value
/// pinned at `ground` (an infinite weight). A level no more than
/// [`RADIATIVE_MARGIN_K`] over the block under it joins it. Returns each
/// block's last level and its value (the weighted mean of its levels, the
/// ground's block `ground`).
fn pav(tv: &[f64], weight: &[f64], ground: f64) -> (Vec<usize>, Vec<f64>) {
    // Each block: its last level, its value, its weight.
    let mut blocks: Vec<(usize, f64, f64)> = Vec::with_capacity(tv.len());
    for (i, (&v, &w)) in tv.iter().zip(weight).enumerate() {
        let mut block = if i == 0 {
            (0, ground, f64::INFINITY)
        } else {
            (i, v, w)
        };
        while let Some(&(_, below, w_below)) = blocks.last() {
            if block.1 > below + RADIATIVE_MARGIN_K {
                break;
            }
            blocks.pop();
            let value = if w_below.is_finite() {
                (below * w_below + block.1 * block.2) / (w_below + block.2)
            } else {
                below
            };
            block = (block.0, value, w_below + block.2);
        }
        blocks.push(block);
    }
    (
        blocks.iter().map(|b| b.0).collect(),
        blocks.iter().map(|b| b.1).collect(),
    )
}

/// The radiative-convective equilibrium whose surface temperature it
/// sets ([`solve_rce_free`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FreeEquilibrium {
    /// The surface temperature at which the ground's block balances
    /// (Manabe & Strickler 1964, eq. 4).
    pub surface: Kelvin,
    /// What the search resolves of it, K: its tolerance on the ground's
    /// block's budget `N` over `|dN/dT_s|` at the root, the slope of its
    /// last secant (a grey body's `4 absorbed / T_s` when the first guess
    /// balances).
    /// Wiki study 83, decision 5.
    pub surface_resolved_k: f64,
    /// The profile of the equilibrium at that surface.
    pub profile: UpperProfile,
    /// The temperature, K, the held solve resolves at each level from the
    /// ground up ([`resolved`]).
    pub resolved_k: Vec<f64>,
    /// The held equilibria the search evaluated.
    pub evaluations: usize,
    /// Whether the ground's block is convective: it holds a level of air
    /// over the ground.
    pub ground_convective: bool,
}

/// [`FreeEquilibrium`] with what the tests read: the ground's block's
/// budget at the root, the search's tolerance on it, and the last held
/// solve.
pub(crate) struct Root {
    pub(crate) equilibrium: FreeEquilibrium,
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) residual_w_m2: f64,
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) tolerance_w_m2: f64,
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) settled: Settled,
}

/// The radiative-convective equilibrium of an air heated by its star that
/// sets its own surface temperature, on the climate's cloudy column:
/// [`solve_rce_free_with`] on [`Profile::CLIMATE`], each held solve at
/// most [`MAX_ITERATIONS`] steps.
///
/// The column of `gases` with the ozone column `ozone`, on a body of
/// surface gravity `gravity`, heated by `heating` (laid onto its layers by
/// pressure, at each surface temperature tried), whose planet absorbs
/// `absorbed` in all (the air's heating, the ground's light and any heat
/// from inside; the ground takes what the air's levels do not): the
/// search starts at `first_guess`, its first column
/// under `previous` or, without one, under the skin `skin`'s profile, as
/// [`super::rce::solve_rce`] starts. `Err(NoAir)` without air,
/// `Err(NotConverged)` when a held solve runs out of steps,
/// `Err(NoSurfaceRoot)` when the search does not balance the ground's
/// block.
///
/// Each held solve radiates its start's water, as
/// [`super::rce::solve_rce`].
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, its heating, its budget and its start"
)]
pub fn solve_rce_free(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    absorbed: WattPerSquareMetre,
    first_guess: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    heating: &Heating,
    previous: Option<&UpperProfile>,
) -> Result<FreeEquilibrium, RceFailure> {
    solve_rce_free_with(
        gases,
        ozone,
        absorbed,
        first_guess,
        skin,
        gravity,
        heating,
        previous,
        Profile::CLIMATE,
        MAX_ITERATIONS,
    )
    .map(|root| root.equilibrium)
}

/// [`solve_rce_free`] on the column `profile` builds, each held solve at
/// most `max_iterations` steps, with what the tests read.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, its heating, its budget, its start and the solve's cap"
)]
pub(crate) fn solve_rce_free_with(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    absorbed: WattPerSquareMetre,
    first_guess: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    heating: &Heating,
    previous: Option<&UpperProfile>,
    profile: Profile,
    max_iterations: usize,
) -> Result<Root, RceFailure> {
    free(
        absorbed.0,
        first_guess.0,
        previous,
        max_iterations,
        |surface_k, start| {
            let e = Equilibrium::start(
                gases,
                ozone,
                Kelvin(surface_k),
                skin,
                gravity,
                heating,
                start,
                profile,
            )?;
            Ok(Held {
                radiator: e.sweep,
                work: SweepWork::new(),
                surface_k,
                pressure_bar: e.pressure_bar,
                temperature_k: e.temperature_k,
                adiabat_k: e.adiabat_k,
                heat_w_m2: e.heat_w_m2,
            })
        },
    )
}

/// One held equilibrium of the search: its surface, the ground's block's
/// budget, its profile and its solve.
struct Evaluation {
    surface_k: f64,
    residual_w_m2: f64,
    profile: UpperProfile,
    settled: Settled,
}

/// The held equilibrium at `surface_k` of the column `held_at` builds
/// under `start`, then `start` moved to its profile.
fn evaluate<R: Radiator>(
    surface_k: f64,
    absorbed_w_m2: f64,
    max_iterations: usize,
    start: &mut Option<UpperProfile>,
    held_at: &mut impl FnMut(f64, Option<&UpperProfile>) -> Result<Held<R>, RceFailure>,
) -> Result<Evaluation, RceFailure> {
    let mut held = held_at(surface_k, start.as_ref())?;
    let settled = held.settle(absorbed_w_m2, max_iterations)?;
    let profile = UpperProfile::new(held.pressure_bar, held.temperature_k, held.adiabat_k)
        .ok_or(RceFailure::LevelsNotFalling)?;
    *start = Some(profile.clone());
    Ok(Evaluation {
        surface_k,
        residual_w_m2: settled.ground_w_m2,
        profile,
        settled,
    })
}

/// The search for the surface temperature (the probe's
/// `probe_s1_secant`): from `first_guess_k`, a march until
/// the ground's block's budget `N` ([`ground_budget`]) changes sign, then
/// Illinois's regula falsi in
/// the bracket, each evaluation a held solve of the column `held_at`
/// builds at a surface temperature under the last evaluation's profile
/// (`previous` first). It stops when `|N|` falls under the tolerance,
/// [`TOLERANCE_SHARE`] of `absorbed` and at least
/// [`TOLERANCE_FLOOR_W_M2`]; `Err(NoSurfaceRoot)` after
/// [`SURFACE_EVALUATIONS`], or when the bracket closes under
/// [`SURFACE_BRACKET_K`] with `|N|` still over it (a step in `N`, no
/// root).
///
/// The first step is `N / (4 absorbed / T_s)` (a grey body's
/// `dOLR/dT_s` where it sends out what it absorbs), at most
/// [`STEP_CAP_K`]; the march then follows its secant, the grey slope again
/// where the secant does not fall, at most [`MARCH_CAP_K`] a step.
fn free<R: Radiator>(
    absorbed_w_m2: f64,
    first_guess_k: f64,
    previous: Option<&UpperProfile>,
    max_iterations: usize,
    mut held_at: impl FnMut(f64, Option<&UpperProfile>) -> Result<Held<R>, RceFailure>,
) -> Result<Root, RceFailure> {
    let tolerance = (TOLERANCE_SHARE * absorbed_w_m2).max(TOLERANCE_FLOOR_W_M2);
    // Definition: a grey body's dN/dT_s, −4 σ T³ = −4 absorbed / T where it
    // sends out what it absorbs.
    let grey_slope = -4.0 * absorbed_w_m2 / first_guess_k;
    let mut start = previous.cloned();
    let mut eval = |t: f64| evaluate(t, absorbed_w_m2, max_iterations, &mut start, &mut held_at);
    let mut b = eval(first_guess_k)?;
    let mut evaluations = 1;
    let mut slope = grey_slope;
    let secant = |a: (f64, f64), b: &Evaluation, slope: f64| {
        let s = (b.residual_w_m2 - a.1) / (b.surface_k - a.0);
        if s.is_finite() && s != 0.0 { s } else { slope }
    };
    let no_root = |evaluations: usize, b: &Evaluation| RceFailure::NoSurfaceRoot {
        evaluations,
        residual_w_m2: b.residual_w_m2,
    };
    // The march, until N changes sign.
    let mut a = (b.surface_k, b.residual_w_m2);
    let mut next = b.surface_k + (-b.residual_w_m2 / grey_slope).clamp(-STEP_CAP_K, STEP_CAP_K);
    while b.residual_w_m2.abs() >= tolerance {
        if evaluations == SURFACE_EVALUATIONS {
            return Err(no_root(evaluations, &b));
        }
        b = eval(next)?;
        evaluations += 1;
        slope = secant(a, &b, slope);
        if (b.residual_w_m2 < 0.0) != (a.1 < 0.0) {
            break;
        }
        let step = -b.residual_w_m2 / if slope < 0.0 { slope } else { grey_slope };
        a = (b.surface_k, b.residual_w_m2);
        next = b.surface_k + step.clamp(-MARCH_CAP_K, MARCH_CAP_K);
    }
    // Illinois's regula falsi in the bracket [a, b], b the last evaluation.
    let mut kept = false;
    while b.residual_w_m2.abs() >= tolerance {
        if evaluations == SURFACE_EVALUATIONS || (b.surface_k - a.0).abs() < SURFACE_BRACKET_K {
            return Err(no_root(evaluations, &b));
        }
        let t = (a.0 * b.residual_w_m2 - b.surface_k * a.1) / (b.residual_w_m2 - a.1);
        let c = eval(t)?;
        evaluations += 1;
        slope = secant((b.surface_k, b.residual_w_m2), &c, slope);
        if (c.residual_w_m2 < 0.0) == (b.residual_w_m2 < 0.0) {
            // The same end kept twice running: halve its N (Illinois).
            if kept {
                a.1 *= 0.5;
            }
            kept = true;
        } else {
            a = (b.surface_k, b.residual_w_m2);
            kept = false;
        }
        b = c;
    }
    Ok(Root {
        equilibrium: FreeEquilibrium {
            surface: Kelvin(b.surface_k),
            surface_resolved_k: tolerance / slope.abs(),
            profile: b.profile,
            resolved_k: b.settled.resolved_k.clone(),
            evaluations,
            ground_convective: b.settled.ends[0] > 0,
        },
        residual_w_m2: b.residual_w_m2,
        tolerance_w_m2: tolerance,
        settled: b.settled,
    })
}
