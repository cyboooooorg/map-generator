//! Tier 1: the marked dates of a star.

use super::*;

/// Definition: a threshold no move passes, to watch one quantity alone.
const NEVER: f64 = f64::INFINITY;

fn light(mass: f64, metallicity: f64, end: f64, date: f64) -> [f64; 2] {
    let (mass, metallicity) = (SolarMass(mass), Dex(metallicity));
    [
        main_sequence(mass, metallicity, Gyr(date))
            .unwrap()
            .luminosity
            .0,
        history(mass, metallicity, Gyr(end))
            .unwrap()
            .ratio_at(XUV, Gyr(date)),
    ]
}

/// The marks run from the ZAMS to the end of the main sequence, in order,
/// and between two of them the star's light never strays from its value
/// at the earlier one by more than the thresholds: what a reader that
/// interpolates between marked dates relies on. Checked on a grid of
/// dates that is not the scan's, for a red dwarf, a Sun, a metal-poor Sun
/// and a star without a corona.
#[test]
fn light_stays_within_the_thresholds_between_marks() {
    let thresholds = Thresholds {
        flux: 0.02,
        xuv: 0.1,
    };
    for (mass, metallicity) in [(0.3, 0.0), (1.0, 0.0), (1.0, -0.5), (2.0, 0.0)] {
        let marks = marked_dates(SolarMass(mass), Dex(metallicity), thresholds).unwrap();
        let life = life(SolarMass(mass), Dex(metallicity)).unwrap();
        let (zams, end) = (life.zams.0, life.end.age().0);
        assert_eq!(marks.first().unwrap().0, zams, "{mass} Msun");
        assert_eq!(marks.last().unwrap().0, end, "{mass} Msun");
        assert!(marks.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let mut mark = 0;
        let mut at_mark = light(mass, metallicity, end, zams);
        for i in 0..=5000 {
            let date = zams + (end - zams) * f64::from(i) / 5000.0;
            while mark + 1 < marks.len() && marks[mark + 1].0 <= date {
                mark += 1;
                at_mark = light(mass, metallicity, end, marks[mark].0);
            }
            let now = light(mass, metallicity, end, date);
            for (quantity, threshold) in [(0, thresholds.flux), (1, thresholds.xuv)] {
                let (from, to) = (at_mark[quantity], now[quantity]);
                assert!(
                    (to - from).abs() <= threshold * from,
                    "{mass} Msun at {date} Gyr: quantity {quantity} moved from {from} to {to} \
                     since the mark at {} Gyr",
                    marks[mark].0
                );
            }
        }
    }
}

/// Source: Gough 1981's law of the Sun's luminosity, as Feulner 2012
/// (Rev. Geophys. 50, RG2006, eq. 1) quotes it:
/// `L(t)/L☉ = 1 / [1 + (2/5)(1 − t/t☉)]`, `t☉` = 4.57 Gyr, so the Sun
/// has brightened by a factor 1.4 since its birth: `ln 1.4 / ln 1.02`,
/// 17 steps of 2 %. The tables' Sun marks that many dates up to 4.57 Gyr,
/// within two (Feulner: the law "agrees very well" with solar models
/// "except for the first ∼0.2 Gyr").
#[test]
fn the_sun_marks_goughs_brightening() {
    let thresholds = Thresholds {
        flux: 0.02,
        xuv: NEVER,
    };
    let marks = marked_dates(SolarMass(1.0), Dex(0.0), thresholds).unwrap();
    let so_far = marks[1..].iter().filter(|date| date.0 <= 4.57).count();
    let expected = (1.4f64.ln() / 1.02f64.ln()).round();
    assert!(
        (so_far as f64 - expected).abs() <= 2.0,
        "{so_far} marks up to 4.57 Gyr, {expected} by Gough's law"
    );
}
