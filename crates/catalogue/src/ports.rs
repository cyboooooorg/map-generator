//! The ports the adapters implement: what is stored and what is cached.

use timeline::{Designation, EngineVersion, Keyframe, Timeline, WorldEngine};

use crate::{StoredSystem, SystemId};

/// The key of a cached world: a cache entry is never migrated, a new
/// engine version (of the system engine or of the map generator) is a
/// new key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorldKey {
    pub system: SystemId,
    pub body: Designation,
    /// The bits of the date of the state the world is built from
    /// (`Gyr.0.to_bits()`), as [`KeyframeKey::date`]: the present's or a
    /// date asked (#314).
    pub date: u64,
    pub grid: u32,
    /// The system engine of the timeline the world is built from.
    pub engine: EngineVersion,
    /// The version of the map generator that makes the world.
    pub world: WorldEngine,
}

/// The key of a cached keyframe: a body's state at one date, for a system
/// engine version (never migrated).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyframeKey {
    pub system: SystemId,
    pub body: Designation,
    /// The date's bits (`Gyr.0.to_bits()`): an exact key, no rounding.
    pub date: u64,
    pub engine: EngineVersion,
}

/// Where the stored systems live.
pub trait SystemRepository {
    type Error: std::error::Error;
    /// Writes `system` under its id, replacing what that id held: give a
    /// new system the id [`crate::resolve`] returns.
    fn put(&self, system: &StoredSystem) -> Result<(), Self::Error>;
    fn get(&self, id: SystemId) -> Result<Option<StoredSystem>, Self::Error>;
}

/// Where the timelines of a system are cached, per engine version.
pub trait TimelineCache {
    type Error: std::error::Error;
    fn get(
        &self,
        system: SystemId,
        engine: EngineVersion,
    ) -> Result<Option<Vec<Timeline>>, Self::Error>;
    fn put(
        &self,
        system: SystemId,
        engine: EngineVersion,
        timelines: &[Timeline],
    ) -> Result<(), Self::Error>;
}

/// Where the generated worlds are cached.
pub trait WorldCache {
    type World;
    type Error: std::error::Error;
    fn get(&self, key: &WorldKey) -> Result<Option<Self::World>, Self::Error>;
    fn put(&self, key: &WorldKey, world: &Self::World) -> Result<(), Self::Error>;
}

/// Where the keyframes of a body at a date are cached.
pub trait KeyframeCache {
    type Error: std::error::Error;
    fn get(&self, key: &KeyframeKey) -> Result<Option<Keyframe>, Self::Error>;
    fn put(&self, key: &KeyframeKey, keyframe: &Keyframe) -> Result<(), Self::Error>;
}
