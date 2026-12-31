//! The impact craters of one planet per archetype (`mercury-like`,
//! `mars-like`, `earth-like`, each drawn alone with seed 1), on the 15 km
//! grid `map-generator world` lays: their counts per size octave against
//! the laws they are drawn from, written out again here as the legacy
//! wrote them (`legacy-final:crates/mapgen/src/craters.rs`), and the
//! depth of the youngest ones in the relief against Pike's (#634).
//!
//! The span of `mercury-like`'s relief and a Moon analogue's, craters
//! included, against Mercury's and the Moon's (#984).
//!
//! Tier 3: each world takes a few seconds in a release build.

use science::constants::MOON_SURFACE_GRAVITY;
use science::craters::{
    AIRLESS, SATURATION, age_at, air_survival, crater_density, depth_km, size_share, with_basins,
};
use science::units::{EarthRadius, Gyr, Kilometre, Metre, MoonCrater, MoonFlux};
use system::{ArchetypeId, INPUTS_SCHEMA, Inputs, Request, SystemRequest};
use timeline::fixtures::leaf;
use timeline::{BodyState, Code, PlanetState, Seed, TectonicRegime, Trace};
use world::Values;
use world::relief::craters::{Crater, Impacts, MIN_CELLS, field};
use world::relief::generate;
use world::{DEFAULT_CELL, Grid};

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

/// Definition: the share of a young crater's floor cells under the height
/// taken as its floor: a low percentile, not the minimum, which sinks
/// with the number of cells into the relief the floor inherits (a 1024 km
/// basin's 1,686 cells span about 1 km of it, #982).
const FLOOR_PERCENTILE: f64 = 0.05;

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
    world_of(archetype, SEED, pick)
}

/// The same, for the system of seed `seed`.
fn world_of(archetype: &'static str, seed: u64, pick: impl Fn(&PlanetState) -> bool) -> World {
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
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
        .filter(|t| matches!(t.body.body, timeline::BodyPath::Planet { .. }))
        .find_map(|t| match t.keyframes[0].state() {
            BodyState::Planet(state) if state.surface.is_some() && pick(state) => {
                Some((state.clone(), t.seed))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{archetype}: no planet to measure"));
    at(archetype, state, seed)
}

fn at(archetype: &'static str, state: PlanetState, seed: Seed) -> World {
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
        .is_none_or(|a| a.surface_pressure.value().0 < AIRLESS.0)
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
                * (size_share(Kilometre(low / scale)) - size_share(Kilometre(2.0 * low / scale)));
            formed.min(share * 0.75 * SATURATION / (low * low))
        })
        .sum::<f64>()
        * area
        * air_survival(Kilometre(low), impacts.air_km)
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
            w.impacts.transition_km.0,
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
    // Not on an Earth: its closed hollows, craters included, keep a fifth
    // of their depth (#1433, #1582).
    for w in worlds().iter().filter(|w| w.archetype != "earth-like") {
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
            let (mut floors, mut rim, mut rims) = (Vec::new(), 0.0, 0.0);
            for (k, &h) in height.iter().enumerate() {
                let r = r(k);
                if r < 0.6 {
                    floors.push(f64::from(h));
                } else if (0.95..1.05).contains(&r) {
                    rim += f64::from(h);
                    rims += 1.0;
                }
            }
            if rims == 0.0 || floors.is_empty() {
                continue;
            }
            floors.sort_by(f64::total_cmp);
            let floor = floors[(FLOOR_PERCENTILE * floors.len() as f64) as usize];
            measured += 1;
            let depth = (rim / rims - floor) / 1000.0;
            let t = w.impacts.transition_km;
            let i = &w.impacts;
            let d = Kilometre(crater.diameter_km);
            let pike = with_basins(d, t, i.gravity, i.crust, i.impact_shaped, |t| {
                depth_km(d, t, w.impacts.complex_depth)
            })
            .0;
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

/// Source: the whole Moon's span on cells of 15.2 km (means of 8 × 8
/// pixels of LOLA's `LDEM_16`, PDS), +9.69 to −8.27 km (Wiki study 70;
/// 19.9 km on LOLA's 1/16° grid, Smith et al. 2010, *GRL* 37, L18204):
/// the most a `mercury-like` world may span.
const MOON_SPAN_KM: f64 = 17.96;

/// Source: the Moon's span on cells of 15.2 km (means of 8 × 8 pixels of
/// LOLA's `LDEM_16`, PDS), outside South Pole–Aitken (every pixel within
/// 1200 km of 53°S 191°E, Garrick-Bethell & Zuber 2009, *Icarus* 204,
/// 399), +9.69 to −5.58 km (Wiki study 70). The census draws 15 km
/// cells, and the analogue cannot draw South Pole–Aitken, which holds
/// the Moon's lowest point (its craters stop under 2048 km, study 67);
/// the whole Moon spans 17.96 km on the same cells.
const MOON_SPAN_WITHOUT_SPA_KM: f64 = 15.27;

/// Source: Mercury's span on cells of 15.3 km (means of 23 × 23 pixels
/// of the USGS MESSENGER global DEM, 665 m, Becker et al. 2016, LPSC 47,
/// abstract 2959), +4.11 to −5.34 km (Wiki study 71; 9.88 km on the
/// DEM's own grid, 9.85 km over the northern hemisphere for MLA, Zuber
/// et al. 2012, *Science* 336, 217): the least a `mercury-like` world
/// may span.
const MERCURY_SPAN_KM: f64 = 9.45;

/// Definition: how far the Moon analogue's median span may stray from
/// [`MOON_SPAN_WITHOUT_SPA_KM`], as a share: the seeds scatter it.
const MOON_TOLERANCE: f64 = 0.15;

/// Source: the Moon's mean radius, 1737.4 km (NASA Moon fact sheet).
const MOON_RADIUS: Metre = Metre(1737.4e3);

/// Source: lunar craters of 20 km or more, 5 185 (Head et al. 2010,
/// *Science* 329, 1504, doi:10.1126/science.1195050).
const HEAD_COUNT: f64 = 5185.0;

/// The age of the Moon analogue's one unit: the age at which the lunar
/// chronology gives the whole Moon [`HEAD_COUNT`] craters of 20 km or
/// more. Its maria are not drawn (#959).
fn moon_age() -> Gyr {
    let area = 4.0 * std::f64::consts::PI * (MOON_RADIUS.0 / 1000.0).powi(2);
    let n1 = HEAD_COUNT / (size_share(Kilometre(20.0)) * area);
    let oldest = Gyr(4.57);
    age_at(n1 / crater_density(oldest), oldest)
}

/// Definition: the mass range `mercury-like` draws its planet from,
/// Earth masses (`system::archetype`): its system may hold heavier
/// airless planets closer in (seeds 5, 6 and 8 of the first eight).
const MERCURY_LIKE_MASS: std::ops::RangeInclusive<f64> = 0.05..=0.06;

/// Definition: the seeds of the span census. One world's span ranges
/// from 14 to 21 km over the seeds, and a world's seed follows its
/// planet's place in the system: on 8 seeds, one planet kept further in
/// (#1103) moved the median by 1.4 km and out of the window. 32 seeds
/// keep one world from deciding the median (#1117). Against LOLA's
/// 19.9 km they put it 13 % under the Moon (#1127, Wiki study 66), then
/// 30 % once the rock strength gave it the Moon's transition (#1147,
/// study 68): that gap was South Pole–Aitken and the grid, now measured
/// (study 70).
const SPAN_SEEDS: std::ops::RangeInclusive<u64> = 1..=32;

/// The span of `w`'s relief with its craters, km.
fn span_km(w: &World) -> f64 {
    let Values::F32(height) = generate(&w.state, w.seed, &w.grid).unwrap().height.values else {
        panic!("heights are f32")
    };
    let (lo, hi) = height
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    f64::from(hi - lo) / 1000.0
}

/// A Moon analogue: `w`'s state with the Moon's gravity, radius, flux
/// and crater size, its unit [`moon_age`] old.
fn moon_analogue(w: &World) -> World {
    let mut trace = Trace::new();
    let mut state = w.state.clone();
    state.bulk.surface_gravity = leaf(&mut trace, "bulk.gravity", MOON_SURFACE_GRAVITY);
    state.bulk.radius = leaf(&mut trace, "bulk.radius", EarthRadius::from(MOON_RADIUS));
    let surface = state.surface.as_mut().unwrap();
    surface.impacts.flux = leaf(&mut trace, "impacts.flux", MoonFlux(1.0));
    surface.impacts.crater_scale = leaf(&mut trace, "impacts.crater", MoonCrater(1.0));
    for unit in &mut surface.terrain.units {
        unit.age = leaf(&mut trace, "unit.age", moon_age());
    }
    at("moon analogue", state, w.seed)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    0.5 * (v[(v.len() - 1) / 2] + v[v.len() / 2])
}

#[test]
#[ignore = "heavy: sixty-four airless worlds at 15 km"]
fn impact_shaped_worlds_span_between_mercury_and_the_moon() {
    let (mut mercury, mut moon) = (Vec::new(), Vec::new());
    for seed in SPAN_SEEDS {
        // The archetype's own planet: only it carries targets.
        let w = world_of("mercury-like", seed, |s| {
            MERCURY_LIKE_MASS.contains(&s.bulk.mass.value().0)
        });
        let analogue = moon_analogue(&w);
        let (a, b) = (span_km(&w), span_km(&analogue));
        eprintln!(
            "seed {seed}: mercury-like {:.2} m/s², {a:.2} km; moon analogue {b:.2} km",
            w.state.bulk.surface_gravity.value().0
        );
        mercury.push(a);
        moon.push(b);
    }
    let (mercury, moon) = (median(mercury), median(moon));
    eprintln!(
        "medians: mercury-like {mercury:.2} km, moon analogue {moon:.2} km (unit {:.2} Ga)",
        moon_age().0
    );
    assert!(
        (MERCURY_SPAN_KM..=MOON_SPAN_KM).contains(&mercury),
        "mercury-like {mercury:.2} km"
    );
    assert!(
        (moon / MOON_SPAN_WITHOUT_SPA_KM - 1.0).abs() <= MOON_TOLERANCE,
        "moon analogue {moon:.2} km"
    );
}
