//! The errors of the contract: codes with parameters, never prose.

use std::fmt;

/// A violation of the timeline contract.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ContractError {
    /// A designation that does not parse or is out of range: `text` is
    /// the text that failed.
    InvalidDesignation(String),
    /// A planet rank past the last one two letters name (`zz`, rank
    /// 649), in a designation built by hand through its public fields
    /// (deserialisation parses the text, `InvalidDesignation`).
    RankOutOfRange { rank: u32 },
    /// A moon index outside 1 to `MAX_MOONS`, in a designation built by
    /// hand through its public fields.
    MoonIndexOutOfRange { index: u32 },
    /// A cause or event code that is not a valid code.
    InvalidCode(String),
    /// A number that is NaN or infinite, found under `code`.
    NotFinite { code: String },
    /// A reference to a cause node that does not exist.
    UnknownNode { node: u32 },
    /// A star without any source.
    NoSource,
    /// More sources than a keyframe can hold.
    TooManySources(usize),
    /// An orbit whose eccentricity is 1 or more.
    EccentricityNotBelowOne,
    /// Interior layers or samples not ordered by radius.
    LayersNotOrdered,
    /// Keyframes not ordered by date.
    KeyframesNotOrdered,
    /// A timeline without keyframe.
    NoKeyframe,
    /// Keyframes of different kinds of body in one timeline.
    MixedBodyKinds,
    /// A designation of one kind of body on keyframes of another.
    BodyKindMismatch,
    /// A planet state whose age is not its keyframe's date.
    AgeMismatch,
    /// A present date outside the span of the keyframes.
    PresentOutsideKeyframes,
    /// Stellar sources not in non-increasing order of mass.
    SourcesNotOrdered,
    /// A scratch trace adopted by a trace that is not a prefix of it: the
    /// trace grew, or the scratch was not copied from it. `len` is the
    /// adopting trace's length.
    NotAPrefix { len: usize },
    /// A seasonal profile whose land or sea does not have one row per
    /// band: `land` and `sea` are the row counts it was given.
    ProfileBands { land: usize, sea: usize },
    /// A seasonal profile with a temperature at or below 0 K at `band`
    /// and `step`, in its land, else its sea.
    ProfileNotAboveZero { band: usize, step: usize },
    /// A zonal water cycle whose evaporation, net flux or available
    /// energy does not have one row per band: the row counts it was given.
    WaterBands {
        evaporation: usize,
        net: usize,
        available: usize,
    },
    /// A zonal water cycle whose evaporation plus net flux is negative
    /// (rain below zero) at `band` and `step`, beyond a rounding margin.
    NegativePrecipitation { band: usize, step: usize },
    /// A zonal water cycle whose available energy is negative at `band`
    /// and `step`.
    NegativeAvailable { band: usize, step: usize },
    /// A spin whose rotation period is not the one its state holds on
    /// its orbit (`SpinState::period`), or is not above zero.
    SpinStateMismatch,
    /// A planet state on an orbit round the star whose year is not its
    /// orbital period.
    YearMismatch,
    /// A body whose orbit is round another host than its designation
    /// names: the star for a planet, its planet for a moon.
    HostMismatch,
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractError::InvalidDesignation(text) => {
                write!(f, "contract.invalid-designation: text={text:?}")
            }
            ContractError::RankOutOfRange { rank } => write!(
                f,
                "contract.rank-out-of-range: rank={rank}, max={}",
                crate::designation::MAX_RANKS - 1
            ),
            ContractError::MoonIndexOutOfRange { index } => write!(
                f,
                "contract.moon-index-out-of-range: index={index}, max={}",
                crate::designation::MAX_MOONS
            ),
            ContractError::InvalidCode(text) => write!(f, "contract.invalid-code: text={text:?}"),
            ContractError::NotFinite { code } => write!(f, "contract.not-finite: code={code}"),
            ContractError::UnknownNode { node } => write!(f, "contract.unknown-node: node={node}"),
            ContractError::NoSource => write!(f, "contract.no-source"),
            ContractError::TooManySources(count) => {
                write!(f, "contract.too-many-sources: count={count}")
            }
            ContractError::EccentricityNotBelowOne => {
                write!(f, "contract.eccentricity-not-below-one")
            }
            ContractError::LayersNotOrdered => write!(f, "contract.layers-not-ordered"),
            ContractError::KeyframesNotOrdered => write!(f, "contract.keyframes-not-ordered"),
            ContractError::NoKeyframe => write!(f, "contract.no-keyframe"),
            ContractError::MixedBodyKinds => write!(f, "contract.mixed-body-kinds"),
            ContractError::BodyKindMismatch => write!(f, "contract.body-kind-mismatch"),
            ContractError::AgeMismatch => write!(f, "contract.age-mismatch"),
            ContractError::PresentOutsideKeyframes => {
                write!(f, "contract.present-outside-keyframes")
            }
            ContractError::SourcesNotOrdered => write!(f, "contract.sources-not-ordered"),
            ContractError::NotAPrefix { len } => write!(f, "contract.not-a-prefix: len={len}"),
            ContractError::ProfileBands { land, sea } => {
                write!(f, "contract.profile-bands: land={land}, sea={sea}")
            }
            ContractError::ProfileNotAboveZero { band, step } => {
                write!(
                    f,
                    "contract.profile-not-above-zero: band={band}, step={step}"
                )
            }
            ContractError::WaterBands {
                evaporation,
                net,
                available,
            } => {
                write!(
                    f,
                    "contract.water-bands: evaporation={evaporation}, net={net}, available={available}"
                )
            }
            ContractError::NegativePrecipitation { band, step } => {
                write!(
                    f,
                    "contract.negative-precipitation: band={band}, step={step}"
                )
            }
            ContractError::NegativeAvailable { band, step } => {
                write!(f, "contract.negative-available: band={band}, step={step}")
            }
            ContractError::SpinStateMismatch => write!(f, "contract.spin-state-mismatch"),
            ContractError::YearMismatch => write!(f, "contract.year-mismatch"),
            ContractError::HostMismatch => write!(f, "contract.host-mismatch"),
        }
    }
}

impl std::error::Error for ContractError {}

#[cfg(test)]
mod tests {
    use super::*;
    use science::assert_error_codes;

    #[test]
    fn every_variant_displays_its_code() {
        assert_error_codes!(ContractError {
            ContractError::InvalidDesignation(_)
                => ContractError::InvalidDesignation("MGS 1 b".into())
                => r#"contract.invalid-designation: text="MGS 1 b""#,
            ContractError::RankOutOfRange { .. }
                => ContractError::RankOutOfRange { rank: 650 }
                => "contract.rank-out-of-range: rank=650, max=649",
            ContractError::MoonIndexOutOfRange { .. }
                => ContractError::MoonIndexOutOfRange { index: 0 }
                => "contract.moon-index-out-of-range: index=0, max=100",
            ContractError::InvalidCode(_)
                => ContractError::InvalidCode("a, b=c".into())
                => r#"contract.invalid-code: text="a, b=c""#,
            ContractError::NotFinite { .. }
                => ContractError::NotFinite { code: "keyframe.date".into() }
                => "contract.not-finite: code=keyframe.date",
            ContractError::UnknownNode { .. }
                => ContractError::UnknownNode { node: 7 }
                => "contract.unknown-node: node=7",
            ContractError::NoSource => ContractError::NoSource => "contract.no-source",
            ContractError::TooManySources(_)
                => ContractError::TooManySources(4)
                => "contract.too-many-sources: count=4",
            ContractError::EccentricityNotBelowOne
                => ContractError::EccentricityNotBelowOne
                => "contract.eccentricity-not-below-one",
            ContractError::LayersNotOrdered
                => ContractError::LayersNotOrdered
                => "contract.layers-not-ordered",
            ContractError::KeyframesNotOrdered
                => ContractError::KeyframesNotOrdered
                => "contract.keyframes-not-ordered",
            ContractError::NoKeyframe => ContractError::NoKeyframe => "contract.no-keyframe",
            ContractError::MixedBodyKinds
                => ContractError::MixedBodyKinds
                => "contract.mixed-body-kinds",
            ContractError::BodyKindMismatch
                => ContractError::BodyKindMismatch
                => "contract.body-kind-mismatch",
            ContractError::AgeMismatch => ContractError::AgeMismatch => "contract.age-mismatch",
            ContractError::PresentOutsideKeyframes
                => ContractError::PresentOutsideKeyframes
                => "contract.present-outside-keyframes",
            ContractError::SourcesNotOrdered
                => ContractError::SourcesNotOrdered
                => "contract.sources-not-ordered",
            ContractError::NotAPrefix { .. }
                => ContractError::NotAPrefix { len: 3 }
                => "contract.not-a-prefix: len=3",
            ContractError::ProfileBands { .. }
                => ContractError::ProfileBands { land: 35, sea: 36 }
                => "contract.profile-bands: land=35, sea=36",
            ContractError::ProfileNotAboveZero { .. }
                => ContractError::ProfileNotAboveZero { band: 3, step: 7 }
                => "contract.profile-not-above-zero: band=3, step=7",
            ContractError::WaterBands { .. }
                => ContractError::WaterBands { evaporation: 35, net: 36, available: 34 }
                => "contract.water-bands: evaporation=35, net=36, available=34",
            ContractError::NegativePrecipitation { .. }
                => ContractError::NegativePrecipitation { band: 7, step: 2 }
                => "contract.negative-precipitation: band=7, step=2",
            ContractError::NegativeAvailable { .. }
                => ContractError::NegativeAvailable { band: 7, step: 2 }
                => "contract.negative-available: band=7, step=2",
            ContractError::SpinStateMismatch
                => ContractError::SpinStateMismatch
                => "contract.spin-state-mismatch",
            ContractError::YearMismatch
                => ContractError::YearMismatch
                => "contract.year-mismatch",
            ContractError::HostMismatch
                => ContractError::HostMismatch
                => "contract.host-mismatch",
        });
    }
}
