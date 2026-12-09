//! The report of `map-generator system`: the generated system as one JSON
//! document.

use science::units::EarthMass;
use serde::Serialize;
use system::planet::Chain;
use system::{ArchetypeId, ENGINE_VERSION, Generated, Inputs, generate_with};
use timeline::{
    CauseGraph, Code, Designation, EngineVersion, NodeId, Timeline, Traced, TracedFields,
};

use crate::error::CliError;

/// The version of the report's shape.
pub const REPORT_SCHEMA: u32 = 4;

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
    /// planets closest first. Each has one keyframe, the present, with
    /// its own cause graph.
    pub timelines: Vec<Timeline>,
    /// What the draw decided of each planet, in `timelines[1..]`'s order.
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
pub fn report(inputs: &Inputs) -> Result<SystemReport, CliError> {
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
