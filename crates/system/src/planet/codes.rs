//! The cause codes of the planet's composition, interior and heat:
//! dotted lowercase, one constant per node, read with `Code::of`. The
//! codes the climate, the terrain and the impacts record are in
//! `crate::climate::codes`, `crate::terrain::codes` and the private
//! `codes` of `crate::impacts`.
//!
//! The bare air's gases, `planet.air.*`, are weights: a gas's mass times the gravity over the planet's area,
//! `m_i g / (4 π R²)`, in bar (`science::radiation::gases::Weights`).
//! Their sum is the surface pressure (water vapour included); a gas's
//! weight is not its partial pressure, its share by volume of that
//! pressure, which each law reads from the whole air at the moment it
//! reads it (issue #749).

/// Core mass fraction of the planet without its water, drawn, or imposed
/// on a giant's moon: Ganymede's (#1657), or 0 under a hydrated core (#1407).
pub(crate) const CORE_MASS_FRACTION: &str = "planet.core-mass-fraction";
/// Whether the planet formed at or beyond the ice line, from the
/// semi-major axis and the ice line.
pub(crate) const FORMED_BEYOND_ICE_LINE: &str = "planet.formed-beyond-ice-line";
/// Whether the planet migrated in from beyond the ice line, drawn or set
/// by an asked archetype; for a moon, whether its ice comes from there.
pub(crate) const MIGRATED: &str = "planet.migrated";
/// Water mass fraction of the planet without its envelope (bulk water),
/// drawn: an icy fraction for a water world, a dry one otherwise. A planet
/// with an envelope fraction `f` holds `w (1 - f) M` of water.
pub(crate) const WATER_FRACTION: &str = "planet.water-fraction";
/// Density of an iron-free hydrated rock core that takes the mantle's
/// place, kg/m3: an input of an asked archetype (`titan-like`), or imposed
/// on a giant's drawn icy moon in no resonance (#1407); else not recorded.
pub(crate) const ROCK_DENSITY: &str = "planet.rock-density";
/// Radiogenic abundance of the planet in dex of Earth's, drawn.
pub(crate) const RADIOGENIC_ABUNDANCE: &str = "planet.radiogenic-abundance";
/// Primordial hydrogen-helium envelope mass fraction of the planet: drawn
/// by mass regime below 30 M_E; a gas giant's is derived from its mass and
/// its heavy-element mass, `1 - Mz / M`.
pub(crate) const ENVELOPE_FRACTION: &str = "planet.envelope-fraction";
/// Total heavy-element mass of a gas giant, drawn around the Thorngren et
/// al. 2016 fit within the tabulated cores.
pub(crate) const HEAVY_MASS: &str = "planet.heavy-element-mass";
/// Temperature of a water world's water: the equilibrium temperature of
/// the trial, until the climate of the planet interior plan's second pull
/// request gives the surface temperature.
pub(crate) const WATER_TEMPERATURE: &str = "planet.water-temperature";
/// Mass of the iron core, `cmf (1 - w) M`.
pub(crate) const CORE_MASS: &str = "planet.core-mass";
/// Mass of the silicate mantle: `(1 - cmf)(1 - w) M` for a water world,
/// plus the water `w M` for a dry planet, whose water is bound in it.
pub(crate) const MANTLE_MASS: &str = "planet.mantle-mass";
/// Mass of a water world's water layer, `w M`.
pub(crate) const WATER_LAYER_MASS: &str = "planet.water-layer-mass";
/// Mass of a hot water world's water, `w (1 - f) M` (`w M` without an
/// envelope), recorded apart from the condensed planet: too hot for the water laws (355 K and above), it
/// becomes the steam envelope of the planet interior plan's second pull
/// request.
pub(crate) const WATER_BEYOND_LAW: &str = "planet.water-beyond-law";
/// Dry mass of a planet whose water is beyond the water laws: the mass of
/// the condensed planet that its bulk describes, `(1 - w) M` without an
/// envelope, the core's dry mass plus the envelope for a mini-Neptune.
pub(crate) const DRY_MASS: &str = "planet.dry-mass";
/// Mass of an enveloped planet without its envelope, `(1 - f) M`: the
/// condensed core a mini-Neptune's structure is built for, its water
/// included as a share of it.
pub(crate) const MASS_WITHOUT_ENVELOPE: &str = "planet.mass-without-envelope";
/// Radius of a mini-Neptune's core, the planet without its envelope, from
/// its integrated structure.
pub(crate) const RADIUS_WITHOUT_ENVELOPE: &str = "planet.radius-without-envelope";
/// The age the giant tables were read at, when it differs from the age
/// asked: clamped to the tables' 1 Myr to 10 Gyr, or an older age where a
/// corner of the interpolation has no row. Derived from the age asked.
pub(crate) const TABLE_AGE_USED: &str = "planet.table-age-used";
/// The mass the giant tables were read at, when it differs from the mass
/// asked: their top mass, 3 593.81 M_E, for a heavier giant. Derived from
/// the mass asked.
pub(crate) const TABLE_MASS_USED: &str = "planet.table-mass-used";
/// Bolometric flux the planet receives from all its stars, the sum of
/// every source's flux (`science::orbit::combined_light`), citing each.
pub(crate) const BOLOMETRIC_FLUX: &str = "planet.bolometric-flux";
/// Equilibrium temperature under all the planet's stars, `(Σ Tᵢ⁴)^¼` of
/// every source's (`science::orbit::combined_equilibrium`), citing each.
pub(crate) const EQUILIBRIUM_TEMPERATURE: &str = "planet.equilibrium-temperature";
/// X-ray and extreme-ultraviolet energy per unit area the planet received
/// from all its stars, birth to present, the sum of every source's.
pub(crate) const XUV_FLUENCE: &str = "planet.xuv-fluence";
/// Balmer-continuum energy per unit area the planet received from all its
/// stars, birth to present, the sum of every source's.
pub(crate) const BALMER_FLUENCE: &str = "planet.balmer-fluence";
/// Mass of a mini-Neptune's hydrogen-helium envelope, `f M`.
pub(crate) const ENVELOPE_MASS: &str = "planet.envelope.mass";
/// The largest envelope mass fraction a mini-Neptune keeps after the
/// boil-off, read in Tang, Fortney & Murray-Clay 2024's Table 2
/// (`science::escape::boil_off_ceiling`) at its mass without the envelope
/// and its bolometric flux. Recorded only when it cuts the envelope.
pub(crate) const BOIL_OFF_CEILING: &str = "planet.envelope.boil-off-ceiling";
/// Envelope mass fraction of a mini-Neptune once the boil-off has cut it
/// to its ceiling, from the drawn fraction and the ceiling. Recorded only
/// when the ceiling cuts it.
pub(crate) const ENVELOPE_AFTER_BOIL_OFF: &str = "planet.envelope.after-boil-off";
/// Mass of a mini-Neptune once the boil-off has cut its envelope:
/// `M_c / (1 - c)`, its mass without the envelope under the fraction left.
pub(crate) const MASS_AFTER_BOIL_OFF: &str = "planet.mass.after-boil-off";
/// Mass of the envelope the boil-off took: the trial's mass less the mass
/// after the boil-off. Recorded only when it is not zero.
pub(crate) const ENVELOPE_BOILED_OFF: &str = "planet.envelope.boiled-off";
/// Mass of the envelope lost to the XUV light of the stars over the
/// planet's age, energy-limited (Owen & Wu 2017, eq. 19) on the radius
/// and mass of the body the boil-off left, capped by the envelope `f M`.
/// Recorded only when it is not zero.
pub(crate) const ENVELOPE_LOST: &str = "planet.envelope.lost";
/// Roche-lobe factor `K` of the body the boil-off left, Erkaev et al.
/// 2007 eq. 11 (`science::escape::roche_factor`), from its radius and
/// mass, its semi-major axis and its host star's mass: the energy-limited
/// loss is divided by it. Recorded only with `planet.envelope.lost`.
pub(crate) const ENVELOPE_ROCHE_FACTOR: &str = "planet.envelope.roche-factor";
/// Envelope mass fraction of the planet once the escape has taken its
/// share: `(f M - lost) / (M - lost)` for a mini-Neptune, 0 below
/// `science::escape::MIN_ENVELOPE`; `1 - Mz / M'` for a giant, 0 for a
/// giant that runs away (`planet.envelope.runaway`).
pub(crate) const ENVELOPE_KEPT_FRACTION: &str = "planet.envelope.kept-fraction";
/// Whether a giant runs away to its core once escaped (Thorngren et al.
/// 2023, `science::escape::runs_away`): its kept mass at the radius before
/// the loss puffier than 0.1 g/cm³, under at least 100 F⊕. Recorded only
/// when it does.
pub(crate) const ENVELOPE_RUNAWAY: &str = "planet.envelope.runaway";
/// Definition (study 69 § 3, after Hébrard et al. 2004 and Lecavelier des
/// Etangs 2007): whether the planet is a remnant core, a body formed with
/// a giant's or an ice giant's envelope (a `Giant`, or a `MiniNeptune` of
/// at least `MINI_NEPTUNE_MAX_MASS` on the drawn mass, as the class splits
/// them) that the boil-off and the escape (its loss, its floor or the
/// runaway) left without one, from the drawn mass and the envelope
/// fraction kept after the escape. A history, not a class: the class
/// reads what the planet is now. Recorded for every planet.
pub(crate) const REMNANT_CORE: &str = "planet.remnant-core";
/// Definition (Wiki study 117 § 4 and choice 3, #1605): the measured winds,
/// Uranus's or Neptune's, an ice giant, a hot Neptune or a mini-Neptune
/// blows without its star: drawn, or an input of an asked `uranus-like` or `neptune-like`.
pub(crate) const WIND_PROFILE: &str = "planet.wind-profile";
/// Definition (Wiki study 121, choice 1, #1606): the gas giant, Jupiter or
/// Saturn, whose storms a gas giant has: drawn, or an input of an asked
/// `jupiter-like` or `saturn-like`.
pub(crate) const STORM_PROFILE: &str = "planet.storm.profile";
/// Definition: the side of a gas giant's great spot, or of its hexagon and
/// its Great White Spots: drawn, or an input as [`STORM_PROFILE`].
pub(crate) const STORM_HEMISPHERE: &str = "planet.storm.hemisphere";
/// Definition: how far a gas giant is in the cycle of its spots at the
/// system's present: drawn, or an input as [`STORM_PROFILE`].
pub(crate) const STORM_PHASE: &str = "planet.storm.phase";
/// Definition: the star's age at the start of that cycle, from the system's
/// present and [`STORM_PHASE`].
pub(crate) const STORM_EPOCH: &str = "planet.storm.epoch";
/// Mass of the planet once the escape has taken its share: `M - lost`, or
/// `M - f M` for a planet stripped of its whole envelope (under the floor,
/// or a giant that runs away).
pub(crate) const MASS_KEPT: &str = "planet.mass.kept";
/// Thickness of a mini-Neptune's envelope, read in the Lopez & Fortney 2014
/// tables, added to the radius of its core.
pub(crate) const ENVELOPE_THICKNESS: &str = "planet.envelope.thickness";
/// Radius of a giant's ice-rock core, Fortney et al. 2007 Eq. 7.
pub(crate) const GIANT_CORE_RADIUS: &str = "planet.giant.core-radius";
/// Internal luminosity of a giant, read with its radius in the Fortney et
/// al. 2007 tables, helium rain added.
pub(crate) const GIANT_LUMINOSITY: &str = "planet.giant.internal-luminosity";
/// Radius where a giant's hydrogen turns metallic: where the index-one
/// polytrope of the planet reaches the metallic pressure.
pub(crate) const METALLIC_RADIUS: &str = "planet.giant.metallic-radius";
/// The structure node: the central pressure that the integration finds
/// for the layers, which every radius and shell of the structure follows.
pub(crate) const CENTRAL_PRESSURE: &str = "planet.structure.central-pressure";
/// Radius of the planet: from the integrated structure (a rocky planet,
/// a stripped mini-Neptune included) or the giant tables.
pub(crate) const RADIUS: &str = "planet.radius";
/// Radius of a mini-Neptune: its core's plus the envelope's thickness.
/// Apart from [`RADIUS`], which a planet that loses its envelope records
/// again for the planet it keeps (#1049).
pub(crate) const RADIUS_WITH_ENVELOPE: &str = "planet.radius.with-envelope";
/// Surface gravity, `G M / R^2`.
pub(crate) const SURFACE_GRAVITY: &str = "planet.surface-gravity";
/// Mean density, `M / (4/3 pi R^3)`.
pub(crate) const MEAN_DENSITY: &str = "planet.mean-density";
/// Outer radius of a shell.
pub(crate) const LAYER_OUTER_RADIUS: &str = "planet.layer.outer-radius";
/// Mass of a shell.
pub(crate) const LAYER_MASS: &str = "planet.layer.mass";
/// Material of a shell.
pub(crate) const LAYER_MATERIAL: &str = "planet.layer.material";
/// State of the matter of a shell, set by the engine until the
/// temperatures of the planet interior plan's later pull requests: the
/// mantle and a giant's ice-rock core are solid, an envelope without a
/// metallic layer is gas. A giant's core is a calibration, a placeholder:
/// the state of a dilute ice-rock core at tens of Mbar is not modelled
/// until the temperature profile arrives (`enveloped::GIANT_CORE_STATE`).
pub(crate) const LAYER_STATE: &str = "planet.layer.state";
/// State of the matter of a shell read from the phase of its equation of
/// state, which pressure alone selects: the core's liquid outer and solid
/// inner phases switch at PREM's inner-core boundary pressure (the
/// Valencia et al. 2006 fit), and the water's liquid and ices at their
/// phase boundaries on its isotherm or melting curve, and a giant's
/// hydrogen liquid (metallic) below the metallic pressure and gas above
/// it. Not a thermal state:
/// the core's comes with the temperatures of a later pull request.
pub(crate) const LAYER_STATE_BY_PRESSURE: &str = "planet.layer.state-by-pressure";
/// Phase of the equation of state a shell is cut from, which pressure
/// alone selects in its layer's table: the core's liquid outer and solid
/// inner alloy, the upper (olivine, pyroxene) and lower (bridgmanite,
/// periclase) mantle, the iron-free hydrated silicate of a moon's core
/// (Titan's), the water's liquid and ices.
pub(crate) const LAYER_PHASE: &str = "planet.layer.phase";
/// State of the matter of a water shell the ice shell cuts (C-IS2 of
/// #537): solid ice from the surface to the shell's base, liquid water
/// from there to the ocean's floor. Derived from the ice shell.
pub(crate) const LAYER_STATE_BY_ICE_SHELL: &str = "planet.layer.state-by-ice-shell";
/// Phase of a water shell the ice shell cuts: ice Ih down to the depth
/// where the shell's weight reaches the Ih-III-liquid triple point's
/// pressure, ice III below it to the shell's base, liquid water in the
/// ocean. Derived from the ice shell.
pub(crate) const LAYER_PHASE_BY_ICE_SHELL: &str = "planet.layer.phase-by-ice-shell";
/// Mass of a steam world with its steam envelope: the whole mass of the
/// body it was made from (the bulk's plus a water beyond the laws), which
/// the steam, the water the planet kept, makes up with its rock.
pub(crate) const MASS_WITH_STEAM: &str = "planet.mass.with-steam";
/// Temperature of a steam envelope, Turbet et al. 2020 Eq. 3
/// (`science::steam::envelope`), from the core's shells, the steam and
/// the fluxes of the sources.
pub(crate) const STEAM_TEMPERATURE: &str = "planet.steam.temperature";
/// Thickness of a steam envelope up to the transit radius, Turbet et al.
/// 2020 Eq. 2 (`science::steam::envelope`), from the same inputs.
pub(crate) const STEAM_THICKNESS: &str = "planet.steam.thickness";
/// Radius of a steam world: its core's radius plus the steam's thickness.
pub(crate) const RADIUS_STEAM: &str = "planet.radius.steam";
/// Radiogenic heating power.
pub(crate) const HEAT_RADIOGENIC: &str = "planet.heat.radiogenic";
/// Tidal heating power.
pub(crate) const HEAT_TIDAL: &str = "planet.heat.tidal";
/// The eccentricity the tides leave a giant's drawn moon at its age.
pub(crate) const ECCENTRICITY_DAMPED: &str = "planet.orbit.eccentricity-damped";
/// Secular cooling power.
pub(crate) const HEAT_SECULAR: &str = "planet.heat.secular";
/// The surface pressure an asked archetype aims at, bar (input, Wiki
/// study 74).
pub(crate) const ARCHETYPE_GOAL_PRESSURE: &str = "planet.archetype.goal.pressure";
/// The N2 weight an asked archetype aims at, bar (input).
pub(crate) const ARCHETYPE_GOAL_N2: &str = "planet.archetype.goal.n2";
/// The CO2 weight an asked archetype aims at, bar (input).
pub(crate) const ARCHETYPE_GOAL_CO2: &str = "planet.archetype.goal.co2";
/// The CH4 stock, a weight, an asked archetype's photolysis is to leave,
/// bar (input, #1372).
pub(crate) const ARCHETYPE_GOAL_METHANE: &str = "planet.archetype.goal.methane";
/// Whether the backward search reached the surface-pressure goal, within
/// its tolerance, from the goal and the present value
/// (`timeline::TargetOutcome`).
pub(crate) const ARCHETYPE_TARGET_PRESSURE: &str = "planet.archetype.target.pressure";
/// Whether the search reached the N2 goal.
pub(crate) const ARCHETYPE_TARGET_N2: &str = "planet.archetype.target.n2";
/// Whether the search reached the CO2 goal.
pub(crate) const ARCHETYPE_TARGET_CO2: &str = "planet.archetype.target.co2";
/// Whether the photolysis left the CH4 goal, within the search's
/// tolerance, from the goal and [`AIR_PHOTOLYSED_CH4`].
pub(crate) const ARCHETYPE_TARGET_METHANE: &str = "planet.archetype.target.methane";
/// Scatter of the CO2 budget around its rule, dex (drawn).
pub(crate) const VOLATILE_SCATTER_CO2: &str = "planet.volatiles.scatter.co2";
/// Scatter of the N2 budget around its rule, dex (drawn).
pub(crate) const VOLATILE_SCATTER_N2: &str = "planet.volatiles.scatter.n2";
/// Scatter of the sulfur budget around its rule, dex (drawn).
pub(crate) const VOLATILE_SCATTER_S: &str = "planet.volatiles.scatter.s";
/// Scatter of the CH4 budget around its rule, dex (drawn).
pub(crate) const VOLATILE_SCATTER_CH4: &str = "planet.volatiles.scatter.ch4";
/// Scatter of the NH3 budget around its rule, dex (drawn).
pub(crate) const VOLATILE_SCATTER_NH3: &str = "planet.volatiles.scatter.nh3";
/// Whether the planet's water ran away by insolation: the sum over its
/// stars of each flux over the runaway greenhouse limit at that star's
/// effective temperature exceeds 1 (#592). Derived from every source's
/// flux and temperature.
pub(crate) const WATER_RUNAWAY: &str = "planet.water.runaway";
/// Water at the surface of a planet whose water is bound in its mantle:
/// `science::habitable::SURFACE_WATER_SHARE` of its bulk water
/// `w (1 - f) M`, derived from the mass and the two fractions. A water
/// world's surface water is its water layer (or its water beyond the
/// laws), already recorded: no node of this code then.
pub(crate) const WATER_SURFACE: &str = "planet.water.surface";
/// Water lost as steam in a runaway: 9 kg of water for each kg of hydrogen
/// the energy-limited escape takes at the whole mass (the bulk's plus a
/// water beyond the laws), capped by the surface water. Recorded only in
/// a runaway.
pub(crate) const WATER_STEAM_LOST: &str = "planet.water.steam-lost";
/// Roche-lobe factor `K` of the planet holding the steam, Erkaev et al.
/// 2007 eq. 11 (`science::escape::roche_factor`), at the radius and the
/// whole mass of `planet.water.steam-lost`, its semi-major axis and its
/// host star's mass. Recorded only in a runaway.
pub(crate) const WATER_ROCHE_FACTOR: &str = "planet.water.roche-factor";
/// Water the planet keeps at its surface: its surface water, less the
/// steam lost in a runaway.
pub(crate) const WATER_INVENTORY: &str = "planet.water.inventory";
/// Whether the climate boiled the ocean: false, imposed, before the
/// climate (`water`); derived from the boil loop's verdict once settled
/// (`water::boiled`, `settled`).
pub(crate) const WATER_BOILED: &str = "planet.water.boiled";
/// Whether liquid water can stand at the surface: the boiling point
/// exists at the surface pressure, at or above water's triple point
/// (`science::water::boiling_temperature`), recorded with the ocean
/// share once the climate is published (#1011).
pub(crate) const WATER_CAN_BE_LIQUID: &str = "planet.water.can-be-liquid";
/// Mass of the planet once the steam is gone: its mass less the surface
/// water lost, `M - (surface - kept)`; the mantle's water stays.
pub(crate) const MASS_AFTER_STEAM: &str = "planet.mass.after-steam";
/// Water mass fraction of the planet once the steam is gone: the water
/// left, `w M - (surface - kept)`, over the mass after the steam.
pub(crate) const WATER_KEPT_FRACTION: &str = "planet.water.kept-fraction";
/// Tectonic regime: heat pipe, stagnant lid, plates or episodic, from the
/// internal heat flux, the mass and the water kept.
pub(crate) const REGIME: &str = "planet.regime";
/// Volcanic intensity the snowball chance reads, from 0 to 1: the law of
/// `science::relief::volcanoes` at the internal heat flux, scaled by
/// `LID_SHARE / MOBILE_SHARE` under a stagnant lid. Derived from the
/// three heat sources, the radius and the regime.
pub(crate) const SURFACE_VOLCANISM: &str = "planet.surface.volcanism";
/// The ice shell of a frozen water body and the ocean under it
/// (`system::planet::ice_shell`): derived from the surface temperature,
/// the three heat sources, the interior (its central pressure, surface
/// gravity and water layer) and the ammonia scatter.
pub(crate) const SURFACE_ICE_SHELL: &str = "planet.surface.ice-shell";
/// Cooling time of the iron core through the mantle, `ρ c r_c d / (3 k
/// Nu)`, from the core's mass and outer radius, the planet's radius and
/// the regime's Nusselt number (`science::dynamo::cooling_time`).
pub(crate) const CORE_COOLING_TIME: &str = "planet.core.cooling-time";
/// State of the iron core: none (no iron shell or no core mass), liquid,
/// or frozen past `science::dynamo::CORE_FROZEN` cooling times.
pub(crate) const CORE_STATE: &str = "planet.core.state";
/// Whether a dynamo runs in the core, from its cooling time, the age and
/// the regime (plates keep the thermal dynamo running).
pub(crate) const CORE_DYNAMO: &str = "planet.core.dynamo";
/// Surface equatorial dipole field of the core's dynamo; 0 T without one.
pub(crate) const CORE_FIELD: &str = "planet.core.field";
/// Midplane temperature of the disc the planet's ice formed in, from its
/// semi-major axis and its host's luminosity
/// (`science::volatiles::disc_temperature`).
pub(crate) const VOLATILE_DISC_TEMPERATURE: &str = "planet.volatiles.disc-temperature";
/// Whether the planet's ice trapped N2 when it formed: a disc colder than
/// `science::volatiles::NITROGEN_TRAPPING_TEMPERATURE`.
pub(crate) const VOLATILE_ICE_TRAPS_N2: &str = "planet.volatiles.ice-traps-n2";
/// Weight of N2 the interior brought up: the inventory at
/// formation times its scatter (the ice's N2 only where it trapped some),
/// plus the N2 of the NH3 the interior decomposed
/// (`science::outgassing::decomposed`), times the regime's share, the
/// share the water lets through and, under plates, what subduction
/// leaves.
pub(crate) const AIR_OUTGASSED_N2: &str = "planet.air.outgassed.n2";
/// Weight of CO2 the interior brought up (see
/// [`AIR_OUTGASSED_N2`]).
pub(crate) const AIR_OUTGASSED_CO2: &str = "planet.air.outgassed.co2";
/// Weight of water vapour before the escape: a runaway's whole
/// water inventory, 0 bar otherwise (the oceans hold it).
pub(crate) const AIR_OUTGASSED_H2O: &str = "planet.air.outgassed.h2o";
/// Weight of CH4 the interior brought up (see
/// [`AIR_OUTGASSED_N2`]), times the share released by the body's age
/// (`science::outgassing::methane_released_by`); for an archetype asked with a methane stock, the
/// one that leaves it ([`ARCHETYPE_GOAL_METHANE`]).
pub(crate) const AIR_OUTGASSED_CH4: &str = "planet.air.outgassed.ch4";
/// Weight of NH3 the interior brought up: the NH3 left once
/// the share the interior decomposes has come up as N2
/// (`science::outgassing::decomposed`), then as [`AIR_OUTGASSED_N2`].
pub(crate) const AIR_OUTGASSED_NH3: &str = "planet.air.outgassed.nh3";
/// Weight of SO2 the interior brought up: its sulphur as SO2,
/// the share that stays in the air, then as [`AIR_OUTGASSED_N2`].
pub(crate) const AIR_OUTGASSED_SO2: &str = "planet.air.outgassed.so2";
/// Weight of O2 outgassed: 0 bar, imposed (life makes it).
pub(crate) const AIR_OUTGASSED_O2: &str = "planet.air.outgassed.o2";
/// Weight of Ar-40 outgassed: the argon the rock's potassium made over
/// the age (`science::outgassing::radiogenic_argon`, of the heat's rock
/// and mass, `planet::heat::radioactive_rock`), times the share it
/// degasses under the regime (`argon_degassed_share`, less under a
/// stagnant or episodic lid) and the share the water lets through.
pub(crate) const AIR_OUTGASSED_AR: &str = "planet.air.outgassed.ar";
/// Share of its air the planet keeps on the cosmic shoreline, from its
/// escape velocity (the whole mass, the bulk's plus a water beyond the
/// laws, and the bulk radius), the XUV fluence of its stars, its dynamo
/// and, for a moon, its planet's mass (a giant's moon is not shielded).
pub(crate) const AIR_SHORELINE_KEPT: &str = "planet.air.shoreline-kept";
/// Share of the SO2 the air keeps against its wash-out: wet or oxidising,
/// a day and a half's worth; dry, in proportion to its column.
pub(crate) const AIR_SO2_KEPT: &str = "planet.air.so2-kept";
/// Weight of N2 the cosmic shoreline kept: the outgassed one
/// times the shoreline's share.
pub(crate) const AIR_KEPT_N2: &str = "planet.air.kept.n2";
/// Weight of CO2 the cosmic shoreline kept (see [`AIR_KEPT_N2`]).
pub(crate) const AIR_KEPT_CO2: &str = "planet.air.kept.co2";
/// Weight of water vapour the cosmic shoreline kept (see [`AIR_KEPT_N2`]).
pub(crate) const AIR_KEPT_H2O: &str = "planet.air.kept.h2o";
/// Weight of CH4 the cosmic shoreline kept (see [`AIR_KEPT_N2`]).
pub(crate) const AIR_KEPT_CH4: &str = "planet.air.kept.ch4";
/// Weight of NH3 the cosmic shoreline kept (see [`AIR_KEPT_N2`]).
pub(crate) const AIR_KEPT_NH3: &str = "planet.air.kept.nh3";
/// Weight of SO2 in the air: the outgassed one times the
/// shoreline's share and the share the wash-out leaves; the air's, no
/// later step changing it.
pub(crate) const AIR_KEPT_SO2: &str = "planet.air.kept.so2";
/// Weight of O2 the cosmic shoreline kept (see [`AIR_KEPT_N2`]).
pub(crate) const AIR_KEPT_O2: &str = "planet.air.kept.o2";
/// Weight of Ar the cosmic shoreline kept (see [`AIR_KEPT_N2`]);
/// the air's, no later step changing it.
pub(crate) const AIR_KEPT_AR: &str = "planet.air.kept.ar";
/// Weight of CH4 the stars' ultraviolet leaves of the kept one
/// (`science::photochemistry::methane_left`), from the surface gravity,
/// each star's flux and history (its mass, the metallicity and the age).
pub(crate) const AIR_PHOTOLYSED_CH4: &str = "planet.air.photolysed.ch4";
/// Whether the body's ice stores its CO2: a water layer, at an
/// equilibrium temperature cold enough for it
/// (`science::volatiles::ice_stores_co2`). None is then outgassed
/// ([`AIR_OUTGASSED_CO2`] is 0 and derives from it).
pub(crate) const AIR_CO2_STORED: &str = "planet.air.co2-stored";
/// Weight of CO2 the cold trap leaves as gas: the kept one, capped at
/// the weight whose partial pressure, over the rest of the air as it
/// stands, is the CO2 frost pressure at the equilibrium temperature below
/// CO2's triple point (`science::volatiles::co2_frost_pressure`).
pub(crate) const AIR_TRAPPED_CO2: &str = "planet.air.trapped.co2";
/// Weight of NH3 the cold trap leaves as gas (see
/// [`AIR_TRAPPED_CO2`], `science::volatiles::ammonia_frost_pressure`).
pub(crate) const AIR_TRAPPED_NH3: &str = "planet.air.trapped.nh3";
/// CO2 the cold trap froze out, bar: the photolysed CO2 (the photolysis
/// leaves it as kept) less the trapped one. Legacy books all of it as a
/// frost, which overstates it on small cold bodies (#590). A giant's moon
/// records it again, less what the plasma takes (`air::spared`).
pub(crate) const AIR_FROZEN_CO2: &str = "planet.air.frozen-co2";
/// Weight of N2 once the photochemistry has run: the kept N2
/// plus the N2 the trapped NH3 leaves once photolysed
/// (`science::photochemistry::nitrogen_from_ammonia`).
pub(crate) const AIR_PHOTOCHEMISTRY_N2: &str = "planet.air.photochemistry.n2";
/// Weight of NH3 once the photochemistry has run: 0 bar, all of
/// the trapped NH3 photolysed to N2.
pub(crate) const AIR_PHOTOCHEMISTRY_NH3: &str = "planet.air.photochemistry.nh3";
/// Weight of CH4 once the photochemistry has run: the photolysed
/// CH4 where it survives the OH of water vapour, under the equilibrium
/// temperature of `science::photochemistry::METHANE_SURVIVES`; 0 bar
/// above it.
pub(crate) const AIR_PHOTOCHEMISTRY_CH4: &str = "planet.air.photochemistry.ch4";
/// Whether the organics of the methane its light destroyed cover its
/// ground (`science::photochemistry::fallout_covers`).
pub(crate) const AIR_FALLOUT: &str = "planet.air.fallout";
/// Weight of air a giant's moon loses to the giant's plasma over its age
/// (`science::plasma_loss`), whatever air it has; recorded for a giant's
/// moon only, as the weights it leaves.
pub(crate) const AIR_PLASMA_LOSS: &str = "planet.air.plasma-loss";
/// Weight of N2 the giant's plasma left a moon: its part of what is left
/// of the air.
pub(crate) const AIR_SPARED_N2: &str = "planet.air.spared.n2";
/// Weight of CO2 the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_CO2: &str = "planet.air.spared.co2";
/// Weight of H2O the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_H2O: &str = "planet.air.spared.h2o";
/// Weight of CH4 the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_CH4: &str = "planet.air.spared.ch4";
/// Weight of NH3 the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_NH3: &str = "planet.air.spared.nh3";
/// Weight of SO2 the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_SO2: &str = "planet.air.spared.so2";
/// Weight of O2 the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_O2: &str = "planet.air.spared.o2";
/// Weight of Ar the giant's plasma left a moon (see [`AIR_SPARED_N2`]).
pub(crate) const AIR_SPARED_AR: &str = "planet.air.spared.ar";
/// The CO2 a giant's moon outgassed, less what the plasma took of it: the
/// CO2 of the air and, once the gases are gone, what the loss still asks.
pub(crate) const AIR_SPARED_CARBON: &str = "planet.air.spared.carbon";
/// Surface pressure: the sum of the weights.
pub(crate) const AIR_PRESSURE: &str = "planet.air.pressure";

/// The gases of the air, each with the code of its outgassed weight and
/// of its weights the shoreline kept and a giant's plasma left, in the
/// contract's order.
pub(crate) const AIR_GASES: [(timeline::Gas, &str, &str, &str); 8] = [
    (
        timeline::Gas::N2,
        AIR_OUTGASSED_N2,
        AIR_KEPT_N2,
        AIR_SPARED_N2,
    ),
    (
        timeline::Gas::Co2,
        AIR_OUTGASSED_CO2,
        AIR_KEPT_CO2,
        AIR_SPARED_CO2,
    ),
    (
        timeline::Gas::H2o,
        AIR_OUTGASSED_H2O,
        AIR_KEPT_H2O,
        AIR_SPARED_H2O,
    ),
    (
        timeline::Gas::Ch4,
        AIR_OUTGASSED_CH4,
        AIR_KEPT_CH4,
        AIR_SPARED_CH4,
    ),
    (
        timeline::Gas::Nh3,
        AIR_OUTGASSED_NH3,
        AIR_KEPT_NH3,
        AIR_SPARED_NH3,
    ),
    (
        timeline::Gas::So2,
        AIR_OUTGASSED_SO2,
        AIR_KEPT_SO2,
        AIR_SPARED_SO2,
    ),
    (
        timeline::Gas::O2,
        AIR_OUTGASSED_O2,
        AIR_KEPT_O2,
        AIR_SPARED_O2,
    ),
    (
        timeline::Gas::Ar,
        AIR_OUTGASSED_AR,
        AIR_KEPT_AR,
        AIR_SPARED_AR,
    ),
];

/// What life has made of the planet (`timeline::Biosphere`), from the
/// liquid (or, without one, the climate's state), the age and the life
/// draw (`science::life::stage`); recorded for a planet with a surface.
pub(crate) const LIFE: &str = "planet.life";
/// The life draw, uniform in (0, 1), from the `planet/life` sub-seed.
pub(crate) const LIFE_DRAW: &str = "planet.life.draw";
/// Partial pressure of O2 in the air life has oxygenated
/// (`science::life::oxygenate`): `O2_PER_N2` times the N2 for a modern
/// biosphere, the bare air's O2 for an oxidising one.
pub(crate) const LIFE_AIR_O2: &str = "planet.life.air.o2";
/// Partial pressure of CH4 in the air life has oxygenated: 0 bar for an
/// oxidising biosphere, the methane oxidised; for a modern one, the
/// methane its flux keeps under its stars on its gravity
/// (`science::life_gases::modern_methane`).
pub(crate) const LIFE_AIR_CH4: &str = "planet.life.air.ch4";
/// Surface pressure of the air life has oxygenated: the sum of its
/// partial pressures.
pub(crate) const LIFE_AIR_PRESSURE: &str = "planet.life.air.pressure";
/// Whether the planet is tidally locked, which the climate reads: true
/// when the star's tides left it synchronous (#604), recorded from
/// `system.tide.spin-state`.
pub(crate) const SPIN_LOCKED: &str = "planet.spin.locked";
/// The radial samples of the interior: an imposed empty list until a
/// planet's temperature profile exists (a sample needs a temperature).
pub(crate) const INTERIOR_SAMPLES: &str = "planet.interior.samples";
/// The mass of the liquid at the surface when it is not water: the column
/// mass of its condensate's partial pressure on the ground (hydrocarbons,
/// nitrogen), an imposed 0 for lava. Water's inventory is the water's own
/// node.
pub(crate) const LIQUID_INVENTORY: &str = "planet.surface.liquid-inventory";
/// The class of the planet: the first rule of the table that holds,
/// from the nodes the rules up to that one read (mass, period, the steam
/// line, the liquid, the runaway, the air, the water, the bulk's radius
/// and gravity, the water fraction, the regime).
pub(crate) const CLASS: &str = "planet.class";
