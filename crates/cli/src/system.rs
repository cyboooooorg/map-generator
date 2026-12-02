//! The `system` command: draw one planetary system.

use std::path::PathBuf;

use adapters::CrossSectionStyle;
use catalogue::SystemId;
use clap::Args;
use timeline::Seed;

use crate::args::{SystemArgs, parse_cross_section_style};
use crate::cross_sections;
use crate::error::CliError;
use crate::explain;
use crate::report;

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
    /// present (the star and every planet) to
    /// DIR/<body>-<id8>-interior.svg (<id8>: the first 8 hex digits of
    /// the system's id), creating DIR when missing. stdout is unchanged.
    #[arg(long, value_name = "DIR")]
    pub cross_sections: Option<PathBuf>,
    /// The look of the cross-sections: textured (gradients and a texture
    /// per material, phase and zone) or schematic (flat fills).
    #[arg(long, value_name = "STYLE", default_value = "textured", value_parser = parse_cross_section_style)]
    pub cross_section_style: CrossSectionStyle,
}

/// Runs the command and returns the text for stdout. `main` resolves the
/// seed first, so this stays a function of its arguments. With
/// `--cross-sections`, the files are written once the system is drawn,
/// before the JSON or the explanation is made.
pub fn run(command: &SystemCommand, seed: Seed) -> Result<String, CliError> {
    let inputs = command.system.inputs(seed);
    let report = report::report(&inputs)?;
    if let Some(out) = &command.cross_sections {
        cross_sections::write_all(
            out,
            SystemId::of(&inputs),
            &report.timelines,
            command.cross_section_style,
        )?;
    }
    match &command.explain {
        Some(path) => Ok(explain::explain(&serde_json::to_value(&report)?, path)?),
        None => Ok(serde_json::to_string_pretty(&report)?),
    }
}
