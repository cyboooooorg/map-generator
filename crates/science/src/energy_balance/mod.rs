//! Energy balance of a planet's surface by latitude and season: the light
//! each latitude receives over the year and over equal-time season steps
//! of an eccentric orbit, and the zonal water cycle on the seasonal
//! profile ([`moisture`]).
//!
//! The science is in study 42 of the Wiki (§ 7, § 8) and the reader's page
//! `docs/science/energy-balance-climate.md`; the daily-mean insolation is
//! ported from the tag `legacy-final` (`climate.rs`). The water cycle is
//! study 44's, `docs/science/precipitation.md`.

pub mod annual;
pub mod coast;
pub mod diffusion;
#[cfg(test)]
pub(crate) mod earth_tests;
pub mod gyre;
pub mod insolation;
pub mod land_wave;
pub mod moisture;
pub mod orography;
pub mod seasonal;
pub mod spatial;
