//! The giants' regular moons (tier 3, #1296): a census of the moons per
//! giant, the resonant share of adjacent pairs and the dominant moon's
//! share, against the Solar System's (2 of 13 adjacent pairs of regular
//! moons in 2:1, about 15 %, 20 % with Titan-Hyperion's 4:3; Titan
//! holds 96 % of Saturn's regular moons' mass; study E2 of #604). A
//! check of the draw, not an input: printed, not asserted. The Triton-like
//! captures of the ice giants (#1316) are left out of those statistics
//! and checked on their own: one at most per giant, its last moon, of
//! Triton's mass ratio and orbit, with every regular moon well inside.

use std::collections::BTreeMap;

use science::constants::TITAN_SURFACE_PRESSURE;
use science::units::SolarMass;
use science::volatiles::AMMONIA_FACTOR_MAX;
use system::planet::Chain;
use system::{
    ArchetypeId, Generated, INPUTS_SCHEMA, Inputs, Request, SystemRequest, TIDAL_EPISODE_AGE_SHARE,
    generate_with,
};
use timeline::{
    BodyPath, BodyState, Code, Gas, PlanetClass, Renewal, Seed, SpinState, TargetOutcome, Timeline,
};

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
    /// The semi-major axis in AU of the Triton-like capture, if any.
    capture: Option<f64>,
    /// The largest apoapsis in AU among the regular moons.
    reach: f64,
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
        let BodyState::Planet(giant) =
            generated.timelines[1 + planet as usize].keyframes[0].state()
        else {
            unreachable!("a planet timeline")
        };
        let chain = chains.entry(planet).or_insert_with(|| Moons {
            class: classes[planet as usize],
            masses: Vec::new(),
            periods: Vec::new(),
            synchronous: 0,
            capture: None,
            reach: 0.0,
        });
        let who = format!("{} planet {planet}", generated.drawn.designation);
        let a = state.orbit.semi_major_axis.value().0;
        let e = state.orbit.eccentricity.value().get();
        let i = state.orbit.inclination.value().0;
        // A giant's capture is the moon whose orbit is not inclined by the
        // giant's obliquity alone (#1316, as in `planets.rs`); a rocky
        // planet's moons have inclinations of their own.
        let round_giant = matches!(chain.class, PlanetClass::IceGiant | PlanetClass::GasGiant);
        if round_giant && i != giant.spin.obliquity.value().0 {
            assert_eq!(chain.class, PlanetClass::IceGiant, "{who}: capture");
            assert!(chain.capture.is_none(), "{who}: two captures");
            // `TRITON_MASS_RATIO`, `TRITON_ORBIT_RADII` of the system crate.
            let ratio = state.bulk.mass.value().0 / giant.bulk.mass.value().0;
            assert!((1.5e-4..=3.0e-4).contains(&ratio), "{who}: ratio {ratio}");
            let radius = giant.bulk.radius.value().0 * EARTH_RADIUS_M / AU_M;
            assert!(
                (12.0..=16.0).contains(&(a / radius)),
                "{who}: {} R_p",
                a / radius
            );
            assert_eq!(e, 0.0, "{who}: eccentricity");
            assert!((0.0..=180.0).contains(&i), "{who}: i {i}");
            chain.capture = Some(a);
            continue;
        }
        assert!(chain.capture.is_none(), "{who}: the capture is not last");
        chain.reach = chain.reach.max(a * (1.0 + e));
        chain.masses.push(state.bulk.mass.value().0);
        chain.periods.push(state.orbit.period.value().0);
        chain.synchronous += usize::from(matches!(
            state.spin.state.value(),
            SpinState::Synchronous { .. }
        ));
    }
    for (planet, chain) in &chains {
        if let Some(a) = chain.capture {
            // `REMNANT_CUT`: the regular chain stops before a third of the axis.
            assert!(
                chain.reach < a / 3.0,
                "planet {planet}: a moon past a third"
            );
        }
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
    let captures = all.iter().filter(|chain| chain.capture.is_some()).count();
    println!(
        "captured moons: {captures} of {} giants with moons",
        all.len()
    );
    assert!(!all.is_empty(), "no giant got moons");
    assert!(captures > 0, "no ice giant captured a moon");
}

/// Definition: the rocky archetypes asked alone (#1297).
const ROCKY: [&str; 3] = ["earth-like", "mars-like", "super-earth"];

/// Definition: a massive impact moon, q above Earth-Moon's 0.0123 / 2,
/// the lower edge of the massive law (0.0062, #1297).
const MASSIVE_Q: f64 = 0.0062;

/// Definition: the metres of one astronomical unit (IAU 2012) and of one
/// Earth radius (IAU 2015 nominal equatorial), to express a moon's axis
/// in planet radii.
const AU_M: f64 = 1.495_978_707e11;
const EARTH_RADIUS_M: f64 = 6.378_1e6;

/// One rocky planet of the census: the impact moon's mass ratio and
/// axis in planet radii when it kept one, and the planet's day.
struct Rocky {
    name: String,
    radius: f64,
    moon: Option<(f64, f64)>,
    /// Debris and captured moons, and how many of them are retrograde.
    small: (usize, usize),
    day_hours: f64,
    state: &'static str,
}

fn rockies(label: &str, inputs: &Inputs) -> Vec<Rocky> {
    let generated = generate_with(inputs, Chain).unwrap_or_else(|e| panic!("{e}"));
    let n = generated.drawn.placements.len();
    let mut rockies = Vec::new();
    for (rank, timeline) in generated.timelines[1..=n].iter().enumerate() {
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            unreachable!("a planet timeline")
        };
        if matches!(
            state.class.value(),
            PlanetClass::IceGiant
                | PlanetClass::GasGiant
                | PlanetClass::HotJupiter
                | PlanetClass::MiniNeptune
                | PlanetClass::HotNeptune
        ) {
            continue;
        }
        let radius = state.bulk.radius.value().0;
        let mass = state.bulk.mass.value().0;
        // (q, a in planet radii, inclination in degrees) of each moon.
        let moons: Vec<(f64, f64, f64)> = generated
            .timelines
            .iter()
            .filter_map(|t| match (t.body.body, t.keyframes[0].state()) {
                (BodyPath::Moon { planet, .. }, BodyState::Planet(moon))
                    if planet as usize == rank =>
                {
                    Some((
                        moon.bulk.mass.value().0 / mass,
                        moon.orbit.semi_major_axis.value().0 * AU_M / (radius * EARTH_RADIUS_M),
                        moon.orbit.inclination.value().0,
                    ))
                }
                _ => None,
            })
            .collect();
        // The impact moon's q is at least 1e-3; debris stop at 1e-7 (#1297).
        let moon = moons
            .iter()
            .find(|(q, ..)| *q >= 1e-3)
            .map(|&(q, a, _)| (q, a));
        let small = moons.iter().filter(|(q, ..)| *q < 1e-3);
        let small = (
            small.clone().count(),
            small.filter(|(.., i)| *i > 90.0).count(),
        );
        rockies.push(Rocky {
            name: format!("{label} p{rank}"),
            radius,
            moon,
            small,
            day_hours: state.spin.rotation_period.value().0 * 24.0,
            state: match state.spin.state.value() {
                SpinState::Free => "Free",
                SpinState::Synchronous { .. } => "Synchronous",
                SpinState::Resonant { .. } => "Resonant",
                SpinState::Corotating { .. } => "Corotating",
                _ => "other",
            },
        });
    }
    rockies
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}

#[test]
#[ignore = "heavy: draws 32 free systems and 24 asked rocky planets with their moons"]
fn the_rocky_moons_census() {
    let mut all = Vec::new();
    for seed in FREE_SEEDS {
        all.extend(rockies(&format!("free {seed}"), &inputs(seed, None)));
    }
    for archetype in ROCKY {
        for seed in ASKED_SEEDS {
            let label = format!("{archetype} {seed}");
            all.extend(rockies(&label, &inputs(seed, Some(archetype))));
        }
    }
    println!("planet | R (R_earth) | moon | q | a/R_p | small moons (retro) | day (h) | spin");
    for r in &all {
        let (moon, q, axis) = r
            .moon
            .map_or(("no", f64::NAN, f64::NAN), |(q, a)| ("yes", q, a));
        println!(
            "{} | {:.2} | {moon} | {q:.4} | {axis:.1} | {} ({}) | {:.1} | {}",
            r.name, r.radius, r.small.0, r.small.1, r.day_hours, r.state
        );
    }
    let share = |count: usize| 100.0 * count as f64 / all.len().max(1) as f64;
    let with = all.iter().filter(|r| r.moon.is_some()).count();
    let massive = all
        .iter()
        .filter(|r| r.moon.is_some_and(|(q, _)| q >= MASSIVE_Q))
        .count();
    let corotating = all.iter().filter(|r| r.state == "Corotating").count();
    println!(
        "{} rocky planets: with a moon {:.1} %, massive {:.1} %, corotating {:.1} %",
        all.len(),
        share(with),
        share(massive),
        share(corotating)
    );
    let with_small = all.iter().filter(|r| r.small.0 > 0).count();
    let small: usize = all.iter().map(|r| r.small.0).sum();
    let retro: usize = all.iter().map(|r| r.small.1).sum();
    println!(
        "debris or captured moons: {:.1} % of planets, {small} moons, {retro} retrograde",
        share(with_small)
    );
    let day = |moon: bool| {
        median(
            all.iter()
                .filter(|r| r.moon.is_some() == moon)
                .map(|r| r.day_hours)
                .collect(),
        )
    };
    println!(
        "median day: {:.1} h with a moon, {:.1} h without",
        day(true),
        day(false)
    );
}

/// Definition: the seven moon archetypes (#1095), each with its host,
/// and its mass in M_earth, axis in host radii and eccentricity ranges,
/// as `system::archetype`'s table (legacy-final's, see its sources).
type MoonRange = (&'static str, &'static str, [(f64, f64); 3]);
const MOON_ARCHETYPES: [MoonRange; 7] = [
    (
        "io-like",
        "jupiter-like",
        [(0.014, 0.016), (5.8, 6.0), (0.004, 0.005)],
    ),
    (
        "europa-like",
        "jupiter-like",
        [(0.007, 0.009), (9.0, 10.0), (0.008, 0.01)],
    ),
    (
        "ganymede-like",
        "jupiter-like",
        [(0.022, 0.027), (14.0, 16.0), (0.001, 0.002)],
    ),
    (
        "callisto-like",
        "jupiter-like",
        [(0.016, 0.020), (25.0, 28.0), (0.005, 0.01)],
    ),
    (
        "titan-like",
        "saturn-like",
        [(0.0225, 0.0225), (18.0, 22.0), (0.02, 0.03)],
    ),
    (
        "triton-like",
        "neptune-like",
        [(0.003, 0.004), (13.0, 15.0), (0.0, 0.0001)],
    ),
    (
        "enceladus-like",
        "saturn-like",
        [(1.6e-5, 2.0e-5), (3.9, 4.0), (0.004, 0.005)],
    ),
];

/// Definition: the seeds of the asked moons, 1 to 8.
const MOON_SEEDS: std::ops::RangeInclusive<u64> = 1..=8;

fn asked(seed: u64, ids: &[&'static str]) -> Inputs {
    Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: ids
                .iter()
                .map(|id| (ArchetypeId(Code::of(id)), 1))
                .collect::<BTreeMap<_, _>>(),
        }),
    }
}

/// The timeline of the moon placed for the archetype `id`: moon timelines
/// follow the planets', in `drawn.moons`' order.
fn asked_moon<'a>(generated: &'a Generated, id: &str) -> Option<&'a Timeline> {
    let k = generated.drawn.moons.iter().position(|m| {
        m.trial
            .archetype
            .as_ref()
            .is_some_and(|a| a.0.as_str() == id)
    })?;
    Some(&generated.timelines[1 + generated.drawn.placements.len() + k])
}

/// Every number under the `value` of the nodes coded `code`, in `json`.
fn leaf_numbers(json: &serde_json::Value, code: &str, out: &mut Vec<f64>) {
    match json {
        serde_json::Value::Object(map) => {
            if map.get("code").and_then(|c| c.as_str()) == Some(code) {
                let mut numbers = Vec::new();
                numbers_in(map.get("value"), &mut numbers);
                out.extend(numbers.into_iter().take(1));
            }
            map.values().for_each(|v| leaf_numbers(v, code, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| leaf_numbers(v, code, out)),
        _ => {}
    }
}

/// The `origin` of every node of `json` whose code is `code`.
fn leaf_origins(json: &serde_json::Value, code: &str, out: &mut Vec<serde_json::Value>) {
    match json {
        serde_json::Value::Object(map) => {
            if map.get("code").and_then(|c| c.as_str()) == Some(code) {
                out.extend(map.get("origin").cloned());
            }
            map.values().for_each(|v| leaf_origins(v, code, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| leaf_origins(v, code, out)),
        _ => {}
    }
}

fn numbers_in(json: Option<&serde_json::Value>, out: &mut Vec<f64>) {
    match json {
        Some(serde_json::Value::Number(n)) => out.extend(n.as_f64()),
        Some(serde_json::Value::Object(map)) => map.values().for_each(|v| numbers_in(Some(v), out)),
        Some(serde_json::Value::Array(items)) => {
            items.iter().for_each(|v| numbers_in(Some(v), out))
        }
        _ => {}
    }
}

/// Calibration: the most air an asked Callisto keeps, bar (the user's
/// choice, 2026-12-30, #658), over the 0.030 of the highest of seeds 1 to 8.
/// The real one has an exosphere of CO2, 8e14 molecules per cm2 (Carlson 1999,
/// doi:10.1126/science.283.5403.820, as quoted by Sinclair & Wyatt 2022).
const CALLISTO_AIR_MAX: f64 = 0.1;

/// The failures of one request of moon archetypes: for each id, a moon
/// of the table's ranges round a planet, with a radiogenic leaf of 0 dex,
/// an inclination above 90 degrees for `triton-like`, and an ice lid for it
/// and `enceladus-like`, and little air for `callisto-like`; all the moons
/// of one request round the same planet.
fn check_asked(seed: u64, ids: &[&'static str]) -> Vec<String> {
    let mut failures = Vec::new();
    let generated = match generate_with(&asked(seed, ids), Chain) {
        Ok(generated) => generated,
        Err(e) => return vec![format!("seed {seed} {ids:?}: error {e:?}")],
    };
    let mut hosts = Vec::new();
    for id in ids {
        let (_, host, [mass, axis, ecc]) = MOON_ARCHETYPES.iter().find(|m| m.0 == *id).unwrap();
        let Some(timeline) = asked_moon(&generated, id) else {
            failures.push(format!("seed {seed} {id}: no moon placed for it"));
            continue;
        };
        let (BodyPath::Moon { planet, .. }, BodyState::Planet(state)) =
            (timeline.body.body, timeline.keyframes[0].state())
        else {
            failures.push(format!("seed {seed} {id}: its timeline is no moon's"));
            continue;
        };
        let giant_placement = &generated.drawn.placements[planet as usize];
        if giant_placement
            .trial
            .archetype
            .as_ref()
            .map(|a| a.0.as_str())
            != Some(*host)
        {
            failures.push(format!("seed {seed} {id}: its host is not a {host}"));
        }
        let BodyState::Planet(giant) =
            generated.timelines[1 + planet as usize].keyframes[0].state()
        else {
            failures.push(format!("seed {seed} {id}: its host is no planet"));
            continue;
        };
        let radius = giant.bulk.radius.value().0 * EARTH_RADIUS_M / AU_M;
        let m = state.bulk.mass.value().0;
        let a = state.orbit.semi_major_axis.value().0 / radius;
        let e = state.orbit.eccentricity.value().get();
        let within = |x: f64, (low, high): (f64, f64)| {
            x >= low * (1.0 - 1e-9) - 1e-12 && x <= high * (1.0 + 1e-9) + 1e-12
        };
        if !(within(m, *mass) && within(a, *axis) && within(e, *ecc)) {
            failures.push(format!(
                "seed {seed} {id}: mass {m}, axis {a} radii, eccentricity {e} outside the table's ranges"
            ));
        }
        hosts.push(planet);
        let mut leaves = Vec::new();
        let json = serde_json::to_value(timeline).unwrap();
        leaf_numbers(&json, "planet.radiogenic-abundance", &mut leaves);
        if leaves.is_empty() || leaves.iter().any(|v| *v != 0.0) {
            failures.push(format!("seed {seed} {id}: radiogenic leaves {leaves:?}"));
        }
        // Pinned by the archetype, so an input, not a draw.
        let input =
            serde_json::to_value(timeline::Origin::Leaf(timeline::Provenance::Input)).unwrap();
        let mut origins = Vec::new();
        leaf_origins(&json, "planet.radiogenic-abundance", &mut origins);
        if origins.is_empty() || origins.iter().any(|o| *o != input) {
            failures.push(format!("seed {seed} {id}: radiogenic origins {origins:?}"));
        }
        let i = state.orbit.inclination.value().0;
        if *id == "triton-like" && i <= 90.0 {
            failures.push(format!("seed {seed} {id}: inclination {i} degrees"));
        }
        // The system's ice crust test (Wiki study 58): the world lays their
        // ground as ice on this unit alone (#1604). Ganymede and Europa are
        // `asked_moon_terrain`'s.
        let lid = state.surface.as_ref().is_some_and(|s| {
            let mut units = s.terrain.units.iter();
            units.any(|u| *u.renewal.value() == Renewal::IceLid)
        });
        if matches!(*id, "triton-like" | "enceladus-like") && !lid {
            failures.push(format!("seed {seed} {id}: no ice lid"));
        }
        let air = state.surface.as_ref().and_then(|s| s.atmosphere.as_ref());
        let pressure = air.map_or(0.0, |a| a.surface_pressure.value().0);
        println!("seed {seed} {id}: {pressure:.2e} bar");
        if *id == "callisto-like" && pressure >= CALLISTO_AIR_MAX {
            failures.push(format!("seed {seed} {id}: {pressure} bar of air"));
        }
    }
    if hosts.windows(2).any(|w| w[0] != w[1]) {
        failures.push(format!(
            "seed {seed} {ids:?}: moons round several planets {hosts:?}"
        ));
    }
    failures
}

#[test]
#[ignore = "heavy: draws 7 moon archetypes over 8 seeds"]
fn asked_moon_archetypes() {
    let mut failures = Vec::new();
    for seed in MOON_SEEDS {
        for (id, ..) in MOON_ARCHETYPES {
            failures.extend(check_asked(seed, &[id]));
        }
        failures.extend(check_asked(
            seed,
            &["io-like", "europa-like", "ganymede-like"],
        ));
    }
    for failure in &failures {
        println!("{failure}");
    }
    assert!(failures.is_empty(), "{} failures", failures.len());
}

/// Source: Titan's surface temperature, 93.65 K (Fulchignoni et al. 2005,
/// Nature 438, 785, doi:10.1038/nature04314), and the window of
/// `titan_has_its_seas` in the `system` crate, 8 K round 94 K (a test
/// choice there, private to that crate).
const TITAN_SURFACE_K: (f64, f64) = (94.0, 8.0);

/// Definition: the methane in the air an asked Titan keeps, over 0.01 bar:
/// the floor of `titan_keeps_its_methane` in the `system` crate (legacy's
/// bound, private to that crate).
const TITAN_AIR_METHANE_MIN: f64 = 0.01;

/// #1372: an asked Titan keeps the methane it aims at whatever metallicity and
/// flux its host draws: a hydrocarbon world (its seas need a stock over
/// what the air holds), at Titan's temperature, with methane in its air,
/// at Titan's surface pressure within 1 % (#1441), its methane and pressure
/// targets reached.
#[test]
#[ignore = "heavy: draws 8 asked Titan systems with their moons"]
fn an_asked_titan_keeps_its_methane_in_its_system() {
    let mut failures = Vec::new();
    for seed in MOON_SEEDS {
        let generated = generate_with(&asked(seed, &["titan-like"]), Chain).unwrap();
        let timeline = asked_moon(&generated, "titan-like").unwrap();
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            panic!("seed {seed}: no planet state");
        };
        let surface = state.surface.as_ref().expect("a surface");
        let air = surface.atmosphere.as_ref().expect("an atmosphere");
        let kelvin = surface.climate.surface_temperature.value().0;
        let methane = air.partial.get(&Gas::Ch4).map_or(0.0, |p| p.value().0);
        let pressure = air.surface_pressure.value().0;
        if *state.class.value() != PlanetClass::HydrocarbonWorld {
            failures.push(format!("seed {seed}: class {:?}", state.class.value()));
        }
        if (kelvin - TITAN_SURFACE_K.0).abs() > TITAN_SURFACE_K.1 {
            failures.push(format!("seed {seed}: {kelvin} K"));
        }
        if methane <= TITAN_AIR_METHANE_MIN {
            failures.push(format!("seed {seed}: methane {methane} bar"));
        }
        if (pressure / TITAN_SURFACE_PRESSURE.0 - 1.0).abs() > 0.01 {
            failures.push(format!("seed {seed}: air {pressure} bar"));
        }
        let targets: Vec<_> = state.targets.iter().map(|t| *t.value()).collect();
        if targets != [TargetOutcome::Reached, TargetOutcome::Reached] {
            failures.push(format!("seed {seed}: targets {targets:?}"));
        }
    }
    for failure in &failures {
        println!("{failure}");
    }
    assert!(failures.is_empty(), "{} failures", failures.len());
}

/// #1441: round a 0.5 M☉ star the escape takes nearly all the air, so the
/// search stops at `AMMONIA_FACTOR_MAX` rather than invent an inventory:
/// both targets `unreachable`, the NH3 scatter at the cap.
#[test]
#[ignore = "heavy: draws an asked Titan system round a 0.5 M☉ star"]
fn an_asked_titan_round_a_dim_star_stops_at_the_ammonia_cap() {
    let mut inputs = asked(1, &["titan-like"]);
    let Request::System(request) = &mut inputs.request else {
        unreachable!("asked makes a system request");
    };
    request.host_mass = Some(SolarMass(0.5));
    let generated = generate_with(&inputs, Chain).unwrap();
    let timeline = asked_moon(&generated, "titan-like").unwrap();
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        panic!("no planet state");
    };
    let mut scatter = Vec::new();
    let json = serde_json::to_value(timeline).unwrap();
    leaf_numbers(&json, "planet.volatiles.scatter.nh3", &mut scatter);
    let targets: Vec<_> = state.targets.iter().map(|t| *t.value()).collect();
    assert_eq!(
        targets,
        [TargetOutcome::Unreachable, TargetOutcome::Unreachable]
    );
    assert_eq!(scatter, [AMMONIA_FACTOR_MAX.log10()]);
}

/// The terrain units of the asked moon `id` at `seed`, with its age in Gyr.
fn moon_terrain(seed: u64, id: &'static str) -> (Vec<(Renewal, f64, f64)>, f64) {
    let generated = generate_with(&asked(seed, &[id]), Chain).unwrap();
    let timeline = asked_moon(&generated, id).unwrap();
    let BodyState::Planet(state) = timeline.keyframes[0].state() else {
        panic!("seed {seed} {id}: no planet state");
    };
    let surface = state.surface.as_ref().expect("a surface");
    let units = surface
        .terrain
        .units
        .iter()
        .map(|u| (*u.renewal.value(), u.share.value().get(), u.age.value().0))
        .collect();
    (units, state.age.value().0)
}

/// Asks `id` alone over the seeds, prints each one's tidal heat and shell,
/// and fails for a seed whose moon has no ice shell over an ocean.
fn check_asked_ocean(id: &'static str) {
    let mut failures = Vec::new();
    for seed in MOON_SEEDS {
        let generated = generate_with(&asked(seed, &[id]), Chain).unwrap();
        let timeline = asked_moon(&generated, id).unwrap();
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            panic!("seed {seed}: no planet state");
        };
        let heat = state.heat.tidal.value().0;
        let shell = state
            .surface
            .as_ref()
            .and_then(|s| s.ice_shell.as_ref())
            .map(|s| s.value().clone());
        println!("seed {seed} {id}: heat {heat:.3e} W, shell {shell:?}");
        if !shell
            .as_ref()
            .is_some_and(|s| s.thickness.0 > 0.0 && s.ocean.0 > 0.0)
        {
            failures.push(format!("seed {seed}: no ocean, shell {shell:?}"));
        }
    }
    for failure in &failures {
        println!("{failure}");
    }
    assert!(failures.is_empty(), "{} failures", failures.len());
}

/// #1371, in the whole system: an asked Enceladus has an ice shell over an
/// ocean, whatever heavier moon is drawn inside it (study risk F5: it
/// lowers the host's locked `k2/Q`). Prints each seed's heat and shell.
#[test]
#[ignore = "heavy: draws 8 asked Enceladus systems with their moons"]
fn an_asked_enceladus_has_an_ocean_in_its_system() {
    check_asked_ocean("enceladus-like");
}

/// #1462: an asked Europa has an ocean under an ice shell, inside its
/// host's ice line too. Its thickness against Juno's:
/// `docs/science/planet-interiors.md`.
#[test]
#[ignore = "heavy: draws 8 asked Europa systems with their moons"]
fn an_asked_europa_has_an_ocean_in_its_system() {
    check_asked_ocean("europa-like");
}

/// The legacy surface-age checks of the Galilean moons (`ganymede_has_grooved_terrain`,
/// `callisto_has_one_old_unit`, `europa_and_io_stay_young`), with the
/// tidal episode of a Laplace chain (#965): Ganymede two units, Callisto
/// one old, Europa young, Io not an episode; a Ganymede with a liquid
/// cycle is skipped and printed (#1361). Also prints how many drawn
/// icy moons carry an episode (legacy: 58 of 449, 13 %).
#[test]
#[ignore = "heavy: draws 4 moon archetypes over 8 seeds"]
fn asked_moon_terrain() {
    let mut failures = Vec::new();
    for seed in MOON_SEEDS {
        let (units, age) = moon_terrain(seed, "ganymede-like");
        match units.as_slice() {
            // An asked Ganymede can keep air and a liquid cycle, which renews
            // its surface before any ice lid (#1361): skipped, printed.
            [(Renewal::LiquidCycle, ..)] => {
                println!("seed {seed} ganymede-like: a liquid cycle, skipped (#1361)");
            }
            // A weak tide leaves the lid the larger unit, so either order.
            [
                (Renewal::TidalEpisode, share, episode),
                (Renewal::IceLid, _, other),
            ]
            | [
                (Renewal::IceLid, _, other),
                (Renewal::TidalEpisode, share, episode),
            ] => {
                if !(0.4..=0.8).contains(share)
                    || (episode - TIDAL_EPISODE_AGE_SHARE * age).abs() > 1e-9 * age
                    || *other < 0.65 * age
                {
                    failures.push(format!("seed {seed} ganymede-like: {units:?} of {age}"));
                }
            }
            _ => failures.push(format!("seed {seed} ganymede-like: {units:?}")),
        }
        let (units, age) = moon_terrain(seed, "callisto-like");
        match units.as_slice() {
            [(_, _, old)] if *old >= 0.65 * age => {}
            _ => failures.push(format!("seed {seed} callisto-like: {units:?} of {age}")),
        }
        let (units, _) = moon_terrain(seed, "europa-like");
        match units.as_slice() {
            [(Renewal::IceLid, _, young)] if *young < 0.3 => {}
            _ => failures.push(format!("seed {seed} europa-like: {units:?}")),
        }
        let (units, _) = moon_terrain(seed, "io-like");
        if units.len() != 1 || units[0].0 == Renewal::TidalEpisode {
            failures.push(format!("seed {seed} io-like: {units:?}"));
        }
    }
    let (mut icy, mut episodes) = (0, 0);
    for seed in FREE_SEEDS {
        let generated = generate_with(&inputs(seed, None), Chain).unwrap();
        for t in &generated.timelines {
            let BodyState::Planet(state) = t.keyframes[0].state() else {
                continue;
            };
            if !matches!(t.body.body, BodyPath::Moon { .. }) {
                continue;
            }
            let Some(surface) = &state.surface else {
                continue;
            };
            let kinds: Vec<_> = surface
                .terrain
                .units
                .iter()
                .map(|u| *u.renewal.value())
                .collect();
            if kinds.contains(&Renewal::IceLid) {
                icy += 1;
                episodes += kinds.contains(&Renewal::TidalEpisode) as u32;
            }
        }
    }
    println!("{episodes} of {icy} drawn icy moons carry a tidal episode");
    for failure in &failures {
        println!("{failure}");
    }
    assert!(failures.is_empty(), "{} failures", failures.len());
}
