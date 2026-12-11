use super::*;
use crate::climate::fields::PRECIPITATION_RANGE;
use crate::climate::{class_code, class_from_code, half_fields, koppen, precipitation_fields};
use crate::fields::Values;
use science::constants::{DAY, JULIAN_YEAR_DAYS};
use science::koppen::Class;

const YEAR: Day = Day(365.25);

fn summer(steps: &Steps) -> Vec<u8> {
    seasons(steps, YEAR).unwrap().summer
}

fn f32s(field: &crate::fields::Field) -> &[f32] {
    match &field.values {
        Values::F32(v) => v,
        other => panic!("not f32: {other:?}"),
    }
}

#[test]
fn the_warmer_half_is_summer() {
    // Cell 0 warmer in steps 0-5, cell 1 in steps 6-11.
    let steps = Steps::from_fn(2, |s, k| 280.0 + f32::from(u8::from((s < 6) == (k == 0))));
    assert_eq!(summer(&steps), [0, 1]);
}

#[test]
fn equal_steps_put_summer_second_and_end_in_f() {
    let steps = Steps::from_fn(1, |_, _| 288.15);
    let rain = Rain::from_fn(1, |_, _| (2.0 / DAY.0) as f32);
    let s = seasons(&steps, YEAR).unwrap();
    assert_eq!(s.summer, [1]);
    let (w, h) = (wetness(&rain), halves(&rain, &s.summer));
    let map = f64::from(w.mean[0]) * DAY.0 * JULIAN_YEAR_DAYS;
    assert!((map - 730.5).abs() < 0.01, "{map}");
    let class = koppen(&s, &w, &h, &[0]).1;
    assert_eq!(class.values, Values::U8(vec![class_code(Class::Cfb)]));
}

#[test]
fn warm_days_reads_the_period() {
    // Four steps above 10 degrees C; a step at exactly 283.15 K is not.
    let steps = Steps::from_fn(1, |s, _| if s < 4 { 290.0 } else { 283.15 });
    for (year, days) in [(365.25, 121.75), (40.0, 121.75), (10_957.5, 3652.5)] {
        let s = seasons(&steps, Day(year)).unwrap();
        assert!((f64::from(s.warm_days[0]) - days).abs() < 1e-2, "{year}");
    }
}

#[test]
fn the_halves_split_the_rain() {
    let rain = Rain::from_fn(1, |s, _| (s + 1) as f32 * 1e-6);
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-11, "{a} {b}");
    let h = halves(&rain, &[1]);
    near(h.summer_mean[0], 9.5e-6);
    near(h.summer_driest[0], 7e-6);
    near(h.summer_wettest[0], 12e-6);
    near(h.winter_driest[0], 1e-6);
    near(h.winter_wettest[0], 6e-6);
    let h = halves(&rain, &[0]);
    near(h.summer_mean[0], 3.5e-6);
    near(h.summer_driest[0], 1e-6);
    near(h.summer_wettest[0], 6e-6);
    near(h.winter_driest[0], 7e-6);
    near(h.winter_wettest[0], 12e-6);
}

#[test]
fn the_reductions_keep_the_unclamped_rain() {
    let top = PRECIPITATION_RANGE.1;
    let rain = Rain::from_fn(1, |s, _| if s == 3 { 2.0 * top } else { 1e-6 });
    let (w, h) = (wetness(&rain), halves(&rain, &[0]));
    assert_eq!(w.wettest, [2.0 * top]);
    assert_eq!(h.summer_wettest, [2.0 * top]);
    let ([_, (_, wettest), _], clamped) = precipitation_fields(&w);
    assert_eq!((f32s(&wettest), clamped), (&[top][..], 1));
    assert_eq!(f32s(&half_fields(&h)[2].1), [top]);
}

#[test]
fn the_sea_has_no_class() {
    let steps = Steps::from_fn(2, |_, _| 288.15);
    let rain = Rain::from_fn(2, |_, _| 1e-5);
    let s = seasons(&steps, YEAR).unwrap();
    let (w, h) = (wetness(&rain), halves(&rain, &s.summer));
    let Values::U8(class) = koppen(&s, &w, &h, &[1, 0]).1.values else {
        panic!("u8")
    };
    assert_eq!(class[0], 0);
    assert!((1..=30).contains(&class[1]));
}

#[test]
fn class_codes_follow_the_legend() {
    for (i, c) in Class::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(class_code(c)), i + 1);
        assert_eq!(class_from_code(class_code(c)), Some(c));
    }
    assert_eq!(class_from_code(0), None);
    assert_eq!(class_from_code(31), None);
}
