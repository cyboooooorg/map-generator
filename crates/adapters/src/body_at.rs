//! The keyframe use case: one body of a stored system at a date, cached.

use std::fmt;

use catalogue::{
    Engines, KeyframeCache, KeyframeKey, StoredSystem, SystemId, SystemRepository, TimelineCache,
};
use science::units::Gyr;
use system::{ENGINE_VERSION, Generated, Inputs, SystemError};
use timeline::{BodyPath, Designation, Keyframe, SystemNumber};

use crate::{FsStore, StoreError, WorldRefusal};

/// Why [`body_at`] failed. Each variant shows the code of the error it
/// carries.
#[derive(Debug)]
pub enum BodyAtError {
    /// The body text is not a designation's body part.
    Refused(WorldRefusal),
    /// The draw or the body's keyframe failed (a moon or a missing body
    /// is `system.not-a-planet`, a date outside the star's life
    /// `system.stellar`).
    System(SystemError),
    /// The store could not be read or written.
    Store(StoreError),
}

impl fmt::Display for BodyAtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(error) => write!(f, "{error}"),
            Self::System(error) => write!(f, "{error}"),
            Self::Store(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for BodyAtError {}

impl From<StoreError> for BodyAtError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<SystemError> for BodyAtError {
    fn from(error: SystemError) -> Self {
        Self::System(error)
    }
}

/// The keyframe of the body `body` (the last part of its designation, as
/// `WorldRequest::body`: `b`, `A` for the star) of `inputs`' system at
/// `date`, with the system's id and the body's designation.
///
/// A body's keyframe (the star's too) is read from the cache (when the
/// system's timelines are cached, `draw` is not called) and stored once
/// computed when `keep`, then the caches are evicted as after a world.
/// `keep` is false for a drawn seed: it stores nothing. `draw` is called
/// at most once.
///
/// # Errors
///
/// A [`WorldRefusal`] for a body text that is not a body part, before
/// anything; the system's errors for a body that is a moon or missing or
/// a date outside the body's life; a store failure. After the draw, an
/// error leaves no keyframe file.
pub fn body_at<E>(
    store: &FsStore,
    inputs: &Inputs,
    body: &str,
    date: Gyr,
    keep: bool,
    draw: impl FnOnce(&Inputs) -> Result<Generated, E>,
) -> Result<(SystemId, Designation, Keyframe), BodyAtError>
where
    SystemError: From<E>,
{
    let designation = |number: SystemNumber| {
        format!("MGS {} {body}", number.get())
            .parse::<Designation>()
            .map_err(|_| BodyAtError::Refused(WorldRefusal::InvalidBody(body.to_owned())))
    };
    designation(SystemNumber::MIN)?;
    if keep {
        store.claim_cache()?;
    }
    let (id, stored) = catalogue::resolve(store, inputs)?;
    let cached = TimelineCache::get(store, id, ENGINE_VERSION)?;
    let key = |designation| KeyframeKey {
        system: id,
        body: designation,
        date: date.0.to_bits(),
        engine: ENGINE_VERSION,
    };
    if let Some(all) = &cached {
        let designation = designation(all.first().map_or(SystemNumber::MIN, |t| t.body.system))?;
        if let Some(hit) = KeyframeCache::get(store, &key(designation))? {
            return Ok((id, designation, hit));
        }
    }
    let generated = draw(inputs).map_err(SystemError::from)?;
    if keep && !stored {
        SystemRepository::put(store, &StoredSystem::new(inputs.clone(), ENGINE_VERSION))?;
    }
    if keep && cached.is_none() {
        TimelineCache::put(store, id, ENGINE_VERSION, &generated.timelines)?;
    }
    let number = generated
        .timelines
        .first()
        .map_or(SystemNumber::MIN, |t| t.body.system);
    let designation = designation(number)?;
    let keyframe = if designation.body == BodyPath::Star {
        system::star_at(&generated.drawn, &generated.trace, date)?
    } else {
        system::planet_at(&generated.drawn, &generated.trace, designation, date)?
    };
    if keep {
        KeyframeCache::put(store, &key(designation), &keyframe)?;
        // Never fatal, as after `world_run::run`: the keyframe is written.
        let _ = store.try_evict(Engines {
            system: ENGINE_VERSION,
            world: world::ENGINE_VERSION,
        });
    }
    Ok((id, designation, keyframe))
}
