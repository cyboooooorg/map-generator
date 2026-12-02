use super::*;

/// A Cfb cell: MAT 10 °C, Thot 17, Tcold 3, MAP 800 mm, half of it in
/// summer (Pthreshold 2 × 10 + 14 = 34, so not B), no dry season, half a
/// year warm (b). Each test changes only the fields it needs.
fn cell() -> Cell {
    Cell {
        mat: 10.0,
        hot: 17.0,
        cold: 3.0,
        map: 800.0,
        summer: 400.0,
        dry: 55.0,
        summer_dry: 55.0,
        summer_wet: 80.0,
        winter_dry: 55.0,
        winter_wet: 80.0,
        warm_days: 182.625,
    }
}

fn with(change: impl FnOnce(&mut Cell)) -> Cell {
    let mut c = cell();
    change(&mut c);
    c
}

/// Source: the 30 symbols of Beck et al. (2023), Table 1, in the order of
/// their legend (`docs/science/climate-classes.md`, "The classification").
const SYMBOLS: [&str; 30] = [
    "Af", "Am", "Aw", "BWh", "BWk", "BSh", "BSk", "Csa", "Csb", "Csc", "Cwa", "Cwb", "Cwc", "Cfa",
    "Cfb", "Cfc", "Dsa", "Dsb", "Dsc", "Dsd", "Dwa", "Dwb", "Dwc", "Dwd", "Dfa", "Dfb", "Dfc",
    "Dfd", "ET", "EF",
];

#[test]
fn every_class_is_reached() {
    let tropical = |c: &mut Cell| {
        c.mat = 24.0;
        c.hot = 28.0;
        c.cold = 20.0;
    };
    assert_eq!(
        classify(&with(|c| {
            tropical(c);
            c.dry = 60.0
        })),
        Class::Af
    );
    assert_eq!(
        classify(&with(|c| {
            tropical(c);
            c.dry = 50.0;
            c.map = 2000.0;
        })),
        Class::Am
    );
    assert_eq!(
        classify(&with(|c| {
            tropical(c);
            c.dry = 10.0
        })),
        Class::Aw
    );
    assert_eq!(
        classify(&with(|c| {
            c.mat = 20.0;
            c.map = 100.0;
            c.summer = 50.0
        })),
        Class::BWh
    );
    assert_eq!(
        classify(&with(|c| {
            c.map = 100.0;
            c.summer = 50.0
        })),
        Class::BWk
    );
    assert_eq!(
        classify(&with(|c| {
            c.mat = 20.0;
            c.map = 300.0;
            c.summer = 150.0
        })),
        Class::BSh
    );
    assert_eq!(
        classify(&with(|c| {
            c.map = 200.0;
            c.summer = 100.0
        })),
        Class::BSk
    );

    let seasons: [fn(&mut Cell); 3] = [|c| c.summer_dry = 20.0, |c| c.winter_dry = 5.0, |_| {}];
    let summers: [fn(&mut Cell); 4] = [
        |c| c.hot = 23.0,
        |_| {},
        |c| {
            c.hot = 15.0;
            c.warm_days = 60.0;
        },
        |c| {
            c.hot = 15.0;
            c.warm_days = 60.0;
            c.cold = -40.0;
        },
    ];
    let mut expected = Class::ALL[7..28].iter();
    for (cold, letters) in [(3.0, 3), (-5.0, 4)] {
        for season in seasons {
            for summer in &summers[..letters] {
                let c = with(|c| {
                    c.cold = cold;
                    season(c);
                    summer(c);
                });
                assert_eq!(classify(&c), *expected.next().unwrap());
            }
        }
    }
    assert!(expected.next().is_none());

    assert_eq!(
        classify(&with(|c| {
            c.hot = 5.0;
            c.cold = -20.0
        })),
        Class::ET
    );
    assert_eq!(
        classify(&with(|c| {
            c.mat = -15.0;
            c.hot = -5.0;
            c.cold = -30.0;
        })),
        Class::EF
    );
}

// Beck et al. (2023), Table 1: B is tested first, "Not (B)" opens A, C, D and E.
#[test]
fn arid_comes_first() {
    let c = with(|c| {
        c.mat = 24.0;
        c.hot = 28.0;
        c.cold = 20.0;
        c.map = 600.0; // under 10 × (2 × 24 + 14) = 620
        c.summer = 300.0;
    });
    assert_eq!(classify(&c), Class::BSh);
}

// Beck et al. (2023), Table 1: E is Thot <= 10 (the page closes Peel's gap at 10);
// EF is Thot <= 0.
#[test]
fn a_hot_month_of_exactly_10_is_polar() {
    let polar = |hot| {
        with(|c| {
            c.hot = hot;
            c.cold = -5.0;
        })
    };
    assert_eq!(classify(&polar(10.0)), Class::ET);
    assert_eq!(classify(&polar(0.0)), Class::EF);
}

// Beck et al. (2023), Table 1: D is Tcold <= 0, C is 0 < Tcold < 18, A is Tcold >= 18.
#[test]
fn a_cold_month_of_exactly_0_is_cold() {
    assert_eq!(classify(&with(|c| c.cold = 0.0)), Class::Dfb);
    let tropical = with(|c| {
        c.mat = 24.0;
        c.hot = 28.0;
        c.cold = 18.0;
        c.dry = 60.0;
    });
    assert_eq!(classify(&tropical), Class::Af);
}

// Page rule (climate-classes.md, Peel et al. 2007): when s and w both hold, the
// wetter half-year wins, s on a tie.
#[test]
fn s_and_w_both_true_goes_to_the_wetter_half() {
    let both = |summer| {
        with(|c| {
            c.summer = summer;
            c.summer_dry = 20.0; // < 40 and < 80 / 3
            c.winter_dry = 5.0; // < 80 / 10
        })
    };
    assert_eq!(classify(&both(401.0)), Class::Cwb);
    assert_eq!(classify(&both(400.0)), Class::Csb);
}

// Beck et al. (2023), Table 1: b is Tmon10 >= 4, i.e. 4 x 30.4375 = 121.75 d
// (page rule); a tie counts.
#[test]
fn the_warm_season_edge() {
    let warm = |days| {
        with(|c| {
            c.hot = 21.0;
            c.warm_days = days;
        })
    };
    assert_eq!(classify(&warm(121.75)), Class::Cfb);
    assert_eq!(classify(&warm(121.74)), Class::Cfc);
}

// Beck et al. (2023), Table 1: d is Tcold < -38, so -38 itself is still c.
#[test]
fn d_needs_minus_38() {
    let cold = |cold| {
        with(|c| {
            c.hot = 15.0;
            c.warm_days = 60.0;
            c.cold = cold;
        })
    };
    assert_eq!(classify(&cold(-38.0)), Class::Dfc);
    assert_eq!(classify(&cold(-38.1)), Class::Dfd);
}

// Beck et al. (2023), Table 1: Pthreshold = 2 MAT + 28, + 0 or + 14 by the 70 %
// rule; BW below 5 x Pthreshold, BS below 10 x.
#[test]
fn the_arid_threshold_shares() {
    // MAT 10: Pthreshold 48 with summer rain, 20 with winter rain, 34
    // otherwise; BW below 5 × Pthreshold, BS from it, not B from 10 ×.
    let arid = |map: f64, summer: f64| {
        classify(&with(|c| {
            c.map = map;
            c.summer = summer;
        }))
    };
    assert_eq!(arid(240.0, 192.0), Class::BSk);
    assert_eq!(arid(239.9, 192.0), Class::BWk);
    assert_eq!(arid(480.0, 400.0), Class::Cfb);
    assert_eq!(arid(100.0, 10.0), Class::BSk);
    assert_eq!(arid(99.9, 10.0), Class::BWk);
    assert_eq!(arid(200.0, 20.0), Class::Cfb);
    assert_eq!(arid(170.0, 85.0), Class::BSk);
    assert_eq!(arid(169.9, 85.0), Class::BWk);
    assert_eq!(arid(340.0, 170.0), Class::Cfb);
}

#[test]
fn a_rainless_year_divides_nothing() {
    let c = with(|c| {
        c.mat = 20.0;
        c.map = 0.0;
        c.summer = 0.0;
    });
    assert_eq!(classify(&c), Class::BWh);
}

#[test]
fn a_negative_threshold_is_never_arid() {
    // Threshold 2 × -10 + 0 = -20: not arid. An `<=` or an absolute value
    // would make it 200 and the cell BWk; it is a D class instead (Dfb).
    let c = with(|c| {
        c.mat = -10.0;
        c.hot = 15.0;
        c.cold = -25.0;
        c.map = 50.0;
        c.summer = 0.0;
    });
    assert_eq!(classify(&c), Class::Dfb);
}

#[test]
fn warm_days_counts_the_longer_window() {
    assert_eq!(warm_days(1, Day(40.0)), 30.4375);
    assert_eq!(warm_days(4, Day(365.25)), WARM_SEASON_DAYS);
    assert_eq!(warm_days(1, Day(30.0 * 365.25)), 913.125);
}

#[test]
fn codes_round_trip() {
    for (i, c) in Class::ALL.into_iter().enumerate() {
        assert_eq!(c.code() as usize, i + 1);
        assert_eq!(Class::from_code(c.code()), Some(c));
        assert_eq!(c.symbol(), SYMBOLS[i]);
    }
    assert_eq!(Class::from_code(0), None);
    assert_eq!(Class::from_code(31), None);
}
