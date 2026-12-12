use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::place::{Filled, MAX_PLANETS, Rules, System, fill_family, place, probe_mass, recheck};
use super::*;
use crate::ArchetypeId;
use crate::families::table::SLOT_TRIES;
use crate::families::tests::placed as test_planet;
use crate::families::{COMPACT_OUTER_EDGE, Counts, FamilyContext, Placed};
use crate::inputs::{BodyRequest, INPUTS_SCHEMA, SystemRequest};
use crate::planet::InteriorError;
use crate::sources::{Light, light};
use crate::spin;
use crate::star::Star;
use crate::{Classified, Classify, Formation, Trial, TrialOutcome};
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::envelope::EnvelopeError;
use science::giants::GiantError;
use science::orbit::{self, Pair, TWO_PLANET_FLOOR};
use science::structure::StructureError;
use science::units::{Dex, EarthMass, EarthRadius, KilogramPerCubicMetre, SolarMass};
use science::units::{Fraction, FractionOutOfRange};
use timeline::{Code, ContractError, NodeValue, Origin, PlanetClass, Provenance, Trace, Traced};

const FAMILIES: [Family; 5] = [
    Family::Compact,
    Family::SolarLike,
    Family::HotJupiter,
    Family::EccentricGiants,
    Family::Sparse,
];

use crate::stand_in::classify as model;

fn system_inputs(seed: u64) -> Inputs {
    Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: BTreeMap::new(),
        }),
    }
}

#[test]
fn a_drawn_system_carries_its_star() {
    let inputs = Inputs {
        present: Some(Gyr(4.57)),
        request: Request::System(SystemRequest {
            host_mass: Some(SolarMass(1.0)),
            metallicity: Some(Dex(0.0)),
            archetypes: BTreeMap::new(),
        }),
        ..system_inputs(7)
    };
    let drawn = draw_with(&inputs, &mut Trace::new(), model).unwrap();
    let expected = star::star(
        Some(SolarMass(1.0)),
        crate::star::CLASSES,
        Some(Dex(0.0)),
        Some(Gyr(4.57)),
        Seed::new(7),
        &mut Trace::new(),
    )
    .unwrap();
    assert_eq!(drawn.star.mass.value(), expected.state.mass.value());
    assert_eq!(drawn.star.radius.value(), expected.state.radius.value());
    assert_eq!(
        drawn.star.luminosity.value(),
        expected.state.luminosity.value()
    );
    assert_eq!(drawn.age.value(), expected.age.value());
    assert_eq!(drawn.seed, Seed::new(7));
}

#[test]
fn the_system_number_is_in_range() {
    for seed in 0..1000 {
        let drawn = draw_with(&system_inputs(seed), &mut Trace::new(), model).unwrap();
        let number = drawn.designation.system.get();
        assert!((10_000..=99_999).contains(&number), "{number}");
    }
}

#[test]
fn a_body_request_is_refused() {
    let inputs = Inputs {
        request: Request::Body(BodyRequest {
            host_mass: None,
            metallicity: None,
            archetype: None,
        }),
        ..system_inputs(1)
    };
    assert_eq!(
        draw_with(&inputs, &mut Trace::new(), model).unwrap_err(),
        SystemError::BodyRequestNotDrawn
    );
}

fn id(text: &str) -> ArchetypeId {
    ArchetypeId(Code::new(text.to_owned()).unwrap())
}

fn asked(items: &[(&str, u32)]) -> BTreeMap<ArchetypeId, u32> {
    items
        .iter()
        .map(|&(name, count)| (id(name), count))
        .collect()
}

fn asking(seed: u64, items: &[(&str, u32)]) -> Inputs {
    Inputs {
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: asked(items),
        }),
        ..system_inputs(seed)
    }
}

/// A star of `host` M☉, its light, the context of a forced `family`,
/// drawn on the streams `draw_with` uses, and the trace holding the star.
pub(super) fn parts(seed: u64, host: f64, family: Family) -> (Star, Light, FamilyContext, Trace) {
    let seed = Seed::new(seed);
    let mut trace = Trace::new();
    let star = star::star(
        Some(SolarMass(host)),
        crate::star::CLASSES,
        None,
        None,
        seed,
        &mut trace,
    )
    .unwrap();
    let light = light(&star).unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(seed.derive("family").get());
    let ctx = FamilyContext::draw(family, &star.state, &mut rng);
    (star, light, ctx, trace)
}

/// Places `asked` and the family's slots on a copy of the star's trace.
fn run(
    seed: u64,
    parts: &(Star, Light, FamilyContext, Trace),
    asked: &BTreeMap<ArchetypeId, u32>,
    classify: &impl Classify,
) -> Result<Vec<Placed>, SystemError> {
    run_traced(seed, parts, asked, classify).map(|(placed, ..)| placed)
}

/// The placed planets, the failed tries and the trace that holds them.
type Run = (Vec<Placed>, Vec<Traced<Code>>, Trace);

/// [`run`], keeping the failed tries and the trace that holds them.
fn run_traced(
    seed: u64,
    (star, light, ctx, trace): &(Star, Light, FamilyContext, Trace),
    asked: &BTreeMap<ArchetypeId, u32>,
    classify: &impl Classify,
) -> Result<Run, SystemError> {
    let system = System {
        star,
        light,
        ctx,
        seed: Seed::new(seed),
    };
    let mut trace = trace.clone();
    let (placed, failed) = place(&system, asked, &mut trace, classify)?;
    Ok((placed, failed, trace))
}

fn axis(planet: &Placed) -> f64 {
    planet.trial.orbit.semi_major_axis.value().0
}

fn pair(planet: &Placed) -> Pair {
    Pair {
        mass: *planet.trial.mass.value(),
        a: *planet.trial.orbit.semi_major_axis.value(),
        e: *planet.trial.orbit.eccentricity.value(),
    }
}

/// No periapsis inside the star or the Roche floor (twice the formed
/// giant's for a gas giant, the kept body's otherwise), every e below 1,
/// every pair at 2√3 or more, sorted by axis.
fn assert_valid(placed: &[Placed], ctx: &FamilyContext, what: &str) {
    for planet in placed {
        let e = planet.trial.orbit.eccentricity.value().get();
        assert!(e < 1.0, "{what}: e {e}");
        let periapsis = axis(planet) * (1.0 - e);
        let formed = planet.outcome.formation;
        let (density, factor) = if formed.giant {
            (formed.mean_density, 2.0)
        } else {
            (planet.outcome.mean_density, 1.0)
        };
        let roche = orbit::semi_major_axis(orbit::roche_period(density), ctx.host).0;
        assert!(periapsis >= ctx.stellar_radius.0, "{what}: inside the star");
        assert!(
            periapsis >= factor * roche,
            "{what}: inside the Roche floor"
        );
    }
    for (i, inner) in placed.iter().enumerate() {
        for outer in &placed[i + 1..] {
            let delta = orbit::mutual_hill_spacing(pair(inner), pair(outer), ctx.host);
            assert!(delta >= TWO_PLANET_FLOOR, "{what}: Δ {delta}");
        }
    }
    assert!(
        placed.windows(2).all(|w| axis(&w[0]) <= axis(&w[1])),
        "{what}: not sorted"
    );
}

/// Draws every family on every host for `seeds` seeds and checks each
/// system; returns the axis ratios of adjacent cold giants (gas or ice
/// giants, in order of distance) and the largest axis scaled to the Sun's
/// ice line (`a × 2.7 au / ice line`), of every planet and of the giants,
/// then the number of compact planets, their longest period (d) and their
/// largest scaled axis.
fn every_family_on_every_host(seeds: u64) -> (Vec<f64>, f64, f64, usize, f64, f64) {
    let mut small_compact = 0_usize;
    let (mut compact, mut longest, mut widest_compact) = (0_usize, 0.0_f64, 0.0_f64);
    let (mut ratios, mut widest, mut widest_giant) = (Vec::new(), 0.0_f64, 0.0_f64);
    for host in [0.08, 0.3, 0.8, 1.0, 2.0, 8.0] {
        for family in FAMILIES {
            for seed in 0..seeds {
                let parts = parts(seed, host, family);
                let what = format!("{host} M☉, {family}, seed {seed}");
                let placed = run(seed, &parts, &BTreeMap::new(), &model)
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
                assert_valid(&placed, &parts.2, &what);
                if family == Family::Compact {
                    assert!(
                        placed
                            .iter()
                            .all(|p| p.trial.orbit.period.value().0 <= COMPACT_OUTER_EDGE.0),
                        "{what}: past the compact edge"
                    );
                    if host == 0.08 {
                        small_compact += placed.len();
                    }
                    compact += placed.len();
                    for p in &placed {
                        longest = longest.max(p.trial.orbit.period.value().0);
                        widest_compact = widest_compact.max(axis(p) * 2.7 / parts.2.ice_line.0);
                    }
                }
                let scale = 2.7 / parts.2.ice_line.0;
                widest = placed
                    .iter()
                    .map(|p| axis(p) * scale)
                    .fold(widest, f64::max);
                // No drawn giant past Fulton's support, 30 au scaled.
                assert!(
                    placed
                        .iter()
                        .filter(|p| p.outcome.class == PlanetClass::GasGiant)
                        .all(|p| axis(p) * scale <= 30.0 * (1.0 + 1e-12)),
                    "{what}: past the outer support"
                );
                let giants: Vec<f64> = placed
                    .iter()
                    .filter(|p| {
                        matches!(
                            p.outcome.class,
                            PlanetClass::GasGiant | PlanetClass::IceGiant
                        )
                    })
                    .map(axis)
                    .collect();
                ratios.extend(giants.windows(2).map(|w| w[1] / w[0]));
                widest_giant = giants
                    .iter()
                    .map(|a| a * scale)
                    .fold(widest_giant, f64::max);
            }
        }
    }
    assert!(small_compact > 0, "no compact planet around 0.08 M☉");
    (
        ratios,
        widest,
        widest_giant,
        compact,
        longest,
        widest_compact,
    )
}

#[test]
fn every_family_draws_on_every_host() {
    every_family_on_every_host(20);
}

/// Prints the median axis ratio of adjacent cold giants (Rosenthal et al.
/// 2023 peak near 3) and the largest scaled axis, for the record.
#[test]
#[ignore = "heavy: full grid"]
fn every_family_draws_on_every_host_full_grid() {
    let (mut ratios, widest, widest_giant, compact, longest, widest_compact) =
        every_family_on_every_host(200);
    ratios.sort_by(f64::total_cmp);
    let median = ratios.get(ratios.len() / 2).copied().unwrap_or(f64::NAN);
    eprintln!(
        "adjacent giant pairs {}, median a2/a1 {median:.2}, largest a × 2.7 au / ice line {widest:.1} au (giants {widest_giant:.1} au); compact planets {compact}, longest compact period {longest:.1} d, largest compact a × 2.7 au / ice line {widest_compact:.1} au",
        ratios.len()
    );
}

#[test]
fn five_hot_jupiters_find_no_room() {
    let inputs = Inputs {
        request: Request::System(SystemRequest {
            host_mass: Some(SolarMass(1.0)),
            metallicity: None,
            archetypes: asked(&[("hot-jupiter", 5)]),
        }),
        ..system_inputs(3)
    };
    assert_eq!(
        draw_with(&inputs, &mut Trace::new(), model).unwrap_err(),
        SystemError::NoRoom {
            archetype: id("hot-jupiter")
        }
    );
}

#[test]
fn a_huge_count_is_refused_at_once() {
    let inputs = asking(1, &[("super-earth", 4_000_000_000)]);
    match draw_with(&inputs, &mut Trace::new(), model).unwrap_err() {
        SystemError::TooManyPlanets { count } => assert!(count >= 4_000_000_000, "{count}"),
        other => panic!("{other}"),
    }
}

#[test]
fn the_planet_cap_counts_asked_and_family_slots() {
    assert_eq!(MAX_PLANETS, 650);
    let mut parts = parts(1, 1.0, Family::Sparse);
    parts.2.counts = Counts {
        small: 0,
        giants: 0,
    };
    let refused = run(1, &parts, &asked(&[("hot-neptune", 650)]), &model);
    assert_eq!(
        refused.unwrap_err(),
        SystemError::TooManyPlanets { count: 650 }
    );
    parts.2.counts = Counts {
        small: 1,
        giants: 1,
    };
    let refused = run(1, &parts, &asked(&[("hot-neptune", 648)]), &model);
    assert_eq!(
        refused.unwrap_err(),
        SystemError::TooManyPlanets { count: 650 }
    );
    // 649 is below the cap: the slots run, and the super-Earths run out
    // of room long before the last one (the stand-in never reads a hot
    // Neptune, which `kept_classes` would refuse for its class).
    parts.2.counts = Counts {
        small: 0,
        giants: 0,
    };
    let tried = run(1, &parts, &asked(&[("super-earth", 649)]), &model);
    assert_eq!(
        tried.unwrap_err(),
        SystemError::NoRoom {
            archetype: id("super-earth")
        }
    );
}

#[test]
fn an_asked_planet_is_never_moved() {
    for seed in 0..5 {
        for name in ["earth-like", "super-earth"] {
            let mut seen = Vec::new();
            for family in FAMILIES {
                let parts = parts(seed, 1.0, family);
                let placed = run(seed, &parts, &asked(&[(name, 1)]), &model).unwrap();
                let planet = placed.iter().find(|p| p.asked == Some(id(name))).unwrap();
                seen.push((
                    planet.trial.mass.value().0,
                    axis(planet),
                    planet.trial.orbit.eccentricity.value().get(),
                ));
                if name == "earth-like" {
                    let luminosity = parts.0.state.luminosity.value().0;
                    assert_eq!(seen.last(), Some(&(1.0, luminosity.sqrt(), 0.017)));
                }
            }
            assert!(seen.windows(2).all(|w| w[0] == w[1]), "{name}: {seen:?}");
        }
    }
}

#[test]
fn an_earth_like_around_2_solar_masses_draws() {
    // The Sun's 4.57 Gyr is past a 2 M☉ star's main sequence: the date
    // is drawn for the asked host instead.
    let inputs = Inputs {
        request: Request::System(SystemRequest {
            host_mass: Some(SolarMass(2.0)),
            metallicity: None,
            archetypes: asked(&[("earth-like", 1)]),
        }),
        ..system_inputs(8)
    };
    let drawn = draw_with(&inputs, &mut Trace::new(), model).unwrap();
    assert!(
        drawn
            .placements
            .iter()
            .any(|p| p.trial.archetype == Some(id("earth-like")))
    );
}

#[test]
fn asked_values_are_inputs_and_drawn_ones_draws() {
    let mut trace = Trace::new();
    let (_, placed) = draw_system(&asking(2, &[("earth-like", 1)]), &mut trace, model).unwrap();
    assert!(placed.iter().any(|p| p.asked.is_some()));
    for planet in &placed {
        let expected = if planet.asked.is_some() {
            Provenance::Input
        } else {
            Provenance::Drawn
        };
        let origin = &trace.node(planet.trial.mass.node()).unwrap().origin;
        assert_eq!(origin, &Origin::Leaf(expected));
    }
}

#[test]
fn an_asked_eccentricity_is_an_input_only_when_the_archetype_gives_one() {
    // hot-jupiter is the one archetype without an eccentricity range; a
    // seed may find no room for both planets, so every seed that does is
    // checked.
    let mut checked = 0;
    for seed in 0..8 {
        let mut trace = Trace::new();
        let inputs = asking(seed, &[("earth-like", 1), ("hot-jupiter", 1)]);
        let Ok((_, placed)) = draw_system(&inputs, &mut trace, model) else {
            continue;
        };
        let origin = |name: &str| {
            let planet = placed.iter().find(|p| p.asked == Some(id(name))).unwrap();
            trace
                .node(planet.trial.orbit.eccentricity.node())
                .unwrap()
                .origin
                .clone()
        };
        assert_eq!(origin("earth-like"), Origin::Leaf(Provenance::Input));
        assert_eq!(origin("hot-jupiter"), Origin::Leaf(Provenance::Drawn));
        checked += 1;
    }
    assert!(checked > 0);
}

#[test]
fn an_insolation_band_traces_its_flux_and_the_class_its_eccentric_trial() {
    let mut trace = Trace::new();
    let (_, placed) = draw_system(&asking(2, &[("earth-like", 1)]), &mut trace, model).unwrap();
    let earth = placed.iter().find(|p| p.asked.is_some()).unwrap();
    let from = |node| match &trace.node(node).unwrap().origin {
        Origin::Derived { from } => from.clone(),
        other => panic!("{other:?}"),
    };
    let code = |node| trace.node(node).unwrap().code.clone();
    // The axis comes from the asked flux (an input leaf) and the luminosity.
    let axis_causes = from(earth.trial.orbit.semi_major_axis.node());
    assert_eq!(code(axis_causes[0]), Code::of("system.draw.insolation"));
    assert_eq!(
        trace.node(axis_causes[0]).unwrap().origin,
        Origin::Leaf(Provenance::Input)
    );
    // The class cites the eccentric trial's flux, the one it was read on
    // (a classifier without a chain, #771).
    let class = (0..trace.len())
        .map(|i| serde_json::from_value(serde_json::json!(i)).unwrap())
        .find(|&node| {
            code(node) == Code::of("system.draw.class")
                && from(node).contains(&earth.trial.mass.node())
        })
        .expect("the class node of the earth-like");
    let causes = from(class);
    let final_flux = earth.trial.sources.primary().flux.node();
    assert!(causes.contains(&final_flux));
}

#[test]
fn the_solar_giants_can_be_asked_together() {
    let giants = ["jupiter-like", "saturn-like", "uranus-like", "neptune-like"];
    for seed in 0..10 {
        let inputs = asking(seed, &giants.map(|name| (name, 1)));
        let (_, placed) = draw_system(&inputs, &mut Trace::new(), model).unwrap();
        for name in giants {
            assert!(placed.iter().any(|p| p.asked == Some(id(name))), "{name}");
        }
    }
}

#[test]
fn a_sparse_system_may_be_empty() {
    let mut parts = parts(4, 1.0, Family::Sparse);
    parts.2.counts = Counts {
        small: 0,
        giants: 0,
    };
    assert!(run(4, &parts, &BTreeMap::new(), &model).unwrap().is_empty());
    let empty = (0..500).find_map(|seed| {
        let (drawn, placed) = draw_system(&system_inputs(seed), &mut Trace::new(), model).unwrap();
        (drawn.family == Family::Sparse && placed.is_empty()).then_some(drawn)
    });
    let drawn = empty.expect("an empty sparse system among 500 seeds");
    assert!(drawn.placements.is_empty());
}

#[test]
fn a_hot_jupiter_clears_its_neighbourhood() {
    let mut hot = 0;
    for seed in 0..20 {
        for request in [asked(&[]), asked(&[("mini-neptune", 1)])] {
            let parts = parts(seed, 1.0, Family::HotJupiter);
            let placed = run(seed, &parts, &request, &model).unwrap();
            let zone = parts.2.ice_line.0 / 2.7;
            let hot_jupiters = placed
                .iter()
                .filter(|p| p.outcome.class == PlanetClass::HotJupiter)
                .count();
            hot += hot_jupiters;
            if hot_jupiters > 0 {
                let inside = placed.iter().filter(|p| axis(p) < zone).count();
                assert_eq!(inside, hot_jupiters, "seed {seed}");
            }
            if !request.is_empty() {
                // The asked mini-Neptune sits inside the zone: no hot Jupiter.
                assert_eq!(hot_jupiters, 0, "seed {seed}");
            }
        }
    }
    assert!(hot > 0, "no hot Jupiter drawn");
}

/// The system mass and the `ln M` of the planets of a compact system.
fn ln_masses(
    seed: u64,
    classify: impl Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>,
) -> (f64, Vec<f64>) {
    let parts = parts(seed, 1.0, Family::Compact);
    let placed = run(seed, &parts, &BTreeMap::new(), &classify).unwrap();
    let masses = placed.iter().map(|p| p.trial.mass.value().0.ln()).collect();
    (parts.2.system_mass.0, masses)
}

fn variance(values: &[f64]) -> f64 {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64
}

#[test]
fn compact_planets_have_similar_masses() {
    let systems: Vec<Vec<f64>> = (0..60)
        .map(|seed| ln_masses(seed, model).1)
        .filter(|masses| masses.len() >= 2)
        .collect();
    let within = systems.iter().map(|m| variance(m)).sum::<f64>() / systems.len() as f64;
    let across = variance(&systems.concat());
    assert!(within < 0.5 * across, "within {within}, across {across}");
    assert!(within > 0.0, "no scatter at all");
}

#[test]
fn a_flat_model_keeps_compact_planets_at_the_system_mass() {
    let flat = |trial: &Trial, trace: &Trace| {
        model(trial, trace).map(|outcome| TrialOutcome {
            radius: EarthRadius(1.0),
            ..outcome
        })
    };
    for seed in 0..10 {
        let (mass, masses) = ln_masses(seed, flat);
        assert!(masses.iter().all(|&m| m == mass.ln()), "seed {seed}");
    }
}

#[test]
fn the_slope_probe_stays_inside_one_envelope_regime() {
    let probe = |m: f64| probe_mass(EarthMass(m)).map(|m| m.0);
    assert_eq!(probe(3.0), Some(3.0 * 1.1));
    assert_eq!(probe(5.0), Some(5.0 * 1.1));
    assert_eq!(probe(4.8), Some(4.8 / 1.1));
    assert_eq!(probe(29.0), Some(29.0 / 1.1));
    assert_eq!(probe(0.095), Some(0.095 / 1.1));
}

#[test]
fn a_classifier_error_on_an_asked_planet_propagates() {
    let failing = |trial: &Trial, trace: &Trace| match trial.archetype {
        Some(_) => Err(SystemError::Contract(ContractError::NoSource)),
        None => model(trial, trace),
    };
    let inputs = asking(5, &[("earth-like", 1)]);
    assert_eq!(
        draw_with(&inputs, &mut Trace::new(), failing).unwrap_err(),
        SystemError::Contract(ContractError::NoSource)
    );
}

/// One error per domain-edge code (#1101): the planet model's tables
/// or fits end there, and the draw spends the try.
fn domain_edges() -> [SystemError; 4] {
    [
        SystemError::Planet(InteriorError::Giant(GiantError::OutOfTable {
            mass: EarthMass(110.0),
            core: EarthMass(85.0),
        })),
        SystemError::Planet(InteriorError::Envelope(EnvelopeError::OutOfTable {
            mass: EarthMass(25.0),
            envelope: Fraction::new(0.6).unwrap(),
        })),
        SystemError::Planet(InteriorError::NoHeavyMassRange(400.0)),
        SystemError::Planet(InteriorError::NoEnvelope),
    ]
}

/// Errors that are not at the model's domain edge: a contract
/// violation, a massless structure, a fraction out of range.
fn bugs() -> [SystemError; 3] {
    [
        SystemError::Contract(ContractError::NoSource),
        SystemError::Planet(InteriorError::Structure(StructureError::NoMass)),
        SystemError::Planet(InteriorError::NotAFraction(FractionOutOfRange(1.5))),
    ]
}

/// The code an error displays first.
fn code_of(error: &SystemError) -> String {
    let shown = error.to_string();
    shown.split(':').next().unwrap().to_owned()
}

/// The value a failed try reports and the codes and values of its
/// causes.
fn failed_try(trace: &Trace, node: &Traced<Code>) -> (String, Vec<(String, NodeValue)>) {
    let recorded = trace.node(node.node()).unwrap();
    assert_eq!(recorded.code.as_str(), "system.draw.failed-try");
    assert_eq!(recorded.value, NodeValue::Code(node.value().clone()));
    let Origin::Derived { from } = &recorded.origin else {
        panic!("a failed try is derived from its trial");
    };
    let causes = from
        .iter()
        .map(|id| {
            let cause = trace.node(*id).unwrap();
            (cause.code.as_str().to_owned(), cause.value.clone())
        })
        .collect();
    (node.value().as_str().to_owned(), causes)
}

/// The number a node value holds.
fn number(value: &NodeValue) -> f64 {
    match value {
        NodeValue::Number { value, .. } => *value,
        other => panic!("not a number: {other:?}"),
    }
}

/// A drawn slot whose group read meets a domain edge spends the try and
/// draws again: two slots spend their tries and stay empty, and each try
/// is recorded with its code, mass, axis and eccentricity (#1101).
#[test]
fn a_drawn_slot_spends_its_tries_then_stays_empty() {
    for edge in domain_edges() {
        let calls = Cell::new(0u32);
        let failing = |_: &Trial, _: &Trace| {
            calls.set(calls.get() + 1);
            Err(edge.clone())
        };
        let mut parts = parts(6, 1.0, Family::HotJupiter);
        parts.2.counts = Counts {
            small: 0,
            giants: 2,
        };
        let (placed, failed, trace) = run_traced(6, &parts, &BTreeMap::new(), &failing).unwrap();
        assert!(placed.is_empty());
        assert_eq!(calls.get(), 2 * SLOT_TRIES);
        assert_eq!(failed.len() as u32, 2 * SLOT_TRIES, "{edge}");
        let mut axes = Vec::new();
        for node in &failed {
            let (code, causes) = failed_try(&trace, node);
            assert_eq!(code, code_of(&edge));
            let codes: Vec<&str> = causes.iter().map(|(code, _)| code.as_str()).collect();
            assert_eq!(
                codes,
                [
                    "system.draw.mass",
                    "system.draw.semi-major-axis",
                    "system.draw.eccentricity"
                ]
            );
            // The circular trial's eccentricity, imposed at 0.
            assert_eq!(number(&causes[2].1), 0.0);
            axes.push(number(&causes[1].1));
        }
        axes.sort_by(f64::total_cmp);
        axes.dedup();
        assert!(axes.len() > 1, "every try draws its own axis");
    }
}

/// Any other error at a drawn slot's group read fails the system, at
/// the first try (#1101).
#[test]
fn a_drawn_slot_returns_a_bug_at_its_group_read() {
    for bug in bugs() {
        let calls = Cell::new(0u32);
        let failing = |_: &Trial, _: &Trace| {
            calls.set(calls.get() + 1);
            Err(bug.clone())
        };
        let mut parts = parts(6, 1.0, Family::HotJupiter);
        parts.2.counts = Counts {
            small: 0,
            giants: 2,
        };
        assert_eq!(run(6, &parts, &BTreeMap::new(), &failing).unwrap_err(), bug);
        assert_eq!(calls.get(), 1);
    }
}

/// An asked slot returns a domain-edge error as it returns any other:
/// it is never spent (#1101).
#[test]
fn an_asked_slot_returns_a_domain_edge() {
    for edge in domain_edges() {
        let failing = |trial: &Trial, trace: &Trace| match trial.archetype {
            Some(_) => Err(edge.clone()),
            None => model(trial, trace),
        };
        let inputs = asking(5, &[("earth-like", 1)]);
        assert_eq!(
            draw_with(&inputs, &mut Trace::new(), failing).unwrap_err(),
            edge
        );
    }
}

/// The domain-edge list holds exactly the four codes of the decision
/// (#1101), each displayed by the error it names.
#[test]
fn the_domain_edge_codes_are_the_decided_ones() {
    let codes: Vec<String> = domain_edges().iter().map(code_of).collect();
    assert_eq!(codes, super::place::DOMAIN_EDGE);
}

#[test]
fn the_recheck_drops_drawn_planets_only() {
    let mut trace = Trace::new();
    let rules = Rules {
        host: SolarMass(1.0),
        age: Gyr(4.6),
        sigma_e: 0.05,
        total: 3,
    };
    // Δ = 6 mutual Hill radii between 1 M⊕ planets near 1 au: above 2√3,
    // below K50 (about 15 at T1 = 1 yr and 4.6 Gyr).
    let hill = (2.0 * 3.003e-6 / 3.0_f64).cbrt();
    let next = |a: f64| a * (1.0 + 3.0 * hill) / (1.0 - 3.0 * hill);
    let asked_one = test_planet(&mut trace, 1.0, 1.0, 0.0, true);
    let drawn_out = test_planet(&mut trace, 1.0, next(1.0), 0.0, false);
    let far = test_planet(&mut trace, 300.0, 5.0, 0.0, false);
    let mut placed = vec![far.clone(), drawn_out, asked_one.clone()];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 2);
    assert!(placed[0].asked.is_some());
    assert_eq!(axis(&placed[1]), 5.0);
    // A drawn planet inside an asked one goes too.
    let drawn_in = test_planet(&mut trace, 1.0, 1.0 / next(1.0), 0.0, false);
    let mut placed = vec![drawn_in, asked_one.clone(), far];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 2);
    assert!(placed[0].asked.is_some());
    // Two asked neighbours face 2√3 only.
    let asked_out = test_planet(&mut trace, 1.0, next(1.0), 0.0, true);
    let mut placed = vec![asked_one, asked_out];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 2);
}

#[test]
fn the_recheck_drops_the_drawn_planet_placed_later() {
    let mut trace = Trace::new();
    let rules = Rules {
        host: SolarMass(1.0),
        age: Gyr(4.6),
        sigma_e: 0.05,
        total: 3,
    };
    // Δ = 6 mutual Hill radii between two drawn 1 M⊕ planets: below K50.
    let hill = (2.0 * 3.003e-6 / 3.0_f64).cbrt();
    let outer = test_planet(&mut trace, 1.0, 1.0, 0.0, false);
    let inner = test_planet(
        &mut trace,
        1.0,
        (1.0 - 3.0 * hill) / (1.0 + 3.0 * hill),
        0.0,
        false,
    );
    // The outer one was placed first (as an eccentric family's first
    // planet): the inner one, placed later, goes.
    let mut placed = vec![outer, inner];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 1);
    assert_eq!(axis(&placed[0]), 1.0);
}

#[test]
fn a_pair_with_a_giant_keeps_the_two_planet_floor_only() {
    let mut trace = Trace::new();
    let rules = Rules {
        host: SolarMass(1.0),
        age: Gyr(4.6),
        sigma_e: 0.05,
        total: 3,
    };
    // Δ = 6 mutual Hill radii: above 2√3, below K50 (about 15 here).
    let next = |a: f64, mass: f64| {
        let hill = (2.0 * mass * 3.003e-6 / 3.0_f64).cbrt();
        a * (1.0 + 3.0 * hill) / (1.0 - 3.0 * hill)
    };
    let inner = test_planet(&mut trace, 300.0, 5.0, 0.0, false);
    let outer = test_planet(&mut trace, 300.0, next(5.0, 300.0), 0.0, false);
    let mut placed = vec![inner, outer];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 2, "two drawn giants");
    let small = test_planet(&mut trace, 1.0, 1.0, 0.0, false);
    let small_out = test_planet(&mut trace, 1.0, next(1.0, 1.0), 0.0, false);
    let mut placed = vec![small, small_out];
    recheck(&mut placed, &rules);
    assert_eq!(placed.len(), 1, "two drawn small planets");
}

#[test]
fn designations_follow_distance() {
    let mut checked = 0;
    for seed in 0..40 {
        let inputs = asking(seed, &[("earth-like", 1), ("super-earth", 1)]);
        let drawn = draw_with(&inputs, &mut Trace::new(), model).unwrap();
        let system = drawn.designation.system;
        let axes: Vec<f64> = drawn
            .placements
            .iter()
            .map(|p| p.trial.orbit.semi_major_axis.value().0)
            .collect();
        assert!(axes.windows(2).all(|pair| pair[0] <= pair[1]), "{axes:?}");
        for (rank, placement) in (0_u32..).zip(&drawn.placements) {
            let designation = Designation::planet(system, rank).unwrap();
            assert_eq!(placement.designation, designation);
            assert_eq!(
                placement.seed,
                Seed::new(seed).derive(&designation.seed_key())
            );
            checked += 1;
        }
    }
    assert!(checked >= 80, "{checked}");
}

#[test]
fn a_planet_spin_comes_from_its_trial_seed() {
    let mut trace = Trace::new();
    let drawn = draw_with(&asking(5, &[("earth-like", 1)]), &mut trace, model).unwrap();
    let planet = drawn
        .placements
        .iter()
        .find(|p| p.trial.archetype == Some(id("earth-like")))
        .unwrap();
    let outcome = model(&planet.trial, &Trace::new()).unwrap();
    let again = spin::spin(
        outcome.class,
        &planet.trial.mass,
        outcome.radius,
        crate::archetype::placement(&id("earth-like")),
        planet.trial.seed,
        &mut trace,
    )
    .unwrap();
    assert_eq!(
        again.rotation_period.value(),
        planet.spin.rotation_period.value()
    );
    assert_eq!(again.obliquity.value(), planet.spin.obliquity.value());
    // A classifier that carries no chain leaves the spin untided.
    assert_eq!(*planet.spin.state.value(), timeline::SpinState::Free);
}

#[test]
fn adding_a_hostless_archetype_keeps_the_star_family_and_slots() {
    let slot_seeds = |placed: &[Placed]| -> Vec<Seed> {
        placed
            .iter()
            .filter(|p| p.asked.is_none())
            .map(|p| p.trial.seed)
            .collect()
    };
    let (mut compared, mut shared) = (0, 0);
    for seed in 0..60 {
        let (plain, without) = draw_system(&system_inputs(seed), &mut Trace::new(), model).unwrap();
        let (added, with) = draw_system(
            &asking(seed, &[("hot-jupiter", 1)]),
            &mut Trace::new(),
            model,
        )
        .unwrap();
        assert_eq!(plain.star, added.star);
        assert_eq!(plain.family, added.family);
        assert_eq!(plain.designation, added.designation);
        // A slot of the plain draw may be lost to the asked planet, and
        // one lost there may be kept here (its retries meet other
        // neighbours), but every kept slot is on its own stream.
        let before = slot_seeds(&without);
        let streams: Vec<Seed> = (0..MAX_PLANETS)
            .map(|n| Seed::new(seed).derive(&format!("trial/slot-{n}")))
            .collect();
        for slot in slot_seeds(&with) {
            assert!(streams.contains(&slot), "seed {seed}: {slot:?}");
            shared += usize::from(before.contains(&slot));
            compared += 1;
        }
        for planet in with.iter().filter(|p| p.asked.is_some()) {
            assert_eq!(
                planet.trial.seed,
                Seed::new(seed).derive("trial/hot-jupiter")
            );
        }
    }
    assert!(compared > 20, "{compared}");
    assert!(shared * 10 >= compared * 8, "{shared} of {compared}");
}

const SEED: u64 = 1;

#[test]
fn a_chain_end_stops_the_family_slots() {
    let mut trace = Trace::new();
    let p0 = test_planet(&mut trace, 1.0, 0.1, 0.0, false);
    let p3 = test_planet(&mut trace, 1.0, 0.5, 0.0, false);
    let calls = std::cell::RefCell::new(Vec::new());
    let mut placed = Vec::new();
    fill_family(4, &mut placed, |n, _| {
        calls.borrow_mut().push(n);
        Ok(match n {
            0 => Filled::Planet(p0.clone()),
            1 => Filled::Empty,
            2 => Filled::ChainEnds,
            _ => Filled::Planet(p3.clone()),
        })
    })
    .unwrap();
    assert_eq!(*calls.borrow(), [0, 1, 2]);
    assert_eq!(placed.len(), 1);
}

#[test]
fn asked_planets_ignore_the_compact_edge() {
    let parts = parts(SEED, 1.0, Family::Compact);
    let placed = run(SEED, &parts, &asked(&[("jupiter-like", 1)]), &model).unwrap();
    let jupiter = placed
        .iter()
        .find(|p| p.asked == Some(id("jupiter-like")))
        .expect("the asked planet is placed");
    assert!(jupiter.trial.orbit.period.value().0 > COMPACT_OUTER_EDGE.0);
    assert!(
        placed.iter().any(|p| p.asked.is_none()),
        "a drawn planet is placed beside the asked one"
    );
}

/// The groups of the eccentricity law (`families::laws::eccentricity`).
#[test]
fn same_group_follows_the_eccentricity_law() {
    use PlanetClass::*;
    assert!(same_group(GasGiant, IceGiant));
    assert!(!same_group(HotJupiter, GasGiant));
    assert!(same_group(Rocky, RunawayGreenhouse));
    assert!(same_group(Rocky, HotNeptune));
    assert!(!same_group(Rocky, GasGiant));
}

/// A closure classifies both steps: its `group` and its `classify` give
/// the same outcome, and it carries no chain.
#[test]
fn a_closure_classifies_both_steps() {
    let drawn = draw_with(&system_inputs(1), &mut Trace::new(), model).unwrap();
    let trace = Trace::new();
    let trial = drawn.placements[0].trial.clone();
    let classify = model;
    let group = Classify::group(&classify, &trial, &trace).unwrap();
    let classified = Classify::classify(&classify, &trial, &trace).unwrap();
    assert_eq!(classified.outcome, group);
    assert_eq!(classified.chain, None);
}

/// A stand-in error for the classifiers below that fail.
fn failure() -> SystemError {
    SystemError::BodyRequestNotDrawn
}

/// The stand-in, failing with `error` on every eccentric trial.
fn failing_off_circle(
    error: SystemError,
) -> impl Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError> {
    move |trial, trace| {
        if trial.orbit.eccentricity.value().get() > 0.0 {
            Err(error.clone())
        } else {
            model(trial, trace)
        }
    }
}

/// A drawn slot whose eccentric read meets a domain edge spends the try:
/// drawn eccentricities are never exactly 0, so every drawn slot stays
/// empty, the draw still succeeds, and each failed try cites its drawn
/// eccentricity (#771's error gap, #1101).
#[test]
fn an_eccentric_failure_spends_the_try() {
    let edge = SystemError::Planet(InteriorError::NoEnvelope);
    let mut recorded = 0;
    for seed in 0..5 {
        let mut trace = Trace::new();
        let drawn = draw_with(
            &system_inputs(seed),
            &mut trace,
            failing_off_circle(edge.clone()),
        )
        .unwrap();
        assert!(drawn.placements.is_empty(), "seed {seed}");
        for node in &drawn.failed_tries {
            let (code, causes) = failed_try(&trace, node);
            assert_eq!(code, "system.interior.no-envelope");
            assert_eq!(causes[2].0, "system.draw.eccentricity");
            assert!(number(&causes[2].1) > 0.0, "seed {seed}");
        }
        recorded += drawn.failed_tries.len();
    }
    assert!(recorded > 0, "no eccentric try failed");
}

/// Any other error at a drawn slot's eccentric read fails the system
/// (#1101).
#[test]
fn an_eccentric_bug_fails_a_drawn_slot() {
    for seed in 0..5 {
        let (_, placed) = draw_system(&system_inputs(seed), &mut Trace::new(), model).unwrap();
        if placed.is_empty() {
            continue;
        }
        let error = draw_with(
            &system_inputs(seed),
            &mut Trace::new(),
            failing_off_circle(failure()),
        )
        .unwrap_err();
        assert_eq!(error, failure(), "seed {seed}");
    }
}

/// An asked slot returns its eccentric read's error, as it returns any
/// classifier error.
#[test]
fn an_asked_slot_returns_an_eccentric_failure() {
    for error in [failure(), SystemError::Planet(InteriorError::NoEnvelope)] {
        let returned = draw_with(
            &asking(5, &[("earth-like", 1)]),
            &mut Trace::new(),
            failing_off_circle(error.clone()),
        )
        .unwrap_err();
        assert_eq!(returned, error);
    }
}

/// The stand-in's group, and a full read that fails with `error`: the
/// first full read of a compact system is its slope probe's, on a
/// circular trial, whose eccentricity it keeps in `eccentricities`.
struct FailingProbe<'a> {
    error: SystemError,
    eccentricities: &'a RefCell<Vec<f64>>,
}

impl Classify for FailingProbe<'_> {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        model(trial, trace)
    }

    fn classify(&self, trial: &Trial, _: &Trace) -> Result<Classified, SystemError> {
        self.eccentricities
            .borrow_mut()
            .push(trial.orbit.eccentricity.value().get());
        Err(self.error.clone())
    }
}

/// A compact system whose slope probe can run: a probe mass and slots.
fn compact_parts() -> (u64, (Star, Light, FamilyContext, Trace)) {
    (0..50)
        .map(|seed| (seed, parts(seed, 1.0, Family::Compact)))
        .find(|(_, parts)| {
            let ctx = &parts.2;
            probe_mass(ctx.system_mass).is_some() && ctx.counts.small + ctx.counts.giants > 0
        })
        .expect("a compact system with slots among 50 seeds")
}

/// The slope probe follows the slots' rule (#1101): a bug fails the
/// system at the probe's first, circular read.
#[test]
fn a_bug_fails_the_slope_probe() {
    let (seed, parts) = compact_parts();
    let eccentricities = RefCell::new(Vec::new());
    let probe = FailingProbe {
        error: failure(),
        eccentricities: &eccentricities,
    };
    assert_eq!(
        run(seed, &parts, &BTreeMap::new(), &probe).unwrap_err(),
        failure()
    );
    assert_eq!(*eccentricities.borrow(), [0.0]);
}

/// A domain edge at the slope probe leaves the compact masses unscattered
/// and records the probe's two trials as failed tries, at the system
/// mass and at the probe mass, before the slots' own (#1101).
#[test]
fn a_domain_edge_at_the_slope_probe_is_recorded() {
    let (seed, parts) = compact_parts();
    let eccentricities = RefCell::new(Vec::new());
    let probe = FailingProbe {
        error: SystemError::Planet(InteriorError::NoEnvelope),
        eccentricities: &eccentricities,
    };
    let (placed, failed, trace) = run_traced(seed, &parts, &BTreeMap::new(), &probe).unwrap();
    assert!(placed.is_empty());
    assert!(failed.len() > 2);
    let mass = parts.2.system_mass.0;
    let masses: Vec<f64> = failed[..2]
        .iter()
        .map(|node| {
            let (code, causes) = failed_try(&trace, node);
            assert_eq!(code, "system.interior.no-envelope");
            assert_eq!(number(&causes[2].1), 0.0);
            number(&causes[0].1)
        })
        .collect();
    assert_eq!(masses, [mass, probe_mass(EarthMass(mass)).unwrap().0]);
}

/// The stand-in's group, then a full read that turns every rocky planet
/// into a gas giant: the eccentricity was drawn from the wrong law.
struct GroupChange;

impl Classify for GroupChange {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        model(trial, trace)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        let mut outcome = model(trial, trace)?;
        if outcome.class == PlanetClass::Rocky {
            outcome.class = PlanetClass::GasGiant;
        }
        Ok(Classified {
            outcome,
            chain: None,
        })
    }
}

#[test]
fn a_group_change_spends_the_try() {
    for seed in 0..10 {
        let drawn = draw_with(&system_inputs(seed), &mut Trace::new(), GroupChange).unwrap();
        assert!(
            drawn
                .placements
                .iter()
                .all(|p| p.trial.mass.value().0 >= 2.0),
            "seed {seed}: a stand-in rocky planet was kept"
        );
    }
}

/// Definition: a density so low that its Roche floor lies beyond every
/// orbit the draw proposes, 1e-18 kg/m³ (a floor beyond 10⁴ au).
const DILUTE: KilogramPerCubicMetre = KilogramPerCubicMetre(1e-18);

/// The stand-in's group, then a full read of a body formed at density
/// [`DILUTE`], a giant or not.
struct Dilute {
    giant: bool,
}

impl Classify for Dilute {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        model(trial, trace)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        Ok(Classified {
            outcome: TrialOutcome {
                formation: Formation {
                    mean_density: DILUTE,
                    giant: self.giant,
                },
                ..model(trial, trace)?
            },
            chain: None,
        })
    }
}

/// The Roche check runs again on the eccentric read's formed giant: a
/// try the group's density let through is spent on it.
#[test]
fn the_roche_recheck_reads_the_eccentric_formed_density() {
    let floor = orbit::semi_major_axis(orbit::roche_period(DILUTE), SolarMass(0.08));
    assert!(floor.0 > 1e4, "the floor {floor:?} lies beyond every orbit");
    for seed in 0..5 {
        let drawn = draw_with(
            &system_inputs(seed),
            &mut Trace::new(),
            Dilute { giant: true },
        )
        .unwrap();
        assert!(drawn.placements.is_empty(), "seed {seed}");
    }
}

/// A body that did not form a giant is held off the floor of the body
/// kept, not of the one formed: its envelope overflowing its lobe is lost
/// to the escape and leaves its core (Winn et al. 2018).
#[test]
fn the_roche_floor_of_a_small_body_reads_the_body_kept() {
    let trials = |drawn: Drawn| {
        drawn
            .placements
            .into_iter()
            .map(|p| p.trial)
            .collect::<Vec<_>>()
    };
    for seed in 0..5 {
        let dilute = draw_with(
            &system_inputs(seed),
            &mut Trace::new(),
            Dilute { giant: false },
        )
        .unwrap();
        let plain = draw_with(&system_inputs(seed), &mut Trace::new(), model).unwrap();
        assert!(!plain.placements.is_empty(), "seed {seed}");
        assert_eq!(trials(dilute), trials(plain), "seed {seed}");
    }
}

/// A classifier that logs the eccentricity of every trial each step sees.
#[derive(Default)]
struct Steps {
    group: RefCell<Vec<f64>>,
    classify: RefCell<Vec<f64>>,
}

impl Classify for Steps {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        self.group
            .borrow_mut()
            .push(trial.orbit.eccentricity.value().get());
        model(trial, trace)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        self.classify
            .borrow_mut()
            .push(trial.orbit.eccentricity.value().get());
        Classify::classify(&model, trial, trace)
    }
}

/// `group` reads only circular trials; `classify` reads the compact
/// slope's two circular probes first (the slope reads the final radius
/// of the planet model, a steam world's envelope included: He et al.
/// 2019's scatter is in observed radius), then only the eccentric trials
/// of the tries that passed the checks, every placed planet's among them.
///
/// It checks which orbits each step sees, not how many tries were spent:
/// the counts on a fixed seed are the code's current output, which a
/// tier-1 test does not pin, and they move with any change to the
/// physics the tries read (#767, #791).
#[test]
fn the_steps_see_the_right_orbits() {
    let parts = parts(SEED, 1.0, Family::Compact);
    let steps = Steps::default();
    let placed = run(SEED, &parts, &BTreeMap::new(), &steps).unwrap();
    let (group, classify) = (steps.group.into_inner(), steps.classify.into_inner());
    assert!(group.iter().all(|&e| e == 0.0), "{group:?}");
    let (probes, kept) = classify.split_at(2.min(classify.len()));
    assert_eq!(probes, [0.0, 0.0], "{classify:?}");
    assert!(!kept.is_empty() && !group.is_empty(), "{classify:?}");
    assert!(kept.iter().all(|&e| e > 0.0), "{classify:?}");
    assert!(!placed.is_empty());
    for planet in &placed {
        let e = planet.trial.orbit.eccentricity.value().get();
        assert!(
            kept.iter().any(|&k| k.to_bits() == e.to_bits()),
            "{e} not classified: {classify:?}"
        );
    }
}

/// The stand-in, except that an asked planet's group reads `class` and
/// its full read ends `wrong` on its first `stripped` reads, as an envelope
/// stripped by the escape does (#1111) or a surface that ends another
/// class (#1134).
struct Stripped<'a> {
    class: PlanetClass,
    wrong: PlanetClass,
    stripped: u32,
    reads: &'a Cell<u32>,
}

impl<'a> Stripped<'a> {
    /// A hot Neptune that the escape leaves a lava world.
    fn hot_neptune(stripped: u32, reads: &'a Cell<u32>) -> Self {
        Self {
            class: PlanetClass::HotNeptune,
            wrong: PlanetClass::LavaWorld,
            stripped,
            reads,
        }
    }
}

impl Classify for Stripped<'_> {
    fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError> {
        let mut outcome = model(trial, trace)?;
        if trial.archetype.is_some() {
            outcome.class = self.class;
        }
        Ok(outcome)
    }

    fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError> {
        let mut outcome = self.group(trial, trace)?;
        if trial.archetype.is_some() {
            self.reads.set(self.reads.get() + 1);
            if self.reads.get() <= self.stripped {
                outcome.class = self.wrong;
            }
        }
        Ok(Classified {
            outcome,
            chain: None,
        })
    }
}

/// The asked planet of a one-archetype draw and the reads it took.
fn asked_class(name: &str, classify: Stripped) -> PlanetClass {
    let (_, placed) = draw_system(&asking(1, &[(name, 1)]), &mut Trace::new(), classify).unwrap();
    placed
        .iter()
        .find(|p| p.asked.is_some())
        .unwrap()
        .outcome
        .class
}

#[test]
fn an_asked_hot_neptune_spends_the_tries_that_end_another_class() {
    let reads = Cell::new(0);
    let class = asked_class("hot-neptune", Stripped::hot_neptune(3, &reads));
    assert_eq!(class, PlanetClass::HotNeptune);
    assert!(reads.get() > 3, "the stripped reads were spent");
}

#[test]
fn an_archetype_without_kept_classes_keeps_the_class_its_planet_ends() {
    let reads = Cell::new(0);
    let class = asked_class("earth-like", Stripped::hot_neptune(1, &reads));
    assert_eq!(class, PlanetClass::LavaWorld);
    assert_eq!(reads.get(), 1);
}

/// Each archetype of #1134 spends a try that ends outside its classes,
/// and keeps the first that ends inside them; `super-earth` keeps an
/// ocean world as well as a super-Earth. The wrong classes are the ones
/// the census of #1134 found, and of #701 for `hot-jupiter`
/// (`archetype::KEPT_CLASSES`).
#[test]
fn the_kept_archetypes_spend_the_tries_that_end_another_class() {
    use PlanetClass::*;
    for (name, class, wrong) in [
        ("hot-jupiter", HotJupiter, SteamWorld),
        ("lava-world", LavaWorld, VolcanicWorld),
        ("ocean-world", OceanWorld, IceWorld),
        ("super-earth", SuperEarth, Rocky),
        ("venus-like", RunawayGreenhouse, MiniNeptune),
    ] {
        let reads = Cell::new(0);
        let stripped = Stripped {
            class,
            wrong,
            stripped: 2,
            reads: &reads,
        };
        assert_eq!(asked_class(name, stripped), class, "{name}");
        assert!(reads.get() > 2, "{name}: the wrong reads were spent");
    }
    let reads = Cell::new(0);
    let ocean = Stripped {
        class: SuperEarth,
        wrong: OceanWorld,
        stripped: 1,
        reads: &reads,
    };
    assert_eq!(asked_class("super-earth", ocean), OceanWorld);
    assert_eq!(reads.get(), 1);
}

#[test]
fn an_archetype_always_ending_another_class_is_refused_with_no_room() {
    for (name, class, wrong) in [
        (
            "hot-neptune",
            PlanetClass::HotNeptune,
            PlanetClass::LavaWorld,
        ),
        (
            "super-earth",
            PlanetClass::SuperEarth,
            PlanetClass::VolcanicWorld,
        ),
    ] {
        let reads = Cell::new(0);
        let classify = Stripped {
            class,
            wrong,
            stripped: u32::MAX,
            reads: &reads,
        };
        let inputs = asking(1, &[(name, 1)]);
        let error = draw_system(&inputs, &mut Trace::new(), classify).unwrap_err();
        assert_eq!(
            error,
            SystemError::NoRoom {
                archetype: id(name)
            },
            "{name}"
        );
    }
}
