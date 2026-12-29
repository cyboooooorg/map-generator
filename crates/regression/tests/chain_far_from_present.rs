//! The planet chain far from the present (#1528): `system::planet_at` runs
//! the chain at a date that no drawn present ever has, a few Myr after the
//! host's ZAMS or just before the end of its main sequence or of the
//! stellar tables. This report runs it on the planets of the eight shared
//! reference systems at the first marked date of their star (its ZAMS),
//! the second, the present, the last before the end and the end, and
//! prints, per planet and date, the error code of a refusal or the
//! age-dependent outputs of the state. A value that is not finite, is
//! negative where it cannot be, or a surface older than the date, is
//! flagged `!!`.
//!
//! Tier 3: each planet at a date is the whole chain, about 1.5 s of CPU.
//! It asserts nothing on the values, a report read to find the laws that
//! extrapolate (see the audit in #1528); it fails only when every case
//! was refused.

use regression::{in_order, references};
use science::units::Metre;
use system::{KEYFRAME_THRESHOLDS, marked_dates, planet_at};
use timeline::{BodyState, PlanetState};

/// Definition: the report's cores, as the keyframe thresholds' report.
const WORKERS: usize = 6;

#[derive(Clone, Copy, Debug)]
struct Job {
    reference: usize,
    placement: usize,
    /// Which of the five dates of the star.
    slot: usize,
    date: f64,
}

const SLOTS: [&str; 5] = ["zams", "zams+1", "present", "end-1", "end"];

/// The line of a planet at a date: its outputs, or why it was refused,
/// and whether it was drawn.
fn measure(job: &Job) -> (String, bool) {
    let r = &references()[job.reference];
    let body = r.drawn.placements[job.placement].designation;
    let head = format!(
        "ref {} {body} {} {:.6} Gyr",
        job.reference + 1,
        SLOTS[job.slot],
        job.date
    );
    let keyframe = match planet_at(&r.drawn, &r.trace, body, science::units::Gyr(job.date)) {
        Ok(keyframe) => keyframe,
        Err(error) => return (format!("{head}: refused: {error}"), false),
    };
    let BodyState::Planet(state) = keyframe.state() else {
        return (format!("{head}: not a planet"), false);
    };
    (format!("{head}: {}", describe(state, job.date)), true)
}

/// Flags `name` when the value is not finite, negative, or zero where
/// zero is not allowed.
fn check(flags: &mut Vec<String>, name: &str, value: f64, zero_ok: bool) {
    if !value.is_finite() || value < 0.0 || (!zero_ok && value == 0.0) {
        flags.push(name.to_string());
    }
}

fn describe(state: &PlanetState, date: f64) -> String {
    let mut flags = Vec::new();
    let radius = state.bulk.radius.value().0;
    let mass = state.bulk.mass.value().0;
    let power = state.heat.total().0;
    let flux =
        power / (4.0 * std::f64::consts::PI * Metre::from(*state.bulk.radius.value()).0.powi(2));
    let spin = state.spin.rotation_period.value().0;
    check(&mut flags, "mass", mass, false);
    check(&mut flags, "radius", radius, false);
    check(&mut flags, "spin", spin.abs(), false);
    check(
        &mut flags,
        "heat.radiogenic",
        state.heat.radiogenic.value().0,
        true,
    );
    check(
        &mut flags,
        "heat.secular",
        state.heat.secular.value().0,
        true,
    );
    check(&mut flags, "heat.tidal", state.heat.tidal.value().0, true);
    check(&mut flags, "heat.total", power, true);
    check(
        &mut flags,
        "envelope",
        state.envelope_fraction.value().get(),
        true,
    );
    let primary = state.sources.primary();
    check(&mut flags, "flux", primary.flux.value().0, false);
    check(&mut flags, "xuv", primary.xuv.flux.value().0, true);
    if (state.age.value().0 - date).abs() > 1e-9 {
        flags.push("state.age != date".into());
    }
    let mut text = format!(
        "age {:.6} R {radius:.4} M {mass:.4} heat {power:.3e} W (radiogenic {:.3e} secular {:.3e} tidal {:.3e}; {:.3e} mW/m2) spin {spin:.4} d class {:?} envelope {:.3e} flux {:.4e} xuv {:.4e}",
        state.age.value().0,
        state.heat.radiogenic.value().0,
        state.heat.secular.value().0,
        state.heat.tidal.value().0,
        flux * 1e3,
        state.class.value(),
        state.envelope_fraction.value().get(),
        primary.flux.value().0,
        primary.xuv.flux.value().0,
    );
    match state.surface.as_ref() {
        None => text.push_str(" | no surface"),
        Some(s) => {
            let t = s.climate.surface_temperature.value().0;
            check(&mut flags, "T", t, false);
            let p = s.atmosphere.as_ref().map(|a| a.surface_pressure.value().0);
            if let Some(p) = p {
                check(&mut flags, "P", p, true);
            }
            let oldest = s
                .terrain
                .units
                .iter()
                .map(|u| u.age.value().0)
                .fold(f64::NEG_INFINITY, f64::max);
            for unit in &s.terrain.units {
                check(&mut flags, "terrain age", unit.age.value().0, true);
            }
            if oldest > date + 1e-9 {
                flags.push("surface older than the date".into());
            }
            let impact = s.impacts.flux.value();
            let crater = s.impacts.crater_scale.value();
            text.push_str(&format!(
                " | T {t:.2} K P {} bar regime {:?} core {:?} climate {:?} oldest surface {oldest:.6} Gyr life {:?} impacts {impact:?} crater {crater:?}",
                p.map_or("-".into(), |p| format!("{p:.3e}")),
                s.regime.value(),
                s.core.state.value(),
                s.climate.state.value(),
                s.life.value(),
            ));
        }
    }
    if !flags.is_empty() {
        text.push_str(&format!(" !! {}", flags.join(", ")));
    }
    text
}

#[test]
#[ignore = "heavy: the planets of the 8 reference systems at five dates each, to the ends of their star's life (#1528)"]
fn the_planet_chain_far_from_the_present() {
    let mut jobs = Vec::new();
    for (reference, r) in references().iter().enumerate() {
        let star = &r.drawn.star;
        let marks = marked_dates(
            *star.mass.value(),
            *star.metallicity.value(),
            KEYFRAME_THRESHOLDS,
        )
        .expect("a reference star on its tables");
        let dates = [
            marks[0].0,
            marks[1].0,
            r.drawn.age.value().0,
            marks[marks.len() - 2].0,
            marks[marks.len() - 1].0,
        ];
        println!(
            "ref {} star {:.3} Msun: {} marked dates, present {:.4} Gyr",
            reference + 1,
            star.mass.value().0,
            marks.len(),
            dates[2]
        );
        for placement in 0..r.drawn.placements.len() {
            for (slot, date) in dates.into_iter().enumerate() {
                jobs.push(Job {
                    reference,
                    placement,
                    slot,
                    date,
                });
            }
        }
    }
    let results = in_order(&jobs, WORKERS, measure);
    for (line, _) in &results {
        println!("{line}");
    }
    let drawn = results.iter().filter(|(_, ok)| *ok).count();
    println!("{drawn} of {} cases drawn", results.len());
    assert!(drawn > 0, "every case was refused");
}
