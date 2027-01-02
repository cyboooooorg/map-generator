// Ported from the tag `legacy-final` (`craters.rs` tests), with the cube
// seam test new: the expected values are the laws of `science::craters`.

use super::*;
use crate::fixtures::relief_body;
use science::constants::MOON_SURFACE_GRAVITY;
use science::craters::{GANYMEDE_GRAVITY, MERCURY_GRAVITY, MOON_TRANSITION_KM};
use science::units::{Kilometre, MetrePerSecondSquared};
use timeline::Trace;
use timeline::fixtures::{earth_like_fixture, leaf};

/// Source: the Moon's mean radius, 1737.4 km (NASA Moon fact sheet).
const MOON_RADIUS_KM: f64 = 1737.4;

/// The Moon: one unit `age` old, its own flux and craters, airless,
/// lunar transition.
fn moon(age: f64) -> Impacts {
    Impacts {
        radius_km: MOON_RADIUS_KM,
        units: vec![(Gyr(age), 1.0)],
        flux: 1.0,
        crater_scale: 1.0,
        transition_km: MOON_TRANSITION_KM,
        crust: Crust::DryRock,
        gravity: MOON_SURFACE_GRAVITY,
        air_km: Kilometre(0.0),
        impact_shaped: true,
    }
}

/// Source: lunar craters of 20 km or more, 5 185 (Head et al. 2010,
/// *Science* 329, 1504, doi:10.1126/science.1195050).
const HEAD_COUNT: f64 = 5185.0;

fn crater(diameter_km: f64, shape: u64) -> Crater {
    Crater {
        centre: [1.0, 0.0, 0.0],
        diameter_km,
        age: Gyr(1.0),
        shape,
    }
}

/// A profile on an infinitely fine grid, on an impact-shaped body under
/// gravity `gravity`.
fn profile(diameter_km: f64, transition: Kilometre, gravity: MetrePerSecondSquared) -> Profile {
    let impacts = Impacts {
        transition_km: transition,
        gravity,
        ..moon(4.0)
    };
    Profile::shaped(&crater(diameter_km, 3), &impacts, 0.0)
}

#[test]
fn counts_follow_the_chronology() {
    // The Moon: about 6 000 craters of 20 km or more on a 4 Ga surface
    // (5 185 counted by Head et al. 2010), below saturation.
    let found = field(&moon(4.0), Seed::new(7), 20.0, None);
    let area = 4.0 * PI * MOON_RADIUS_KM * MOON_RADIUS_KM;
    let expected = crater_density(Gyr(4.0)) * size_share(Kilometre(20.0)) * area;
    let n = found.len() as f64;
    assert!((n / expected - 1.0).abs() < 0.05, "{n} vs {expected}");
    assert!(
        (n / HEAD_COUNT - 1.0).abs() < 0.2,
        "{n} vs Head's {HEAD_COUNT}"
    );
    assert!(found.iter().all(|c| c.diameter_km >= 20.0));
    assert!(found.windows(2).all(|w| w[0].age.0 >= w[1].age.0));
    assert!(field(&moon(0.0), Seed::new(7), 20.0, None).is_empty());
}

#[test]
fn craters_depend_on_the_seed() {
    let a = field(&moon(3.0), Seed::new(7), 30.0, None);
    assert_eq!(a, field(&moon(3.0), Seed::new(7), 30.0, None));
    assert_ne!(a, field(&moon(3.0), Seed::new(8), 30.0, None));
}

#[test]
fn saturation_keeps_the_youngest_craters() {
    // Craters of a quarter km on a 4 Ga surface are saturated: those
    // kept are the youngest formed. A small moon, 50 km in radius.
    let small = Impacts {
        radius_km: 50.0,
        ..moon(4.0)
    };
    let fill = OctaveFill::new(&small, small.units[0], -2);
    assert!(fill.kept < 0.5 * fill.formed, "{fill:?}");
    let cutoff = age_at(fill.kept / fill.formed * 1.0001, Gyr(4.0));
    let quarter: Vec<Crater> = field(&small, Seed::new(1), 0.25, None)
        .into_iter()
        .filter(|c| c.diameter_km < 0.5)
        .collect();
    assert!(!quarter.is_empty());
    assert!(quarter.iter().all(|c| c.age.0 <= cutoff.0));
}

#[test]
fn the_flux_raises_the_craters_up_to_saturation_only() {
    let kept = |age: f64, flux: f64| {
        let impacts = Impacts { flux, ..moon(age) };
        OctaveFill::new(&impacts, impacts.units[0], -2).kept
    };
    for flux in [0.7, 1.0, 1.8] {
        assert_eq!(kept(4.0, flux), saturated_octave(Kilometre(0.25)));
    }
    let young = kept(0.1, 1.8) / kept(0.1, 0.7);
    assert!((young - 1.8 / 0.7).abs() < 1e-9, "{young}");
}

#[test]
fn dense_air_filters_small_impactors() {
    let count = |air_km| {
        let impacts = Impacts {
            air_km: Kilometre(air_km),
            ..moon(0.5)
        };
        field(&impacts, Seed::new(3), 1.0, None)
            .iter()
            .filter(|c| c.diameter_km < 4.0)
            .count()
    };
    // Venus's column screens craters under about 3.2 km.
    let (airless, dense) = (count(0.0), count(3.2));
    assert!(airless > 1000, "{airless}");
    assert!(dense * 100 < airless, "{dense} of {airless}");
}

#[test]
fn cube_cells_cover_the_sphere() {
    let n = 7;
    let step = 2.0 / f64::from(n);
    let mut total = 0.0;
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (-1.0 + step * f64::from(i), -1.0 + step * f64::from(j));
            total += solid_angle(a, a + step, b, b + step);
        }
    }
    assert!((6.0 * total - 4.0 * PI).abs() < 1e-9);
    for face in 0..6 {
        let p = cube_point(face, 0.3, -0.8);
        let axis = (face / 2) as usize;
        assert!(p[axis].abs() >= p[(axis + 1) % 3].abs().max(p[(axis + 2) % 3].abs()));
    }
}

#[test]
fn a_fresh_crater_has_a_cavity_a_rim_and_ejecta() {
    // On the Moon a 10 km crater is a simple bowl, 2 km deep under a rim
    // of 0.36 km.
    let p = profile(10.0, MOON_TRANSITION_KM, MOON_SURFACE_GRAVITY);
    let at = |r: f64| p.blend(r, (1.0, 0.0), 0.0, 0.0);
    assert!((at(0.0) - (360.0 - 2000.0)).abs() < 1.0, "{}", at(0.0));
    let rim = at(1.0);
    assert!(rim > 200.0 && rim > at(0.5) && rim > at(1.5), "{rim}");
    assert!(at(1.5) > at(2.4) && at(2.4) > 0.0);
    assert_eq!(at(3.5), 0.0);
}

#[test]
fn a_small_craters_rim_does_not_alias() {
    // The highest cell of the rim must not depend on where the cells
    // fall by more than a third of the rim at any resolution.
    let full = profile(10.0, MOON_TRANSITION_KM, MOON_SURFACE_GRAVITY).rim;
    for cells in [4.0, 6.0, 8.0, 12.0] {
        let p = Profile::shaped(&crater(10.0, 0), &moon(4.0), 2.0 / cells);
        let crest = |offset: f64| {
            (-40..=40)
                .map(|i| {
                    let r = ((f64::from(i) + offset) / (0.5 * cells)).abs();
                    p.blend(r, (1.0, 0.0), 0.0, 0.0)
                })
                .fold(f64::MIN, f64::max)
        };
        let (lo, hi) = (0..20)
            .map(|k| crest(f64::from(k) / 20.0))
            .fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c), b.max(c)));
        assert!(
            hi - lo <= full / 3.0,
            "{cells}: crest {lo}..{hi}, rim {full}"
        );
    }
}

#[test]
fn large_craters_have_flat_floors_and_peaks() {
    let t = MOON_TRANSITION_KM;
    let complex = profile(50.0, t, MOON_SURFACE_GRAVITY);
    assert!(complex.floor > 0.25 && complex.peak > 0.0 && complex.ring == 0.0);
    assert!(complex.depth < 0.5 * 0.2 * 50_000.0);
    // Pike: a 100 km lunar crater is about 4.2 km deep.
    assert!((profile(100.0, t, MOON_SURFACE_GRAVITY).depth - 4200.0).abs() < 100.0);
    // No ring below the protobasins (137 km), a ring and a peak in
    // between, a peak ring alone from 207 km (Baker et al. 2011).
    assert_eq!(profile(130.0, t, MOON_SURFACE_GRAVITY).ring, 0.0);
    let proto = profile(160.0, t, MOON_SURFACE_GRAVITY);
    assert!(proto.ring > 0.0 && proto.peak > 0.0);
    let basin = profile(210.0, t, MOON_SURFACE_GRAVITY);
    assert!(basin.ring > 0.0 && basin.peak == 0.0);
    // A lower transition turns an 8 km crater complex.
    assert_eq!(profile(8.0, t, MOON_SURFACE_GRAVITY).floor, 0.0);
    assert!(profile(8.0, Kilometre(4.0), MOON_SURFACE_GRAVITY).floor > 0.0);
}

#[test]
fn basins_keep_their_share_of_relief_and_craters_their_depth() {
    let t = MOON_TRANSITION_KM;
    let (mercury, moon) = (MERCURY_GRAVITY, MOON_SURFACE_GRAVITY);
    // Below the protobasins, Pike's depth and rim whatever the gravity.
    assert_eq!(
        profile(100.0, t, mercury).depth,
        profile(100.0, t, moon).depth
    );
    assert_eq!(profile(100.0, t, mercury).rim, profile(100.0, t, moon).rim);
    // A 210 km peak-ring basin on Mercury keeps Baker et al.'s (2012)
    // ratio of their fits, 0.039 D^0.83 / (0.35 D^0.44), of the Moon's.
    let share = 0.039 * 210f64.powf(0.83) / (0.35 * 210f64.powf(0.44));
    let (low, whole) = (profile(210.0, t, mercury), profile(210.0, t, moon));
    for (a, b) in [
        (low.depth, whole.depth),
        (low.rim, whole.rim),
        (low.ring, whole.ring),
    ] {
        assert!((a / b - share).abs() < 1e-9, "{a} {b}");
    }
    // Past where the fits cross, near 280 km, the Moon's whole relief.
    assert_eq!(
        profile(400.0, t, mercury).depth,
        profile(400.0, t, moon).depth
    );
}

#[test]
fn harmonics_match_their_trigonometric_form() {
    let terms = [(0.3, -0.2), (0.5, 0.1), (-0.4, 0.4), (0.2, 0.0)];
    for theta in [0.0f64, 0.7, 2.0, -2.9] {
        let direct: f64 = terms
            .iter()
            .zip(3u32..)
            .map(|(&(ac, as_), k)| {
                let k = f64::from(k);
                (ac * (k * theta).cos() - as_ * (k * theta).sin()) * 2.0 / k
            })
            .sum();
        let fast = Profile::wave(&terms, 3, (theta.cos(), theta.sin()));
        assert!((direct - fast).abs() < 1e-12);
    }
}

/// The face of cell `k` of `grid`.
fn face(grid: &Grid, k: usize) -> usize {
    k / (grid.n() as usize).pow(2)
}

#[test]
fn a_crater_crosses_the_cube_seams_whole() {
    // On a cube edge and on a corner, the crater digs every cell within
    // its floor whatever their face, and nothing beyond its reach.
    let grid = Grid::new(32);
    let impacts = moon(4.0);
    let s = 1.0 / 3.0_f64.sqrt();
    let h = 1.0 / 2.0_f64.sqrt();
    for (centre, faces) in [([h, h, 0.0], 2), ([s, s, s], 3)] {
        let crater = Crater {
            centre,
            diameter_km: 400.0,
            age: Gyr(1.0),
            shape: 5,
        };
        let radius = 0.5 * crater.diameter_km / impacts.radius_km;
        let mut height = vec![0.0_f32; grid.cell_count()];
        assert_eq!(draw(&grid, &impacts, &[crater], &mut height, None), 1);
        let angle = |k: usize| dot(grid.point(k), centre).clamp(-1.0, 1.0).acos();
        let mut floor_faces = std::collections::BTreeSet::new();
        for (k, &hk) in height.iter().enumerate() {
            let r = angle(k) / radius;
            if r < 0.8 {
                assert!(hk < 0.0, "{centre:?} cell {k} at {r}: {hk}");
                floor_faces.insert(face(&grid, k));
            }
            if angle(k) > reach(radius) {
                assert_eq!(hk, 0.0, "{centre:?} cell {k} at {r}");
            }
        }
        assert_eq!(floor_faces.len(), faces, "{centre:?}");
    }
}

#[test]
fn a_crater_under_the_sea_leaves_nothing() {
    let grid = Grid::new(16);
    let mut height = vec![-1000.0_f32; grid.cell_count()];
    let craters = [crater(400.0, 1)];
    assert_eq!(draw(&grid, &moon(4.0), &craters, &mut height, Some(0.0)), 0);
    assert!(height.iter().all(|&h| h == -1000.0));
    assert_eq!(draw(&grid, &moon(4.0), &craters, &mut height, None), 1);
}

#[test]
fn impacts_are_read_from_the_state() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    let impacts = Impacts::read(&state).unwrap();
    // A plate world: dry rock at 9.8 m/s², air, Earth's column.
    assert!(
        (impacts.transition_km.0 - transition_km(Crust::DryRock, MetrePerSecondSquared(9.8)).0)
            .abs()
            < 1e-12
    );
    assert_eq!(impacts.gravity, *state.bulk.surface_gravity.value());
    assert_eq!(impacts.crust, Crust::DryRock);
    // The units and impacts are the state's own, whatever their values.
    let surface = state.surface.as_ref().unwrap();
    let unit = &surface.terrain.units[0];
    assert_eq!(
        impacts.units,
        vec![(*unit.age.value(), unit.share.value().get())]
    );
    assert_eq!(impacts.flux, surface.impacts.flux.value().0);
    assert_eq!(impacts.crater_scale, surface.impacts.crater_scale.value().0);
}

/// An airless body of the Moon's gravity and radius, `regime`, no liquid.
fn airless(trace: &mut Trace, regime: TectonicRegime) -> PlanetState {
    let mut state = relief_body(trace, regime, Metre(MOON_RADIUS_KM * 1e3), 1.62, None);
    state.surface.as_mut().unwrap().atmosphere = None;
    state
}

#[test]
fn airless_worlds_without_plates_are_impact_shaped() {
    let mut trace = Trace::new();
    for regime in [TectonicRegime::Stagnant, TectonicRegime::Episodic] {
        let impacts = Impacts::read(&airless(&mut trace, regime)).unwrap();
        assert!(impacts.impact_shaped, "{regime:?}");
    }
    // A heat pipe (Io), plates or air: whole relief, whole basins.
    for regime in [TectonicRegime::HeatPipe, TectonicRegime::Plates] {
        let impacts = Impacts::read(&airless(&mut trace, regime)).unwrap();
        assert!(!impacts.impact_shaped, "{regime:?}");
    }
    let mut state = earth_like_fixture(&mut trace, 4.57);
    state.surface.as_mut().unwrap().regime =
        leaf(&mut trace, "surface.regime", TectonicRegime::Stagnant);
    assert!(!Impacts::read(&state).unwrap().impact_shaped);
}

#[test]
fn the_noise_keeps_the_depth_of_a_60_km_crater() {
    // On the Moon, a crater of 60 km: Pike's depth
    // 1.044 D^0.301 from the rim's crest to the floor, 3.6 km.
    let cap = noise_cap_km(&moon(4.0));
    let pike = 1.044 * f64::powf(60.0, 0.301);
    assert!((cap - pike).abs() < 1e-9, "{cap} vs {pike}");
    // Ganymede's deepest crater is 1.1 ± 0.3 km deep at 26 km (Schenk
    // 2002): wider ones are shallower.
    let ice = Impacts {
        crust: Crust::Ice,
        transition_km: transition_km(Crust::Ice, GANYMEDE_GRAVITY),
        gravity: GANYMEDE_GRAVITY,
        ..moon(4.0)
    };
    let cap = noise_cap_km(&ice);
    assert!((cap - 1.1).abs() < 0.3, "{cap}");
    // Enceladus, 0.113 m/s² (NASA fact sheet): under the 4.4 km from its
    // lowest to its highest point on 2.2 km cells (Wiki study 125).
    let gravity = MetrePerSecondSquared(0.113);
    let enceladus = Impacts {
        transition_km: transition_km(Crust::Ice, gravity),
        gravity,
        ..ice
    };
    let cap = noise_cap_km(&enceladus);
    assert!((1.1..4.4).contains(&cap), "{cap}");
}

#[test]
fn the_cap_shrinks_only_a_wider_relief() {
    let mut height = vec![-3000.0, 0.0, 5000.0];
    cap_relief(&mut height, 4.0);
    assert_eq!(height, vec![-1500.0, 0.0, 2500.0]);
    cap_relief(&mut height, 4.0);
    assert_eq!(height, vec![-1500.0, 0.0, 2500.0]);
}

#[test]
fn no_crater_centred_in_the_young_cap() {
    use super::super::geysers::unit_at;
    let young = YoungTerrain {
        pole: unit_at(-90.0, 0.0),
        cap_rad: 35.0_f64.to_radians(),
    };
    let all = field(&moon(4.0), Seed::new(7), 20.0, None);
    let inside = all.iter().filter(|c| young.covers(c.centre)).count();
    assert!(inside > 0, "the cap holds no crater to remove");
    let kept = outside_young(field(&moon(4.0), Seed::new(7), 20.0, None), Some(&young));
    assert!(kept.iter().all(|c| !young.covers(c.centre)));
    assert_eq!(kept.len(), all.len() - inside);
    assert_eq!(outside_young(all.clone(), None).len(), all.len());
}

/// Each unit keeps its craters on its own ground, at its full density: with
/// two units of one age, the body has the craters of a single one.
#[test]
fn placed_units_keep_their_craters_on_their_ground() {
    let lanes = Lanes::with(0.65, Seed::new(5));
    let body = |bright: f64, dark: f64| Impacts {
        units: vec![(Gyr(bright), 0.65), (Gyr(dark), 0.35)],
        ..moon(1.0)
    };
    let drawn = |b, d| field(&body(b, d), Seed::new(7), 20.0, Some(&lanes));
    assert!(drawn(3.5, 0.0).iter().all(|c| lanes.covers(c.centre)));
    assert!(drawn(0.0, 3.5).iter().all(|c| !lanes.covers(c.centre)));
    let whole = field(&moon(3.5), Seed::new(7), 20.0, None).len() as f64;
    let placed = drawn(3.5, 3.5).len() as f64;
    // Two Poisson draws: within four standard deviations.
    assert!(
        (placed - whole).abs() < 4.0 * (2.0 * whole).sqrt(),
        "{placed} {whole}"
    );
}
