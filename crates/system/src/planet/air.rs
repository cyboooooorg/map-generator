//! The air of a planet with a surface: what its interior outgasses (its
//! radiogenic argon too, study 29), what the cosmic shoreline keeps of
//! it, the water a runaway keeps as vapour, the SO2 its wash-out leaves,
//! whether its ice stores its CO2 (none is then outgassed), what the
//! stars' ultraviolet leaves of its methane, what the cold of its
//! equilibrium temperature traps as gas and what the photochemistry makes
//! of it. Ported from
//! `legacy-final:crates/mapgen/src/planet/atmosphere.rs` (`outgassed`,
//! `atmosphere`, `wash_out`, `methane_photolysis`, `cold_trap`,
//! `photochemistry`), `planet/mod.rs` (`bare_air`, `Water::keeping` in a runaway) and
//! `planet/climate.rs` (`washed`); the laws are in `science::outgassing`,
//! `science::volatiles`, `science::escape` and `science::photochemistry`.
//!
//! The climate's condensation (`condense`, the N2, SO2 and argon frost
//! curves, the methane of the seas), which reads the surface temperature,
//! is the climate's (`super::climate`, chained by `super::settled`). A
//! giant's moon last loses air to its plasma ([`science::plasma_loss`],
//! #559); legacy took it before the photolysis.

use std::collections::BTreeMap;

use super::MINI_NEPTUNE_MAX_MASS;
use super::chain::within;
use super::codes::{self, AIR_GASES};
use super::core::CoreRecord;
use super::draws::Drawn;
use super::enveloped::{Body, Exposed};
use super::heat::radioactive_rock;
use super::interior::{Interior, InteriorError, Water as Held};
use crate::Trial;
use crate::archetype;
use crate::climate::weights;
use science::escape::{escape_velocity, shoreline_kept};
use science::outgassing::{
    LID_SHARE, MOBILE_SHARE, NITROGEN_RECYCLED_UNDER_PLATES, RECYCLED_UNDER_PLATES, SO2_PER_S,
    SULPHUR_IN_AIR, argon_degassed_share, argon_mass, column_pressure, decomposed,
    methane_released_by, radiogenic_argon, released_under_ocean, so2_kept,
};
use science::photochemistry::{
    LymanSource, METHANE_PULSE_SHARE, fallout_covers, methane_left, methane_supply_for,
    methane_survives, nitrogen_from_ammonia,
};
use science::plasma_loss::{PlasmaHost, plasma_loss};
use science::radiation::gases::Weights;
use science::surface::cold_trapped;
use science::units::{Bar, Dex, EarthMass, Fraction, Kelvin, Kilogram, Metre, WattPerSquareMetre};
use science::volatiles::{disc_temperature, ice_stores_co2, inventory, traps_nitrogen};
use science::xuv::{History, history};
use timeline::{
    Atmosphere, BodyPath, Code, Gas, NodeId, Provenance, TargetOutcome, TectonicRegime, Trace,
    Traced, Water,
};

/// The air of a planet with a surface, and what its making leaves.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Air {
    /// The air once the photochemistry has run and a giant's plasma has
    /// taken its part.
    pub atmosphere: Atmosphere,
    /// The water once the air is made: in a runaway, the vapour the
    /// cosmic shoreline kept, less a giant's plasma's part.
    pub water: Water,
    /// The CO2 outgassed (`planet.air.outgassed.co2`), before the cosmic
    /// shoreline and the cold trap, less a giant's plasma's part
    /// (`planet.air.spared.carbon`): the carbon inventory weathering and
    /// volcanoes trade with the air, which the climate's carbon cycle
    /// reads (legacy `CarbonCycle::inventory_bar`).
    pub outgassed_co2: Traced<Bar>,
    /// The CO2 the cold trap froze out (`planet.air.frozen-co2`), which
    /// the climate's carbon cycle reads.
    pub frozen_co2: Traced<Bar>,
    /// Whether the organics of its destroyed methane cover its ground
    /// (`planet.air.fallout`), which the climate's ice reads.
    pub fallout: Traced<bool>,
    /// Whether the photolysis left the methane stock the asked archetype
    /// aims at (`planet.archetype.target.methane`); `None` without one.
    pub methane_target: Option<Traced<TargetOutcome>>,
}

/// The air of the planet `trial` of composition `drawn`, both as they were
/// before a runaway's steam loss (`super::escape::Escaped`), of body
/// `body` after it, with its surface water before its stars' light
/// `surface` (`super::water::surface_water`), its water `water`, its
/// tectonic regime `regime` and its core `core`. In order:
///
/// 1. **Outgassing** (`planet.air.outgassed.<gas>`, one node per gas):
///    the volatiles at formation ([`inventory`] of the refractory mass
///    `(1 - w)(1 - f) M`, its silicate `(1 - cmf)` share and the ice,
///    the surface water `surface`, before the steam loss so that they
///    keep their mass: the volatiles delivered with the water that is at
///    the surface, a dry planet's share of its bulk water, a water world's
///    whole water; legacy fed the ice term its ocean water, and the
///    mantle's water is not ice; the ice's N2 only where it formed cold
///    enough to trap it, `planet.volatiles.ice-traps-n2`, [`traps_nitrogen`]
///    of the disc's temperature at the orbit,
///    `planet.volatiles.disc-temperature`, [`disc_temperature`]),
///    each times `10^scatter`, the share of the NH3 the interior
///    decomposes coming up as N2 ([`decomposed`]), weigh
///    [`column_pressure`] on the body's
///    surface, times the regime's share ([`LID_SHARE`] for a stagnant lid,
///    [`MOBILE_SHARE`] otherwise), the share the water lets through
///    ([`released`]) and, under plates, what subduction leaves
///    ([`NITROGEN_RECYCLED_UNDER_PLATES`] of the N2 and NH3,
///    [`RECYCLED_UNDER_PLATES`] of the rest). A body younger than Titan
///    has brought up only part of its CH4 yet ([`methane_released_by`] its
///    age, #1555). Sulphur comes up as SO2
///    ([`SO2_PER_S`]), of which [`SULPHUR_IN_AIR`] stays. Water is vapour
///    only in a runaway, and then the whole inventory: it is the ocean,
///    not a volatile of the mantle, so neither the regime nor the
///    seafloor holds it back. No O2 (imposed: life makes it). Argon is
///    the Ar-40 the rock's potassium made ([`radiogenic_argon`] of the
///    heat's rock and mass, [`radioactive_rock`], and the age, whatever
///    the radiogenic abundance), times its own share
///    ([`argon_degassed_share`], under a stagnant or episodic lid less)
///    instead of the regime's, and the
///    share the water lets through; subduction does not recycle it. A body
///    whose ice stores its CO2 outgasses none (`planet.air.co2-stored`,
///    [`ice_stores_co2`] at the stars' equilibrium temperature of a body
///    with a water layer, #1328): `planet.air.outgassed.co2` is then
///    0 bar, from that node. An asked archetype with a methane stock
///    (`ArchetypeComposition::methane_stock`, #1372) outgasses instead the
///    CH4 that leaves it ([`methane_supply_for`] over the shoreline's
///    share, which reads no gas), from `planet.archetype.goal.methane`
///    too, and never more than the whole CH4 of its birth inventory (the
///    rule's with its scatter, before the shares that reach the air);
///    with no CH4 to scale or no share kept, the rule's stands.
///    `planet.archetype.target.methane` records whether the photolysis
///    (step 3) left it.
/// 2. **Shoreline** (`planet.air.shoreline-kept`): the share
///    [`shoreline_kept`] at the escape velocity of the whole mass
///    and the radius of the [`Exposed`] view: the bulk's, with the bulk
///    mass plus a water beyond the laws ([`Body::whole_mass`]); for a
///    steam world's pass on its envelope (`settled::steam_world`), the
///    envelope's radius and its whole mass, core and steam; under the
///    XUV fluence of all the stars, with the dynamo, which does not
///    shield a giant's moon ([`UNSHIELDING_HOST`]). Each partial
///    (`planet.air.kept.<gas>`) is its outgassed one times that share.
///    The escape velocity has no node (ledger ruling 1): the share
///    derives from the whole mass and the radius, the fluences, the
///    dynamo and, for a moon, its planet's mass.
/// 3. **Photolysis** (`planet.air.photolysed.ch4`): [`methane_left`] of
///    the kept CH4 on the bulk surface gravity under every star's present
///    flux and Lyman α history ([`history`] at the star's mass and the
///    trial's metallicity and age), over the trial's age, a share
///    [`METHANE_PULSE_SHARE`] of it released as a young pulse.
/// 4. **Runaway**: the water inventory becomes the vapour kept, the
///    inventory times the shoreline's share (`planet.water.inventory`,
///    from the inventory and the share); the caller derives the body
///    again from it. Out of a runaway the water is returned as given.
/// 5. **Wash-out** (`planet.air.so2-kept`): [`so2_kept`], wet when the
///    water keeps a wet balance (out of a runaway, some water kept),
///    with the O2's partial pressure and the surface pressure (the sum of
///    the weights) of the air as it stands before it: the kept gases,
///    the photolysed CH4 and the SO2 the shoreline kept; the SO2's weight
///    is the outgassed one times the shoreline's share and this one.
/// 6. **Cold trap** (`planet.air.trapped.co2`, `planet.air.trapped.nh3`):
///    the CO2 and the NH3 (the photolysis leaves them as kept) of the
///    same air with its SO2 washed, each capped at
///    the weight whose partial pressure is its frost pressure at the
///    equilibrium temperature ([`cold_trapped`]), uncapped at or above
///    its triple point; they derive from the whole air. `planet.air.frozen-co2`
///    is the photolysed CO2 less the trapped CO2: legacy books all of it
///    as a frost, which overstates it on small cold bodies (#590).
/// 7. **Photochemistry** (`planet.air.photochemistry.<gas>`): the trapped
///    NH3 becomes N2 ([`nitrogen_from_ammonia`], added to the kept N2)
///    and leaves 0 bar; the photolysed CH4 stays where it survives the OH
///    of water vapour ([`methane_survives`] at the equilibrium
///    temperature), 0 bar otherwise. H2O, SO2, O2 and Ar stay as kept:
///    argon's frost is the climate's (`science::surface::condense`).
/// 8. **Plasma** ([`spared`], #559), for a giant's moon only: the weight
///    `planet.air.plasma-loss` ([`plasma_loss`]) leaves the gases, each in
///    proportion to its own (`planet.air.spared.<gas>`), and what no gas
///    is left to give leaves the frozen CO2, which sublimes. The CO2 it
///    takes leaves the carbon stock too (`planet.air.spared.carbon`), so
///    that no carbon cycle brings it back (as legacy). It comes
///    last, so that a gas the light destroys or the cold freezes does not
///    shield the others.
/// 9. **Pressure** (`planet.air.pressure`): the sum of the final
///    partials.
/// 10. **Fallout** (`planet.air.fallout`): whether the organics of the CH4
///     the photolysis destroyed, the kept less the photolysed, cover the
///     ground under that pressure ([`fallout_covers`], #1565).
///
/// # Errors
///
/// The errors of the trace, [`InteriorError::Stellar`] when a star has no
/// high-energy history at the trial's age, and [`InteriorError::NotAFraction`]
/// for an input of a share law that is not finite (#1185).
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per step of the chain the air reads"
)]
pub(crate) fn air(
    trial: &Trial,
    drawn: &Drawn,
    body: &Body,
    exposed: &Exposed,
    surface: Traced<Kilogram>,
    water: &Water,
    regime: &Traced<TectonicRegime>,
    core: &CoreRecord,
    trace: &mut Trace,
) -> Result<Air, InteriorError> {
    let traps = ice_traps_nitrogen(trial, trace)?;
    let volatiles = mantle(trial, drawn, body, surface, water, regime, traps);
    let goal = trial
        .archetype
        .as_ref()
        .and_then(archetype::composition)
        .and_then(|a| a.methane_stock)
        .map(|stock| {
            let code = Code::of(codes::ARCHETYPE_GOAL_METHANE);
            trace.leaf(code, stock, Provenance::Input)
        })
        .transpose()?;
    // The shoreline's share comes after the CH4 it does not read, but
    // before a CH4 solved backwards through it.
    let (ch4, shoreline) = match goal {
        None => {
            let ch4 = volatiles.record(Gas::Ch4, trace)?;
            (ch4, shoreline(trial, exposed, core, trace)?)
        }
        Some(goal) => {
            let shoreline = shoreline(trial, exposed, core, trace)?;
            let ch4 = aimed_methane(trial, body, &volatiles, goal, shoreline, trace)?;
            (ch4, shoreline)
        }
    };
    let share = shoreline.value().get();
    let runaway = *water.runaway.value();
    let keep = |gas: Gas, out: Traced<Bar>, trace: &mut Trace| {
        let (_, _, code, _) = AIR_GASES
            .into_iter()
            .find(|&(g, ..)| g == gas)
            .expect("every gas of the air has its codes");
        trace.record(
            Code::of(code),
            Bar(out.value().0 * share),
            &[out.node(), shoreline.node()],
        )
    };

    // Steps 1 to 3: the methane, what the light leaves of it, and the
    // other gases.
    let mut outgassed = BTreeMap::new();
    let mut partial = BTreeMap::new();
    outgassed.insert(Gas::Ch4, ch4);
    let kept_ch4 = keep(Gas::Ch4, ch4, trace)?;
    partial.insert(Gas::Ch4, kept_ch4);
    let photolysed = photolysed(trial, body, kept_ch4, trace)?;
    let methane_target = goal
        .map(|goal| {
            let outcome = if within(photolysed.value().0, goal.value().0) {
                TargetOutcome::Reached
            } else {
                TargetOutcome::Unreachable
            };
            trace.record(
                Code::of(codes::ARCHETYPE_TARGET_METHANE),
                outcome,
                &[goal.node(), photolysed.node()],
            )
        })
        .transpose()?;
    let equilibrium = trial.received.equilibrium;
    let co2_stored = co2_stored(body, equilibrium, trace)?;
    for gas in [Gas::N2, Gas::Co2, Gas::Nh3, Gas::So2, Gas::Ar] {
        let p = if gas == Gas::Co2 && *co2_stored.value() {
            trace.record(
                Code::of(codes::AIR_OUTGASSED_CO2),
                Bar(0.0),
                &[co2_stored.node()],
            )?
        } else {
            volatiles.record(gas, trace)?
        };
        outgassed.insert(gas, p);
    }
    outgassed.extend(water_and_oxygen(body, water, trace)?);
    for (gas, out) in &outgassed {
        if *gas != Gas::Ch4 && *gas != Gas::So2 {
            partial.insert(*gas, keep(*gas, *out, trace)?);
        }
    }

    // Step 4: a runaway keeps its water as the vapour the shoreline kept.
    let mut kept_water = if runaway {
        Water {
            inventory: trace.record(
                Code::of(codes::WATER_INVENTORY),
                Kilogram(water.inventory.value().0 * share),
                &[water.inventory.node(), shoreline.node()],
            )?,
            ..water.clone()
        }
    } else {
        water.clone()
    };

    // Step 5: the wash-out, on the air as it stands: its methane is the
    // photolysed one, and the SO2 the shoreline keeps, before its
    // wash-out, weighs in the column the wash-out reads.
    let so2 = outgassed[&Gas::So2];
    let so2_before = so2.value().0 * share;
    let standing = Weights {
        ch4: photolysed.value().0,
        so2: so2_before,
        ..weights(&partial)?
    };
    let wet = !runaway && water.inventory.value().0 > 0.0;
    let mut from: Vec<NodeId> = vec![water.runaway.node(), water.inventory.node()];
    from.extend(
        partial
            .iter()
            .filter(|(gas, _)| **gas != Gas::Ch4)
            .map(|(_, p)| p.node()),
    );
    from.extend([photolysed.node(), so2.node(), shoreline.node()]);
    let washed = trace.record(
        Code::of(codes::AIR_SO2_KEPT),
        so2_kept(
            wet,
            Bar(standing.partial_pressures().o2),
            Bar(standing.total()),
        )
        .map_err(InteriorError::NotAFraction)?,
        &from,
    )?;
    let p = trace.record(
        Code::of(codes::AIR_KEPT_SO2),
        Bar(so2_before * washed.value().get()),
        &[so2.node(), shoreline.node(), washed.node()],
    )?;
    partial.insert(Gas::So2, p);

    // Step 6: the cold trap, at the equilibrium temperature, on the same
    // air with its SO2 washed.
    let standing = Weights {
        so2: p.value().0,
        ..standing
    };
    let trapped = cold_trapped(&standing, *equilibrium.value());
    let mut whole: Vec<NodeId> = partial
        .iter()
        .filter(|(gas, _)| **gas != Gas::Ch4)
        .map(|(_, p)| p.node())
        .collect();
    whole.push(photolysed.node());
    whole.push(equilibrium.node());
    let mut trap = |code: &'static str, kept: Traced<Bar>, gas: f64| {
        let mut from = vec![kept.node()];
        from.extend(whole.iter().filter(|n| **n != kept.node()));
        trace.record(Code::of(code), Bar(gas), &from)
    };
    let co2 = partial[&Gas::Co2];
    let trapped_co2 = trap(codes::AIR_TRAPPED_CO2, co2, trapped.co2)?;
    let trapped_nh3 = trap(codes::AIR_TRAPPED_NH3, partial[&Gas::Nh3], trapped.nh3)?;
    let mut frozen_co2 = trace.record(
        Code::of(codes::AIR_FROZEN_CO2),
        Bar(co2.value().0 - trapped_co2.value().0),
        &[co2.node(), trapped_co2.node()],
    )?;
    partial.insert(Gas::Co2, trapped_co2);

    // Step 7: the photochemistry.
    let n2 = partial[&Gas::N2];
    let n2 = trace.record(
        Code::of(codes::AIR_PHOTOCHEMISTRY_N2),
        Bar(n2.value().0 + nitrogen_from_ammonia(*trapped_nh3.value()).0),
        &[n2.node(), trapped_nh3.node()],
    )?;
    partial.insert(Gas::N2, n2);
    let nh3 = trace.record(
        Code::of(codes::AIR_PHOTOCHEMISTRY_NH3),
        Bar(0.0),
        &[trapped_nh3.node()],
    )?;
    partial.insert(Gas::Nh3, nh3);
    let ch4 = trace.record(
        Code::of(codes::AIR_PHOTOCHEMISTRY_CH4),
        if methane_survives(*equilibrium.value()) {
            *photolysed.value()
        } else {
            Bar(0.0)
        },
        &[photolysed.node(), equilibrium.node()],
    )?;
    partial.insert(Gas::Ch4, ch4);

    let mut carbon = outgassed[&Gas::Co2];
    // Step 8: what the plasma of a giant takes from its moon.
    if let Some(lost) = lost_to_plasma(trial, exposed, body, trace)? {
        spared(
            lost,
            &mut partial,
            (&mut carbon, &mut frozen_co2),
            &mut kept_water,
            trace,
        )?;
    }

    // Step 9: the pressure.
    let from: Vec<NodeId> = partial.values().map(Traced::node).collect();
    let surface_pressure = trace.record(
        Code::of(codes::AIR_PRESSURE),
        Bar(partial.values().map(|p| p.value().0).sum()),
        &from,
    )?;

    // Step 10: the fallout of the methane its light destroyed.
    let gravity = body.bulk().surface_gravity;
    let fallout = trace.record(
        Code::of(codes::AIR_FALLOUT),
        fallout_covers(
            Bar(kept_ch4.value().0 - photolysed.value().0),
            *gravity.value(),
            *equilibrium.value(),
            *surface_pressure.value(),
        ),
        &[
            kept_ch4.node(),
            photolysed.node(),
            gravity.node(),
            equilibrium.node(),
            surface_pressure.node(),
        ],
    )?;
    Ok(Air {
        atmosphere: Atmosphere {
            surface_pressure,
            partial,
        },
        water: kept_water,
        outgassed_co2: carbon,
        frozen_co2,
        fallout,
        methane_target,
    })
}

/// Share of what the mantle outgasses that reaches the air through the
/// water of `body`: [`released_under_ocean`] at the pressure of the water
/// inventory on the body's surface, [`column_pressure`] of its mass under
/// the bulk gravity and radius (a runaway's steam weighs on the rock as
/// its ocean did).
pub(crate) fn released(body: &Body, water: &Water) -> Fraction {
    let bulk = body.bulk();
    released_under_ocean(column_pressure(
        *water.inventory.value(),
        *bulk.surface_gravity.value(),
        Metre::from(*bulk.radius.value()),
    ))
}

/// What the mantle outgasses (step 1 of [`air`]), each gas weighed but
/// not yet recorded: the air records them in its own order.
struct Volatiles {
    /// Each gas, its partial pressure and the nodes it derives from.
    gases: Vec<(Gas, Bar, Vec<NodeId>)>,
    /// The whole CH4 of the birth inventory, weighed before the shares
    /// that reach the air: it reads the nodes the CH4 of `gases` cites.
    methane_inventory: Bar,
}

impl Volatiles {
    /// The partial pressure of `gas` and the nodes it derives from.
    fn of(&self, gas: Gas) -> (Bar, &[NodeId]) {
        let (_, p, from) = self
            .gases
            .iter()
            .find(|(g, ..)| *g == gas)
            .expect("a volatile of the mantle");
        (*p, from)
    }

    /// Records the outgassed partial pressure of `gas`
    /// (`planet.air.outgassed.<gas>`).
    fn record(&self, gas: Gas, trace: &mut Trace) -> Result<Traced<Bar>, InteriorError> {
        let (p, from) = self.of(gas);
        let (_, code, ..) = AIR_GASES
            .into_iter()
            .find(|&(g, ..)| g == gas)
            .expect("every volatile is a gas of the air");
        Ok(trace.record(Code::of(code), p, from)?)
    }
}

/// Whether the ice of `trial` trapped N2 when it formed
/// (`planet.volatiles.ice-traps-n2`): [`traps_nitrogen`] at the disc's
/// temperature at its orbit (`planet.volatiles.disc-temperature`,
/// [`disc_temperature`] of the semi-major axis and the host's
/// luminosity). The host is the primary source, whose mass places the
/// ice line; its luminosity is the present one, the only one the
/// timeline holds, as Hayashi 1981 took the Sun's today's for its young
/// disc (`docs/science/giant-planet-placement.md`).
fn ice_traps_nitrogen(trial: &Trial, trace: &mut Trace) -> Result<Traced<bool>, InteriorError> {
    let a = trial.star_orbit().semi_major_axis;
    let luminosity = trial.sources.primary().luminosity;
    let disc = trace.record(
        Code::of(codes::VOLATILE_DISC_TEMPERATURE),
        disc_temperature(*a.value(), *luminosity.value()),
        &[a.node(), luminosity.node()],
    )?;
    Ok(trace.record(
        Code::of(codes::VOLATILE_ICE_TRAPS_N2),
        traps_nitrogen(*disc.value()),
        &[disc.node()],
    )?)
}

/// Whether the ice of `body` stores its CO2 (`planet.air.co2-stored`):
/// [`ice_stores_co2`] at the `equilibrium` temperature, for a body whose
/// water is a layer of its structure. A layer of no mass stores nothing; nor
/// does the water of a dry body, one beyond the water laws or steam.
fn co2_stored(
    body: &Body,
    equilibrium: Traced<Kelvin>,
    trace: &mut Trace,
) -> Result<Traced<bool>, InteriorError> {
    let mut from = vec![equilibrium.node()];
    let mut icy = false;
    if let Body::Rocky(Interior {
        water: Held::Layer { mass, .. },
        ..
    }) = body
    {
        from.push(mass.node());
        icy = mass.value().0 > 0.0;
    }
    Ok(trace.record(
        Code::of(codes::AIR_CO2_STORED),
        icy && ice_stores_co2(*equilibrium.value()),
        &from,
    )?)
}

/// The volatiles of the mantle of `body`: N2, CO2, CH4, NH3 and SO2, the
/// ice's N2 only when `traps`; the NH3 that the interior decomposes
/// ([`decomposed`]) comes up as N2; and its radiogenic argon
/// ([`argon`]).
fn mantle(
    trial: &Trial,
    drawn: &Drawn,
    body: &Body,
    surface: Traced<Kilogram>,
    water: &Water,
    regime: &Traced<TectonicRegime>,
    traps: Traced<bool>,
) -> Volatiles {
    let bulk = body.bulk();
    let gravity = *bulk.surface_gravity.value();
    let radius = Metre::from(*bulk.radius.value());
    let weight = |mass: Kilogram| column_pressure(mass, gravity, radius).0;

    let w = drawn.water_fraction.value().get();
    let f = drawn.envelope_fraction.value().get();
    let cmf = drawn.core_mass_fraction.value().get();
    let planet = Kilogram::from(*trial.mass.value()) * (1.0 - f);
    let refractory = planet * (1.0 - w);
    let rule = inventory(
        refractory,
        refractory * (1.0 - cmf),
        *surface.value(),
        *traps.value(),
    );

    let mobile = match regime.value() {
        TectonicRegime::Stagnant => LID_SHARE,
        // Plates, an episodic lid and heat pipes (the contract's enum is
        // non-exhaustive).
        _ => MOBILE_SHARE,
    };
    let (rest, nitrogen) = if *regime.value() == TectonicRegime::Plates {
        (
            1.0 - RECYCLED_UNDER_PLATES,
            1.0 - NITROGEN_RECYCLED_UNDER_PLATES,
        )
    } else {
        (1.0, 1.0)
    };
    let released = mobile * released(body, water).get();

    // The nodes every volatile of the mantle derives from: the mass and
    // composition of its inventory, the surface water its ice is, the
    // water that holds it back, the regime and the surface it weighs on.
    let base: [NodeId; 9] = [
        trial.mass.node(),
        drawn.envelope_fraction.node(),
        drawn.water_fraction.node(),
        drawn.core_mass_fraction.node(),
        surface.node(),
        water.inventory.node(),
        regime.node(),
        bulk.surface_gravity.node(),
        bulk.radius.node(),
    ];
    let scatter = &drawn.volatiles;
    // Definition: a scatter in dex multiplies by 10^dex.
    let scattered = |mass: Kilogram, dex: Traced<Dex>| mass * 10f64.powf(dex.value().0);
    // The NH3 the interior decomposes comes up as N2, with the N2 itself.
    let ammonia = decomposed(scattered(rule.nh3, scatter.nh3));
    let n2 = scattered(rule.n2, scatter.n2) + ammonia.n2;
    let ch4 = scattered(rule.ch4, scatter.ch4);
    let young = methane_released_by(*trial.age.value()).get();
    let volatiles = [
        (
            Gas::N2,
            n2,
            vec![scatter.n2.node(), traps.node(), scatter.nh3.node()],
            nitrogen,
        ),
        (
            Gas::Co2,
            scattered(rule.co2, scatter.co2),
            vec![scatter.co2.node()],
            rest,
        ),
        (
            Gas::Ch4,
            ch4,
            vec![scatter.ch4.node(), trial.age.node()],
            rest * young,
        ),
        (Gas::Nh3, ammonia.nh3, vec![scatter.nh3.node()], nitrogen),
        (
            Gas::So2,
            scattered(rule.s * (SO2_PER_S * SULPHUR_IN_AIR), scatter.s),
            vec![scatter.s.node()],
            rest,
        ),
    ];
    let mut gases: Vec<(Gas, Bar, Vec<NodeId>)> = volatiles
        .into_iter()
        .map(|(gas, mass, own, kept)| {
            let mut from = base.to_vec();
            from.extend(own);
            (gas, Bar(weight(mass) * released * kept), from)
        })
        .collect();
    gases.push(argon(trial, body, water, regime));
    Volatiles {
        gases,
        methane_inventory: Bar(weight(ch4)),
    }
}

/// The radiogenic argon of `body` (step 1 of [`air`]), weighed: the
/// Ar-40 its rock made over the trial's age ([`radiogenic_argon`] of the
/// heat's rock and mass, [`radioactive_rock`]: the mantle at Earth's
/// potassium, a chondritic moon's core and mantle at the chondrite's; the
/// radiogenic abundance scales uranium and thorium only, study 76), times
/// the share that reaches the air under the regime
/// ([`argon_degassed_share`]: a stagnant lid degasses less, and so, by a
/// documented choice, does an episodic lid, though its other volatiles take
/// the plates' share in `mantle`) and the share the water lets through
/// ([`released`]). A giant, which has no mantle of its own, makes none.
fn argon(
    trial: &Trial,
    body: &Body,
    water: &Water,
    regime: &Traced<TectonicRegime>,
) -> (Gas, Bar, Vec<NodeId>) {
    let bulk = body.bulk();
    let mut from = vec![
        trial.age.node(),
        regime.node(),
        water.inventory.node(),
        bulk.surface_gravity.node(),
        bulk.radius.node(),
    ];
    let (rock, mass, rock_nodes) = match body {
        Body::Rocky(interior) | Body::MiniNeptune { core: interior, .. } => {
            radioactive_rock(trial, interior)
        }
        Body::Giant(_) => return (Gas::Ar, Bar(0.0), from),
    };
    from.splice(0..0, rock_nodes);
    // An episodic lid degasses its argon as a stagnant one (Venus's Ar-40
    // came out through the lid of its later Gyr), not as its CO2 and N2:
    // see `argon_degassed_share`.
    let lid = matches!(
        regime.value(),
        TectonicRegime::Stagnant | TectonicRegime::Episodic
    );
    let made = radiogenic_argon(rock, mass, *trial.age.value());
    let share = argon_degassed_share(lid).get() * released(body, water).get();
    let weight = column_pressure(
        argon_mass(made) * share,
        *bulk.surface_gravity.value(),
        Metre::from(*bulk.radius.value()),
    );
    (Gas::Ar, weight, from)
}

/// The outgassed water vapour and O2 (step 1 of [`air`]): a runaway's
/// whole water inventory, 0 bar otherwise; no O2, imposed.
fn water_and_oxygen(
    body: &Body,
    water: &Water,
    trace: &mut Trace,
) -> Result<[(Gas, Traced<Bar>); 2], InteriorError> {
    let bulk = body.bulk();
    let h2o = if *water.runaway.value() {
        trace.record(
            Code::of(codes::AIR_OUTGASSED_H2O),
            Bar(column_pressure(
                *water.inventory.value(),
                *bulk.surface_gravity.value(),
                Metre::from(*bulk.radius.value()),
            )
            .0),
            &[
                water.runaway.node(),
                water.inventory.node(),
                bulk.surface_gravity.node(),
                bulk.radius.node(),
            ],
        )?
    } else {
        trace.record(
            Code::of(codes::AIR_OUTGASSED_H2O),
            Bar(0.0),
            &[water.runaway.node()],
        )?
    };
    let o2 = trace.leaf(
        Code::of(codes::AIR_OUTGASSED_O2),
        Bar(0.0),
        Provenance::Imposed,
    )?;
    Ok([(Gas::H2o, h2o), (Gas::O2, o2)])
}

/// The CH4 outgassed by an archetype that aims at the methane stock `goal`
/// (step 1 of [`air`]): the one of which the `shoreline` keeps what
/// [`methane_supply_for`] asks, under the light [`photolysed`] reads, at
/// most the whole CH4 of the birth inventory
/// ([`Volatiles::methane_inventory`]): round a star whose ultraviolet asks
/// for more, the photolysed stock misses the goal. The rule's own CH4
/// stands when it is 0 or the shoreline keeps nothing.
fn aimed_methane(
    trial: &Trial,
    body: &Body,
    volatiles: &Volatiles,
    goal: Traced<Bar>,
    shoreline: Traced<Fraction>,
    trace: &mut Trace,
) -> Result<Traced<Bar>, InteriorError> {
    let (rule, rule_from) = volatiles.of(Gas::Ch4);
    let share = shoreline.value().get();
    let outgassed = if rule.0 > 0.0 && share > 0.0 {
        let histories = histories(trial)?;
        let supply = methane_supply_for(
            *goal.value(),
            volatiles.methane_inventory * share,
            METHANE_PULSE_SHARE,
            *body.bulk().surface_gravity.value(),
            &lyman_sources(trial, &histories),
            *trial.age.value(),
        );
        Bar(supply.0 / share)
    } else {
        rule
    };
    // The surface gravity and all the inventory reads are among the rule's
    // own nodes.
    let mut from = rule_from.to_vec();
    from.extend([goal.node(), shoreline.node()]);
    // `lyman_nodes` cites the age too: once is enough.
    from.retain(|n| *n != trial.age.node());
    from.extend(lyman_nodes(trial));
    Ok(trace.record(Code::of(codes::AIR_OUTGASSED_CH4), outgassed, &from)?)
}

/// The nodes the photolysis reads the light of `trial` from: each star's
/// flux and mass, the metallicity and the age ([`histories`],
/// [`lyman_sources`]).
fn lyman_nodes(trial: &Trial) -> Vec<NodeId> {
    let stars = trial.sources.iter();
    stars
        .flat_map(|s| [s.flux.node(), s.mass.node()])
        .chain([trial.metallicity.node(), trial.age.node()])
        .collect()
}

/// The CH4 the stars' ultraviolet leaves of the `kept` one (step 3 of
/// [`air`]): each star's history is built at its mass and the trial's
/// metallicity and age.
fn photolysed(
    trial: &Trial,
    body: &Body,
    kept: Traced<Bar>,
    trace: &mut Trace,
) -> Result<Traced<Bar>, InteriorError> {
    let gravity = body.bulk().surface_gravity;
    let histories = histories(trial)?;
    let sources = lyman_sources(trial, &histories);
    let mut from = vec![kept.node(), gravity.node()];
    from.extend(lyman_nodes(trial));
    Ok(trace.record(
        Code::of(codes::AIR_PHOTOLYSED_CH4),
        methane_left(
            *kept.value(),
            METHANE_PULSE_SHARE,
            *gravity.value(),
            &sources,
            *trial.age.value(),
        ),
        &from,
    )?)
}

/// The high-energy history of each star of `trial`, built at its mass and
/// the trial's metallicity and age, in the order of its sources.
pub(super) fn histories(trial: &Trial) -> Result<Vec<History>, InteriorError> {
    let (metallicity, age) = (*trial.metallicity.value(), *trial.age.value());
    Ok(trial
        .sources
        .iter()
        .map(|s| history(*s.mass.value(), metallicity, age))
        .collect::<Result<Vec<History>, _>>()?)
}

/// The stars of `trial` as the photolysis reads them: each one's present
/// flux at the planet and its `histories`.
pub(super) fn lyman_sources<'a>(trial: &Trial, histories: &'a [History]) -> Vec<LymanSource<'a>> {
    trial
        .sources
        .iter()
        .zip(histories)
        .map(|(s, history)| LymanSource {
            flux: WattPerSquareMetre::from(*s.flux.value()),
            history,
        })
        .collect()
}

/// The weight of air the plasma of its giant takes from a moon over its
/// age (step 8 of [`air`]): [`plasma_loss`] on the bulk's surface gravity,
/// at the shoreline's escape velocity; `None` for a planet and round a
/// body under [`UNSHIELDING_HOST`].
fn lost_to_plasma(
    trial: &Trial,
    exposed: &Exposed,
    body: &Body,
    trace: &mut Trace,
) -> Result<Option<Traced<Bar>>, InteriorError> {
    let mass = Kilogram::from(*trial.host_mass.value());
    let Some(host_radius) = trial
        .host_radius
        .filter(|_| mass.0 >= Kilogram::from(UNSHIELDING_HOST).0)
    else {
        return Ok(None);
    };
    let (gravity, radius) = (body.bulk().surface_gravity, exposed.radius);
    let axis = trial.orbit.semi_major_axis;
    let lost = plasma_loss(
        *gravity.value(),
        escape_velocity(exposed.mass, Metre::from(*radius.value())),
        PlasmaHost {
            mass,
            radius: Metre::from(*host_radius.value()),
        },
        Metre::from(*axis.value()),
        *trial.age.value(),
    );
    let mut from = exposed.mass_from.clone();
    from.extend([
        radius.node(),
        gravity.node(),
        trial.host_mass.node(),
        host_radius.node(),
        axis.node(),
        trial.age.node(),
    ]);
    Ok(Some(trace.record(
        Code::of(codes::AIR_PLASMA_LOSS),
        lost,
        &from,
    )?))
}

/// Takes the weight `lost` from the gases of `partial`, each in proportion
/// to its own, then from the `frozen_co2`. The `carbon`
/// stock loses the CO2 of both, and what the loss still asks; a runaway's `water` is its
/// vapour, and loses the same share.
pub(super) fn spared(
    lost: Traced<Bar>,
    partial: &mut BTreeMap<Gas, Traced<Bar>>,
    (carbon, frozen_co2): (&mut Traced<Bar>, &mut Traced<Bar>),
    water: &mut Water,
    trace: &mut Trace,
) -> Result<(), InteriorError> {
    let air: f64 = partial.values().map(|p| p.value().0).sum();
    let share = if lost.value().0 < air {
        1.0 - lost.value().0 / air
    } else {
        0.0
    };
    let mut from: Vec<NodeId> = partial.values().map(Traced::node).collect();
    from.push(lost.node());
    let co2 = partial.get(&Gas::Co2).map_or(0.0, |p| p.value().0);
    for (gas, _, _, code) in AIR_GASES {
        if let Some(p) = partial.get_mut(&gas) {
            *p = trace.record(Code::of(code), Bar(p.value().0 * share), &from)?;
        }
    }
    let over = (lost.value().0 - air).max(0.0);
    let stock = Bar((carbon.value().0 - co2 * (1.0 - share) - over).max(0.0));
    let stock_from = [&from[..], &[carbon.node()]].concat();
    *carbon = trace.record(Code::of(codes::AIR_SPARED_CARBON), stock, &stock_from)?;
    let frost = Bar((frozen_co2.value().0 - over).max(0.0));
    let frost_from = [&from[..], &[frozen_co2.node()]].concat();
    *frozen_co2 = trace.record(Code::of(codes::AIR_FROZEN_CO2), frost, &frost_from)?;
    if *water.runaway.value() {
        let water_from = [&from[..], &[water.inventory.node()]].concat();
        water.inventory = trace.record(
            Code::of(codes::WATER_INVENTORY),
            Kilogram(water.inventory.value().0 * share),
            &water_from,
        )?;
    }
    Ok(())
}

/// Calibration: mass of a planet from which its moons' own dynamos do not
/// shield their air: they orbit inside its magnetosphere, whose plasma
/// reaches their upper air (Kivelson et al. 2004, in *Jupiter: The Planet,
/// Satellites and Magnetosphere*, ch. 21, not checked). No source takes
/// every giant's magnetosphere as enclosing its moons, nor gives this mass:
/// it is where the mini-Neptunes end (the user's choice, 2026-12-30, #658;
/// legacy's `GIANT_MIN_MASS_EARTH`).
const UNSHIELDING_HOST: EarthMass = EarthMass(MINI_NEPTUNE_MAX_MASS);

/// The share of its air the planet keeps on the cosmic shoreline (step 2
/// of [`air`]).
fn shoreline(
    trial: &Trial,
    exposed: &Exposed,
    core: &CoreRecord,
    trace: &mut Trace,
) -> Result<Traced<Fraction>, InteriorError> {
    let radius = exposed.radius;
    let mut from = exposed.mass_from.clone();
    let velocity = escape_velocity(exposed.mass, Metre::from(*radius.value()));
    let fluence = trial.received.xuv_fluence;
    from.push(radius.node());
    from.push(fluence.node());
    from.push(core.dynamo.node());
    let mut shielded = *core.dynamo.value();
    if matches!(trial.orbit.host, BodyPath::Planet { .. }) {
        let host = Kilogram::from(*trial.host_mass.value());
        shielded &= host.0 < Kilogram::from(UNSHIELDING_HOST).0;
        from.push(trial.host_mass.node());
    }
    Ok(trace.record(
        Code::of(codes::AIR_SHORELINE_KEPT),
        shoreline_kept(velocity, *fluence.value(), shielded)
            .map_err(InteriorError::NotAFraction)?,
        &from,
    )?)
}
