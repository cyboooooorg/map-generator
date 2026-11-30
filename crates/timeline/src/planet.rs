//! The state of a planet at a date.

use crate::macros::{contract_enum, traced_fields};
use crate::{ContractError, InteriorProfile, NodeValue, NodeValueOf, StellarSources, Traced};
use science::units::{
    AstronomicalUnit, Bar, Day, Degree, EarthMass, EarthRadius, Fraction, Gyr, Kelvin, Kilogram,
    KilogramPerCubicMetre, MetrePerSecondSquared, Tesla, Watt,
};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The orbit around the primary.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Orbit {
    pub semi_major_axis: Traced<AstronomicalUnit>,
    /// Below 1, checked by `validate`.
    pub eccentricity: Traced<Fraction>,
    pub period: Traced<Day>,
    pub perihelion_longitude: Traced<Degree>,
}

traced_fields!(Orbit {
    semi_major_axis,
    eccentricity,
    period,
    perihelion_longitude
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
}

traced_fields!(Spin {
    rotation_period,
    obliquity
});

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

/// The water of the planet and what happened to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Water {
    pub inventory: Traced<Kilogram>,
    /// Runaway by insolation.
    pub runaway: Traced<bool>,
    /// Boiled away by the climate.
    pub boiled: Traced<bool>,
    /// The share of the surface the water covers, liquid or frozen;
    /// `None` until the climate is published and for a surface whose
    /// water is not a sea (no liquid water, no frozen sea). When the
    /// liquid is water it is [`SurfaceLiquid::ocean_share`]'s node.
    pub ocean_share: Option<Traced<Fraction>>,
}

traced_fields!(Water {
    inventory,
    runaway,
    boiled,
    ocean_share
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
    /// (one code path, never computed twice).
    pub inventory: Traced<Kilogram>,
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
    pub life: Traced<Biosphere>,
    /// The zonal and seasonal climate; `None` for a tidally locked
    /// rotator (its day side is not a zonal band, #604).
    pub zonal: Option<ZonalClimate>,
}

traced_fields!(Surface {
    regime,
    core,
    water,
    atmosphere,
    climate,
    liquid,
    terrain,
    life,
    zonal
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
    /// `ProfileBands` when either has not [`ZONAL_BANDS`] rows, and
    /// `NotFinite` for a NaN or an infinite temperature, under the
    /// profile's path in the planet state, `surface.zonal.profile` (as
    /// the interior's samples are checked under `interior.samples`).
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
    /// The ice extent the albedo used (`planet.surface.zonal.ice-edge`):
    /// none on a body that lays no ice (dry, or in a runaway).
    pub ice_edge: Traced<IceEdge>,
    /// Its area share (`planet.surface.zonal.ice-share`), as far as the
    /// water's ice sheets reach; 0 on a body that lays no ice.
    pub ice_share: Traced<Fraction>,
    /// Temperature per band and season step
    /// (`planet.surface.zonal.profile`). The diffusion and the longwave
    /// slope it was solved with are among its causes
    /// (`planet.surface.zonal.diffusion`,
    /// `planet.surface.zonal.longwave-slope`).
    pub profile: Traced<SeasonalProfile>,
}

traced_fields!(ZonalClimate {
    ice_edge,
    ice_share,
    profile
});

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
    /// Whether the archetype's backward search reached one of its
    /// targets; the target is the node's code, the reasons its sources.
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
    pub spin: Spin,
    pub bulk: Bulk,
    pub composition: Composition,
    pub class: Traced<PlanetClass>,
    pub heat: Heat,
    pub interior: InteriorProfile,
    pub envelope_fraction: Traced<Fraction>,
    /// None for a giant.
    pub surface: Option<Surface>,
    /// One outcome per archetype target, empty without an archetype, so
    /// a missed target that changes no value still reaches the keyframe.
    pub targets: Vec<Traced<TargetOutcome>>,
}

traced_fields!(PlanetState {
    sources,
    age,
    orbit,
    spin,
    bulk,
    composition,
    class,
    heat,
    interior,
    envelope_fraction,
    surface,
    targets
});

impl PlanetState {
    /// The orbit is bound and the interior is well formed.
    pub fn validate(&self) -> Result<(), ContractError> {
        self.orbit.validate()?;
        self.interior.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Code, Provenance, Trace, TracedFields};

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
        };
        let mut spin = Spin {
            rotation_period: trace.leaf(Code::of("spin.p"), Day(1.0), input).unwrap(),
            obliquity: trace.leaf(Code::of("spin.o"), Degree(23.0), input).unwrap(),
        };
        let expected = [
            orbit.semi_major_axis.node(),
            orbit.eccentricity.node(),
            orbit.period.node(),
            orbit.perihelion_longitude.node(),
            spin.rotation_period.node(),
            spin.obliquity.node(),
        ];
        let mut seen = Vec::new();
        orbit.for_each_node(&mut |id| seen.push(*id));
        spin.for_each_node(&mut |id| seen.push(*id));
        assert_eq!(seen, expected);
        let graph = trace.freeze(&mut vec![orbit]).unwrap();
        assert_eq!(graph.nodes.len(), 4);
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
