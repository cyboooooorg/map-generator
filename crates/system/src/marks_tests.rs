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
        chord: NEVER,
        fluence: NEVER,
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
        chord: NEVER,
        fluence: NEVER,
    };
    let marks = marked_dates(SolarMass(1.0), Dex(0.0), thresholds).unwrap();
    let so_far = marks[1..].iter().filter(|date| date.0 <= 4.57).count();
    let expected = (1.4f64.ln() / 1.02f64.ln()).round();
    assert!(
        (so_far as f64 - expected).abs() <= 2.0,
        "{so_far} marks up to 4.57 Gyr, {expected} by Gough's law"
    );
}

/// Between two marked dates the bolometric light at their middle stands
/// within the chord threshold of the mean of the two ends, even where
/// the tables' light bends at a row, near the end of the main sequence
/// (#1546): a 1.6 M☉ star, whose light a 1 % step alone leaves ten times
/// further off.
#[test]
fn the_light_stays_near_its_chord_between_marks() {
    let (mass, metallicity) = (SolarMass(1.6), Dex(0.0));
    let worst = |chord: f64| {
        let thresholds = Thresholds {
            flux: 0.01,
            xuv: NEVER,
            chord,
            fluence: NEVER,
        };
        let marks = marked_dates(mass, metallicity, thresholds).unwrap();
        let light = |date: f64| {
            main_sequence(mass, metallicity, Gyr(date))
                .unwrap()
                .luminosity
                .0
        };
        marks
            .windows(2)
            .map(|pair| {
                let middle = light(pair[0].0 + (pair[1].0 - pair[0].0) / 2.0);
                ((middle - (light(pair[0].0) + light(pair[1].0)) / 2.0) / middle).abs()
            })
            .fold(0.0, f64::max)
    };
    // A mark is the first date past the threshold, so by a rounding.
    assert!(worst(2e-4) <= 2e-4 * (1.0 + 1e-9), "{}", worst(2e-4));
    assert!(worst(NEVER) > 2e-3, "{}", worst(NEVER));
}

/// Between two marked dates the XUV energy emitted so far, counted from
/// its floor, moves by no more than the threshold, and a corona gained
/// late (a 2 M☉ star, whose energy starts from nothing) marks a finite
/// number of dates: from the floor, a share `x` of the final energy, to
/// the end in steps of `1 + x`, at most `ln(1/x) / ln(1 + x)` of them,
/// plus the ZAMS, the corona's two dates and the end.
#[test]
fn the_energy_emitted_marks_a_bounded_number_of_dates() {
    let x = 0.05;
    let thresholds = Thresholds {
        flux: NEVER,
        xuv: NEVER,
        chord: NEVER,
        fluence: x,
    };
    for mass in [1.0, 2.0] {
        let (mass, metallicity) = (SolarMass(mass), Dex(0.0));
        let end = life(mass, metallicity).unwrap().end.age();
        let history = history(mass, metallicity, end).unwrap();
        let energy = |date: Gyr| history.integrated_between(XUV, Gyr(0.0), date).0;
        let floor = x * energy(end);
        // The Balmer-continuum energy of the star without a corona adds
        // its own dates, bounded the same way.
        let steps = ((1.0 / x).ln() / (1.0 + x).ln()).ceil() as usize;
        let marks = marked_dates(mass, metallicity, thresholds).unwrap();
        assert!(marks.len() <= 2 * steps + 4, "{} marks", marks.len());
        for pair in marks.windows(2) {
            let (from, to) = (energy(pair[0]).max(floor), energy(pair[1]).max(floor));
            assert!(
                to - from <= x * from * (1.0 + 1e-9),
                "{mass:?}: {from} to {to} between {pair:?}"
            );
        }
    }
}

#[test]
fn a_threshold_that_is_not_positive_is_refused() {
    for (name, bad) in [
        ("flux", 0.0),
        ("xuv", -0.1),
        ("chord", f64::NAN),
        ("fluence", -f64::INFINITY),
    ] {
        let mut thresholds = KEYFRAME_THRESHOLDS;
        match name {
            "flux" => thresholds.flux = bad,
            "xuv" => thresholds.xuv = bad,
            "chord" => thresholds.chord = bad,
            _ => thresholds.fluence = bad,
        }
        assert_eq!(
            marked_dates(SolarMass(1.0), Dex(0.0), thresholds),
            Err(SystemError::ThresholdOutOfRange { threshold: name })
        );
    }
}

#[test]
fn the_present_joins_the_marked_dates_once_and_in_order() {
    let dates = |values: &[f64]| values.iter().map(|&v| Gyr(v)).collect::<Vec<_>>();
    let marked = dates(&[0.1, 1.0, 5.0]);
    // Bit-equal to a marked date: no duplicate.
    assert_eq!(with_present(marked.clone(), Gyr(1.0)), marked);
    // Between two dates: inserted.
    assert_eq!(
        with_present(marked.clone(), Gyr(2.0)),
        dates(&[0.1, 1.0, 2.0, 5.0])
    );
    // Outside them: still in order.
    assert_eq!(
        with_present(marked.clone(), Gyr(9.0)),
        dates(&[0.1, 1.0, 5.0, 9.0])
    );
    assert_eq!(
        with_present(marked, Gyr(0.05)),
        dates(&[0.05, 0.1, 1.0, 5.0])
    );
}

/// Every star the tables give a life to has its marked dates: the draw
/// builds them for every system (#1526), so a refusal here would refuse
/// the system.
#[test]
fn every_star_with_a_life_has_its_marked_dates() {
    for mass in [0.08, 0.1, 0.2, 0.5, 0.8, 1.2, 1.5, 2.5, 3.0, 6.0, 9.0, 20.0] {
        for metallicity in [-1.0, -0.5, 0.0, 0.3, 0.5] {
            let (m, z) = (SolarMass(mass), Dex(metallicity));
            if life(m, z).is_err() {
                continue;
            }
            let marks = marked_dates(m, z, KEYFRAME_THRESHOLDS);
            assert!(marks.is_ok(), "{mass} M☉, [Fe/H] {metallicity}: {marks:?}");
        }
    }
}
