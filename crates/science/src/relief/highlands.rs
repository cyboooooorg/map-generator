//! The height of the noise mountains.
//!
//! Values and their calibration list:
//! `docs/superpowers/studies/2026-11-22-relief/README.md`;
//! [`MOUNTAIN_RELIEF`] is a source, among the study's retained values.

use super::plates::COLLISION_HEIGHT;
use crate::units::Metre;

/// Source: the height of the highest summits above the plateau of their
/// orogen, per unit of the ridged crests divided by their maximum (so the
/// highest crest is 1), at weight 1 and Earth's gravity:
/// Everest's 8848.86 m (China and Nepal survey, 2020; the study's value
/// of `MAX_RELIEF_SCALE`) less the Tibetan plateau's mean height,
/// [`COLLISION_HEIGHT`] (5 km, Royden, Burchfiel & van der Hilst 2008,
/// doi:10.1126/science.1155371): 8848.86 - 5000 = 3848.86 m.
pub const MOUNTAIN_RELIEF: Metre = Metre(EVEREST_HEIGHT.0 - COLLISION_HEIGHT.0);

/// Source: the height of Everest above sea level, 8848.86 m (China and
/// Nepal survey, 2020), the value [`super::spectrum::MAX_RELIEF_SCALE`]
/// is derived from.
const EVEREST_HEIGHT: Metre = Metre(8848.86);
