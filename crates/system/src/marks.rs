//! The marked dates of a star (#1526): the dates of its main sequence at
//! which its light has moved past a threshold since the last one. They
//! are the dates of the star's keyframes, one each (plus the present's);
//! a body may be asked at any date of its star's life (`planet_at`), the
//! marked dates being where the star's light has moved.
//!
//! Four quantities are watched, each proportional to what a planet on a
//! kept orbit receives: the bolometric luminosity
//! (`science::stellar::main_sequence`), the XUV luminosity
//! (`science::xuv::History::ratio_at`, zero while the star has no
//! corona), and the energies the star has emitted so far in the XUV and
//! in its Balmer continuum (`science::xuv::History`), which drive the
//! losses of air and of mass (#1546, #1536).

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

/// The moves of a star's light that mark a date, each positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    /// Relative move of the bolometric luminosity.
    pub flux: f64,
    /// Relative move of the XUV luminosity.
    pub xuv: f64,
    /// Share of the bolometric luminosity by which it may stand off the
    /// straight line between two marked dates, at their middle.
    pub chord: f64,
    /// Relative move of the XUV energy and of the Balmer-continuum energy
    /// emitted so far, each counted from a floor of this share of its
    /// value at the end.
    pub fluence: f64,
}

/// Calibration: the move of the bolometric luminosity that marks a date,
/// 2 %, the design's first value. With the chord and the energies
/// watched, every candidate from 0.5 to 5 % keeps a reader that
/// interpolates linearly by date within `ALBEDO_TOLERANCE_K` (0.1 K) of
/// the surface temperature computed at the middle of two marked dates
/// (about 80 measures on the eight reference systems, 0.06 K at most;
/// `the_keyframe_thresholds_report`, tier 3), so the measure does not
/// choose among them; past 2 % a larger step spares under a tenth of the
/// dates. No published threshold was found (Wiki study 105); see
/// `docs/science/keyframes.md`.
const FLUX_THRESHOLD: f64 = 0.02;

/// Calibration: the move of the XUV luminosity that marks a date, 10 %,
/// the design's first value, kept: between two such dates the XUV light
/// read linearly by date is 0.25 % off at the median on the reference
/// systems, against the factor 2 to 3 the age law itself scatters by
/// (Jackson, Davis & Wheatley 2012, Table 2), and half off only where a
/// star gains its corona. The surface temperature does not weigh on it
/// (Wiki study 105); see `docs/science/keyframes.md`.
const XUV_THRESHOLD: f64 = 0.1;

/// Calibration: the share of the bolometric luminosity by which it may
/// stand off the straight line between two marked dates, 0.02 %. The
/// tables' light bends at each row of a track, sharply near the end of
/// the main sequence, where a 1 % step of the light alone left it
/// 0.26 % off and a hot planet 0.15 to 0.5 K off (#1546). Of the
/// candidates 0.01, 0.02 and 0.05 %, 0.05 % is 0.1 K on a planet at
/// 1 500 K, the tolerance itself, and 0.02 % costs at most 9 more dates
/// per star (12 stars of 0.1 to 4.9 M☉); Wiki study 105, see
/// `docs/science/keyframes.md`.
const CHORD_THRESHOLD: f64 = 2e-4;

/// Calibration: the move of the XUV energy and of the Balmer-continuum
/// energy emitted so far that marks a date, 2 %. The air a planet keeps
/// on the cosmic shoreline and the mass it loses follow these energies,
/// not a luminosity (#1546, #1536). Of the two steps measured, 2 and
/// 5 %, 2 % is the one that keeps planets d and e of reference system 8,
/// read on every interval from 1.25 Gyr to the end of their star, within
/// 0.1 K outside their own events (0.05 K at most, 0.16 K at 5 %). The
/// planets of the eight reference systems then lose at most 0.17 % of
/// their mass between two dates, on nine intervals per star; Wiki study
/// 105, see `docs/science/keyframes.md`.
const FLUENCE_THRESHOLD: f64 = 0.02;

/// The thresholds of the keyframes (#1526).
pub const KEYFRAME_THRESHOLDS: Thresholds = Thresholds {
    flux: FLUX_THRESHOLD,
    xuv: XUV_THRESHOLD,
    chord: CHORD_THRESHOLD,
    fluence: FLUENCE_THRESHOLD,
};

/// What [`marked_dates`] watches of a star at a date.
#[derive(Clone, Copy, Debug)]
struct Light {
    date: f64,
    luminosity: f64,
    xuv: f64,
    /// The XUV and the Balmer-continuum energy emitted so far, floored.
    energy: [f64; 2],
}

/// The marked dates of a star of `mass` and `metallicity`, in order: its
/// ZAMS, then each first date at which one of the watched quantities has
/// moved past its share of `thresholds` since the previous marked date,
/// then the end of its main sequence or of the tables. The quantities:
/// the bolometric and the XUV luminosity, the XUV and the
/// Balmer-continuum energy emitted so far, and how far the bolometric
/// luminosity at the middle of the two dates stands off their mean (the
/// tables' light bends at its rows). A corona gained or lost marks its
/// date: no share of zero is small. An energy is counted from a floor,
/// `thresholds.fluence` of its value at the end, so that one that starts
/// from nothing (a corona gained late) marks a finite number of dates.
///
/// The Balmer-continuum energy is read at the scan's ages and taken as a
/// straight line between two of them.
///
/// # Errors
///
/// `SystemError::Stellar` for a mass or a metallicity outside the tables.
/// `SystemError::ThresholdOutOfRange` for a threshold that is NaN, zero or
/// negative (the first of flux, xuv, chord, fluence); infinity is allowed
/// and watches nothing.
pub fn marked_dates(
    mass: SolarMass,
    metallicity: Dex,
    thresholds: Thresholds,
) -> Result<Vec<Gyr>, SystemError> {
    for (threshold, value) in [
        ("flux", thresholds.flux),
        ("xuv", thresholds.xuv),
        ("chord", thresholds.chord),
        ("fluence", thresholds.fluence),
    ] {
        // Infinity is allowed: it never marks (the `NEVER` of the tests).
        if value.is_nan() || value <= 0.0 {
            return Err(SystemError::ThresholdOutOfRange { threshold });
        }
    }
    let life = life(mass, metallicity)?;
    let (zams, end) = (life.zams.0, life.end.age().0);
    let high_energy = history(mass, metallicity, Gyr(end))?;
    let luminosity = |date: f64| -> Result<f64, SystemError> {
        Ok(main_sequence(mass, metallicity, Gyr(date))?.luminosity.0)
    };
    let sample = |i: u32| {
        // The last sample is the end itself, so that rounding cannot step
        // past the end of the tables.
        if i == SCAN_SAMPLES {
            end
        } else {
            zams + (end - zams) * f64::from(i) / f64::from(SCAN_SAMPLES)
        }
    };
    // The Balmer-continuum energy at the scan's ages, in units that do not
    // depend on the date; none for a star that keeps its corona all along.
    let always_corona = high_energy.corona() == [(0.0, end)];
    let balmer = (0..=SCAN_SAMPLES)
        .map(|i| {
            if always_corona {
                return Ok(0.0);
            }
            let date = sample(i);
            let so_far = history(mass, metallicity, Gyr(date))?.balmer(metallicity)?;
            Ok(so_far.integrated.0 * luminosity(date)?)
        })
        .collect::<Result<Vec<f64>, SystemError>>()?;
    let balmer_at = |date: f64| {
        let at = (date - zams) / (end - zams) * f64::from(SCAN_SAMPLES);
        let lo = (at.floor() as usize).min(balmer.len() - 2);
        balmer[lo] + (balmer[lo + 1] - balmer[lo]) * (at - lo as f64)
    };
    let xuv_energy = |date: f64| high_energy.integrated_between(XUV, Gyr(0.0), Gyr(date)).0;
    let floors = [
        thresholds.fluence * xuv_energy(end),
        thresholds.fluence * balmer[balmer.len() - 1],
    ];
    let light = |date: f64| -> Result<Light, SystemError> {
        Ok(Light {
            date,
            luminosity: luminosity(date)?,
            xuv: high_energy.ratio_at(XUV, Gyr(date)),
            energy: [
                xuv_energy(date).max(floors[0]),
                balmer_at(date).max(floors[1]),
            ],
        })
    };
    let moved = |from: Light, to: Light| -> Result<bool, SystemError> {
        let past = |from: f64, to: f64, share: f64| (to - from).abs() > share * from;
        if past(from.luminosity, to.luminosity, thresholds.flux)
            || past(from.xuv, to.xuv, thresholds.xuv)
            || past(from.energy[0], to.energy[0], thresholds.fluence)
            || past(from.energy[1], to.energy[1], thresholds.fluence)
        {
            return Ok(true);
        }
        let middle = luminosity(from.date + (to.date - from.date) / 2.0)?;
        let chord = (from.luminosity + to.luminosity) / 2.0;
        Ok((middle - chord).abs() > thresholds.chord * middle)
    };

    let mut marks = vec![Gyr(zams)];
    let mut last = light(zams)?;
    let mut previous = zams;
    for i in 1..=SCAN_SAMPLES {
        let sample = sample(i);
        while moved(last, light(sample)?)? {
            // Not moved at `lo` (the previous sample or the last mark),
            // moved at `hi`: halved down to two neighbouring numbers.
            let (mut lo, mut hi) = (previous.max(last.date), sample);
            loop {
                let middle = lo + (hi - lo) / 2.0;
                if middle <= lo || middle >= hi {
                    break;
                }
                if moved(last, light(middle)?)? {
                    hi = middle;
                } else {
                    lo = middle;
                }
            }
            last = light(hi)?;
            marks.push(Gyr(hi));
        }
        previous = sample;
    }
    if last.date < end {
        marks.push(Gyr(end));
    }
    Ok(marks)
}

/// The star's keyframe dates: `marked` and `present`, increasing, the
/// present once (it replaces a marked date equal to it bit for bit) and
/// wherever it falls, also outside the marked dates.
pub(crate) fn with_present(mut marked: Vec<Gyr>, present: Gyr) -> Vec<Gyr> {
    marked.retain(|date| date.0.to_bits() != present.0.to_bits());
    marked.push(present);
    marked.sort_by(|a, b| a.0.total_cmp(&b.0));
    marked
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
