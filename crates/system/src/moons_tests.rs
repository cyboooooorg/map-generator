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
