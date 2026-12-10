//! Main-sequence stars from 0.08 to 8 M☉ and [Fe/H] −1 to +0.5, read from
//! the tables of `crates/science/data` (see `STELLAR.md` there).
//!
//! [`life`] gives the ages at which a star reaches and leaves the main
//! sequence, [`main_sequence`] its radius, luminosity and effective
//! temperature at a given age, [`profile`] its interior. YREC tracks and
//! profiles cover 0.3-8 M☉, Baraffe et al. (2015) with Dartmouth
//! metallicity offsets cover 0.08-0.35 M☉, blended over 0.30-0.35 M☉; below
//! 0.30 M☉ the interior is an n = 1.5 polytrope.

mod polytrope;
mod profile;
mod tables;
mod values;

pub use profile::{StellarLayer, StellarProfile, StellarSample, profile};

pub use values::{
    Life, Lifetime, MAX_MASS, MAX_METALLICITY, MIN_MASS, MIN_METALLICITY, MainSequence,
    StellarError, life, main_sequence,
};

/// Source: Pecaut & Mamajek 2013 (ApJS 208, 9), table version
/// 2022.04.16, mass at the start of each class: M 0.08, K 0.57, G 0.88,
/// F 1.06, A 1.61, B 2.18 M☉; the last bound is the top of the tables.
pub const CLASS_BOUNDS: [f64; 7] = [0.08, 0.57, 0.88, 1.06, 1.61, 2.18, 8.0];
