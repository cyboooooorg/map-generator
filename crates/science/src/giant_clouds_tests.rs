use super::*;

/// The clouds of a giant that radiates at `effective` under a cold cloud,
/// all of it its own heat.
fn at(kind: ColdWinds, mass: f64, effective: f64) -> GiantClouds {
    let heat = WattPerSquareMetre(STEFAN_BOLTZMANN * effective.powi(4));
    GiantClouds::new(kind, EarthMass(mass), Kelvin(0.0), heat).unwrap()
}

/// Source: the masses (NASA fact sheets) and the effective temperatures
/// (Guillot & Gautier 2014, Table 2) of the four giants.
fn solar_system() -> [GiantClouds; 4] {
    [
        at(ColdWinds::Gas, 317.8, 124.4),
        at(ColdWinds::Gas, 95.2, 95.0),
        at(ColdWinds::Uranus, 14.5, 59.1),
        at(ColdWinds::Neptune, 17.1, 59.3),
    ]
}

/// Back to sRGB, 0 to 255.
fn srgb(colour: Reflectance) -> [f64; 3] {
    colour.map(|c| (1.055 * c.powf(1.0 / 2.4) - 0.055) * 255.0)
}

fn assert_colour(clouds: &GiantClouds, band: Option<Band>, expected: Srgb) {
    let found = srgb(clouds.colour(band));
    for (f, e) in found.iter().zip(expected) {
        assert!((f - e).abs() < 1.0, "{found:?} against {expected:?}");
    }
}

/// Source: ammonia at 0.72 to 0.84 bar on Jupiter (Atreya & Wong 2005),
/// methane near 1.5 bar on Uranus and Neptune (Irwin et al. 2022,
/// arXiv:2201.04516).
#[test]
fn the_giants_show_their_known_clouds() {
    let [jupiter, saturn, uranus, neptune] = solar_system();
    assert_eq!(jupiter.top(), Cloud::Ammonia);
    assert_eq!(saturn.top(), Cloud::Ammonia);
    assert_eq!(uranus.top(), Cloud::Methane);
    assert_eq!(neptune.top(), Cloud::Methane);
    let base = |c: &GiantClouds| c.base().unwrap().0;
    assert!(
        (0.72..=0.84).contains(&base(&jupiter)),
        "{jupiter:?} {}",
        base(&jupiter)
    );
    assert!((base(&uranus) - 1.5).abs() < 0.4, "{}", base(&uranus));
    assert!((base(&neptune) - 1.5).abs() < 0.4, "{}", base(&neptune));
    assert!(base(&saturn) > base(&jupiter));
    // The two bases that carry Jupiter's and Saturn's colours are the laws'.
    assert!(
        (base(&jupiter) - AMMONIA_BASES.0).abs() < 0.01,
        "{}",
        base(&jupiter)
    );
    assert!(
        (base(&saturn) - AMMONIA_BASES.1).abs() < 0.01,
        "{}",
        base(&saturn)
    );
}

/// Source: the discs measured by Karkoschka (1994) and the bands of the
/// Hubble maps (OPAL), as study 119 of the Wiki computed their colours.
#[test]
fn the_giants_have_their_measured_colours() {
    let [jupiter, saturn, uranus, neptune] = solar_system();
    assert_colour(&jupiter, Some(Band::Zone), [197.0, 201.0, 191.0]);
    assert_colour(&jupiter, Some(Band::Belt), [178.0, 168.0, 148.0]);
    assert_colour(&saturn, None, [195.0, 183.0, 154.0]);
    assert_colour(&uranus, None, [162.0, 196.0, 202.0]);
    assert_colour(&neptune, Some(Band::Belt), [141.0, 183.0, 202.0]);
}

/// Source: ammonia up to about 150 K, water about 250 K, clear from about
/// 350 K, silicates from 900 K (Sudarsky et al. 2000).
#[test]
fn the_clouds_follow_the_temperature() {
    let top = |t: f64| at(ColdWinds::Gas, 317.8, t).top();
    assert_eq!(top(150.0), Cloud::Ammonia);
    assert_eq!(top(250.0), Cloud::Water);
    assert_eq!(top(350.0), Cloud::Clear);
    assert_eq!(top(600.0), Cloud::Clear);
    assert_eq!(top(1200.0), Cloud::DeepSilicate);
    assert_eq!(top(1700.0), Cloud::Silicate);
    assert_eq!(at(ColdWinds::Neptune, 8.0, 600.0).top(), Cloud::Haze);
    assert_eq!(at(ColdWinds::Neptune, 8.0, 800.0).top(), Cloud::Clear);
    assert_colour(&at(ColdWinds::Neptune, 8.0, 600.0), None, TITAN);
    assert_colour(&at(ColdWinds::Gas, 317.8, 240.0), None, WATER);
    assert_colour(&at(ColdWinds::Gas, 317.8, 1200.0), None, HOT);
    // Definition: a reflectance of 0.135 is sRGB 103.
    assert_colour(&at(ColdWinds::Gas, 317.8, 2500.0), None, [103.0; 3]);
}

/// Source: the methane of Jupiter, Saturn, Uranus and Neptune over the Sun's,
/// from the fit of Welbanks et al. (2019, arXiv:1912.04904), within its
/// 0.06 dex.
#[test]
fn a_lighter_giant_holds_more_gas() {
    let dex = |mass: f64| at(ColdWinds::Gas, mass, 100.0).enrichment.log10();
    for (mass, expected) in [(317.8, 0.38), (95.2, 0.96), (14.5, 1.87), (17.1, 1.79)] {
        assert!((dex(mass) - expected).abs() < 0.06, "{mass}: {}", dex(mass));
    }
    // A gas never makes more than half of the air.
    assert_eq!(at(ColdWinds::Neptune, 1.0, 100.0).share(Gas::Water), 0.5);
}

/// The colour never jumps: the steepest blend, 11 K from water's white to the
/// clear air's blue, moves the red by 0.035 in 0.5 K.
#[test]
fn the_colour_changes_without_a_step() {
    for (kind, mass) in [
        (ColdWinds::Gas, 317.8),
        (ColdWinds::Gas, 95.2),
        (ColdWinds::Uranus, 14.5),
        (ColdWinds::Neptune, 2.0),
    ] {
        let mut last = at(kind, mass, 20.0).colour(Some(Band::Belt));
        for i in 41..4000 {
            let t = f64::from(i) / 2.0;
            let next = at(kind, mass, t).colour(Some(Band::Belt));
            for (a, b) in last.iter().zip(next) {
                assert!((0.0..=1.0).contains(&b));
                assert!((a - b).abs() < 0.04, "{kind:?} {mass} {t} K: {a} to {b}");
            }
            last = next;
        }
    }
}

/// Source: Jupiter's heat, 5.44 W/m², and its light, what is left of its
/// 124.4 K: 121.6 K without its Bond albedo of 0.343 (Guillot & Gautier 2014,
/// Table 2).
#[test]
fn starlight_and_heat_add_up() {
    let jupiter = GiantClouds::new(
        ColdWinds::Gas,
        EarthMass(317.8),
        Kelvin(121.6),
        WattPerSquareMetre(5.44),
    )
    .unwrap();
    assert!((jupiter.effective().0 - 124.4).abs() < 3.0);
}

#[test]
fn a_giant_without_mass_light_or_heat_has_no_clouds() {
    let new = |mass, t, heat| {
        GiantClouds::new(
            ColdWinds::Gas,
            EarthMass(mass),
            Kelvin(t),
            WattPerSquareMetre(heat),
        )
    };
    assert!(new(318.0, 100.0, 1.0).is_some());
    assert!(new(318.0, 0.0, 0.0).is_none());
    assert!(new(0.0, 100.0, 1.0).is_none());
    assert!(new(318.0, -1.0, 1.0).is_none());
    assert!(new(318.0, 100.0, -1.0).is_none());
    assert!(new(f64::NAN, 100.0, 1.0).is_none());
    assert!(new(f64::INFINITY, 100.0, 1.0).is_none());
    assert!(new(318.0, f64::NAN, 1.0).is_none());
    assert!(new(318.0, 100.0, f64::NAN).is_none());
}

/// Source: Jupiter's storms on a Hubble map of 2015 (study 121 of the Wiki,
/// § 7), and the contrasts of Neptune's dark spot, -0.166 at 467 nm and -0.119
/// at 547 nm (Wong et al. 2022, Table 3), close to the blue and the green: the
/// tolerance, 0.03, covers the width of the two colours. That of Jupiter, 1.5
/// of 255, covers the bands of `solar_system`, close to Jupiter's but not it.
#[test]
fn storms_have_their_measured_colours() {
    let [jupiter, _, _, neptune] = solar_system();
    for (tint, expected) in [
        (Tint::GreatSpot, [193.0, 178.0, 142.0]),
        (Tint::OvalBa, [197.0, 193.0, 167.0]),
        (Tint::WhiteOval, [201.0, 204.0, 192.0]),
    ] {
        for (f, e) in srgb(jupiter.storm_colour(tint)).iter().zip(expected) {
            assert!((f - e).abs() < 1.5, "{tint:?}: {f} against {e}");
        }
    }
    let (spot, calm) = (neptune.storm_colour(Tint::DarkSpot), neptune.colour(None));
    let contrast = |i: usize| spot[i] / calm[i] - 1.0;
    assert!((contrast(1) + 0.119).abs() < 0.03, "{}", contrast(1));
    assert!((contrast(2) + 0.166).abs() < 0.03, "{}", contrast(2));
}
