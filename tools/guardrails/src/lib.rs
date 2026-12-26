//! Architecture checks of the workspace, run as tier-1 tests
//! (`tests/workspace.rs`), and the test-tier budget gate (`budget`, used
//! by the binary). See CLAUDE.md, Architecture and Tests.

pub mod budget;
pub mod clippy_config;
pub mod constants;
pub mod deps;
pub mod diagram;
pub mod engine_digests;
pub mod generation_time;
pub mod history;
pub mod human_text;
pub mod lints;
pub mod literals;
pub mod readme;
pub mod science_pages;
pub mod test_code;
pub mod world_census;
