use super::*;
use crate::fixtures::giant_fixture;
use crate::wind;
use science::giant_storms::{GREAT_SPOT_CYCLE, JUPITER_SPOT_AGE, WHITE_SPOT_CYCLE};
use science::giant_winds::ColdWinds;
use science::units::Gyr;
use timeline::fixtures::leaf;
use timeline::{Storms, Trace};

/// The planet of `giant_fixture`, Jupiter's size and day, with the storms of
/// `profile`, `since` the start of their cycle.
fn giant(profile: StormProfile, side: Hemisphere, since: Year) -> PlanetState {
    let mut trace = Trace::new();
    let mut state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let epoch = *state.age.value() - Gyr::from(since);
    state.storms = Some(Storms {
        profile: leaf(&mut trace, "storm.profile", profile),
        hemisphere: leaf(&mut trace, "storm.side", side),
        epoch: leaf(&mut trace, "storm.epoch", epoch),
    });
    state
}

fn storms_of(state: &PlanetState, seed: u64) -> Vec<Storm> {
    let winds = wind::winds(state, wind::cold_winds(state).unwrap().unwrap()).unwrap();
    storms(state, &winds, Seed::new(seed))
}

fn count(storms: &[Storm], kind: StormKind) -> usize {
    storms.iter().filter(|s| s.kind == kind).count()
}

/// The unit vector at `latitude` and `longitude`, in degrees.
fn at(latitude: f64, longitude: f64) -> [f64; 3] {
    let (sin, cos) = latitude.to_radians().sin_cos();
    let (y, x) = longitude.to_radians().sin_cos();
    [cos * x, cos * y, sin]
}

#[test]
fn jupiter_has_its_spot_its_ovals_and_its_rings_of_cyclones() {
    for seed in 0..50 {
        let state = giant(StormProfile::Jupiter, Hemisphere::South, JUPITER_SPOT_AGE);
        let storms = storms_of(&state, seed);
        assert_eq!(count(&storms, StormKind::GreatSpot), 1);
        assert_eq!(count(&storms, StormKind::LargeOval), 1);
        // Source: 6 to 9 ovals in the chain (Rogers & Hansen 2024) and the
        // lone one of the north.
        assert!((7..=10).contains(&count(&storms, StormKind::WhiteOval)));
        // Source: eight cyclones round the north one, five round the south
        // one (Adriani et al. 2020, JGR Planets 125, 2019JE006098).
        let cyclones = |north: bool| {
            let latitude = |s: &&Storm| match s.shape {
                Shape::Disc { latitude, .. } => latitude > 0.0 && north || latitude < 0.0 && !north,
                _ => false,
            };
            storms.iter().filter(latitude).count()
        };
        assert_eq!((cyclones(true), cyclones(false)), (9, 6));
        // Source: the southern one at 1,100 km of the pole, under 1° on
        // Jupiter (Gavriel & Kaspi 2021).
        let pole = storms.iter().find(|s| s.covers([0.0, 0.0, -1.0])).unwrap();
        assert_eq!(pole.kind, StormKind::PolarCyclone);
        assert!(pole.covers(at(-89.2, 40.0)) && !pole.covers(at(-89.0, 40.0)));
        // Source: the spot is 12.2° by 9.3° in 2026 by the fit of Simon et
        // al. 2018, near 22° S.
        let spot = storms.last().unwrap();
        let Shape::Oval {
            latitude,
            longitude,
            size,
        } = spot.shape
        else {
            panic!("{spot:?}");
        };
        assert!((latitude + 22.0).abs() < 1.0, "{latitude}");
        assert!((size.length.0 - 12.2).abs() < 0.1 && (size.width.0 - 9.3).abs() < 0.1);
        assert!(spot.covers(at(latitude, longitude + 6.0)));
        assert!(!spot.covers(at(latitude, longitude + 6.2)));
        assert!(spot.covers(at(latitude + 4.6, longitude - 360.0)));
        assert!(!spot.covers(at(-latitude, longitude)));
    }
}

#[test]
fn a_giant_between_two_spots_has_none() {
    let late = Year(GREAT_SPOT_CYCLE.0 - 1.0);
    let state = giant(StormProfile::Jupiter, Hemisphere::North, late);
    let storms = storms_of(&state, 1);
    assert_eq!(count(&storms, StormKind::GreatSpot), 0);
    assert_eq!(count(&storms, StormKind::LargeOval), 1);
}

#[test]
fn saturn_has_a_hexagon_on_one_pole_and_a_white_spot_now_and_then() {
    let state = giant(StormProfile::Saturn, Hemisphere::North, Year(0.1));
    let storms = storms_of(&state, 1);
    assert_eq!(count(&storms, StormKind::GreatWhiteSpot), 1);
    let hexagon = storms
        .iter()
        .find(|s| s.kind == StormKind::Hexagon)
        .unwrap();
    let Shape::Hexagon { longitude, .. } = hexagon.shape else {
        panic!("{hexagon:?}");
    };
    // Source: the corners at 74.7° (Sánchez-Lavega et al. 2014); the middle
    // of a side is cos 30° as far from the pole's axis, at 76.8°.
    for i in 0..6 {
        let corner = longitude + 60.0 * f64::from(i);
        assert!(hexagon.covers(at(74.8, corner)) && !hexagon.covers(at(74.6, corner)));
        let side = corner + 30.0;
        assert!(hexagon.covers(at(76.9, side)) && !hexagon.covers(at(76.7, side)));
    }
    assert!(!hexagon.covers(at(-85.0, 0.0)));
    let later = giant(
        StormProfile::Saturn,
        Hemisphere::North,
        Year(WHITE_SPOT_CYCLE.0 / 2.0),
    );
    assert_eq!(count(&storms_of(&later, 1), StormKind::GreatWhiteSpot), 0);
}

#[test]
fn a_neptune_shows_a_dark_spot_half_of_the_time() {
    let mut trace = Trace::new();
    let class = PlanetClass::IceGiant;
    let state = giant_fixture(&mut trace, class, Some(WindProfile::Neptune));
    let seen = (0..1000)
        .filter(|seed| count(&storms_of(&state, *seed), StormKind::DarkSpot) > 0)
        .count();
    // Derived: a new one every 5 years, whose life is even in the logarithm
    // from 1 to 6 years, 2.8 on average, is there 55 % of the time; four
    // standard deviations of 1 000 draws on each side.
    assert!((487..=613).contains(&seen), "{seen} of 1 000");
    let uranus = giant_fixture(&mut trace, class, Some(WindProfile::Uranus));
    assert!(storms_of(&uranus, 1).is_empty());
    let mini = giant_fixture(
        &mut trace,
        PlanetClass::MiniNeptune,
        Some(WindProfile::Neptune),
    );
    assert!((0..20).all(|seed| storms_of(&mini, seed).is_empty()));
}

#[test]
fn a_giant_blown_by_its_star_has_no_storm() {
    let mut state = giant(StormProfile::Jupiter, Hemisphere::South, JUPITER_SPOT_AGE);
    let mut trace = Trace::new();
    // Source: HD 189733b, 1 200 K and a day of 2.2186 days (Showman, Lewis &
    // Fortney 2015).
    let mut star = state.sources.iter().next().unwrap().clone();
    star.equilibrium = leaf(&mut trace, "hot", science::units::Kelvin(1200.0));
    state.sources = timeline::StellarSources::new(vec![star]).unwrap();
    let day = science::units::Day(2.2186);
    state.spin.rotation_period = leaf(&mut trace, "day", day);
    let winds = wind::winds(&state, ColdWinds::Gas).unwrap();
    assert!(winds.hot_share() > 0.5);
    assert!(storms(&state, &winds, Seed::new(1)).is_empty());
}

#[test]
fn a_dark_spot_stays_in_place_until_it_goes() {
    let mut trace = Trace::new();
    let profile = Some(WindProfile::Neptune);
    let mut state = giant_fixture(&mut trace, PlanetClass::IceGiant, profile);
    let start = *state.age.value();
    let (mut spots, mut months) = (Vec::<Storm>::new(), Vec::<u32>::new());
    // Forty years, month by month.
    for month in 0..480 {
        let age = start + Gyr::from(Year(f64::from(month) / 12.0));
        state.age = leaf(&mut trace, "age", age);
        for spot in storms_of(&state, 3) {
            match spots.iter().position(|s| *s == spot) {
                Some(i) => months[i] += 1,
                None => {
                    spots.push(spot);
                    months.push(1);
                }
            }
        }
    }
    // Eight or nine births, each a spot of its own that lasts its 1 to 6
    // years; the first and the last may be cut short.
    assert!((8..=10).contains(&spots.len()), "{spots:?}");
    let whole = &months[1..months.len() - 1];
    assert!(whole.iter().all(|m| (12..=73).contains(m)), "{months:?}");
}

#[test]
fn the_storms_of_the_cells_are_the_same_on_any_number_of_threads() {
    let state = giant(StormProfile::Jupiter, Hemisphere::South, JUPITER_SPOT_AGE);
    let (storms, grid) = (storms_of(&state, 1), Grid::new(32));
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        pool.build().unwrap().install(|| cells(&storms, &grid))
    };
    let one = on(1);
    assert!(one.contains(&Some(StormKind::GreatSpot)));
    assert_eq!(one, on(2));
    assert_eq!(one, on(7));
}
