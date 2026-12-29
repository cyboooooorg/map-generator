//! The star's tides on close-in rocky archetypes (tier 3, #604): the
//! acceptance of #1048 (an asked lava world is one) and a census of the
//! class and spin state of the close-in rocky archetypes.

use std::collections::BTreeMap;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, PlanetClass, PlanetState, Seed, Timeline};

/// Definition: the seeds of #1048's measure, 1 to 16.
const SEEDS: std::ops::RangeInclusive<u64> = 1..=16;

/// The timeline of the planet asked as `archetype` alone in the system of
/// `seed`, as `map-generator system --seed N --archetype <id>=1` draws it.
fn asked(archetype: &'static str, seed: u64) -> Timeline {
    let id = ArchetypeId(Code::of(archetype));
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: BTreeMap::from([(id.clone(), 1)]),
        }),
    };
    let mut generated = generate_with(&inputs, Chain)
        .unwrap_or_else(|error| panic!("{archetype} seed {seed}: {error}"));
    let rank = generated
        .drawn
        .placements
        .iter()
        .position(|p| p.trial.archetype.as_ref() == Some(&id))
        .expect("the asked archetype is placed");
    generated.timelines.swap_remove(rank + 1)
}

fn planet(timeline: &Timeline) -> &PlanetState {
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        panic!("{}: not a planet", timeline.body)
    };
    state
}

/// #1048: a `lava-world` asked alone comes out a lava world on seeds 1 to
/// 16 (6 of 16 were volcanic worlds at system engine 39, unlocked).
#[test]
#[ignore = "heavy: draws the systems of sixteen lava-world seeds"]
fn an_asked_lava_world_is_one() {
    let mut wrong = Vec::new();
    for seed in SEEDS {
        let timeline = asked("lava-world", seed);
        let state = planet(&timeline);
        println!(
            "{} (seed {seed}): {:?}, spin {:?}",
            timeline.body,
            state.class.value(),
            state.spin.state.value()
        );
        if *state.class.value() != PlanetClass::LavaWorld {
            wrong.push((seed, *state.class.value()));
        }
    }
    assert!(wrong.is_empty(), "not lava worlds: {wrong:?}");
}

/// The class and spin state of the close-in rocky archetypes on seeds 1
/// to 16: what the star's tides leave them (#604), or the spin their
/// archetype asks (`mercury-like`, `venus-like`, #1535), against their
/// orbit. Printed, not asserted: the class changes against the engine
/// before #604 are read by comparing this report with the same run on
/// `main`.
#[test]
#[ignore = "heavy: draws the systems of four archetypes × sixteen seeds"]
fn the_close_in_rocky_spin_census() {
    for archetype in ["lava-world", "mercury-like", "venus-like", "super-earth"] {
        let mut classes: BTreeMap<String, usize> = BTreeMap::new();
        for seed in SEEDS {
            let timeline = asked(archetype, seed);
            let state = planet(&timeline);
            println!(
                "{archetype} seed {seed}: {} {:?}, spin {:?}, P_rot {:.4} d, P_orb {:.4} d, e {:.3}, zonal {}",
                timeline.body,
                state.class.value(),
                state.spin.state.value(),
                state.spin.rotation_period.value().0,
                state.orbit.period.value().0,
                state.orbit.eccentricity.value().get(),
                state.surface.as_ref().is_some_and(|s| s.zonal.is_some()),
            );
            let key = format!("{:?} / {:?}", state.class.value(), state.spin.state.value());
            *classes.entry(key).or_default() += 1;
        }
        println!("{archetype}: {classes:?}");
    }
}
