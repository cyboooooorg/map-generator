//! The radiative-convective equilibrium that sets the surface temperature
//! (Wiki study 83, decisions of 2026-12-13; issues #757, #850, #1310):
//! Manabe & Strickler's (1964) scheme, each convective region closing its
//! own energy, with the ground's region (eq. 4) finding `T_s` where its
//! own budget balances.
//!
//! *At a held `T_s`* (scheme S1, study 83 §§ 2 and 9, as Wiki study 83
//! § 12 restricts it): the Λ-iteration of [`super::rce`] (its Anderson
//! mixing, step cap and tolerance), each step followed by a weighted
//! isotonic fit that finds the ground's block. Each level's virtual
//! surface temperature `T_v = T_s + (T − A) / s`, with `A` the column's
//! adiabat from `T_s` and `s = A / T_s` its sensitivity to `T_s`, must
//! not fall upward; adjacent levels that break it are pooled
//! (pool-adjacent-violators) with weights `λ_i s_i`, each level's Λ
//! diagonal times its sensitivity, the ground's value pinned at `T_s`.
//! The ground's block reaches at least the highest level at or under
//! `A(T_s)` ([`floored_top`], konrad's `HardAdjustment`; Kluft et al.
//! 2019; the user's decision of 2026-12-15, Wiki study 83 § 17), and is
//! set on `A(T_s)` (eq. 4: the ground supplies it), a warmer radiative
//! level under that top too; every level above it is radiative and
//! balances alone (eq. 5b). `solve_rce`'s floor, `T = max(T_radiative,
//! A)`, left a run of floored levels over a radiative layer whose loss
//! the floor made up with heat no budget counted: `N` stepped by 12 to
//! 28 W/m² where the layout changed (study 83 § 17). No block away from
//! the ground is pooled: on Earth the fit pooled the mesosphere from
//! 9.2e-4 bar up, where the ground's adiabat has reached CO₂'s frost
//! line, and bent a stable radiative layer. The fit reads the virtual
//! temperatures within [`RADIATIVE_MARGIN_K`], as [`UpperProfile`] reads
//! "on the adiabat". The rule merges a convective region over a stable
//! layer, #850's, into the ground's block, its stable layer set on the
//! adiabat: the boundary placed between levels that would keep it
//! (Robinson & Catling 2012) is #1365.
//!
//! *Regions cut off from the ground* (study 83 § 2, #1333): read on the
//! equilibrium the search ends on, not fitted. Level `i + 1` belongs
//! to level `i`'s convective region when it is no warmer than the column's
//! own adiabat continued from level `i` ([`continued_adiabat`], the step
//! the column takes up its adiabat), within [`RADIATIVE_MARGIN_K`]: Manabe
//! & Strickler's (1964, § 2b) lapse-rate criterion with the column's
//! adiabat for their critical lapse rate. The levels linked upward from
//! the ground's block continue its region; a region above them is cut off
//! ([`FreeEquilibrium::detached`]) when one of its levels sits on its
//! floor, the ground's adiabat, which then feeds it (study 82's defect;
//! the user's decisions of 2026-12-14, study 83 § 13). With the ground's
//! block reaching the highest floored level, no level above it is on its
//! floor and the flag is never set (study 83 § 17). Earth's mesosphere,
//! under the virtual-temperature rule a block, is not one: its lapse rate
//! is under the adiabat's continued from its own levels.
//!
//! *`T_s` free* (study 83 § 9, decision 2): a march, then regula falsi
//! with the Illinois rule (Dowell & Jarratt 1971), in the variant of
//! [`crate::balance::regula_falsi`] (the end kept is halved from its
//! second retention running), on `N(T_s)`, the ground's block's own
//! budget (eq. 4 taken literally: the ground's net gain plus its block's
//! air levels' gains), each evaluation a held solve started from the
//! search's own start and radiating the gases at the surface it tries
//! (the user's decisions of 2026-12-14, study 83 § 14); the light absorbed
//! and the air's heating stay the caller's. `absorbed − OLR`
//! would also sum every other level's leftover gain under the held
//! tolerance, which grows with the levels. Stepping `T_s` inside the
//! Λ-iteration was measured in the probe and failed (§ 9: the layout
//! changed at almost every step). Started from the last evaluation's
//! profile, a held solve stopped in 0 to 3 steps on a budget about
//! 1.5 W/m² off its own start's (false sign changes); with the gases held
//! at one surface's (the pass's), the column turns saturated under their
//! water's dew point and `N` jumps there by 14 to 15.5 W/m² on 20 to 160
//! levels a decade (§ 14, the Earth without O₂), 17.5 W/m² on the tests'
//! Earth at 20 levels (−1.7 to +15.8 W/m²).
//!
//! *Two lags, kept* (the user's decisions of 2026-12-14). A held solve
//! keeps its start's water aloft: from the skin's profile, whose cold trap
//! sits at the skin (214 K on the tests' Earth, against 204 K once
//! settled), the stratosphere holds about 1.8 times the water, `N` is
//! 1.48 W/m² higher and the root 0.6 K warm (290.81 against 290.18 K).
//! It is not a loose stop: a held stop a hundred times tighter leaves
//! 0.597 K. Restarted from the last search's profile, as each pass of the
//! climate's loop starts, the root settles in 2 to 3 searches (290.189 K;
//! 290.206 K with the stop a hundred times tighter). And the light
//! absorbed and the air's heating stay the caller's, set once per pass:
//! following them at each surface tried would cost about 40 % per
//! evaluation (37.5 ms an `upper_shortwave` against 96 ms a held solve).
//!
//! Ported from the study's probe (`probe_s1`, `adjust`, `pav`,
//! `probe_s1_secant`, never committed), with ten departures (Wiki study
//! 83 §§ 12, 14 and 17): the pooling margin is [`RADIATIVE_MARGIN_K`] (the
//! probe's 1e-9 K), in the plan the user approved; and, the user's
//! decisions of 2026-12-13, the sensitivity `s` is the dry adiabat's
//! `A / T_s` (the probe took a central difference of the column's adiabat over 1 K, a
//! span no source gives); [`STEP_CAP_K`] caps the fitted step, not each
//! level's step before the fit (capped first, the top level of Earth's
//! mesospheric block asked −23 K, kept −15 K, and the block, losing the
//! energy the fit pools, stalled at −0.0366 W/m²); a search whose bracket
//! closes without balancing the ground's block fails
//! ([`RceFailure::NoSurfaceRoot`]) where the probe returned its last
//! evaluation; `N` is the ground's block's budget, not `absorbed − OLR`;
//! only the ground's block is pooled; that block reaches the highest
//! level at or under `A` (konrad's `contop`, the user's decision of
//! 2026-12-15), where the probe floored the levels over it on `A`;
//! the march steps at most [`STEP_CAP_K`] (the probe's four times
//! it); and, the user's decisions of 2026-12-14, each held solve starts
//! from the search's start and radiates the gases at the surface it
//! tries (the probe chained the starts and held the gases).
//! `docs/science/radiative-transfer.md`, "The equilibrium with a free
//! surface".

use super::column::{LevelFluxes, Profile, Sweep, SweepWork, continued_adiabat};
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
/// temperature evaluates, 40: the probe's cap (Wiki study 83 §§ 9 and
/// 12). The most a probe search took was 20, on #850 (52 bar of CO₂) at
/// 80 levels a decade, a search that ended on [`SURFACE_BRACKET_K`] with
/// `N` = −0.71 W/m²; the others took 2 to 6 on the Earths, 2 to 3 on
/// Mars, 3 to 8 on Titan, 5 to 11 on #850 at 20, 40 and 160 levels.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SURFACE_EVALUATIONS: usize = 40;

/// Calibration: the bracket around the surface temperature, K, under
/// which the search stops, 1e-3: the probe's (Wiki study 83 §§ 9 and 12),
/// reached once there, in #850's search at 80 levels a decade (`N` still
/// −0.71 W/m²); a hundred times under the climate loop's tolerance on the
/// surface (0.01 K).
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
    /// The top level of the ground's block (0: the ground alone).
    pub(crate) ground_top: usize,
    /// Each level's temperature, K, from the ground up.
    pub(crate) temperature_k: Vec<f64>,
    /// The floor of each level, K: the column's adiabat from the surface.
    pub(crate) adiabat_k: Vec<f64>,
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

    /// The top level of the ground's block at the temperatures `t` (0: the
    /// ground alone): the higher of the block [`pav`] gives their virtual
    /// temperatures and the highest level at or under the adiabat
    /// ([`floored_top`]).
    fn ground_top(&self, t: &[f64], weight: &[f64]) -> usize {
        pav(&self.virtual_k(t), weight, self.surface_k).0[0].max(floored_top(t, &self.adiabat_k))
    }

    /// The temperatures `t` after the fit: the ground's block
    /// ([`Held::ground_top`]) on the adiabat, the levels above it, all
    /// warmer than the adiabat, kept; the ground held.
    fn adjust(&self, t: &[f64], weight: &[f64]) -> Vec<f64> {
        let top = self.ground_top(t, weight);
        let mut out = t.to_vec();
        out[1..=top].copy_from_slice(&self.adiabat_k[1..=top]);
        out[0] = t[0];
        out
    }

    /// The equilibrium at the held surface temperature: the Λ-iteration
    /// of [`super::rce`] with each step fitted ([`Held::adjust`]), until
    /// no level above the ground's block, all of them radiative, gains or
    /// loses more than the tolerance, or `max_iterations` steps. The ground's
    /// block is not counted: the ground supplies it (Manabe & Strickler
    /// 1964, eq. 4); its budget is returned, the planet absorbing
    /// `absorbed_w_m2` in all ([`ground_budget`]).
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
            let top = self.ground_top(&self.temperature_k, &weight);
            let residual = off_ground_residual(&gain, top);
            if residual < tolerance {
                return Ok(Settled {
                    iterations: iteration,
                    outgoing_w_m2: fluxes.outgoing,
                    ground_w_m2: ground_budget(
                        absorbed_w_m2,
                        &self.heat_w_m2,
                        &fluxes,
                        &gain[1..=top],
                    ),
                    tolerance_w_m2: tolerance,
                    resolved_k: resolved(tolerance, &fluxes.lambda),
                    ground_top: top,
                    temperature_k: self.temperature_k.clone(),
                    adiabat_k: self.adiabat_k.clone(),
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

/// The largest gain or loss, W/m², of a level above the ground's block,
/// whose top is level `top` (every one of them radiative,
/// [`floored_top`]); infinite when a gain is not a number.
fn off_ground_residual(gain: &[f64], top: usize) -> f64 {
    if gain.iter().any(|g| g.is_nan()) {
        return f64::INFINITY;
    }
    gain[top + 1..].iter().fold(0.0, |r: f64, g| r.max(g.abs()))
}

/// The highest level of `temperature_k` (the ground first, not counted) at
/// or under its adiabat `adiabat_k` within [`RADIATIVE_MARGIN_K`], 0 for
/// none: konrad's `HardAdjustment` (Kluft et al. 2019; `contop` in its
/// `convective_profile`, `konrad/convection.py`) sets every level up to
/// the highest one where the adiabat from the surface is warmer than the
/// radiative temperature on that adiabat, a warmer radiative level under it
/// too. The ground's block reaches it (the user's decision of 2026-12-15,
/// Wiki study 83 § 17): a level floored on the adiabat over a radiative
/// layer would be warmed by a heat no budget counts, 12 to 28 W/m² in the
/// steps of `N` that study measured.
fn floored_top(temperature_k: &[f64], adiabat_k: &[f64]) -> usize {
    (1..temperature_k.len())
        .rev()
        .find(|&i| temperature_k[i] <= adiabat_k[i] + RADIATIVE_MARGIN_K)
        .unwrap_or(0)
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

/// Whether the levels at `temperature_k`, from the ground up, hold a
/// convective region cut off from the ground's block, whose top is level
/// `ground_top` (never on an equilibrium, whose block reaches the highest
/// floored level, [`floored_top`]): Manabe & Strickler's (1964, § 2b) convective layer not
/// touching the ground, read as Wiki study 83 § 2 does. Level `i + 1`
/// belongs to the region of level `i` when it is no warmer than
/// `continued_k[i]`, the column's adiabat continued from level `i` to it
/// ([`continued_adiabat`]), within [`RADIATIVE_MARGIN_K`]; a region is a
/// run of two levels or more so linked. The levels linked upward from
/// `ground_top` belong to the ground's region (the user's decision of
/// 2026-12-14: a level that continues the ground's adiabat is not cut
/// off). A region above them counts as cut off only when one of its
/// levels sits on its floor `floor_k` (the ground's adiabat, within
/// [`RADIATIVE_MARGIN_K`]): the floor `max(T_radiative, A)` then feeds it
/// with heat convection cannot carry across the stable layer under it,
/// Wiki study 82's defect (the user's decision of 2026-12-14). A region
/// that balances radiatively above its floor is not fed: Earth's top
/// level, 16.9 K colder than the adiabat continued from the level under
/// it over the grid's last, short step, is 160 K over its floor.
fn detached(
    temperature_k: &[f64],
    continued_k: &[f64],
    floor_k: &[f64],
    ground_top: usize,
) -> bool {
    let linked = |i: usize| temperature_k[i + 1] <= continued_k[i] + RADIATIVE_MARGIN_K;
    let floored = |i: usize| temperature_k[i] <= floor_k[i] + RADIATIVE_MARGIN_K;
    let mut top = ground_top;
    while top < continued_k.len() && linked(top) {
        top += 1;
    }
    // Each run of linked levels above the ground's region: fed if a level
    // of it is on its floor.
    let mut i = top + 1;
    while i < continued_k.len() {
        if !linked(i) {
            i += 1;
            continue;
        }
        let start = i;
        while i < continued_k.len() && linked(i) {
            i += 1;
        }
        if (start..=i).any(floored) {
            return true;
        }
    }
    false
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
    /// Whether a convective region is cut off from the ground's block
    /// (Manabe & Strickler 1964, § 2b and eq. 5a; Wiki study 83 §§ 2 and
    /// 13): two levels or more, each no warmer than the column's adiabat
    /// continued from the level under it, within [`RADIATIVE_MARGIN_K`],
    /// above the levels so linked upward from the ground's block, one of
    /// them on its floor, the ground's adiabat ([`detached`]). A region
    /// that balances radiatively over its floor does not count. Such a
    /// region is detected, not fitted (#1333). With no convective ground,
    /// it is the case decision 3 of Wiki study 83 sends to the skin
    /// climate (#850). Never set since the ground's block reaches the
    /// highest level on its floor ([`floored_top`], Wiki study 83 § 17):
    /// such a region joins it, its stable layer with it (#1365); kept for
    /// the climate's loop, which reads it.
    pub detached: bool,
}

/// [`FreeEquilibrium`] with the last held solve, which the tests read
/// (its `ground_w_m2` is the ground's block's budget at the root).
pub(crate) struct Root {
    pub(crate) equilibrium: FreeEquilibrium,
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests read it"))]
    pub(crate) settled: Settled,
}

/// The radiative-convective equilibrium of an air heated by its star that
/// sets its own surface temperature, on the climate's cloudy column:
/// [`solve_rce_free_with`] on [`Profile::CLIMATE`], each held solve at
/// most [`MAX_ITERATIONS`] steps.
///
/// The column of `gases`, the gases over a ground at the surface
/// temperature it is given (its water, at least, follows the surface: the
/// caller's law), with the ozone column `ozone`, on a body of
/// surface gravity `gravity`, heated by `heating` (laid onto its layers by
/// pressure, at each surface temperature tried), whose planet absorbs
/// `absorbed` in all (the air's heating, the ground's light and any heat
/// from inside; the ground takes what the air's levels do not): the
/// search starts at `first_guess`, each of its columns under `previous`
/// or, without one, under the skin `skin`'s profile at the surface it
/// tries, as [`super::rce::solve_rce`] starts. `Err(NoAir)` without air,
/// `Err(NotConverged)` when a held solve runs out of steps,
/// `Err(NoSurfaceRoot)` when the search does not balance the ground's
/// block.
///
/// Each held solve radiates `gases` at the surface it tries, its levels'
/// water set from its start as [`super::rce::solve_rce`] sets it, so
/// that a search from the skin's profile lands warm until a pass restarts
/// it from its own profile (the module's "Two lags, kept"). Only the
/// infrared column follows the surface: `absorbed` and `heating` are the
/// caller's, held over the search.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, its heating, its budget and its start"
)]
pub fn solve_rce_free(
    gases: impl Fn(Kelvin) -> PartialPressures,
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
    gases: impl Fn(Kelvin) -> PartialPressures,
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
        |surface_k, temperature_k| {
            continued_adiabat(
                &gases(Kelvin(surface_k)),
                surface_k,
                gravity.0,
                profile,
                temperature_k,
            )
            .ok_or(RceFailure::NoAir)
        },
        |surface_k, start| {
            let e = Equilibrium::start(
                &gases(Kelvin(surface_k)),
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
/// under `start`.
fn evaluate<R: Radiator>(
    surface_k: f64,
    absorbed_w_m2: f64,
    max_iterations: usize,
    start: Option<&UpperProfile>,
    held_at: &mut impl FnMut(f64, Option<&UpperProfile>) -> Result<Held<R>, RceFailure>,
) -> Result<Evaluation, RceFailure> {
    let mut held = held_at(surface_k, start)?;
    let settled = held.settle(absorbed_w_m2, max_iterations)?;
    let profile = UpperProfile::new(held.pressure_bar, held.temperature_k, held.adiabat_k)
        .ok_or(RceFailure::LevelsNotFalling)?;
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
/// regula falsi with the Illinois rule in the variant of
/// [`crate::balance::regula_falsi`] in the bracket, each evaluation a held
/// solve of the column `held_at` builds at a surface temperature under
/// `previous`, the search's one start: started from the last evaluation's
/// profile, a held solve stops in a few steps on a budget that depends on
/// the path (Wiki study 83 § 14). It stops when `|N|` falls under the
/// tolerance, [`TOLERANCE_SHARE`] of `absorbed` and at least
/// [`TOLERANCE_FLOOR_W_M2`]; `Err(NoSurfaceRoot)` after
/// [`SURFACE_EVALUATIONS`], or when the bracket closes under
/// [`SURFACE_BRACKET_K`] with `|N|` still over it (a step in `N`, no
/// root).
///
/// The first step is `N / (4 absorbed / T_s)` (a grey body's
/// `dOLR/dT_s` where it sends out what it absorbs), at most
/// [`STEP_CAP_K`]; the march then follows its secant, the grey slope again
/// where the secant does not fall, at most [`STEP_CAP_K`] a step.
///
/// The equilibrium it ends on is read for a region cut off from the
/// ground ([`detached`]), `continued` giving, at a surface temperature,
/// the column's adiabat continued from each of the levels' temperatures
/// ([`continued_adiabat`]).
fn free<R: Radiator>(
    absorbed_w_m2: f64,
    first_guess_k: f64,
    previous: Option<&UpperProfile>,
    max_iterations: usize,
    continued: impl Fn(f64, &[f64]) -> Result<Vec<f64>, RceFailure>,
    mut held_at: impl FnMut(f64, Option<&UpperProfile>) -> Result<Held<R>, RceFailure>,
) -> Result<Root, RceFailure> {
    let tolerance = (TOLERANCE_SHARE * absorbed_w_m2).max(TOLERANCE_FLOOR_W_M2);
    // Definition: a grey body's dN/dT_s, −4 σ T³ = −4 absorbed / T where it
    // sends out what it absorbs.
    let grey_slope = -4.0 * absorbed_w_m2 / first_guess_k;
    let mut eval = |t: f64| evaluate(t, absorbed_w_m2, max_iterations, previous, &mut held_at);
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
        next = b.surface_k + step.clamp(-STEP_CAP_K, STEP_CAP_K);
    }
    // Regula falsi in the bracket [a, b], b the last evaluation, with the
    // Illinois rule as `balance::regula_falsi` applies it.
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
            // The end `a` kept a second time running: halve its N.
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
    let continued_k = continued(b.surface_k, &b.settled.temperature_k)?;
    Ok(Root {
        equilibrium: FreeEquilibrium {
            surface: Kelvin(b.surface_k),
            surface_resolved_k: tolerance / slope.abs(),
            profile: b.profile,
            resolved_k: b.settled.resolved_k.clone(),
            evaluations,
            ground_convective: b.settled.ground_top > 0,
            detached: detached(
                &b.settled.temperature_k,
                &continued_k,
                &b.settled.adiabat_k,
                b.settled.ground_top,
            ),
        },
        settled: b.settled,
    })
}
