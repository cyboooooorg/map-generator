//! The `system` command: draw one planetary system.

use std::path::PathBuf;

use adapters::CrossSectionStyle;
use catalogue::SystemId;
use clap::Args;
use science::units::Gyr;
use timeline::BodyState;

use crate::args::{GlobalArgs, RootSeed, SystemArgs, parse_cross_section_style};
use crate::error::CliError;

/// `map-generator system`: the draw's flags and the explain option.
#[derive(Args, Debug)]
pub struct SystemCommand {
    #[command(flatten)]
    pub system: SystemArgs,
    /// Explain one value: a JSON pointer into the output (e.g.
    /// /timelines/1/keyframes/0/state/planet/orbit/period) or a cause code
    /// (e.g. system.star.mass).
    #[arg(long)]
    pub explain: Option<String>,
    /// Also write the SVG cross-section of each body's layers at its
    /// present (the star, every planet and every moon) to
    /// DIR/<body>-<id8>-interior.svg (<id8>: the first 8 hex digits of
    /// the system's id), creating DIR when missing. stdout is unchanged.
    #[arg(long, value_name = "DIR")]
    pub cross_sections: Option<PathBuf>,
    /// The look of the cross-sections: textured (gradients and a texture
    /// per material, phase and zone) or schematic (flat fills).
    #[arg(long, value_name = "STYLE", default_value = "textured", value_parser = parse_cross_section_style)]
    pub cross_section_style: CrossSectionStyle,
    /// Print one body's keyframe at --date instead of the report: the last
    /// part of its designation, `b`, `c`… for the planets (a moon is not
    /// supported yet), `A` for the star. The system is read from the
    /// store (--root) when its timelines are cached; a planet's keyframe
    /// is cached there too.
    #[arg(long, value_name = "BODY", requires = "date")]
    pub body: Option<String>,
    /// The date of --body's keyframe, in Gyr since the star formed: from
    /// the ZAMS to the end of the star's life. --cross-sections then
    /// writes that body's cut at that date only, to
    /// DIR/<body>-<id8>-interior-<date>.svg (<date>: the 16 hex digits
    /// of the date's bits).
    #[arg(
        long,
        value_name = "GYR",
        allow_negative_numbers = true,
        requires = "body"
    )]
    pub date: Option<f64>,
}

/// Runs the command and returns the text for stdout. `main` resolves the
/// seed first, so this stays a function of its arguments. With
/// `--cross-sections`, the files are written once the system is drawn,
/// before the JSON or the explanation is made. With `--body` and `--date`
/// it prints that body's keyframe instead, through the store (a drawn
/// seed stores nothing).
pub fn run(
    command: &SystemCommand,
    global: &GlobalArgs,
    root: RootSeed,
) -> Result<String, CliError> {
    let inputs = command.system.inputs(root.seed);
    if let (Some(body), Some(date)) = (&command.body, command.date) {
        return body_at(command, global, root, &inputs, body, Gyr(date));
    }
    let report = adapters::report(&inputs)?;
    if let Some(out) = &command.cross_sections {
        adapters::write_cross_sections(
            out,
            SystemId::of(&inputs),
            &report.timelines,
            command.cross_section_style,
        )?;
    }
    match &command.explain {
        Some(path) => Ok(adapters::explain(&serde_json::to_value(&report)?, path)?),
        None => Ok(serde_json::to_string_pretty(&report)?),
    }
}

fn body_at(
    command: &SystemCommand,
    global: &GlobalArgs,
    root: RootSeed,
    inputs: &system::Inputs,
    body: &str,
    date: Gyr,
) -> Result<String, CliError> {
    let store = global.store();
    if let Some(out) = &command.cross_sections {
        adapters::refuse_in_cache(&store, out)?;
    }
    let (id, designation, keyframe) =
        adapters::body_at(&store, inputs, body, date, !root.drawn, |inputs| {
            system::generate_with(inputs, system::planet::Chain)
        })?;
    if let Some(out) = &command.cross_sections {
        let profile = match keyframe.state() {
            BodyState::Star(star) => star.interior.as_ref(),
            BodyState::Planet(planet) => Some(&planet.interior),
            _ => None,
        };
        if let Some(profile) = profile {
            adapters::write_cross_section(
                out,
                id,
                &designation,
                profile,
                command.cross_section_style,
                Some(date),
            )?;
        }
    }
    let value = serde_json::to_value(&keyframe)?;
    match &command.explain {
        Some(path) => Ok(adapters::explain(&value, path)?),
        None => Ok(serde_json::to_string_pretty(&value)?),
    }
}
