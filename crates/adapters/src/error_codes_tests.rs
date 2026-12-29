//! The display code of every error of the crate (#803), checked by
//! `science::assert_error_codes`. A variant that carries a foreign error
//! (`io`, `serde_json`) shows its own code, then that error's text.

use std::io;

use catalogue::CatalogueError;
use science::assert_error_codes;
use timeline::Code;
use world::WorldError;

use timeline::ContractError;

use system::SystemError;

use crate::{
    BodyAtError, CodecError, CrossSectionError, ExplainError, ExportError, PresentError,
    ReportError, StoreError, WorldRefusal, WorldRunError,
};

fn disk_full() -> io::Error {
    io::Error::other("disk full")
}

fn missing() -> WorldError {
    WorldError::Missing(Code::of("relief.elevation"))
}

#[test]
fn every_codec_error_displays_its_code() {
    assert_error_codes!(CodecError {
        CodecError::Magic => CodecError::Magic => "adapters.codec.magic",
        CodecError::Truncated => CodecError::Truncated => "adapters.codec.truncated",
        CodecError::Invalid(_)
            => CodecError::Invalid("grid-size".into())
            => "adapters.codec.invalid: reason=grid-size",
        CodecError::World(_)
            => CodecError::World(missing())
            => "world.missing: field=relief.elevation",
    });
}

#[test]
fn every_store_error_displays_its_code() {
    let json = || serde_json::from_str::<u8>("x").unwrap_err();
    assert_error_codes!(StoreError {
        StoreError::Io(_) => StoreError::Io(disk_full()) => "adapters.store.io: disk full",
        StoreError::Json(_)
            => StoreError::Json(json())
            => format!("adapters.store.json: {}", json()),
        StoreError::Catalogue(_)
            => StoreError::Catalogue(CatalogueError::BadId("xyz".into()))
            => r#"catalogue.bad-id: text="xyz""#,
        StoreError::Codec(_)
            => StoreError::Codec(CodecError::Truncated)
            => "adapters.codec.truncated",
        StoreError::KeyMismatch => StoreError::KeyMismatch => "adapters.store.key-mismatch",
        StoreError::IdMismatch { .. }
            => StoreError::IdMismatch {
                directory: "0123456789abcdef".parse().unwrap(),
                stored: "fedcba9876543210".parse().unwrap(),
            }
            => "adapters.store.id-mismatch: directory=0123456789abcdef, stored=fedcba9876543210",
        StoreError::ForeignCache(_)
            => StoreError::ForeignCache("root/cache".into())
            => r#"adapters.store.foreign-cache: dir="root/cache""#,
    });
}

#[test]
fn every_export_error_displays_its_code() {
    assert_error_codes!(ExportError {
        ExportError::Io(_) => ExportError::Io(disk_full()) => "adapters.export.io: disk full",
        ExportError::World(_)
            => ExportError::World(missing())
            => "world.missing: field=relief.elevation",
    });
}

#[test]
fn every_cross_section_error_displays_its_code() {
    assert_error_codes!(CrossSectionError {
        CrossSectionError::Empty => CrossSectionError::Empty => "adapters.cross-section.empty",
        CrossSectionError::Radius => CrossSectionError::Radius => "adapters.cross-section.radius",
        CrossSectionError::Invalid(_)
            => CrossSectionError::Invalid(ContractError::LayersNotOrdered)
            => ContractError::LayersNotOrdered.to_string(),
        CrossSectionError::Io(_)
            => CrossSectionError::Io(disk_full())
            => "adapters.cross-section.io: disk full",
        CrossSectionError::NoPresentKeyframe(_)
            => CrossSectionError::NoPresentKeyframe(PresentError("MGS 12345 A".parse().unwrap()))
            => "adapters.no-present-keyframe: body=MGS 12345 A",
    });
}

#[test]
fn every_report_error_displays_its_code() {
    assert_error_codes!(ReportError {
        ReportError::System(_)
            => ReportError::System(SystemError::BodyRequestNotDrawn)
            => "system.body-request-not-drawn",
        ReportError::Contract(_)
            => ReportError::Contract(ContractError::NoSource)
            => "contract.no-source",
    });
}

#[test]
fn every_world_refusal_displays_its_code() {
    let star = || "MGS 12345 A".parse::<timeline::Designation>().unwrap();
    assert_error_codes!(WorldRefusal {
        WorldRefusal::Width(_) => WorldRefusal::Width(63) => "adapters.world.width: width=63",
        WorldRefusal::OutInCache(_)
            => WorldRefusal::OutInCache("cache/out".into())
            => r#"adapters.world.out-in-cache: out="cache/out""#,
        WorldRefusal::InvalidBody(_)
            => WorldRefusal::InvalidBody(String::new())
            => r#"adapters.world.invalid-body: body="""#,
        WorldRefusal::NoSuchBody(_)
            => WorldRefusal::NoSuchBody("MGS 12345 c".parse().unwrap())
            => "adapters.world.no-such-body: body=MGS 12345 c",
        WorldRefusal::NotAPlanet(_)
            => WorldRefusal::NotAPlanet(star())
            => "adapters.world.not-a-planet: body=MGS 12345 A",
    });
}

#[test]
fn every_world_run_error_displays_its_code() {
    assert_error_codes!(WorldRunError {
        WorldRunError::Refused(_)
            => WorldRunError::Refused(WorldRefusal::Width(63))
            => "adapters.world.width: width=63",
        WorldRunError::NoPresentKeyframe(_)
            => WorldRunError::NoPresentKeyframe(PresentError("MGS 12345 A".parse().unwrap()))
            => "adapters.no-present-keyframe: body=MGS 12345 A",
        WorldRunError::Producer(_)
            => WorldRunError::Producer(SystemError::BodyRequestNotDrawn)
            => "system.body-request-not-drawn",
        WorldRunError::Store(_)
            => WorldRunError::Store(StoreError::KeyMismatch)
            => "adapters.store.key-mismatch",
        WorldRunError::Build(_)
            => WorldRunError::Build(world::BuildError::Relief(world::relief::ReliefError::NoSurface))
            => "world.relief.no-surface",
        WorldRunError::Codec(_)
            => WorldRunError::Codec(CodecError::Magic)
            => "adapters.codec.magic",
        WorldRunError::Export(_)
            => WorldRunError::Export(ExportError::World(missing()))
            => "world.missing: field=relief.elevation",
    });
}

#[test]
fn every_explain_variant_displays_its_code() {
    assert_error_codes!(ExplainError {
        ExplainError::NotFound { .. }
            => ExplainError::NotFound { path: "/x".into() }
            => r#"adapters.explain.not-found: path="/x""#,
        ExplainError::NotTraced { .. }
            => ExplainError::NotTraced { path: "/planets/0/designation".into() }
            => r#"adapters.explain.not-traced: path="/planets/0/designation""#,
        ExplainError::Ambiguous { indirect: false, .. }
            => ExplainError::Ambiguous {
                code: "planet.mass".into(),
                trees: 2,
                pointers: vec!["/planets/0/mass".into(), "/planets/1/mass".into()],
                indirect: false,
            }
            => concat!(
                r#"adapters.explain.ambiguous: code="planet.mass", trees=2, indirect=false, "#,
                r#"pointers=["/planets/0/mass", "/planets/1/mass"]"#
            ),
        ExplainError::Ambiguous { indirect: true, .. }
            => ExplainError::Ambiguous {
                code: "system.draw.break-up-fraction".into(),
                trees: 3,
                pointers: vec!["/a".into()],
                indirect: true,
            }
            => concat!(
                r#"adapters.explain.ambiguous: code="system.draw.break-up-fraction", trees=3, "#,
                r#"indirect=true, pointers=["/a"]"#
            ),
    });
}

#[test]
fn every_body_at_error_displays_its_code() {
    assert_error_codes!(BodyAtError {
        BodyAtError::Refused(_)
            => BodyAtError::Refused(WorldRefusal::InvalidBody("z z".into()))
            => r#"adapters.world.invalid-body: body="z z""#,
        BodyAtError::System(_)
            => BodyAtError::System(SystemError::BodyRequestNotDrawn)
            => "system.body-request-not-drawn",
        BodyAtError::Store(_)
            => BodyAtError::Store(StoreError::KeyMismatch)
            => "adapters.store.key-mismatch",
    });
}
