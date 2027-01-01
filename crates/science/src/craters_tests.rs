use super::*;

/// Source: NASA Planetary Fact Sheets, surface gravity, m/s².
const EARTH: MetrePerSecondSquared = MetrePerSecondSquared(9.80);
/// Source: see [`EARTH`].
const MARS: MetrePerSecondSquared = MetrePerSecondSquared(3.71);
/// Source: see [`EARTH`].
const MERCURY: MetrePerSecondSquared = MetrePerSecondSquared(3.70);
/// Source: see [`EARTH`].
const VENUS: MetrePerSecondSquared = MetrePerSecondSquared(8.87);
/// Source: Titan's surface gravity, 1.35 m/s², and pressure, 1.5 bar
/// (Huygens, Fulchignoni et al. 2005).
const TITAN: MetrePerSecondSquared = MetrePerSecondSquared(1.35);

#[test]
fn the_chronology_matches_the_lunar_highlands() {
    // Neukum et al. 2001: about 0.063 craters of 1 km per km² at 4 Ga,
    // a constant flux over the last 3 Ga.
    assert!((crater_density(Gyr(4.0)) - 0.063).abs() < 0.002);
    assert!((crater_density(Gyr(1.0)) - 8.38e-4).abs() < 1e-5);
    assert_eq!(crater_density(Gyr(0.0)), 0.0);
}

#[test]
fn ages_invert_the_chronology() {
    for f in [0.1, 0.5, 0.9] {
        let a = age_at(f, Gyr(4.0));
        let back = crater_density(a) / crater_density(Gyr(4.0));
        assert!((back - f).abs() < 1e-6, "{f}: {back}");
    }
    // Most craters of an old surface are old.
    assert!(age_at(0.5, Gyr(4.0)).0 > 3.8);
}

#[test]
fn sizes_follow_hartmanns_piecewise_slopes() {
    assert_eq!(size_share(Kilometre(1.0)), 1.0);
    let share = |d| size_share(Kilometre(d));
    let slope = |a: f64, b: f64| (share(a) / share(b)).ln() / (b / a).ln();
    assert!((slope(0.25, 0.5) - 3.82).abs() < 1e-9);
    assert!((slope(2.0, 32.0) - 1.80).abs() < 1e-9);
    assert!((slope(100.0, 400.0) - 2.2).abs() < 1e-9);
    for b in [1.4, 64.0] {
        assert!((share(b * (1.0 - 1e-9)) / share(b) - 1.0).abs() < 1e-6);
    }
}

/// Definition: the radius of a 60 km crater, m, Hartmann's `r`.
const HALF_OF_SIXTY_KM_IN_M: f64 = 30_000.0;

#[test]
fn saturation_is_hartmanns_highlands_line_at_sixty_km() {
    // Hartmann 1984 via Minton et al. 2019: n = 0.0064 r^-1.83 per m²,
    // r in m, read as c of N(>D) = c D⁻² at 60 km.
    let c = 0.0064 * HALF_OF_SIXTY_KM_IN_M.powf(-1.83) * 1e6 * 60.0_f64.powi(2);
    assert!((c - SATURATION).abs() < 0.005, "{c}");
    // A tenth of Gault's geometric saturation, 1.54 D⁻².
    assert!((SATURATION / 1.54 - 0.1).abs() < 0.01);
    assert!((saturated_octave(Kilometre(10.0)) - 0.75 * SATURATION / 100.0).abs() < 1e-15);
}

#[test]
fn transitions_fall_in_their_measured_ranges() {
    let t = |crust, g| transition_km(crust, g).0;
    // Earth 2 to 4 km (Dence 1972), up to 5 for Melosh & Ivanov 1999.
    let earth = t(Crust::DryRock, EARTH);
    assert!((2.0..=4.5).contains(&earth), "earth {earth}");
    // Mercury 10.4 ± 4 km (Pike 1988, secondary): Talpe 2012's 8 km and
    // Barnouin et al. 2012's 10.9 km (Wiki study 68).
    let mercury = t(Crust::DryRock, MERCURY);
    assert!((6.4..=14.4).contains(&mercury), "mercury {mercury}");
    // The Moon 10 to 20 km (Pike 1980), were it a planet.
    let moon = t(Crust::DryRock, MOON_SURFACE_GRAVITY);
    assert!((10.0..=20.0).contains(&moon), "moon {moon}");
    // Mars 8.0 ± 0.5 km (Garvin & Frawley 1998, secondary; Wiki study 68).
    let mars = t(Crust::WetRock, MARS);
    assert!((7.5..=8.5).contains(&mars), "mars {mars}");
    // Ganymede 2 to 3 km (secondary sources).
    let ganymede = t(Crust::Ice, GANYMEDE_GRAVITY);
    assert!((2.0..=3.0).contains(&ganymede), "ganymede {ganymede}");
    // The law goes as 1/g.
    let ratio = t(Crust::DryRock, VENUS) / t(Crust::DryRock, EARTH);
    assert!((ratio - EARTH.0 / VENUS.0).abs() < 1e-12);
}

#[test]
fn depths_follow_pike() {
    // Simple: 0.2 D. Complex: 4.2 km at 100 km on the Moon.
    assert!((depth_km(Kilometre(10.0), MOON_TRANSITION_KM, Crust::DryRock).0 - 2.0).abs() < 1e-12);
    let hundred = depth_km(Kilometre(100.0), MOON_TRANSITION_KM, Crust::DryRock).0;
    assert!(
        (hundred - 1.044 * 100.0_f64.powf(0.301)).abs() < 1e-9,
        "{hundred}"
    );
    assert!((hundred - 4.2).abs() < 0.05, "{hundred}");
}

/// The depth and the rim of an icy crater `d` km wide under `gravity`, km.
fn icy(d: f64, gravity: MetrePerSecondSquared) -> (f64, f64) {
    let (d, t) = (Kilometre(d), transition_km(Crust::Ice, gravity));
    let lay = |law: fn(Kilometre, Kilometre, Crust) -> Kilometre| {
        with_basins(d, t, gravity, Crust::Ice, true, |t| law(d, t, Crust::Ice)).0
    };
    (lay(depth_km), lay(rim_km))
}

#[test]
fn icy_craters_follow_ganymedes() {
    // Rock's bowl below the transition (Schenk et al. 2004: 0.21 D).
    assert!((icy(1.0, GANYMEDE_GRAVITY).0 - 0.2).abs() < 1e-12);
    // Schenk 2002: 1.1 ± 0.3 km at 26 km. Schurmeier et al. 2024, Table
    // 1: 1.119, 1.036 and 1.019 km at 40, 85 and 100 km, rims 0.336, 0.311
    // and 0.306. Schenk et al. 2004, Fig. 18.2: 0.55 km at 395 km.
    for (d, depth, tolerance) in [(26.0, 1.1, 0.3), (395.0, 0.55, 0.05)] {
        let got = icy(d, GANYMEDE_GRAVITY).0;
        assert!((got - depth).abs() < tolerance, "{d} km: {got}");
    }
    for (d, depth, rim) in [
        (40.0, 1.119, 0.336),
        (85.0, 1.036, 0.311),
        (100.0, 1.019, 0.306),
    ] {
        let got = icy(d, GANYMEDE_GRAVITY);
        assert!((got.0 - depth).abs() < 0.001, "{d} km: {got:?}");
        assert!((got.1 - rim).abs() < 0.001, "{d} km: {got:?}");
    }
    // Nothing on Ganymede is 2 km deep (Schenk et al. 2004).
    for d in 3..1000 {
        assert!(icy(f64::from(d), GANYMEDE_GRAVITY).0 < 2.0, "{d} km");
    }
}

#[test]
fn icy_craters_scale_with_gravity() {
    // Half the gravity: a crater twice as wide is twice as deep, with a
    // rim twice as high.
    let half = MetrePerSecondSquared(GANYMEDE_GRAVITY.0 / 2.0);
    let ((depth, rim), (d2, r2)) = (icy(100.0, GANYMEDE_GRAVITY), icy(200.0, half));
    assert!((d2 / depth - 2.0).abs() < 1e-9 && (r2 / rim - 2.0).abs() < 1e-9);
    // No share for gravity at Mercury's either: Baker's measures rock.
    let ratio = GANYMEDE_GRAVITY.0 / MERCURY.0;
    let mercury = icy(150.0 * ratio, MERCURY).0;
    assert!((mercury / (ratio * icy(150.0, GANYMEDE_GRAVITY).0) - 1.0).abs() < 1e-9);
    // Pluto's 53.09 km crater is 2.10 to 2.89 km deep (Bray et al. 2025,
    // Planet. Sci. J. 6, 37, Table 1; 0.62 m/s², NASA Pluto fact sheet). One
    // crater the law fits: in the median Pluto's are 20 % shallower than it
    // and Charon's 27 % (Wiki study 124).
    let pluto = icy(53.09, MetrePerSecondSquared(0.62)).0;
    assert!((2.10..2.89).contains(&pluto), "{pluto}");
}

#[test]
fn rims_follow_pikes_two_fits_on_the_moon() {
    let t = MOON_TRANSITION_KM;
    let rim = |d: f64| rim_km(Kilometre(d), t, Crust::DryRock).0;
    assert!((rim(10.0) - 0.36).abs() < 1e-12);
    for d in [30.0, 100.0, 300.0] {
        let pike = 0.236 * f64::powf(d, 0.399);
        assert!((rim(d) / pike - 1.0).abs() < 1e-9, "{d}");
    }
    // Continuous where the fits meet, about 1.5 transitions.
    let onset = rim_onset() * t.0;
    assert!((22.0..24.0).contains(&onset), "{onset}");
    assert!((rim(onset * (1.0 - 1e-9)) / rim(onset) - 1.0).abs() < 1e-6);
}

#[test]
fn rings_start_at_bakers_basins() {
    let t = MOON_TRANSITION_KM;
    let ring = |d, t| ring_share(Kilometre(d), t);
    assert_eq!(ring(130.0, t), 0.0);
    assert!(ring(160.0, t) > 0.0 && ring(160.0, t) < 1.0);
    assert_eq!(ring(210.0, t), 1.0);
    // Scaled with the transition.
    assert_eq!(ring(210.0 / 2.0, t / 2.0), 1.0);
}

#[test]
fn basins_keep_bakers_share_on_mercury() {
    // Baker et al. 2012: Mercury's peak-ring basins against the Moon's,
    // 0.039 D^0.83 / (0.35 D^0.44): 0.671 at 100 km, 0.897 at 210 km,
    // the Moon's from where the fits cross, near 280 km.
    let relief = |d, g| basin_relief(Kilometre(d), g);
    let mercury = relief(100.0, MERCURY);
    assert!((mercury - 0.671).abs() < 0.001, "{mercury}");
    assert!((relief(210.0, MERCURY) - 0.897).abs() < 0.001);
    assert_eq!(relief(400.0, MERCURY), 1.0);
    // 1 at the Moon's gravity, log-interpolated between: half the
    // logarithm at the geometric mean of the two gravities.
    // The ln g interpolation is a modelling choice (#1051),
    // not a value of Baker et al.'s: no source checks it.
    assert_eq!(relief(100.0, MOON_SURFACE_GRAVITY), 1.0);
    let between = MetrePerSecondSquared((MOON_SURFACE_GRAVITY.0 * MERCURY.0).sqrt());
    assert!((relief(100.0, between) - mercury.sqrt()).abs() < 1e-9);
    // Held at Mercury's share above its gravity, 1 below the Moon's.
    assert_eq!(relief(100.0, EARTH), mercury);
    assert_eq!(relief(100.0, GANYMEDE_GRAVITY), 1.0);
}

#[test]
fn basins_follow_williams_and_zuber() {
    let t = MOON_TRANSITION_KM;
    // Complex craters and protobasins below the rings keep Pike's.
    let pike = |t| depth_km(Kilometre(100.0), t, Crust::DryRock);
    assert_eq!(
        with_basins(Kilometre(100.0), t, MERCURY, Crust::DryRock, true, pike),
        pike(t)
    );
    // Williams & Zuber 1998: 10^(0.41 (log D)^0.57) km, against Pike's
    // 1.044 D^0.301.
    for d in [300.0, 1000.0, 2000.0] {
        let want = 10f64.powf(0.41 * f64::log10(d).powf(0.57)) / (1.044 * f64::powf(d, 0.301));
        assert!((basin_share(Kilometre(d), t) - want).abs() < 1e-12, "{d}");
    }
    // A 2 000 km lunar basin about 6.5 km deep, not Pike's 10.3.
    let depth =
        depth_km(Kilometre(2000.0), t, Crust::DryRock).0 * basin_share(Kilometre(2000.0), t);
    assert!((6.3..6.7).contains(&depth), "{depth}");
    // Written in transitions.
    assert_eq!(
        basin_share(Kilometre(1000.0), t),
        basin_share(Kilometre(2000.0), t * 2.0)
    );
}

/// Source: Williams & Zuber 1998, the lunar basin depth at `d` km,
/// `10^(0.41 (log d)^0.57)` km.
fn williams_zuber(d: f64) -> f64 {
    10f64.powf(0.41 * d.log10().powf(0.57))
}

#[test]
fn mercurys_basins_take_bakers_ratio_once() {
    let t = transition_km(Crust::DryRock, MERCURY);
    let depth = |d: f64, shaped| {
        with_basins(Kilometre(d), t, MERCURY, Crust::DryRock, shaped, |t| {
            depth_km(Kilometre(d), t, Crust::DryRock)
        })
        .0
    };
    assert_eq!(ring_share(Kilometre(200.0), t), 1.0);
    // A 200 km basin: the Moon's at 200 km (Williams & Zuber, 4.56 km)
    // times Baker et al.'s Mercury over Moon fits, 0.039 D^0.83 /
    // (0.35 D^0.44) = 0.880, 4.02 km. Baker's Mercury fit alone gives
    // 3.17 km: the gap is Williams & Zuber's lunar depth against Baker's
    // lunar fit, 4.56 against 3.60 km.
    let want = williams_zuber(200.0) * 0.039 * 200f64.powf(0.83) / (0.35 * 200f64.powf(0.44));
    assert!((depth(200.0, true) / want - 1.0).abs() < 1e-9, "{want}");
    assert!((want - 4.02).abs() < 0.01, "{want}");
    // A 300 km basin, past where Baker's fits cross: the Moon's, 4.87 km
    // (Baker's Mercury fit 4.44 km, his lunar one 4.31 km).
    assert!((depth(300.0, true) / williams_zuber(300.0) - 1.0).abs() < 1e-9);
    // With air or plates, the basin scales with the transition instead.
    let s = t.0 / MOON_TRANSITION_KM.0;
    let scaled = s * williams_zuber(300.0 / s);
    assert!((depth(300.0, false) / scaled - 1.0).abs() < 1e-9);
}

#[test]
fn rock_basins_are_anchored_on_the_moon() {
    // At half the Moon's gravity rock's basins are the Moon's at twice
    // the lunar transition, 30 km (the transition's 1/g): s W&Z(D/s),
    // s = 2, whatever the body's own transition; no Baker share there.
    let half = MetrePerSecondSquared(MOON_SURFACE_GRAVITY.0 / 2.0);
    let t = transition_km(Crust::DryRock, half);
    assert_eq!(ring_share(Kilometre(1000.0), t), 1.0);
    let depth = with_basins(Kilometre(1000.0), t, half, Crust::DryRock, true, |t| {
        depth_km(Kilometre(1000.0), t, Crust::DryRock)
    })
    .0;
    assert!((depth / (2.0 * williams_zuber(500.0)) - 1.0).abs() < 1e-9);
}

#[test]
fn the_air_screens_by_its_column() {
    let earth = air_screen(Bar(1.0), STANDARD_GRAVITY).0;
    assert!((earth - AIR_FILTER_KM.0).abs() < 1e-12);
    // Venus's craters stop at 2 to 3 km, its curve turns down by 25 to
    // 32 km.
    let venus = air_screen(Bar(92.0), VENUS).0;
    assert!((2.9..3.4).contains(&venus), "{venus}");
    assert!((25.0..=34.0).contains(&(AIR_FADE * venus)));
    let titan = air_screen(Bar(1.5), TITAN).0;
    assert!((0.5..0.7).contains(&titan), "{titan}");
    assert_eq!(air_screen(Bar(0.0), MERCURY), Kilometre(0.0));
    let survival = |d, screen| air_survival(Kilometre(d), Kilometre(screen));
    assert_eq!(survival(1.0, 0.0), 1.0);
    assert_eq!(survival(2.0, venus), 0.0);
    assert_eq!(survival(40.0, venus), 1.0);
}

#[test]
fn the_crust_follows_the_lid_the_plates_and_the_water() {
    assert_eq!(crust(true, false, false, 0.0), Crust::Ice);
    // Mars keeps about 0.004 oceans under a stagnant lid; Mercury none.
    assert_eq!(crust(false, false, false, 0.004), Crust::WetRock);
    assert_eq!(crust(false, false, false, 0.0), Crust::DryRock);
    assert_eq!(crust(false, true, false, 1.0), Crust::DryRock);
    assert_eq!(crust(false, false, true, 1.0), Crust::DryRock);
}
