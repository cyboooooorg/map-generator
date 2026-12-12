//! Tier 3: the rivers of 15 km earth-like worlds of the oracle's seeds go
//! down the original heights (#408): the routing runs on the filled
//! surface and its flat gradient, which must never send a river uphill
//! outside the filled depressions.

use science::units::Metre;
use system::planet::Chain;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
use timeline::{BodyState, Code, Seed};
use world::surface::{DISCHARGE, Drainage};
use world::{FieldId, Grid, Values};

/// Definition: the seeds of the legacy oracle (`legacy_oracle.rs`).
const SEEDS: std::ops::RangeInclusive<u32> = 1..=16;

/// Definition: the cell size of `map-generator world`.
const CELL: Metre = Metre(15e3);

/// Source: the lowest discharge class of HydroRIVERS, ORD_FLOW 9, from
/// 0.001 m³ s⁻¹ (Lehner 2019, HydroRIVERS Technical Documentation v1.0,
/// § 3.2): a cell carrying at least this much is a river sample.
const RIVER: f32 = 0.001;

/// Definition: the acceptance bound of #408 (plan of 2026-12-12): under
/// 0.5 % of the river samples may go uphill.
const UPHILL: f64 = 0.005;

#[test]
#[ignore = "heavy: draws and builds the 15 km earth-like worlds of 16 seeds"]
fn rivers_run_downhill() {
    let id = ArchetypeId(Code::of("earth-like"));
    let (mut samples, mut uphill) = (0_usize, 0_usize);
    for seed in SEEDS {
        let inputs = Inputs {
            schema: INPUTS_SCHEMA,
            seed: Seed::new(u64::from(seed)),
            present: None,
            request: Request::System(SystemRequest {
                host_mass: None,
                metallicity: None,
                archetypes: [(id.clone(), 1)].into(),
            }),
        };
        let Ok(generated) = generate_with(&inputs, Chain) else {
            println!("seed {seed}: no system");
            continue;
        };
        let Some(i) = generated
            .drawn
            .placements
            .iter()
            .position(|p| p.trial.archetype.as_ref() == Some(&id))
        else {
            println!("seed {seed}: no earth-like placement");
            continue;
        };
        let timeline = &generated.timelines[i + 1];
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            continue;
        };
        let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
        let Ok((world, _)) = world::build(
            state,
            timeline.seed,
            grid.clone(),
            timeline.body,
            0,
            system::ENGINE_VERSION,
        ) else {
            println!("seed {seed}: no world");
            continue;
        };
        let values = |code: &'static str| world.field(&FieldId(Code::of(code))).map(|f| &f.values);
        let (Some(Values::F32(height)), Some(Values::U8(sea)), Some(Values::F32(q))) = (
            values(world::relief::HEIGHT),
            values(world::relief::SEA),
            values(DISCHARGE),
        ) else {
            println!("seed {seed}: no discharge");
            continue;
        };
        let drainage = Drainage::new(&grid, height, sea).expect("a discharge needs a sea");
        let mut shares = Vec::new();
        let (mut s, mut u) = (0, 0);
        for k in (0..grid.cell_count())
            .filter(|&k| sea[k] == 0 && q[k] >= RIVER && drainage.depression(k).is_none())
        {
            drainage.shares(k, &mut shares);
            s += 1;
            if shares.iter().any(|&(j, _)| height[j] > height[k]) {
                u += 1;
            }
        }
        println!("seed {seed}: {u} of {s} river samples uphill");
        samples += s;
        uphill += u;
    }
    assert!(samples > 0, "no river sample");
    let share = uphill as f64 / samples as f64;
    println!(
        "all: {uphill} of {samples} river samples uphill ({:.3} %)",
        share * 100.0
    );
    assert!(share < UPHILL);
}
