//! Radiative transfer of a planetary atmosphere: the gases it holds, and
//! the laws the longwave column is built on.

pub mod albedo;
pub mod clouds;
pub mod column;
pub(crate) mod fast_math;
pub mod gases;
pub(crate) mod haze;
pub(crate) mod ktable;
pub mod limb;
pub mod methane;
pub mod ozone;
pub(crate) mod rayleigh;
pub mod rce;
pub mod rce_free;
#[cfg(test)]
mod rfmip_tests;
pub(crate) mod shortwave;
pub(crate) mod spectrum;
pub(crate) mod starlight;
#[cfg(test)]
pub(crate) mod test_points;
pub mod upper;
pub mod veils;
