//! The report of `map-generator system`: the generated system as one JSON
//! document, the format `--explain` walks.

use std::fmt;

use science::units::EarthMass;
use serde::Serialize;
use system::SystemError;
use system::planet::Chain;
use system::{ArchetypeId, ENGINE_VERSION, Generated, Inputs, generate_with};
use timeline::{
    CauseGraph, Code, ContractError, Designation, EngineVersion, NodeId, Timeline, Traced,
    TracedFields,
};

/// The version of the report's shape.
pub const REPORT_SCHEMA: u32 = 4;

/// Why a report could not be made: each variant shows the code of the
/// error it carries.
#[derive(Debug)]
pub enum ReportError {
    /// The system draw failed.
    System(SystemError),
    /// The cause graph violates the timeline contract.
    Contract(ContractError),
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System(error) => write!(f, "{error}"),
            Self::Contract(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ReportError {}

impl From<SystemError> for ReportError {
    fn from(error: SystemError) -> Self {
        Self::System(error)
    }
}

impl From<ContractError> for ReportError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

/// A generated system: the inputs to replay it, one timeline per body and
/// what the draw decided of each planet.
#[derive(Debug, Serialize)]
pub struct SystemReport {
    pub schema: u32,
    /// The inputs as given, to rerun the draw.
    pub inputs: Inputs,
    pub engine: EngineVersion,
    /// The family of the system, as a code.
    pub family: &'static str,
    /// One per body, `system::generate`'s output: the star, then the
    /// planets closest first, then the giants' moons grouped by planet,
    /// each planet's closest first. A planet or a moon has one keyframe,
    /// the present; the star has one per marked date plus the present's
    /// (#1526). Each keyframe has its own cause graph.
    pub timelines: Vec<Timeline>,
    /// What the draw decided of each planet, in the order of the planets'
    /// timelines (`timelines[1..=planets.len()]`); the moons have no
    /// entry, their state holding all the draw decided of them.
    pub planets: Vec<PlanetDraw>,
    /// The tries of drawn slots the planet model refused at its domain's
    /// edge, in draw order: each is the error's code, and its node
    /// (`system.draw.failed-try`) cites the trial's mass, semi-major axis
    /// and eccentricity (#1101). A compact system's slope probe adds its
    /// two circular trials (e = 0) first when they fail: one at the system
    /// mass, one at the probe mass.
    pub failed_tries: Vec<Traced<Code>>,
    /// The causes of `planets` (the drawn masses) and of `failed_tries`,
    /// frozen.
    pub causes: CauseGraph,
}

/// What the draw decides of a planet beyond its state: its archetype and
/// its drawn mass. The body seed and the state are in the planet's
/// timeline.
#[derive(Debug, Serialize)]
pub struct PlanetDraw {
    pub designation: Designation,
    pub archetype: Option<ArchetypeId>,
    /// The drawn mass. It stays beside the state's bulk mass because the
    /// two differ once an envelope boils off; without a boil-off they are
    /// the same node, so `system.draw.mass` names two pointers per planet.
    pub mass: Traced<EarthMass>,
}

impl TracedFields for PlanetDraw {
    fn for_each_node(&mut self, f: &mut dyn FnMut(&mut NodeId)) {
        self.mass.for_each_node(f);
    }
}

/// Generates the system of `inputs` and gathers the report.
///
/// # Errors
///
/// A failed draw, or a cause graph the timeline contract refuses.
pub fn report(inputs: &Inputs) -> Result<SystemReport, ReportError> {
    let Generated {
        drawn,
        trace,
        timelines,
    } = generate_with(inputs, Chain)?;
    let planets: Vec<PlanetDraw> = drawn
        .placements
        .into_iter()
        .map(|placement| PlanetDraw {
            designation: placement.designation,
            archetype: placement.trial.archetype,
            mass: placement.trial.mass,
        })
        .collect();
    let mut held = (planets, drawn.failed_tries);
    let causes = trace.freeze(&mut held)?;
    let (planets, failed_tries) = held;
    Ok(SystemReport {
        schema: REPORT_SCHEMA,
        inputs: inputs.clone(),
        engine: ENGINE_VERSION,
        family: drawn.family.code(),
        timelines,
        planets,
        failed_tries,
        causes,
    })
}
