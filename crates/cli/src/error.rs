//! The errors of the command line: each prints its code first, so a
//! failure can be matched without parsing the sentence.

use std::fmt;

use adapters::{
    BodyAtError, CodecError, CrossSectionError, ExplainError, ExportError, PresentError,
    ReportError, StoreError, WorldRefusal, WorldRunError,
};
use system::SystemError;
use timeline::ContractError;
use world::climate::ClimateError;
use world::relief::ReliefError;
use world::surface::SurfaceError;
use world::wind::WindError;
use world::{BuildError, WorldError};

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
    /// The winds of a giant could not be read; its text is the world's own
    /// code.
    Wind(WindError),
    /// A field was refused by the world; its text is the world's own code.
    World(WorldError),
    /// The world could not be quantised through the cache codec.
    Codec(CodecError),
    /// The world request was refused; its text is the adapters' own code.
    Refused(WorldRefusal),
    /// A body has no keyframe at its present; its text is the adapters' own
    /// code.
    NoPresentKeyframe(PresentError),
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
            Self::Wind(error) => write!(f, "{error}"),
            Self::World(error) => write!(f, "{error}"),
            Self::Codec(error) => write!(f, "{error}"),
            Self::CrossSection(error) => write!(f, "{error}"),
            Self::Refused(error) => write!(f, "{error}"),
            Self::NoPresentKeyframe(error) => write!(f, "{error}"),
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

/// Each build failure keeps its own variant, so its code is unchanged.
impl From<BuildError> for CliError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Relief(error) => Self::Relief(error),
            BuildError::Climate(error) => Self::Climate(error),
            BuildError::World(error) => Self::World(error),
            BuildError::Surface(error) => Self::Surface(error),
            BuildError::Wind(error) => Self::Wind(error),
        }
    }
}

impl From<CrossSectionError> for CliError {
    fn from(error: CrossSectionError) -> Self {
        Self::CrossSection(error)
    }
}

/// Each use-case failure keeps its own variant, so its code is unchanged.
impl From<WorldRunError> for CliError {
    fn from(error: WorldRunError) -> Self {
        match error {
            WorldRunError::Refused(error) => Self::Refused(error),
            WorldRunError::NoPresentKeyframe(error) => Self::NoPresentKeyframe(error),
            WorldRunError::Producer(error) => Self::System(error),
            WorldRunError::Store(error) => Self::Store(error),
            WorldRunError::Build(error) => error.into(),
            WorldRunError::Codec(error) => Self::Codec(error),
            WorldRunError::Export(error) => Self::Export(error),
        }
    }
}

/// Each use-case failure keeps its own variant, so its code is unchanged.
impl From<BodyAtError> for CliError {
    fn from(error: BodyAtError) -> Self {
        match error {
            BodyAtError::Refused(error) => Self::Refused(error),
            BodyAtError::System(error) => Self::System(error),
            BodyAtError::Store(error) => Self::Store(error),
        }
    }
}

impl From<WorldRefusal> for CliError {
    fn from(error: WorldRefusal) -> Self {
        Self::Refused(error)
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
                => r#"adapters.explain.not-found: path="/x""#,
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
                => CliError::Surface(SurfaceError::UnknownLiquid)
                => "world.surface.unknown-liquid",
            CliError::Wind(_)
                => CliError::Wind(WindError::NoProfile)
                => "world.wind.no-profile",
            CliError::World(_)
                => CliError::World(WorldError::Duplicate(field()))
                => "world.duplicate: field=a.b",
            CliError::Codec(_) => CliError::Codec(CodecError::Magic) => "adapters.codec.magic",
            CliError::CrossSection(_)
                => CliError::CrossSection(CrossSectionError::Empty)
                => "adapters.cross-section.empty",
            CliError::Refused(_)
                => CliError::Refused(WorldRefusal::Width(63))
                => "adapters.world.width: width=63",
            CliError::NoPresentKeyframe(_)
                => CliError::NoPresentKeyframe(PresentError("MGS 12345 A".parse().unwrap()))
                => "adapters.no-present-keyframe: body=MGS 12345 A",
        });
    }
}
