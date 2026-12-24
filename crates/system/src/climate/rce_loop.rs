//! The upper atmosphere's loop over the settled climate (issue #852, Wiki
//! study
//! [46](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere),
//! `docs/superpowers/specs/2026-12-01-t11-rce-loop-design.md`, "System"):
//! the radiative-convective equilibrium of `science` over the settled
//! surface, relaxed toward the last profile, then the balance solved again
//! under it, until the surface and the profile settle. Any other end
//! keeps the climate found before the loop.

use super::body::ClimateBody;
use super::branches::{Solved, state_of};
use super::settle::{settled_from, under_light};
use super::wet::with_vapour;
use super::{
    ClimateInputs, Numerics, RCE_PASS_CAP, RCE_PROFILE_TOLERANCE_K, RCE_RELAXATION, TOLERANCE,
};
use crate::planet::InteriorError;
use science::balance::skin;
use science::radiation::column::{Profile, skin_profile};
use science::radiation::gases::Weights;
use science::radiation::rce::{RceFailure, solve_rce};
use science::radiation::upper::UpperProfile;
use science::units::Kelvin;
use science::water::CRITICAL_POINT_TEMPERATURE;

/// How the loop ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopEnd {
    /// Not run: no air, a runaway that keeps water, a surface above
    /// water's critical point, or a climate that did not converge.
    Skipped,
    /// The surface moved under [`TOLERANCE`] and every
    /// level of the profile ([`UpperProfile::moves`]) by at most what the
    /// pass's equilibrium resolves there, or [`RCE_PROFILE_TOLERANCE_K`]
    /// where it resolves finer, between two successive passes (Wiki study
    /// 49 § 6).
    Settled,
    /// [`RCE_PASS_CAP`] passes without settling.
    Capped,
    /// Two successive moves of the surface of opposite sign, the second
    /// no smaller ([`oscillates`]).
    Oscillating,
    /// A pass failed.
    Failed(LoopFailure),
}

/// Why a pass failed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopFailure {
    /// The equilibrium found none.
    Rce(RceFailure),
    /// The balance under the profile did not converge.
    Balance,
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
/// [`InteriorError::ClimateOutOfRange`] when a pass's balance is not
/// finite ([`under_light`], [`settled_from`]; #1247).
pub(crate) fn upper_loop(inputs: &ClimateInputs, solved: Solved) -> Result<Looped, InteriorError> {
    upper_loop_with(inputs, solved, RCE_PASS_CAP)
}

/// Whether a move of the surface `this_move` after `previous_move`
/// oscillates: the two of opposite sign, the second no smaller, and both
/// at least [`TOLERANCE`]. A move under that tolerance is
/// within the balance's own root search (a thermostat holding its
/// surface moves it by noise of either sign), not an oscillation.
pub(crate) fn oscillates(previous_move: f64, this_move: f64) -> bool {
    previous_move.abs() >= TOLERANCE.0
        && previous_move * this_move < 0.0
        && this_move.abs() >= previous_move.abs()
}

/// [`upper_loop`] with at most `cap` passes.
///
/// Each pass lights the current profile ([`ClimateBody::upper_light`]:
/// the albedo and the heating, the first pass on the column held at the
/// settled albedo's skin, [`skin_profile`]), solves the equilibrium on
/// the pass's air with its vapour from the current profile (from the skin
/// column itself on the first pass), relaxes it toward the current one by
/// [`RCE_RELAXATION`] from the second pass on, and solves the balance
/// under it at the pass's albedo and the settled emissivity
/// ([`under_light`]), the thermostat moving its CO₂ and a climate of the
/// frozen branch keeping that branch's CO₂ ([`Solved::frozen_co2`]); the
/// settled climate is rebuilt from that balance as
/// [`super::settle::settle`] builds it ([`settled_from`]). A loop that
/// settles derives the state again on the climate it settled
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
    upper_loop_observed(inputs, solved, cap, &mut |_| {})
}

/// What one pass of the loop found, for [`upper_loop_observed`]. Only
/// the tier-3 census reads the fields.
#[allow(dead_code)]
pub(crate) struct PassRecord<'a> {
    /// The pass, from 1.
    pub pass: usize,
    /// How far the pass moved the surface, K.
    pub surface_move: f64,
    /// The steps the pass's equilibrium took.
    pub steps: usize,
    /// The CO₂'s partial pressure in the air after the pass, bar.
    pub co2_bar: f64,
    /// The pass's Bond albedo.
    pub albedo: f64,
    /// The profile the pass leaves (relaxed from the second pass on).
    pub upper: &'a UpperProfile,
}

/// [`upper_loop_with`] calling `observe` after each pass's balance: a
/// seam for the tier-3 census, which prints each pass. Production
/// passes a closure that does nothing; the loop's result never depends
/// on it.
///
/// # Errors
///
/// As [`upper_loop`].
pub(crate) fn upper_loop_observed(
    inputs: &ClimateInputs,
    solved: Solved,
    cap: usize,
    observe: &mut dyn FnMut(PassRecord),
) -> Result<Looped, InteriorError> {
    let s = &solved.settle;
    if s.air.total() <= 0.0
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
    let gases_of = |body: &mut ClimateBody, air: &Weights, t: Kelvin| {
        if body.wet() {
            with_vapour(air, t.0, body.water_column())
        } else {
            *air
        }
    };
    let first = {
        let s = &solved.settle;
        let air = gases_of(&mut body, &s.air, s.temperature);
        let gases = air.partial_pressures();
        let light = body.starlight(s.bond_albedo);
        let light = body.intercepted(light, &air);
        skin_profile(
            &gases,
            s.temperature,
            skin(light),
            inputs.gravity,
            Profile::CLIMATE,
        )
    };
    let Some(mut current) = first else {
        return Ok(failed(0, LoopEnd::Failed(LoopFailure::Light)));
    };
    let mut previous_move = 0.0;
    for passes in 1..=cap {
        let t = solved.settle.temperature;
        let gases = gases_of(&mut body, &solved.settle.air, t);
        let Some((albedo, heating)) = body.upper_light(t, &gases, &current) else {
            return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Light)));
        };
        let light = body.starlight(albedo);
        let start = (passes > 1).then_some(&current);
        // The balance below takes `light` and applies its own air's disc.
        let on_disc = body.intercepted(light, &gases);
        let (new, steps, resolved) = match solve_rce(
            &gases.partial_pressures(),
            inputs.longwave_ozone(),
            t,
            skin(on_disc),
            inputs.gravity,
            &heating,
            start,
        ) {
            Ok(found) => found,
            Err(e) => return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Rce(e)))),
        };
        let next = if passes > 1 {
            new.relaxed(&current, RCE_RELAXATION)
        } else {
            new
        };
        let moves = next.moves(&current);
        debug_assert_eq!(
            moves.len(),
            resolved.len(),
            "the RCE's levels are the profile's"
        );
        let profile_settled = moves
            .iter()
            .zip(&resolved)
            .all(|(m, e)| *m <= e.max(RCE_PROFILE_TOLERANCE_K));
        current = next;
        body.set_upper(Some(current.clone()));
        let pass = under_light(&mut body, light, emissivity)?;
        if !pass.converged {
            return Ok(failed(passes, LoopEnd::Failed(LoopFailure::Balance)));
        }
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
        let this_move = solved.settle.temperature.0 - t.0;
        observe(PassRecord {
            pass: passes,
            surface_move: this_move,
            steps,
            co2_bar: solved.settle.air.partial_pressures().co2,
            albedo: albedo.get(),
            upper: &current,
        });
        if this_move.abs() < TOLERANCE.0 && profile_settled {
            solved.state = state_of(&mut body, &solved.settle, solved.bistable, solved.frozen);
            return Ok(Looped {
                solved,
                upper: Some(current),
                passes,
                end: LoopEnd::Settled,
            });
        }
        if oscillates(previous_move, this_move) {
            return Ok(failed(passes, LoopEnd::Oscillating));
        }
        previous_move = this_move;
    }
    Ok(failed(cap, LoopEnd::Capped))
}
