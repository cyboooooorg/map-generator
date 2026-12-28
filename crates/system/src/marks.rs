//! The marked dates of a star (#1526): the dates of its main sequence at
//! which its light has moved past a threshold since the last one. They
//! are the dates at which a body's state may be asked and kept; between
//! two of them a reader interpolates.
//!
//! Two quantities are watched, both proportional to what a planet on a
//! kept orbit receives: the bolometric luminosity
//! (`science::stellar::main_sequence`) and the XUV luminosity
//! (`science::xuv::History::ratio_at`, zero while the star has no
//! corona).

use crate::SystemError;
use science::stellar::{life, main_sequence};
use science::units::{Dex, Gyr, SolarMass};
use science::xuv::{XUV, history};

/// Definition: ages, evenly spread from the ZAMS to the end of the main
/// sequence, at which [`marked_dates`] looks for a move past a threshold
/// before placing it by bisection. A move that crosses a threshold and
/// comes back within one interval (a 1024th of the main sequence) is not
/// seen; a quantity that only rises or only falls across an interval is
/// placed exactly.
const SCAN_SAMPLES: u32 = 1024;

/// The relative moves of a star's light that mark a date, each positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    /// Of the bolometric luminosity.
    pub flux: f64,
    /// Of the XUV luminosity.
    pub xuv: f64,
}

/// Calibration: the move of the bolometric luminosity that marks a date,
/// 0.5 %: the largest of the candidates 0.5, 1, 2, 5 and 10 % at which a
/// reader that interpolates linearly by date between two marked dates
/// stays within `ALBEDO_TOLERANCE_K` (0.1 K) of the surface temperature
/// computed at their middle, on the planets with a surface of the eight
/// reference systems (27 measures: 0.035 K at most at 0.5 %, 0.22 K at
/// 1 %; `the_keyframe_thresholds_report`, tier 3). No published threshold
/// was found (Wiki study 105); see `docs/science/keyframes.md`.
const FLUX_THRESHOLD: f64 = 0.005;

/// Calibration: the move of the XUV luminosity that marks a date, 10 %,
/// the design's first value, kept: between two such dates the XUV light
/// read linearly by date is 0.25 % off at the median on the reference
/// systems, against the factor 2 to 3 the age law itself scatters by
/// (Jackson, Davis & Wheatley 2012, Table 2), and half off only where a
/// star gains its corona. The surface temperature does not weigh on it
/// (Wiki study 105); see `docs/science/keyframes.md`.
const XUV_THRESHOLD: f64 = 0.1;

/// The thresholds of the keyframes (#1526).
pub const KEYFRAME_THRESHOLDS: Thresholds = Thresholds {
    flux: FLUX_THRESHOLD,
    xuv: XUV_THRESHOLD,
};

/// The marked dates of a star of `mass` and `metallicity`, in order: its
/// ZAMS, then each first date at which its bolometric or its XUV
/// luminosity differs from its value at the previous marked date by more
/// than its share of `thresholds`, then the end of its main sequence or
/// of the tables. A corona gained or lost marks its date: no share of
/// zero is small.
///
/// # Errors
///
/// `SystemError::Stellar` for a mass or a metallicity outside the tables.
pub fn marked_dates(
    mass: SolarMass,
    metallicity: Dex,
    thresholds: Thresholds,
) -> Result<Vec<Gyr>, SystemError> {
    debug_assert!(thresholds.flux > 0.0 && thresholds.xuv > 0.0);
    let life = life(mass, metallicity)?;
    let (zams, end) = (life.zams.0, life.end.age().0);
    let high_energy = history(mass, metallicity, Gyr(end))?;
    let light = |date: f64| -> Result<[f64; 2], SystemError> {
        Ok([
            main_sequence(mass, metallicity, Gyr(date))?.luminosity.0,
            high_energy.ratio_at(XUV, Gyr(date)),
        ])
    };
    let moved = |from: [f64; 2], to: [f64; 2]| {
        (to[0] - from[0]).abs() > thresholds.flux * from[0]
            || (to[1] - from[1]).abs() > thresholds.xuv * from[1]
    };

    let mut marks = vec![Gyr(zams)];
    let mut last = (zams, light(zams)?);
    let mut previous = zams;
    for i in 1..=SCAN_SAMPLES {
        // The last sample is the end itself, so that rounding cannot step
        // past the end of the tables.
        let sample = if i == SCAN_SAMPLES {
            end
        } else {
            zams + (end - zams) * f64::from(i) / f64::from(SCAN_SAMPLES)
        };
        while moved(last.1, light(sample)?) {
            // Not moved at `lo` (the previous sample or the last mark),
            // moved at `hi`: halved down to two neighbouring numbers.
            let (mut lo, mut hi) = (previous.max(last.0), sample);
            loop {
                let middle = lo + (hi - lo) / 2.0;
                if middle <= lo || middle >= hi {
                    break;
                }
                if moved(last.1, light(middle)?) {
                    hi = middle;
                } else {
                    lo = middle;
                }
            }
            last = (hi, light(hi)?);
            marks.push(Gyr(hi));
        }
        previous = sample;
    }
    if last.0 < end {
        marks.push(Gyr(end));
    }
    Ok(marks)
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
