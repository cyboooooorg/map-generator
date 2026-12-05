//! The impact craters of one planet per archetype (`mercury-like`,
//! `mars-like`, `earth-like`, each drawn alone with seed 1), on the 15 km
//! grid `map-generator world` lays: their counts per size octave against
//! the laws they are drawn from, written out again here as the legacy
//! wrote them (`legacy-final:crates/mapgen/src/craters.rs`), and the
//! depth of the youngest ones in the relief against Pike's (#634).
//!
//! Tier 3: each world takes a few seconds in a release build.

use science::craters::{
    SATURATION, air_survival, basin_relief, crater_density, depth_km, ring_share, size_share,
};
use science::units::Metre;
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest};
use timeline::{BodyState, Code, PlanetState, Seed, TectonicRegime};
use world::Values;
use world::grid::{DEFAULT_CELL, Grid};
use world::relief::craters::{Crater, Impacts, MIN_CELLS, field};
use world::relief::generate;

/// Definition: the seed of each archetype's system, the one the
/// generation profile of #634 measured.
const SEED: u64 = 1;

/// Definition: how far a census may stray from its expected count, in
/// Poisson standard deviations.
const SIGMAS: f64 = 3.0;

/// Definition: how far a young crater's depth in the relief may stray
/// from Pike's law: what the crater inherits of the ground it is dug in
/// (`INHERITANCE`), its irregular rim and the cells sampling its profile
/// move it.
const DEPTH_TOLERANCE: f64 = 0.2;

/// Definition: the same in km, for shallow craters (an ice crust's,
/// 0.4 of rock's depth): the rim stands on the ground it is dug in, so
/// it keeps the few hundred metres of relief the ground had there.
const DEPTH_TOLERANCE_KM: f64 = 0.25;

/// Definition: the young craters whose depth is measured, the youngest
/// of those at least this many cells across, so that a few cells sample
/// their floor and rim.
const MEASURED_CELLS: f64 = 10.0;

/// One planet of an archetype's system and what its craters are drawn
/// from.
struct World {
    archetype: &'static str,
    state: PlanetState,
    seed: Seed,
    grid: Grid,
    impacts: Impacts,
}

impl World {
    fn min_km(&self) -> f64 {
        MIN_CELLS * self.impacts.radius_km * std::f64::consts::FRAC_PI_2 / f64::from(self.grid.n())
    }

    fn craters(&self) -> Vec<Crater> {
        field(
            &self.impacts,
            self.seed.derive("relief.craters"),
            self.min_km(),
        )
    }
}

/// The first planet of `archetype`'s system that `pick` accepts.
fn world(archetype: &'static str, pick: impl Fn(&PlanetState) -> bool) -> World {
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(SEED),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: [(ArchetypeId(Code::of(archetype)), 1)].into(),
        }),
    };
    let timelines = system::generate(&inputs).unwrap();
    let (state, seed) = timelines[1..]
        .iter()
        .find_map(|t| match t.keyframes[0].state() {
            BodyState::Planet(state) if state.surface.is_some() && pick(state) => {
                Some((state.clone(), t.seed))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{archetype}: no planet to measure"));
    let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), DEFAULT_CELL);
    let impacts = Impacts::read(&state).unwrap();
    World {
        archetype,
        state,
        seed,
        grid,
        impacts,
    }
}

fn regime(state: &PlanetState) -> TectonicRegime {
    *state.surface.as_ref().unwrap().regime.value()
}

fn airless(state: &PlanetState) -> bool {
    state
        .surface
        .as_ref()
        .unwrap()
        .atmosphere
        .as_ref()
        .is_none_or(|a| a.surface_pressure.value().0 < 1e-4)
}

fn worlds() -> [World; 3] {
    [
        world("mercury-like", |s| {
            regime(s) != TectonicRegime::Plates && airless(s)
        }),
        world("mars-like", |s| {
            regime(s) != TectonicRegime::Plates && !airless(s)
        }),
        world("earth-like", |s| regime(s) == TectonicRegime::Plates),
    ]
}

/// The craters of `[low, 2 low)` km a planet keeps, the legacy's way:
/// per unit, the Moon's chronology times the flux at `D / scale`, capped
/// at the unit's share of saturation, `0.75 c / D²`, then thinned by the
/// air at the octave's low end (the air is off for every octave the
/// census counts).
fn expected(impacts: &Impacts, low: f64) -> f64 {
    let area = 4.0 * std::f64::consts::PI * impacts.radius_km.powi(2);
    let scale = impacts.crater_scale;
    impacts
        .units
        .iter()
        .map(|&(age, share)| {
            let formed = crater_density(age)
                * impacts.flux
                * share
                * (size_share(low / scale) - size_share(2.0 * low / scale));
            formed.min(share * 0.75 * SATURATION / (low * low))
        })
        .sum::<f64>()
        * area
        * air_survival(low, impacts.air_km)
}

#[test]
#[ignore = "heavy: three archetype worlds at 15 km"]
fn crater_counts_follow_the_laws() {
    let mut failures = Vec::new();
    for w in worlds() {
        let craters = w.craters();
        // Whole octaves only: the first one the grid cuts is partial.
        let first = w.min_km().log2().ceil() as i32;
        let last = w.impacts.radius_km.log2().floor() as i32;
        eprintln!(
            "{}: {} craters, units {:?}, flux {:.2}, scale {:.2}, transition {:.2} km, min {:.0} km",
            w.archetype,
            craters.len(),
            w.impacts.units,
            w.impacts.flux,
            w.impacts.crater_scale,
            w.impacts.transition_km,
            w.min_km(),
        );
        for octave in first..=last {
            let low = 2f64.powi(octave);
            let n = craters
                .iter()
                .filter(|c| (low..2.0 * low).contains(&c.diameter_km))
                .count() as f64;
            let e = expected(&w.impacts, low);
            eprintln!("  [{low}, {}) km: {n} drawn, {e:.1} expected", 2.0 * low);
            if (n - e).abs() > SIGMAS * e.sqrt() + 1.0 {
                failures.push(format!("{} [{low} km): {n} vs {e:.1}", w.archetype));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
#[ignore = "heavy: three archetype worlds at 15 km"]
fn young_craters_are_as_deep_as_pikes() {
    let mut failures = Vec::new();
    let mut measured = 0;
    for w in worlds() {
        let Values::F32(height) = generate(&w.state, w.seed, &w.grid).unwrap().height.values else {
            panic!("heights are f32")
        };
        let cell_km = w.impacts.radius_km * std::f64::consts::FRAC_PI_2 / f64::from(w.grid.n());
        let mut craters = w.craters();
        craters.retain(|c| c.diameter_km >= MEASURED_CELLS * cell_km);
        // The youngest, which no later crater has dug over.
        for crater in craters.iter().rev().take(3) {
            let radius = 0.5 * crater.diameter_km / w.impacts.radius_km;
            let r = |k: usize| {
                let p = w.grid.point(k);
                (p[0] * crater.centre[0] + p[1] * crater.centre[1] + p[2] * crater.centre[2])
                    .clamp(-1.0, 1.0)
                    .acos()
                    / radius
            };
            let (mut floor, mut rim, mut rims) = (f64::MAX, 0.0, 0.0);
            for (k, &h) in height.iter().enumerate() {
                let r = r(k);
                if r < 0.6 {
                    floor = floor.min(f64::from(h));
                } else if (0.95..1.05).contains(&r) {
                    rim += f64::from(h);
                    rims += 1.0;
                }
            }
            if rims == 0.0 {
                continue;
            }
            measured += 1;
            let depth = (rim / rims - floor) / 1000.0;
            let t = w.impacts.transition_km;
            let ring = ring_share(crater.diameter_km, t);
            let surface = w.state.surface.as_ref().unwrap();
            let pressure = surface
                .atmosphere
                .as_ref()
                .map_or(0.0, |a| a.surface_pressure.value().0);
            let share = basin_relief(
                *w.state.bulk.surface_gravity.value(),
                pressure < 1e-4,
                regime(&w.state) == TectonicRegime::Plates,
            );
            let pike = depth_km(crater.diameter_km, t, w.impacts.complex_depth)
                * (1.0 + ring * (share - 1.0));
            eprintln!(
                "{}: {:.0} km crater, {depth:.2} km deep, Pike {pike:.2} km",
                w.archetype, crater.diameter_km
            );
            if (depth - pike).abs() > (DEPTH_TOLERANCE * pike).max(DEPTH_TOLERANCE_KM) {
                failures.push(format!(
                    "{} {:.0} km: {depth:.2} vs {pike:.2}",
                    w.archetype, crater.diameter_km
                ));
            }
        }
    }
    assert!(measured >= 3, "only {measured} craters measured");
    assert!(failures.is_empty(), "{failures:#?}");
}
