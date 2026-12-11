//! What `map-generator world` prints: the [`WorldRun`] as one JSON
//! document, versioned by [`WORLD_SUMMARY_SCHEMA`] like the system
//! report's `REPORT_SCHEMA` (#1259).

use std::path::PathBuf;

use catalogue::SystemId;
use serde::Serialize;
use timeline::{Designation, EngineVersion, WorldEngine};
use world::FieldId;

use crate::{WorldRun, field_labels};

/// The version of the world summary's shape.
pub const WORLD_SUMMARY_SCHEMA: u32 = 1;

/// The JSON summary of a world run.
#[derive(Serialize, Debug)]
pub struct WorldSummary {
    /// [`WORLD_SUMMARY_SCHEMA`].
    schema: u32,
    system: SystemId,
    body: Designation,
    keyframe: u32,
    /// The grid's subdivision count.
    grid: u32,
    /// The system engine the timeline comes from.
    engine: EngineVersion,
    /// The map generator that made the world.
    world_engine: WorldEngine,
    timelines_cached: bool,
    world_cached: bool,
    /// How many cache entries the eviction removed after the export.
    evicted: usize,
    /// The error that stopped the eviction (the world is still exported).
    #[serde(skip_serializing_if = "Option::is_none")]
    eviction_error: Option<String>,
    world: PathBuf,
    png: PathBuf,
    /// The stops of the ramp the PNG is coloured with, as
    /// `[value, [r, g, b]]` in the field's unit: its legend.
    ramp: Vec<(f32, [u8; 3])>,
    /// The name of each class code (`[1.0, "Af"]`), for `climate.koppen`,
    /// `surface.liquid`, `surface.material` and `surface.biome`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    labels: Vec<(f32, &'static str)>,
    /// Codes of non-fatal outcomes (a world without climate fields);
    /// empty when there is none.
    notes: Vec<String>,
}

impl WorldRun {
    /// The summary of this run, whose PNG shows `field`.
    pub fn summary(self, field: &FieldId) -> WorldSummary {
        WorldSummary {
            schema: WORLD_SUMMARY_SCHEMA,
            system: self.system,
            body: self.key.body,
            keyframe: self.key.keyframe,
            grid: self.key.grid,
            engine: self.key.engine,
            world_engine: self.key.world,
            timelines_cached: self.timelines_cached,
            world_cached: self.world_cached,
            evicted: self.evicted.len(),
            eviction_error: self.eviction_error,
            world: self.exported.world,
            png: self.exported.png,
            ramp: self.ramp.stops().to_vec(),
            labels: field_labels(field),
            notes: self.notes,
        }
    }
}

#[cfg(test)]
mod tests {
    use catalogue::WorldKey;
    use timeline::Code;

    use super::*;
    use crate::{Exported, Ramp};

    #[test]
    fn the_summary_carries_its_schema_and_every_field() {
        let system: SystemId = "0123456789abcdef".parse().unwrap();
        let run = WorldRun {
            system,
            key: WorldKey {
                system,
                body: "MGS 12345 b".parse().unwrap(),
                keyframe: 2,
                grid: 8,
                engine: EngineVersion(3),
                world: WorldEngine(4),
            },
            timelines_cached: true,
            world_cached: false,
            evicted: Vec::new(),
            eviction_error: None,
            exported: Exported {
                world: "out/b.world".into(),
                png: "out/b.png".into(),
            },
            ramp: Ramp::new(vec![(0.0, [0, 0, 0])]),
            notes: vec!["world.surface.no-plants".to_string()],
        };
        let json = serde_json::to_value(run.summary(&FieldId(Code::of("surface.biome")))).unwrap();
        assert_eq!(json["schema"], WORLD_SUMMARY_SCHEMA);
        let mut keys: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "body",
                "engine",
                "evicted",
                "grid",
                "keyframe",
                "labels",
                "notes",
                "png",
                "ramp",
                "schema",
                "system",
                "timelines_cached",
                "world",
                "world_cached",
                "world_engine",
            ]
        );
    }
}
