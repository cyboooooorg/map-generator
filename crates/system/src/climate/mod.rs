//! The climate of a planet with a surface: the temperature at which its
//! column sends out what it absorbs, with the albedo, the frosts, the
//! water vapour and the CO₂ that follow that temperature.
//!
//! Ported from `legacy-final:crates/mapgen/src/planet/climate.rs`, with
//! the values of study
//! [25](https://github.com/cyboooooorg/map-generator/wiki/25-climate-solver-audit)
//! (`docs/science/planet-atmospheres.md`, "The climate solver of the
//! rewrite (study 25)"). The laws live in `science` (the balance of one
//! column, `science::balance`; the cover, the frosts and the condensation,
//! `science::surface`; the shortwave budget, `science::radiation`); this
//! module holds the solver that settles a body on them:
//!
//! - [`ClimateInputs`]: what the climate reads of the bare planet, as
//!   plain values, and the [`Light`] of each of its stars;
//! - [`body::ClimateBody`]: those inputs with their caches, the body's
//!   albedo, emissivity, frost and moist plateau at a temperature;
//! - [`wet`]: the coldest balance of a surface whose vapour follows its
//!   temperature, and the collapse of a CO₂ its surface cannot keep;
//! - [`carbon`]: the carbonate thermostat and the maximum greenhouse;
//! - [`settle`]: the fixed points of the condensation of its air and of
//!   its albedo and emissivity, from a warm or an ice-covered start;
//! - [`branches`]: the temperate and frozen branches, the CO₂ that thaws
//!   a snowball, its chance ([`snowball`]) and the state the
//!   snowball draw finds the body in;
//! - [`rce_loop`]: the upper atmosphere's radiative-convective
//!   equilibrium over the settled climate, and the balance solved again
//!   under it, until both settle;
//! - [`record`]: the settled climate in the cause trace, node by node,
//!   with the cause codes of [`codes`].
//!
//! A sibling of `planet`, which runs it in its chain: of the planet it
//! reads only what `planet` re-exports for it, the bare planet
//! (`planet::Bare`), the draw's leaves (`planet::Leaf`) and its error
//! (`planet::InteriorError`). Its tests build their bodies from the
//! planet's reference bodies (`planet::testing`); the tests that run the
//! planet's chain on them sit in `planet` (`planet::climate_chain_tests`,
//! `planet::ceres_tests`).
//!
//! The solver's own numerical constants (its loops, not its laws) are
//! here, each a `Definition:` or a `Calibration:` held by the convergence
//! test that study 25's table "Solver constants" names; [`Numerics`]
//! carries them so that a test can swap one.
//!
//! Several stars (#592): the body keeps one Bond albedo, the flux-weighted
//! mean `Σ wᵢ Aᵢ` of the shortwave budgets at each star's temperature
//! (`wᵢ = fluxᵢ / Σ flux`), so that `S₀/4 · Σ fluxᵢ (1 − Aᵢ) = S₀/4 · Σ
//! flux · (1 − Σ wᵢ Aᵢ)` exactly; the runaway albedo is weighted the
//! same way. The longwave, the skin and the emissivity do not depend on
//! the star.

pub(crate) mod body;
pub(crate) mod branches;
pub(crate) mod carbon;
pub(crate) mod codes;
pub(crate) mod rce_loop;
pub(crate) mod record;
pub(crate) mod settle;
pub(crate) mod snowball;
pub(crate) mod wet;

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod branches_tests;
#[cfg(test)]
mod carbon_tests;
#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod heavy_tests;
#[cfg(test)]
mod rce_loop_tests;
#[cfg(test)]
mod settle_tests;
#[cfg(test)]
mod snowball_tests;
#[cfg(test)]
mod wet_tests;

use crate::planet::Bare;
use science::balance::Solver;
use science::classes::basin_capacity_oceans;
use science::orbit::combined_light;
use science::radiation::gases::{UnknownGas, Weights};
use science::radiation::limb::hazy_disc;
use science::radiation::ozone::ozone_column;
use science::relief::volcanoes::heat_flux;
use science::surface::Sea;
use science::units::{
    Bar, Day, Degree, Dex, DobsonUnit, EarthFlux, Fraction, Kelvin, Metre, MetrePerSecondSquared,
    Radian, Second, WattPerSquareMetre,
};
use std::collections::BTreeMap;
use timeline::{Gas, TectonicRegime, Traced};

/// Calibration: the largest ratio between two surface temperatures the
/// wet balance tries in turn on its way up, 1.03 (legacy `SCAN_RATIO`):
/// fine enough not to step over a balance of the moist column, whose
/// outgoing radiation turns over within tens of kelvin. Study 25
/// ("Solver constants"): at 1.01 the same first balance, on Earth and a
/// sweep across the runaway limit, a convergence test in tier 3.
pub(crate) const SCAN_RATIO: f64 = 1.03;

/// Definition: the surface temperature at which the wet balance first
/// tries the saturated column for a runaway, 380 K (legacy
/// `RUNAWAY_PROBE_K`), near the column's own maximum (294.6 W/m² at
/// 360 K): a shortcut that changes no result (study 25, "The runaway
/// branch"; `the_probe_changes_no_balance`).
pub(crate) const RUNAWAY_PROBE_K: Kelvin = Kelvin(380.0);

/// Calibration: the share by which the CO₂ of a collapsed climate may
/// exceed what its surface keeps once settled, 1e-4 (legacy
/// `COLLAPSE_TOLERANCE`). Study 25 ("Solver constants"): at 1e-5 the
/// temperature moves under 0.01 K, a convergence test in tier 3.
pub(crate) const COLLAPSE_TOLERANCE: f64 = 1e-4;

/// Definition: the most steps of a collapse, 300, a guard: a collapse
/// that settles under it does not depend on it, and one that stops at it
/// leaves its climate not converged. Legacy's 100 was a cap a collapsing
/// Earth at 1.6 AU stops under by [`COLLAPSE_TOLERANCE`] (study 25,
/// "Solver constants"; `collapse_iterations_is_converged`), but with
/// #703's pairs a methane Earth just past its outer edge collapses from
/// 14.2 to about 9.3 bar with a gap of only 0.02 to 0.09 bar, and needs
/// up to 91 steps at the old [`COLLAPSE_STEP`] (0.005), 140 at half of it and 207 with
/// the plain step (measured at 1.25 to 1.268 AU); stopped at 100, the
/// climate kept depended on the step. 300 is the plain step's 207 with
/// half again as margin.
pub(crate) const COLLAPSE_ITERATIONS: usize = 300;

/// Calibration: the longest step of a collapse while its gap rises or
/// stays flat, as a share of its CO₂, 0.05 (#731): 0.85 bar at 17 bar.
/// Once the gap falls by more than its noise, the step goes to the
/// secant's zero, with no cap but twice the last step
/// ([`wet::collapse_search`]). It was 0.005 for
/// every step until 2026-11-27, which kept a methane Earth's collapses
/// round cool stars at up to 45 (3300 K) and 85 (4500 K) evaluations
/// (#731). A warm balance whose
/// pocket of CO₂ is narrower than one step can be stepped over, where the
/// plain iteration would stop in it; at half of it a methane Earth's
/// climates around its outer edge, and its frozen climates round 4500 and
/// 3300 K stars, move under `ALBEDO_TOLERANCE_K`, and the frozen ones
/// stay within 0.002 K of the plain step, which holds the falling rule
/// (it has no constant to halve): a convergence test in tier 3
/// (`collapse_step_is_converged`) ("A collapse from the fold (#731)" in
/// `docs/science/planet-atmospheres.md`).
/// Zero steps the collapse plainly, as legacy did.
pub(crate) const COLLAPSE_STEP: f64 = 0.05;

/// Calibration: the tolerance, K, of the balances a CO₂ collapse solves
/// ([`wet::collapsed_climate`]), 0.001 K, finer than the solver's 0.01 K.
/// The collapse stops where the air's CO₂ is what the surface keeps, and
/// near a frozen collapse's root the gap between them rises by only about
/// 0.07 bar per bar of CO₂, while a balance off by its tolerance moves
/// what the surface keeps by its `noise` (about 0.008 bar at 0.01 K round
/// 255 K): the root spreads over noise / slope, about 0.1 bar, or 0.2 K
/// of surface at 1.6 K per bar, past [`ALBEDO_TOLERANCE_K`]. Held to
/// 0.1 K, the root needs about 0.005 K; 0.001 K leaves a factor of 5.
/// Measured on #989's branch round a 3300 K star (issue #1023): the
/// default numerics' frozen climate at 1.30665 AU was 256.95 K at 0.01 K
/// against 257.18 K solved finer and 257.23 K for the plain-step
/// reference (0.28 K off); at 0.001 K, 0.054 K off, and 0.001 and
/// 0.000 K at the two other orbits (0.011 and 0.003 K before). Decided
/// by the user on 2026-12-06. Searched and not found: a published
/// tolerance for a condensing atmosphere's collapse root, a numerical
/// setting of this solver. A finer solver keeps its own tolerance. Held
/// at a tenth of it in tier 3 (`collapse_step_is_converged`); "A
/// collapse from the fold (#731)" in `docs/science/planet-atmospheres.md`.
pub(crate) const COLLAPSE_BALANCE_TOLERANCE: Kelvin = Kelvin(0.001);

/// Calibration: the bisection steps of the thaw search, 13 (legacy
/// `THAW_STEPS` was 12). Study 25 ("Solver constants"): at 16 steps
/// Earth's thaw CO₂ must move under 0.1 %, held by a convergence test in
/// tier 3 (`thaw_steps_is_converged`). Measured on the reference Earth:
/// 0.180932 bar at 12 steps (+0.165 % against 16), 0.180748 at 13
/// (+0.063 %), 0.180657 at 14, 0.180634 at 16, 0.180625 at 19: 13 is the
/// least count that holds the row. Since the climate keeps its air in
/// weights (#749): 0.2001206 bar by weight at 13 steps against 0.2001001
/// at 16 (+0.0103 %, from the unrounded values), so 13 still holds. A search that meets an icy start
/// that cycles stops there, in fewer steps (#731, [`branches::thaw_search`]).
pub(crate) const THAW_STEPS: usize = 13;

/// Calibration: the move of the surface temperature, K, under which the
/// albedo's fixed point has settled, 0.1 K (legacy `ALBEDO_TOLERANCE_K`).
/// Study 25 ("Solver constants"): at 0.01 K the reference climates move
/// under 0.1 K, a convergence test in tier 1
/// (`the_fixed_points_are_converged`).
pub const ALBEDO_TOLERANCE_K: Kelvin = Kelvin(0.1);

/// Definition: the most steps of the albedo's fixed point, 200 (legacy
/// `ALBEDO_ITERATIONS`), a cap the reference climates settle under
/// (study 25, "Solver constants").
pub(crate) const ALBEDO_ITERATIONS: usize = 200;

/// Definition: the least share of the way the albedo's fixed point moves
/// at each step, 0.5 (legacy `ALBEDO_DAMPING`): a damping that does not
/// change the converged climate (study 25, "Solver constants": at 0.25
/// the converged climates agree, tier 3).
pub(crate) const ALBEDO_DAMPING: f64 = 0.5;

/// Definition: the width, in Bond albedo and in emissivity (both
/// fractions, which the fixed point moves together), under which the
/// bracket of the albedo's fixed point is closed without a settled
/// climate, 1e-6 (#729):
/// a stop tolerance, not physics. Once the push has turned back, the
/// fixed point lies between an albedo that pushes up and one that pushes
/// down; a bracket this narrow that has not settled holds a jump of the
/// climate (no fixed point, the climate cycles), not a root. At 1e-6 the
/// radiative temperature moves by about `T Δa / (4 (1 − a))`, 1e-4 K at
/// 288 K, a thousandth of [`ALBEDO_TOLERANCE_K`]; the emissivity's,
/// `T Δε / (4 ε)`, is as small.
pub(crate) const ALBEDO_BRACKET: f64 = 1e-6;

/// Calibration: the absolute tolerance of the surface temperatures solved
/// for, 0.01 K (legacy `TOLERANCE_K`). Study 25 ("Solver constants"): the
/// reference climates solved at a tenth of it move by under 0.01 K, a
/// convergence test in tier 1 (`system::climate`,
/// `the_fixed_points_are_converged`). No source sets a numerical
/// tolerance.
pub(crate) const TOLERANCE: Kelvin = Kelvin(0.01);

/// Definition: the most steps of one root search, 60 (legacy
/// `ITERATIONS`), a cap the solves stop under by [`TOLERANCE`] (study 25,
/// "Solver constants"). `science`'s `iterations_is_converged` checks it
/// on a copy of these settings, which `the_solver_is_the_one_science_checks`
/// holds equal.
pub(crate) const ITERATIONS: usize = 60;

/// The settings of the balance solves: [`TOLERANCE`] and [`ITERATIONS`].
pub(crate) const SOLVER: Solver = Solver {
    tolerance: TOLERANCE,
    iterations: ITERATIONS,
};

/// Definition: the most steps of the condensation's fixed point, 100
/// (legacy `CONDENSE_ITERATIONS`), a cap Titan and Triton settle under
/// (study 25, "Solver constants").
pub(crate) const CONDENSE_ITERATIONS: usize = 100;

/// Calibration: the width, K, under which the condensation's temperature
/// is solved (the root search of `settle::under_light`), 0.01 K, the
/// balance solver's own tolerance ([`TOLERANCE`]): each
/// point of that search solves the climate of its air, whose temperature
/// is good only to that tolerance, so a narrower bracket only splits
/// temperatures the inner solves do not tell apart. Held by the
/// convergence tests `the_fixed_points_are_converged` (tier 1) and
/// `titans_fixed_point_is_converged` (tier 3): at a tenth of it, Mars, a
/// Triton-like body and Titan move under 0.01 K. No source sets a
/// numerical tolerance (`docs/science/planet-atmospheres.md`,
/// "Calibration of `CONDENSE_TOLERANCE` (#793)"). Legacy's
/// `BRACKET_TOLERANCE_K`, a hundredth of it, made Titan's search land 6
/// or 7 times on the same 0.01 K, each on an air a few bits apart that
/// missed the column cache (#793).
pub(crate) const CONDENSE_TOLERANCE: Kelvin = TOLERANCE;

/// Calibration: the width in `ln CO₂` under which the thermostat's root
/// search stops, 1e-3, a tenth of a percent of the CO₂ (legacy
/// `THERMOSTAT_TOLERANCE`). Study 25 ("Solver constants"): at 1e-4
/// Earth moves under 0.01 K, a convergence test in tier 1
/// (`the_thermostat_tolerance_is_converged`).
pub(crate) const THERMOSTAT_TOLERANCE: f64 = 1e-3;

/// Calibration: the golden-section steps of the maximum greenhouse, 18
/// (legacy `GREENHOUSE_STEPS`), 0.618¹⁸ of its range. Study 25 ("Solver
/// constants"): at 30 steps the outer edge moves under 0.001 AU, a
/// convergence test in tier 3.
pub(crate) const GREENHOUSE_STEPS: usize = 18;

/// Definition: the decades of CO₂ under the most the air can hold that
/// the maximum greenhouse searches, 4 (legacy `GREENHOUSE_DECADES`): a
/// search range the reference maxima lie inside (study 25, "Solver
/// constants"; `the_maximum_greenhouse_lies_inside_its_range`).
pub(crate) const GREENHOUSE_DECADES: f64 = 4.0;

/// Calibration: the weight of each new radiative-convective equilibrium
/// in the upper atmosphere's loop, 0.7, the profile moving
/// `T ← T + 0.7 (T_RCE − T)` at each pass ([`rce_loop`]), and of each new
/// balance in the ground the next pass holds. Study
/// [46](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere)
/// § 3 fitted it on the loop probe: that Titan settled in 4 passes at
/// 0.7, against 8 at 1 and 6 at 0.5; study 49 § 4 measured it again on
/// seed 7 and the fixture Earth. Not fitted again on today's Titan, which
/// takes longer (#1471). For the ground it was taken over, not fitted
/// (the user's decision of 2026-12-27): over Titan's light times 1 to
/// 1.5, 0.7 and 0.5 settle every loop, 1 none from 1.19 up (#720). No source sets a relaxation. What was searched:
/// `docs/science/radiative-transfer.md`, "Calibrations of the
/// equilibrium".
pub(crate) const RCE_RELAXATION: f64 = 0.7;

/// Calibration: the most passes of the upper atmosphere's loop, 30
/// ([`rce_loop`]), past which it ends capped and the climate keeps its
/// state before the loop. Study
/// [49](https://github.com/cyboooooorg/map-generator/wiki/49-rce-loop-convergence)
/// § 8 (the user's choice of 2026-12-24): of the 807 loops that settle
/// over 14 archetypes and seeds 1 to 16, the slowest takes 23 passes.
/// Since the ground is damped too (#720), of the 873 that settle over 16
/// archetypes and the same seeds, the slowest takes 27.
/// What was searched:
/// `docs/science/radiative-transfer.md`, "Calibrations of the
/// equilibrium".
pub(crate) const RCE_PASS_CAP: usize = 30;

/// Calibration: the floor, 0.05 K, of what the upper profile may move at
/// a level between two successive passes of the upper atmosphere's loop
/// for it to settle ([`rce_loop`]): each level may move by what the
/// pass's equilibrium resolves there
/// (`science::radiation::rce::solve_rce`), or by this floor where the
/// equilibrium resolves finer (Wiki study 49 § 6, the user's option "2f"
/// of 2026-12-03). The value is the design's "Stops"
/// (`docs/superpowers/specs/2026-12-01-t11-rce-loop-design.md`), the loop
/// probe's rule, study
/// [46](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere)
/// § 9, "Cost", which the design extends to every level. No source sets
/// a stop for such a loop (study 49 § 6, "The literature"). What was
/// searched:
/// `docs/science/radiative-transfer.md`, "Calibrations of the
/// equilibrium".
pub(crate) const RCE_PROFILE_TOLERANCE_K: f64 = 0.05;

/// The light of one star on the planet, as plain values
/// (`timeline::StellarSource`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Light {
    /// The orbit-mean bolometric flux.
    pub flux: EarthFlux,
    /// The star's effective temperature, which sets the shortwave budget
    /// and the runaway limit.
    pub effective_temperature: Kelvin,
    /// The star's metallicity [M/H], which shapes its spectrum in the
    /// shortwave budget with its temperature (the trial's: the stars of a
    /// system share one, as their activity histories do).
    pub metallicity: Dex,
    /// The equilibrium temperature from this star alone, at the
    /// timeline's reference albedo: the warm start of the fixed point.
    pub equilibrium: Kelvin,
    /// The ozone column the air's O₂ holds under this star's light
    /// ([`ozone_column`] of the partial pressure of the bare air's O₂ and
    /// the star's temperature), which its light crosses in the shortwave
    /// budget. The climate never changes the air's O₂ weight (it does not
    /// condense), so the column is held for every air the solve tries,
    /// though the O₂'s partial pressure moves a little as other gases
    /// condense out (issue #749).
    pub ozone: DobsonUnit,
}

/// The rotation the climate reads (the spin, #677): the obliquity, which
/// weights the light on the ice caps, and whether the body is tidally
/// locked, whose ice forms on its night side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Rotation {
    /// The rotation period, which the heat transport reads.
    pub period: Traced<Day>,
    pub obliquity: Traced<Degree>,
    pub locked: Traced<bool>,
}

/// What the climate reads of a bare planet with a surface, as plain
/// values.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ClimateInputs {
    /// The light of each star, never empty: the trial's
    /// `StellarSources`, which refuse an empty list.
    pub sources: Vec<Light>,
    /// The bare air, the inventory of what condenses, as the chain keeps
    /// it: the weights of its gases (bar, [`Weights`]). The climate's air
    /// stays in weights throughout, a gas that condenses, collapses or is
    /// set by the thermostat leaving the others' weights as they are; a
    /// law that reads a partial pressure reads
    /// [`Weights::partial_pressures`] of the air at hand (issue #749).
    pub air: Weights,
    /// The water kept, liquid and ice or a runaway's steam, with the
    /// share of the surface its sea covers ([`Sea`]): the cover reads it
    /// while the body is wet, and the ocean share records its share
    /// (`record::sea_share`).
    pub sea: Sea,
    /// Whether the water ran away by its stars' light.
    pub runaway: bool,
    /// Whether the planet has plates, the carbonate thermostat.
    pub plates: bool,
    /// The internal heat through the surface.
    pub heat_flux: WattPerSquareMetre,
    /// The surface gravity.
    pub gravity: MetrePerSecondSquared,
    /// The radius.
    pub radius: Metre,
    /// The CO₂ outgassed: the carbon inventory, a weight.
    pub carbon: Bar,
    /// The CO₂ the cold trap froze onto the ground, a weight.
    pub frozen_co2: Bar,
    /// The SO₂ frost volcanoes lay on the ground.
    pub so2_frost: Bar,
    /// The volcanic intensity the snowball chance reads.
    pub volcanism: Fraction,
    /// The rotation period.
    pub rotation_period: Second,
    /// The obliquity.
    pub obliquity: Radian,
    /// Whether the body is tidally locked.
    pub locked: bool,
}

impl ClimateInputs {
    /// The hottest the surface can settle at: the effective temperature
    /// of the hottest star that lights it
    /// (`science::balance::second_law_ceiling`, the second law; study 41,
    /// issue #775).
    pub(crate) fn ceiling(&self) -> Kelvin {
        science::balance::second_law_ceiling(
            self.sources
                .iter()
                .filter(|s| s.flux.0 > 0.0)
                .map(|s| s.effective_temperature),
        )
    }

    /// The ozone column the infrared column lays out
    /// (`science::radiation::column::outgoing_longwave`): each star's
    /// ([`Light::ozone`]) weighted by its share of the planet's light,
    /// none without light. The air holds one layer of ozone made by its
    /// stars together; no source treats a planet of two hosts: a
    /// calibration, as methane's loss over several stars
    /// (`docs/science/ozone.md`, calibration 7;
    /// `docs/science/life-gases.md`, calibration 2).
    pub(crate) fn longwave_ozone(&self) -> DobsonUnit {
        let total = self.combined(|s| s.flux.0.max(0.0));
        if total <= 0.0 {
            return DobsonUnit(0.0);
        }
        DobsonUnit(
            self.sources
                .iter()
                .map(|s| s.flux.0.max(0.0) * s.ozone.0)
                .sum::<f64>()
                / total,
        )
    }

    /// The global-mean starlight at the top of its air before any albedo,
    /// `S₀/4 · Σ flux`, `S₀` the unit of the flux.
    pub(crate) fn insolation(&self) -> WattPerSquareMetre {
        let top = WattPerSquareMetre::from(EarthFlux(self.combined(|s| s.flux.0)));
        WattPerSquareMetre(top.0 / 4.0)
    }

    /// The factor on its starlight under `air` for the light its haze
    /// intercepts beyond its solid disc ([`hazy_disc`]), exactly 1 without
    /// haze (#1402). It reads the dry air whatever the vapour: the haze
    /// lies above it, and every balance of an air takes the same light.
    pub(crate) fn disc(&self, air: &Weights) -> f64 {
        let dry = Weights { h2o: 0.0, ..*air }.partial_pressures();
        hazy_disc(&dry, self.insolation(), self.radius, self.gravity)
    }

    /// The light of every star, each one's `each`, combined by
    /// [`combined_light`]: the one rule by which the light of several
    /// stars adds (#1217).
    pub(crate) fn combined(&self, each: impl Fn(&Light) -> f64) -> f64 {
        let (first, rest) = self.sources.split_first().expect("a planet has a star");
        let rest: Vec<f64> = rest.iter().map(&each).collect();
        combined_light(each(first), &rest)
    }

    /// The inputs of `bare`'s climate under `rotation`, with `so2_frost`
    /// of volcanic SO₂ frost on its ground; `None` for a planet that kept
    /// an envelope. The heat flux is the total internal power over the
    /// bulk's `4 π R²` (`heat_flux`), the gravity and radius the bulk's.
    /// `settled` is the one caller that sets `so2_frost` (#678).
    ///
    /// # Errors
    ///
    /// [`UnknownGas`] for a gas of the air without a [`Weights`] field.
    pub(crate) fn of(
        bare: &Bare,
        rotation: &Rotation,
        so2_frost: Bar,
    ) -> Result<Option<ClimateInputs>, UnknownGas> {
        let Some(surface) = bare.surface.as_ref() else {
            return Ok(None);
        };
        let bulk = bare.body.bulk();
        let radius = Metre::from(*bulk.radius.value());
        let heat = &bare.heat;
        let total = heat.total();
        let air = weights(&surface.atmosphere.partial)?;
        Ok(Some(ClimateInputs {
            sources: bare
                .trial
                .sources
                .iter()
                .map(|s| Light {
                    flux: *s.flux.value(),
                    effective_temperature: *s.effective_temperature.value(),
                    metallicity: *bare.trial.metallicity.value(),
                    equilibrium: *s.equilibrium.value(),
                    ozone: ozone_column(
                        Bar(air.partial_pressures().o2),
                        *s.effective_temperature.value(),
                    ),
                })
                .collect(),
            air,
            sea: Sea::of(
                *surface.water.inventory.value(),
                basin_capacity_oceans(*bulk.radius.value(), *bulk.surface_gravity.value()),
            ),
            runaway: *surface.water.runaway.value(),
            plates: *surface.regime.value() == TectonicRegime::Plates,
            heat_flux: heat_flux(total, radius),
            gravity: *bulk.surface_gravity.value(),
            radius,
            carbon: *surface.outgassed_co2.value(),
            frozen_co2: *surface.frozen_co2.value(),
            so2_frost,
            volcanism: *surface.volcanism.value(),
            rotation_period: Second::from(*rotation.period.value()),
            obliquity: Radian::from(*rotation.obliquity.value()),
            locked: *rotation.locked.value(),
        }))
    }
}

/// The weights of the gases of `partial`, bar, as the chain keeps them
/// ([`Weights::from_codes`]); a gas it lacks is none.
///
/// # Errors
///
/// [`UnknownGas`] for a gas without a [`Weights`] field.
pub(crate) fn weights(partial: &BTreeMap<Gas, Traced<Bar>>) -> Result<Weights, UnknownGas> {
    Weights::from_codes(partial.iter().map(|(gas, p)| (gas.code(), p.value().0)))
}

/// The numerical settings of a climate solve: one field per constant of
/// the solver, so that a convergence test swaps one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Numerics {
    /// The balance solves' tolerance and steps (`science::balance`).
    pub solver: Solver,
    /// [`SCAN_RATIO`].
    pub scan_ratio: f64,
    /// [`COLLAPSE_TOLERANCE`].
    pub collapse_tolerance: f64,
    /// [`COLLAPSE_ITERATIONS`].
    pub collapse_iterations: usize,
    /// [`COLLAPSE_STEP`]; zero steps the collapse plainly.
    pub collapse_step: f64,
    /// [`COLLAPSE_BALANCE_TOLERANCE`].
    pub collapse_balance_tolerance: Kelvin,
    /// [`THAW_STEPS`].
    pub thaw_steps: usize,
    /// [`ALBEDO_TOLERANCE_K`].
    pub albedo_tolerance: Kelvin,
    /// [`ALBEDO_ITERATIONS`].
    pub albedo_iterations: usize,
    /// [`ALBEDO_DAMPING`].
    pub albedo_damping: f64,
    /// [`ALBEDO_BRACKET`].
    pub albedo_bracket: f64,
    /// [`CONDENSE_ITERATIONS`].
    pub condense_iterations: usize,
    /// [`CONDENSE_TOLERANCE`].
    pub condense_tolerance: Kelvin,
    /// [`THERMOSTAT_TOLERANCE`].
    pub thermostat_tolerance: f64,
    /// [`GREENHOUSE_STEPS`].
    pub greenhouse_steps: usize,
    /// [`GREENHOUSE_DECADES`].
    pub greenhouse_decades: f64,
    /// The temperature at which the wet balance first tries the
    /// saturated column ([`RUNAWAY_PROBE_K`]); `None` always scans it.
    pub probe: Option<Kelvin>,
    /// Whether the maximum greenhouse is searched once per body, on its
    /// inventory air, and kept (#593 lever 2); `false` searches it again
    /// on each condensed air the thermostat is given, as legacy did, for
    /// the tier-3 test that measures the departure.
    pub greenhouse_once: bool,
}

impl Numerics {
    /// The solver's constants: [`SOLVER`] and those of
    /// this module, the probe on and the maximum greenhouse searched
    /// once.
    pub(crate) const DEFAULT: Numerics = Numerics {
        solver: SOLVER,
        scan_ratio: SCAN_RATIO,
        collapse_tolerance: COLLAPSE_TOLERANCE,
        collapse_iterations: COLLAPSE_ITERATIONS,
        collapse_step: COLLAPSE_STEP,
        collapse_balance_tolerance: COLLAPSE_BALANCE_TOLERANCE,
        thaw_steps: THAW_STEPS,
        albedo_tolerance: ALBEDO_TOLERANCE_K,
        albedo_iterations: ALBEDO_ITERATIONS,
        albedo_damping: ALBEDO_DAMPING,
        albedo_bracket: ALBEDO_BRACKET,
        condense_iterations: CONDENSE_ITERATIONS,
        condense_tolerance: CONDENSE_TOLERANCE,
        thermostat_tolerance: THERMOSTAT_TOLERANCE,
        greenhouse_steps: GREENHOUSE_STEPS,
        greenhouse_decades: GREENHOUSE_DECADES,
        probe: Some(RUNAWAY_PROBE_K),
        greenhouse_once: true,
    };
}
