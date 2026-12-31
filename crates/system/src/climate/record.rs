//! The climate of a planet with a surface, recorded in the cause trace:
//! every value the solver settles ([`Solved`]) with the nodes it derives
//! from, so that a reader can follow the temperature back to the light,
//! the air, the water, the heat and the body that set it. The values are
//! the solver's, never recomputed here: one code path for each.

use super::body::ZonalInputs;
use super::codes;
use super::rce_loop::{LoopEnd, LoopFailure, Looped};
use super::{ClimateInputs, Rotation};
use crate::planet::Bare;
use crate::planet::InteriorError;
use crate::planet::Leaf;
use science::energy_balance::annual::Edge;
use science::energy_balance::moisture::HadleyEdge;
use science::energy_balance::seasonal::{Profile, SEASON_STEPS};
use science::radiation::gases::Weights;
use science::steam::{hides_surface, past_published_profiles};
use science::surface::{Liquid, Sea};
use science::units::{Bar, Degree, Fraction, Kelvin, WattPerSquareMetre};
use std::collections::BTreeMap;
use timeline::{
    Atmosphere, Code, Gas, GlobalClimate, IceEdge, LiquidKind, NodeId, NodeValue, NodeValueOf,
    SeasonalProfile, Trace, Traced, Water, ZonalClimate, ZonalWater,
};

/// The recorded climate of a planet with a surface.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Climate {
    /// The temperature, equilibrium temperature, Bond albedo and state.
    pub global: GlobalClimate,
    /// The emissivity the surface radiated under.
    pub emissivity: Traced<Fraction>,
    /// Whether the carbonate thermostat holds the temperature.
    pub regulated: Traced<bool>,
    /// Whether the fixed points settled within the solver's tolerance.
    pub converged: Traced<bool>,
    /// Whether the albedo's fixed point has none and the climate cycles.
    pub cycles: Traced<bool>,
    /// Whether the surface temperature lies past every published steam
    /// profile (`science::steam::past_published_profiles`).
    pub past_published: Traced<bool>,
    /// The air the climate leaves.
    pub atmosphere: Atmosphere,
    /// The N2 and CH4 on the ground, recorded when positive.
    pub condensate: BTreeMap<Gas, Traced<Bar>>,
    /// What fills the oceans; `None` without a liquid. The water is the
    /// inventory node of the surface, and its share under water is
    /// [`sea_share`]'s.
    pub liquid: Option<Traced<LiquidKind>>,
    /// The snowball branch of a bistable body.
    pub snowball: Option<SnowballNodes>,
    /// The annual energy balance profile and the ice extent of the
    /// settled climate ([`super::settle::Settle::zonal`]), plain values
    /// with no node yet (#796 records them); `None` for a tidally locked
    /// rotator.
    pub zonal: Option<ZonalInputs>,
    /// Whether the settled climate is frozen over
    /// ([`super::branches::frozen_over`]: no liquid water, the surface
    /// under the melting point of the stable ice): the test the `Frozen`
    /// and `Snowball` states read, here whatever the plates, for the
    /// ocean share of a frozen sea.
    pub frozen_over: Traced<bool>,
    /// The sea of its water, the one its cover read
    /// ([`ClimateInputs::sea`]); [`sea_share`] records its share.
    pub sea: Sea,
}

/// The nodes of a bistable body's frozen branch and of the draw that
/// picks between the branches.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SnowballNodes {
    /// The CO2 the temperate branch froze with.
    pub froze: Traced<Bar>,
    /// Whether some CO2 the body can hold thaws it.
    pub thaws: Traced<bool>,
    /// The least CO2 known to thaw it; `None` when none does.
    pub thaw: Option<Traced<Bar>>,
    /// The share of its history it spends frozen.
    pub chance: Traced<Fraction>,
    /// The draw, uniform in (0, 1).
    pub draw: Traced<Fraction>,
}

/// The liquid of the contract for the liquid of the solver.
fn kind(liquid: Liquid) -> LiquidKind {
    match liquid {
        Liquid::Water => LiquidKind::Water,
        Liquid::Hydrocarbons => LiquidKind::Hydrocarbons,
        Liquid::Nitrogen => LiquidKind::Nitrogen,
        Liquid::Lava => LiquidKind::Lava,
    }
}

/// The weight of the gas `gas` in `air`, bar.
fn partial(air: &Weights, gas: Gas) -> f64 {
    match gas {
        Gas::N2 => air.n2,
        Gas::Co2 => air.co2,
        Gas::H2o => air.h2o,
        Gas::Ch4 => air.ch4,
        Gas::Nh3 => air.nh3,
        Gas::So2 => air.so2,
        Gas::O2 => air.o2,
        Gas::Ar => air.ar,
        _ => unreachable!("the air has eight gases"),
    }
}

/// Records the climate `solved` of `bare` under `rotation`, solved from
/// `inputs`, with the snowball draw `draw` (uniform in (0, 1), a drawn
/// leaf recorded only for a bistable body). First, for each source whose
/// light crosses some ozone, the column ([`super::Light::ozone`], the
/// value the solve took), as `planet.climate.ozone-column` from the bare
/// air's O2 and the source's effective temperature. `I`, the inputs every
/// node derives from, are:
///
/// - each source's flux, effective temperature and equilibrium
///   temperature (the warm start of the fixed point reads it,
///   `settle::warm_start`), and its ozone column when it has one (the
///   shortwave budget reads it, and the longwave column reads the
///   columns weighted by the sources' light,
///   `ClimateInputs::longwave_ozone`);
/// - the trial's metallicity (the stars' spectra, `Light::metallicity`);
/// - the bare air's weights;
/// - the water inventory and whether it ran away;
/// - the three heats;
/// - the radius, the gravity, the regime and the volcanism;
/// - the CO2 outgassed and the CO2 the cold trap froze;
/// - the obliquity and whether the body is locked.
///
/// The nodes derive as follows:
///
/// - `frozen-over` from `I` ([`Settle::frozen_over`], taken in the
///   solve);
/// - `froze-co2`, `thaws` and `thaw-co2` (when it thaws) from `I`; the
///   chance from the thaws flag, the thaw, the CO2 it froze with and the
///   volcanism; the draw is a drawn leaf;
/// - the state from `I` and `frozen-over`, plus the chance and the draw
///   on a bistable body; the upper loop's passes and end from the same;
/// - the temperature from `I` and the state;
/// - the albedo, the emissivity, `regulated`, `converged` and `cycles`
///   from the temperature and `I`;
/// - the equilibrium temperature from the albedo and the fluxes;
/// - each gas's weight from its bare weight and the temperature (the
///   CO2 also from the CO2 outgassed and frozen, the vapour also from the
///   water inventory; the gases that condense or collapse, N2, CH4, Ar
///   and CO2, also from the whole bare air, since the weight that holds a
///   gas at its cap depends on the others, `Weights::weight_at`); the
///   pressure from the weights;
/// - each condensate from its bare weight, the temperature and the
///   weight the air keeps of it;
/// - the liquid from the temperature, the pressure, the water inventory,
///   whether it ran away and whether the body is locked, and the N2 and
///   CH4 condensates (not the argon frost, which it does not read); for a
///   locked body also from each source's flux and the albedo (the
///   substellar temperature).
///
/// The sea is the inputs' ([`ClimateInputs::sea`]), the one the cover
/// read, kept as a value for [`sea_share`] to record.
///
/// # Errors
///
/// The errors of the trace.
///
/// # Panics
///
/// When `bare` has no surface, `inputs` has not one light per source or
/// `draw` is not a fraction.
pub(crate) fn record(
    looped: &Looped,
    inputs: &ClimateInputs,
    bare: &Bare,
    rotation: &Rotation,
    draw: Leaf<f64>,
    trace: &mut Trace,
) -> Result<Climate, InteriorError> {
    let surface = bare
        .surface
        .as_ref()
        .expect("only a planet with a surface has a climate");
    let solved = &looped.solved;
    let settle = &solved.settle;
    let sea = inputs.sea;
    let bulk = bare.body.bulk();
    let fluxes: Vec<NodeId> = bare.trial.sources.iter().map(|s| s.flux.node()).collect();
    assert_eq!(
        inputs.sources.len(),
        bare.trial.sources.len(),
        "one light per source"
    );
    let o2 = surface.atmosphere.partial.get(&Gas::O2).map(Traced::node);
    let lights = inputs.sources.iter();
    let mut inputs = Vec::new();
    for (s, light) in bare.trial.sources.iter().zip(lights) {
        inputs.extend([
            s.flux.node(),
            s.effective_temperature.node(),
            s.equilibrium.node(),
        ]);
        if light.ozone.0 > 0.0 {
            let mut from: Vec<NodeId> = o2.into_iter().collect();
            from.push(s.effective_temperature.node());
            let ozone = trace.record(Code::of(codes::CLIMATE_OZONE_COLUMN), light.ozone, &from)?;
            inputs.push(ozone.node());
        }
    }
    // The stars' spectra take the trial's metallicity (the shortwave).
    inputs.push(bare.trial.metallicity.node());
    inputs.extend(surface.atmosphere.partial.values().map(Traced::node));
    inputs.extend([
        surface.water.inventory.node(),
        surface.water.runaway.node(),
        bare.heat.radiogenic.node(),
        bare.heat.tidal.node(),
        bare.heat.secular.node(),
        bulk.radius.node(),
        bulk.surface_gravity.node(),
        surface.regime.node(),
        surface.volcanism.node(),
        surface.outgassed_co2.node(),
        surface.frozen_co2.node(),
        surface.fallout.node(),
        rotation.obliquity.node(),
        rotation.locked.node(),
    ]);
    inputs.extend(surface.ice.iter().map(|ice| ice.albedo.node()));

    // Whether the settled climate is frozen over, the test the state
    // reads; then the snowball branches, the chance and the draw, and the
    // state.
    let frozen_over = trace.record(
        Code::of(codes::CLIMATE_FROZEN_OVER),
        settle.frozen_over,
        &inputs,
    )?;
    let mut state_from = inputs.clone();
    state_from.push(frozen_over.node());
    let snowball = if let Some(b) = &solved.bistable {
        let froze = trace.record(Code::of(codes::CLIMATE_FROZE_CO2), b.froze, &inputs)?;
        let thaws = trace.record(Code::of(codes::CLIMATE_THAWS), b.thaw.is_some(), &inputs)?;
        let thaw = b
            .thaw
            .map(|thaw| trace.record(Code::of(codes::CLIMATE_THAW_CO2), thaw, &inputs))
            .transpose()?;
        let mut from = vec![thaws.node()];
        from.extend(thaw.map(|t| t.node()));
        from.extend([froze.node(), surface.volcanism.node()]);
        let chance = trace.record(Code::of(codes::CLIMATE_SNOWBALL_CHANCE), b.chance, &from)?;
        let draw = trace.leaf(
            Code::of(codes::CLIMATE_SNOWBALL_DRAW),
            Fraction::new(draw.0).expect("the snowball draw is a fraction"),
            draw.1,
        )?;
        state_from.extend([chance.node(), draw.node()]);
        Some(SnowballNodes {
            froze,
            thaws,
            thaw,
            chance,
            draw,
        })
    } else {
        None
    };
    let state = trace.record(Code::of(codes::CLIMATE_STATE), solved.state, &state_from)?;

    // The upper atmosphere's loop over the settled climate.
    let passes = trace.record(
        Code::of(codes::CLIMATE_UPPER_PASSES),
        UpperPasses(looped.passes),
        &state_from,
    )?;
    let end = trace.record(
        Code::of(codes::CLIMATE_UPPER_END),
        UpperEnd(looped.end),
        &state_from,
    )?;

    // The settled values.
    let mut from = inputs.clone();
    from.extend([state.node(), passes.node(), end.node()]);
    let temperature = trace.record(
        Code::of(codes::CLIMATE_SURFACE_TEMPERATURE),
        settle.temperature,
        &from,
    )?;
    let past_published = trace.record(
        Code::of(codes::CLIMATE_PAST_PUBLISHED_PROFILES),
        past_published_profiles(settle.temperature),
        &[temperature.node()],
    )?;
    let mut from = inputs.clone();
    from.push(temperature.node());
    let bond_albedo = trace.record(
        Code::of(codes::CLIMATE_BOND_ALBEDO),
        settle.bond_albedo,
        &from,
    )?;
    let emissivity = trace.record(
        Code::of(codes::CLIMATE_EMISSIVITY),
        settle.emissivity,
        &from,
    )?;
    let regulated = trace.record(Code::of(codes::CLIMATE_REGULATED), settle.regulated, &from)?;
    let converged = trace.record(Code::of(codes::CLIMATE_CONVERGED), settle.converged, &from)?;
    let cycles = trace.record(Code::of(codes::CLIMATE_CYCLES), settle.cycles, &from)?;
    let mut from = vec![bond_albedo.node()];
    from.extend(&fluxes);
    let equilibrium = trace.record(
        Code::of(codes::CLIMATE_EQUILIBRIUM),
        settle.equilibrium,
        &from,
    )?;

    // The air it leaves, what condenses of it, and the liquid.
    let mut partials = BTreeMap::new();
    for (gas, code) in codes::CLIMATE_AIR_GASES {
        let mut from: Vec<NodeId> = surface
            .atmosphere
            .partial
            .get(&gas)
            .map(Traced::node)
            .into_iter()
            .collect();
        from.push(temperature.node());
        match gas {
            Gas::Co2 => from.extend([surface.outgassed_co2.node(), surface.frozen_co2.node()]),
            Gas::H2o => from.push(surface.water.inventory.node()),
            _ => {}
        }
        if matches!(gas, Gas::N2 | Gas::Ch4 | Gas::Ar | Gas::Co2) {
            let bare = surface.atmosphere.partial.values().map(Traced::node);
            for node in bare {
                if !from.contains(&node) {
                    from.push(node);
                }
            }
        }
        let settled = partial(&settle.air, gas);
        let p = if gas == Gas::Co2 {
            // The CO2 the climate adds to the bare air's or takes from
            // it is a step of its own: bare plus change is the settled
            // weight (#526, #1265).
            let bare = surface.atmosphere.partial.get(&gas);
            let change = trace.record(
                Code::of(codes::CLIMATE_AIR_CO2_CHANGE),
                Bar(settled - bare.map_or(0.0, |p| p.value().0)),
                &from,
            )?;
            let mut from: Vec<NodeId> = bare.map(Traced::node).into_iter().collect();
            from.push(change.node());
            trace.record(Code::of(code), Bar(settled), &from)?
        } else {
            trace.record(Code::of(code), Bar(settled), &from)?
        };
        partials.insert(gas, p);
    }
    let from: Vec<NodeId> = partials.values().map(Traced::node).collect();
    let surface_pressure = trace.record(
        Code::of(codes::CLIMATE_AIR_PRESSURE),
        Bar(settle.air.total()),
        &from,
    )?;
    let mut condensate = BTreeMap::new();
    for (gas, code) in [
        (Gas::N2, codes::CLIMATE_CONDENSATE_N2),
        (Gas::Ch4, codes::CLIMATE_CONDENSATE_CH4),
        (Gas::Ar, codes::CLIMATE_CONDENSATE_AR),
    ] {
        let amount = partial(&settle.condensate, gas);
        if amount > 0.0 {
            let mut from: Vec<NodeId> = surface
                .atmosphere
                .partial
                .get(&gas)
                .map(Traced::node)
                .into_iter()
                .collect();
            from.push(temperature.node());
            // What the air keeps of it, which the other gases set.
            if let Some(kept) = partials.get(&gas) {
                from.push(Traced::node(kept));
            }
            condensate.insert(gas, trace.record(Code::of(code), Bar(amount), &from)?);
        }
    }
    let liquid = settle
        .liquid
        .map(|liquid| {
            let mut from = vec![
                temperature.node(),
                surface_pressure.node(),
                surface.water.inventory.node(),
                surface.water.runaway.node(),
                rotation.locked.node(),
            ];
            // The liquid reads the N2 and CH4 on the ground, not the
            // argon frost (`science::surface::liquid`).
            from.extend(
                condensate
                    .iter()
                    .filter(|(gas, _)| **gas != Gas::Ar)
                    .map(|(_, p)| p.node()),
            );
            if *rotation.locked.value() {
                from.extend(&fluxes);
                from.push(bond_albedo.node());
            }
            trace.record(Code::of(codes::SURFACE_LIQUID), kind(liquid), &from)
        })
        .transpose()?;

    Ok(Climate {
        global: GlobalClimate {
            surface_temperature: temperature,
            equilibrium,
            bond_albedo,
            state,
        },
        emissivity,
        regulated,
        converged,
        cycles,
        past_published,
        atmosphere: Atmosphere {
            surface_pressure,
            partial: partials,
        },
        condensate,
        liquid,
        snowball,
        zonal: settle.zonal,
        frozen_over,
        sea,
    })
}

/// Whether the water the climate kept boils (`verdict`, from
/// [`super::wet::boils`]), recorded as `planet.climate.boils` from the
/// climate's Bond albedo and emissivity, each partial of its
/// atmosphere, the water's runaway and inventory, the three heats, the
/// bulk's radius and gravity, and each source's flux and effective
/// temperature: everything the verdict reads.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn record_boils(
    climate: &Climate,
    bare: &Bare,
    verdict: bool,
    trace: &mut Trace,
) -> Result<Traced<bool>, InteriorError> {
    let surface = bare
        .surface
        .as_ref()
        .expect("only a planet with a surface has a climate");
    let bulk = bare.body.bulk();
    let mut from = vec![climate.global.bond_albedo.node(), climate.emissivity.node()];
    from.extend(climate.atmosphere.partial.values().map(Traced::node));
    from.extend([
        surface.water.runaway.node(),
        surface.water.inventory.node(),
        bare.heat.radiogenic.node(),
        bare.heat.tidal.node(),
        bare.heat.secular.node(),
        bulk.radius.node(),
        bulk.surface_gravity.node(),
    ]);
    for s in bare.trial.sources.iter() {
        from.extend([s.flux.node(), s.effective_temperature.node()]);
    }
    Ok(trace.record(Code::of(codes::CLIMATE_BOILS), verdict, &from)?)
}

/// Whether a runaway's steam hides its surface
/// ([`science::steam::hides_surface`]), recorded as
/// `planet.climate.hides-surface` from the runaway flag, the H₂O partial
/// and the surface temperature (no partial: 0 bar, from the other two).
/// It takes nodes, not a [`Climate`], so that the steam pass can read the
/// line a second time on the air it re-runs.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn record_hides_surface(
    runaway: Traced<bool>,
    h2o: Option<Traced<Bar>>,
    temperature: Traced<Kelvin>,
    trace: &mut Trace,
) -> Result<Traced<bool>, InteriorError> {
    let steam = h2o.map_or(Bar(0.0), |h| *h.value());
    let mut from = vec![runaway.node()];
    from.extend(h2o.map(|h| h.node()));
    from.push(temperature.node());
    Ok(trace.record(
        Code::of(codes::CLIMATE_HIDES_SURFACE),
        hides_surface(*runaway.value(), steam, *temperature.value()),
        &from,
    )?)
}

/// The share of the surface under water: the share of the `sea` the
/// climate's cover read ([`Climate::sea`]), recorded, not computed again;
/// `sea` must be the sea of `water`, whose inventory node the share
/// cites (checked in debug builds). Recorded for a liquid that is water,
/// and for a water sea that froze over (`frozen`, the climate's
/// [`Climate::frozen_over`] node, given when there is no liquid and the
/// water did not run away): the ice lies where the sea was. `None` for
/// another liquid, and for no liquid on a sea that did not freeze. The
/// share derives from the water inventory and the liquid node, or, for a
/// frozen sea, the frozen-over node and the runaway flag, and from
/// `basins`, the nodes of the radius and the surface gravity that set the
/// basins' capacity (#774).
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn sea_share(
    water: &Water,
    sea: Sea,
    liquid: Option<&Traced<LiquidKind>>,
    frozen: Option<&Traced<bool>>,
    basins: [NodeId; 2],
    trace: &mut Trace,
) -> Result<Option<Traced<Fraction>>, InteriorError> {
    let mut from = vec![water.inventory.node()];
    match (liquid, frozen) {
        (Some(liquid), _) if *liquid.value() == LiquidKind::Water => from.push(liquid.node()),
        (Some(_), _) | (None, None) => return Ok(None),
        (None, Some(frozen)) => from.extend([water.runaway.node(), frozen.node()]),
    }
    from.extend(basins);
    debug_assert_eq!(
        sea.water(),
        *water.inventory.value(),
        "a share cites the water its value came from"
    );
    Ok(Some(trace.record(
        Code::of(codes::SURFACE_OCEAN_SHARE),
        sea.share(),
        &from,
    )?))
}

/// The causes of a zonal climate that lie outside the climate: the nodes
/// of the spin, the orbit, the stars' fluxes, the water, the radius, the
/// ocean share, and the ice's age and old fallout.
pub(crate) struct ZonalCauses {
    /// The water's inventory: the slope holds its vapour, and its sheets'
    /// reach caps the ice share.
    pub water: NodeId,
    /// The planet's radius, over which the water's sheets spread.
    pub radius: NodeId,
    /// The rotation period.
    pub rotation_period: NodeId,
    /// The obliquity.
    pub obliquity: NodeId,
    /// The orbit's period, eccentricity and perihelion longitude.
    pub orbit: [NodeId; 3],
    /// The orbit-mean flux of each star.
    pub fluxes: Vec<NodeId>,
    /// The mean light at the top of the air of a hazy body, whose disc
    /// takes more than the stars' fluxes say
    /// (`planet.surface.zonal.insolation`); `None` without haze.
    pub insolation: Option<NodeId>,
    /// The share of the surface under water, when it has one.
    pub ocean_share: Option<NodeId>,
    /// Whether an old fallout darkens its ice (`planet.air.fallout`).
    pub fallout: NodeId,
    /// The albedo its age gives the ice of an airless ice crust
    /// (`planet.terrain.ice-albedo`).
    pub clean_ice: Option<NodeId>,
}

/// The water cycle of a zonal climate, as `zonal_of` solved it: the
/// Hadley edge and the evaporation and net flux on the profile.
pub(crate) struct WaterCycle {
    /// The Hadley cell's edge, with the clamps it took.
    pub hadley: HadleyEdge,
    /// The cycle by band and month.
    pub water: science::energy_balance::moisture::Water,
}

/// What a clamped input of the Hadley edge reports: its name.
struct Clamped(&'static str);

impl NodeValueOf for Clamped {
    fn node_value(&self) -> NodeValue {
        NodeValue::Code(Code::of(self.0))
    }
}

/// The passes of the upper atmosphere's loop.
struct UpperPasses(usize);

impl NodeValueOf for UpperPasses {
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            // At most `RCE_PASS_CAP`: exact as an f64.
            value: self.0 as f64,
            unit: std::borrow::Cow::Borrowed(Fraction::SYMBOL),
        }
    }
}

/// How the upper atmosphere's loop ended, as a code; a failed loop by
/// why it failed.
struct UpperEnd(LoopEnd);

impl NodeValueOf for UpperEnd {
    fn node_value(&self) -> NodeValue {
        NodeValue::Code(Code::of(match self.0 {
            LoopEnd::Skipped => "skipped",
            LoopEnd::Settled => "settled",
            LoopEnd::Capped => "capped",
            LoopEnd::Failed(LoopFailure::Collapse) => "failed-collapse",
            LoopEnd::Failed(LoopFailure::Light) => "failed-light",
            LoopEnd::Failed(LoopFailure::Rce(_)) => "failed-rce",
        }))
    }
}

/// The number of band-steps the water cycle raised to `P = 0`.
struct BandSteps(usize);

impl NodeValueOf for BandSteps {
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            // A count of 36 x 12 at most: exact as an f64.
            value: self.0 as f64,
            unit: std::borrow::Cow::Borrowed(Fraction::SYMBOL),
        }
    }
}

/// The nodes of the weights of the dry gases of `climate`'s air (the
/// vapour left out): the zonal climate reads its heat capacity and molar
/// mass, which have no node of their own, from them.
pub(crate) fn dry_gas_nodes(climate: &Climate) -> impl Iterator<Item = NodeId> + '_ {
    climate
        .atmosphere
        .partial
        .iter()
        .filter(|(gas, _)| **gas != Gas::H2o)
        .map(|(_, weight)| weight.node())
}

/// The mean of `values` over the bands and months, weighted by `weights`
/// (the sunlight each absorbs) or, when it is `None`, equally.
fn band_mean<T: Copy>(
    values: &[[T; SEASON_STEPS]],
    weights: Option<&[[WattPerSquareMetre; SEASON_STEPS]]>,
    value: impl Fn(T) -> f64,
) -> f64 {
    let mut sum = 0.0;
    let mut total = 0.0;
    for (b, row) in values.iter().enumerate() {
        for (m, v) in row.iter().enumerate() {
            let w = weights.map_or(1.0, |w| w[b][m].0);
            sum += w * value(*v);
            total += w;
        }
    }
    if total > 0.0 { sum / total } else { 0.0 }
}

/// Records the zonal climate of `climate`, whose balance and ice are
/// `inputs` ([`ZonalInputs`], the ones its solve settled with) and whose
/// seasonal temperatures are `profile`: `D` and `B`, then the ice edge and
/// its share, then the profile with all its causes. The values are the
/// solver's, never recomputed here.
///
/// # Errors
///
/// The errors of the trace, and `ProfileBands` when `profile` has not the
/// contract's rows.
pub(crate) fn zonal(
    inputs: &ZonalInputs,
    profile: Profile,
    cycle: Option<WaterCycle>,
    climate: &Climate,
    causes: &ZonalCauses,
    trace: &mut Trace,
) -> Result<ZonalClimate, InteriorError> {
    let temperature = climate.global.surface_temperature.node();
    let pressure = climate.atmosphere.surface_pressure.node();
    // The air's heat capacity and molar mass have no node of their own:
    // they are taken from its dry gases' weights, which are (the vapour
    // is left out of the diffusion's air), the heat capacity at the
    // global mean surface temperature (#828), which is too.
    let mut from = vec![temperature, pressure, causes.rotation_period];
    from.extend(dry_gas_nodes(climate));
    let diffusion = trace.record(Code::of(codes::ZONAL_DIFFUSION), inputs.annual.d, &from)?;
    let mut from = vec![
        temperature,
        pressure,
        climate.emissivity.node(),
        causes.water,
    ];
    from.extend(causes.insolation);
    let slope = trace.record(
        Code::of(codes::ZONAL_LONGWAVE_SLOPE),
        inputs.annual.b,
        &from,
    )?;
    // The co-albedos on either side of the edge have no node of their
    // own: they are the albedo's, under no ice and under pure ice.
    let mut from = vec![
        temperature,
        diffusion.node(),
        slope.node(),
        climate.global.bond_albedo.node(),
        causes.obliquity,
    ];
    from.extend(&causes.fluxes);
    from.extend(causes.insolation);
    let edge = |edge: Edge| match edge {
        Edge::None => IceEdge::None,
        Edge::Cap(x) => IceEdge::Cap { x },
        Edge::Belt(x) => IceEdge::Belt { x },
        Edge::Global => IceEdge::Global,
    };
    // The sheets are the balance's extent as far as the water reaches;
    // the line is where the profile under them crosses the ice line
    // (`Annual::ice`, #1018).
    let mut sheet_from = from.clone();
    sheet_from.extend([causes.water, causes.radius]);
    let ice_sheet_edge = trace.record(
        Code::of(codes::ZONAL_ICE_SHEET_EDGE),
        edge(inputs.extent.edge),
        &sheet_from,
    )?;
    let mut line_from = from.clone();
    line_from.push(ice_sheet_edge.node());
    let ice_edge = trace.record(
        Code::of(codes::ZONAL_ICE_EDGE),
        edge(inputs.line),
        &line_from,
    )?;
    let ice_share = trace.record(
        Code::of(codes::ZONAL_ICE_SHARE),
        inputs.extent.share,
        &[ice_sheet_edge.node()],
    )?;
    let mut from = vec![
        temperature,
        diffusion.node(),
        slope.node(),
        ice_sheet_edge.node(),
        causes.rotation_period,
        causes.obliquity,
    ];
    from.extend(causes.ocean_share);
    from.extend(causes.orbit);
    from.extend(&causes.fluxes);
    from.extend(causes.insolation);
    // The summaries of the water cycle read the profile's absorbed
    // sunlight, which the profile's own record leaves behind.
    let summary = cycle.as_ref().map(|cycle| {
        let efficiency = band_mean(&cycle.water.efficiency, Some(&profile.absorbed), |v| v);
        let available = band_mean(&cycle.water.available, None, |a| a.0);
        let x0 = cycle.water.flux_equator.iter().sum::<f64>() / SEASON_STEPS as f64;
        (efficiency, available, x0)
    });
    let profile = trace.record(
        Code::of(codes::ZONAL_PROFILE),
        SeasonalProfile::new(profile.land, profile.sea)?,
        &from,
    )?;
    let water = match (cycle, summary) {
        (Some(cycle), Some((efficiency, available, x0))) => Some(water_nodes(
            &cycle,
            (efficiency, available, x0),
            (
                inputs,
                profile.node(),
                (ice_edge.node(), ice_sheet_edge.node()),
            ),
            climate,
            causes,
            trace,
        )?),
        _ => None,
    };
    Ok(ZonalClimate {
        ice_edge,
        ice_sheet_edge,
        ice_share,
        profile,
        water,
    })
}

/// Records the water cycle's nodes: the Hadley edge (and a node for each
/// input its fit clamped, and one when the pole capped it), the flux
/// equator, the surface light, the efficiency, how many band-steps the
/// ocean's divergence bounded, the available energy, how many band-steps
/// the bulk formula bounded the evaporation (`limited`, which the cap and
/// the clamp cite),
/// whether the evaporation cap acted and how many band-steps the clamp
/// raised, then the cycle itself on all of them. The `bounded` count has
/// the profile, the Hadley edge, the ice edge, the pressure, the ocean
/// share and the dry gases as causes; `available` has those and `bounded`
/// too (the ocean's divergence and its bound leave it).
/// `(efficiency, available, x0)` are the cycle's summaries, the
/// sunlight-weighted mean `eta`, the global annual mean `A` in W m-2 and
/// the annual mean of the flux equator's `x0 = sin(latitude)`.
fn water_nodes(
    cycle: &WaterCycle,
    (efficiency, available, x0): (f64, f64, f64),
    (inputs, profile, (ice_edge, sheets)): (&ZonalInputs, NodeId, (NodeId, NodeId)),
    climate: &Climate,
    causes: &ZonalCauses,
    trace: &mut Trace,
) -> Result<Traced<ZonalWater>, InteriorError> {
    let pressure = climate.atmosphere.surface_pressure.node();
    let period = causes.orbit[0];
    let given = [pressure, causes.obliquity, causes.rotation_period, period];
    let mut from = given.to_vec();
    for ((name, node), clamped) in [
        ("pressure", pressure),
        ("obliquity", causes.obliquity),
        ("rotation", causes.rotation_period),
        ("year", period),
    ]
    .into_iter()
    .zip(cycle.hadley.clamped)
    {
        if clamped {
            let marker = trace.record(
                Code::of(codes::ZONAL_WATER_HADLEY_EDGE_CLAMPED),
                Clamped(name),
                &[node],
            )?;
            from.push(marker.node());
        }
    }
    if cycle.hadley.capped {
        let marker = trace.record(
            Code::of(codes::ZONAL_WATER_HADLEY_EDGE_CAPPED),
            true,
            &given,
        )?;
        from.push(marker.node());
    }
    let hadley = trace.record(
        Code::of(codes::ZONAL_WATER_HADLEY_EDGE),
        Degree::from(cycle.hadley.latitude),
        &from,
    )?;
    let flux_equator = trace.record(
        Code::of(codes::ZONAL_WATER_FLUX_EQUATOR),
        Degree(x0.asin().to_degrees()),
        &[profile],
    )?;
    // The light is the shortwave re-run at the settled temperature, air
    // and ice sheets, not the published albedo (the fixed point's).
    let temperature = climate.global.surface_temperature.node();
    let mut from = vec![temperature, pressure, sheets];
    from.extend(dry_gas_nodes(climate));
    from.extend(&causes.fluxes);
    from.push(causes.fallout);
    from.extend(causes.clean_ice);
    let light = trace.record(
        Code::of(codes::ZONAL_WATER_SURFACE_LIGHT),
        inputs.surface_light,
        &from,
    )?;
    let efficiency = trace.record(
        Code::of(codes::ZONAL_WATER_EFFICIENCY),
        Fraction::clamped(efficiency).expect("a mean of shares is a share"),
        &[profile, pressure]
            .into_iter()
            .chain(dry_gas_nodes(climate))
            .collect::<Vec<_>>(),
    )?;
    let mut divergence_inputs = vec![profile, hadley.node(), ice_edge, pressure];
    divergence_inputs.extend(causes.ocean_share);
    divergence_inputs.extend(dry_gas_nodes(climate));
    let bounded = trace.record(
        Code::of(codes::ZONAL_WATER_BOUNDED),
        BandSteps(cycle.water.bounded),
        &divergence_inputs,
    )?;
    divergence_inputs.push(bounded.node());
    let available = trace.record(
        Code::of(codes::ZONAL_WATER_AVAILABLE),
        WattPerSquareMetre(available),
        &divergence_inputs,
    )?;
    let mut limited_inputs = vec![profile, pressure];
    limited_inputs.extend(dry_gas_nodes(climate));
    limited_inputs.extend([efficiency.node(), available.node()]);
    let limited = trace.record(
        Code::of(codes::ZONAL_WATER_LIMITED),
        BandSteps(cycle.water.limited),
        &limited_inputs,
    )?;
    let mut capped_inputs = vec![
        light.node(),
        efficiency.node(),
        available.node(),
        limited.node(),
    ];
    capped_inputs.extend(causes.insolation);
    let capped = trace.record(
        Code::of(codes::ZONAL_WATER_CAPPED),
        cycle.water.capped,
        &capped_inputs,
    )?;
    let clamped = trace.record(
        Code::of(codes::ZONAL_WATER_CLAMPED),
        BandSteps(cycle.water.clamped),
        &[
            profile,
            pressure,
            hadley.node(),
            flux_equator.node(),
            efficiency.node(),
            available.node(),
            limited.node(),
            capped.node(),
        ],
    )?;
    let mut from = vec![
        profile,
        pressure,
        light.node(),
        hadley.node(),
        flux_equator.node(),
        efficiency.node(),
        available.node(),
        bounded.node(),
        limited.node(),
        capped.node(),
        clamped.node(),
    ];
    from.extend(causes.ocean_share);
    let value = ZonalWater::new(
        cycle.water.evaporation.clone(),
        cycle.water.net.clone(),
        cycle.water.available.clone(),
        cycle.hadley.latitude,
    )?;
    Ok(trace.record(Code::of(codes::ZONAL_WATER), value, &from)?)
}
