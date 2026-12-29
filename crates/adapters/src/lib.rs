//! Adapters plugged into the ports of the domain crates: filesystem
//! storage, PNG and SVG exports, the English text catalogue, relief files,
//! and the use cases the commands run (`run_world`).
//!
//! The only library crate allowed to touch the outside world.

mod body_at;
mod causes;
mod cross_section;
mod explain;
mod export;
mod png;
mod report;
mod store;
mod text;
mod world_codec;
mod world_run;
mod world_summary;

#[cfg(test)]
mod error_codes_tests;

pub use body_at::{BodyAtError, body_at};
pub use causes::render_tree;
pub use cross_section::{
    CrossSectionError, CrossSectionStyle, cross_section_svg, write_cross_section,
    write_cross_sections,
};
pub use explain::{ExplainError, explain};
pub use export::{ExportError, Exported, export};
pub use png::{BiomeStyle, LAND, Ramp, SEA_PIXEL, encode_png, ramp_for};
pub use report::{PlanetDraw, REPORT_SCHEMA, ReportError, SystemReport, report};
pub use store::{Eviction, FsStore, StoreError};
pub use text::{biome as biome_name, field_labels, layer_label};
pub use world_codec::{CodecError, decode, encode, render_note, render_notes};
pub use world_run::{
    MAX_WIDTH, PresentError, WorldRefusal, WorldRequest, WorldRun, WorldRunError, refuse_in_cache,
    run as run_world, run_at as run_world_at,
};
pub use world_summary::{WORLD_SUMMARY_SCHEMA, WorldSummary};
