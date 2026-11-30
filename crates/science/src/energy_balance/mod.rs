//! Energy balance of a planet's surface by latitude and season: the light
//! each latitude receives over the year and over equal-time season steps
//! of an eccentric orbit.
//!
//! The science is in study 42 of the Wiki (§ 7, § 8) and the reader's page
//! `docs/science/energy-balance-climate.md`; the daily-mean insolation is
//! ported from the tag `legacy-final` (`climate.rs`).

pub mod annual;
pub mod diffusion;
#[cfg(test)]
pub(crate) mod earth_tests;
pub mod insolation;
pub mod moisture;
pub mod seasonal;
pub mod spatial;
