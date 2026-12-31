use super::*;
use crate::constants::{DAY, JUPITER_SIDEREAL_DAY, SATURN_SIDEREAL_DAY};

/// A giant far from any star.
fn cold(cold: ColdWinds, radius: f64, gravity: f64, rotation: Second) -> Giant {
    Giant {
        cold,
        radius: Metre(radius),
        gravity: MetrePerSecondSquared(gravity),
        rotation,
        // Definition: a year of 30 Julian years, far longer than the day.
        year: Second(30.0 * 365.25 * DAY.0),
        equilibrium: Kelvin(0.0),
    }
}

/// Source: Jupiter's equatorial radius and `G M / R²` there (NASA fact sheet).
fn jupiter() -> Giant {
    cold(ColdWinds::Gas, 71_492e3, 24.79, JUPITER_SIDEREAL_DAY)
}

/// Source: Saturn's equatorial radius and `G M / R²` there (NASA fact sheet).
fn saturn() -> Giant {
    cold(ColdWinds::Gas, 60_268e3, 10.44, SATURN_SIDEREAL_DAY)
}

fn uranus_like() -> Giant {
    cold(ColdWinds::Uranus, 25_559e3, 8.94, URANUS_SIDEREAL_DAY)
}

fn neptune_like() -> Giant {
    cold(ColdWinds::Neptune, 24_764e3, 11.2, NEPTUNE_SIDEREAL_DAY)
}

/// Source: HD 189733b as Koll & Komacek 2018 and Showman et al. 2015 take
/// it: 23 m/s², 1 200 K, a day equal to its year of 2.2186 days.
fn hd_189733b() -> Giant {
    Giant {
        cold: ColdWinds::Gas,
        radius: Metre(8.1e7),
        gravity: MetrePerSecondSquared(23.0),
        rotation: Second(2.2186 * DAY.0),
        year: Second(2.2186 * DAY.0),
        equilibrium: Kelvin(1200.0),
    }
}

fn winds(giant: &Giant) -> GiantWinds {
    GiantWinds::new(giant).unwrap()
}

/// The first latitude, from the equator, where the wind changes sign.
fn first_zero(winds: &GiantWinds) -> f64 {
    let sign = winds.at(Degree(0.0)).0.signum();
    (0..900)
        .map(|i| f64::from(i) / 10.0)
        .find(|phi| winds.at(Degree(*phi)).0 * sign < 0.0)
        .unwrap()
}

/// The mean of the eastward and of the westward jets' peaks past `from`
/// degrees.
fn mean_peaks(winds: &GiantWinds, from: i32) -> (f64, f64) {
    let u = |i: i32| winds.at(Degree(f64::from(i) / 10.0)).0;
    let (mut east, mut west) = (Vec::new(), Vec::new());
    for i in from * 10..899 {
        if u(i) > u(i - 1) && u(i) >= u(i + 1) {
            east.push(u(i));
        } else if u(i) < u(i - 1) && u(i) <= u(i + 1) {
            west.push(u(i));
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    (mean(&east), mean(&west))
}

/// The eastward jets from pole to pole: the maxima of the wind.
fn eastward_jets(winds: &GiantWinds) -> usize {
    let u: Vec<f64> = (-900..=900)
        .map(|i| winds.at(Degree(f64::from(i) / 10.0)).0)
        .collect();
    let mut jets = 0;
    let mut rising = false;
    for pair in u.windows(2) {
        if pair[1] > pair[0] {
            rising = true;
        } else if pair[1] < pair[0] && rising {
            jets += usize::from(pair[0] > 0.0);
            rising = false;
        }
    }
    jets
}

/// Saturn's jet is predicted: the speed is fitted on Jupiter alone.
#[test]
fn saturn_has_its_equatorial_jet() {
    let winds = self::winds(&saturn());
    let peak = winds.at(Degree(0.0)).0;
    // Source: peaks of 280 and 298 m/s, edges at 28.3° S and 29.3° N, in
    // García-Melendo et al. 2011's profile in the frame of
    // SATURN_SIDEREAL_DAY (study 117 § 2). Within 15 % and 1.5°.
    assert!((peak / 289.0 - 1.0).abs() < 0.15, "{peak} m/s");
    let edge = first_zero(&winds);
    assert!((edge - 28.8).abs() < 1.5, "edge at {edge}°");
}

#[test]
fn jupiter_has_its_jets_and_its_bands() {
    let winds = self::winds(&jupiter());
    // Source: edges at 15.8° S and 15.2° N, 14 eastward jets (Tollefson et
    // al. 2017's profile, study 117 § 2). A symmetric wind with its two
    // equatorial peaks as one has an odd count: 13 or 15.
    let edge = first_zero(&winds);
    assert!((edge - 15.5).abs() < 1.5, "edge at {edge}°");
    let jets = eastward_jets(&winds);
    assert!([13, 15].contains(&jets), "{jets} eastward jets");
    // Source: the Equatorial Zone lies between the eastward jets at ±7°
    // (Ingersoll et al. 2004, as quoted on the page), the equatorial belts from there to the
    // westward jets at 18 to 20° (study 117 § 2).
    for (latitude, band) in [
        (0.0, Band::Zone),
        (5.0, Band::Zone),
        (12.0, Band::Belt),
        (-12.0, Band::Belt),
    ] {
        assert_eq!(winds.band(Degree(latitude)), Some(band), "at {latitude}°");
    }
}

#[test]
fn ice_giants_keep_their_measured_winds() {
    // Source: Hammel's form of Uranus's winds, 170 (0.6 cos φ - cos 3φ),
    // as given by Soyuer et al. 2022 (arXiv:2210.17389): another fit than
    // the module's, within 60 m/s of it.
    let uranus = winds(&uranus_like());
    for phi in [0.0_f64, 20.0, 40.0, 60.0, 80.0] {
        let hammel = 170.0 * (0.6 * phi.to_radians().cos() - (3.0 * phi).to_radians().cos());
        let u = uranus.at(Degree(phi)).0;
        assert!((u - hammel).abs() < 60.0, "{u} against {hammel} at {phi}°");
    }
    // Source: Voyager's cloud speeds (Limaye & Sromovsky 1991): the mean of
    // the four between 0.65° and 3.35° is -415 m/s, of the five between
    // 69.16° and 72.81° S 253 m/s.
    let neptune = winds(&neptune_like());
    for (phi, wind) in [(2.0, -415.0), (-71.0, 253.0)] {
        let u = neptune.at(Degree(phi)).0;
        assert!((u - wind).abs() < 30.0, "{u} against {wind} at {phi}°");
    }
}

/// Source: past the equatorial jet, the measured peaks are +29 and -17 m/s
/// on Jupiter (its jet at 24° N left out), +62 and -50 on Saturn, on average
/// (study 117 § 3). Within a quarter, eastward and westward apart.
#[test]
fn the_other_jets_have_their_measured_speeds() {
    for (giant, from, east, west) in [(jupiter(), 17, 29.0, -17.0), (saturn(), 30, 62.0, -50.0)] {
        let (e, w) = mean_peaks(&winds(&giant), from);
        assert!((e / east - 1.0).abs() < 0.25, "{e} against {east} m/s");
        assert!((w / west - 1.0).abs() < 0.25, "{w} against {west} m/s");
    }
}

/// Choice 3 of study 117: an ice giant's profile goes as `Ωa`.
#[test]
fn an_ice_giants_wind_goes_as_its_rotation() {
    for slow in [uranus_like(), neptune_like()] {
        let fast = Giant {
            rotation: Second(slow.rotation.0 / 2.0),
            ..slow
        };
        let ratio = winds(&fast).at(Degree(30.0)).0 / winds(&slow).at(Degree(30.0)).0;
        assert!((ratio - 2.0).abs() < 1e-9, "{ratio}");
    }
}

/// Source: 128 h of radiative time against 10 h of solar day, a hot share of
/// 0.072 (study 117 § 6), by hand from Showman et al. 2015's equation.
#[test]
fn a_warm_jupiter_keeps_most_of_its_cold_wind() {
    let warm = Giant {
        equilibrium: Kelvin(500.0),
        year: Second(125.0 * DAY.0),
        ..jupiter()
    };
    let share = winds(&warm).hot_share();
    assert!((share - 0.072).abs() < 0.002, "{share}");
}

/// The hot jet is held at the speed of sound: `(γ R T)^½` with R = 3 700
/// J/kg/K and γ = 1.4 for a diatomic gas, 3 526 m/s at 2 400 K, by hand.
#[test]
fn the_hottest_jet_stops_at_the_speed_of_sound() {
    let ultra_hot = Giant {
        equilibrium: Kelvin(2400.0),
        gravity: MetrePerSecondSquared(25.0),
        ..hd_189733b()
    };
    let u = winds(&ultra_hot).at(Degree(0.0)).0;
    assert!((u / 3526.0 - 1.0).abs() < 0.01, "{u} m/s");
}

#[test]
fn an_impossible_giant_has_no_wind() {
    let good = jupiter();
    for bad in [
        Giant {
            rotation: Second(0.0),
            ..good
        },
        Giant {
            rotation: Second(-1.0),
            ..good
        },
        Giant {
            gravity: MetrePerSecondSquared(f64::INFINITY),
            ..good
        },
        Giant {
            radius: Metre(0.0),
            ..good
        },
        Giant {
            year: Second(0.0),
            ..good
        },
        Giant {
            equilibrium: Kelvin(f64::NAN),
            ..good
        },
    ] {
        assert_eq!(GiantWinds::new(&bad), None, "{bad:?}");
    }
}

#[test]
fn a_hot_jupiter_has_one_measured_jet_and_no_band() {
    let winds = self::winds(&hd_189733b());
    // Source: 1.9 +0.7 -0.6 km/s (Louden & Wheatley 2015, as given by Koll
    // & Komacek 2018).
    let u = winds.at(Degree(0.0)).0;
    assert!((1300.0..=2600.0).contains(&u), "{u} m/s");
    assert_eq!(winds.band(Degree(10.0)), None);
    assert_eq!(eastward_jets(&winds), 1);
}

/// Showman et al. 2015: the regime follows the solar day, which grows
/// without a jump as the planet stops turning under its star (#295).
#[test]
fn the_wind_has_no_step_at_the_locking_limit() {
    let locked = hd_189733b();
    let mut last = winds(&locked);
    // Definition: from one face to the star to a day of a tenth of the year,
    // a thousandth of the year at a time; a step is a change past 20 m/s,
    // about 1 % of the wind, where legacy's was several hundred.
    for step in 1..=900 {
        let turning = Giant {
            rotation: Second(locked.rotation.0 * (1.0 - f64::from(step) / 1000.0)),
            ..locked
        };
        let winds = self::winds(&turning);
        assert!(winds.hot_share() < last.hot_share());
        let change = (winds.at(Degree(0.0)).0 - last.at(Degree(0.0)).0).abs();
        assert!(change < 20.0, "a step of {change} m/s at {step}");
        last = winds;
    }
}

#[test]
fn a_swollen_giant_stops_at_the_deepest_winds_measured() {
    // Definition: Jupiter's radius at 3 m/s², 38 Earth masses.
    let winds = self::winds(&cold(ColdWinds::Gas, 71_492e3, 3.0, JUPITER_SIDEREAL_DAY));
    let edge = first_zero(&winds);
    // The cap at Saturn's share, 0.16 of the radius: arccos 0.84 = 32.9°,
    // and 126 m/s × 0.16 × 71 492 km / 3 000 km = 480 m/s, by hand.
    assert!((edge - 32.9).abs() < 0.2, "edge at {edge}°");
    let peak = winds.at(Degree(0.0)).0;
    assert!((peak - 480.0).abs() < 1.0, "{peak} m/s");
}

/// East has no direction at the pole: the wind falls to nothing there, even
/// on a slow planet whose jet is wider than a hemisphere.
#[test]
fn the_wind_is_nothing_at_the_pole() {
    let slow = Giant {
        rotation: Second(60.0 * DAY.0),
        year: Second(60.0 * DAY.0),
        equilibrium: Kelvin(500.0),
        ..hd_189733b()
    };
    for giant in [
        jupiter(),
        saturn(),
        uranus_like(),
        neptune_like(),
        hd_189733b(),
        slow,
    ] {
        let winds = self::winds(&giant);
        for pole in [-90.0, 90.0] {
            let u = winds.at(Degree(pole)).0;
            assert!(u.abs() < 1e-6, "{u} m/s on {giant:?}");
        }
    }
}
