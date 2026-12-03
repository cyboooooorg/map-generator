//! Adapters plugged into the ports of the domain crates: filesystem
//! storage, PNG and SVG exports, the English text catalogue, relief files.
//!
//! The only library crate allowed to touch the outside world.

mod cross_section;
mod export;
mod png;
mod store;
mod text;
mod world_codec;

#[cfg(test)]
mod error_codes_tests;

pub use cross_section::{
    CrossSectionError, CrossSectionStyle, cross_section_svg, write_cross_section,
};
pub use export::{ExportError, Exported, export};
pub use png::{LAND, Ramp, SEA_PIXEL, encode_png, ramp_for, write_png};
pub use store::{FsStore, StoreError};
pub use text::{layer_label, material, state, transport};
pub use world_codec::{CodecError, decode, encode};
