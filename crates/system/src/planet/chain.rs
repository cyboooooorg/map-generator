//! The planet chain behind [`super::Chain`] and [`super::model`]: the
//! composition drawn from the trial seed, the ground, the spin, the
//! climate and its boil loop, the steam world, life and the class, then,
//! for `model`, the [`PlanetState`] built from what the chain recorded.
//!
//! Every draw derives from the trial seed (`trial.seed`), never from the
//! trace: the composition ([`draw`]), the snowball and life draws, drawn
//! once here as values and passed down, and the spin `Chain` draws.
//! So the same trial gives the same answer on both paths.

use super::bare::{Bare, Formed, Ground, formed, rock_of};
use super::classify::classify;
use super::codes;
use super::draws::{self, Drawn, LABELS, Leaf, Shift, draw_shifted, snowball_draw, uniform_draw};
use super::enveloped::Body;
use super::heat::body_tidal_kind;
use super::ice_shell::{cut_water, frozen, ice_shell};
use super::interior::{Interior, InteriorError, Water};
use super::life::{Living, living};
use super::settled::{enveloped, settled_on};
use crate::archetype::{self, AirQuantity};
use crate::climate::Rotation;
use crate::climate::body::{ZonalInputs, annual_insolation, annual_tilt};
use crate::climate::codes as climate_codes;
use crate::climate::record::{Climate, WaterCycle, ZonalCauses, dry_gas_nodes, sea_share, zonal};
use crate::impact::{self, ImpactMoon};
use crate::impacts::impacts;
use crate::spin::{self, RockySpin};
use crate::terrain::terrain;
use crate::{Placement, SystemError, Trial};
use science::energy_balance::annual::AnnualIce;
use science::energy_balance::insolation::Seasons;
use science::energy_balance::moisture::{
    AVAILABLE_SHARE, TRANSFER_VELOCITY, WaterInputs, hadley_edge, ocean_transport, water_cycle,
};
use science::energy_balance::seasonal::{Profile, seasonal};
use science::orbit::mean_flux_factor;
use science::outgassing::column_mass;
use science::units::{
    Bar, Degree, EarthFlux, Fraction, Kilogram, Metre, Pascal, Radian, Second, WattPerSquareMetre,
};
use science::volatiles::{AMMONIA_FACTOR_MAX, ICE_NH3};
use science::water::boiling_temperature;
use timeline::{
    Bulk, Code, Composition, Gas, IceShell, InteriorProfile, Layer, LiquidKind, NodeId, Orbit,
    PlanetClass, PlanetState, Provenance, RadialSamples, Spin, SpinState, StellarSources, Surface,
    SurfaceLiquid, TargetOutcome, Trace, Traced, ZonalClimate,
};

/// Where the chain's rotation comes from (B3).
#[derive(Clone, Copy, Debug)]
pub(super) enum Spun<'a> {
    /// `Chain`: the obliquity is drawn from the trial seed
    /// ([`spin::obliquity`]), the one the draw gives the placement.
    Trial,
    /// A given spin, both of whose nodes the climate reads itself: a
    /// test's period and obliquity.
    #[cfg(test)]
    Placed(&'a Spin),
    /// `model` without a carried chain: the placement's obliquity node,
    /// which the climate reads itself, and the period drawn as
    /// `Spun::Trial` draws it, from the formed radius
    /// ([`spin::rocky_period`]). The placement's own period was drawn from
    /// the final radius, which the climate cannot read.
    Obliquity(&'a Traced<Degree>),
}

/// What the chain gives.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Chained {
    /// The settled planet and its life.
    pub living: Living,
    /// The class, recorded.
    pub class: Traced<PlanetClass>,
    /// The rotation the climate read; `None` without a surface.
    pub rotation: Option<Rotation>,
    /// The spin the rotation comes from, the one published; `None`
    /// without a surface.
    pub spin: Option<Spin>,
    /// One outcome per target of the asked archetype: its methane stock's
    /// (`Air::methane_target`), then its backward search's; empty without
    /// one.
    pub targets: Vec<Traced<TargetOutcome>>,
    /// The impact moon the rocky planet keeps, which braked its spin
    /// ([`impact::braked_by_moon`]); `None` for a moon, a giant or a
    /// planet without one.
    pub impact_moon: Option<ImpactMoon>,
    /// What the backward search of [`chain`] left on the draw's factors,
    /// the birth inventories [`chain_at`] draws again at another date;
    /// the default without a search.
    pub shift: Shift,
}

/// Calibration: the backward search's tolerance, 1 % of each target
/// (Wiki study 74, option A): the target defines the archetype, so the
/// tolerance is numerical, not a body's spread (Mars's seasons swing its
/// pressure from 4.0 to 8.7 mbar about an annual mean of 6.36). The
/// present air is proportional to the factors (study 74), so one step
/// lands within it.
const SEARCH_TOLERANCE: f64 = 0.01;

/// Calibration: the most chain runs of a backward search, 3 (study 74): a
/// response proportional to the factors needs 2.
const SEARCH_RUNS: usize = 3;

/// The chain of `trial`, its composition drawn from the trial seed and its
/// snowball and life draws from the seed's `planet/snowball` and
/// `planet/life` sub-seeds ([`chain_with`]).
///
/// An asked archetype with air targets (`archetype::AirTarget`, #1079)
/// searches backwards for its birth inventories: each run records the
/// targets, draws, chains and reads the present air; a target missed by
/// more than [`SEARCH_TOLERANCE`] scales the factors it moves
/// ([`next_scale`]: by target over present, then a log-log secant), a scale
/// on NH3 at most [`AMMONIA_FACTOR_MAX`], and the chain runs again from the
/// trace it started on, at most [`SEARCH_RUNS`] times. The last run is
/// kept, with one `planet.archetype.target.*` outcome per target, from its
/// goal and the present value, published in the state: a target missed is
/// recorded as unreachable, never silent.
///
/// # Errors
///
/// The errors of each step: the planet's as [`SystemError::Planet`], the
/// spin's as they are.
pub(super) fn chain(
    trial: &Trial,
    spun: Spun<'_>,
    trace: &mut Trace,
) -> Result<Chained, SystemError> {
    let snowball = snowball_draw(trial);
    let life = uniform_draw(trial.seed.derive(LABELS.life));
    let targets = trial
        .archetype
        .as_ref()
        .and_then(archetype::composition)
        .map_or(&[][..], |a| a.targets);
    let start = (!targets.is_empty()).then(|| trace.clone());
    // Each target's scale on the factors it moves, and its (scale,
    // present) runs; `None` once no positive scale can reach it.
    let mut scale: Vec<Option<f64>> = vec![Some(1.0); targets.len()];
    let mut runs: Vec<Vec<(f64, f64)>> = vec![Vec::new(); targets.len()];
    for run in 1..=SEARCH_RUNS {
        let aimed = targets
            .iter()
            .map(|t| trace.leaf(Code::of(goal_code(t.quantity)), t.value, Provenance::Input))
            .collect::<Result<Vec<_>, _>>()?;
        let mut shift = Shift::default();
        for ((t, node), k) in targets.iter().zip(&aimed).zip(&scale) {
            for &gas in t.moves {
                if let Some(k) = k.filter(|k| *k != 1.0) {
                    shift.dex[factor(gas)] = k.log10();
                    shift.cause[factor(gas)] = Some(node.node());
                }
            }
        }
        let drawn = draw_shifted(trial.seed, trial, trace, &shift)?;
        let mut chained = chain_with(trial, &drawn, spun, snowball, life, trace)?;
        let present = targets
            .iter()
            .map(|t| present(&chained, t.quantity))
            .collect::<Vec<_>>();
        let mut missed = false;
        for (i, t) in targets.iter().enumerate() {
            let (Some(k), Some(now)) = (scale[i], present[i]) else {
                continue;
            };
            if t.moves.is_empty() || within(now.value().0, t.value.0) {
                continue;
            }
            runs[i].push((k, now.value().0));
            let max = if t.moves.contains(&Gas::Nh3) {
                AMMONIA_FACTOR_MAX
            } else {
                f64::INFINITY
            };
            scale[i] = next_scale(&runs[i], t.value.0, max);
            missed |= scale[i].is_some();
        }
        if !missed || run == SEARCH_RUNS {
            for ((t, node), now) in targets.iter().zip(&aimed).zip(&present) {
                let outcome = if now.is_some_and(|now| within(now.value().0, t.value.0)) {
                    TargetOutcome::Reached
                } else {
                    TargetOutcome::Unreachable
                };
                let from = now.map_or(vec![node.node()], |now| vec![node.node(), now.node()]);
                let code = Code::of(target_code(t.quantity));
                chained.targets.push(trace.record(code, outcome, &from)?);
            }
            chained.shift = shift;
            return Ok(chained);
        }
        *trace = start.clone().expect("a search starts from its trace");
    }
    unreachable!("the last run returns")
}

/// The chain of `trial`, the trial of the chain `present` set at another
/// date (`Trial::at`, #1526): the composition drawn again from the trial
/// seed with the birth inventories the present's search found
/// (`Chained::shift`), then [`chain_with`] once, with the same snowball
/// and life draws. Nothing is searched: the targets define the archetype
/// at its present, and their outcomes are the present's.
///
/// # Errors
///
/// As [`chain`].
pub(super) fn chain_at(
    trial: &Trial,
    present: &Chained,
    spun: Spun<'_>,
    trace: &mut Trace,
) -> Result<Chained, SystemError> {
    let snowball = snowball_draw(trial);
    let life = uniform_draw(trial.seed.derive(LABELS.life));
    let drawn = draw_shifted(trial.seed, trial, trace, &present.shift)?;
    let mut chained = chain_with(trial, &drawn, spun, snowball, life, trace)?;
    let searched = trial
        .archetype
        .as_ref()
        .and_then(archetype::composition)
        .map_or(0, |a| a.targets.len());
    let kept = present.targets.len().saturating_sub(searched);
    chained.targets.extend_from_slice(&present.targets[kept..]);
    chained.shift = present.shift;
    Ok(chained)
}

/// Whether `present` lies within [`SEARCH_TOLERANCE`] of `goal`.
pub(super) fn within(present: f64, goal: f64) -> bool {
    (present / goal - 1.0).abs() <= SEARCH_TOLERANCE
}

/// The next scale of a target's factors from its `runs` (scale, present):
/// proportional after one run, the air's main gases scaling with their
/// inventory (study 74); then the secant through the last two in
/// `ln present` against `ln scale`, exact for a present air that is a
/// power of the scale; at most `max`. `None` when the runs give no
/// positive scale (the air did not grow with the factors), or the last
/// run's own, at `max`: running it again would change nothing.
pub(super) fn next_scale(runs: &[(f64, f64)], goal: f64, max: f64) -> Option<f64> {
    let next = match runs {
        [] => return None,
        [(k, p)] => k * goal / p,
        [.., (k1, p1), (k2, p2)] => {
            let slope = (p2 / p1).ln() / (k2 / k1).ln();
            // A NaN slope fails the test too.
            if slope.is_nan() || slope <= 0.0 {
                return None;
            }
            k2 * (goal / p2).powf(1.0 / slope)
        }
    };
    let last = runs.last()?.0;
    (next.is_finite() && next > 0.0)
        .then(|| next.min(max))
        .filter(|&next| next != last)
}

/// The scatter index of a factor the search moves: CO2, N2 or NH3.
fn factor(gas: Gas) -> usize {
    match gas {
        Gas::Co2 => 0,
        Gas::N2 => 1,
        Gas::Nh3 => 4,
        other => unreachable!("no archetype searches on {other:?}"),
    }
}

/// The present value of `quantity` in the chain's air, `None` without a
/// climate (a planet that kept an envelope) or without that gas.
fn present(chained: &Chained, quantity: AirQuantity) -> Option<Traced<Bar>> {
    let air = &chained.living.settled.climate.as_ref()?.atmosphere;
    match quantity {
        AirQuantity::Pressure => Some(air.surface_pressure),
        AirQuantity::Weight(gas) => air.partial.get(&gas).copied(),
    }
}

/// The code of a goal's node.
fn goal_code(quantity: AirQuantity) -> &'static str {
    match quantity {
        AirQuantity::Pressure => codes::ARCHETYPE_GOAL_PRESSURE,
        AirQuantity::Weight(Gas::N2) => codes::ARCHETYPE_GOAL_N2,
        AirQuantity::Weight(Gas::Co2) => codes::ARCHETYPE_GOAL_CO2,
        AirQuantity::Weight(other) => unreachable!("no target on {other:?}"),
    }
}

/// The code of a target's outcome.
fn target_code(quantity: AirQuantity) -> &'static str {
    match quantity {
        AirQuantity::Pressure => codes::ARCHETYPE_TARGET_PRESSURE,
        AirQuantity::Weight(Gas::N2) => codes::ARCHETYPE_TARGET_N2,
        AirQuantity::Weight(Gas::Co2) => codes::ARCHETYPE_TARGET_CO2,
        AirQuantity::Weight(other) => unreachable!("no target on {other:?}"),
    }
}

/// The ground of a trial ([`formed`]), the first step of the chain: a
/// planet that kept an envelope is chained to its class there, with no
/// spin and no surface; a planet with a surface waits for its climate.
pub(super) enum Grounded {
    /// The whole chain of a planet that kept an envelope.
    Enveloped(Box<Chained>),
    /// The formed ground of a planet with a surface.
    Formed(Box<Formed>),
}

/// The ground of `trial` of composition `drawn`: [`formed`], and for a
/// planet that kept an envelope its settled envelope and class.
///
/// # Errors
///
/// As [`chain`].
pub(super) fn grounded(
    trial: &Trial,
    drawn: &Drawn,
    trace: &mut Trace,
) -> Result<Grounded, SystemError> {
    Ok(match formed(trial, drawn, trace)? {
        Ground::Enveloped(bare) => {
            let settled = enveloped(*bare);
            let class = classify(trial, &settled, trace)?;
            Grounded::Enveloped(Box::new(Chained {
                living: Living {
                    settled,
                    life: None,
                },
                class,
                rotation: None,
                spin: None,
                targets: Vec::new(),
                impact_moon: None,
                shift: Shift::default(),
            }))
        }
        Ground::Formed(f) => Grounded::Formed(f),
    })
}

/// The chain of `trial` of composition `drawn`, with the snowball draw
/// `snowball` and the life draw `life` (values):
///
/// 1. the ground ([`formed`]); a planet that kept an envelope has no
///    rotation, and is classified as it is;
/// 2. the rotation: the obliquity drawn from the trial seed with the
///    rocky law (`Spun::Trial`, [`spin::obliquity`]: every class a body
///    with a surface can get takes it; the trial's archetype, whose
///    asked obliquity is an input) or the placement's node
///    (`Spun::Obliquity`, the period drawn as `Spun::Trial` draws it), or
///    a given spin (`Spun::Placed`), braked by the star's tides unless
///    given, and `locked` from its spin state, true when synchronous
///    (#604);
/// 3. the climate and its boil loop ([`settled_on`]), life and the
///    second solve ([`living`]), the class ([`classify`]).
///
/// # Errors
///
/// As [`chain`].
pub(super) fn chain_with(
    trial: &Trial,
    drawn: &Drawn,
    spun: Spun<'_>,
    snowball: Leaf<f64>,
    life: f64,
    trace: &mut Trace,
) -> Result<Chained, SystemError> {
    let f = match grounded(trial, drawn, trace)? {
        Grounded::Enveloped(chained) => return Ok(*chained),
        Grounded::Formed(f) => f,
    };
    let radius = *f.body.bulk().radius.value();
    let (spin, impact_moon) = match spun {
        Spun::Trial => {
            let rocky = spin::rocky(
                trial.archetype.as_ref().and_then(archetype::placement),
                trial.seed,
                &trial.mass,
                radius,
                trace,
            )?;
            braked(trial, &f, rocky, trace)?
        }
        #[cfg(test)]
        Spun::Placed(spin) => (spin.clone(), None),
        Spun::Obliquity(obliquity) => {
            let rotation_period = spin::rocky_period(
                trial.archetype.as_ref().and_then(archetype::placement),
                trial.seed,
                &trial.mass,
                radius,
                trace,
            )?;
            let primordial = RockySpin {
                rotation_period,
                obliquity: *obliquity,
            };
            braked(trial, &f, primordial, trace)?
        }
    };
    let (spin, tilt) = spin::moon_tilt(spin, trial, trace)?;
    // Locked to the star: a synchronous planet. A synchronous moon is
    // locked to its planet and turns once per orbit under the Sun.
    let synchronous = matches!(spin.state.value(), SpinState::Synchronous { .. });
    let locked = trace.record(
        Code::of(codes::SPIN_LOCKED),
        synchronous && trial.heliocentric.is_none(),
        &[spin.state.node()],
    )?;
    let rotation = Rotation {
        period: spin.rotation_period,
        obliquity: tilt,
        locked,
    };
    let settled = settled_on(*f, &rotation, snowball, trace)?;
    let mut living = living(settled, &trial.age, life, &rotation, snowball, trace)?;
    record_ocean_share(&mut living, trace)?;
    let class = classify(trial, &living.settled, trace)?;
    debug_assert!(
        !spin::is_giant(*class.value()),
        "a planet with a surface takes the rocky spin law: {:?}",
        class.value()
    );
    let surface = living.settled.bare.surface.as_ref();
    let targets = surface.and_then(|s| s.methane_target).into_iter().collect();
    Ok(Chained {
        living,
        class,
        rotation: Some(rotation),
        spin: Some(spin),
        targets,
        impact_moon,
        shift: Shift::default(),
    })
}

/// The spin the primary's tides leave to the formed planet `f` of
/// `trial`, born with `primordial` ([`spin::tidal`]): its mass and radius
/// now, its structure's moment of inertia and its tidal response
/// ([`body_tidal_kind`], as its tidal heat's). A planet (not a moon)
/// first takes the impact moon it may keep and the spin that moon leaves
/// it, then the star's tides on that spin ([`impact::braked_by_moon`]).
fn braked(
    trial: &Trial,
    f: &Formed,
    primordial: RockySpin,
    trace: &mut Trace,
) -> Result<(Spin, Option<ImpactMoon>), SystemError> {
    let bulk = f.body.bulk();
    let envelope = f.drawn.envelope_fraction;
    let interior = rock_of(&f.body);
    let from = vec![
        bulk.radius.node(),
        envelope.node(),
        interior.central_pressure.node(),
        interior.composition.water_fraction.node(),
    ];
    let kind = body_tidal_kind(&f.body, envelope.value().get());
    if trial.heliocentric.is_some() {
        let body = spin::Braked {
            mass: &bulk.mass,
            radius: *bulk.radius.value(),
            moment_of_inertia: Some(interior.structure.moment_of_inertia),
            kind,
            from,
        };
        return Ok((spin::tidal(primordial, &body, trial, trace)?, None));
    }
    let body = impact::Body {
        mass: &bulk.mass,
        radius: *bulk.radius.value(),
        moment_of_inertia: interior.structure.moment_of_inertia,
        density: *bulk.mean_density.value(),
        kind,
        from,
    };
    impact::braked_by_moon(primordial, &body, trial, trace)
}

/// Records the ocean share of the published climate once, on the water
/// of the surface: for liquid water, and for a water sea that froze over
/// (no liquid, some water that did not run away, the climate frozen over:
/// [`Climate::frozen_over`], whatever the plates, so that a body without
/// plates, labelled temperate however cold, keeps its frozen sea, #794).
/// [`state_of`] and [`liquid`] reuse the node.
fn record_ocean_share(living: &mut Living, trace: &mut Trace) -> Result<(), InteriorError> {
    let bare = &mut living.settled.bare;
    let (Some(climate), Some(ground)) = (living.settled.climate.as_ref(), bare.surface.as_mut())
    else {
        return Ok(());
    };
    let frozen = climate.liquid.is_none()
        && ground.water.inventory.value().0 > 0.0
        && !*ground.water.runaway.value()
        && *climate.frozen_over.value();
    let bulk = bare.body.bulk();
    ground.water.ocean_share = sea_share(
        &ground.water,
        climate.sea,
        climate.liquid.as_ref(),
        frozen.then_some(&climate.frozen_over),
        [bulk.radius.node(), bulk.surface_gravity.node()],
        trace,
    )?;
    ground.water.can_be_liquid = Some(can_be_liquid(climate.atmosphere.surface_pressure, trace)?);
    Ok(())
}

/// Whether liquid water can stand at the surface
/// ([`WATER_CAN_BE_LIQUID`](codes::WATER_CAN_BE_LIQUID)): the boiling
/// point exists at `pressure`, at or above water's triple point, the law
/// [`science::surface::liquid`] reads (#1011). The world lays no soil and
/// no salt without it.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn can_be_liquid(
    pressure: Traced<Bar>,
    trace: &mut Trace,
) -> Result<Traced<bool>, InteriorError> {
    let liquid = boiling_temperature(Pascal::from(*pressure.value())).is_some();
    Ok(trace.record(
        Code::of(codes::WATER_CAN_BE_LIQUID),
        liquid,
        &[pressure.node()],
    )?)
}

/// The [`PlanetState`] of `placement` from the chain `chained` run on its
/// trial (B5, B6, B13): the kept planet's composition, bulk and heat, the
/// trial's sources, age and orbit, the spin ([`published_spin`]), the
/// body's layers, and the surface of the climate life left.
///
/// # Errors
///
/// The errors of the trace.
pub(super) fn state_of(
    placement: &Placement,
    chained: Chained,
    trace: &mut Trace,
) -> Result<PlanetState, InteriorError> {
    let spin = published_spin(placement, &chained);
    // The seasons read the tilt the climate read: a planet's obliquity, a
    // synchronous moon's equator against its planet's orbit
    // ([`spin::moon_tilt`]).
    let seasons = chained.rotation.map_or_else(
        || spin.clone(),
        |rotation| Spin {
            obliquity: rotation.obliquity,
            ..spin.clone()
        },
    );
    let zonal = zonal_of(placement, &seasons, &chained, trace)?;
    let Chained {
        living,
        class,
        targets,
        ..
    } = chained;
    let bare = &living.settled.bare;
    let trial = &placement.trial;
    let bulk: Bulk = bare.body.bulk().clone();
    let mut layers: Vec<Layer> = bare.body.layers().into_iter().map(Layer::from).collect();
    let ice_shell = match (living.settled.climate.as_ref(), &bare.surface, &bare.body) {
        (Some(climate), Some(_), Body::Rocky(interior)) => {
            let shell = published_shell(bare, interior, climate, trace)?;
            if let Some(shell) = &shell {
                layers = cut_water(layers, shell, interior, trace)?;
            }
            shell
        }
        _ => None,
    };
    let samples = trace.leaf(
        Code::of(codes::INTERIOR_SAMPLES),
        RadialSamples(Vec::new()),
        Provenance::Imposed,
    )?;
    let surface = match (living.settled.climate.as_ref(), bare.surface.as_ref()) {
        (Some(climate), Some(ground)) => Some(Surface {
            regime: ground.regime,
            core: ground.core.clone(),
            water: ground.water.clone(),
            atmosphere: Some(climate.atmosphere.clone()),
            climate: climate.global.clone(),
            liquid: liquid(climate, &ground.water, &bulk, trace)?,
            terrain: terrain(bare, climate, trace)?,
            impacts: impacts(&trial.sources, trial.star_orbit(), &bulk, trace)?,
            life: living.life.expect("a climate has a life node"),
            zonal,
            ice_shell,
        }),
        _ => None,
    };
    let wind_profile = match &bare.body {
        Body::MiniNeptune { .. } => {
            let (profile, provenance) = draws::wind_profile(trial);
            Some(trace.leaf(Code::of(codes::WIND_PROFILE), profile, provenance)?)
        }
        Body::Rocky(_) | Body::Giant(_) => None,
    };
    Ok(PlanetState {
        sources: trial.sources.clone(),
        age: trial.age,
        // The eccentricity the tides left a giant's drawn moon (#1520); the
        // chain damps no planet's.
        orbit: Orbit {
            eccentricity: if trial.heliocentric.is_some() {
                bare.trial.orbit.eccentricity
            } else {
                trial.orbit.eccentricity
            },
            ..trial.orbit.clone()
        },
        // The year round the star: a planet's orbital period, a moon's
        // planet's.
        year: trial.star_orbit().period,
        spin,
        bulk,
        composition: Composition {
            core_mass_fraction: bare.drawn.core_mass_fraction,
            water_fraction: bare.drawn.water_fraction,
        },
        class,
        heat: bare.heat.clone(),
        interior: InteriorProfile { layers, samples },
        envelope_fraction: bare.drawn.envelope_fraction,
        remnant_core: bare.remnant_core,
        wind_profile,
        surface,
        targets,
    })
}

/// The ice shell of the settled planet `bare` of `interior` under its
/// final `climate` (`planet.surface.ice-shell`, contract C-IS1 of #537):
/// `None` unless its surface is frozen water ([`frozen`]) over a
/// condensed water layer ([`ice_shell`]) whose base is warmer than the
/// surface. Its ice carries the drawn
/// ammonia per kilogram (legacy's `nh3_of_ice`): the inventory's NH3,
/// [`ICE_NH3`] times the ice, times its scatter as `air` draws it, over
/// the water layer's mass, the ice the inventory reads
/// (`water::surface_water`), so `ICE_NH3 × 10^scatter`.
///
/// # Errors
///
/// The errors of the trace.
fn published_shell(
    bare: &Bare,
    interior: &Interior,
    climate: &Climate,
    trace: &mut Trace,
) -> Result<Option<Traced<IceShell>>, InteriorError> {
    let surface = climate.global.surface_temperature;
    let liquid = climate.liquid.map(|l| *l.value());
    let Water::Layer { mass, .. } = interior.water else {
        return Ok(None);
    };
    if !frozen(*surface.value(), liquid) {
        return Ok(None);
    }
    let scatter = bare.drawn.volatiles.nh3;
    // Definition: a scatter in dex multiplies by 10^dex.
    let nh3 = Fraction::clamped(ICE_NH3 * 10f64.powf(scatter.value().0))
        .map_err(InteriorError::NotAFraction)?;
    let Some(shell) = ice_shell(interior, &bare.heat, *surface.value(), nh3) else {
        return Ok(None);
    };
    let heat = &bare.heat;
    let mut from = vec![
        surface.node(),
        heat.radiogenic.node(),
        heat.tidal.node(),
        heat.secular.node(),
        interior.central_pressure.node(),
        interior.bulk.surface_gravity.node(),
        mass.node(),
        scatter.node(),
    ];
    from.extend(climate.liquid.map(|l| l.node()));
    // The solver reads the radii and masses of the shells (`water_layer`).
    for s in &interior.shells {
        from.extend([s.outer_radius.node(), s.mass.node()]);
    }
    Ok(Some(trace.record(
        Code::of(codes::SURFACE_ICE_SHELL),
        shell,
        &from,
    )?))
}

/// The published spin of `placement` modelled by `chained`: the rotation
/// the climate read for a planet with a surface, the placement's spin
/// otherwise. With a carried chain the two are the same nodes; without
/// one, the chain drew the period from the formed radius
/// (`Spun::Obliquity`), and the placement's, from the final radius, is
/// not the one the climate read.
fn published_spin(placement: &Placement, chained: &Chained) -> Spin {
    chained
        .spin
        .clone()
        .unwrap_or_else(|| placement.spin.clone())
}

/// The zonal and seasonal climate of the published chain `chained`, run
/// on the trial of `placement` with the published spin `spin`: the annual balance and the ice its solve
/// settled with ([`Climate::zonal`]), and the seasonal solve on them, once
/// per published planet, never in the trials' or the probes' solves.
/// `None` without a surface, for a tidally locked rotator, and when the
/// seasonal profile leaves its domain (a temperature at or below 0 K,
/// [`seasonal`], #1145).
///
/// # Errors
///
/// The errors of the trace.
fn zonal_of(
    placement: &Placement,
    spin: &Spin,
    chained: &Chained,
    trace: &mut Trace,
) -> Result<Option<ZonalClimate>, InteriorError> {
    let (Some(climate), Some(ground)) = (
        chained.living.settled.climate.as_ref(),
        chained.living.settled.bare.surface.as_ref(),
    ) else {
        return Ok(None);
    };
    let Some(inputs) = climate.zonal else {
        return Ok(None);
    };
    let orbit = placement.trial.star_orbit();
    let tilt = annual_tilt(Radian::from(*spin.obliquity.value()));
    let Some(profile) = seasonal_profile(placement, spin, &inputs, ground.water.ocean_share) else {
        return Ok(None);
    };
    let ocean = ground.water.ocean_share.map(|share| *share.value());
    let surface_pressure = *climate.atmosphere.surface_pressure.value();
    // No cycle without air over a water sea, nor where `water_cycle`
    // gives `None`: where nothing can evaporate, or should the Hadley
    // branch's stability fail at an edge (a guard, unreachable by
    // construction). The trace does not tell those two apart.
    let cycle = water_runs(surface_pressure, ocean)
        .then(|| {
            let ocean = ocean.expect("the cycle runs over a sea");
            let hadley = hadley_edge(
                surface_pressure,
                tilt,
                Second::from(*spin.rotation_period.value()),
                Second::from(*orbit.period.value()),
            );
            let transport = ocean_transport(
                &profile,
                ocean,
                inputs.line,
                Pascal::from(surface_pressure),
                &inputs.air,
                hadley.latitude,
            );
            water_cycle(&WaterInputs {
                profile: &profile,
                ocean,
                air: &inputs.air,
                pressure: Pascal::from(surface_pressure),
                available_share: AVAILABLE_SHARE,
                surface_light: inputs.surface_light,
                insolation: inputs.annual.q,
                hadley: hadley.latitude,
                ocean_transport: &transport,
                transfer_velocity: TRANSFER_VELOCITY,
            })
            .map(|water| WaterCycle { hadley, water })
        })
        .flatten();
    let bulk = chained.living.settled.bare.body.bulk();
    let fluxes: Vec<NodeId> = placement
        .trial
        .sources
        .iter()
        .map(|source| source.flux.node())
        .collect();
    // The light a hazy disc intercepts, read by the profile on top of the
    // stars' fluxes; a body without haze takes those alone.
    let insolation = (inputs.disc > 1.0)
        .then(|| {
            let mut from = fluxes.clone();
            from.extend(dry_gas_nodes(climate));
            from.extend([bulk.radius.node(), bulk.surface_gravity.node()]);
            trace.record(
                Code::of(climate_codes::ZONAL_INSOLATION),
                inputs.annual.q,
                &from,
            )
        })
        .transpose()?
        .map(|q| q.node());
    let causes = ZonalCauses {
        water: ground.water.inventory.node(),
        radius: bulk.radius.node(),
        rotation_period: spin.rotation_period.node(),
        obliquity: spin.obliquity.node(),
        orbit: [
            orbit.period.node(),
            orbit.eccentricity.node(),
            orbit.perihelion_longitude.node(),
        ],
        fluxes,
        insolation,
        ocean_share: ground.water.ocean_share.map(|share| share.node()),
        fallout: ground.fallout.node(),
        clean_ice: ground.ice.map(|ice| ice.albedo.node()),
    };
    zonal(&inputs, profile, cycle, climate, &causes, trace).map(Some)
}

/// The circular flux of each of `sources`, W m⁻² (`S₀/4`): the mean flux
/// it carries without the factor of the eccentricity `e`, with what the
/// haze intercepts beyond the solid disc (`disc`,
/// [`ZonalInputs::disc`]), as the annual balance's insolation (#1402).
pub(super) fn seasonal_fluxes(sources: &StellarSources, e: Fraction, disc: f64) -> Vec<f64> {
    sources
        .iter()
        .map(|source| {
            let circular = source.flux.value().0 / mean_flux_factor(e);
            WattPerSquareMetre::from(EarthFlux(circular)).0 / 4.0 * disc
        })
        .collect()
}

/// The seasonal solve of the zonal climate `inputs` on the orbit of
/// `placement` at the published spin `spin`, over a sea of `ocean_share`
/// (none without a sea): the profile [`zonal_of`] publishes and its water
/// cycle reads; `None` out of the profile's domain ([`seasonal`]).
pub(super) fn seasonal_profile(
    placement: &Placement,
    spin: &Spin,
    inputs: &ZonalInputs,
    ocean_share: Option<Traced<Fraction>>,
) -> Option<Profile> {
    let orbit = placement.trial.star_orbit();
    let e = *orbit.eccentricity.value();
    let tilt = annual_tilt(Radian::from(*spin.obliquity.value()));
    let fluxes = seasonal_fluxes(&placement.trial.sources, e, inputs.disc);
    seasonal(
        &inputs.annual,
        &annual_insolation(tilt),
        &AnnualIce {
            sheets: inputs.extent,
            line: inputs.line,
        },
        &Seasons::new(tilt, e, Radian::from(*orbit.perihelion_longitude.value())),
        &fluxes,
        ocean_share.map_or(Fraction::new(0.0).expect("0 is a fraction"), |share| {
            *share.value()
        }),
        inputs.columns,
        inputs.mean,
        Second::from(*orbit.period.value()),
    )
}

/// Whether the water cycle runs: air over a water sea, liquid or frozen
/// (#794), whose share is above 0. Without air nothing evaporates, and
/// without a sea the cycle has no source the law models.
pub(crate) fn water_runs(pressure: Bar, ocean_share: Option<Fraction>) -> bool {
    pressure.0 > 0.0 && ocean_share.is_some_and(|share| share.get() > 0.0)
}

/// The liquid at the surface of `climate` (B6): water's inventory is the
/// water's node and its share under water [`sea_share`]'s; a condensate's
/// inventory is the column mass of its partial on the ground
/// ([`column_mass`]), its share an imposed 0 (not solved here: the world
/// lays its sea from the inventory, #773), as lava's inventory and share
/// (no sea).
fn liquid(
    climate: &Climate,
    water: &timeline::Water,
    bulk: &Bulk,
    trace: &mut Trace,
) -> Result<Option<SurfaceLiquid>, InteriorError> {
    let Some(kind) = climate.liquid else {
        return Ok(None);
    };
    let zero = Fraction::new(0.0).expect("0 is a fraction");
    let imposed_share = |trace: &mut Trace| {
        trace.leaf(
            Code::of(climate_codes::SURFACE_OCEAN_SHARE),
            zero,
            Provenance::Imposed,
        )
    };
    let condensate = match kind.value() {
        LiquidKind::Water => {
            let share = water.ocean_share.expect("the liquid is water");
            return Ok(Some(SurfaceLiquid {
                kind,
                inventory: water.inventory,
                ocean_share: share,
            }));
        }
        LiquidKind::Hydrocarbons => climate.condensate.get(&Gas::Ch4),
        LiquidKind::Nitrogen => climate.condensate.get(&Gas::N2),
        // Lava, and a kind the contract adds later: an imposed 0.
        _ => None,
    };
    let inventory = match condensate {
        Some(pressure) => trace.record(
            Code::of(codes::LIQUID_INVENTORY),
            column_mass(
                *pressure.value(),
                *bulk.surface_gravity.value(),
                Metre::from(*bulk.radius.value()),
            ),
            &[
                pressure.node(),
                bulk.surface_gravity.node(),
                bulk.radius.node(),
                kind.node(),
            ],
        )?,
        None => trace.leaf(
            Code::of(codes::LIQUID_INVENTORY),
            Kilogram(0.0),
            Provenance::Imposed,
        )?,
    };
    Ok(Some(SurfaceLiquid {
        kind,
        inventory,
        ocean_share: imposed_share(trace)?,
    }))
}

/// The obliquity the climate of `chained` read, `None` without a surface:
/// the one [`super::ClassRead`] carries (D2).
#[cfg(test)]
pub(super) fn obliquity_of(chained: &Chained) -> Option<Degree> {
    chained.rotation.map(|rotation| *rotation.obliquity.value())
}
