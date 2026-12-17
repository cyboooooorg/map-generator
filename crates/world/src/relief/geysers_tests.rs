use super::*;

/// The widest `vent_cap` the system crate publishes, degrees.
const MAX_REGION_DEG: f64 = 30.0;
/// Angle, radians, between two unit vectors.
fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}

/// Whether the unit vector `e` lies at longitude `lon` degrees, modulo 360.
fn lon_close(e: [f64; 3], lon: f64) -> bool {
    let d = (e[1].atan2(e[0]).to_degrees() - lon).rem_euclid(360.0);
    d < 1e-6 || d > 360.0 - 1e-6
}

/// The fractures of an asked Enceladus: a 16° cap around its south pole.
fn enceladus_geysers() -> Geysers {
    Geysers {
        south: true,
        fractures: draw(252.1, 16.0, 30.0, 1).0,
    }
}

#[test]
fn ends_are_half_a_length_from_the_centre() {
    let f = Fracture {
        lat_deg: -80.0,
        lon_deg: 30.0,
        azimuth_deg: 90.0,
        length_km: 130.0,
    };
    let r = 252.1;
    let (a, b) = f.ends(r);
    let c = unit_at(-80.0, 30.0);
    for e in [a, b] {
        assert!((angle(c, e) * r - 65.0).abs() < 0.1);
    }
}

#[test]
fn offset_is_zero_on_the_fracture_and_spacing_away_beside_it() {
    // the centre is on it; a point 10 km across the strike is 10 km off
    let f = Fracture {
        lat_deg: -80.0,
        lon_deg: 30.0,
        azimuth_deg: 90.0,
        length_km: 130.0,
    };
    let r = 252.1;
    let (across, along) = f.offset_km(unit_at(-80.0, 30.0), r).unwrap();
    assert!(across.abs() < 1e-6 && along.abs() < 1e-6);
    let north = unit_at(-80.0 + (10.0 / r).to_degrees(), 30.0);
    assert!((f.offset_km(north, r).unwrap().0.abs() - 10.0).abs() < 0.05);
    assert!(f.offset_km(unit_at(-80.0, 30.0 + 90.0), r).is_none());
}

#[test]
fn segment_through_the_pole() {
    let f = Fracture {
        lat_deg: -90.0,
        lon_deg: 45.0,
        azimuth_deg: 0.0,
        length_km: 130.0,
    };
    let r = 252.1;
    let (a, b) = f.ends(r);
    // runs along the 45°/225° meridians
    for (e, lon) in [(a, 45.0_f64), (b, 225.0)] {
        assert!(lon_close(e, lon) || lon_close(e, lon - 180.0));
    }
    assert!(f.offset_km(unit_at(-89.0, 45.0), r).unwrap().0.abs() < 0.05);
}

#[test]
fn segment_across_the_seam() {
    let f = Fracture {
        lat_deg: -82.0,
        lon_deg: 179.0,
        azimuth_deg: 90.0,
        length_km: 130.0,
    };
    let r = 252.1;
    for lon in [178.0, -179.5] {
        assert!(f.offset_km(unit_at(-82.0, lon), r).is_some());
    }
}

#[test]
fn young_terrain_of_enceladus_reaches_about_55_south() {
    // the fractures part A draws for an Enceladus-like moon
    let g = enceladus_geysers();
    let y = YoungTerrain::of(&g, 252.1);
    assert!((25.0..=40.0).contains(&y.cap_rad.to_degrees()));
    assert!(y.covers(unit_at(-75.0, 0.0)) && !y.covers(unit_at(-45.0, 0.0)));
}

/// The meander stays within [`MAX_MEANDER_KM`], is zero without
/// length, and bends neighbours differently.
#[test]
fn meander_is_bounded_and_differs_between_neighbours() {
    for index in 0..MAX_FRACTURES {
        assert_eq!(meander_km(index, 0.3, 0.0), 0.0);
        for length in [10.0, 130.0, 5000.0] {
            for i in 0..=100 {
                let along = -0.5 + f64::from(i) / 100.0;
                let m = meander_km(index, along, length);
                assert!(m.abs() <= MAX_MEANDER_KM, "{index} {along} {length}: {m}");
            }
        }
    }
    let diff = (0..=20)
        .map(|i| {
            let along = -0.5 + f64::from(i) / 20.0;
            (meander_km(1, along, 130.0) - meander_km(2, along, 130.0)).abs()
        })
        .fold(0.0, f64::max);
    assert!(diff > 2.0, "{diff}");
}

/// The fractures of a 16° cap round the south pole of a body of
/// `radius_km` (an asked Enceladus's on 252.1 km), striking about the
/// meridian `strike_deg`, laid out from `seed`.
fn draw(
    radius_km: f64,
    region_deg: f64,
    strike_deg: f64,
    seed: u64,
) -> (Vec<Fracture>, Option<usize>) {
    let mut rng = Rng::cell(Seed::new(seed), [0; 5]);
    fractures(radius_km, region_deg, true, strike_deg, &mut rng)
}

/// Angle, degrees, of the fracture `f`'s line in the plane tangent at
/// the south pole of a body of `radius_km`, from `strike_deg`, in −90
/// to 90.
fn turn_deg(f: &Fracture, radius_km: f64, strike_deg: f64) -> f64 {
    let (a, b) = f.ends(radius_km);
    let flat = |e: [f64; 3]| [e[0] / -e[2], e[1] / -e[2]];
    let (a, b) = (flat(a), flat(b));
    let deg = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
    (deg - strike_deg + 90.0).rem_euclid(180.0) - 90.0
}

/// An asked Enceladus's fractures, over 300 seeds: three to six main
/// ones, each turned by at most 15° off the common
/// strike, all inside the 16° cap, their drawn lines at least
/// [`MIN_CLEARANCE_KM`] apart (a branch and its parent aside), all in
/// the young terrain; a branch on about a third of the bodies, and
/// every count from three to six met, none on most seeds.
#[test]
fn enceladus_fractures_vary_from_one_seed_to_the_next() {
    let (r, region, strike) = (252.1, 16.0, 30.0);
    let pole = unit_at(-90.0, 0.0);
    let mut counts = [0usize; MAX_FRACTURES + 1];
    let (mut branches, mut turned) = (0, 0);
    for seed in 0..300 {
        let (f, parent) = draw(r, region, strike, seed);
        let mains = f.len() - usize::from(parent.is_some());
        assert!((3..=6).contains(&mains), "seed {seed}: {f:?}");
        counts[mains] += 1;
        branches += usize::from(parent.is_some());
        for x in &f {
            let (a, b) = x.ends(r);
            for e in [a, b] {
                assert!(
                    angle(pole, e).to_degrees() <= region + 1e-3,
                    "seed {seed}: {x:?}"
                );
            }
        }
        let turns: Vec<f64> = f[..mains].iter().map(|x| turn_deg(x, r, strike)).collect();
        for t in &turns {
            assert!(
                t.abs() <= MAX_STRIKE_JITTER_DEG + 1e-3,
                "seed {seed}: {turns:?}"
            );
        }
        let spread = turns.iter().fold(f64::MIN, |m, t| m.max(*t))
            - turns.iter().fold(f64::MAX, |m, t| m.min(*t));
        turned += usize::from(spread > 2.0);
        let clearance = min_clearance_km(&f, r, parent);
        assert!(clearance >= MIN_CLEARANCE_KM, "seed {seed}: {clearance} km");
        let young = YoungTerrain::of(
            &Geysers {
                south: true,
                fractures: f.clone(),
            },
            r,
        );
        for (i, x) in f.iter().enumerate() {
            assert!(
                drawn_line(x, i, r).iter().all(|p| young.covers(*p)),
                "seed {seed}"
            );
        }
        if seed < 6 {
            println!(
                "seed {seed}: {mains} main, branch {}, turns {:?}°, clearance {clearance:.1} km",
                parent.is_some(),
                turns.iter().map(|t| t.round()).collect::<Vec<_>>()
            );
        }
    }
    println!(
        "main counts {:?}, branches {branches}/300, turned {turned}/300",
        &counts[3..=6]
    );
    assert!(counts[3..=6].iter().all(|&c| c > 0), "{counts:?}");
    assert!(counts.iter().all(|&c| c < 180), "{counts:?}");
    assert!((60..=140).contains(&branches), "{branches}");
    assert!(turned > 240, "{turned}");
}

/// The layout is the seed's: the same seed draws the same fractures,
/// another seed others.
#[test]
fn the_fractures_follow_the_seed() {
    assert_eq!(draw(252.1, 16.0, 30.0, 7), draw(252.1, 16.0, 30.0, 7));
    assert_ne!(draw(252.1, 16.0, 30.0, 7).0, draw(252.1, 16.0, 30.0, 8).0);
}

/// A branch leaves its parent: its drawn line starts on the parent's,
/// near one of its ends, and turns 20 to 40° off it.
#[test]
fn a_branch_starts_on_its_parent() {
    let r = 252.1;
    let (f, parent) = (0..)
        .map(|seed| draw(r, 16.0, 30.0, seed))
        .find(|(_, p)| p.is_some())
        .unwrap();
    let (p, b) = (parent.unwrap(), f.len() - 1);
    let start = drawn_line(&f[b], b, r)[0];
    let line = drawn_line(&f[p], p, r);
    let near = line
        .windows(2)
        .map(|w| segment_distance(w[0], w[1], start, start) * r)
        .fold(f64::INFINITY, f64::min);
    assert!(near < 1.0, "{near} km: {f:?}");
    let turn = (turn_deg(&f[b], r, 0.0) - turn_deg(&f[p], r, 0.0) + 90.0).rem_euclid(180.0) - 90.0;
    assert!((15.0..45.0).contains(&turn.abs()), "{turn}°");
    assert!(f[b].length_km < 0.55 * f[p].length_km, "{f:?}");
}

/// A hot body with a shell thin everywhere vents over the whole 30°
/// cap: 5000 km in radius, it would hold over a hundred fractures; it
/// stores at most twelve, spread across the cap, apart from each
/// other.
#[test]
fn a_wide_region_stores_at_most_twelve_fractures_across_it() {
    let radius = 5000.0;
    let pole = unit_at(-90.0, 0.0);
    for seed in 0..5 {
        let (f, parent) = draw(radius, MAX_REGION_DEG, 0.0, seed);
        assert!(
            (MAX_FRACTURES - 1..=MAX_FRACTURES).contains(&f.len()),
            "{f:?}"
        );
        assert!(min_clearance_km(&f, radius, parent) >= MIN_CLEARANCE_KM);
        // The outermost centres reach most of the way to the edge.
        let outer = f
            .iter()
            .map(|x| angle(pole, x.centre()).to_degrees())
            .fold(0.0, f64::max);
        assert!(
            outer > 0.7 * MAX_REGION_DEG && outer < MAX_REGION_DEG,
            "{outer}"
        );
    }
}

#[test]
fn a_tiny_region_still_has_one_fracture() {
    let (f, parent) = draw(252.0, 0.0, 0.0, 1);
    assert_eq!((f.len(), parent), (1, None));
    assert_eq!(f[0].length_km, 0.0);
}
