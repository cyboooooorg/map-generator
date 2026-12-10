//! The errors of the command line: each prints its code first, so a
//! failure can be matched without parsing the sentence.

use std::fmt;

use adapters::{CodecError, CrossSectionError, ExportError, ReportError, StoreError};
use system::SystemError;
use timeline::{ContractError, Designation};
use world::climate::ClimateError;
use world::relief::ReliefError;
use world::surface::SurfaceError;
use world::{BuildError, WorldError};

use crate::explain::ExplainError;

/// A failed command. `Display` starts with the error's code.
#[derive(Debug)]
#[non_exhaustive]
pub enum CliError {
    /// The system draw failed; its text carries its own `system.*` code.
    System(SystemError),
    /// A violation of the timeline contract.
    Contract(ContractError),
    /// The output could not be written as JSON.
    Json(serde_json::Error),
    /// `--explain` could not explain the path.
    Explain(ExplainError),
    /// The OS gave no random source for the root seed.
    Seed(getrandom::Error),
    /// The output could not be written to stdout.
    Io(std::io::Error),
    /// The store could not be read or written.
    Store(StoreError),
    /// The world could not be exported.
    Export(ExportError),
    /// The body's relief could not be built.
    Relief(ReliefError),
    /// The climate fields could not be stored; its text is the world's own code.
    Climate(ClimateError),
    /// The surface layers could not be laid; its text is the world's own code.
    Surface(SurfaceError),
    /// A field was refused by the world; its text is the world's own code.
    World(WorldError),
    /// The world could not be quantised through the cache codec.
    Codec(CodecError),
    /// The PNG width is odd or zero.
    Width(u32),
    /// `--out` lies under the store's `cache/`, which eviction empties.
    OutInCache(std::path::PathBuf),
    /// `--body` is not a designation's body part (`b`, `c`…, `A`).
    InvalidBody(String),
    /// The system has no such body; carries the designation asked for,
    /// with the drawn system's number.
    NoSuchBody(Designation),
    /// The body is a star: only planets have a surface to map.
    NotAPlanet(Designation),
    /// The body's timeline has no keyframe at its present.
    NoPresentKeyframe(Designation),
    /// A cross-section could not be drawn or written; its text is the
    /// adapters' own code.
    CrossSection(CrossSectionError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System(error) => write!(f, "{error}"),
            Self::Contract(error) => write!(f, "{error}"),
            Self::Json(error) => write!(f, "cli.json: {error}"),
            Self::Explain(error) => write!(f, "{error}"),
            Self::Seed(error) => write!(f, "cli.seed.unavailable: {error}"),
            Self::Io(error) => write!(f, "cli.io: {error}"),
            Self::Store(error) => write!(f, "{error}"),
            Self::Export(error) => write!(f, "{error}"),
            Self::Relief(error) => write!(f, "{error}"),
            Self::Climate(error) => write!(f, "{error}"),
            Self::Surface(error) => write!(f, "{error}"),
            Self::World(error) => write!(f, "{error}"),
            Self::Codec(error) => write!(f, "{error}"),
            Self::CrossSection(error) => write!(f, "{error}"),
            Self::Width(width) => write!(f, "cli.world.width: width={width}"),
            Self::OutInCache(out) => write!(f, "cli.world.out-in-cache: out={}", out.display()),
            Self::InvalidBody(body) => write!(f, "cli.world.invalid-body: body={body:?}"),
            Self::NoSuchBody(body) => write!(f, "cli.world.no-such-body: body={body}"),
            Self::NotAPlanet(body) => write!(f, "cli.world.not-a-planet: body={body}"),
            Self::NoPresentKeyframe(body) => {
                write!(f, "cli.world.no-present-keyframe: body={body}")
            }
        }
    }
}

impl std::error::Error for CliError {}

impl From<SystemError> for CliError {
    fn from(error: SystemError) -> Self {
        Self::System(error)
    }
}

/// Each report failure keeps its own variant, so its code is unchanged.
impl From<ReportError> for CliError {
    fn from(error: ReportError) -> Self {
        match error {
            ReportError::System(error) => Self::System(error),
            ReportError::Contract(error) => Self::Contract(error),
        }
    }
}

impl From<ContractError> for CliError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

impl From<serde_json::Error> for CliError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<getrandom::Error> for CliError {
    fn from(error: getrandom::Error) -> Self {
        Self::Seed(error)
    }
}

impl From<ExplainError> for CliError {
    fn from(error: ExplainError) -> Self {
        Self::Explain(error)
    }
}

impl From<std::io::Error> for CliError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<StoreError> for CliError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<ExportError> for CliError {
    fn from(error: ExportError) -> Self {
        Self::Export(error)
    }
}

impl From<ReliefError> for CliError {
    fn from(error: ReliefError) -> Self {
        Self::Relief(error)
    }
}

impl From<SurfaceError> for CliError {
    fn from(error: SurfaceError) -> Self {
        Self::Surface(error)
    }
}

impl From<WorldError> for CliError {
    fn from(error: WorldError) -> Self {
        Self::World(error)
    }
}

/// Each build failure keeps its own variant, so its code is unchanged.
impl From<BuildError> for CliError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Relief(error) => Self::Relief(error),
            BuildError::Climate(error) => Self::Climate(error),
            BuildError::World(error) => Self::World(error),
            BuildError::Surface(error) => Self::Surface(error),
        }
    }
}

impl From<CrossSectionError> for CliError {
    fn from(error: CrossSectionError) -> Self {
        Self::CrossSection(error)
    }
}

impl From<CodecError> for CliError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use science::assert_error_codes;
    use timeline::Code;

    #[test]
    fn every_variant_displays_its_code() {
        let json = || serde_json::from_str::<u8>("x").unwrap_err();
        let star = || "MGS 12345 A".parse::<Designation>().unwrap();
        let field = || Code::of("a.b");
        assert_error_codes!(CliError {
            CliError::System(_)
                => CliError::System(SystemError::BodyRequestNotDrawn)
                => "system.body-request-not-drawn",
            CliError::Contract(_)
                => CliError::Contract(ContractError::NoSource)
                => "contract.no-source",
            CliError::Json(_) => CliError::Json(json()) => format!("cli.json: {}", json()),
            CliError::Explain(_)
                => CliError::Explain(ExplainError::NotFound { path: "/x".into() })
                => r#"cli.explain.not-found: path="/x""#,
            CliError::Seed(_)
                => CliError::Seed(getrandom::Error::UNSUPPORTED)
                => format!("cli.seed.unavailable: {}", getrandom::Error::UNSUPPORTED),
            CliError::Io(_)
                => CliError::Io(std::io::Error::other("disk full"))
                => "cli.io: disk full",
            CliError::Store(_)
                => CliError::Store(StoreError::KeyMismatch)
                => "adapters.store.key-mismatch",
            CliError::Export(_)
                => CliError::Export(ExportError::World(WorldError::Missing(field())))
                => "world.missing: field=a.b",
            CliError::Relief(_)
                => CliError::Relief(ReliefError::NoSurface)
                => "world.relief.no-surface",
            CliError::Climate(_)
                => CliError::Climate(ClimateError::TemperatureOutOfRange { cell: 3, kelvin: 5.0 })
                => "world.climate.temperature-out-of-range: cell=3, kelvin=5",
            CliError::Surface(_)
                => CliError::Surface(SurfaceError::NoOutlet)
                => "world.surface.no-outlet",
            CliError::World(_)
                => CliError::World(WorldError::Duplicate(field()))
                => "world.duplicate: field=a.b",
            CliError::Codec(_) => CliError::Codec(CodecError::Magic) => "adapters.codec.magic",
            CliError::CrossSection(_)
                => CliError::CrossSection(CrossSectionError::Empty)
                => "adapters.cross-section.empty",
            CliError::Width(_) => CliError::Width(63) => "cli.world.width: width=63",
            CliError::OutInCache(_)
                => CliError::OutInCache("cache/out".into())
                => "cli.world.out-in-cache: out=cache/out",
            CliError::InvalidBody(_)
                => CliError::InvalidBody(String::new())
                => r#"cli.world.invalid-body: body="""#,
            CliError::NoSuchBody(_)
                => CliError::NoSuchBody("MGS 12345 c".parse().unwrap())
                => "cli.world.no-such-body: body=MGS 12345 c",
            CliError::NotAPlanet(_)
                => CliError::NotAPlanet(star())
                => "cli.world.not-a-planet: body=MGS 12345 A",
            CliError::NoPresentKeyframe(_)
                => CliError::NoPresentKeyframe(star())
                => "cli.world.no-present-keyframe: body=MGS 12345 A",
        });
    }

    #[test]
    fn every_explain_variant_displays_its_code() {
        assert_error_codes!(ExplainError {
            ExplainError::NotFound { .. }
                => ExplainError::NotFound { path: "/x".into() }
                => r#"cli.explain.not-found: path="/x""#,
            ExplainError::NotTraced { .. }
                => ExplainError::NotTraced { path: "/planets/0/designation".into() }
                => r#"cli.explain.not-traced: path="/planets/0/designation""#,
            ExplainError::Ambiguous { indirect: false, .. }
                => ExplainError::Ambiguous {
                    code: "planet.mass".into(),
                    trees: 2,
                    pointers: vec!["/planets/0/mass".into(), "/planets/1/mass".into()],
                    indirect: false,
                }
                => concat!(
                    r#"cli.explain.ambiguous: code="planet.mass", trees=2, indirect=false, "#,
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
                    r#"cli.explain.ambiguous: code="system.draw.break-up-fraction", trees=3, "#,
                    r#"indirect=true, pointers=["/a"]"#
                ),
        });
    }
}
