//! The giants' regular moons (tier 3, #1296): a census of the moons per
//! giant, the resonant share of adjacent pairs and the dominant moon's
//! share, against the Solar System's (2 of 13 adjacent pairs of regular
//! moons in 2:1, about 15 %, 20 % with Titan-Hyperion's 4:3; Titan
//! holds 96 % of Saturn's regular moons' mass; study E2 of #604). A
//! check of the draw, not an input: printed, not asserted.

use std::collections::BTreeMap;

use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyPath, BodyState, Code, PlanetClass, Seed, SpinState};

/// Definition: the free seeds of the census, 1 to 32.
const FREE_SEEDS: std::ops::RangeInclusive<u64> = 1..=32;

/// Definition: the seeds of each giant archetype asked alone, 1 to 8.
const ASKED_SEEDS: std::ops::RangeInclusive<u64> = 1..=8;

/// Definition: the giant archetypes asked alone.
const GIANTS: [&str; 3] = ["jupiter-like", "saturn-like", "uranus-like"];

/// Definition: a dominant moon holds at least the lowest bound of
/// Sasaki et al. 2010's lowest bin, 0.80 of its chain's mass.
const DOMINANT: f64 = 0.80;

fn inputs(seed: u64, archetype: Option<&'static str>) -> Inputs {
    Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: archetype
                .map(|id| (ArchetypeId(Code::of(id)), 1))
                .into_iter()
                .collect::<BTreeMap<_, _>>(),
        }),
    }
}

/// One giant's chain: its class, its moons' masses and periods, and how
/// many of them are synchronous.
struct Moons {
    class: PlanetClass,
    masses: Vec<f64>,
    periods: Vec<f64>,
    synchronous: usize,
}

fn chains(inputs: &Inputs) -> Vec<Moons> {
    let generated = generate_with(inputs, Chain).unwrap_or_else(|e| panic!("{e}"));
    let mut chains: BTreeMap<u32, Moons> = BTreeMap::new();
    let classes: Vec<PlanetClass> = generated.timelines[1..=generated.drawn.placements.len()]
        .iter()
        .map(|t| match t.keyframes[0].state() {
            BodyState::Planet(state) => *state.class.value(),
            _ => unreachable!("a planet timeline"),
        })
        .collect();
    for timeline in &generated.timelines {
        let (BodyPath::Moon { planet, .. }, BodyState::Planet(state)) =
            (timeline.body.body, timeline.keyframes[0].state())
        else {
            continue;
        };
        let chain = chains.entry(planet).or_insert_with(|| Moons {
            class: classes[planet as usize],
            masses: Vec::new(),
            periods: Vec::new(),
            synchronous: 0,
        });
        chain.masses.push(state.bulk.mass.value().0);
        chain.periods.push(state.orbit.period.value().0);
        chain.synchronous += usize::from(matches!(
            state.spin.state.value(),
            SpinState::Synchronous { .. }
        ));
    }
    chains.into_values().collect()
}

#[test]
#[ignore = "heavy: draws 32 free systems and 24 asked giants with their moons"]
fn the_giant_moons_census() {
    let mut all = Vec::new();
    for seed in FREE_SEEDS {
        all.extend(chains(&inputs(seed, None)));
    }
    for archetype in GIANTS {
        for seed in ASKED_SEEDS {
            all.extend(chains(&inputs(seed, Some(archetype))));
        }
    }
    let mut by_class: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let (mut pairs, mut resonant, mut dominant, mut moons, mut synchronous) = (0, 0, 0, 0, 0);
    for chain in &all {
        let entry = by_class.entry(format!("{:?}", chain.class)).or_default();
        entry.0 += 1;
        entry.1 += chain.masses.len();
        moons += chain.masses.len();
        synchronous += chain.synchronous;
        for two in chain.periods.windows(2) {
            pairs += 1;
            resonant += usize::from((two[1] / two[0] - 2.0).abs() < 1e-9);
        }
        let total: f64 = chain.masses.iter().sum();
        let largest = chain.masses.iter().copied().fold(0.0, f64::max);
        dominant += usize::from(chain.masses.len() > 1 && largest / total >= DOMINANT);
    }
    for (class, (giants, count)) in &by_class {
        println!(
            "{class}: {giants} giants with moons, {:.2} moons each",
            *count as f64 / *giants as f64
        );
    }
    println!(
        "resonant pairs: {resonant} of {pairs} ({:.1} %; Solar System 15-20 %)",
        100.0 * resonant as f64 / pairs.max(1) as f64
    );
    println!(
        "chains with a dominant moon: {dominant} of {} (Saturn's Titan 0.96)",
        all.len()
    );
    println!("synchronous moons: {synchronous} of {moons}");
    assert!(!all.is_empty(), "no giant got moons");
}
