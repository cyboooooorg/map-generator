//! The upper atmosphere's loop over the settled climate (issue #852, Wiki
//! studies
//! [46](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere)
//! and 83, `docs/superpowers/specs/2026-12-01-t11-rce-loop-design.md`,
//! "System"): the radiative-convective equilibrium of `science` sets the
//! surface temperature ([`solve_rce_free`]), and the feedbacks of the
//! climate follow it from pass to pass, until the surface and the profile
//! settle. Any other end keeps the climate found before the loop, on the
//! column held at its skin.

use super::body::{ClimateBody, Path};
use super::branches::{Solved, state_of};
use super::carbon::{Probe, THERMOSTAT_K, TRACE_CO2_SHARE, most_co2, root_within, thermostat};
use super::settle::{Pass, inventory, settled_from};
use super::wet::{Kept, collapse_search, kept_co2, with_vapour};
use super::{ClimateInputs, Numerics, RCE_PASS_CAP, RCE_PROFILE_TOLERANCE_K, TOLERANCE};
use crate::planet::InteriorError;
use science::balance::skin;
use science::radiation::column::{Profile, skin_profile};
use science::radiation::gases::Weights;
use science::radiation::rce::RceFailure;
use science::radiation::rce_free::{FreeEquilibrium, solve_rce_free};
use science::radiation::upper::UpperProfile;
use science::surface::condensed_air;
use science::transport::collisionless;
use science::units::{Fraction, Kelvin, WattPerSquareMetre};
use science::water::CRITICAL_POINT_TEMPERATURE;

/// How the loop ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopEnd {
    /// Not run: no air, or one whose ground lies above its exobase
    /// ([`collisionless`], #1374), a runaway that keeps water, a surface
    /// above water's critical point, or a climate that did not converge.
    Skipped,
    /// The surface moved under `max(TOLERANCE, ε_Ts)` ([`TOLERANCE`], and
    /// what the pass's equilibrium resolves of its surface,
    /// [`FreeEquilibrium::surface_resolved_k`]), every level of the profile
    /// ([`UpperProfile::moves`]) by at most what the pass's equilibrium
    /// resolves there, or [`RCE_PROFILE_TOLERANCE_K`] where it resolves
    /// finer, between two successive passes (Wiki study 49 § 6), and a
    /// regulated surface lies within `max(TOLERANCE, ε_Ts)` of
    /// [`THERMOSTAT_K`] (Wiki study 83, decision 5), on a pass whose
    /// ground balances ([`FreeEquilibrium::balanced`]).
    Settled,
    /// [`RCE_PASS_CAP`] passes without settling.
    Capped,
    /// A pass failed.
    Failed(LoopFailure),
}

/// Why a pass failed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopFailure {
    /// The equilibrium found none.
    Rce(RceFailure),
    /// The collapse of the air's CO₂ to what the equilibrium's surface
    /// keeps did not hold within its evaluations ([`collapse_search`]).
    Collapse,
    /// No light heats the air, or the column never reaches its skin on
    /// the first pass.
    Light,
}

/// What the loop leaves.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Looped {
    /// The climate: the loop's on [`LoopEnd::Settled`], the one it was
    /// given otherwise.
    pub solved: Solved,
    /// The upper profile it settled on; `None` unless settled.
    pub upper: Option<UpperProfile>,
    /// The passes run.
    pub passes: usize,
    pub end: LoopEnd,
}

/// The upper atmosphere's loop over `solved`, the settled climate of
/// `inputs`, at most [`RCE_PASS_CAP`] passes ([`upper_loop_with`]).
///
/// # Errors
///
/// [`InteriorError::ClimateOutOfRange`] when a pass's settled state is
/// not finite ([`settled_from`]; #1247).
pub(crate) fn upper_loop(inputs: &ClimateInputs, solved: Solved) -> Result<Looped, InteriorError> {
    upper_loop_with(inputs, solved, RCE_PASS_CAP)
}

/// [`upper_loop`] with at most `cap` passes.
///
/// Each pass, from the surface `T_s` the last one left (the settled
/// climate's on the first):
///
/// 1. lights the current profile ([`ClimateBody::upper_light`]: the
///    albedo and the heating, the first pass on the column held at the
///    settled albedo's skin, [`skin_profile`]), the air holding what a
///    surface at `T_s` leaves it: its vapour ([`with_vapour`]) and the
///    N₂, CH₄ and Ar of its inventory that do not condense there
///    ([`condensed_air`]);
/// 2. solves the equilibrium that sets the surface temperature
///    ([`solve_rce_free`]) on that air, its vapour, N₂, CH₄ and Ar
///    following each surface the search tries (Wiki study 83, decision 1
///    of § 14), its planet absorbing all the light its haze's disc
///    intercepts at the air tried ([`ClimateInputs::disc`]) plus the
///    internal heat, from the current profile
///    (from the skin column on the first pass). Its surface is the new
///    `T_s`, its profile the next one, with no relaxation. Its ground is
///    grey, at the settled emissivity (Wiki study 86). An equilibrium
///    that closed on a step of the ground's budget
///    ([`FreeEquilibrium::balanced`]) is followed, never settled on;
/// 3. finds the air's CO₂ within the pass ([`Co2Path`]): what the surface
///    keeps of a fixed amount ([`collapse`]), or what holds the surface
///    at the thermostat's target ([`regulated`]). A thermostat past a
///    bound of its CO₂ keeps the bound's, and regulates again once the
///    equilibrium's surface crosses the target;
/// 4. rebuilds the settled climate from that pass as
///    [`super::settle::settle`] builds it ([`settled_from`]), at the
///    pass's albedo and the settled emissivity.
///
/// A loop that settles derives the state again on the climate it settled
/// ([`state_of`]), as [`super::branches::solve_with`] does.
///
/// # Errors
///
/// As [`upper_loop`].
pub(crate) fn upper_loop_with(
    inputs: &ClimateInputs,
    solved: Solved,
    cap: usize,
) -> Result<Looped, InteriorError> {
    upper_loop_observed(inputs, solved, cap, Profile::CLIMATE, &mut |_| {})
}

/// What one pass of the loop found, for [`upper_loop_observed`]. Only
/// the tier-3 census reads the fields.
#[allow(dead_code)]
pub(crate) struct PassRecord<'a> {
    /// The pass, from 1.
    pub pass: usize,
    /// How far the pass moved the surface, K.
    pub surface_move: f64,
    /// What the pass's equilibrium resolves of its surface, K
    /// ([`FreeEquilibrium::surface_resolved_k`]).
    pub surface_resolved_k: f64,
    /// The held equilibria the pass evaluated, over every equilibrium it
    /// solved (a collapse solves one per CO₂ it tries).
    pub evaluations: usize,
    /// The CO₂'s partial pressure in the air after the pass, bar.
    pub co2_bar: f64,
    /// The pass's Bond albedo.
    pub albedo: f64,
    /// The profile the pass leaves.
    pub upper: &'a UpperProfile,
}

/// How the loop moves the air's CO₂ from pass to pass: first the path the
/// skin climate took ([`super::settle::climate_of`]), then, for a
/// thermostat, the one its own equilibria ask for ([`regulated`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Co2Path {
    /// The air holds `from`, bar (a weight), or what the equilibrium's
    /// surface keeps of it, as [`super::wet::collapsed_climate`] collapses
    /// it: an inventory's, a frozen branch's, or a thermostat's past its
    /// most CO₂ (one too warm at no CO₂ holds none).
    Kept { from: f64 },
    /// The carbonate thermostat holds the surface at [`THERMOSTAT_K`].
    Regulated,
}

/// The CO₂ path of the skin climate `settle` of `body` ([`Co2Path`]),
/// with `body`'s [`ClimateBody::thermostat_path`] set to the skin
/// climate's, whose grid the settled climate's slope reads. The loop's
/// body has run no thermostat, so the skin climate's own result says
/// which way its thermostat went: regulated, or not regulated with CO₂
/// left in its air, which only a thermostat handing over to its collapse
/// leaves.
fn co2_path(body: &mut ClimateBody, settle: &super::settle::Settle) -> Co2Path {
    match body.path() {
        Path::Collapse { co2 } => Co2Path::Kept { from: co2 },
        Path::Thermostat if settle.regulated => Co2Path::Regulated,
        Path::Thermostat if settle.air.co2 > 0.0 => {
            let most = most_co2(body, &settle.air);
            body.thermostat_path = Path::Collapse { co2: most };
            Co2Path::Kept { from: most }
        }
        Path::Thermostat => Co2Path::Kept { from: 0.0 },
        Path::Inventory => Co2Path::Kept {
            from: inventory(body).co2,
        },
    }
}

/// The pass's equilibrium once the air's CO₂ has collapsed from `from`,
/// bar (a weight), to what its surface keeps: [`collapse_search`] with
/// the tolerance, evaluations and widest step
/// [`super::wet::collapsed_climate`] gives it, each CO₂ tried one
/// equilibrium of the pass (`equilibrium`, on `air` with that CO₂). Wiki
/// study 83 § 10 measured the collapse's gain over one: passes cannot
/// follow it, a bracketed search on equilibria can (decision 2). What a
/// surface keeps is the CO₂ weight [`kept_co2`] gives at the
/// equilibrium's surface on `body` (its saturation under CO₂'s critical
/// point; Wiki study 85), its noise what that moves within what the
/// equilibrium resolves of its surface
/// ([`FreeEquilibrium::surface_resolved_k`]). `None` when the search did
/// not hold.
///
/// # Errors
///
/// The first equilibrium that fails; the search solves none after it.
fn collapse(
    equilibrium: &mut impl FnMut(f64) -> Result<Solve, RceFailure>,
    from: f64,
    body: &ClimateBody,
) -> Result<Option<Solve>, RceFailure> {
    let numerics = &body.numerics;
    let mut tried: Vec<Solve> = Vec::new();
    let mut failure = None;
    let (_, index, _, held) = collapse_search(
        from,
        |co2| {
            let solved = if failure.is_none() {
                equilibrium(co2).map_err(|e| failure = Some(e)).ok()
            } else {
                None
            };
            let Some(solve) = solved else {
                // Nothing is solved past a failure: a CO₂ that holds
                // itself, which the search may stop on.
                return Kept {
                    kept: co2,
                    noise: 0.0,
                    state: None,
                };
            };
            let (t, resolved) = (solve.free.surface.0, solve.free.surface_resolved_k);
            let kept = kept_co2(body, &solve.air, Kelvin(t));
            let warmer = kept_co2(body, &solve.air, Kelvin(t + resolved));
            tried.push(solve);
            Kept {
                kept,
                noise: (warmer - kept).abs(),
                state: Some(tried.len() - 1),
            }
        },
        numerics.collapse_tolerance,
        numerics.collapse_iterations,
        numerics.collapse_step,
    );
    if let Some(e) = failure {
        return Err(e);
    }
    Ok(index.filter(|_| held).map(|i| tried.swap_remove(i)))
}

/// The pass's equilibrium of a regulated air (the carbonate thermostat)
/// at the CO₂ that puts its surface at [`THERMOSTAT_K`], each CO₂ tried
/// one equilibrium of the pass (`equilibrium`, on `air` with that CO₂,
/// under the pass's light, heating and start): [`root_within`] in
/// `ln CO₂` from the air's CO₂; then the CO₂ of the skin's thermostat
/// ([`thermostat`] of `body` under `light`, `air` and `emissivity`)
/// retargeted on `THERMOSTAT_K − (T_s − THERMOSTAT_K)`, the skin column's
/// balance carrying the equilibrium's offset to the CO₂, or half or twice
/// the CO₂ where the skin does not reach that target; then the secant
/// until bracketed, and the Illinois rule. It stops at the first
/// equilibrium whose surface lies within `max(TOLERANCE, ε_Ts)` of
/// [`THERMOSTAT_K`] (decision 5 of Wiki study 83), with no other
/// evaluation when the air's CO₂ already does; within the thermostat's
/// own range, [`TRACE_CO2_SHARE`] of its most to its most
/// ([`most_co2`]). At most the solver's iterations. With the equilibrium,
/// the path of the next pass: past the range's end, the bound's CO₂ is
/// kept (none under the trace). `body`'s thermostat path is given back after the skin's
/// thermostat. The user's decision of 2026-12-14, after the census of
/// study 83 § 14: a thermostat followed by passes took the water's lag
/// for its CO₂'s and overshot.
///
/// # Errors
///
/// The first equilibrium that fails.
fn regulated(
    equilibrium: &mut impl FnMut(f64) -> Result<Solve, RceFailure>,
    body: &mut ClimateBody,
    light: WattPerSquareMetre,
    air: &Weights,
    emissivity: Fraction,
) -> Result<(Solve, Co2Path), RceFailure> {
    let most = most_co2(body, air);
    let range = ((most * TRACE_CO2_SHARE).ln(), most.ln());
    let cap = body.numerics.solver.iterations;
    let eval = |x: f64| {
        equilibrium(x.exp()).map(|solve| {
            let f = solve.free.surface.0 - THERMOSTAT_K.0;
            Probe {
                x,
                f,
                done: f.abs() < TOLERANCE.0.max(solve.free.surface_resolved_k),
                state: solve,
            }
        })
    };
    let skin_step = |first: &Probe<Solve>| {
        let held = body.thermostat_path;
        let target = Kelvin(THERMOSTAT_K.0 - first.f);
        let (skin_air, _, reached) = thermostat(body, light, air, emissivity, target);
        body.thermostat_path = held;
        if reached {
            skin_air.co2.ln()
        } else {
            // Past the skin's own range: halve or double the CO2.
            first.x - first.f.signum() * std::f64::consts::LN_2
        }
    };
    let start = air.co2.ln().clamp(range.0, range.1);
    let (found, _) = root_within(eval, start, skin_step, range, cap)?;
    let next = if found.done {
        Co2Path::Regulated
    } else if found.f < 0.0 && found.x == range.1 {
        Co2Path::Kept { from: most }
    } else if found.f > 0.0 && found.x == range.0 {
        Co2Path::Kept { from: 0.0 }
    } else {
        Co2Path::Regulated
    };
    Ok((found.state, next))
}

/// What one equilibrium of a pass leaves: the air it was solved on (its
/// CO₂ the one tried) and the equilibrium.
struct Solve {
    air: Weights,
    free: FreeEquilibrium,
}

/// [`upper_loop_with`] on the column `profile` builds, calling `observe`
/// after each pass: a seam for the tier-3 census, which prints each pass,
/// and for the grid's report (#1310), which runs the loop on a finer grid.
/// Production passes [`Profile::CLIMATE`] and a closure that does
/// nothing; the loop's result never depends on the closure.
///
/// # Errors
///
/// As [`upper_loop`].
pub(crate) fn upper_loop_observed(
    inputs: &ClimateInputs,
    solved: Solved,
    cap: usize,
    profile: Profile,
    observe: &mut dyn FnMut(PassRecord),
) -> Result<Looped, InteriorError> {
    let s = &solved.settle;
    if collisionless(&s.air, inputs.gravity)
        || (inputs.runaway && inputs.sea.water().0 > 0.0)
        || s.temperature.0 >= CRITICAL_POINT_TEMPERATURE.0
        || !s.converged
    {
        return Ok(Looped {
            solved,
            upper: None,
            passes: 0,
            end: LoopEnd::Skipped,
        });
    }
    let before = solved;
    let failed = |passes: usize, end: LoopEnd| Looped {
        solved: before,
        upper: None,
        passes,
        end,
    };
    let mut solved = solved;
    let mut body = ClimateBody::new(inputs, Numerics::DEFAULT);
    body.co2 = solved.frozen_co2();
    let emissivity = solved.settle.emissivity;
    // A thermostat without CO₂ to give (a planet whose ice stores it all)
    // has nothing to regulate. Found before any pass sets a profile, the
    // most it takes is the skin column's.
    let thermostat_body =
        matches!(body.path(), Path::Thermostat) && most_co2(&mut body, &solved.settle.air) > 0.0;
    let mut path = co2_path(&mut body, &solved.settle);
    let water = body.water_column();
    let wet = body.wet();
    let stock = inventory(&body);
    // What the air holds over a surface at `t`: its vapour and what of its
    // N₂, CH₄ and Ar does not condense there.
    let gases_of = |air: &Weights, t: Kelvin| {
        let air = if wet {
            with_vapour(air, t.0, water)
        } else {
            *air
        };
        condensed_air(&air, &stock, t)
    };
    let first = {
        let s = &solved.settle;
        let air = gases_of(&s.air, s.temperature);
        let gases = air.partial_pressures();
        let light = body.starlight(s.bond_albedo);
        let light = body.intercepted(light, &air);
        skin_profile(&gases, s.temperature, skin(light), inputs.gravity, profile)
    };
    let Some(mut current) = first else {
        return Ok(failed(0, LoopEnd::Failed(LoopFailure::Light)));
    };
    let mut t = solved.settle.temperature;
    for passes in 1..=cap {
        let air = gases_of(&solved.settle.air, t);
        let Some((albedo, heating)) = body.upper_light(t, &air, &current) else {
            return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Light)));
        };
        let light = body.starlight(albedo);
        let start = (passes > 1).then_some(&current);
        let mut evaluations = 0;
        // The equilibrium of the pass on `air` with `co2` of CO₂.
        let disc = |air: &Weights| WattPerSquareMetre(light.0 * inputs.disc(air));
        let mut equilibrium = |co2: f64| -> Result<Solve, RceFailure> {
            let air = Weights { co2, ..air };
            // The vapour follows the surface each held solve tries (Wiki
            // study 83, decision 1 of § 14).
            let gases_at = |surface: Kelvin| gases_of(&air, surface).partial_pressures();
            let on_disc = disc(&air);
            let absorbed = WattPerSquareMetre(on_disc.0.max(0.0) + inputs.heat_flux.0.max(0.0));
            let free = solve_rce_free(
                gases_at,
                inputs.longwave_ozone(),
                absorbed,
                emissivity,
                t,
                skin(on_disc),
                inputs.gravity,
                &heating,
                start,
                profile,
            )?;
            evaluations += free.evaluations;
            // The air over the surface it found.
            let air = gases_of(&air, free.surface);
            Ok(Solve { air, free })
        };
        let mut next = path;
        let found = match path {
            Co2Path::Kept { from } => collapse(&mut equilibrium, from, &body),
            Co2Path::Regulated => regulated(&mut equilibrium, &mut body, light, &air, emissivity)
                .map(|(s, n)| {
                    next = n;
                    Some(s)
                }),
        };
        let solve = match found {
            Ok(Some(solve)) => solve,
            Ok(None) => return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Collapse))),
            Err(e) => return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Rce(e)))),
        };
        let free = solve.free;
        let balanced = free.balanced;
        let surface = free.surface;
        let resolution = TOLERANCE.0.max(free.surface_resolved_k);
        let moves = free.profile.moves(&current);
        debug_assert_eq!(
            moves.len(),
            free.resolved_k.len(),
            "the RCE's levels are the profile's"
        );
        let profile_settled = moves
            .iter()
            .zip(&free.resolved_k)
            .all(|(m, e)| *m <= e.max(RCE_PROFILE_TOLERANCE_K));
        let pass = Pass {
            air: solve.air,
            temperature: surface,
            regulated: path == Co2Path::Regulated,
            starlight: light,
            converged: true,
            // The condensation is one map a pass, no fixed point.
            iterations: 0,
        };
        let this_move = surface.0 - t.0;
        current = free.profile;
        body.set_upper(current.clone());
        let s = &solved.settle;
        let (steps_before, cycles) = (s.steps, s.cycles);
        solved.settle = settled_from(
            &mut body,
            albedo,
            emissivity,
            &pass,
            steps_before,
            cycles,
            true,
        )?;
        observe(PassRecord {
            pass: passes,
            surface_move: this_move,
            surface_resolved_k: free.surface_resolved_k,
            evaluations,
            co2_bar: solved.settle.air.partial_pressures().co2,
            albedo: albedo.get(),
            upper: &current,
        });
        // A thermostat past a bound of its CO₂ keeps that bound's, until
        // the surface crosses the target again.
        if let (true, Co2Path::Kept { from }) = (thermostat_body, path) {
            let past = surface.0 - THERMOSTAT_K.0;
            if (from > 0.0 && past > resolution) || (from == 0.0 && past < -resolution) {
                next = Co2Path::Regulated;
            }
        }
        let held = next == path
            && (path != Co2Path::Regulated || (surface.0 - THERMOSTAT_K.0).abs() < resolution);
        if next != path {
            body.thermostat_path = match next {
                Co2Path::Kept { from } if from > 0.0 => Path::Collapse { co2: from },
                _ => Path::Thermostat,
            };
            path = next;
        }
        t = surface;
        if this_move.abs() < resolution && profile_settled && held && balanced {
            solved.state = state_of(&mut body, &solved.settle, solved.bistable, solved.frozen);
            return Ok(Looped {
                solved,
                upper: Some(current),
                passes,
                end: LoopEnd::Settled,
            });
        }
    }
    Ok(failed(cap, LoopEnd::Capped))
}
