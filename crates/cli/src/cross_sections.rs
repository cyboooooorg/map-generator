//! `system --cross-sections DIR`: the SVG cross-section of each body of
//! the drawn system, at its present.

use std::path::{Path, PathBuf};

use adapters::{CrossSectionStyle, write_cross_section};
use catalogue::SystemId;
use timeline::{BodyState, Timeline};

use crate::error::CliError;

/// Writes the cross-section of each body's present interior of system
/// `system`, drawn in `style`, under `out` (created when missing) and returns the paths,
/// in the order of the timelines. A star without an interior profile is
/// skipped; a timeline without a keyframe at its present fails with
/// `cli.world.no-present-keyframe`, before anything is written.
pub fn write_all(
    out: &Path,
    system: SystemId,
    timelines: &[Timeline],
    style: CrossSectionStyle,
) -> Result<Vec<PathBuf>, CliError> {
    let mut cuts = Vec::with_capacity(timelines.len());
    for timeline in timelines {
        let present = timeline
            .keyframes
            .iter()
            .find(|keyframe| keyframe.date() == timeline.present)
            .ok_or(CliError::NoPresentKeyframe(timeline.body))?;
        let interior = match present.state() {
            BodyState::Star(star) => star.interior.as_ref(),
            BodyState::Planet(planet) => Some(&planet.interior),
            _ => None,
        };
        if let Some(interior) = interior {
            cuts.push((timeline.body, interior));
        }
    }
    cuts.into_iter()
        .map(|(body, interior)| {
            write_cross_section(out, system, &body, interior, style).map_err(CliError::CrossSection)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use science::units::{Dex, Gyr, Kelvin, SolarLuminosity, SolarMass, SolarRadius};
    use system::ENGINE_VERSION;
    use tempfile::TempDir;
    use timeline::fixtures::{earth_like_fixture, interior, leaf};
    use timeline::{
        ContractError, Designation, Keyframe, Seed, StarPhase, StarState, SystemNumber, Trace,
    };

    use super::*;

    fn id() -> SystemId {
        "0123456789abcdef".parse().unwrap()
    }

    fn number() -> SystemNumber {
        SystemNumber::new(10_001).unwrap()
    }

    fn star(with_interior: bool) -> Result<Timeline, ContractError> {
        let mut trace = Trace::new();
        let state = StarState {
            phase: StarPhase::MainSequence,
            mass: leaf(&mut trace, "star.mass", SolarMass(1.0)),
            radius: leaf(&mut trace, "star.radius", SolarRadius(1.0)),
            luminosity: leaf(&mut trace, "star.luminosity", SolarLuminosity(1.0)),
            effective_temperature: leaf(&mut trace, "star.teff", Kelvin(5772.0)),
            metallicity: leaf(&mut trace, "star.metallicity", Dex(0.0)),
            interior: with_interior.then(|| interior(&mut trace, [4.9e8, 6.96e8])),
        };
        let keyframe = Keyframe::new(Gyr(4.57), BodyState::Star(state), &trace)?;
        Timeline::new(
            Designation::star(number()),
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(4.57),
            vec![keyframe],
        )
    }

    /// The planet at `rank`, with keyframes at `ages` and its present at
    /// `present`.
    fn planet(rank: u32, ages: &[f64], present: f64) -> Result<Timeline, ContractError> {
        let keyframes = ages
            .iter()
            .map(|&age| {
                let mut trace = Trace::new();
                let state = earth_like_fixture(&mut trace, age);
                Keyframe::new(Gyr(age), BodyState::Planet(state), &trace)
            })
            .collect::<Result<_, _>>()?;
        Timeline::new(
            Designation::planet(number(), rank)?,
            Seed::new(1),
            ENGINE_VERSION,
            Gyr(present),
            keyframes,
        )
    }

    fn names(paths: &[PathBuf]) -> Vec<String> {
        paths
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn one_file_per_body_in_timeline_order() {
        let dir = TempDir::new().unwrap();
        let out = dir.path().join("cuts");
        let all = vec![
            star(true).unwrap(),
            planet(0, &[4.57], 4.57).unwrap(),
            planet(1, &[4.0, 4.57], 4.57).unwrap(),
        ];
        let paths = write_all(&out, id(), &all, CrossSectionStyle::default()).unwrap();
        assert_eq!(
            names(&paths),
            [
                "MGS-10001-A-01234567-interior.svg",
                "MGS-10001-b-01234567-interior.svg",
                "MGS-10001-c-01234567-interior.svg",
            ]
        );
        for path in &paths {
            assert!(fs::read_to_string(path).unwrap().starts_with("<svg "));
        }
    }

    #[test]
    fn a_star_without_an_interior_is_skipped() {
        let dir = TempDir::new().unwrap();
        let all = vec![star(false).unwrap(), planet(0, &[4.57], 4.57).unwrap()];
        let paths = write_all(dir.path(), id(), &all, CrossSectionStyle::default()).unwrap();
        assert_eq!(names(&paths), ["MGS-10001-b-01234567-interior.svg"]);
    }

    #[test]
    fn a_timeline_without_its_present_keyframe_fails_before_writing() {
        let dir = TempDir::new().unwrap();
        let out = dir.path().join("cuts");
        let all = vec![star(true).unwrap(), planet(0, &[4.0, 5.0], 4.57).unwrap()];
        let error = write_all(&out, id(), &all, CrossSectionStyle::default()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "cli.world.no-present-keyframe: body=MGS 10001 b"
        );
        assert!(!out.exists());
    }

    #[test]
    fn an_unwritable_directory_shows_the_adapters_code() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("a-file");
        fs::write(&file, b"x").unwrap();
        let all = vec![planet(0, &[4.57], 4.57).unwrap()];
        let error = write_all(&file, id(), &all, CrossSectionStyle::default()).unwrap_err();
        assert!(
            error.to_string().starts_with("adapters.cross-section.io: "),
            "{error}"
        );
    }
}
