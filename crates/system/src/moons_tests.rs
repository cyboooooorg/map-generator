use super::*;
use science::orbit::{Pair, mutual_hill_spacing};
use science::units::Gyr;

fn rng(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

/// Jupiter's mass, M⊕ (JPL), a test value.
const JUPITER: EarthMass = EarthMass(317.83);

#[test]
fn a_gas_disc_keeps_its_bounds_and_its_type_rules() {
    let mut r = rng(1);
    let mut kinds = [0_u32; 3];
    for _ in 0..4000 {
        let disc = Disc::draw(true, OPEN_SWITCH, &mut r);
        assert!((GAS_DISC_RATIO.0..=GAS_DISC_RATIO.1).contains(&disc.ratio));
        assert_eq!(disc.resonant.len() + 1, disc.count());
        let shares: f64 = disc.shares(disc.count()).iter().sum();
        assert!((shares - 1.0).abs() < 1e-12);
        match disc.kind {
            DiscType::Cavity => {
                kinds[0] += 1;
                assert!(CAVITY_COUNTS.contains(&disc.count()));
                assert!(disc.resonant[..CAVITY_TRAPPED_PAIRS].iter().all(|&r| r));
                assert!(!disc.resonant.get(3).copied().unwrap_or(false));
                assert!(disc.dominant.is_none());
            }
            DiscType::Open => {
                kinds[1] += 1;
                assert!((OTHER_COUNTS.0..=OTHER_COUNTS.1).contains(&disc.count()));
                if let Some((share, _)) = disc.dominant {
                    kinds[2] += 1;
                    assert!((0.80..=0.97).contains(&share), "{share}");
                    assert!(disc.resonant.iter().all(|&r| !r));
                }
            }
            DiscType::Impact => panic!("a gas giant's disc is no impact disc"),
        }
    }
    // At the switch mass the two types are even; Sasaki's 70 % of open
    // discs leave a dominant moon.
    let open = f64::from(kinds[1]) / 4000.0;
    assert!((open - 0.5).abs() < 0.03, "{open}");
    let dominant = f64::from(kinds[2]) / f64::from(kinds[1]);
    assert!((dominant - DOMINANT_CHANCE).abs() < 0.04, "{dominant}");
}

#[test]
fn an_ice_disc_is_an_impact_chain_without_resonance() {
    let mut r = rng(2);
    for _ in 0..1000 {
        let disc = Disc::draw(false, EarthMass(17.0), &mut r);
        assert_eq!(disc.kind, DiscType::Impact);
        assert!((ICE_DISC_RATIO.0..=ICE_DISC_RATIO.1).contains(&disc.ratio));
        assert!((OTHER_COUNTS.0..=OTHER_COUNTS.1).contains(&disc.count()));
        assert!(disc.dominant.is_none() && disc.resonant.iter().all(|&r| !r));
    }
}

#[test]
fn the_dominant_moon_sits_in_the_outer_half_and_takes_its_bin() {
    let mut r = rng(3);
    let mut bins = [0_u32; 3];
    for _ in 0..6000 {
        let share = dominant_share(&mut r);
        let bin = DOMINANT_BINS
            .iter()
            .position(|&(_, lo, hi)| (lo..hi).contains(&share))
            .unwrap();
        bins[bin] += 1;
    }
    for (count, (chance, ..)) in bins.iter().zip(DOMINANT_BINS) {
        let share = f64::from(*count) / 6000.0;
        assert!((share - chance).abs() < 0.02, "{share} vs {chance}");
    }
    for n in 2..=5 {
        for place in [0.0, 0.5, 0.999] {
            let disc = Disc {
                kind: DiscType::Open,
                ratio: 2e-4,
                dominant: Some((0.96, place)),
                weights: vec![1.0; 5],
                resonant: vec![false; 4],
            };
            let d = disc.dominant(n).unwrap();
            assert!(d >= n / 2 && d < n, "{n} {place}: {d}");
            assert!((disc.shares(n)[d] - 0.96).abs() < 1e-12);
        }
    }
}

#[test]
fn the_spacing_spans_ten_to_twenty_eight() {
    assert_eq!(spacing(0.0), 10.0);
    assert_eq!(spacing(0.5), 19.0);
    assert_eq!(spacing(1.0), 28.0);
}

#[test]
fn the_outer_axis_lies_delta_mutual_hill_radii_out() {
    let giant = JUPITER;
    let host = SolarMass::from(Kilogram::from(giant));
    let inner = Placed {
        a: AstronomicalUnit(0.0028),
        e: 0.004,
        period: Day(1.77),
        mass: EarthMass(0.015),
        share: 0.2,
        resonant: false,
    };
    for delta in [10.0, 19.0, 28.0] {
        let a = outer_axis(&inner, EarthMass(0.008), 0.009, delta, giant).unwrap();
        let spaced = mutual_hill_spacing(
            Pair {
                mass: inner.mass,
                a: inner.a,
                e: Fraction::new(inner.e).unwrap(),
            },
            Pair {
                mass: EarthMass(0.008),
                a,
                e: Fraction::new(0.009).unwrap(),
            },
            host,
        );
        assert!((spaced - delta).abs() < 1e-9, "{spaced} vs {delta}");
    }
}

/// A Jupiter at 5.2 au round the Sun, its 0.36 R_H at 0.128 au (derived).
fn jupiter_layout(reach: f64) -> Layout {
    Layout {
        radius: AstronomicalUnit::from(Metre(71_492e3)),
        mass: JUPITER,
        reach: AstronomicalUnit(reach),
        first: FIRST_ORBIT_RADII,
        kept: 1.0,
    }
}

#[test]
fn a_chain_keeps_its_spacing_resonances_and_mass() {
    let layout = jupiter_layout(0.128);
    let host = layout.host();
    let mut r = rng(4);
    for _ in 0..500 {
        let disc = Disc::draw(true, JUPITER, &mut r);
        let draws = OrbitDraws::draw(disc.count(), &mut r);
        let placed = layout.place(&disc, &draws);
        assert_eq!(
            placed.len(),
            disc.count(),
            "Jupiter's reach holds every moon"
        );
        let inner_edge = placed[0].a.0 / layout.radius.0;
        assert!((FIRST_ORBIT_RADII.0..=FIRST_ORBIT_RADII.1).contains(&inner_edge));
        for pair in placed.windows(2) {
            let (inner, outer) = (&pair[0], &pair[1]);
            if outer.resonant {
                assert!((outer.period.0 / inner.period.0 - 2.0).abs() < 1e-9);
            } else {
                let pair = |p: &Placed| Pair {
                    mass: p.mass,
                    a: p.a,
                    e: Fraction::new(p.e).unwrap(),
                };
                let delta = mutual_hill_spacing(pair(inner), pair(outer), host);
                assert!(delta >= SPACING.0 - 1e-9, "{delta}");
                assert!(delta <= SPACING.1 + 1e-9, "{delta}");
            }
        }
        let total: f64 = placed.iter().map(|p| p.mass.0).sum();
        assert!((total / (JUPITER.0 * disc.ratio) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn the_reach_cuts_the_chain_and_keeps_the_disc_mass() {
    let mut r = rng(5);
    let mut cut = 0;
    for _ in 0..300 {
        let disc = Disc::draw(true, JUPITER, &mut r);
        let draws = OrbitDraws::draw(disc.count(), &mut r);
        let layout = jupiter_layout(0.01);
        let placed = layout.place(&disc, &draws);
        cut += usize::from(placed.len() < disc.count());
        for moon in &placed {
            assert!(moon.a.0 * (1.0 + moon.e) < layout.reach.0);
        }
        if !placed.is_empty() {
            let total: f64 = placed.iter().map(|p| p.share).sum();
            assert!((total - 1.0).abs() < 1e-12);
        }
    }
    assert!(cut > 0, "a reach of 0.01 au cuts some chains");
}

/// The Sun's mass, a test value.
const SUN: SolarMass = SolarMass(1.0);

#[test]
fn the_tides_strip_a_hot_jupiter_and_spare_jupiter() {
    let layout = jupiter_layout(0.128);
    let bound = |axis| {
        max_moon_mass(
            SUN,
            JUPITER,
            layout.radius,
            AstronomicalUnit(axis),
            Gyr(4.6),
        )
    };
    let (hot, cold) = (bound(0.05), bound(5.2));
    let mut r = rng(6);
    for _ in 0..500 {
        let disc = Disc::draw(true, JUPITER, &mut r);
        let draws = OrbitDraws::draw(disc.count(), &mut r);
        for moon in layout.place(&disc, &draws) {
            assert!(moon.mass.0 > hot.0, "{} vs {}", moon.mass.0, hot.0);
            assert!(moon.mass.0 < cold.0, "{} vs {}", moon.mass.0, cold.0);
        }
    }
}

#[test]
fn the_giants_use_the_036_reach() {
    use crate::planet::testing::{EARTH, reference_trial};
    let mut trace = Trace::new();
    let (trial, _) = reference_trial(&mut trace, &EARTH);
    let around = &trial.orbit;
    let (a, e) = (
        around.semi_major_axis.value().0,
        around.eccentricity.value().get(),
    );
    let star = trial.host_mass.value().0;
    // `a (1 - e) (m / 3M)^⅓`, Jupiter's mass round the reference star.
    let expected =
        a * (1.0 - e) * (SolarMass::from(Kilogram::from(JUPITER)).0 / (3.0 * star)).cbrt();
    let got = hill(&trial, JUPITER).0;
    assert!((got / expected - 1.0).abs() < 1e-12, "{got} vs {expected}");
    assert_eq!(tides::PROGRADE_STABLE_HILL_FRACTION, 0.36);
    assert_eq!(RETROGRADE_REACH, 0.5);
}

/// An Earth at 1 au round the Sun: its radius, its density (5514 kg/m³,
/// NASA NSSDCA), its Hill radius, 4.5 Gyr old; `bound` its tidal bound.
fn earth(bound: Option<EarthMass>) -> Rocky {
    Rocky {
        radius: AstronomicalUnit::from(Metre::from(science::units::EarthRadius(1.0))),
        mass: EarthMass(1.0),
        density: KilogramPerCubicMetre(5514.0),
        hill: AstronomicalUnit((EarthMass(1.0).0 / (3.0 * 332_946.0)).cbrt()),
        bound,
        age: Gyr(4.5),
    }
}

/// A test moon `origin` of `mass` M⊕ at `a` planet radii of `earth()`.
fn moon(origin: Origin, mass: f64, a: f64, e: f64, i: f64) -> Candidate {
    Candidate {
        origin,
        mass: EarthMass(mass),
        a: AstronomicalUnit(a * earth(None).radius.0),
        e,
        i: Degree(i),
        tilt: Degree(i),
        draws: (0.5, 0.5),
        longitude: 0.5,
    }
}

#[test]
fn debris_only_without_an_impact_moon() {
    let host = earth(None);
    let (mut formed, mut second) = (0, 0);
    for seed in 0..4000 {
        assert!(debris(true, host.mass, host.radius, Degree(0.0), &mut rng(seed)).is_empty());
        let (mut with, mut without) = (rng(seed), rng(seed));
        debris(true, host.mass, host.radius, Degree(0.0), &mut with);
        let moons = debris(false, host.mass, host.radius, Degree(0.0), &mut without);
        // Every candidate is drawn: the stream ends at the same place.
        assert_eq!(uniform(&mut with), uniform(&mut without));
        formed += usize::from(!moons.is_empty());
        second += usize::from(moons.len() == 2);
        for (k, moon) in moons.iter().enumerate() {
            let (lo, hi) = DEBRIS_ORBITS[k];
            let radii = moon.a.0 / host.radius.0;
            assert!((lo..=hi).contains(&radii), "{radii}");
            assert!((DEBRIS_MASS_RATIO.0..=DEBRIS_MASS_RATIO.1).contains(&moon.mass.0));
            assert!(moon.e < DEBRIS_ECCENTRICITY && moon.i.0 < DEBRIS_INCLINATION.0);
            assert_eq!(moon.origin, Origin::Debris);
        }
    }
    let odds = formed as f64 / 4000.0;
    assert!((odds - DEBRIS_ODDS).abs() < 0.02, "{odds}");
    let share = second as f64 / formed as f64;
    assert!((share - DEBRIS_SECOND).abs() < 0.05, "{share}");
}

#[test]
fn captured_moons_avoid_55_to_130_degrees() {
    let hill = earth(None).hill;
    let (mut formed, mut moons, mut retrograde) = (0, 0, 0);
    for seed in 0..4000 {
        let mut stream = rng(seed);
        let drawn = captures(hill, &mut stream);
        // Six uniforms per candidate after the odds and the count.
        let mut fixed = rng(seed);
        for _ in 0..2 + 6 * CAPTURE_MAX {
            uniform(&mut fixed);
        }
        assert_eq!(uniform(&mut stream), uniform(&mut fixed));
        formed += usize::from(!drawn.is_empty());
        assert!(drawn.len() <= CAPTURE_MAX);
        for moon in &drawn {
            moons += 1;
            let i = moon.i.0;
            assert!(
                (10.0..=55.0).contains(&i) || (130.0..=170.0).contains(&i),
                "{i}"
            );
            retrograde += usize::from(i > 90.0);
            let share = moon.a.0 / hill.0;
            assert!((CAPTURE_ORBIT.0..=CAPTURE_ORBIT.1).contains(&share));
            assert!((CAPTURE_ECCENTRICITY.0..=CAPTURE_ECCENTRICITY.1).contains(&moon.e));
            let (small, large) = (
                small_moon_mass(Metre(1e3 * CAPTURE_RADIUS_KM.0)),
                small_moon_mass(Metre(1e3 * CAPTURE_RADIUS_KM.1)),
            );
            assert!((small.0..=large.0).contains(&moon.mass.0));
        }
    }
    let odds = formed as f64 / 4000.0;
    assert!((odds - CAPTURE_ODDS).abs() < 0.02, "{odds}");
    let share = retrograde as f64 / moons as f64;
    assert!((share - RETROGRADE_SHARE).abs() < 0.05, "{share}");
}

#[test]
fn regular_neighbours_stay_k50_apart() {
    // A light impact moon at 20 R⊕ and a capture straddling it: the
    // capture is too close; one far inside is kept.
    let host = earth(None);
    let candidates = [
        moon(Origin::Impact, 0.001, 20.0, 0.0, 0.0),
        moon(Origin::Capture, 1e-10, 18.0, 0.3, 30.0),
        moon(Origin::Capture, 1e-10, 4.0, 0.1, 30.0),
    ];
    assert_eq!(
        host.fates(&candidates),
        [Fate::Kept, Fate::TooClose(0), Fate::Kept]
    );
    // Over many draws, every kept pair but two captures keeps k50.
    let mut checked = 0;
    for seed in 0..3000 {
        let mut candidates = debris(false, host.mass, host.radius, Degree(0.0), &mut rng(seed));
        if seed % 2 == 0 {
            candidates.push(moon(Origin::Impact, 0.002, 30.0, 0.0, 0.0));
        }
        candidates.extend(captures(host.hill, &mut rng(seed + 10_000)));
        let fates = host.fates(&candidates);
        let stable: Vec<&Candidate> = candidates.iter().filter(|c| host.stable(c)).collect();
        let kept: Vec<&Candidate> = closest_first(&candidates, &fates)
            .into_iter()
            .map(|k| &candidates[k])
            .collect();
        for (x, one) in kept.iter().enumerate() {
            for other in &kept[x + 1..] {
                if one.origin == Origin::Capture && other.origin == Origin::Capture {
                    continue;
                }
                let k50 = host.k50(&stable).unwrap();
                assert!(host.spacing(one, other) >= k50, "seed {seed}");
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn captures_may_overlap_each_other() {
    let host = earth(None);
    let crossing = [
        moon(Origin::Capture, 1e-10, 40.0, 0.4, 30.0),
        moon(Origin::Capture, 2e-10, 42.0, 0.3, 150.0),
    ];
    assert_eq!(host.fates(&crossing), [Fate::Kept, Fate::Kept]);
    // Still with a regular moon far inside setting a k50.
    let mut with = crossing.to_vec();
    with.push(moon(Origin::Debris, 1e-8, 3.0, 0.01, 1.0));
    assert!(host.fates(&with).iter().all(|&fate| fate == Fate::Kept));
}

#[test]
fn a_moon_past_the_reach_is_dropped() {
    let host = earth(None);
    let radii = host.hill.0 / host.radius.0;
    // Apoapsis at 0.4 R_H: past the prograde 0.36, inside the retrograde 0.5.
    let a = 0.4 * radii / 1.2;
    let prograde = moon(Origin::Capture, 1e-10, a, 0.2, 50.0);
    let retrograde = moon(Origin::Capture, 1e-10, a, 0.2, 140.0);
    let far = moon(Origin::Capture, 1e-10, 0.55 * radii / 1.2, 0.2, 140.0);
    // Rigid Roche limit of a 2 g/cm³ moon: 1.26 (5514/2000)^⅓ = 1.77 R⊕.
    let grazing = moon(Origin::Debris, 1e-8, 2.0, 0.15, 1.0);
    let inside = moon(Origin::Debris, 1e-8, 1.9, 0.0, 1.0);
    assert_eq!(
        host.fates(&[prograde, retrograde, far, grazing, inside]),
        [
            Fate::Unstable,
            Fate::Kept,
            Fate::Unstable,
            Fate::Unstable,
            Fate::Kept
        ]
    );
    // A star-despun planet keeps only the moons under its bound.
    let despun = earth(Some(EarthMass(5e-9)));
    let light = moon(Origin::Debris, 1e-9, 3.0, 0.0, 0.0);
    let heavy = moon(Origin::Debris, 1e-8, 7.0, 0.0, 0.0);
    assert_eq!(despun.fates(&[light, heavy]), [Fate::Kept, Fate::Unstable]);
}

#[test]
fn the_chains_impact_moon_is_always_kept() {
    // Over the despun bound and past the reach: the chain kept it, so it stays.
    let despun = earth(Some(EarthMass(5e-9)));
    let radii = despun.hill.0 / despun.radius.0;
    let impact = moon(Origin::Impact, 1e-2, radii, 0.0, 0.0);
    assert_eq!(despun.fates(&[impact]), [Fate::Kept]);
    // Lighter than a debris moon too close to it: the debris moon goes.
    let host = earth(None);
    let light = moon(Origin::Impact, 1e-9, 5.0, 0.0, 0.0);
    let heavy = moon(Origin::Debris, 1e-8, 5.01, 0.0, 1.0);
    assert_eq!(host.fates(&[light, heavy]), [Fate::Kept, Fate::TooClose(0)]);
}

#[test]
fn regular_moons_are_inclined_by_their_planets_obliquity() {
    // Obliquity 25°: the impact moon publishes 25°, a debris moon 25-27°,
    // each derived from the obliquity, against the planet's orbit.
    let mut trace = Trace::new();
    let mut state = timeline::fixtures::earth_like_fixture(&mut trace, 4.5);
    state.spin.obliquity = trace
        .leaf(Code::of("test.obliquity"), Degree(25.0), Provenance::Input)
        .unwrap();
    let obliquity = state.spin.obliquity;
    let host = earth(None);
    let impact = ImpactMoon {
        mass: EarthMass(0.01),
        axis: AstronomicalUnit(20.0 * host.radius.0),
        mass_from: state.bulk.mass.node(),
        axis_from: state.spin.state.node(),
    };
    let mut published = |moon: &Candidate| {
        let nodes = Nodes::record(moon, Some(impact), &state, &[], &mut trace).unwrap();
        let timeline::Origin::Derived { from } = &trace.node(nodes.i.node()).unwrap().origin else {
            panic!("the inclination derives from the obliquity");
        };
        assert!(from.contains(&obliquity.node()));
        assert_eq!(*nodes.i.value(), moon.i);
        moon.i.0
    };
    assert_eq!(
        published(&impact_candidate(impact, *obliquity.value(), 0.5)),
        25.0
    );
    let moons: Vec<Candidate> = (0..100)
        .flat_map(|seed| debris(false, host.mass, host.radius, Degree(25.0), &mut rng(seed)))
        .collect();
    assert!(!moons.is_empty());
    for moon in &moons {
        let i = published(moon);
        assert!((25.0..=27.0).contains(&i), "{i}");
    }
    // Round a planet tipped past 90°, a debris moon is retrograde; capped at 180°.
    for seed in 0..100 {
        for moon in debris(false, host.mass, host.radius, Degree(179.5), &mut rng(seed)) {
            assert!(moon.i.0 > 90.0 && moon.i.0 <= 180.0 && moon.tilt.0 < 2.0);
        }
    }
}

#[test]
fn same_seed_same_moons() {
    let host = earth(None);
    let draw = |seed| {
        let mut candidates = debris(false, host.mass, host.radius, Degree(0.0), &mut rng(seed));
        candidates.extend(captures(host.hill, &mut rng(seed)));
        candidates
    };
    for seed in 0..200 {
        let (first, second) = (draw(seed), draw(seed));
        assert_eq!(first, second);
        assert_eq!(host.fates(&first), host.fates(&second));
    }
}

#[test]
fn a_corotating_planet_names_its_impact_moon() {
    // A capture inside the impact moon: the impact moon is number 2.
    let host = earth(None);
    let candidates = [
        moon(Origin::Impact, 0.001, 16.0, 0.0, 0.0),
        moon(Origin::Capture, 1e-10, 5.0, 0.1, 30.0),
    ];
    let fates = host.fates(&candidates);
    assert_eq!(fates, [Fate::Kept, Fate::Kept]);
    let order = closest_first(&candidates, &fates);
    assert_eq!(order, [1, 0]);
    let number = order.iter().position(|&k| k == 0).unwrap() as u32 + 1;
    let mut trace = Trace::new();
    let spin = trace
        .leaf(
            Code::of("test.spin"),
            SpinState::Corotating { moon: 1 },
            Provenance::Input,
        )
        .unwrap();
    let named = corotating_with(&spin, number, &mut trace).unwrap().unwrap();
    assert_eq!(*named.value(), SpinState::Corotating { moon: 2 });
    let node = trace.node(named.node()).unwrap();
    assert_eq!(node.code.as_str(), codes::COROTATING_MOON);
    // Already right, or not corotating: unchanged.
    assert_eq!(corotating_with(&spin, 1, &mut trace).unwrap(), None);
    let free = trace
        .leaf(Code::of("test.free"), SpinState::Free, Provenance::Input)
        .unwrap();
    assert_eq!(corotating_with(&free, 2, &mut trace).unwrap(), None);
}

#[test]
fn an_ice_giant_captures_a_triton_with_the_decided_odds_and_ranges() {
    let mut r = rng(40);
    let n = 20_000;
    let (mut formed, mut retrograde) = (0, 0);
    for _ in 0..n {
        let Some(t) = triton(&mut r) else { continue };
        formed += 1;
        retrograde += usize::from(t.to_equator.0 > 90.0);
        assert!((1.5e-4..3e-4).contains(&t.ratio));
        assert!((12.0..16.0).contains(&t.radii));
        assert!((140.0..160.0).contains(&t.to_equator.0) || (20.0..70.0).contains(&t.to_equator.0));
        assert!((0.0..360.0).contains(&t.node.0));
    }
    let share = formed as f64 / n as f64;
    assert!((share - 0.35).abs() < 0.015, "formed {share}");
    let retro = retrograde as f64 / formed as f64;
    assert!((retro - 2.0 / 3.0).abs() < 0.02, "retrograde {retro}");
}

#[test]
fn the_triton_draw_takes_seven_uniforms_formed_or_not() {
    for seed in 0..200 {
        let mut r = rng(seed);
        triton(&mut r);
        let mut fresh = rng(seed);
        for _ in 0..7 {
            uniform(&mut fresh);
        }
        assert_eq!(uniform(&mut r), uniform(&mut fresh));
    }
}

#[test]
fn after_a_capture_the_chain_is_light_inside_a_third() {
    // Neptune, its Triton-like capture at 14.33 radii (decision A).
    let radius = Metre(24_764e3);
    let mass = EarthMass(17.15);
    let cut = REMNANT_CUT * 14.33;
    let layout = Layout {
        radius: AstronomicalUnit::from(radius),
        mass,
        reach: AstronomicalUnit(cut * AstronomicalUnit::from(radius).0),
        first: REMNANT_FIRST_ORBIT_RADII,
        kept: REMNANT_SHARE,
    };
    let mut r = rng(41);
    let (mut filled, runs) = (0, 2000);
    for _ in 0..runs {
        let disc = Disc::draw(false, mass, &mut r);
        let draws = OrbitDraws::draw(disc.count(), &mut r);
        let placed = layout.place(&disc, &draws);
        for moon in &placed {
            assert!(moon.a.0 * (1.0 + moon.e) / layout.radius.0 < cut);
        }
        if placed.is_empty() {
            continue;
        }
        filled += 1;
        let first = placed[0].a.0 / layout.radius.0;
        assert!((2.0..=4.0).contains(&first), "{first}");
        let total: f64 = placed.iter().map(|p| p.mass.0).sum();
        assert!((total / (mass.0 * disc.ratio / 200.0) - 1.0).abs() < 1e-12);
    }
    let share = f64::from(filled) / f64::from(runs);
    assert!(share > 0.99, "non-empty share {share}");
}

#[test]
fn only_ice_giants_capture_a_triton() {
    assert!(captures_triton(PlanetClass::IceGiant));
    for class in [
        PlanetClass::HotNeptune,
        PlanetClass::GasGiant,
        PlanetClass::HotJupiter,
        PlanetClass::Rocky,
        PlanetClass::MiniNeptune,
    ] {
        assert!(!captures_triton(class), "{class:?}");
    }
}

#[test]
fn a_tilted_giant_judges_the_reach_on_the_orbit_frame() {
    let obliquity = Degree(98.0);
    let prograde = orbit::inclination_to_orbit(obliquity, Degree(150.0), Degree(180.0));
    assert!((prograde.0 - 52.0).abs() < 1e-9, "{prograde:?}");
    assert_eq!(
        capture_reach(prograde),
        tides::PROGRADE_STABLE_HILL_FRACTION
    );
    let retrograde = orbit::inclination_to_orbit(obliquity, Degree(150.0), Degree(0.0));
    assert!((retrograde.0 - 112.0).abs() < 1e-9, "{retrograde:?}");
    assert_eq!(capture_reach(retrograde), RETROGRADE_REACH);
}

/// A 318 M⊕ giant of Jupiter's radius, its reach far out.
fn asked_layout() -> Layout {
    Layout {
        mass: EarthMass(318.0),
        ..jupiter_layout(1.0)
    }
}

/// A circular moon of 0.01 M⊕ at `radii` giant radii of `layout`.
fn placed_at(layout: &Layout, radii: f64) -> Placed {
    let a = AstronomicalUnit(radii * layout.radius.0);
    Placed {
        a,
        e: 0.0,
        period: orbit::period(a, layout.host()),
        mass: EarthMass(0.01),
        share: 0.5,
        resonant: false,
    }
}

/// An asked circular moon of 0.01 M⊕ at `radii` giant radii of `layout`.
fn asked_at(radii: f64) -> AskedMoon {
    AskedMoon {
        id: ArchetypeId(Code::of("io-like")),
        mass: EarthMass(0.01),
        radii,
        e: 0.0,
        longitude: 0.0,
        partner: None,
    }
}

/// The sources and the axes, in giant radii, of `with_asked`'s moons.
fn sources_and_radii(layout: &Layout, moons: &[(Placed, Source)]) -> Vec<(Source, f64)> {
    moons
        .iter()
        .map(|(moon, source)| (*source, (moon.a.0 / layout.radius.0 * 1e9).round() / 1e9))
        .collect()
}

#[test]
fn asked_moon_replaces_the_closest_drawn_one() {
    let layout = asked_layout();
    let placed = [6.0, 15.0, 30.0].map(|r| placed_at(&layout, r)).to_vec();
    let WithAsked {
        moons,
        replaced,
        removed,
    } = layout.with_asked(placed, &[asked_at(14.0)]);
    assert_eq!(
        sources_and_radii(&layout, &moons),
        [
            (Source::Drawn(0), 6.0),
            (Source::Asked(0), 14.0),
            (Source::Drawn(2), 30.0)
        ]
    );
    assert_eq!(replaced, [1]);
    assert!(removed.is_empty());
    let (asked, _) = moons[1];
    assert_eq!((asked.share, asked.resonant), (0.0, false));
    assert_eq!(asked.period, orbit::period(asked.a, layout.host()));
}

#[test]
fn two_asked_moons_take_distinct_slots() {
    let layout = asked_layout();
    let placed = [6.0, 40.0].map(|r| placed_at(&layout, r)).to_vec();
    let asked = [asked_at(15.0), asked_at(12.0)];
    let WithAsked {
        moons,
        replaced,
        removed,
    } = layout.with_asked(placed, &asked);
    // Increasing a: the one at 12 takes the slot at 6, the one at 15 the
    // one left.
    assert_eq!(
        sources_and_radii(&layout, &moons),
        [(Source::Asked(1), 12.0), (Source::Asked(0), 15.0)]
    );
    assert_eq!(replaced, [0, 1]);
    assert!(removed.is_empty());
}

#[test]
fn asked_moon_without_drawn_ones_is_added() {
    let layout = asked_layout();
    let WithAsked {
        moons,
        replaced,
        removed,
    } = layout.with_asked(Vec::new(), &[asked_at(9.5)]);
    assert_eq!(
        sources_and_radii(&layout, &moons),
        [(Source::Asked(0), 9.5)]
    );
    assert!(replaced.is_empty() && removed.is_empty());
}

#[test]
fn drawn_moon_too_close_to_an_asked_one_is_dropped() {
    let layout = asked_layout();
    let placed: Vec<Placed> = [6.0, 13.0, 15.0].map(|r| placed_at(&layout, r)).to_vec();
    let asked = asked_at(14.5);
    let pair = |moon: &Placed| Pair {
        mass: moon.mass,
        a: moon.a,
        e: Fraction::new(moon.e).unwrap(),
    };
    let to_asked = |moon: &Placed| {
        mutual_hill_spacing(pair(moon), pair(&placed_at(&layout, 14.5)), layout.host())
    };
    let (near, far) = (to_asked(&placed[1]), to_asked(&placed[0]));
    assert!(
        (near - 4.0).abs() < 0.1 && (far - 30.0).abs() < 0.5,
        "{near} {far}"
    );
    let WithAsked {
        moons,
        replaced,
        removed,
    } = layout.with_asked(placed, &[asked]);
    assert_eq!(
        sources_and_radii(&layout, &moons),
        [(Source::Drawn(0), 6.0), (Source::Asked(0), 14.5)]
    );
    assert_eq!(removed, [1]);
    // The asked moon replaced the drawn one at 15, closest to 14.5.
    assert_eq!(replaced, [2]);
}

#[test]
fn asked_moon_draws_within_its_ranges_on_its_own_stream() {
    for name in ["europa-like", "titan-like"] {
        let id = ArchetypeId(Code::of(name));
        let placement = crate::archetype::moon(&id).unwrap();
        for seed in 0..50 {
            let moon = asked_moon(&id, placement, Seed::new(seed));
            assert_eq!(moon, asked_moon(&id, placement, Seed::new(seed)));
            let within = |(lo, hi): (f64, f64), v: f64| lo <= v && v <= hi;
            assert!(within(
                (placement.mass.0.0, placement.mass.1.0),
                moon.mass.0
            ));
            assert!(within(placement.axis_radii, moon.radii));
            assert!(within(placement.eccentricity, moon.e));
            assert!((0.0..1.0).contains(&moon.longitude));
        }
    }
    // A zero-width range is its value, the uniform still drawn: Titan's
    // mass, and its longitude is the fourth uniform of the stream.
    let id = ArchetypeId(Code::of("titan-like"));
    let placement = crate::archetype::moon(&id).unwrap();
    let moon = asked_moon(&id, placement, Seed::new(3));
    assert_eq!(moon.mass, placement.mass.0);
    let mut r = rng(Seed::new(3).derive("moons/asked/titan-like").get());
    let fourth = (0..4).map(|_| uniform(&mut r)).last().unwrap();
    assert_eq!(moon.longitude, fourth);
}

#[test]
fn asked_triton_is_retrograde() {
    for (odds, sense) in [(0.0, 0.0), (0.99, 0.99), (0.5, 0.9)] {
        let draws = [odds, 0.3, 0.4, sense, 0.6, 0.7, 0.8];
        let t = asked_triton(draws, 2.1e-4, 14.3);
        let (lo, hi) = TRITON_RETROGRADE_EQUATOR;
        assert!((lo.0..=hi.0).contains(&t.to_equator.0), "{t:?}");
        assert_eq!((t.ratio, t.radii, t.draws), (2.1e-4, 14.3, draws));
    }
}

#[test]
fn an_asked_moon_needs_a_giant_and_a_capturing_one_if_captured() {
    fn ids(names: &[&'static str]) -> Vec<ArchetypeId> {
        names.iter().map(|n| ArchetypeId(Code::of(n))).collect()
    }
    fn lost(name: &'static str) -> Result<(), SystemError> {
        Err(SystemError::AskedMoonLost {
            archetype: ArchetypeId(Code::of(name)),
        })
    }
    assert_eq!(asked_host_fits(&ids(&[]), PlanetClass::Rocky), Ok(()));
    assert_eq!(
        asked_host_fits(&ids(&["io-like"]), PlanetClass::GasGiant),
        Ok(())
    );
    assert_eq!(
        asked_host_fits(&ids(&["io-like"]), PlanetClass::Rocky),
        lost("io-like")
    );
    assert_eq!(
        asked_host_fits(&ids(&["triton-like"]), PlanetClass::IceGiant),
        Ok(())
    );
    assert_eq!(
        asked_host_fits(&ids(&["triton-like"]), PlanetClass::HotNeptune),
        lost("triton-like")
    );
}

#[test]
fn an_asked_moon_past_the_reach_or_the_bound_does_not_last() {
    let layout = asked_layout();
    let moon = asked_at(10.0);
    let (radius, a) = (layout.radius, moon.axis(layout.radius));
    let reach = AstronomicalUnit(a.0 * 1.5);
    assert!(lasts(&moon, radius, reach, EarthMass(1.0)));
    assert!(!lasts(&moon, radius, a, EarthMass(1.0)));
    assert!(!lasts(&moon, radius, reach, EarthMass(0.005)));
}

/// The axis of a resonant drawn moon 1 at 4 radii of `asked_layout()`,
/// with or without its inner `neighbour`, and the nodes it may cite:
/// the neighbour's axis, the giant's mass and radius.
fn resonant_axis(neighbour: bool) -> (Trace, Traced<AstronomicalUnit>, [timeline::NodeId; 3]) {
    let mut trace = Trace::new();
    let mut leaf = |code: &'static str| {
        trace
            .leaf(Code::of(code), AstronomicalUnit(0.001), Provenance::Input)
            .unwrap()
    };
    let (inner, host, radius) = (leaf("t.inner"), leaf("t.host"), leaf("t.radius"));
    let moon_mass = trace
        .leaf(Code::of("t.mass"), EarthMass(0.01), Provenance::Input)
        .unwrap();
    let e = trace
        .leaf(
            Code::of("t.e"),
            Fraction::new(0.0).unwrap(),
            Provenance::Input,
        )
        .unwrap();
    let draws = OrbitDraws {
        first: 0.5,
        eccentricity: vec![0.0; 2],
        longitude: vec![0.0; 2],
        spacing: vec![0.5],
    };
    let moon = Placed {
        resonant: true,
        ..placed_at(&asked_layout(), 4.0)
    };
    let axis = drawn_axis(
        &moon,
        1,
        neighbour.then_some((moon_mass, inner, e)),
        moon_mass,
        &draws,
        (host.node(), radius.node()),
        &mut trace,
    )
    .unwrap();
    (trace, axis, [inner.node(), host.node(), radius.node()])
}

#[test]
fn a_resonant_moon_whose_neighbour_is_gone_has_no_cause() {
    // With its neighbour it derives from that neighbour's axis and the
    // giant's mass, never from the spacing uniform; without it, it is a
    // drawn leaf: no neighbour, no uniform of its own explains the value.
    let (trace, axis, nodes) = resonant_axis(true);
    let timeline::Origin::Derived { from } = &trace.node(axis.node()).unwrap().origin else {
        panic!("a resonant moon with its neighbour derives");
    };
    assert_eq!(from, &[nodes[0], nodes[1]]);
    let (trace, axis, _) = resonant_axis(false);
    assert_eq!(
        trace.node(axis.node()).unwrap().origin,
        timeline::Origin::Leaf(Provenance::Drawn)
    );
}

#[test]
fn an_asked_axis_derives_from_its_radii_and_the_giants_radius() {
    let layout = asked_layout();
    for (range, provenance) in [
        ((4.0, 4.0), Provenance::Input),
        ((4.0, 8.0), Provenance::Drawn),
    ] {
        let mut trace = Trace::new();
        let radius = trace
            .leaf(
                Code::of("t.radius"),
                AstronomicalUnit(0.001),
                Provenance::Input,
            )
            .unwrap();
        let moon = asked_at(4.0);
        let axis = asked_axis(
            &moon,
            moon.axis(layout.radius),
            range,
            radius.node(),
            &mut trace,
        )
        .unwrap();
        let timeline::Origin::Derived { from } = &trace.node(axis.node()).unwrap().origin else {
            panic!("an asked axis derives");
        };
        assert_eq!(from.len(), 2);
        assert_eq!(from[1], radius.node());
        assert_eq!(
            trace.node(from[0]).unwrap().origin,
            timeline::Origin::Leaf(provenance)
        );
    }
}

#[test]
fn an_asked_moon_inside_the_roche_limit_is_lost_a_drawn_one_removed() {
    // A Saturn: equatorial radius 60 268 km (NASA Saturn fact sheet),
    // mean density 687 kg/m3 (same); a moon of 1000 kg/m3, water ice
    // (a test definition).
    let radius = Metre(60_268e3);
    let giant = (radius, KilogramPerCubicMetre(687.0));
    let density = KilogramPerCubicMetre(1000.0);
    let id = ArchetypeId(Code::of("enceladus-like"));
    let at = |radii: f64| AstronomicalUnit::from(Metre(radii * radius.0));
    let limit = AstronomicalUnit::from(orbit::roche_limit(
        giant.0,
        giant.1,
        density,
        orbit::Rigidity::Rigid,
    ));
    let (inside, outside) = (at(1.0), at(4.0));
    // The limit is about 1.11 radii here.
    assert!(inside.0 < limit.0 && limit.0 < outside.0);
    assert_eq!(
        roche_keeps(giant, density, inside, 0.0, Some(&id)),
        Err(SystemError::AskedMoonLost {
            archetype: id.clone()
        })
    );
    assert_eq!(roche_keeps(giant, density, inside, 0.0, None), Ok(false));
    assert_eq!(
        roche_keeps(giant, density, outside, 0.0, Some(&id)),
        Ok(true)
    );
    assert_eq!(roche_keeps(giant, density, outside, 0.0, None), Ok(true));
}

#[test]
fn laplace_members_of_a_three_chain() {
    // Io-Europa-Ganymede, then Callisto out of resonance.
    assert_eq!(
        laplace_members(&[false, true, true, false]),
        [false, true, true, false]
    );
}

#[test]
fn a_pair_alone_has_no_laplace_member() {
    assert_eq!(laplace_members(&[false, true, false, true]), [false; 4]);
}

#[test]
fn a_replaced_neighbour_breaks_the_link() {
    let layout = jupiter_layout(0.128);
    let resonant = Placed {
        resonant: true,
        ..placed_at(&layout, 10.0)
    };
    // Drawn 0-1-2 all `resonant`; an asked moon took drawn 1's slot.
    let slots = [
        (resonant, Source::Drawn(0)),
        (resonant, Source::Asked(0)),
        (resonant, Source::Drawn(2)),
    ];
    assert_eq!(slot_links(&slots), [false, false, false]);
    // Without the replacement the chain links up.
    let slots = [
        (resonant, Source::Drawn(0)),
        (resonant, Source::Drawn(1)),
        (resonant, Source::Drawn(2)),
    ];
    assert_eq!(slot_links(&slots), [false, true, true]);
}

#[test]
fn an_asked_enceladus_brings_its_dione_mass() {
    let id = ArchetypeId(Code::of("enceladus-like"));
    let placement = crate::archetype::moon(&id).unwrap();
    for seed in 0..50 {
        let moon = asked_moon(&id, placement, Seed::new(seed));
        let ratio = moon.partner.expect("an Enceladus has its Dione");
        assert!((1.85e-6..=2.0e-6).contains(&ratio), "{ratio}");
        // Drawn after the four uniforms of before #1371, which keep their
        // values: mass, axis, eccentricity, longitude.
        let mut r = rng(Seed::new(seed).derive("moons/asked/enceladus-like").get());
        let u: Vec<f64> = (0..4).map(|_| uniform(&mut r)).collect();
        assert_eq!(moon.mass.0, between((1.6e-5, 2.0e-5), u[0]));
        assert_eq!(moon.radii, between(placement.axis_radii, u[1]));
        assert_eq!(moon.e, between(placement.eccentricity, u[2]));
        assert_eq!(moon.longitude, u[3]);
    }
    // A moon with no partner draws none.
    let titan = ArchetypeId(Code::of("titan-like"));
    let ranges = crate::archetype::moon(&titan).unwrap();
    assert_eq!(asked_moon(&titan, ranges, Seed::new(3)).partner, None);
}

/// Definition: a Jupiter (318 M⊕ at 5.2 au) with two drawn moons, the
/// pair between them in 2:1 when `resonant`, and the moons `asked`: its
/// regular moons and the trace that holds them. The disc holds 2e-6 of
/// the giant's mass, below the engine's drawn range (a Galilean 2e-4):
/// two moons near Rhea's mass settle their climates faster, which keeps
/// these tests under tier 1's per-test cap on CI (#1406). The tests
/// check the resonance's structure, not the size of its heat.
fn jupiter_moons(resonant: bool, asked: &[ArchetypeId]) -> (Vec<Placement>, Trace) {
    giant_moons((318.0, 5.2), 0.5, resonant, asked)
}

/// As [`jupiter_moons`], round a giant of `mass` Earth masses at `au`, the
/// first moon at the share `first` of [`FIRST_ORBIT_RADII`].
fn giant_moons(
    (mass, au): (f64, f64),
    first: f64,
    resonant: bool,
    asked: &[ArchetypeId],
) -> (Vec<Placement>, Trace) {
    let mut trace = Trace::new();
    let trial = crate::families::tests::placed(&mut trace, mass, au, 0.0, false).trial;
    let outcome = crate::planet::class_of(&trial, &trace).unwrap();
    let spin = crate::draw::placed_spin(
        outcome.class,
        &trial,
        outcome.radius,
        None,
        None,
        &mut trace,
    )
    .unwrap();
    let system = SystemNumber::new(10_000).unwrap();
    let planet = Placement {
        designation: Designation::planet(system, 0).unwrap(),
        seed: trial.seed.derive("body"),
        spin,
        trial,
        chain: None,
    };
    let state = crate::planet::model(&planet, &mut trace).unwrap();
    let disc = Disc {
        kind: DiscType::Cavity,
        ratio: 2e-6,
        dominant: None,
        weights: vec![1.0; 2],
        resonant: vec![resonant],
    };
    let draws = OrbitDraws {
        first,
        eccentricity: vec![0.5; 2],
        longitude: vec![0.25; 2],
        spacing: vec![0.5],
    };
    let moons = of_giant_with(
        (system, Seed::new(1), planet.trial.age),
        0,
        &planet,
        &state,
        (&disc, &draws),
        asked,
        &mut trace,
    )
    .unwrap();
    (moons, trace)
}

/// The nodes of `trace` under `code`.
fn count_of(trace: &Trace, code: &str) -> usize {
    (0..trace.len())
        .map(|i| serde_json::from_value::<NodeId>(i.into()).unwrap())
        .filter(|&id| trace.node(id).unwrap().code.as_str() == code)
        .count()
}

#[test]
fn a_drawn_pairs_inner_moon_carries_its_resonance_heat() {
    let (moons, trace) = jupiter_moons(true, &[]);
    assert_eq!(moons.len(), 2);
    assert!(moons[0].trial.resonance.is_some());
    assert!(moons[1].trial.resonance.is_none());
    assert_eq!(count_of(&trace, "system.moons.host-k2-over-q"), 1);
}

/// Review Focus 1: a giant with no pair records no new node.
#[test]
fn moons_with_no_pair_record_no_resonance() {
    let (moons, trace) = jupiter_moons(false, &[]);
    assert_eq!(moons.len(), 2);
    assert!(moons.iter().all(|moon| moon.trial.resonance.is_none()));
    assert_eq!(count_of(&trace, "system.moons.host-k2-over-q"), 0);
    assert_eq!(count_of(&trace, "system.moons.resonance-heat"), 0);
    // #1354: a giant's drawn moons are chondritic; the asked and captured
    // ones are checked in tier 3 (`a_giants_moons_are_chondritic`).
    assert!(moons.iter().all(|moon| moon.trial.chondritic.is_some()));
    assert_eq!(count_of(&trace, "system.moons.chondritic"), moons.len());
}

/// The first moon of [`jupiter_moons`], its published state, its cause
/// code of the eccentricity and the tide its published orbit raises in it,
/// W. That moon forms inside the ice line: it is rocky.
fn innermost_and_its_tide(resonant: bool) -> (Placement, PlanetState, String, f64) {
    let (mut moons, mut trace) = jupiter_moons(resonant, &[]);
    let inner = moons.swap_remove(0);
    let state = crate::planet::model(&inner, &mut trace).unwrap();
    assert!(state.composition.water_fraction.value().get() < 0.1);
    let orbit = &state.orbit;
    let tide = science::heat::tidal(
        Kilogram::from(*inner.trial.host_mass.value()),
        Metre::from(*state.bulk.radius.value()),
        Metre::from(*orbit.semi_major_axis.value()),
        orbit.eccentricity.value().get(),
        science::heat::ROCKY_K2_OVER_Q,
    );
    let node = trace.node(orbit.eccentricity.node()).unwrap();
    let code = node.code.as_str().to_owned();
    (inner, state, code, tide.0)
}

/// #1520: a resonance holds the inner moon of a pair on the orbit whose
/// tide is the pair's heat, the one it publishes.
#[test]
fn a_pairs_inner_moon_orbits_as_its_heat_asks() {
    let (inner, state, code, tide) = innermost_and_its_tide(true);
    assert_eq!(code, "planet.orbit.eccentricity-damped");
    let pair = inner.trial.resonance.unwrap().value().0;
    assert!((tide / pair - 1.0).abs() < 1e-3, "{tide} {pair}");
    let published = state.heat.tidal.value().0;
    assert!((published / tide - 1.0).abs() < 1e-3, "{published} {tide}");
}

/// #1520: the tides rounded long ago the orbit of a moon close to its
/// giant that no resonance feeds, and its tide went with it; its trial
/// keeps the drawn eccentricity.
#[test]
fn a_lone_moon_close_to_its_giant_goes_round() {
    let (inner, state, code, tide) = innermost_and_its_tide(false);
    assert_eq!(code, "planet.orbit.eccentricity-damped");
    let drawn = inner.trial.orbit.eccentricity.value().get();
    let left = state.orbit.eccentricity.value().get();
    assert!(left < 1e-3 * drawn, "{left} of {drawn}");
    let published = state.heat.tidal.value().0;
    assert!(
        (published - tide).abs() <= 1e-9 * tide,
        "{published} {tide}"
    );
}

/// An asked Europa brings its Ganymede: its trial carries the pair's heat;
/// the partner is not placed.
#[test]
#[ignore = "heavy: settles the asked Europa's climate, about 10 s of CPU (#1406)"]
fn an_asked_europa_is_heated_with_its_partner() {
    let europa = ArchetypeId(Code::of("europa-like"));
    let (moons, trace) = jupiter_moons(false, std::slice::from_ref(&europa));
    let asked = moons
        .iter()
        .find(|moon| moon.trial.archetype.as_ref() == Some(&europa))
        .unwrap();
    assert!(asked.trial.resonance.is_some());
    assert_eq!(count_of(&trace, "system.moons.partner-mass"), 1);
    assert_eq!(count_of(&trace, "system.moons.host-k2-over-q"), 1);
    assert_eq!(
        moons
            .iter()
            .filter(|moon| moon.trial.resonance.is_some())
            .count(),
        1
    );
}

/// #1395: an asked Europa that replaced the first drawn moon is its
/// host's innermost, pushed by an Io that is not there: the host keeps
/// Jupiter's measured `k2/Q`, a leaf of the trace.
#[test]
#[ignore = "heavy: settles the asked Europa's climate, about 10 s of CPU (#1406)"]
fn an_innermost_asked_europa_does_not_lock_its_host() {
    let europa = ArchetypeId(Code::of("europa-like"));
    let (moons, trace) = giant_moons((318.0, 5.2), 1.0, false, std::slice::from_ref(&europa));
    assert_eq!(moons[0].trial.archetype.as_ref(), Some(&europa));
    let hosts: Vec<_> = (0..trace.len())
        .map(|i| serde_json::from_value::<NodeId>(i.into()).unwrap())
        .map(|id| trace.node(id).unwrap())
        .filter(|node| node.code.as_str() == "system.moons.host-k2-over-q")
        .collect();
    let [host] = hosts[..] else {
        panic!("one k2/Q per giant: {hosts:?}");
    };
    assert!(
        matches!(host.value, timeline::NodeValue::Number { value, .. } if value == ENVELOPED_K2_OVER_Q),
        "{host:?}"
    );
}

/// #1354: every moon of a giant is chondritic: drawn, asked or captured,
/// here round Neptune (17.15 Earth masses at 30.07 au, NASA planetary fact
/// sheet).
#[test]
#[ignore = "heavy: settles the climates of Neptune's moons, about 7 s of CPU (#1461)"]
fn a_giants_moons_are_chondritic() {
    let asked = ["enceladus-like", "triton-like"].map(|id| ArchetypeId(Code::of(id)));
    let (moons, trace) = giant_moons((17.15, 30.07), 0.5, false, &asked);
    for id in &asked {
        assert!(moons.iter().any(|m| m.trial.archetype.as_ref() == Some(id)));
    }
    assert!(moons.iter().any(|m| m.trial.archetype.is_none()));
    assert!(moons.iter().all(|m| m.trial.chondritic.is_some()));
    assert_eq!(count_of(&trace, "system.moons.chondritic"), moons.len());
}
