//! The state of a planet at a date.

use crate::macros::{contract_enum, traced_fields};
use crate::{
    BodyPath, ContractError, InteriorProfile, NodeValue, NodeValueOf, StellarSources, Traced,
};
use science::units::{
    AstronomicalUnit, Bar, Day, Degree, EarthMass, EarthRadius, Fraction, Gyr, Kelvin, Kilogram,
    KilogramPerCubicMetre, KilogramPerSquareMetreSecond, Metre, MetrePerSecondSquared, MoonCrater,
    MoonFlux, Radian, Tesla, Watt, WattPerSquareMetre,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The orbit around the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Orbit {
    /// The body orbited: the star for a planet, its planet for a moon,
    /// checked by `Timeline::validate`. Not traced: the designation
    /// fixes it.
    pub host: BodyPath,
    pub semi_major_axis: Traced<AstronomicalUnit>,
    /// Below 1, checked by `validate`.
    pub eccentricity: Traced<Fraction>,
    pub period: Traced<Day>,
    pub perihelion_longitude: Traced<Degree>,
    /// Measured against the plane of the host's orbit: the system's
    /// invariable plane for the star, the planet's orbit for a moon.
    pub inclination: Traced<Degree>,
}

traced_fields!(Orbit {
    semi_major_axis,
    eccentricity,
    period,
    perihelion_longitude,
    inclination
});

impl Orbit {
    /// An eccentricity of 1 or more is not a bound orbit.
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.eccentricity.value().get() >= 1.0 {
            return Err(ContractError::EccentricityNotBelowOne);
        }
        Ok(())
    }
}

/// The rotation of the planet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spin {
    pub rotation_period: Traced<Day>,
    pub obliquity: Traced<Degree>,
    /// What the host's tides left of the spin; its period is
    /// [`SpinState::period`]'s when it has one, checked by `validate`.
    pub state: Traced<SpinState>,
}

traced_fields!(Spin {
    rotation_period,
    obliquity,
    state
});

impl Spin {
    /// A held state has the rotation period [`SpinState::period`] gives
    /// on `orbit`, exactly; a resonance with a zero term is refused. A
    /// `Free` or a `Corotating` spin (its moon's orbital period) keeps any
    /// period above zero.
    pub fn validate(&self, orbit: &Orbit) -> Result<(), ContractError> {
        let state = *self.state.value();
        match state.period(*orbit.period.value()) {
            Some(period) if period == *self.rotation_period.value() => Ok(()),
            None if matches!(state, SpinState::Free | SpinState::Corotating { .. })
                && self.rotation_period.value().0 > 0.0 =>
            {
                Ok(())
            }
            _ => Err(ContractError::SpinStateMismatch),
        }
    }
}

/// The rotation state the host's tides left (#604).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum SpinState {
    /// Not held by the host's tides: still spinning down, never despun, a
    /// fluid body at its pseudo-synchronous rate, or an asked planet with
    /// its measured day, Venus's slower than its orbit (#1535).
    Free,
    /// One turn per orbit, the point at `substellar_longitude` facing
    /// the host on average.
    Synchronous { substellar_longitude: Degree },
    /// `spin` turns every `orbit` orbits (3:2, 2:1).
    Resonant { spin: u32, orbit: u32 },
    /// Locked to its own moon, not to its host (Pluto-Charon): the
    /// planet turns once per orbit of moon number `moon` (from 1, as
    /// `BodyPath::Moon`'s `index`). `Spin::rotation_period` is
    /// authoritative and equals that moon's orbital period; consumers
    /// treat the state as `Free`.
    Corotating { moon: u32 },
}

impl SpinState {
    /// The rotation period the state holds on an orbit of period
    /// `orbit_period`: the orbit's for `Synchronous`, `orbit / spin` of
    /// it for `Resonant`; `None` for `Free` and `Corotating` (the moon's
    /// period is the spin's own), and for a resonance with a zero term.
    pub fn period(self, orbit_period: Day) -> Option<Day> {
        match self {
            SpinState::Free | SpinState::Corotating { .. } => None,
            SpinState::Synchronous { .. } => Some(orbit_period),
            SpinState::Resonant { spin, orbit } if spin > 0 && orbit > 0 => {
                Some(Day(orbit_period.0 * f64::from(orbit) / f64::from(spin)))
            }
            SpinState::Resonant { .. } => None,
        }
    }
}

impl NodeValueOf for SpinState {
    /// The kind of state: `free`, `synchronous`, `resonant` or `corotating`.
    fn node_value(&self) -> NodeValue {
        let code = match self {
            SpinState::Free => "free",
            SpinState::Synchronous { .. } => "synchronous",
            SpinState::Resonant { .. } => "resonant",
            SpinState::Corotating { .. } => "corotating",
        };
        NodeValue::Code(crate::Code::of(code))
    }
}

/// Mass, size and what follows from them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bulk {
    pub mass: Traced<EarthMass>,
    pub radius: Traced<EarthRadius>,
    pub surface_gravity: Traced<MetrePerSecondSquared>,
    pub mean_density: Traced<KilogramPerCubicMetre>,
}

traced_fields!(Bulk {
    mass,
    radius,
    surface_gravity,
    mean_density
});

/// The bulk composition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Composition {
    pub core_mass_fraction: Traced<Fraction>,
    pub water_fraction: Traced<Fraction>,
}

traced_fields!(Composition {
    core_mass_fraction,
    water_fraction
});

contract_enum! {
    /// The kind of a planet: its own class, also read by the system draw.
    PlanetClass {
        Rocky => "rocky",
        SuperEarth => "super-earth",
        IceWorld => "ice-world",
        MiniNeptune => "mini-neptune",
        IceGiant => "ice-giant",
        GasGiant => "gas-giant",
        HotJupiter => "hot-jupiter",
        HotNeptune => "hot-neptune",
        LavaWorld => "lava-world",
        VolcanicWorld => "volcanic-world",
        RunawayGreenhouse => "runaway-greenhouse",
        HydrocarbonWorld => "hydrocarbon-world",
        OceanWorld => "ocean-world",
        SteamWorld => "steam-world",
    }
}

/// The internal heat sources.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heat {
    pub radiogenic: Traced<Watt>,
    pub tidal: Traced<Watt>,
    pub secular: Traced<Watt>,
}

traced_fields!(Heat {
    radiogenic,
    tidal,
    secular
});

impl Heat {
    /// The internal power, the sum of the three sources, in
    /// that order (the bytes of every reader depend on it).
    pub fn total(&self) -> Watt {
        Watt(self.radiogenic.value().0 + self.tidal.value().0 + self.secular.value().0)
    }
}

/// The water of the planet and what happened to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Water {
    pub inventory: Traced<Kilogram>,
    /// Runaway by insolation.
    pub runaway: Traced<bool>,
    /// Boiled away by the climate.
    pub boiled: Traced<bool>,
    /// The share of the surface under one connected sea, liquid or frozen;
    /// `None` until the climate is published and for a surface whose
    /// water is not a sea (no liquid water, no frozen sea). When the
    /// liquid is water it is [`SurfaceLiquid::ocean_share`]'s node.
    pub ocean_share: Option<Traced<Fraction>>,
    /// Whether liquid water can stand at the surface: the surface
    /// pressure is at or above water's triple point, so the boiling
    /// point exists (`planet.water.can-be-liquid`). `None` until the
    /// climate is published.
    pub can_be_liquid: Option<Traced<bool>>,
}

traced_fields!(Water {
    inventory,
    runaway,
    boiled,
    ocean_share,
    can_be_liquid
});

contract_enum! {
    /// How a terrain unit was last renewed.
    Renewal {
        Formation => "formation",
        Plates => "plates",
        Episodic => "episodic",
        HeatPipe => "heat-pipe",
        IceLid => "ice-lid",
        LiquidCycle => "liquid-cycle",
        VolatileIce => "volatile-ice",
        TidalEpisode => "tidal-episode",
    }
}

/// A share of the surface of one age.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerrainUnit {
    pub age: Traced<Gyr>,
    pub share: Traced<Fraction>,
    pub renewal: Traced<Renewal>,
}

traced_fields!(TerrainUnit {
    age,
    share,
    renewal
});

/// The ages of the surface.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Terrain {
    pub units: Vec<TerrainUnit>,
}

traced_fields!(Terrain { units });

/// A surface's impacts against the Moon's, the reference of the lunar
/// crater chronology (`science::impacts`), at the keyframe's date. The
/// impactors are the Solar System's until the system draws its belts
/// (T8); a moon's, a giant's moon's among them, wait for the moons (T2,
/// #604).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Impacts {
    /// Impactors striking the surface per unit area and time.
    pub flux: Traced<MoonFlux>,
    /// Diameter of the crater the same impactor digs on it.
    pub crater_scale: Traced<MoonCrater>,
}

traced_fields!(Impacts { flux, crater_scale });

contract_enum! {
    /// How the lithosphere renews itself.
    TectonicRegime {
        Plates => "plates",
        Stagnant => "stagnant",
        Episodic => "episodic",
        HeatPipe => "heat-pipe",
    }
}

contract_enum! {
    /// The state of the core.
    CoreState {
        None => "none",
        Liquid => "liquid",
        Frozen => "frozen",
    }
}

/// The core and its magnetic field.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Core {
    pub state: Traced<CoreState>,
    pub field: Traced<Tesla>,
}

traced_fields!(Core { state, field });

contract_enum! {
    /// A gas of an atmosphere. Argon (`Ar`) is the radiogenic argon-40
    /// the rock outgasses (study 29, #694).
    Gas {
        N2 => "n2",
        Co2 => "co2",
        H2o => "h2o",
        Ch4 => "ch4",
        Nh3 => "nh3",
        So2 => "so2",
        O2 => "o2",
        Ar => "ar",
    }
}

/// The atmosphere at the surface.
///
/// Its gases are weights, not partial pressures: `partial[gas]` is the
/// gas's mass times the surface gravity over the planet's area,
/// `m_i g / (4 π R²)`, in bar. Weights add: their sum is
/// `surface_pressure`. A gas's partial pressure, its share by volume of
/// that pressure, `p_i = (w_i / M_i) / Σ_j (w_j / M_j) × Σ_j w_j` over the
/// dry gases (water vapour added on top), depends on the whole air; a
/// reader that needs it converts the whole air
/// (`science::radiation::gases::Weights::partial_pressures`, issue #749).
/// The water vapour's weight is taken as its pressure at the surface, the
/// column's convention: over a wet surface, the saturation pressure at its
/// temperature; for a runaway, the steam its air keeps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Atmosphere {
    /// The surface pressure, bar: the sum of the gases' weights.
    pub surface_pressure: Traced<Bar>,
    /// Each gas's weight, bar (see [`Atmosphere`]); the name is the
    /// contract's, kept since the format reads it.
    pub partial: BTreeMap<Gas, Traced<Bar>>,
}

traced_fields!(Atmosphere {
    surface_pressure,
    partial
});

contract_enum! {
    /// The global state of the climate: temperate (the warm branch, or
    /// a body with no water to freeze), a snowball (frozen over until
    /// volcanic CO₂ thaws it), frozen for good (a body with water,
    /// frozen over, which no CO₂ it can hold thaws) or a runaway
    /// greenhouse.
    ClimateState {
        Temperate => "temperate",
        Snowball => "snowball",
        Frozen => "frozen",
        Runaway => "runaway",
    }
}

/// The global climate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlobalClimate {
    pub surface_temperature: Traced<Kelvin>,
    pub equilibrium: Traced<Kelvin>,
    pub bond_albedo: Traced<Fraction>,
    pub state: Traced<ClimateState>,
}

traced_fields!(GlobalClimate {
    surface_temperature,
    equilibrium,
    bond_albedo,
    state
});

contract_enum! {
    /// What fills the oceans.
    LiquidKind {
        Water => "water",
        Hydrocarbons => "hydrocarbons",
        Nitrogen => "nitrogen",
        Lava => "lava",
    }
}

/// The liquid at the surface.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceLiquid {
    pub kind: Traced<LiquidKind>,
    /// When the liquid is water, the same node as `Water::inventory`
    /// (one code path, never computed twice). For hydrocarbons and
    /// nitrogen, the mass of condensate on the ground; for lava, an
    /// imposed 0: no sea.
    pub inventory: Traced<Kilogram>,
    /// The share of the surface under one connected sea, as Earth's 0.71
    /// is (#773), solved for water only. For another liquid the imposed 0
    /// means "not solved here", never "no sea": the reader lays the sea
    /// from `kind` and `inventory`.
    pub ocean_share: Traced<Fraction>,
}

traced_fields!(SurfaceLiquid {
    kind,
    inventory,
    ocean_share
});

/// What a planet with a solid surface has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Surface {
    pub regime: Traced<TectonicRegime>,
    pub core: Core,
    pub water: Water,
    pub atmosphere: Option<Atmosphere>,
    pub climate: GlobalClimate,
    pub liquid: Option<SurfaceLiquid>,
    pub terrain: Terrain,
    pub impacts: Impacts,
    pub life: Traced<Biosphere>,
    /// The zonal and seasonal climate; `None` for a tidally locked
    /// rotator (its day side is not a zonal band, #604) and where the
    /// seasonal balance leaves its domain, a band at or below 0 K
    /// (#1145).
    pub zonal: Option<ZonalClimate>,
    /// The ice shell of a frozen water body (`planet.surface.ice-shell`);
    /// `None` where the surface is not frozen water, or where the water
    /// layer's base is no warmer than the surface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ice_shell: Option<Traced<IceShell>>,
}

/// The ice shell over a frozen body's ocean.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IceShell {
    /// Mean thickness of the shell.
    pub thickness: Metre,
    /// Thickness of the shell at the poles.
    pub polar_thickness: Metre,
    /// Thickness of the conductive stagnant lid.
    pub lid: Metre,
    /// Thickness of the liquid ocean under the shell; 0 when frozen through.
    pub ocean: Metre,
    /// Whether the shell convects.
    pub convecting: bool,
    /// Melting temperature at the shell's base.
    pub base_temperature: Kelvin,
    /// Angular radius, round each pole, of the cap where the shell
    /// cracks through to the ocean and vents (geysers); `None` when the
    /// body does not vent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vent_cap: Option<Degree>,
}

impl NodeValueOf for IceShell {
    /// The mean thickness.
    fn node_value(&self) -> NodeValue {
        self.thickness.node_value()
    }
}

traced_fields!(Surface {
    regime,
    core,
    water,
    atmosphere,
    climate,
    liquid,
    terrain,
    impacts,
    life,
    zonal,
    ice_shell
});

/// Definition: the bands of a [`SeasonalProfile`], 36 equal in
/// `x = sin φ` (18 per hemisphere), from south to north. The system
/// engine's `science::energy_balance::seasonal::ZONAL_BANDS` is the same
/// number, checked by a test of `system`.
pub const ZONAL_BANDS: usize = 36;

/// Definition: the season steps of a [`SeasonalProfile`], the calendar's
/// twelve months, the first starting at the northern spring equinox
/// (`science::energy_balance::seasonal::SEASON_STEPS`, checked likewise).
pub const SEASON_STEPS: usize = 12;

/// Definition: the rounding margin of a [`ZonalWater`]'s rain, relative to
/// the band's evaporation: `E + (P − E)` may fall below 0 by this share of
/// `E` (the engine's clamp raises `E` to `−(P − E)`, whose sum rounds to a
/// few ulps) before it is `contract.negative-precipitation`.
pub const PRECIPITATION_MARGIN: f64 = 1e-12;

/// Where the ice of a planet sits, as the edge `x = sin φ` of its extent.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum IceEdge {
    /// No ice.
    None,
    /// Polar caps poleward of `x`.
    Cap { x: f64 },
    /// An equatorial belt equatorward of `x`.
    Belt { x: f64 },
    /// Ice everywhere.
    Global,
}

impl NodeValueOf for IceEdge {
    /// The kind of edge: `none`, `cap`, `belt` or `global`.
    fn node_value(&self) -> NodeValue {
        let code = match self {
            IceEdge::None => "none",
            IceEdge::Cap { .. } => "cap",
            IceEdge::Belt { .. } => "belt",
            IceEdge::Global => "global",
        };
        NodeValue::Code(crate::Code::of(code))
    }
}

/// The surface temperature by band and season step, for land and for sea:
/// [`ZONAL_BANDS`] rows from south to north, [`SEASON_STEPS`] columns from
/// the northern spring equinox, each the band's mean over `x` and the
/// step's mean over time. Both hold one row per band, checked on
/// construction and on deserialisation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawProfile")]
pub struct SeasonalProfile {
    land: Vec<[Kelvin; SEASON_STEPS]>,
    sea: Vec<[Kelvin; SEASON_STEPS]>,
}

/// What a [`SeasonalProfile`] deserialises from, before its check.
#[derive(Deserialize)]
struct RawProfile {
    land: Vec<[Kelvin; SEASON_STEPS]>,
    sea: Vec<[Kelvin; SEASON_STEPS]>,
}

impl TryFrom<RawProfile> for SeasonalProfile {
    type Error = ContractError;

    fn try_from(raw: RawProfile) -> Result<Self, Self::Error> {
        SeasonalProfile::new(raw.land, raw.sea)
    }
}

impl SeasonalProfile {
    /// The profile of `land` and `sea`.
    ///
    /// # Errors
    ///
    /// `ProfileBands` when either has not [`ZONAL_BANDS`] rows,
    /// `NotFinite` for a NaN or an infinite temperature, under the
    /// profile's path in the planet state, `surface.zonal.profile` (as
    /// the interior's samples are checked under `interior.samples`), and
    /// `ProfileNotAboveZero` for a temperature at or below 0 K, land's
    /// first (the engine publishes none, #1145; a cached file may).
    pub fn new(
        land: Vec<[Kelvin; SEASON_STEPS]>,
        sea: Vec<[Kelvin; SEASON_STEPS]>,
    ) -> Result<Self, ContractError> {
        if land.len() != ZONAL_BANDS || sea.len() != ZONAL_BANDS {
            return Err(ContractError::ProfileBands {
                land: land.len(),
                sea: sea.len(),
            });
        }
        if land.iter().chain(&sea).flatten().any(|t| !t.0.is_finite()) {
            return Err(ContractError::NotFinite {
                code: "surface.zonal.profile".to_owned(),
            });
        }
        for rows in [&land, &sea] {
            for (band, row) in rows.iter().enumerate() {
                if let Some(step) = row.iter().position(|t| t.0 <= 0.0) {
                    return Err(ContractError::ProfileNotAboveZero { band, step });
                }
            }
        }
        Ok(Self { land, sea })
    }

    /// The land's temperature in `band` (0 the southernmost) at `step`
    /// (0 the first month from the northern spring equinox).
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn land(&self, band: usize, step: usize) -> Kelvin {
        self.land[band][step]
    }

    /// The sea's temperature in `band` at `step`.
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn sea(&self, band: usize, step: usize) -> Kelvin {
        self.sea[band][step]
    }
}

impl NodeValueOf for SeasonalProfile {
    /// The band count.
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            value: self.land.len() as f64,
            unit: Cow::Borrowed("1"),
        }
    }
}

/// The zonal climate of a planet with a surface, each value with its
/// cause: the ice its albedo used, and the seasonal temperature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZonalClimate {
    /// The profile's ice line (`planet.surface.zonal.ice-edge`): where
    /// the annual-mean profile, solved under the ice sheets, crosses the
    /// ice-line temperature, the edge
    /// of the sea ice; none on a body that lays no ice (dry, or in a
    /// runaway).
    pub ice_edge: Traced<IceEdge>,
    /// The edge of its ice sheets (`planet.surface.zonal.ice-sheet-edge`):
    /// the ice the albedo used, as far as the water reaches, at the
    /// coldest end of the profile; the ice line when the water reaches
    /// that far (#1018).
    pub ice_sheet_edge: Traced<IceEdge>,
    /// The sheets' area share (`planet.surface.zonal.ice-share`); 0 on a
    /// body that lays no ice.
    pub ice_share: Traced<Fraction>,
    /// Temperature per band and season step
    /// (`planet.surface.zonal.profile`). The diffusion and the longwave
    /// slope it was solved with are among its causes
    /// (`planet.surface.zonal.diffusion`,
    /// `planet.surface.zonal.longwave-slope`), with the light a hazy
    /// disc takes (`planet.surface.zonal.insolation`, #1402).
    pub profile: Traced<SeasonalProfile>,
    /// The water cycle (`planet.surface.zonal.water`); `None` where it
    /// does not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<Traced<ZonalWater>>,
}

traced_fields!(ZonalClimate {
    ice_edge,
    ice_sheet_edge,
    ice_share,
    profile,
    water
});

/// The evaporation and the net water flux (P − E) by band and season
/// step, in kg m⁻² s⁻¹, with the Hadley cell's poleward edge:
/// [`ZONAL_BANDS`] rows from south to north, [`SEASON_STEPS`] columns as
/// in [`SeasonalProfile`]. Precipitation is formed here, from the two,
/// and nowhere else. Checked on construction and on deserialisation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawWater")]
pub struct ZonalWater {
    evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    available: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    hadley_edge: Radian,
}

/// What a [`ZonalWater`] deserialises from, before its check.
#[derive(Deserialize)]
struct RawWater {
    evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    available: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    hadley_edge: Radian,
}

impl TryFrom<RawWater> for ZonalWater {
    type Error = ContractError;

    fn try_from(raw: RawWater) -> Result<Self, Self::Error> {
        ZonalWater::new(raw.evaporation, raw.net, raw.available, raw.hadley_edge)
    }
}

impl ZonalWater {
    /// The water cycle of `evaporation` and `net` (P − E).
    ///
    /// # Errors
    ///
    /// `WaterBands` when any of the three has not [`ZONAL_BANDS`] rows,
    /// `NotFinite` (`surface.zonal.water`) for a NaN or an infinity,
    /// `NegativeAvailable` when `available` is below zero, and
    /// `NegativePrecipitation` when `E + net` is below zero by more than
    /// a rounding margin (1e-12 of `E`).
    pub fn new(
        evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
        net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
        available: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
        hadley_edge: Radian,
    ) -> Result<Self, ContractError> {
        if evaporation.len() != ZONAL_BANDS
            || net.len() != ZONAL_BANDS
            || available.len() != ZONAL_BANDS
        {
            return Err(ContractError::WaterBands {
                evaporation: evaporation.len(),
                net: net.len(),
                available: available.len(),
            });
        }
        if evaporation
            .iter()
            .chain(&net)
            .flatten()
            .any(|f| !f.0.is_finite())
            || available.iter().flatten().any(|a| !a.0.is_finite())
            || !hadley_edge.0.is_finite()
        {
            return Err(ContractError::NotFinite {
                code: "surface.zonal.water".to_owned(),
            });
        }
        for (band, (e_row, n_row)) in evaporation.iter().zip(&net).enumerate() {
            for (step, (e, n)) in e_row.iter().zip(n_row).enumerate() {
                if e.0 + n.0 < -PRECIPITATION_MARGIN * e.0 {
                    return Err(ContractError::NegativePrecipitation { band, step });
                }
            }
        }
        for (band, row) in available.iter().enumerate() {
            if let Some(step) = row.iter().position(|a| a.0 < 0.0) {
                return Err(ContractError::NegativeAvailable { band, step });
            }
        }
        Ok(Self {
            evaporation,
            net,
            available,
            hadley_edge,
        })
    }

    /// The evaporation E in `band` (0 the southernmost) at `step`.
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn evaporation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond {
        self.evaporation[band][step]
    }

    /// P − E in `band` at `step`.
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn net(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond {
        self.net[band][step]
    }

    /// The available energy A of `band`'s surface-energy budget at `step`,
    /// before the global evaporation cap (Siler, Roe, Armour & Feldl 2018,
    /// Eq. 10; study 44): it bounds the potential evaporation, which is
    /// `min(η A / L, evaporation_limit)`. It is
    /// a calibrated share, the system engine's, of the band's sunlight
    /// absorbed at the top of the atmosphere, standing for R_s − G + κ
    /// (study 44 § 1), less the divergence of the ocean's heat transport
    /// inside the Hadley cell, then bounded at 0 (study 53). In W m⁻²,
    /// never below 0.
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn available(&self, band: usize, step: usize) -> WattPerSquareMetre {
        self.available[band][step]
    }

    /// P = E + (P − E), the only place P is formed; never below 0.
    ///
    /// # Panics
    ///
    /// When `band` or `step` is out of range.
    pub fn precipitation(&self, band: usize, step: usize) -> KilogramPerSquareMetreSecond {
        KilogramPerSquareMetreSecond(
            (self.evaporation[band][step].0 + self.net[band][step].0).max(0.0),
        )
    }

    /// The poleward edge of the Hadley cell.
    pub fn hadley_edge(&self) -> Radian {
        self.hadley_edge
    }
}

impl NodeValueOf for ZonalWater {
    /// The band count.
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            value: self.evaporation.len() as f64,
            unit: Cow::Borrowed("1"),
        }
    }
}

contract_enum! {
    /// The air life has made: none, the air it found, CH4 gone, modern O2.
    Biosphere {
        Lifeless => "lifeless",
        Anoxic => "anoxic",
        Oxidising => "oxidising",
        Modern => "modern",
    }
}

contract_enum! {
    /// The measured winds an ice giant, a hot Neptune or a mini-Neptune
    /// blows without its star, scaled by its rotation: Uranus's or Neptune's
    /// (#1605). No law gives them (Wiki study 117).
    WindProfile {
        Uranus => "uranus",
        Neptune => "neptune",
    }
}

contract_enum! {
    /// The gas giant whose storms a gas giant has (#1606). No law says which
    /// giant has a great spot or a hexagon (Wiki study 121).
    StormProfile {
        Jupiter => "jupiter",
        Saturn => "saturn",
    }
}

contract_enum! {
    /// One half of a body, by the pole it holds.
    Hemisphere {
        North => "north",
        South => "south",
    }
}

/// What the storms of a gas giant follow from, the same at every date. A
/// planet whose star's jet makes most of its wind shows none of them, which
/// its reader decides from its winds (`science::giant_winds`): the class does
/// not say it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Storms {
    pub profile: Traced<StormProfile>,
    /// The side of the great spot (Jupiter's: south) or of the hexagon and
    /// the Great White Spots (Saturn's: north).
    pub hemisphere: Traced<Hemisphere>,
    /// The age of the star when a great spot was born, or when a Great White
    /// Spot broke out: their cycles count from it, both ways.
    pub epoch: Traced<Gyr>,
}

traced_fields!(Storms {
    profile,
    hemisphere,
    epoch
});

contract_enum! {
    /// Whether the archetype's backward search, or its air solved
    /// backwards, reached one of its targets; the target is the node's
    /// code, the reasons its sources.
    TargetOutcome {
        Reached => "reached",
        Unreachable => "unreachable",
    }
}

/// A planet at a date.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanetState {
    pub sources: StellarSources,
    pub age: Traced<Gyr>,
    pub orbit: Orbit,
    /// The heliocentric year: the orbital period round the star, the
    /// planet's for a moon. A planet's is its `orbit.period`, checked
    /// by `validate`.
    pub year: Traced<Day>,
    pub spin: Spin,
    pub bulk: Bulk,
    pub composition: Composition,
    pub class: Traced<PlanetClass>,
    pub heat: Heat,
    pub interior: InteriorProfile,
    pub envelope_fraction: Traced<Fraction>,
    /// Whether the planet is a remnant core: formed a giant or an ice
    /// giant, it lost its whole envelope (`planet.remnant-core`). A history
    /// beside the class, which reads what the planet is now.
    pub remnant_core: Traced<bool>,
    /// The winds without its star of an enveloped planet that is no gas
    /// giant; `None` for a gas giant, whose winds follow from its depth, and
    /// for a body with a surface.
    pub wind_profile: Option<Traced<WindProfile>>,
    /// The storms of a gas giant or a hot Jupiter; `None` for every other
    /// planet.
    pub storms: Option<Storms>,
    /// None for a giant.
    pub surface: Option<Surface>,
    /// One outcome per archetype target, empty without an archetype, so
    /// a missed target that changes no value still reaches the keyframe.
    /// Part of the contract, not an engine detail: it is an output, whether
    /// the asked archetype was reached and why not, which the timeline
    /// carries to its readers with its causes (#1183).
    pub targets: Vec<Traced<TargetOutcome>>,
}

traced_fields!(PlanetState {
    sources,
    age,
    orbit,
    year,
    spin,
    bulk,
    composition,
    class,
    heat,
    interior,
    envelope_fraction,
    remnant_core,
    wind_profile,
    storms,
    surface,
    targets
});

impl PlanetState {
    /// The orbit is bound, the year of a body round the star is its
    /// orbital period, the spin agrees with its state and the interior
    /// is well formed.
    pub fn validate(&self) -> Result<(), ContractError> {
        self.orbit.validate()?;
        if self.orbit.host == BodyPath::Star && self.year.value() != self.orbit.period.value() {
            return Err(ContractError::YearMismatch);
        }
        self.spin.validate(&self.orbit)?;
        self.interior.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Code, Provenance, Trace, TracedFields};

    #[test]
    fn a_corotating_spin_validates_at_its_moons_period() {
        let mut trace = Trace::new();
        let orbit = crate::fixtures::earth_like_fixture(&mut trace, 1.0).orbit;
        let input = Provenance::Input;
        let state = SpinState::Corotating { moon: 1 };
        let mut spin = Spin {
            rotation_period: trace.leaf(Code::of("spin.p"), Day(6.4), input).unwrap(),
            obliquity: trace.leaf(Code::of("spin.o"), Degree(0.0), input).unwrap(),
            state: trace.leaf(Code::of("spin.s"), state, input).unwrap(),
        };
        assert_eq!(state.period(*orbit.period.value()), None);
        assert_eq!(spin.validate(&orbit), Ok(()));
        spin.rotation_period = trace.leaf(Code::of("spin.q"), Day(0.0), input).unwrap();
        assert_eq!(spin.validate(&orbit), Err(ContractError::SpinStateMismatch));
    }

    #[test]
    fn a_free_spin_turns_in_a_time_above_zero() {
        let mut trace = Trace::new();
        let state = crate::fixtures::earth_like_fixture(&mut trace, 1.0);
        let mut spin = state.spin;
        let input = Provenance::Input;
        spin.state = trace
            .leaf(Code::of("spin.s"), SpinState::Free, input)
            .unwrap();
        for (i, (period, valid)) in [(1.0, true), (0.0, false), (-1.0, false)]
            .into_iter()
            .enumerate()
        {
            let code = Code::new(format!("spin.free{i}")).unwrap();
            spin.rotation_period = trace.leaf(code, Day(period), input).unwrap();
            assert_eq!(spin.validate(&state.orbit).is_ok(), valid, "{period} days");
        }
    }

    #[test]
    fn orbit_and_spin_visit_every_traced_field() {
        let mut trace = Trace::new();
        let input = Provenance::Input;
        let mut orbit = Orbit {
            semi_major_axis: trace
                .leaf(Code::of("orbit.a"), AstronomicalUnit(1.0), input)
                .unwrap(),
            eccentricity: trace
                .leaf(Code::of("orbit.e"), Fraction::new(0.1).unwrap(), input)
                .unwrap(),
            period: trace.leaf(Code::of("orbit.p"), Day(365.0), input).unwrap(),
            perihelion_longitude: trace
                .leaf(Code::of("orbit.w"), Degree(10.0), input)
                .unwrap(),
            inclination: trace.leaf(Code::of("orbit.i"), Degree(0.0), input).unwrap(),
            host: BodyPath::Star,
        };
        let mut spin = Spin {
            rotation_period: trace.leaf(Code::of("spin.p"), Day(1.0), input).unwrap(),
            obliquity: trace.leaf(Code::of("spin.o"), Degree(23.0), input).unwrap(),
            state: trace
                .leaf(Code::of("spin.s"), SpinState::Free, input)
                .unwrap(),
        };
        let expected = [
            orbit.semi_major_axis.node(),
            orbit.eccentricity.node(),
            orbit.period.node(),
            orbit.perihelion_longitude.node(),
            orbit.inclination.node(),
            spin.rotation_period.node(),
            spin.obliquity.node(),
            spin.state.node(),
        ];
        let mut seen = Vec::new();
        orbit.for_each_node(&mut |id| seen.push(*id));
        spin.for_each_node(&mut |id| seen.push(*id));
        assert_eq!(seen, expected);
        let graph = trace.freeze(&mut vec![orbit]).unwrap();
        assert_eq!(graph.nodes.len(), 5);
    }

    #[test]
    fn a_held_spin_has_the_period_of_its_state() {
        let mut trace = Trace::new();
        let input = Provenance::Input;
        let orbit = Orbit {
            semi_major_axis: trace
                .leaf(Code::of("orbit.a"), AstronomicalUnit(0.4), input)
                .unwrap(),
            eccentricity: trace
                .leaf(Code::of("orbit.e"), Fraction::new(0.2).unwrap(), input)
                .unwrap(),
            period: trace.leaf(Code::of("orbit.p"), Day(88.0), input).unwrap(),
            perihelion_longitude: trace.leaf(Code::of("orbit.w"), Degree(0.0), input).unwrap(),
            inclination: trace.leaf(Code::of("orbit.i"), Degree(0.0), input).unwrap(),
            host: BodyPath::Star,
        };
        let spin = |trace: &mut Trace, period: f64, state: SpinState| Spin {
            rotation_period: trace.leaf(Code::of("spin.p"), Day(period), input).unwrap(),
            obliquity: trace.leaf(Code::of("spin.o"), Degree(0.0), input).unwrap(),
            state: trace.leaf(Code::of("spin.s"), state, input).unwrap(),
        };
        let synchronous = SpinState::Synchronous {
            substellar_longitude: Degree(0.0),
        };
        let three_two = SpinState::Resonant { spin: 3, orbit: 2 };
        let two_one = SpinState::Resonant { spin: 2, orbit: 1 };
        assert_eq!(three_two.period(Day(88.0)), Some(Day(88.0 * 2.0 / 3.0)));
        assert_eq!(two_one.period(Day(88.0)), Some(Day(44.0)));
        for (period, state, ok) in [
            (88.0, synchronous, true),
            (88.0 * 2.0 / 3.0, three_two, true),
            (44.0, two_one, true),
            (1.0, SpinState::Free, true),
            (88.0, SpinState::Free, true),
            (87.9, synchronous, false),
            (88.0, three_two, false),
            (88.0, SpinState::Resonant { spin: 0, orbit: 2 }, false),
            (88.0, SpinState::Resonant { spin: 3, orbit: 0 }, false),
        ] {
            let result = spin(&mut trace, period, state).validate(&orbit);
            let expected = if ok {
                Ok(())
            } else {
                Err(ContractError::SpinStateMismatch)
            };
            assert_eq!(result, expected, "{period} {state:?}");
        }
    }

    #[test]
    fn spin_states_serialise_in_kebab_case() {
        let json = serde_json::to_string(&SpinState::Synchronous {
            substellar_longitude: Degree(0.0),
        })
        .unwrap();
        assert_eq!(json, r#"{"synchronous":{"substellar_longitude":0.0}}"#);
        let resonant = SpinState::Resonant { spin: 3, orbit: 2 };
        let json = serde_json::to_string(&resonant).unwrap();
        assert_eq!(serde_json::from_str::<SpinState>(&json).unwrap(), resonant);
        assert_eq!(
            serde_json::to_string(&SpinState::Free).unwrap(),
            r#""free""#
        );
    }

    #[test]
    fn biosphere_keys_are_kebab_case() {
        for (stage, key) in [
            (Biosphere::Lifeless, "lifeless"),
            (Biosphere::Anoxic, "anoxic"),
            (Biosphere::Oxidising, "oxidising"),
            (Biosphere::Modern, "modern"),
        ] {
            let json = serde_json::to_string(&stage).unwrap();
            assert_eq!(json, format!("\"{key}\""));
            assert_eq!(serde_json::from_str::<Biosphere>(&json).unwrap(), stage);
        }
    }

    fn rows(n: usize, kelvin: f64) -> Vec<[Kelvin; SEASON_STEPS]> {
        vec![[Kelvin(kelvin); SEASON_STEPS]; n]
    }

    #[test]
    fn a_profile_needs_its_bands() {
        let profile =
            SeasonalProfile::new(rows(ZONAL_BANDS, 280.0), rows(ZONAL_BANDS, 285.0)).unwrap();
        assert_eq!(profile.land(0, 0), Kelvin(280.0));
        assert_eq!(
            profile.sea(ZONAL_BANDS - 1, SEASON_STEPS - 1),
            Kelvin(285.0)
        );
        let json = serde_json::to_string(&profile).unwrap();
        assert_eq!(
            serde_json::from_str::<SeasonalProfile>(&json).unwrap(),
            profile
        );

        let short = serde_json::json!({
            "land": rows(ZONAL_BANDS - 1, 280.0),
            "sea": rows(ZONAL_BANDS, 285.0),
        });
        assert!(serde_json::from_value::<SeasonalProfile>(short).is_err());
        let short_sea = serde_json::json!({
            "land": rows(ZONAL_BANDS, 280.0),
            "sea": rows(ZONAL_BANDS - 1, 285.0),
        });
        assert!(serde_json::from_value::<SeasonalProfile>(short_sea).is_err());
        assert_eq!(
            SeasonalProfile::new(rows(35, 280.0), rows(36, 280.0)),
            Err(ContractError::ProfileBands { land: 35, sea: 36 })
        );
        // The timeline names the value by its own path, as it does
        // `interior.samples`, not by a cause code of the engine.
        assert_eq!(
            SeasonalProfile::new(rows(ZONAL_BANDS, f64::NAN), rows(ZONAL_BANDS, 280.0)),
            Err(ContractError::NotFinite {
                code: "surface.zonal.profile".to_owned()
            })
        );
        let mut sea = rows(ZONAL_BANDS, 280.0);
        sea[3][7] = Kelvin(0.0);
        assert_eq!(
            SeasonalProfile::new(rows(ZONAL_BANDS, 280.0), sea.clone()),
            Err(ContractError::ProfileNotAboveZero { band: 3, step: 7 })
        );
        // Land's first, and below zero too.
        let mut land = rows(ZONAL_BANDS, 280.0);
        land[5][1] = Kelvin(-1.0);
        assert_eq!(
            SeasonalProfile::new(land, sea.clone()),
            Err(ContractError::ProfileNotAboveZero { band: 5, step: 1 })
        );
        // Any temperature above zero is in the contract.
        let mut warm = rows(ZONAL_BANDS, 280.0);
        warm[0][0] = Kelvin(f64::MIN_POSITIVE);
        assert!(SeasonalProfile::new(warm, rows(ZONAL_BANDS, 280.0)).is_ok());
        // A cached file gets the same check as a fresh profile.
        let cold = serde_json::json!({ "land": rows(ZONAL_BANDS, 280.0), "sea": sea });
        let error = serde_json::from_value::<SeasonalProfile>(cold).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("contract.profile-not-above-zero"),
            "{error}"
        );
    }

    fn flux(n: usize, v: f64) -> Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]> {
        vec![[KilogramPerSquareMetreSecond(v); SEASON_STEPS]; n]
    }

    fn avail(n: usize, v: f64) -> Vec<[WattPerSquareMetre; SEASON_STEPS]> {
        vec![[WattPerSquareMetre(v); SEASON_STEPS]; n]
    }

    #[test]
    fn zonal_water_round_trips() {
        let mut net = flux(ZONAL_BANDS, -1e-5);
        net[3][4] = KilogramPerSquareMetreSecond(2e-5);
        let water = ZonalWater::new(
            flux(ZONAL_BANDS, 3e-5),
            net,
            avail(ZONAL_BANDS, 100.0),
            Radian(0.5),
        )
        .unwrap();
        let json = serde_json::to_string(&water).unwrap();
        assert_eq!(serde_json::from_str::<ZonalWater>(&json).unwrap(), water);
        assert_eq!(water.hadley_edge(), Radian(0.5));
        assert_eq!(water.available(3, 4), WattPerSquareMetre(100.0));
        assert_eq!(
            water.node_value(),
            NodeValue::Number {
                value: 36.0,
                unit: Cow::Borrowed("1")
            }
        );
    }

    #[test]
    fn zonal_water_rejects_35_rows() {
        assert_eq!(
            ZonalWater::new(flux(35, 3e-5), flux(36, 0.0), avail(36, 1.0), Radian(0.5)),
            Err(ContractError::WaterBands {
                evaporation: 35,
                net: 36,
                available: 36
            })
        );
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 3e-5),
                flux(ZONAL_BANDS, 0.0),
                avail(35, 1.0),
                Radian(0.5)
            ),
            Err(ContractError::WaterBands {
                evaporation: 36,
                net: 36,
                available: 35
            })
        );
        let short = serde_json::json!({
            "evaporation": flux(ZONAL_BANDS, 3e-5),
            "net": flux(ZONAL_BANDS - 1, 0.0),
            "available": avail(ZONAL_BANDS, 1.0),
            "hadley_edge": 0.5,
        });
        assert!(serde_json::from_value::<ZonalWater>(short).is_err());
    }

    #[test]
    fn zonal_water_rejects_nan() {
        let not_finite = Err(ContractError::NotFinite {
            code: "surface.zonal.water".to_owned(),
        });
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, f64::NAN),
                flux(ZONAL_BANDS, 0.0),
                avail(ZONAL_BANDS, 1.0),
                Radian(0.5)
            ),
            not_finite
        );
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 1e-5),
                flux(ZONAL_BANDS, f64::INFINITY),
                avail(ZONAL_BANDS, 1.0),
                Radian(0.5)
            ),
            not_finite
        );
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 1e-5),
                flux(ZONAL_BANDS, 0.0),
                avail(ZONAL_BANDS, 1.0),
                Radian(f64::NAN)
            ),
            not_finite
        );
        let mut a = avail(ZONAL_BANDS, 1.0);
        a[0][0] = WattPerSquareMetre(f64::NAN);
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 1e-5),
                flux(ZONAL_BANDS, 0.0),
                a,
                Radian(0.5)
            ),
            not_finite
        );
    }

    #[test]
    fn zonal_water_rejects_negative_rain() {
        let mut net = flux(ZONAL_BANDS, 0.0);
        net[7][2] = KilogramPerSquareMetreSecond(-1.1e-5);
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 1e-5),
                net,
                avail(ZONAL_BANDS, 1.0),
                Radian(0.5)
            ),
            Err(ContractError::NegativePrecipitation { band: 7, step: 2 })
        );
        // A rounding-sized deficit is accepted and clamped to 0.
        let mut net = flux(ZONAL_BANDS, 0.0);
        net[0][0] = KilogramPerSquareMetreSecond(-1e-5 * (1.0 + 1e-13));
        let water = ZonalWater::new(
            flux(ZONAL_BANDS, 1e-5),
            net,
            avail(ZONAL_BANDS, 1.0),
            Radian(0.5),
        )
        .unwrap();
        assert_eq!(water.precipitation(0, 0), KilogramPerSquareMetreSecond(0.0));
    }

    #[test]
    fn zonal_water_rejects_negative_available() {
        let mut a = avail(ZONAL_BANDS, 1.0);
        a[2][5] = WattPerSquareMetre(-0.1);
        assert_eq!(
            ZonalWater::new(
                flux(ZONAL_BANDS, 1e-5),
                flux(ZONAL_BANDS, 0.0),
                a,
                Radian(0.5)
            ),
            Err(ContractError::NegativeAvailable { band: 2, step: 5 })
        );
    }

    #[test]
    fn precipitation_is_e_plus_net() {
        let mut net = flux(ZONAL_BANDS, -1e-5);
        net[5][6] = KilogramPerSquareMetreSecond(4e-5);
        let water = ZonalWater::new(
            flux(ZONAL_BANDS, 3e-5),
            net,
            avail(ZONAL_BANDS, 1.0),
            Radian(0.4),
        )
        .unwrap();
        assert_eq!(water.evaporation(5, 6), KilogramPerSquareMetreSecond(3e-5));
        assert_eq!(water.net(5, 6), KilogramPerSquareMetreSecond(4e-5));
        assert_eq!(
            water.precipitation(5, 6),
            KilogramPerSquareMetreSecond(3e-5 + 4e-5)
        );
        assert_eq!(
            water.precipitation(0, 0),
            KilogramPerSquareMetreSecond(3e-5 - 1e-5)
        );
    }

    #[test]
    fn a_zonal_climate_without_water_deserialises_to_none() {
        let mut trace = crate::Trace::new();
        let p = SeasonalProfile::new(rows(ZONAL_BANDS, 280.0), rows(ZONAL_BANDS, 285.0)).unwrap();
        let climate = ZonalClimate {
            ice_edge: crate::fixtures::leaf(&mut trace, "zonal.ice-edge", IceEdge::None),
            ice_sheet_edge: crate::fixtures::leaf(
                &mut trace,
                "zonal.ice-sheet-edge",
                IceEdge::None,
            ),
            ice_share: crate::fixtures::leaf(
                &mut trace,
                "zonal.ice-share",
                Fraction::new(0.0).unwrap(),
            ),
            profile: crate::fixtures::leaf(&mut trace, "zonal.profile", p),
            water: None,
        };
        let json = serde_json::to_value(&climate).unwrap();
        assert!(json.get("water").is_none());
        let climate_back = serde_json::from_value::<ZonalClimate>(json).unwrap();
        assert_eq!(climate_back, climate);
        assert!(climate_back.water.is_none());
        // A planet without water serialises as before.
        assert!(!serde_json::to_string(&climate).unwrap().contains("water"));
    }

    #[test]
    fn an_ice_edge_reports_its_kind() {
        for (edge, code) in [
            (IceEdge::None, "none"),
            (IceEdge::Cap { x: 0.9 }, "cap"),
            (IceEdge::Belt { x: 0.3 }, "belt"),
            (IceEdge::Global, "global"),
        ] {
            assert_eq!(
                edge.node_value(),
                NodeValue::Code(crate::Code::of(code)),
                "{edge:?}"
            );
            let json = serde_json::to_string(&edge).unwrap();
            assert_eq!(serde_json::from_str::<IceEdge>(&json).unwrap(), edge);
        }
    }
}
