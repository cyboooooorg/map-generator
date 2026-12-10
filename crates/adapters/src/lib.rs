//! Adapters plugged into the ports of the domain crates: filesystem
//! storage, PNG and SVG exports, the English text catalogue, relief files.
//!
//! The only library crate allowed to touch the outside world.

mod causes;
mod cross_section;
mod export;
mod png;
mod report;
mod store;
mod text;
mod world_codec;

#[cfg(test)]
mod error_codes_tests;

pub use causes::render_tree;
pub use cross_section::{
    CrossSectionError, CrossSectionStyle, cross_section_svg, write_cross_section,
};
pub use export::{ExportError, Exported, export};
pub use png::{BiomeStyle, LAND, Ramp, SEA_PIXEL, encode_png, ramp_for};
pub use report::{PlanetDraw, REPORT_SCHEMA, ReportError, SystemReport, report};
pub use store::{Eviction, FsStore, StoreError};
pub use text::{biome as biome_name, field_labels, layer_label};
pub use world_codec::{CodecError, decode, encode};
