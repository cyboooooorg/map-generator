//! The cause codes of the climate: the settled climate, the air it
//! leaves, its liquid and ocean share, and the zonal climate and water
//! cycle. Dotted lowercase, one constant per node, read with `Code::of`.
//!
//! The air's gases, `planet.climate.air.*`, are weights, as the bare
//! air's (`planet::codes`): a gas's mass times the gravity over the
//! planet's area, `m_i g / (4 π R²)`, in bar.

/// Surface temperature the climate settles at, from the light of every
/// star, the air, the water, the heat, the body, the rotation and the
/// state.
pub(crate) const CLIMATE_SURFACE_TEMPERATURE: &str = "planet.climate.surface-temperature";
/// Whether the surface temperature lies past the hottest published steam
/// profile (`science::steam::past_published_profiles`, Turbet et al.
/// 2020's 4300 K): an extrapolation of the column, from the temperature
/// (study 41, issue #775).
pub(crate) const CLIMATE_PAST_PUBLISHED_PROFILES: &str = "planet.climate.past-published-profiles";
/// Equilibrium temperature of the light the surface took: from the Bond
/// albedo and the flux of every star.
pub(crate) const CLIMATE_EQUILIBRIUM: &str = "planet.climate.equilibrium";
/// Bond albedo the surface absorbed its light under, settled with the
/// temperature.
pub(crate) const CLIMATE_BOND_ALBEDO: &str = "planet.climate.bond-albedo";
/// Ozone column the air's O2 holds under one star's light, which that
/// light crosses in the Bond albedo: from the bare air's O2 and the
/// star's effective temperature. One per star, recorded when positive.
pub(crate) const CLIMATE_OZONE_COLUMN: &str = "planet.climate.ozone-column";
/// Emissivity the surface radiated under (the frosts' on its ground),
/// settled with the temperature.
pub(crate) const CLIMATE_EMISSIVITY: &str = "planet.climate.emissivity";
/// Whether the carbonate thermostat holds the temperature.
pub(crate) const CLIMATE_REGULATED: &str = "planet.climate.regulated";
/// Whether the fixed points of the albedo and of the condensation
/// settled within the solver's tolerance, and every collapse of CO₂
/// within its own (none stopped at its step cap).
pub(crate) const CLIMATE_CONVERGED: &str = "planet.climate.converged";
/// Whether the albedo's fixed point has none: the climate jumps between
/// a warm and a colder side and cycles (#729); the temperature is the
/// colder side's.
pub(crate) const CLIMATE_CYCLES: &str = "planet.climate.cycles";
/// The passes the upper atmosphere's loop ran over the settled climate
/// (#852); none when it was skipped.
pub(crate) const CLIMATE_UPPER_PASSES: &str = "planet.climate.upper.passes";
/// How the upper atmosphere's loop ended: `skipped`, `settled`, `capped`,
/// or failed by its reason: `failed-collapse`, `failed-light` or
/// `failed-rce` (#852, #925).
pub(crate) const CLIMATE_UPPER_END: &str = "planet.climate.upper.end";
/// The state the climate is found in: temperate, snowball, frozen or
/// runaway. Derived from the inputs and whether the climate is frozen
/// over and, on a bistable body, from the snowball chance and its draw.
pub(crate) const CLIMATE_STATE: &str = "planet.climate.state";
/// CO2 the temperate branch of a bistable body holds, with which it also
/// freezes.
pub(crate) const CLIMATE_FROZE_CO2: &str = "planet.climate.froze-co2";
/// Whether some CO2 the bistable body can hold thaws its frozen branch
/// (or leaves its icy start cycling, with no frozen balance: #731).
/// A flag, because a thaw out of reach has no finite CO2 to record.
pub(crate) const CLIMATE_THAWS: &str = "planet.climate.thaws";
/// The least CO2 known to thaw the frozen branch, or at which its icy
/// start first cycles (#731); recorded only when [`CLIMATE_THAWS`] is
/// true.
pub(crate) const CLIMATE_THAW_CO2: &str = "planet.climate.thaw-co2";
/// The share of its history a bistable body spends frozen: from the
/// thaw (when it has one), the CO2 it froze with and the volcanism.
pub(crate) const CLIMATE_SNOWBALL_CHANCE: &str = "planet.climate.snowball-chance";
/// The snowball draw, uniform in (0, 1), from the `planet/snowball`
/// sub-seed; recorded only for a bistable body.
pub(crate) const CLIMATE_SNOWBALL_DRAW: &str = "planet.climate.snowball-draw";
/// Whether the water the climate kept boils: no wet balance exists under
/// its light, its air and its heat, its thermostat holding it or not. A
/// flag.
pub(crate) const CLIMATE_BOILS: &str = "planet.climate.boils";
/// Whether a runaway's steam hides its surface: a runaway whose steam is
/// supercritical at its base (`science::steam::hides_surface`).
pub(crate) const CLIMATE_HIDES_SURFACE: &str = "planet.climate.hides-surface";
/// Weight of N2 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_N2: &str = "planet.climate.air.n2";
/// Weight of CO2 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_CO2: &str = "planet.climate.air.co2";
/// The CO2 the climate adds to the bare air's weight, negative when it
/// takes some away: the carbonate thermostat's build-up or draw-down, the
/// frozen branch's CO2, the frost. The weight of CO2 the climate leaves
/// derives from the bare air's and this change, their sum; the change
/// derives from the temperature, the outgassed and frozen CO2 and the
/// bare air's gases.
pub(crate) const CLIMATE_AIR_CO2_CHANGE: &str = "planet.climate.air.co2-change";
/// Weight of water vapour in the air the climate leaves: over a wet
/// surface, the saturation pressure at its temperature, which the column
/// takes as the vapour's weight (`science::radiation::gases::Weights`);
/// a runaway's, the steam the chain kept.
pub(crate) const CLIMATE_AIR_H2O: &str = "planet.climate.air.h2o";
/// Weight of CH4 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_CH4: &str = "planet.climate.air.ch4";
/// Weight of NH3 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_NH3: &str = "planet.climate.air.nh3";
/// Weight of SO2 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_SO2: &str = "planet.climate.air.so2";
/// Weight of O2 in the air the climate leaves.
pub(crate) const CLIMATE_AIR_O2: &str = "planet.climate.air.o2";
/// Weight of Ar in the air the climate leaves: at most the weight whose
/// partial pressure is its frost's or liquid's pressure at the surface
/// temperature.
pub(crate) const CLIMATE_AIR_AR: &str = "planet.climate.air.ar";
/// Surface pressure of the air the climate leaves: the sum of its
/// weights.
pub(crate) const CLIMATE_AIR_PRESSURE: &str = "planet.climate.air.pressure";
/// N2 on the ground at the surface temperature (liquid or frost);
/// recorded when positive.
pub(crate) const CLIMATE_CONDENSATE_N2: &str = "planet.climate.condensate.n2";
/// CH4 on the ground at the surface temperature (a sea or a frost);
/// recorded when positive.
pub(crate) const CLIMATE_CONDENSATE_CH4: &str = "planet.climate.condensate.ch4";
/// Ar on the ground at the surface temperature (a frost, or a liquid
/// above its triple point, 83.806 K, when the air holds more argon than
/// the liquid's vapour pressure); recorded when positive. Not a surface
/// liquid, and left out of the ground's frost.
pub(crate) const CLIMATE_CONDENSATE_AR: &str = "planet.climate.condensate.ar";
/// What fills the oceans, from the phase diagrams: recorded when there is
/// a liquid.
pub(crate) const SURFACE_LIQUID: &str = "planet.surface.liquid";
/// Whether the settled climate is frozen over: no liquid water, the
/// surface under the melting point of the stable ice at its pressure
/// (the test of the `Frozen` and `Snowball` states, and of a frozen
/// sea's ocean share).
pub(crate) const CLIMATE_FROZEN_OVER: &str = "planet.climate.frozen-over";
/// The share of the surface under water: the sea term of the cover
/// law, recorded when the liquid is water; an imposed 0 for the other
/// liquids (no sea level reads them yet).
pub(crate) const SURFACE_OCEAN_SHARE: &str = "planet.surface.ocean-share";
/// The diffusion coefficient `D` of the zonal climate, W m-2 K-1
/// (`science::energy_balance::diffusion`), from the global mean surface
/// temperature (where the air's heat capacity is read, #828), the air's
/// pressure, the rotation period and the zonal climate's air. Recorded
/// for a planet with a zonal climate.
pub(crate) const ZONAL_DIFFUSION: &str = "planet.surface.zonal.diffusion";
/// The slope `B` of the outgoing longwave at the surface temperature, W
/// m-2 K-1, from the temperature, the air, the emissivity and the water.
pub(crate) const ZONAL_LONGWAVE_SLOPE: &str = "planet.surface.zonal.longwave-slope";
/// Mean light at the top of the air of a hazy body, before any albedo,
/// with what its haze intercepts beyond the solid disc: from the stars'
/// fluxes, the air's gases, the radius and the gravity. Recorded when the
/// haze adds some.
pub(crate) const ZONAL_INSOLATION: &str = "planet.surface.zonal.insolation";
/// The profile's ice line, as caps, a belt, none or global: where the
/// annual-mean profile under the ice sheets crosses the ice-line
/// temperature, from the surface temperature, `D`, `B`, the obliquity,
/// the stars' fluxes and the sheets' edge.
pub(crate) const ZONAL_ICE_EDGE: &str = "planet.surface.zonal.ice-edge";
/// The edge of the ice sheets the albedo of the zonal climate used: the
/// extent of the annual balance as far as the water reaches, at the
/// coldest end (#1018), from the surface temperature, `D`, `B`, the
/// obliquity, the stars' fluxes, the water and the radius.
pub(crate) const ZONAL_ICE_SHEET_EDGE: &str = "planet.surface.zonal.ice-sheet-edge";
/// The ice sheets' share of the surface, from their edge.
pub(crate) const ZONAL_ICE_SHARE: &str = "planet.surface.zonal.ice-share";
/// The land and sea temperature by band and season step: one solve per
/// published planet, from the surface temperature, `D`, `B`, the ice edge,
/// the ocean share, the rotation period, the obliquity, the orbit's
/// period, eccentricity and perihelion longitude, and the stars' fluxes.
pub(crate) const ZONAL_PROFILE: &str = "planet.surface.zonal.profile";
/// The zonal water cycle (`timeline::ZonalWater`): the evaporation and
/// P - E by band and month and the Hadley edge, from the seasonal
/// profile, the surface pressure, the ocean share, the surface light, the
/// Hadley edge, the flux equator (which shapes P - E through the Hadley
/// weight), the efficiency, the available energy, the bounded and limited
/// counts, and the cap and clamp nodes. Recorded for a planet whose surface has air over a water sea
/// where some band can evaporate.
pub(crate) const ZONAL_WATER: &str = "planet.surface.zonal.water";
/// The poleward edge of the Hadley cell, degrees
/// (`science::energy_balance::moisture::hadley_edge`), from the surface
/// pressure, the obliquity, the rotation period and the orbit's period,
/// one clamped node for each input the fit's range clamped, and the
/// capped node when the pole capped it.
pub(crate) const ZONAL_WATER_HADLEY_EDGE: &str = "planet.surface.zonal.water.hadley-edge";
/// An input of the Hadley edge the fit's tested range clamped: its value
/// is the input's name (`pressure`, `obliquity`, `rotation` or `year`).
pub(crate) const ZONAL_WATER_HADLEY_EDGE_CLAMPED: &str =
    "planet.surface.zonal.water.hadley-edge.clamped";
/// Whether the pole capped the Hadley edge (`true`, recorded only when the
/// fit passes 90°), from the surface pressure, the obliquity, the
/// rotation period and the orbit's period.
pub(crate) const ZONAL_WATER_HADLEY_EDGE_CAPPED: &str =
    "planet.surface.zonal.water.hadley-edge.capped";
/// The annual mean latitude of the energy-flux equator, degrees (the 12
/// monthly `x0` are the cycle's own, the trace carries one number), from
/// the seasonal profile.
pub(crate) const ZONAL_WATER_FLUX_EQUATOR: &str = "planet.surface.zonal.water.flux-equator";
/// The share of the light that reaches the surface (`1 - bond albedo -
/// absorbed by the air`, flux-weighted over the stars), from the
/// shortwave re-run at the settled surface temperature, air and ice (not
/// the published bond albedo, the fixed point's): from the surface
/// temperature, the surface pressure, the ice edge, the dry gases'
/// weights and the stars' fluxes.
pub(crate) const ZONAL_WATER_SURFACE_LIGHT: &str = "planet.surface.zonal.water.surface-light";
/// The evaporation efficiency `eta`, the mean over the bands and months
/// weighted by the sunlight they absorb, from the seasonal profile and
/// the surface pressure and the dry gases' weights (their `c_p` and molar
/// mass).
pub(crate) const ZONAL_WATER_EFFICIENCY: &str = "planet.surface.zonal.water.efficiency";
/// The energy available for evaporation, W m-2, the global annual mean
/// of `AVAILABLE_SHARE` times the absorbed sunlight less the divergence
/// of the ocean's heat transport, bounded at 0, from the seasonal
/// profile, the Hadley edge, the ocean share, the ice edge, the surface
/// pressure, the dry gases' weights and the bound.
pub(crate) const ZONAL_WATER_AVAILABLE: &str = "planet.surface.zonal.water.available";
/// The number of band-steps that evaporate where the ocean's divergence
/// passed the available share of the sunlight and `A` was bounded at 0
/// (a band past boiling, where nothing evaporates, is not counted), from the
/// seasonal profile, the Hadley edge, the ocean share, the ice edge, the
/// surface pressure and the dry gases' weights. Recorded on every water
/// cycle.
pub(crate) const ZONAL_WATER_BOUNDED: &str = "planet.surface.zonal.water.bounded";
/// The number of band-steps where the bulk formula (`evaporation_limit`)
/// bounded `E` below the Penman share, from the seasonal profile, the
/// surface pressure, the dry gases' weights, the efficiency and the
/// available energy. Recorded on every water cycle.
pub(crate) const ZONAL_WATER_LIMITED: &str = "planet.surface.zonal.water.limited";
/// Whether the evaporation cap scaled E (the global annual latent heat
/// past the surface's light), from the surface light, the efficiency, the
/// available energy and the `limited` count. Recorded on every water cycle.
pub(crate) const ZONAL_WATER_CAPPED: &str = "planet.surface.zonal.water.capped";
/// The number of band-steps where P would be negative and E was raised to
/// P = 0, from the seasonal profile, the surface pressure, the Hadley
/// edge, the flux equator, the efficiency, the available energy, the
/// `limited` count and the cap. Recorded on every water cycle.
pub(crate) const ZONAL_WATER_CLAMPED: &str = "planet.surface.zonal.water.clamped";

/// The gases of the air the climate leaves, each with the code of its
/// weight, in the contract's order.
pub(crate) const CLIMATE_AIR_GASES: [(timeline::Gas, &str); 8] = [
    (timeline::Gas::N2, CLIMATE_AIR_N2),
    (timeline::Gas::Co2, CLIMATE_AIR_CO2),
    (timeline::Gas::H2o, CLIMATE_AIR_H2O),
    (timeline::Gas::Ch4, CLIMATE_AIR_CH4),
    (timeline::Gas::Nh3, CLIMATE_AIR_NH3),
    (timeline::Gas::So2, CLIMATE_AIR_SO2),
    (timeline::Gas::O2, CLIMATE_AIR_O2),
    (timeline::Gas::Ar, CLIMATE_AIR_AR),
];
