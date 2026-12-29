//! The calibration report of the keyframe thresholds (#1526, #1546, Wiki
//! study 105): what a reader that interpolates a planet's state linearly
//! between two marked dates of its star (`system::marked_dates`) gets
//! wrong at their middle, for the kept thresholds and for other steps of
//! the bolometric light, on the planets of the shared reference systems.
//!
//! Tier 3: each planet at a date is the whole planet chain
//! (`system::planet_at`), about 1.5 s of CPU for a body with a surface,
//! so it reads nine intervals per star and candidate out of the hundreds
//! a star has. What the star's light does between two marks is checked
//! on every interval in tier 1 (`crates/system/src/marks_tests.rs`).
//! It asserts nothing on the errors, a report read to choose the
//! thresholds; it fails only when every case was refused.

use std::collections::BTreeSet;

use regression::{in_order, references};
use system::{KEYFRAME_THRESHOLDS, Thresholds, marked_dates, planet_at};
use timeline::{BodyState, Designation, PlanetState};

/// Definition: the report's cores, as the escape census's (#1390).
const WORKERS: usize = 6;

/// Definition: the tolerance the errors are read against, the one the
/// climate is solved to (`ALBEDO_TOLERANCE_K` of `system`), K.
const TOLERANCE_K: f64 = 0.1;

/// Definition: the intervals read per star and candidate, evenly spread
/// along its marks, besides the one that holds the present.
const INTERVALS: usize = 8;

/// The candidates: the kept thresholds, then other steps of the
/// bolometric light with the rest kept, then the thresholds of before
/// #1546 (no chord, no energy).
const CANDIDATES: [Thresholds; 5] = [
    KEYFRAME_THRESHOLDS,
    Thresholds {
        flux: 0.005,
        ..KEYFRAME_THRESHOLDS
    },
    Thresholds {
        flux: 0.01,
        ..KEYFRAME_THRESHOLDS
    },
    Thresholds {
        flux: 0.05,
        ..KEYFRAME_THRESHOLDS
    },
    Thresholds {
        flux: 0.005,
        xuv: 0.1,
        chord: f64::INFINITY,
        fluence: f64::INFINITY,
    },
];

/// Whether an error is a jump of the planet inside the interval rather
/// than the reader's: past the tolerance and past a quarter of the move
/// between the two ends (a step at the middle is half of it off, a
/// smooth curve a small share). Definition: the report's own reading,
/// each jump printed with its values.
fn is_jump(from: f64, to: f64, error: f64) -> bool {
    error.abs() > TOLERANCE_K && error.abs() > (to - from).abs() / 4.0
}

#[derive(Clone, Copy, Debug)]
struct Job {
    reference: usize,
    placement: usize,
    candidate: usize,
    from: f64,
    to: f64,
}

/// What the report reads of a planet at a date.
#[derive(Clone, Copy, Debug)]
struct Read {
    temperature: Option<f64>,
    pressure: Option<f64>,
    flux: f64,
    xuv: f64,
    mass: f64,
    envelope: f64,
}

fn read(state: &PlanetState) -> Read {
    let surface = state.surface.as_ref();
    Read {
        temperature: surface.map(|s| s.climate.surface_temperature.value().0),
        pressure: surface
            .and_then(|s| s.atmosphere.as_ref())
            .map(|air| air.surface_pressure.value().0),
        flux: state.sources.primary().flux.value().0,
        xuv: state.sources.primary().xuv.flux.value().0,
        mass: state.bulk.mass.value().0,
        envelope: state.envelope_fraction.value().get(),
    }
}

fn at(reference: usize, body: Designation, date: f64) -> Result<Read, String> {
    let r = &references()[reference];
    let keyframe = planet_at(&r.drawn, &r.trace, body, science::units::Gyr(date))
        .map_err(|error| error.to_string())?;
    match keyframe.state() {
        BodyState::Planet(state) => Ok(read(state)),
        other => Err(format!("not a planet: {other:?}")),
    }
}

/// The value at the middle minus the mean of the two ends: the error of
/// a linear interpolation there.
fn error(from: f64, middle: f64, to: f64) -> f64 {
    middle - (from + to) / 2.0
}

fn share(part: f64, whole: f64) -> f64 {
    if whole == 0.0 { 0.0 } else { part / whole }
}

/// The value at the middle minus the one read between the two ends
/// along the bolometric flux instead of the date: the error of a reader
/// that interpolates against the star's light, which it knows at any
/// date. The same as [`error`] when the flux did not move.
fn error_by_flux(from: (f64, f64), middle: (f64, f64), to: (f64, f64)) -> f64 {
    if to.0 == from.0 {
        return error(from.1, middle.1, to.1);
    }
    middle.1 - (from.1 + (to.1 - from.1) * (middle.0 - from.0) / (to.0 - from.0))
}

/// One line of the report, and the temperature error by date when there
/// is one, with whether it is a jump of the planet ([`is_jump`]).
fn measure(job: &Job) -> (String, Option<(f64, bool)>) {
    let r = &references()[job.reference];
    let body = r.drawn.placements[job.placement].designation;
    let candidate = CANDIDATES[job.candidate];
    let head = format!(
        "ref {} {body} flux {} chord {} fluence {} {:.4}-{:.4} Gyr",
        job.reference + 1,
        candidate.flux,
        candidate.chord,
        candidate.fluence,
        job.from,
        job.to
    );
    let middle = job.from + (job.to - job.from) / 2.0;
    let reads: Result<Vec<Read>, String> = [job.from, middle, job.to]
        .iter()
        .map(|&date| at(job.reference, body, date))
        .collect();
    let reads = match reads {
        Ok(reads) => reads,
        Err(refusal) => return (format!("{head}: refused: {refusal}"), None),
    };
    let (a, m, b) = (reads[0], reads[1], reads[2]);
    let temperature = match (a.temperature, m.temperature, b.temperature) {
        (Some(ta), Some(tm), Some(tb)) => Some((
            ta,
            tb,
            error(ta, tm, tb),
            error_by_flux((a.flux, ta), (m.flux, tm), (b.flux, tb)),
        )),
        _ => None,
    };
    let pressure = match (a.pressure, m.pressure, b.pressure) {
        (Some(a), Some(m), Some(b)) => format!("{:+.3e}", share(error(a, m, b), m)),
        _ => "-".into(),
    };
    let line = format!(
        "{head}: T {} | flux error {:+.3e} | P error {pressure} | XUV error {:+.3e} | mass move {:+.3e} | envelope move {:+.3e}",
        temperature.map_or("-".into(), |(a, b, e, by_flux)| format!(
            "{a:.2} to {b:.2} K, error {e:+.3} K, by flux {by_flux:+.3} K"
        )),
        share(error(a.flux, m.flux, b.flux), m.flux),
        share(error(a.xuv, m.xuv, b.xuv), m.xuv),
        share(b.mass - a.mass, a.mass),
        b.envelope - a.envelope,
    );
    (
        line,
        temperature.map(|(a, b, e, _)| (e.abs(), is_jump(a, b, e))),
    )
}

#[test]
#[ignore = "heavy: the planets of the 8 reference systems at about 80 dates each (the calibration of Wiki study 105)"]
fn the_keyframe_thresholds_report() {
    let mut jobs = Vec::new();
    for (reference, r) in references().iter().enumerate() {
        let star = &r.drawn.star;
        let present = r.drawn.age.value().0;
        for (candidate, thresholds) in CANDIDATES.iter().enumerate() {
            let marks = marked_dates(*star.mass.value(), *star.metallicity.value(), *thresholds)
                .expect("a reference star on its tables");
            let last = marks.len() - 2;
            let now = marks
                .windows(2)
                .position(|pair| pair[0].0 <= present && present <= pair[1].0)
                .unwrap_or(last);
            println!(
                "ref {} star {:.3} Msun: flux {} chord {} fluence {}: {} marked dates",
                reference + 1,
                star.mass.value().0,
                thresholds.flux,
                thresholds.chord,
                thresholds.fluence,
                marks.len()
            );
            // The interval of the present, and those evenly spread along
            // the marks, at the middle of each of their shares.
            let spread = (0..INTERVALS).map(|i| (2 * i + 1) * last / (2 * INTERVALS));
            for interval in spread.chain([now]).collect::<BTreeSet<usize>>() {
                for placement in 0..r.drawn.placements.len() {
                    jobs.push(Job {
                        reference,
                        placement,
                        candidate,
                        from: marks[interval].0,
                        to: marks[interval + 1].0,
                    });
                }
            }
        }
    }
    let results = in_order(&jobs, WORKERS, measure);
    let mut measured = 0;
    for (candidate, thresholds) in CANDIDATES.iter().enumerate() {
        let (mut errors, mut jumps) = (Vec::new(), 0);
        for (job, (line, error)) in jobs.iter().zip(&results) {
            if job.candidate == candidate {
                match error {
                    Some((_, true)) => {
                        jumps += 1;
                        println!("{line} | JUMP");
                    }
                    Some((error, false)) => {
                        errors.push(*error);
                        println!("{line}");
                    }
                    None => println!("{line}"),
                }
            }
        }
        measured += errors.len() + jumps;
        errors.sort_by(f64::total_cmp);
        println!(
            "flux {} chord {} fluence {}: {} temperature errors by date, median {:.3} K, greatest {:.3} K, {} past {TOLERANCE_K} K; {jumps} jumps of a planet left out",
            thresholds.flux,
            thresholds.chord,
            thresholds.fluence,
            errors.len(),
            errors.get(errors.len() / 2).copied().unwrap_or(f64::NAN),
            errors.last().copied().unwrap_or(f64::NAN),
            errors.iter().filter(|error| **error > TOLERANCE_K).count(),
        );
    }
    assert!(measured > 0, "every case was refused");
}
