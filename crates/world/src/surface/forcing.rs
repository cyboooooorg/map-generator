//! What the surface layers read of a keyframe.

use science::surface::YOUNG_LAVA;
use science::units::{Day, Fraction};
use timeline::{Biosphere, LiquidKind, PlanetState, Renewal, Terrain};

use super::SurfaceError;
use super::fields::LIQUIDS;
use crate::Note;

/// What the surface layers read of a keyframe.
#[derive(Clone, Debug, PartialEq)]
pub struct Forcing {
    /// What fills the sea; none when the surface has no liquid.
    pub liquid: Option<LiquidKind>,
    /// Whether plants cover the land (a modern biosphere).
    pub plants: bool,
    /// The share of the surface renewed by lava younger than
    /// [`YOUNG_LAVA`].
    pub young_lava: Fraction,
    /// Whether the crust is ice ([`ice_crust`]): its bare ground is ice.
    pub ice_crust: bool,
    /// The orbital period.
    pub year: Day,
    /// Whether liquid water can stand at the surface
    /// (`planet.water.can-be-liquid`): no soil and no salt without it.
    /// A keyframe that does not publish it reads as false.
    pub can_be_liquid: bool,
}

/// Whether the crust is ice: a unit is an ice lid, the system's one test
/// of it (`system::planet::classify::ice_crust`). A tidal episode only
/// comes beside one; a liquid cycle hides it (Titan's crust reads false).
pub(crate) fn ice_crust(terrain: &Terrain) -> bool {
    terrain
        .units
        .iter()
        .any(|u| *u.renewal.value() == Renewal::IceLid)
}

impl Forcing {
    /// The forcing of the planet whose state is `state`.
    ///
    /// # Errors
    ///
    /// [`SurfaceError::NoSurface`] without a solid surface;
    /// [`SurfaceError::UnknownLiquid`] and [`SurfaceError::UnknownRenewal`]
    /// for a kind this engine does not know.
    pub fn read(state: &PlanetState) -> Result<Forcing, SurfaceError> {
        let surface = state.surface.as_ref().ok_or(SurfaceError::NoSurface)?;
        let liquid = match surface.liquid.as_ref() {
            Some(l) => {
                let kind = *l.kind.value();
                if !LIQUIDS.contains(&kind) {
                    return Err(SurfaceError::UnknownLiquid);
                }
                Some(kind)
            }
            None => None,
        };
        let mut young = 0.0;
        for unit in &surface.terrain.units {
            match unit.renewal.value() {
                Renewal::Episodic | Renewal::HeatPipe => {
                    if *unit.age.value() < YOUNG_LAVA {
                        young += unit.share.value().get();
                    }
                }
                Renewal::Formation
                | Renewal::Plates
                | Renewal::IceLid
                // It renews an ice lid, not a lava plain (#1360).
                | Renewal::TidalEpisode
                | Renewal::LiquidCycle
                | Renewal::VolatileIce => {}
                _ => return Err(SurfaceError::UnknownRenewal),
            }
        }
        Ok(Forcing {
            liquid,
            plants: *surface.life.value() == Biosphere::Modern,
            // A sum of shares can pass 1 by rounding: clamp, never fail.
            young_lava: Fraction::new(young.min(1.0)).ok_or(SurfaceError::UnknownRenewal)?,
            ice_crust: ice_crust(&surface.terrain),
            year: *state.year.value(),
            can_be_liquid: surface.water.can_be_liquid.is_some_and(|c| *c.value()),
        })
    }
}

/// The notes of a surface: the layers that could not be
/// laid. `water_cycle` is whether the keyframe publishes one.
pub fn notes(forcing: &Forcing, water_cycle: bool, sea: &[u8]) -> Vec<Note> {
    let mut notes = Vec::new();
    if water_cycle && !forcing.plants {
        notes.push(Note::NoPlants);
    }
    if water_cycle && !sea.contains(&1) {
        notes.push(Note::NoOutlet);
    }
    notes
}

#[cfg(test)]
#[path = "forcing_tests.rs"]
mod tests;
